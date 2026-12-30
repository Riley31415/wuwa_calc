"""Writes the calculator's generated frames, one JSON file per resonator, from the export:
extract/data/actions/<resonator id>.json (docs/extract/actions.md),
and what every resonator is, their kit written or not: extract/data/resonators.json.

usage: python -I actions.py [<slug or id> ...] [--build live|beta|<build>] [--calc <a copy of this repo>] [--kits <folder>] [--to <folder>]   (from extract/engine/)
no name: the files that are already there; `all`: every resonator; --build: live by default; --kits: the calculator's kits,
which name the bullets and damage rows to write (its engine/src/resonators); --to: in place of import
first: frames.exe <build> all, kitbuild <build> all, combat/kit/inputs.py <build>"""
import argparse
import glob
import json
import math
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from look import game  # noqa: E402
from wuwa_extract import ROOT, provider  # noqa: E402
from engine.rows import IDS, MODE, RATIOS, STATS, number  # noqa: E402
from look.who import signed  # noqa: E402

HIDES_BREAK = {"战斗状态.技能限制.5713a400", "功能.逻辑状态标识.6067066e.af898fe9"}
HOLDS = {"角色.Common.BUFF通用标识.不能切人": "swap", "角色.BaseRole.状态通用标识.输入硬直": "input", "战斗状态.输入限制.禁止闪避": "dodge",
         "战斗状态.输入限制.禁止跳跃": "jump"}
BLOCKS = {*HOLDS.values(), "echo"}
OUTRO_BUFF = "功能.功能制作.QTE.连携技能触发效果"
STAYS_ON_SWAP = "角色.Common.切人不隐藏"
TUNE_BREAK, PASSIVE = 13, 14
LEVEL = 10
BASE = {"LifeMax": "BaseHp", "Atk": "BaseAtk", "Def": "BaseDef"}
# configkit.py's names of DamageType, and the numbers EAttackType has no name for (wuwa_extract docs/game/kits.md)
TYPES = {"Auto": "Basic", "Cast": "Heavy", "Ultra": "Liberation", "QTE": "Intro", "NormalSkill": "Skill", "PhantomSkill": "Echo",
         7: "Outro", 10: "Status", 12: "Rupture", 14: "Hack", 15: "Concord"}
ELEMENTS = [None, "Glacio", "Fusion", "Electro", "Aero", "Spectro", "Havoc"]
WEAPONS = [None, "Broadblade", "Sword", "Pistols", "Gauntlets", "Rectifier"]
SKILL_TABLE = re.compile(r"/([^/]+)/Data/(DT_SkillInfo[^/]*)$|/Data/Fight/(DT_Common_Role_SkillInfo)$")
NAMED = re.compile(r'"((?:bullet|damage) \d+)"')
GAUGES = "forte1", "forte2", "forte3"
ORDER = "starts", "then", "otherwise"
NAMES = {"Physical": "Physical", "Ice": "Glacio", "Fire": "Fusion", "Thunder": "Electro", "Wind": "Aero", "Light": "Spectro", "Dark": "Havoc"}
SCALINGS = {"Atk": "Atk", "LifeMax": "Hp", "Def": "Def"}
SUBTYPES = {0: "Coordinated", 1001: "AeroErosion", 1002: "ElectroFlare", 1003: "GlacioChafe", 1004: "FusionBurst", 1005: "SpectroFrazzle", 1006: "HavocBane"}
# ESkillGenreName
CASTS = {0: "Basic", 1: "Heavy", 2: "Skill", 3: "Liberation", 4: "Intro", 5: "DodgeCounter", 6: "GroundDodge", 7: "PerfectDodge",
         9: "Echo", 11: "AirDodge", 12: "Outro", 13: "TuneBreak"}
# started by no button of the role's own: the swap (RoleQteComponent), the Tune Break (RoleBreakWeaknessComponent)
SYSTEMS = {4: "Intro", 12: "SwapOut", 13: "TuneBreak"}
INPUTS = {"Basic", "BasicHold", "Skill", "SkillHold", "Liberation", "LiberationHold", "Dodge", "Jump"}


def outro(play, skill):
    """RoleQteComponent.UseExitSkill casts it by an event as its resonator leaves."""
    return skill["genre"] == PASSIVE and any(tag == STAYS_ON_SWAP and start == 0 for tag, start, _ in play.get("tags", []))


