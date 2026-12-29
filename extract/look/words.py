import contextlib
import functools

from look import game

DROPPED = {"Id", "GeDesc", "GameplayCueIds", "BRequireModifierSuccessToTriggerCues", "BSuppressStackingCues", "TagLogic"}
SAID = DROPPED | {"DurationPolicy", "DurationMagnitude", "StackLimitCount", "StackExpirationRemoveNumber", "GameAttributeID",
                  "ModifierMagnitude", "CalculationPolicy", "ExtraEffectID", "ExtraEffectParameters", "ExtraEffectParametersGrow1",
                  "ExtraEffectParametersGrow2", "ExtraEffectRequirements", "ExtraEffectReqPara", "ExtraEffectReqSetting", "BuffAction",
                  "BExecutePeriodicEffectOnApplication", "Period"}
FIELDS = {"GrantedTags": "gives tags", "ApplicationTagRequirements": "only on a holder with all of", "ApplicationTagIgnores": "never on a holder with any of",
          "ApplicationSourceTagRequirements": "only from a giver with all of", "ApplicationSourceTagIgnores": "never from a giver with any of",
          "OngoingTagRequirements": "works while its holder has all of", "OngoingTagIgnores": "sleeps while its holder has any of",
          "RemovalTagRequirements": "ends once its holder has all of", "RemovalTagIgnores": "ends once its holder has none of",
          "RemoveBuffWithTags": "removes buffs with tags", "RemoveBuffWithTags2": "removes buffs with tags (2)",
          "GrantedApplicationImmunityTags": "keeps off buffs with all of", "GrantedApplicationImmunityTagIgnores": "but not those with any of",
          "PrematureExpirationEffects": "cut short, gives",
          "RoutineExpirationEffects": "run out, gives", "OverflowEffects": "past its stacks, gives",
          "RelatedExtraEffectBuffId": "has the effects of", "RelatedAttributeBuffId": "has the attributes of", "ReplaceBuffIds": "gives in its place"}
NAMED = {"FormationPolicy": "EBuffFormationPolicy", "StackDurationRefreshPolicy": "EBuffStackDurationRefreshPolicy"}


@functools.cache
def enum(name):
    from csenum import enum as read
    with contextlib.suppress(SystemExit):
        return read(game.BUILD, name)
    return {}


@functools.cache
def reader():
    import kitbuffs
    kitbuffs.EVENTS.update({n: name for n, name in enum("EBuffTriggerType").items() if n not in kitbuffs.EVENTS})
    return kitbuffs


def attribute(i):
    return f"{reader().ATTRS.get(int(i), '?')}({i})"


def level(values):
    if not isinstance(values, list):
        return f"{values:g}" if isinstance(values, float) else str(values)
    if len({str(v) for v in values}) <= 1:
        return level(values[0]) if values else "0"
    return f"{level(values[0])}..{level(values[-1])} (levels 1-{len(values)})"


def percent(values):
    return level([round(v / 100, 4) for v in values] or [0]) + "%"


def modifier(row, shown):
    i, by = row["GameAttributeID"], row["ModifierMagnitude"]
    policy = (row["CalculationPolicy"] or [0])
    how = enum("ECalculationPolicyType").get(policy[0], policy[0])
    head = attribute(i)
    if policy[0] == 0:
        named = shown.get(i)
        return f"{head} {signed(level(by))}" + (f" ({named[0]} {signed(percent(by))})" if named and named[1] else "")
    if policy[0] == 1:
        return f"{head} {signed(percent(by))} of its base"
    if policy[0] in (2, 4, 9) and len(policy) > 1:
        return f"{head} {how} {attribute(policy[1])}: magnitude {level(by)}, {level(row['ModifierMagnitude2'])}, policy {policy}"
    return f"{head} {how} {level(by)}" + (f" policy {policy}" if len(policy) > 1 else "")


def signed(value):
    return value if value.startswith("-") else "+" + value


def interval(p, low, high):
    """AttributeEventEffects: the interval is open below and closed above (AttributeIntervalCheck.CheckListenActiveness)."""
    goal = {"0": "gives", "1": "fires bullet", "2": "goal RemoveBuff (runs nothing)", "3": "gives tag"}.get(p[2], f"goal {p[2]}")
    at = lambda n: p[n] if len(p) > n and p[n] else "0"  # noqa: E731
    return (f"as {'its giver' if at(5) == '1' else 'its holder'}'s {attribute(p[0])} comes over {level(low)} and to at most {level(high)}"
            + (" ten-thousandths of its maximum" if p[1] == "1" else "") + f", {goal} {p[3]}"
            + (" to its giver" if at(6) == "1" else "") + (", taken back outside" if at(4) == "1" else ""))


