import functools
import json
import re

from look import game, words

SKILLS, BULLETS = r"/DT_SkillInfo[^/]*$", r"/DT_ReBullet[^/]*$"
QUIET = ("SkillIcon", "SkillTarget", "ExportSpecialAnim", "IsLockOn", "WalkOffLedge", "SkillDirection", "MoveControllerTime",
         "ImmuneFallDamageTime", "IsFullBodySkill", "SkillStepUp", "MaxCounterCount", "MontageDelayOneFrame", "AutonomouslyBySimulate", "SkillMode", "GroupId", "OverrideType")
SKILL = {"SkillStartBuff": "as it starts gives", "SkillBuff": "while it runs gives", "SkillEndBuff": "as it ends gives",
         "StartRemoveBuffIds": "as it starts takes", "EndRemoveBuffIds": "as it ends takes", "SpecialBuffInCode": "buffs given in code",
         "SkillTag": "tags", "SkillGA": "ability", "Animations": "montages", "MontagePaths": "montages by name"}
HITS = {"命中后对攻击者应用GE的Id": "each hit gives its attacker", "命中后对受击者应用GE的Id": "each hit gives its target",
        "能量恢复类GE数组的Id": "energy buffs of a hit", "命中后对在场上角色应用的GE的Id": "each hit gives whoever is on the field",
        "受击对象进入应用的GE的Id": "gives who comes in it", "受击对象进入添加Tag": "tags who comes in it", "GB组": "its GB",
        "生成时对攻击者发射GameplayEvent标签": "as it appears sends its attacker", "命中后对攻击者发射GameplayEvent标签": "each hit sends its attacker",
        "命中后对受击者发射GameplayEvent标签": "each hit sends its target", "结束时对攻击者发射GameplayEvent标签": "as it ends sends its attacker"}


def wanted(asked):
    exact = {a for a in asked if a.isdigit()}
    starts = tuple(a[:-1] for a in asked if re.fullmatch(r"\d+\*", a))
    rest = [re.compile(a, re.I) for a in asked if a not in exact and not re.fullmatch(r"\d+\*", a)]

    def test(i, row):
        if i in exact or starts and i.startswith(starts):
            return True
        return any(r.search(game.names().text(json.dumps(row, ensure_ascii=False))) for r in rest)
    return exact, starts, test


def pick(kit, kind, asked, modes):
    exact, starts, test = wanted(asked)
    rows = {i: r for i, r in kit.rows(kind).items() if not asked or test(i, r)}
    rows.update(game.ask(kind, f"id in ({','.join('?' * len(exact))})", sorted(exact)))
    for start in starts:
        rows.update(game.ask(kind, "id glob ?", [start + "*"]))
    other = {i for i, r in rows.items() if kit.mode(kind, r)} if kind in ("buff", "passive") else set()
    out = {i: (r, i in other) for i, r in sorted(rows.items(), key=lambda r: (len(r[0]), r[0])) if modes or i in exact or i not in other}
    return out, len(rows) - len(out), exact - set(rows)


def tail(page, kind, found, left, missing):
    if not found and not missing:
        page.add(f"no {kind} row of the kit matches")
    if missing:
        page.add(f"no {kind} row in the whole table: {' '.join(sorted(missing))}")
    if left:
        page.add(f"({left} {kind} rows of other game modes left out: --modes)")


def shown_attributes(kit):
    return {a["id"]: (a["name"]["en"], a["percent"]) for a in kit.data["attrNames"].values()}


def buffs(page, kit, asked, modes):
    found, left, missing = pick(kit, "buff", asked, modes)
    page.narrow = "name fewer ids, or a narrower prefix* or regex"
    shown = shown_attributes(kit)
    for i, (row, other) in found.items():
        page.row(f"buff {i}" + (" [other mode]" if other else "") + ":", words.buff(row, shown))
    tail(page, "buff", found, left, missing)


