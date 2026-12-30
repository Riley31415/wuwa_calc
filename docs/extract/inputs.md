# Inputs for the calculator

Which skill each button gives, from the resonators' input blueprints (`BP_Input_*`), and how the kits' presses compare. How the
blueprints are run is wuwa_extract's `docs/game/skills.md` "Inputs".

| what | made by |
| --- | --- |
| `inputs/<resonator id>.json`, `inputs/shared.json`, `tags/<resonator id>.json` | `python -I extract/engine/inputs.py [slug or id ...] [--to <folder>]` |
| the conditions it has no words for | `python -I extract/engine/inputs.py --unread` |
| the comparison with the kits | `python -I extract/engine/inputcheck.py [slug or id ...]`: it runs the `kits` command itself where the calculator is newer than its last answer |

Before them: wuwa_extract's `export/combat/kit/inputs.py`, and its kit build and frame export for all.

## How the game takes a press

- One press of a button runs up to three functions, each on its own: its press at once, its hold when the button has been down for
  `holdAfter`, its release with the time held. Only what the first skill leaves behind reaches the next one, but for the
  blueprints that keep a field between them: Lynae's, Danjin's and Sanhua's
- **C#** `CharacterInputComponent.GetCommand` runs the blueprint's `<button><state>事件` just before the function itself, on the same
  frame. What it sets is read as set there: Sanhua's release takes the gauge and her Clarity in it
- A function returns one skill. **C#** `InputFunctionCommon.CreateSkillCommand` refuses it where its priority does not get past the
  skill playing: no other branch is tried, and the *event* is kept for `keeps` seconds and its function run again at the next
  break point (`CharacterInputComponent.QueryInputCaches`), where it may give another skill. A release is never kept
- A skill on cooldown, with no charge or no stamina is not refused there. The command is made, `BaseSkillComponent.CheckSkillCanBegin`
  stops it, and the input is spent with nothing out. The calculator goes on to the next press instead (`Fight::verdict`), which is
  the game's only where the blueprint has a branch for it
- Of several events in one frame the skill of the highest priority comes out, the first of equals (`GetBestInputCommand`)

## A file

By blueprint (a second one is a form's), then by event, `Basic press`, `Skill hold`, `Jump release`. An event holds its branches in
order: the first whose `when` is met all through gives its result, and where none is, nothing comes out. An event that is not in the
file is as `shared.json` has it; an empty one overrides that with nothing.

A result is a `skill`, `nextStageOf` a skill (the stage its chain is at, `MultiSkillData.GetNextMultiSkillId`), a `skill` with
`plusCount` (that many further on as the tag is counted, `upTo` a last one), or a `command` that is no skill.

| condition | met when |
| --- | --- |
| `["ground"]`, `["air"]` | she stands there |
| `["tag", id]`, `["count", id, sign, n]` | she holds the tag or a child of it, or so many. The id is the run-time one a kit's `tag(..)` takes; `tags` names it |
| `["forte1", sign, n]`, `["forte1", "of its most", sign, share]` | the gauge is there; `energy` and `stamina` too |
| `["window"]`, `["ended"]` | the skill playing takes the next input (`SkillAcceptInput`), or is ready to end (`IsMainSkillReadyEnd`) |
| `["held", sign, seconds]` | a release came after so long. A gauge that only the button's own hold fills (the skill's start buff, a step a period) is read as the time that takes, its first tick on application |
| `["buff", id, sign, n]`, `["playing", skill]`, `["next stage", skill, sign, n]` | a buff's stacks, the main skill, a chain's stage |
| `["moving"]`, `["aiming"]`, `["above", cm]` | the stick is pushed, the camera aims, no ground is within so far below |
| `["any", ..]`, `["not", ..]` | one of them is, or it is not |
| `["unread", text]` | the tool has no words for it: a distance, an angle, a companion, a field kept between functions |

The list is the function's whole decision made short again, so its order and its `when` are not the blueprint's own nodes: a branch
is only reached where those above it are not met, and does not repeat that.

What is the same in every fight is answered on the way and leaves no trace: `SETTLED` in the tool and `MODE` in `rows.py`, each with its reason.
A tag is only dropped by `SETTLED` where nothing of the resonator's gives it. Two tags that only different main skills give are never
taken to stand at once, as one main skill plays at a time (`BaseSkillComponent.DoCheckInterrupt`).

### The arrival

`Swap in` is an event beside the buttons', with branches read the same way: the skill a resonator casts on arriving without an Intro. It
stands in the blueprint of the form it is of.

- **C#** `RoleTeamComponent.OnChangeRole` calls the role's `GoBattle`, and that `FightCommand(isInAir)` of the resonator's own blueprint
  (`BP_<role>`), which names the skill to `BeginSkill`. Only the blueprints a row of `DT_ModelConfig_Player` makes a model with are read
- One that calls its parent's function begins two skills on one frame. The second comes out only where its priority is above the
  first's (`BaseSkillComponent.DoCheckInterrupt`)
