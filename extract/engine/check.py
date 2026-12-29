"""Compares the exported frames with the kits: each action that hits is matched to the play whose hits carry the
same multipliers, then its hit frames, window and end are subtracted. A play's hits that match by multiplier but
not by frame are what to look at; docs/extract/actions.md "Checking against the calculator" says which gaps are expected.

usage: python -I check.py <live|beta|build> [<resonator> ... | shared | echoes] [--calc <a copy of this repo>]   (from extract/engine/)
  no kit: one line per kit and why actions have no play; with kits: every action of theirs; shared: the dodges and Tune
  Breaks that differ; echoes: every echo press"""
import collections
import glob
import itertools
import json
import os
import re
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from wuwa_extract import ROOT, provider  # noqa: E402

LEVEL = 9  # the skill level a kit's multipliers are written at, from 0
LEVELS = {"mech": (0, 2, 4)}  # its Intro, Exploration and Annihilation skills at their caps
ROLE = re.compile(r'"role":\s*(\d+)')


def multipliers(rows, damage, at, depth=0):
    row = rows.get(str(damage), {})
    levels = row.get("RateLv")
    out = {levels[min(i, len(levels) - 1)] for i in at} if levels else set()
    if depth < 4:
        for branch in row.get("branches") or []:
            out |= multipliers(rows, branch["dmg"], at, depth + 1)
    return out - {0}


def near(options, value):
    return any(abs(o - value) <= max(2, .002 * value) for o in options)


def pair(options, wanted):
    left, order = list(range(len(options))), []
    for value in wanted:
        i = next((i for i in left if near(options[i], value)), None)
        if i is None:
            return None
        left.remove(i)
        order.append(i)
    return order


def reason(plays, unplaced, wanted):
    missing = [v for v in wanted if not any(near(o, v) for p in plays for o in p[2])]
    if any(pair(p[2], wanted) for p in plays):
        return "the play has more hits"
    if missing:
        return "bullet no play launches" if all(any(near(o, v) for o in unplaced) for v in missing) else "multiplier not found"
    return "hits of several plays"


MOVES = {"ground forward": "100001", "ground back": "100002", "air forward": "100003", "air back": "100004",
         "perfect forward": "100006", "perfect back": "100007"}


def gaps(play, action):
    hits, wanted = play.get("hits", []), action["bullets"]
    return [h["hitFrame"] - b["hitFrame"] for h, b in zip(hits, wanted)] if len(hits) == len(wanted) else None


def marks(play, offset=0):
    """A play's window and end, as a kit writes them: no window where it opens on the end or past it."""
    start, end = play.get("next"), play["end"] if play.get("end") is not None else play.get("length")
    start, end = start and start - offset, end if end is None else end - offset
    return (None if start is None or end is not None and start >= end else start), end


def shared(kits, folder, named):
    count = collections.Counter()
    for kit, entry in sorted(kits.items()):
        path = os.path.join(folder, "frames", f"{kit}.json")
        if named and kit not in named or not entry.get("moves"):
            continue
        skills = json.load(open(path, encoding="utf-8"))["skills"]
        for move, skill in MOVES.items():
            play = next((p for p in skills.get(skill, {"plays": []})["plays"] if "animFrames" in p and "actor" not in p), None)
            if not play or move not in entry["moves"]:
                continue
            count["dodges"] += 1
            ours, theirs = marks(play), (entry["moves"][move]["chain"], entry["moves"][move]["total"])
            count["dodges off"] += ours != theirs
            if ours != theirs:
                print(f"  {kit} {move} dodge: window and end {ours}, kit {theirs}")
        breaks = [p for s in skills.values() if s["genre"] == 13 for p in s["plays"] if p.get("hits")]
        for action in entry.get("tuneBreaks") or []:
            found = min(((g, p) for p in breaks if (g := gaps(p, action)) is not None), key=lambda x: max(map(abs, x[0])), default=None)
            count["Tune Breaks"] += 1
            stops = lambda x: [list(v) for v in (x.get(k) or [] for k in ("timestop", "motionStop"))]  # noqa: E731
            if found and not any(found[0]) and marks(found[1])[1] == action["endSkill"] and [s[0] if s else [] for s in stops(found[1])] == stops(action):
                continue
            count["Tune Breaks off"] += 1
            if not found:
                print(f"  {kit} {action['name']}: no Tune Break with {len(action['bullets'])} hits")
                continue
            print(f"  {kit} {action['name']}: end {marks(found[1])[1]}, kit {action['endSkill']}; hits {found[0]}; stops {stops(found[1])}, kit {stops(action)}")
    print("shared: " + ", ".join(f"{v} {k}" for k, v in count.items()))


