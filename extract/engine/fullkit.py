"""Writes what an agent needs to write one resonator's kit, as markdown, with a TODO for each section not read
yet. Read: the swap-ins, the skill cast on arriving without an Intro (wuwa_extract docs/game/skills.md "Swap-ins"), on the ground, in
the air and in each state, with its frames and the pressed skill it copies; and the frame data, every skill's plays as
combat/frames/ exports them (wuwa_extract docs/game/framecount.md "The file").

usage: python -I fullkit.py <live|beta|build> <slug | role id | all> ... [--export]   (from extract/engine/)
writes export/out/<build>/combat/kits/<slug>/fullkit.md and fullkit.json, and prints the markdown (all: one line per kit)
--export: the role blueprints exported again (done by itself for a role that has none)
needs: kitbuild (configkit.json); frames (combat/frames/<slug>.json), without which a swap-in has no frames"""
import csv
import glob
import json
import os
import re
import subprocess
import sys

sys.stdout.reconfigure(encoding="utf-8")
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))
from wuwa_extract import EXTRACT, provider  # noqa: E402

SRC = os.path.join(EXTRACT, "export")

UNPAK = os.path.join(SRC, "unpak", "bin", "unpak.exe")
ROLES = "Client/Content/Aki/Character/Role"
# an Intro ready or cooling down, a scripted scene's forced skill; trial dungeons, boss fights and events
NEVER = re.compile(r"功能\.功能制作\.QTE\.(QTE可使用|CD)|角色\.Common\.BUFF通用标识\.无QTE则强制出场技|\.副本\.|Boss战")
ATTRIBUTES = {59: "max energy", 60: "energy", **{61 + 2 * i: f"max forte {i + 1}" for i in range(4)},
              **{62 + 2 * i: f"forte {i + 1}" for i in range(4)}}
PLAY = ("next", "nextEnd", "end", "stay", "then", "starts", "held", "midair", "otherwise", "actor", "timestop", "motionStop",
        "unsure", "missed", "error")
TODO = [
    ("Stats", "Lv90 HP/ATK/DEF, max energy, forte caps, weapon, body", "configkit.json `role`, `stats`"),
    ("Actions", "every press: button, conditions, what it follows, cooldown, multipliers, energy, concerto, off-tune, "
     "forte", "configkit.json `skills`, `buttons`, `combo`, `damage`; kit.py's kit.json"),
    ("Buffs", "effect, duration, stacks, who grants and loses it", "configkit.json `buffs`, `passives`; kitbuffs.py"),
    ("Sequences and inherents", "text beside the buffs and damage rows each one adds", "configkit.json `kitText`"),
    ("Intro and Outro", "Intro variants with their conditions, the handoff frame, the Outro's buff",
     "wuwa_extract docs/game/skills.md \"Intro and Outro\""),
    ("Dodges and Tune Break", "the ones that differ from the body's and the weapon's", "moves/dodges.py; wuwa_extract docs/game/dodges.md"),
]


class Unknown(Exception):
    """A branch on something only the fight knows: run() is tried both ways."""


class Symbol:
    def __init__(self, text):
        self.text = text


def text(value):
    return value.text if isinstance(value, Symbol) else f"{value:g}" if isinstance(value, float) else str(value)


def tag_of(value):
    while isinstance(value, list) and len(value) == 1:
        value = value[0]
    return value


COMPARE = {"GreaterEqual": (">=", lambda a, b: a >= b), "Greater": (">", lambda a, b: a > b),
           "LessEqual": ("<=", lambda a, b: a <= b), "Less": ("<", lambda a, b: a < b),
           "EqualEqual": ("==", lambda a, b: a == b), "NotEqual": ("!=", lambda a, b: a != b)}
MATH = {"Add": ("+", lambda a, b: a + b), "Subtract": ("-", lambda a, b: a - b),
        "Multiply": ("*", lambda a, b: a * b)}


