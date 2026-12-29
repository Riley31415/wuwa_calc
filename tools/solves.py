"""What a change to the engine, a kit or the data moves: every team solved before and after, and compared.

    python tools/solves.py base            # before the change: the tree as it is, copied, built and solved
    python tools/solves.py base --head     # or the last commit, where the change is already made
    python tools/solves.py diff [--top 20] # after: the tree built and solved, then what moved, by how much, and both CPU times
    python tools/solves.py trace <team> [state]  # that team's best build traced by both, around the first row that differs
    python tools/solves.py clean           # deletes the copy, its build and every answer (docs: scratch builds are deleted)

<team> is its number in `diff`'s list, [state] a file of the precompute (default `default`). --cores N: how many processors
to use (default all but 4), at below-normal priority. It works on the repo it is in, so a copy of the repo measures itself;
everything it makes is outside the repo, in the folder `clean` names. The tree itself is built in engine/target."""
import argparse
import ctypes
import json
import os
import shutil
import subprocess
import sys
import tempfile
import time
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCRATCH = Path(tempfile.gettempdir()) / "phrololab_solves" / f"{ROOT.name}_{zlib.crc32(str(ROOT).encode()):08x}"
BASE, OUT = SCRATCH / "base", {"base": SCRATCH / "out_base", "work": SCRATCH / "out_work"}
EXE = "phrololab.exe" if os.name == "nt" else "phrololab"
STEPS = (0.0001, 0.001, 0.01, 0.03)


def limit(cores: int) -> None:
    if os.name != "nt":
        return
    kernel = ctypes.windll.kernel32
    kernel.GetCurrentProcess.restype = ctypes.c_void_p
    kernel.SetProcessAffinityMask.argtypes = [ctypes.c_void_p, ctypes.c_size_t]
    kernel.SetPriorityClass.argtypes = [ctypes.c_void_p, ctypes.c_uint]
    kernel.SetProcessAffinityMask(kernel.GetCurrentProcess(), (1 << cores) - 1)
    kernel.SetPriorityClass(kernel.GetCurrentProcess(), subprocess.BELOW_NORMAL_PRIORITY_CLASS)


def cpu_seconds(process: subprocess.Popen) -> float:
    if os.name != "nt":
        return sum(os.times()[2:4])
    made, left, kernel_time, user_time = (ctypes.c_ulonglong() for _ in range(4))
    ctypes.windll.kernel32.GetProcessTimes(int(process._handle), *(ctypes.byref(t) for t in (made, left, kernel_time, user_time)))
    return (kernel_time.value + user_time.value) / 1e7


def built(tree: Path, target: Path) -> Path:
    env = {**os.environ, "RUSTFLAGS": f"{os.environ.get('RUSTFLAGS', '')} -C target-cpu=x86-64-v3".strip()}
    args = ["cargo", "build", "--offline", "--locked", "--profile", "solve", "--manifest-path", str(tree / "engine" / "Cargo.toml"),
            "--target-dir", str(target)]
    done = subprocess.run(args, env=env, stderr=subprocess.PIPE, encoding="utf-8")
    if done.returncode:
        sys.exit("\n".join(line for line in done.stderr.splitlines() if "Compiling" not in line)[-6000:])
    return target / "solve" / EXE


def solved(tree: Path, exe: Path, which: str) -> None:
    shutil.rmtree(OUT[which], ignore_errors=True)
    start = time.time()
    process = subprocess.Popen([str(exe), "precompute", str(OUT[which]), "harness"], cwd=tree / "engine", stdout=subprocess.PIPE,
                               stderr=subprocess.STDOUT, encoding="utf-8")
    said = process.communicate()[0].splitlines()
    cpu = cpu_seconds(process)
    if process.returncode:
        print("\n".join(said[-12:]))
    (SCRATCH / f"{which}.json").write_text(json.dumps({"cpu": cpu, "wall": time.time() - start, "exe": str(exe), "tree": str(tree)}))
    print(f"{which}: {said[-1] if said else ''}, {time.time() - start:.0f} s, cpu {cpu:.1f} s")