def gains(play, gauges):
    """What a play gives past its hits: {kind: amount} on its cast, {kind: [[frame, amount], ...]} after it. A cast that empties
    the Energy spends all of it, and one that spends a Forte gauge's most empties it."""
    cast, later = {}, {}
    for kind, frame, *amount in play.get("effects", []):
        amount = amount[0] if amount else None
        if kind == "energy" and amount == "all":
            if kind not in gauges:
                continue
            amount = -gauges[kind]
        elif kind.startswith("gauge") and isinstance(amount, float) and amount <= -gauges.get(kind, math.inf):
            amount = "all"
        kind = kind.replace("gauge", "forte")
        if isinstance(amount, float):
            amount = int(amount)
        if frame <= play.get("starts", 0):
            if kind != "heal" and amount is not None and cast.get(kind) != "all":
                cast[kind] = amount if amount == "all" else cast.get(kind, 0) + amount
            continue
        rows = later.setdefault(kind, [])
        if kind == "heal" and rows and frame - rows[-1][0] <= 1:
            continue
        if rows and rows[-1][0] == frame and isinstance(amount, int) and isinstance(rows[-1][-1], int) and len(rows[-1]) == 2:
            rows[-1][1] += amount
        else:
            rows.append([frame] if amount is None else [frame, amount])
    return cast, {kind: rows for kind, rows in later.items() if rows}


def clears_break(play, skill, total):
    """What the press does to the Tune Break button where its time stop alone does not say it."""
    if outro(play, skill):
        return None
    stop, camera = play.get("timestop"), play.get("camera")
    spans = [(tag, end) for tag, _, end in play.get("tags", [])] + skill.get("holds", [])
    forbid = max((total if end < 0 else end for tag, end in spans if tag in HIDES_BREAK), default=None)
    if forbid is not None:
        return min(forbid, total)
    if stop:
        return False if camera is None else None
    return camera


PER_HIT = {"energy": "Energy", "concerto": "ElementPower", "offtune": "WeaknessLvl",
           "forte1": "SpecialEnergy1", "forte2": "SpecialEnergy2", "forte3": "SpecialEnergy3"}


# on the field, in combat
FIGHTING = ("行为状态.逻辑状态.前台", "行为状态.逻辑状态.进入战斗")


READING = re.compile(r"[<>=]=?-?[\d.]+$")
NONE_LEFT = re.compile(r"((?<!!)=0|<1)$")


def holds(play):
    return " + ".join(part for part in (play.get("held") or "").split(" + ") if not NONE_LEFT.search(part))


STATE = re.compile(r"(.+?)(?:([<>]=?|=)(-?[\d.]+))?")


def when(play):
    """What picks a play over the others of its skill, in the words of the inputs' conditions; none for another mode's."""
    out = []
    for part in filter(None, (play.get("held") or "").split(" + ")):
        of, sign, n = STATE.fullmatch(part).groups()
        sign = "==" if sign == "=" else sign
        if of.startswith("gauge"):
            out.append([of.replace("gauge", "forte"), sign, number(float(n))])
        elif MODE.fullmatch(game.names().name(of)):
            return None
        elif NONE_LEFT.search(part):
            out.append(["not", "tag", signed(of)])
        else:
            out.append(["count", signed(of), sign, number(float(n))] if sign else ["tag", signed(of)])
    return out


def fits(when, held):
    """Whether a play holding a tag meets a branch's condition: `HasAllTag <tags>`, `NotHasAnyTag <tags>`..."""
    kind, *tags = when.split()
    return (any if "Any" in kind else all)(tag in held or tag in FIGHTING for tag in tags) != kind.startswith("Not")


def leveled(kit):
    """The damage rows, each with the level it is dealt at (RoleSkillData.GetReferencedSkillLevel)."""
    levels = {str(damage): min(LEVEL, skill["maxLevel"]) for skill in kit["kitText"]["skills"] for damage in skill["damage"]}
    return {damage: row | {"id": int(damage), "level": levels.get(damage, 1)} for damage, row in kit["damage"].items()}


def dealt(rates, damage, held):
    """The damage row a hit deals by: one that only switches hands on to the branch the play meets."""
    row = rates.get(str(damage), {})
    for branch in row.get("branches") or []:
        if fits(branch["when"], held) and (to := dealt(rates, branch["dmg"], held)).get("RateLv"):
            return to
    return row


