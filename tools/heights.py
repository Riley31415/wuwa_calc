"""Holds the heights a kit states (`above(1000): never` in its `presses!`) against how high its rotations have her: which
a rotation breaks, and which it comes near.

    python tools/heights.py                       # the best build of every team that tools/solves.py solved last, in its states
    python tools/heights.py jiyan 1209 [...]      # only the teams these resonators are in, by name or id
    python tools/heights.py lupa --walk           # and every cast with the height it is made at, a team in one state
    python tools/heights.py --near 150            # what is near: that many cm (100)
    python tools/heights.py --top 40              # that many lines of what is near (20)
    python tools/heights.py --heights <folder>    # another folder of heights than web/dist/heights

First: `python tools/solves.py base --teams all --states four` (or fewer) or `diff`, whose last side is traced, and once for each version of the game the data export's
`frames.exe live all --heights <this repo>/web/dist/heights` (`docs/extract/inputs.md`). It prints and writes nothing. Ends with 1
where a stated height is broken.

It walks each trace cast by cast and carries every member's height from press to press: what the play cast has done with it by the
frame of the next cast, the fall of gravity where nothing else moves her, and at a swap the height of whoever left, or how she is
placed beside them while that one's skill plays on. The game measures from the middle of the body, so half its height is added."""
import argparse
import json
import re
import subprocess
import sys
from collections import defaultdict
from functools import cache
from pathlib import Path

import solves

GRAVITY, FPS, RIDE, REACH, BELOW, RADIUS, HANDED = 1960, 60, 2.15, 2.4, 100, 25, 1000
DODGES = {-2: "100003", -1: "100004"}


class Heights:
    """One resonator's: how high each play has her on each frame, pressed on the ground, or over where it began in the air."""

    def __init__(self, told: dict) -> None:
        self.jump, self.half, self.plays = told["jump"], told.get("halfHeight") or 0, told["plays"]

    def of(self, press: dict) -> list[tuple[dict, int]]:
        if press["cast"] == "Jump" and press["position"] == "Grounded":
            return [({"from": 0, "ground": self.jump}, 0)]
        if press["cast"] == "AirDodge" and not press["plays"]:
            skill = DODGES.get(press["priority"], "")
            return [(play, 0) for key, play in self.plays.items() if key.startswith(skill + " ")][:1]
        if press["input"] == "Echo":
            return [({"airFrom": 0, "air": [0], "airSpeed": 0}, 0)]
        found = [(self.plays.get(" ".join(key.split(" ")[:2])), begins) for key, begins in zip(press["plays"], press["begins"])]
        return [(play, begins) for play, begins in found if play and begins is not None]


def arrival(height: float, speed: float, plays_on: bool, left: dict, comes: dict) -> tuple[float, float]:
    """How high and how fast she comes in with no Intro: `Stance` in `engine/src/engine/height.rs`."""
    above = height + left["halfHeight"] - comes["halfHeight"]
    if height <= 0 or plays_on and height + RIDE <= left["stepHeight"] + REACH:
        return 0, 0
    return (max(above - BELOW, RADIUS - RIDE), 0) if plays_on else (max(above, 0), max(-HANDED, min(speed, HANDED)))


def fallen(height: float, speed: float, frames: int) -> float:
    return height + speed * frames / FPS - GRAVITY * (frames / FPS) ** 2 / 2


def on(plays: list, kind: str, frame: int) -> tuple[float, float] | None:
    """How high the plays have her on a frame of the press, and how fast she rises: none where they do not say."""
    found = None
    for play, begins in plays:
        path, first = play.get(kind), play.get("from" if kind == "ground" else "airFrom", 0)
        at = frame - begins - first
        if not path or at < 0:
            continue
        if at < len(path) - 1:
            found = path[at], (path[at + 1] - path[at]) * FPS
        else:
            speed, past = play.get(kind + "Speed", 0), at - len(path) + 1
            if play.get("goesOn") and kind == "air":
                step = path[-1] - path[-2] if len(path) > 1 else 0
                found = path[-1] + step * past, step * FPS
            else:
                found = fallen(path[-1], speed, past), speed - GRAVITY * past / FPS
    return found


