"""Reads what buff rows do to whoever wears a piece of gear: stats, and the buffs it gives on which trigger (wuwa_extract docs/game/buffs.md).

What a row says that this has no words for is never guessed: it goes in the piece's `unread`."""
import collections
import json
import re
import unicodedata

# Another game mode's or an event's upgrades, a trial's or a boss fight's states, never held whatever gives them: the rows of a resonator's that do are the mode's own or ask for its tags.
MODE = re.compile(r"系统\.活动\..*|(.*\.)?(肉鸽[^.]*|Rogue|Roguelike|TowerDefence|副本|[^.]*Boss战)(\..*)?")
STATS = {
    "Atk": ("BonusAtk", None), "LifeMax": ("BonusHp", None), "Def": ("BonusDef", None), "Crit": ("CritRate", None),
    "CritDamage": ("CritDmg", None), "EnergyEfficiency": ("ER", None), "HealChange": ("HealingBonus", None),
    "WeaknessMastery": ("TBB", None), "DamageChange": ("DmgBonus", None), "DamageChangeAuto": ("DmgBonus", "Basic"),
    "DamageChangeCast": ("DmgBonus", "Heavy"), "DamageChangeNormalSkill": ("DmgBonus", "Skill"),
    "DamageChangeUltra": ("DmgBonus", "Liberation"), "DamageChangeQTE": ("DmgBonus", "Intro"), "DamageChangePhantom": ("DmgBonus", "Echo"), "IgnoreDefRate": ("DefIgnore", None),
    "DamageReduce": ("DmgReduction", None),
}
ELEMENTS = ["Physical", "Glacio", "Fusion", "Electro", "Aero", "Spectro", "Havoc"]
STATS |= {f"DamageChangeElement{n}": ("DmgBonus", ELEMENTS[n]) for n in range(1, 7)} | {f"DamageResistanceElement{n}": ("ResReduce", ELEMENTS[n]) for n in range(1, 7)} | {
    f"IgnoreDamageResistanceElement{n}": ("ResIgnore", ELEMENTS[n]) for n in range(1, 7)}
IDS = {2: "LifeMax", 7: "Atk", 8: "Crit", 9: "CritDamage", 10: "Def", 11: "EnergyEfficiency", 14: "DamageChangeNormalSkill", 15: "DamageChange",
       17: "DamageChangeAuto", 18: "DamageChangeCast", 19: "DamageChangeUltra", 20: "DamageChangeQTE", 35: "HealChange", 99: "IgnoreDefRate",
       114: "DamageChangePhantom", 142: "WeaknessMastery"} | {21 + n: f"DamageChangeElement{n}" for n in range(1, 7)}
RATIOS = {10002: "BonusHp", 10007: "BonusAtk", 10010: "BonusDef"}
RATES = {"Atk", "LifeMax", "Def"}
# CharacterAttributeTypes.stateAttributeIds: what a buff fills or empties, no stat
STATES = {"Life", "Strength", "Tough", "Rage", "Hardness", "Energy", "StrengthFastClimb", "SpecialEnergy1", "SpecialEnergy2", "SpecialEnergy3", "SpecialEnergy4", "ReactionChange2"}
AMPLIFIES = {"37", "38"}
WHOLE = {"WeaknessMastery"}
# the enum's StrengthFastClimb is the Concerto (wuwa_extract docs/game/framecount.md)
GAINS = {"Energy": "Energy", "StrengthFastClimb": "Concerto"}
CASTS = {0: "Basic", 1: "Heavy", 2: "Skill", 3: "Liberation", 4: "Intro", 5: "DodgeCounter", 6: "GroundDodge", 7: "PerfectDodge", 9: "Echo", 11: "AirDodge",
         12: "Outro", 13: "TuneBreak"}
TYPES = {0: "Basic", 1: "Heavy", 2: "Liberation", 3: "Intro", 4: "Skill", 5: "Echo", 7: "Outro"}
SUBTYPES = {"0#0": "Coordinated", "0#1001": "AeroErosion", "0#1002": "ElectroFlare", "0#1003": "GlacioChafe", "0#1004": "FusionBurst", "0#1005": "SpectroFrazzle"}
STATUSES = {10011000: "Chafe", 10021000: "Burst", 10031000: "Flare", 10041000: "Erosion", 10051000: "Frazzle", 10061000: "HavocBane",
            3159: "RuptureShifting", 3160: "StrainShifting", 3180: "HackShifting", 3182: "ConcordShifting", 150721020: "Ember"}
MARKS = {"战斗状态.异常状态.基础元素异常.光噪效应": "Frazzle", "战斗状态.异常状态.基础元素异常.风蚀效应": "Erosion",
         "战斗状态.异常状态.基础元素异常.霜渐效应": "Chafe", "战斗状态.异常状态.基础元素异常.电磁效应": "Flare",
         "战斗状态.异常状态.基础元素异常.聚爆效应": "Burst", "战斗状态.异常状态.基础元素异常.虚湮效应": "HavocBane",
         "功能.逻辑状态标识.6067066e.0cbeb185.67679883.c922517b": "StrainInterfered"}
ON_FIELD, OFF_FIELD, LEAVING = "行为状态.逻辑状态.前台", "行为状态.逻辑状态.后台", "行为状态.逻辑状态.前台不受控制"
FIELD = {ON_FIELD: "onField", OFF_FIELD: "offField", LEAVING: "leaving"}
# what marks one resonator, by a row of their own kit, or those of one element
RESONATORS = {"角色.Common.角色标识.协奏类型.气动": "Aero",
              "角色.BaseRole.技能通用标识.主角": "Rover", "角色.Katixiya": "Cartethyia", "角色.AimisiMd10011.状态.爱弥斯专属": "Aemeath",
              "角色.R2T1LucyMd10011.状态标识.露西角色": "Lucy", "角色.3130d70d.84f17612.d562f97d.095c412d": "Rebecca"}
