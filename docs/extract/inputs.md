# Inputs: inputs/ and tags/

Which skill each button gives, from the resonators' input blueprints (`BP_Input_*`): `data/inputs/<resonator id>.json` and
`inputs/shared.json`, and who gives each tag they ask, `data/tags/<resonator id>.json`. The data export writes them: how, and how
it holds them against the kits' presses, is its `docs/calc/inputs.md`. How the blueprints are run is the code reference's
`docs/game/skills.md` "Inputs".

## How the game takes a press

- One press of a button runs up to three functions, each on its own: its press at once, its hold when the button has been down for
  `holdAfter`, its release with the time held. Only what the first skill leaves behind reaches the next one, but for the
  blueprints that keep a field between them: Lynae's, Danjin's and Sanhua's
- a hold carried over counts: a button whose hold setting has 连续触发 on (each blueprint's 长按配置) sends its hold event on every tick from
  `holdAfter` on for as long as it stays down (`CharacterInputComponent.ShouldTriggerHoldEvent`), so a branch of the hold opens in the
  middle of a string with no new press (Camellya's Vining Waltz 4 out of Blazing Waltz)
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

What is the same in every fight is answered on the way and leaves no trace: `Settled` in calcdata's `inputs/Reading.cs`
and `OtherMode` in its `shared/Rows.cs`, each with its reason.
A tag is only dropped by `Settled` where nothing of the resonator's gives it. Two tags that only different main skills give are never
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

`tags/<resonator id>.json` has every tag their inputs, the shared ones, the `when` of their plays, and the conditions of their buffs, passives and gives ask, by the id `["tag", id]` has. Under each, whatever gives the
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
