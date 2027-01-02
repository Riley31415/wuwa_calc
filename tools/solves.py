"""What a change to the engine, a kit or the data moves: the teams it is asked for, solved before and after in the states it
is asked for, and compared. Nothing is solved that was not named, and its first line says what was not.

    python tools/solves.py base --teams Zani --states default   # before the change: the tree as it is, copied, built and solved
    python tools/solves.py base --head ...                # or the last commit, where the change is already made
    python tools/solves.py base <commit> ...              # or any other
    python tools/solves.py diff [--top 20] # after: the tree built and solved, then what moved, by how much, and both CPU times
    python tools/solves.py diff --features stamina       # built with a rule of the game switched on: what it is worth
    python tools/solves.py diff --no-default-features     # or without what `default` has on
    python tools/solves.py diff --keep     # then the tree it measured is the before of the next change, with no `base` in between
    python tools/solves.py keep            # the same afterwards, once `trace` or `casts` has shown why it moved
    python tools/solves.py diff --to <file>      # what it prints goes to the file too
    python tools/solves.py trace <team> [state]  # that team's best build traced by both, around the first row that differs
    python tools/solves.py casts <team> [name] [state]  # both sides' casts of it, or of one resonator, from the first that differs
    python tools/solves.py pays <team> [name] [state]   # what each press of it paid on both sides, and its first hit that pays another sum
    python tools/solves.py teams <name> ...      # the numbers of the teams those resonators are all in, once a side is built
    python tools/solves.py clean           # deletes the copy, its build and every answer (docs: scratch builds are deleted)

--teams is a list with a comma between, of whose teams are solved:
    Zani, "Ages of Harvest", "Midnight Veil"   every team that has or may wear it: a resonator, weapon, echo or echo set, by its
                    name or a part of one, as `teams` lists them
    Zani+Phoebe     the teams with both
    412             one team, by its number
    sample          every 25th team and one for each loadout those leave out, as count.py's: for what reaches everybody, in between
    all             every one: for a landing, and for what reaches everybody
--states is `default` (s0r1), or any others of the precompute with a comma between, as s6r5mdps,s2r1mdps_mx; `four` for s0r1 and
s6r5, each with everybody's Matrix and without; or `all`.
`python tools/measure.py touched` reads the change and says whose teams it can move.

<team> is its number in `diff`'s list, [state] one that was solved (default `default`). a state is named as its file of
the precompute: `default` is s0r1, `_mx` is with everybody's Matrix (docs/engine/precompute.md). `diff` solves what its
before has, so `--teams` and `--states` are for `base`. `casts` leaves out a cast that is as far behind the other side's as the one
before it; --top N: its lines too, and those of `pays` (default 40). --features and --no-default-features are cargo's, for `base` and `diff`, each side
built with its own (docs/engine/rules.md). It works on the repo it is in, so a copy of the repo measures itself;
everything it makes is outside the repo, in the folder `clean` names, a copy of each side's sources and program among it:
the tree can be edited once `diff` is done. The tree itself is built in engine/target. `--states all` is for a change that
only a cost with a main DPS reaches (a sequence or a refinement one member alone has, how a cost is shared out), or s0r0.
`diff` also plays every way to put the members' rotations together on both sides, on the gear of the team's best build before, and lists
each that only one side can play, with what stops it on the other. The search skips a rotation that stops as long as another
plays (docs/rotations.md # several rotations on one loadout), so such a team has other numbers and no error. `rotation 0.1.1`
is each member's place in its loadout's list, as the builds of `trace` have it.
Its two CPU times alone are no claim about speed: that is measured as docs/engine/speed.md says."""
import argparse
import contextlib
import ctypes
import difflib
import filecmp
import itertools
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time
import tomllib
import zlib
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCRATCH = Path(tempfile.gettempdir()) / "phrololab_solves" / f"{ROOT.name}_{zlib.crc32(str(ROOT).encode()):08x}"
TREE, OUT = ({side: SCRATCH / f"{start}{side}" for side in ("base", "work")} for start in ("", "out_"))
EXE = "phrololab.exe" if os.name == "nt" else "phrololab"
FOUR = ("default", "default_mx", "s6r5", "s6r5_mx")
EVERY = 25
STEPS = (0.0001, 0.001, 0.01, 0.03)
MOST_TURNED = 20
UNUSED = 24 * 3600


