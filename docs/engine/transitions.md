# transitions
How a press hands over to the next: what it is pressed on and what it may cut (inputs and paces, priority, blocks,
dodges, the swap cooldown), then the cut itself (written timings, the watch that finds it, buffers, holds and mashes,
swaps, the Tune Break as a cut). Delays: `INPUT_PRECISION` (10), a held input's own length (# how long a hold is).
The names are those of `engine/src/engine/`: a press's frames and blocks are in `action.rs`, the watch and the cut in `run.rs`, the Tune
Break's gates in `mechanics.rs`. The swap cooldown and the fade are off (`docs/engine/rules.md` # what is switched off).

# inputs and paces
- every action has an input: its own, else its cast's (`docs/resonators.md` # presses), else `Input::None`. an
  `Input::None` press with a cast or a bullet plays beside the fight, off field (a wait has neither), and so does the
  swap
- `Pace` is how a press takes the clock, worked out where it isn't written: `Background` (beside the fight: an
  `Input::None` press that does something, a swap, an Outro), `Summon` (to its end, uncut), else `Pressed`. a background
  press's cast and an `Input::Auto` one's take none of the clock (`casts_instantly()`); the log dims both kinds' rows
- a resolver (`resolve`) is never cast: it gives the press it stands for where it is written, or none, and what goes
  with it goes too. `NO_PRESS` stands for no press without leaving those out
- a press with `ways` stands for them all where it is written: the valid one of the highest `input_priority` is cast, as the button
  would give it, and where none is valid yet the first whose chain and stand are right. it is asked again as a resolver is

# priority
- a press's `anim_priority` (`&[(0, 5), (10, 2)]`, frame and tier) is what it holds while it plays, its `cast_priority`
  what it cuts in at. a press comes out of another at a frame where its `cast_priority` is above the other's level, or
  equal to it from the other's `chain_frame` on, or anything at all from its `end_skill` on (`Press::opens_to()`, read
  by the watch; the game's `DoCheckInterrupt`). one with no priority (0) is weighed against nothing. a press on no input
  (`Input::None`) is weighed by none either, and nor is a swap or an Outro: only the press's `swap` block holds those
  off