GAINS_UNISON = "功能.功能制作.QTE.激活QTE.不消耗能量"
# how a drawn or worn weapon looks, and its server-side bookkeeping
COSMETIC = re.compile(r"^装备\.武器\.武器状态\.")
# the refinement a weapon marks its wearer with: only one is ever worn
RANK = re.compile(r"^装备\.武器\.(?!.*\.[0-9a-f]{8}$).*[\d一二三四五]阶?$")
READ = {"Id", "GrantedTags", "OngoingTagRequirements", "OngoingTagIgnores", "RemovalTagRequirements", "RemovalTagIgnores", "ApplicationTagRequirements",
        "ApplicationTagIgnores", "ApplicationSourceTagRequirements", "ApplicationSourceTagIgnores", "BuffAction", "RemoveBuffWithTags", "FormationPolicy", "DurationPolicy", "DurationMagnitude",
        "StackLimitCount", "DefaultStackCount", "GameAttributeID", "CalculationPolicy", "ModifierMagnitude", "ExtraEffectID", "ExtraEffectParameters",
        "ExtraEffectParametersGrow1", "ExtraEffectRequirements", "ExtraEffectReqPara", "ExtraEffectReqSetting", "ExtraEffectCD", "ExtraEffectRemoveStackNum", "RelatedExtraEffectBuffId",
        "Period", "BExecutePeriodicEffectOnApplication", "StackDurationRefreshPolicy", "StackExpirationRemoveNumber",
        "RoutineExpirationEffects", "PrematureExpirationEffects"}
# how it looks, and what changes nothing for the one wearer of a piece
PLAIN = {"GameplayCueIds", "BSuppressStackingCues", "BRequireModifierSuccessToTriggerCues", "StackPeriodResetPolicy", "StackingType", "SkillDesc", "DeadRemove"}
FORMATION = {0: "own", 1: "team", 4: "own", 5: "team"}
GONE_WITH_SOURCE = {"9", "11", "111"}
SHIELD_COOLDOWN = 0.5
# the events of an AddBuffTrigger past a hit, a cast and a shield
EVENTS = {"1": ["hit taken"], "4": ["swapped in"], "6": ["kill"], "10": ["cast", "Outro"], "13": ["cast", "Intro"]}
# a buff that keeps its time when given again; how many stacks go as its time runs out; one that ends with another
KEPT = "keepsTime", "expiresBy", "endsWith", "shield"


LASTS = {"DurationMagnitude2", "DurationCalculationPolicy"}
# EBuffPeriodicInhibitionPolicy: what waking does to its next tick. None leaves it to its rhythm
RESET, RESET_AND_EXECUTE = 1, 2
WAKING = {RESET: "restarts", RESET_AND_EXECUTE: "atOnce"}
# EBuffActionType, those that put a buff to sleep (BaseBuffComponent.CheckInactivateAction): what it asks for to work, of
# its giver's tags or its giver's buffs, and a hundred on of its holder's
WORKS = {5: "none", 6: "notAll", 7: "all", 8: "any"}
WORKS |= {kind + 8: asks for kind, asks in WORKS.items()}
# ExtraEffectLibrary: the effect that launches a bullet has at least this cooldown, whatever its row says
ADD_BULLET, BULLET_COOLDOWN = "3", 0.5
# ActiveBuffInternal.RefreshPeriodInternal: the shortest periods, the first for ExtraEffectIdSets.periodExecutionIds
EXECUTION_PERIOD, SHORTEST_PERIOD = 0.2, 0.034
EXECUTIONS = {"4", "5", "13", "26", "28", "29", "30", "34", "58", "65", "67", "69", "90", "101", "102", "104", "106", "111", "122", "123", "1102"}
# CDType: whose cooldown a passive's is (CharacterPassiveSkillComponent.GetCdEntityId)
COOLDOWN_OF = {"Owner": "cooldown", "Victim": "cooldownPerTarget", "Attacker": "cooldownPerAttacker"}


class Unread(Exception):
    pass


def number(value):
    value = round(value, 6)
    return int(value) if value == int(value) else value


def lost_on_swap(row):
    """Whether only its holder or giver leaving the field ends it: BaseBuffComponent.CheckRemove, CheckRemoveAction, where
    RoleTeamComponent.RefreshTeamTag leaves one off the field with OFF_FIELD alone."""
    def some(tags):
        return OFF_FIELD in tags

    def every(tags):
        return set(tags) == {OFF_FIELD}

    def lacks_some(tags):
        return ON_FIELD in tags

    def lacks_every(tags):
        return ON_FIELD in tags and set(tags) <= {ON_FIELD, LEAVING}

    actions = {"1": some, "2": every, "3": lacks_some, "4": lacks_every}
    if every(row.get("RemovalTagRequirements") or []) or lacks_every(row.get("RemovalTagIgnores") or []):
        return True
    if str(row.get("ExtraEffectID") or "").split(":")[0] == "43" and some("#".join(row.get("ExtraEffectParameters") or []).split("#")):
        return True
    asked = [action.split("#") for action in row.get("BuffAction") or []]
    return any((ends := actions.get(kind[-1] if kind in ("101", "102", "103", "104") else kind)) and ends(tags) for kind, *tags in asked)