def free(play: dict) -> int:
    """For how many frames gravity alone moves her from the press on: the speed she came with counts as long."""
    path = play.get("air", [])
    return next((at - 1 for at, height in enumerate(path) if abs(height - fallen(0, 0, at)) > 1), 10 ** 6)


def after(plays: list, press: dict, height: float, speed: float, frames: int) -> tuple[float, float]:
    """Her height and speed so many frames into a press made at this height. 0 is the ground."""
    if press["cast"] == "Intro" or height <= 0:
        height, speed = on(plays, "ground", frames) or (0, 0)
        return (height, speed) if height >= 1 or press["ends"] == "Midair" else (0, 0)
    began = on(plays, "air", 0)
    if not began:
        return (0, 0) if press["ends"] == "Grounded" else (height, 0)
    slides = min((begins for _, begins in plays), default=0) < 0
    lead = free(plays[0][0])
    bound = min((play["bound"] + begins for play, begins in plays if play.get("bound") is not None), default=10 ** 6)
    flown = {at + begins for play, begins in plays for at, in play.get("flies", ())}
    for frame in range(1, frames + 1):
        over, rate = on(plays, "air", frame) or (0, 0)
        if frame < bound:
            here = height + over - (began[0] if slides else 0) + speed * min(frame, lead) / FPS
        else:
            here = over
        if here < 0 and frame in flown:
            # the ground holds her up
            height, here = height - here, 0
        elif here <= (-RIDE if frame < bound else 0):
            return 0, 0
    return (max(here, 1), rate + (speed if frames < lead else 0)) if frames else (height, speed)


@cache
def stated(root: Path, resonator: str) -> dict[int, str]:
    for file in root.glob("engine/src/resonators/*/*.rs"):
        text = file.read_text(encoding="utf-8")
        if f"presses!({resonator}," in re.sub(r"\s", "", text):
            return {int(cm): said for cm, said in re.findall(r"above\((\d+)\): (always|never)", text)}
    return {}


def thresholds(asked: object) -> set[int]:
    if not isinstance(asked, list):
        return set()
    own = {asked[at + 1] for at, word in enumerate(asked[:-1]) if word == "above" and isinstance(asked[at + 1], int)}
    return own.union(*(thresholds(part) for part in asked))


def asks(root: Path, resonator: str) -> dict[str, set[int]]:
    """By button, the heights its branches ask."""
    path, found = root / f"data/inputs/{resonator}.json", defaultdict(set)
    if path.is_file():
        for table in json.loads(path.read_text(encoding="utf-8")).values():
            for event, rows in table.items():
                if isinstance(rows, list):
                    found[event.split(" ")[0]] |= thresholds([row.get("when", []) for row in rows if isinstance(row, dict)])
    return found


def button(press: dict) -> str:
    return re.sub("Hold$|^Perfect", "", press["input"])


def traces(which: str, wanted: list[str]) -> list[tuple[str, list[str]]]:
    teams, of = solves.catalog()
    lines, told = [], []
    for state in solves.states_of(which):
        picks = json.loads((solves.OUT[which] / f"{state}.json").read_text(encoding="utf-8"))["picks"]
        for team in sorted({int(key[1:].split("|")[0]) for key, pick in picks if pick}):
            members = solves.names(teams[team], of)
            if not wanted or any(want.lower() in name.lower() for want in wanted for name in members):
                lines.append(solves.build_line(team, state, teams))
                told.append(f"{' / '.join(members)} | {state}")
    builds = solves.SCRATCH / "heights.txt"
    builds.write_text("\n".join(lines) + "\n")
    parts = re.split(r"^F .*\n", solves.answered(which, "trace", builds), flags=re.M)[1:]
    builds.unlink()
    return [(name, part.splitlines()) for name, part in zip(told, parts, strict=True)]


