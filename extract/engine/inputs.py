"""Writes which skill each button gives, one JSON file per resonator, from their input blueprints: inputs/<resonator id>.json,
and inputs/shared.json, what every blueprint does for a button that has no function of its own (docs/extract/inputs.md). `Swap in` is
what the resonator casts on arriving without an Intro, from the `FightCommand` of their own blueprint. tags/<resonator id>.json: what
gives each tag those ask for.

usage: python -I inputs.py [<slug or id> ...] [--build live|beta|<build>] [--to <folder>] [--unread]   (from extract/engine/)
no name: every resonator; --to: in place of extract/data; --unread: only prints each condition that has no words here, with whose it is
first: wuwa_extract's export/combat/kit/inputs.py <build>, which exports the blueprints, and its kitbuild and frames for all"""
import argparse
import collections
import functools
import json
import math
import multiprocessing
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from engine.rows import MODE, number, period  # noqa: E402
from look import assets, game, rows  # noqa: E402
from look.who import signed  # noqa: E402
from wuwa_extract import ROOT  # noqa: E402
import inputs as bp  # noqa: E402  wuwa_extract's own

# the Waybreaker's mechsuit: no export of its frames or its kit
LEFT_OUT = {"7101"}
BASE = f"{bp.CHARACTER}/Input/Blueprints/BP_InputComponent"
MODELS = "Client/Content/Aki/Data/Entity/Sub_DT_ModelConfig/DT_ModelConfig_Player"
ACTIONS = f"{bp.CHARACTER}/Input/Enum/EInputAction"
STATES = {"按下": "press", "长按": "hold", "抬起": "release"}
ARRIVAL, ARRIVES = "FightCommand", "Swap in"
# ECommandType
COMMANDS = {2: "jump", 3: "climb", 4: "sprint", 5: "fast swim", 6: "fast climb", 8: "walk or run", 9: "event", 10: "soar", 11: "nothing", 12: "drop"}
# EAttributeType
GAUGES = {60: "energy", 62: "forte1", 64: "forte2", 66: "forte3", 68: "forte4"}
OPPOSITE = {">=": "<", "<": ">=", ">": "<=", "<=": ">", "==": "!=", "!=": "=="}

