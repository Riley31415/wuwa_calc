# resonators
Implementing a kit: reading its text, the gauges and conditions, wording, naming and units, and where its
numbers come from and how to import them — read before adding, changing or re-syncing a kit or an echo (an echo's
casts and data: docs/echoes.md).

# implementing kits
- nanoka.cc is the source of truth. the old `migration/` sheet data is gone from the tree — cross-check a
  number that looks wrong against wuwalab or encore.moe, and ask rather than pick
- every resonator names its `body` (`Body`, the game's `Character/Role/<body>/` folder): it picks their plain dash and
  successful dodge (body.ts). a buff that puts them in another model (Cartethyia's Manifest, Aemeath's Mech) is a
  `forms` entry, never kit presses. a kit whose own montage changes a dodge (Mornye's forward dash, Galbrena's back
  one) lists its own dash
- NEVER invent missing forte values — read them off wuwalab, and ask only if it has none:
  `https://api.wuwalab.com/api/app/characters/<slug>`, `abilities[*].on_cast_forte_N` and per-hit
  `hits[*].forte_N`. **forte there is raw points**, while `motion_value`/`energy`/`concerto` are ×100 and
  `off_tune` is already engine units — check one field against a number the kit text states before
  trusting the rest. it also resolves rows nanoka's own damage entries don't sum to
- forte deltas go on the bullet that banks them (`forte1`..`forte5`) or on the cast (`castForte1`..`castForte5`),
  never via manual set calls; they can go negative when spent, so there is no floor. the *ceiling* is
  `maxForte1`..`maxForte5` on the Resonator (48 of 50 kits declare theirs) and only bites when a cast spends — the spend starts from the cap, not from the overrun
- a gauge whose real ceiling moves with state (Zani's Blaze: 100, 150 in Inferno Mode) declares the higher
  one as `maxForteN` and clamps the lower itself
- a cast that drains a gauge whole ("depletes all", "consumes the whole bar") sets `resetForteN: true` on
  the action: the gauge zeroes *ahead of* that same cast's own `castForteN`, so `resetForte1: true, castForte1: 200`
  lands on 200. a drain that is **conditional** (only while some buff is held) can't use it — declare the cap
  as a negative delta (`castForte1: -200`) and clamp to that cap in the cast's own `updateBuffs`
  (`if (forte1() > 200) setForte1(200)`) so the delta lands exactly at 0. never a bare `setForteN(0)`
- forte/concerto/energy a kit lists elsewhere for a cast go directly on that action
- every pressed action names its `input` (`Input` in stats.ts): `Basic`/`BasicHold`, `Skill`/`SkillHold`,
  `Liberation`/`LiberationHold`, `Echo` (set for you on an echo's press), `Dodge`, `TuneBreak`, `Jump`,
  `Intro`, `Outro`. it follows the button the text presses, not the cast: a Heavy is `BasicHold`, a
  mid-air press, plunge or dodge counter `Basic`, a press the text says is held a Hold input ("hold
  Normal Attack in the air", a held Liberation), a press "the next Normal Attack triggers" `Basic` whatever
  it is cast as. a follow-up nobody presses (a coordinated hit, a queued Oblivion) has none. the
  Resonator lists every pressed action in `actions` (an echo's are its mainslot's)
- a cast's *condition* is its condition fields, ANDed (`after`, `notAfter`, `castPosition`, `holds`, `lacks`,
  `minConcerto`/`maxConcerto`, `minForteN`/`maxForteN` inclusive, `minOfftune` (the target's bar: a Tune Break's
  full one); there is no `valid` function), always plain arrays — declare what they name above, and
  where presses follow each other in a loop set the later one's `after` once both exist (`X.setAfter([...])`).
  a state kept in bits or a count is a hidden marker buff kept in sync where the store is written (Buling's
  pair markers, Cartethyia's shadow count). never read off what it spends, from text that gates the
  cast ("when X is full, Heavy Attack is replaced with...", "requires full Concerto", "with 4 Meta
  Vectors") — "consumes all X" alone is a spend, no condition. Iuno's Absolute Fullness is
  `minConcerto: 10000` and spends none; Hsin's Stilling All Horizons is `maxForte2: 0` with
  `resetForte2: true`; every non-Unison Outro is `minConcerto: 10000`. a state the cast needs (a stance, a
  summon, a "replaces the next Heavy Attack" window) is `holds: X` — held by her, the team or the target as
  the cast finds it. one buff per cast: a state that only stands inside another declares `lostWith` (it
  ends with it) and the cast requires the inner one. which press an input makes is `inputPriority` (default
  0): of the presses on it whose conditions hold with a charge ready, the highest, and any below it is
  invalid there. a press the text says replaces another ("when X is full, Heavy Attack is replaced with Y",
  a stage that follows stage n−1, a stance's Basic over the plain one, Carlotta's Imminent Oblivion over
  Containment Tactics while ready) sits one above it, and the replaced press names none of it: no `notAfter`
  of its later stages, no `lacks` of the stance, no `maxForteN` under the replacer's `minForteN` — a bar the
  replacer needs is its `minForteN` at the cast's cost or the cap, and a press that needs an empty bar
  `maxForteN: 0`. a chain's later stages sit above its first, so stage 1 names none of them; a special
  follow-up ("Basic Attack after the Liberation casts ...") lists what it follows in `after` and sits well
  above the plain press there (10), every dodge counter (`after: [SUCCESSFUL_DODGE]`) included. `notAfter`/`lacks`/a max stay only where no press takes the input
  instead (Lucilla's Skill in Reminiscence). the plain dashes, jump and Swap are -1 on every list, and the weapon's Tune Break
  is listed only where the kit has no Tune Break of its own; a kit's own dash or break built off one
  (`DEFAULT_DASH.variant`, `breakWhen()`) is 0. two valid at one
  priority is a conflict (`inputConflicts()`). a field never ORs: a press reached two ways is two presses, one a form of the other (Sigrika's
  `BA2` and `BA2Start`). a press never reads its own cooldown: a cooldown is part of what makes a press valid to pick or search (`Action.ready()`), and a
  written press waits it out. a press the game can't separate from another by state (the hold's
  length, a parry, a hit landing) is listed for the user, not guessed — or, told so, commented out (a press the game does on its own, like a successful dodge, gets an input of its own: `Input.SuccessfulDodge`). energy is never read there. a press cast
  where it is false throws, and a hold or mash cancel holds until the next press is valid
- implement every Sequence, S1-S6, whatever the kit's `tier` (`Limited`, `FreeS0`, `FreeS2`, `FreeS6`): a free or
  costed-from-S0 kit still lists all six in `sequences`, an effect with nothing to read a named do-nothing `Sequence`
- an inherent that applies only to specific actions = a buff added and removed on just those actions
- flat, unconditional equipment stats go in `stats: [[Stat.X, n, tag?], ...]` (a Buff's `stats` pay while held; `perStack`, `when`, `duration`, `lostOnSwap: true`); a trigger that grants a buff is `grants: [{ on: onGenre(...) | onType(...) | onInflict(...) | onApplied(...), buff, stacks?, to?: BuffTarget.Team | BuffTarget.Enemy | BuffTarget.Next }]`; anything the form doesn't fit stays a closure (`applyStats`, `updateBuffs`, ...)
- a buff the game has a row for is a `GameBuff` (docs/engine.md # game buffs): the row's fields as the game has them,
  found by the skill or passive that adds it (wuwa_extract `kit.py`, `buffs.py`); its `name` is written by hand
  (`<Resonator>: <name in the kit text>`). a buff with no row, or a row the class can't model, stays a plain `Buff`
- a loadout's `weapons` list its best signature first and its best standard weapon second — with the weapons box closed the solver runs only that one

# wording of buffs
- "lost on swap / switching out" = `lostOnSwap: true` (or `lostOnSwap()` in a hook): lost on the swap-out action — the Outro's cast, or the `SWAP` after a swap form (the swap form itself pays in full); "while on field" = `isActive()`
- a buff lasts its stated `duration`; with none stated it is permanent
- "all active resonators" = no stat on inactive actions; "all nearby resonators" = applies even when inactive
- "all attribute dmg bonus/amp" = plain dmg bonus/amp, no tag
- an amplify the game files under a bucket key of its own (Unison Boon 3203, Hiyuki S6 1002, Hsin 1311; wuwa_extract
  `docs/skills.md`) = `Stat.Amp2`: read wherever TotalDmg is, multiplied apart, shown under vuln
- a team buff scaled by the applier's own stats: assume the maximum threshold is met
- "when X enters combat, ... (cooldowns reset / gauge restored). This effect can be triggered once every Ns" = a start-of-combat effect (`combatStart`), fired once — never again on a loop or an intro; ignore the cooldown

# naming actions
- an action with a genre is `<Genre> - <name>`: Basic, Mid-air, Heavy, Skill, Liberation, Intro, Outro, Echo, Dodge Counter, Tune Break, Dodge, Jump
  (a kit's own dodge or jump press is `genre: Genre.Dash`/`Genre.Jump`, whatever damage type it deals); the prefix follows `genre`, not `type` (`Dodge Counter - Moonbow` even though it deals Liberation DMG) — except a mid-air press, which reads `Mid-air` though its genre is Basic
- `Forte <Genre> - <name>` only when the action sits in `Node.Forte` AND spends something (a negative `castForteN` or bullet `forteN`, or a revoke/removeStack/setForte in its def); a stance's plain presses stay `Basic - Umbra 1`, `Heavy - Incarnation`
- mid-air presses are Basic Attacks: `genre: Genre.Basic` and `Mid-air - <name>` (no "(Mid-Air)" suffix), so `casting(Genre.Basic)` already covers them; there is no mid-air genre, so a "mid-air attack" clause names its presses with `runningAction(X)`; mid-air heavies/dodge counters keep their own genre and carry "(Mid-Air)" in the name
- a plunging attack is a mid-air press too: `Mid-air - <name>` (`Mid-air - Plunging Attack` for a bare one), and a "mid-air attack" clause lists it alongside the aerial chain — unless its genre is not Basic (`Forte Skill - Undying Sunlight: Plunge`), which keeps its own prefix like any other mid-air non-Basic
- every dodge counter is `genre: Genre.DodgeCounter`, named `Dodge Counter - <chain name>` (a bare one takes the basic chain's name: `Dodge Counter - Captain's Rhapsody`)
- extras after the name go in parentheses: `(Charged)`, `(Hold)`, `(Follow-Up)`, `(S6 Blast)`; sub-moves after a colon: `Thrum: Aero Plunge`. A swap form (`.swapCancel()`, `.instaSwap()`, `.mashSwap()`) keeps its cast's name: its tag marks it
- actions with no cast (coordinated hits, ticks, fields, responses) carry the source they belong to instead: `Liberation - Marcato`, `Tune Rupture Response - Starburst`

# units
every gauge value is a whole number: energy and concerto ×100 (`ENERGY_UNIT`, `CONCERTO_UNIT`, a full
bar 10000), MV ×100 of its percent (`MV_UNIT`, 22.06% = 2206), off-tune ×10000, and forte in its
Resonator's `forteScale` units (1 by default, 0.01 for a gauge held in hundredths, 0.0001 for Lupa's
Wolflame). a value that needs decimals means the gauge needs a finer scale, never a fraction
- a bullet carries only its own hit's gains. a dodge counter's hidden +10 is the successful dodge's shared Concerto
  (# concerto), never written on the counter
- a cast hook reading what the press banks reads `currentCast()`: its `castForte`, and its bullets'
  own where it counts the whole press as it is cast (`RING_CONSUMED`'s spend)

# wuwalab
- `https://api.wuwalab.com/api/app/characters/<slug>` (e.g. `.../characters/lynae`) may be used to
  implement and update kits: stats, `abilities[*]` frames and hits, per-hit resources, buffs
- wuwalab's per-hit energy/concerto/off-tune/forte win over the kit's, but only where its hits' MV
  totals the kit's: it lists a repeated hit once (Lucy's Stage 1 is `12.15%*6+48.59%`, wuwalab shows
  two hits) and leaves out folded-in hits (Shorekeeper's Illation butterflies). a mismatch keeps the
  kit's values. an all-zero resource there is missing, not zero; a Liberation's negative cast energy
  and an Outro's -100 concerto are the engine's own spends

# iriscalcs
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
- `animFrames` = the frame of its priority-0 mark, else `totalFrame`; `castPriority` = `priority`;
  `marks[*]` (`kind: "priority"`) are the rest of `animPriority` (`{ 0: priority, frame: p }`)
- one bullet per `hits[*]` at its `frame` − 1 (the real one, not `gameFrame`), `commitFrame` = `keptFrom` − 1
  where they differ; each hit's `damage.motionValue`/`offTune` must agree with the kit's row (a mismatch
  keeps the kit's)
- `windows[*]` `time-stop`/`motion-stop` are `timestop`/`motionStop` `[start, end]`, `no-swap` is `blocks.swap`
- `totals.forte[*]` per `attribute` (one per `forteGauges` entry, in `maxForteN` order) is the press's
  gain/spend; `totals.onCast` its cast energy/concerto (×100 here); `cooldown` is seconds
- `reach` says what a press follows (`after`), `swap: true` marks a swap-in press of its own

# nanoka data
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
- lv90 Base HP/ATK/DEF are `stats["6"]["90"]`'s `life`/`atk`/`def`, unrounded; the flat Tune Break Boost is `stats_weakness.weakness_mastery`
- a buff's duration is never in `skill.desc` — it is a `skill.level[*]` row named "<Thing> Duration", and a `{n}` the text never substitutes is usually it

# frames
every pressed action declares `animFrames` and its `bullets`; a field's own bullets and
coordinated/response ones (OFF_FIELD-tagged, no `genre`) take no `animFrames`. read them off wuwalab —
`abilities[*]` of `api.wuwalab.com/api/app/characters/<slug>` — or, for a kit wuwalab lacks, off iriscalcs
(# iriscalcs above) or a frame table the user pastes (the same columns). with none, list the nanoka row's bullets
all at `animFrames` and mark the action `// PLACEHOLDER FRAMES`; a press the source leaves out keeps that mark:

- `animFrames` = `total_frames`
- one bullet per wuwalab hit, never merged: its `hitFrame` = `hits[*].frame` and its `commitFrame` =
  `hits[*].commit_frame` (left out where the two agree). its mv/energy/concerto/offtune/forte are
  the kit's own totals shared out by wuwalab's per-hit weights (the kit's numbers stay the source of truth)
- `timestop` / `motionStop` are `[start, end)` frame ranges: wuwalab's `time_stop_start`..`time_stop`
  (`motion_stop_start`..`motion_stop`), `end - start` frames from `start` (`[10, 100]` = 90). a
  table's `5-37F` tag is `[5, 37]`, a bare `122F` `[0, 122]`; a kit with neither writes `[0, n]` as a
  placeholder. a zero stop is left out
- `events[*]` are the ability's non-hit happenings (an infliction, a stack gained, `resource_gain`).
  one on a hit's frame is part of that hit: its effect goes in that bullet's own `updateDebuffs`, its
  gauge on that bullet. one between hits stays where the kit already has it, for now
- `animPriority` = `priority_timeline` whole (`[[0,10],[163,2]]` -> `{ 0: 10, 163: 2 }`): a frame
  listed twice keeps the tier listed later (Schemata of Runes' `[[0,9],[0,5],...]` is `{ 0: 5, ... }`); its 0 windows and the windows on or past the last frame stay,
  for the record. `castPriority` = `skill_priority`. a `skill_priority` of 0 over an all-0 timeline
  is missing, not 0. none on an OFF_FIELD hit or an Outro with no animation. a press wuwalab has no priority for
  takes the usual one for its kind, held its whole length: basics and mid-air basics 2, plunges 6,
  heavies 2 (forte heavies 6), dodge counters 8, skills 4, Liberations 10, Intros 11, animated Outros 10, dodges 6,
  echo casts as docs/echoes.md says
- priority never holds back a swap: `blocks.swap` = `no_swap` does, gating a swap form or a cut into
  an Outro the way priority gates every other cut (Denia's Final Act - Breakdown 160); left out where it is 0. a kit
  wuwalab lacks takes its `motionStop`'s end. the engine raises it to the `timestop`'s end (capped at `animFrames`)
  by itself, so a `no_swap` shorter than the stop needs no writing out
- pair an engine action to its ability by name, then check off-tune/MV agree; a row the kit has no
  action for is left alone, and a kit action with no row keeps what it has — say which
- Tune Break: each weapon class has its own default (tunebreak.ts); a kit whose "Tune Break Skill"
  differs lists `tuneBreak(animFrames, noSwap, [ts0, ts1], [ms0, ms1], [[frame, mv, commit?], ...])` in its
  `actions` (every break is `Input.TuneBreak`, valid only on a full bar), one a form with `breakWhen(tb, () => ...)`
  where it depends on form (Aemeath's Mech, Cartethyia's Fleurdelys)
- a press nobody makes (a field's hit, a status tick, a summon) declares no input: `Input.Background`, and stays out
  of `actions`; one that brings its owner onto the field or plays on it by itself (Brant's flips, Lupa's Set the Arena
  Ablaze, Hecate's own attacks) is `input: Input.Auto`
- cooldowns: `cooldown: 60 * s` off the ability's `cooldown` (frames) or nanoka's "... Cooldown" row;
  two presses on one button share a `new Cooldown({ frames })`
- an effect's "once every Ns" that enhances a cast with its own nanoka entries (Suisui's Sky Over
  Water) is that cast's own enhanced action drawing on a shared `new Cooldown({ frames })`, written
  into the rotation so the cooldown is enforced. an Intro's cooldown holds the handoff into it,
  never a wait row

# concerto
a kit is done only when all three sources are read:
1. per-hit `element_power`
2. flat "Concerto Regen" rows in `skill.level[*]` — they *add* on top (5 hits ×2 + "Concerto Regen 20" = 30). most skills/liberations/intros get all their concerto here; forte circuits too. the row counts the shared
   Concerto below, so a kit writes the row less it: an Intro's 10 is all shared (none written), a Liberation's 20 too. bare "Concerto Regen" = the skill's main action, prefixed = that sub-action, "Extra …" = match on words. take the damage row from the *same* skill (MVs collide across skills) and require node/genre to match. regen only adds — a proposal that lowers a value is a mis-match
3. skill/inherent *descriptions* (substitute `param` into `{0}` placeholders, grep Concerto) — put these in a buff via `addGain({ concerto: n })` from the hook the text names, never the action's own, so a re-sync can't overwrite them

the shared Concerto (engine/def/genre.ts, the game's buffs 3127, 1101002010, 3134) banks on its own on every press
of a genre, each on the caster's own cooldown (game timer, so a time stop holds it), in the Concerto hover under
the press's name: an Intro +10 (1.5s), a Liberation +20 (5s), a successful dodge (`Input.SuccessfulDodge`) +10
(0.3s). an Intro's stacks with any of its own (Discernment's 10 + 10). a Liberation's yields: a kit whose
Liberations carry their own Concerto buffs in the game data writes them as `castConcerto` and never gets the
shared one (Carlotta, Denia, Aemeath, Phrolova, Augusta, Hsin, Zani); every other kit writes none on a Liberation.

also: never write 0 over an existing value; "Resonance Cost" = liberation energy cost = `maxEnergy`.

the check: every rotation must reach 100 concerto or its outro can't fire.

# beta kits
Assumptions for a kit implemented from its text alone, with no frame data: read before adding or
changing one. Everything else (naming, units, buff wording, gauges) still follows the sections above.
Swap the predictions below for real frames once wuwalab or a pasted table has them.

## frames
- every action is `animFrames: 60`, whatever the text describes
- every hit lands at the end of the animation: each bullet is `hitFrame: 60`, no `commitFrame` (it
  commits on the animation's last frame). a multi-hit press keeps one bullet per hit the text lists, all
  on frame 60; a summon echo's hits too (`commitFrame: 0`, as every summon)
- a Liberation adds `timestop: [0, 60]` and `motionStop: [0, 60]` (its 60 no-swap frames follow from the stop); no other press
  gets a time stop or motion stop. a press whose text says she "cannot be switched out" while casting
  it takes `blocks: { swap: 60 }` as well
- an Outro with no animation of its own stays `animFrames: 0`, as in the released kits

## priority
- set `castPriority` only, never `animPriority`: the press holds its cast priority for the whole
  animation
- the tier comes from the cast, the kit doc's own fallback for a press wuwalab has no priority for:

| cast | castPriority |
|---|---|
| Basic, Mid-air, Heavy | 2 |
| Skill | 4 |
| Forte / enhanced Skill | 5 |
| plunge | 6 |
| Dodge Counter | 8 |
| Liberation | 10 |
| Intro | 11 |

## gauges
- a gauge amount no source gives (wuwalab included) is predicted, and the kit's header lists every
  one under PREDICTED so a later import knows what to replace
- a predicted on-hit gain goes on a marker bullet at frame 60 (`element: null, type: null, subtype:
  null`), so it banks with the press it belongs to

## rotations
- since every hit commits on the last frame, a cancel or dodge cancel saves nothing and can cost hits:
  press plainly unless the text gives a reason to cut
