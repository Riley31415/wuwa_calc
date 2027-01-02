"""A whole measure in one call, with one short report: both sides built, the teams it is asked for solved on each, then what
moved and which rotations only one side plays, and where asked the tests and the count of instructions. For what follows up
on it, its answers are left where solves.py's `trace`, `casts`, `pays` and `teams` read them.

    python tools/measure.py touched                 # what the tree changes since the last commit, and whose teams that can move
    python tools/measure.py run --teams Zani --states default   # the last commit against the tree, in those teams and states
    python tools/measure.py run ... --base <commit> # another before: a commit, `tree` for the tree as it is, or `kept`
    python tools/measure.py run ... --keep          # then what it measured is the before of the next, with `--base kept`
    python tools/measure.py run ... --patch a.patch b.patch   # in place of the tree: each patch a step upon the one before
                                                    # it, the first upon the before, and each with a report of its own
    python tools/measure.py run ... --test rows,rated   # and those files of engine/tests, of the work side
    python tools/measure.py run ... --count         # and count.py's count, one process a side; --every N as there
    python tools/measure.py run ... --optimized     # the optimized build without a count, for its cpu time or its speed
    python tools/measure.py run ... --features fade # the work side with a rule of the game on; --no-default-features too
    python tools/measure.py run ... --cores 4-15    # on those processors alone, with all it starts
    python tools/measure.py run ... --slots 2       # of so many build folders, where PHROLOLAB_SLOTS or the shared limit is not right
    python tools/measure.py test rows,rated [name]  # the tree's tests alone, or those of them that have the name in theirs
    python tools/measure.py wait [seconds]          # until the run ends (at most 170 s), then its report; else what it is at
    python tools/measure.py stop [--all]            # ends this copy's run, or every copy's, with all it started
    python tools/measure.py go [--all]              # lets runs start again: after a `stop` none does
    python tools/measure.py limits [slots=2] [memory=4]   # for every copy, from its next build on: build folders, and GB of memory
                                                    # kept for a build. without any, what they are and what builds
    python tools/measure.py clean [--shared]        # deletes this copy's answers and counts, or the shared builds, programs and answers

Nothing is solved, tested or counted that was not named. --teams and --states are solves.py's, whose top lists what they take:
a resonator, weapon, echo or echo set for the teams that may have it, numbers, `sample`, `all`; and `default`, `four`, `all`.
- a step in between: the teams the change can move, as `touched` names them, in `default`, or the states it is about. What
  reaches everybody (the engine, the generator, what kits share) takes `sample`
- a hand-back: the same teams in `four`, with the tests of what changed
- a landing, and the last step of a change that reaches everybody: `--teams all --states four`
`touched` reads files and can be wrong. Once both sides are built, each says for itself what every team comes from
(docs/engine/precompute.md # kept solves), so the report says how many teams the change can reach and which of them were not
solved. --count is for speed: it counts a sample of its own, the same whatever --teams says, so that counts can be compared.

It runs in the foreground, and whatever way it ends all it started ends with it. A shell that puts a long command in the
background goes on with it: `wait` is the call to make then, in place of a loop over a file.

It measures the repo it is in. All it makes is in %TEMP%/phrololab_measure: a folder for each copy of the repo, with
report.txt and the full solves_<step>.txt and count_<step>.txt, and what the copies share, which are a few build folders
(slot_<n>) and the last programs made in them. So as many builds run at once as there are slots, and who waits longest is next. A build
takes the free slot whose last tree is nearest to its own, so only what differs compiles again, and a slot used for the
first time has the crates the engine depends on from another. A tree that was built once in any of them, as the commit that
many start from, is not built again: two that want the same one make it once, and its tests are kept with it. So are its answers,
by team and state, and its counts: a run solves and counts only what none has, and has no CPU time (nan) where it did not solve all.
The tests are built with the program, as another build in that folder would have them compile all of it again.
Without --count or --optimized both sides and the tests are built fast: the `solve` profile with few optimizations, whose answers are
the same (docs/engine/overview.md # commands) and whose cpu time says nothing of a change's speed. The report's first line says which.
No test here has `checked`'s debug checks. The last line of a step is where its time went, with the processor time of each part. It needs Windows."""
import argparse
import contextlib
import ctypes
import hashlib
import json
import math
import msvcrt
import os
import re
import shutil
import subprocess
import sys
import tempfile
import threading
import time
import zlib
from pathlib import Path

import count
import solves
from solves import ROOT, TREE, Both

