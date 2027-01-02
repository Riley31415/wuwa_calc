# fight
How a fight plays: who takes the field, how the clock moves, how a press is made, its cast and bullets, the hooks on its
cast, hits and end, how gauges are filled, the timers, the game's own rules and the record of it all. How one press
gives way to the next is `docs/engine/transitions.md`, what a hit is paid and deals `docs/engine/damage.md`, how one
fight scores many builds `docs/engine/shared-fights.md`. The names are those of `engine/src/engine/`; the rules marked
off are # rules that are off.

| file | what it holds |
| --- | --- |
| `fight.rs` | the state of a fight (`Fight`, `Member`), and all a hook can do to it |
| `schedule.rs` | who takes the field and with which chain: `round`, `Schedule`, `Course` |
| `run.rs` | the loop: a step, a stride of the clock, what lands on a frame; the watch |
| `clock.rs` | the two timers, what runs out, ticks |
| `eval.rs` | one part of a press: its hooks, its stats, its bars |
| `valid.rs` | whether a press can be made, cooldowns |
| `gauges.rs`, `stamina.rs` | the bars, the ER a Liberation needs, the stamina bar |
| `action.rs`, `effect.rs`, `resonator.rs`, `rotation.rs`, `frames.rs` | what a kit declares, and a press as the game's data has it |
| `mechanics.rs` | the game's own rules: statuses, Tune Breaks, Shiftings, Unison |
| `trace.rs` | the record of a fight that is shown |

# fight length
a fight plays 4 rotations round the team (`SECTIONS` in `solve/team.rs`: the opener and loops 1-3) and ends on the
last one's Outro or swap; nothing landing past it counts. DPS is every hit of the fight over its game time, DPR the
average of the 4. how the solver ranks by them: `docs/rotations.md` # several rotations on one loadout

