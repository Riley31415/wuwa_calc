"""What a change to the engine costs in instructions: a slice of the teams solved before and after under valgrind in
WSL, and the two held against each other by source line. For a speed difference too small to be timed
(docs/engine/speed.md # counted); what a change moves in the answers is tools/solves.py's to say.

    python tools/count.py base             # before the change: the tree as it is, copied (`diff` builds and counts it)
    python tools/count.py base <commit>    # or a commit, `HEAD` where the change is already made
    python tools/count.py diff [--top 20]  # after: both sides built and counted, then the totals, the files and the lines that moved most
    python tools/count.py diff <commit>    # a commit against the before, in place of the tree
    python tools/count.py diff --teams     # by team too: a process for each, so both sides are counted once more
    python tools/count.py diff --every 10  # every 10th team, in place of every 25th and one for each loadout those leave out
    python tools/count.py diff --split 1   # one process a side, not 8: slower, for a total without repeated starts
    python tools/count.py diff --cores 8-10  # on those processors of WSL alone (default: all). a build goes by the affinity it is started with
    python tools/count.py diff --requests <file>  # what a page asks in place of the teams' solves: a request a line
                                           # (docs/engine/pages.md), dealt out over the processes
    python tools/count.py diff --keep      # then the tree it counted is the before of the next change, with no `base` in between
    python tools/count.py diff --to <file> # what it prints goes to the file too
    python tools/count.py keep             # the same as --keep, afterwards
    python tools/count.py clean            # deletes the copies, their builds and every count

A side's count is kept until its program or the slice changes, so the next `diff` counts one side. Nothing is built that
did not change: each side has a target folder of its own, and both are built at once. Two counts of one program differ by
less than 0.001%. Each process repeats the start of the program (the team list, the gear), so totals grow with --split
while the difference stays: --split 1 is the one to quote a share by. A line is counted where it was written, also
where it was inlined; a base line is found again in the tree by git's diff, and one that is only on one side is marked.
It counts work, not time, and musl's allocator, not the one the site or the precompute run with.

It needs WSL with valgrind, and rustup. All it makes is outside the repo, in %TEMP%/phrololab_count, a folder for each
copy of the repo it is run from. It builds with the installed Rust, and adds the musl target to it once. In WSL it uses
a folder of /tmp while it counts, and deletes it."""
import argparse
import contextlib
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
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from solves import ROOT, SCRATCH as SOLVES, Both

SCRATCH = Path(tempfile.gettempdir()) / "phrololab_count" / SOLVES.name
SIDES, OUT = SCRATCH / "sides.json", SCRATCH / "out"
TARGET = "x86_64-unknown-linux-musl"
STATES = "default,default_mx,s6r5,s6r5_mx"
EVERY, SPLIT = 25, 8
cores = requests = ""
# An example is built with the crate and asks it through what is public, so neither side needs the engine changed.
DRIVER = r"""use std::{env, time::Instant};

use phrololab::resonators::teams::TEAMS;
use phrololab::site::states;
use phrololab::solve::search::Member;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let [mode, names, places @ ..] = &args[..] else {
        let of = |m: &Member| format!("{}{}\t{}", m.of.id, if m.main_dps { "m" } else { "" }, m.of.resonator.name);
        TEAMS.iter().for_each(|t| println!("{}", t.members.iter().map(of).collect::<Vec<_>>().join("\t")));
        return;
    };
    if mode == "ask" {
        let asked = std::fs::read_to_string(names).expect("a file of requests");
        for at in places {
            let request = asked.lines().nth(at.parse().expect("a line")).expect("a request");
            println!("{at}\t{}", phrololab::site::solve(request, &mut |_| ()));
        }
        return;
    }
    let names: Vec<String> = names.split(',').map(String::from).collect();
    let states = states::named(&names).expect("states of the precompute");
    for at in places {
        let (team, started) = (&TEAMS[at.parse::<usize>().expect("a team's place")], Instant::now());
        let parts = states::solved(&team.members, team.shown, &states);
        match mode.as_str() {
            "time" => println!("{at} {}", started.elapsed().as_secs_f64()),
            _ => parts.iter().for_each(|(state, p)| println!("{at}\t{state}\t{:?}\t{}\t{}", p.error, p.best, p.solve)),
        }
    }
}
"""
# A program is run from WSL's own disk: the Windows drive goes through a file share.
THERE = r"""
export at=$(mktemp -d /tmp/phrololab_count.XXXXXX); trap 'rm -rf "$at"' EXIT; cd "$at"
brought() { cp "$1" "$at/$2" && chmod +x "$at/$2" || exit 1; }
"""
COUNT = r"""
export out
while read -r side program; do brought "$program" "$side"; done < "$out/programs"
if [ -f "$out/requests" ]; then cp "$out/requests" "$at/"; fi
counted() {
    side=$1 job=$2; shift 2
    valgrind --tool=cachegrind --cache-sim=no --cachegrind-out-file="$at/$side$job.lines" "$at/$side" "$@" \
        > "$at/$side$job.answers" 2> "$at/$side$job.said" || { tail -5 "$at/$side$job.said" >&2; exit 255; }
    cp "$at/$side$job.lines" "$at/$side$job.answers" "$out/"
}
export -f counted
xargs -P "$(nproc)" -L 1 bash -c 'counted "$@"' _ < "$out/jobs"
"""