# What is the same in every fight, with its answer. A tag that the resonator's own rows or plays give is asked all the same.
SETTLED = [
    (r"CanResponseInput\(\)", True, "the engine's `input` and `morph` blocks (InputFunctionCommon.CanResponseInput: those two tags, or hitstun, water, climbing, a slide, a grab)"),
    (r"通用_(攻击|技能1|瞄准)按下", False, "攻击 is cleared on every press (InputFunctionAttack.AttackFunction); no blueprint and no class sets the other two"),
    (r"MovementMode == 6", False, "beside CustomMovementMode 5: walking on water (CharacterWalkOnWaterComponent)"),
    (r"CustomMovementMode == 5", False, "walking on water (CharacterWalkOnWaterComponent)"),
    (r"CanJumpPress\(\)", True, "what a jump may cut is the engine's (CharacterMoveComponent.CanJumpPress: the ground with a skill that lets it out, or the air)"),
    (r"GetCommandInterval\(3, 1\) <= [\d.]+", False, "a climb in the last moment (CharacterInputComponent.ExecuteInputCommandInternal notes ECommandType.Climb alone)"),
    (r"tag 行为状态\.位置状态\.(攀爬|水中|滑雪)", False, "no fight is in water, on a wall or on skis (CharacterUnifiedStateComponent.PositionEnumToTag)"),
    (r"tag 行为状态\.动作状态\.(XA|摇荡|加速游泳)", False, "soaring (StrengthHandle.FlyTag), the grapple's swing and swimming"),
    (r"tag 行为状态\.(动作状态\.受击\.\S+|逻辑状态\.(濒死|濒死销毁推迟|溺水|空中入水))", False, "struck, dying or drowning: the resonators are never hit"),
    (r"tag 功能\.功能制作\.被击硬直时间", False, "hitstun: the resonators are never hit"),
    (r"tag 角色\.Common\.技能通用标识\.闪避\.击飞落地可闪避", False, "a dodge out of a knockdown: the resonators are never hit"),
    (r"tag 角色\.BaseRole\.技能通用标识\.幻象变身中", False, "a transform echo's morph: the engine's `morph` block"),
    (r"tag 关卡\.\S+", False, "a level's own mode"),
    (r"tag 功能\.功能制作\.QTE\.(QTE可使用|CD)", False, "an arrival with an Intro, or while one is on its way: RoleTeamComponent.OnChangeRole plays that instead"),
    (r"tag 角色\.Common\.BUFF通用标识\.无QTE则强制出场技", False, "a scripted scene's forced arrival"),
]
SETTLED = [(re.compile(asked), answer) for asked, answer, _ in SETTLED]
# The tags asked for that a class of the game sets by itself.
CODE = {
    "行为状态.动作状态.受击": "CharacterUnifiedStateComponent.MoveTagList",
    "行为状态.动作状态.正常潜水": "CharacterUnifiedStateComponent.MoveTagList",
    "行为状态.动作状态.滑翔": "CharacterUnifiedStateComponent.MoveTagList",
    "行为状态.动作状态.滑坡.普通滑坡": "CharacterUnifiedStateComponent.MoveTagList",
    "行为状态.动作状态.风筝": "CharacterUnifiedStateComponent.MoveTagList",
    "行为状态.动作状态.悬浮.近地": "CharacterFloatingComponent.CheckGround",
    "行为状态.逻辑状态.进入战斗": "CharacterUnifiedStateComponent.TryAddInFightTags",
    "功能.功能制作.保持持续奔跑": "InputContinuously.UpdateAutoMovingTag",
    "功能.功能制作.被击硬直时间": "CharacterHitComponent",
    "角色.Common.拥有锁定目标": "CharacterLockOnComponent",
    "角色.Common.BUFF通用标识.禁止瞄准模式": "CameraConfigController.EnableHookConfig",
    "关卡.Common.镜头": "QuickHackController",
    **{f"角色.BulingMd10011.卦象.结算准备.{of}": "SpecialSkillBuling.SetSpecialEnergyTag" for of in ("空", "1AB", "2BA", "3AA", "4BB", "5A", "6B")},
}
# The fields of a buff row that keep it from being given, or its tags from standing.
UNDER = ("ApplicationTagRequirements", "ApplicationTagIgnores", "ApplicationSourceTagRequirements", "ApplicationSourceTagIgnores",
         "OngoingTagRequirements", "OngoingTagIgnores", "ExtraEffectRequirements")
GROUND = "IsMovingOnGround()"
SAME = {"isInAir": (GROUND, False), "tag 行为状态.位置状态.地面": (GROUND, True), "tag 行为状态.位置状态.空中": (GROUND, False)}