def times(row):
    """What any row has: how long it lasts, its stacks and how they go, its period and its cooldowns."""
    out = {}
    seconds = max((row.get("DurationMagnitude") or [0])[0], 0) if row.get("DurationPolicy") == 2 and not LASTS & set(row) else 0
    most = row.get("StackLimitCount") or 1
    if seconds:
        out["seconds"] = number(seconds)
    if most > 1:
        out["stacks"] = most
        if seconds and 0 < (gone := row.get("StackExpirationRemoveNumber", 1)) < most:
            out["expiresBy"] = gone
    if lost_on_swap(row):
        out["lostOnSwap"] = True
    return out | ticks(row) | cooldown(row)


def works(row, told):
    """What has to be so for it to work: without, it is held and asleep (BaseBuffComponent.CheckActivate). `told`: a tag as
    the file has it."""
    asked = [(asks, row.get(field) or [], None, False) for asks, field in (("all", "OngoingTagRequirements"), ("none", "OngoingTagIgnores"))]
    for kind, *of in (action.split("#") for action in row.get("BuffAction") or []):
        if asks := WORKS.get(int(kind) % 100):
            asked.append((asks, of, "giver" if int(kind) < 100 else None, int(kind) % 100 > 8))
    out = [{asks: [int(i) for i in of] if buffs else [FIELD.get(tag) or told(tag) for tag in dict.fromkeys(of)]} | ({"of": whose} if whose else {}) for asks, of, whose, buffs in asked if of]
    if not out:
        return {}
    waking = WAKING.get(row.get("PeriodicInhibitionPolicy")) if period(row) else None
    return {"works": out} | ({"waking": waking} if waking else {})


def effect_of(row):
    return str(row.get("ExtraEffectID") or "").split(":")[0]


def period(row):
    if (own := row.get("Period") or 0) <= 0:
        return 0
    return max(own, EXECUTION_PERIOD if effect_of(row) in EXECUTIONS else SHORTEST_PERIOD)


def ticks(row):
    """Its period, and whether the first tick comes as it is applied, 0.02 s in (BaseBuffComponent.OnBuffAdded,
    ActiveBuffInternal.SetActivate)."""
    if not (every := period(row)):
        return {}
    at_once = row.get("BExecutePeriodicEffectOnApplication", True) or row.get("PeriodicInhibitionPolicy") == RESET_AND_EXECUTE
    return {"period": number(every)} | ({"ticksAtOnce": True} if at_once else {})


def cooldown(row):
    own, per_target = ((row.get(field) or [0])[0] for field in ("ExtraEffectCD", "ExtraEffectCdForTarget"))
    if str(row.get("ExtraEffectID") or "").split(":")[0] == ADD_BULLET:
        own = max(own, BULLET_COOLDOWN)
    return {name: number(seconds) for name, seconds in (("cooldown", own), ("cooldownPerTarget", per_target)) if seconds > 0}


def passive_cooldown(row):
    return {COOLDOWN_OF[row["CDType"]]: number(row["CDTime"])} if (row.get("CDTime") or 0) > 0 else {}


def both(kind, parts):
    flat = []
    for part in parts:
        flat += part[1:] if part[0] == kind else [part]
    if kind == "any":
        words = collections.OrderedDict()
        for part in flat:
            if part[0] in ("cast", "type", "inflicts"):
                words.setdefault(part[0], []).extend(w for w in part[1:] if w not in words.get(part[0], []))
            else:
                words[json.dumps(part)] = part
        flat = [[word, *of] if word in ("cast", "type", "inflicts") else of for word, of in words.items()]
    flat = [part for i, part in enumerate(flat) if part not in flat[:i]]
    return flat[0] if len(flat) == 1 else [kind, *flat]


