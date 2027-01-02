# resonators
Implementing a kit: how its text becomes presses, gauges and buffs, then naming, units, and where its numbers come from
and how to import them. An echo's casts and data are `docs/echoes.md`; what is still guessed is `docs/kits.md` # gaps. A
kit is one file in `engine/src/resonators/<attribute>/`, written in what `engine::prelude` brings: read a finished one
beside this.

# kits
- the game's code and data, read with the data export, are the source of truth (# sources). wuwalab, iris and the kit text
  on encore or nanoka only support it: where one disagrees with the game, the game wins
- what every resonator of the game is (element, weapon type, body, stats, talents, caps) comes from
  `data/resonators.json`, and a kit writes none of it: `docs/engine/data.md` # resonators
- the plain and perfect dodges come from the data (`docs/engine/transitions.md`), for the model of a form too, by the
  kit's `form(...)` join (Cartethyia's Manifest, Aemeath's Mech). a kit whose own montage changes a dodge (Mornye's forward
  dodge, Galbrena's back one) lists its own, built off `..GROUND`
- everything is a `static` that names only what differs from a default: `Action { ..ACTION }`, `Bullet { ..BULLET }`,
  `Effect { ..BUFF }` (`..PIECE` for what is worn for good), `Resonator { ..RESONATOR }`, `Loadout { ..LOADOUT }`. a kit
  may have a default of its own for conditions, `renames` or an `input_priority` its presses share, never for what the
  export has (# presses)
- a resonator with no kit yet (Chixia, Lumi, Youhu, Yuanwu) has a file with a bare `Resonator` and no loadout. the
  resonators page greys them out (`KITLESS`, `web/src/resonators.ts`)
- implement every Sequence, S1-S6, whatever the kit's `tier` (`Limited`, `FreeS0`, `FreeS2`, `FreeS6`): a free or
  costed-from-S0 kit still has all six, an effect with nothing to read a named do-nothing piece
- `Resonator { ..resonator!(1601, "Taoqi") }` fills in what the file declares, by its type and name, so no kit lists it:
  every `static X: Action`, the inherents `INHERENT_1` and `INHERENT_2`, and the sequences `S1` to `S6`, all six or
  none. its `effect` is a bare one with its name: a kit whose own effect does something writes `effect`. a press is live
  as soon as it is declared: to park one, comment it out
- a loadout's `weapons` list its best signature first and its best standard weapon second: with the weapons box closed
  the solver runs only that one
- what only the pages show of a resonator (colour, release, a gauge shown in hundredths) is in `web/src/game/looks.ts`
  and `web/src/ui/hues.ts`

# presses
- a press's `cast`, `input`, `cast_priority`, `element`, `kind`, `subtype` and `scaling` are those of its first play and
  of each hit in `data/`. nothing stands in for one the data lacks: a kit writes it, as it writes one that is to differ,
  on the press itself and never in a default several presses share. so whatever a kit writes of these is an exception. a
  cast with no input, or damage with no element, type or scaling, stops the build's tests (`Press::new()` in
  `action.rs`)
- what the data mostly lacks: a held Skill or Liberation, a press
  on another button in some state, and all of a hit written by hand