SCRATCH = count.SCRATCH.parent.parent / "phrololab_measure"
OWN = SCRATCH / solves.SCRATCH.name
PROGRAMS, PROGRAMS_KEPT = SCRATCH / "programs", 24
# of each program a file
ANSWERS, COUNTS, ANSWERS_KEPT = SCRATCH / "answers", SCRATCH / "counts", 60
# a file for each that waits for a slot, named by since when, and locked as long as it does
QUEUE = SCRATCH / "queue"
# a file for each build or test that takes memory, named by how many GB and locked as long as it runs
RESERVED = SCRATCH / "reserved"
# a byte for each slot, one for the old programs' removal, then one for each program that may be made
LOCKS, REMOVAL, MAKING, RESERVING = SCRATCH / "locks", 1000, 1001, 1 << 30
# GB that a build takes at its most, all its compilers together, and a test that takes as much: where the system can't promise more, the compilers of all copies die.
# `rated` takes 8 whatever its threads, as the engine frees no loadout that a test writes
FOR_A_BUILD, FOR_A_TEST = 4, {"rated": 8}
# how the `solve` profile is changed for a run: to build in the least time, or to count instructions in what runs as fast as the site's
FAST = {f"CARGO_PROFILE_SOLVE_{name}": value for name, value in {"LTO": "off", "OPT_LEVEL": "1", "CODEGEN_UNITS": "256", "DEBUG": "none"}.items()}
OPTIMIZED: dict[str, str] = {}
build_with = FAST
# what every copy's runs go by from their next build on, where `limits` wrote it: a run's own --slots or PHROLOLAB_SLOTS comes first
LIMITS, SLOTS = SCRATCH / "limits.json", 3
slots = int(os.environ.get("PHROLOLAB_SLOTS", 0))
REPORT, NOW, RUNNING = OWN / "report.txt", OWN / "now.json", OWN / "running"
STOPS = (OWN / "stop", SCRATCH / "stop")
WAIT = 170
started = time.time()
spent: dict[str, list[float]] = {}
phase = ["starting", started, (0.0, 0.0)]
# the programs this run uses, each by a file of it that is open
pins: dict[Path, object] = {}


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


def used() -> tuple[float, float]:
    """Processor seconds and GB written, of all this run started, whether it ended or not."""
    # JOBOBJECT_BASIC_AND_IO_ACCOUNTING_INFORMATION
    sums = (ctypes.c_int64 * 12)()
    ctypes.WinDLL("kernel32").QueryInformationJobObject(None, 8, sums, ctypes.sizeof(sums), None)
    return (sums[0] + sums[1]) / 1e7, sums[10] / 1e9


def now(at: str, ended: bool = False) -> None:
    was, since, before = phase
    phase[:] = at, time.time(), used()
    spent[was] = [sum(of) for of in zip(spent.get(was, (0, 0, 0)), (phase[1] - since, *(b - a for a, b in zip(before, phase[2]))))]
    NOW.write_text(json.dumps({"at": at, "since": time.time(), "started": started, "ended": ended}), encoding="utf-8")


def memory_left() -> float:
    # MEMORYSTATUSEX, of which ullAvailPageFile
    status = (ctypes.c_uint64 * 8)(64)
    ctypes.windll.kernel32.GlobalMemoryStatusEx(status)
    return status[4] / 1e9


def limits() -> dict[str, float]:
    """How many slots there are, and the GB that are kept for a build."""
    of = {"slots": SLOTS, "memory": FOR_A_BUILD}
    with contextlib.suppress(OSError, ValueError):
        of |= json.loads(LIMITS.read_text(encoding="utf-8"))
    return of | ({"slots": slots} if slots else {})


@contextlib.contextmanager
def room(gb: float):
    """Whether there is memory for it, which is then kept from who asks later. What the others keep counts in full, though
    they have taken some of it already."""
    RESERVED.mkdir(parents=True, exist_ok=True)
    with contextlib.ExitStack() as mine:
        with held(LOCKS, 5, at=RESERVING) as got:
            kept = 0.0
            for other in RESERVED.iterdir() if got else ():
                with contextlib.suppress(OSError):
                    with held(other, 0) as ended:
                        kept += 0 if ended else float(other.name.split("_")[0])
                    if ended:
                        other.unlink()
            fits = got and memory_left() - kept >= gb
            if fits:
                mine.enter_context(held(RESERVED / f"{gb}_{os.getpid()}_{time.time_ns()}", 5))
        yield fits


def stopped() -> Path | None:
    return next((path for path in STOPS if path.exists()), None)


def watched() -> None:
    while not stopped():
        time.sleep(0.5)
    now("stopped", True)
    print(f"stopped by {stopped()}", flush=True)
    os._exit(4)


def hashed(tree: Path, features: list[str]) -> str:
    of = hashlib.sha256(json.dumps([features, count.MADE_OF, *([build_with] if build_with else [])]).encode() + (count.OWN / "driver.rs").read_bytes())
    of.update(count.ran(["rustc", "-V"], "rustc").stdout)
    script = b"".join(path.read_bytes() for path in (*(tree / "engine").glob("build.rs"), *(tree / "engine" / "build").rglob("*.rs")))
    read = {name.decode() for name in re.findall(rb'env::var(?:_os)?\("(\w+)"', script)}
    told = {name: text for name, text in os.environ.items() if name in read or re.match("CARGO_(BUILD|PROFILE|TARGET|ENCODED|INCREMENTAL)|RUSTC", name)}
    of.update(json.dumps(told, sort_keys=True).encode() if told else b"")
    for path in sorted(path for folder in ("engine", "data") for path in (tree / folder).rglob("*") if path.is_file()):
        of.update(f"{path.relative_to(tree).as_posix()} {path.stat().st_size}\n".encode() + path.read_bytes())
    return of.hexdigest()[:16]