class Piece:
    def __init__(self, tables, rows, press=None, bullets=(), stages=1):
        self.buffs, self.passives = tables
        self.bullets, self.press = {str(b) for b in bullets}, press
        self.gear, self.unread = {"stats": [], "pays": [], "changes": []}, []
        self.casts = [{"stats": [], "pays": [], "changes": []} for _ in range(stages)]
        self.states, self.charges = {}, None
        self.reached = list(self.reach(rows))
        self.marks = {tag for row in rows for tag in self.buffs.get(str(row), {}).get("GrantedTags") or []}
        for row in rows:
            try:
                self.worn(row)
            except Unread as e:
                self.unread.append(f"{row}: {e}")

    def reach(self, rows):
        left, seen = [str(row) for row in rows], set()
        while left:
            number = left.pop()
            if number in seen or number not in self.buffs:
                continue
            seen.add(number)
            row = self.buffs[number]
            yield row
            given = [row.get("ExtraEffectParameters"), *(self.passives.get(i, {}).get("SkillActionParams") for i in "#".join(map(str, row.get("ExtraEffectParameters") or [])).split("#"))]
            left += re.findall(r"\d{8,}", str(given))

    def row(self, number):
        if str(number) not in self.buffs:
            raise Unread(f"no row {number}")
        row = self.buffs[str(number)]
        if unknown := [k for k in row if k not in READ and k not in PLAIN and not (k == "StackAppendCount" and row[k] == (row.get("DefaultStackCount") or 1))
                      and not (k == "ExtraEffectParametersGrow2" and str(row.get("ExtraEffectID")).startswith("26:"))]:
            raise Unread(f"{number}: {', '.join(unknown)}")
        return row

    def granted(self, tag):
        by = [b["Id"] for b in self.reached if b.get("DurationPolicy") == 2 and tag in (b.get("GrantedTags") or [])]
        return by[0] if len(by) == 1 else None

    def tags(self, row):
        """What its tags ask of its holder: (trigger or None, lost on swap, the timed buff it ends with)."""
        when, lost, by = None, False, None
        for field in ("OngoingTagRequirements", "OngoingTagIgnores", "RemovalTagRequirements", "RemovalTagIgnores", "ApplicationTagIgnores", "ApplicationSourceTagRequirements", "ApplicationSourceTagIgnores"):
            for tag in row.get(field) or []:
                asks_for = field.endswith("Requirements") != (field.startswith("Removal"))
                if COSMETIC.match(tag) or tag in self.marks and asks_for or RANK.match(tag) and tag not in self.marks and (not asks_for or field == "RemovalTagIgnores"):
                    continue
                if field in ("OngoingTagRequirements", "OngoingTagIgnores") and (buff := self.granted(tag)):
                    here = ["held", buff] if asks_for else ["not", ["held", buff]]
                    when = both("all", [when, here]) if when else here
                    continue
                if field == "OngoingTagRequirements" and tag in RESONATORS:
                    here = ["resonator", RESONATORS[tag]]
                    when = both("all", [when, here]) if when else here
                    continue
                if field == "RemovalTagIgnores" and (buff := self.granted(tag)):
                    by = buff
                    continue
                if field == "RemovalTagRequirements" and tag == OFF_FIELD:
                    lost = True
                    continue
                if tag != ON_FIELD:
                    raise Unread(f"{field} {tag}")
                if field in ("OngoingTagRequirements", "OngoingTagIgnores"):
                    here = ["active"] if field == "OngoingTagRequirements" else ["not", ["active"]]
                    when = both("all", [when, here]) if when else here
                elif field == "RemovalTagIgnores":
                    lost = True
                else:
                    raise Unread(f"{field} {tag}")
        for action in row.get("BuffAction") or []:
            kind, *args = action.split("#")
            if kind in GONE_WITH_SOURCE:
                if kind != "9" and len(args) == 1 and (self.buffs.get(args[0]) or {}).get("DurationPolicy") == 2:
                    by = int(args[0])
                continue
            if kind == "3" and all(tag == ON_FIELD or tag in self.marks or COSMETIC.match(tag) for tag in args):
                lost |= ON_FIELD in args
            elif kind == "15":
                held = both("all", [["held", int(i)] for i in args])
                when = both("all", [when, held]) if when else held
            elif kind == "13":
                clear = both("all", [["not", ["held", int(i)]] for i in args])
                when = both("all", [when, clear]) if when else clear
            else:
                raise Unread(f"BuffAction {action}")
        return when, lost, by

    def requirements(self, row, hit):
        """What its requirements ask of a hit or a cast: triggers, and the one tag a stat of it can carry."""
        parts, tag = [], None
        for kind, para in zip(row.get("ExtraEffectRequirements") or [], row.get("ExtraEffectReqPara") or []):
            args = para.split("#")
            if kind == 2:
                parts.append(["cast", *self.words(CASTS, args, "genre")])
            elif kind == 12:
                parts.append(["type", *self.words(TYPES, args, "damage type")])
            elif kind == 7:
                parts.append(["type", *(ELEMENTS[int(a)] for a in args)])
            elif kind == 17 and len(args) == 2 and args[0] in ("0", "1") and f"0#{args[1]}" in SUBTYPES:
                parts.append(["type", SUBTYPES[f"0#{args[1]}"]])
            elif kind == 6 and para == "1":
                parts.append(["crit"])
            elif kind == 9 and args[:2] == ["1", "1"] and set(args[2:]) <= set(MARKS):
                parts.append(both("any", [["enemy", MARKS[tag]] for tag in args[2:]]))
            elif kind == 14 and args[1] == "1" and int(args[0]) in STATUSES and int(args[3]) >= 10:
                parts.append(["enemy", STATUSES[int(args[0])], *([int(args[2])] if args[2] != "1" else [])])
            elif kind == 14 and args[1] == "0" and int(args[0]) not in STATUSES:
                least, most = int(args[2]), int(args[3])
                parts.append(["stacks", int(args[0]), least])
                if most < (self.row(int(args[0])).get("StackLimitCount") or 1):
                    parts.append(["not", ["stacks", int(args[0]), most + 1]])
            elif kind == 5 and self.bullets and set(args) <= self.bullets:
                parts.append(["press"])
            elif kind == 1 and self.press and args == [str(self.press)]:
                parts.append(["press"])
            else:
                raise Unread(f"requirement {kind} {para}")
        if row.get("ExtraEffectReqSetting") == 1:
            parts = [both("any", parts)]
        return parts

    @staticmethod
    def words(table, args, what):
        if unknown := [a for a in args if int(a) not in table]:
            raise Unread(f"{what} {'#'.join(unknown)}")
        return [table[int(a)] for a in args]

    def stat(self, row):
        """The lines a row pays, and what they ask: [(stat, value, tag)], [trigger]."""
        lines, asks = [], []
        attribute, value = row.get("GameAttributeID"), (row.get("ModifierMagnitude") or [0])[0]
        if attribute:
            policy = row.get("CalculationPolicy") or [0]
            # AddFromAttr of its holder's own base value is AddRate (BaseAttributeComponent.EvaluateModifiers)
            if policy[0] == 2 and IDS.get(policy[1]) == attribute and policy[2:4] == [0, 0] and len(policy) < 6:
                policy = [1]
            if attribute not in STATS or len(policy) > 1 or (policy[0] == 1) != (attribute in RATES):
                raise Unread(f"attribute {attribute} by {policy}")
            stat, tag = STATS[attribute]
            lines.append((stat, number(value if attribute in WHOLE else -value / 100 if stat == "ResReduce" else value / 100), tag))
        effect = str(row.get("ExtraEffectID") or "").split(":")[0]
        if effect == "1":
            lines_, asks = self.snapshot(row)
            lines += lines_
        elif effect in AMPLIFIES:
            if any(row.get("ExtraEffectParameters") or []) and row["ExtraEffectParameters"] != ["0"]:
                raise Unread(f"amplify of its own bucket {row['ExtraEffectParameters']}")
            line, asks = self.tagged("Amp", row["ExtraEffectParametersGrow1"][0] / 100, None, self.requirements(row, True))
            lines.append(line)
        elif effect not in ("", "2", "11", "35", "43") and not row.get("Period"):
            raise Unread(f"effect {row['ExtraEffectID']}")
        return lines, asks

    def snapshot(self, row):
        who, attribute, policy, *_ = row["ExtraEffectParameters"]
        value, attribute = row["ExtraEffectParametersGrow1"][0], int(attribute)
        # CommonSnapshotModify, ModifierCalculator.CalculateValue: 1 counts the buff's own stacks, 2#who#buff another's, 0 none
        counts = "#".join(row["ExtraEffectParameters"][6:7]) or "0"
        if counts not in ("0", "1") or counts == "0" and (row.get("StackLimitCount") or 1) > 1:
            raise Unread(f"stacks counted by {counts}")
        asks = self.requirements(row, True)
        # ESnapTargetType: 1 the target of its holder's hits, 3 its holder where they are the target
        foe = who == "1" or who == "3" and value < 0
        if foe and attribute == 10 and policy == "1":
            line, asks = self.tagged("DefPen", -value / 100, None, asks)
        elif foe and attribute == 16 and policy == "0":
            line, asks = self.tagged("DamageReduce", value / 100, None, asks)
        elif who == "1" and 28 <= attribute <= 34 and policy == "0":
            line, asks = ("ResIgnore", number(-value / 100), ELEMENTS[attribute - 28]), asks
        elif who == "0" and IDS.get(attribute) in STATS and (policy == "0" and IDS[attribute] not in RATES or policy == "1" and IDS[attribute] in RATES and row["ExtraEffectParameters"][4:6] == ["0", "0"]):
            stat, tag = STATS[IDS[attribute]]
            line, asks = self.tagged(stat, value / 100, tag, asks)
        else:
            raise Unread(f"snapshot {'#'.join(row['ExtraEffectParameters'])}")
        return [line], asks

    @staticmethod
    def tagged(stat, value, tag, asks):
        """A line that only one type of hit reads carries that type instead of asking for it."""
        if tag is None:
            for ask in asks:
                if ask[0] == "type" and len(ask) == 2:
                    return (stat, number(value), ask[1]), [a for a in asks if a is not ask]
        return (stat, number(value), tag), asks

    def worn(self, number):
        row = self.row(number)
        effect = str(row.get("ExtraEffectID") or "").split(":")[0]
        when, _, _ = self.tags(row)
        if effect == "7":
            self.charges = int(row["ExtraEffectParameters"][1])
            return
        lines, asks = self.stat(row)
        self.pay(self.gear, lines, ([when] if when else []) + asks, 1)
        if row.get("Period"):
            self.ticks(row, when, self.gear)
        elif effect in ("2", "35"):
            self.triggers(row, when, self.gear)
        elif row.get("GrantedTags") and not lines and any(not RANK.match(t) and not t.startswith("角色.") for t in row["GrantedTags"]):
            raise Unread(f"marks its wearer {row['GrantedTags']}")

    def pay(self, gear, lines, asks, most):
        if not lines:
            return
        if ["press"] in asks:
            held = [["held", buff] for buff, state in self.states.items() if state is gear]
            gear, asks = self.casts[0], held + [a for a in asks if a != ["press"]]
        stacked = [a for a in asks if a[0] == "stacks"]
        if stacked:
            (_, buff, n), = stacked
            gear, asks = self.state(buff), [a for a in asks if a[0] != "stacks"] + [["at", n]]
        if ["crit"] in asks:
            raise Unread("a stat on crits")
        line = [[stat, value] + ([tag] if tag else []) for stat, value, tag in lines]
        if asks:
            pay = {"when": both("all", asks), "stats": line} | ({"perStack": True} if most > 1 else {})
            gear["pays"].append(pay)
        else:
            gear["stats"] += line

    def triggers(self, row, when, gear):
        effect = str(row["ExtraEffectID"]).split(":")[0]
        if effect == "35":
            for passive in "#".join(row["ExtraEffectParameters"]).split("#"):
                if passive not in self.passives:
                    raise Unread(f"no passive {passive}")
                self.passive(self.passives[passive], when, gear)
            return
        event, target, ids, *_ = row["ExtraEffectParameters"]
        asks, cooldown = self.requirements(row, False), (row.get("ExtraEffectCD") or [0])[0]
        asks = [a for a in asks if a != ["crit"]]
        if when:
            asks = [when, *asks]
        on = "cast"
        if event == "0":
            on = "hit"
        elif event == "7":
            asks.append(["applied", "Shield"])
            if cooldown <= SHIELD_COOLDOWN:
                cooldown = 0
        elif event in EVENTS:
            asks.append(EVENTS[event])
        elif event != "2":
            raise Unread(f"event {event}")
        holder = "next" if (event, target) == ("10", "1") else "enemy" if (event, target) == ("0", "1") else "own" if target in ("0", "2") else None
        if not holder:
            raise Unread(f"event {event} for {target}")
        self.change(gear, on, asks, ids.split("#"), holder, cooldown, each=event == "7")

    def ticks(self, row, when, gear):
        """What it gives its holder every so often, the first at once unless the row says not to."""
        params = row.get("ExtraEffectParameters") or []
        if not str(row.get("ExtraEffectID")).startswith("5:") or params[0] != "0" or set("".join(params[2:]).split("#")) - {"", "1"}:
            raise Unread(f"{row['Id']} ticks {row.get('ExtraEffectID')}")
        self.change(gear, "at once and tick" if row.get("BExecutePeriodicEffectOnApplication", True) else "tick", [when] if when else [], params[1].split("#"), "own", 0, period=period(row))

    def passive(self, row, when, gear):
        kind, preset, formula = row["TriggerType"], json.loads(row["TriggerPreset"].replace('"["', '["')), re.sub(r"\s+", "", row["TriggerFormula"])
        asks, each, cooldown = [when] if when else [], False, row.get("CDTime") or 0
        if row.get("SkillAction") != "AddBuff":
            raise Unread(f"passive {row['Id']} does {row.get('SkillAction')}")
        def of(ask):
            return ask if preset[0] == "0" else ["team", ask]

        if kind == "BuffInstigatorTrigger" and preset[0] in ("0", "1") and formula == "TRUE":
            ids = [int(i) for i in preset[1].split("#")]
            if unknown := [i for i in ids if i not in STATUSES]:
                raise Unread(f"passive {row['Id']} inflicting {unknown}")
            asks.append(of(["inflicts", *(STATUSES[i] for i in ids)]))
        elif kind == "DamageTrigger" and preset == ["0", "2"] and formula == "Attacker==Victim":
            asks.append(["lost HP"])
        elif kind == "DamageTrigger" and preset == ["0", "1"] and formula == "Attacker==OwnerANDVictim==Owner":
            asks.append(["healed itself"])
        elif kind == "DamageTrigger" and preset == ["0", "1"] and (m := re.fullmatch(r"Attacker==Owner(?:ANDDamageType==(\d))?", formula)):
            if m[1]:
                asks.append(["cast", *self.words(TYPES, [m[1]], "heal type")])
            asks.append(["applied", "Heals"])
        elif kind == "SkillTrigger" and preset[0] in ("0", "1") and preset[1] == "-1" and (m := re.fullmatch(r"HasInt\((\d+),SkillTypes\)", formula)):
            asks.append(of(["ended" if preset[2:] == ["1"] else "cast", *self.words(CASTS, [m[1]], "genre")]))
        elif kind == "VisionTrigger" and preset == ["0", "-1", "1"] and (m := re.fullmatch(r"TriggerCount<=(\d+)", formula)):
            asks += [["cast", "Echo"], ["once per echo"], ["at most", int(m[1])]]
        elif kind == "ShieldTrigger" and formula == "UpdateType==0":
            asks.append(["applied", "Shield"])
            each = True
            if cooldown <= SHIELD_COOLDOWN:
                cooldown = 0
        elif kind == "TagTrigger" and preset[0] == GAINS_UNISON and preset[1] == "0" and formula == "TRUE":
            asks.append(["gained unison"])
        elif kind == "QteGoBattleTrigger" and formula == "QteType==1":
            asks.append(["answered unison"])
        elif kind == "AttributeChangedTrigger" and preset == ["0", "77"] and formula.startswith("OldValue>NewValue"):
            asks.append(["spent concerto"])
        elif kind == "BuffVictimTrigger" and preset[0] == "0" and (m := re.fullmatch(r"0#(\d+)#(\d+)", preset[1])):
            for buff in row["SkillActionParams"]:
                given = self.row(buff)
                if (given.get("DurationMagnitude") or [-1])[0] != -1:
                    raise Unread(f"passive {row['Id']} at {m[2]} stacks gives a timed {buff}")
                lines, more = self.stat(given)
                self.pay(self.gear, lines, [["stacks", int(m[1]), int(m[2])], *more], 1)
            return
        else:
            raise Unread(f"passive {row['Id']} {kind} {preset} {formula}")
        # CharacterPassiveSkillComponent.GetEntityByKey: its wearer, or whoever set it off
        if (who := row.get("InstigatorType", "Owner")) not in ("Owner", "Attacker"):
            raise Unread(f"passive {row['Id']} gives {who}")
        self.change(gear, "cast", asks, row["SkillActionParams"], "doer" if who == "Attacker" and preset[0] != "0" else "own", cooldown, each=each)

    def played(self, stage, buff, hits, count):
        self.reached += self.reach([buff])
        try:
            whens = [None] if not hits or len(hits) == count else [["bullet", -1 if i == count - 1 else i] for i in hits]
            for when in whens:
                self.change(self.casts[stage], "hit" if hits else "cast", [when] if when else [], [buff], "own", 0)
        except Unread as e:
            self.unread.append(f"{buff}: {e}")

    def applied(self, row, holder):
        asks = []
        for tag in row.get("ApplicationTagRequirements") or []:
            if tag == ON_FIELD and holder == "own":
                asks.append(["active"])
            elif tag in MARKS and holder == "enemy":
                asks.append(["enemy", MARKS[tag]])
            elif tag not in self.marks:
                raise Unread(f"{row['Id']}: ApplicationTagRequirements {tag}")
        return asks

    def change(self, gear, on, asks, ids, holder, cooldown, each=False, period=0):
        if ["press"] in asks:
            gear, asks = self.casts[0], [a for a in asks if a != ["press"]]
        def plain(ask):
            if ask[0] == "not":
                return ["not", plain(ask[1])]
            return ["held", ask[1], *([ask[2]] if ask[2] > 1 else [])] if ask[0] == "stacks" else ask

        groups = collections.OrderedDict()
        for buff in (int(str(buff).split("#")[0]) for buff in ids):
            groups.setdefault(json.dumps(self.applied(self.row(buff), holder)), []).append(buff)
        for needs, of in groups.items():
            whole = [plain(a) for a in asks] + json.loads(needs)
            out = {"on": on, "when": both("all", whole) if whole else None, "gives": [], "takes": [], "extends": [], "gains": {}, "every": number(cooldown) if cooldown > 0 else 0,
                   "period": number(period), "each": each}
            for buff in of:
                self.give(out, buff, holder)
            gear["changes"].append(out)

    def give(self, out, buff, holder):
        row = self.row(buff)
        effect, params = str(row.get("ExtraEffectID") or "").split(":")[0], row.get("ExtraEffectParameters") or []
        if not row.get("DurationPolicy"):
            attribute, value = row.get("GameAttributeID"), (row.get("ModifierMagnitude") or [0])[0]
            if attribute in GAINS:
                out["gains"][GAINS[attribute]] = number(value)
            elif effect == "5" and params[0] == "2":
                counts = params[2].split("#") if len(params) > 2 else []
                out["takes"] += [[int(b), holder, int(counts[i]) if i < len(counts) else 0] for i, b in enumerate(params[1].split("#")) if self.row(b).get("DurationPolicy")]
            elif effect == "5" and params[0] == "0" and set("".join(params[2:]).split("#")) <= {"", "1"}:
                for other in map(int, params[1].split("#")):
                    needs = self.row(other).get("ApplicationTagRequirements") or []
                    if needs and all(tag.startswith("Rogue.") for tag in needs):
                        continue
                    if self.applied(self.row(other), holder):
                        raise Unread(f"instant {buff} gives {other}")
                    self.give(out, other, holder)
            elif effect == "26" and params[0] == "0" and len(params) == 2:
                out["extends"] += [[int(b), holder, number(row["ExtraEffectParametersGrow2"][0] / 1000)] for b in params[1].split("#")]
            elif not effect and not attribute:
                for other in row.get("RelatedExtraEffectBuffId") or []:
                    self.give(out, int(other), holder)
            elif effect == "24":
                for other in params[2].split("#"):
                    self.give(out, int(other), "team")
            else:
                raise Unread(f"instant {buff} {row.get('ExtraEffectID') or attribute}")
            return
        if holder == "own":
            formation = row.get("FormationPolicy") or 0
            if formation not in FORMATION:
                raise Unread(f"formation {formation}")
            holder = FORMATION[formation]
        for other in row.get("RelatedExtraEffectBuffId") or []:
            if (related := self.row(other)).get("ExtraEffectParameters", [])[2:] != [str(buff)] or not str(related["ExtraEffectID"]).startswith("24:"):
                raise Unread(f"{buff} brings {other}")
            holder = "team"
        self.state(buff)
        for tag in row.get("RemoveBuffWithTags") or []:
            if RANK.match(tag):
                continue
            of = [b for b, held in self.buffs.items() if tag in (held.get("GrantedTags") or []) and held["Id"] != buff]
            if not of or any(int(b) not in self.states for b in of):
                raise Unread(f"{buff} removes {tag}")
            out["takes"] += [[int(b), holder, 0] for b in of]
        if (first := row.get("DefaultStackCount") or 1) > 1:
            out["gives"].append([buff, holder, first])
        elif [buff, holder] in out["gives"]:
            out["gives"][out["gives"].index([buff, holder])] = [buff, holder, 2]
        else:
            out["gives"].append([buff, holder])

    def state(self, buff):
        if buff in self.states:
            return self.states[buff]
        row = self.row(buff)
        when, lost, by = self.tags(row)
        seconds = (row.get("DurationMagnitude") or [0])[0] if row["DurationPolicy"] == 2 else 0
        most = row.get("StackLimitCount") or 1
        state = self.states[buff] = {"stats": [], "pays": [], "changes": [], "seconds": number(max(seconds, 0)), "stacks": most, "lostOnSwap": lost}
        if row.get("StackDurationRefreshPolicy") == 1:
            state["keepsTime"] = True
        if most > 1 and seconds > 0 and 0 < (lose := row.get("StackExpirationRemoveNumber", 1)) < most:
            state["expiresBy"] = lose
        if by:
            state["endsWith"] = by
        lines, asks = self.stat(row)
        self.pay(state, lines, ([when] if when else []) + asks, most)
        effect = str(row.get("ExtraEffectID") or "").split(":")[0]
        if effect == "11":
            state["shield"] = True
        if row.get("Period"):
            self.ticks(row, when, state)
        elif effect in ("2", "35"):
            self.triggers(row, when, state)
        for on, field in (("run out", "RoutineExpirationEffects"), ("cut short", "PrematureExpirationEffects")):
            if row.get(field):
                self.change(state, on, [], row[field], "own", 0)
        if spent := row.get("ExtraEffectRemoveStackNum"):
            if not state["changes"]:
                raise Unread(f"{buff} spends itself")
            for change in state["changes"]:
                if change["on"] in ("cast", "hit"):
                    change["takes"].append([buff, "own", spent])
        return state

    def finish(self, label, plain):
        holders = {"": self.gear, **{f"cast {i}": cast for i, cast in enumerate(self.casts)}, **self.states}
        for gear in holders.values():
            gear["changes"] = joined(gear["changes"])
        given = collections.OrderedDict()
        for of, gear in holders.items():
            for i, change in enumerate(gear["changes"]):
                for buff, holder, *_ in change["gives"]:
                    given.setdefault(buff, []).append((of, i, holder))
        asked = {buff for g in holders.values() for part in g["changes"] + g["pays"] for buff in held(part["when"])} | {t[0] for g in holders.values() for c in g["changes"] for t in c["takes"] + c["extends"]} | {s["endsWith"] for s in self.states.values() if "endsWith" in s}
        if lost := {buff for buff in asked if buff not in given}:
            self.unread.append(f"nothing read gives {sorted(lost)}")
            for gear in holders.values():
                gear["changes"] = [c for c in gear["changes"] if not lost & (held(c["when"]) | {t[0] for t in c["takes"] + c["extends"]})]
                gear["pays"] = [p for p in gear["pays"] if not lost & held(p["when"])]
        groups = collections.OrderedDict()
        for buff, by in given.items():
            state = self.states[buff]
            shell = json.dumps([by, state["seconds"], state["stacks"], state["lostOnSwap"], [state.get(k) for k in KEPT], state["changes"], buff if buff in asked else None])
            groups.setdefault(shell, []).append(buff)
        names, shown = {}, {}
        kinds = collections.Counter()
        described = []
        for shell, buffs in groups.items():
            by = given[buffs[0]]
            suffix = {"own": "", "team": "team", "next": "outro", "enemy": "enemy", "doer": "doer"}[by[0][2]]
            described.append((buffs, suffix, by))
            kinds[suffix] += 1
        for buffs, suffix, by in described:
            words = [suffix] if suffix else []
            if kinds[suffix] > 1:
                words.append(why(holders[by[0][0]]["changes"][by[0][1]]["when"]))
            text = " ".join(filter(None, words))
            base, n = text, 2
            while text in shown.values():
                text, n = f"{base} {n}".strip(), n + 1
            for buff in buffs:
                names[buff], shown[buff] = constant(f"{label} {text}" if re.match("[a-z]", text) else f"{label} buff {text}"), text
        out = {}
        for buffs, _, _ in described:
            first = self.states[buffs[0]]
            merged = {"stats": [], "pays": [], "changes": first["changes"]}
            for buff in buffs:
                merged["stats"] += self.states[buff]["stats"]
                merged["pays"] += self.states[buff]["pays"]
            text = shown[buffs[0]]
            gear = {"name": f"{plain} ({text})" if text else plain}
            gear |= {k: v for k, v in (("seconds", first["seconds"]), ("stacks", first["stacks"] if first["stacks"] > 1 else 0), ("lostOnSwap", first["lostOnSwap"]), *((k, names.get(first.get(k), first.get(k))) for k in KEPT)) if v}
            out[names[buffs[0]]] = gear | written(merged, names, out, constant(label), first["stacks"] > 1)
        piece = written(self.gear, names, out, constant(label), False)
        return piece, [written(cast, names, out, constant(label), False) for cast in self.casts], out


