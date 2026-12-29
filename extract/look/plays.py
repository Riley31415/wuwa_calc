import json
import re

from look import game, rows

TEXTS = {"skills": ("skilltext", ("SkillName", "MultiSkillDescribe", "SkillResume")), "chain": ("chaintext", ("NodeName", "AttributesDescription")),
         "nodes": ("nodetext", ("PropertyNodeTitle", "PropertyNodeDescribe"))}
WHOLE = 600


def bare(text):
    return re.sub(r"<[^>]*>", "", text or "")


def blocks(kit):
    for part, (table, fields) in TEXTS.items():
        given = game.ask(table, f"Id in ({','.join('?' * len(kit.data['kitText'][part]))})", [str(b["id"]) for b in kit.data["kitText"][part]])
        for block in kit.data["kitText"][part]:
            row = given.get(str(block["id"]), {})
            keys = " ".join(dict.fromkeys(str(row[f]) for f in fields if row.get(f)))
            what = {"skills": (block.get("typeName") or {}).get("en"), "chain": f"Sequence {block.get('index')}"}.get(part, "Node")
            yield what, keys, (block.get("name") or block.get("title") or {}).get("en"), (block.get("describe") or {}).get("en") or ""
            for level in block.get("levels") or []:
                yield f"{what} value", str(level["id"]), level["name"]["en"], ""
    for i, term in kit.data["kitText"]["terms"].items():
        yield "Term", f"term {i}", term["title"]["en"], term["describe"]["en"]


def matching(text, asked):
    out, heading = [], None
    for line in text.split("\n"):
        if "<size=" in line:
            heading = bare(line)
            if asked.search(heading):
                out.append(f"  # {heading}")
                heading = None
        elif bare(line).strip() and asked.search(bare(line)):
            out += [f"  # {heading}"] if heading else []
            out.append(f"  {bare(line)}")
            heading = None
    return out


def text(page, kit, phrase):
    page.narrow = "a longer phrase"
    regex, found = re.compile(phrase, re.I), 0
    for what, keys, title, says in blocks(kit):
        in_title = regex.search(title or "")
        if not in_title and not regex.search(bare(says)):
            continue
        found += 1
        page.add(f"{what} - {title} [{keys}]")
        short = page.everything or len(bare(says)) < WHOLE
        page.add(*([f"  {bare(line)}" for line in says.split("\n") if line.strip()] if short else matching(says, regex) or ["  (its title; --all for its text)"]))
    if not found:
        page.add(f"no text of {kit.slug} matches {phrase}")


def said(condition, shipped):
    return (condition if shipped else game.names().text(condition)).replace("not tag ", "no ").replace("tag ", "").replace("GetAttributeCurrentValue", "attribute").replace("角色.", "")


def ways(page, kit, asked):
    page.narrow = "name a skill id"
    with open(game.combat("inputs.json"), encoding="utf-8") as f:
        every = json.load(f)
    own = {i for i in kit.frames["skills"] if not kit.frames["skills"][i]["table"].startswith("common")}
    test = rows.wanted(asked)[2]
    chosen = {i: found for i, found in every.items() if (test(i, i) if asked else i in own or i.startswith(kit.id))}
    for i, buttons in chosen.items():
        name = kit.frames["skills"].get(i, {}).get("name", "")
        for button, found in buttons.items():
            page.add(f"{i} {name} <- {button}, {len(found)} ways" if len(found) > 1 else f"{i} {name} <- {button}")
            for way in found if asked else found[:3]:
                page.add(f"  {way['on']}: {' & '.join(said(c, page.shipped) for c in way['when']) or 'always'}")
            if not asked and len(found) > 3:
                page.add(f"  ... {len(found) - 3} more: inputs {i} --ways")
    for i in (a for a in asked if a.isdigit() and a not in every):
        page.add(f"no button starts {i} (combat/inputs.json); `who {i}` finds the ability, passive or timed check that does")


def hits(play):
    groups = {}
    for hit in play.get("hits") or []:
        rest = {k: v for k, v in hit.items() if k not in ("hitFrame", "bullet", "damage", "commitFrame")}
        at = str(hit["hitFrame"]) + (f"({hit['commitFrame']})" if hit.get("commitFrame", hit["hitFrame"]) != hit["hitFrame"] else "")
        groups.setdefault((hit.get("bullet"), hit.get("damage"), rows.pretty(rest) if rest else ""), []).append(at)
    for (bullet, damage, rest), frames in groups.items():
        yield f"    hit {' '.join(frames)}: " + " ".join(of for of in (bullet and f"bullet {bullet}", damage and f"damage {damage}", rest) if of)


def frames(page, kit, asked):
    page.narrow = "name fewer skills"
    test = rows.wanted(asked)[2]
    found = {i: s for i, s in kit.frames["skills"].items() if test(i, "") or not asked and s["table"].split("/")[0] != "common"}
    for i, skill in found.items():
        page.add(f"skill {i} " + " ".join(f"{k}={rows.pretty(v)}" for k, v in skill.items() if k != "plays"))
        if not asked:
            continue
        for play in (p for n, p in enumerate(skill["plays"]) if p not in skill["plays"][:n]):
            page.row(f"  {play.get('montage')}:", [f"{k} {rows.pretty(v)}" for k, v in play.items() if k not in ("montage", "hits", "animPriority")])
            page.add(*hits(play))
    if missing := [a for a in asked if a.isdigit() and a not in found]:
        page.add(f"not in the frame export of {kit.slug}: {' '.join(missing)}")
    if asked:
        page.add("hit frame(commit frame); the fields: wuwa_extract docs/game/framecount.md \"The file\"")


def tag(page, asked):
    from look import who
    with open(game.provider.out(game.BUILD, "decompile") + "/cs/Aki.Generated/GameplayTagDefine.cs", encoding="utf-8") as f:
        remap, parents = re.split(r"ParentTagIdMapInternal = ", f.read(), maxsplit=1)
    value = lambda source, i: int(m[1]) if (m := re.search(rf"\[{i}\] = (-?\d+)", source)) else None  # noqa: E731
    names = game.names()
    for one in asked:
        own = value(remap, who.signed(one)) if not re.fullmatch(r"-?\d+", one) else None
        for shipped in who.tag_names(str(own) if own is not None else one):
            i, name = who.signed(shipped), names.name(shipped)
            page.add(name)
            page.lines.append(f"  shipped as {shipped}")
            page.add(f"  run-time id {i} ({i & 0xFFFFFFFF:08x})")
            if name != shipped:
                known = value(remap, who.signed(name)) == i
                page.add(f"  name hash {who.signed(name)}: " + ("RemapTagIdMapInternal gives the run-time id, so the decoded name is right" if known
                                                               else "not in RemapTagIdMapInternal, which does not confirm the decoded name"))
            parent = value(parents, i)
            page.add(f"  parent {names.by_id(parent)} ({parent})" if parent is not None else "  no parent in ParentTagIdMapInternal")
