import itertools
import json
from pathlib import Path

from look import plays, rows
from wuwa_extract import ROOT


def read(folder, name):
    path = Path(ROOT, "extract", "data", folder, f"{name}.json")
    if not path.is_file():
        raise SystemExit(f"no {path}")
    return json.loads(path.read_text(encoding="utf-8"))


def named(every, asked):
    """The plays of a skill, else those a prefix or a part of the name fits."""
    return ({k: v for k, v in every.items() if asked in (k, k.split()[0])} or {k: v for k, v in every.items() if k.startswith(asked)}
            or {k: v for k, v in every.items() if asked.lower() in k.lower()})


def apart(a, b):
    """The fields of two plays that differ, hit by hit."""
    for field in dict.fromkeys((*a, *b)):
        one, other = a.get(field), b.get(field)
        if field != "hits" and one != other:
            yield f"    {field}: {rows.pretty(one)} | {rows.pretty(other)}"
    for n, (one, other) in enumerate(itertools.zip_longest(a.get("hits", []), b.get("hits", []), fillvalue={}), 1):
        if differs := [f"{k} {one.get(k)} | {other.get(k)}" for k in dict.fromkeys((*one, *other)) if one.get(k) != other.get(k)]:
            yield f"    hit {n}: {', '.join(differs)}"


def play(page, kit, asked):
    page.narrow = "name fewer skills"
    every = read("actions", kit.id)
    found = [(one, named(every, one)) for one in asked]
    for one in (one for one, of in found if not of):
        page.add(f"no play {one} in extract/data/actions/{kit.id}.json")
    if len(found) != 2 or not all(of for _, of in found):
        for name, of in {k: v for _, chosen in found for k, v in chosen.items()}.items():
            page.row(f"{name}:", [f"{k} {rows.pretty(v)}" for k, v in of.items() if k != "hits"])
            page.add(*plays.hits(of))
        return
    for a, b in itertools.zip_longest(*(of for _, of in found)):
        if a is None or b is None:
            page.add(f"{a or b}: only in {asked[a is None]}")
            continue
        page.add(f"{a} | {b}", *(list(apart(every[a], every[b])) or ["    the same"]))


def condition(asks, tags):
    kind, *of = asks
    if kind == "any":
        return "(" + " or ".join(condition(c, tags) for c in of) + ")"
    if kind == "not":
        return "no " + condition(of, tags)
    if kind in ("tag", "count"):
        return " ".join([f"{tags.get(str(of[0]), kind)}({of[0]})", *map(str, of[1:])])
    return " ".join(map(str, asks))


def given(branch, tags):
    what = {k: v for k, v in branch.items() if k != "when"}
    if "plusCount" in what:
        tag = what.pop("plusCount")
        return f"skill {what.pop('skill')} + the count of {condition(['tag', tag], tags)} {rows.pretty(what) if what else ''}".rstrip()
    return " ".join(f"{ {'nextStageOf': 'next stage of'}.get(k, k)} {rows.pretty(v)}" for k, v in what.items())


def inputs(page, kit, asked):
    page.narrow = "name an event (\"Skill hold\") or a skill id"
    own, shared = read("inputs", kit.id), read("inputs", "shared")
    tags, usual, test = {**shared.pop("tags"), **own.pop("tags")}, shared["BP_InputComponent"], rows.wanted(asked)[2]
    found = False
    for blueprint, of in own.items():
        page.add(" | ".join([blueprint, *(f"{k} {rows.pretty(v)}" for k, v in of.items() if " " not in k)]))
        for event, branches in (usual | of).items():
            if " " not in event or not asked and event not in of:
                continue
            chosen = [(n, b) for n, b in enumerate(branches, 1) if not asked or test("", event) or any(test(str(b.get(k)), "") for k in ("skill", "nextStageOf"))]
            found |= bool(chosen)
            if chosen or not asked:
                page.add(f"  {event}, {len(branches)} branches{'' if event in of else ' (shared.json)'}")
            for n, branch in chosen:
                page.add(f"    {n}. {given(branch, tags)}: {' & '.join(condition(c, tags) for c in branch.get('when', [])) or 'always'}")
        if not asked:
            page.add(f"  as in shared.json: {', '.join(event for event in usual if ' ' in event and event not in of) or 'none'}")
    if asked and not found:
        page.add(f"no event or branch is {' or '.join(asked)}; `inputs <skill id> --ways` has every way of the export, `who <skill id>` what else starts it")
