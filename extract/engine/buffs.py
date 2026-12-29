"""Writes the numbers of every resonator's buffs from the export, by the game's row: extract/data/buffs/<resonator id>.json,
and the cooldowns of their passives beside it: extract/data/passives/<resonator id>.json (docs/extract/gear.md
"Resonators"). What gives a buff and when it works is the kit's to write.

usage: python -I buffs.py [<slug or id> ...] [--build live|beta|<build>] [--calc <a copy of this repo>] [--to <folder>] [--show]   (from extract/engine/)
  no name: every resonator; --show: what each row asks for besides, and the rows not read, in place of writing
  first: frames.exe <build> all, kitbuild <build> all, kitbuild <build> gear"""
import argparse
import collections
import functools
import glob
import json
import math
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from wuwa_extract import EXTRACT, ROOT, provider  # noqa: E402
sys.path.append(str(EXTRACT / "export" / "combat" / "read"))
from csenum import enum  # noqa: E402
from engine import inputs  # noqa: E402
from engine.actions import dealt, holds, leveled  # noqa: E402
from look import game  # noqa: E402
from engine.rows import AMPLIFIES, LASTS, PLAIN, RATES, READ, STATES, STATS, WHOLE, Piece, Unread, number, passive_cooldown, times, works  # noqa: E402

# what a row says that changes none of the numbers written, or that is read here and not for gear
BESIDES = {"StackAppendCount", "BDurationAffectedByBulletTime", "OverflowEffects", "BDenyOverflowApplication", "BClearStackOnOverflow"}
KNOWN = READ | PLAIN | BESIDES | {"origin", "ModifierMagnitude2", "ExtraEffectParametersGrow2", "RelatedAttributeBuffId", "ExtraEffectProbability"}
BY_LEVEL = "ModifierMagnitude", "ModifierMagnitude2", "ExtraEffectParametersGrow1", "ExtraEffectParametersGrow2"
# the stats a resonator's row pays that no gear does. EAttributeType calls the Off-Tune Buildup Rate BreakWeaknessRatio
KIT_STATS = STATS | {"HealedChange": ("HealingReceived", None), "BreakWeaknessRatio": ("OfftuneBuildup", None)}
# the owner's, which the calculator has no use for
NO_STAT = {"DamageReduce"}
TOTALS = {"Atk": "Atk", "LifeMax": "Hp", "Def": "Def"}
GAUGES = {f"SpecialEnergy{n}": f"Forte{n}" for n in range(1, 5)}
# EAttributeType's old names, as EPropertyIndex has them
RENAMED = {"ReactionChange1": "SpecialEnergy5Max", "ReactionChange2": "SpecialEnergy5"}
# ECalculationPolicyType. It lacks 10, which only Rebecca's S6 has: its text raises the whole bonus, from every source
ADD, RATE, FROM, SET, SET_FROM, RATE_FROM, RAISE = 0, 1, 2, 3, 4, 9, 10
# EAttributeBasedFloatCalculationType, of what a value is taken; ESnapAttributeSourceType, whose
VALUE = {0: "base", 1: None, 2: "bonus"}
WHOSE = {0: "giver", 1: None, 2: "attacker", 3: "target"}
ASKS = ("ApplicationTagRequirements", "ApplicationTagIgnores", "ApplicationSourceTagRequirements", "ApplicationSourceTagIgnores", "OngoingTagRequirements", "OngoingTagIgnores",
        "RemovalTagRequirements", "RemovalTagIgnores", "BuffAction", "ExtraEffectCD", "DefaultStackCount", "GrantedTags")
MODES = re.compile(r"肉鸽|Rogue|RoleTower|角色爬塔|系统\.活动|主线专用|任务玩法|副本")
ASKS_FOR = ("GrantedTags", "ApplicationTagRequirements", "ApplicationSourceTagRequirements", "OngoingTagRequirements", "RemovalTagIgnores")
# EBuffActionType: gone or asleep without the tags
WITHOUT = {"3", "4", "7", "8", "103", "104", "107", "108"}
# ExtraEffectDefine: the effects that change a hit or a stat in a way that has no rule here, and those that have one
CHANGES = {"9", "12", "27", "45", "46", "55", "63", "93", "123"}
TOUGH, SQUAD, BINDS = "44", "96", "137"
MODIFY_CD, ADD_LIMIT_COUNT = "49", "71"


