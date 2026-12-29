"""Writes the calculator's generated gear from the export: extract/data/gear/{echoes,sonatas,weapons}.json, by the
game's ids (docs/extract/gear.md).

usage: python -I gear.py [--build live|beta|<build>] [--calc <a copy of this repo>] [--to <folder>] [--show <name or id>]   (from extract/engine/)
  --show: everything read of one, its buffs included, in place of writing
  first: kitbuild <build> gear, kitbuild <build> weapons, and frames.exe <build> echoes"""
import argparse
import collections
import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from wuwa_extract import ROOT, provider  # noqa: E402
from engine.buffs import Kit  # noqa: E402
from look import game  # noqa: E402
from engine.rows import ELEMENTS, STATS, IDS, RATIOS, TYPES, Piece, number, passive_cooldown  # noqa: E402

KINDS = {1: "Broadblade", 2: "Sword", 3: "Pistols", 4: "Gauntlets", 5: "Rectifier"}
SCALINGS = {2: "Hp", 7: "Atk", 10: "Def"}
# PhantomSkill.SkillGroupId: the role's own echo skill (wuwa_extract docs/game/echoes.md "The role's echo skills")
CASTS = {200001: "transform", 200002: "summon", 230001: "pseudo", 230003: "pseudo", 230006: "pseudo", 230009: "pseudo",
         230004: "insta", 230008: "insta", 230012: "insta"}
# the owner's own events an echo's passives answer with a skill (frames.exe)
ANSWERED = {"功能.功能制作.QTE.触发技能": "Intro", "功能.功能制作.QTE.触发退出技能": "Outro"}
SUMMON = 200002
VANISH = 19
STAND_UP = 10
# a rank's always-on stat is in no client row, only in the rank's own text (wuwa_extract docs/game/kits.md)
SPOKEN = {"ATK": ("BonusAtk", None), "HP": ("BonusHp", None), "Max HP": ("BonusHp", None), "DEF": ("BonusDef", None), "Crit. Rate": ("CritRate", None),
          "Crit. DMG": ("CritDmg", None), "Energy Regen": ("ER", None), "Attribute DMG Bonus": ("DmgBonus", None), "All-Attribute DMG Bonus": ("DmgBonus", None),
          "Resonance Liberation DMG Bonus": ("DmgBonus", "Liberation"), "Resonance Skill DMG Bonus": ("DmgBonus", "Skill"),
          "Basic Attack DMG Bonus": ("DmgBonus", "Basic"), "Heavy Attack DMG Bonus": ("DmgBonus", "Heavy"), "Healing Bonus": ("HealingBonus", None)}
WHAT = "|".join(re.escape(w) for w in sorted(SPOKEN, key=len, reverse=True))
ALWAYS = [re.compile(p) for p in (rf"^(?:Increases?|Raises) (?:the wielder's )?(?P<what>{WHAT}) by (?P<n>[\d.]+)%\.", rf"^(?:Grants?|Gain) (?P<n>[\d.]+)% (?P<what>{WHAT})\.",
                                  rf"^(?P<what>{WHAT}) (?:is )?increased by (?P<n>[\d.]+)%\.")]

# what is flagged of these changes nothing the calculator plays
HARMLESS = {"Hecate": "a passive that clears its own bullets", "Nightmare: Inferno Rider": "the text's other MV is the held press's",
            "Inferno Rider": "a camera row", "Sentry Construct": "its Liberation passives are the summon's own state",
            "Twin Nova: Nebulous Cannon": "its pairing with Collapsar Blade (docs/kits.md)"}

TIMES = "unread", "seconds", "stacks", "expiresBy", "lostOnSwap", "period", "ticksAtOnce", "cooldown", "cooldownPerTarget", "works", "waking"

TRIGGERED = re.compile(r"\b(?:when|whenever|casting|cast|using|upon|after|within|dealing|providing|obtaining|inflicting|every)\b", re.I)


GIVES = "RelatedExtraEffectBuffId", "RelatedAttributeBuffId", "OverflowEffects", "RoutineExpirationEffects", "PrematureExpirationEffects"
ADD_PASSIVE = "35"
EXTEND = "26"