- the cast settles what no export has: the usual `node`, a dodge counter's perfect
  dodge to follow and `input_priority` of 10 (a form's counter, valid beside the plain one, writes 11), and an Outro's `(Concerto, -10000.0)`, which it needs; a Unison one, which
  spends none, writes `(Concerto, 0.0)`. write one of these only where it differs: `node: Node::Forte`
- `Cast` mirrors the game's skill genre (`ESkillGenreName`): ground dodge 6, perfect 7, air 11. `Cast::is_dodge()` is
  true for all three
- a kit's presses are the actions it declares, but for those on `Input::None` or with a `resolve` (an echo's are its
  mainslot's). a press's `input` follows the button the text presses: write it where that is not the data's, as for a
  press the text says is held ("hold Normal Attack in the air", a held Liberation) or one "the next Normal Attack
  triggers" whatever it is cast as
- a press the text gives several buttons lists the others in `also` (`also: &[Input::Basic]`, Lupa's Foebreaker), its
  `input` the one a rotation presses first: it is then what the game gives on each of them. a button that works only
  sometimes is a press of its own, `Action { after: ..., ..on_input(&X, Input::Skill) }` with that button's whole
  condition (Augusta's Uppercut after Warrior's Blade)
- a press nobody makes (a coordinated or field hit, a status tick, a summon, a queued Oblivion) is `Input::None`.
  with no `cast` and no play that is what it gets; with either, write `input: Input::None`. one that brings its owner
  onto the field or plays on it by itself (Brant's flips, Lupa's Set the Arena Ablaze, Hecate's own attacks, a counter
  the parried hit sets off) is `Input::Auto`.
  one that a field left on the ground plays has `field: true`: the log puts its hits under the field
- a perfect dodge is a Dodge press told apart by its cast (`Cast::PerfectDodge`), and picked only against others.
  an Intro (`Input::Intro`), an Outro or `SWAP` (`Input::SwapOut`) and a swap-in with no Intro (`Input::SwapIn`) keep an
  input of their own, for `input_priority`

## presses made from the data
a kit with a `presses!` line is written this way. the kits move to it one by one: `python tools/generated.py list`, with no id,
ranks those that have not.
- `presses!(1102);` in a kit file brings in every press the data has whole, by the handle `data/names/` gives it.
  the kit does not write those, and names them in rotations, hooks and `after` as if it did: `BA1`, `&BA3`. what makes
  them, and when one is not whole, is `docs/engine/data.md` # presses
- a press that needs something the data lacks (a hook, an `effect`, a shot) is a static of the kit built on the data's, with
  only what is added or differs: `static ETERNAL_FROST: Action = Action { effect: ..., ..presses::ETERNAL_FROST };`. it
  stands in for the data's: a generated press that names the handle names the kit's static. its name may differ from
  the handle (`HA4_AFTER_INTRO` on `presses::HA4`). never build on one skill twice but for a form of the first
- a gain or a cost the data dates comes as a bullet of the generated press (`At::Effect`): a kit's `casts` or `empties` for it would pay
  it twice. a press that writes `plays` or `bullets` of its own over `presses::X` takes that list whole, so it says `bullets: &[]` or
  names those bullets again. a Liberation's Energy stays in `casts`, where the Energy a member needs is read
- a press the data does not have whole is there only as `presses::X`, a const, with what is missing in a comment above
  it: `// the kit's to say: ...`, in `engine/target/<profile>/build/phrololab-*/out/presses/<id>.rs`. the kit takes it as it is
  (`static HA: Action = presses::HA;`) or writes over what is wrong. a form of it is a const as well where the kit builds on it
- what a state the game asks for is in the kit is said once, for every press that asks it. a tag, a buff or a skill's next stage is found
  by the `rows` of the kit's effects. where that finds none, behind the id: `presses!(1302, tag(645608518): never)`. it reads
  `<what the data asks>: <what it is here>`. on the left `tag(..)`, `buff(..)`, `skill(..)`, `form(<blueprint>)` or the text the comment has;
  on the right an effect's name, `Need::Least(Forte1, 100.0)` or `Need::Most(..)` (the amount may be a const of the kit's), `always`, `never`,
  `grounded` (so for who stands on the ground), or `own`:
  there only behind the skill whose own play gives it, and no state of the kit's. `[A, B]` is all of them at once, `!EFFECT` is without that
  effect, and `skill(<one>): skill(<other>)` finds the stage of one skill where the other's is kept. for the button tables `never` and `own` also say
  that nobody but the plays gives it, so both are claims about the game: only after the giver was looked for. a `skill(..): never` is not
  made at all, and what the game asks after it is kept from where it stands. a second skill that is the same press in all the kit reads is joined
  to it: `skill(<second>): skill(<first>)`, and its branches are other ways to the first's press
- a press that another begins by itself is made with `begun` in place of a button, behind each skill whose `hands` name it
  (`docs/extract/actions.md`): `Input::Auto`, a row, hits and hooks of its own, and no place in a rotation. a kit builds on it as on any, and
  writes no `after`, input or queueing hook for it. each other way it comes about is a form, `<HANDLE>_BEGUN`, with its own condition and frame.
  where its plays differ on the ground and in the air, those of the stand the press behind it ends in are taken, and one that may end in either gives a way for each
- a tag the game counts (`count(..)`) is an effect with so many stacks, found by its `rows` or said as `count(<tag>): THE_EFFECT`; or a
  bar, `count(<tag>): Need::Least(Forte2, 1.0)`, where one of the tag is so much of it
- `forte2: Forte1`: the bar the data calls Forte 2 is what the kit keeps in Forte 1
- a state nothing here can bring about is a join as well: `aiming: never`, or `tag(..): never` for a Sequence whose hits the kit writes
- the form she is in is asked as the tag that puts her there (`CharacterMorphComponent.morphTagTypeMap`), so the effect with the `rows` of
  its giver is found as for any tag
- how high she must be, `above(1000): never`, holds only while no rotation takes her there: `python tools/heights.py` walks the best
  builds and says which stated height a rotation breaks, or comes near. run it after a change of a rotation that climbs
- each way a press comes in has a handle of its own (`docs/engine/data.md` # presses). a rotation names the first of a button's, and the fight takes the way
  that is valid there (`ways`): on the ground or in the air, behind what comes before, in the state or sequence she is in. a way by its own
  handle is that one alone
- `node` is the game's link of the skill to its talent. a kit whose hit reads another writes `node`, and why in `docs/kits.md`
- a default all its presses share, such as `renames`, goes there too: `presses!(1407, ..CIACCONA_ACTION)`
- the kit still writes the Tune Break, a hit from the field, and which Intro is hers where the data has several
- moving a kit onto it: `python tools/generated.py list <id>` has the joins to say and what differs. write what the `kits`
  command says before and after, and hold them against each other with its `compare`: `made` and the conditions of every press.
  a press the generator calls whole can still differ from the one written by hand, which is then a question for the game
- `tests/rows.rs` refuses a press that such a kit writes by hand, or takes as it is, where the data has it whole

## the Outro made from the data
a kit with both lines has its Outro too, by the name of its text (`WINDCALLING_TUNE`), and its buffs with it.
- a static of the kit whose `rows` name one of its rows stands in for that buff, as it does for a piece's
- one that is not whole is only there as `presses::<name>`, with what is missing in a comment above it, and the kit builds on it
- those still by hand are listed in `docs/pending.md` # Toward the full export

## picking by the tables
the button tables (`docs/engine/data.md` # button tables) say which press a button gives, before the presses' `after`, `holds`, `lacks`,
`needs`, `cast_position` and `input_priority`. the fields stay written: they answer where the tables do not, and part several presses of
one skill on one input, where both have to hold. which those are is in `docs/pending.md` # Button tables.
- a fight that stops with `hangs on <tag>, which neither the data nor the kit says` wants the giver found or a join. a join
  is written only where a rotation reaches it
- what an ability picks by a value of its own (a blackboard) reaches the tables as a state the kit gives at the cast, whose `rows` name the
  tag: Iuno's `KEEPS_MOONBOW1` and `_2`
- a hold that goes on by itself through several stages of one skill has those stages on `Input::Auto`: no button gives them (Jianxin's shocks)

## sequences and inherents made from the data
a kit with a `pieces!` line has its sequences and inherents from `data/`, by the names `resonator!` takes: `S1` to `S6`, `INHERENT_1` and
`INHERENT_2` in the order of the skill tree.
- `pieces!(1402);` brings in each one the data says whole, with the buffs and cooldowns it gives. the kit does not write those, and names
  them as if it did (`Trigger::Held(&S3)`). how they are made, and when one is not whole, is `docs/engine/data.md` # pieces
- one that is not whole is there only as `pieces::S4`, a const, with what is missing in a comment above it (`// the kit's to say: ...`, in
  `engine/target/<profile>/build/phrololab-*/out/pieces/<id>.rs`). the kit reads the text and the rows, then takes it as it is
  (`static S4: Effect = pieces::S4;`: what is missing does nothing here), adds to it (`Effect { on_hit: ..., ..pieces::S4 }`) or writes its own
- a static of the kit stands in for the data's of that name. so does an effect whose `rows` name a buff's row, whatever it is called: a piece
  that gives the buff gives the kit's. that is how one buff alone is changed: `static S6_TEAM: Effect = Effect { ..., ..B1602.buff(<row>) };`
- `nothing in the data answers to it`: the sequence is a tag, or a name, that no row, press or play asks for. what it does is in code the
  export does not read, or is nothing a fight has, such as a heal
- a press asked by a skill's id is every press of the kit with that skill, its forms too
- a tag or a buff the kit calls otherwise is a join of `presses!`, or behind the id where the kit has none: `pieces!(1402, tag(..): never)`.
  where another effect of the kit's names a row with that tag too, a piece asks for either (Aemeath's Instant Response and her S1's)
- an inherent whose rows only its text tells (`byText` of `nodes/`) has those she holds for good, and a sequence those of `noted`
- moving a kit: `python tools/generated.py pieces list <id>` has each piece, what stops it and what differs, `pieces count` all kits. what it
  calls alike is deleted, with the buffs only that piece gave. hold the `kits` command's answers before and after against each other with
  `compare`: it follows each effect through all it gives, and names the rows no longer said
- a difference is a question for the game. until it is settled the kit's own stays

## conditions
- a cast's condition is its condition fields, all of them met: `after`, `after_casts`, `cast_position`
  (`docs/rotations.md` # chains and positions), `holds`, `lacks`, and `needs`: `Need::Least(bar, n)` and
  `Need::Most(bar, n)`, both inclusive, on `Forte1`.., `Concerto`, `Stamina` (a cost brings its own:
  `docs/engine/fight.md` # stamina) or `Offtune` (the target's bar: a Tune Break's full one). a press cast where they
  aren't met stops the fight
- so many stacks of an effect is `stacks: &[StackNeed::Least(&X, 2)]` or `StackNeed::Most(&X, 2)`, both inclusive, counted on whom
  `holds` finds it: both of one number for exactly that many. one or more is `holds`, none is `lacks`. it takes the place of an
  effect a stack, and of a hook that hands out a second one at a count
- how long a held input is down before it gives the press comes from the resonator's own blueprint (`docs/engine/transitions.md` #
  how long a hold is). `hold: 45`, in frames, is for what the button's time does not say. a charge that only
  grows while the button is down is that length: each zone it has to reach is a press of its own, a form of the first, with the
  stacks or states that open the zone sooner (Sanhua's `DETONATE_WITH_CLARITY`). a charge that has a montage plays it ahead of the
  release: `plays: &[charge.during(0, 12), release.later(12)]`
- take a condition from text that gates the cast ("when X is full, Heavy Attack is replaced with...", "requires full
  Concerto", "with 4 Meta Vectors"), never off what it spends: "consumes all X" alone is a spend. Iuno's Absolute
  Fullness needs a full Concerto and spends none; Hsin's Stilling All Horizons needs an empty Forte 2 and empties it;
  an Outro's is filled in (# presses). energy is never a condition
- a state the cast needs (a stance, a summon, a "replaces the next Heavy Attack" window) is `holds: &[&X]`, held by her,
  the team or the target as the cast finds it. one buff per cast: a state that only stands inside another is in that
  one's `lost_with_it` (it ends with it) and the cast requires the inner one. a state kept in bits or a count is a buff
  kept in sync where the store is written (Buling's pair tags)
- a field never ORs: a press reached two ways is two presses, one a form of the other and in its `ways` (Sigrika's `BA2` and
  `BA2_OTHERWISE`)
- a second skill the same in all the kit reads is not a second press: one press stands for both (a mid-air twin, by naming
  no `cast_position`)
- a press never reads its own cooldown: that is part of what makes it valid to pick or search (`Fight::ready()`), and a
  written press waits it out
- a press the game takes only in the window of the skill playing, or once that has ended, is `in_window: true`
  (`docs/engine/transitions.md` # priority): every path to it in the role's input blueprint asks `window` or `ended`
  (the data export's `combat/inputs.json`). write it where its `cast_priority` would cut the press it follows before that
  one's `chain_frame`: Hiyuki's Iai casts at 7 and holds 3 from frame 8, so one Iai would cut another there and not at
  its window, 41. a chain at one priority needs none, as equal priorities wait for the window already. no flag given at
  the cast and lost at the end stands in for it
- a tag a skill holds as it runs, which another press asks for or against, is an effect that lasts `WHILE_IT_PLAYS`
  (`resonators/shared.rs`) and is lost to any other cast. `at_end` is no end of a skill: it fires where the chain opens
- a press the game can't separate from another by state (a parry, a hit landing) is listed for the user, not guessed

## which press an input makes
- `input_priority` (default 0): of the presses on an input whose conditions hold with a charge ready, the highest comes
  out, and any below it is invalid there. no two may be valid at one priority. nothing checks that: where two are, the
  one declared first in the file comes out, so moving a press can change which. held presses of different `hold` may share one: a
  rotation names the length it means
- the order is the game's own: `look.py <slug> inputs <input>` lists an input's branches, and the first that holds is
  what the press gives. a press of a higher branch gets the higher priority
- a press the text says replaces another ("when X is full, Heavy Attack is replaced with Y", a stage that follows stage
  n−1, a stance's Basic over the plain one, Carlotta's Imminent Oblivion over Containment Tactics while ready) sits one
  above it. the replaced press names none of it: no `lacks` of the stance, no
  `Need::Most` under the replacer's `Need::Least`. those stay only where no press takes the input instead
  (Lucilla's Skill in Reminiscence)
- a bar the replacer needs is its `Need::Least` at the cast's cost or the cap; a press that needs an empty bar
  `Need::Most(Forte1, 0.0)`
- a special follow-up ("Basic Attack after the Liberation casts ..."), every dodge counter included, lists what it
  follows in `after` and sits well above the plain press there (10)
- the defaults (the plain dodges, the jump, the glide, `SWAP`) are -1 or lower on every list and never declared by a
  kit. a kit's own dodge or break is 0

## swap-ins
- the skill cast on arriving with no Intro is named by the client per role, for the ground, the air and each state;
  never guess it from the pressed string. the data export's `calc_export/engine/fullkit.py beta <slug>` prints
  each with its conditions, its frames and the pressed skill it copies. run it first for a new kit: it prints
  every skill's frames too, and its other sections are still TODO and name the file to read instead
- `also: &[Input::SwapIn]` where X's own conditions are already the game's; else `Action { cast_position, holds, lacks,
  ..on_input(&X, Input::SwapIn) }` with the game's condition whole, as `on_input` keeps none of X's. `after` reads true
  on an arrival, so a Basic 2 needs no `after` dropped, but a chain stage kept while off field needs a buff to tell it
  (Jinhsi's Incarnation, Cantarella's Phantom Sting)
- where the swap-in has frames of its own, or its damage row is no press's, it is an action of its own on
  `input: Input::SwapIn`, a form of the press it stands for where it stands for one (Baizhi, Carlotta, Verina)
- a press that ends a performance on return (Lily's Wake Up) is no swap-in unless the client names it (Phrolova's
  Curtain Call): it keeps its own input alone (`docs/engine/transitions.md` # dodges and swaps)
- a state the client has no branch for casts the plain swap-in, never the state's own press (Lingyang's Striding Lion,
  Jiyan's Qingloong Mode)

## tune break
each weapon class has its own default (`class_break()` in `mechanics.rs`), used where the kit has none. a kit whose
"Tune Break Skill" differs declares `tune_break(frames, motion stop, &[break_hit(at, commit, mv), ...])` (every
break is on `Input::TuneBreak`, valid only on a full bar), one a form where it depends on the form, told apart by
`holds` and `lacks` (Aemeath's Mech, Cartethyia's Fleurdelys)

what a press does to the Tune Break button (`docs/engine/fight.md` # the Tune Break button) comes with its data, as
`clearsBreak`: the frame before which its hits don't bring the button back, or `false` where it leaves the button up.
with none, a press with a `timestop` or a transform clears it and one without leaves it. the moves whose data differs:
- `false`, a time stop with no cutscene camera: Lupa's Nowhere to Run!
- `0`, a cutscene camera with no time stop: Mornye's Inversion, Qingxiao's Heavy - Stringblade, Calcharo's Necessary
  Means
- a frame, a tag that keeps the button away for that long: Anna's Pyre of Desire and Eclipse, Hiyuki's Bitterfrost,
  Hsin's Pillars Aligned and Illumining Form Intros, Lynae's To a Vivid Tomorrow!, Suoming's Engraved Heart

an Outro has none: its tag lands once the character has left

# gauges
- NEVER invent missing forte values: read them off the game's damage rows (`SpecialEnergy1`..`5`) and buffs (# sources)
- forte deltas go on the bullet that banks them (its `gives`) or on the cast (`casts`), never via
  manual set calls. forte, concerto or energy a kit lists elsewhere for a cast goes directly on that action too
- they can go negative when spent, so there is no floor. the *ceiling* is the import's cap, or the kit's `max_forte`
  (`docs/engine/data.md` # resonators), and
  only bites when a cast spends: the spend starts from the cap, not from the overrun. a gauge whose real ceiling moves
  with state (Zani's Blaze: 100, 150 in Inferno Mode) declares the higher one and clamps the lower itself
- a cast that drains a gauge whole ("depletes all", "consumes the whole bar") sets `empties: &[Forte1]`: the gauge
  zeroes *ahead of* that same cast's own `casts`, so `(Forte1, 200.0)` beside it lands on 200. a drain that is
  **conditional** (only while some buff is held) can't use it: declare the cap as a negative delta (`(Forte1, -200.0)`)
  and clamp to that cap in the cast's own `on_cast` (`if f.forte(1) > 200.0 { f.set_forte(1, 200.0) }`) so the delta
  lands exactly at 0. never a bare `f.set_forte(1, 0.0)`

# buffs
- every `static` effect says what it stands for (`tests/rows.rs`):
  - the game's row, its numbers read from the import: `..B1105.buff(1105001033)` (`docs/engine/data.md` # buffs)
  - rows named by hand, each with its kind: `rows: rows(&[buff(11070510001), passive(1511710007)])`, for a state that
    pays nothing, a row the import lacks, or one whose stat the effect reads with `.line()`. `skill(..)` and
    `bullet(..)` are the other tables
  - `rows: rows(&[tag(-730755823)])`: a state no row holds, by the id the game's code uses for its tag
    (`GameplayTagDefine`: the hash of its name, through `RemapTagIdMapInternal` where the name is shipped hashed). it is
    the answer only where the same things give, take and ask for the tag as for the kit's effect
  - `rows(&[])` is one not found, listed in `docs/kits.md` # gaps
  - a piece that does nothing names none. a press's own `effect` isn't asked
- a resonator's Matrix buff is named in the data export's `db_NewTower.db`, table `newtowerrole`: 9102000101 is the 25%
  one, 9102000102 the 20% one
- a field written over `.buff()` is a difference on purpose. where it departs from the game it is in `docs/kits.md`
  ## departures from the game
- stats go in `stats: &[(DmgBonus, 20.0, AERO), ...]` (`ANY` where they have no tag): a buff's pay while held, a press's
  on its own hits, a worn effect's always. `when` gives them a condition and `per_stack: true` multiplies them by the
  stacks, on any effect. stats that need more than one condition are `pays: &[Pay { when, stats, ..PAY }, ...]`
- a condition is a `Trigger`: `Cast`, `Action` (presses), `Bullet(&press, i)`, `Type`, `Held(&buff)`, `Team(&buff)`,
  `Enemy(&debuff)`, `Stacks(n)`, `Active`, `SwapOut`, `Inflicts`, `Applied`, joined by `All`, `Any` and
  `Not`. what none of them says is `If(|f| ...)`, or `Inflicting(|f| ...)` where it asks what was just put up
- what an effect does to buffs, gauges and the queue is a `Change` in `at_cast`, `at_hit` (on a bullet too),
  `after_hit`, `at_end` or `at_start` (of combat): `Change { when, takes: &[own(&BUD)], gives: &[own(&ECLIPSE)], gains:
  &[(Forte1, 30.0)], plays: &[&PING], ..CHANGE }`, done in that order. a list of
  them goes one after the other, each reading its `when` as its turn comes
  - `own(&X)` is the holder's: one stack to give, all of it to take, `.n(15)` fifteen, `.each()` one for every stack its
    trigger asks was put up, or else one for every stack the change takes, and none where it takes none. elsewhere it is `team`, `each`
    (one to each of the team, which each loses alone), `enemy`, `next` and `qte` (`docs/engine/fight.md` # handoffs)
  - which side each runs on, and the function beside it, is `docs/engine/fight.md` # sides of a press
- one form for each thing the game does:

| the game | the kit |
| --- | --- |
| on a skill's start: `SkillStartBuff`, a trigger on it | `at_cast`: the press's own, or the piece's with `when: Trigger::Action` or `Cast` |
| on a skill's end: `SkillEndBuff`, a trigger on it | `at_end` |
| a buff gone at a skill's end: `EndRemoveBuffIds`, `SkillBuff`, a row its `SkillEndBuff` removes | `lost_at_end` on the buff |
| the same, where it pays that skill alone | no buff: `stats` with a `when` |
| a trigger past the damage, a row that spends itself (`ExtraEffectRemoveStackNum`) | `after_hit` |
| a bullet's buffs on hit | that bullet's `at_hit` |
| a montage's notify | a `Bullet` at its frame, `element`, `kind` and `subtype` `NONE` |
| a gauge passing a value | whoever asks reads the bar (`needs`, `Trigger::If`). where the state stays on, it is given at the next cast |
| a time, a period, a cooldown | read from the row, exact: `docs/engine/data.md` # periods and cooldowns; a field's or a summon's from its bullet, in frames: # bullets. which is which: `docs/engine/fight.md` # timers |
| a permanent row that asks for a damage id or a type | no buff: `stats` and `when` on the piece |
| used up by the next X, or removed as X starts | on the buff: `lost_at_cast` X. for one stack, or with something given for it, a `Change` on the buff that takes its own |
| a tag a montage holds on some of its frames, which shuts another press | an effect given at that press's cast, `rows` the `tag`, `duration` those frames; the shut press `lacks` it. `lost_at_cast` names what stops the montage (`Trigger::If`: a dodge, a Skill, the Tune Break): a `Not` of her presses would take a proc, an Echo or a queued play for one |
| a tag a montage puts on at a later frame, which opens another press | an effect with the tag's row and its frames, given by a `notify` bullet (`resonators/shared.rs`) where the press was `NOT_CUT`; the opened press `holds` it, and where a buff gives the tag too `presses!` joins it as `own` |
| one state for another, or what a bullet's row removes | one `Change` that `takes` and `gives` |
| goes with another buff; is removed off the field | `lost_with_it` on the other; `lost_on_swap` |
| works only on field, off it, in a form or out of one (an ongoing tag, `BuffAction` 5 to 8 and 13 to 16) | nothing: `.buff(id)` has it. for an effect that writes the rest itself `sleeps: B1105.sleeps(id)`, for a part of one `when: B1105.works(id)` (`docs/engine/fight.md` # asleep) |
| set off by a status laid | `grants`, with a trigger that asks what was inflicted. nothing else goes there |

- anything the forms don't fit is a function (`apply` for stats, `on_cast`, ...: `docs/engine/fight.md` # sides of a
  press)
- an inherent that applies only to specific actions = a buff added and removed on just those actions
- what the log writes for a buff whose stacks are no plain count is its `shows` (bits, slots, a name alone)

## wording
- "lost on swap / switching out" = `lost_on_swap: true`: lost on the swap-out action, the Outro's cast or the `SWAP`
  after a swap form (the swap form itself pays in full); "while on field" = the row's own rule (`works` in
  `data/buffs/`), `Trigger::Active` only where no row has one: `tests/rows.rs` refuses it beside a row that has. a
  hook that asks `f.is_active()` asks where whoever acts is, not its holder
- a buff lasts its stated `duration`; with none stated it is permanent
- "DMG Multiplier increased by X%" is read off the damage rows, never off the text, which words a multiplied and an
  added amount alike. compare the plain row with the one the state picks (`branches`, a play's `held`, or a bullet
  named 共鸣N in the role's `DT_ReBulletDataMain`):
  - the row grows by a ratio: `MulMv`. it grows by points: `AddMv`, 100 a percent point
  - a per-stack amount is in the row itself (`formula` 1: `formulaParams` name a gauge and the points each adds):
    `AddMv` per stack, so that a Sequence's `MulMv` multiplies it too, as its row does
  - two `MulMv` on one hit add up. where the game's rows multiply, one of them is an `AddMv`
  - no row at all, but a buff on `DamageChange...` (attribute 15 in a SnapshotModify): `DmgBonus`
- "all active resonators" = no stat on inactive actions; "all nearby resonators" = applies even when inactive
- "all attribute dmg bonus/amp" = plain dmg bonus/amp, no tag
- a team buff scaled by the applier's own stats: assume the maximum threshold is met
- "when X enters combat, ... (cooldowns reset / gauge restored). This effect can be triggered once every Ns" = a
  start-of-combat effect (`at_start`, `on_start`), fired once: never again on a loop or an intro; ignore the cooldown

# naming
- a press's name comes with its last play, from the game's text (`docs/extract/names.md`), in three parts: the move, its
  stage and a note. a kit writes `name:` only where that isn't the one to show, or on a press with no play that has one:
  `named("Twin Thunders")`, `named("Moonbow").stage(2).note("S6 Blast")`, or `noted("Hold")` for the data's name with
  another note
- the prefix is put on from the press's `cast`, as in `Basic - Umbra 1` or `Dodge Counter - Moonbow`, with `Forte` in front of any press in `Node::Forte`. a kit's own dodge
  or jump press is `Cast::GroundDodge`/`Cast::AirDodge`/`Cast::Jump`, whatever damage type it deals
- the log joins the stages of one move played in a row: `Umbra 1` to `Umbra 3` read `Umbra 123`. so a stage is never written
  into the name's text, and a note takes none out of its run: the line says each once (`Umbra 34 (After Skill)`)
- the item of a press the data has is its `handle` there: `BA3`, `CLARITY_OF_MIND`, `UMBRA_PLUNGE` (`docs/extract/names.md` #
  handles). another input's form of it adds the input: `BA3_HOLD`
- mid-air presses are Basic Attacks: `Cast::Basic` with `cast_position: Midair` reads `Mid-air` (no "(Mid-Air)"
  suffix), so `Trigger::Cast(&[Cast::Basic])` already covers them; there is no mid-air cast type, so a "mid-air attack"
  clause names its presses with `Trigger::Action`; mid-air heavies/dodge counters keep their own cast and carry
  "(Mid-Air)" in the name
- a plunging attack is a mid-air press too (its move's name and `Plunge`: `Frigid Light Plunge`), and a "mid-air attack" clause lists it
  alongside the aerial chain, unless its cast is not Basic (`Undying Sunlight: Plunge`, a Skill)
- every dodge counter is `Cast::DodgeCounter` and takes its chain's name (a bare one the basic chain's:
  `Captain's Rhapsody`)
- two presses that play different skills never show one name. the plain form keeps the bare one, and a variant says what
  sets it apart in brackets after the number, by the branch that gives it: `(After <move>)` where it follows one, by its
  cast where the kit has no other (`Umbra 3 (After Skill)`, `(After Heavy)`, `(After Intro)`, `(After Dodge)`), else by
  its name (`(After Standard Defense Protocol)`); the button or stand (`(Swap-In)`, `(Hold)`, `(Mid-Air)`); or the state it asks for
  (`(S5)`, `(Lunar Cycle)`, `(Painter's Delight)`). presses that play one skill in two states keep one name
- extras after the name go in parentheses: `(Charged)`, `(Hold)`, `(Follow-Up)`, `(S6 Blast)`; sub-moves after a colon:
  `Thrum: Aero Plunge`. a press cut into a swap keeps its cast's name: its tag marks it
- an action with no cast (a coordinated hit, tick or field) gets no prefix, so write the source it belongs to:
  `Liberation - Marcato`
- a buff's name is `Resonator: Buff`, a weapon's its passive after the weapon (`Blazing Brilliance: Crimson Phoenix`)

# units
every gauge value is a whole number; one that needs decimals means the gauge needs a finer scale, never a fraction

| value | engine units |
|---|---|
| energy, concerto | ×100: a full Concerto bar is 10000 (`FULL_CONCERTO`) |
| MV | ×100 of its percent: 22.06% = 2206 |
| off-tune | ×10000 |
| stamina | ×100: a full bar is 14000, a dodge -2000 |
| forte | the import's own; a gauge a page shows in hundredths is in `HUNDREDTHS` (`web/src/game/looks.ts`) |

# stamina
- a press's cost is the skill's `StrengthCost` in the client's `DT_SkillInfo` (the data export's `sk`), signed as
  there; a press with none has none in the data either (most Forte heavies). the plain dodges and perfect dodges carry
  theirs
- the data brings all three: the cost, the gains and spends after the cast (`stamina_gains`) and the drains and
  regen stops (`stamina_rate`), those of a buff that works in a state the press holds (Iuno's Lunar Cycle, Mornye's Wide
  Field) and of the play its skill goes on to as it ends (Camellya's hang) among them. the kit writes one itself only
  for a press without generated frames or a refund that depends on a state (`f.add_stamina()` in the hook of what gives
  it)

# sources
the source of truth is the game's own code and data. the others are for cross-checks and for what the game's data can't
settle yet: where one disagrees with the game, the game wins. what only a supporting source settles goes in
`docs/kits.md` # gaps. the in-game text is support too: where it and the code differ, the kit does what the code does
(`docs/kits.md` # where the game's code and its text differ)

## the game (the data export)
`CLAUDE.md` says where it is: read its `CLAUDE.md`, README and `docs/` first. under
`export/out/<build>/`:
- `combat/frames/<slug>.json`: every skill's plays, with hits, priority, windows, blocks, gates and effects.
  `data/actions/` is written from it (# generated frames)
- `combat/kits/<slug>/configkit.json`: damage rows (`RateLv[9]` the level-10 MV, `Energy` and `ElementPower` ×100,
  `WeaknessLvl` the off-tune, `SpecialEnergy1`..`5` the gauges, `branches` the row a state picks), buffs (duration,
  stacks, tags, effect), passives (what triggers one) and the in-game text of the kit and its Sequences
- a button's skill by tag (`skillbutton`, the configkit's `buttons` and `when`) is the icon and cooldown it shows
  (`SkillButtonData.RefreshSkillId`). what a press casts is in the role's `BP_Input_*`: Buling's button names the other
  heavy for each of her four tags, as its letters A and B stand for Thunder and Mountain in the tags and the reverse in
  the skills' names
- `decompile/cs/`: the client's C#, for how a rule works. name the class, buff or asset a finding rests on
- an effect marked `server-only` runs on the server: the client holds its parameters alone, so how it runs is a gap

## wuwalab (supporting)
`https://api.wuwalab.com/api/app/characters/<slug>` (e.g. `.../characters/lynae`): stats, `abilities[*]` frames and
hits, per-hit resources, buffs.
- **forte there is raw points** (`abilities[*].on_cast_forte_N`, per-hit `hits[*].forte_N`), while
  `motion_value`/`energy`/`concerto` are ×100 and `off_tune` is already engine units: check one field against a number
  the kit text states before trusting the rest
- its per-hit energy/concerto/off-tune/forte win over the kit's, but only where its hits' MV totals the kit's: it lists
  a repeated hit once (Lucy's Stage 1 is `12.15%*6+48.59%`, wuwalab shows two hits) and leaves out folded-in hits
  (Shorekeeper's Illation butterflies). a mismatch keeps the kit's values
- an all-zero resource there is missing, not zero; a Liberation's negative cast energy and an Outro's -100 concerto are
  the engine's own spends

## iriscalcs (supporting)
`iriscalcs.moe/characters/<id>` is a client app; fetch its data the way `tools/iris/fetch_iris.py` does, never by
hand. its `call(fn, data)` GETs `https://iriscalcs.moe/_serverFn/<fn id>?payload=<seroval JSON>` with a browser's
headers (`HEADERS`: User-Agent, `x-tsr-serverFn: true`, `accept`, `Referer`, `sec-fetch-*`) — plain curl and
WebFetch get a 403 — and `decode()`s the seroval answer (`t:0`/`t:1` a value, `t:2` a constant, `t:4` a
back-reference, `t:9` an array, `t:10`/`t:11` an object). the payload is `{ t: ser({ data }), f: 63, m: [] }`.
three functions, ids in `FN`:
- `pages`: the character list (`roleId`, `name`)
- `page` `{ roleId }`: its `modes` and `version`
- `frames` `{ roleId }`, plus `skillBranch: mode.id` once per mode where `modes` isn't empty: the frame data

for one kit, import the script and call those three (its `main()` fetches every character into `data/iris/`, and
it imports a `fetch_frame_sheet` this repo lacks: stub it). the fn ids change with a deploy: where a call fails,
take the new ones from the page's own Network requests. `frames` answers `{ forteGauges, skills }`. its frames
count from 1 (a hit wuwalab has at 46 is at 47): the script's `ability()` moves each hit's `frame` and `keptFrom`
back one to wuwalab's count from 0, and totals, cancels, windows and marks already match. its `totals.onCast`
energy leaves out a Liberation's cost. `skills[*]` is one ability:
- `end_skill` = the frame of its priority-0 mark, else `totalFrame` (no `chain_frame`: # frames); `cast_priority` =
  `priority`; `marks[*]` (`kind: "priority"`) are the rest of `anim_priority` (`&[(0, priority), (frame, p)]`)
- one bullet per `hits[*]` at its `frame` − 1 (the real one, not `gameFrame`), `commit` = `keptFrom` − 1
  where they differ; each hit's `damage.motionValue`/`offTune` must agree with the kit's row (a mismatch
  keeps the kit's)
- `windows[*]` `time-stop`/`motion-stop` are `timestop`/`motion_stop` `Some((start, end))`, `no-swap` is `blocks.swap`
- `totals.forte[*]` per `attribute` (one per `forteGauges` entry, in the order of the Forte caps) is the press's
  gain/spend; `totals.onCast` its cast energy/concerto (×100 here); `cooldown` is seconds
- `reach` says what a press follows (`after`), `swap: true` marks a swap-in press of its own

## encore and nanoka (supporting)
the CDN json below 404s now (ww.nanoka.cc is a client app). encore.moe carries the same game data:
`https://api-v2.encore.moe/api/en/character/<id>`, `Skills[*].DamageList[*]` = one hit (`RateLv[9]`
level-10 MV, `Energy` ×100, `ElementPower` = concerto ×100, `WeaknessLvl` ×10000 = off-tune) and
`Skills[*].SkillAttributes` = the rows ("Stage 1 DMG: 12.15%*6+48.59%", "Concerto Regen: 7").
the old CDN notes, for when it returns — the damage table is client-rendered, read the json, not the html:
`https://static.nanoka.cc/ww/<ver>/en/character/<id>.json`, `<ver>` from a page's `data-url` —
**a page carries more than one, so take the highest** (3.7.3 on the page now, beside a stale 3.6 — though the CDN
already serves 3.7.4, so probe one version up), and the CDN keeps old directories that are earlier betas rather than
earlier patches. `<id>` 1101-1610 (404s on gaps). plain curl works for the json; WebFetch gets 403, and the html needs a
browser UA or it comes back empty.

- `skill.damage[*]` = one hit: `rate_lv[9]` = level-10 MV ×100, `energy` ×100, `element_power` = concerto ×100,
  `weakness_lvl` = off-tune in engine units
- match against `skill.level[*]` rows: `param[0][9]` is the row text ("22.06%*3+33.08%*2") — resolve each term to its
  damage entry, multiply, sum. an engine action = the 1-4 rows summing to its MV. more than one distinct answer =
  unmatched, don't guess
- lv90 Base HP/ATK/DEF (the kits have them from `data/`: `docs/engine/data.md` # resonators) are `stats["6"]["90"]`'s
  `life`/`atk`/`def`, unrounded; the flat Tune Break Boost is `stats_weakness.weakness_mastery`
- a buff's duration is read from its row (`docs/engine/data.md` # buffs). it is never in `skill.desc` — it is a
  `skill.level[*]` row named "<Thing> Duration", and a `{n}` the text never substitutes is usually it

# frames
a pressed action's lengths, windows and hits come from the game's export (# generated frames). only a press it lacks is
timed by hand, off wuwalab, iriscalcs or a frame table the user pastes (the same columns): it then writes its
`end_skill`, its `chain_frame` where it has a window, and its `bullets`. with no source, list the row's bullets all at
`end_skill` and add the press to `docs/kits.md` # by hand, with a reason. a field's own bullets and coordinated or
response ones (no `cast`) take neither length. the engine field for each, with wuwalab's name for a press timed by hand:

- `chain_frame`, `break_point` and `end_skill` (`docs/engine/transitions.md` # the window and the end) come from
  the data export's frames (`export/out/<build>/combat/frames/`, its `docs/game/framecount.md`): `next`, `breakPoint`
  and `end`, `length` where a play has no `end`; a window on or past the end is left out. only a play has a
  `break_point`. wuwalab's `total_frames` is one number for both, most often the window: with only that, write it as
  `end_skill` and say so in `docs/kits.md` # by hand, with a reason
- `field_frames`, how long a swapped-out member stays (`docs/engine/transitions.md` # dodges and swaps), is the export's
  `stay`. it is `end_skill` by default: write it where the two are more than 3 frames apart
- one bullet per hit, never merged: its `at: At::Frame(n)` = `hits[*].frame` and its `commit` = `hits[*].commit_frame`
  (left out where the two agree). its MV, Energy, Concerto, off-tune and Forte are the kit's own totals shared out by
  wuwalab's per-hit weights (the game's damage rows win)
- `timestop` / `motion_stop` are `(start, end)` frame ranges, the end not in them: `time_stop_start`..`time_stop`
  (`motion_stop_start`..`motion_stop`), `end - start` frames from `start` (`(10, 100)` = 90). a table's `5-37F` tag is
  `(5, 37)`, a bare `122F` `(0, 122)`; a kit with neither writes `(0, n)` as a placeholder. a zero stop is left out
- `events[*]` are the ability's non-hit happenings (an infliction, a stack gained, `resource_gain`). one on a hit's
  frame is part of that hit: its effect goes in that bullet's own `at_hit`, its gauge in its `gives`. one between hits
  stays where the kit already has it, for now
- `anim_priority` = `priority_timeline` whole (`[[0,10],[163,2]]` -> `&[(0, 10), (163, 2)]`): a frame listed twice keeps
  the tier listed later (Schemata of Runes' `[[0,9],[0,5],...]` is `(0, 5), ...`); its 0 windows and the windows on or
  past the last frame stay, for the record
- `cast_priority` = `skill_priority`; 0 over an all-0 timeline is missing, not 0. none on an off-field hit or an Outro
  with no animation. a press with no priority there takes the usual one for its kind (below), held its whole length
- `blocks.swap` = `no_swap` (`docs/engine/transitions.md` # blocks), left out where it is 0. a `timestop` holds no swap
  by itself. a kit wuwalab lacks takes its `motion_stop`'s end
- a press's cooldown comes with its play. two presses on one button share a `static ...: Cooldown`, named in the
  `shared_cooldown` of each and read from the skill, as is its `upgrade`, what a Sequence makes of it; a gap between two
  answers, a tick and a next stage's window are read too (`docs/engine/data.md` # periods and cooldowns).
  `cooldown: Some(Time::frames(60 * s))` only for one the data lacks, off the text's "... Cooldown" row
- an effect's "once every Ns" that enhances a cast with its own damage rows (Suisui's Sky Over Water) is that cast's
  own enhanced action, above the plain one, that `lacks` a state it gives for those seconds. the rotation names the enhanced one
  and waits for the state to be gone where a player would. on an Intro that holds the Outro into it

## generated frames
a kit reads its frames from `data/actions/<resonator id>.json`, which the data export writes from
its frames, never edited by hand:

- its `calc_export/calcdata/bin/calcdata.exe actions shorekeeper` (or `1505`) writes the file, without a name every
  resonator's; `--build beta` reads the beta export (live by default). its `docs/game/framecount.md` covers the export itself
- a play's key is `"<skill id> <montage>"`, with ` midair`, a tag or a number behind it only where one montage plays out
  several ways. the export already holds hitlag, travel over 250 cm and frames held by a motion stop
- `plays: &[play(M1505, "1505001 AM_Attack01")]` gives the press its cast and input and every hit of the play: frames,
  MV at level 10, element, damage type, subtype, scaling, Energy, Concerto, off-tune and Forte. the kit writes the
  conditions and hooks. a key the file lacks fails the build
- `bullets` lists only what the kit adds: `Bullet { at: At::Hit(2), at_hit: ..., ..BULLET }` puts the effect on the
  play's second hit (`-1` the last), and a number written there stands over the file's. `At::BehindEach(n)` is a bullet
  n frames behind each of the others
- a play that hits otherwise in some state has its own key, with the tag behind it (`"1511003 AM_Attack03 极限闪避反击"`,
  Lucy's dodge counter): point the action at that key before writing numbers over the plain one
- a press of several montages lists them in order in `plays`: priority runs on from one
  to the next, its cast priority and blocks come from the first (the blocks from the last where it has any), its lengths
  from the last, and a time stop spans them all
- `.later(n)` starts a play n frames after its press, `.during(from, to)` and `.from(n)` play part of one, where another
  goes on or it is let go
- hits that a bar picks as they are let go come with the generated press ([fight.md](engine/fight.md) # a press's hits that a bar picks). The bar
  is asked on the hit's `launchFrame`, or its commit where it has none
- hits another body deals in the same press (Calcharo's phantom, Ciaccona's Vision) go in that list with `.apart()`: no
  cut of the caster's stops them, and the play's own length and gains are left out. the generator writes them where the body begins the
  skill of the same name, and where a play `casts` a skill of another body that hits otherwise than it does ([data.md](engine/data.md) # presses); by hand
  are Calcharo's Hounds Roar 5 and Ciaccona's Basic 4 with both S6 and an instrument
- `.alone()` makes a later part of a skill a press of its own, its frames counted from where it starts (Brant's
  flips); `.first_hits(8)` is a press let go after its first hits (Chisa's tapped Blitzes)
- a number the kit writes itself stands over the generated one: that is where a correction goes. a bullet with a
  frame of its own (`At::Frame`, a queued hit the export cannot place) is one more, all the kit's own
- what the press costs and gives as it is cast comes with it: cooldown, stamina, Energy, Concerto and Forte (`onCast`,
  "all" where the gauge is emptied: `empties`). they stay on the cast and are no hit at frame 0: the game settles them
  in the call that begins the skill (`BaseSkillComponent.DoSkillBegin`), and a hit's Energy is scaled by Energy Regen
  and shared. the kit writes only what depends on a state or what the file lacks
- a gain after the cast (`effects`) that lands with a hit goes on that hit's bullet. one with no hit is a bullet of its
  own: `at: At::Effect(Forte2)` lands on the next of the play's Forte 2 effects, brings its amount and needs no
  `mv` or `kind`. a heal (`At::Effect(Heal)`) has no amount and takes the hook that applies it. one bullet for each the
  play has, and what the kit writes on it is all that runs there (it is no hit): once a kind is named, those with no bullet are left out, and one that is neither named nor on a hit is too
- `forte1` to `forte5` in the file are the game's own gauge numbers. a kit that counts them otherwise says so once, in
  the default its presses share: `renames: &[(Forte1, Forte2), (Forte2, Forte1)]` (the game's, then the kit's), with
  `Kind::None` for a gauge it doesn't model or keeps by itself because its gain depends on a state (Lucielle's Forge
  Energy, which stops in her storm)

## pairing
pair an engine action to its ability by name, then check off-tune/MV agree; a row the kit has no action for is left
alone, and a kit action with no row keeps what it has: say which

| kind | usual `cast_priority` |
|---|---|
| Basic, Mid-air, Heavy | 2 |
| Skill | 4 |
| Forte or enhanced Skill | 5 |
| Forte Heavy, plunge, dodge | 6 |
| Dodge Counter | 8 |
| Liberation, animated Outro | 10 |
| Intro | 11 |
| echo cast | `docs/echoes.md` |

# concerto
a kit is done only when all three places are read:
1. per-hit `ElementPower` (nanoka's `element_power`)
2. flat "Concerto Regen" rows in `skill.level[*]` — they *add* on top (5 hits ×2 + "Concerto Regen 20" = 30). most
   skills/liberations/intros get all their concerto here; forte circuits too. the row counts the shared Concerto below,
   so a kit writes the row less it: an Intro's 10 is all shared (none written), a Liberation's 20 too. bare "Concerto
   Regen" = the skill's main action, prefixed = that sub-action, "Extra …" = match on words. take the damage row from
   the *same* skill (MVs collide across skills) and require node/cast to match. regen only adds — a proposal that lowers
   a value is a mis-match
3. skill/inherent *descriptions* (substitute `param` into `{0}` placeholders, grep Concerto) — put these in a buff
   (`gains: &[(Concerto, n)]` of a `Change`) on the moment the text names, never in the action's own, so a re-sync can't
   overwrite them

the shared Concerto (`engine/src/engine/eval.rs`, the game's buffs 3127, 1101002010, 3134) banks on its own on every
press of a cast, each on the caster's own cooldown (game timer, so a time stop holds it), in the Concerto hover under
the press's name: an Intro +10 (1.5s), a Liberation +20 (5s), a successful dodge (`Cast::PerfectDodge`) +10
(0.3s). an Intro's stacks with any of its own (Discernment's 10 + 10). a dodge
counter's hidden +10 is the successful dodge's, never written on the counter. a Liberation's yields: a kit whose
Liberations carry their own Concerto buffs in the game data has them on the cast (from the file, or its `casts`) and
never gets the shared one (Carlotta, Denia, Aemeath, Phrolova, Augusta, Hsin, Zani, Jianxin, Rebecca, Hiyuki); every other kit writes none on a Liberation.

also: never write 0 over an existing value; "Resonance Cost" = liberation energy cost = the max Energy.

the check: every rotation must reach 100 concerto or its outro can't fire.

# beta kits
Assumptions for a kit implemented from its text alone. Everything else still follows the sections above. Swap the
predictions for the game's own numbers once a client has them (`calcdata.exe actions --build beta`), and list each in
`docs/kits.md` # gaps until then.

- every action is `end_skill: Some(60)`, whatever the text describes; an Outro with no animation of its own stays 0, as
  in the released kits
- every hit lands at the end of the animation: each bullet is `at: At::Frame(60)`, no `commit`. a multi-hit press keeps
  one bullet per hit the text lists, all on frame 60; a summon echo's hits too (`commit: Some(0)`, as every summon)
- a Liberation adds `timestop: Some((0, 60))`, `motion_stop: Some((0, 60))` and `blocks:
  no_swap(60)`; no other press gets either stop. one whose text says she "cannot be switched out" while casting it takes
  the block too
- set the usual `cast_priority` (# frames) only, never `anim_priority`
- a predicted on-hit gain goes on a marker bullet at frame 60 (`element`, `kind` and `subtype` all `NONE`), so it banks
  with the press it belongs to
- since every hit commits on the last frame, a cancel or dodge cancel saves nothing and can cost hits: press plainly
  unless the text gives a reason to cut

# hits outside a montage
some keys of `data/` name no montage. each is the hits alone, with no length, and is
used with `.apart()`:

| key | what it holds |
|---|---|
| `"<skill id>"` | a skill without a montage (`"1105042"`, Zhezhi's Inklit Spirit) |
| `"bullet <id>"` | a bullet no play launches, its frames counted from the launch |
| `"damage <row>"` | a damage row no play or bullet deals, one hit on frame 0 |

- the last two are published only when a kit names them: write the key in the kit, then run `calcdata.exe actions`
- when it is fired by the clock, build the press on `presses::BULLET_<id>` and write no time
  ([engine/data.md](engine/data.md) # presses). otherwise when, under what and its subtype stay in the kit
- a wait before the hit is the kit's, listed in `docs/kits.md` # by hand, with a reason:
  `.apart().later(n)`
- a key that ends in a test, `forte2=1` or `<tag>=2`, is what the play does while a gauge or a tag's count has that
  value