class Machine:
    """One run of a blueprint function's bytecode under assumed answers ({question: bool})."""

    def __init__(self, code, names, assumed):
        self.code, self.names, self.assumed = code, names, assumed
        self.at = {s["StatementIndex"]: i for i, s in enumerate(code)}
        self.vars = {"isInAir": Symbol("in the air")}
        self.casts = []

    def ask(self, question):
        if NEVER.search(question):
            return False
        if question not in self.assumed:
            raise Unknown(question)
        return self.assumed[question]

    def equal(self, left, right):
        known = [k for k, v in self.assumed.items() if v and k.startswith(f"{left} == ")]
        return known == [f"{left} == {right}"] if known else self.ask(f"{left} == {right}")

    def truth(self, value):
        return self.ask(value.text) if isinstance(value, Symbol) else bool(value)

    @staticmethod
    def name(ref):
        ref = ref.get("ObjectName", "") if isinstance(ref, dict) else str(ref)
        return re.split(r"[:.]", ref.split("'")[1] if "'" in ref else ref)[-1]

    @staticmethod
    def variable(token):
        v = token.get("Variable") or token.get("DestinationProperty") or {}
        v = v if "Token" not in v else v["Variable"]
        return (v.get("Property") or {}).get("Name") or ".".join(v.get("Path", [])) or v.get("Name", "?")

    def value(self, e, on=None):
        kind = e.get("Token", "")
        if kind.endswith("Variable") and "Variable" in e:
            name = self.variable(e)
            return self.vars.get(name, Symbol(name))
        if kind in ("EX_True", "EX_False"):
            return kind == "EX_True"
        if kind == "EX_Self":
            return Symbol("self")
        if kind == "EX_StructConst":
            return [self.value(x) for x in e.get("Properties", e.get("Value", []))]
        if kind in ("EX_ArrayConst", "EX_SetConst"):
            return [self.value(x) for x in e.get("Elements", e.get("Values", []))]
        if kind == "EX_ArrayGetByRef":
            return self.value(e["ArrayVariable"])[self.value(e["ArrayIndex"])]
        if kind.startswith("EX_Context"):
            return self.value(e["ContextExpression"], self.value(e["ObjectExpression"]))
        if kind.endswith("Cast") and "Target" in e:
            return True if e.get("ConversionType") == "CST_ObjectToBool2" else self.value(e["Target"])
        if "Function" in e:
            return self.call(self.name(e["Function"]), e.get("Parameters", []), on)
        if kind == "EX_ObjectConst":
            return Symbol(self.name(e.get("Value")))
        if "Value" in e:
            return e["Value"]
        return Symbol(kind)

    def out(self, parameter, value):
        self.vars[self.variable(parameter)] = value

    def call(self, name, parameters, on):
        if name in ("BreakGameplayTagContainer", "Array_Get") or name.startswith("获取Current"):
            args = [self.value(p) for p in parameters[:-1]]
            self.out(parameters[-1], Symbol(ATTRIBUTES.get(args[1], f"attribute {args[1]}")) if name.startswith("获取")
                     else args[0][args[1]] if name == "Array_Get" else [t for t in args[0]])
            return None
        args = [self.value(p) for p in parameters]
        kind = name.split("_")[0]
        if name == "BeginSkill":
            self.casts.append(int(tag_of(args[1])))
            return True
        if name in ("ContainsTag", "ContainsAnyTag"):
            owner = "its summon" if on and "GetDynamicEntity" in text(on) else ""
            tags = [self.names.get(tag_of(t), tag_of(t)) for t in (args[0][0] if name == "ContainsAnyTag" else [args[1] if len(args) > 1 else args[0]])]
            return any([self.ask(f"{owner}: {t}" if owner else t) for t in tags])
        if name.startswith("MakeLiteralGameplayTagContainer"):
            return tag_container(args[0])
        if name in ("FTrunc", "Conv_VectorDoubleToVector"):
            return args[0]
        if name == "VSize":
            return Symbol("cm to its summon" if "GetActorLocation" in text(args[0]) else f"VSize({text(args[0])})")
        if name == "Not_PreBool":
            return not self.truth(args[0])
        if name == "BooleanAND":
            return self.truth(args[0]) and self.truth(args[1])
        if name == "BooleanOR":
            return self.truth(args[0]) or self.truth(args[1])
        if name == "Array_Length":
            return len(args[0])
        if kind in COMPARE or kind in MATH and len(args) == 2:
            sign, does = (COMPARE.get(kind) or MATH[kind])
            if kind in ("EqualEqual", "NotEqual") and isinstance(args[0], Symbol):
                return self.equal(text(args[0]), text(args[1])) == (kind == "EqualEqual")
            if any(isinstance(a, Symbol) for a in args):
                return Symbol(f"{text(args[0])} {sign} {text(args[1])}")
            return does(*args)
        return Symbol(f"{name}({', '.join(map(text, args))})")

    def run(self):
        flow, i, steps = [], 0, 0
        while i < len(self.code):
            steps += 1
            if steps > 5000:
                raise RuntimeError("a loop that does not end")
            e = self.code[i]
            kind = e["Token"]
            i += 1
            if kind.startswith("EX_Let"):
                self.out(e, self.value(e.get("Expression") or e["AssignmentExpression"]))
            elif kind == "EX_SetArray":
                self.out(e["AssigningProperty"], [self.value(x) for x in e.get("Elements", [])])
            elif kind == "EX_Jump":
                i = self.at[e["CodeOffset"]]
            elif kind == "EX_JumpIfNot":
                if not self.truth(self.value(e["BooleanExpression"])):
                    i = self.at[e["CodeOffset"]]
            elif kind == "EX_PushExecutionFlow":
                flow.append(self.at[e["PushingAddress"]])
            elif kind == "EX_PopExecutionFlow" or (
                    kind == "EX_PopExecutionFlowIfNot" and not self.truth(self.value(e["BooleanExpression"]))):
                if not flow:
                    break
                i = flow.pop()
            elif kind == "EX_Return":
                break
            elif "Function" in e or kind.startswith("EX_Context"):
                self.value(e)
        return self.casts