def cpu_seconds(process: subprocess.Popen) -> float:
    if os.name != "nt":
        return sum(os.times()[2:4])
    made, left, kernel_time, user_time = (ctypes.c_ulonglong() for _ in range(4))
    ctypes.windll.kernel32.GetProcessTimes(int(process._handle), *(ctypes.byref(t) for t in (made, left, kernel_time, user_time)))
    return (kernel_time.value + user_time.value) / 1e7


def trimmed(target: Path) -> None:
    """rustc takes every file of its last session along into the next, those of units that are no more too: GBs of them. What
    it still asks for is the units that have an object file. The rest goes, and so does what a build that was ended
    had begun, and a build that nobody made again for a day, as one with a feature on."""
    made = target / "solve"
    for left in (made / "deps").glob("rmeta??????"):
        shutil.rmtree(left, ignore_errors=True)
    for crate in (made / "incremental").glob("*"):
        if time.time() - crate.stat().st_mtime > UNUSED:
            shutil.rmtree(crate, ignore_errors=True)
            for file in (made / "deps").glob(f"*{crate.name.rsplit('-', 1)[0]}-*"):
                if time.time() - file.stat().st_mtime > UNUSED:
                    file.unlink(missing_ok=True)
        # a session has a lock file beside it
        for session in filter(Path.is_dir, crate.glob("s-*")):
            names = {entry.name for entry in os.scandir(session)}
            for name in names:
                if name.endswith(".pre-lto.bc") and name.replace(".pre-lto.bc", ".o") not in names:
                    (session / name).unlink(missing_ok=True)


def built(tree: Path, target: Path, features: list[str]) -> Path:
    if target.is_relative_to(SCRATCH):
        trimmed(target)
    env = {**os.environ, "RUSTFLAGS": f"{os.environ.get('RUSTFLAGS', '')} -C target-cpu=x86-64-v3".strip()}
    args = ["cargo", "build", "--offline", "--locked", "--profile", "solve", "--manifest-path", str(tree / "engine" / "Cargo.toml"),
            "--target-dir", str(target), *features]
    done = subprocess.run(args, env=env, stderr=subprocess.PIPE, encoding="utf-8")
    if done.returncode:
        sys.exit("\n".join(line for line in done.stderr.splitlines() if "Compiling" not in line)[-6000:])
    return target / "solve" / EXE


def cleared(which: str) -> None:
    (SCRATCH / f"{which}.json").unlink(missing_ok=True)
    shutil.rmtree(TREE[which], ignore_errors=True)
    TREE[which].mkdir(parents=True)


def copied(which: str, root: Path = ROOT) -> None:
    cleared(which)
    for folder in ("engine", "data"):
        # as new files: cargo builds again only what is newer than its last build, which may have been of a later tree
        shutil.copytree(root / folder, TREE[which] / folder, ignore=shutil.ignore_patterns("target"), copy_function=shutil.copy)


def committed(which: str, commit: str) -> None:
    cleared(which)
    packed = subprocess.run(["git", "-C", str(ROOT), "archive", commit, "engine", "data"], stdout=subprocess.PIPE)
    if packed.returncode:
        sys.exit(f"{commit}: no such commit")
    subprocess.run(["tar", "-xm", "-C", str(TREE[which])], input=packed.stdout, check=True)


def states_of(which: str) -> list[str]:
    return sorted(path.stem for path in OUT[which].glob("*.json") if path.name != "index.json")


def features_of(tree: Path, asked: list[str]) -> set[str]:
    table = tomllib.loads((tree / "engine" / "Cargo.toml").read_text(encoding="utf-8")).get("features", {})
    todo = [] if "--no-default-features" in asked else ["default"]
    todo += asked[-1].split(",") if "--features" in asked else []
    found = set()
    while todo:
        name = todo.pop()
        if name not in found:
            found.add(name)
            todo += table.get(name, [])
    return found - {"default"}


