"""A whole measure in one call, with one short report: both sides built and solved, then what moved and which rotations
only one side plays, and where asked the tests and the count of instructions. For what follows up on it, its answers are
left where solves.py's `trace`, `casts`, `pays` and `teams` read them.

    python tools/measure.py run                     # the last commit against the tree
    python tools/measure.py run --base <commit>     # another before: a commit, `tree` for the tree as it is, or `kept`
    python tools/measure.py run --keep              # then what it measured is the before of the next, with `--base kept`
    python tools/measure.py run --patch a.patch b.patch   # in place of the tree: each patch a step upon the one before
                                                    # it, the first upon the before, and each with a report of its own
    python tools/measure.py run --test rows,rated   # and those files of engine/tests, of the work side
    python tools/measure.py run --count             # and count.py's count, one process a side; --every N as there
    python tools/measure.py run --features fade     # the work side with a rule of the game on; --no-default-features too
    python tools/measure.py run --states all        # the states to solve, named as solves.py's are
    python tools/measure.py run --cores 4-15        # on those processors alone, with all it starts
    python tools/measure.py run --slots 2           # of so many build folders, where PHROLOLAB_SLOTS or the 3 is not right
    python tools/measure.py test rows,rated [name]  # the tree's tests alone, or those of them that have the name in theirs
    python tools/measure.py wait [seconds]          # until the run ends (at most 170 s), then its report; else what it is at
    python tools/measure.py stop [--all]            # ends this copy's run, or every copy's, with all it started
    python tools/measure.py go [--all]              # lets runs start again: after a `stop` none does
    python tools/measure.py clean [--shared]        # deletes this copy's answers and counts, or the shared builds and programs

It runs in the foreground, and whatever way it ends all it started ends with it. A shell that puts a long command in the
background goes on with it: `wait` is the call to make then, in place of a loop over a file.

It measures the repo it is in. All it makes is in %TEMP%/phrololab_measure: a folder for each copy of the repo, with
report.txt and the full solves_<step>.txt and count_<step>.txt, and what the copies share, which are a few build folders
(slot_<n>) and the last programs made in them. So as many builds run at once as there are slots, and the next waits. A build
takes the free slot whose last tree is nearest to its own, so only what differs compiles again, and a slot used for the
first time has the crates the engine depends on from another. A tree that was built once in any of them, as the commit that
many start from, is not built again: two that want the same one make it once.
The tests have the `solve` build, not `checked`'s debug checks (docs/engine/overview.md # commands). It needs Windows."""
import argparse
import contextlib
import ctypes
import hashlib
import json
import msvcrt
import os
import re
import shutil
import subprocess
import sys
import threading
import time
import zlib
from pathlib import Path

import count
import solves
from solves import ROOT, TREE, Both

SCRATCH = count.SCRATCH.parent.parent / "phrololab_measure"
OWN = SCRATCH / solves.SCRATCH.name
PROGRAMS, PROGRAMS_KEPT = SCRATCH / "programs", 16
# a byte for each slot, one for the old programs' removal, then one for each program that may be made
LOCKS, REMOVAL, MAKING = SCRATCH / "locks", 1000, 1001
slots = int(os.environ.get("PHROLOLAB_SLOTS", 3))
REPORT, NOW, RUNNING = OWN / "report.txt", OWN / "now.json", OWN / "running"
STOPS = (OWN / "stop", SCRATCH / "stop")
WAIT = 170
started = time.time()


def tied() -> None:
    """All that starts from here on ends when this process does: the system closes the job then."""
    windows = ctypes.WinDLL("kernel32", use_last_error=True)
    windows.CreateJobObjectW.restype = ctypes.c_void_p
    job, limits = ctypes.c_void_p(windows.CreateJobObjectW(None, None)), (ctypes.c_uint32 * 36)()
    # JOBOBJECT_EXTENDED_LIMIT_INFORMATION, of which only LimitFlags: JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
    limits[4] = 0x2000
    if not (windows.SetInformationJobObject(job, 9, limits, ctypes.sizeof(limits)) and windows.AssignProcessToJobObject(job, ctypes.c_void_p(-1))):
        sys.exit(f"no job for what it starts: {ctypes.WinError(ctypes.get_last_error())}")


