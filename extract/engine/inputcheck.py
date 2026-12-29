"""Holds each press of the kits against the branch that gives its skill in the exported inputs: its input, its conditions, and its
place among the presses of that input; docs/extract/inputs.md "Checking against the kits" says how to read it.

usage: python -I inputcheck.py [<slug or id> ...] [--build live|beta|<build>] [--data <folder>] [--calc <a copy of this repo>] [--kits <file>]
  (from extract/engine/)   no name: a line per resonator; with names: every press of theirs, and each tag their inputs ask for
  --data: in place of extract/data; --kits: what the calculator's `kits` command wrote, in place of running it"""
import argparse
import collections
import functools
import json
import os
import re
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from engine import inputs  # noqa: E402
from look import game, rows  # noqa: E402
from wuwa_extract import ROOT  # noqa: E402

BUTTONS = {"Basic": "Basic", "BasicHold": "Basic", "Skill": "Skill", "SkillHold": "Skill", "Liberation": "Liberation",
           "LiberationHold": "Liberation", "Dodge": "Dodge", "Jump": "Jump"}
# the common rows' perfect dodges, which a dodge counter comes out of
DODGES = {100005, 100006, 100007}
PERFECT = "角色.Common.技能通用标识.极限闪避"
# what a kit has no word for, and what the engine asks by itself
UNSAID = {"moving", "aiming", "above", "unread", "playing"}
ENGINE = {"window", "ended", "stamina", "energy", "held"}
OPPOSITE = {"ground": "air", "air": "ground"}
POSITION = {"ground": "Grounded", "air": "Midair"}


def flat(condition):
    return condition[1:] if condition[0] == "any" else [condition]


def positive(condition):
    """What is asked and whether it has to stand: a count of none is a tag that does not."""
    if condition[0] == "not":
        return condition[1:], False
    if condition[0] == "count":
        _, tag, sign, n = condition
        return ["tag", tag], not (sign == "<" and n <= 1 or sign in ("==", "<=") and n == 0)
    return condition, True


def turn(condition):
    if condition[0] == "not":
        return condition[1:]
    if condition[0] in OPPOSITE:
        return [OPPOSITE[condition[0]]]
    if len(condition) > 2 and condition[-2] in inputs.OPPOSITE:
        return [*condition[:-2], inputs.OPPOSITE[condition[-2]], condition[-1]]
    return ["not", *condition]


class Role:
    def __init__(self, kit, data, shared):
        self.givers, self.names = inputs.Givers(kit), {int(k): v for of in (shared, data) for k, v in of["tags"].items()}
        self.next, self.events, self.asks = {}, [], set()
        for _, skill, row in rows.tables(kit, rows.SKILLS):
            if skill.isdigit():
                self.next[int(skill)] = (row.get("CooldownConfig") or {}).get("NextSkillId")
        for name, of in data.items():
            if name != "tags":
                self.events.append({k: v for k, v in (shared["BP_InputComponent"] | of).items() if " " in k})
        self.holds_after = {name: of.get("holdAfter", shared["BP_InputComponent"].get("holdAfter", {})) for name, of in data.items() if name != "tags"}

    @functools.cache  # noqa: B019
    def by(self, tag):
        return self.givers.under(self.names[tag])

    def skills_of(self, tag):
        return self.by(tag)["skill"] | self.by(tag)["play"]

    def given(self, branch):
        if "nextStageOf" in branch:
            out, at = [], branch["nextStageOf"]
            while at and at not in out:
                out.append(at)
                at = self.next.get(at)
            return out
        if "skill" not in branch:
            return []
        return range(branch["skill"], branch.get("upTo", branch["skill"] + 4) + 1) if "plusCount" in branch else [branch["skill"]]

    def excludes(self, a, b):
        """Whether two branches cannot both be met."""
        for x in a.get("when", []):
            for y in b.get("when", []):
                if x[0] == "any" or y[0] == "any":
                    continue
                (p, yes), (q, no) = positive(x), positive(y)
                if OPPOSITE.get(p[0]) == q[0] or p == q and yes != no:
                    return True
                if p[0] == q[0] == "tag" and yes and no:
                    one, other = (self.givers.skills(self.names[of[1]]) for of in (p, q))
                    if one and other and not one & other:
                        return True
                if p[0] == q[0] and len(p) > 2 and p[:-2] == q[:-2] and {p[-2], q[-2]} in ({"<", ">="}, {"<=", ">"}) and p[-1] == q[-1]:
                    return True
        return False