# how a fight runs
`Fights` (`solve/team.rs`) sets a fight up: every member's gear in the order of `Pick::slots`, then the enemy's
(`TUNE_BREAK_ENEMY`, `BASE_RESISTANCE`). `Fight::play_rotations` plays it. a `Fight` holds all it goes by, so a copy
goes on by itself (`docs/engine/shared-fights.md` # forks).
- what is held is in `Fight::pools`: one for each member, then the team's, then the enemy's (`Fight::team`,
  `Fight::enemy`)
- anything that can't be played stops the fight with why (`Fight::fail`: the first reason stands), and it has no score
- `active` is whose turn it is, `on_field` who holds the field, `who` whose hook is running, `next` who comes in after

## who takes the field
- the order is a list worked out before the fight (`round`): who, whether it is their pre-visit (`Turn::early`), and
  whether the rotation closes with it (`Turn::closes`). it is gone round once a rotation
- it is the team's order, and the last closes. where the leader has a double Intro, every pre-visit goes before every
  main visit. another's pre-visit goes ahead of the main visit of whoever is before them in the team, but not ahead of
  the leader's where it ends on an Outro. nobody hands over to themselves
- first come the `START` presses, each member's up to their swap. where the round does not begin with the leader, a turn
  of the leader's goes before it
- a visit is a `Chain` (`Schedule::chain`), picked by how they come in: by a swap or on an Outro, the first time or a
  later one, for a pre-visit, in the last slot. how a rotation writes them is `docs/rotations.md` # writing a rotation
- a rotation starts at the game frame the last one closed on (`Course::starts`). the fight ends as the last closes: on
  its Outro's cast, or where its last press is played out before a swap. what is due by then still lands
  (`Schedule::finish`)

## a step
`Fight::pass` moves the clock to where the last press ends, lands what is due, then takes the next `Step`:
1. a written step takes the field for its member (`takes_field`). a move of theirs left playing ends, or they take it
   over (`docs/engine/transitions.md` # dodges and swaps)
2. `Fight::find` says what it stands for there: a press, nothing, or nothing along with what goes with it
   (`Found::Skip`)
3. it is put back behind what has to come first: the frames past the last press's end, where the cut was later than
   that; a Tune Break that cut in (`take_break`); a wait for no-swap frames or a cooldown (`waits`)
4. `Fight::start` casts it, or stops the fight where it isn't valid. it plays the cast, puts each bullet and the end on
   `Fight::timed`, and opens the watch for the press after

- a press with one bullet at most, on its cast, that takes no time (a background one, or one of no length) is one part
  (`Part::Whole`). any other is split into its cast, each bullet and its end (`Press::splits`): an `Input::Auto` press
  with a body too, as the next press comes out of it
- what a hook queues plays beside the fight: it takes none of the clock, its conditions are not asked, and no watch
  opens for it
- a fight of 100,000 presses (`MAX_PRESSES`) is stopped, as its presses never run out

## strides
The clock is not stepped frame by frame. `Fight::walk` strides to the first frame anything can happen on, the least of:
- the next thing due on `Fight::timed`, and the frame the last press ends on (`plays_to`)
- the start of a time stop or of a motion stop still to come
- the next frame the watch looks at (`Watch::strides_to`)
- in a wait a rotation wrote, the next frame anything held runs out on or a charge comes back (`quiet_for`)
- the next tick of anything held (`Fight::ticks_in`), with what is left of the time stop on top, as no tick can fall in
  it

Ticks in the stride run in the order of their frames, then the clock is set, then what ran out goes (`run_ticks`,
`Clock::set`, `expire`). anything new that happens by itself on a frame has to be in that list, or a stride goes past
it.

## what lands on a frame
`Fight::land` lands what is due, each with all it asks for before the next.
- what an Intro hands over lands before a hit on the same frame. the rest goes in the order it was put there
- what an Outro lands on the very frame it is cast on comes after the Intro's cast, as one input starts both
- every other hit, an Outro's too, lands ahead of a press that starts on its frame. so a press that waits for a cooldown
  finds the hits of the frame it ends on landed, whether the rotation says to wait (`wait_for`) or not. the game's frame
  takes the input first (`Global` makes the player's controller a prerequisite of the tick, and its
  `ReceivePostProcessInput` carries out the press), then the timers that end cooldowns (`Core.Tick`), then the bullets
  (`Game.Tick`, `BulletController.OnTick`): a cooldown's end is seen by the next frame's input, behind those hits
- a press let out by a BreakPoint is behind them too, as notifies go out last (`Game.AfterTickPriority1`). one whose input
  comes on a frame that already takes it is ahead of that frame's bullets in the game, and behind them here
- the end of a press is behind its last bullet on the same frame

## a part of a press
`Fight::evaluate` plays a cast, a hit, or a whole press at once:
1. a new moment starts: what the last one put up is no longer counted, and what runs out on this game frame goes
2. a cast: an Intro takes what was handed over, then the cast's hooks run (# sides of a press), then it holds the clock
   and starts its time stop and motion stop
3. a hit: its stats are worked out (`docs/engine/damage.md` # what a hit is paid), then its hooks run
4. all it gave goes on the bars (# gauges)
5. the hooks past the damage, and for a whole press those of its end
6. a hit that scales with something and has a motion value goes on `Fight::hits`

# what a kit declares
How to write a kit is `docs/resonators.md`, a rotation `docs/rotations.md`. This is what each type is to the engine.

| type | what it is |
| --- | --- |
| `Resonator` | a resonator's presses, own effects, inherents, sequences and Matrix. `forms` are the buffs that change its body, `sent_off` runs as another's press takes it off the field (`send_others_off`), `chafe` is its own Glacio Chafe damage |
| `Action` | a press as the kit writes it: # how a press is made |
| `Effect` | anything held: a buff, a status, a weapon, a node. what it does is data (`stats`, `Change`, `Convert`, `Tick`) or a hook |
| `Change` | what a hook would do, as data: takes, gives, gains, plays, in that order, where its `when` is met |
| `Trigger` | a condition, asked of the running part |
| `Moves` | every press of a member by its input, the highest `input_priority` first: the kit's, the main echo's, the body's dodges, jump and glide, the swap, and the weapon class's Tune Break where the kit has none |
| `Step`, `Chain`, `Rotation` | a written press, a visit, all of a member's visits |

- an enum that can be left out has a value for it (`Position::Any`, `Trigger::Never`, `Kind::None`), and a priority of 0
  is none. on a bullet the tag `ANY` takes its action's, `NONE` has none
- an `Effect` has a bit for each phase it has something to run in (`Effect::phases_used`), and runs in no other. a new
  field that does something needs its bit there, one of those in `phase`
- an `Effect` gets a number the first time anybody holds it (`Effect::register`). the number and the bits share 32 bits:
  there is room for 65,535 effects and 16 phases, 15 of them used

# how a press is made
A `Press` is what a fight plays. `Press::new` makes it of the game's rows (`plays`) and what the kit writes over them
(the `Action` and its `bullets`).
- all an `Action` leaves out is as its rows have it. a row is a `Play`, one montage of the game's, from a table
  `build.rs` makes of each file of `data/actions/` (`docs/engine/data.md`). `play(M1310, "...")` finds it by name as
  the crate compiles, and fails the build where there is no such move
- it is made once and kept for good (`Made`, `Action::press`), so it can't depend on the fight. what neither the rows
  nor the kit have, such as a hit's element or a press's input, panics there
- of several plays, its length, window and blocks are the last one's, its cast, input, cooldown and priority the first
  one's. a later part's `anim_priority` stands over the earlier ones' from its first frame on (`Press::levels`)
- a `Bullet` writes on one of the rows' hits (`At::Hit`), or adds one of its own (`At::Frame`), one behind each other
  (`At::BehindEach`), or a bar that a frame of the rows moves (`At::Effect`), which is no hit: nothing that hears
  hits is asked, `f.hit()` is none, no count of the hits has it, and only the `at_hit` and `on_hit` written on that bullet run. a hit's tags are the bullet's, else
  the action's, else the row's
- worked out where neither has it: an Outro costs a full Concerto and needs what it costs, a press that costs stamina
  needs 2, a dodge counter follows a perfect dodge at `input_priority` 10, an Intro ends on the ground
- a press is compared by its address. `Action::is` asks whether it is another or a form of it (`form_of`), and
  `Action::root` is what all its forms come from. an `inherits` form (`on_input`) has all of its original but the input
  and the conditions

What a kit can make of a `Play`:

| on a `Play` | what it makes of it |
| --- | --- |
| `.later(n)` | all of it n frames later, without the skill's cast. after `.apart()` too: still nothing cuts it |
| `.alone()` | a later part of a skill as a press of its own, from frame 0 |
| `.during(a, b)`, `.from(a)` | its frames from a up to b, or to its end. past frame 0 without the cast, short of its end without its window, and what follows begins as high as she was there |
| `.first_hits(n)` | let go after its first n hits |
| `.apart()` | hits of another body: no cut stops them, and nothing else of the row counts |
| `.or_hits(hits, need)` | each of its hits is the one of `hits` in the same place where the bar meets `need` as it is let go |

## a press's hits that a bar picks
The bar is asked once for all hits let go on one frame (`Hit.asked`, the commit frame unless the kit says otherwise), ahead of what lands on it,
and a spend as an earlier hit lands is seen by the next one asked (Denia's Breakdown Form, Anna's Crescent Moon Waltz). a cut before
that frame drops the question with the hits. a hit already picked stays so, whatever the bar does before it lands. the press a hook finds
in `f.press` is then the other one: same `action`, other `shots`. both must pair hit for hit, with one need for the whole press.

# cast and hit
every press is a cast plus its `bullets`, plus an end where the press runs out. a `Bullet` has `at` (the frame it lands
on), `commit`, `mv`, `gives` (`&[(Energy, 50.0), (Forte1, 40.0)]`), `element`, `kind`, `subtype` and hooks of its own.
its `commit` (the frame it lands on, unwritten) is where it is guaranteed: a cut after it can't stop it. an `Action`'s
own `element`, `kind` and `subtype` are only what its bullets share. no bullets = a cast alone that deals as nothing. an
action has no motion value of its own: every one is a bullet's. most bullets come from the game's data
(`docs/resonators.md` # generated frames)

- every press is worked out once from its `Action`, and is the same in every fight: # how a press is made
- a wait is a step of its own, with its length and reason (`Wait`, `Reason`). one a rotation wrote (`.wait_for()`) has no
  length until it ends: `Fight::awaited`, asked wherever the clock stops (`ends_wait`). a kit's own press that waits
  declares `waits: Some(|f| Wait::real(frames, Reason::Named("...")))`
- "each different echo once" is `f.first_echo(&RECORD)`: whether the running echo is new to that record, which the
  holder keeps while they hold the buff

# what makes a press valid
`Fight::verdict` says whether an input gives a press there, against a `View`: the press before it, where they stand, and
whether it opens a visit.
- its conditions are met (`conditions`): it follows one of its `after` or `after_casts`, any form of that press
  counting; `cast_position`; each of `holds` is held by them, the team or the enemy, and none of `lacks`; the bars meet
  `needs`, and the most stacks any of those three has of an effect meet `stacks`. an Intro also finds in `holds`, and there alone,
  what is on its way to it (`next(&X)`)
- no press above it on its input (`input_priority`) has its own conditions met, forms of the same press aside. one on its
  cooldown takes the input all the same: the input component picks a command by its conditions, its priority and the window
  alone (`InputFunctionCommon.CreateSkillCommand`), hands it over, and only then is the skill refused
  (`BaseSkillComponent.CheckSkillCanBegin`). no lower branch is tried
- as a visit opens (`View::opening`) neither the chain nor the presses above count
- `Verdict::Missed` is where only the chain or the stand is wrong, so another press before it could have met it. a press
  above is in the way like that where its chain lets it in, or a stand this one does not ask; else a state holds this one
  back, and it is `Unmet`. the Tune Break goes by that (`docs/engine/transitions.md` # the Tune Break)
- the frame it comes out of the press playing is not part of it: priority, blocks and `in_window` decide that
  (`docs/engine/transitions.md` # priority)
- a cooldown is not part of it: `Fight::pick` takes the first valid press with a charge ready, else the first valid one,
  and a written press waits (`Fight::cooldown`)
- so a plain press that comes out while an enhanced one is not to be had again is parted from it by a state, as in the game: the
  buff row whose time it is, or the tag of a skill's cooldown (`CooldownConfig.CdTags`). the enhanced press gives the state as it is
  cast and `lacks` it (Phrolova's `CODA_SPENT`), or the plain one `holds` it (Lynae's `IMPACT_SPENT`). where the two are one skill,
  it is one press whose gift asks that the state is gone (Cantarella's `REBIRTH_SPENT`)

Cooldowns (`Spent`) are kept by the press's root, or by the `Cooldown` that several presses share, and run on the game
timer. charges come back one after another. `Cooldown::upgrade` has other frames and charges for while an effect is
held. `reset_cooldown` gives charges back, `reduce_cooldown` brings the next one closer.

# sides of a press
- every hook runs on one side of the press: the cast, a hit, or the end (`f.part`). `f.press` is the press in any of the
  three; `f.hit()` is the bullet landing (its `mv` and `gives`), there only in a hit's hooks
- what an effect does on each side is data where it can be (`docs/resonators.md` # buffs), else a function beside it.
  where both are written the function runs first:

| side | data | function | runs |
| --- | --- | --- | --- |
| start of combat | `at_start` | `on_start` | once, as it is worn |
| cast, everybody's effects | `at_every_cast` | `every_cast` | first, on or off field |
| cast | `at_cast` | `on_cast` | the press's own, then what the caster, the team and the enemy hold |
| hit | `at_hit` | `on_hit` | the press's own and the bullet's, then what those three hold |
| hit, everybody's effects | `at_every_hit` | `every_hit` | after those |
| hit, once it has put up all it does | `grants` that ask what was inflicted | | after those |
| a cast, or a `Change` on a frame (`at`), once it has put up all it does | the same, and of `at_hit` and `at_every_hit` what asks it | `on_hit` and `every_hit` of an effect with `asks_given` | last of the cast, or as it is given |
| past the damage | `after_hit` | `on_after_hit` | on a hit that has a motion value |
| end | `at_end`, then `lost_at_end` | `on_end` | where the press stops |

- whoever gives a status is seen however it is given, as the game's `BuffInstigatorTrigger` sees it. there is no hit then (`f.hit()` is none, and no press where
  it comes on a frame), so an `asks_given` hook keeps what it does on any hit behind `f.hit()`. a tick whose
  statuses others ask of is a `Fire::Do`: a moment of its own, seen as its holder's. `Fire::Now`, `Fire::Change` and a hook of the clock are not asked about
- what a hook reads of itself (`Running`: its holder, effect, stacks and layer) is another's only inside `Fight::as_running`, which puts all of it back:
  the caller names what differs. kits have `f.as_member` for another resonator and `f.as_gear` for what another effect gives
- three moments see more, or less, than they should. no kit asks it of them yet; the first that does has the engine changed for it:
  - what answers a heal or an HP loss given in a hit still has that hit's bullet number, beside the heal's own press: `f.hit()` there panics
  - what a `Change` gives on a frame, or a `Fire::Do` does, sees the press that landed last (`f.press`, `f.cast_at`); only what answers it sees none
  - a `Fire::Do` runs as no effect, so what it puts up is its holder's, not that of whoever put up the ticking buff
- `grants` that ask nothing inflicted run right after `at_cast`: kits no longer write them, weapons and echoes still do
- cast: stance switches, spends on cast, Outro handoffs (# handoffs), `respond_to_unison`. a cast has no type: never ask
  `is_type()` or `Trigger::Type` there. a press with no bullets is a cast alone: none of the hit's hooks run for it, so
  what it does (a heal marker, a gain) goes on its cast, and a status it lays on a bullet that deals nothing (`Bullet {
  at: At::Frame(0), element: NONE, kind: NONE, subtype: NONE, at_hit: ..., ..BULLET }`)
- an Outro's bullets land after the next Intro
- a bar that moves by what another has, or is set to a value, is a `Change`'s `moves` (`BarMove`). they are made in their order, each on what the one before left, so a
  bar is read before it is set to 0. what a kit reads of a bar there, or by `f.forte(n)`, is at most its cap: what runs over stays on the bar for the trace alone
- what a teammate's hit gives a bar of the holder is `f.as_member(holder, |f| f.bank_now(..))`: `f.gain` there banks with the hit, to whoever pressed
- what a hook adds to a gauge beyond the press's `casts` and its bullets' `gives` is a `Change`'s `gains`, or
  `f.gain(&[...])`. on a cast it banks with the cast, on a hit with that hit, ahead of the hooks past the damage, and
  from anywhere else (a tick, `on_after_hit`, `on_end`) straight onto the bars. it is flat: not scaled by ER or the
  Energy Regen Multiplier, and not shared with the team; only a bullet's own Energy is both ("4 Energy a second for 5s"
  is a 60f tick that gains 400)
- `Offtune` is built like a hit's own (Off-Tune Buildup Rate and its multiplier), so only a hit's hooks may gain it:
  elsewhere it adds nothing. `DirectOfftune` lands on the bar as it is
- a press's `cast` is the game's skill cast: an Intro, a Liberation or a perfect dodge banks its cast's shared
  Concerto ahead of its hooks (`docs/resonators.md` # concerto)
- all of a hit's side runs on every hit: what a press does once (a status it lays, a heal marker, a queued follow-up)
  goes on the bullet that does it (`Bullet { at: At::Hit(2), at_hit: ..., ..BULLET }`). what a held effect does to one
  action goes there too, reading the effect (`when: Trigger::Held(&S3)`), rather than the effect asking
  `Trigger::Action(&[&X])` on every hit
- a hit's damage reads every buff, debuff and status at the stacks held before the hit: its stats are worked out ahead
  of all its hooks (`evaluate()`), so what they put up doesn't pay yet, and what they spend or revoke still does. so it
  is in the client:
  - the damage request goes out first (`CharacterHitComponent.OnHit`), then the bullet's buffs on hit
    (`BulletCollisionSystem`, `SendGeIdToAttacker`/`SendGeIdToVictim`); what listens for a hit, a status or a shield
    after
  - what a hit spends is on that same list: Xuanling's Havoc Bane -1 (1610006002), Cartethyia's Aero Erosion -1
    (1409303002), Aero Rover's conversion (1406201001). where a second bullet does it (161005203, Taoqi's 1601004010)
    the montage fires it right behind the damaging one. no role bullet removes anything from its on-enter list
  - a stat row that uses itself up (`ExtraEffectRemoveStackNum`) is counted, then removed (`BuffEffect.PostExecuted`),
    and the client leaves that to the server (`SnapModifyBuffEffect.CheckAuthority` is false)
  - the server's own order is not visible: `docs/kits.md` # gaps
- a buff that turns its holder's hits into another type says so as data (`retypes`): `docs/engine/damage.md` # another
  type
- end: where the skill ends. an uncut press ends at `Press::opens_at()`, or on its last bullet where that is later; a
  cut one at its cut, ahead of any bullet it had committed by then (`Fight::cut`). so a state the skill's end takes (a
  stance, a window it closes) goes here, and a committed bullet landing behind the cut no longer finds it
  - the game: the old skill ends as the new one begins (`BaseSkillComponent.BeginSkillInner` -> `InterruptSkill`),
    `Skill.EndSkill` takes its buffs and tags, adds its `SkillEndBuff` and removes its `EndRemoveBuffIds`, its bullets
    fly on unless `DestroyOnSkillEnd`, and a hit reads its attacker as it lands (`BaseDamageComponent`, `TakeSnapshot`)
  - so only what the game does on a skill's end goes here. what its rows do after a hit (`after_hit`, `on_after_hit`) or
    on the skill's start (`at_cast`) goes there, or a cut moves it ahead of bullets that should still find it
  - one left on a swap ends as an uncut one does, unless its owner presses again first: then it ends as they do, and
    what of it lands later no longer finds that state (`land_behind`)
  - `f.runs(&X)` stays true on every bullet of X. on its end `f.press_cut()` says whether the next press had come out of
    it by then
- the hooks of a cast, a hit or an end run for what was held before the press's own hooks ran: what those put up is not
  asked on the same side. `every_cast` and `every_hit` are, as the hooks before leave each member's effects
- a change on anybody's cast or hit (`at_every_cast`, `at_every_hit`) gives to `own` its holder and to `actor` whoever pressed. a tick makes
  changes of its own as data too (`Fire::Change`)
- `Trigger::Deals` asks by the game's damage row, as its own data does: a hit the kit made (`mv` by hand) has none and is never met by it
- `lost_at_cast` and `lost_on_swap` take an effect off ahead of its own cast hooks, and those still run. what ends an
  effect ends it asleep too (# asleep)

# gains and stats
- stats pay into hits only. what a cast banks (`casts`, a cast hook's gain) is flat
- a buff the press consumes pays in its `stats` and is revoked by the hit that pays it last: `on_after_hit`, guarded by
  `f.last_hit()`, which a cut ahead of it still lands (Denia's Dark Core); `on_end` only where the press has no bullets.
  nothing is split across a press's hits: each has its own values, and a stat pays on every hit in full
- a gain the press makes once on cast ("+30 Concerto on cast") is on its cast. one that a single hit makes, gated on
  an effect (a sequence's "+30 Substance when it hits"), is that effect's `at_hit`, `when: Trigger::Bullet(&X, k)` (0
  the first, -1 the last), so it pays once and is sourced to the effect
- a hook that writes stats (`apply`) reads the fight and changes nothing in it. it adds to a `Payment`, which can't be
  read: what paid the hit before it differs between a fight, a shared one and a trace
- a stat that turns into another is a `Convert` on the effect, never a hook: `docs/engine/damage.md` # converts
- a gauge a cast converts ("consumes every crystal") is spent in `on_cast`, off what the cast found: a stat is read on
  every hit

# gauges
`Bars` has a place for each `Kind`. Energy, Concerto and Forte 1 to 3 are a member's own; off-tune is one bar for the
fight (`Fight::offtune`). everything given to a bar is a list of `(Kind, amount)`: a cast's, a bullet's and a `Change`'s
alike.
- a bar fills past its cap, but a spend starts from the cap, and a gain on a bar below 0 starts from 0: a shortfall is
  never paid off (`bank`). a cap of 0 is none
- a part banks all at once (`bank_part`): what it empties (`empties` of the cast, an `all` on a later frame of the data) is taken down to 0 first, then what the cast, the bullet and the hooks gave
- a bullet's Energy is multiplied by 1 + `HitEnergyMult` and by ER. every teammate gets half of it, by their own ER
- the off-tune a hit builds is multiplied by `OfftuneBuildup` and by 1 + `OfftuneMult`
- what a cast gives by itself, whatever the kit, is `pay_cast`: `docs/resonators.md` # concerto

A fight knows nobody's ER, as builds that wear different amounts share it (`Member::er` is 0 but where it is shown). so
its Energy bars hold only what is flat: no condition may ask for Energy, and a Liberation never waits for it.
- what a member needs is worked out after. `Regen` keeps what the bar got and spent between any two spends, and
  `Regen::need` finds the least constant ER on which no spend finds too little. everybody starts on a full bar
- a buff's ER is not constant, so what it adds to a hit's Energy counts as flat there (`Member::worn_er`)

# stamina
off (the feature `stamina`: # rules that are off). a kit still writes it: nothing reads it until the feature is on.

one bar for the whole team (`stamina.rs`), as in the game; no row or log shows it. the numbers are the
client's, in its own units, and its rules are in the code reference's `docs/game/skills.md` # Stamina
- 14000 at most and at the fight's start, 2400 back a second, on the game timer
- a press's cost is `(Stamina, -n)` in its `casts`, paid as it is cast. a cost needs only 2 on the bar and spends what
  is there, down to 0
- a costed press lets nothing regenerate while it plays, up to 1s; emptying the bar stops it for 2s. both sit on the
  member, so leaving the field lifts them
- `stamina_rate` is spans (`Rate`: `from`, `to`, `per_second`) that take the regen's place, by the press's own frames: 0
  where the press stops it, below 0 for a drain. `midair` keeps a span to a press
  that leaves the member in mid-air. where several are on, the lowest counts
- `stamina_gains` is `(frame, amount)` gains and spends after the cast. their next press ends both lists, as it ends the
  buffs behind them. a `Change`'s `gains` of `Stamina` go on the bar at once, whosever change it is, and a hook moves it with
  `f.add_stamina()`
- mid-air regenerates like the ground: only a kit's own presses stop it there
- a dodge costs 2000 and a successful one gives nothing back
- the watch reads ahead (`docs/engine/transitions.md` # the watch) only while the bar stands at `STAMINA_TO_GLIDE` or
  over and isn't draining, since below that a condition turns with time alone: no press may need more than that

# handoffs
- an Intro's `qte_frames` (0 where the data has none, wuwalab's `qte_tag_frame`) is where the Outro's own
  buffs land (`gives: &[qte(&X)]`), their durations starting there; `qte_team(&X)` lands one on the whole team
  (Hiyuki's). every other handoff (a sonata's, an echo's, a sequence's or inherent's riding the outro, a marker) is
  `next(&X)`, landing as the Intro is cast
- a `Change` on an Outro with `at: HANDOFF` is made where `qte(..)` lands, as whoever leaves. it is for what the Outro's
  ability does as the next Intro takes over: one that shoots its hits does so there

# asleep
what the game does with a buff as its holder leaves the field, or goes into a state it doesn't work in, is one of four,
and its row says which:

| the row | the effect |
| --- | --- |
| asks for nothing | works on, wherever its holder is |
| is removed (`lostOnSwap`, a removal tag) | `lost_on_swap`, `lost_at_cast`: gone, its time and stacks with it |
| has a requirement (`works`) | `sleeps`: held and asleep, until what it asks for is so again |
| has a removal requirement (`ends`) | `stays`: gone as it no longer holds, and not put up where it doesn't |

- asleep (**C#** `ActiveBuffInternal.SetActivate`), its stats don't count, the states it stands for aren't held, its hooks
  and grants don't run and its ticks don't fire. its time runs on, its stacks stay, giving it again renews it, and
  what ends it still does
- `Trigger::Held`, `Team` and `Enemy`, `is_held` and `holds` ask for one that works, as the game's tags and `HasActiveBuff`
  do. `stacks_of`, `stacks_on` and `held` count a sleeping one, as `GetBuffTotalStackById` does. a press's `stacks` leaves it
  out: the input blueprints ask that function for the active alone
- a tick as its buff wakes goes by the row's `waking` (`PeriodicInhibitionPolicy`): `RunsOn`, when it would have come all
  the same, `Restarts`, a period from then, or `AtOnce`. a first tick at once comes only where the buff is put up awake
- what it asks is `Sleeps { needs, waking }`, a list whose every `Ask` has to hold: `ON_FIELD`, `OFF_FIELD`, or the
  game's rows of which any, all, none or not all are held, by its holder or by whoever gave it (`of_giver`, as in
  `GIVER_ON_FIELD`, for a mark on the enemy). a row is held where an effect that names it in its `rows` is held and
  works, by them or by the team
- `.buff(id)` takes it from the row, `.sleeps(id)` for an effect that writes the rest itself, `.works(id)` as the `when` of one
  part of an effect that does more than the row (`docs/engine/data.md` # buffs)
- `stays` is a list of the same `Ask`s, which `.buff(id)` has from the row's `ends` turned round (`stays` in `build.rs`): `none` of a state is `Any` of its
  rows, and so on. only what an effect of some kit names is in it, as in `needs`. what asks for the field is `lost_on_swap`'s. a piece that is worn for good
  has none (`.worn()`). what the team holds stays while it does for one of them
- it is asked where the answer can change alone: as someone takes or leaves the field, and as an effect is put up
  or lost that names a row one of them asks after (`Fight::settle`). what the team holds is one effect here and one a
  member in the game, so it is asked for whoever it would pay
- a trace leaves out who holds one asleep, as the game takes its icon down

# timers
- the clock is whole frames, 60 a second, because the game only acts on its ticks: `Time.Tick` runs once a rendered
  frame, and `TimerSystemInstance.Tick` fires what is due by then. but the game's timers keep their exact time, so what
  hangs on one does too. the split:
  - **`Time`** (`engine/time.rs`), exact: how long a buff lasts, its period and first tick, what extends or shortens
    it, the cooldown of a trigger, a passive, a skill, an echo and a swap
  - **frames** (`i32`): all of an action (hits, cast, chain, end, stops, field and QTE frames, and its next stage's
    window), and all of a bullet. those come from the data export's simulation at 60 ticks a second and have no other form
- a `Time` is a whole number of 1/6000 s, 100 a frame, so any time the game's data has in hundredths or thousandths of a
  second is exact in it, sums are too, and none is compared as a float. it acts on the first frame at or past it
  (`due`), and what comes next counts from the exact time, not from that frame: a tick every 0.14 s lands on 9, 17 and
  26, a charge's cooldown runs on from the end of the last one's (`GroupSkillCdInfo.OnSkillCdFinish`), and an extended
  buff keeps the part of a frame it had left (`ExtendBuffDurationExecution`)
- a time written by hand is mostly whole frames: `Duration::Frames(60 * 8)`, `Every::Frames(31)`, `Time::frames(60 * 4)`
- two timers: the real timer (`f.clock.real`) runs every animation, bullet and queued hit, time stop
  or not; the game timer (`f.clock.game`) is it less every frozen frame, and is what buffs, cooldowns,
  tick clocks (Denia's Erosion Field pulls, Maestro's note timer) and the table run on. never subtract
  time stop by hand: `game_of()` and `real_of()` convert
- a time stop is its play's (`Clock::stops`), and the game timer stands while anybody's does: the game keeps one request
  for each character and lets the clock go when it has none (`TimeController.RefreshTimeStopRequestState`). it stands to
  the end of its frames or of the play that put it up, whichever is first (`TsAnimNotifyStateTimeStopRequest.K2_NotifyEnd`):
  - the owner's next press takes the play's place and ends it (`BaseSkillComponent.InterruptSkillsForBeginSkill`), so
    what a rotation presses early out of a stop runs on the game timer, and the rest of the stop is lost
  - a swap out leaves the play and the stop to run on beside who comes in, who plays inside what is left of it. one whose
    skill is ready to end goes at once, and the stop with them (`RoleTeamComponent.OnChangeRole`)
  - a motion stop of who comes in holds the leaver's play, so its stop ends as much later (`TimeController.AddLock`).
    not where the leaver's own motion stop still stands: it holds neither of the two
  - a summon or a play beside the fight cuts nothing, so it ends none
- the game timer is what the endgame's own timer shows (`CountDownTimer`: Tower, Whimpering Wastes, Endstate Matrix,
  holograms). that one counts `Time.FlowTime`, set onto the server's every few seconds. it leaves out what
  `TsAnimNotifyStateTimeStopRequest` holds (`timestop`) and pauses, and counts all else: an animation past the end of
  its `timestop`, `motionStop` (`TsAnimNotifyStateAbsoluteTimeStop`: most Intros have only that), hitlag, a dodge's
  slowing. so the game timer stands still by `timestop`, never by `motionStop`; the two of one cast often differ
- it is no Windows clock: a frame's length comes from `QueryPerformanceCounter`. the server ends a run, not the
  client. that Liberations make real runs last some tenths longer is not confirmed: the client alone counts at most a
  frame or two of a stop, and what the real server counts is unknown (a recording of its time check around a
  Liberation would settle it)
- a duration is a window: granted on game frame 0 for 100 frames, a buff stands for 0-99 and is gone on 100 for every
  press, bullet, end and other clock landing there; only its own tick due on 100 still fires. `Duration::Frames(0)` is
  for good, `Duration::Time` one read from the data, `Duration::By` a length that depends on the stacks or the fight
- how a stacked buff runs out is its own, and its row says it (`StackExpirationRemoveNumber`, read by
  `BaseBuffComponent.RemoveBuffWhenTimeout`): 0, stored on most, drops every stack, what a buff does here; a row without
  the field has 1, and loses one stack as the rest start their whole time again, from the frame that acted on it
  (`SetDuration`): `expires_by: 1`
- giving a buff again starts its time again, unless its row's `StackDurationRefreshPolicy` is 1 (`keepsTime` in `data/buffs/`): then it is
  `Duration::Kept` and runs on from its first stack, whoever holds it (`BaseBuffComponent.OnBuffStackIncreased`). `.buff(id)` and `.lasts(id)` have it from
  the row
- a buff's tick clock is read with `f.progress(&held)`, the time since it last ticked: what is held only says since
  when, as nothing moves it on from frame to frame. a tick's own hooks find every clock where the stride it came in ends
- how long an `Every::By` tick takes can turn on what else is held. so while one is held (`phase::UNEVEN`), the clock
  stops on every frame something runs out
- a `Tick` first fires a whole `every` after its buff lands, or `first` after it where the game runs the period on
  application (Aero Erosion, `BExecutePeriodicEffectOnApplication`): that is `AT_ONCE`, 0.02 s, which acts on frame 2
  (`ResetPeriodTimer(0.02)` in `BaseBuffComponent.OnBuffAdded` is a `Delay` of 20 ms), the tick after it a period past
  the 0.02 s. a refresh never restarts it, as the statuses' rows
  have it (`StackPeriodResetPolicy` 1). the game's default, 0, does restart it: such a buff is taken and given again
  (Jué's thunder, Mornye's and Baizhi's heals). a buff that plays something every so often and spends a stack each time
  is `coordinated(...)`
- an attack that answers damage does so at most once a second (`CDTime` 1 of its passive, `once_a_second` in
  `resonators/shared.rs`), and its clocks are buffs', so no motion stop holds them. it is one of two:
  - a repeating one (Zhezhi's spirits, Cantarella's Diffusion, Hsin's Edict, Suoming's Blight Rain) is two buffs: the
    charges, and the 3s one that whoever is on field puts up by dealing damage, an Echo's aside. it attacks at once,
    then every second for a charge each; an answer renews its 3s and never its rhythm (`answering`, `answer_field`)
    Lucielle's Moby Jr. is one too, every 4s for 10s: asleep while Lucielle is on field, so a shot due then is skipped and
    costs no charge (buff 1513406004). the team holds it here, so its hook asks where she is
  - a mark attacks once for each answer, whoever hits the target, on field or off. Yinlin's (`GlobalDamageTrigger`
    1302101064) answers any damage, Verina's (`AddBulletTrigger`, buff 1503031001) all but a status's: what a buff deals
    fires no `ForAfterDamageAsVictim` (`BaseDamageComponent.ExecPostDamageExtraEffect`)
- `replaces` takes others off the enemy as it is laid: each Tune Shifting the other three, from data and from a hook alike
- `barred_by` keeps a debuff off the enemy while another stands: nothing lands and nothing counts as applied (Glacio
  Chafe on a target it froze)
- off-field time: a press's motion stop holds only what animates off field (every inactive
  resonator's queued hits, a swapped-out press playing on, and a field's clock: a tick with `field`, `.in_field()`)
  on the real timer, for as long as it lasts. it ends with the play that put it up, by the same presses and swaps as
  its time stop (# timers; `SkillUtils.EndAbsoluteTimeStop`), and what it held goes on from there
  (`Fight::change_motion`). `TimeController.StopInner` says whom it holds:
  - every resonator, benched or not, but who has a motion stop of their own up (`_instigatorList`), whose bullets run
    on through another's (`Clock::next_hold`)
  - all their bullets out as it starts (`BulletUtil.FrozenCharacterBullet`), whatever fired them: a play beside the fight
    is held as a press is, also one asked for before a stop that starts later in its press. the bullets of a buff or a
    mark are its instigator's, not the target's (`ExecuteBulletOrBuff.ProcessBulletId`, `AddBulletTrigger.OnExecute`)
  - none of those fired while it stands (`Timed::since`): a new one takes its attacker's lasting time scale only, and a
    pause is not one of those (`BulletActionTimeScale.OnTick`). one marked to follow its attacker (`TimeScaleWithAttacker`)
    would stand still too: nothing exports that mark, and it isn't modelled
  - a play asked for on the very frame a stop starts is held: Lupa's Set the Arena Ablaze by a teammate's Liberation, a
    leaver's own by the Intro. an animation of a held member's that starts later in the stop would stand still too, as
    the pause is on them (`PawnTimeScaleComponent.AddPauseLock`): here it plays, as bullets do. so does the press of
    whoever comes in under it, unless `held-swap-in` is on (`docs/engine/rules.md` # a held swap-in)
- a buff's own clock (a regen, a drain, a status, a stack timer) and its duration run on the game timer through a motion
  stop, whoever holds the buff, unless its row has `BDurationAffectedByBulletTime`
  (`pauses` in `data/buffs/`): then it is `Duration::Pausing`, or `pauses: true` where its time is by a function, and stands still while a motion stop holds its holder (`ActiveBuffInternal.OnTimeScaleChanged`:
  `GetTimeScale` in place of `GetLogicTimeScale`). whoever stops motion is not held, nor is one who has left the field
  (`RoleTeamComponent.GoDown`). Taoqi's Rocksteady Shield (1601030002) has it too
  and runs on here, as her shields are converted by a tick set to its whole time. the team's and the
  enemy's buffs are never held here. a cooldown's wait runs on the game timer; an animation hold (Hecate) on the real
  one. what is queued for the field (`f.queue_on_field()`, the auto Tune Break) waits for the press
  playing to end, and the Tune Break never comes out while a time stop stands; one still to come doesn't hold it
- `f.queue(&X)` plays a press beside the fight at once, `f.queue_after(&X, frames)` so long after the cast,
  `f.queue_behind_next()` behind the next press
- `f.applied(&X)` and its like see only the part being run

# the Tune Break button
a full bar alone lets no break out: the button has to be up (`BREAK_BUTTON` in `mechanics.rs`). the rules are the beta
4.0.3 client's (`RoleBreakWeaknessComponent`, `BreakWeaknessPanel`)
- it comes up for 5s on a hit of the on-field resonator's that has an off-tune value, landing on a bar already full, and
  each such hit starts the 5s again. a hit from off field, an echo's or one with no `Offtune` does nothing. a successful
  dodge on a full bar brings it up too
- the 5s run on the game timer, so a time stop holds them
- a swap or an Outro hands it to the next resonator with a fresh 5s. the tag forbidding it on some Outros' montages
  (Iuno, Phoebe, Qiuyuan, Sigrika, Suisui) takes nothing: `QteCooperationHandler` starts the Outro and the change runs
  in that same call, while `Montage_Play` (native) fires no notify, so the tag comes on once the button has moved on
- it goes when the 5s run out, and as a press that clears it is cast (`Press::clears_break`): the game drops it where a
  cutscene camera starts or a tag forbids it, and only another hit brings it back. a time stop stands in for the camera,
  the two starting together on nearly every move, and a transform clears it as well. `docs/resonators.md` ## tune break
  has the moves that differ
- a Liberation or an Intro only hides it, until the skill ends (`docs/engine/transitions.md` # blocks)
- the press asks no stand (`RoleBreakWeaknessComponent.OnMonsterBeginBroken`), and out of the air its montage lands. the
  automatic one is held back where a written press behind it needs the air, or where a plain swap would hand on another
  stand than the one written for; not before an Outro, as the Intro behind it has a stand of its own. what is written behind it is
  looked up from the stand the break leaves her in
- the hit filling the bar brings up nothing: the client asks the bar's full tag (弱点状态) as the hit lands, while that
  hit's off-tune is still a request to the server (`CharacterHitComponent.OnHit`). in game a hit landing before the
  reply, a few frames at most, does nothing either; here any hit after the filling one counts

# the game's own rules
`mechanics.rs` has what no kit owns. what is open about them is `docs/kits.md` # gaps.

## statuses
A status is an `Effect` on the enemy. what it deals is a list of actions, one for each number of stacks (`rungs`), and
is the doing of whoever put it up (`queue_on_applier`). a kit's own hit of Fusion Burst or Electro Flare with no motion
value written is worth a rung (`worth_a_rung`): the one at Fusion Burst's cap, or at the stacks of Electro Flare. its cap, life,
period and cooldown are its row's (`STATUSES`), and its ladders and shares what the row hands the game's handler (`handed(row, nth)`,
in the handler's own order: the data export's `docs/game/buffs.md` # the Negative Statuses)

| status | stacks | time | what it does |
| --- | --- | --- | --- |
| `HAVOC_BANE` | 3 | 25s | 2% `DefReduce` a stack |
| `CHAFE` | 10 | 15s | a hit that puts up stacks plays the rung of each. full, it goes and `FROZEN` keeps new ones off for 4s, and 0.5s more for each stack its cap was raised by, up to 3. while its applier is on field, their `Resonator::chafe` takes the rungs' place |
| `BURST` | 10 | 15s | what fills it plays the rung of its stacks and spends them all, at most once in 0.2s: full within that, it goes with the next one given |
| `EROSION` | 3 | 14.8s | plays its rung every 3s, or 1.5s while the enemy has `EROSION_HASTE` |
| `FRAZZLE` | 10 | | plays its rung every 3s, or 4.5s while the enemy has `FRAZZLE_SLOWED`, and loses a stack. `SHIMMER` keeps all but the last |
| `EMBER` | 60 | | loses a stack every 6s. its rungs (`EMBER_RUNGS`) are for a kit to play |
| `FLARE` | 10 | 15s | plays its rung every 5s, and that of `RAGE`, which is spent. then half its stacks go, unless `FLARE_RETAINED` is up |

- `spills`: what is given past the cap of an effect that is up already goes to another, and so does what is over as a
  raised cap ends. `FLARE` spills to `RAGE`, as the class of its row does (`AbnormalThunder.DoBuffStackOverflow`, the
  only one in the client, and `RefreshBuffStack`, which calls it too): the other statuses lose it
- a `Change` with `at` is asked as its press casts (`when`), asked again on that frame of it (`then`) and made there: a press cut before gives none of it. it
  is what a montage's own frame gives, so it is there ahead of a hit on the same frame
- `at_full`: what an effect does as it is given with all its stacks up already, once for a giving however many it has,
  and asleep too (`BaseBuffComponent.OnBuffStackIncreased`): the `overflows` and `emptiedBySpill` of its row
- `at_lapse`, `at_loss`: what an effect does as its time runs out, on the frame it does, and as anything else takes its
  last stack (`BaseBuffComponent.OnBuffRemoved`): the `runsOut` and `cutShort` of its row
- a kit raises what the enemy may hold of one with `f.raise_max(&X, n)`, once for each effect or press that does
- `heal`, `lose_hp` and `gain_shield` are what a kit calls for those. an effect asks for them with `Trigger::Applied` on
  `HEALS`, `HP_LOSS` and `SHIELD`. shields within half a second count as one

## Tune Breaks and what follows them
- the bar holds 392,000 (`MAX_OFFTUNE`), and a break takes all of it. for 3s after, hits build none (`BREAK_COOLDOWN`),
  only `DirectOfftune` does
- a kit without a break of its own has its weapon class's (`class_break`), each worth a motion value of 1600% in all.
  nobody swaps in while one plays, and it stops time for its whole length (`tune_break`)
- a kit lays a Shifting with `lay_shifting`, in place of any other. the break's last hit turns it into its Interfered,
  in place of any other: Rupture and Hack for 8s, Strain for 30s, Concord for 30s with 5 stacks (`shift`). one the
  break's own hits lay waits for the next break
- `STRAIN_CONVERT` is what effects pay into while Tune Strain - Interfered stands: `AmpStrain` for each 1% of Tune Break
  Boost and each stack, at the rate of the kit's own row (`.strain(id)`)
- `concord_response`, asked on every hit, spends a stack of Concord at most once a second and queues the response
- `UNISON` is spent by its holder's Outro and paid out on the next Intro (`UNISON_INTRO`, `respond_to_unison`)
- `grant_boon` and `take_boon` move `UNISON_BOON` for everybody who has `BOON_REACTOR`

# rules that are off
each rule that is written but not played is a feature of the crate, and a constant of `rules`. the list, what they change
and how one is switched on is `docs/engine/rules.md`.
- `stamina`: # stamina. while it is off the bar stays full, so every condition on it is met
- `swap-cooldown` and `fade`: `docs/engine/transitions.md` # dodges and swaps
- the code reads the constant where the rule would act, and keeps the state for it either way (`Member::swap_ready_at`,
  `Member::fades`)

# the trace
A fight that is shown is played a second time with a `Trace` on it (`Fights::replayed`), now on the ER, main stats and
substats of its build. nothing in the fight reads the trace, so it can't change how it goes. what the page makes of it
is `docs/engine/pages.md` # the report of a fight.
- `Trace::presses` has a `Pressed` for each of `Fight::rows`: what asked for it, the wait it is, how long it took, how
  it was cut (`Cut`), and for a written one what was held as it ended
- `Trace::moments` has a `Moment` for each cast and hit: the bars before and after, what moved them and whose doing it
  was, every line its stats are made of, what it dealt, and what was held as they were read
- `Trace::supplied` has what filled each member's Energy bar for each spend, at 100% ER
- what moved a bar outside any moment of its owner's shows on the next press they make
- what something is called is a `Name`: the effect and its stacks, put into words only where the report shows it, as it
  shows one moment a row. only what goes by how the fight stands (`Shows::By`) is worded at once
- `Fight::log` is another record: a line of text a part, for the command `trace`

# speed
What a fight costs is how often it stops and what it asks there. counted over the 64,213 fights of a precompute, before
the steps below:
- a stride was 6.2 frames on average, and no frame was stopped on that had no event
- a fight ran 8,860 hooks, and 87% of the runs changed nothing. more than half of all runs were functions of a kit, and
  only their own code can tell when they are idle
- 78% of the runs over ticking effects fired nothing

"one thread" is the CPU of every 12th team, the least of 5 rounds, against the step before; "whole" is the CPU of the
precompute on 16 threads. every step left all answers the same bytes.

| what | what has to stay true | guarded by | measured |
| --- | --- | --- | --- |
| a stride counts the time stop it is in (`Clock::frozen_from` in `walk`) | the game timer stands still in a time stop, so no tick falls in it. a tick on the real timer would need a place of its own in # strides | no test of its own | one thread -4.5%, whole -2.6% |
| tick clocks that move together: a `Held` has the frame its clock runs from (`clock_from`), so nothing moves it from frame to frame, and a `Pool` keeps the frame its next tick is due on (`known_tick`), so a stride short of it passes the pool by | ticks run without a gap (`Fight::ticked_to`). a kit reads a clock with `f.progress(&held)`: `clock_from` is private. a pool is not passed by where something of its own runs out in the stride or a motion stop runs. moving its clocks notes the frame anew (`tick_pool`), and `Pool::changes` forgets it as a ticking effect is put up, changed or removed | the next row's test, in part | one thread -3.5%, whole -2.9% |
| a pool keeps when the first of all it holds runs out, and of the fight's own (`Pool::first_out`), so as something does only pools it is in are looked through | it is exact or none: `Held::expires` is written through `set_expires` alone, and what loses the first or moves many (`remove`, `pause`) forgets it. the fight's own `next_expiry` may be early, never late | a debug build looks each kept one up again (`run_out`), and stops on a next tick that is kept too late (`ticks_in`) | `docs/engine/speed.md` # counted, with the ticks |
| timers that go by a buff: a stride goes past the frame an effect runs out on, unless a timer goes by what is held (`phase::UNEVEN`). while one is, it stops on every such frame, and no next tick is kept | an `Every::By` may read anything that runs out. `Every::Frames(0)` counts as uneven too | `a_timer_stands_still_from_the_frame_what_it_goes_by_runs_out` | costs about 0.1%. without it Denia's Dark Core came 1 to 7 frames early in some fights |
| the watch asks only on frames that count, and reads ahead | there: `docs/engine/transitions.md` # speed | there | there |
| strides follow one another inside `Fight::pass`, and a step is taken in a function of its own (`take_step`), as entering `pass` for each stride cost more than most of what it did there | `play_steps` has nothing to do between two strides. `drain` has, so there `pass` is left after each | no test of its own | -1.1% of the instructions (`docs/engine/speed.md` # counted) |
| on a hit, a pool whose effects all do something on other damage rows alone is passed by (`Pool::answers`, a mark for each row) | `Effect::answers` has the rows of every `at_hit` that asks `Trigger::Deals`, and all marks for what asks anything else or has an `on_hit`. it is never taken back while the pool lasts | no test of its own: all solves the same | -0.07% of the instructions |
| an effect runs only in the phases it has a bit for, and a pool with none of a phase is passed by (`Fight::collect`) | `Effect::phases_used` has every field that does something | no test of its own | not by itself |

- the test is in `engine/tests/rated.rs`
- what a hit's stats cost is `docs/engine/damage.md` # speed, what a fight takes over from the last one
  `docs/engine/shared-fights.md` # the room of the last fight, what wording names late gave `docs/engine/pages.md` #
  speed

## tried, and not taken
| what | why not |
| --- | --- |
| an index of each pool's effects by phase | 0.824 of the time before these steps with it, 0.817 without: the lists are short |
| forgetting the next tick less often | 0.852 with it, 0.853 without |
| copying a rotation that repeats the one before | 4.6 to 6% at most if every repeat were known. the third loop has the second's presses and frames in 28% of fights and is paid the same in 18%, but starts from the same state in 0.3%: what differs is mostly read (what is left of buffs, the enemy's statuses, the off-tune bar), so it can't be left out of the comparison |
| not playing the last rotation, and counting the one before it twice | up to 22% of a precompute, but the DPS shown is off in 64% of solves (by over 1% in 20%), and where it only picks the build, 3.3% of solves get another one |
| a member's stay on the field played once and joined into every team it is in | a stay has the usual presses in 94 to 95% of loops, but their frames in 58% and what its hits are paid in 6%. what moves the frames is the Tune Break first (the team fills one bar), then cooldowns and how the member comes in; Energy never (`Regen::need`). hits and hooks, half of a precompute, would still run for each team: the most a kept stay spares is the search for cut frames, about 12%, less the check that it fits |
| a wait for a cooldown moved from the press to before the swap ahead of it | always possible, but DPS moves in 40% of fights, by over 1% in 5.7%, as often down as up: another way to play, not a better one |
| function hooks that say when they apply: a `Trigger` beside the function, and a mask an effect so that a hook the press or hit rules out is not collected | same answers, for 2.9 to 4.2% of one thread's time on 99 teams (1.6 to 2% on 24 page requests native, 4.1% through the WASM), over 74 files (+823 -684) and four new triggers. hook runs that change nothing are 84% of all (25.9M of 30.8M) but only about 9% of the time, with no kit standing out, and most of those left go by a bar, a stack or an earlier press, which what the moment is can't tell. the engine's half without the kits' is 1 to 2% slower, as every `Effect` grows |