# the tags any resonator's rows can give, and not only their own
COMMON = "角色.Common.", "角色.BaseRole."
PLURAL = {"ability": "abilities", "elsewhere": "elsewhere"}


@functools.cache
def granted(tag):
    """Every row of the game that grants a tag or one under it."""
    return {row for name, rows_ in all_granted().items() if f"{name}.".startswith(f"{tag}.") for row in rows_}


@functools.cache
def all_granted():
    out = collections.defaultdict(set)
    for row in game.ask("buff", "1", []).values():
        for tag in row.get("GrantedTags") or []:
            out[game.names().name(tag)].add(int(row["Id"]))
    return out


class Kit(Piece):
    def __init__(self, buffs, givers=None, nodes=()):
        self.buffs, self.bullets, self.press = buffs, set(), None
        self.givers, self.nodes = givers or inputs.Givers(), dict(nodes)
        for row in buffs.values():
            self.givers.add("buff", row["Id"], row.get("GrantedTags") or [])

    @functools.cache  # noqa: B019
    def told(self, tag):
        """A tag, by its name, and what gives it."""
        givers = self.givers.under(name := game.names().name(tag))
        if name.startswith(COMMON) and (others := sorted(granted(name) - {int(i) for i in givers["buff"]})):
            givers["elsewhere"] = others
        node = next((node for of, node in self.nodes.items() if f"{game.names().name(of)}.".startswith(f"{name}.")), None)
        return {"tag": name} | ({"node": node} if node else {}) | {PLURAL.get(kind, f"{kind}s"): sorted(of) for kind, of in sorted(givers.items())}

    def requirements(self, row, hit):
        parts = []
        for kind, para in zip(row.get("ExtraEffectRequirements") or [], row.get("ExtraEffectReqPara") or []):
            try:
                parts += super().requirements({"ExtraEffectRequirements": [kind], "ExtraEffectReqPara": [para]}, hit)
            except Unread:
                parts.append(["requirement", kind, para])
        return [["any", *parts]] if row.get("ExtraEffectReqSetting") == 1 and len(parts) > 1 else parts

    def entry(self, row):
        """All the file has of a row, and what it asks for. One that can't be read says why in place of what it pays."""
        try:
            pays_, asks = self.part(row)
        except Unread as e:
            pays_, asks = {"unread": str(e)}, []
        return pays_ | times(row) | works(row, self.told), asks

    def part(self, row):
        """What it pays. No `stats` where they are not all of it."""
        if pays(row) and (unknown := [k for k in row if k not in KNOWN]) or (unknown := sorted(LASTS & set(row))):
            raise Unread(", ".join(unknown))
        if pays(row) and row.get("ExtraEffectProbability"):
            raise Unread("a chance")
        levels = max(len(row.get(field) or []) if len(set(row.get(field) or [])) > 1 else 1 for field in BY_LEVEL)
        if levels > 1:
            parts = [self.part(row | {field: [row[field][min(level, len(row[field]) - 1)]] for field in BY_LEVEL if row.get(field)}) for level in range(levels)]
            return {"levels": [part for part, _ in parts]}, parts[0][1]
        out, asks = collections.defaultdict(list), []
        if pays(row) and (attribute := row.get("GameAttributeID")):
            policy = row.get("CalculationPolicy") or [ADD]
            self.modifier(out, name_of(attribute), policy, *((row.get(field) or [0])[0] for field in ("ModifierMagnitude", "ModifierMagnitude2")))
        effect, params = str(row.get("ExtraEffectID") or "").split(":")[0], row.get("ExtraEffectParameters") or []
        if effect == "1":
            asks = self.changed(out, row)
        elif effect in AMPLIFIES:
            (_, value, *tag), asks = self.tagged("Amp", row["ExtraEffectParametersGrow1"][0] / 100, None, self.requirements(row, True))
            tag = [tag[0]] if tag[0] else []
            if (key := "#".join(params) or "0") == "0":
                out["stats"].append(["Amp", value, *tag])
            else:
                out["amps"].append([int(key), value, *tag])
        elif effect == TOUGH:
            out["attributes"].append({"attribute": "ToughReduce", "times": number(float(params[0]) / 10000)})
        elif effect == SQUAD and len(params) == 2 and params[1] == "0":
            out["squad"] = {"attribute": int(params[0]), "add": number(row["ExtraEffectParametersGrow1"][0])}
        elif effect == BINDS and params[0] == "0":
            out["binds"] = {"squad": int(params[1]), "buffs": [int(i) for i in params[2].split("#") if i]}
        elif effect in (MODIFY_CD, ADD_LIMIT_COUNT):
            out["recharges"], asks = recharges(effect, params, row), self.requirements(row, False)
        elif effect in CHANGES | {SQUAD, BINDS} or str(row.get("ExtraEffectID")).endswith("server-only"):
            raise Unread(f"effect {row['ExtraEffectID']}")
        related = [str(i) for field in ("RelatedExtraEffectBuffId", "RelatedAttributeBuffId") for i in row.get(field) or []]
        if by := [int(i) for i in related if pays(self.buffs.get(i) or {})]:
            out["with"] = by
        partly = {"converts", "sets", "raises", "amps", "once", "stacksOf"} & set(out) or "with" in out and not out["stats"]
        if partly and out["stats"]:
            out["besides"] = out.pop("stats")
        return ({} if partly else {"stats": out["stats"]}) | {key: of for key, of in out.items() if key != "stats"}, asks

    def modifier(self, out, name, policy, value, plus):
        """BaseAttributeComponent.EvaluateModifiers, its policy as ActiveBuffInternal.SetNonStateModifier takes it."""
        kind = policy[0]
        plain = name in KIT_STATS and name not in NO_STAT
        # a share of its holder's own base value is RATE
        if kind == FROM and name_of(policy[1]) == name in RATES and policy[2:4] == [0, 0] and len(policy) < 6:
            kind, policy = RATE, [RATE]
        if kind in (ADD, RATE, SET, RAISE) and len(policy) == 1:
            if not plain:
                out["attributes"].append({"attribute": name, {RATE: "rate", SET: "set", RAISE: "raise"}.get(kind, "add"): number(value)})
            elif kind == SET:
                out["sets"].append([f"Base{TOTALS[name]}" if name in RATES else KIT_STATS[name][0], *worth(name, value, False)[1:]])
            elif kind == RAISE:
                stat, tag = KIT_STATS[name]
                out["raises"].append([stat, number(value / 100)] + ([tag] if tag else []))
            elif kind == RATE and name not in RATES:
                self.convert(out, name, name, value / 10000, value_of=0)
            else:
                out["stats"].append(worth(name, value, kind == RATE))
        elif kind in (FROM, SET_FROM, RATE_FROM) and len(policy) >= 4:
            least, ratio, most, floors = (policy[5:] + [0] * 4)[:4]
            self.convert(out, name, name_of(policy[1]), value / 10000 / (ratio or 1), least, most, plus, step=ratio if floors == 1 else 0,
                         value_of=policy[3], whose=WHOSE[1 - policy[2]], fixed=any(policy[4:5]), kind=kind)
        else:
            raise Unread(f"attribute {name} by {policy}")

    def changed(self, out, row):
        """CommonSnapshotModify, ModifierCalculator.CalculateValue: what a hit reads in place of the attribute."""
        params, asks = row["ExtraEffectParameters"], self.requirements(row, True)
        counts, stacks = (params[6:7] or [""])[0].split("#"), row.get("StackLimitCount") or 1
        into = out if counts[0] == "1" or counts[0] != "2" and stacks == 1 else collections.defaultdict(list)
        try:
            (line, *_), asks = self.snapshot(row | {"ExtraEffectParameters": params[:6], "StackLimitCount": 1})
            into["stats"].append([part for part in line if part is not None])
        except Unread:
            asks = self.taken(into, row, asks)
        if into is not out:
            into = dict(into)
            if counts[0] == "2":
                out["stacksOf"] = {"buff": int(counts[2])} | ({} if counts[1] == "0" else {"of": "target"}) | into
            else:
                out["once"] = into
        return asks

    def taken(self, out, row, asks):
        who, attribute, policy, limits, source, value_of = (row["ExtraEffectParameters"] + ["0"] * 6)[:6]
        name, value = name_of(int(attribute)), row["ExtraEffectParametersGrow1"][0]
        plus = (row.get("ExtraEffectParametersGrow2") or [0])[0]
        from_, least, most = ([int(n) for n in limits.split("#") if n] + [0] * 3)[:3]
        # ESnapTargetType: 0 and 2 change the attacker's attribute, 1 and 3 the target's
        attackers = who in ("0", "2")
        if attackers and name in KIT_STATS and name not in NO_STAT:
            to = None
        elif not attackers and name == "DamageReduce" and (who == "1" or value < 0):
            to = "DamageReduce", None
        elif name in KIT_STATS and name not in NO_STAT or attackers and name == "DamageReduce":
            raise Unread(f"snapshot {'#'.join(row['ExtraEffectParameters'])}")
        else:
            to = ()
        if policy == "0":
            if to is None:
                stat, value, *tag = worth(name, value, False)
                (*line, tag), asks = self.tagged(stat, value, tag[0] if tag else None, asks)
                out["stats"].append(line + ([tag] if tag else []))
            elif to:
                raise Unread(f"snapshot {'#'.join(row['ExtraEffectParameters'])}")
            else:
                out["attributes"].append({"attribute": name, "add": number(value)})
        elif policy in ("1", "2"):
            asks = self.convert(out, name, name if policy == "1" else name_of(from_), value / 10000, least, most, plus if policy == "2" else 0,
                                value_of=int(value_of), whose=WHOSE[int(source)], to=to, asks=asks)
        else:
            raise Unread(f"snapshot {'#'.join(row['ExtraEffectParameters'])}")
        return asks

    def convert(self, out, name, source, per, least=0, most=0, plus=0, step=0, value_of=1, whose=None, fixed=False, kind=FROM, to=None, asks=()):
        """One attribute made of another. In the calculator's stats where it has both, else in the game's own numbers."""
        asks = list(asks)
        if to is None and name in KIT_STATS and name not in NO_STAT:
            stat, tag = KIT_STATS[name]
            to = (f"Flat{TOTALS[name]}", None) if name in RATES and kind != RATE_FROM else (stat, tag)
        if to:
            read = [f"Base{TOTALS[source]}"] if source in RATES else [GAUGES[source]] if source in GAUGES else [part for part in KIT_STATS.get(source, ()) if part and source not in NO_STAT]
            if not read or kind == SET_FROM:
                raise Unread(f"{name} from {source}")
            (stat, _, tag), asks = self.tagged(to[0], 0, to[1], asks)
            of, into = 1 if source in RATES | WHOLE or source in GAUGES else 100, 1 if stat.startswith("Flat") or stat == "TBB" else 100
            if stat == "ResReduce":
                into = -into
            entry = {"to": [stat] + ([tag] if tag else []), "from": read}
        else:
            of, into = 1, 1
            entry = {"attribute": name, "from": source} | ({SET_FROM: {"by": "set"}, RATE_FROM: {"by": "rate"}}.get(kind) or {})
        per *= of / into * (step / of if step else 1)
        numbers = {"over": least / of, "step": step / of, "per": per, "most": most / into, "plus": plus / into}
        entry |= {key: number(n) for key, n in numbers.items() if n or key == "per"}
        entry |= {key: of for key, of in (("value", VALUE[value_of]), ("of", whose), ("fixed", fixed)) if of}
        out["converts" if to else "attributes"].append(entry)
        return asks