def numbers(plays):
    """The skills of plays, by their names in extract/data/actions/; a bullet's own play has none."""
    return [int(of) for of in (key.split()[0] for key in plays) if of.isdigit()]


class Press:
    def __init__(self, said):
        self.said, self.name, self.input = said, said["name"], said["input"]
        self.skills = numbers(said["plays"])
        self.after = {n for of in said["after"] for n in numbers(of["plays"])}
        self.dodge = said["cast"] == "DodgeCounter" or "PerfectDodge" in said["afterCasts"]
        self.chained = bool(said["after"] or said["afterCasts"] or self.dodge)
        self.holds, self.lacks = ({row for e in said[of] for row in e["rows"]} for of in ("holds", "lacks"))
        if self.dodge:
            self.after |= DODGES
        self.found, self.why, self.unsaid, self.split = [], [], set(), []

    def names(self, what, role):
        """Whether one of these rows is the tag or the buff asked for."""
        if what[0] == "buff":
            return lambda of: str(what[1]) in of
        by = role.by(what[1])
        rows_of = {f"tag {what[1]}"} | {str(n) for n in by["buff"]} | {f"skill {n}" for n in by["skill"] | by["play"]}
        return lambda of: bool(rows_of & of)

    def asks(self, condition, role):
        """Whether the press asks for a condition too: True, False for its opposite, None for neither."""
        what, stands = positive(condition)
        kind = what[0]
        if kind in POSITION:
            of = self.said["position"]
            return True if of == POSITION[kind] else None if of == "Any" else False
        if kind == "next stage":
            return True if self.after or self.holds else None
        if kind in ("tag", "buff"):
            named = self.names(what, role)
            held, lacked = named(self.holds), named(self.lacks)
            if kind == "tag":
                name = role.names[what[1]]
                mine = role.givers.skills(name)
                held |= bool(self.after & role.skills_of(what[1])) or self.dodge and name == PERFECT
                lacked |= bool(mine and self.after and not mine & self.after) and not held
            return stands if held else not stands if lacked else None
        if kind.startswith("forte"):
            for bar, sign, n in self.said["needs"]:
                if bar.lower() == kind:
                    return (sign == ">=") == (what[-2] in (">=", ">", "==")) or None if what[-2] in ("==", "!=") else (sign == ">=") == (what[-2] in (">=", ">"))
            return None
        return True


def fitting(event, state, press):
    """Whether an event is how the press's input comes: a tap on press or on a release before the hold's time, a hold after it."""
    button, of = event.split(" ")
    if button != BUTTONS[press.input]:
        return False
    hold = press.input.endswith("Hold")
    held = [c for c in state if c[0] == "held"]
    if of == "release":
        return not held or any((c[1] in (">=", ">")) == hold for c in held)
    return (of == "hold") == hold


