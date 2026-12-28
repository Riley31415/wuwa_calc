# engine
How a press plays: the fight length, a press's cast and bullets, the hooks on its cast, hits and end, how gauges
and stats are paid, and the timers. How one press gives way to the next is `docs/transitions.md`. The names are those of
`engine/src/engine/`; a rule marked off there is listed in `docs/rust.md` # what is switched off.

# fight length
a fight plays 4 rotations round the team (`SECTIONS` in `solve/team.rs`: the opener and loops 1-3) and ends on the
last one's Outro or swap; nothing landing past it counts. DPS is every hit of the fight over its game time, DPR the
average of the 4. how the solver ranks by them: `docs/rotations.md` # several rotations on one loadout

# cast and hit
every press is a cast plus its `bullets`, plus an end where the press runs out. a `Bullet` has `at` (the frame it lands on),
`commit`, `mv`, `gives` (`&[(Energy, 50.0), (Forte1, 40.0)]`), `element`, `kind`, `subtype` and hooks of its own. its `commit`
(the frame it lands on, unwritten) is where it is guaranteed: a cut after it can't stop it. an `Action`'s own `element`,
`kind` and `subtype` are only what its bullets share. no bullets = a cast alone that deals as nothing. an action has no
motion value of its own: every one is a bullet's. most bullets come from the game's data (`docs/resonators.md` # generated
frames)

- every press is worked out once from its `Action` (`Press`, `Action::press()`): the data, the kit's words over it, the
  cast's defaults. it is the same in every fight
- a wait is a step of its own, with its length and reason (`Wait`, `Reason`). a kit's own press that waits declares
  `waits: Some(|f| Wait::real(frames, Reason::Named("...")))`
- "each different echo once" is `f.first_echo(&RECORD)`: whether the running echo is new to that record, which the holder
  keeps while they hold the buff

# sides of a press
- every hook runs on one side of the press: the cast, a hit, or the end (`f.part`). `f.press` is the press in any of the
  three; `f.hit()` is the bullet landing (its `mv` and `gives`), there only in a hit's hooks