class Givers:
    """What of a resonator gives each tag, by its decoded name: {kind: which}. A skill's own tags stand from its cast to its end
    (Skill.BeginSkillBuffAndTag, EndSkill), its cooldown's while it has no charge left (GroupSkillCdInfo.OnCountChanged)."""

    def __init__(self, kit=None):
        self.of, self.main, self.priority = collections.defaultdict(lambda: collections.defaultdict(set)), set(), {}
        self.added, self.fills = {}, {}
        self.spans, self.casts = collections.defaultdict(lambda: collections.defaultdict(set)), collections.defaultdict(set)
        if not kit:
            return
        for row in kit.data["buffs"].values():
            self.add("buff", row["Id"], row.get("GrantedTags") or [])
        for _, skill, row in rows.tables(kit, rows.SKILLS):
            if skill.isdigit():
                self.add("skill", int(skill), bp.default(row.get("SkillTag") or []))
                self.add("cooldown", int(skill), bp.default((row.get("CooldownConfig") or {}).get("CdTags") or []))
                self.casts[(row.get("SkillGA") or {}).get("AssetPathName", "").rsplit(".", 1)[-1].removesuffix("_C")].add(int(skill))
                if row.get("GroupId") == 1:
                    self.main.add(int(skill))
        for skill, of in kit.frames["skills"].items():
            self.priority[int(skill)] = of["castPriority"]
            self.add("play", int(skill), [tag for tag, *_ in of.get("holds", [])] + [tag for p in of["plays"] for tag, *_ in p.get("tags", [])])
            for p in of["plays"]:
                for tag, *span in p.get("tags", []):
                    self.spans[game.names().name(tag)][f"{skill} {p['montage']}"].add(tuple(span))
        self.added, self.fills = self.stacks(kit), self.filled(kit)
        for package in kit.assets("/([Gg][AaBb]|BP)_"):
            name = package.rsplit("/", 1)[1]
            for code in assets.functions(package).values():
                self.add("blueprint" if name.startswith("BP_") else "ability", name, [tag for _, line in code for tag in ADDED.findall(line)])

    def add(self, kind, which, tags):
        for tag in tags:
            self.of[game.names().name(tag)][kind].add(which)

    def stacks(self, kit):
        """The spans of each buff a play gives by itself, a stack each: {tag: {play: [[from, until or None]]}}. From its skill's row
        and its montages' notifies; not those a buff row or an ability puts under a condition."""
        granting = {int(row["Id"]): row for row in kit.rows("buff").values() if row["GrantedTags"] and row["DurationPolicy"]
                    and not any(row[field] for field in UNDER) and row["Probability"] >= 10000}
        out = collections.defaultdict(lambda: collections.defaultdict(list))
        for _, skill, row in rows.tables(kit, rows.SKILLS):
            of = kit.frames["skills"].get(skill)
            own = {game.names().name(tag) for tag in bp.default(row.get("SkillTag") or [])}
            shipped = [montage["AssetPathName"].split(".")[0].replace("/Game/", "Client/Content/") for montage in row.get("Animations") or []]
            paths = {path.rsplit("/", 1)[1].lower(): path for path in shipped}
            plays = {p["montage"]: p for p in of["plays"] if p.get("montage")} if of else {}
            for play in plays.values() or ([{"montage": ""}] if skill.isdigit() and not shipped else ()):
                end, given = next((play[k] for k in ("end", "then", "length") if k in play), 0), []
                if not play.get("starts"):
                    given += [(buff, 0, None) for buff in row.get("SkillStartBuff") or []] + [(buff, 0, end) for buff in row.get("SkillBuff") or []]
                path = paths.get(play["montage"].lower())
                for notify in assets.montage(path)[1] if path and os.path.exists(game.file(path)) else ():
                    at, buff = notify["frame"] + play.get("starts", 0), (notify.get("props") or {}).get("BuffId")
                    if notify["name"] in ("AddBuff", "S:AddBuff"):
                        given.append((buff, at, None if notify["name"] == "AddBuff" else notify["end"] + play.get("starts", 0)))
                    elif notify["name"] == "RemoveBuff":
                        given = [(of, since, at if of == buff and since <= at else until) for of, since, until in given]
                for buff, since, until in given:
                    if not (row_of := granting.get(buff)) or (ends := row_of.get("RemovalTagRequirements")) and {game.names().name(t) for t in ends} <= own:
                        continue
                    if until is None and row_of["DurationPolicy"] == 2 and (lasts := max(row_of["DurationMagnitude"])) >= 0:
                        until = since + round(lasts * 60)
                    for tag in row_of["GrantedTags"]:
                        out[game.names().name(tag)][f"{skill} {play['montage']}".strip()].append([since, until])
        return out

    def filled(self, kit):
        """The gauges each skill fills by itself from its cast on: {skill: {attribute: (seconds from one step to the next, a step, steps)}}."""
        out = collections.defaultdict(dict)
        for _, skill, row in rows.tables(kit, rows.SKILLS):
            for of in (kit.rows("buff").get(str(buff)) or {} for buff in row.get("SkillStartBuff") or []):
                attribute, (step, *_) = of.get("GameAttributeID"), of.get("ModifierMagnitude") or [0]
                if attribute in GAUGES and step > 0 and of["DurationPolicy"] == 2 and of["BExecutePeriodicEffectOnApplication"] and (every := period(of)):
                    out[int(skill)][attribute] = every, step, int(max(of["DurationMagnitude"]) / every) + 1
        return out

    def under(self, tag):
        """Those of a tag and of its children, which count as it (TagContainer.ContainsTag)."""
        out = collections.defaultdict(set)
        for name, givers in self.of.items():
            if f"{name}.".startswith(f"{tag}."):
                for kind, which in givers.items():
                    out[kind] |= which
        return out

    @functools.cache  # noqa: B019
    def skills(self, tag):
        """The main skills a tag stands for, where nothing else gives it: none two of them play at once (DoCheckInterrupt)."""
        givers = self.under(tag)
        of = givers["skill"] | givers["play"]
        return of if givers["skill"] and of <= self.main and givers.keys() <= {"skill", "play"} else frozenset()

    def told(self, tag):
        """What the data says of a tag: the buffs of no resonator's kit only where nothing else gives it."""
        givers, spans = self.under(tag), collections.defaultdict(set)
        for name, plays in self.spans.items():
            if f"{name}.".startswith(f"{tag}."):
                for play, of in plays.items():
                    spans[play] |= of
        out = {"name": tag, "skills": sorted(givers["skill"]), "cooldowns": sorted(givers["cooldown"]),
               "plays": {play: sorted(map(list, of)) for play, of in sorted(spans.items())}, "buffs": sorted(givers["buff"]),
               "abilities": {name: sorted(self.casts.get(name, ())) for name in sorted(givers["ability"])},
               "added": {play: sorted(of, key=lambda span: span[0]) for name, plays in sorted(self.added.items()) if f"{name}.".startswith(f"{tag}.")
                         for play, of in sorted(plays.items())},
               "blueprints": sorted(givers["blueprint"]), "code": CODE.get(tag)}
        if not any(of for kind, of in out.items() if kind != "name"):
            out["elsewhere"] = sorted(i for name, ids in granted().items() if f"{name}.".startswith(f"{tag}.") for i in ids)
        return {k: v for k, v in out.items() if v}


