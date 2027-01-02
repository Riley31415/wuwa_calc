"""What a change to the engine costs in instructions: a slice of the teams solved before and after under
DynamoRIO, and the two held against each other by source line. For a speed difference too small to be timed
(docs/engine/speed.md # counted); what a change moves in the answers is tools/solves.py's to say.

    python tools/count.py base             # before the change: the tree as it is, copied (`diff` builds and counts it)
    python tools/count.py base <commit>    # or a commit, `HEAD` where the change is already made
    python tools/count.py diff [--top 20]  # after: both sides built and counted, then the totals, the files and the lines that moved most
    python tools/count.py diff <commit>    # a commit against the before, in place of the tree
    python tools/count.py diff --teams     # by team too: a process for each, so both sides are counted once more
    python tools/count.py diff --every 10  # every 10th team, in place of every 25th and one for each loadout those leave out
    python tools/count.py diff --split 1   # one process a side, not 8: slower, for a total without repeated starts
    python tools/count.py diff --cores 4-7  # on those processors alone, its builds too (default: those it is started on)
    python tools/count.py diff --requests <file>  # what a page asks in place of the teams' solves: a request a line
                                           # (docs/engine/pages.md), dealt out over the processes
    python tools/count.py diff --keep      # then the tree it counted is the before of the next change, with no `base` in between
    python tools/count.py diff --to <file> # what it prints goes to the file too
    python tools/count.py keep             # the same as --keep, afterwards
    python tools/count.py clean            # deletes the copies, their builds and every count

A side's count is kept until its program or the slice changes, so the next `diff` counts one side. Nothing is built that
did not change: each side has a target folder of its own, and both are built at once. Two counts of one program are the
same to the instruction. Each process repeats the start of the program (the team list, the gear), so totals grow with --split
while the difference stays: --split 1 is the one to quote a share by. A line is counted where it was written, also
where it was inlined; a base line is found again in the tree by git's diff, and one that is only on one side is marked.
Which teams it counts is always its own sample, whatever a measure solves (`measure.py run --teams`): a total is only to be held
against another of the same teams, so the sample is not narrowed to what a change can move. --every N is another sample.
It counts work, not time: the program and what copies memory for it, without what the system does, and with an allocator
that costs next to nothing (tools/count/driver.rs). It runs on the processors it is started on, and leaves nothing running.

It needs Windows and the installed Rust. Once, it fetches DynamoRIO, whose hash it checks and of which it keeps the files a
count needs, and builds the counter and the reader of tools/count/. All it makes is outside the repo, in
%TEMP%/phrololab_count: a folder for each copy of the repo it is run from, and `tools`, which they share and `clean` leaves."""
import argparse
import contextlib
import ctypes
import hashlib
import io
import json
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import time
import zipfile
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from typing import NamedTuple

from solves import EVERY, ROOT, SCRATCH as SOLVES, Both, sliced, trimmed

SCRATCH = Path(tempfile.gettempdir()) / "phrololab_count" / SOLVES.name
SIDES, OUT, COUNTS = SCRATCH / "sides.json", SCRATCH / "out", SCRATCH / "counts"
# An example is built with the crate and asks it through what is public, so neither side needs the engine changed.
DRIVER = "engine/examples/count.rs"
OWN = ROOT / "tools" / "count"
MADE_OF = hashlib.sha256(b"".join((OWN / name).read_bytes() for name in ("client.rs", "lines.rs", "Cargo.toml", "Cargo.lock"))).hexdigest()[:12]
DYNAMO = "DynamoRIO-Windows-11.92.20811"
DYNAMO_FROM = f"https://github.com/DynamoRIO/dynamorio/releases/download/cronbuild-11.92.20811/{DYNAMO}.zip"
DYNAMO_HASH = "f98be1063031ce6cd5d4d6b601bae6a6c979b93260513b007f9a12bac6a0e47b"
DYNAMO_FILES = ("License.txt", "bin64/drrun.exe", "bin64/drconfiglib.dll", "bin64/drinjectlib.dll", "lib64/drpreinject.dll",
                "lib64/release/dynamorio.dll", *(f"ext/lib64/release/{name}.dll" for name in ("drmgr", "drreg", "drx", "drwrap")))