def held(trigger):
    if not trigger:
        return set()
    return {trigger[1]} if trigger[0] == "held" else set().union(*(held(part) for part in trigger[1:] if isinstance(part, list)))


def joined(changes):
    one = collections.OrderedDict()
    for change in changes:
        key = json.dumps([change[k] for k in ("on", "when", "every", "period", "each", "takes", "extends")] + ([len(one)] if change["takes"] or change["extends"] else []))
        if key in one:
            one[key]["gives"] += [g for g in change["gives"] if g not in one[key]["gives"]]
            one[key]["gains"] |= change["gains"]
        else:
            one[key] = dict(change)
    out = collections.OrderedDict()
    for change in one.values():
        key = json.dumps([v for k, v in change.items() if k != "when"])
        if key in out and out[key]["when"] and change["when"]:
            out[key]["when"] = both("any", [out[key]["when"], change["when"]])
        else:
            out[key] = dict(change)
    return list(out.values())


def why(when):
    words = [w for part in ([when] if when and when[0] not in ("all", "any") else (when or [None])[1:]) if isinstance(part, list) for w in part[1:] if isinstance(w, str)]
    return re.sub(r"(?<=[a-z])(?=[A-Z])", " ", words[0]).lower() if words else ""


def constant(name):
    plain = unicodedata.normalize("NFKD", name).encode("ascii", "ignore").decode()
    return re.sub(r"[^A-Z0-9]+", "_", plain.replace("'", "").upper()).strip("_")