@functools.cache
def granted():
    """Every buff row of the game by each tag it grants."""
    out = collections.defaultdict(set)
    for row in game.ask("buff", "1", []).values():
        for tag in row.get("GrantedTags") or []:
            out[game.names().name(tag)].add(int(row["Id"]))
    return out


ADDED = re.compile(r"(?<!\w)(?:AddTag|AddTagWithDuration|AddLooseGameplayTags?|施法者添加标签)\((?:MakeLiteralGameplayTag\()?[^()']*'([^']+\.[^']+)'")


class Run(bp.Run):
    givers = Givers()
    # The gauges the button's hold fills until it is let go: {attribute: (from when it is down, *filled)}.
    charges = {}

    def __init__(self, blueprint, assumed):
        super().__init__(blueprint, assumed)
        self.begun = None

    def begin(self, skill):
        """A blueprint that calls its parent's function begins two on one frame: the second comes out only where its priority is above
        the first's, which has no window yet (BaseSkillComponent.DoCheckInterrupt)."""
        level = lambda of: self.givers.priority[int(of)]  # noqa: E731
        if self.begun is None or level(skill) > level(self.begun):
            self.begun = skill

    def settled(self, asked):
        if not asked.startswith("tag "):
            return next((answer for of, answer in SETTLED if of.fullmatch(asked)), None)
        tag = game.names().name(asked[4:])
        if MODE.fullmatch(tag):
            return False
        answer = None if self.givers.under(tag) else next((answer for of, answer in SETTLED if of.fullmatch(f"tag {tag}")), None)
        mine = self.givers.skills(tag)
        for known, yes in self.assumed.items():
            if answer is None and known.startswith("tag "):
                other = game.names().name(known[4:])
                if yes and f"{other}.".startswith(f"{tag}."):
                    answer = True
                elif not yes and f"{tag}.".startswith(f"{other}.") or yes and mine and (its := self.givers.skills(other)) and not mine & its:
                    answer = False
        return answer

    def ask(self, asked):
        if asked in SAME:
            same, yes = SAME[asked]
            return self.ask(same) == yes
        if m := re.fullmatch(r"count\((.*)\) (\S+) (\d+)", asked):
            tag, sign, n = f"tag {m[1]}", m[2], int(m[3])
            if (sign, n) in (("==", 0), ("<", 1), ("<=", 0)):
                return not self.ask(tag)
            if self.settled(tag) is False or self.assumed.get(tag) is False:
                return {"==": 0 == n, "<": 0 < n, "<=": 0 <= n}[sign]
        if (m := re.fullmatch(r"GetAttributeCurrentValue\((\d+)\) (<=|<) (-?[\d.]+)", asked)) and int(m[1]) in self.charges:
            since, every, step, steps = self.charges[int(m[1])]
            over = math.floor(float(m[3]) / step) + 1 if m[2] == "<=" else math.ceil(float(m[3]) / step)
            return over > steps or self.compare("time", "<", f"{round(since + max(over - 1, 0) * every, 3):g}")
        answer = self.settled(asked)
        return super().ask(asked) if answer is None else answer


class Command:
    def __init__(self, kind):
        self.kind = kind