def standing(plays, midair):
    """The plays of a press from the air or the ground: the export has the air's only where they differ."""
    ground, air = [p for p in plays if not p.get("midair")], [p for p in plays if p.get("midair")]
    played = {p.get("montage") for p in air}
    return air + [p for p in ground if p.get("otherwise") and p.get("montage") not in played] if midair and air else ground


def body(play, plays, casts):
    """The resonator's own play behind one of a companion: in the same skill, or in the one that casts it."""
    return play if "actor" not in play else next((p for p in plays + casts if "actor" not in p and "animFrames" in p), play)


def blocks(play, action):
    game, kit = play.get("blocks", {}), action["blocks"]
    return [f"{name} {game.get(name, 0)}, kit {kit.get(name) or 0}" for name in ("swap", "input", "dodge", "jump", "echo", "morph", "arrival")
            if abs(game.get(name, 0) - (kit.get(name) or 0)) > 1]


def pressed(plays):
    parts = list({(p.get("actor"), p.get("montage")): p for p in reversed(plays) if "error" not in p and not p.get("otherwise")}.values())[::-1]
    free = next((p for p in parts if "next" in p or "end" in p), parts[-1] if parts else None)
    return free and {**free, "parts": len(parts), "hits": [h for p in parts for h in p.get("hits", [])]}


def echoes(kits, folder):
    game = json.load(open(os.path.join(folder, "frames", "echoes.json"), encoding="utf-8"))
    count = collections.Counter()
    for number, entry in sorted(kits.items(), key=lambda x: x[1]["name"]):
        echo = game["echoes"].get(number)
        for i, action in enumerate(entry["actions"]):
            count["echo presses"] += 1
            play = pressed(game["skills"][str(echo["chain"][i])]["plays"]) if echo and i < len(echo["chain"]) else None
            label = action["name"].removeprefix("Echo - ")
            if not play:
                count["no play"] += 1
                print(f"  {label}: no montage (skill {echo and echo['skill']})")
                continue
            anim = f"animation {play['animFrames']}, kit {action['endSkill']}; " if echo["transforms"] else ""
            count["same length"] += bool(anim) and abs(play["animFrames"] - action["endSkill"]) <= 1
            count["transforms"] += bool(anim)
            off = gaps(play, action)
            count["hits within 1"] += off is not None and max(map(abs, off), default=0) <= 1
            count["hits within 3"] += off is not None and max(map(abs, off), default=0) <= 3
            window = next((int(f) for f, level in action["animPriority"] if level == 4), 0) if echo["transforms"] else 0
            stage = game["skills"][str(echo["chain"][i])]["plays"][0].get("next", 0) if window or i + 1 < len(entry["actions"]) else 0
            other = blocks(play, action) if echo["transforms"] else []
            if abs(stage - window) > 1:
                other.append(f"next stage {stage}, kit {window}")
            count["same blocks"] += bool(anim) and not other
            ours = " ".join(str(h["hitFrame"]) for h in play.get("hits", []))
            print(f"  {label}: {anim}hits {ours or 'none'}, kit {' '.join(str(b['hitFrame']) for b in action['bullets'])}{'; ' + '; '.join(other) if other else ''}")
    print("echoes: " + ", ".join(f"{v} {k}" for k, v in count.items()))


def presses(role, rows, at):
    """Every play of a resonator that hits, from the ground (False) and the air (True); `play` is the resonator's own, `whole` the
    press where it has several montages."""
    out, casting = {False: [], True: []}, collections.defaultdict(list)
    for skill in role["skills"].values():
        for play in skill["plays"]:
            for cast, _ in play.get("casts") or []:
                casting[str(cast)].append(play)
    for skill_id, skill in role["skills"].items():
        for midair, plays in out.items():
            parts = standing(skill["plays"], midair)
            whole = pressed(parts)
            whole = whole if whole and whole["parts"] > 1 else None
            for play in parts + ([whole] if whole else []):
                hits = [(h, multipliers(rows, h["damage"], at)) for h in play.get("hits", [])]
                hits = [h for h in hits if h[1]]
                if hits:
                    plays.append({"skill": skill_id, "montage": play.get("montage"), "play": body(play, parts, casting[skill_id]), "whole": whole,
                                  "hits": [h for h, _ in hits], "options": [m for _, m in hits], "starts": play.get("starts", 0)})
    return out


