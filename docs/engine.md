# engine
How a press plays: cuts, hold and mash, priority, echo casts, hooks and timers — read before writing
hooks, cuts or anything timing-sensitive.

# fight length
a fight plays 4 rotations round the team (`FIGHT_ROTATIONS`: the opener and loops 1-3) and ends on the
last one's Outro or swap; nothing landing past it counts. DPR is the average of the 4, and what the solver
ranks by; DPS is every hit of the fight over its game time. `runRotations()` still takes a game-frame
`limit` (`State.fightEnd`), which nothing passes now

# cast and hit
every press is a cast plus its `bullets` — each `{ hitFrame, commitFrame?, mv, energy, concerto, offtune,
forteN, element?, type?, subtype?, updateDebuffs?, hitGlobal? }`, landing at its `hitFrame` — plus an end
where the press runs out. a bullet's `commitFrame` (default `hitFrame`) is where it is guaranteed: a cut
after it can't stop it. the action itself has no element/type/subtype: a def's own are only what its
bullets share. no `bullets` = a cast alone that deals as nothing. an action has no `mv` of its own:
every motion value is a bullet's
- transitions: a rotation writes each press's intended `Timing` — `Implied` unwritten (last commit, into a swap
  too), `.commit(n)` (its nth commit, counted in frame order; 0 the last, -1 the one before; its last unwritten), `.instant()`, `.instaSwap()` (instant into a SWAP or an Outro with no animation, no Tune
  Break ahead of it so its bullets play on behind the swap; before anything else it throws, an Outro with an animation
  included), `.hit(n)` (its nth hit, frame order; 0 the last, -1 the one before; its first unwritten; `hitDash(n)`/`hitJump(n)` alike), `.timed(n)`; an
  n past the press's bullets throws; `.dash()`, `.instantDash()`, ... for the press then a DASH or JUMP — and any DASH/JUMP/SWAP itself.
  `.noBreak()` (`BreakIntent.NoBreak`, after any timing: `X.hit().noBreak()`) lets no auto Tune Break out of the press,
  the break waiting for a later one (Shorekeeper's swap-in Stage 3, whose last forte hit must land after Illation). the
  engine finds the cut into the next written press as the fight plays, "valid at f" meaning that press comes out at frame
  f of this one (past its priority, transform and no-swap frames, its conditions met as the fight stands then).
  `INPUT_PRECISION` (10), `HOLD_BUFFER` (12)
  - every press its owner makes off the rotation that splits and animates is watched (`TransitionWatch`), at its timing:
    it holds the field for as long as any timing could cut it, and each frame, everything due there played, records
    what the fight shows — the next press available, castable, mashing its input safe — then cuts on the first frame the
    timing's rules (`cutsAt()`) are met on frames already seen, with no look-ahead: buffs its own hits grant, gauges its
    hooks fill, all read as they really land. none by its horizon: it throws; the fight ending first ends the watch. it
    ends where its animation runs out (its `afterAction`, the chain), or at its cut where that is sooner: from its last
    frame on, nothing it holds keeps the next press out. the next press is read as following the chain the cast left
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
  - a DASH or JUMP is a press like any other, watched at last commit (frame 0: cut `INPUT_PRECISION` on, or where
    the next press opens): its member's own valid there, else the plain one where they declare none; none valid,
    they can't dash — it resolves to `NO_VALID_DASH`/`NO_VALID_JUMP`, never castable ahead, refused where reached.
  - the Tune Break is a candidate press of the watch's own: each frame the enemy's `breakFor()` says whether it could
    come out (full bar and every gate of tunebreak.ts) and the press's priority and transform frames must let it
    out. tested first each frame by the press's timing (`cutsAt()`, precise only: a break is never buffered), it cuts there and plays as the next step comes
    up (`breakTaken()`): in a written plain DASH's place, else ahead of the step — a swap or an Outro too, at any
    timing: the break cuts the press, so bullets it hadn't committed by then are dropped. this is the only way a break comes out: a press nothing watched lets none out, and
    one may land between an `ActionGroup`'s members. it needs the break available: a damaging hit, anyone's, landing
    on a bar already full (the one filling it doesn't count), from that hit's frame until an Intro input's cast, a
    transform's or the first frame of any time stop (the break's own too) clears it
  - a press on `Input.Auto` (no button: Brant's flips) plays itself the frame the press before it finishes its
    animation, nothing else read, then hands over at its own timing like any press (last commit unwritten); any timing
    on the press before it but last commit throws
  - a press's own move (`.dash()`, `.instantDash()`, ...) is a `MoveAfter`: it resolves to `SKIP` wherever its press is
    skipped (an echo not worn), so it goes with it in play and in every look-ahead; a bare DASH/JUMP always plays.
    `everyOther()` takes no move (its count moves on as reached). the look-ahead (`StepQueue.ahead()`) passes every
    written step resolving to `SKIP`
  - a Tune Break only comes out where what follows can still be cast: the press after it follows it (chain and stand),
    the first press after it that requires a position stands where the break leaves its owner (presses with no
    position requirement passed over, one that moves them ending the check), and ahead of a swap or Outro the break may
    not move them (the arrival takes their position)
  - nothing plans a visit ahead of play: an Outro or a swap never waits for the next visit's cooldowns (a press short
    of a charge waits it out inside that visit), only a kit's own hold (`holdBefore`, Phrolova's Hecate); the arriving
    Intro is picked once the Outro handing to it is cast, its `holds` reading what that Outro queued (`queueOutro()`)
  - a swap (a written SWAP, an Outro with no animation, or any `Timing.Background` cast; `swapsOut()`) cuts nothing:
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
  - not a held input: timed n must be castable at n. instant, hit and commit aim at 0 / the nth hit / the nth
    commit (the last by default) and take the first frame f from the target either way makes, searched past the animation's end
    (to the last hit still landing): precise, aimed at f - `INPUT_PRECISION` (from the target on), castable through
    every frame from the aim to f (instant's aim at frame 0 need only be available); buffered (never a swap) only from
    the animation's end on — a buffer never cuts early, a priority drop before the end is a precise input's alone
    (Lynae's Liberation drops at 238, a buffered echo still comes out at 240): at the end only where it was shut on
    the frame before the press's last commit — a press open there would come out as it is pressed, so it can't be buffered (Suoming's
    Basic 1 into Skill, open throughout: precise); a buffer coming out sooner than the end would change this — past
    it castable at f after `INPUT_PRECISION` frames it wasn't (a held input begun early likewise waits for the
    end), its input giving no other press through them that would
    come out (a charge ready and let out by this press's priority, transform and no-swap frames: a mash into one
    on its cooldown is safe). none by its horizon: it throws
  - a held input never reads what its tap would give: pressed `INPUT_PRECISION + HOLD_BUFFER` (22) before it comes
    out, from that long before the target on (target 100: pressed at 78, out at 100 where castable, else the first
    castable frame after), and never sooner than `INPUT_PRECISION` before this press's cast where this press is on
    the same button (Basic into a held Basic: out at 12 at the soonest), else never before its cast (Basic into a
    held Skill, a Jump, Dash or echo into any hold: out at 22 at the soonest) (`holdFrom()`); castable on any of the
    `INPUT_PRECISION` frames before it would come out, a hold begun early fires early,
    so it is precise: out at the target + `INPUT_PRECISION` at the soonest (target 100, castable from 90: out at 110);
    timed n must be castable at n, n at least that soonest frame
  - each throws where it cuts later than another timing aims: a hit, an earlier commit or instant at or past the
    last commit (use `.commit()`), instant past the first hit where a hit is allowed (use `.hit()`)
  - the row's tag box reads the cut (`cutAt`) and the next press's input alone: none where it played out; red at or
    inside `INPUT_PRECISION`, yellow short of the last commit, blue past it; DASH/JUMP/SWAP/BREAK for a next press on
    Dash (or Successful Dodge), Jump, Outro or the Tune Break, else CANCEL; `@ Nf`, its note the timing it was written at
- a written SWAP: no frames, no cast, a dimmed row, read as `Swap - Grounded` / `Swap - Mid-air` for where the one
  swapped in will stand. after a watched swap it pays nothing more (that press's own delay is the handoff); else it
  waits out `INPUT_PRECISION` on a `Wait … for Swap` row first. it closes its chain or section, never right before an
  Outro. the cast of a SWAP or of an Outro is the only thing that takes a resonator off the field (lost on swap, the
  field handed on); the press before it plays on behind the swap to its own end — until its owner presses again, which
  ends it there. an Outro otherwise hands over with no delay at all (a test overrides any delay with `setDelays()`
  before the kits load)
- every action has an input; one that names none is `Input.Background`. off field: an `Input.Background` press with a
  cast or a bullet plays beside the fight (a wait has neither), and so does the swap. a press's `timing` (a `Timing`,
  never null) is the rotation's written one, else set by its constructor: `Resolver` on a resolver (never cast; `run()`
  resolves until a press comes out), `Implied` on an ordinary press, and off its input alone, which nothing else can
  set: `Input.Background` (with a cast or a bullet: no wait, marker or resolver) and an Outro with no animation are
  `Timing.Background`. `Input.Auto` is a press nobody presses that brings
  its owner onto the field or plays on it (Brant's flips, Lupa's Set the Arena Ablaze, Hecate's own attacks), written
  in the rotation or queued; it takes a timing like any press (`Implied` unwritten, a written one standing). only
  those two kinds may be queued (`queue()` and the rest throw for anything else; the Tune Break is the engine's); a
  written timing (`.instant()`, ...) on a background press throws. an
  Auto press's cast, like a background one's, takes none of the clock (`castsInstantly`); the log dims both kinds' rows
- a transform echo casts and holds at 5 (wuwalab's `skill_priority`) with `transformFrames` over its whole animation: inside them a press on the swap input (a SWAP, an Outro), a Dodge input or no input (`Input.Background`) is free — every other input waits them out, an Intro and a swap-in included (`transformFor()`). it holds its owner through them: a swap-in or Intro into them before then throws (`Slot.arrive`); their own next press ends it
- dodge lockout, on the dodge definitions alone (dodge.ts): every press on Dodge, ground or air, a kit's own and a successful dodge included, `grants: DODGE_GRANTS` and `lacks: DODGE_LACKS`. the first starts a hidden 0.5s window, and a second inside it gives `No Dash/Dodge` (1s, no dash of any kind)
- swap cooldown: leaving the field (a swap or an Outro) starts 60 real frames (they run through time stop) before a swap may bring that member back, else it throws (`TeamMember.swappedInto`); an Intro into them bypasses and clears it, and leaving during their own Intro starts none. An exit resolver that plays a plain `SWAP` hands over as a written SWAP does: the next member opens on their SWAPIN chain
- priority: a press's `animPriority` (`{ 0: 5, 10: 2 }`, frame -> tier) is what it holds while it
  plays, its `castPriority` what it cuts in at; one press cuts another only with a `castPriority`
  above the other's `animPriority` at the frame it comes out (`freeForNext()`, read by the watch every frame; nothing
  holds past the animation's end), into an Outro past the press's `noSwapFrames` too, and every press beats the floor
  of 0, so a press cast at 0 (or declaring none) throws — a cast-less one with hits included; what the engine queues
  aside, and a wait, never does. a DASH or JUMP is weighed like any press (the plain dodge casts at 6, the jump at 8,
  both holding 9, the jump 6 frames long; after any `cast: Cast.Echo` press, never a subcast, the dodge is
  `Dodge - Out of echo`, casting at 14). a press on no input (`Input.Background`) is weighed by no priority, and nor is
  the swap input (SWAP, every Outro): only the press's `noSwapFrames` hold it off (`cutIn` null). a press with a
  `timestop` has its `noSwapFrames` run at least to the stop's end, capped at its `animFrames`, which is what keeps a
  swap out of a Liberation. an Outro with animation frames is cut into like any press, at its own `castPriority`
- echo casts: a summon (`Timing.Summon`, set by its definition) is cast where the press before it is cut into the press past it (that cut is
  watched into that press), playing its own animation out (8 frames), the press past it cast as it ends, never
  checked again for the summon's frames; it takes no timing (written
  bare, a timing throws) and wants no dash after it; a transform ("Transform into ...") at 5, holding 13; a
  pseudo-transform (wuwalab's `semi_transform`: Bell-Borne Geochelone, Mech Abomination, Chisa's
  Threnodian - Leviathan, Thousand-Puppet Pavilion) at 5, holding 4; the class follows wuwalab's `type`. an echo's cast is a `SummonEcho` (8 frames), `TransformEcho` (60) or
  `PseudoTransformEcho` (8) from `src/echoes/echo.ts`, which fills in its cast, frames and
  priorities; its def only overrides what differs. the cast takes the echo's own name (`FALLACY`), its Mainslot the same with `_MAINSLOT` (`FALLACY_MAINSLOT`). it names its `mainslot:` (the Mainslot names no
  action) and is a resolver: it plays only while that mainslot is worn, skipped with its timing and its own move
  (`.dash()`) otherwise. there is no ECHO marker — a rotation writes one cast per mainslot the character may wear,
  side by side, each timed its own way (`HERON, FALLACY, Outro`: the one worn goes instant into the Outro). echo frames are wuwalab's (`/api/app/echoes/<slug>`); a transform's
  hits commit at wuwalab's own `commit_frame`, which already lands ahead of the hit (the transform staying on
  field to finish its attack), so its def lists that `commitFrame` (left out where it is the hit's).
  wuwalab's `airCastable: false` = `castPosition: Position.Grounded`. a multi-stage echo (wuwalab's
  "X 1", "X 2", ...) is an action a stage, all on one mainslot, each chaining off the last (`after(X_1.press)`),
  the cooldown on the first; a rotation writes as many stages as it presses.