@functools.cache
def attributes():
    return enum(provider.build("live"), "EAttributeType")


def name_of(attribute):
    """An attribute of a row or its number, by its name: the number again where the enum has none."""
    return RENAMED.get(name := attributes().get(attribute, str(attribute)), name)


def worth(name, value, rate):
    """A line of the calculator's, of an attribute's raw value."""
    stat, tag = KIT_STATS[name]
    if name in RATES and not rate:
        stat, value = f"Flat{TOTALS[name]}", value
    elif name not in WHOLE:
        value = -value / 100 if stat == "ResReduce" else value / 100
    return [stat, number(value)] + ([tag] if tag else [])


def pays(row):
    return row.get("GameAttributeID", "Energy") not in STATES or str(row.get("ExtraEffectID") or "").split(":")[0] in {"1", *AMPLIFIES}


def recharges(effect, params, row):
    """What it does to the cooldown of skills (ModifyCd, as CharacterSkillCdComponent.CalcExtraEffectCd reads it) or to how many
    charges they have (ExtraEffectAddSkillLimitCount)."""
    ids = [int(i) for i in params[0].split("#")]
    if effect == ADD_LIMIT_COUNT:
        return [{"skills": [skill], "charges": int(count)} for skill, count in zip(ids, params[1].split("#"))]
    value, kind = row["ExtraEffectParametersGrow1"][0], params[2]
    return [{"genres" if params[1] == "1" else "skills": ids} | ({"times": number(value / 10000)} if kind == "1" else {"add": number(value / 10000 if kind == "2" else value)})]