def is_of_its_tree(exe: Path, which: str) -> bool:
    """The program has its sources' text in it. cargo goes by their times alone, and leaves the last one standing
    where a file was put back with an old one."""
    program, other, own = exe.read_bytes(), TREE["base" if which == "work" else "work"], TREE[which]
    paths = [path.relative_to(own) for folder in ("engine/src", "engine/build", "data") for path in (own / folder).rglob("*.*")]
    return all((own / path).read_bytes() in program for path in paths
               if (other / path).is_file() and not filecmp.cmp(own / path, other / path, shallow=False))


def states_asked(asked: str) -> list[str]:
    """None is all of them."""
    return [] if asked == "all" else list(FOUR) if asked == "four" else asked.split(",")


def costs_of(cat: dict, states: list[str]) -> dict[str, str]:
    """Each cost by what its state is called. It ends where one of the states is none."""
    costs = {"default" if cost["name"] == cat["defaultCost"] else cost["name"]: cost["name"] for cost in cat["costs"]}
    unknown = [state for state in states if state.removesuffix("_mx") not in costs]
    if unknown:
        sys.exit(f"no state {', '.join(unknown)}: they are {', '.join(costs)}, each with _mx too")
    return costs


def things(loadout: dict) -> set[str]:
    """What a loadout is and may wear, by name."""
    sets = [piece for each in loadout["sets"] for piece in (each["mainslot"], *each["sonatas"])]
    return {re.sub(r" \dpc$", "", piece["name"]) for piece in (loadout["resonator"], *loadout["weapons"], *sets)} - {""}


def sliced(loadouts: list[set], every: int, whole: bool) -> list[int]:
    """Every so many teams, and with `whole` the fewest more that have each loadout those leave out."""
    picked = list(range(0, len(loadouts), every))
    missing = set().union(*loadouts) - set().union(*(loadouts[at] for at in picked)) if whole else set()
    while missing:
        picked.append(max(range(len(loadouts)), key=lambda at: len(loadouts[at] & missing)))
        missing -= loadouts[picked[-1]]
    return picked


def chosen(asked: str, catalogs: list[dict]) -> list[int] | None:
    """The places of the teams that --teams names in any of these catalogs: None for all."""
    parts = [part.strip() for part in asked.split(",") if part.strip()]
    if "all" in parts:
        return None
    found = {}
    for cat in catalogs:
        has = {loadout["id"]: things(loadout) for loadout in cat["loadouts"]}
        members, every = [{member[0] for member in team["members"]} for team in cat["teams"]], set().union(*has.values())
        teams = [set().union(*(has[loadout] for loadout in team)) for team in members]

        def called(word: str) -> set[str]:
            return {name for name in every if name.lower() == word.lower()} or {name for name in every if word.lower() in name.lower()}

        for part in parts:
            if part == "sample":
                of = sliced(members, EVERY, True)
            elif part.isdigit():
                of = [int(part)] if int(part) < len(teams) else []
            else:
                words = [called(word.strip()) for word in part.split("+")]
                of = [at for at, team in enumerate(teams) if all(team & word for word in words)]
            found.setdefault(part, set()).update(of)
    unknown = [part for part, of in found.items() if not of]
    if unknown or not parts:
        sys.exit(f"--teams: no team has {', '.join(unknown) or 'no name'}")
    return sorted(set().union(*found.values()))


def unnamed(teams: str | None, states: str | None) -> str:
    """What is missing of the two, and the ways to say it."""
    missing = " and ".join(name for name, given in (("--teams", teams), ("--states", states)) if not given)
    return missing and f"""nothing is solved that is not named: {missing} missing
  --teams Zani,Stringmaster   every team that has or may wear it: a resonator, weapon, echo or echo set, by name
  --teams Zani+Phoebe,412     the teams with both, and the team of that number
  --teams sample | all        every {EVERY}th team and each loadout once | every team, for a landing or what reaches everybody
  --states default | four | all | s6r5,s2r1mdps_mx
whose teams the change can move: python tools/measure.py touched"""