def tag_container(value):
    return value[0] if len(value) == 1 and isinstance(value[0], list) and value[0] and isinstance(value[0][0], list) else value


def paths(code, names, assumed=None):
    """Every way through the function: [({question: answer}, [skill ids])], answers that change nothing left out."""
    assumed = assumed or {}
    try:
        return [(assumed, Machine(code, names, assumed).run())]
    except Unknown as e:
        found = [p for answer in (True, False) for p in paths(code, names, {**assumed, str(e): answer})]
    merged = True
    while merged:
        merged = False
        for a in found:
            for b in found:
                differ = [k for k in a[0] if a[0][k] != b[0].get(k)]
                if a is not b and a[1] == b[1] and a[0].keys() == b[0].keys() and len(differ) == 1:
                    found = [p for p in found if p is not a and p is not b]
                    found.append(({k: v for k, v in a[0].items() if k != differ[0]}, a[1]))
                    merged = True
                    break
            if merged:
                break
    return found


def load(path):
    with open(path, encoding="utf-8") as f:
        return json.load(f)


def folders(kit, role):
    tables = {t for s in kit["skills"] for t in (s.get("row") or {}).get("tables", [])}
    own = {m[1] for t in tables if (m := re.fullmatch(r"Character/Role/([^/]+/[^/]+)/Data/DT_SkillInfo[^/]*\.json", t))}
    return sorted(own or {f"*/{s['table'].split('/')[0]}" for s in (role or {"skills": {}})["skills"].values()
                          if not s["table"].startswith("common/")})


def blueprints(root, folder):
    return [p for p in sorted(glob.glob(os.path.join(root, *ROLES.split("/"), *folder.split("/"), "BP_*.json")))
            if not re.search(r"_(NPC|UI|Seq)", os.path.basename(p))]