def weigh(press, role):
    """The press's best branch: what it asks that the kit does not, the other way round, and the rest of what gives the skill."""
    options = []
    for events in role.events:
        for event, ways in events.items():
            for i, way in enumerate(ways):
                if any(s in press.skills for s in role.given(way)):
                    options.append((events, event, i, way))
    judged = []
    for events, event, i, way in options:
        off, missing = [], []
        for condition in way.get("when", []):
            each = [press.asks(c, role) for c in flat(condition)]
            plain = [positive(c) for c in flat(condition)]
            if any(p[0] in UNSAID for p, _ in plain):
                press.unsaid |= {p[0] for p, _ in plain if p[0] in UNSAID}
            elif all(p[0] in ENGINE for p, _ in plain) or True in each:
                continue
            elif all(p[0] == "tag" and not yes and not any(role.by(p[1]).values()) for p, yes in plain):
                continue
            elif False in each and None not in each:
                off.append(condition)
            elif not (press.chained and plain[0][0][0] in POSITION):
                missing.append(condition)
        judged.append({"events": events, "event": event, "at": i, "way": way, "off": off, "missing": missing, "fits": fitting(event, way.get("when", []), press)})
    press.found = [j for j in judged if j["fits"] and not j["off"]]
    return min(judged, key=lambda j: (not j["fits"], len(j["off"]), len(j["missing"])), default=None)


def told(condition, role):
    kind, *of = condition
    if kind == "any":
        return "(" + " or ".join(told(c, role) for c in of) + ")"
    if kind == "not":
        return "no " + told(of, role)
    if kind in ("tag", "count"):
        name = role.names[of[0]]
        by = role.by(of[0])
        who = "; ".join(f"{k} {', '.join(map(str, sorted(v, key=str)[:4]))}{' and more' if len(v) > 4 else ''}" for k, v in by.items() if v) or "nothing found gives it"
        return f"{name}{' ' + ' '.join(map(str, of[1:])) if kind == 'count' else ''} ({who})"
    return " ".join(map(str, condition))


def extra(press, best, role):
    """What the kit asks that neither the branches of its skill nor those before them do."""
    asked = [positive(c)[0] for j in (press.found or [best]) for way in j["events"][j["event"]][:j["at"] + 1] for of in way.get("when", []) for c in flat(of)]
    kinds, tags, out = {a[0] for a in asked}, [a[1] for a in asked if a[0] == "tag"], []
    for part, effects in (("holds", press.said["holds"]), ("lacks", press.said["lacks"])):
        for e in effects:
            if e["name"] != "No Dash/Dodge" and not any(press.names(a, role)(set(e["rows"])) for a in asked if a[0] in ("tag", "buff")):
                out.append(f"{part} {e['name'] or 'an unnamed effect'} ({', '.join(e['rows']) or 'no row'})")
    if press.said["after"] and "next stage" not in kinds and not any(role.skills_of(t) & press.after for t in tags):
        out.append("after " + ", ".join(of["name"] for of in press.said["after"]))
    if press.dodge and not any(role.names[t] == PERFECT for t in tags):
        out.append("a perfect dodge")
    if press.said["position"] != "Any" and not kinds & set(POSITION):
        out.append(press.said["position"].lower())
    out += [" ".join(map(str, need)) for need in press.said["needs"] if need[0].startswith("Forte") and need[0].lower() not in kinds]
    return out


def extras(press):
    return {f"{part} {e['name']}" for part in ("holds", "lacks") for e in press.said[part]}


def other(said):
    """The same effect asked for the other way round, as a press beside it does where a kit makes two of one branch."""
    part, _, name = said.rpartition(" (")[0].partition(" ")
    return {"holds": "lacks ", "lacks": "holds "}.get(part, "") + name