def replied(which: str, groups: list[list[str]]) -> tuple[list[list], float]:
    """The answers to each group of requests, a group in one process, and the CPU time of all."""
    share, spent = min(len(groups), os.process_cpu_count() or 1), []

    def part(at: int) -> list[list]:
        file, own = SCRATCH / f"requests_{which}_{at}.req", groups[at::share]
        file.write_text("".join(f"{request}\n" for group in own for request in group), encoding="utf-8")
        process = subprocess.Popen([str(TREE[which] / EXE), "solve", str(file)], cwd=TREE[which] / "engine", stdout=subprocess.PIPE, encoding="utf-8")
        lines = iter(process.communicate()[0].splitlines())
        spent.append(cpu_seconds(process))
        file.unlink()
        return [[json.loads(next(lines)) for _ in group] for group in own]

    found = [None] * len(groups)
    with ThreadPoolExecutor(share or 1) as pool:
        for at, said in enumerate(pool.map(part, range(share))):
            found[at::share] = said
    return found, sum(spent)


def solved_some(which: str, states: list[str], teams: list[int]) -> tuple[float, int]:
    """Writes what the precompute would of these teams alone: the same solves, asked for as a page does."""
    cat = catalog_json(which)
    matrices = {loadout["id"]: loadout["resonator"]["matrix"] and loadout["resonator"]["name"] for loadout in cat["loadouts"]}
    costs = costs_of(cat, states)
    keys, groups = [], []
    for at in (at for at in teams if at < len(cat["teams"])):
        team, own = cat["teams"][at], []
        for state in states or [f"{cost}{end}" for cost in costs for end in ("", "_mx")]:
            on = [state.endswith("_mx") and matrices[member[0]] for member in team["members"]]
            if any(on) or not state.endswith("_mx"):
                cost, marks = costs[state.removesuffix("_mx")], ["m" if name else "" for name in on]
                keys.append((state, f"t{at}|{cost}|{','.join(mark + '000000' for mark in marks)}", f"t{at}|{cost}|{''.join(mark + '0' for mark in marks)}"))
                own.append(json.dumps({"team": team["members"], "filters": {"cost": cost, "matrix": sorted({name for name in on if name})},
                                       "picks": None, "listed": team["shown"]}))
        groups.append(own)
    answers, cpu = replied(which, groups)
    files, errors = {}, 0
    for (state, key, picks), solve in zip(keys, itertools.chain(*answers)):
        if "error" in solve:
            sys.exit(f"{which}: {key}: {solve['error']}")
        file = files.setdefault(state, {"picks": [], "solves": []})
        file["solves"].append([key, solve])
        file["picks"].append([picks, solve[0]])
        errors += failed(solve)
    OUT[which].mkdir(parents=True, exist_ok=True)
    for state, file in files.items():
        (OUT[which] / f"{state}.json").write_text(json.dumps(file), encoding="utf-8")
    return cpu, errors


def solved(built_exe: Path, which: str, states: list[str], features: list[str], teams: list[int] | None, asked: str) -> None:
    """`asked` is what was named of the teams, for the report to say."""
    exe = Path(shutil.copy(built_exe, TREE[which] / EXE))
    if not is_of_its_tree(exe, which):
        sys.exit(f"{which}: {built_exe} is of other sources than the tree's: touch the files that changed, and again")
    shutil.rmtree(OUT[which], ignore_errors=True)
    start, wants = time.time(), features_of(TREE[which], features)
    if teams is not None:
        cpu, errors = solved_some(which, states, teams)
        noted(which, cpu, time.time() - start, ",".join(sorted(wants)), teams, asked)
        print(f"{which}: {errors} errors, {time.time() - start:.0f} s, cpu {cpu:.1f} s")
        return
    named = ["--states", *states] if states else []
    process = subprocess.Popen([str(exe), "precompute", str(OUT[which]), *named], cwd=TREE[which] / "engine",
                               stdout=subprocess.PIPE, stderr=subprocess.STDOUT, encoding="utf-8")
    said = process.communicate()[0].splitlines()
    cpu = cpu_seconds(process)
    if process.returncode:
        print("\n".join(said[-12:]))
    if process.returncode > 1:
        sys.exit(f"{which}: not solved")
    has = next((line.split(": ")[1] for line in said if line.startswith("features: ")), "")
    if set(filter(None, has.split(","))) != wants:
        sys.exit(f"{which}: {built_exe} has the features [{has}], not [{','.join(sorted(wants))}]: another build took its place")
    noted(which, cpu, time.time() - start, has, None, asked)
    print(f"{which}: {said[-1] if said else ''}, {time.time() - start:.0f} s, cpu {cpu:.1f} s")