def base(head: bool) -> None:
    shutil.rmtree(BASE, ignore_errors=True)
    BASE.mkdir(parents=True)
    if head:
        archive = subprocess.Popen(["git", "-C", str(ROOT), "archive", "HEAD", "engine", "extract/data"], stdout=subprocess.PIPE)
        subprocess.run(["tar", "-x", "-C", str(BASE)], stdin=archive.stdout, check=True)
    else:
        for folder in ("engine", "extract/data"):
            shutil.copytree(ROOT / folder, BASE / folder, ignore=shutil.ignore_patterns("target"))
    solved(BASE, built(BASE, SCRATCH / "target"), "base")


def run_of(which: str) -> dict:
    path = SCRATCH / f"{which}.json"
    if not path.is_file():
        sys.exit(f"no {which} yet: python tools/solves.py {'base' if which == 'base' else 'diff'}")
    return json.loads(path.read_text())


def catalog() -> tuple[list, dict]:
    path = SCRATCH / "catalog.json"
    if not path.is_file():
        run, request = run_of("work"), SCRATCH / "catalog.req"
        request.write_text('{"catalog":true}\n')
        asked = subprocess.run([run["exe"], "solve", str(request)], cwd=Path(run["tree"]) / "engine", stdout=subprocess.PIPE,
                               encoding="utf-8", check=True)
        path.write_text(asked.stdout, encoding="utf-8")
    cat = json.loads(path.read_text(encoding="utf-8"))
    return cat["teams"], {loadout["id"]: loadout["resonator"]["name"] for loadout in cat["loadouts"]}


def names(team: dict, of: dict) -> list[str]:
    return [of[member[0]] for member in team["members"]]


def best(solve: list) -> list:
    return solve[2][0] if solve[2] and solve[2][0] else []


def dps(solve: list) -> float | None:
    return best(solve)[7] / 10 if best(solve) else None


def failed(solve: list) -> bool:
    return len(best(solve)) > 8 and bool(best(solve)[8])


def compared() -> tuple[list, dict]:
    rows, count = [], {"solves": 0, "errors": [0, 0], "one-sided": 0}
    for path in sorted(OUT["base"].glob("*.json")):
        if path.name == "index.json":
            continue
        was, now = (dict(json.loads((folder / path.name).read_text(encoding="utf-8"))["solves"]) for folder in (OUT["base"], OUT["work"]))
        for key, old in was.items():
            new = now.get(key)
            count["solves"] += 1
            count["errors"][0] += failed(old)
            count["errors"][1] += new is not None and failed(new)
            if new is None or (dps(old) is None) != (dps(new) is None):
                count["one-sided"] += 1
            elif old != new and dps(old) is not None:
                rows.append({"team": int(key[1:].split("|")[0]), "state": path.stem, "was": dps(old), "now": dps(new),
                             "moved": dps(new) / dps(old) - 1, "other": old[0] != new[0]})
    return sorted(rows, key=lambda row: -abs(row["moved"])), count


def mean(rows: list) -> str:
    return f"{100 * sum(row['moved'] for row in rows) / len(rows):+.3f}%" if rows else "-"


def diff(top: int) -> None:
    run_of("base")
    (SCRATCH / "catalog.json").unlink(missing_ok=True)
    solved(ROOT, built(ROOT, ROOT / "engine" / "target"), "work")
    rows, count = compared()
    teams, of = catalog()
    up, down = [row for row in rows if row["moved"] > 0], [row for row in rows if row["moved"] < 0]
    print(f"{count['solves']} solves, {len(rows)} moved in {len({row['team'] for row in rows})} teams: {len(up)} up (mean {mean(up)}), "
          f"{len(down)} down (mean {mean(down)}), {sum(row['other'] for row in rows)} with another build")
    print(f"errors {count['errors'][0]} -> {count['errors'][1]}, a build on one side only: {count['one-sided']}")
    print("moved by more than " + ", ".join(f"{100 * step:g}%: {sum(abs(row['moved']) > step for row in rows)}" for step in STEPS))
    print(f"cpu {run_of('base')['cpu']:.1f} -> {run_of('work')['cpu']:.1f} s")
    moved, every, changed = {}, {}, {row["team"] for row in rows}
    for at, team in enumerate(teams):
        for name in names(team, of):
            every[name] = every.get(name, 0) + 1
            moved[name] = moved.get(name, 0) + (at in changed)
    share = sorted(((moved[name] / every[name], name) for name in every if moved[name]), reverse=True)
    if share:
        print("teams moved, by resonator: " + ", ".join(f"{name} {moved[name]}/{every[name]}" for _, name in share[:14]))
    for row in rows[:top]:
        print(f"{row['team']:5d} {' / '.join(names(teams[row['team']], of))} | {row['state']} | {row['was']:.1f} -> {row['now']:.1f} "
              f"{100 * row['moved']:+.3f}%{' other build' if row['other'] else ''}")