@contextlib.contextmanager
def held(path: Path, seconds: float, meanwhile: str = "", at: int = 0):
    """Whether it got the lock on that byte, which the system lets go of when its holder ends."""
    path.parent.mkdir(parents=True, exist_ok=True)
    until, got = time.time() + seconds, False
    with open(path, "a+b") as file:
        while not got:
            try:
                file.seek(at)
                msvcrt.locking(file.fileno(), msvcrt.LK_NBLCK, 1)
                got = True
            except OSError:
                if time.time() >= until:
                    break
                if meanwhile:
                    now(meanwhile)
                    meanwhile = ""
                time.sleep(0.5)
        try:
            yield got
        finally:
            if got:
                file.seek(at)
                msvcrt.locking(file.fileno(), msvcrt.LK_UNLCK, 1)


def now(at: str, ended: bool = False) -> None:
    NOW.write_text(json.dumps({"at": at, "since": time.time(), "started": started, "ended": ended}), encoding="utf-8")


def stopped() -> Path | None:
    return next((path for path in STOPS if path.exists()), None)


def watched() -> None:
    while not stopped():
        time.sleep(0.5)
    now("stopped", True)
    print(f"stopped by {stopped()}", flush=True)
    os._exit(4)


def hashed(tree: Path, features: list[str]) -> str:
    of = hashlib.sha256(json.dumps([features, count.MADE_OF]).encode() + (count.OWN / "driver.rs").read_bytes())
    of.update(count.ran(["rustc", "-V"], "rustc").stdout)
    for path in sorted(path for folder in ("engine", "data") for path in (tree / folder).rglob("*") if path.is_file()):
        of.update(f"{path.relative_to(tree).as_posix()} {path.stat().st_size}\n".encode() + path.read_bytes())
    return of.hexdigest()[:16]


def slot(at: int) -> count.Side:
    return count.Side("tree", SCRATCH / f"slot_{at}" / "tree", SCRATCH / f"slot_{at}" / "target")


def far(build: count.Side, sums: dict) -> tuple:
    """How much of the tree with these sums a slot would compile again: one never built in is the last to take."""
    path = build.tree.parent / "last.json"
    try:
        last = json.loads(path.read_text())
    except (OSError, ValueError):
        return True, 0, True
    return False, len(last["sums"].items() ^ sums.items()), last["copy"] != OWN.name


def seeded(build: count.Side) -> None:
    """The crates the engine depends on, from a slot that has them. The engine's own are worth nothing at another path."""
    warm = next((path.parent for path in SCRATCH.glob(f"slot_*/target/solve/{solves.EXE}")), None)
    if build.target.is_dir() or not warm:
        return
    others = {path.name.rsplit("-", 1)[1] for path in (warm / ".fingerprint").iterdir() if not path.name.startswith("phrololab-")}
    with count.whole(build.target) as made:
        # what says that a crate is done goes before the crate, as that slot may be building
        for folder in (".fingerprint", "build", "deps"):
            (made / "solve" / folder).mkdir(parents=True)
            for path in (warm / folder).iterdir():
                if path.name.rsplit("-", 1)[-1].split(".")[0] in others:
                    (shutil.copytree if path.is_dir() else shutil.copy2)(path, made / "solve" / folder / path.name)


@contextlib.contextmanager
def building(tree: Path, features: list[str]):
    """A slot that no other build has, with this tree in it. Where one has the very same already, that is the one to wait for."""
    files = {path.relative_to(tree).as_posix(): path.read_bytes() for folder in ("engine", "data") for path in (tree / folder).rglob("*") if path.is_file()}
    sums, waits = {name: zlib.crc32(text) for name, text in files.items()} | {"with": " ".join(features)}, False
    while True:
        nearest = sorted((*far(slot(at), sums), at) for at in range(slots))
        for *_, at in nearest[:1] if nearest[0][:2] == (False, 0) else nearest:
            with held(LOCKS, 0, at=at) as got:
                if got:
                    build = slot(at)
                    with contextlib.suppress(OSError):
                        seeded(build)
                    count.put(build.tree, files)
                    (build.tree.parent / "last.json").write_text(json.dumps({"copy": OWN.name, "sums": sums}))
                    yield build
                    return
        if not waits:
            now("waiting for a build folder")
            waits = True
        time.sleep(0.5)