def export(build, root, wanted):
    regex = f"^{ROLES}/({'|'.join(re.escape(w).replace(re.escape('*'), '[^/]+') for w in wanted)})/BP_[^/]*\\.uasset$"
    done = subprocess.run([UNPAK, "export", provider.paks(build), root, regex], capture_output=True, encoding="utf-8",
                          env={**os.environ, "WW_SCRIPTDATA": "1", "WW_CORES": os.environ.get("WW_CORES", "4")})
    if done.returncode:
        raise SystemExit(f"unpak failed:\n{done.stdout[-1500:]}\n{done.stderr[-1500:]}")


def command(path):
    """The blueprint's own FightCommand; a child blueprint without one uses its parent's."""
    return next((e["ScriptBytecode"] for e in load(path) if e.get("Name") == "FightCommand" and "ScriptBytecode" in e), None)


def tag_names(build):
    path = os.path.join(provider.RESULTS, provider.newest_with(build, "tags/tags.tsv", provider.RESULTS), "tags", "tags.tsv")
    with open(path, encoding="utf-8", newline="") as f:
        return {r["tag"]: r["original"] or r["partial"] for r in csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE)}


def granting(kit, name):
    buffs = kit["buffs"]
    return [int(i) for i, b in buffs.items() if name in b.get("GrantedTags", [])]


def frames_of(role, skill):
    s = (role or {"skills": {}})["skills"].get(str(skill))
    return s and {"name": s.get("name"), "castPriority": s.get("castPriority"),
                  "plays": s["plays"]}


def damages(s):
    return [h.get("damage") for p in (s or {}).get("plays", []) for h in p.get("hits", [])]


def twins(role, skill, buttons):
    """The other skills dealing exactly this one's damage rows, pressed ones first, and whether their frames agree."""
    mine = frames_of(role, skill)
    if not damages(mine):
        return []
    out = []
    for other in role["skills"]:
        s = frames_of(role, other)
        if other != str(skill) and damages(s) == damages(mine):
            timing = lambda x: [(p.get("animFrames"), p.get("animPriority"), [(h["hitFrame"], h.get("commitFrame")) for h in p.get("hits", [])]) for p in x["plays"]]  # noqa: E731
            out.append({"skill": int(other), "name": s["name"], "pressed": other in buttons,
                        "sameFrames": timing(s) == timing(mine) and s["castPriority"] == mine["castPriority"]})
    return sorted(out, key=lambda t: not t["pressed"])


def swap_ins(kit, role, names, root):
    buttons = {str(s["id"]) for s in kit["skills"] if s.get("buttons")}
    ways, sources = [], []
    for folder in folders(kit, role):
        for path in blueprints(root, folder):
            code = command(path)
            if not code:
                continue
            found = paths(code, names)
            if not any(casts for _, casts in found):
                continue
            sources.append(os.path.relpath(path, root).replace("\\", "/"))
            for when, casts in found:
                if (when, casts) not in [(w["when"], w["casts"]) for w in ways]:
                    ways.append({"when": when, "casts": casts})
    for w in ways:
        w["grantedBy"] = {k: g for k in w["when"] if (g := granting(kit, k))}
        w["skills"] = [{"id": c, "twins": twins(role, c, buttons), **(frames_of(role, c) or {})} for c in w["casts"]]
    return {"blueprints": sources, "ways": ways}


def play_line(p):
    hits = " ".join(f"{h['hitFrame']}" + (f"(commit {h['commitFrame']})" if "commitFrame" in h else "")
                    + f":{h.get('damage')}" for h in p.get("hits", []))
    extra = "".join(f", {k} {json.dumps(p[k], ensure_ascii=False)}" for k in PLAY if p.get(k) not in (None, [], False))
    return (f"    - {p.get('montage')}: animFrames {p.get('animFrames')}, animPriority {json.dumps(p.get('animPriority'))}, "
            f"hits {hits or 'none'}{extra}")


def condition(when):
    air = when.get("in the air")
    rest = [("" if yes else "not ") + f"`{k}`" for k, yes in when.items() if k != "in the air"]
    return ", ".join([{True: "midair", False: "grounded", None: "anywhere"}[air], *rest])


