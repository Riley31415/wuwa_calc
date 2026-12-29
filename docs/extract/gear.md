# Gear and buffs for the calculator

How the mainslot echoes, sonata sets and weapons get from the client into `extract/data/gear/`, and the numbers of the
resonators' own buffs into `extract/data/buffs/`. The calculator writes every buff's behaviour in Rust: the files only have what
always holds. How the engine reads them: `docs/engine/data.md`. The scripts are in `extract/engine/`.

What a row means is a rule of the game: wuwa_extract's `docs/game/buffs.md`. This doc is about writing the files.

## Making it

Each script says at its top what has to run first.

| what | made by |
| --- | --- |
| `extract/data/gear/{echoes,sonatas,weapons}.json` | `python -I extract/engine/gear.py` |
| `extract/data/buffs/<resonator id>.json`, `extract/data/passives/<resonator id>.json` | `python -I extract/engine/buffs.py` |
| the rows behind both, wuwa_extract's `export/out/<build>/combat/gear.json` | its `kitbuild.exe <build> gear` (`export/combat/kitbuild/Gear.cs`) |

- `Gear.cs` gathers rows and judges nothing: each echo's `PhantomItem` and `PhantomSkill`, each set's pieces
  (`PhantomFetterGroup`, `PhantomFetter`), and every buff, passive and damage row they reach. Its `outros` are the rows
  each Outro reaches, its bullets' too, most of them outside its kit's own ids
- `rows.py` says what a row does; `gear.py` puts frames, rows and names together. Attributes are named as the export
  names them, which can be an old name (wuwa_extract's `docs/game/kits.md` # Attribute names)
- An echo's hits, frames and buffs come from the frame export (wuwa_extract's `docs/game/framecount.md` # the file). Its
  `answers`, what it casts by itself on its wearer's Intro or Outro, are shown and never written
- `--to` writes elsewhere, to compare with what is published before replacing it. `--show` prints everything read of one
  entry, its buffs included, and writes nothing

## Buffs and unread

Entries are written by id (an echo's `MonsterId`, a sonata's `PhantomFetterGroup`, a weapon's `WeaponConf`) with their
English name. An entry has its constant stats, an echo also its cost and casts. Every buff, trigger and condition is
read and none is written. An echo that does more than deal damage has `"buffs": true`, so the calculator refuses it
until its Rust is written; every sonata and weapon does more, so they have no mark.

- **Nothing is dropped silently.** A row field, trigger, requirement or effect that `rows.py` has no rule for is noted
  as unread, naming the row and the field, and gives an echo its `"buffs": true`. `READ` and `PLAIN` in `rows.py` list
  the fields with a rule and those that change nothing. `HARMLESS` in `gear.py` lists the entries whose unread parts
  change nothing the calculator plays, and why
- To read a new one, find its class in the C#, add the rule there, and publish again
- **Some effects are in no row the reader reaches**: a summon's, a passive script's, or in none at all (Dreamless on
  Havoc Rover). So `untold()` also checks each echo's English text: a percentage, an energy amount, a shield or an Intro
  or Outro it names that nothing read gives is listed as `text: ...`. The text is only ever a flag, never a number's
  source. What only holding the echo key does is left out of the check
- **The one number that does come from text** is a weapon's always-on stat: it is in no client row, so `ALWAYS` in
  `gear.py` reads it from the first sentence of each rank
- A shield trigger's own cooldown is not published: the calculator counts one shield per that time for whatever listens
  (`SHIELD_COOLDOWN` in `rows.py`)

## Resonators

`extract/data/buffs/<resonator id>.json` has one entry for each buff row that gives a stat the calculator has: `stats` (`[stat,
value]`, with the one type of hit it is for), `seconds`, `stacks`, `expiresBy` and `lostOnSwap`, each only where it says
something. With `stacks`, the stat is paid for each. A row that pays none but stays on somebody (a state, a mark, a
trigger) is there with `"stats": []`.

- No `seconds` is for good, no `stacks` is one, no `expiresBy` beside `seconds` and `stacks` is all of them at once
- `period` is the time between its ticks, with `ticksAtOnce` where the first comes as it is applied instead of a period
  later (0.02 s in, **C#** `BaseBuffComponent.OnBuffAdded`)
- `cooldown` is a trigger's own, between two answers of it, and `cooldownPerTarget` the same for each target
  (`ExtraEffectCD`, `ExtraEffectCdForTarget`). A trigger that launches a bullet has at least 0.5 s, whatever its row says
  (**C#** `ExtraEffectLibrary`)
- Every time is in the game's seconds, as its row has it
- **A passive's cooldown is in `extract/data/passives/`**, by the passive's id: `cooldown`, `cooldownPerTarget` or
  `cooldownPerAttacker`, by whose it is (`CDType`). Only passives that have one are there. They have a file of their own
  because a passive and a buff can have the same id, and some passives are given by no buff
- A cooldown the game keeps as a buff that lasts (a tag no press is allowed with) is that buff's `seconds`
- `lostOnSwap`: its giver or its holder leaving the field is enough to end it, whatever else they hold (`rows.py`
  `lost_on_swap`). A row that is only put to sleep does not count. Some go later than the swap itself (wuwa_extract's
  `docs/game/buffs.md` # when it ends): `--show` has the tags
- **The file has numbers and no conditions**: the calculator's kit writes what gives the buff and when it works.
  `--show` prints what each row asks for, and every row left out, with why
- Left out:
  - a row whose value depends on a level, on another stat or on another buff's stacks, or whose stacks do not add to its
    value
  - a chance, an amplify with a bucket of its own, and the rows of other game modes, told by their tags
  - one that pays none of the calculator's stats but does change one, a hit or a skill's level (`CHANGES` in `buffs.py`,
    a server-only effect, a gauge's cap, stats by its related rows): `[]` would say that it changes nothing
  - an instant row, which is on nobody, but where it pays a stat
- An unkeyed amplify on its target (`DamageAmplifyOnBeHit`) is an `Amp`, as one on the attacker is (wuwa_extract's
  `docs/game/skills.md`)
- **A sequence that has its moves deal by other damage rows** is `"S5": MulMv`: the one percentage that gives every such
  row's rate at every level, to the last digit. It is `"S3 <skill>"` where each skill has its own, and none where the
  hits of one skill have several or it adds instead. A row that has the sequence's rate only in one of the kit's modes
  is read in each. A sequence that adds a hit of its own is a bullet, not here
- **Every row in a kit's own ids counts**, named by something or not, since nothing in the client says that a row is in
  use (wuwa_extract's `docs/game/buffs.md` # which rows are in use). A mode's row without a tag of the mode slips in the
  same way: ids of the form xx999xxx, xx095xxx, xx912xxx and xx666xxx are mostly roguelike ones
