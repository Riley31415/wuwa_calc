# Gear, buffs and nodes: gear/, buffs/, passives/ and nodes/

What `data/gear/` holds of the mainslot echoes, sonata sets and weapons, and `data/buffs/` and `passives/` of the
resonators' own buffs, and `data/nodes/` of what each of their sequences, inherents and talents gives, with the tokens of the Endstate Matrix. The calculator writes every buff's
behaviour in Rust so far: of gear the files have what always holds and each buff's numbers without its conditions, of the resonators
also what sets a row off, what it asks for and what it does (# what a row does). How the engine reads them: `docs/engine/data.md`. The data export writes them: how, and what it can't read, is its
`docs/calc/gear.md`; `Gear.cs`, `buffs/` and `shared/Rows.cs` below are in its `calc_export/calcdata/`.

What a row means is a rule of the game: the code reference's `docs/game/buffs.md`.

## An entry

Entries are written by id (an echo's `MonsterId`, a sonata's `PhantomFetterGroup`, a weapon's `WeaponConf`) with their
English name. An entry has its constant stats, an echo also its cost and casts, and the times of its buffs (# times).
A transform that may be cast in the air (`air`) takes its caster where its own body goes: `rise`, `fall`, `bound`, `lands` and `touches` are theirs as in `actions/`, up to the
frame it lets go of them (`morph`), from where they fall or stand. `inAir` is what the cast has otherwise there, where the echo plays another montage: its frames and hits are
those of a cast at the top of a jump. No kit reads any of these yet (`left` of `ECHO_CAST` in `engine/build/fields.rs`).
Every trigger and condition is read and none is written. An echo that does more than deal damage has `"buffs": true`, so
the calculator refuses it until its Rust is written; every sonata and weapon does more, so they have no mark.

`{"by": "text"}` at the end of a stat line, or `"by": "text"` in a row: no row of the client has it, only the English text says it. So are
a weapon's always-on stats, which the server adds, and a column that a row lacks: that Dreamless gives its wearer a row at all, and the tags that row asks for
(`works`: Rover, and Havoc). Such a column is written as the game writes it where it has one (Reminiscence: Fleurdelys' row for an Aero Rover), and read like any other.
The data export keeps each with the words it rests on, and its check fails when those change or the game comes to have it.

## Times

The calculator reads each time from here by its row (`docs/engine/data.md` # gear).

`rows` has the times of every buff row an entry's effects lead to, by its id, and `passives` the cooldowns of the passives
among them: the keys of a resonator's row (# resonators) less what it pays. A row with none is not there.

- A weapon has a row for each rank. It is there once, by the first rank's id, with all five in `ids`. A time that differs
  by rank would be `{"ranks": [..]}`: none does
- `extends` is how much longer a row makes what is left of the buffs it names, `upTo` the most it leaves
- `unread` says why a row or a passive was not read: a passive that does something other than give a buff, or a row that
  is named and is not in the export. The calculator has such a time by hand (`docs/kits.md` # weapons). The rows given past a buff's most stacks
  (`OverflowEffects`) and by a passive's script (`Customize`) are followed, the script itself still `unread`
- An echo's rows are also those that the skill calling it gives, where that skill calls this echo alone (Mech Abomination)
- What a row pays is not there but for a row `by` the text and those it gives, which are whole as a resonator's are; else it is only in `--show`: an entry's `buffs`

## The Matrix

`data/gear/matrix.json` has the cycles of the Endstate Matrix by their number, the newest last: the `tokens` a cycle offers, of which a run takes one,
the `support` given on top of it where there is one, the `roles` it favours, and its `season` with the versions that runs `from` and `until`.
`season` 0 is what ran before the first. A cycle is what the game changes the tokens with: each has new ones, and a season has several.

`data/gear/tokens.json` has each token by its number, those of every cycle and those no cycle has offered yet (no `cycles` and no `support`):

- `gives` are the rows a resonator has by it, `enemies` those the enemies have. What a row does is in its `rows` and `passives`, in the words of a resonator's (#
  resonators, # what a row does)
- `"by": "text"`: no table of the game names a token's rows, so the export knows them by the token's text, whose every amount is one of theirs. The
  numbers are the rows' own. `unread` in its place says why a token has none
- The calculator applies one row, the total DMG half of a later General Enhancement (`GENERAL` in `engine/src/buffs.rs`), and nothing else of any token. Written anew by
  `calcdata.exe matrix`, whose `--show` prints them all

What the mode gives a resonator of her own is not here: `matrix` of her `nodes/`, with its rows in her `buffs/`.

## Resonators

`data/buffs/<resonator id>.json` has one entry for each buff row that stays on somebody or gives a stat: `stats` (`[stat,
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
| `amps` | `[bucket, value, tag, roll]`: an amplify that multiplies apart from the others (the code reference's `docs/game/skills.md` # Amplify). `roll` is there where it is not on every hit or crits: `chance` of 100, and `crit`, which makes of it the hit's own Crit |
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
  (`CdReduceExecution`) says `cuts` (# what a row does)

- How the game works out a value from another is **C#** `BaseAttributeComponent.EvaluateModifiers` for a row's own policy
  and `ModifierCalculator.CalculateValue` for a snapshot. `most` is the row's own number: the client holds all of a row's
  stacks to it together and leaves it out for the rate policy (9), where the texts have it for each stack and for that
  policy too
- An effect the client has no class for (`server-only`) is `unread` unless what it does is known: then it is `strain`, `strainMore` or
  `statusNow` (# what a row does). A chance is `unread` too

- No `seconds` is for good, no `stacks` is one, no `expiresBy` beside `seconds` and `stacks` is all of them at once
- `period` is the time between its ticks, with `ticksAtOnce` where the first comes as it is applied instead of a period
  later (0.02 s in, **C#** `BaseBuffComponent.OnBuffAdded`). The game raises one under 0.034 s to 0.034, and one under 0.2 s to 0.2
  where its effect is one of `ExtraEffectIdSets.periodExecutionIds` (**C#** `ActiveBuffInternal.RefreshPeriodInternal`), so the
  file has what runs: no resonator's row is raised today
- `cooldown` is a trigger's own, between two answers of it, and `cooldownPerTarget` the same for each target
  (`ExtraEffectCD`, `ExtraEffectCdForTarget`). A trigger that launches a bullet has at least 0.5 s, whatever its row says
  (**C#** `ExtraEffectLibrary`)
- `keepsTime`: given again while held, it runs on with the time it had (`StackDurationRefreshPolicy`, **C#** `BaseBuffComponent.OnBuffStackIncreased`).
  Without it, its time starts anew. `keepsBeat` is the same of its `period` (`StackPeriodResetPolicy`)
- `pauses`: its time stands still while a motion stop holds its holder (`docs/engine/fight.md` # timers)
- Every time is in the game's seconds, as its row has it
- **A passive's cooldown is in `data/passives/`**, by the passive's id: `cooldown`, `cooldownPerTarget` or
  `cooldownPerAttacker`, by whose it is (`CDType`), with what sets it off and what it does. They have a file of their own
  because a passive and a buff can have the same id, and some passives are given by no buff
- A cooldown the game keeps as a buff that lasts (a tag no press is allowed with) is that buff's `seconds`
- `lostOnSwap`: its giver or its holder leaving the field is enough to end it, whatever else they hold (`LostOnSwap`
  in `shared/Rows.cs`). A row that is only put to sleep does not count. Some go later than the swap itself (the code reference's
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
- `works` is what keeps a held row awake. What a row asks for as it is given, or as it answers, is `needs` and `when` (# what a
  row does). A run ends with how many were not read, by why
- Left out: the rows of other game modes, told by their tags or by a table of the mode that names them, and an instant row, which is on nobody, but where it pays
  a stat, does something, or has a tag that ends another row or sets a passive off (an empty `{}`). An instant row has no `stats` where it pays none
- One left out that another row or passive gives is there with `nothing` alone, which says why, so that an id a row gives is
  always one of the file's. "for other players" is `AddBuffToAdjacentRole`, which passes over every resonator of the giver's own
  player (**C#** `AddBuffToAdjacentRoleExecution.OnExecute`)
- An unkeyed amplify on its target (`DamageAmplifyOnBeHit`) is an `Amp`, as one on the attacker is (the code reference's
  `docs/game/skills.md`)
- **A sequence that has its moves deal by other damage rows** is `"S5": MulMv`: the one percentage that gives every such
  row's rate at every level, to the last digit. It is `"S3 <skill>"` where each skill has its own, and none where the
  hits of one skill have several or it adds instead. A row that has the sequence's rate only in one of the kit's modes
  is read in each. A hit or heal that a buff or a passive deals by itself has its own, `"S4 damage <row>"`, by the row the buff plays. A sequence that adds a hit of its own is a bullet, not here
- **Every row in a kit's own ids counts**, named by something or not, since nothing in the client says that a row is in
  use (the code reference's `docs/game/buffs.md` # which rows are in use). A mode's row that has no tag of the mode and that no table of it names slips in the
  same way: ids of the form xx999xxx, xx095xxx, xx912xxx and xx666xxx are mostly roguelike ones

## What a row does

Beside its stats and times, a row of a resonator's `buffs/` or `passives/` says what sets it off, what has to hold then and what it does. Read
from the row's effect (`ExtraEffectID` and its parameters), its execution fields and, for a passive, its `Trigger*` and `SkillAction*` fields
(calcdata's `buffs/Acts.cs`; its formulas `buffs/Formula.cs`). Each field is there only where it says something. An id written twice, or
`[id, n]`, is that many stacks.

**What sets it off**

| key | |
| --- | --- |
| `on` | the event: `hit`, `struck`, `cast`, `end` (of a skill), `intro`, `outro`, `counter`, `kill`, `bar`, `tag`, `untag`, `damage`, `heals`, `inflicts`, `tick` (its own period), `gone` (as the row leaves), `event` and the like. None is as the row is given |
| `about` | which bar, tag, buff or event `on` is of |
| `by` | who sets it off where not its holder: `team`, `enemy` |
| `when` | what has to hold: a list whose every entry has to (the words below). Without `on` it is what a stat is paid for |
| `needs` | what has to hold for the row to be given at all, in the shape of `works` |
| `chance`, `triggerChance` | of being given, of answering |
| `whose`, `whileThere`, `ifNew`, `groups`, `mostPerEcho` | whose bar is watched; what it gives leaves as `when` stops holding; only the first stack; the counts of all are needed; answers for each echo |

**What it does**

| key | |
| --- | --- |
| `gives`, `takes` | buffs, by their rows. `ifHeld`: only stacks of one that is there. `asMany`: as many as it takes. `takesAllBut`: every one but these |
| `gains` | `[bar, n]`, with `set`, `of its most`, `of itself`, `of` another bar and what bounds that, or `by ER` |
| `plays` | `["damage", row]` or `["bullet", id]`, each a key of `actions/` or a row of `bullets/` |
| `casts` | skills |
| `cuts` | takes `seconds` or a `share` off a cooldown that is running, of `skills` or `genres` |
| `cools` | puts a skill on a cooldown: `[skill, seconds]` |
| `extendsBuffs` | makes what is left of these longer by `extends` seconds or `extendsTimes` as long, `atLeast` and `upTo` as its bounds |
| `raisesStacks`, `ticks`, `clears`, `clearsBullets`, `passives` | raises the most stacks of a buff; makes one tick now; removes those with a tag; removes bullets; the passives it stands for |
| `byStack` | one of these for each number of stacks, the last for more |
| `does` | several of these to different ones, each with its `to`. Of a passive also what the passives it runs do (`SubSkillAction`): on its own trigger, whatever theirs is (**C#** `CharacterPassiveSkillComponent.ParseActions`) |
| `to` | whom it is done to where not its holder: `target`, `giver`, `attacker`, `team`, `next` (who comes on), `incoming`, `outgoing`. `within` is how near, in cm |
| `summon` | what a summon of its holder gets |
| `runsOut`, `cutShort`, `overflows` | rows given as it runs out, is taken early, or is given past its most |
| `strain` | its holder's hits do more: the stacks of `status` on who is hit x its holder's Tune Break Boost x the rate of these stacks (`rates`: `[stacks, rate]`) |
| `strainMore` | `strain` counts so many stacks of a buff more, where there is one, past the most it can have (`adds`: `[buff, stacks]`) |
| `statusNow` | a status on the target (0 Fusion Burst, 1 Electro Flare, 2 Glacio Bite) deals the damage of `row` at once, at the rate of these stacks (`rates`) x a fixed `rate` x the stacks of the buff `times`. `takes` 1: its stacks go with it |
| `staminaRate` | the team's stamina goes by so much a second while it is on, in place of its regen; 0 is none (the tag 功能.功能制作.禁止体力恢复, which keeps nobody from spending) |
| `note` | of Phrolova: the note put last in her bar, 1 to 3, 0 the oldest taken out (effect 84, `ModifyFuLuoLuoSpecialEnergy`) |
| `effect`, `given`, `low`, `high`, `calls`, `signals` | an effect or a call there is no word for, as the game has it |
| `nothing` | it does nothing a fight of the calculator's has, and what that is |
| `unnamed` | nothing gives it: no asset of a kit, table, class or other row has its number, and no birth can bring it: recorded, or ruled out by an older version's sequence node or the amount the kit's text states. Left behind by an older design |
| `runBy` | of a passive: those that do its deeds with their own (`SubSkillAction`) |
| `server` | of a passive: the client does not run it, it only asks the server to (`ActionExecuteFlag` 1, **C#** `CharacterPassiveSkillComponent.LearnPassiveSkill`). `given`: a row, a node, a class or a recorded birth has what teaches it. `open`: only the rule puts that at birth, or not even that is known, so nothing in the game's data says she has it. `nothing`: nothing names it. Of a buff, `open`: only the rule puts it at birth, and it would give again what the casts it waits for give by their own montage |

The client has no code for what `strain`, `strainMore` and `statusNow` do: what they mean was settled from the rows and the texts that go with them. Their rates are in 1/10000.

**How it is held**: `team` (all of them), `one` (the team as one), `passes` (whoever is on the field in turn), `summoner`; `starts` and
`adds` its stacks at first and each time after; `spends` what it loses as it answers; `ends` what takes it off, in the shape of `works`; `refuses` the
tags it keeps out; `emptiedBySpill`, `leavesWithGiver`, `bindsTeam`, `shield`; `also` its related rows that pay nothing.

**The words of `when`** are those of `inputs/` ([inputs.md](inputs.md) # a file) and these, one vocabulary in `buffs/`, `passives/` and `actions/`:

| entry | met when |
| --- | --- |
| `["skill", ids..]`, `["genre", ..]`, `["type", ..]`, `["element", ..]`, `["subtype", ..]`, `["damage", rows..]`, `["bullet", ids..]`, `["bullet tag", ..]` | the cast or the hit is one of these. A hit asked for by its bullet is a `damage` where none but the bullets asked for deal that row, else it stays a `bullet`, which the hits of `actions/` name |
| `["stacks", id, from, to]` | a buff has so many |
| `["concerto", ..]`, `["hp", ..]`, `["forte1", ..]` | as the bars of `inputs/` |
| `["crit"]`, `["monster", ..]`, `["is", who, who]`, `["apart", who, who, sign, cm]`, `["flag", ..]` | the hit crits; what is hit; two are the same; how far; a flag of the hit |
| `["value", text, sign, n]` | a value of the event there is no word for, by the game's name |
| `["any", ..]`, `["all", ..]`, `["not", ..]`, `["never"]`, `["unread", text]` | as they say |

`not`, then whose it is (`target`, `giver`, `attacker`, `incoming`, `outgoing`), stand before the word in the same list: `["not", "target", "tag", id]`.

## The parts of a resonator

`data/nodes/<resonator id>.json` has `S1` to `S6`, `I1`, `I2` and the talents (`normal`, `skill`, `liberation`, `intro`, `forte`, `outro`,
`tuneBreak`), each with its name and `rows`: the buffs it gives for good once it is unlocked. What a row does is in `buffs/`. `matrix` are the
rows of a game mode's own that the client gives with the kit, `born` those the role has from the start, by which rule is the code
reference's (its export's `births.json`).

- **A node does its work in one of two ways**: its row does something itself, or it only grants a tag that something else asks for: another
  row's `works`, `needs` or `when`, a play or what it gives (`when`), an input. Under that tag in `tags/`, `buffs` names the node's row
- A sequence names its rows in the game's tables, and so do most inherents. `"by": "tag"` marks an inherent that names none and whose row was
  known by the tag it grants, numbered in the order of the tree. One with neither has no `rows`: what it does is
  among `born`
- **`byText` are rows known only by the inherent's text**: no table and no class says whose they are (the server gives them), and this inherent's text alone states every amount they
  pay. The text only picks the row: every number a kit pays is the
  row's own in `buffs/`, never the text's. They stand in `born` or are given by what does. `unread` says why an inherent has none, or that a row fits another part's text as well
- `bullets` and `acts` are what a node's tag does where a bullet, an ability or a montage asks for it. A play of `actions/` can have the same act. `bullets`: those there only `with` it and only `without`. `acts`: what an
  `ability` (of `skills`, `on` an event) or a `montage` (`at` a frame) does as `when` holds: `gives` and `takes` rows, shoots a `bullet`, `casts` a skill, `plays` a montage,
  `sends` an event, `calls` a function of the game's by its name. With `unread` the ability could not be run, and `names` are the rows in it that ask for the tag
- `branches` of `born` are the ways a role can be set to play, by the id of each, with the rows it has from the start in that way
- A sequence's row can be named by no table and ask for no tag: Zani's S2, S5 and S6 each have one that stands from birth like any other. What says
  whose it is is the designers' old note of it (`old_buff_notes.tsv`), and `noted` are the rows a sequence has by that. A note can be older than
  the kit, so the sequence's text has to state every amount the row pays too: Ciaccona's 1407800000 is noted for S1 and stays in `born`. A
  resonator from after the notes has no such word: `pieces!` warns of those a kit puts in a sequence
- A tag that neither these nor another file asks for is asked by a damage row's variables or by what is not a fight's.
  `look.py <kit> who <tag>` says which