def extension(row):
    """How much longer it makes what is left of the buffs it names, and the most it leaves (ExtendBuffDurationExecution)."""
    if str(row.get("ExtraEffectID")).split(":")[0] != EXTEND:
        return {}
    least, most = [*map(int, "".join(row["ExtraEffectParameters"][2:]).split("#")), 0][:2] if len(row["ExtraEffectParameters"]) > 2 else (0, 0)
    if row.get("ExtraEffectParametersGrow1") or least:
        return {"unread": "extends by more than a time"}
    return {"extends": number(row["ExtraEffectParametersGrow2"][0] / 1000)} | ({"upTo": number(most / 1000)} if most else {})


def reached(tables, effects):
    """The times of every row a piece's effects lead to, read or not, in the order they are met: [(buffs or passives, id, times)]."""
    buffs, passives = tables
    reader, left, seen = Kit(buffs), [("buffs", str(row)) for row in effects], set()
    while left:
        of = kind, id_ = left.pop(0)
        if of in seen or id_ not in (buffs if kind == "buffs" else passives):
            continue
        seen.add(of)
        if kind == "passives":
            row = passives[id_]
            does = row.get("SkillAction")
            yield *of, ({} if does == "AddBuff" else {"unread": f"does {does}"}) | passive_cooldown(row)
            given = row.get("SkillActionParams") or []
        else:
            row = buffs[id_]
            pays, _ = reader.entry(row)
            yield *of, {key: value for key, value in pays.items() if key in TIMES} | extension(row)
            given = row.get("ExtraEffectParameters") or []
            also = [str(i) for field in GIVES for i in row.get(field) or []]
            for i in also:
                if i not in buffs and ("buffs", i) not in seen:
                    seen.add(("buffs", i))
                    yield "buffs", i, {"unread": "not in the export"}
            left += [("buffs", i) for i in also]
            kind = "passives" if str(row.get("ExtraEffectID")).split(":")[0] == ADD_PASSIVE else "buffs"
        left += [(kind if of[0] == "buffs" else "buffs", i) for i in re.findall(r"\d{8,}", "#".join(map(str, given)))]


def timed(rows):
    out = {"rows": {}, "passives": {}}
    for kind, id_, of in rows:
        if of:
            out["rows" if kind == "buffs" else kind][id_] = of
    return {kind: dict(sorted(of.items(), key=lambda row: int(row[0]))) for kind, of in out.items() if of}


def timed_by_rank(ranks):
    """The five ranks' rows as one, by the first's id, where they are the same rows but for their numbers."""
    ranks = [list(reached(*of)) for of in ranks]
    if len({tuple((kind, *of) for kind, _, of in rank) for rank in ranks}) != 1:
        raise ValueError("ranks of different rows")
    rows = []
    for row in zip(*ranks):
        (kind, id_, of), ids = row[0], [int(i) for _, i, _ in row]
        # by the first's own marks and buffs, as its id is
        works = {"works": of["works"]} if "works" in of else {}
        rows.append((kind, id_, of and ({"ids": ids} if len(set(ids)) > 1 else {}) | ranked([rank | works for *_, rank in row])))
    return timed(rows)


def line(stat, tag, value):
    return [stat, number(round(value, 3))] + ([tag] if tag else [])


def sonatas(gear, tables, echoes):
    out = {}
    for id_, sonata in gear["sonatas"].items():
        entry = {"name": sonata["name"], "echoes": [int(echo) for echo, row in echoes.items() if int(id_) in row["sets"]]}
        buffs, unread = {}, []
        for count, piece in sonata["pieces"].items():
            read = Piece(tables, piece["effects"] or [])
            label, plain = sonata["name"] + ("" if int(count) != 2 else " 2pc"), f"{sonata['name']} {count}pc"
            worn, _, given = read.finish(label, plain)
            stats = [line(RATIOS[p["Id"]], None, round(p["Value"] * 100, 3)) if p.get("IsRatio") else line(*STATS[IDS[p["Id"]]], p["Value"] / 100) for p in piece["stats"] or []]
            entry[count] = worn | ({"stats": stats + worn.get("stats", [])} if stats else {})
            buffs |= given
            unread += read.unread
        entry["timed"] = timed(reached(tables, [row for piece in sonata["pieces"].values() for row in piece["effects"] or []]))
        out[id_] = entry | ({"buffs": buffs} if buffs else {}) | ({"unread": unread} if unread else {})
    return out


