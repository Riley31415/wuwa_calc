"""Looks things up about a resonator, in the game's data, in extract/data/ and in the kit: short lines that name the row, table,
asset, bytecode offset or line of code they are from.

usage: python -I extract/look.py <slug or id> <what> [...] [options] [, [<slug or id>] <what> [...] [options]]...

  buff <id, prefix* or regex>...    anna buff 1213602017        what a buff does, its time, stacks, tags and conditions
  passive [id, prefix* or regex]... sigrika passive 1412607002  what sets a passive off, and what it does
  skill <id, prefix* or regex>...   roccia skill 1606021        genre, montages, tags, cooldown, buffs at start, while it runs, at end
  bullet <id, prefix* or regex>...  roccia bullet 1606012003    timing, damage row, the buffs it gives, what it fires
  damage <id or prefix*>...         roccia damage 1606002005    type, element, rate, Energy, Concerto, off-tune
  text <regex>                      lucy text old net           the kit's English text that matches, with its text ids
  who <id or tag>...                roccia who 1606009910       everything of the kit that gives, takes or asks for it
  inputs [event or skill id]...     jianxin inputs "Skill"      extract/data/inputs/: each button's branches, first to last
                                    jianxin inputs 1405007 --ways    every way the game's export has to start a skill, not made short
  play <skill id, prefix or name>...  anna play 1213004         extract/data/actions/: its plays; of two, only the fields that differ
  kit                               anna kit --grep "^Skill|efflo"   the kit's presses by input, highest priority first, and what each asks
  kit <name or label>...            anna kit BA1 "Prelude 2"    those statics, consts or functions of the kit's file, whole
  frames [skill id]...              anna frames 1213004         its plays: hits, windows, ends, effects
  tag <name or id>...               buling tag -763924872       decoded and shipped name, run-time id, parent
  assets [regex]                    roccia assets GA_           the role's abilities, blueprints, montages and tables; a regex: any asset
  code <asset> [function]           jianxin code BP_Input_Jianxin 攻击抬起     its bytecode as pseudo-code; --grep <regex>: lines near a match
  notifies <montage>...             roccia notifies AM_AirAttack01Pro_End_02_LV3   at their frames, 60 a second
  cs <Class> [member]               anna cs AttributeEventEffects IsActivated      a decompiled class, or one member and what uses it
  gear <name or id>...              - gear "Lux & Umbra" 8      an echo, sonata or weapon: every buff and passive it leads to, in full
  export                            all export                  exports now what the other commands read; `all`: every resonator's

"-" in the place of the resonator does for cs, tag and gear. A quoted regex is not case sensitive.
Several look-ups go in one call, a "," between them, each with its own options; without a resonator, one is of the last named:
  anna kit BA1 , inputs "Basic press" --max 20 , play 1213001 , lupa skill 1207001
A line of code starts at the offset of the first step folded into it (--plain: every step). ____ is the game's own name for the result of a
function named in Chinese. A tag prints under its decoded name (--shipped: as the game ships it). A montage's own notifies are listed, not those of the sequences it plays.

options: --grep <regex>: the lines that match, under those they stand under; of a heading alone, all of it (code: with the lines around them)   --drop <regex>: without those
         --max <lines> (150)   --width <characters> (600)   --all: no limit on lines   --wide: long lines whole
         --short: tags without 角色. and the resonator's own name
         --build <live|beta|build> (live), for the whole call   --modes: other game modes' rows and assets too   --plain (code)   --shipped
         --calc <a copy of this repo>, --kits <what its `kits` command wrote> (kit)

`kit` builds the calculator where a source is newer than its engine/target/kits.json, and says so; with a name it only reads the file.
extract/data/ is of the build it was last written from, whatever --build is.
reads, of wuwa_extract's export/out/<build>/: combat/ (kits, frames, inputs.json, sk/), decompile/cs/, lists/all.tsv, and tags/<build>/
writes engine/target/kits.json, and export/out/<build>/look/ there: the tables it reads, once, and each role's assets the first time it needs them (about 20 seconds)"""
import argparse
import itertools
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from look import assets, calculator, cs, data, game, gear, page, plays, rows, who  # noqa: E402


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
    elif what == "inputs":
        (plays.ways if options.ways else data.inputs)(out, kit, given)
    elif what == "frames":
        plays.frames(out, kit, given)
    elif what == "play":
        data.play(out, kit, given)
    elif what == "kit":
        calculator.show(out, kit, [str(k["role"]) for k in game.kits()], given, options.calc, options.kits)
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
    elif what == "gear":
        gear.show(out, given)
    elif what == "export":
        export(kit)
        out.add(f"exported to {game.OUT}")


NEEDS = ("who", "text", "tag", "play", "code", "notifies", "cs", "gear")
WHATS = ("buff", "passive", "skill", "bullet", "damage", "inputs", "frames", "kit", "assets", "export", *NEEDS)


def asked(words):
    ap = argparse.ArgumentParser(usage=argparse.SUPPRESS, add_help=False)
    for flag in ("--all", "--wide", "--modes", "--plain", "--shipped", "--short", "--ways", "--help", "-h"):
        ap.add_argument(flag, action="store_true")
    for name in ("--build", "--calc", "--kits"):
        ap.add_argument(name)
    for name in ("--grep", "--drop"):
        ap.add_argument(name, default="")
    ap.add_argument("--max", type=int, default=page.LINES)
    ap.add_argument("--width", type=int, default=page.WIDTH)
    ap.add_argument("rest", nargs="*")
    # a tag's id can be negative: argparse would take it for an option
    options = ap.parse_intermixed_args([" " + a if a[1:].isdigit() and a[0] == "-" else a for a in words])
    return options, [a.strip() for a in options.rest]


def look(name, what, given, options):
    if what not in WHATS:
        raise SystemExit(f"no {what}; there are: {', '.join(WHATS)} (--help)")
    if what in NEEDS and not given:
        raise SystemExit(f"{what} what? (--help)")
    kit = None if name in ("-", "all") and what in ("tag", "cs", "gear", "export") else game.Kit(name)
    try:
        out = page.Page(options.all, options.wide, options.shipped, options.short, options.width, options.max, "" if what == "code" else options.grep, options.drop)
        run(out, kit, what, given, options)
    except re.error as wrong:
        raise SystemExit(f"not a regex: {wrong}") from None
    out.show()


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stderr.reconfigure(encoding="utf-8")
    words = [part for a in sys.argv[1:] for part in ((a[:-1], ",") if len(a) > 1 and a.endswith(",") else (a,))]
    parts = [asked(list(of)) for comma, of in itertools.groupby(words, lambda a: a == ",") if not comma]
    if not parts or len(parts[0][1]) < 2 or any(options.help or options.h for options, _ in parts):
        print(__doc__)
        return
    builds = {options.build for options, _ in parts if options.build}
    if len(builds) > 1:
        raise SystemExit("one build a call")
    game.use(*builds or ["live"])
    name, failed = "", False
    for options, words in parts:
        if words and words[0] not in WHATS:
            name, *words = words
        if len(parts) > 1:
            print(f"== {name} {' '.join(words)}", flush=True)
        try:
            look(name, *words[:1] or [""], words[1:], options)
        except SystemExit as wrong:
            if len(parts) == 1:
                raise
            print(wrong)
            failed = True
    sys.exit(failed)


if __name__ == "__main__":
    main()