class Frame(bp.Frame):
    def call(self, e, on):
        """A shared getter by out parameter: the reader leaves its result without what it was asked for."""
        if bp.name(e["Function"]) == "获取Current属性值":
            _, attribute, *_, into = e["Parameters"]
            self.store(into, bp.Symbol(f"GetAttributeCurrentValue({self.value(attribute)})"))
            return None
        if self.function == ARRIVAL and (function := bp.name(e["Function"])) in ("BeginSkill", "ContainsTag", "ContainsAnyTag"):
            *whose, tags = [self.value(p) for p in e["Parameters"][:2]]
            if function == "BeginSkill":
                self.run.begin(bp.only(tags))
                return True
            of = bp.text(whose[0]) if whose else bp.text(on)
            asked = [(f"{of}: " if "GetDynamicEntity" in of else "") + f"tag {bp.text(tag)}" for tag in bp.flat(tags)]
            return bp.Symbol(" or ".join(asked), lambda run: any(run.ask(one) for one in asked))
        return super().call(e, on)

    def native(self, function, args):
        if function != "InRange_FloatFloat" or not bp.text(args[0]).startswith("GetAttributeCurrentValue("):
            return super().native(function, args)
        of, least, most, takes_least, takes_most = args
        ends = (">=" if takes_least else ">", bp.text(least)), ("<=" if takes_most else "<", bp.text(most))
        return bp.Symbol(f"{function}({bp.text(of)})", lambda run: all(run.compare(bp.text(of), *end) for end in ends))

    def go(self):
        made = super().go()
        result = self.locals.get("ReturnValue")
        kind = result.get("CommandType") if isinstance(result, dict) else result[0] if isinstance(result, list) and result else 0
        if self.function[-2:] not in STATES or isinstance(made, bp.Skill) or kind in (0, 1):
            return made
        return Command(COMMANDS[kind])


bp.Run, bp.Frame = Run, Frame


class Tree:
    """A function's decisions, each question once on a way; the same subtree is the same number."""

    def __init__(self, blueprint):
        self.blueprint, self.nodes, self.known, self.runs = blueprint, [None], {None: 0}, 0

    def add(self, node):
        if node not in self.known:
            self.known[node] = len(self.nodes)
            self.nodes.append(node)
        return self.known[node]

    def read(self, function, assumed=None):
        assumed, self.runs = assumed or {}, self.runs + 1
        if self.runs > bp.MOST_PATHS:
            raise RuntimeError(f"{self.blueprint.path} {function}: over {bp.MOST_PATHS} runs")
        try:
            run = Run(self.blueprint, assumed)
            self.dispatch(run, f"{function}事件")
            result = Frame(run, self.blueprint.owner(function), function, [bp.Symbol("isInAir" if function == ARRIVAL else "time")]).go()
        except bp.Unknown as e:
            asked = str(e)
            yes, no = self.read(function, {**assumed, asked: True}), self.read(function, {**assumed, asked: False})
            return yes if yes == no else self.add((asked, yes, no))
        if function == ARRIVAL:
            result = bp.Skill(run.begun) if run.begun else None
        if isinstance(result, Command):
            return self.add((None, "command", result.kind))
        return self.add((None, "skill", bp.text(result.number))) if isinstance(result, bp.Skill) and result.number else 0

    def dispatch(self, run, event):
        """The function of the same press that is run just ahead (CharacterInputComponent.GetCommand), for the fields it leaves. One it does not
        come to is empty: what an earlier press left there was spent by the skill that press gave."""
        if not (owner := self.blueprint.owner(event)):
            return
        Frame(run, owner, event, [bp.Symbol("time")]).go()
        stored = [e.get("Variable") or {} for e in owner.code[event] if e["Token"].startswith("EX_Let")]
        for field in (bp.variable(of) for of in stored if of.get("Token") == "EX_InstanceVariable"):
            run.fields.setdefault(field, 0)

    @functools.cache  # noqa: B019
    def branches(self, node, rest=0):
        """The ways of `node` in order, the first that is met its result; where none is, `rest` stands."""
        if node == rest:
            return ()
        asked, yes, no = self.nodes[node] or (None, None, None)
        if asked is None:
            return (((), node),)

        def on(answer, ways):
            return tuple((((asked, answer), *when), to) for when, to in ways)
        ways = [on(True, self.branches(yes, no)) + self.branches(no, rest), on(False, self.branches(no, yes)) + self.branches(yes, rest)]
        if no == rest:
            ways.append(on(True, self.branches(yes, rest)))
        if yes == rest:
            ways.append(on(False, self.branches(no, rest)))
        return min(ways, key=lambda w: (len(w), sum(len(when) for when, _ in w)))

    def result(self, node):
        return self.nodes[node][1:] if node else ("command", "nothing")