def noted(which: str, cpu: float, wall: float, features: str, teams: list[int] | None, asked: str) -> None:
    (SCRATCH / f"{which}.json").write_text(json.dumps({"cpu": cpu, "wall": wall, "features": features, "teams": teams, "asked": asked}))


def covers(teams: list[int] | None, asked: str, every: int, states: list[str]) -> str:
    """What was solved and what was not, so that nothing moved of a part is not read as of all."""
    of = f"in {', '.join(states)}" if states else "in every state"
    if teams is None:
        return f"solved: all {every} teams, {of}"
    return f"solved: {len(teams)} of {every} teams ({asked}), {of}. NOT solved, so nothing here is about them: the other {every - len(teams)}"


def base(commit: str | None, states: list[str], features: list[str], asked: str) -> None:
    if commit:
        committed("base", commit)
    else:
        copied("base")
    exe = built(TREE["base"], SCRATCH / "target", features)
    shutil.copy(exe, TREE["base"] / EXE)
    solved(exe, "base", states, features, chosen(asked, [catalog_json("base")]), asked)


def keep() -> None:
    run_of("work")
    for of in (TREE, OUT):
        shutil.rmtree(of["base"])
        of["work"].rename(of["base"])
    (SCRATCH / "work.json").replace(SCRATCH / "base.json")
    print("kept: the next diff is against this tree")


def run_of(which: str) -> dict:
    path = SCRATCH / f"{which}.json"
    if not path.is_file():
        sys.exit(f"no {which} yet: python tools/solves.py {'base' if which == 'base' else 'diff'}")
    return json.loads(path.read_text())


def answered(which: str, command: str, file: Path) -> str:
    return subprocess.run([str(TREE[which] / EXE), command, str(file)], cwd=TREE[which] / "engine", stdout=subprocess.PIPE,
                          encoding="utf-8").stdout


def catalog() -> tuple[list, dict]:
    path = SCRATCH / "catalog.json"
    if not path.is_file():
        run_of("work")
        request = SCRATCH / "catalog.req"
        request.write_text('{"catalog":true}\n')
        said = answered("work", "solve", request)
        json.loads(said)
        path.write_text(said, encoding="utf-8")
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


def compared(states: list[str]) -> tuple[list, dict]:
    rows, count = [], {"solves": 0, "errors": [0, 0], "one-sided": 0}
    for state in states:
        was, now = (dict(json.loads((folder / f"{state}.json").read_text(encoding="utf-8"))["solves"]) for folder in (OUT["base"], OUT["work"]))
        for key, old in was.items():
            new = now.get(key)
            count["solves"] += 1
            count["errors"][0] += failed(old)
            count["errors"][1] += new is not None and failed(new)
            if new is None or (dps(old) is None) != (dps(new) is None):
                count["one-sided"] += 1
            elif old != new and dps(old) is not None:
                rows.append({"team": int(key[1:].split("|")[0]), "state": state, "was": dps(old), "now": dps(new),
                             "moved": dps(new) / dps(old) - 1, "other": old[0] != new[0]})
    return sorted(rows, key=lambda row: -abs(row["moved"])), count


def catalog_json(which: str) -> dict:
    request = SCRATCH / f"catalog_{which}.req"
    request.write_text('{"catalog":true}\n')
    return json.loads(answered(which, "solve", request))


def catalog_of(which: str) -> tuple[list, dict]:
    """A side's own teams, and how many rotations each loadout has at each sequence."""
    cat = catalog_json(which)
    return [team["members"] for team in cat["teams"]], {loadout["id"]: loadout["rotations"] for loadout in cat["loadouts"]}


def whys(which: str, requests: list[str]) -> list[str | None]:
    """Of each request for one build, why its fight stops."""
    replies = replied(which, [[request] for request in requests])[0]
    return [reply["error"] if "error" in reply else best(reply)[8] if failed(reply) else None for reply, in replies]