SHARED = SCRATCH.parent / "tools"
RUNNER, TOOLS = SHARED / DYNAMO, SHARED / MADE_OF
STATES = "default,default_mx,s6r5,s6r5_mx"
SPLIT = 8
BUILT_WITH = {**os.environ, "CARGO_PROFILE_SOLVE_DEBUG": "line-tables-only", "CARGO_PROFILE_SOLVE_STRIP": "none", "RUSTFLAGS": "-C target-cpu=x86-64-v3"}
requests = ""


class Side(NamedTuple):
    """What a program was built from: the name of the folder that held its tree then, and where the two are now."""
    slot: str
    tree: Path
    target: Path


def side_of(slot: str) -> Side:
    return Side(slot, SCRATCH / slot, SCRATCH / f"target_{slot}")


def ran(args: list, what: str, **more) -> subprocess.CompletedProcess:
    done = subprocess.run(args, stdout=subprocess.PIPE, stderr=subprocess.PIPE, **more)
    if done.returncode:
        said = (done.stderr or done.stdout).decode("utf-8", "replace").replace("\0", "")
        sys.exit(f"{what}:\n{said[-4000:]}")
    return done


@contextlib.contextmanager
def whole(folder: Path):
    """A folder that is made beside its place and moved there at the end, as another count may be making it too."""
    folder.parent.mkdir(parents=True, exist_ok=True)
    made = Path(tempfile.mkdtemp(dir=folder.parent))
    try:
        yield made
        try:
            made.rename(folder)
        except OSError:
            if not folder.is_dir():
                raise
    finally:
        shutil.rmtree(made, ignore_errors=True)


def ready() -> None:
    if not RUNNER.is_dir():
        print(f"fetching {DYNAMO}", flush=True)
        with whole(RUNNER) as made:
            packed = made / "all.zip"
            ran(["curl", "-sSfL", "-o", str(packed), DYNAMO_FROM], "DynamoRIO was not fetched")
            with open(packed, "rb") as file:
                if (found := hashlib.file_digest(file, "sha256").hexdigest()) != DYNAMO_HASH:
                    sys.exit(f"{DYNAMO_FROM} is not the file it was: its sha256 is {found}")
            with zipfile.ZipFile(packed) as files:
                for name in DYNAMO_FILES:
                    (made / name).parent.mkdir(parents=True, exist_ok=True)
                    (made / name).write_bytes(files.read(f"{DYNAMO}/{name}"))
            packed.unlink()
    if not TOOLS.is_dir():
        print("building the counter and its reader", flush=True)
        with whole(TOOLS) as made:
            ran(["rustc", "--edition", "2024", "--crate-type", "cdylib", "-O", "-C", "panic=abort", "-C", "link-args=/NOENTRY /NODEFAULTLIB",
                 "-o", str(made / "client.dll"), str(OWN / "client.rs")], "the counter: not built", cwd=made)
            ran(["cargo", "build", "--locked", "--release", "--manifest-path", str(OWN / "Cargo.toml"), "--target-dir", str(made / "target")],
                "its reader: not built", cwd=ROOT)
            (made / "target" / "release" / "lines.exe").rename(made / "lines.exe")
            shutil.rmtree(made / "target")


def processors(only: str = "") -> int:
    """How many this process has, and with it all it starts: those of `only` alone from here on, where it names some."""
    windows, own = ctypes.windll.kernel32, ctypes.c_void_p(-1)
    if only:
        ends = [part.split("-") for part in only.split(",")]
        mask = sum(1 << at for at in {at for end in ends for at in range(int(end[0]), int(end[-1]) + 1)})
        if not windows.SetProcessAffinityMask(own, ctypes.c_size_t(mask)):
            sys.exit(f"--cores {only}: {ctypes.WinError()}")
    may, there = ctypes.c_size_t(), ctypes.c_size_t()
    windows.GetProcessAffinityMask(own, ctypes.byref(may), ctypes.byref(there))
    return may.value.bit_count()