- an Intro's `qteFrames` (default 0, Intros only, wuwalab's `qte_tag_frame`) is where the Outro's own
  buffs land (`queueQTE`), their durations starting there. every other handoff — a sonata's, an echo's,
  a sequence's or inherent's riding the outro, a marker — is `queueOutro`, landing as the Intro is cast
- every hook runs on one side of the press: the cast, a hit, or the end. `currentCast()` is the press
  (its name, node, `castX`) in any of the three; `currentHit()` is the bullet landing (its own `mv`,
  `forteN`, `index`, ...) and only in a hit's hooks — it throws on a cast or at the end. an action
  has no combined `forteN`/`energy`/`concerto`/`offtune`: read the cast's `castX` or the hit's own
- cast: `updateGlobal` (every slot's gear), then `updateBuffs` and plain `grants`. `casting()` grants,
  stance switches, spends on cast, Outro handoffs (`queueQTE` for the Outro's own buffs, `queueOutro`
  for the rest — an Outro's bullets land after the next Intro), `respondToUnison`. a cast has no type: never ask `isType()`/`onType` there. a press with no
  `bullets` is a cast alone: none of the hit's hooks run for it, so what it does (a heal marker, a
  gain) goes in its cast hooks, and a status it lays goes on a bullet that deals nothing
  (`{ hitFrame: 0, element: null, type: null, subtype: null, updateDebuffs }`)
- what a hook adds to a gauge beyond the press's declared `castX`/bullet gains goes through
  `addGain({ energy, concerto, forteN, offtune, directOfftune })` — from a cast hook it banks with the
  cast, from a hit's own hooks ahead of its damage (`updateDebuffs`, `hitGlobal`) with that hit, and
  from anywhere else (a buff's `tick`, `afterAction`) straight onto the bars where it is made — flat,
  in no row's hover ("4 Energy a second for 5s" is a 60f tick calling `addGain`). there is
  no gauge stat: a stat hook never adds to a gauge (the engine throws)
- what `addGain()` adds is flat — not scaled by ER or the Energy Regen Multiplier and not shared with
  the team; only a bullet's own energy is both. its `offtune` is built like a hit's own (Off-Tune
  Buildup Rate and its multiplier), so only a hit's own hooks may add it (a cast hook throws); its
  `directOfftune` lands on the bar as it is
- every hit: the action's own and the hit's own `updateDebuffs`, every held Gear's, then the same for
  `hitGlobal`, the grants reading inflictions (`onInflict`/`onApplied`/`inflicting(...)`), the stat
  phases, then `afterHit` and the `onHit` grants after the hit's damage. all of it runs on every hit:
  what a press does once (a status it lays, a heal marker, a queued follow-up) goes on the hit that
  does it (`bullets: [{ hitFrame, ..., updateDebuffs }]`) — a held Gear's effect on one action goes there too,
  reading the Gear (`isHeld(S3)`), rather than the Gear asking `runningAction(X)` on every hit
- end: `afterAction`, where the press stops — a watched one at its cut, ahead of any committed bullet still to
  land; one left on a swap at its animation's end (or its owner's next press);
  an uncut one past its last bullet. state the press ends (a stance, a window it closes) goes here, and
  a hit landing behind it no longer finds it. `runningAction(X)` stays true on every bullet of X
- stats pay into hits only: a cast runs no stat hook, so what it banks (`castEnergy`, `castOfftune`, a
  cast hook's `addGain()`) is flat — not scaled by ER, the Energy Regen Multiplier or Buildup Rate, and
  `castEnergy` not shared with the team. the stat hooks (`applyStats`, `convertStats`, `lateConvertStats`,
  `constantStats`) only write stats: no buff, debuff, gauge, queue, gain or `lostOnSwap()` changes
  there (the engine throws). a buff the press consumes pays in applyStats and is revoked by the hit
  that pays it last — a guarded `afterHit` on `lastHit()`, which a cut ahead of it still lands (Denia's
  Dark Core); `afterAction` only where the press has no bullets. nothing is split across a press's hits: each hit has its own resource values and a
  stat hook's adds pay on every hit in full. a gain the press makes once on cast ("+30 Concerto on
  cast") is `addGain()` from a cast hook; a gain one hit makes, gated on gear (a sequence's "+30
  Substance when it hits"), is that gear's `updateDebuffs` calling `addGain()` on that bullet alone
  (`runningBullet(X, k)`), so it pays once and is sourced to the gear. a hook re-adding a hit's own
  gain reads `currentHit()`
- a gauge a cast converts ("consumes every crystal") is spent in `updateBuffs`, off what the cast
  found — a stat hook re-reads it on every hit
- two timers: the real timer (`State.real`) runs every animation, bullet and queued hit, time stop
  or not; the game timer (`State.frame`) is it less every frozen frame, and is what buffs, cooldowns,
  tick clocks (Denia's Erosion Field pulls, Maestro's note timer) and the table run on. a press's time
  stop freezes the game timer from its start for its whole length, what outlasts the animation
  included (banked: the presses after it play inside it), and a new time stop cuts off whatever of
  an earlier one is still to run. never subtract time stop by hand — `gameOf()`/`realOf()` convert
- a duration is a window: granted on game frame 0 for 100 frames, a buff stands for 0-99 and is gone on 100 for
  every press, bullet, end and other clock landing there; only its own tick due on 100 still fires
- off-field time: a press's motion stop holds only what animates off field — every inactive
  resonator's queued hits, a swapped-out press playing on, and a field's clock (a Gear with `field`,
  `skipMotionStop` always) — on the real timer, for as long as it lasts, a new motion stop cutting off
  the rest of the old the same way. a buff's own clock (a regen, a drain, a status, a stack timer)
  never pauses: it runs on the game timer like its duration. a cooldown's wait runs on the game timer; an animation hold (Hecate) on the
  real one. a queued event (`queueEvent()`, the auto Tune Break) waits for the press playing to end, and
  the Tune Break never comes out while a time stop stands; one still to come doesn't hold it
- the row sums its hits' damage/mv/gauges and shows the last hit's stats; `applied()` and friends
  see only the part being run