def ran(args: list, what: str, **more) -> subprocess.CompletedProcess:
    done = subprocess.run(args, stdout=subprocess.PIPE, stderr=subprocess.PIPE, **more)
    if done.returncode:
        said = (done.stderr or done.stdout).decode("utf-8", "replace").replace("\0", "")
        sys.exit(f"{what}:\n{said[-4000:]}")
    return done


def in_wsl(script: str, what: str) -> str:
    held = ["taskset", "-c", cores] if cores else []
    return ran(["wsl", "--", *held, "bash", "-s"], what, input=script.encode()).stdout.decode("utf-8")


def on_wsl(program: Path, script: str, what: str) -> str:
    return in_wsl(f"{THERE}brought '{wsl_path(program)}' program\n{script}", what)


def wsl_path(path: Path) -> str:
    return f"/mnt/{path.drive[0].lower()}{path.as_posix()[2:]}"


def ready() -> None:
    if not shutil.which("wsl"):
        sys.exit("no WSL here: the count runs in it, under valgrind (wsl --install)")
    if not in_wsl("command -v valgrind || true", "WSL has no distribution that starts").strip():
        sys.exit("WSL's default distribution has no valgrind: wsl -u root -- apt install -y valgrind")
    if not shutil.which("rustup"):
        sys.exit("no rustup here: it adds the musl target to the installed Rust")
    if TARGET not in ran(["rustup", "target", "list", "--installed"], "rustup", cwd=ROOT).stdout.decode().split():
        print(f"adding the target {TARGET} to the installed Rust", flush=True)
        ran(["rustup", "target", "add", TARGET], "the target was not added", cwd=ROOT)


def sources(commit: str | None) -> dict[str, bytes]:
    if commit:
        packed = ran(["git", "-C", str(ROOT), "archive", commit, "engine", "data"], commit).stdout
        with tarfile.open(fileobj=io.BytesIO(packed)) as tar:
            return {entry.name: tar.extractfile(entry).read() for entry in tar if entry.isfile()}
    paths = [ROOT / "data", *(path for path in (ROOT / "engine").iterdir() if path.name != "target")]
    files = [file for path in paths for file in (path.rglob("*") if path.is_dir() else [path]) if file.is_file()]
    return {file.relative_to(ROOT).as_posix(): file.read_bytes() for file in files}


def put(slot: str, commit: str | None) -> None:
    """Not solves.py's copy, which makes every file new: only what differs is written, so cargo builds nothing else, and
    it is written now, so cargo sees it whatever time the commit has."""
    tree, files = SCRATCH / slot, {**sources(commit), "engine/examples/count.rs": DRIVER.encode()}
    for file in [path for path in tree.rglob("*") if path.is_file()]:
        if file.relative_to(tree).as_posix() not in files:
            file.unlink()
    for name, text in files.items():
        file = tree / name
        if not file.is_file() or file.read_bytes() != text:
            file.parent.mkdir(parents=True, exist_ok=True)
            file.write_bytes(text)


def built(slot: str) -> Path:
    env = {**os.environ, "CARGO_PROFILE_SOLVE_DEBUG": "line-tables-only", "CARGO_PROFILE_SOLVE_STRIP": "none",
           "RUSTFLAGS": "-C target-cpu=x86-64-v3 -C linker=rust-lld -C link-self-contained=yes -C dwarf-version=4"}
    target = SCRATCH / f"target_{slot}"
    ran(["cargo", "build", "--locked", "--profile", "solve", "--example", "count", "--target", TARGET, "--manifest-path",
         str(SCRATCH / slot / "engine" / "Cargo.toml"), "--target-dir", str(target)], f"{slot}: not built", env=env, cwd=ROOT)
    return target / TARGET / "solve" / "examples" / "count"


def sides() -> dict:
    return json.loads(SIDES.read_text()) if SIDES.is_file() else {}


def named(commit: str | None) -> str:
    return ran(["git", "-C", str(ROOT), "rev-parse", "--short", commit], commit).stdout.decode().strip() if commit else "the tree"


def base(commit: str | None) -> None:
    slot = sides().get("base", {}).get("slot", "a")
    put(slot, commit)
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
    rows = [line.split("\t") for line in on_wsl(program, "./program", "the teams").splitlines()]
    return {",".join(row[::2]): (at, " / ".join(row[1::2])) for at, row in enumerate(rows)}


def sliced(teams: list[str], every: int | None) -> list[str]:
    picked = teams[::every or EVERY]
    if every:
        return picked
    loadouts = {team: set(team.replace("m", "").split(",")) for team in teams}
    missing = set().union(*loadouts.values()) - set().union(*(loadouts[team] for team in picked))
    while missing:
        picked.append(max(teams, key=lambda team: len(loadouts[team] & missing)))
        missing -= loadouts[picked[-1]]
    return picked


