# engine
How a press plays: the fight length, a press's cast and bullets, the hooks on its cast, hits and end, how gauges
and stats are paid, and the timers. How one press gives way to the next is `docs/transitions.md`.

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

# sides of a press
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
- a press's `cast` is the game's skill cast: an Intro, a Liberation or a successful dodge banks its cast's shared
  Concerto ahead of `updateBuffs` (`docs/resonators.md` # concerto)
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

# gains and stats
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

# stamina
one bar for the whole team (`State.stamina`, stamina.ts), as in the game; no row or log shows it. the numbers are the
beta 4.0.3 client's (`db_FormationProperty`, `RoleStrengthComponent`, `BaseSkillComponent`), in its own units
- 14000 at most and at the fight's start, 2400 back a second, on the game timer
- a press's `castStamina` is paid as it is cast. a cost needs only 2 on the bar and spends what is there, down to 0
- a costed press lets nothing regenerate while it plays, up to 1s; emptying the bar stops it for 2s. both sit on the
  member, so leaving the field lifts them
- `staminaRate` (a second) takes the regen's place from its press to the member's next one: 0 on a jump (the fall
  regenerates nothing), -300 on the glide, a held heavy's drain. a hook reads `stamina()` and moves it with
  `addStamina()`
- a dodge costs its dash's 2000 and a successful one gives nothing back
- the watch reads ahead (`docs/transitions.md` # cuts) only while the bar stands at `STAMINA_TO_GLIDE` or over and isn't
  draining, since below that a condition turns with time alone: no `minStamina` may ask for more than that

# handoffs
- an Intro's `qteFrames` (default 0, Intros only, wuwalab's `qte_tag_frame`) is where the Outro's own
  buffs land (`queueQTE`), their durations starting there; `queueQTE(buff, true)` lands one on the whole team
  (Hiyuki's). every other handoff — a sonata's, an echo's,
  a sequence's or inherent's riding the outro, a marker — is `queueOutro`, landing as the Intro is cast

# timers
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
