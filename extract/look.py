"""Looks one thing up in the game's data of a resonator: one call a question, short lines that name the row, table, asset
or bytecode offset they are from.

usage: python -I extract/look.py <slug or id> <what> [...] [options]

  buff <id, prefix* or regex>...    anna buff 1213602017        what a buff does, its time, stacks, tags and conditions
  passive [id, prefix* or regex]... sigrika passive 1412607002  what sets a passive off, and what it does
  skill <id, prefix* or regex>...   roccia skill 1606021        genre, montages, tags, cooldown, buffs at start, while it runs, at end
  bullet <id, prefix* or regex>...  roccia bullet 1606012003    timing, damage row, the buffs it gives, what it fires
  damage <id or prefix*>...         roccia damage 1606002005    type, element, rate, Energy, Concerto, off-tune
  text <regex>                      lucy text old net           the kit's English text that matches, with its text ids
  who <id or tag>...                roccia who 1606009910       everything of the kit that gives, takes or asks for it
  inputs [skill id]...              jianxin inputs 1405007      what the player does to start a skill
  frames [skill id]...              anna frames 1213004         its plays: hits, windows, ends, effects
  tag <name or id>...               buling tag -763924872       decoded and shipped name, run-time id, parent
  assets [regex]                    roccia assets GA_           the role's abilities, blueprints, montages and tables; a regex: any asset
  code <asset> [function]           jianxin code BP_Input_Jianxin 攻击抬起     its bytecode as pseudo-code; --grep <regex>: lines near a match
  notifies <montage>...             roccia notifies AM_AirAttack01Pro_End_02_LV3   at their frames, 60 a second
  cs <Class> [member]               anna cs AttributeEventEffects IsActivated      a decompiled class, or one member and what uses it
  export                            all export                  exports now what the other commands read; `all`: every resonator's

"-" in the place of the resonator does for cs and tag. A quoted regex is not case sensitive.
A line of code starts at the offset of the first step folded into it (--plain: every step). ____ is the game's own name for the result of a
function named in Chinese. A tag prints under its decoded name (--shipped: as the game ships it). A montage's own notifies are listed, not those of the sequences it plays.

options: --build <live|beta|build> (live)   --all: no limit on lines   --wide: long lines whole   --modes: other game modes' rows and assets too
         --grep <regex>, --plain (code)     --shipped

reads, of wuwa_extract's export/out/<build>/: combat/ (kits, frames, inputs.json, sk/), decompile/cs/, lists/all.tsv, and results/<build>/tags/
writes only export/out/<build>/look/ there: the tables it reads, once, and each role's assets the first time it needs them (about 20 seconds)"""
import argparse
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from look import assets, cs, game, page, plays, rows, who  # noqa: E402


def export(kit):
    game.shared()
    chosen = [kit] if kit else [game.Kit(k["slug"]) for k in game.kits()]
    game.ready([p for k in chosen for p in k.packages() if game.READ.search(p)], f"{len(chosen)} resonators")


def run(out, kit, what, given, options):
    lists = {"buff": rows.buffs, "passive": rows.passives, "skill": rows.skills, "bullet": rows.bullets, "damage": rows.damages, "who": who.who}
    if what in lists:
        lists[what](out, kit, given, options.modes)
    elif what == "text":
        plays.text(out, kit, " ".join(given))
    elif what in ("inputs", "frames"):
        getattr(plays, what)(out, kit, given)
    elif what == "tag":
        plays.tag(out, given)
    elif what == "assets":
        assets.assets(out, kit, "|".join(given))
    elif what == "code":
        assets.code(out, kit, given[0], given[1] if len(given) > 1 else "", options.grep, options.plain)
    elif what == "notifies":
        assets.notifies(out, kit, given)
    elif what == "cs":
        cs.show(out, *given[:2])
    elif what == "export":
        export(kit)
        out.add(f"exported to {game.OUT}")


NEEDS = ("who", "text", "tag", "code", "notifies", "cs")
WHATS = ("buff", "passive", "skill", "bullet", "damage", "inputs", "frames", "assets", "export", *NEEDS)


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stderr.reconfigure(encoding="utf-8")
    ap = argparse.ArgumentParser(usage=argparse.SUPPRESS, add_help=False)
    for flag in ("--all", "--wide", "--modes", "--plain", "--shipped", "--help", "-h"):
        ap.add_argument(flag, action="store_true")
    ap.add_argument("--build", default="live")
    ap.add_argument("--grep", default="")
    ap.add_argument("rest", nargs="*")
    # a tag's id can be negative: argparse would take it for an option
    options = ap.parse_intermixed_args([" " + a if a[1:].isdigit() and a[0] == "-" else a for a in sys.argv[1:]])
    given = [a.strip() for a in options.rest]
    if options.help or options.h or len(given) < 2:
        print(__doc__)
        return
    name, what, *rest = given
    if what not in WHATS:
        raise SystemExit(f"no {what}; there are: {', '.join(WHATS)} (--help)")
    if what in NEEDS and not rest:
        raise SystemExit(f"{what} what? (--help)")
    game.use(options.build)
    kit = None if name in ("-", "all") and what in ("tag", "cs", "export") else game.Kit(name)
    out = page.Page(options.all, options.wide, options.shipped)
    try:
        run(out, kit, what, rest, options)
    except re.error as wrong:
        raise SystemExit(f"not a regex: {wrong}") from None
    out.show()


if __name__ == "__main__":
    main()