def pressed(skill, inputs):
    return {"cast": CASTS.get(skill["genre"]), "input": SYSTEMS.get(skill["genre"]) or next((i for i in inputs if i in INPUTS), None)}


def landed(play, rates):
    rows = [(dealt(rates, h["damage"], holds(play)), h) for h in play.get("hits", [])]
    return [(row, h) for row, h in rows if any(row.get("RateLv") or []) and row["type"] in TYPES]


def hit(row, h):
    levels = row["RateLv"]
    out = {"hitFrame": h["hitFrame"], "commitFrame": h.get("commitFrame"), "mv": levels[min(row["level"], len(levels)) - 1]}
    out.update((name, (row.get(field) or [0])[0]) for name, field in PER_HIT.items())
    out["type"] = TYPES[row["type"]]
    out["element"], out["scaling"] = NAMES.get(row["element"]), SCALINGS.get(row["scaling"])
    out["subtype"] = next((SUBTYPES[of] for of in row.get("subType") or [] if of in SUBTYPES), None)
    out["damage"] = row["id"]
    return {k: v for k, v in out.items() if v or k in ("hitFrame", "mv") or k == "commitFrame" and v is not None}


def skill_tables(build):
    """Every skill table's asset, by the name the frame export gives the table."""
    game.use(build)
    tables = {f"{found[1] or 'common'}/{found[2] or found[3]}": path for path in game.listing() if (found := SKILL_TABLE.search(path))}
    game.ready(list(tables.values()), "the skill tables")
    return tables


def recharges(configs):
    """The cooldown of each skill that has one, in the game's seconds (WorldSkillCdData.InitSkillCdCommon). A later stage of
    several has none, whatever its row says (CharacterSkillCdComponent.InitSkillCdBySkillInfo)."""
    first = {skill_id: config for skill_id, config in configs.items() if config["SectionCount"] - config["SectionRemaining"] <= 1}
    groups = [config["ShareGroupId"] for config in first.values()]
    out = {skill_id: {"cooldownSeconds": 0} for skill_id in configs}
    for skill_id, config in first.items():
        delay, charges, group = config["CdDelay"], config["MaxCount"], config["ShareGroupId"]
        out[skill_id] = {"cooldownSeconds": number(config["CdTime"])} | ({"cooldownDelay": number(delay)} if delay else {}) | (
            {"charges": charges} if charges > 1 else {}) | ({"cooldownGroup": group} if group and groups.count(group) > 1 else {})
    return out


def next_stage(skill, config):
    """The skill's next stage and the frames of its own it can be pressed on (MultiSkillData.StartMultiSkill)."""
    if config["SectionCount"] < 2 or "nextSkill" not in skill:
        return {}
    return {"nextSkill": skill["nextSkill"], "nextWindow": skill["nextWindow"][0]}


def order(play):
    """Where its montage stands among those of the press: the frame it begins on and the one it hands on to the next, as the export
    has them, so that one's `then` is another's `starts`."""
    return {k: play[k] for k in ORDER if play.get(k)}


def aloft(play, held, total):
    """While she is in the air when it was pressed on the ground, and when she touches it when it was pressed in the air."""
    air = [[held(start), min(held(end), total)] for start, end in play.get("air", []) if held(start) < total]
    lands = held(play["lands"]) if "lands" in play else total
    return {"air": air or None, "lands": lands if lands < total else None}


def timed(skills, tables):
    configs = {skill_id: game.table(tables[skill["table"]])[skill_id]["CooldownConfig"] for skill_id, skill in skills.items()}
    cooldowns = recharges({skill_id: config for skill_id, config in configs.items() if "cooldown" in skills[skill_id]})
    return {skill_id: cooldowns.get(skill_id, {}) | next_stage(skills[skill_id], config) for skill_id, config in configs.items()}