def sources(commit: str | None) -> dict[str, bytes]:
    if commit:
        packed = ran(["git", "-C", str(ROOT), "archive", commit, "engine", "data"], commit).stdout
        with tarfile.open(fileobj=io.BytesIO(packed)) as tar:
            return {entry.name: tar.extractfile(entry).read() for entry in tar if entry.isfile()}
    paths = [ROOT / "data", *(path for path in (ROOT / "engine").iterdir() if path.name != "target")]
    files = [file for path in paths for file in (path.rglob("*") if path.is_dir() else [path]) if file.is_file()]
    return {file.relative_to(ROOT).as_posix(): file.read_bytes() for file in files}


def written(file: Path, text: bytes) -> None:
    if not file.is_file() or file.read_bytes() != text:
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_bytes(text)


def put(tree: Path, files: dict[str, bytes]) -> None:
    """Not solves.py's copy, which makes every file new: only what differs is written, so cargo builds nothing else, and
    it is written now, so cargo sees it whatever time the commit has."""
    for file in [path for path in tree.rglob("*") if path.is_file()]:
        if file != tree / DRIVER and file.relative_to(tree).as_posix() not in files:
            file.unlink()
    for name, text in files.items():
        written(tree / name, text)


def built(side: Side, *features: str, env: dict[str, str] = BUILT_WITH) -> Path:
    if side.target.is_relative_to(SCRATCH):
        trimmed(side.target)
    written(side.tree / DRIVER, (OWN / "driver.rs").read_bytes())
    # Loaded at one address, as a little of what runs goes by it
    ran(["cargo", "rustc", "--locked", "--profile", "solve", "--example", "count", "--manifest-path", str(side.tree / "engine" / "Cargo.toml"),
         "--target-dir", str(side.target), *features, "--", "-C", "link-arg=/DYNAMICBASE:NO"], f"{side.slot}: not built", env=env, cwd=ROOT)
    return side.target / "solve" / "examples" / "count.exe"


def sides() -> dict:
    return json.loads(SIDES.read_text()) if SIDES.is_file() else {}


def named(commit: str | None) -> str:
    return ran(["git", "-C", str(ROOT), "rev-parse", "--short", commit], commit).stdout.decode().strip() if commit else "the tree"


def base(commit: str | None) -> None:
    slot = sides().get("base", {}).get("slot", "a")
    put(SCRATCH / slot, sources(commit))
    SIDES.write_text(json.dumps({"base": {"slot": slot, "of": named(commit)}}))
    print(f"base: {named(commit)}, copied. `diff` builds and counts it")


def keep() -> None:
    now = sides()
    if "work" not in now:
        sys.exit("nothing to keep yet: python tools/count.py diff")
    SIDES.write_text(json.dumps({"base": now["work"], "plans": now["plans"]}))
    print("kept: the next diff is against this tree")


def teams_of(program: Path) -> dict[str, tuple[int, str]]:
    """By its loadouts, as a team's place may differ between the sides. Of a file of requests, each line."""
    if requests:
        return {line: (at, f"request {at}") for at, line in enumerate(Path(requests).read_text(encoding="utf-8").splitlines())}
    rows = [line.split("\t") for line in ran([str(program)], "the teams").stdout.decode().splitlines()]
    return {",".join(row[::2]): (at, " / ".join(row[1::2])) for at, row in enumerate(rows)}


def slice_of(teams: list[str], every: int | None) -> list[str]:
    return [teams[at] for at in sliced([set(team.replace("m", "").split(",")) for team in teams], every or EVERY, not every)]


def planned(program: Path, teams: dict, picked: list[str], split: int) -> list[list[str]]:
    """The slice in `split` parts that take as long, by how long each team takes with nothing counting."""
    if split >= len(picked):
        return [[team] for team in picked]
    # what a team costs goes by those solved before it, so one process has them in an order that is the same every time
    if requests or split == 1:
        return [picked[at::split] for at in range(split)]
    said = ran([str(program), "time", STATES, *(str(teams[team][0]) for team in picked)], "the teams' times").stdout.decode()
    took = {int(at): float(seconds) for at, seconds in map(str.split, said.splitlines())}
    parts = [[0.0, []] for _ in range(split)]
    for team in sorted(picked, key=lambda team: -took[teams[team][0]]):
        least = min(parts, key=lambda part: part[0])
        least[0] += took[teams[team][0]]
        least[1].append(team)
    return [part for _, part in parts]