def turned(states: list[str], whys=whys) -> tuple[int, list]:
    """How many rotations both sides have, and those that only one of them can play."""
    (teams, had), (teams_now, has) = catalog_of("base"), catalog_of("work")
    asked, requests = [], []
    for state in states:
        for key, solve in json.loads((OUT["base"] / f"{state}.json").read_text(encoding="utf-8"))["solves"]:
            team, flat = int(key[1:].split("|")[0]), solve[0]
            if not flat or team >= len(teams_now) or teams[team] != teams_now[team]:
                continue
            picks = [dict(weapon=weapon, echo=echo, mainstat=mainstat, sequence=sequence, refine=refine, highSubs=bool(flags & 2),
                          matrix=bool(flags & 1)) for weapon, echo, mainstat, sequence, refine, flags in itertools.batched(flat, 6)]
            counts = [min(of[loadout][pick["sequence"]] for of in (had, has)) for (loadout, _), pick in zip(teams[team], picks)]
            for rotations in itertools.product(*map(range, counts)):
                build = [{**pick, "rotation": rotation} for pick, rotation in zip(picks, rotations)]
                asked.append((team, ".".join(map(str, rotations)), state))
                requests.append(json.dumps({"team": teams[team], "builds": [build]}))
    found = {}
    for (team, rotation, state), was, now in zip(asked, whys("base", requests), whys("work", requests)):
        if (was is None) != (now is None):
            found.setdefault((team, rotation, now is not None, now or was), []).append(state)
    return len(asked), [(*key, in_states) for key, in_states in found.items()]


def mean(rows: list) -> str:
    return f"{100 * sum(row['moved'] for row in rows) / len(rows):+.3f}%" if rows else "-"


def diff(top: int, features: list[str]) -> None:
    run_of("base")
    states = states_of("base")
    (SCRATCH / "catalog.json").unlink(missing_ok=True)
    copied("work")
    was = run_of("base")
    solved(built(ROOT, ROOT / "engine" / "target", features), "work", states, features, was.get("teams"), was.get("asked", "all"))
    report(states, top)


def report(states: list[str], top: int, ends: int = 0, rotations: tuple[int, list] | None = None) -> None:
    """Of `ends`, the most that moved up and the most down in place of the `top` that moved most."""
    tried, turns = rotations or turned(states)
    rows, count = compared(states)
    teams, of = catalog()
    up, down = [row for row in rows if row["moved"] > 0], [row for row in rows if row["moved"] < 0]
    was = run_of("base")
    print(covers(was.get("teams"), was.get("asked", "all"), len(teams), states))
    has = [run_of(which).get("features") or "none" for which in ("base", "work")]
    if has != ["none", "none"]:
        print(f"features: {has[0]} -> {has[1]}")
    print(f"{count['solves']} solves, {len(rows)} moved in {len({row['team'] for row in rows})} teams: {len(up)} up (mean {mean(up)}), "
          f"{len(down)} down (mean {mean(down)}), {sum(row['other'] for row in rows)} with another build")
    print(f"errors {count['errors'][0]} -> {count['errors'][1]}, a build on one side only: {count['one-sided']}")
    stops, plays = ([turn for turn in turns if turn[2] == side] for side in (True, False))
    print(f"{tried} rotations tried: " + ", ".join(f"{sum(len(turn[4]) for turn in of)} {said} in {len({turn[0] for turn in of})} teams"
                                                   for of, said in ((stops, "played before and stop now"), (plays, "stopped before and play now"))))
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
    for row in up[:ends] + down[:ends] if ends else rows[:top]:
        print(f"{row['team']:5d} {' / '.join(names(teams[row['team']], of))} | {row['state']} | {row['was']:.1f} -> {row['now']:.1f} "
              f"{100 * row['moved']:+.3f}%{' other build' if row['other'] else ''}")
    lines = {}
    for team, rotation, stopped, why, in_states in stops + plays:
        lines.setdefault((team, stopped, why, ", ".join(in_states)), []).append(rotation)
    shown = MOST_TURNED if ends else len(lines)
    for (team, stopped, why, in_states), which in itertools.islice(lines.items(), shown):
        print(f"{team:5d} {' / '.join(names(teams[team], of))} | rotation {', '.join(which)} | {in_states} | "
              f"{'stops now' if stopped else 'plays now, stopped before'}: {why}")
    if len(lines) > shown:
        print(f"... {len(lines) - shown} more lines of rotations")


