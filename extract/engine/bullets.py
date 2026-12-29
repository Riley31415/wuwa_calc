"""Writes how long each resonator's bullets live, and when they fire others, in the game's seconds and by its row:
extract/data/bullets/<resonator id>.json (docs/extract/actions.md "Bullets"). A bullet that deals no damage is there (a field, a
summon, a sword left on the ground), and what it fires by the clock. The rest's hits are in extract/data/actions/.

usage: python -I bullets.py [<slug or id> ...] [--build live|beta|<build>] [--calc <a copy of this repo>] [--to <folder>] [--show]   (from extract/engine/)
  no name: every resonator; --to: in place of extract/data/bullets; --show: each row beside the game's name for it, in place of writing
  first: frames.exe <build> all, kitbuild <build> all"""
import argparse
import json
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from look import game, rows as tables  # noqa: E402
from wuwa_extract import ROOT  # noqa: E402
from engine.buffs import MODES  # noqa: E402
from engine.rows import number  # noqa: E402

BY_CLOCK, AS_IT_ENDS = "无特殊触发", "时间销毁时触发"


def fired(row, life):
    """What it fires by itself (BulletActionChild.UpdateSummonChildBullet, BulletActionDestroyBullet.SummonChildBulletOnDestroy).
    One due at the end of its life or later never comes by the clock: it waits for a skill that destroys the bullet."""
    for (child, most, when, after), given in zip(tables.displays().children(row), row["子子弹设置"]):
        if not child:
            continue
        if when == AS_IT_ENDS and most >= 1:
            yield {"bullet": child, "atEnd": True}
        elif when == BY_CLOCK and after < life:
            every = given["召唤子弹间隔"]
            if most <= 0 or most > 1 and every <= 0:
                raise SystemExit(f"{row['子弹名称']} fires {child} {most} times, {every}s apart: not read")
            times = min(most, math.ceil(round((life - after) / every, 6))) if most > 1 else 1
            yield ({"bullet": child} | ({"after": number(after)} if after > 0 else {})
                   | ({"times": times, "every": number(every)} if times > 1 else {}))


def entry(row):
    base = tables.displays().summary(row)
    life = base.get("life", -1)
    out = {"seconds": number(life)} if life >= 0 else {}
    if base.get("delay", 0) > 0:
        out["delay"] = number(base["delay"])
    if base.get("interval", 0) > 0 and base.get("perUnit") != 1:
        out["interval"] = number(base["interval"])
        if base.get("perUnit", 0) > 0:
            out["hits"] = base["perUnit"]
    if fires := list(fired(row, life if life >= 0 else math.inf)):
        out["fires"] = fires
    return out


def deals(row):
    return bool(row["基础设置"].get("伤害ID") or row["基础设置"].get("多伤害ID"))


def for_modes(row):
    return bool(MODES.search(game.names().text(f"{row['子弹名称']} {json.dumps(row['基础设置'].get('子弹允许生成Tag'), ensure_ascii=False)}")))


def own_rows(kit):
    """Each one launches from its own table (BaseSkillComponent.FindBulletDataMain): where a summon has another bullet by the same
    number, the resonator's is the one written."""
    found = {"/Character/Role/": {}, "/Character/Monster/Summon/": {}}
    for package, id_, row in tables.tables(kit, tables.BULLETS):
        whose = next((rows for place, rows in found.items() if place in package), None)
        if whose is None or for_modes(row):
            continue
        if entry(whose.setdefault(id_, row)) != entry(row):
            raise SystemExit(f"{kit.slug} {id_}: two tables time it differently")
    own, summons = found.values()
    return summons | own


def bullets(kit):
    rows, out = own_rows(kit), {}
    todo = [id_ for id_, row in rows.items() if not deals(row)]
    while todo:
        id_ = todo.pop()
        if id_ not in out and id_ in rows:
            out[id_] = entry(rows[id_])
            todo += [str(child["bullet"]) for child in out[id_].get("fires", [])]
    return {id_: (out[id_], rows[id_]["子弹名称"]) for id_ in sorted(out, key=int) if out[id_]}


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("slugs", nargs="*")
    parser.add_argument("--build", default="live")
    parser.add_argument("--calc", default=str(ROOT))
    parser.add_argument("--to")
    parser.add_argument("--show", action="store_true")
    args = parser.parse_args()
    sys.stdout.reconfigure(encoding="utf-8")
    game.use(args.build)
    to, written = args.to or os.path.join(args.calc, "extract", "data", "bullets"), 0
    if not args.show:
        os.makedirs(to, exist_ok=True)
    for kit in [game.Kit(name) for name in args.slugs or sorted(k["slug"] for k in game.kits())]:
        out = bullets(kit)
        written += len(out)
        if args.show:
            print(*(f"{kit.slug} {id_} {json.dumps(row)} {name}" for id_, (row, name) in out.items()), sep="\n")
            continue
        with open(os.path.join(to, f"{kit.id}.json"), "w", encoding="utf-8", newline="\n") as f:
            f.write("{\n" + ",\n".join(f'  "{id_}": {json.dumps(row)}' for id_, (row, _) in out.items()) + "\n}\n")
    print(f"{written} bullets from {game.BUILD}")


if __name__ == "__main__":
    main()