def build_line(team: int, state: str, teams: list) -> str:
    picks = dict(json.loads((OUT["base"] / f"{state}.json").read_text(encoding="utf-8"))["picks"])
    flat = next((pick for key, pick in picks.items() if int(key[1:].split("|")[0]) == team), None)
    if not flat:
        sys.exit(f"team {team} has no build in {state}")
    members = []
    for place, member in enumerate(teams[team]["members"]):
        weapon, echo, mainstat, sequence, refinement, flags = flat[place * 6:place * 6 + 6]
        members.append(f"{member[0]}:{weapon}.{echo}.{mainstat}.{sequence}.{refinement}.{flags >> 2}.{flags >> 1 & 1}.{flags & 1}")
    return "F " + " ".join(members)


def trace(team: int, state: str, around: int) -> None:
    teams, of = catalog()
    builds = SCRATCH / "builds.txt"
    builds.write_text(build_line(team, state, teams) + "\n")
    print(f"{team} {' / '.join(names(teams[team], of))} | {state} | {builds.read_text().strip()}")
    lines = {}
    for which in ("base", "work"):
        run = run_of(which)
        done = subprocess.run([run["exe"], "trace", str(builds)], cwd=Path(run["tree"]) / "engine", stdout=subprocess.PIPE,
                              stderr=subprocess.STDOUT, encoding="utf-8")
        lines[which] = done.stdout.splitlines()
        (SCRATCH / f"trace_{which}.txt").write_text(done.stdout, encoding="utf-8")
    first = next((at for at, (a, b) in enumerate(zip(lines["base"], lines["work"])) if a != b), None)
    if first is None and len(lines["base"]) == len(lines["work"]):
        print("the two traces are the same")
        return
    first = min(len(lines["base"]), len(lines["work"])) if first is None else first
    for which in ("base", "work"):
        print(f"-- {which}, rows {first + 1 - around // 3} to {first + around}, of {len(lines[which])} ({SCRATCH / f'trace_{which}.txt'})")
        for at in range(max(0, first - around // 3), min(len(lines[which]), first + around)):
            print(f"{'>' if at == first else ' '} {lines[which][at][:170]}")
        print(f"  {lines[which][-1][:170]}")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("command", choices=("base", "diff", "trace", "clean"))
    parser.add_argument("team", nargs="?", type=int)
    parser.add_argument("state", nargs="?", default="default")
    parser.add_argument("--head", action="store_true")
    parser.add_argument("--top", type=int, default=15)
    parser.add_argument("--around", type=int, default=18)
    parser.add_argument("--cores", type=int, default=max(1, (os.cpu_count() or 8) - 4))
    args = parser.parse_args()
    if args.command == "clean":
        shutil.rmtree(SCRATCH, ignore_errors=True)
        print(f"deleted {SCRATCH}")
        return
    limit(args.cores)
    SCRATCH.mkdir(parents=True, exist_ok=True)
    if args.command == "base":
        base(args.head)
    elif args.command == "diff":
        diff(args.top)
    elif args.team is None:
        sys.exit("trace <team> [state]")
    else:
        trace(args.team, args.state, args.around)


if __name__ == "__main__":
    main()