def teams_of(asked: list[str]) -> None:
    teams, of = catalog()
    for at, team in enumerate(teams):
        if all(any(ask.lower() in name.lower() for name in names(team, of)) for ask in asked):
            print(f"{at:5d} {' / '.join(names(team, of))}")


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


def traced(team: int, state: str) -> dict:
    teams, of = catalog()
    builds = SCRATCH / "builds.txt"
    builds.write_text(build_line(team, state, teams) + "\n")
    print(f"{team} {' / '.join(names(teams[team], of))} | {state} | {builds.read_text().strip()}")
    lines = {}
    for which in ("base", "work"):
        said = answered(which, "trace", builds)
        lines[which] = said.splitlines()
        (SCRATCH / f"trace_{which}.txt").write_text(said, encoding="utf-8")
    return lines


def trace(team: int, state: str, around: int) -> None:
    lines = traced(team, state)
    first = next((at for at, (a, b) in enumerate(zip(lines["base"], lines["work"])) if a != b), None)
    if first is None and len(lines["base"]) == len(lines["work"]):
        print(f"the two traces are the same ({SCRATCH / 'trace_work.txt'})")
        return
    first = min(len(lines["base"]), len(lines["work"])) if first is None else first
    for which in ("base", "work"):
        print(f"-- {which}, rows {first + 1 - around // 3} to {first + around}, of {len(lines[which])} ({SCRATCH / f'trace_{which}.txt'})")
        for at in range(max(0, first - around // 3), min(len(lines[which]), first + around)):
            print(f"{'>' if at == first else ' '} {lines[which][at][:170]}")
        print(f"  {lines[which][-1][:170]}")


def casts_of(lines: list, name: str) -> list[tuple[int, str]]:
    rows = [[part.strip() for part in line.split("|")] for line in lines]
    found = [(row[0].split(" ", 2), row[1]) for row in rows if len(row) > 2 and row[2] == "cast"]
    return [(int(frame), f"{who}: {press}") for (frame, _, who), press in found if name.lower() in who.lower()]


def casts(team: int, name: str, state: str, top: int) -> None:
    lines = traced(team, state)
    was, now = (casts_of(lines[which], name) for which in ("base", "work"))
    if not was and not now:
        sys.exit(f"no cast of {name or 'anyone'} in either: not in the team, nor a state that was solved ({', '.join(states_of('base'))})")
    rows, behind, same = [], 0, 0
    for tag, a, b, c, d in difflib.SequenceMatcher(None, [said for _, said in was], [said for _, said in now], autojunk=False).get_opcodes():
        if tag == "equal":
            for (old, said), (new, _) in zip(was[a:b], now[c:d]):
                if new - old != behind:
                    rows.append(f"{old:6d} {new:6d} {new - old:+5d}  {said}")
                same += new - old == behind
                behind = new - old
        else:
            rows += [f"{old:6d}      -        {said}" for old, said in was[a:b]] + [f"     - {new:6d}        {said}" for new, said in now[c:d]]
    print(f"{len(was)} casts before, {len(now)} after; {same} as far behind as the one before them, left out")
    print("\n".join(["before  after", *rows[:top]]) if rows else "no cast differs")
    if len(rows) > top:
        print(f"... {len(rows) - top} more: --top")
    for which in ("base", "work"):
        print(f"  {lines[which][-1][:170]}")


def pays(team: int, name: str, state: str, top: int) -> None:
    lines = traced(team, state)
    presses, hits = {}, {}
    for side, which in enumerate(("base", "work")):
        for line in lines[which]:
            row = [part.strip() for part in line.split("|")]
            if len(row) < 5 or name.lower() not in row[0].split(" ", 2)[2].lower():
                continue
            (frame, _, who), press, kind, damage = row[0].split(" ", 2), row[1], row[2], float(row[3].split()[0])
            of = presses.setdefault((who, press), [[0, 0, 0], [0, 0, 0]])[side]
            of[kind != "cast"] += 1
            of[2] += damage
            hits.setdefault((who, press, kind), ([], []))[side].append((frame, damage))
    if not presses:
        sys.exit(f"nothing of {name or 'anyone'} in either: not in the team")
    moved = sorted((of for of in presses.items() if of[1][0] != of[1][1]), key=lambda of: -abs(of[1][1][2] - of[1][0][2]))
    print(f"{len(moved)} of {len(presses)} presses differ\n{'damage':>11} {'before':>11} {'after':>11}   casts     hits  press")
    for (who, press), (was, new) in moved[:top]:
        at = next((f"; first {kind}, at {a[0]}: {a[1]:.1f}, at {b[0]}: {b[1]:.1f}" for (of, said, kind), (old, now) in hits.items()
                   if (of, said) == (who, press) for a, b in zip(old, now) if a[1] != b[1]), "")
        print(f"{new[2] - was[2]:+11.0f} {was[2]:11.0f} {new[2]:11.0f} {was[0]:3d}>{new[0]:<3d} {was[1]:4d}>{new[1]:<4d} {who}: {press}{at}")
    if len(moved) > top:
        print(f"... {len(moved) - top} more: --top")
    for which in ("base", "work"):
        print(f"  {lines[which][-1][:170]}")


class Both:
    def __init__(self, *files) -> None:
        self.files = files

    def write(self, text: str) -> None:
        for file in self.files:
            file.write(text)

    def flush(self) -> None:
        for file in self.files:
            file.flush()


def main() -> None:
    sys.stdout.reconfigure(encoding="utf-8")
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("command", choices=("base", "diff", "keep", "trace", "casts", "pays", "teams", "clean"))
    parser.add_argument("team", nargs="?")
    parser.add_argument("of", nargs="*", help="[name] [state]")
    parser.add_argument("--head", action="store_true")
    parser.add_argument("--teams", help="for `base`: names, numbers, sample or all, a comma between")
    parser.add_argument("--states", help="for `base`: four, all, or names with a comma between")
    parser.add_argument("--features")
    parser.add_argument("--no-default-features", action="store_true")
    parser.add_argument("--keep", action="store_true")
    parser.add_argument("--to", type=Path)
    parser.add_argument("--top", type=int)
    parser.add_argument("--around", type=int, default=18)
    args = parser.parse_intermixed_args()
    if args.command == "clean":
        shutil.rmtree(SCRATCH, ignore_errors=True)
        print(f"deleted {SCRATCH}")
        return
    if (args.teams or args.states) and args.command != "base":
        parser.error("--teams and --states are for `base`: the rest goes by what that solved")
    if args.command == "base" and (why := unnamed(args.teams, args.states)):
        sys.exit(why)
    features = ["--no-default-features"] * args.no_default_features + (["--features", args.features] if args.features else [])
    if features and args.command not in ("base", "diff"):
        parser.error("--features is for `base` and `diff`: the rest goes by what those built")
    SCRATCH.mkdir(parents=True, exist_ok=True)
    if args.command == "base":
        base("HEAD" if args.head else args.team, states_asked(args.states), features, args.teams)
    elif args.command == "diff":
        with open(args.to or os.devnull, "w", encoding="utf-8", newline="\n") as file, contextlib.redirect_stdout(Both(sys.stdout, file)):
            diff(args.top or 15, features)
        if args.keep:
            keep()
    elif args.command == "keep":
        keep()
    elif args.command == "teams" and args.team:
        teams_of([args.team, *args.of])
    elif not (args.team or "").isdigit():
        sys.exit(f"{args.command} <team>: its number, which `teams <name>` lists")
    else:
        run_of("base"), run_of("work")
        known = states_of("base")
        states = [of for of in args.of if of in known]
        rest = " ".join(of for of in args.of if of not in states)
        state = states[-1] if states else "default"
        if state not in known:
            sys.exit(f"{state} was not solved, only {', '.join(known)}: name one")
        if args.command in ("casts", "pays"):
            (casts if args.command == "casts" else pays)(int(args.team), rest, state, args.top or 40)
        elif rest:
            sys.exit(f"{rest} was not solved, only {', '.join(known)}: `base --states` has others solved")
        else:
            trace(int(args.team), state, args.around)


if __name__ == "__main__":
    main()