def passive(row):
    yield row.get("SkillDesc") or ""
    yield f"on {row['TriggerType']} {row['TriggerPreset']}" + (f" {flat(row['TriggerParams'])}" if row.get("TriggerParams") not in (None, "", "{}") else "")
    yield f"if {flat(row['TriggerFormula'])}" if row.get("TriggerFormula") not in (None, "", "TRUE") else ""
    yield f"does {row['SkillAction']} {' '.join(map(str, row.get('SkillActionParams') or []))}".rstrip()
    yield f"by {flat(row['SkillActionScript'])}" if row.get("SkillActionScript") not in (None, "", "FALSE") else ""
    usual = {"CDType": "Owner", "CdThreshold": -1, "MaxCount": 1, "InstigatorType": "Owner", "ActionBaseProbability": -1, "IsDefaultActivated": True}
    said = ("Id", "SkillDesc", "TriggerType", "TriggerPreset", "TriggerParams", "TriggerFormula", "SkillAction", "SkillActionParams", "SkillActionScript")
    yield " ".join(f"{k}={v}" for k, v in row.items() if k not in said and v not in (None, 0, False, "", [], "{}") and usual.get(k) != v)


def flat(text):
    return " ".join(str(text).split())


def passives(page, kit, asked, modes):
    found, left, missing = pick(kit, "passive", asked, modes)
    for i, (row, other) in found.items():
        page.row(f"passive {i}" + (" [other mode]" if other else "") + ":", passive(row))
    tail(page, "passive", found, left, missing)


@functools.cache
def displays():
    """The blueprint enums' own names for their NewEnumerator values, by wuwa_extract's bullets.py."""
    import bullets
    game.shared()
    bullets.OUT = game.OUT
    bullets.ENUMS.update(game.kept("enums", [game.file(p) for p in game.shared() if re.search(r"/E\w+$", p)], bullets.enums))
    return bullets


def slim(value):
    if isinstance(value, dict):
        if "TagName" in value or "AssetPathName" in value:
            path = value.get("TagName") or value.get("AssetPathName")
            return None if path in (None, "None", "") else path.split("/")[-1].split(".")[0] if "AssetPathName" in value else path
        if "ObjectName" in value and "ObjectPath" in value:
            return value["ObjectName"]
        out = {k: slim(v) for k, v in value.items()}
        return {k: v for k, v in out.items() if v not in (None, "", "None", [], {}, 0, False)}
    if isinstance(value, list):
        return [v for v in map(slim, value) if v not in (None, {}, "")]
    return displays().ENUMS.get(value, value) if isinstance(value, str) and "::NewEnumerator" in value else value


def tables(kit, pattern, modes=False):
    shared = "/DT_Common_Role_SkillInfo$" if pattern == SKILLS else "/CDT_CommonBulletData$"
    for package in [*kit.assets(pattern, modes), *(p for p in game.shared() if re.search(shared, p))]:
        for i, row in game.table(package).items():
            yield package, i, row


def pretty(value):
    return json.dumps(value, ensure_ascii=False).replace('"', "") if isinstance(value, (dict, list)) else str(value)


def skill(row):
    row = {k: slim(v) for k, v in row.items() if k not in QUIET}
    cooldown = row.pop("CooldownConfig", {})
    yield f"{row.pop('SkillName', '')} [{row.pop('SkillGenre', '')}] priority {row.pop('InterruptLevel', 0)}"
    for field, said in SKILL.items():
        if value := row.pop(field, None):
            yield f"{said} {pretty(value)}"
    yield f"cooldown {pretty({k: v for k, v in cooldown.items() if (k, v) not in (('MaxCount', 1), ('IsResetOnChangeRole', True))})}" if cooldown.get("CdTime") or cooldown.get("NextSkillId") else ""
    group = row.pop("SkillBehaviorGroup", None)
    yield from (f"{k}={pretty(v)}" for k, v in row.items() if v not in (None, "", "None", [], {}, 0, False))
    yield from (f"behavior {pretty(g)}" for g in group or [])