def snapshot(p, by, plus, shown):
    side, how = enum("ESnapTargetType").get(int(p[0]), p[0]), enum("ESnapCalculateType").get(int(p[2]), p[2])
    out = f"in a hit's own sums ({side}) {attribute(p[1])} {signed(level(by) if p[2] == '0' else percent(by))}"
    named = shown.get(int(p[1]))
    if p[2] == "0" and named and named[1]:
        out += f" ({named[0]} {signed(percent(by))})"
    if p[2] != "0":
        of = p[3].split("#")[0] if p[2] == "2" else p[1]
        out += f" of {enum('ESnapAttributeSourceType').get(int(p[4]), p[4])}'s {enum('EAttributeRefType').get(int(p[5]), p[5])} {attribute(of)}"
        out += f" + {level(plus)}" if p[2] == "2" and any(plus) else ""
    stacks = (p[6] if len(p) > 6 else "0").split("#")
    return out + f" [{how}]" + {"1": ", times its stacks", "2": f", times the stacks of buff {stacks[-1]}"}.get(stacks[0], "")


def effect(row, shown):
    i, p = row["ExtraEffectID"], row["ExtraEffectParameters"]
    one, two = row["ExtraEffectParametersGrow1"], row["ExtraEffectParametersGrow2"]
    kitbuffs = reader()
    from buffs import EFFECTS
    said = ""
    with contextlib.suppress(ValueError, IndexError):
        said = {1: lambda: snapshot(p, one, two, shown), 6: lambda: interval(p, one, two),
                3: lambda: f"on {kitbuffs.EVENTS.get(int(p[0]), p[0])}, fires bullet {p[2]}",
                4: lambda: f"plays damage {p[0]}",
                13: lambda: f"cooldown of {'genre' if p[1:2] == ['1'] else 'skill'} {p[0]}: {percent(one)}, {level(two)}",
                21: lambda: "ends as its giver " + " or ".join({"0": "dies", "1": "is removed"}.get(x, x) for x in (p[0] if p else "0").split("#")),
                24: lambda: f"gives {p[2] if len(p) > 2 and p[2] else 'itself'} to the team ({formation(p)}) within {p[0]} cm",
                26: lambda: f"makes buff {p[1]} last {percent(one)} and {level(two)} ms longer" + (f", to at most {p[2]}" if len(p) > 2 else ""),
                28: lambda: "gives by its stacks: the list of that place", 35: lambda: f"teaches passive {p[0]}",
                58: lambda: f"while up, gives {p[1]} around it within {p[0]} cm"
                }.get(i, lambda: kitbuffs.effect_words({**row, "ExtraEffectID": f"{i}:"}))()
    grown = [f"{name}={level(v)}" for name, v in (("grow1", one), ("grow2", two)) if any(v)]
    return f"effect {i} {EFFECTS.get(i, 'server only')} {p}" + (" " + " ".join(grown) if grown else "") + (f" = {said}" if said else "")


def formation(p):
    return "/".join(enum("ERoleFormationType").get(int(x), x) for x in p[1].split("#")) if len(p) > 1 and p[1] else "everyone"


def time(row):
    endless = row["DurationPolicy"] == 1 or row["DurationPolicy"] == 2 and row["DurationMagnitude"] == [-1]
    kind = "until taken" if endless else "instant" if row["DurationPolicy"] == 0 else f"lasts {level(row['DurationMagnitude'])}s"
    stacks = row["StackLimitCount"]
    ends = {0: ", all go at its end", 1: ", one goes at its end and its time starts again"}
    lost = ends.get(row["StackExpirationRemoveNumber"], f", {row['StackExpirationRemoveNumber']} go at its end") if not endless else ""
    return kind + (f", up to {stacks} stacks{lost}" if stacks != 1 else "") + (f", every {row['Period']:g}s" if row["Period"] else "")


def asks(row):
    for kind, given in zip(row["ExtraEffectRequirements"], row["ExtraEffectReqPara"]):
        try:
            yield f"asks {reader().requirement(int(kind), given)}"
        except (ValueError, IndexError):
            yield f"asks {enum('EExtraEffectRequire').get(int(kind), kind)} {given}"
    for action in row["BuffAction"]:
        try:
            yield reader().buff_action(action)
        except (ValueError, IndexError):
            yield f"BuffAction {action}"


def buff(row, shown):
    from buffs import tidy
    if row["GameAttributeID"]:
        yield modifier(row, shown)
    if row["ExtraEffectID"]:
        yield effect(row, shown)
    yield time(row)
    kept = tidy(row)
    yield from (f"{said} {row[field]}" for field, said in FIELDS.items() if row.get(field))
    yield from asks(row)
    if len(row["ExtraEffectRequirements"]) > 1:
        yield f"ExtraEffectReqSetting={row['ExtraEffectReqSetting']}"
    yield from (f"{field}={enum(NAMED[field]).get(value, value) if field in NAMED else value}" for field, value in kept.items()
                if field not in SAID and field not in FIELDS)