def held(row):
    """Not EBuffDurationType.Instant, which is on nobody."""
    return bool(row.get("DurationPolicy"))


def for_modes(row):
    """A row of a game mode of its own."""
    tags = [tag for field in ASKS_FOR for tag in row.get(field) or []]
    tags += [tag for kind, *args in (action.split("#") for action in row.get("BuffAction") or []) if kind in WITHOUT for tag in args]
    return "origin" in row or any(map(MODES.search, tags))


def nodes(kit):
    """The sequence each tag of one stands for."""
    for node in kit["kitText"]["chain"]:
        for buff in node.get("buffs") or []:
            yield from ((tag, f"S{node['index']}") for tag in (kit["buffs"].get(str(buff)) or {}).get("GrantedTags") or [])


def simplest(low, high):
    for digits in range(4):
        if (value := math.ceil(low * 10**digits) / 10**digits) <= high:
            return number(value)


def beside(rates, damage, tags):
    """The states a row's own switches ask for beside a sequence's tag."""
    found = []
    for branch in (rates.get(str(damage)) or {}).get("branches") or []:
        kind, *asked = branch["when"].split()
        if kind == "HasAllTag" and tags & set(asked) and (state := [tag for tag in asked if tag not in tags]) and state not in found:
            found.append(state)
    return found