def move(play, skill, rates, gauges, inputs, seconds):
    cast, effects = gains(play, gauges)
    stamina = effects.pop("stamina", [])
    if spent := round(skill.get("stamina", 0)) + cast.pop("stamina", 0):
        cast["stamina"] = spent
    none = [[0, 0]]
    (start, end), (_, stop) = play.get("motionStop", none)[0], play.get("timestop", none)[0]
    end = min(end, stop)

    def held(frame):
        return end if start < frame < end else frame

    total = held(next(play[k] for k in ("end", "then", "length") if k in play))
    stamina = [[held(frame), amount] for frame, amount in stamina if frame < total]
    rates_on = [[start, held(end), round(rate), *midair] for start, end, rate, *midair in play.get("staminaRate", [])]
    window, retry = (held(play[k]) if k in play else None for k in ("next", "breakPoint"))
    levels, level = {}, math.inf
    for frame, to in play["animPriority"].items():
        at = held(int(frame)) if to < level else int(frame)
        if at < total and to != level:
            levels[at or play.get("starts", 0)] = to
        level = to
    buff = next((t[1] for t in play.get("tags", []) if t[0] == OUTRO_BUFF), None)
    blocks = {k: v for k, v in play.get("blocks", {}).items() if k in BLOCKS}
    for tag, end in skill.get("holds", []):
        if tag in HOLDS:
            blocks[HOLDS[tag]] = max(blocks.get(HOLDS[tag], 0), min(total, total if end < 0 else end))
    stay = held(play["stay"]) if "stay" in play else total
    hits = landed(play, rates)
    out = {**pressed(skill, inputs), **order(play), "castPriority": skill["castPriority"] or None, **seconds, "chainFrame": window if window is not None and window < total else None,
           "breakPoint": retry if retry is not None and retry < total else None, "endSkill": total, "fieldFrames": stay if stay != total else None, "qteFrames": buff, "blocks": blocks or None,
           "animPriority": levels, "timestop": play.get("timestop", [None])[0], "motionStop": play.get("motionStop", [None])[0],
           "clearsBreak": clears_break(play, skill, total), **aloft(play, held, total),
           "stamina": stamina or None, "staminaRate": rates_on or None,
           "hits": [hit(row, h) for row, h in hits] or None, "onCast": cast or None, "effects": effects or None}
    return {k: v for k, v in out.items() if v is not None}


def struck(play, rates):
    """The hits of what no montage carries: nothing cuts them, so all are committed at the launch."""
    hits = [hit(row, h | {"commitFrame": 0}) for row, h in landed(play, rates)]
    return {"endSkill": 0, "hits": hits} if hits else None


def named(folder):
    found = {}
    for path in glob.glob(os.path.join(folder, "**", "*.rs"), recursive=True):
        with open(path, encoding="utf-8") as f:
            source = f.read()
        for key in NAMED.findall(source):
            found.setdefault(key, []).append(source)
    return found


def strays(role, rates, wanted):
    out = {}
    for key, sources in wanted.items():
        kind, which = key.split()
        play = role["unplaced"].get(which, {}) if kind == "bullet" else {"hits": [{"hitFrame": 0, "damage": which}]}
        if any(re.search(rf"\bM{role['role']}\b", source) for source in sources) and (frames := struck(play, rates)):
            out[key] = frames
    return out


def moves(role, rates, inputs, tables):
    out, states, times = {}, {}, timed(role["skills"], tables)
    for skill_id, skill in role["skills"].items():
        # its own table also holds skills numbered under another role, and dodges and the like at six digits
        own = skill_id.startswith(str(role["role"])) or len(skill_id) > 6 and not skill["table"].startswith("common/")
        if not own and skill["genre"] != TUNE_BREAK:
            continue
        seconds = times[skill_id]
        for play in skill["plays"]:
            if not play.get("montage"):
                if not (frames := struck(play, rates)):
                    continue
                frames |= seconds
            elif "animPriority" not in play:
                continue
            else:
                frames = move(play, skill, rates, dict(role["gauges"]), inputs.get(skill_id, []), seconds)
            key = " ".join(filter(None, (skill_id, play.get("montage"))))
            held = (play.get("held") or "").split(".")[-1].replace("gauge", "forte")
            names, state = ("midair" if play.get("midair") else None, held), when(play)
            if READING.search(held):
                if frames in (row for of, row in out.items() if of == key or of.startswith(f"{key} ")):
                    continue
                names = reversed(names)
            for name in filter(None, names):
                if out.get(key, frames) != frames:
                    key += f" {name}"
            base, n = key, 2
            while out.get(key, frames) != frames:
                key, n = f"{base} {n}", n + 1
            if key in out and states.get(key) != state:
                states[key] = None
            else:
                out[key], states[key] = frames, state
    return {key: frames | ({"when": states[key]} if states.get(key) else {}) for key, frames in out.items()}


