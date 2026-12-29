# data
What the engine takes from `extract/data/`, the game's data as `extract/engine/` writes it from wuwa_extract's exports: never
edited by hand. Two ways in:

| from | read by | when |
| --- | --- | --- |
| `actions/<resonator id>.json`, `buffs/<resonator id>.json`, `passives/<resonator id>.json` | `build.rs`, into Rust tables: `M1310` (its plays) and `K1310` (its skills), `B1310`, `P1310` | at compile time |
| `resonators.json`, `gear/echoes.json`, `gear/sonatas.json`, `gear/weapons.json` | `src/gear.rs`, embedded in the program as they are | a file whole, the first time any of it is used |

- a kit names a table's row with `play(M1310, "...")` and `B1310.buff(...)`. both are looked up while compiling, so a
  row that isn't there fails the build
- `build.rs` also writes the text of `build.rs`, `Cargo.toml`, `Cargo.lock`, `src/` and `extract/data/` into the program
  (`SOURCES`), and the compiler's version (`TOOLCHAIN`): the precompute tells from them what a team's solves come from
  (`docs/engine/precompute.md` # kept solves). the WASM has none of it
- `build.rs` reads the kits as well: `resonator!` has an arm for each kit that uses it, of what the kit declares
  (`docs/resonators.md` # kits), and `LISTED` has the same names for `Reach`
- a new field in a row of `actions/` or `buffs/` is written out in `play`, `skill` or `buff` of `build.rs`, and added to
  `Play` (`engine/frames.rs`), `Skill` (`src/cooldowns.rs`) or `Row` (`src/buffs.rs`). one `build.rs` doesn't know is ignored without a word, but for a name
  in `onCast` or `effects`, which stops the build
- what a row's frames mean is `docs/resonators.md` # frames, and how a press is made of its row and its kit
  `docs/engine/fight.md`
- reading the JSON at build time in place of the first use would save about 1 ms, 4 in a new page: not worth it

# resonators
- `extract/data/resonators.json` has, by its id, what every resonator of the game is, its kit written or not: element, weapon
  type, body, max Energy, Forte caps, base stats and talents. a kit writes none of them: `r.element()`, `r.weapon()`,
  `r.body()`, `r.max_energy()`, `r.max_forte()`, `r.stats()` and `r.talents()` read them (`src/gear.rs`). what a loadout
  has past them goes on its gear (the Waybreaker's mechsuit level is its weapon)
- a Forte cap there is 0 where no play fills or spends the gauge. a kit that counts a gauge in units of its own, or
  leaves one out, gives its three caps as `max_forte: Some(..)`
- `body: Some(..)` is for a kit that plays another body's moves than its id's (Spectro Rover, id 1501 with the female
  1502's)
- a play's hits bring their element, damage type, subtype and scaling, one each. a cast gives none: a hit the kit writes
  by hand (`At::Frame`, `At::BehindEach`) needs them on its bullet or on its action. an action's also stand over its
  plays', and a bullet's over its action's. a hit that deals damage and lacks one stops the program with the action's
  label
- a play that deals another type in some state has its own key: name that one, not a `kind` (Camellya's Pruning)

# buffs
`extract/data/buffs/<resonator id>.json` has the numbers of a resonator's buffs, by the game's row, which
`extract/engine/buffs.py` writes (`docs/extract/gear.md` # Resonators: what each number is read from, and what is left
out). what gives a buff, when it works and what ends it early are the kit's:
```rust
static S1_CRIT: Effect = Effect { name: "Sanhua S1: Solitude's Embrace", ..B1102.buff(1102901002) };
static ZHEZHI_OUTRO: Effect = Effect { name: "Zhezhi: Outro", ..buffs!(B1105, 2002202111, 2002202112) };
static S5: Effect = Effect { name: "Sanhua S5: Unraveling Fate", when: BURSTS, ..B1102.buff(1102905001).worn() };
```
- `B1102` is a resonator's table, `extract/data/buffs/1102.json`: a row is not always in the table its number starts with
  (an Outro's is 2002...)
- `.buff(id)` is the whole of it: its stat, paid for each stack, its time, its stacks and how they run out, and whether
  a swap ends it. a field the kit writes stands over the row's. a state that pays nothing is a row too, with no stats:
  what it is for is the kit's to write over it
- `buffs!` is several rows that come and go together, as one. the build fails where their times, stacks or swaps
  differ. each must pay one stat: a row with none fails the build there, as in `line`
- `.worn()` makes it a piece, for a row that is there for good
- `.line(id)` is a row's stat alone, for a `Pay`, or beside a stat the import lacks. a row of several stats fails the
  build there. `.line(id).1` is its number, where the kit gives it a tag of its own (one the import has no word for, so
  left off the row) or takes one row's from another's
- `.lasts(id)` is how long a row lasts and nothing else, for an effect that writes the rest itself:
  `duration: B1105.lasts(1105040011)`. a row that is there for good fails the build there. `.frames(id)` is the same as
  a number, for a sum of rows, or a press the game bars with a buff in place of a cooldown (# periods and cooldowns)
- what an effect names is its `rows`, which no fight reads: `tests/rows.rs` checks them in the source, and a traced
  fight says them for the page (`docs/engine/pages.md` # the report of a fight). a stat the import has is read from it
  with one of these three, in the effect or in a const or function of its file the effect names: from the row, or from
  another of its rows that pays the very same (two forms of one state). a row that pays none may be named alone
- rows that are the steps of one sum (5% for each 10, one row a step) are named by their first and last, which the
  kit's `Convert` reads
- every row in `rows` says its kind (`engine/effect.rs`): `buff(1105001028)`, `passive(..)`, `skill(..)`, `bullet(..)`,
  `tag(..)`, since one number can be a buff and a passive both. a table reads a buff by its bare number.
  `sequence(5)` is what a sequence multiplies its moves' rates by, `sequence_skill(3, 12101201)`
  and `sequence_bullet(5, 120999004)` where a skill or a bullet has its own: the import's `"S5"`, `"S3 12101201"` and
  `"S5 bullet 120999004"`. the engine adds every `MulMv` a hit has (`engine/stats.rs`), so it stands as it is only on
  a move no other `MulMv` is on
- before using a row, read what it asks for: `python -I extract/engine/buffs.py <slug> --show`

# periods and cooldowns
each reader gives frames, and fails the build where the row has no such time:

| what | reader | from |
| --- | --- | --- |
| a buff's ticks | `..B1505.ticks(1505009005)` in place of `..TICK`: its period, and whether the first comes at once | `period`, `ticksAtOnce` |
| its period alone, for an `Every::By`, or a kit whose first tick is its own | `B1410.period(1410010103)` | `period` |
| how often a row has ticked by some frame, where its period is no whole number of frames | `B1104.ticks_by(1104101040, frames)` | `period` |
| the gap between two answers of a trigger | `Duration::Frames(B1403.cooldown(1403907001))` | `cooldown`, or `cooldownPerTarget` |
| the same of a passive | `Duration::Frames(P1307.cooldown(1307073))`; `P1211.cooldown_of(rows)` for rows that all have one | `passives/` |
| the cooldown presses share, with its charges | `static BECKON_CD: Cooldown = K1211.cooldown(1211045)` | `cooldownSeconds`, `charges` |
| what a Sequence makes of it, where the game has another skill then | `upgrade: K1403.upgrade(&S1, 1403015)` | the same, of that skill |
| when a skill's next stage opens, and how long it stays open | `K1301.opens(1301610)`, `K1301.stays_open(1301610)` | `nextStage` |

- a press has its own skill's cooldown from its play: it writes none. its charges it does write (`charges`). a later
  stage of a skill has 0, which is none
- a cooldown the game keeps as a buff that bars the press is that buff's time: `cooldown: Some(B1410.frames(1410100014))`
- a kit counts a cooldown once, whether the game has one for each target or attacker: the same against one enemy
- a period that is no whole number of frames keeps the rest for its next tick (`ActiveBuffInternal.PeriodCallback`), so it
  is never rounded: `period` and `ticks` refuse it. `Every::Frames` can't hold one either, so the kit counts the ticks
  that came due on a clock it has (Lingyang's drain)
- `cooldownDelay` is not read: no kit has a skill with one
- `tests/rows.rs` refuses each of these times, and a duration, written by hand where a row the effect names has the very
  same, and a press's or a shared cooldown the skill it plays has. a time that differs from its rows stays by hand, with
  a row in `docs/kits.md`
- 7101 (the Waybreaker) is from before the seconds: its plays have a `cooldown` in frames, its kit the rest by hand

# seconds
`frames` in `src/gear/seconds.rs` makes frames of every time the data has in seconds, for `build.rs` and `src/gear.rs`
both:
- a time ends on the first tick at or past it (`TimerSystemInstance.Tick`): 0.034 s is 3 frames, 0.1 s is 6. no time
  stays 0
- one under 20 ms ends on the next tick, 1 frame: a buff's timer is then `Next` in place of `Delay`
  (`ActiveBuffInternal.ResetDurationTimer`, and `ResetPeriodTimer` for its period)
- a skill's cooldown is a `Delay` of 20 ms at least (`GroupSkillCdInfo.StartSkillCdTimer`), so one under 20 ms would be
  2 frames, not 1. none is: every echo's is 8, 12, 15, 20 or 25 s

# gear
`extract/data/gear/` holds every 3- and 4-cost echo, every sonata and every weapon of 4 stars or more, which
`extract/engine/gear.py` writes from the game's rows (`docs/extract/gear.md`: making the files, what makes one special).
`src/gear.rs` embeds the files, and makes what a name stands for the first time it is used, then keeps it. An entry is
kept by the game's id, an echo's its monster's, and has its English `name`.

A name in `src/echoes/` or `src/weapons/` is one line, with that id:
```rust
HERON_MAINSLOT [HERON] = echo_with(6000052, heron);        // its casts in brackets, in order
MOONLIT_CLOUDS = sonata(8, MOONLIT_CLOUDS_FIVE);
VERDANT_SUMMIT = weapon(Rarity::Limited, 21010016, VERDANT_SUMMIT_GEAR); // its tier is not in the game's data
```

- an entry has only what always holds: its stats, an echo's cost and casts, a sonata's echoes, a weapon's type. a list
  of five numbers is one a refinement. every buff is written in Rust
- `sonata` takes what its last piece does as `Effect`, `weapon` what it does at each of its five refinements (`ranks!`).
  the entry's name and stats are added to it
- `echo` is for one that only deals damage. an entry with `"buffs": true` does more, and using it through `echo` panics
  with its name: `echo_with` takes a function that edits the mainslot and its casts. it also corrects any other echo
- `readies_outro!` writes the edit of an echo that only readies a buff for the next Outro, `gives_at` has a cast give
  its buffs that many frames in, whether it hits or not
- `gaze!`, `CONCERTO_ON_SKILL` and `after_tune_break!` (a buff for each wearer as anybody's Tune Break ends) are effects
  several weapons share (`weapons/shared.rs`)
- a weapon only had at one refinement is another name: `MARCATO_R5 = only(&MARCATO[4])`
- names are declared in `loaded!` and `echoes!`: the precompute reads each entry of those by itself, and any other macro
  counts for every team (`DECLARING` in `src/site/reach.rs`)
- `tests/gear.rs` makes every entry of the three files, used by a kit or not