def short(path: str, slot: str) -> str:
    path = re.sub(r".*/(?=\w:/)", "", path.replace("\\", "/"))
    for mark, start in ((f"/{slot}/engine/", "engine/"), ("/library/", "library/"), ("/rust/deps/", "deps/")):
        if mark in path:
            return start + path.split(mark)[-1]
    made = re.search(r"/build/phrololab-\w+/out/(.*)", path)
    return f"out/{made[1]}" if made else "/".join(path.rsplit("/", 4)[-4:])


def lines_of(file: Path, slot: str) -> Counter:
    found, at, known = Counter(), "", {}
    for line in file.read_text(encoding="utf-8", errors="replace").splitlines():
        if line[0].isdigit():
            number, count = line.split()
            found[at, int(number)] += int(count)
        elif line.startswith("fl="):
            at = known.setdefault(line, short(line[3:], slot))
    return found


@contextlib.contextmanager
def made_once(file: Path, doing: str):
    """measure.py puts its own here, as its counts are for every copy."""
    file.parent.mkdir(parents=True, exist_ok=True)
    yield


def counted(programs: dict[str, tuple[Side, Path]], teams: dict[str, dict], parts: list[list[str]]) -> dict[str, dict]:
    shutil.rmtree(OUT, ignore_errors=True)
    OUT.mkdir(parents=True)
    if requests:
        shutil.copyfile(requests, OUT / "requests")
    asked = ["ask", str(OUT / "requests")] if requests else ["solve", STATES]

    def count(side: str, at: int) -> None:
        program, of = programs[side][1], OUT / f"{side}{at}"
        done = ran([str(RUNNER / "bin64" / "drrun.exe"), "-quiet", "-disable_traces", "-c", str(TOOLS / "client.dll"), f"{of}.blocks", "--",
                    str(program), *asked, *(str(teams[side][team][0]) for team in parts[at])], "not counted", env={**os.environ, "DYNAMORIO_CONFIGDIR": str(OUT)})
        Path(f"{of}.answers").write_bytes(done.stdout)
        ran([str(TOOLS / "lines.exe"), str(program.with_suffix(".pdb")), program.name, f"{of}.blocks", f"{of}.lines"], "the lines were not read")
        Path(f"{of}.blocks").unlink()

    def count_of(side: str) -> dict:
        (slot, *_), program = programs[side]
        of = hashlib.sha256(json.dumps([hashlib.sha256(program.read_bytes()).hexdigest(), slot, MADE_OF, DYNAMO, STATES, parts, requests and "ask"]).encode())
        kept = COUNTS / f"{of.hexdigest()[:20]}.json"
        with made_once(kept, "counting"):
            if not kept.is_file():
                list(pool.map(count, [side] * len(parts), range(len(parts))))
                lines, by_part, answers = Counter(), [], {}
                for at in range(len(parts)):
                    own = lines_of(OUT / f"{side}{at}.lines", slot)
                    lines.update(own)
                    by_part.append(sum(own.values()))
                    for line in (OUT / f"{side}{at}.answers").read_text(encoding="utf-8").splitlines():
                        place, answer = line.split("\t", 1)
                        answers.setdefault(place, hashlib.sha256()).update(answer.encode())
                half = kept.with_suffix(".half")
                half.write_text(json.dumps({"lines": [[*key, count] for key, count in lines.items()], "parts": by_part,
                                            "answers": {place: of.hexdigest() for place, of in answers.items()}}))
                half.replace(kept)
            return json.loads(kept.read_text())

    with ThreadPoolExecutor(processors()) as pool, ThreadPoolExecutor(len(programs)) as both:
        counts = dict(zip(programs, both.map(count_of, programs)))
    shutil.rmtree(OUT)
    return counts