def timed() -> None:
    now(phase[0])
    print("time: " + ", ".join(f"{at} {wall:.0f} s{f' (cpu {cpu:.0f}, {written:.2f} GB written)' if cpu >= 1 else ''}" for at, (wall, cpu, written) in spent.items() if wall >= 1))
    spent.clear()


def files_of(tree: Path) -> dict[str, bytes]:
    return {path.relative_to(tree).as_posix(): path.read_bytes() for folder in ("engine", "data") for path in (tree / folder).rglob("*") if path.is_file()}


def laid(which: str, files: dict[str, bytes]) -> None:
    """The tree of a side. Only what differs from the last one there is written, as hundreds of new files take the disk minutes under load."""
    (solves.SCRATCH / f"{which}.json").unlink(missing_ok=True)
    count.put(TREE[which], files)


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
def queued():
    """A question to ask again and again: the first slot that nobody waits for who has waited longer."""
    mine = QUEUE / f"{time.time_ns()}_{os.getpid()}_{limits()['slots']}{'' if slots else '_shared'}"

    def first() -> int:
        free = 0
        for other in sorted(path for path in QUEUE.iterdir() if path.name < mine.name):
            # one that is removed at this moment can't be opened
            with contextlib.suppress(OSError):
                with held(other, 0) as ended:
                    if not ended:
                        free = max(free, limits()["slots"] if other.name.endswith("_shared") else int((*other.name.split("_"), "3")[2]))
                if ended:
                    other.unlink()
        return free

    try:
        with held(mine, 5):
            yield first
    finally:
        # who looks at it just then keeps it there, and removes it the next time
        with contextlib.suppress(OSError):
            mine.unlink()


@contextlib.contextmanager
def building(tree: Path, features: list[str]):
    """A slot that no other build has, with this tree in it."""
    files = files_of(tree)
    sums, waits = {name: zlib.crc32(text) for name, text in files.items()} | {"with": " ".join(features)}, ""
    queue = contextlib.ExitStack()
    with queue:
        first = queue.enter_context(queued())
        while True:
            of, lacks = limits(), "a build folder"
            for *_, at in sorted((*far(slot(at), sums), at) for at in range(first(), of["slots"])):
                with held(LOCKS, 0, at=at) as got:
                    if not got:
                        continue
                    with room(of["memory"]) as fits:
                        if not fits:
                            lacks = "memory"
                            break
                        queue.close()
                        build = slot(at)
                        with contextlib.suppress(OSError):
                            seeded(build)
                        with contextlib.suppress(OSError):
                            solves.trimmed(build.target)
                        count.put(build.tree, files)
                        (build.tree.parent / "last.json").write_text(json.dumps({"copy": OWN.name, "sums": sums}))
                        yield build
                        return
            if waits != (waits := f"waiting for {lacks}"):
                now(waits)
            time.sleep(0.5)