def match(action, plays):
    """The play a kit's action is, by its multipliers and then the nearest hit frames. `offset`: the frame of the play the action's
    0 is at; `gaps`, `commits`, `chain`, `total`: export minus kit."""
    wanted, best = [b["mv"] for b in action["bullets"]], None
    for entry in plays:
        order = pair(entry["options"], wanted) if len(entry["hits"]) == len(wanted) else None
        for offset in {0, entry["starts"]} if order else ():  # a kit can have a press's later part as an action of its own
            gaps = [entry["hits"][i]["hitFrame"] - offset - b["hitFrame"] for i, b in zip(order, action["bullets"])]
            if best is None or max(map(abs, gaps)) < max(map(abs, best["gaps"])):
                chain, total = (None if a is None or b is None else a - b for a, b in
                                zip(marks(entry["play"], offset), (action["chainFrame"], action["endSkill"])))
                commits = [launched(entry["hits"][i]) - offset - launched(b) for i, b in zip(order, action["bullets"])]
                best = {**entry, "offset": offset, "gaps": gaps, "commits": commits, "chain": chain, "total": total}
    return best


def calculator(folder, calc=None):
    crate = os.path.join(calc or str(ROOT), "engine")
    out = json.loads(subprocess.run(["cargo", "run", "--quiet", "--profile", "quick", "--", "kits"], cwd=crate, stdout=subprocess.PIPE, check=True, encoding="utf-8").stdout)
    names = {}
    for path in glob.glob(os.path.join(folder, "frames", "*.json")):
        with open(path, encoding="utf-8") as file:
            role = ROLE.search(file.read(400))
        if role and not path.endswith(".raw.json"):
            names[role[1]] = os.path.basename(path)[:-len(".json")]
    return {**out, "kits": {names[role]: kit for role, kit in out["kits"].items() if role in names}}


def paired(build, named=(), kits=None):
    folder = os.path.join(provider.EXPORTS, provider.build(build), "combat")
    for kit, entry in sorted((kits or calculator(folder)["kits"]).items()):
        if named and kit not in named:
            continue
        role = json.load(open(os.path.join(folder, "frames", f"{kit}.json"), encoding="utf-8"))
        rows = json.load(open(os.path.join(folder, "kits", kit, "configkit.json"), encoding="utf-8"))["damage"]
        at = LEVELS.get(kit, (LEVEL,))
        plays = presses(role, rows, at)
        unplaced = [multipliers(rows, b, at) for b in role["unplaced"]]
        for action in entry["actions"]:
            stand = plays[action.get("midair", False)]
            found = match(action, stand)
            cause = None if found else reason([(None, None, p["options"]) for p in stand], unplaced, [b["mv"] for b in action["bullets"]])
            yield kit, action, found, cause


def launched(hit):
    return hit["hitFrame"] if hit.get("commitFrame") is None else hit["commitFrame"]


def shown(gap):
    return "none" if gap is None else f"{gap:+d}"


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    args = sys.argv[1:]
    calc = None
    if "--calc" in args:
        i = args.index("--calc")
        calc = args[i + 1]
        del args[i:i + 2]
    if not args:
        raise SystemExit(__doc__)
    folder, named = os.path.join(provider.EXPORTS, provider.build(args[0]), "combat"), args[1:]
    calc = calculator(folder, calc)
    kits = calc["kits"]
    if named == ["echoes"]:
        return echoes(calc["echoes"], folder)
    if named == ["shared"]:
        return shared(kits, folder, [])
    total, why = collections.Counter(), collections.Counter()
    for kit, actions in itertools.groupby(paired(args[0], named, kits), key=lambda a: a[0]):
        count = collections.Counter()
        for _, action, found, cause in actions:
            count["actions"] += 1
            if not found:
                why[cause] += 1
                if named:
                    print(f"  {action['name']}: no play, {cause}")
                continue
            worst = max(map(abs, found["gaps"]))
            count["matched"] += 1
            count["hits within 1"] += worst <= 1
            count["hits within 3"] += worst <= 3
            count["launches within 3"] += max(map(abs, found["commits"])) <= 3
            swap = [(x.get("blocks") or {}).get("swap") or 0 for x in (found["play"], action)]
            count["swap blocks"] += any(swap)
            count["swap blocks within 1"] += any(swap) and abs(swap[0] - swap[1]) <= 1
            for mark, name in (("chain", "windows"), ("total", "ends")):
                count[name] += found[mark] is not None
                count[f"{name} within 1"] += found[mark] is not None and abs(found[mark]) <= 1
            if named:
                print(f"  {action['name']}: {found['skill']} {found['montage']}, window {shown(found['chain'])}, end {shown(found['total'])}, hits {' '.join(f'{g:+d}' for g in found['gaps'])}, launches {' '.join(f'{g:+d}' for g in found['commits'])}{f', swap block {swap[0]}, kit {swap[1]}' if abs(swap[0] - swap[1]) > 1 else ''}")
        total += count
        print(f"{kit}: " + ", ".join(f"{v} {k}" for k, v in count.items()))
    print("\nall: " + ", ".join(f"{v} {k}" for k, v in total.items()))
    print("no play: " + ", ".join(f"{v} {k}" for k, v in why.most_common()))


if __name__ == "__main__":
    main()