def moved_to(was: Path, now: Path) -> dict[int, int | None]:
    """Where the lines of the file before are in the file now, those that git finds changed or gone: None."""
    said = subprocess.run(["git", "diff", "--no-index", "--no-color", "--no-ext-diff", "-U0", str(was), str(now)], capture_output=True).stdout
    place, line, behind = {}, 1, 0
    for a, b, _, d in re.findall(rb"^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@", said, re.M):
        first, gone, new = int(a), int(b or 1), int(d or 1)
        first += gone == 0
        place.update((at, at + behind) for at in range(line, first))
        place.update((at, None) for at in range(first, first + gone))
        line, behind = first + gone, behind + new - gone
    total = len(was.read_bytes().splitlines()) + 1
    place.update((at, at + behind) for at in range(line, total + 1))
    return place


def source(side: Side, name: str) -> Path | None:
    if name.startswith("out/"):
        made = max((side.target / "solve" / "build").glob(f"phrololab-*/{name}"), key=os.path.getmtime, default=None)
        return made
    path = side.tree / name
    return path if path.is_file() else None


def by_line(slots: dict[str, Side], was: Counter, now: Counter) -> list[tuple[int, int, str]]:
    """Each line as (before, after, where and what it is)."""
    files = {name: [source(slot, name) for slot in slots.values()] for name in {name for name, _ in [*was, *now]}}
    place = {name: moved_to(*both) for name, both in files.items() if all(both) and both[0].read_bytes() != both[1].read_bytes()}
    rows = {}
    for (name, line), count in was.items():
        at = place[name].get(line) if name in place and line else line
        rows.setdefault((name, at, None) if at is not None else (name, None, line), [0, 0])[0] += count
    for (name, line), count in now.items():
        rows.setdefault((name, line, None), [0, 0])[1] += count
    texts = {}

    def said(name: str, at: int | None, old: int | None) -> str:
        path = files[name][at is not None]
        if path and path not in texts:
            texts[path] = path.read_text(encoding="utf-8", errors="replace").splitlines()
        line = at or old or 0
        text = texts[path][line - 1].strip() if path and 0 < line <= len(texts[path]) else ""
        only = "before only: " if at is None else "now only: " if name in place and line in new_lines[name] else ""
        return f"{name}:{line or '-'}  {only}{text[:110]}"

    new_lines = {name: set(range(1, len(files[name][1].read_bytes().splitlines()) + 1)) - set(to.values()) for name, to in place.items()}
    rows = sorted(((a, b, key) for key, (a, b) in rows.items() if a != b), key=lambda row: -abs(row[1] - row[0]))
    return [(a, b, said(*key)) for a, b, key in rows]


def table(title: str, rows: list[tuple[int, int, str]], top: int) -> None:
    print(f"{title}\n{'M':>10} {'before':>10} {'after':>10}")
    for was, now, said in sorted(rows, key=lambda row: -abs(row[1] - row[0]))[:top]:
        print(f"{(now - was) / 1e6:+10.1f} {was / 1e6:10.1f} {now / 1e6:10.1f}  {said}")


def share(was: int, now: int) -> str:
    return f"{(now - was) / 1e6:+,.1f}M ({100 * (now / was - 1):+.3f}%)"


def diff(commit: str | None, every: int | None, split: int, by_team: bool, top: int) -> None:
    now = sides()
    if "base" not in now:
        sys.exit("no base yet: python tools/count.py base")
    ready()
    slots = {"base": side_of(now["base"]["slot"]), "work": side_of("b" if now["base"]["slot"] == "a" else "a")}
    put(slots["work"].tree, sources(commit))
    now["work"] = {"slot": slots["work"].slot, "of": named(commit)}
    SIDES.write_text(json.dumps(now))
    start = time.time()
    try:
        with ThreadPoolExecutor(2) as pool:
            paths = list(pool.map(built, slots.values()))
    except SystemExit:
        # other work may have left too little memory for two builds: what is wrong with a source fails here again
        paths = [built(slot) for slot in slots.values()]
    programs = dict(zip(slots, zip(slots.values(), paths)))
    print(f"{now['base']['of']} -> {now['work']['of']}: built in {time.time() - start:.0f} s", flush=True)
    report(programs, now.setdefault("plans", {}), every, split, by_team, top)
    SIDES.write_text(json.dumps(now))


