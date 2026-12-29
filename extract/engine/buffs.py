"""Writes the numbers of every resonator's buffs from the export, by the game's row: extract/data/buffs/<resonator id>.json,
and the cooldowns of their passives beside it: extract/data/passives/<resonator id>.json (docs/extract/gear.md
"Resonators"). What gives a buff and when it works is the kit's to write.

usage: python -I buffs.py [<slug or id> ...] [--build live|beta|<build>] [--calc <a copy of this repo>] [--to <folder>] [--show]   (from extract/engine/)
  no name: every resonator; --show: what each row asks for besides, and the rows not read, in place of writing
  first: frames.exe <build> all, kitbuild <build> all, kitbuild <build> gear"""
import argparse
import collections
import glob
import json
import math
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.dirname(HERE)]
from wuwa_extract import ROOT, provider  # noqa: E402
from actions import dealt, holds, leveled  # noqa: E402
from rows import AMPLIFIES, PLAIN, READ, STATES, Piece, Unread, lost_on_swap, number  # noqa: E402

# what a row says that changes none of the numbers written
BESIDES = {"StackAppendCount", "BDurationAffectedByBulletTime", "OverflowEffects", "BDenyOverflowApplication"}
ASKS = ("ApplicationTagRequirements", "ApplicationTagIgnores", "ApplicationSourceTagRequirements", "ApplicationSourceTagIgnores", "OngoingTagRequirements", "OngoingTagIgnores",
        "RemovalTagRequirements", "RemovalTagIgnores", "BuffAction", "ExtraEffectCD", "DefaultStackCount", "GrantedTags")
MODES = re.compile(r"肉鸽|Rogue|RoleTower|角色爬塔|系统\.活动|主线专用|任务玩法|副本")
ASKS_FOR = ("GrantedTags", "ApplicationTagRequirements", "ApplicationSourceTagRequirements", "OngoingTagRequirements", "RemovalTagIgnores")
# EBuffActionType: gone or asleep without the tags
WITHOUT = {"3", "4", "7", "8", "103", "104", "107", "108"}
# ExtraEffectDefine: the effects that change a hit or a stat in a way the calculator's stats don't say
CHANGES = {"9", "12", "27", "44", "45", "46", "55", "63", "93", "96", "123", "137"}
LASTS = {"DurationMagnitude2", "DurationCalculationPolicy"}
RESET_AND_EXECUTE = 2
# ExtraEffectLibrary: the effect that launches a bullet has at least this cooldown, whatever its row says
ADD_BULLET, BULLET_COOLDOWN = "3", 0.5
# CDType: whose cooldown a passive's is (CharacterPassiveSkillComponent.GetCdEntityId)
COOLDOWN_OF = {"Owner": "cooldown", "Victim": "cooldownPerTarget", "Attacker": "cooldownPerAttacker"}


class Kit(Piece):
    def __init__(self, buffs):
        self.buffs, self.bullets, self.press = buffs, set(), None

    def requirements(self, row, hit):
        parts = []
        for kind, para in zip(row.get("ExtraEffectRequirements") or [], row.get("ExtraEffectReqPara") or []):
            try:
                parts += super().requirements({"ExtraEffectRequirements": [kind], "ExtraEffectReqPara": [para]}, hit)
            except Unread:
                parts.append(["requirement", kind, para])
        return [["any", *parts]] if row.get("ExtraEffectReqSetting") == 1 and len(parts) > 1 else parts

    def entry(self, row):
        lines, asks = self.paid(row) if pays(row) else self.unpaid(row)
        seconds = max((row.get("DurationMagnitude") or [0])[0], 0) if row.get("DurationPolicy") == 2 else 0
        most = row.get("StackLimitCount") or 1
        entry = {"stats": [[stat, value] + ([tag] if tag else []) for stat, value, tag in lines]}
        if seconds:
            entry["seconds"] = number(seconds)
        if most > 1:
            entry["stacks"] = most
            if seconds and 0 < (gone := row.get("StackExpirationRemoveNumber", 1)) < most:
                entry["expiresBy"] = gone
        if lost_on_swap(row):
            entry["lostOnSwap"] = True
        return entry | ticks(row) | cooldown(row), asks

    def unpaid(self, row):
        """A state that pays nothing by itself. One that changes a stat no entry can say is left out."""
        if unknown := LASTS & set(row):
            raise Unread(", ".join(sorted(unknown)))
        effect = str(row.get("ExtraEffectID") or "")
        if effect.split(":")[0] in CHANGES or effect.endswith("server-only"):
            raise Unread(f"effect {effect}")
        related = [str(i) for field in ("RelatedExtraEffectBuffId", "RelatedAttributeBuffId") for i in row.get(field) or []]
        if by := [i for i in related if pays(self.buffs.get(i) or {})]:
            raise Unread(f"pays by {', '.join(by)}")
        return [], []

    def paid(self, row):
        if unknown := [k for k in row if k not in READ | PLAIN | BESIDES | {"origin"}]:
            raise Unread(", ".join(unknown))
        for field in ("ModifierMagnitude", "ExtraEffectParametersGrow1"):
            if len(set(row.get(field) or [])) > 1:
                raise Unread(f"{field} by level")
        lines, asks = self.stat(row)
        if any(stat == "DmgReduction" for stat, *_ in lines):
            raise Unread("the calculator has no such stat")
        return lines, asks