def joined(ways):
    """Neighbours alike but for one condition become one that asks for either; so do two runs of them, all but for the same."""
    out = [(tuple((c,) for c in when), to) for when, to in ways]
    size = 1
    while size <= len(out) // 2:
        for i in range(len(out) - 2 * size + 1):
            if merged := either(out[i:i + size], out[i + size:i + 2 * size]):
                out[i:i + 2 * size] = merged
                size = 0
                break
        size += 1
    return out


def either(ways, others):
    out, asked = [], None
    for (a, to), (b, other) in zip(ways, others):
        left, right = [x for x in a if x not in b], [x for x in b if x not in a]
        if to != other or len(left) != 1 or len(right) != 1 or asked not in (None, (left, right)):
            return None
        asked = left, right
        out.append((tuple(x + right[0] if x == left[0] else x for x in a), to))
    return out


class Words:
    def __init__(self):
        self.tags, self.unread = {}, collections.Counter()

    def tag(self, shipped):
        number_of = signed(shipped)
        self.tags[number_of] = game.names().name(shipped)
        return number_of

    def one(self, asked, yes):
        """A condition as [what, ..., sign, number], or [what, ...] and ["not", what, ...]."""
        plain = self.known(asked)
        if plain is None:
            self.unread[asked] += 1
            plain = ["unread", asked]
        if plain[-1] is None:  # compared: its sign and number come before it
            *what, sign, n, _ = plain
            return [*what, sign if yes else OPPOSITE[sign], n]
        if plain[0] == "ground":
            return [plain[0] if yes else "air"]
        return plain if yes else ["not", *plain]

    def known(self, asked):
        if asked == GROUND:
            return ["ground"]
        if asked in ("GetSkillAcceptInput()", "GetCommonSkillCanBeInterrupt()", "HasMoveAxisInput()", "GetDirectionState() == 1"):
            return [{"GetS": "window", "GetC": "ended", "HasM": "moving", "GetD": "aiming"}[asked[:4]]]
        if asked.startswith("tag "):
            return ["tag", self.tag(asked[4:])]
        if m := re.fullmatch(r"NearlyEqual_FloatFloat\((\S+), GetAttributeCurrentValue\(61\), [\d.]+\)", asked):
            return [*self.known(f"{m[1]} == GetAttributeCurrentValue(61)")]
        if m := re.fullmatch(r"D_EqualEqual_VectorVector\(TraceGround\(.*, (\d+)\)\), False\), EX_6E, [\d.]+\)", asked):
            return ["above", int(m[1])]
        if not (m := re.fullmatch(r"(.*) (==|<=|<) (.*)", asked)):
            return None
        left, sign, right = m[1], m[2], m[3]
        if m := re.fullmatch(r"GetAttributeCurrentValue\((\d+)\)", left):
            gauge, most = GAUGES.get(int(m[1])), f"GetAttributeCurrentValue({int(m[1]) - 1})"
            if gauge and (of := re.fullmatch(re.escape(most) + r"(?: (\*|/) ([\d.]+))?", right)):
                n = float(of[2] or 1)
                return [gauge, "of its most", sign, number(1 / n if of[1] == "/" else n), None]
            return [gauge, sign, number(float(right)), None] if gauge and re.fullmatch(r"-?[\d.]+", right) else None
        if not re.fullmatch(r"-?[\d.]+", right):
            return None
        n = number(float(right))
        if m := re.fullmatch(r"GetAttributeCurrentValue\((\d+)\) / GetAttributeCurrentValue\((\d+)\)", left):
            return [GAUGES[int(m[1])], "of its most", sign, n, None] if int(m[1]) in GAUGES and int(m[2]) == int(m[1]) - 1 else None
        if left == "time":
            return ["held", sign, n, None]
        if m := re.fullmatch(r"count\((.*)\)", left):
            return ["count", self.tag(m[1]), sign, n, None]
        for form, what in ((r"GetBuffCountById\((\d+), True\)", "buff"), (r"GetNextMultiSkillId\((\d+)\)", "next stage")):
            if m := re.fullmatch(form, left):
                return [what, int(m[1]), sign, n, None]
        if left == "GetSkillIdWithGroupId(1)":
            return ["playing", n]
        return ["stamina", sign, n, None] if left == "GetFormationAttribute(1)" else None

    def result(self, kind, said):
        if kind == "command":
            return {"command": said}
        if said.isdigit():
            return {"skill": int(said)}
        if m := re.fullmatch(r"GetNextMultiSkillId\((\d+)\)", said):
            return {"nextStageOf": int(m[1])}
        if m := re.fullmatch(r"(\d+) \+ count\((.*?)\)(?: to (\d+))?", said):
            return {"skill": int(m[1]), "plusCount": self.tag(m[2])} | ({"upTo": int(m[3])} if m[3] else {})
        self.unread[said] += 1
        return {"unread": said}

    def condition(self, either):
        said = [self.one(asked, yes) for asked, yes in either]
        return said[0] if len(said) == 1 else ["any", *said]

    def branch(self, when, to):
        out = self.result(*to)
        return out | ({"when": [self.condition(either) for either in when]} if when else {})