- Not in the file, as no branch asks it: it is cast only with a lock-on target, and not by one still on the field in an old move
- It is often a skill of its own (出场技), whose priority or window is not that of the stage it looks like: name its play, not the stage's
- One that starts another skill (Baizhi's 1103801, a call without a hit, casts 1103803 on frame 13) has only the first here

### Who gives a tag

`tags/<resonator id>.json` has every tag their inputs, the shared ones and the `when` of their plays ask, by the id `["tag", id]` has. Under each, whatever gives the
tag or a child of it:

| key | it is held |
| --- | --- |
| `skills` | from the skill's cast to its end (`SkillTag`) |
| `plays` | by `"<skill> <montage>"`, from one frame to another, one span for each notify (`TsAnimNotifyStateAddTag`) |
| `added` | in stacks, by `"<skill> <montage>"`: a span for each stack of a buff that the play gives by itself, from its skill's row (`SkillStartBuff`, `SkillBuff`) or a notify (`AddBuff`), until the play takes it off again or `null`. A buff under a condition is left out. A skill with no montage stands by its id alone |
| `cooldowns` | while the skill has no charge left (`CooldownConfig.CdTags`) |
| `buffs` | while the row stands and is awake (`GrantedTags`) |
| `abilities`, `blueprints` | from a call of the resonator's ability, with the skills that run it, or of a blueprint of theirs, until it is taken: when is in the code (`look.py <kit> code <name>`) |
| `code` | while the named class of the game says so |
| `elsewhere` | where nothing of the resonator's gives it: the buff rows of the whole game that do, most of them a level's, an enemy's or another resonator's |

One with a name alone is never held as far as the export sees: no buff row of the game, no skill, montage, ability or blueprint of the
resonator and no class adds it, only an input asks. Most are a stage's that was renamed or dropped (Yangyang's 极限闪避前闪), or an event's
name (Hsin's 可变身, Lumi's 休闲待机). Not read: a tag an ability picks out of a list as it runs (Calcharo's `GA_Kakaluo_Skill01_New`,
Iuno's `GA_Skill03_Younuo`), and what one actor adds to another (`给对象添加标签`: Yinlin's puppet).

## Checking against the kits

With no name it prints a line of counts a resonator, with names every press of theirs. A `differs` is something to read, not a
fault: of 32 read by hand, 18 were faults of the kit (# what the reading found).

Each press of a kit on a button, and each on arriving, is matched to the branches that give the skill of its plays:

- *same*: one branch, whose input, conditions and place agree. *merges*: several, that differ only in what the kit does not ask
- *no branch*: no blueprint returns the skill. Something else starts it, or a play of it is the kit's stand-in for another
- *differs*, for the reasons listed below it. A press can have several
  - `input`: on another button state than the game's. A kit's hold that the game gives on the press is still right for a player who
    holds: the press function has run by then
  - `opposite`: it asks for what the branch rules out
  - `less`: the branch asks for more, and no press above it on the input takes that case. `where it stands` is the ground or the
    air alone; `asked by what it comes after` is a buff's tag missing from a press with an `after`, which may already mean it
  - `more`: it asks for what neither the branch nor one before it does
  - `a bar for a state`: it reads a Forte bar where the branch reads a tag or another bar. Whether the two change together is in the
    rows, not here
  - `place`: it stands above a press the game asks first, where nothing it can read keeps the two apart. It cannot see that two of
    the kit's own states exclude each other, nor when in a play a tag is held, so each is to be read before it is believed

Not a difference: `window`, `ended`, stamina, Energy and cooldowns, which the engine asks by itself; two presses made of one branch
by a sequence; and `moving`, `aiming`, `above` and `unread`, named beside the press as what a kit has no word for. A press the
game's list has once and the kit twice, with another multiplier, is matched to the same branch.

After each kit come the tags its own inputs ask for and what could answer them, the first that does: a row the kit names by the tag,
a buff it names that grants it, a play that holds it, a skill's own tag (what `after` stands for), a buff it does not name, an ability.

### What the reading found

After two readings, without the arrivals: 458 same, 187 merges, 484 differs, 22 no branch (429, 177, 477 and 19 after the first, 335, 155, 577 and 19
before it). The second gave the kits more presses, so a count alone does not say how much is wrong. What it left is in
`docs/kits.md` # departures from the game and # skills with no press.

Faults, and what they looked like:

- a counter of a form at the plain counter's `input_priority` of 10, both valid at once (`place`)
- a press that asks for no ground, or no state, where the game has another skill there (`less`, `where it stands`)
- a press on the tap alone or the hold alone where both functions give it, or on both where one does (`input`)
- a skill the kit had no press for, its place taken by the plain stage (`no` press names it: only the blueprint's list shows it)
- a stage read as a multiplier where the game plays another skill (Havoc Rover's S5)
- a press that comes out after more presses than its `after` had: the game asks for a tag, and a dodge counter, an Intro or another
  form's stage holds it too (`same`: the check does not compare `after` with who holds the tag)
- a chain kept by a buff "until taken", which outlives other presses, a dodge or a Tune Break, where the kit has the press before alone
  (Cantarella's Phantom Stings, Chisa's Rending Lunge, Brant's and Ciaccona's stages)
- a tag held on part of a play that shuts another press meanwhile (Suisui's Heavy, Xuanling's Feather Fall): only the montage's
  frames show it
- the same button with another skill for that moment, whose frames differ (Buling 1307006, Zhezhi 1105111, Phoebe 1506013)
- an ability that plays other montages in the air than on the ground, under one skill id (Hiyuki 1108107)
- a press the game asks a window of, which the kit's priority lets out before it

No faults, though they say `differs`:

- a state said another way: the kit holds the effect a press gives, the branch reads the tag of a buff or of a skill beside it, or a
  bar for a tag that comes with the bar's mark. most of `more` and `a bar for a state`
- `less` with `no` before a tag: a state the kit has no press in, a boss fight's, or one the presses above it already took
- a hold that the press function has answered first: the player who holds never reaches the other branches (`input`, `place`)
- two skills with one montage and one set of rows, of which the kit names the other
- an effect with no `name` prints only its rows, so two that say the same are not matched
- a tag sent as an event to an ability already running, which is not in the export: the branch looks to give nothing