def bullet(row):
    reader = displays()
    known = reader.summary(row)
    logic = {k: slim(v) for k, v in row["执行逻辑"].items()}
    for short in ("gainGE", "hitGE", "enterGE", "onSpawnEvt", "onHitEvt", "onHitTargetEvt", "onEndEvt"):
        known.pop(short, None)
    yield f"{known.pop('name', '')} damage {known.pop('dmg', 'none')}" + (f" and {row['基础设置']['多伤害ID']}" if row["基础设置"].get("多伤害ID") else "")
    yield " ".join(f"{k}={pretty(v)}" for k, v in known.items())
    yield from (f"{said} {pretty(logic[k])}" for k, said in HITS.items() if logic.get(k))
    for child, count, how, delay in reader.children(row):
        yield f"fires {child} x{count} [{how}]" + (f" after {delay}s" if delay else "")
    if made := slim(row.get("召唤实体")):
        yield f"summons {pretty(made)}"


def blueprint_rows(page, kit, asked, modes, pattern, parts, kind):
    exact, _, test = wanted(asked)
    seen, shown = set(), set()
    for package, i, row in tables(kit, pattern, modes or bool(exact)):
        owner = package.split("/Data/")[0]
        if (i, owner) in shown or not (test(i, row) if asked else i.startswith(kit.id)):
            continue
        if package.endswith("CDT_CommonBulletData") and i not in exact:
            continue
        seen.add(i)
        shown.add((i, owner))
        page.row(f"{kind} {i} ({'/'.join(package.split('/')[-3:]).replace('/Data', '')}):", parts(row))
    if exact - seen:
        page.add(f"no {kind} row of {kit.slug} or the shared table: {' '.join(sorted(exact - seen))}")
    elif not seen:
        page.add(f"no {kind} row of {kit.slug} matches")


def skills(page, kit, asked, modes):
    blueprint_rows(page, kit, asked, modes, SKILLS, skill, "skill")


def bullets(page, kit, asked, modes):
    blueprint_rows(page, kit, asked, modes, BULLETS, bullet, "bullet")


def damage(row, kit):
    enums = kit.data["enums"]
    at = lambda k: (row.get(k) or [0])[min(9, len(row.get(k) or [0]) - 1)]  # noqa: E731
    yield (f"{enums['attackType'].get(str(row['Type']), row['Type'])} {enums['element'].get(str(row['Element']), row['Element'])} "
           f"{words.enum('ECalculationType').get(row['CalculateType'], row['CalculateType'])} of {words.attribute(row['RelatedProperty'])}")
    yield f"rate {at('RateLv') / 100:g}% at level 10, {row['RateLv'][0] / 100:g}% at 1" if any(row["RateLv"]) else ""
    yield f"CureBaseValue {at('CureBaseValue'):g}" if at("CureBaseValue") else ""
    yield f"Energy {at('Energy') / 100:g} Concerto {at('ElementPower') / 100:g} off-tune {at('WeaknessLvl'):g}"
    yield " ".join(f"SpecialEnergy{n} {at(f'SpecialEnergy{n}'):g}" for n in range(1, 6) if at(f"SpecialEnergy{n}"))
    yield f"tough {at('ToughLv'):g} hardness {at('HardnessLv'):g} smash {row['SmashType']}"
    said = {"Id", "Type", "Element", "CalculateType", "RelatedProperty", "RateLv", "CureBaseValue", "Energy", "ElementPower", "WeaknessLvl", "ToughLv",
            "HardnessLv", "SmashType", "FluctuationLower", "FluctuationUpper", "DamageTextType", "DamageTextAreaId", *(f"SpecialEnergy{n}" for n in range(1, 6))}
    yield from (f"{k}={flat(at(k) if isinstance(v, list) else v)}" for k, v in row.items() if k not in said and v and v not in ([0], "TRUE") and (not isinstance(v, list) or any(v)))


def damages(page, kit, asked, modes):
    found, left, missing = pick(kit, "damage", asked, modes)
    for i, (row, _) in found.items():
        page.row(f"damage {i}:", damage(row, kit))
    tail(page, "damage", found, left, missing)