def settings(blueprint, actions):
    """After how long a button is held (长按配置), and for how long a press that gave nothing is kept (输入缓存), in seconds."""
    out = {}
    for field, name, keep in (("长按配置", "holdAfter", {"触发时间": None}), ("输入缓存", "keeps", STATES)):
        rows = next((b.defaults[field] for b in blueprint.chain() if field in b.defaults), [])
        for row in rows:
            button = bp.BUTTONS.get(actions.get(row["Key"].split("::")[-1]))
            times = {k.split("_")[0]: v for k, v in row["Value"].items()}
            said = {to: number(times[k]) for k, to in keep.items() if times.get(k, 0) > 0}
            if button and said:
                out.setdefault(name, {})[button] = said if name == "keeps" else said[None]
    return out


def ways(blueprint, function, words):
    tree = Tree(blueprint)
    return [words.branch(when, tree.result(to)) for when, to in joined(tree.branches(tree.read(function)))]


def decided(blueprint, words, hold_after):
    out = {}
    for button, name in bp.BUTTONS.items():
        Run.charges = {}
        for state, of in STATES.items():
            if blueprint.owner(button + state):
                out[f"{name} {of}"] = given = ways(blueprint, button + state, words)
                if of == "hold" and name in hold_after:
                    Run.charges = {gauge: (hold_after[name], *fill) for way in given for gauge, fill in Run.givers.fills.get(way.get("skill"), {}).items()}
    Run.charges = {}
    return out


def arrivals(kit, words):
    """What each of a resonator's own blueprints casts on arriving without an Intro, by the folder it is in: RoleTeamComponent.OnChangeRole
    calls the role's `GoBattle`, and that `FightCommand(isInAir)`. Of the blueprints there, those a model is made with."""
    with open(game.combat("sk", *MODELS.split("/")) + ".json", encoding="utf-8") as f:
        used = set(re.findall(r"/Game/Aki/Character/(Role/[^.\"]*/BP_[^.\"]*)\.", f.read()))
    out = {}
    for path in kit.assets(r"/Character/Role/[^/]+/[^/]+/BP_[^/]*$"):
        blueprint = bp.Blueprint.at(os.path.join(game.OUT, "sk"), path)
        if game.shown(path).removeprefix("Character/") in used and blueprint.owner(ARRIVAL) and (found := ways(blueprint, ARRIVAL, words)):
            assert out.get(folder := path.split("/")[6], found) == found, f"{path}: another arrival beside it"
            out[folder] = found
    return out


def states(play):
    """The tags that pick a play over its skill's others."""
    of = {re.split(r"[<>=!]", part)[0] for part in (play.get("held") or "").split(" + ")}
    return {tag for tag in of if tag and not tag.startswith("gauge") and not MODE.fullmatch(game.names().name(tag))}


def folders(kit, root):
    """The input blueprints of a resonator, a form's of its own behind."""
    tables = {skill["table"].split("/")[0] for skill in kit.frames["skills"].values()}
    return [p for p in bp.blueprints(root) if p.split("/")[6] in tables
            and any(b.path == BASE for b in bp.Blueprint.at(root, p).chain())]


def write(path, value):
    lines = []
    for name, of in value.items():
        if name == "tags":
            lines.append(f'"tags": {json.dumps(of, ensure_ascii=False)}')
            continue
        rows = [f"    {json.dumps(k)}: " + (json.dumps(v) if k in ("holdAfter", "keeps") or not v else
                                            "[\n" + ",\n".join(f"      {json.dumps(b, ensure_ascii=False)}" for b in v) + "\n    ]") for k, v in of.items()]
        lines.append(f"{json.dumps(name, ensure_ascii=False)}: {{\n" + ",\n".join(rows) + "\n  }")
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write("{\n" + ",\n".join(f"  {line}" for line in lines) + "\n}\n")