def markdown(kit, role, found):
    lines = [f"# {kit['role']['display']} ({kit['role']['id']})", "", "## Swap-ins",
             "The skill cast on swapping in with no Intro; none is cast with no target, or while the resonator is still",
             "on the field finishing a move. In the kit: `also: &[Input::SwapIn]`, or `on_input(&IT, Input::SwapIn)` where",
             "the frames are its own.", ""]
    if not found["ways"]:
        lines.append("No role blueprint with a FightCommand found.")
    for w in found["ways"]:
        lines.append(f"- **{condition(w['when'])}**: " + (", ".join(str(c) for c in w["casts"]) or "casts nothing"))
        lines += [f"  - `{tag}` is granted by buff {', '.join(map(str, ids[:6]))}" for tag, ids in w["grantedBy"].items()]
        for s in w["skills"]:
            if "plays" not in s:
                lines.append(f"  - {s['id']}: no frame data")
                continue
            lines.append(f"  - {s['id']} {s['name']}, castPriority {s['castPriority']}")
            lines += map(play_line, s["plays"])
            lines += [f"    - same damage as {t['skill']} {t['name']}{' (pressed)' if t['pressed'] else ''}, "
                      f"{'the same' if t['sameFrames'] else 'other'} frames" for t in s["twins"][:4]]
    lines += ["", "## Frame data", "`end`: the EndSkill notify, when a Tune Break can come out of a Liberation or an Intro.",
              "`stay`: how long the resonator is on the field after swapping out, where it is not `end`.", ""]
    for i, s in (role or {"skills": {}})["skills"].items():
        plays = [p for p in s["plays"] if "animFrames" in p or p.get("hits")]
        if plays and not s["table"].startswith("common/"):
            lines += [f"- {i} {s['name']}, castPriority {s['castPriority']}", *map(play_line, plays)]
    if not role:
        lines.append("None: run combat/frames first.")
    for title, what, source in TODO:
        lines += ["", f"## {title}", f"TODO: {what}. Until then: {source}"]
    return "\n".join(lines) + "\n"


def main():
    args = [a for a in sys.argv[1:] if a != "--export"]
    if len(args) < 2:
        raise SystemExit(__doc__)
    build = provider.build(args[0])
    folder = provider.out(build, "combat")
    listed = load(os.path.join(folder, "viewer", "kits.json"))
    chosen = [k for k in listed if "all" in args[1:] or {k["slug"], str(k["role"])} & set(args[1:])]
    if not chosen:
        raise SystemExit(f"no kit in {build}'s kits.json is named {' or '.join(args[1:])}: run kitbuild first")
    root = os.path.join(folder, "roleblueprints")
    kits = {k["slug"]: load(os.path.join(folder, "kits", k["slug"], "configkit.json")) for k in chosen}
    framed = {slug: os.path.join(folder, "frames", f"{slug}.json") for slug in kits}
    roles = {slug: load(p) if os.path.exists(p) else None for slug, p in framed.items()}
    missing = sorted({f for slug, kit in kits.items() for f in folders(kit, roles[slug]) if "--export" in sys.argv or not blueprints(root, f)})
    if missing:
        export(build, root, missing)
    names = tag_names(build)
    for slug, kit in kits.items():
        found = swap_ins(kit, roles[slug], names, root)
        page = markdown(kit, roles[slug], found)
        for name, body in (("fullkit.md", page), ("fullkit.json", json.dumps({"slug": slug, "role": kit["role"]["id"],
                                                  "swapIns": found, "todo": [t[0] for t in TODO]}, ensure_ascii=False, indent=1))):
            with open(os.path.join(folder, "kits", slug, name), "w", encoding="utf-8", newline="\n") as f:
                f.write(body)
        print(page if len(chosen) == 1 else f"{slug}: " + ("; ".join(f"{condition(w['when'])}: {w['casts']}"
                                                                    for w in found["ways"]) or "none"))


if __name__ == "__main__":
    main()