def cargo(build: count.Side, *args: str) -> bytes:
    done = subprocess.run(["cargo", *args, "--offline", "--locked", "--profile", "solve", "--manifest-path", str(build.tree / "engine" / "Cargo.toml"),
                           "--target-dir", str(build.target)], env=count.BUILT_WITH | build_with, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    if done.returncode:
        said = done.stderr.decode("utf-8", "replace").splitlines()
        first = next((at for at, line in enumerate(said) if re.match("error|thread 'rustc'", line)), 0)
        sys.exit("\n".join(said[first:])[:6000])
    return done.stdout


def removed(folder: Path, most: int) -> None:
    with held(LOCKS, 0, at=REMOVAL) as got:
        for old in sorted(os.scandir(folder), key=lambda entry: entry.stat().st_mtime)[:-most] if got else ():
            # moved first, which fails for one that runs: never half a program where another looks for it
            with contextlib.suppress(OSError):
                shutil.rmtree(Path(old.path).rename(f"{old.path}~"), ignore_errors=True)


@contextlib.contextmanager
def made_once(file: Path, doing: str):
    """Nobody else makes this file meanwhile. Its maker writes it elsewhere and moves it there, so a run that is ended leaves no half."""
    with held(file.parent / "locks", float("inf"), f"waiting, as the same is made already: {doing}", int(file.stem[:7], 16)):
        now(doing)
        yield
        os.utime(file)
    with contextlib.suppress(OSError):
        for old in sorted(file.parent.glob("*.json"), key=os.path.getmtime)[:-ANSWERS_KEPT]:
            old.unlink()


def pinned(tree: Path) -> bool:
    """Whether the program is there. No other run removes it from here on: a folder isn't moved while a file in it is open."""
    with contextlib.suppress(OSError):
        if tree not in pins:
            pins[tree] = open(tree / "engine" / "Cargo.toml", "rb")
        return True
    return False


def tests_built(build: count.Side, names: list[str], features: list[str], to: Path) -> None:
    now("building the tests")
    said = cargo(build, "test", "--no-run", "--message-format=json-render-diagnostics", *(arg for name in names for arg in ("--test", name)), *features)
    to.mkdir(exist_ok=True)
    for line in map(json.loads, said.splitlines()):
        if line.get("executable") and "test" in line["target"]["kind"]:
            half = Path(shutil.copy(line["executable"], to / f"{line['target']['name']}.{os.getpid()}"))
            if str(build.tree / "engine").encode() in half.read_bytes():
                print(f"test {half.stem} reads files where it was built, where another tree may be by now: have it read from the folder it runs in")
            half.replace(half.with_suffix(".exe"))


def program(which: str, features: list[str], names: list[str] = ()) -> count.Side:
    """The programs of a side and the tests named, laid out as where they were built: `count` reads its lines and what was
    generated there."""
    of = hashed(TREE[which], features)
    kept = count.Side("tree", PROGRAMS / of, PROGRAMS / of / "target")
    made_in, tests = Path("target", "solve"), kept.tree / "tests"

    def lacks() -> list[str]:
        return [name for name in names if not (tests / f"{name}.exe").is_file()]

    if not pinned(kept.tree) or lacks():
        with held(LOCKS, float("inf"), "waiting for the same program from another copy", MAKING + int(of[:7], 16)):
            if not pinned(kept.tree) or lacks():
                with building(TREE[which], features) as build:
                    if pinned(kept.tree):
                        tests_built(build, lacks(), features, tests)
                        return kept
                    now(f"building {which}")
                    start = time.time()
                    said = map(json.loads, cargo(build, "build", "--bin", "phrololab", "--message-format=json-render-diagnostics", *features).splitlines())
                    generated = next(Path(line["out_dir"]) for line in said if line["reason"] == "build-script-executed" and "phrololab" in line["package_id"])
                    counter = count.built(build, *features, env=count.BUILT_WITH | build_with)
                    with count.whole(kept.tree) as made:
                        (made / made_in / "examples").mkdir(parents=True)
                        shutil.copyfile(build.target / "solve" / solves.EXE, made / made_in / solves.EXE)
                        for file in (counter, *([] if "none" in build_with.values() else [counter.with_suffix(".pdb")])):
                            shutil.copyfile(file, made / made_in / "examples" / file.name)
                        shutil.copytree(generated, made / made_in / "build" / generated.parent.name / "out")
                        for folder in ("engine", "data"):
                            shutil.copytree(TREE[which] / folder, made / folder)
                    pinned(kept.tree)
                    print(f"{which}: built in {time.time() - start:.0f} s in {build.tree.parent.name}", flush=True)
                    if lacks():
                        tests_built(build, lacks(), features, tests)
                    removed(PROGRAMS, PROGRAMS_KEPT)
    os.utime(kept.tree)
    return kept


def answers_of(which: str, states: list[str], teams: list[int]) -> dict:
    """By state and team, its solve and its pick, each with its key. None of a team that has no Matrix for the state."""
    found = {}
    for state in states:
        path = solves.OUT[which] / f"{state}.json"
        file = json.loads(path.read_text(encoding="utf-8")) if path.is_file() else {"solves": [], "picks": []}
        rows = {solve[0][1:].split("|")[0]: [solve, pick] for solve, pick in zip(file["solves"], file["picks"], strict=True)}
        found[state] = {str(team): rows.get(str(team)) for team in teams}
    return found


def has_error(answer: list | None) -> bool:
    return answer is not None and any(len(row) > 8 and row[8] for row in answer[0][1][2])


@contextlib.contextmanager
def known_of(side: count.Side, doing: str):
    """What runs have kept of a program, asked as solves.py asks it now. It is written again where it was changed."""
    of = hashlib.sha256(side.tree.name.encode() + Path(solves.__file__).read_bytes()).hexdigest()[:16]
    kept = ANSWERS / f"{of}.json"
    with made_once(kept, doing):
        was = kept.read_text(encoding="utf-8") if kept.is_file() else '{"cpu": {}, "answers": {}, "whys": {}}'
        known = json.loads(was)
        yield known
        if (has := json.dumps(known)) != was:
            half = kept.with_suffix(".half")
            half.write_text(has, encoding="utf-8")
            half.replace(kept)


def whys(side: count.Side, which: str, requests: list[str]) -> list[str | None]:
    names = [hashlib.sha256(request.encode()).hexdigest()[:16] for request in requests]
    with known_of(side, f"trying rotations of {which}") as known:
        lacks = [at for at, name in enumerate(names) if name not in known["whys"]]
        known["whys"] |= zip([names[at] for at in lacks], solves.whys(which, [requests[at] for at in lacks]) if lacks else [])
        return [known["whys"][name] for name in names]


def solved(which: str, side: count.Side, states: list[str], features: list[str], teams: list[int] | None, said: str) -> None:
    """Solves what no run has of this program. A team with an error is never kept, so what it says of it is said each time."""
    built, cat = side.target / "solve" / solves.EXE, solves.catalog_json(which)
    every = range(len(cat["teams"]))
    states = sorted(states or [f"{cost}{end}" for cost in solves.costs_of(cat, states) for end in ("", "_mx")])
    places = [at for at in (every if teams is None else teams) if at in every]
    asked = json.dumps([states, places])
    with known_of(side, f"solving {which}") as known:
        found = {state: dict(known["answers"].get(state, {})) for state in states}
        lacks = [at for at in places if any(str(at) not in found[state] for state in states)]
        if lacks:
            states_lacked = [state for state in states if any(str(at) not in found[state] for at in lacks)]
            solves.solved(built, which, states_lacked, features, None if len(lacks) == len(every) else lacks, said)
            if (states_lacked, lacks) == (states, places):
                known["cpu"][asked] = solves.run_of(which)["cpu"]
            for state, new in answers_of(which, states_lacked, lacks).items():
                found[state] |= new
                known["answers"][state] = {at: answer for at, answer in found[state].items() if not has_error(answer)}
    if len(lacks) < len(places):
        print(f"{which}: {len(places) - len(lacks)} of {len(places)} teams of these sources were solved before")
    shutil.rmtree(solves.OUT[which], ignore_errors=True)
    solves.OUT[which].mkdir(parents=True)
    for state, of in found.items():
        rows = [of[str(at)] for at in places if of[str(at)]]
        if rows:
            (solves.OUT[which] / f"{state}.json").write_text(json.dumps({"picks": [pick for _, pick in rows], "solves": [solve for solve, _ in rows]}), encoding="utf-8")
    solves.noted(which, known["cpu"].get(asked, math.nan), 0, ",".join(sorted(solves.features_of(TREE[which], features))), teams, said)
    note = solves.SCRATCH / f"{which}.json"
    note.write_text(json.dumps({**json.loads(note.read_text()), "with": features}))


def noted(which: str) -> dict:
    path = solves.SCRATCH / f"{which}.json"
    return json.loads(path.read_text()) if path.is_file() else {}


def applied(patch: Path, tree: Path) -> None:
    done = subprocess.run(["git", "apply", "--include=engine/*", "--include=data/*", "--whitespace=nowarn", str(patch.resolve())], cwd=tree,
                          env={**os.environ, "GIT_CEILING_DIRECTORIES": str(tree.parent)}, stderr=subprocess.PIPE, encoding="utf-8")
    if done.returncode:
        sys.exit(f"{patch} does not apply to the step before it:\n{done.stderr[-2000:]}")


def tests(side: count.Side, names: list[str], only: str) -> bool:
    good, generated = True, next((side.target / "solve" / "build").glob("phrololab-*/out"))
    for exe in [side.tree / "tests" / f"{name}.exe" for name in names]:
        with contextlib.ExitStack() as kept:
            while (gb := FOR_A_TEST.get(exe.stem)) and not kept.enter_context(room(gb)):
                if phase[0] != "waiting for memory":
                    now("waiting for memory")
                time.sleep(0.5)
            now(f"testing {exe.stem}")
            done = subprocess.run([str(exe), *([only] if only else [])], cwd=TREE["work"] / "engine", env={**os.environ, "OUT_DIR": str(generated)},
                                  stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        lines = done.stdout.decode("utf-8", "replace").splitlines()
        print(f"test {exe.stem}: {next((line.removeprefix('test result: ') for line in reversed(lines) if line.startswith('test result: ')), f'ended with {done.returncode}')}")
        if done.returncode:
            good = False
            (OWN / f"test_{exe.stem}.txt").write_text("\n".join(lines), encoding="utf-8")
            first = lines.index("failures:") if "failures:" in lines else max(0, len(lines) - 12)
            print("\n".join(f"  {line[:300]}" for line in lines[first:first + 24]) + f"\n  all of it: {OWN / f'test_{exe.stem}.txt'}")
    return good


def reached(sides: dict[str, count.Side], teams: list[int] | None) -> str:
    """The teams that come from other sources than before, told by the programs themselves, and those of them not solved."""
    keys = {}
    for which, side in sides.items():
        exe = side.target / "solve" / "examples" / "count.exe"
        said = count.ran([str(exe), "keys"], "what each team comes from").stdout.decode().split()
        keys[which] = {team: (at, name, said[at]) for team, (at, name) in count.teams_of(exe).items()}
    was, has = keys["base"], keys["work"]
    other = {at: name for team, (at, name, key) in has.items() if was.get(team, (0, "", ""))[2] != key}
    left = [at for at in other if teams is not None and at not in teams]
    said = f"the change can reach {len(other)} of {len(has)} teams"
    if left:
        said += f", and {len(left)} of them are NOT among those to solve: " + "; ".join(f"{at} {other[at]}" for at in left[:4]) + "; ..." * (len(left) > 4)
    gone = len(was.keys() - has.keys())
    return said + (f"\n{gone} teams are only in the before" if gone else "")


def differing(was: dict[str, bytes], has: dict[str, bytes]) -> list[str]:
    return sorted(name for name in was.keys() | has.keys() if was.get(name) != has.get(name) and not name.startswith(("engine/tests/", "engine/examples/")))


def declared(text: str) -> set[str]:
    """What stands at the top of a file of gear, and each line of its lists by itself."""
    items, listing = [], False
    for line in text.splitlines():
        if line[:1].strip() and not line.startswith(("}", ")", "]", "//")):
            listing = line.startswith(("loaded!", "echoes!"))
            items.append(line)
        elif items and listing and line[:1] == " ":
            items.append(line.strip())
        elif items:
            items[-1] += f"\n{line}"
    return {item for item in items if not item.startswith(("use ", "loaded!", "echoes!"))}


def things_of(name: str, was: dict, has: dict, loadouts: list[dict]) -> set[str] | None:
    """Whose teams the change of a file can move, by name: None where the file is for everybody."""
    folder, file = name.rsplit("/", 1)
    texts = [of.get(name, b"").decode("utf-8", "replace") for of in (was, has)]
    resonators = {loadout["resonator"]["id"]: loadout["resonator"]["name"] for loadout in loadouts}
    by_loadout = {loadout["id"]: loadout["resonator"]["name"] for loadout in loadouts}
    pieces = {}
    for loadout in loadouts:
        pieces |= {rank["id"]: weapon["name"] for weapon in loadout["weapons"] for rank in weapon["ranks"]}
        pieces |= {piece["id"]: re.sub(r" \dpc$", "", piece["name"]) for each in loadout["sets"] for piece in (each["mainslot"], *each["sonatas"]) if piece["id"]}

    def of_kits(text: str) -> set[str]:
        return {by_loadout[int(at)] for at in re.findall(r"\bid: (\d+),", text) if int(at) in by_loadout}

    if re.match(r"engine/src/resonators/\w+/", name):
        return of_kits(texts[0]) | of_kits(texts[1]) or None
    if name in ("data/gear/weapons.json", "data/gear/echoes.json", "data/gear/sonatas.json", "data/resonators.json"):
        entries = [json.loads(text or "{}") for text in texts]
        ids = [int(at) for at in entries[0].keys() | entries[1].keys() if entries[0].get(at) != entries[1].get(at)]
        known = resonators if name == "data/resonators.json" else pieces
        return {known[at] for at in ids if at in known}
    if name.startswith("data/") and file.removesuffix(".json").isdigit():
        at = file.removesuffix(".json")
        kits = (text.decode("utf-8", "replace") for path, text in has.items() if path.startswith("engine/src/resonators/") and re.search(rb"\D%s\D" % at.encode(), text))
        return set().union(*map(of_kits, kits)) | ({resonators[int(at)]} if int(at) in resonators else set())
    if folder in ("engine/src/weapons", "engine/src/echoes") and file not in ("mod.rs", "shared.rs", "echo.rs", "mainstats.rs", "substats.rs"):
        was_items, items = (declared(text) for text in texts)
        other, found = was_items ^ items, set()
        while True:
            # what names something that changed has changed too
            words = {re.match(r"(?:pub(?:\(\w+\))? )?(?:(?:static|const|fn|unsafe|macro_rules!) )*(\w+)", item)[1] for item in other if re.match(r"\w", item)}
            words |= {word for item in other for word in re.findall(r"^\w+ \[(\w+)\]", item)}
            more = {item for item in (was_items | items) - other if words & set(re.findall(r"\w+", item))}
            if not more:
                break
            other |= more
        for item in other:
            found |= {pieces[int(at)] for at in re.findall(r"= (?:weapon|echo|echo_with|sonata)\(.*?\b(\d+)\b", item) if int(at) in pieces}
        return found or None
    return None


def last_catalog() -> dict | None:
    """What the last program built anywhere that answers has, for what is asked before this tree's own is there. Another copy's may panic."""
    with tempfile.TemporaryDirectory() as made:
        (Path(made) / "catalog").write_text('{"catalog":true}\n')
        for exe in sorted(PROGRAMS.glob(f"*/target/solve/{solves.EXE}"), key=os.path.getmtime, reverse=True):
            with contextlib.suppress(OSError, ValueError, subprocess.CalledProcessError):
                return json.loads(subprocess.run([str(exe), "solve", str(Path(made) / "catalog")], capture_output=True, check=True).stdout)
    return None


def spelled(args: argparse.Namespace) -> None:
    """Ends here, and not after the builds, where a name of --teams or --states is nobody's. One that a patch may bring is let by."""
    if cat := last_catalog():
        solves.costs_of(cat, solves.states_asked(args.states))
        try:
            solves.chosen(args.teams, [cat])
        except SystemExit:
            own = b"".join(text for name, text in count.sources(None).items() if name.startswith(("engine/src/", "data/gear/"))).decode("utf-8", "replace").lower()
            if not args.patch and not all(word.strip().lower() in own for part in args.teams.split(",") for word in part.split("+")):
                raise


def touched(args: argparse.Namespace) -> str:
    """What the files that differ say of whose teams can move, and what to ask for."""
    was = files_of(TREE["base"]) if args.base == "kept" else count.sources(None if args.base == "tree" else args.base)
    if args.patch:
        with tempfile.TemporaryDirectory() as made:
            count.put(Path(made), was)
            for patch in args.patch:
                applied(patch, Path(made))
            has = files_of(Path(made))
    else:
        has = count.sources(None)
    # git may have kept a file with other ends of its lines than it is checked out with
    was, has = ({name: text.replace(b"\r\n", b"\n") for name, text in of.items()} for of in (was, has))
    names, before = differing(was, has), f"{args.base} -> {', '.join(patch.stem for patch in args.patch) if args.patch else 'the tree'}"
    if not names:
        return f"{before}: nothing of engine/ or data/ differs that a solve comes from"
    cat = last_catalog()
    if not cat:
        return f"{before}: {len(names)} files differ. Whose teams they are is known once a program was built: `run` with names of your own first"

    def teams(of: str) -> int:
        return len(solves.chosen(of, [cat]) or cat["teams"])

    has_team = {member[0] for team in cat["teams"] for member in team["members"]}
    known = set().union(*(solves.things(loadout) for loadout in cat["loadouts"] if loadout["id"] in has_team))
    lines, found, everybody = [], set(), []
    for name in names:
        of = things_of(name, was, has, cat["loadouts"])
        if of is None:
            everybody.append(name)
        else:
            of &= known
            found |= of
            lines.append(f"  {name}: " + (f"{', '.join(sorted(of))} ({teams(','.join(of))} teams)" if of else "no team has it"))
    lines += [f"  {name}: cannot be told from the file, it may reach everybody" for name in everybody[:12]]
    lines += [f"  ... and {len(everybody) - 12} more that may reach everybody"] * (len(everybody) > 12)
    asked = ",".join([*sorted(found), *["sample"] * bool(everybody)])
    if asked and teams(asked) > len(cat["teams"]) / 4:
        lines += [f"  together they are {teams(asked)} teams, so a sample does in between, or those of the kit that a step is about"]
        asked = "sample"
    lines += [f'in between: --teams "{asked}" --states default   ({teams(asked)} of {len(cat["teams"])} teams)'] if asked else ["no team can move"]
    lines += ["to land it, or as its last step: --teams all --states four"] if "sample" in asked else []
    return "\n".join([f"{before}: {len(names)} files differ", *lines])


def counted(sides: dict[str, count.Side], every: int | None, to: Path) -> None:
    now("counting")
    count.SCRATCH.mkdir(parents=True, exist_ok=True)
    count.COUNTS, count.made_once = COUNTS, made_once
    count.ready()
    plans = json.loads((OWN / "plans.json").read_text()) if (OWN / "plans.json").is_file() else {}
    with open(to, "w", encoding="utf-8", newline="\n") as file, contextlib.redirect_stdout(file):
        count.report({which: (side, side.target / "solve" / "examples" / "count.exe") for which, side in sides.items()}, plans, every, 1, False, 40)
    (OWN / "plans.json").write_text(json.dumps(plans))
    lines = to.read_text(encoding="utf-8").splitlines()
    files = lines.index("by file")
    print("\n".join(["count: " + lines[0], *lines[1:files], *(line for line in lines[files + 2:files + 5] if not re.match(r" *[+-]0\.0 ", line))]))


def step(name: str, args: argparse.Namespace, states: list[str], before: dict) -> bool:
    features, good, names = args.with_features, True, args.test.split(",") if args.test else []
    # a kept side has the features it was measured with. it comes after the work, which may have waited until it was removed
    work = program("work", features, names)
    sides = {"base": program("base", before.get("with", [])), "work": work}
    for which, side in sides.items():
        shutil.copy(side.target / "solve" / solves.EXE, TREE[which] / solves.EXE)
    catalogs = [solves.catalog_json(which) for which in sides]
    teams = solves.chosen(args.teams, catalogs)
    print(solves.covers(teams, args.teams, len(catalogs[1]["teams"]), states).replace("solved:", "to solve:", 1).replace("NOT solved", "NOT to be solved"))
    print(reached(sides, teams), flush=True)
    if names:
        good = tests(sides["work"], names, "")
    solved("base", sides["base"], states, before.get("with", []), teams, args.teams)
    solved("work", sides["work"], states, features, teams, args.teams)
    (solves.SCRATCH / "catalog.json").unlink(missing_ok=True)
    full, rotations = OWN / f"solves_{name}.txt", solves.turned(solves.states_of("base"), lambda which, requests: whys(sides[which], which, requests))
    now("comparing")
    with open(full, "w", encoding="utf-8", newline="\n") as file, contextlib.redirect_stdout(file):
        solves.report(solves.states_of("base"), 1000, 0, rotations)
    solves.report(solves.states_of("base"), 0, 3, rotations)
    print(f"  all that moved: {full}")
    if args.count:
        counted(sides, args.every, OWN / f"count_{name}.txt")
        print(f"  by file and line: {OWN / f'count_{name}.txt'}")
    return good


def run(args: argparse.Namespace) -> bool:
    states = solves.states_asked(args.states)
    before = noted("base")
    solves.SCRATCH.mkdir(parents=True, exist_ok=True)
    if args.base == "kept":
        solves.run_of("base")
    elif args.base == "tree":
        laid("base", count.sources(None))
    else:
        laid("base", count.sources(args.base))
    good, steps = True, args.patch or [None]
    for at, patch in enumerate(steps, 1):
        name = f"{at}_{patch.stem}" if patch else "tree"
        print(f"{'' if at == 1 else '\n'}== {args.base if at == 1 else steps[at - 2].stem} -> {patch or 'the tree'}{' '.join(['', *args.with_features])}", flush=True)
        if patch:
            laid("work", files_of(TREE["base"]))
            applied(patch, TREE["work"])
        else:
            laid("work", count.sources(None))
        good &= step(name, args, states, before if args.base == "kept" else {**before, "with": []})
        if args.keep or at < len(steps):
            solves.keep()
            before = {**noted("base"), "with": args.with_features}
            (solves.SCRATCH / "base.json").write_text(json.dumps(before))
            args.base = "kept"
        timed()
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
                    laid("work", count.sources(None))
                    names = args.of[0].split(",")
                    good = tests(program("work", args.with_features, names), names, " ".join(args.of[1:]))
                    timed()
                else:
                    print("build: " + ("the optimized one" if build_with is OPTIMIZED else "the fast one, whose cpu times say nothing of the engine's speed"))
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


def limited(asked: list[str]) -> None:
    told = dict(part.split("=", 1) for part in asked if "=" in part)
    if len(told) != len(asked) or not told.keys() <= {"slots", "memory"} or not all(text.isdigit() for text in told.values()) or told.get("slots") == "0":
        sys.exit("limits [slots=<build folders, 1 or more>] [memory=<GB>]")
    if told:
        SCRATCH.mkdir(parents=True, exist_ok=True)
        half = LIMITS.with_suffix(f".{os.getpid()}")
        half.write_text(json.dumps({**limits(), **{name: int(text) for name, text in told.items()}}), encoding="utf-8")
        half.replace(LIMITS)
    build = []
    for path in sorted(SCRATCH.glob("slot_*")):
        with held(LOCKS, 0, at=int(path.name.removeprefix("slot_"))) as got:
            build += [] if got else [path.name]
    of = limits()
    print(f"{of['slots']} build folders, {of['memory']} GB of memory kept for a build, {memory_left():.1f} left. {len(build)} build now{': ' * bool(build)}{', '.join(build)}")


def clean(shared: bool) -> None:
    builds = sorted(SCRATCH.glob("slot_*")) if shared else []
    with contextlib.ExitStack() as locks:
        for lock, at in [(LOCKS, int(build.name.removeprefix("slot_"))) for build in builds] if shared else [(RUNNING, 0)]:
            if not locks.enter_context(held(lock, 0, at=at)):
                sys.exit("a build or a run is using it: python tools/measure.py stop")
        gone = [*builds, PROGRAMS, ANSWERS, COUNTS] if shared else [OWN, solves.SCRATCH, count.SCRATCH]
    for folder in gone:
        shutil.rmtree(folder, ignore_errors=True)
        print(f"{'deleted' if not folder.exists() else 'not all deleted:'} {folder}")


def main() -> None:
    global slots, build_with
    sys.stdout.reconfigure(encoding="utf-8")
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("command", choices=("touched", "run", "test", "wait", "stop", "go", "limits", "clean"))
    parser.add_argument("of", nargs="*")
    parser.add_argument("--base", default="HEAD")
    parser.add_argument("--patch", type=Path, nargs="+")
    parser.add_argument("--keep", action="store_true")
    parser.add_argument("--test")
    parser.add_argument("--count", action="store_true")
    parser.add_argument("--optimized", action="store_true")
    parser.add_argument("--every", type=int)
    parser.add_argument("--teams")
    parser.add_argument("--states")
    parser.add_argument("--features")
    parser.add_argument("--no-default-features", action="store_true")
    parser.add_argument("--cores", default="")
    parser.add_argument("--slots", type=int, default=slots)
    parser.add_argument("--all", action="store_true")
    parser.add_argument("--shared", action="store_true")
    args = parser.parse_intermixed_args()
    if not 0 <= args.slots <= REMOVAL:
        parser.error("--slots: 1 or more")
    slots = args.slots
    args.with_features = ["--no-default-features"] * args.no_default_features + (["--features", args.features] if args.features else [])
    if args.command == "touched":
        print(touched(args))
    elif args.command in ("run", "test"):
        build_with = OPTIMIZED if args.count or args.optimized else FAST
    if args.command == "run":
        if why := solves.unnamed(args.teams, args.states):
            sys.exit(f"{why}\n{touched(args)}")
        spelled(args)
        running(args)
    elif args.command == "test":
        if not args.of:
            parser.error("test <files of engine/tests, a comma between> [name]")
        running(args)
    elif args.command == "wait":
        wait(float(args.of[0]) if args.of else WAIT)
    elif args.command == "stop":
        stop(args.all)
    elif args.command == "limits":
        limited(args.of)
    elif args.command == "go":
        for mark in STOPS[:1 + args.all]:
            mark.unlink(missing_ok=True)
        print(f"every copy is stopped still, by {STOPS[1]}: `go --all`" if stopped() else "runs start again")
    else:
        clean(args.shared)


if __name__ == "__main__":
    main()