def made(job):
    build, slug, to = job
    game.use(build)
    root = game.combat("roleblueprints")
    with open(os.path.join(root, *ACTIONS.split("/")) + ".json", encoding="utf-8") as f:
        names = next(e for e in json.load(f) if e["Type"] == "UserDefinedEnum")["Properties"]["DisplayNameMap"]
    actions, words, out = {n["Key"]: n["Value"]["SourceString"] for n in names}, Words(), {}
    base = bp.Blueprint.at(root, BASE)
    Run.givers = Givers()
    shared = settings(base, actions)
    shared |= decided(base, words, shared.get("holdAfter", {}))
    common = {str(k): v for k, v in words.tags.items() if str(k) in re.findall(r"-?\d+", json.dumps(shared))}
    if slug:
        kit, words = game.Kit(slug), Words()
        Run.givers = Givers(kit)
        arriving = arrivals(kit, words)
        for path in folders(kit, root):
            blueprint, folder = bp.Blueprint.at(root, path), path.split("/")[6]
            of = settings(blueprint, actions)
            of |= decided(blueprint, words, of.get("holdAfter", {})) | ({ARRIVES: arriving.pop(folder)} if folder in arriving else {})
            out[path.rsplit("/", 1)[1]] = {k: of.get(k, []) for k in shared | of if of.get(k, []) != shared.get(k, [])}
        assert not arriving, f"{slug}: no input blueprint beside what {', '.join(arriving)} casts on arriving"
    else:
        out["BP_InputComponent"] = {k: v for k, v in shared.items() if v}
    used = {n for of in out.values() for n in re.findall(r"-?\d+", json.dumps(of))}
    out["tags"] = {str(k): v for k, v in sorted(words.tags.items()) if str(k) in used}
    if to:
        write(os.path.join(to, "inputs", f"{kit.id if slug else 'shared'}.json"), out)
    if slug and to:
        held = {str(signed(tag)): game.names().name(tag) for of in kit.frames["skills"].values() for play in of["plays"] for tag in states(play)}
        told = {k: Run.givers.told(name) for k, name in sorted((common | out["tags"] | held).items(), key=lambda x: int(x[0]))}
        with open(os.path.join(to, "tags", f"{kit.id}.json"), "w", encoding="utf-8", newline="\n") as f:
            f.write("{\n" + ",\n".join(f"  {json.dumps(k)}: {json.dumps(v, ensure_ascii=False)}" for k, v in told.items()) + "\n}\n")
    counts = [sum(len(v) for k, v in of.items() if " " in k) for name, of in out.items() if name != "tags"]
    return slug, sum(counts), words.unread


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("slugs", nargs="*")
    parser.add_argument("--build", default="live")
    parser.add_argument("--to", default=str(ROOT / "extract" / "data"))
    parser.add_argument("--unread", action="store_true")
    args = parser.parse_args()
    game.use(args.build)
    if not bp.blueprints(game.combat("roleblueprints")):
        sys.exit(f"no input blueprints of {game.BUILD}: run wuwa_extract's export/combat/kit/inputs.py {game.BUILD}")
    kits = [game.Kit(slug) for slug in args.slugs or [k["slug"] for k in game.kits() if str(k["role"]) not in LEFT_OUT]]
    game.names(), game.listing()
    to = None if args.unread else args.to
    if to:
        for folder in ("inputs", "tags"):
            os.makedirs(os.path.join(to, folder), exist_ok=True)
    with multiprocessing.Pool(4) as pool:
        done = pool.map(made, [(args.build, slug, to) for slug in (None, *(kit.slug for kit in kits))], 1)
    whose = collections.defaultdict(set)
    for slug, _, unread in done:
        for asked in unread:
            whose[asked].add(slug or "shared")
    if args.unread:
        for asked, slugs in sorted(whose.items(), key=lambda x: (-len(x[1]), x[0])):
            print(f"{', '.join(sorted(slugs))}: {asked}")
        return
    print(f"{len(kits)} resonators from {game.BUILD} into {to}: {sum(n for _, n, _ in done)} branches; {len(whose)} conditions unread")


if __name__ == "__main__":
    main()