def report(programs: dict[str, tuple[Side, Path]], plans: dict, every: int | None, split: int, by_team: bool, top: int) -> None:
    """`plans` keeps how the slice was dealt out, as another deal is another count."""
    start, slots = time.time(), {side: of for side, (of, _) in programs.items()}
    with ThreadPoolExecutor(2) as pool:
        teams = dict(zip(slots, pool.map(lambda side: teams_of(programs[side][1]), slots)))
    both = [team for team in teams["base"] if team in teams["work"]]
    asked = f"{requests} every {every or 'default'}, {'a team each' if by_team else split}"
    if not {team for part in plans.get(asked, [[""]]) for team in part} <= set(both):
        plans[asked] = planned(programs["base"][1], teams["base"], both if requests else slice_of(both, every), len(both) if by_team else split)
    parts = plans[asked]
    counts = counted(programs, teams, parts)
    picked = [team for part in parts for team in part]
    print(f"{len(picked)} of {len(both)} {'requests' if requests else f'teams in {STATES}'}, {len(parts)} processes a side: counted in {time.time() - start:.0f} s")
    other = [teams["base"][team][1] for team in picked
             if counts["base"]["answers"][str(teams["base"][team][0])] != counts["work"]["answers"][str(teams["work"][team][0])]]
    print(f"answers: {'the same' if not other else f'{len(other)} {'requests' if requests else 'teams'} have others, so it is not the same work: ' + ', '.join(other[:6])}")
    lines = {side: Counter({(name, line): count for name, line, count in of["lines"]}) for side, of in counts.items()}
    was, after = (sum(of.values()) for of in lines.values())
    print(f"total {was / 1e6:,.1f}M -> {after / 1e6:,.1f}M: {share(was, after)}")
    files = {side: Counter() for side in lines}
    for side, of in lines.items():
        for (name, _), count in of.items():
            files[side][name] += count
    table("by file", [(files["base"][name], files["work"][name], name) for name in files["base"] | files["work"]], top)
    table("by line", by_line(slots, lines["base"], lines["work"]), top)
    if by_team:
        rows = [(a, b, teams["base"][part[0]][1]) for a, b, part in zip(counts["base"]["parts"], counts["work"]["parts"], parts)]
        print("by team, from the one that gained least")
        for a, b, said in sorted(rows, key=lambda row: -row[1] / row[0]):
            print(f"{100 * (b / a - 1):+9.3f}% {a / 1e6:10.1f} {b / 1e6:10.1f}  {said}")


def main() -> None:
    sys.stdout.reconfigure(encoding="utf-8")
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("command", choices=("base", "diff", "keep", "clean"))
    parser.add_argument("commit", nargs="?")
    parser.add_argument("--every", type=int)
    parser.add_argument("--split", type=int, default=SPLIT)
    parser.add_argument("--cores", default="")
    parser.add_argument("--requests", default="")
    parser.add_argument("--teams", action="store_true")
    parser.add_argument("--top", type=int, default=15)
    parser.add_argument("--keep", action="store_true")
    parser.add_argument("--to", type=Path)
    args = parser.parse_args()
    global requests
    requests = args.requests
    processors(args.cores)
    if args.command == "clean":
        shutil.rmtree(SCRATCH, ignore_errors=True)
        print(f"deleted {SCRATCH}")
        return
    SCRATCH.mkdir(parents=True, exist_ok=True)
    if args.command == "base":
        base(args.commit)
    elif args.command == "diff":
        with open(args.to or os.devnull, "w", encoding="utf-8", newline="\n") as file, contextlib.redirect_stdout(Both(sys.stdout, file)):
            diff(args.commit, args.every, args.split, args.teams, args.top)
        if args.keep:
            keep()
    else:
        keep()


if __name__ == "__main__":
    main()