def talent(stat, value, ratio):
    name, tag = (RATIOS[stat], None) if ratio else STATS[IDS[stat]]
    return (name, tag), value * 100 if ratio else value / 100


def moved(plays):
    """The Forte gauges some play fills or spends: the others have a maximum too, which stands for nothing."""
    return {kind for play in plays.values() for part in (play.get("onCast", {}), play.get("effects", {}), *play.get("hits", [])) for kind in part}


def identity(kit, plays):
    """A mech's RoleInfo has its pilot's element, its property row its own."""
    of, role, used = kit["stats"][0], kit["role"], moved(plays)
    caps = [of["base"].get(f"SpecialEnergy{kind[-1]}Max", 0) if kind in used else 0 for kind in GAUGES]
    base = of.get("unrounded") or of["growth"][-1]
    lines = [[to, number(round(base[name], 4))] for name, to in BASE.items() if base[name]]
    if boost := of["base"].get("WeaknessMastery"):
        lines.append(["TBB", boost])
    talents = {}
    for node in kit["kitText"]["nodes"]:
        for p in node.get("property") or []:
            key, value = talent(p["id"], p["value"], p["ratio"])
            talents[key] = talents.get(key, 0) + value
    return {"element": ELEMENTS[of["base"]["ElementPropertyType"]], "weapon": WEAPONS[role["weaponType"]], "body": role["body"],
            "energy": of["base"].get("EnergyMax", 0), "forte": caps,
            "stats": lines, "talents": [[name, number(round(value, 3))] + ([tag] if tag else []) for (name, tag), value in talents.items()]}


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("slugs", nargs="*")
    parser.add_argument("--build", default="live")
    parser.add_argument("--calc", default=str(ROOT))
    parser.add_argument("--kits", help="the calculator's src/resonators, which name the bullets and damage rows to write")
    parser.add_argument("--to")
    args = parser.parse_args()
    build = provider.build(args.build)
    source, to = os.path.join(provider.EXPORTS, build, "combat", "frames"), args.to or os.path.join(args.calc, "extract", "data")
    actions = os.path.join(to, "actions")

    def files(folder):
        return {os.path.basename(p)[:-len(".json")] for p in glob.glob(os.path.join(folder, "*.json")) if ".raw." not in p}

    roles = {slug: json.load(open(os.path.join(source, f"{slug}.json"), encoding="utf-8")) for slug in sorted(files(source) - {"echoes"})}
    wanted = set(args.slugs) or files(actions)
    chosen = {slug: role for slug, role in roles.items() if wanted == {"all"} or wanted & {slug, str(role["role"])}}
    if unknown := wanted - {"all"} - {name for slug, role in chosen.items() for name in (slug, str(role["role"]))}:
        sys.exit(f"not in {build}: {', '.join(sorted(unknown))}")
    kits = args.kits or os.path.join(args.calc, "engine", "src", "resonators")
    if not os.path.isdir(kits):
        sys.exit(f"no kits in {kits}")
    os.makedirs(actions, exist_ok=True)

    def write(folder, name, rows):
        with open(os.path.join(folder, f"{name}.json"), "w", encoding="utf-8", newline="\n") as f:
            f.write("{\n" + ",\n".join(f"  {json.dumps(key, ensure_ascii=False)}: {json.dumps(row)}" for key, row in rows.items()) + "\n}\n")

    with open(os.path.join(os.path.dirname(source), "inputs.json"), encoding="utf-8") as f:
        inputs = json.load(f)
    tables = skill_tables(args.build)
    asked, every, out = named(kits), {}, {}
    for slug, role in roles.items():
        with open(os.path.join(os.path.dirname(source), "kits", slug, "configkit.json"), encoding="utf-8") as f:
            kit = json.load(f)
        rates = leveled(kit)
        plays = moves(role, rates, inputs, tables)
        every[str(role["role"])] = identity(kit, plays)
        out[slug] = plays | strays(role, rates, asked)
    if lost := asked.keys() - {key for plays in out.values() for key in plays}:
        sys.exit(f"named by a kit, not in {build}: {', '.join(sorted(lost))}")
    for slug, role in chosen.items():
        write(actions, role["role"], out[slug])
    write(to, "resonators", dict(sorted(every.items())))
    print(f"{len(chosen)} from {build} into {to}")


if __name__ == "__main__":
    main()