def ranked(ranks):
    first = ranks[0]
    if all(r == first for r in ranks):
        return first
    if all(isinstance(r, (int, float)) and not isinstance(r, bool) for r in ranks):
        return {"ranks": ranks}
    if isinstance(first, dict) and all(isinstance(r, dict) and list(r) == list(first) for r in ranks):
        return {k: ranked([r[k] for r in ranks]) for k in first}
    if isinstance(first, list) and all(isinstance(r, list) and len(r) == len(first) for r in ranks):
        return [ranked(list(of)) for of in zip(*ranks)]
    raise ValueError("ranks of different shapes")


def weapons(rows):
    out, seen = {}, set()
    for weapon in rows:
        name = weapon["name"]["en"]
        if not weapon["isShow"] or not name or weapon["quality"] < 4 or name in seen:
            continue
        seen.add(name)
        passives = {str(p["Id"]): p for p in weapon["passives"]}
        base = []
        for stat, value in zip(weapon["stats"], weapon["levels"][-1]["values"]):
            if stat["prop"] in RATIOS:
                base.append(line(RATIOS[stat["prop"]], None, value * 100))
            elif stat["key"] == "Atk":
                base.append(line("BaseAtk", None, value))
            else:
                base.append(line(STATS[stat["key"]][0], None, value / 100))
        ranks, unread = [], []
        for i, rank in enumerate(weapon["ranks"]):
            read = Piece((weapon["buffs"], passives), [e for e in rank["effects"] if str(e) not in weapon["serverStat"]])
            worn, _, buffs = read.finish(name, f"{name}: {rank['name']['en']}" if rank["name"] and rank["name"]["en"] else name)
            text = re.sub(r"<[^>]+>", "", weapon["desc"][min(i, len(weapon["desc"]) - 1)]["en"])
            always = next((m for p in ALWAYS if (m := p.match(text))), None)
            spoken = [line(*SPOKEN[always["what"]], float(always["n"]))] if always else []
            if not always and not TRIGGERED.search(text.split(". ")[0]):
                read.unread.append(f"text: {text.split('. ')[0]}")
            ranks.append({"worn": worn | {"stats": base + spoken + worn.get("stats", [])}, "buffs": buffs})
            unread += [re.sub(r"(?<=[^\d])\d{9,}", "..", u.split(": ", 1)[-1]) for u in read.unread]
        try:
            piece = ranked(ranks)
        except ValueError as e:
            piece, unread = ranks[0], unread + [str(e)]
        by_rank = timed_by_rank([((weapon["buffs"], passives), rank["effects"]) for rank in weapon["ranks"]])
        out[str(weapon["id"])] = {"name": name, "kind": KINDS[weapon["type"]], "quality": weapon["quality"], "timed": by_rank} | piece["worn"] \
            | ({"buffs": piece["buffs"]} if piece["buffs"] else {}) | ({"unread": sorted(set(unread))} if unread else {})
    return out


def pressed(plays):
    return list({(p.get("actor"), p.get("montage")): p for p in reversed(plays) if "error" not in p and not p.get("otherwise")}.values())[::-1]


def bullet(hit, damage, transforms):
    out = {"at": hit["hitFrame"], "commit": hit.get("commitFrame", max(hit["hitFrame"] - VANISH, 0)) if transforms else 0, "mv": damage["mv"]}
    return out | {k: damage[k] for k in ("energy", "concerto") if damage[k]}


