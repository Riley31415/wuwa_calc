# resonators
Implementing a kit: how its text becomes presses, gauges and buffs, then naming, units, and where its numbers come from
and how to import them. An echo's casts and data are `docs/echoes.md`; what is still guessed is `docs/kits.md` # gaps.

# kits
- the game's code and data, read with wuwa_extract, are the source of truth (# sources). wuwalab, iris and the kit text on
  encore or nanoka only support it: where one disagrees with the game, the game wins
- every resonator names its `body` (`Body`, the game's `Character/Role/<body>/` folder): it picks their plain dodge and
  successful dodge (body.ts). a buff that puts them in another model (Cartethyia's Manifest, Aemeath's Mech) is a
  `forms` entry, never kit presses. a kit whose own montage changes a dodge (Mornye's forward dodge, Galbrena's back
  one) lists its own
- a resonator with no kit yet (Chixia, Lumi, Youhu, Yuanwu) has a file with a plain record, not a `Resonator`, which
  throws without talents and presses. the resonators page greys them out (`NO_KIT`, `src/page/resonators.ts`)
- implement every Sequence, S1-S6, whatever the kit's `tier` (`Limited`, `FreeS0`, `FreeS2`, `FreeS6`): a free or
  costed-from-S0 kit still lists all six in `sequences`, an effect with nothing to read a named do-nothing `Sequence`
- a loadout's `weapons` list its best signature first and its best standard weapon second: with the weapons box closed
  the solver runs only that one

# presses
- every press writes its `cast`, which fills in the usual `input`, `type` and `node`, and `castPriority` for a grounded
  Basic, a Liberation and an Intro (`CAST_DEFAULTS` in castdefaults.ts). it also fills in an Intro's `endPosition`
  (grounded), a dodge counter's `after: [SUCCESSFUL_DODGE]` and `inputPriority: 10`, and an Outro's
  `castConcerto: -10000`; an Outro's `minConcerto` is what it spends, so a Unison one, which spends none
  (`unisonOutro()`), needs none. write one of these only where it differs:
  `node: Node.Forte`, a Skill's `castPriority`; `null` for a `type` or `node` it has none of
- `Cast` (stats.ts) mirrors the game's skill genre, numbered in its comments: take a kit's from its skill row, a dodge's
  above all (ground 6, perfect 7, air 11). `dodging()` is true for all three
- the Resonator lists every pressed action in `actions` (an echo's are its mainslot's). its `input` (`Input` in stats.ts)
  follows the button the text presses: write it where that is not the cast's own, as for a press the text says is held
  ("hold Normal Attack in the air", a held Liberation) or one "the next Normal Attack triggers" whatever it is cast as
- a press the text gives several buttons takes them all (`input: [Input.Skill, Input.Basic]`, Lupa's Foebreaker), the
  one a rotation presses first: it is then what the game gives on each of them. a button that works only sometimes
  is an entry of its own, `X.onInput(Input.Skill, { after: [...] })` with that button's whole condition, listed in
  `actions` beside `X` (Augusta's Uppercut after Warrior's Blade)
- a press nobody makes (a coordinated or field hit, a status tick, a summon, a queued Oblivion) is `Input.None`, and
  stays out of `actions`. with no `cast` that is what it gets; with one, write `input: Input.None`. one that brings its owner onto the
  field or plays on it by itself (Brant's flips, Lupa's Set the Arena Ablaze, Hecate's own attacks) is `Input.Auto`
- a successful dodge is a Dodge press told apart by its cast (`Cast.PerfectDodge`), and picked only against others.
  an Intro (`Input.Intro`), an Outro or SWAP (`Input.SwapOut`) and a swap-in with no Intro (`Input.SwapIn`) keep an
  input of their own, for `inputPriority`

## conditions
- a cast's condition is its condition fields, ANDed: `after`, `notAfter`, `castPosition` (`docs/rotations.md` # chains
  and positions), `holds`, `lacks`, `minConcerto`/`maxConcerto`, `minForteN`/`maxForteN` (inclusive), `minStamina` (a
  `castStamina` cost brings its own: `docs/engine.md` # stamina), `minOfftune` (the
  target's bar: a Tune Break's full one). there is no `valid` function. always plain arrays: declare what they name above
  them, and where presses follow each other in a loop set the later one's `after` once both exist
  (`X.setAfter([...])`). a press cast where they read false throws
- take a condition from text that gates the cast ("when X is full, Heavy Attack is replaced with...", "requires full
  Concerto", "with 4 Meta Vectors"), never off what it spends: "consumes all X" alone is a spend. Iuno's Absolute
  Fullness is `minConcerto: 10000` and spends none; Hsin's Stilling All Horizons is `maxForte2: 0` with
  `resetForte2: true`; an Outro's is filled in (# presses). energy is never a condition
- a state the cast needs (a stance, a summon, a "replaces the next Heavy Attack" window) is `holds: X`, held by her, the
  team or the target as the cast finds it. one buff per cast: a state that only stands inside another declares `lostWith`
  (it ends with it) and the cast requires the inner one. a state kept in bits or a count is a hidden marker buff kept in
  sync where the store is written (Buling's pair markers, Cartethyia's shadow count)
- a field never ORs: a press reached two ways is two presses, one a form of the other (Sigrika's `BA2` and `BA2Start`)
- a press never reads its own cooldown: that is part of what makes it valid to pick or search (`Action.ready()`), and a
  written press waits it out
- a press the game can't separate from another by state (the hold's length, a parry, a hit landing) is listed for the
  user, not guessed

## which press an input makes
- `inputPriority` (default 0): of the presses on an input whose conditions hold with a charge ready, the highest comes
  out, and any below it is invalid there. two valid at one priority throws
- a press the text says replaces another ("when X is full, Heavy Attack is replaced with Y", a stage that follows stage
  n−1, a stance's Basic over the plain one, Carlotta's Imminent Oblivion over Containment Tactics while ready) sits one
  above it. the replaced press names none of it: no `notAfter` of its later stages, no `lacks` of the stance, no
  `maxForteN` under the replacer's `minForteN`. `notAfter`/`lacks`/a max stay only where no press takes the input instead
  (Lucilla's Skill in Reminiscence)
- a bar the replacer needs is its `minForteN` at the cast's cost or the cap; a press that needs an empty bar `maxForteN: 0`
- a special follow-up ("Basic Attack after the Liberation casts ..."), every dodge counter (`after: [SUCCESSFUL_DODGE]`)
  included, lists what it follows in `after` and sits well above the plain press there (10)
- the defaults (`Resonator.defaultActions`: the plain dodges, `Jump`, `Swap`) are -1 on every list and never listed by a
  kit. a kit's own dodge or break built off one (`DEFAULT_DODGE.variant`, `breakWhen()`) is 0

## swap-ins
- the skill cast on arriving with no Intro is named by the client per role, for the ground, the air and each state;
  never guess it from the pressed string. `python -I fullkit.py beta <slug>` (wuwa_extract, `src/combat/kit/`) prints
  each with its conditions, its frames and the pressed skill it copies. run it first for a new kit: it prints
  every skill's frames too, and its other sections are still TODO and name the file to read instead
- `X.swapIn()` where X's own conditions are already the game's; else `X.onInput(Input.SwapIn, { castPosition, holds,
  lacks })` with the game's condition whole: passing any condition drops all of X's. `after`/`notAfter` read true on an
  arrival, so a Basic 2 needs no `after` dropped, but a chain stage kept while off field needs a buff to tell it
  (Jinhsi's Incarnation, Cantarella's Phantom Sting)
- where the swap-in has frames of its own, the same call overrides them (`chainFrame`, `endSkill`, `bullets`, Verina); where its
  damage row is no press's, it is an action on `input: Input.SwapIn` (Baizhi, Carlotta) and the rotation writes it
- a press that ends a performance on return (Lily's Wake Up) is no swap-in unless the client names it (Phrolova's
  Curtain Call): it keeps its own input alone (`docs/transitions.md` # dodges and swaps)
- a state the client has no branch for casts the plain swap-in, never the state's own press (Lingyang's Striding Lion,
  Jiyan's Qingloong Mode)

## tune break
each weapon class has its own default (tunebreak.ts), listed only where the kit has none. a kit whose "Tune Break Skill"
differs lists `tuneBreak(endSkill, noSwap, [ts0, ts1], [ms0, ms1], [[frame, mv, commit?], ...])` in its `actions` (every
break is `Input.TuneBreak`, valid only on a full bar), one a form with `breakWhen(tb, () => ...)` where it depends on form
(Aemeath's Mech, Cartethyia's Fleurdelys)

`clearsBreak` says what a press does to the Tune Break button (`docs/engine.md` # the Tune Break button): the frame before
which its hits don't bring the button back, or `false` where it leaves the button up. unset, a press with a `timestop` or a
transform clears it and one without leaves it, so set it only where the client differs:
- `false`, a time stop with no cutscene camera: Lupa's Nowhere to Run!
- `0`, a cutscene camera with no time stop: Mornye's Inversion, Qingxiao's Heavy - Stringblade, Calcharo's Necessary
  Means
- a frame, a tag that keeps the button away for that long: Anna's Pyre of Desire and Eclipse, Hiyuki's Bitterfrost,
  Hsin's Pillars Aligned and Illumining Form Intros, Lynae's To a Vivid Tomorrow!, Suoming's Engraved Heart

a generated press (# generated frames) brings its own, an Outro none: its tag lands once the character has left

# gauges
- NEVER invent missing forte values: read them off the game's damage rows (`SpecialEnergy1`..`5`) and buffs (# sources)
- forte deltas go on the bullet that banks them (`forte1`..`forte3`) or on the cast (`castForte1`..`castForte3`), never via
  manual set calls. forte, concerto or energy a kit lists elsewhere for a cast goes directly on that action too
- they can go negative when spent, so there is no floor. the *ceiling* is `maxForte1`..`maxForte3` on the Resonator and
  only bites when a cast spends: the spend starts from the cap, not from the overrun. a gauge whose real ceiling moves
  with state (Zani's Blaze: 100, 150 in Inferno Mode) declares the higher one and clamps the lower itself
- a cast that drains a gauge whole ("depletes all", "consumes the whole bar") sets `resetForteN: true`: the gauge zeroes
  *ahead of* that same cast's own `castForteN`, so `resetForte1: true, castForte1: 200` lands on 200. a drain that is
  **conditional** (only while some buff is held) can't use it: declare the cap as a negative delta (`castForte1: -200`)
  and clamp to that cap in the cast's own `updateBuffs` (`if (forte1() > 200) setForte1(200)`) so the delta lands exactly
  at 0. never a bare `setForteN(0)`

# buffs
- stats go in `stats: [[Stat.X, n, tag?], ...]`: a Buff's pay while held, a press's on its own hits, worn gear's always.
  `when` gives them a condition and `perStack: true` multiplies them by the stacks, on any gear. stats that need more
  than one condition are `pays: [{ when, stats }, ...]`
- a condition is `onAction(...)` (presses, or a Set of them), `onBullet(press, i)`, `onCast`, `onType`,
  `whileHeld(buff)`, `teamHas(buff)`, `enemyHas(debuff)`, `atStacks(n)` or `isActive`, joined by `both`, `either` and
  `not`. one naming a press or buff declared further down the file is a closure: `when: () => runningAction(X)`
- a trigger that grants a buff is `grants: [{ on: onCast(...) | onType(...) | onInflict(...) | onApplied(...), buff,
  stacks?, to?: BuffTarget.Team | BuffTarget.Enemy | BuffTarget.Next }]`
- what a gear does to buffs, gauges and the queue goes in `atCast`, `atHit` (on a bullet too), `atEnd` or `atStart` (of
  combat): `{ when?, takes: [BUD], gives: [ECLIPSE], gains: { forte1: 30 }, plays: [Ping] }`, done in that order. a list of
  them goes one after the other, each reading its `when` as its turn comes
  - bare is the holder's own: `gives: [X]` is one stack, `[X, 15]` fifteen; `takes: [X]` is all of it, `[X, 1]` one stack.
    elsewhere it is `toTeam(X, n?)`, `toEnemy`, `toNext` (`queueOutro`), `toQTE` (`queueQTE`), `fromTeam`, `fromEnemy`
  - one declared further down the file, or the buff itself, is `() => X`
  - each is the declared form of one hook (`updateBuffs`, `updateDebuffs`, `afterAction`, `combatStart`): a def with both
    throws, and a `variant()` that sets either replaces the other
- a buff that ends itself: `lostOn` a cast, `lostAfter` the press that ends it (both take a condition), `lostOnSwap`
- anything the forms don't fit stays a closure (`applyStats`, `updateBuffs`, ...: `docs/engine.md` # sides of a press)
- an inherent that applies only to specific actions = a buff added and removed on just those actions

## wording
- "lost on swap / switching out" = `lostOnSwap: true` (or `lostOnSwap()` in a hook): lost on the swap-out action — the Outro's cast, or the `SWAP` after a swap form (the swap form itself pays in full); "while on field" = `isActive()`
- a buff lasts its stated `duration`; with none stated it is permanent
- "DMG Multiplier increased by X%" is read off the damage rows, never off the text, which words a multiplied and an
  added amount alike. compare the plain row with the one the state picks (`branches`, a play's `held`, or a bullet
  named 共鸣N in the role's `DT_ReBulletDataMain`):
  - the row grows by a ratio: `Stat.MulMv`. it grows by points: `Stat.AddMv`, 100 a percent point
  - a per-stack amount is in the row itself (`formula` 1: `formulaParams` name a gauge and the points each adds):
    `Stat.AddMv` per stack, so that a Sequence's `MulMv` multiplies it too, as its row does
  - two `MulMv` on one hit add up. where the game's rows multiply, one of them is an `AddMv`
  - no row at all, but a buff on `DamageChange...` (attribute 15 in a SnapshotModify): `Stat.DmgBonus`
- "all active resonators" = no stat on inactive actions; "all nearby resonators" = applies even when inactive
- "all attribute dmg bonus/amp" = plain dmg bonus/amp, no tag
- a team buff scaled by the applier's own stats: assume the maximum threshold is met
- "when X enters combat, ... (cooldowns reset / gauge restored). This effect can be triggered once every Ns" = a start-of-combat effect (`combatStart`), fired once — never again on a loop or an intro; ignore the cooldown

# naming
- write the bare name: `Action` puts the prefix on it from the press's `cast` (`castPrefix` in castdefaults.ts), as in
  `Basic - Umbra 1` or `Dodge Counter - Moonbow`, with `Forte` in front of any press in `Node.Forte`. a kit's own dodge or
  jump press is `cast: Cast.GroundDodge`/`Cast.AirDodge`/`Cast.Jump`, whatever damage type it deals
- `.label` is the bare name and `.name` the full one: a variant that keeps its name takes `.label`. an `ActionGroup`
  names itself when it is numbered stages of one move: `new ActionGroup([BA1, BA2, BA3])` over `Umbra 1` to `Umbra 3` is
  `Umbra 123`. any other mix throws until it is given a name, bare as well, since the group takes its first press's
  prefix: `new ActionGroup([Skill1, Skill2], "Art of Violence + Chromatic Splendor")`
- mid-air presses are Basic Attacks: `cast: Cast.Basic` with `castPosition: Position.Midair` reads `Mid-air` (no "(Mid-Air)"
  suffix), so `casting(Cast.Basic)` already covers them; there is no mid-air cast type, so a "mid-air attack" clause names
  its presses with `runningAction(X)`; mid-air heavies/dodge counters keep their own cast and carry "(Mid-Air)" in the name
- a plunging attack is a mid-air press too (`Plunging Attack` for a bare one), and a "mid-air attack" clause lists it
  alongside the aerial chain, unless its cast is not Basic (`Undying Sunlight: Plunge`, a Skill)
- every dodge counter is `cast: Cast.DodgeCounter` and takes its chain's name (a bare one the basic chain's:
  `Captain's Rhapsody`)
- extras after the name go in parentheses: `(Charged)`, `(Hold)`, `(Follow-Up)`, `(S6 Blast)`; sub-moves after a colon: `Thrum: Aero Plunge`. A press cut into a swap (`.insta(SWAP)`) keeps its cast's name: its tag marks it
- an action with no cast (a coordinated hit, tick or field) gets no prefix, so write the source it belongs to: `Liberation - Marcato`

# units
every gauge value is a whole number; one that needs decimals means the gauge needs a finer scale, never a fraction

| value | engine units |
|---|---|
| energy, concerto | ×100 (`ENERGY_UNIT`, `CONCERTO_UNIT`): a full bar is 10000 |
| MV | ×100 of its percent (`MV_UNIT`): 22.06% = 2206 |
| off-tune | ×10000 |
| stamina | ×100: a full bar is 14000, a dodge -2000 |
| forte | the Resonator's `forteScale`: 1 by default, 0.01 for a gauge held in hundredths, 0.0001 for Lupa's Wolflame |

a cast hook reading what the press banks reads `currentCast()`: its `castForte`, and its bullets' own where it counts the
whole press as it is cast (`RING_CONSUMED`'s spend)

# stamina
- `castStamina` is the skill's `StrengthCost` in the client's `DT_SkillInfo` (wuwa_extract, the `sk` export), signed as
  there; a press with none has none in the data either (most Forte heavies). the plain dodges and successful dodges carry theirs
- `timed()` brings all three from the data: the cost, the gains and spends after the cast (`stamina`) and the drains and
  regen stops (`staminaRate`). the kit writes one itself only for a press without generated frames, a state that outlives
  its press (Iuno's New Moon, Mornye's Wide Field: `NO_REGEN` on its presses) or a refund that depends on a state
  (`addStamina()` in the hook of what gives it)

# sources
the game's own code and data are the source of truth; everything else supports them. a supporting source is for finding
where to look, for a cross-check and for what the game's data can't settle yet, which goes in `docs/kits.md` # gaps. where one
disagrees with the game, dig until the difference is explained and keep the game's. the in-game text is support too: where
it and the code differ, the kit does what the code does (`docs/kits.md` # where the game's code and its text differ)

## the game (wuwa_extract)
`C:/Users/Riley/Documents/python/wuwa_extract`: read its `CLAUDE.md`, README and `docs/` first. under `export/<build>/`:
- `combat/frames/<slug>.json`: every skill's plays, with hits, priority, windows, blocks, gates and effects. `import/` is
  written from it (# generated frames)
- `combat/kits/<slug>/configkit.json`: damage rows (`RateLv[9]` the level-10 MV, `Energy` and `ElementPower` ×100,
  `WeaknessLvl` the off-tune, `SpecialEnergy1`..`5` the gauges, `branches` the row a state picks), buffs (duration, stacks,
  tags, effect), passives (what triggers one) and the in-game text of the kit and its Sequences
- `decompile/cs/`: the client's C#, for how a rule works. name the class, buff or asset a finding rests on
- an effect marked `server-only` runs on the server: the client holds its parameters alone, so how it runs is a gap

## wuwalab (supporting)
`https://api.wuwalab.com/api/app/characters/<slug>` (e.g. `.../characters/lynae`): stats, `abilities[*]` frames and hits,
per-hit resources, buffs.
- **forte there is raw points** (`abilities[*].on_cast_forte_N`, per-hit `hits[*].forte_N`), while
  `motion_value`/`energy`/`concerto` are ×100 and `off_tune` is already engine units: check one field against a number the
  kit text states before trusting the rest
- its per-hit energy/concerto/off-tune/forte win over the kit's, but only where its hits' MV totals the kit's: it lists a
  repeated hit once (Lucy's Stage 1 is `12.15%*6+48.59%`, wuwalab shows two hits) and leaves out folded-in hits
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
- `endSkill` = the frame of its priority-0 mark, else `totalFrame` (no `chainFrame`: # frames); `castPriority` = `priority`;
  `marks[*]` (`kind: "priority"`) are the rest of `animPriority` (`{ 0: priority, frame: p }`)
- one bullet per `hits[*]` at its `frame` − 1 (the real one, not `gameFrame`), `commitFrame` = `keptFrom` − 1
  where they differ; each hit's `damage.motionValue`/`offTune` must agree with the kit's row (a mismatch
  keeps the kit's)
- `windows[*]` `time-stop`/`motion-stop` are `timestop`/`motionStop` `[start, end]`, `no-swap` is `blocks.swap`
- `totals.forte[*]` per `attribute` (one per `forteGauges` entry, in `maxForteN` order) is the press's
  gain/spend; `totals.onCast` its cast energy/concerto (×100 here); `cooldown` is seconds
- `reach` says what a press follows (`after`), `swap: true` marks a swap-in press of its own

## encore and nanoka (supporting)
the CDN json below 404s now (ww.nanoka.cc is a client app). encore.moe carries the same game data:
`https://api-v2.encore.moe/api/en/character/<id>`, `Skills[*].DamageList[*]` = one hit (`RateLv[9]`
level-10 MV, `Energy` ×100, `ElementPower` = concerto ×100, `WeaknessLvl` ×10000 = off-tune) and
`Skills[*].SkillAttributes` = the rows ("Stage 1 DMG: 12.15%*6+48.59%", "Concerto Regen: 7").
the old CDN notes, for when it returns — the damage table is client-rendered, read the json, not the html:
`https://static.nanoka.cc/ww/<ver>/en/character/<id>.json`, `<ver>` from a page's `data-url` —
**a page carries more than one, so take the highest** (3.7.3 on the page now, beside a stale 3.6 — though the CDN already serves 3.7.4, so probe one version up), and the CDN
keeps old directories that are earlier betas rather than earlier patches. `<id>` 1101-1610 (404s on
gaps). plain curl works for the json; WebFetch gets 403, and the html needs a browser UA or it comes
back empty.

- `skill.damage[*]` = one hit: `rate_lv[9]` = level-10 MV ×100, `energy` ×100, `element_power` = concerto ×100, `weakness_lvl` = off-tune in engine units
- match against `skill.level[*]` rows: `param[0][9]` is the row text ("22.06%*3+33.08%*2") — resolve each term to its damage entry, multiply, sum. an engine action = the 1-4 rows summing to its MV. more than one distinct answer = unmatched, don't guess
- lv90 Base HP/ATK/DEF (the Rust kits have them from `import/`: `docs/rust.md` # resonators) are `stats["6"]["90"]`'s `life`/`atk`/`def`, unrounded; the flat Tune Break Boost is `stats_weakness.weakness_mastery`
- a buff's duration is never in `skill.desc` — it is a `skill.level[*]` row named "<Thing> Duration", and a `{n}` the text never substitutes is usually it

# frames
every pressed action declares `endSkill`, its `chainFrame` where it has a window, its `breakPoint` where it has one, and its `bullets`; a field's own bullets and coordinated or response ones
(OFF_FIELD-tagged, no `cast`) take neither length. they come from the game's export (# generated frames). only a press it
lacks is timed by hand, off wuwalab, iriscalcs or a frame table the user pastes (the same columns); with none, list the
row's bullets all at `endSkill` and add the press to `docs/kits.md` # placeholder frames. the engine field for each, with
wuwalab's name for a press timed by hand:

- `chainFrame`, `breakPoint` and `endSkill` (`docs/transitions.md` # the window and the end) come from wuwa_extract's frame export
  (`export/<build>/combat/frames/`, its docs/framecount.md): `next`, `breakPoint` and `end`, `length` where a play has no `end`; a
  window on or past the end is left out. wuwalab's `total_frames` is one number for both, most often the window: with
  only that, write it as `endSkill` and add the press to `docs/kits.md` # one length only
- `fieldFrames`, how long a swapped-out member stays (`docs/transitions.md` # dodges and swaps), is the export's `stay`.
  it is `endSkill` by default: write it where the two are more than 3 frames apart
- a variant takes its parent's `chainFrame`, `breakPoint` and `fieldFrames`: one with no window of its own writes
  `chainFrame: undefined`, one with an `endSkill` of its own and no `stay` writes `fieldFrames: undefined`
- one bullet per hit, never merged: its `hitFrame` = `hits[*].frame` and its `commitFrame` = `hits[*].commit_frame` (left
  out where the two agree). its mv/energy/concerto/offtune/forte are the kit's own totals shared out by wuwalab's per-hit
  weights (the game's damage rows win)
- `timestop` / `motionStop` are `[start, end)` frame ranges: `time_stop_start`..`time_stop`
  (`motion_stop_start`..`motion_stop`), `end - start` frames from `start` (`[10, 100]` = 90). a table's `5-37F` tag is
  `[5, 37]`, a bare `122F` `[0, 122]`; a kit with neither writes `[0, n]` as a placeholder. a zero stop is left out
- `events[*]` are the ability's non-hit happenings (an infliction, a stack gained, `resource_gain`). one on a hit's frame
  is part of that hit: its effect goes in that bullet's own `updateDebuffs`, its gauge on that bullet. one between hits
  stays where the kit already has it, for now
- `animPriority` = `priority_timeline` whole (`[[0,10],[163,2]]` -> `{ 0: 10, 163: 2 }`): a frame listed twice keeps the
  tier listed later (Schemata of Runes' `[[0,9],[0,5],...]` is `{ 0: 5, ... }`); its 0 windows and the windows on or past
  the last frame stay, for the record
- `castPriority` = `skill_priority`; 0 over an all-0 timeline is missing, not 0. none on an OFF_FIELD hit or an Outro with
  no animation. a press with no priority there takes the usual one for its kind (below), held its whole length
- `blocks.swap` = `no_swap` (`docs/transitions.md` # blocks), left out where it is 0 or no longer than the `timestop`. a
  kit wuwalab lacks takes its `motionStop`'s end
- `cooldown: 60 * s` off the ability's `cooldown` (frames) or the text's "... Cooldown" row; two presses on one button share
  a `new Cooldown({ frames })`
- an effect's "once every Ns" that enhances a cast with its own damage rows (Suisui's Sky Over Water) is that cast's
  own enhanced action drawing on a shared `new Cooldown({ frames })`, written into the rotation so the cooldown is
  enforced. an Intro's cooldown holds the handoff into it, never a wait row

## generated frames
a kit can read its frames from `import/<resonator id>.json`, which wuwa_extract writes from its export, never edited by hand:

- `python ../wuwa_extract/src/combat/frames/publish.py shorekeeper` (or `1505`) writes the file, without a name every file already
  there; `--build beta` reads the beta export (live by default). its docs/framecount.md covers the export itself
- a play's key is `"<skill id> <montage>"`, with ` midair`, a tag or a number behind it only where one montage plays out
  several ways. the export already holds hitlag, travel over 250 cm and frames held by a motion stop
- `timed(FRAMES["1505001 AM_Attack01"], { ... })` (`src/resonators/timed.ts`) is the press, with every hit
  of the play: frames, MV at level 10, Energy, Concerto, off-tune and Forte. the kit writes the cast, conditions and hooks
- `bullets` lists only what the kit adds: `{ hit: 2, updateDebuffs: ... }` puts the hook on the play's second hit (`-1` the
  last), and a number written there stands over the file's
- a play that hits otherwise in some state has its own key, with the tag behind it (`"1511003 AM_Attack03 极限闪避反击"`, Lucy's
  dodge counter): point the action at that key before writing numbers over the plain one
- a press of several montages lists them in order, `timed([FRAMES[...], FRAMES[...]], { ... })`: priority runs on from one
  to the next, its cast priority and blocks come from the first, its lengths from the last, and a time stop spans them all
- hits another body deals in the same press (Calcharo's phantom, Ciaccona's Vision) go in that list as `apart(FRAMES[...])`: no
  cut of the caster's stops them, and the play's own length and gains are left out
- `alone(FRAMES[...])` makes a later part of a skill a press of its own, its frames counted from where it starts (Brant's
  flips); `firstHits(8, FRAMES[...])` is a press let go after its first hits (Chisa's tapped Blitzes)
- a number the kit writes itself stands over the generated one: that is where a correction goes. a bullet with a
  `hitFrame` of its own (a queued hit the export cannot place) is one more, all the kit's own
- what the press costs and gives as it is cast comes with it: cooldown, stamina, Energy, Concerto and Forte (`onCast`, "all"
  where the gauge is emptied: `resetForteN`). they stay on the cast and are no hit at frame 0: the game settles them in the call that
  begins the skill (`BaseSkillComponent.DoSkillBegin`), and a hit's Energy is scaled by Energy Regen and shared. the kit writes only what depends on a state or what the file lacks
- a gain after the cast (`effects`) that lands with a hit goes on that hit's bullet. one with no hit is a bullet of its own, with
  `at` in place of a frame: `{ at: "forte2" }` lands on the next of the play's `effects.forte2`, brings its amount and needs no
  `mv` or type. a heal (`at: "heal"`) has no amount and takes the hook that applies it. a kind the kit names must be placed as
  often as the play has it; one that is neither named nor on a hit is left out
- `forte1` to `forte5` are the game's own gauge numbers. a kit that counts them otherwise says so once,
  `const timed = timedAs({ forte1: "forte2", forte2: "forte1" })` (the game's, then the kit's), and gives null to a gauge it
  doesn't model or keeps by itself because its gain depends on a state (Lucielle's Forge Energy, which stops in her storm)

## pairing
pair an engine action to its ability by name, then check off-tune/MV agree; a row the kit has no action for is left alone,
and a kit action with no row keeps what it has: say which

| kind | usual castPriority |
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
2. flat "Concerto Regen" rows in `skill.level[*]` — they *add* on top (5 hits ×2 + "Concerto Regen 20" = 30). most skills/liberations/intros get all their concerto here; forte circuits too. the row counts the shared
   Concerto below, so a kit writes the row less it: an Intro's 10 is all shared (none written), a Liberation's 20 too. bare "Concerto Regen" = the skill's main action, prefixed = that sub-action, "Extra …" = match on words. take the damage row from the *same* skill (MVs collide across skills) and require node/cast to match. regen only adds — a proposal that lowers a value is a mis-match
3. skill/inherent *descriptions* (substitute `param` into `{0}` placeholders, grep Concerto) — put these in a buff via `addGain({ concerto: n })` from the hook the text names, never the action's own, so a re-sync can't overwrite them

the shared Concerto (engine/def/cast.ts, the game's buffs 3127, 1101002010, 3134) banks on its own on every press
of a cast, each on the caster's own cooldown (game timer, so a time stop holds it), in the Concerto hover under
the press's name: an Intro +10 (1.5s), a Liberation +20 (5s), a successful dodge (`Cast.PerfectDodge`) +10
(0.3s). an Intro's stacks with any of its own (Discernment's 10 + 10). a dodge
counter's hidden +10 is the successful dodge's, never written on the counter. a Liberation's yields: a kit whose
Liberations carry their own Concerto buffs in the game data writes them as `castConcerto` and never gets the
shared one (Carlotta, Denia, Aemeath, Phrolova, Augusta, Hsin, Zani, Jianxin, Rebecca, Ciaccona,
Hiyuki); every other kit writes none on a Liberation.

also: never write 0 over an existing value; "Resonance Cost" = liberation energy cost = `maxEnergy`.

the check: every rotation must reach 100 concerto or its outro can't fire.

# beta kits
Assumptions for a kit implemented from its text alone. Everything else still follows the sections above. Swap the
predictions for the game's own numbers once a client has them (`publish.py --build beta`), and list each in `docs/kits.md` # gaps until then.

- every action is `endSkill: 60`, whatever the text describes; an Outro with no animation of its own stays 0, as in the
  released kits
- every hit lands at the end of the animation: each bullet is `hitFrame: 60`, no `commitFrame`. a multi-hit press keeps
  one bullet per hit the text lists, all on frame 60; a summon echo's hits too (`commitFrame: 0`, as every summon)
- a Liberation adds `timestop: [0, 60]` and `motionStop: [0, 60]`; no other press gets either. a press whose text says she
  "cannot be switched out" while casting it takes `blocks: { swap: 60 }`
- set the usual `castPriority` (# frames) only, never `animPriority`
- a predicted on-hit gain goes on a marker bullet at frame 60 (`element: null, type: null, subtype: null`), so it banks
  with the press it belongs to
- since every hit commits on the last frame, a cancel or dodge cancel saves nothing and can cost hits: press plainly unless
  the text gives a reason to cut