- an `in_window` press comes out of another only from that one's `chain_frame` on or once it has ended, whatever the
  two priorities (`Press::gives_way_to()`): out of one with no window, at its `end_skill`. the game's input blueprint
  asks `GetSkillAcceptInput()` before it names such a skill (`BaseSkillComponent.IsMainSkillEasyInterrupt`, up from the
  start of `S:NextAtt` to its end or the skill's: `TsAnimNotifyStateNextAtt`, `DoSkillEnd`), or `IsMainSkillReadyEnd()`,
  which is true past the skill's end and with nothing playing. a branch that asks the first alone is refused there in
  the game, and not in the engine
- a dodge or a jump is weighed like any press, with the priorities, the window and the blocks of its play. the jump
  casts at the game's `jump_priority`, holds nothing and blocks input for its take-off (# blocks). where a perfect
  dodge's priority drops later than its window opens (Fleurdelys) a dodge counter is let out at the window. every frame
  is the tick the game fires it on, a mid-frame one rounded up
- no dodge is written in the engine or for a body: `engine/build/dodges.rs` walks each resonator's own list of the Dodge
  button (`data/inputs/`, the shared one where it has none), on the ground and in the air, with no direction held (back)
  and with one (`Forward`), and makes a press of each skill it comes to that the kit has not made itself
  (`Resonator.dodges`). a perfect dodge is what the ability of her trigger casts
  (`castBy` on `perfect dodge`): her own first, as Baizhi's 1103405 and 1103404 out of her 1103406, then on the ground
  everybody's 100007 back and 100006 forward. it pays and locks as the plain dodge it comes out of, which the game has
  cast by then. near the target and facing it the game gives the back one for the forward one too: name that. a form's list needs its
  buff by the kit's `form(...)` join, the person's needs it gone, and each plays the montages of its own model. a state
  that the kit has no word for counts as never up. each is a form of `GROUND_DODGE`, `AIR_DODGE` or `PERFECT_DODGE`, so a
  Tune Break can stand in for it

## the window and the end
- `chain_frame`, the chaining window: the frame the game's next-attack window (`S:NextAtt`) opens. from it on a press of
  equal priority comes out: a Basic (2) out of a Basic (2), but not out of a Skill still at 4. a press with none has no
  such window: only a priority drop or the end lets the next one out. a press of several plays has the first window
  that opens before its play goes on into the next. between that play's end and the next one's own window the game has
  none, and the engine keeps it open. the window's close is not modelled: it shuts more
  than a frame before the end on 110 of 1,579 animations
- `end_skill`, the end of the skill (`EndSkill`, else the animation's own length): anything comes out. it also sets how
  long the press holds stamina, how long a member swapped out stays (# dodges and swaps) and where a wait begins
- `break_point`, on 36 of 3,458 animations: a frame that replays a buffered input and opens nothing by itself
  (`TsAnimNotifyBreakPoint`). most sit on the window or up to 4 frames after a priority drop
- a buffered input is replayed at `chain_frame`, at `break_point` and at `end_skill` (`CallAnimBreakPoint`,
  `AnimBreakPoint`), and never on a priority drop. it comes out at the first of them where the press is let out
  (`Press::replay_where()`); a drop between them is for a precise input alone
- not modelled: on 99 animations, 40 of them backward perfect dodges, the window opens a fraction of a frame before a
  drop on the same frame, so the game replays the buffer against the level before that drop. here the window sees the
  drop
- a press opens to one as strong as itself at `Press::opens_at()`, the first of its window, a drop to 0 and its end. an
  uncut press's end hooks run there, or behind its last bullet where that is later (`docs/engine/fight.md` # sides of a
  press). the chain reads it from its cast on (`Member::last_press`)

# blocks
- `Press::blocks` are the game's tags a press holds that refuse other presses, each to the frame from the cast it stands to. the
  data has them by the game's names with their spans, `refusal()` in `build.rs` says which handler asks for each, and a
  `Block` is what that handler refuses: a tag no handler asks for blocks nothing, whatever it is called. a press one
  refuses waits it out (`blocked_until()`), past the skill's end too, and a cut ends them. only the end of a span is
  read: one that starts late (Brant's plunge, Carlotta's second Liberation) refuses from the cast on
  - `Swap`, 不能切人 (**C#** `CooperationController.TryCooperate`): an Outro or a swap (`no_swap_until`), the only thing that holds one back. the tag is
    `S:AddTag`'s, `S:Burst`'s (`TsAnimNotifyStateBurst`) or the skill's own row's, and most Liberations hold it to their
    time stop's end
    - a time stop holds no swap: the game refuses one by the tag (`CooperationController.TryCooperate`; its handlers and
      `SceneTeamItem.CanGoBattle` ask nothing of a stop) and, for the keys, while a cutscene camera plays (below).
      `TimeController.StartTimeStopRequest` pauses buffs, cooldowns and the team's bars alone. so a swap comes out
      inside the stop of Xiangli Yao's Liberation (180 of 260), Carlotta's first (204 of 234), Shorekeeper's (179 of
      208), Galbrena's (207 of 210) and Cartethyia's (300 of 302). what is left of the stop then: `docs/engine/fight.md`
      # timers. read from the client: the server's answer to it is not
    - the next press ends it as it cuts the montage (`TsAnimNotifyStateBurst.K2_NotifyEnd`), unless that press is a
      `Summon`, which plays beside the montage: Mortefi's Liberation holds 3 frames on past Hecate, none past a
      transform
  - `Morph`, a transform echo's morph tag (`docs/echoes.md` # transforms): everything but the swap, dodge and echo
    inputs and none
  - `Arrival`, the same tag seen from the team: no swap-in or Intro into its owner before it (`transform_until`). it is
    the morph's unless the echo gives the input back early; it refuses no press of its owner's
  - `Common`, 输入硬直 (**C#** `InputFunctionCommon.CanResponseInput`): Basic, Skill, Liberation, Echo and the Tune Break, held or
    not. no play holds it but a jump's take-off, for 7 frames (6-6.24, its BreakPoint replaying the press at 7)
  - `Stunned`, 被击硬直时间: those, and the dodges and the jump, which ask `CharacterMoveComponent.cannotResponseInputTag`
  - `Key`, 战斗状态.输入限制.禁止闪避 and its siblings of the other buttons (**C#** `CharacterInputComponent.AddBlockEvents`): each press of
    that button, tapped or held
  - `GroundJump`, 行为限制.禁止跳跃 (**C#** `CharacterMoveComponent.JumpCheck`): a jump from the ground; `Glide`, 行为限制.滑翔禁止
    (`TrySetGlide`): the glide
  - `Genre`, 战斗状态.技能限制.禁止E技能 and its siblings: every press cast as that, whatever its input or its priority
    (**C#** `BaseSkillComponent.IsSkillGenreForbidden`, asked as a skill begins). it goes by the genre the data has of the press's
    skill (`Press::genre`), not by a `cast` its kit writes: one of no genre (无类别, `None`: Zani's Targeted Action) is never held
    off, nor is a dodge counter, which no tag is for
  - 过程标识.不可闪避, which most perfect dodges hold, is no block: no class, ability, blueprint or table asks for it. out of
    a perfect dodge another comes by priority and its window, behind the lockout (below)
  - `Camera`, a cutscene's, refuses the swap, dodge, jump and echo keys alike (`BlockInputDistribute` lets
    `CharacterSkillInput` through alone: basic, skill and Liberation), so a press one holds waits for its last frame where
    no tag stands longer: Jiyan's Liberation to 149 (tag 109), Verina's 135 (106), Lynae's 247 (240). it runs in the
    caster's game time, a skill that interrupts the press ends it, and no player setting turns it off. a key pressed
    while it plays is dropped, not kept: an echo out of Lynae's Liberation, whose window opens at 240, is pressed at 247
    and out at 257
  - the Tune Break alone, worked out by the engine: a Liberation's and an Intro's `end_skill`, as the game hides the
    button until the skill ends (`docs/engine/fight.md` # the Tune Break button), its window and priority drops aside
- the dodge lockout (below) is a buff, not a block: it outlives the press

# jumps and the glide
- the plain jump needs the ground: the game has no second jump, and a jump pressed mid-air resolves to
  a kit's own `Input::Jump` press or to the glide, else the fight stops there
- the glide (`GLIDE`, every body's, on `Input::Jump`) is the game's `TrySetGlide` (**C#** `CharacterMoveComponent`): mid-air,
  over 10 stamina, and over 250 cm above the ground (`StackNeed::OrOver`, by the height of `height.rs`) or `CAN_GLIDE`, the tag
  跳跃进滑翔, which Jué grants its caster for 3s (the client's buff 280012003). it casts at 5 (`fly_priority`), so it cuts a
  basic and not a plunge, drains stamina as it lasts (buff 1206), and holds nothing: any press ends it
- not modelled of it: a press refused mid-air is tried again each tick for 0.5s (`TryGlideTime`), where a rotation's waits
  as long as its move lasts; a jump press while gliding leaves the glide; its block on another for 0.8s (buff 1212,
  禁止开伞); how she sinks while she glides

# dodges and swaps
- dodge lockout: the tag 闪避禁止, which the lists of the Dodge button ask to be off. it is a buff of the data's
  (`everybodys::B<row>`, by `data/actions/shared.json`): a dodge gives the rows its play has in `locks`, and lacks those
  with the tag where its list asks for it. 1101003012, of the dashes on the ground, lasts 0.5s, and a second inside it
  spills into 1101003010, `No Dash/Dodge` for 1s. it is the team's: the game gives each of them a copy (`SharedByFormation`) that runs and
  spills alike. Camellya's Blossom Mode dodge, Iuno's and Hiyuki's Iai Stance give none
- one air dodge until a landing: 1101004005, of every shared air dodge and some of the kits' own, holds the same tag. each of
  the team gets one (`each`) and loses it once on the field and on the ground (`everybodys::LANDED`, `Fight::grounds`), so
  who swaps in behind it in the air can't dodge there either. a transform takes its caster's off (**C#**
  `GameplayAbilityVisionMorph`). a perfect dodge in the air does too, which isn't modelled: it has no montage, and no
  rotation writes one
- swap cooldown (off, the feature `swap-cooldown`): leaving the field (a swap or an Outro) starts 60 real frames (they run
  through time stop) before a swap may bring that member back (`Member::swap_ready_at`). an Intro into them bypasses and
  clears it, and leaving starts none where the last press they made was their Intro
- a member swapped out of a move stays on the field to its `field_frames` (its `end_skill` where it declares none), then
  fades for 18f (off, the feature `fade`; `DESPAWN_TIME`, `Member::stands_at()`). only a move still playing fades
  (`Member::fades`): one who leaves with it played out is gone at once. another's motion stop holds the stay, and a
  transform's end, as it does their hits. an Outro with an animation is itself the move they stay for (Lynae, Phoebe,
  Qiuyuan, Sigrika), and ends the one before it, a transform and its `arrival` included; one with none leaves the move
  before it playing. performances run long (Lily's Into the Dream Cradle, Ciaccona's Liberation)
- swapping back into one still on the field casts no swap-in: the player takes over what is playing (`takes_field()`).
  they keep their position and the press they follow. the rotation's first press is taken to be the right one to
  override it: it comes out `INPUT_PRECISION` after the swap (a hold, its `hold` more) whatever the move's priority,
  on its own input and conditions. the move ends there, the hits it hadn't committed dropped; a state it held is the
  kit's to end (Ciaccona's Recital, Lily's Wake Up)
- only the swap cooldown and a transform (`docs/echoes.md` # transforms) refuse a swap. an Intro into a move still
  playing is no swap-in: it ends the move as it comes out, the hits it hadn't committed dropped. what isn't the move's
  own (a field, a coordinated attack, a summon) goes on

# where a press leaves them
in the air or on the ground is the game's movement mode, frame by frame, not an end the press has (**C#**
`CharacterUnifiedStateComponent.OnCharacterMovementModeChanged`: walking is the ground, falling and flying the air). the
next press asks it on the frame it comes out, so a move cut before it lifts leaves them on the ground, and one cut
before it lands leaves them in the air
- `Moving::stance(frame)` (`height.rs`): pressed on the ground, they are up in the play's `air` spans and down outside
  them; pressed in the air, down from the frame their height is used up. a play with neither changes nothing, and an
  Intro starts on the ground. `Fight::set_clock` moves `Member::position` along as the clock goes past such a frame
- every member has a height and a speed upwards, set at each cut and carried into the next press. a play's `fall` is how
  it moves them from wherever it was pressed, so the landing is worked out once, as it is cast. a jump, a dodge in the
  air and a called echo take the body's own (`Resonator::flight`). the speed carried in counts while gravity alone has
  them. what is in the air to the end of its skill falls from there
- a play that brings them to a height of its own (`bound`) lands on the data's `lands`, whatever the height
- a play that goes over to another on landing (`Play::on_landing`) is cut there by the other, whose own end and cancels count from the landing
- a loop that waits for the ground (`touches`) ends when they get there: what its press lets out from then on comes as
  much sooner or later (`Press::touching`)
- the next press and the cut are settled together (`next_standing()`): what is written next is looked up as they stand
  at the timing. where it, or a summon before it, asks the other stand, it is looked up again on each later frame they
  leave the ground or touch it on, and the first it can be cast at is the earliest the cut may be. Electro Rover's
  Overshock into Soulfrayer: its hits are out long before he is down, but that echo is not cast in the air, so it comes
  `INPUT_PRECISION` after he lands
- a written `end_position` goes over all of it, for a play the data has no stand of. cut within `INPUT_PRECISION` (an
  insta cut), such a press leaves them where they stood, a jump aside
- who comes in with no Intro (`Fight::arrival()`): behind one whose skill has ended, or who only jumped, they take that
  one's place in the air and as much of their speed as **C#** `CharacterMoveComponent.MoveInherit` lets through
  (`Stance::handed`). beside one whose skill plays on they are placed (**C#** `RoleTeamComponent.RefreshPosition`,
  `Stance::beside`): walking if the leaver walks, else falling at no speed from 100 cm under them, and with their own body's
  radius over the floor where that would be in it (`RoleQteComponent.SetQtePosition` puts the middle of a ball there).
  both go by the middles of the two bodies
  - a leaver walks where the floor is within a step of their feet, even in a play that flies. that is asked by the tag
    行为状态.位置状态.空中, their movement mode, but just before it `GoDown` hands them back to their own controller, and to be
    possessed starts a character again: `SetDefaultMovementMode` sets walking, and it holds where `FindFloor` meets the floor
    within `MaxStepHeight` and a little more (native, read in the image of the beta). so Carlotta's Chromatic Splendor, which flies from its
    first frame, leaves the next member on the ground while it has not lifted her that far. measured in the running game too,
    with Carlotta, Jingran and Camellya as the leaver, frame by frame. by the time they leave, Jingran is over it in Stardome Meander
  - the game casts the swap-in at once, by that mode (`GoBattle`, `FightCommand`): it is the plunge or whatever the kit
    has for the air, and no press waits for the ground instead. so each who may come in behind such a leaver has a
    `SWAP_IN` chain that opens on it (`docs/rotations.md`)
  - the tag 切人强制地面寻点 of a skill puts them on the ground beside it, however high it is (`groundsArriver` in the data):
    Phrolova's Liberation has it
  - an Intro is left where it is: its own skill places her (`设置位置`), which its `rise` in the data begins with. an Outro
    always hands over to one. an Outro with no animation moves nobody: the press before it plays on, and may land them

# cuts
a rotation writes each press's intended `Timing`: `Implied` unwritten (last commit, into a swap too), `.commit(n)` (its
nth commit) and `.hit(n)` (its nth damaging hit landing), each counted in frame order: 0 the last, -1 the one before, 1
the first; `.insta()` (as soon as it can), which into a swap or an Outro with no animation lets no Tune Break out, so
its bullets play on behind the swap. `.no_break()` lets no auto Tune Break out of the press, the break waiting for a
later one (Shorekeeper's swap-in Stage 3, whose last forte hit must land after Illation). the engine finds the cut into
the next written press as the fight plays, "valid at f" meaning that press comes out at frame f of this one (past its
priority, transform and no-swap frames, its conditions met as the fight stands then).

- `.then(X)` names a press that goes with this one, mostly a dodge or jump (`HERON.insta().then(DODGE), FALLACY`), so
  each echo of a list carries its own or none: it is left out wherever its press is, in play and in every look-ahead. a
  bare `DODGE` or `JUMP` always plays

## the watch
- every written press that takes time is watched (`Watch` in `run.rs`), at its timing, but a summon and an Outro: it
  holds the field for as long as any timing could cut it, and on each frame that counts (`Watch::counts_from`, below),
  everything due there played, asks what the fight shows: the next press available, castable, mashing its input safe. it
  cuts on the first frame the timing's rules (`decide()`) are met on frames already seen, with no look-ahead: buffs its
  own hits grant, gauges its hooks fill, all read as they really land. a resolver written next is resolved again each
  time it is asked (its form may change as the hits land)
- none by its horizon (`Watch::horizon`): the fight stops, and says so. the horizon is `INPUT_PRECISION`, the next press's
  `hold` and a frame past the last of its end, its no-swap frames, its last bullet and anything else of its owner's still
  due
- the next press is the next written one that is left in, past any summon (`next_written`)
- an answer counts on (`Watch::counts_from`):
  - every frame from `INPUT_PRECISION` before the target on, as an input may have been held back since then, or from
    frame 0 where the next press is on `Input::Auto`
  - before that, the frames `Open` notes by themselves: `chain_frame` and `break_point`, where a buffered input is
    replayed (`Open::replays`), and the one before the last commit (`Open::before_last`)
  - every frame, where what is asked can change by being asked: the next step varies (`Step::varies`: a dodge, a jump,
    an Intro, a resolver, `.every_other()` or a press that rides on another), as it falls back on what it last was, or
    the press lets a Tune Break out and the bar is full, as a planned break counts the presses it could have cut
- the frames between two it asks on are read off the last answer (`Watch::look`), so whatever else is made to turn on a
  frame's answer goes into `counts_from` or `Open`
- a cut (`Fight::cut`) drops the bullets not committed by its frame, moves the press's end there or behind those still
  to land, and has the next step start there. into a swap it does none of the first two. a cut within `INPUT_PRECISION`
  leaves its owner where they stood, a jump aside. where it comes later than the skill's end and the input's own frames,
  the frames past the end are a wait of their own (`Reason::Before`)
- the watch reads ahead (`quiet_for()`): the frames after the one it stands on that nothing can change (up to the next
  hit or end due, time stop boundary, motion stop, buff of the fight's own running out, tick, or charge of the owner's
  coming back) are read off that frame, only the press's own priority and no-swap gate moving with the frame, and the
  clock strides to the first frame not read or to the cut found. it holds only because everything the watch asks reads
  the fight and never the clock: a press's conditions, a resolver, the Tune Break's gates. one that read a timer
  (`f.left()`) would be read once a stride, not once a frame
- an answer is kept while what it looked at stands (`Fight::settle_watch`), and only then is nothing asked where the clock stops
  (`Fight::goes_on`):
  - a question notes what it reads (`Fight::looks_at`): a bit for each bar of its owner, for their charges, for what is handed to
    the next, and one of 64 for an effect, given as a question of that fight first reads it. what writes one of those notes the
    same bit in `Fight::changed`. what every answer goes by has a bit that all of them have, `Facts::ALWAYS`: where they stand, a
    time stop, the enemy's bar filling, a step put in ahead
  - what turns by itself has a frame: the next buff of the fight's own to run out, the next charge back, the edge of a time stop for a
    Tune Break, the next frame anybody leaves the ground or lands (`Fight::holds_until`)
  - what no change is told of (`Facts::UNTOLD`) is asked again at every stop, as all was before: another member's bar, Energy, how long
    a buff has left (`Fight::left`), and what is asked on both sides of a Concerto (`Fight::hedged`)
  - whether the input gives another press goes by the frame, so an answer with one (`Watch::other`) is looked at again at every stop
- so what a condition, a resolver or a table that answers from state may read is `seen` (`is_held`, `holds`, `stacks_of` and the like),
  `bar`, `bar_meets`, `forte`, `spent`, `ready`, `is_handed`, and the `View` it is given. anything else calls `looks_at` itself, with
  `Facts::UNTOLD` where no write tells of it. the compiler keeps writes from being left out for the bars, off-tune, the
  charges and what is handed on (`Told`), and for what a `Pool` holds; not for the stand, the clock's stops and the steps
- what is asked can turn on Concerto, which builds in one fight differ in, so it goes through `Fight::hedged`
  (`docs/engine/shared-fights.md` # Concerto), and `Watch::takes_alike` says when two answers let the same out
- a dodge or a jump is a press like any other, watched at last commit (frame 0: cut `INPUT_PRECISION` on, or where the
  next press opens): its member's own valid there, else the plain one. none valid, the fight stops where it is reached
- a press on `Input::Auto` plays itself as a buffered one would (# the window and the end), nothing else read, then
  hands over at its own timing like any press (last commit unwritten)
- one the press before begins (`begun`, from `hands` of `docs/extract/actions.md`) comes on the frame the data says instead: `At` that
  frame, `AtEnd` as the skill ends, or `LetGo`, `INPUT_PRECISION` past the target of the press before, no sooner than the frame. behind a press
  with no shots of its own the fight puts it in by itself (`Fight::begins()`), unless the rotation writes that very press next. of several it takes the one that would come first as things stand (`Fight::begun()`), asked again on every frame
- behind a press with shots of its own nothing is put in, as how long a player holds on is theirs to say. but where the rotation writes the press
  it begins by itself on a frame (`At` past its first, `AtEnd`), that comes on the frame, with no input before it, where its button would let it
  out later (`Fight::begin_by_itself()`). what a skill begins on its first frame is another body's, beside it
  - Xuanling's Feather Fall behind her Forte Heavy is one: `GA_Xuanling_Hold01` begins 1610132 itself (`使用技能`) on the event that a hit of
    bullet 161012102 sends its attacker, and asks no tag and no input. tag -1811380249, which `AM_Hold02_Sp` has on, is asked by the two
    Basic branches of `BP_Input_Xuanling` alone, which then do nothing: it holds back the button, not the press
  - a button such an ability asks (Jiyan's Windborne Strike, in `GA_HoldAttack`, only while Basic is down) is not asked here: the rotation
    writes what came of it, so what it doesn't write is not put in

## when the next press comes out
- available: every condition a press declares is met, and no press above it on its input (`input_priority`) has its own
  met with a charge ready: it is what its input gives (`Fight::verdict()`). the button tables say that first
  (`docs/engine/data.md` # button tables), and a press's own conditions part those that are one skill and answer where no table does. castable at f: available there, and this
  press's priority, transform and no-swap frames let it out
- not a held input: instant, hit and commit aim at 0 / the nth hit / the nth commit (the last by default) and take the
  first frame f from the target either way makes, searched past the animation's end (to the last hit still landing)
  (`tapped_out()`):
  - precise, aimed at f - `INPUT_PRECISION` (from the target on), castable through every frame from the aim to f. so a
    press the game refuses on a tag comes out 10 frames after the tag goes, the player's part and not the game's:
    Xuanling's Feather Fall out of her Heavy, refused for its first 67 frames
  - buffered (never a swap), only on the frame the game replays it (# the window and the end), and only where it was
    shut on the frame before the press's last commit, as a press open there would come out as it is pressed (Suoming's
    Basic 1 into Skill, open throughout: precise). or, past the skill's end, castable at f after `INPUT_PRECISION`
    frames it wasn't. its input may give no other press through those frames that would come out (a charge ready and let
    out by this press's priority, transform and no-swap frames: a mash into one on its cooldown is safe)
- a held input never reads what its tap would give: pressed `INPUT_PRECISION` and its `hold` before it comes
  out, 22 frames for a hold of 12, from that long before the target on (target 100: pressed at 78, out at 100 where castable, else the first
  castable frame after), and never sooner than `INPUT_PRECISION` before this press's cast where this press is on
  the same button (Basic into a held Basic: out at 12 at the soonest), else never before its cast (Basic into a
  held Skill, a jump, dodge or echo into any hold: out at 22 at the soonest) (`hold_from()`). castable on any of the
  `INPUT_PRECISION` frames before it would come out, a hold begun early fires early,
  so it is precise: out at the target + `INPUT_PRECISION` at the soonest (target 100, castable from 90: out at 110). shut through
  all of those, it comes out as it opens, but where its input gave another press in them
- each stops the fight where it cuts later than another timing aims (`problem()`): an instant, or an earlier commit or
  hit, at or past the last commit (use `.commit(0)`; a hit that itself lands there is meant), instant past the first hit
  (use `.hit(1)`). a written instant stands even where the last commit or first hit is inside `INPUT_PRECISION`
- a press short of a cooldown charge waits it out inside its visit. a tap is mashed and comes out as it is back; a held one
  comes out `INPUT_PRECISION` after, as below
- the row's tag box on the team page reads the cut and the next press's input alone: none where it played out; red at or
  inside `INPUT_PRECISION`, yellow short of the last commit, blue past it; DODGE/JUMP/SWAP/BREAK for a next press on
  Dodge, Jump, Outro or the Tune Break, else CANCEL; `@ Nf`, its note the timing it was written at

## how long a hold is
a held input comes out on the frame the game lets it out, counted from the press:
- `InputController` adds each tick's time to the button's before it asks, so the button has been down one frame's time on the
  very frame it is pressed. `CharacterInputComponent.ShouldTriggerHoldEvent` then asks for `holdAfter` (each blueprint's
  长按配置). a button set to repeat (连续触发) gives its hold on the first tick that reaches it, and again on every one after.
  any other asks from the first tick on whose time was past it already before the tick added its own, one or two frames later,
  and on every tick after until one of them gives a command. the times are summed as the game sums them, in single precision, at an even 60 fps (`first_down`, `List::lets_out` in
  `engine/build/presses.rs`)
- a press takes the length of its resonator's blueprint for the button, the one that gives its skill where there are two
  (`Play::holds`). a kit writes `hold` only for what is no such time: a charge let go in a zone, a button held on into the
  play. a button the blueprint has no time for gives its hold a tick after its press
- a charge's release is asked for the frames its zone needs. how late it may come is not: only Sanhua's zones have an end
  that a release could miss, and each is wider than `INPUT_PRECISION`. elsewhere the end is that of a tap
- so a hold that what plays still refuses, by its priority or for want of a branch, is not lost: held on, it comes out on the
  very first frame that takes it, on any frame and not only where a tap is replayed (`Watch::held_out`)
- one refused for a cooldown is lost: the command was made, which spends the hold until the button is let go (`HoldPressMap` is
  set as `PostProcessInput` picks it, ahead of `BaseSkillComponent.CheckSkillCanBegin`), and the next try costs a whole hold
  more. so it is aimed to come out behind the cooldown, `INPUT_PRECISION` after, and not mashed. what is
  waited for with `wait_for` can't be aimed at, it has to be seen: the button goes down `INPUT_PRECISION` after, and the hold
  comes on top. the two differ for that reason. a button set to repeat could be held into the end of a cooldown and come out
  on its frame; the engine gives it no such edge, as no rotation has such a press on a cooldown

## swaps
- a swap (a written `SWAP`, an Outro with no animation) cuts nothing: the press plays on behind it, every hit landing,
  so it is looked for over the hits still to come past the animation's end. an Outro with an animation is no swap: it
  cuts the press before it, its uncommitted bullets dropped
- a swap is never buffered: it is always precise, `INPUT_PRECISION` after its target or after it opens there (no-swap
  frames ending, an Outro's Concerto banked), and those frames are part of the press it leaves. an unwritten press plays
  at last commit into a swap too: a sooner swap lands its hits off field, past whatever it loses on swapping out
  (Jingran's Soul Raid lost 80% that way), so `X.insta(), OUTRO` is written where a kit means the early swap. a run of
  mainslot echoes takes one swap after it
- a swap waits for the cooldown of the press the next one opens on, and an Outro for that of the Intro it hands to;
  nothing else of the next visit is planned ahead (a press short of a charge waits it out inside that visit), but for
  what its first press is written to wait for (# written waits). the arriving Intro is picked once the Outro handing to
  it is cast, its `holds` reading what that Outro handed over
- a written `SWAP` has no frames and no cast, a dimmed row, read as `Swap - Grounded` / `Swap - Mid-air` for where the
  one swapped in will stand. it closes its chain or section, never right before an Outro. the cast of a `SWAP` or of an
  Outro is the only thing that takes a resonator off the field (lost on swap, the field handed on); the press before it
  plays on behind the swap to its own end, until its owner presses again, which ends it there

## written waits
`X.wait_for(...)` (`docs/rotations.md` # waiting for something) holds what leads into X until that is seen: the Outro
ahead of an Intro, a teammate right behind the `SWAP` into X, else the press before it, cut as ever, with the wait behind
it.
- it ends on the event, not at a frame worked out ahead: the clock already stops wherever a bar, a buff or a cooldown can
  change, so it is exact, and needs no rule for each thing waited for. before that, a function of the kit's worked the
  frames out: Phrolova's was a frame late for each enhanced attack still queued
- the player's part (`Fight::takes`): where the input would have given a press just before that (X itself too, only
  worse), they have to see it first, and X comes out `INPUT_PRECISION` after it (a hold, its `hold` more). where it
  gave none they mash it, and it comes out on that frame. a swap is always given, so Rebecca's and Phrolova's come 10
  frames after Hot Hand is full and Hecate is done
- it is asked as the press before X has ended: what is seen by then is not waited for, even if it came within the 10
  frames before
- where X can't come out of the press before it at all until then (X itself asks for that bar), the watch hands over to
  the wait at its horizon in place of stopping the fight. seen in the last frames before that, X still takes the player's part
- an Outro goes by what the visit it opens is written to wait for: the one that opens on the Intro there is now, else, where
  none does, the one that has something to wait for, as what it waits for is what gives its Intro
- not seen after a minute (`LONGEST_WAIT`), it stops the fight

## the Tune Break
- it is a candidate press of the watch's own: whenever it is asked, `break_for()` says whether it could come out (a full
  bar, the button up (`docs/engine/fight.md` # the Tune Break button) and every other gate) and the press's priority and
  transform frames must let it out. tested first by the press's timing, precise only (a break is never buffered), it
  cuts there and plays as the next step comes up (`take_break()`): in a written plain dodge's place, else ahead of the
  step, a swap or an Outro too, at any timing but an instant swap: the break cuts the press, so bullets it hadn't
  committed by then are dropped. this is the only way a break comes out: a press nothing watched lets none out, and one
  may land between a group's presses
- it only comes out where what follows can still be cast: the press after it follows it (chain and stand),
  the first press after it that requires a position stands where the break leaves its owner (presses with no
  position requirement passed over, one that moves them ending the check), and ahead of a swap or Outro the break may
  not move them (the arrival takes their position)
- the other gates (`break_ready`): no break is on its way already, no time stop stands, and the press it would cut is no
  wait, dodge or jump
- where a kit can lay a Shifting (`TUNE_SHIFTABLE`), no break comes out until one is up
- a loadout below its `times_breaks_below` sequence has its breaks planned (`solve/breakplan.rs`): how many presses that
  could have cut into one to let pass before each, where that gains the team DPS. what a plan is kept by is
  `docs/engine/search.md` # Tune Break plans. the search takes a plain build a break at a time: it holds the break off
  past the press it came out of (`PlacedBreak::out_of`, from 1, as any less changes nothing), then past the one it comes
  out of then, up to `MOST_HELD` presses or until it comes `LONGEST_HOLD` later than it could, and keeps the best

# speed
Before the first step here, a precompute asked at 89.1M frames for 9.3M cuts. 65% of those came before the target, and
98.5% of the repeats gave the same answer as the one before. the tests are in `engine/tests/rated.rs`.

| what | what has to stay true | guarded by | measured |
| --- | --- | --- | --- |
| it asks only on frames that count (`Watch::counts_from`) | whatever makes a cut turn on what one frame showed is in `counts_from` or `Open`. a step that varies, or a Tune Break on a full bar, asks on every frame | `a_press_comes_out_the_same_asked_on_every_frame_or_where_it_counts`. it fails without the `INPUT_PRECISION` frames before the target, without `Open::before_last` and without `Open::replays` | half the asks (6.21M to 3.15M over every 14th team, counted with two other steps in). one thread -3.0%, and on 16 threads the precompute's CPU -3.5% |
| it reads ahead to the next frame something can change on (`quiet_for`) | what it asks reads the fight, never the clock. all that can change an answer by itself ends the stretch | the same test, as both sides of it read ahead: not a change of `quiet_for` itself | not by itself |
| an answer is kept while what it looked at stands (# the watch), and its look ahead with it | a read of something new in a question notes it, and so does every write of that | `a_press_comes_out_the_same_asked_on_every_frame_or_where_it_counts` in any build: one side of it rides on a press that asks what is told to no question. with the debug checks on (`--profile checked`) every kept answer is asked again at each stop, and every stretch looked through frame by frame. a time stop that changes under a press: `a_time_stop_that_changes_under_a_press_ends_the_answer_that_went_by_it`, in any build | `docs/engine/speed.md` # counted |
| only what the fight itself holds ends that stretch as it runs out (`next_own_expiry`) | what a layer holds can't let a press out: `docs/engine/shared-fights.md` # what puts one out | `a_build_deals_in_a_shared_fight_what_it_does_in_its_own` | not by itself |

- "one thread" is the CPU of every 12th team, the least of 5 rounds, against the step before. all answers stayed the
  same bytes
- leaving asks out for a step that varies was tried first, and is wrong: such a step keeps the press it was last found
  to be, so an ask that is left out can move the cut