def ticks(row):
    """Its period, and whether the first tick comes as it is applied, 0.02 s in (BaseBuffComponent.OnBuffAdded,
    ActiveBuffInternal.SetActivate)."""
    if (period := row.get("Period") or 0) <= 0:
        return {}
    at_once = row.get("BExecutePeriodicEffectOnApplication", True) or row.get("PeriodicInhibitionPolicy") == RESET_AND_EXECUTE
    return {"period": number(period)} | ({"ticksAtOnce": True} if at_once else {})


def cooldown(row):
    own, per_target = ((row.get(field) or [0])[0] for field in ("ExtraEffectCD", "ExtraEffectCdForTarget"))
    if str(row.get("ExtraEffectID") or "").split(":")[0] == ADD_BULLET:
        own = max(own, BULLET_COOLDOWN)
    return {name: number(seconds) for name, seconds in (("cooldown", own), ("cooldownPerTarget", per_target)) if seconds > 0}


def pays(row):
    return row.get("GameAttributeID", "Energy") not in STATES or str(row.get("ExtraEffectID") or "").split(":")[0] in {"1", *AMPLIFIES}


def held(row):
    """Not EBuffDurationType.Instant, which is on nobody."""
    return bool(row.get("DurationPolicy"))


def for_modes(row):
    """A row of a game mode of its own."""
    tags = [tag for field in ASKS_FOR for tag in row.get(field) or []]
    tags += [tag for kind, *args in (action.split("#") for action in row.get("BuffAction") or []) if kind in WITHOUT for tag in args]
    return "origin" in row or any(map(MODES.search, tags))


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
    combat, to = os.path.join(provider.EXPORTS, build, "combat"), args.to or os.path.join(args.calc, "extract", "data", "buffs")

    def load(*path):
        with open(os.path.join(combat, *path), encoding="utf-8") as f:
            return json.load(f)

    def write(folder, id_, rows):
        with open(os.path.join(folder, f"{id_}.json"), "w", encoding="utf-8", newline="\n") as f:
            f.write("{\n" + ",\n".join(f'  "{key}": {json.dumps(row)}' for key, row in rows.items()) + "\n}\n")

    outros, written, left = load("gear.json")["outros"], 0, 0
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
        reader = Kit({**outros[id_], **kit["buffs"]})
        out = raised(role, kit)
        for number_, row in sorted(reader.buffs.items(), key=lambda of: int(of[0])):
            if not (pays(row) or held(row)) or for_modes(row):
                continue
            try:
                out[number_], asks = reader.entry(row)
            except Unread as e:
                left += 1
                if args.show:
                    print(slug, number_, "not read:", e)
                continue
            if args.show:
                rest = {field: row[field] for field in ASKS if row.get(field)}
                print(slug, number_, json.dumps(out[number_]), *[" ".join(map(str, a)) for a in asks], json.dumps(rest, ensure_ascii=False) if rest else "", row.get("GeDesc") or "")
        written += len(out)
        if not args.show:
            write(to, id_, out)
            gaps = {row["Id"]: {COOLDOWN_OF[row["CDType"]]: number(row["CDTime"])} for row in kit["passives"] if row["CDTime"] > 0 and row.get("origin", {}).get("owner", id_) == id_}
            write(passives, id_, dict(sorted(gaps.items())))
    print(f"{written} rows from {build}, {left} not read")


if __name__ == "__main__":
    main()