def judge(press, role, others):
    best = weigh(press, role)
    if not best:
        return "no branch"
    if not best["fits"]:
        press.why.append(("input", f"the kit's {press.input}, the game's {best['event']}"))
    press.why += [("opposite", told(c, role)) for c in best["off"]]
    above = [o for o in others if o.input == press.input and o.said["priority"] > press.said["priority"]]
    for condition in best["missing"]:
        elsewhere = any(condition not in j["way"].get("when", []) for j in press.found if j is not best)
        turned = [turn(c) for c in flat(condition)]
        ranked = any(o.asks(c, role) for o in above for c in turned if positive(c)[0][0] in ("tag", "buff", *POSITION) or c[0].startswith("forte"))
        if not elsewhere and not ranked:
            if condition in (["ground"], ["air"]):
                press.why.append(("less: where it stands", condition[0]))
                continue
            by_buff = press.chained and all(positive(c)[0][0] == "tag" and role.by(positive(c)[0][1])["buff"] for c in flat(condition))
            press.why.append(("less, asked by what it comes after" if by_buff else "less", told(condition, role)))
    more = extra(press, best, role)
    # a buff of the game's that stands for a bar the kit reads itself, or another of the bars
    bars, states = [m for m in more if m.startswith("Forte")], [w for w in press.why if w[0].startswith("less") and ": where" not in w[0] and ("(buff" in w[1] or w[1].startswith("forte"))]
    if bars and states:
        press.why = [w for w in press.why if w not in states] + [("a bar for a state", f"{', '.join(bars)} for {', '.join(s for _, s in states)}")]
        more = [m for m in more if m not in bars]
    split = [m for m in more if any(o is not press and o.input == press.input and set(o.skills) & set(press.skills) and other(m) in extras(o) for o in others)]
    press.split = split
    press.why += [("more", said) for said in more if said not in split]
    press.best = best
    return None


def stood(press, presses, seen=()):
    """Where a press is made from: a chained one that names nowhere, from where what it comes after is."""
    of = press.said["position"]
    if of != "Any" or press in seen:
        return of
    names = {before["name"] for before in press.said["after"]}
    before = {p.said["ends"] if p.said["ends"] != "Any" else stood(p, presses, (*seen, press)) for p in presses if p.name in names}
    return "Midair" if before == {"Midair"} else "Grounded" if press.chained and "Midair" not in before else "Any"


def together(a, b, presses):
    """Whether the kit could have both at once."""
    if {stood(a, presses), stood(b, presses)} == {"Grounded", "Midair"} or a.chained and b.chained and not a.after & b.after:
        return False
    return not (a.holds & b.lacks or b.holds & a.lacks) and a.said["root"] != b.said["root"]


def met(press, way, role):
    """Whether a branch could be met where the kit takes the press: a chained one is taken in the window of what it follows."""
    asked = way.get("when", [])
    return not (press.chained and any(c in (["not", "window"], ["ended"]) for c in asked)) and not any(c[0] != "any" and press.asks(c, role) is False for c in asked)


def places(presses, role):
    """Presses above one the game asks first. Not of a press that asks for what its branch has no word for: that may be the same
    state read another way, which the one below is without."""
    for a in presses:
        for b in presses:
            if any(kind in ("more", "a bar for a state") for kind, _ in a.why) or a.input != b.input or a.said["priority"] <= b.said["priority"] or set(a.skills) & set(b.skills) or not together(a, b, presses):
                continue
            pairs = [(x["at"], y["at"]) for x in a.found for y in b.found if x["events"] is y["events"] and x["event"] == y["event"]
                     and not role.excludes(x["way"], y["way"]) and met(a, y["way"], role) and met(b, x["way"], role)]
            if pairs and all(x > y for x, y in pairs):
                a.why.append(("place", f"above {b.name}, which the game asks first"))


def bridged(role, data, source):
    """Which of the tags its own inputs ask for the kit can answer, each with the first that does."""
    out = {}
    said = {(kind, int(n)) for kind, n in re.findall(r"\b(buff|tag)\((-?\d+)\)", source)}
    for number in map(int, data["tags"]):
        by = role.by(number)
        out[number] = ("named by its tag" if ("tag", number) in said else "granted by a buff it names" if any(("buff", b) in said for b in by["buff"])
                       else "held by a play" if by["play"] else "a skill's own" if by["skill"] else "granted by a buff it does not name" if by["buff"]
                       else "added by an ability" if by["ability"] else "nothing found gives it")
    return out


def calculator(calc):
    crate = os.path.join(calc or str(ROOT), "engine")
    return json.loads(subprocess.run(["cargo", "run", "--quiet", "--profile", "quick", "--", "kits"], cwd=crate, stdout=subprocess.PIPE, check=True, encoding="utf-8").stdout)


