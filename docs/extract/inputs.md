# Inputs for the calculator

Which skill each button gives, from the resonators' input blueprints (`BP_Input_*`), and how the kits' presses compare. How the
blueprints are run is wuwa_extract's `docs/game/skills.md` "Inputs".

| what | made by |
| --- | --- |
| `inputs/<resonator id>.json`, `inputs/shared.json` | `python -I extract/engine/inputs.py [slug or id ...] [--to <folder>]` |
| the conditions it has no words for | `python -I extract/engine/inputs.py --unread` |
| the comparison with the kits | `python -I extract/engine/inputcheck.py [slug or id ...]` |

Before them: wuwa_extract's `export/combat/kit/inputs.py`, and its kit build and frame export for all.

## How the game takes a press

- One press of a button runs up to three functions, each on its own: its press at once, its hold when the button has been down for
  `holdAfter`, its release with the time held. Only what the first skill leaves behind reaches the next one, but for the
  blueprints that keep a field between them: Lynae's, Danjin's and Sanhua's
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
| `["held", sign, seconds]` | a release came after so long |
| `["buff", id, sign, n]`, `["playing", skill]`, `["next stage", skill, sign, n]` | a buff's stacks, the main skill, a chain's stage |
| `["moving"]`, `["aiming"]`, `["above", cm]` | the stick is pushed, the camera aims, no ground is within so far below |
| `["any", ..]`, `["not", ..]` | one of them is, or it is not |
| `["unread", text]` | the tool has no words for it: a distance, an angle, a companion, a field kept between functions |

The list is the function's whole decision made short again, so its order and its `when` are not the blueprint's own nodes: a branch
is only reached where those above it are not met, and does not repeat that.

What is the same in every fight is answered on the way and leaves no trace: `SETTLED` and `MODE` in the tool, each with its reason.
A tag is only dropped by `SETTLED` where nothing of the resonator's gives it. Two tags that only different main skills give are never
taken to stand at once, as one main skill plays at a time (`BaseSkillComponent.DoCheckInterrupt`).

## Checking against the kits

Each press of a kit on a button is matched to the branches that give the skill of its plays:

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
