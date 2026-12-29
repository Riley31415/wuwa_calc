import json

from engine.gear import reached
from look import game, rows, words


def read(*path):
    with open(game.combat(*path), encoding="utf-8") as f:
        return json.load(f)


def pieces():
    """Every echo, sonata and weapon: its id and name, the tables its rows are in, and the rows it starts from by what has them."""
    gear, echoes = read("gear.json"), read("frames", "echoes.json")
    tables = gear["buffs"], {str(p["Id"]): p for p in gear["passives"]}
    for i, echo in gear["echoes"].items():
        chain = echoes["echoes"].get(i, {}).get("chain", [])
        casts = {f"cast {n}": [b[0] for p in echoes["skills"][str(s)]["plays"] for b in p.get("buffs", [])] for n, s in enumerate(chain, 1)}
        yield i, echo["name"], tables, {"worn": echo["effects"]} | casts
    for i, sonata in gear["sonatas"].items():
        yield i, sonata["name"], tables, {f"{n}pc": piece["effects"] or [] for n, piece in sonata["pieces"].items()}
    for weapon in read("viewer", "weapons.json")["weapons"]:
        tables = weapon["buffs"], {str(p["Id"]): p for p in weapon["passives"]}
        yield str(weapon["id"]), weapon["name"]["en"], tables, {"at rank 1": weapon["ranks"][0]["effects"]}


def show(page, asked):
    page.narrow = "name one piece"
    shown = rows.shown_attributes(game.Kit(game.kits()[0]["slug"]))
    for i, name, (buffs, passives), starts in (p for p in pieces() if any(a in (p[0], p[1]) for a in asked)):
        page.add(f"== {i} {name}")
        said = set()
        for start, effects in starts.items():
            for kind, row, _ in reached((buffs, passives), effects):
                if (kind, row) in said:
                    continue
                said.add((kind, row))
                kind = kind.removesuffix("s")
                of = game.ask(kind, "id = ?", [row]).get(row)
                parts = ["in no table"] if not of else words.buff(of, shown) if kind == "buff" else rows.passive(of)
                page.row(f"{start}: {kind} {row}:", parts)