- what a gear does on each side is data where it can be (`docs/resonators.md` # buffs), else a function beside it. where
  both are written the function runs first:

| side | data | function | runs |
| --- | --- | --- | --- |
| start of combat | `at_start` | `on_start` | once, as it is worn |
| cast, everybody's gear | | `every_cast` | first, on or off field |
| cast | `at_cast`, then `grants` | `on_cast` | the press's own, then what the caster, the team and the enemy hold |
| hit | `at_hit` | `on_hit` | the press's own and the bullet's, then what those three hold |
| hit, everybody's gear | | `every_hit` | after those |
| hit, once it has put up all it does | `grants` that ask what was inflicted | | after those |
| past the damage | `after_hit` | `on_dealt` | on a hit that has a motion value |
| end | `at_end`, then `lost_after` | `on_end` | where the press stops |

- cast: stance switches, spends on cast, Outro handoffs (# handoffs), `respond_to_unison`. a cast has no type: never ask
  `is_type()` or `Trigger::Type` there. a press with no bullets is a cast alone: none of the hit's hooks run for it, so what
  it does (a heal marker, a gain) goes on its cast, and a status it lays on a bullet that deals nothing
  (`Bullet { at: At::Frame(0), element: NONE, kind: NONE, subtype: NONE, at_hit: ..., ..BULLET }`)
- an Outro's bullets land after the next Intro
- what a hook adds to a gauge beyond the press's `casts` and its bullets' `gives` is a `Change`'s `gains`, or `f.gain(&[...])`.
  on a cast it banks with the cast, on a hit ahead of its damage with that hit, and from anywhere else (a tick, `on_dealt`,
  `on_end`) straight onto the bars. it is flat: not scaled by ER or the Energy Regen Multiplier, and not shared with the
  team; only a bullet's own Energy is both ("4 Energy a second for 5s" is a 60f tick that gains 400)
- `Offtune` is built like a hit's own (Off-Tune Buildup Rate and its multiplier), so only a hit's hooks may gain it:
  elsewhere it adds nothing. `DirectOfftune` lands on the bar as it is
- a press's `cast` is the game's skill cast: an Intro, a Liberation or a perfect dodge banks its cast's shared
  Concerto ahead of its hooks (`docs/resonators.md` # concerto)
- all of a hit's side runs on every hit: what a press does once (a status it lays, a heal marker, a queued follow-up) goes on
  the bullet that does it (`Bullet { at: At::Hit(2), at_hit: ..., ..BULLET }`). a held gear's effect on one action goes there
  too, reading the gear (`when: Trigger::Held(&S3)`), rather than the gear asking `Trigger::Action(&[&X])` on every hit
- a hit's damage reads every buff, debuff and status at the stacks held before the hit: its stats are worked out ahead of
  all its hooks (`evaluate()`), so what they put up doesn't pay yet, and what they spend or revoke still does. so it is in the
  client:
  - the damage request goes out first (`CharacterHitComponent.OnHit`), then the bullet's buffs on hit
    (`BulletCollisionSystem`, `SendGeIdToAttacker`/`SendGeIdToVictim`); what listens for a hit, a status or a shield after
  - what a hit spends is on that same list: Xuanling's Havoc Bane -1 (1610006002), Cartethyia's Aero Erosion -1
    (1409303002), Aero Rover's conversion (1406201001). where a second bullet does it (161005203, Taoqi's 1601004010) the
    montage fires it right behind the damaging one. no role bullet removes anything from its on-enter list
  - a stat row that uses itself up (`ExtraEffectRemoveStackNum`) is counted, then removed (`BuffEffect.PostExecuted`), and
    the client leaves that to the server (`SnapModifyBuffEffect.CheckAuthority` is false)
  - the server's own order is not visible: `docs/kits.md` # gaps
- a buff that turns its holder's hits into another type says so as data (`retypes`), read before the hit's stats
- end: where the press stops. a watched one stops at its cut, ahead of any committed bullet still to
  land; one left on a swap at its animation's end (or its owner's next press); an uncut one past its last bullet. state the
  press ends (a stance, a window it closes) goes here, and a hit landing behind it no longer finds it. `f.runs(&X)` stays
  true on every bullet of X, and `f.press_cut()` says whether the watch cut it short

# gains and stats
- stats pay into hits only. what a cast banks (`casts`, a cast hook's gain) is flat
- a buff the press consumes pays in its `stats` and is revoked by the hit that pays it last: `on_dealt`, guarded by
  `f.last_hit()`, which a cut ahead of it still lands (Denia's Dark Core); `on_end` only where the press has no bullets.
  nothing is split across a press's hits: each has its own values, and a stat pays on every hit in full
- a gain the press makes once on cast ("+30 Concerto on cast") is on its cast. one that a single hit makes, gated on gear (a
  sequence's "+30 Substance when it hits"), is that gear's `at_hit`, `when: Trigger::Bullet(&X, k)` (0 the first, -1 the
  last), so it pays once and is sourced to the gear
- a hook that writes stats (`apply`) reads the fight and changes nothing in it. it adds to a `Payment`, which can't be read:
  what paid the hit before it differs between a fight, a shared one and a trace
- a stat that turns into another is a `Convert` on the gear, never a hook: `from`, `over` a threshold, `per` for every `step`,
  at `most`, `to`. one that reads what the others gave is `late`. a base stat (`BaseHp`) stands for its bonus and flat too
- a gauge a cast converts ("consumes every crystal") is spent in `on_cast`, off what the cast found: a stat is read on every
  hit

# stamina
off (`rules::STAMINA`). a kit still writes it: nothing reads it until the switch is on.

one bar for the whole team (`stamina.rs`), as in the game; no row or log shows it. the numbers are the
client's, in its own units, and its rules are in wuwa_extract's `docs/skills.md` # Stamina
- 14000 at most and at the fight's start, 2400 back a second, on the game timer
- a press's cost is `(Stamina, -n)` in its `casts`, paid as it is cast. a cost needs only 2 on the bar and spends what is
  there, down to 0
- a costed press lets nothing regenerate while it plays, up to 1s; emptying the bar stops it for 2s. both sit on the
  member, so leaving the field lifts them
- `stamina_rate` is spans (`Rate`: `from`, `to`, `per_second`) that take the regen's place, by the press's own frames: 0 where
  the press stops it (`NO_REGEN` for as long as it plays), below 0 for a drain. `midair` keeps a span to a press that leaves
  the member in mid-air. where several are on, the lowest counts
- `stamina_gains` is `(frame, amount)` gains and spends after the cast. their next press ends both lists, as it ends the
  buffs behind them. a hook moves the bar with `f.add_stamina()`
- mid-air regenerates like the ground: only a kit's own presses stop it there
- a dodge costs 2000 and a successful one gives nothing back
- the watch reads ahead (`docs/transitions.md` # cuts) only while the bar stands at `STAMINA_TO_GLIDE` or over and isn't
  draining, since below that a condition turns with time alone: no press may need more than that

# handoffs
- an Intro's `qte_frames` (0 where the data has none, wuwalab's `qte_tag_frame`) is where the Outro's own
  buffs land (`gives: &[qte(&X)]`), their durations starting there; `qte_team(&X)` lands one on the whole team
  (Hiyuki's). every other handoff (a sonata's, an echo's, a sequence's or inherent's riding the outro, a marker) is
  `next(&X)`, landing as the Intro is cast
- a buff held through its holder's visit and on until the next one's first press past their Intro is `..HANDOFF`

# timers
- two timers: the real timer (`f.clock.real`) runs every animation, bullet and queued hit, time stop
  or not; the game timer (`f.clock.game`) is it less every frozen frame, and is what buffs, cooldowns,
  tick clocks (Denia's Erosion Field pulls, Maestro's note timer) and the table run on. a press's time
  stop freezes the game timer from its start for its whole length, what outlasts the animation
  included (banked: the presses after it play inside it), and a new time stop cuts off whatever of
  an earlier one is still to run. never subtract time stop by hand: `game_of()` and `real_of()` convert
- a duration is a window: granted on game frame 0 for 100 frames, a buff stands for 0-99 and is gone on 100 for
  every press, bullet, end and other clock landing there; only its own tick due on 100 still fires. `Duration::Frames(0)`
  is for good, `Duration::By` a length that depends on the stacks or the fight
- how a stacked buff runs out is its own, and its row says it (`StackExpirationRemoveNumber`, read by
  `BaseBuffComponent.RemoveBuffWhenTimeout`): 0, stored on most, drops every stack, what a buff does here; a row without the
  field has 1, and loses one stack as the rest start their whole time again: `expires_by: 1`
- giving a buff again starts its time again, unless its row's `StackDurationRefreshPolicy` is 1: then its `Duration::By`
  returns what is `left` (Cartethyia S1)
- a buff's tick clock is read with `f.progress(&held)`, the frames since it last ticked: what is held only says since when,
  as nothing moves it on from frame to frame. a tick's own hooks find every clock where the stride it came in ends
- how long an `Every::By` tick takes can turn on what else is held. so while one is held (`phase::UNEVEN`), the clock stops
  on every frame something runs out
- a `Tick` first fires a whole `every` after its buff lands, or `first` frames after where the game runs the period on
  application (Aero Erosion, `BExecutePeriodicEffectOnApplication`). a refresh never restarts it, as the statuses' rows have
  it (`StackPeriodResetPolicy` 1). the game's default, 0, does restart it: such a buff is taken and given again (Jué's
  thunder, Mornye's and Baizhi's heals). a buff that plays something every so often and spends a stack each time is
  `coordinated(...)`
- an attack that answers damage does so at most once a second (`CDTime` 1 of its passive, `once_a_second` in
  `resonators/shared.rs`), and its clocks are buffs', so no motion stop holds them. it is one of two:
  - a repeating one (Zhezhi's spirits, Cantarella's Diffusion, Hsin's Edict, Suoming's Blight Rain) is two buffs: the
    charges, and the 3s one that whoever is on field puts up by dealing damage, an Echo's aside. it attacks 0.02s in, then
    every second for a charge each; an answer renews its 3s and never its rhythm (`answering`, `answer_field`)
    Lucielle's Moby Jr. is one too, every 4s for 10s. a shot due while Lucielle is on field is skipped and costs no charge,
    the rhythm running on (buff 1513406004, whose `PeriodicInhibitionPolicy` is None: `ActiveBuffInternal.PeriodCallback`)
  - a mark attacks once for each answer, whoever hits the target, on field or off. Yinlin's (`GlobalDamageTrigger`
    1302101064) answers any damage, Verina's (`AddBulletTrigger`, buff 1503031001) all but a status's: what a buff deals
    fires no `ForAfterDamageAsVictim` (`BaseDamageComponent.ExecPostDamageExtraEffect`)
- `barred_by` keeps a debuff off the enemy while another stands: nothing lands and nothing counts as applied (Glacio Chafe
  on a target it froze)
- off-field time: a press's motion stop holds only what animates off field (every inactive
  resonator's queued hits, a swapped-out press playing on, and a field's clock: a tick with `field`, `.in_field()`)
  on the real timer, for as long as it lasts, a new motion stop cutting off
  the rest of the old the same way. a buff's own clock (a regen, a drain, a status, a stack timer)
  never pauses: it runs on the game timer like its duration. a cooldown's wait runs on the game timer; an animation hold
  (Hecate) on the real one. what is queued for the field (`f.queue_on_field()`, the auto Tune Break) waits for the press
  playing to end, and the Tune Break never comes out while a time stop stands; one still to come doesn't hold it
- `f.queue(&X)` plays a press beside the fight at once, `f.queue_after(&X, frames)` so long after the cast,
  `f.queue_behind_next()` behind the next press
- `f.applied(&X)` and its like see only the part being run

# the Tune Break button
a full bar alone lets no break out: the button has to be up (`BREAK_BUTTON` in `mechanics.rs`). the rules are the beta 4.0.3
client's (`RoleBreakWeaknessComponent`, `BreakWeaknessPanel`)
- it comes up for 5s on a hit of the on-field resonator's that has an off-tune value, landing on a bar already full, and
  each such hit starts the 5s again. a hit from off field, an echo's or one with no `Offtune` does nothing. a successful
  dodge on a full bar brings it up too
- the 5s run on the game timer, so a time stop holds them
- a swap or an Outro hands it to the next resonator with a fresh 5s. the tag forbidding it on some Outros' montages
  (Iuno, Phoebe, Qiuyuan, Sigrika, Suisui) takes nothing: `QteCooperationHandler` starts the Outro and the change runs in
  that same call, while `Montage_Play` (native) fires no notify, so the tag comes on once the button has moved on
- it goes when the 5s run out, and as a press that clears it is cast (`Press::clears_break`): the game drops it where a
  cutscene camera starts or a tag forbids it, and only another hit brings it back. a time stop stands in for the camera, the
  two starting together on nearly every move, and a transform clears it as well. `docs/resonators.md` ## tune break has the
  moves that differ
- a Liberation or an Intro only hides it, until the skill ends (`docs/transitions.md` # blocks)
- the hit filling the bar brings up nothing: the client asks the bar's full tag (弱点状态) as the hit lands, while that hit's
  off-tune is still a request to the server (`CharacterHitComponent.OnHit`). in game a hit landing before the reply, a
  few frames at most, does nothing either; here any hit after the filling one counts
