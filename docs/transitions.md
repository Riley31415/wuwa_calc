# transitions
How a press hands over to the next: what it is pressed on and what it may cut (inputs and `Timing` kinds, priority,
blocks, dodges, the swap cooldown), then the cut itself (written timings, the watch that finds it, buffers,
holds and mashes, swaps, the Tune Break as a cut). Delays: `INPUT_PRECISION` (10), `HOLD_BUFFER` (12).

# inputs and timings
- every action has an input: its own, else its cast's (`docs/resonators.md` # presses), else `Input.None`. off field: an `Input.None` press with a
  cast or a bullet plays beside the fight (a wait has neither), and so does the swap. a press's `timing` (a `Timing`,
  never null) is the rotation's written one, else set by its constructor: `Resolver` on a resolver (never cast; `run()`
  resolves until a press comes out), `Implied` on an ordinary press, and off its input alone, which nothing else can
  set: `Input.None` (with a cast or a bullet: no wait, marker or resolver) and an Outro with no animation are
  `Timing.Background`. `Input.Auto` (`docs/resonators.md` # presses) is written
  in the rotation or queued; it takes a timing like any press (`Implied` unwritten, a written one standing). only
  those two kinds may be queued (`queue()` and the rest throw for anything else; the Tune Break is the engine's); a
  written timing (`.instant()`, ...) on a background press throws. an
  Auto press's cast, like a background one's, takes none of the clock (`castsInstantly`); the log dims both kinds' rows

# priority
- priority: a press's `animPriority` (`{ 0: 5, 10: 2 }`, frame -> tier) is what it holds while it
  plays, its `castPriority` what it cuts in at. a press comes out of another at a frame where its `castPriority` is
  above the other's `animPriority`, or equal to it from the other's `chainFrame` on, or anything at all from its
  `endSkill` on (`Action.opensTo()`, read by the watch every frame; the game's `DoCheckInterrupt`), and every press beats the floor
  of 0, so a press cast at 0 (or declaring none) throws — a cast-less one with hits included; what the engine queues
  aside, and a wait, never does. a DODGE or JUMP is weighed like any press (the plain grounded dodge casts at 6 and holds 6, 20 frames back
  (MaleXL 18), 21 forward; the mid-air one casts at 7, holds 7 for 18 frames back, 19 forward (window at 20, end at 54), no swap through 12; the
  jump casts at 8, the game's `jump_priority`, holds nothing and blocks input for its 7-frame take-off (# blocks); a successful dodge casts at 8 and
  holds 8 to its drop to 2, its window opening within a frame of it: 31-32 frames back, forward 31 (male bodies 34-35),
  the team slowed to 0.6 inside it (body.ts). where the window comes well before (Fleurdelys: 21 then 29 back, 26 then 35
  forward) a dodge counter (8) is let out there. every frame is the tick the game fires it on, a mid-frame one rounded up. a resonator's
  `forms` swap their body while a buff is held (Fleurdelys FemaleZ, Aemeath's Mech FemaleZ2): that body's dodges
  and successful dodges, mid-air one included, behind `holds`, their own behind `lacks`. DODGE and
  SUCCESSFUL_DODGE are the back press (no direction held); DODGE_FORWARD and SUCCESSFUL_DODGE_FORWARD give the same press
  in its forward form where it has one (`withForward()`), a form of the back one for `after`. a kit's own dodge that only
  swaps the animation is a form of the plain one (`formOf`), so a Tune Break can stand in for it). a press on no input (`Input.None`) is weighed by no priority, and nor is
  the swap input (SWAP, every Outro): only the press's `blocks.swap` holds it off (`cutIn` null). an Outro with animation frames is cut into like any press, at its own `castPriority`

## the window and the end
- `chainFrame`, the chaining window: the frame the game's next-attack window (`S:NextAtt`) opens. from it on a press
  of equal priority comes out: a Basic (2) out of a Basic (2), but not out of a Skill still at 4. a press with none has
  no such window: only a priority drop or the end lets the next one out. the window's close is not modelled: it shuts more than a
  frame before the end on 110 of 1,579 animations
- `endSkill`, the end of the skill (`EndSkill`, else the animation's own length): anything comes out. it also sets how
  long the press holds stamina, how long a member swapped out stays (# dodges and swaps) and where a wait begins
- `breakPoint`, on 36 of 3,458 animations: a frame that replays a buffered input and opens nothing by itself
  (`TsAnimNotifyBreakPoint`). most sit on the window or up to 4 frames after a priority drop
- a buffered input is replayed at `chainFrame`, at `breakPoint` and at `endSkill` (`CallAnimBreakPoint`,
  `AnimBreakPoint`), and never on a priority drop. it comes out at the first of them where the press is let out
  (`Action.replayWhere()`); a drop between them is for a precise input alone
- not modelled: on 99 animations, 40 of them backward perfect dodges, the window opens a fraction of a frame before a drop on
  the same frame, so the game replays the buffer against the level before that drop. here the window sees the drop
- a press's `afterAction` and its chain are ready at `Action.opensAt`, the first of its window, a drop to 0 and its end

# blocks
- `blocks` (blocks.ts) are the game's tags a press puts on its owner that refuse other presses, each its frames from
  the cast; a press one refuses waits it out (`opensTo()`), past the skill's end too, and a cut ends them:
  - `swap`, 不能切人: an Outro or a swap (`noSwapUntil`), the only thing that holds one back; wuwalab's `no_swap`,
    raised by the engine to a `timestop`'s end (capped at `endSkill`), which keeps a swap out of a Liberation
  - `morph`, a transform echo's morph tag (`docs/echoes.md` # transforms): everything but the swap, dodge and echo inputs and none
  - `arrival`, the same tag seen from the team: no swap-in or Intro into its owner before it (`transformUntil`). it is
    `morph` unless the echo gives the input back early; it refuses no press of its owner's
  - `input`, 输入硬直 (the common input check): Basic, Skill, Liberation, Echo and the Tune Break, held or not; a
    jump's take-off puts it on for 7 (6-6.24, its BreakPoint replaying the press at 7). Dodge, swap and jump pass
  - `dodge`, 不可闪避/禁止闪避: the dodge inputs; a successful dodge's (body.ts `noDodge`) runs 22-39 frames, past
    its end on most bodies
  - `tuneBreak`: the Tune Break alone. a Liberation's and an Intro's is their `endSkill` unless set: the game hides the
    button until the skill ends (`docs/engine.md` # the Tune Break button), its window and priority drops aside
- the dodge lockout (below) is a buff, not a block: it outlives the press

# jumps and the glide
- the plain jump is `castPosition: Position.Grounded`: the game has no second jump, and a jump pressed mid-air resolves to
  a kit's own `Input.Jump` press or to the glide, else to `NO_VALID_JUMP`
- the glide (`GLIDE`, every body's, on `Input.Jump`) needs mid-air, 11 stamina and `CAN_GLIDE`, which Jué grants its
  caster for 3s (the client's buff 280012003). it casts at 5 (`fly_priority`), so it cuts a basic and not a plunge, and
  holds nothing: any press ends it. gliding from a height with no such buff isn't modelled

# dodges and swaps
- dodge lockout, on the dodge definitions alone (dodge.ts): every grounded press on Dodge, a kit's own and a successful dodge included (Camellya's Blossom Mode dodge and Hiyuki's Iai Stance aside: no start buff 1101003012, and only the common dash, `GA_Role_Move_F_Net`/`_B_Net`, checks for it), `grants: DODGE_GRANTS` and `lacks: DODGE_LACKS` (the game's start buff 1101003012 and its 1s 1101003010); a mid-air dodge neither counts nor is held off. the first starts a hidden 0.5s window, and a second inside it gives `No Dash/Dodge` (1s)
- swap cooldown: leaving the field (a swap or an Outro) starts 60 real frames (they run through time stop) before a swap may bring that member back, else it throws (`TeamMember.swappedInto`); an Intro into them bypasses and clears it, and leaving during their own Intro starts none. An exit resolver that plays a plain `SWAP` hands over as a written SWAP does: the next member opens on their SWAPIN chain
- a member swapped out of a move stays on the field to its `fieldFrames` (its `endSkill` where it declares none), then
  fades for 18f (`DESPAWN_TIME`; `TeamMember.standsAt`). one who leaves with the move played out is gone at once, with no
  fade (`TeamMember.fades`, set by `leaveField`). another's motion stop holds the stay, and a transform's end, as it does
  their hits. an Outro with an animation is itself the move they stay for (Lynae, Phoebe, Qiuyuan, Sigrika), and ends the
  one before it, a transform and its `arrival` included; one with none leaves the move before it playing. performances run long (Lily's Into the Dream Cradle, Ciaccona's
  Liberation)
- swapping back into one still on the field casts no swap-in: the player takes over what is playing (`takeControl()`,
  run.ts). they keep their position and the press they follow, and the rotation's first press says what happens:
  - `CONTINUE` plays the rest of the move on field, as a press of its own (`Action.continuedFrom`): what is left of its
    frames, priority, blocks and hits, no cast effects. the next press cuts it by the rules below, and `.hit(n)` /
    `.commit(n)` count the whole move's bullets. it throws with no move left to play, and into one
    that ends as its owner comes back (`endsOnReturn`, Ciaccona's Liberation), where a CONTINUE chain is passed over
  - any other press is taken to be the right one to override it: it comes out `INPUT_PRECISION` after the swap (a hold,
    `HOLD_BUFFER` more) whatever the move's priority, on its own input and conditions. the move ends there, the hits it
    hadn't committed dropped; a state it held is the kit's to end (Ciaccona's Recital, Lily's Wake Up)
- only the swap cooldown and a transform (`docs/echoes.md` # transforms) refuse a swap. an Intro into a move still
  playing is no swap-in: it ends the move as it comes out, the hits it hadn't committed dropped. what isn't the move's own
  (a field, a coordinated attack, a summon) goes on

# cuts
- transitions: a rotation writes each press's intended `Timing` — `Implied` unwritten (last commit, into a swap
  too), `.commit(n)` (its nth commit) and `.hit(n)` (its nth damaging hit landing), each counted in frame order: 0 the
  last, unwritten, -1 the one before, 1 the first; `.insta()` (as soon as it can), which into a SWAP or an Outro with
  no animation lets no Tune Break out, so its bullets play on behind the swap. an n past the press's bullets throws
  `.noBreak()` (`BreakIntent.NoBreak`, after any timing: `X.hit(1).noBreak()`) lets no auto Tune Break out of the press,
  the break waiting for a later one (Shorekeeper's swap-in Stage 3, whose last forte hit must land after Illation). the
  engine finds the cut into the next written press as the fight plays, "valid at f" meaning that press comes out at frame
  f of this one (past its priority, transform and no-swap frames, its conditions met as the fight stands then).
  - `.commit(n, then)`, `.hit(n, then)` and `.insta(then)` name the press that follows, mostly a DODGE or JUMP
    (`BA3.commit(0, DODGE)`): it goes with its press, so each echo of a list carries its own or none
    (`HERON.insta(DODGE), FALLACY`). any press or group may follow, with a timing of its own, but not an Intro; a SWAP
    or Outro closes the chain as one written after it does (`X.insta(SWAP)`)
  - every press its owner makes off the rotation that splits and animates is watched (`TransitionWatch`), at its timing:
    it holds the field for as long as any timing could cut it, and each frame, everything due there played, records
    what the fight shows — the next press available, castable, mashing its input safe — then cuts on the first frame the
    timing's rules (`cutsAt()`) are met on frames already seen, with no look-ahead: buffs its own hits grant, gauges its
    hooks fill, all read as they really land. none by its horizon: it throws; the fight ending first ends the watch. it
    ends where it opens (its `afterAction`, the chain: # the window and the end), or at its cut where that is sooner. the next press is read as following the chain the cast left
    (`chainAs()`, a press that keeps it). a resolver written next is resolved again each frame (its form may change as
    the hits land). a cut drops the bullets not committed by its frame; `pressCut()` reads, on a press's end, whether
    its watch cut it short or it left on a swap
  - the watch reads ahead (`readAhead()`): the frames after the one it stands on that nothing can change — up to the
    next hit or end due, time stop boundary, buff running out, tick, or charge of the owner's coming back — are read
    off that frame, only the press's own priority/no-swap gate moving with the frame, and the clock strides to the
    first frame not read or to the cut found. it holds only because everything the watch asks reads the fight and
    never the clock: a press's conditions, a resolver (`resolve`), the enemy's `breakFor()`. one that read a timer
    (`elapsed()`, `leftOnTeam()`, `tickInEnemy()`) would be read once a stride, not once a frame. a tick fires on the
    step that reaches its frame, with the clock (`state.frame`) on that frame: what it grants runs from there
  - a DODGE or JUMP is a press like any other, watched at last commit (frame 0: cut `INPUT_PRECISION` on, or where
    the next press opens): its member's own valid there, else the plain one where they declare none; none valid,
    they can't dodge — it resolves to `NO_VALID_DODGE`/`NO_VALID_JUMP`, never castable ahead, refused where reached.
  - the Tune Break is a candidate press of the watch's own: each frame the enemy's `breakFor()` says whether it could
    come out (full bar and every gate of tunebreak.ts) and the press's priority and transform frames must let it
    out. tested first each frame by the press's timing (`cutsAt()`, precise only: a break is never buffered), it cuts there and plays as the next step comes
    up (`breakTaken()`): in a written plain DODGE's place, else ahead of the step — a swap or an Outro too, at any
    timing but an instant swap: the break cuts the press, so bullets it hadn't committed by then are dropped. this is the only way a break comes out: a press nothing watched lets none out, and
    one may land between an `ActionGroup`'s members. it needs the button up (`docs/engine.md` # the Tune Break button)
  - a press on `Input.Auto` plays itself as a buffered one would (# the window and the end), nothing else read, then hands over at its own timing like any press (last commit unwritten); any timing
    on the press before it but last commit throws
  - a press's own following press (`.commit(0, DODGE)`, ...) is a `MoveAfter`: it resolves to `SKIP` wherever its press is
    skipped (an echo not worn), so it goes with it in play and in every look-ahead; a bare DODGE/JUMP always plays.
    `everyOther()` takes none (its count moves on as reached). the look-ahead (`StepQueue.ahead()`) passes every
    written step resolving to `SKIP`
  - a Tune Break only comes out where what follows can still be cast: the press after it follows it (chain and stand),
    the first press after it that requires a position stands where the break leaves its owner (presses with no
    position requirement passed over, one that moves them ending the check), and ahead of a swap or Outro the break may
    not move them (the arrival takes their position)
  - nothing plans a visit ahead of play: an Outro or a swap never waits for the next visit's cooldowns (a press short
    of a charge waits it out inside that visit), only a kit's own hold (`holdBefore`, giving a `Wait`: Phrolova's Hecate); the arriving
    Intro is picked once the Outro handing to it is cast, its `holds` reading what that Outro queued (`queueOutro()`)
  - a swap (a written SWAP, an Outro with no animation, or any other `Timing.Background` cast; `swapsOut()`) cuts nothing
    (an Outro with an animation is no swap: it cuts the press before it, its uncommitted bullets dropped):
    the press plays on behind it, every hit landing, so it is solved over the hits still to come past the animation's
    end. a swap is never buffered: it is always precise, `INPUT_PRECISION` after its target or after it opens there
    (no-swap frames ending, an Outro's Concerto banked); a solved swap pays the swap: the SWAP after it waits nothing
    more. an unwritten press (`Timing.Implied`, resolved in `openWatch()`) plays at last commit into a swap too: a sooner
    swap lands its hits off field, past whatever it loses on swapping out (Jingran's Soul Raid lost 80% that way), so
    `X.instant(), Outro` is written where a kit means the early swap. the row records the
    timing it played at. a run of mainslot echoes takes one SWAP after it
  - a written instant stands even where the last commit or first hit is inside `INPUT_PRECISION`
  - available (`Action.available()`/`availableOn()`): every condition a press declares is met, and no press above it on
    its input (`inputPriority`) has its own met — it is what its input gives. two at one priority with theirs met
    (a charge ready) is a tie, which throws. castable at f: available there, and this press's priority, transform and
    no-swap frames let it out
  - not a held input: instant, hit and commit aim at 0 / the nth hit / the nth
    commit (the last by default) and take the first frame f from the target either way makes, searched past the animation's end
    (to the last hit still landing): precise, aimed at f - `INPUT_PRECISION` (from the target on), castable through
    every frame from the aim to f (instant's aim at frame 0 need only be available); buffered (never a swap) only on the
    frame the game replays it (# the window and the end), and only where it was shut on
    the frame before the press's last commit — a press open there would come out as it is pressed, so it can't be buffered (Suoming's
    Basic 1 into Skill, open throughout: precise) — or, past the skill's end,
    castable at f after `INPUT_PRECISION` frames it wasn't (a held input begun early likewise waits for the
    end), its input giving no other press through them that would
    come out (a charge ready and let out by this press's priority, transform and no-swap frames: a mash into one
    on its cooldown is safe). none by its horizon: it throws
  - a held input never reads what its tap would give: pressed `INPUT_PRECISION + HOLD_BUFFER` (22) before it comes
    out, from that long before the target on (target 100: pressed at 78, out at 100 where castable, else the first
    castable frame after), and never sooner than `INPUT_PRECISION` before this press's cast where this press is on
    the same button (Basic into a held Basic: out at 12 at the soonest), else never before its cast (Basic into a
    held Skill, a Jump, Dodge or echo into any hold: out at 22 at the soonest) (`holdFrom()`); castable on any of the
    `INPUT_PRECISION` frames before it would come out, a hold begun early fires early,
    so it is precise: out at the target + `INPUT_PRECISION` at the soonest (target 100, castable from 90: out at 110)
  - each throws where it cuts later than another timing aims: an instant, or an earlier commit or hit, at or past
    the last commit (use `.commit()`; a hit that itself lands there is meant), instant past the first hit where a hit is allowed (use `.hit(1)`)
  - the row's tag box reads the cut (`cutAt`) and the next press's input alone: none where it played out; red at or
    inside `INPUT_PRECISION`, yellow short of the last commit, blue past it; DODGE/JUMP/SWAP/BREAK for a next press on
    Dodge (or Successful Dodge), Jump, Outro or the Tune Break, else CANCEL; `@ Nf`, its note the timing it was written at

# the swap
- a written SWAP: no frames, no cast, a dimmed row, read as `Swap - Grounded` / `Swap - Mid-air` for where the one
  swapped in will stand. after a watched swap it pays nothing more (that press's own delay is the handoff); else it
  waits out `INPUT_PRECISION` on a `Wait … for Swap` row first. it closes its chain or section, never right before an
  Outro. the cast of a SWAP or of an Outro is the only thing that takes a resonator off the field (lost on swap, the
  field handed on); the press before it plays on behind the swap to its own end — until its owner presses again, which
  ends it there. an Outro otherwise hands over with no delay at all (a test overrides any delay with `setDelays()`
  before the kits load)
