# Gear and buffs for the calculator

How the mainslot echoes, sonata sets and weapons get from the client into `extract/data/gear/`, and the numbers of the
resonators' own buffs into `extract/data/buffs/`. The calculator writes every buff's behaviour in Rust: the files have
what always holds, and each buff's numbers without its conditions. How the engine reads them: `docs/engine/data.md`. The
scripts are in `extract/engine/`.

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
English name. An entry has its constant stats, an echo also its cost and casts, and the times of its buffs (# times).
Every trigger and condition is read and none is written. An echo that does more than deal damage has `"buffs": true`, so
the calculator refuses it until its Rust is written; every sonata and weapon does more, so they have no mark.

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
- The calculator counts one shield per `SHIELD_COOLDOWN` (`rows.py`) for whatever listens, in place of a shield trigger's
  own cooldown

## Times

The calculator reads each time from here by its row (`docs/engine/data.md` # gear).

`rows` has the times of every buff row an entry's effects lead to, by its id, and `passives` the cooldowns of the passives
among them: the keys of a resonator's row (# resonators) less what it pays. A row with none is not there.

- A weapon has a row for each rank. It is there once, by the first rank's id, with all five in `ids`. A time that differs
  by rank would be `{"ranks": [..]}`: none does
- `extends` is how much longer a row makes what is left of the buffs it names, `upTo` the most it leaves
- `unread` says why a row or a passive was not read: a passive that does something other than give a buff, or a row that
  is named and is not in the export. The calculator has such a time by hand (`docs/kits.md` # weapons). The export does not follow a weapon's `OverflowEffects`, nor what a passive's
  `Customize` script gives, so those rows' times are missing
- What a row pays is not there, only in `--show`: an entry's `buffs`

## Resonators

`extract/data/buffs/<resonator id>.json` has one entry for each buff row that stays on somebody or gives a stat: `stats` (`[stat,
value]`, with the one type of hit it is for), `seconds`, `stacks`, `expiresBy` and `lostOnSwap`, each only where it says
something. With `stacks`, the stat is paid for each. A row that pays none but stays on somebody (a state, a mark, a
trigger) is there with `"stats": []`.

**`stats` is there only where it is all that the row itself pays the calculator.** Where it is not, the row has its times
and one or more of these in its place:

| key | what it pays |
| --- | --- |
| `converts` | by another stat: `to` and `from` (`[stat, tag]`), `per` for each `step` of `from` past `over`, up to `most`, and `plus` beside. `value` is `base` or `bonus` where it is only that part of `from`, `of` whose it is where not its holder's (`giver`, `attacker`, `target`), `fixed` where it is read once, as the row is given. A `from` of `Forte1` to `Forte4` is in the game's units of the gauge |
| `sets` | the stat becomes this |
| `raises` | the stat by this share of all of it, whatever its source (policy 10) |
| `amps` | `[bucket, value, tag]`: an amplify that multiplies apart from the others (wuwa_extract's `docs/game/skills.md` # Amplify) |
| `once` | paid once, whatever its stacks |
| `stacksOf` | paid for each stack of another `buff`, its holder's or `of` the target |
| `levels` | a list, one for each level the row can be given at |
| `with` | ids of its related rows: what they pay is its own too. It can stand beside `stats` |
| `besides` | plain stats beside those |
| `unread` | nothing: why the row was not read. What it does is not known, so it is never `[]` |

Four more say what a row changes that is none of the calculator's stats, in the game's units: `attributes` (`add`, `rate`,
`times`, `set`, or `from` another), `squad` (a property of the team) and `binds` (a property of the team that is the stacks of
some buffs) and `recharges`. They stand beside `stats`.

- `recharges` is what it does to its holder's skills for as long as it is held, by `skills` (ids) or `genres`: seconds
  `add`ed to the cooldown, or the cooldown `times` this, (its own + every `add`) x every `times`, read as the cooldown
  starts (**C#** `CharacterSkillCdComponent.CalcExtraEffectCd`), and `charges` more of them (**C#**
  `ExtraEffectAddSkillLimitCount`). A row given for an instant that takes time off a cooldown that is running
  (`CdReduceExecution`) is not in the file, as no instant row that pays no stat is

- How the game works out a value from another is **C#** `BaseAttributeComponent.EvaluateModifiers` for a row's own policy
  and `ModifierCalculator.CalculateValue` for a snapshot. `most` is the row's own number: the client holds all of a row's
  stacks to it together and leaves it out for the rate policy (9), where the texts have it for each stack and for that
  policy too
- An effect the client has no class for (`server-only`) is `unread`, as is a chance

- No `seconds` is for good, no `stacks` is one, no `expiresBy` beside `seconds` and `stacks` is all of them at once
- `period` is the time between its ticks, with `ticksAtOnce` where the first comes as it is applied instead of a period
  later (0.02 s in, **C#** `BaseBuffComponent.OnBuffAdded`). The game raises one under 0.034 s to 0.034, and one under 0.2 s to 0.2
  where its effect is one of `ExtraEffectIdSets.periodExecutionIds` (**C#** `ActiveBuffInternal.RefreshPeriodInternal`), so the
  file has what runs: no resonator's row is raised today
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
- **`works`: what has to be so for it to work.** Without, the game keeps it held and asleep (`docs/engine/fight.md` #
  asleep): **C#** `BaseBuffComponent.CheckActivate`, from the row's ongoing tags and the kinds 5 to 8 and 13 to 16 of its
  `BuffAction` (`CheckInactivateAction`). A list whose every entry has to hold, each with one of `all`, `any`, `none` or
  `notAll` and what it asks after, of its holder, or `"of": "giver"`:

  | what | |
  | --- | --- |
  | `onField`, `offField`, `leaving` | where its holder stands (`RoleTeamComponent.RefreshTeamTag`). Leaving is an Outro that plays on |
  | a number | a buff, by its row |
  | `{"tag": ..}` | any other tag by its name, with whatever gives it or a tag under it: `buffs`, the `skills` that have it as their own, `plays` that hold it a while, `abilities`, and `node` where it is what a sequence is known by. With none of these, nothing the export of this resonator or piece reaches gives it. `elsewhere` are the other rows of the game that give one any resonator's can |

  `"1308102001": {.., "period": 0.2, "works": [{"none": [{"tag": "..强化切枪开启中", "buffs": [1308102002]}]}]}` is asleep while
  1308102002 is held. A gear row's are the first rank's. It is there on every row that asks for something, and a gear
  row that has only that is there for it
- `waking`: what its ticks do as it wakes (`PeriodicInhibitionPolicy`): one 0.02 s later (`atOnce`) or a period later
  (`restarts`). Without it a tick comes when it would have all the same: the rhythm runs on asleep
- **The file has no other condition**: the calculator's kit writes what gives the buff and when it works.
  `--show` prints what each row asks for, and a run ends with how many were not read, by why
- Left out: the rows of other game modes, told by their tags, and an instant row, which is on nobody, but where it pays
  a stat
- An unkeyed amplify on its target (`DamageAmplifyOnBeHit`) is an `Amp`, as one on the attacker is (wuwa_extract's
  `docs/game/skills.md`)
- **A sequence that has its moves deal by other damage rows** is `"S5": MulMv`: the one percentage that gives every such
  row's rate at every level, to the last digit. It is `"S3 <skill>"` where each skill has its own, and none where the
  hits of one skill have several or it adds instead. A row that has the sequence's rate only in one of the kit's modes
  is read in each. A sequence that adds a hit of its own is a bullet, not here
- **Every row in a kit's own ids counts**, named by something or not, since nothing in the client says that a row is in
  use (wuwa_extract's `docs/game/buffs.md` # which rows are in use). A mode's row without a tag of the mode slips in the
  same way: ids of the form xx999xxx, xx095xxx, xx912xxx and xx666xxx are mostly roguelike ones