def written(gear, names, out, label, per_stack):
    def named(trigger):
        if trigger[0] == "held":
            return ["held", names.get(trigger[1], trigger[1]), *trigger[2:]]
        return [trigger[0], *(named(p) if isinstance(p, list) else p for p in trigger[1:])]

    to = {}
    stats = whole(gear["stats"])
    if stats:
        to["stats"] = stats
        if per_stack:
            to["perStack"] = True
    pays = collections.OrderedDict()
    for pay in gear["pays"]:
        pays.setdefault(json.dumps([named(pay["when"]), pay.get("perStack")]), []).extend(pay["stats"])
    if pays:
        to["pays"] = [{"when": json.loads(key)[0], "stats": whole(lines)} | ({"perStack": True} if json.loads(key)[1] else {}) for key, lines in pays.items()]
    changes = []
    for change in gear["changes"]:
        when = named(change["when"]) if change["when"] else None
        gives = []
        for buff, holder, *n in change["gives"]:
            give = [names[buff], holder] + (["each"] if change["each"] else n)
            if give not in gives:
                gives.append(give)
        if change["every"]:
            gap = f"{label}_GAP"
            n = 2
            while gap in out:
                gap, n = f"{label}_GAP_{n}", n + 1
            out[gap] = {"name": "", "seconds": change["every"]}
            when = both("all", ([when] if when else []) + [["not", ["held", gap]]])
            gives.append([gap, "own"])
        change = {"on": change["on"], "when": when, "gives": gives, "takes": [[names.get(b, b), h, *([n] if n else [])] for b, h, n in change["takes"]],
                  "extends": [[names.get(b, b), h, n] for b, h, n in change["extends"]], "gains": change["gains"], "seconds": change["period"]}
        changes.append({k: v for k, v in change.items() if v})
    if changes:
        to["changes"] = changes
    return to


def whole(lines):
    lines = [list(line) for line in lines]
    six = collections.defaultdict(list)
    for line in lines:
        if line[0] == "DmgBonus" and len(line) == 3 and line[2] in ELEMENTS[1:]:
            six[line[1]].append(line)
    for value, of in six.items():
        if len(of) == 6:
            at = lines.index(of[0])
            lines = [line for line in lines if line not in of]
            lines.insert(at, ["DmgBonus", value])
    return lines