def planned(program: Path, teams: dict, picked: list[str], split: int) -> list[list[str]]:
    """The slice in `split` parts that take as long, by how long each team takes without valgrind."""
    if split >= len(picked):
        return [[team] for team in picked]
    if requests:
        return [picked[at::split] for at in range(split)]
    places = "\n".join(str(teams[team][0]) for team in picked)
    said = on_wsl(program, f"xargs -P \"$(nproc)\" -n 1 ./program time {STATES} <<'END'\n{places}\nEND\n", "the teams' times")
    took = {int(at): float(seconds) for at, seconds in map(str.split, said.splitlines())}
    parts = [[0.0, []] for _ in range(split)]
    for team in sorted(picked, key=lambda team: -took[teams[team][0]]):
        least = min(parts, key=lambda part: part[0])
        least[0] += took[teams[team][0]]
        least[1].append(team)
    return [part for _, part in parts]


def short(path: str, slot: str) -> str:
    path = re.sub(r".*/(?=\w:/)", "", path.replace("\\", "/"))
    for mark, start in ((f"/{slot}/engine/", "engine/"), ("/library/", "library/"), ("/src_musl/", "musl/")):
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


def counted(programs: dict[str, tuple[str, Path]], teams: dict[str, dict], parts: list[list[str]]) -> dict[str, dict]:
    kept, todo = {}, {}
    for side, (slot, program) in programs.items():
        of = hashlib.sha256(json.dumps([hashlib.sha256(program.read_bytes()).hexdigest(), slot, STATES, parts, requests and "ask"]).encode()).hexdigest()
        kept[side] = SCRATCH / "counts" / f"{of[:20]}.json"
        if not kept[side].is_file():
            todo[side] = kept[side]
    if todo:
        shutil.rmtree(OUT, ignore_errors=True)
        OUT.mkdir(parents=True)
        if requests:
            shutil.copyfile(requests, OUT / "requests")
        said = "ask requests" if requests else f"solve {STATES}"
        jobs = [f"{side} {at} {said} {' '.join(str(teams[side][team][0]) for team in part)}\n" for at, part in enumerate(parts) for side in todo]
        (OUT / "jobs").write_text("".join(jobs), newline="\n")
        (OUT / "programs").write_text("".join(f"{side} {wsl_path(programs[side][1])}\n" for side in todo), newline="\n")
        in_wsl(f"out='{wsl_path(OUT)}'\n{THERE}{COUNT}", "not counted")
        for side, file in todo.items():
            lines, by_part, answers = Counter(), [], {}
            for at in range(len(parts)):
                own = lines_of(OUT / f"{side}{at}.lines", programs[side][0])
                lines.update(own)
                by_part.append(sum(own.values()))
                for line in (OUT / f"{side}{at}.answers").read_text(encoding="utf-8").splitlines():
                    place, answer = line.split("\t", 1)
                    answers.setdefault(place, hashlib.sha256()).update(answer.encode())
            file.parent.mkdir(exist_ok=True)
            file.write_text(json.dumps({"lines": [[*key, count] for key, count in lines.items()], "parts": by_part,
                                        "answers": {place: of.hexdigest() for place, of in answers.items()}}))
        shutil.rmtree(OUT)
    return {side: json.loads(file.read_text()) for side, file in kept.items()}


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


def source(slot: str, name: str) -> Path | None:
    if name.startswith("out/"):
        made = max((SCRATCH / f"target_{slot}" / TARGET / "solve" / "build").glob(f"phrololab-*/{name}"), key=os.path.getmtime, default=None)
        return made
    path = SCRATCH / slot / name
    return path if path.is_file() else None


def by_line(slots: dict[str, str], was: Counter, now: Counter) -> list[tuple[int, int, str]]:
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
    slots = {"base": now["base"]["slot"], "work": "b" if now["base"]["slot"] == "a" else "a"}
    put(slots["work"], commit)
    now["work"] = {"slot": slots["work"], "of": named(commit)}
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
    start = time.time()
    with ThreadPoolExecutor(2) as pool:
        teams = dict(zip(slots, pool.map(lambda side: teams_of(programs[side][1]), slots)))
    both = [team for team in teams["base"] if team in teams["work"]]
    plans, asked = now.setdefault("plans", {}), f"{requests} every {every or 'default'}, {'a team each' if by_team else split}"
    if not {team for part in plans.get(asked, [[""]]) for team in part} <= set(both):
        plans[asked] = planned(programs["base"][1], teams["base"], both if requests else sliced(both, every), len(both) if by_team else split)
        SIDES.write_text(json.dumps(now))
    parts = plans[asked]
    counts = counted(programs, teams, parts)
    picked = [team for part in parts for team in part]
    print(f"{len(picked)} of {len(both)} teams in {STATES}, {len(parts)} processes a side: counted in {time.time() - start:.0f} s")
    other = [teams["base"][team][1] for team in picked
             if counts["base"]["answers"][str(teams["base"][team][0])] != counts["work"]["answers"][str(teams["work"][team][0])]]
    print(f"answers: {'the same' if not other else f'{len(other)} teams have others, so it is not the same work: ' + ', '.join(other[:6])}")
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
    global cores, requests
    cores, requests = args.cores, args.requests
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