def cargo(build: count.Side, *args: str) -> bytes:
    done = subprocess.run(["cargo", *args, "--offline", "--locked", "--profile", "solve", "--manifest-path", str(build.tree / "engine" / "Cargo.toml"),
                           "--target-dir", str(build.target)], env=count.BUILT_WITH, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    if done.returncode:
        said = done.stderr.decode("utf-8", "replace").splitlines()
        sys.exit("\n".join(line for line in said if "Compiling" not in line)[-6000:])
    return done.stdout


def removed() -> None:
    with held(LOCKS, 0, at=REMOVAL) as got:
        for old in sorted(os.scandir(PROGRAMS), key=lambda entry: entry.stat().st_mtime)[:-PROGRAMS_KEPT] if got else ():
            # moved first, which fails for one that runs: never half a program where another looks for it
            with contextlib.suppress(OSError):
                shutil.rmtree(Path(old.path).rename(f"{old.path}~"), ignore_errors=True)


def program(which: str, features: list[str]) -> count.Side:
    """The programs of a side, laid out as where they were built: `count` reads its lines and what was generated there."""
    of = hashed(TREE[which], features)
    kept = count.Side("tree", PROGRAMS / of, PROGRAMS / of / "target")
    made_in = Path("target", "solve")
    if not kept.tree.is_dir():
        with held(LOCKS, float("inf"), "waiting for the same program from another copy", MAKING + int(of[:7], 16)):
            if not kept.tree.is_dir():
                with building(TREE[which], features) as build:
                    now(f"building {which}")
                    start = time.time()
                    cargo(build, "build", "--bin", "phrololab", *features)
                    counter = count.built(build, *features)
                    generated = max((build.target / "solve" / "build").glob("phrololab-*/out"), key=os.path.getmtime)
                    with count.whole(kept.tree) as made:
                        (made / made_in / "examples").mkdir(parents=True)
                        shutil.copyfile(build.target / "solve" / solves.EXE, made / made_in / solves.EXE)
                        for file in (counter, counter.with_suffix(".pdb")):
                            shutil.copyfile(file, made / made_in / "examples" / file.name)
                        shutil.copytree(generated, made / made_in / "build" / generated.parent.name / "out")
                        for folder in ("engine", "data"):
                            shutil.copytree(TREE[which] / folder, made / folder)
                    print(f"{which}: built in {time.time() - start:.0f} s in {build.tree.parent.name}", flush=True)
                    removed()
    os.utime(kept.tree)
    return kept


def solved(which: str, side: count.Side, states: list[str], features: list[str], before: dict) -> None:
    built, note = side.target / "solve" / solves.EXE, solves.SCRATCH / f"{which}.json"
    asked = {"of": side.tree.name, "states": states}
    if all(before.get(key) == value for key, value in asked.items()) and solves.states_of(which):
        shutil.copy(built, TREE[which] / solves.EXE)
        note.write_text(json.dumps(before))
        print(f"{which}: solved before")
        return
    now(f"solving {which}")
    solves.solved(built, which, states, features)
    note.write_text(json.dumps({**json.loads(note.read_text()), **asked}))


def noted(which: str) -> dict:
    path = solves.SCRATCH / f"{which}.json"
    return json.loads(path.read_text()) if path.is_file() else {}


def patched(patch: Path) -> None:
    solves.copied("work", TREE["base"])
    done = subprocess.run(["git", "apply", "--include=engine/*", "--include=data/*", "--whitespace=nowarn", str(patch.resolve())], cwd=TREE["work"],
                          env={**os.environ, "GIT_CEILING_DIRECTORIES": str(TREE["work"].parent)}, stderr=subprocess.PIPE, encoding="utf-8")
    if done.returncode:
        sys.exit(f"{patch} does not apply to the step before it:\n{done.stderr[-2000:]}")


def tests(names: list[str], only: str, features: list[str]) -> bool:
    folder, exes = OWN / "tests", []
    with building(TREE["work"], features) as build:
        now("building the tests")
        said = cargo(build, "test", "--no-run", "--message-format=json", *(arg for name in names for arg in ("--test", name)), *features)
        shutil.rmtree(folder, ignore_errors=True)
        folder.mkdir(parents=True)
        for line in map(json.loads, said.splitlines()):
            if line.get("executable") and "test" in line["target"]["kind"]:
                exes.append(Path(shutil.copy(line["executable"], folder / f"{line['target']['name']}.exe")))
    good = True
    for exe in exes:
        now(f"testing {exe.stem}")
        done = subprocess.run([str(exe), *([only] if only else [])], cwd=TREE["work"] / "engine", stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        lines = done.stdout.decode("utf-8", "replace").splitlines()
        print(f"test {exe.stem}: {next((line.removeprefix('test result: ') for line in reversed(lines) if line.startswith('test result: ')), f'ended with {done.returncode}')}")
        if done.returncode:
            good = False
            (OWN / f"test_{exe.stem}.txt").write_text("\n".join(lines), encoding="utf-8")
            first = lines.index("failures:") if "failures:" in lines else max(0, len(lines) - 12)
            print("\n".join(f"  {line[:300]}" for line in lines[first:first + 24]) + f"\n  all of it: {OWN / f'test_{exe.stem}.txt'}")
    shutil.rmtree(folder, ignore_errors=True)
    return good


def counted(sides: dict[str, count.Side], every: int | None, to: Path) -> None:
    now("counting")
    count.SCRATCH.mkdir(parents=True, exist_ok=True)
    count.ready()
    plans = json.loads((OWN / "plans.json").read_text()) if (OWN / "plans.json").is_file() else {}
    with open(to, "w", encoding="utf-8", newline="\n") as file, contextlib.redirect_stdout(file):
        count.report({which: (side, side.target / "solve" / "examples" / "count.exe") for which, side in sides.items()}, plans, every, 1, False, 40)
    (OWN / "plans.json").write_text(json.dumps(plans))
    lines = to.read_text(encoding="utf-8").splitlines()
    files = lines.index("by file")
    print("\n".join(["count: " + lines[0], *lines[1:files], *(line for line in lines[files + 2:files + 5] if not re.match(r" *[+-]0\.0 ", line))]))


def step(name: str, args: argparse.Namespace, states: list[str], base: count.Side, before: dict) -> bool:
    features, good = args.with_features, True
    sides = {"base": base, "work": program("work", features)}
    if args.test:
        good = tests(args.test.split(","), "", features)
    solved("base", base, states, [], before)
    solved("work", sides["work"], states, features, {})
    (solves.SCRATCH / "catalog.json").unlink(missing_ok=True)
    full, rotations = OWN / f"solves_{name}.txt", solves.turned(solves.states_of("base"))
    with open(full, "w", encoding="utf-8", newline="\n") as file, contextlib.redirect_stdout(file):
        solves.report(solves.states_of("base"), 1000, 0, rotations)
    solves.report(solves.states_of("base"), 0, 3, rotations)
    print(f"  all that moved: {full}")
    if args.count:
        counted(sides, args.every, OWN / f"count_{name}.txt")
        print(f"  by file and line: {OWN / f'count_{name}.txt'}")
    return good


def run(args: argparse.Namespace) -> bool:
    states = [] if args.states == "all" else args.states.split(",") if args.states else list(solves.STATES)
    before = noted("base")
    solves.SCRATCH.mkdir(parents=True, exist_ok=True)
    if args.base == "kept":
        solves.run_of("base")
    elif args.base == "tree":
        solves.copied("base")
    else:
        solves.committed("base", args.base)
    good, steps = True, args.patch or [None]
    for at, patch in enumerate(steps, 1):
        name = f"{at}_{patch.stem}" if patch else "tree"
        print(f"{'' if at == 1 else '\n'}== {args.base if at == 1 else steps[at - 2].stem} -> {patch or 'the tree'}{' '.join(['', *args.with_features])}", flush=True)
        if patch:
            patched(patch)
        else:
            solves.copied("work")
        # a kept side has the features it was measured with
        base = program("base", before.get("with", []) if args.base == "kept" else [])
        good &= step(name, args, states, base, before)
        if args.keep or at < len(steps):
            solves.keep()
            before = {**noted("base"), "with": args.with_features}
            (solves.SCRATCH / "base.json").write_text(json.dumps(before))
            args.base = "kept"
        print(f"{time.time() - started:.0f} s in all", flush=True)
    return good


def running(args: argparse.Namespace) -> None:
    if stopped():
        sys.exit(f"{stopped()} is there, so nothing starts: python tools/measure.py go")
    with held(RUNNING, 3) as got:
        if not got:
            sys.exit("this copy has a run already: python tools/measure.py wait")
        tied()
        count.processors(args.cores)
        threading.Thread(target=watched, daemon=True).start()
        now("starting")
        with open(REPORT, "w", encoding="utf-8", newline="\n") as file, contextlib.redirect_stdout(Both(sys.stdout, file)):
            good, said = False, ""
            try:
                if args.command == "test":
                    solves.copied("work")
                    good = tests(args.of[0].split(","), " ".join(args.of[1:]), args.with_features)
                else:
                    good = run(args)
            except SystemExit as why:
                said = str(why)
                print(said)
            except Exception as why:
                said = f"{type(why).__name__}: {why}"
                print(said)
                raise
            finally:
                now("failed" if said else "ended", True)
    sys.exit(not good)


def wait(seconds: float) -> None:
    OWN.mkdir(parents=True, exist_ok=True)
    with held(RUNNING, seconds) as got:
        at = json.loads(NOW.read_text(encoding="utf-8")) if NOW.is_file() else None
        if not at:
            sys.exit("no run yet: python tools/measure.py run")
        print(REPORT.read_text(encoding="utf-8") if REPORT.is_file() else "", end="")
        if got:
            print(at["at"] if at["ended"] else f"it was ended from outside while {at['at']}")
            sys.exit(0 if at["at"] == "ended" else 1)
        print(f".. {at['at']} for {time.time() - at['since']:.0f} s, {time.time() - at['started']:.0f} s in all: `wait` again")
        sys.exit(3)


def stop(every: bool) -> None:
    mark = STOPS[every]
    mark.parent.mkdir(parents=True, exist_ok=True)
    mark.touch()
    for lock in sorted(SCRATCH.glob("*/running")) if every else [RUNNING]:
        with held(lock, 15) as got:
            print(f"{lock.parent.name}: {'nothing runs' if got else 'still running after 15 s'}")
    print(f"no run starts until `python tools/measure.py go{' --all' * every}`")


def clean(shared: bool) -> None:
    builds = sorted(SCRATCH.glob("slot_*")) if shared else []
    with contextlib.ExitStack() as locks:
        for lock, at in [(LOCKS, int(build.name.removeprefix("slot_"))) for build in builds] if shared else [(RUNNING, 0)]:
            if not locks.enter_context(held(lock, 0, at=at)):
                sys.exit("a build or a run is using it: python tools/measure.py stop")
        gone = [*builds, PROGRAMS] if shared else [OWN, solves.SCRATCH, count.SCRATCH]
    for folder in gone:
        shutil.rmtree(folder, ignore_errors=True)
        print(f"{'deleted' if not folder.exists() else 'not all deleted:'} {folder}")


def main() -> None:
    global slots
    sys.stdout.reconfigure(encoding="utf-8")
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("command", choices=("run", "test", "wait", "stop", "go", "clean"))
    parser.add_argument("of", nargs="*")
    parser.add_argument("--base", default="HEAD")
    parser.add_argument("--patch", type=Path, nargs="+")
    parser.add_argument("--keep", action="store_true")
    parser.add_argument("--test")
    parser.add_argument("--count", action="store_true")
    parser.add_argument("--every", type=int)
    parser.add_argument("--states")
    parser.add_argument("--features")
    parser.add_argument("--no-default-features", action="store_true")
    parser.add_argument("--cores", default="")
    parser.add_argument("--slots", type=int, default=slots)
    parser.add_argument("--all", action="store_true")
    parser.add_argument("--shared", action="store_true")
    args = parser.parse_intermixed_args()
    if not 0 < args.slots <= REMOVAL:
        parser.error("--slots: 1 or more")
    slots = args.slots
    args.with_features = ["--no-default-features"] * args.no_default_features + (["--features", args.features] if args.features else [])
    if args.command == "run":
        running(args)
    elif args.command == "test":
        if not args.of:
            parser.error("test <files of engine/tests, a comma between> [name]")
        running(args)
    elif args.command == "wait":
        wait(float(args.of[0]) if args.of else WAIT)
    elif args.command == "stop":
        stop(args.all)
    elif args.command == "go":
        for mark in STOPS[:1 + args.all]:
            mark.unlink(missing_ok=True)
        print(f"every copy is stopped still, by {STOPS[1]}: `go --all`" if stopped() else "runs start again")
    else:
        clean(args.shared)


if __name__ == "__main__":
    main()