def main() -> int:
    sys.stdout.reconfigure(encoding="utf-8")
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("of", nargs="*")
    parser.add_argument("--near", type=float, default=100)
    parser.add_argument("--top", type=int, default=20)
    parser.add_argument("--walk", action="store_true")
    parser.add_argument("--heights", type=Path, default=solves.ROOT / "web/dist/heights")
    args = parser.parse_args()
    if not args.heights.is_dir():
        sys.exit(f"no heights in {args.heights}: the data export's `frames.exe live all --heights {args.heights}`")
    which = "work" if (solves.SCRATCH / "work.json").is_file() else "base"
    solves.run_of(which)
    root = solves.TREE[which]
    kits = json.loads(subprocess.run([str(root / solves.EXE), "kits"], cwd=root / "engine", stdout=subprocess.PIPE, encoding="utf-8").stdout)["kits"]
    ids = {kit["name"]: key for key, kit in kits.items()}
    bodies = json.loads((root / "data/resonators.json").read_text(encoding="utf-8"))
    wanted = [kits[want]["name"] if want in kits else want for want in args.of]
    presses = {name: {press["name"]: press for press in reversed(kits[key]["presses"])} for name, key in ids.items()}
    ends = {name: {press["name"]: press["endSkill"] for press in kits[key]["actions"]} for name, key in ids.items()}
    asked, known = {name: asks(root, key) for name, key in ids.items()}, {}
    told = {str(of["role"]): of for of in (json.loads(path.read_text(encoding="utf-8")) for path in args.heights.glob("*.json"))}
    broken, near, highest, done, casts = defaultdict(set), {}, defaultdict(float), {}, 0
    for team, rows in traces(which, wanted):
        # by member: the press made last, when, and from what height and speed
        last, field = {}, None
        if args.walk:
            print(team)
        for row in rows:
            cells = row.split(" | ")
            if len(cells) < 3 or cells[2] != "cast":
                continue
            real, _, who = cells[0].split(" ", 2)
            press, real = presses.get(who, {}).get(cells[1]), int(real)
            if press is None or press["input"] == "None" and not press["plays"]:
                continue
            if who not in known:
                known[who] = Heights(told.get(ids[who], {"jump": [], "plays": {}}))
            of = known[who]

            def now(member: str) -> tuple[float, float]:
                made, cast_at, height, speed = last[member]
                key = member, made["name"], height, speed, real - cast_at
                if key not in done:
                    done[key] = after(known[member].of(made), made, *key[2:])
                return done[key]

            if field in (None, who):
                height, speed = now(who) if who in last else (0, 0)
            else:
                made, cast_at, *_ = last[field]
                height, speed = now(field)
                plays_on = made["cast"] != "Jump" and real - cast_at < ends[field].get(made["name"], 0)
                height, speed = arrival(height, speed, plays_on, bodies[ids[field]], bodies[ids[who]])
            field, casts = who, casts + 1
            if args.walk:
                print(f"  {real:5} {who}: {press['name']}" + (f" at {height:.0f} cm, {speed:+.0f}" if height > 0 else ""))
            if press["position"] == "Midair" and height <= 0:
                height = 1
            if height > 0 and press["cast"] != "Intro":
                highest[who] = max(highest[who], height)
                for cm in asked[who].get(button(press), ()):
                    says, over = stated(root, ids[who]).get(cm), height + of.half - cm
                    line = f"{who}: {press['name']} at {height + of.half:.0f} cm, asked for {cm} ({says or 'not stated'})"
                    if says and (over >= 0) != (says == "always"):
                        broken[f"{who}: above({cm}): {says}"].add(f"{press['name']} at {height + of.half:.0f} cm, frame {real} | {team}")
                    elif abs(over) <= args.near and abs(over) < near.get(line, (args.near + 1,))[0]:
                        near[line] = abs(over), f"frame {real} | {team}"
            last[who] = press, real, height, speed
    print(f"{which}: {casts} casts of {len(known)} resonators")
    for said, at in sorted(broken.items()):
        print(f"BROKEN {said}: {len(at)} presses\n  " + "\n  ".join(sorted(at)[:5]))
    if not broken:
        print("no stated height is broken")
    print(f"within {args.near:g} cm: {len(near)}")
    for line, (_, at) in sorted(near.items(), key=lambda of: of[1][0])[:args.top]:
        print(f"  {line}, {at}")
    print("highest a press is made: " + ", ".join(
        f"{who} {height + known[who].half:.0f} of {min(set().union(*asked[who].values()))}"
        for who, height in sorted(highest.items(), key=lambda of: -of[1]) if any(asked[who].values())))
    return bool(broken)


if __name__ == "__main__":
    sys.exit(main())