def raised(role, kit):
    """What each sequence multiplies a move by, where the game has the move's rates with the sequence's tag and without. Once where
    one percentage gives every rate to the row's last digit, else by skill, else not at all."""
    rates, out = leveled(kit), {}
    for node in kit["kitText"]["chain"]:
        tags = {tag for buff in node.get("buffs") or [] for tag in (kit["buffs"].get(str(buff)) or {}).get("GrantedTags") or []}
        if not tags:
            continue
        found = collections.OrderedDict()

        def compare(skill, damage, plain, held):
            if not rated(skill, damage, plain, held):
                for state in beside(rates, damage, tags):
                    rated(skill, damage, plain, " + ".join(filter(None, [held, *state])))

        def rated(skill, damage, plain, held):
            with_it, without = dealt(rates, damage, " + ".join([held, *tags])).get("RateLv"), dealt(rates, plain, held).get("RateLv")
            if raises := with_it and without and with_it != without and all(without):
                bounds = [((x - 1) / (y + 1), (x + 1) / (y - 1)) for x, y in zip(with_it, without) if y > 1]
                found.setdefault(skill, []).append((max(b[0] for b in bounds), min(b[1] for b in bounds)))
            return raises

        for skill, of in role["skills"].items():
            for play in of["plays"]:
                held = holds(play)
                bare = " + ".join(part for part in held.split(" + ") if not any(tag in part for tag in tags))
                twin = play if bare == held else next((p for p in of["plays"] if p.get("montage") == play.get("montage") and holds(p) == bare and len(p.get("hits", [])) == len(play.get("hits", []))), {})
                for hit, plain in zip(play.get("hits", []), twin.get("hits", [])):
                    compare(skill, hit["damage"], plain["damage"], bare)
        for bullet, of in role["unplaced"].items():
            for hit in of.get("hits", []):
                compare(f"bullet {bullet}", hit["damage"], hit["damage"], "")

        def percent(bounds):
            low, high = max(b[0] for b in bounds), min(b[1] for b in bounds)
            return simplest(100 * (low - 1), 100 * (high - 1)) if low <= high else None

        name = f"S{node['index']}"
        if found and (all_ := percent([b for bounds in found.values() for b in bounds])) is not None:
            out[name] = {"stats": [["MulMv", all_]]}
        else:
            out |= {f"{name} {skill}": {"stats": [["MulMv", value]]} for skill, bounds in found.items() if (value := percent(bounds)) is not None}
    return out


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("slugs", nargs="*")
    parser.add_argument("--build", default="live")
    parser.add_argument("--calc", default=str(ROOT))
    parser.add_argument("--to")
    parser.add_argument("--show", action="store_true")
    args = parser.parse_args()
    sys.stdout.reconfigure(encoding="utf-8")
    build = provider.build(args.build)
    game.use(args.build)
    combat, to = os.path.join(provider.EXPORTS, build, "combat"), args.to or os.path.join(args.calc, "extract", "data", "buffs")

    def load(*path):
        with open(os.path.join(combat, *path), encoding="utf-8") as f:
            return json.load(f)

    def write(folder, id_, rows):
        with open(os.path.join(folder, f"{id_}.json"), "w", encoding="utf-8", newline="\n") as f:
            f.write("{\n" + ",\n".join(f'  "{key}": {json.dumps(row, ensure_ascii=False)}' for key, row in rows.items()) + "\n}\n")

    outros, written, left = load("gear.json")["outros"], 0, collections.Counter()
    passives = os.path.join(os.path.dirname(os.path.abspath(to)), "passives")
    if not args.show:
        for folder in (to, passives):
            os.makedirs(folder, exist_ok=True)
    for path in sorted(glob.glob(os.path.join(combat, "frames", "*.json"))):
        slug = os.path.basename(path)[:-len(".json")]
        if slug == "echoes" or slug.endswith(".raw"):
            continue
        role, kit = load("frames", f"{slug}.json"), load("kits", slug, "configkit.json")
        id_ = str(role["role"])
        if args.slugs and not {slug, id_} & set(args.slugs):
            continue
        reader = Kit({**outros[id_], **kit["buffs"]}, inputs.Givers(game.Kit(slug)), nodes(kit))
        out = raised(role, kit)
        for number_, row in sorted(reader.buffs.items(), key=lambda of: int(of[0])):
            if not (pays(row) or held(row)) or for_modes(row):
                continue
            out[number_], asks = reader.entry(row)
            if why := out[number_].get("unread"):
                left[re.sub(r"(snapshot| by| from) .*", r"\1", why)] += 1
            if args.show:
                rest = {field: row[field] for field in ASKS if row.get(field)}
                print(slug, number_, json.dumps(out[number_]), *[" ".join(map(str, a)) for a in asks], json.dumps(rest, ensure_ascii=False) if rest else "", row.get("GeDesc") or "")
        written += len(out)
        if not args.show:
            write(to, id_, out)
            gaps = {row["Id"]: passive_cooldown(row) for row in kit["passives"] if passive_cooldown(row) and row.get("origin", {}).get("owner", id_) == id_}
            write(passives, id_, dict(sorted(gaps.items())))
    print(f"{written} rows from {build}, {left.total()} of them not read", *(f"  {n} {why}" for why, n in left.most_common()), sep="\n")


if __name__ == "__main__":
    main()