def sources(calc):
    out = {}
    for folder, _, files in os.walk(os.path.join(calc or str(ROOT), "engine", "src", "resonators")):
        for file in files:
            with open(os.path.join(folder, file), encoding="utf-8") as f:
                text = f.read()
            for number in re.findall(r"\bresonator!\(\s*(\d+)", text):
                out[number] = text
    return out


def by_plays(kits, ids):
    """Each kit's entry by the resonator most of its plays are of: a Rover's kit has the id of one body and may play the other's."""
    out = {}
    for own, entry in kits.items():
        played = collections.Counter(n for p in entry.get("presses", []) for key in p["plays"] for n in ids if key.startswith(n))
        out[max(played, key=lambda n: (played[n], n == own), default=own)] = own, entry
    return out


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("slugs", nargs="*")
    parser.add_argument("--build", default="live")
    parser.add_argument("--data", default=str(ROOT / "extract" / "data"))
    parser.add_argument("--calc")
    parser.add_argument("--kits")
    args = parser.parse_args()
    game.use(args.build)
    kits = (json.load(open(args.kits, encoding="utf-8")) if args.kits else calculator(args.calc))["kits"]

    def read(name):
        with open(os.path.join(args.data, "inputs", f"{name}.json"), encoding="utf-8") as f:
            return json.load(f)
    shared, source = read("shared"), sources(args.calc)
    total, why, bridge = collections.Counter(), collections.Counter(), collections.Counter()
    known = [k["slug"] for k in game.kits() if str(k["role"]) not in inputs.LEFT_OUT]
    kits = by_plays(kits, [str(game.Kit(slug).id) for slug in known])
    for slug in args.slugs or known:
        kit = game.Kit(slug)
        number = str(kit.id)
        own, entry = kits.get(number, (None, {}))
        if not entry.get("presses"):
            if args.slugs:
                print(f"{kit.slug}: no kit")
            continue
        data = read(number)
        role, count = Role(kit, data, shared), collections.Counter()
        presses = [Press(p) for p in entry["presses"]]
        judged = [p for p in presses if p.input in BUTTONS and p.skills]
        count["not on a button"] = sum(p.input not in BUTTONS for p in presses)
        count["without a play"] = sum(p.input in BUTTONS and not p.skills for p in presses)
        verdicts = {id(p): judge(p, role, judged) for p in judged}
        places(judged, role)
        for p in judged:
            verdict = verdicts[id(p)] or ("differs" if p.why else "merges" if len(p.found) > 1 else "same")
            count[verdict] += 1
            why.update({kind for kind, _ in p.why})
            if args.slugs:
                print(f"  {p.name} ({p.input}, {' '.join(map(str, p.skills))}): {verdict}"
                      + (f", {len(p.found)} branches" if verdict == "merges" else "") + (f"; the kit has no word for {', '.join(sorted(p.unsaid))}" if p.unsaid else ""))
                if p.split:
                    print(f"      one of several of its branch, by: {', '.join(p.split)}")
                for kind, said in p.why:
                    print(f"      {kind}: {said}")
        tags = bridged(role, data, source.get(own, ""))
        bridge.update(tags.values())
        total += count
        print(f"{kit.slug}: " + ", ".join(f"{count[k]} {k}" for k in ("same", "merges", "differs", "no branch", "without a play", "not on a button"))
              + f"; {len(tags)} tags, " + ", ".join(f"{n} {k}" for k, n in collections.Counter(tags.values()).most_common()))
        if args.slugs:
            for tag, by in sorted(tags.items(), key=lambda x: x[1]):
                print(f"  {told(['tag', tag], role)}: {by}")
    print("\nall: " + ", ".join(f"{v} {k}" for k, v in total.most_common()))
    print("differs by: " + ", ".join(f"{v} {k}" for k, v in why.most_common()))
    print("tags: " + ", ".join(f"{v} {k}" for k, v in bridge.most_common()))


if __name__ == "__main__":
    main()