def stage(skill, i, count, echo, damage):
    parts = pressed(skill["plays"]) or [{"animFrames": 0}]
    hits = sorted((h for p in parts for h in p.get("hits", [])), key=lambda h: h["hitFrame"])
    rows = [damage[str(h["damage"])] for h in hits]
    kind = CASTS[echo["cast"]]
    out = {"kind": kind, "air": echo["air"]}
    if kind == "transform":
        # the part the morph ends in, not the ones before it
        last = next((p for p in parts if any(tag == "幻象.变身.正常结束" for tag, _ in p.get("events", []))), parts[-1])
        blocks = last.get("blocks", {})
        out |= {"end": last["animFrames"], "morph": blocks.get("morph", last["animFrames"]), "arrival": blocks.get("arrival", last["animFrames"])}
        window = parts[0].get("next")
        if i + 1 < count and window:
            out["window"] = window
    if rows:
        out |= {"element": ELEMENTS[rows[0]["element"]], "scaling": SCALINGS[rows[0]["property"]]}
        if rows[0]["type"] != 5:
            out["type"] = TYPES.get(rows[0]["type"], "Utility")
    out["bullets"] = [bullet(h, r, kind == "transform") for h, r in zip(hits, rows)]
    up, worn = collections.OrderedDict(), set()
    for p in parts:
        for buff, frame, *to in p.get("buffs", []):
            up.setdefault(buff, set()).add(frame)
            worn |= {buff} if to else set()
    mixed = len({(r["element"], r["property"], r["type"]) for r in rows}) > 1
    return out, [h["hitFrame"] for h in hits], up, worn, mixed


def untold(text, bullets, gears, answers):
    """What an echo's text states that nothing read gives: the game applies some of it where no client row shows."""
    text = re.sub(r"<[^>]+>|\{Cus[^}]*\}", "", text or "")
    pressed = " ".join(s for s in re.split(r"(?<=[^\d.])\.\s|\n", text) if not re.search(r"\bhold\b|\blong press", s, re.I))
    known = {abs(n) for gear in gears for lines in [gear.get("stats", []), *(p["stats"] for p in gear.get("pays", []))] for _, n, *_ in lines}
    known |= {round(b["mv"] / 100, 2) for b in bullets}
    asked = json.dumps([gear.get("changes") for gear in gears] + answers).replace('"next"', '"Intro"')
    if shielded := any(gear.get("shield") for gear in gears) or '"hit taken"' in asked:
        pressed = re.sub(r"\bshield\b[^.]*?(?:[\d.]+% of [^.]*?Max HP)?", "", pressed, flags=re.I)
    gained = {(kind, amount / 100) for gear in gears for change in gear.get("changes", []) for kind, amount in change.get("gains", {}).items()}
    out = [f"text: {n}%" for n in dict.fromkeys(re.findall(r"([\d.]+)%", pressed)) if not any(abs(float(n) - k) < 0.011 for k in known)]
    out += [f"text: {cast} Skill" for cast in ("Intro", "Outro") if f"{cast} Skill" in pressed and f'"{cast}"' not in asked]
    out += [f"text: {n} {kind} Energy" for n, kind in re.findall(r"([\d.]+) (Resonance|Concerto) Energy", pressed) if ({"Resonance": "Energy"}.get(kind, kind), float(n)) not in gained]
    return out + ["text: Shield"] * (not shielded and bool(re.search(r"Shield\b(?! equal)", pressed)))


def echoes(gear, frames, tables):
    out = {}
    for id_, row in gear["echoes"].items():
        echo = frames["echoes"].get(id_)
        if row["cost"] < 3 or not echo or echo["cast"] not in CASTS or not row["name"]:
            continue
        skills = [frames["skills"][str(s)] for s in echo["chain"]]
        fired = {h["bullet"] for s in skills for p in s["plays"] for h in p.get("hits", [])}
        read = Piece(tables, row["effects"], echo["cast"], fired, len(skills))
        actions, given = [], list(row["effects"])
        for i, skill in enumerate(skills):
            action, hits, up, worn, mixed = stage(skill, i, len(skills), echo, gear["damage"])
            given += up
            for buff, at in up.items():
                game = tables[0].get(str(buff), {})
                if (game.get("FormationPolicy") or 0) in (1, 4, 5) or buff in worn:
                    read.played(i, buff, [n for n, h in enumerate(hits) if h in at and min(at) > 0], len(hits))
                elif game.get("GameAttributeID") in STATS or str(game.get("ExtraEffectID")).startswith("11:"):
                    read.unread.append(f"{buff}: a stat or a shield for whoever it reaches")
            if mixed:
                read.unread.append(f"stage {i + 1}: hits of several kinds")
            # one that only casts another of the stages has no hits of its own
            if not hits and not {to for p in skill["plays"] for to, _ in p.get("casts", [])} & set(echo["chain"]):
                read.unread.append(f"stage {i + 1}: no hit")
            actions.append(action)
        actions[0]["cooldown"] = row["cooldown"]
        if read.charges:
            actions[0]["charges"] = read.charges
        answers = [{"on": ANSWERED[event]} | stage(frames["skills"][str(answer)], 0, 1, echo | {"cast": SUMMON}, gear["damage"])[0] for event, answer in echo.get("answers", [])]
        worn, casts, buffs = read.finish(row["name"], row["name"])
        actions = [action | cast for action, cast in zip(actions, casts)]
        read.unread += untold(row["text"], [b for a in actions + answers for b in a["bullets"]], [worn, *casts, *buffs.values()], answers)
        out[id_] = {"name": row["name"], "cost": row["cost"], "sets": row["sets"], "timed": timed(reached(tables, given))} | worn | {"actions": actions} \
            | ({"answers": answers} if answers else {}) | ({"buffs": buffs} if buffs else {}) | ({"unread": read.unread} if read.unread else {})
    return out


