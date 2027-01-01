# Inputs: inputs/ and tags/

Which skill each button gives, from the resonators' input blueprints (`BP_Input_*`): `data/inputs/<resonator id>.json` and
`inputs/shared.json`, and who gives each tag they ask, `data/tags/<resonator id>.json`. The data export writes them: how, and how
it holds them against the kits' presses, is its `docs/calc/inputs.md`. How the blueprints are run is the code reference's
`docs/game/skills.md` "Inputs".

## How the game takes a press

- One press of a button runs up to three functions, each on its own: its press at once, its hold when the button has been down for
  `holdAfter`, its release with the time held. Only what the first skill leaves behind reaches the next one, but for the
  blueprints that keep a field between them: Lynae's, Danjin's and Sanhua's
- a hold asks on every tick from `holdAfter` on until one gives a command (`CharacterInputComponent.ShouldTriggerHoldEvent`,
  `PostProcessInput`), so one that what plays refuses comes out once it no longer does. A button whose hold setting has 连续触发 on (each
  blueprint's 长按配置; the button is in `holdRepeats`) goes on asking after that for as long as it stays down, so a branch of the hold
  opens in the middle of a string with no new press (Camellya's Vining Waltz 4 out of Blazing Waltz)
- **C#** `CharacterInputComponent.GetCommand` runs the blueprint's `<button><state>事件` just before the function itself, on the same
  frame. What it sets is read as set there: Sanhua's release takes the gauge and her Clarity in it
- A function returns one skill. **C#** `InputFunctionCommon.CreateSkillCommand` refuses it where its priority does not get past the
  skill playing: no other branch is tried, and the *event* is kept for `keeps` seconds and its function run again at the next
  break point (`CharacterInputComponent.QueryInputCaches`), where it may give another skill.
  Each event has a time of its own in it, `press`, `hold` and `release` (`GetCacheTime`), and one with none is not kept. A release
  that is kept keeps the time its button was down
- A skill on cooldown, with no charge or no stamina is not refused there. The command is made, `BaseSkillComponent.CheckSkillCanBegin`
  stops it, and the input is spent with nothing out: `Fight::verdict` does the same. Another press comes out only where the blueprint
  has a branch for it, by a tag of the cooldown (`cooldowns` below) or by a buff that keeps the time
- Of several events in one frame the skill of the highest priority comes out, the first of equals (`GetBestInputCommand`)

## A file

By blueprint (a second one is a form's), then by event, `Basic press`, `Skill hold`, `Jump release`. An event holds its branches in
order: the first whose `when` is met all through gives its result, and where none is, nothing comes out. An event that is not in the
file is as `shared.json` has it; an empty one overrides that with nothing. Beside the events, by button: `holdAfter`, the seconds until its
hold is asked, `holdRepeats`, there where a hold goes on asking after it gave a skill, and `keeps`, the seconds each event is kept.
Beside them too, where a branch asks a `field`: `fields`, by its name a list of what sets it, `{ability, on, when, to}`.

A result is a `skill`, `nextStageOf` a skill (the stage its chain is at, `MultiSkillData.GetNextMultiSkillId`), a `skill` with
`plusCount` (that many further on as the tag is counted, `upTo` a last one), or a `command` that is no skill. The command `event` has the `event` it sends, by the
id that `sent`, `hands` and `picks` of `actions/` have it under.

| condition | met when |
| --- | --- |
| `["ground"]`, `["air"]` | she stands there |
| `["tag", id]`, `["count", id, sign, n]` | she holds the tag or a child of it, or so many. The id is the run-time one a kit's `tag(..)` takes; `tags` names it |
| `["forte1", sign, n]`, `["forte1", "of its most", sign, share]` | the gauge is there; `energy` and `stamina` too |
| `["window"]`, `["ended"]` | the skill playing takes the next input (`SkillAcceptInput`), or is ready to end (`IsMainSkillReadyEnd`) |
| `["held", sign, seconds]` | a release came after so long. A gauge that only the button's own hold fills (the skill's start buff, a step a period) is read as the time that takes, its first tick on application |
| `["priority", sign, n]` | the cast priority of the skill that plays |
| `["buff", id, sign, n]`, `["playing", skill]`, `["next stage", skill, sign, n]` | a buff's stacks, the main skill, a chain's stage |
| `["moving"]`, `["aiming"]`, `["above", cm]` | the stick is pushed, the camera aims, no ground is within so far below, from where the function measures (`TraceGround`, a line trace, `GetHeightAboveGround`) |
| `["any", ..]`, `["not", ..]` | one of them is, or it is not |
| `["stick", sign, degrees]` | the stick's angle, right of ahead: from her facing (`GetWorldMoveDirectionCache` less her rotation), and in Lynae's blueprint the bare input's (`GetMoveVector`) |
| `["distance", sign, cm]`, `["distance", "flat", sign, cm]` | she is so far from the skill's target, or from its socket; `flat` leaves out the height, `height` is the height alone, `rise` how far `to` is above `from`. `"from", body` and `"to", body` before the sign, where it is not from her to the target |
| `["trace", {meets, as, from, to}]` | the line from the one place to the other meets something (below) |
| `["floor", "entity"]`, `["floor", "destructible"]`, `["floor", "is", field]` | what she stands on is an entity, can be broken, or is what a variable of the blueprint holds |
| `["hits", "enemy"]` | the trace before it met an enemy |
| `["clock", field, sign, seconds]` | a timer the ability runs in that variable from its start |
| `["targetAbove", cm]` | no ground is within so far below the target |
| `["item", id, sign, n]` | the player owns so many of an item |
| `["buffs", [id, times], .., sign, n]` | the stacks of several buffs, each times its number, come to so much |
| `["board", name, sign, n]` | a number on the entity's blackboard (`GetIntValueByEntity`), which abilities keep from one cast to the next |
| `["many", [..], sign, n]` | so many of the conditions in the list are met; `n` can be a `["many", [..]]` too |
| `["note", place, "==", kind]` | the note in that place, from 0, is of that kind (Phrolova's) |
| `["turn", n, sign, k]` | it is the k-th start, from 0, of a round of `n` that the ability counts by itself, since its count was last put to 0 |
| `["begins", skill]` | that skill, begun there and then, comes out |
| `["random", from, to, sign, n]` | a whole number drawn anew each time |
| `["never", why]` | never |
| `["companion", which]` | the actor she made is there (`GetEntityEnable`): `which` is its place among her custom entities, or the blackboard key that holds its id |
| `["field", name]`, `["field", name, sign, n]` | a variable of the blueprint an earlier press left set: what sets it is in the blueprint's `fields` |
| `["unread", text]` | the tool has no words for it: a tag of another actor, a place it cannot follow, what the player's own settings or device say |

The list is the function's whole decision made short again, so its order and its `when` are not the blueprint's own nodes: a branch
is only reached where those above it are not met, and does not repeat that.

A `trace` says what is traced and leaves to the reader what is there. `meets` is the kinds of object it asks for (`WorldStatic`, `Pawn`, ..), or the
one channel it goes along (`Visible`, `Camera`, `Water`, `IkGround`); `as` what is swept, `["sphere", radius]` or `["box", x, y, z]` in half sizes, and no `as` is a
line. `from` and `to` are places: `of` a body, `top` where it is from half its capsule higher, and `up`, `ahead` and `right` in cm by how it is turned, or
by `facing`, `[from, to]`: along the line from the one body to the other. A body is `self`, `target`, `Summoner`, `Master`, `["companion", which]` or `["field", name]`, a place
an earlier step kept. A line straight down from her or the target that can meet the ground is `above` and `targetAbove` instead, as its turn: nothing is there.

What the fight here makes of them is one function, `world` in `engine/build/presses.rs`: open, flat ground with no water, and a target that stands
on it ahead of her. It answers what follows from that alone, and a kit's own join goes before it. What it leaves open is left to the kit: where she is in the air, how
far she or the target is, and a sweep for bodies that goes ahead of her. The channels `Visible` and `Camera` pass through characters (`AkiCharacter` in the game's
`DefaultEngine.ini`). A kit joins a distance by all of its words, `distance(to, companion, 1, <, 600): RING_OF_MIRRORS`.

`["above", cm]` is measured from the middle of her body, so her feet are half her capsule lower. How high each play has her on each
frame is no part of `data/`: the frame exporter dumps it with `frames.exe live all --heights <folder>`, and `tools/heights.py` holds
the heights the kits state against it.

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
| `code` | while the named classes of the game say so |
| `player` | while the player has the stick, the camera or a setting so |
| `fight` | in every fight, or in none: `true` or `false`. The branches still ask it |
| `elsewhere` | where nothing of the resonator's gives it: the buff rows of the whole game that do, most of them a level's, an enemy's or another resonator's |

And when that is, for the buffs behind the tag too: those that give one of `buffs` as they end or spill over, and those that clear one.

| key | what it says |
| --- | --- |
| `acts` | what a skill, an ability or an input blueprint does by itself, where `actions/` does not have it: `gives` or `takes` a buff's id or `["tag", id]`, `after` so many seconds, where `when` is met. `skills` run it (`common`: one that all resonators have, as the dodges are), `castBy` what casts those by itself, `montage` the one it counts from, `born` is there for an ability that runs from the start |
| `acts.on` | what sets it off, nothing for the start of the skill: `end`, `montage` (it plays, is cut or is over), `tag` and `untag` (one comes or goes), `event`, `bar`, `press` (a function of the blueprint), `start` and `tick` (as she comes into the world, and each frame) |
| `born` | those she has from the start |
| `parts` | those that come with a branch of her skills, an inherent skill or a node, as `[kind, which]` |
| `onOthers` | those that only another body is given: her companion, what she puts up, an enemy, who comes in. They are up on that body, never on her |
| `nobody` | those that nothing gives: they are never up. A row that an ability names whose code could not be run to its end is not one |
| `rows` | those that are no rows of hers, as `buffs/` would have them |

The tag itself is never up only where all of its `buffs` are in `nobody` and it has no `skills`, `acts` or `born` (Hsin's 1313046693 is her own skill's, though nothing gives its buff).
One with a name alone is never held as far as the export sees: no buff row of the game, no skill, montage, ability or blueprint of the
resonator and no class adds it, only an input asks. Most are a stage's that was renamed or dropped (Yangyang's 极限闪避前闪), or an event's
name (Hsin's 可变身, Lumi's 休闲待机). An act has `["unread", ..]` in its `when` where the time of it could not be told. The data export's
`calcdata inputs --gaps` lists what is left open, by resonator.