def ranks_only(v):
    if isinstance(v, dict) and set(v) == {"ranks"}:
        return v["ranks"]
    if isinstance(v, dict):
        return {k: ranks_only(x) for k, x in v.items()}
    return [ranks_only(x) for x in v] if isinstance(v, list) else v


def constant_only(part):
    return {k: ranks_only(v) for k, v in part.items() if k not in ("changes", "pays", "answers", "buffs", "unread", "timed")}


def triggered(entry, parts):
    return "unread" in entry and entry["name"] not in HARMLESS or "answers" in entry or any("changes" in part or "pays" in part for part in parts)


def cast(action):
    out = {k: v for k, v in action.items() if k not in ("bullets", "morph", "arrival", "air")}
    if action["air"]:
        out["air"] = True
    if action.get("morph", action.get("end")) != action.get("end"):
        out["morph"] = action["morph"]
    if action.get("arrival") != action.get("morph"):
        out["arrival"] = action["arrival"]
    return out | {"bullets": [[b["at"], b["commit"], b["mv"], b.get("energy", 0)] for b in action["bullets"]]}


def written(kind, entry):
    return constants(kind, entry) | entry["timed"]


def constants(kind, entry):
    if kind == "echoes":
        parts = [entry, *map(cast, entry["actions"])]
        worn, *casts = map(constant_only, parts)
        return {k: worn[k] for k in ("name", "cost", "stats") if k in worn} | {"casts": casts} | ({"buffs": True} if triggered(entry, parts) else {})
    if kind == "sonatas":
        return {k: constant_only(entry[k]) if k.isdigit() else entry[k] for k in ("name", "echoes", *"1235") if k in entry}
    return {k: v for k, v in constant_only(entry).items() if k in ("name", "kind", "stats")}


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--build", default="live")
    parser.add_argument("--calc", default=str(ROOT))
    parser.add_argument("--to")
    parser.add_argument("--show")
    args = parser.parse_args()
    sys.stdout.reconfigure(encoding="utf-8")
    build = provider.build(args.build)
    game.use(args.build)
    combat, to = os.path.join(provider.EXPORTS, build, "combat"), args.to or os.path.join(args.calc, "extract", "data", "gear")

    def load(*path):
        with open(os.path.join(combat, *path), encoding="utf-8") as f:
            return json.load(f)

    gear = load("gear.json")
    tables = gear["buffs"], {str(p["Id"]): p for p in gear["passives"]}
    made = {"echoes": echoes(gear, load("frames", "echoes.json"), tables)}
    made["sonatas"] = sonatas(gear, tables, made["echoes"])
    made["weapons"] = weapons(load("viewer", "weapons.json")["weapons"])
    if args.show:
        for kind, entries in made.items():
            for id_, entry in entries.items():
                if args.show in (id_, entry["name"]):
                    print(json.dumps({id_: entry}, ensure_ascii=False, indent=1))
        return
    os.makedirs(to, exist_ok=True)
    for kind, entries in made.items():
        out = {id_: written(kind, entry) for id_, entry in entries.items()}
        rows = ",\n".join(f'  "{id_}": {json.dumps(entry, ensure_ascii=False)}' for id_, entry in out.items())
        with open(os.path.join(to, f"{kind}.json"), "w", encoding="utf-8", newline="\n") as f:
            f.write(f"{{\n{rows}\n}}\n")
        print(f"{kind}: {len(out)} from {build}")


if __name__ == "__main__":
    main()
