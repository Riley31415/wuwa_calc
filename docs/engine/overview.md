# overview
The engine, kits, gear, solver and precompute, in `engine/`: one Rust crate. Every page asks it for its teams, compiled
to WASM (`web/src/state/ask.ts` and `rustworker.ts`, built by `npm run wasm` in `web/`), and the precompute runs it
natively. The docs in this folder are about the program, a part each: what it does, how it is built, how it was made
fast.

# docs
| doc | read before |
| --- | --- |
| [fight.md](fight.md) | changing how a press plays: hooks, gains, handoffs, timers, traces |
| [transitions.md](transitions.md) | changing how one press gives way to the next: priority, blocks, cuts, swaps |
| [damage.md](damage.md) | changing a stat, what a hit is paid, how its damage is worked out or summed |
| [shared-fights.md](shared-fights.md) | adding state to `Fight`, or gear that changes how a fight goes |
| [search.md](search.md) | changing how the best build is found, or `every` |
| [data.md](data.md) | reading something new from `data/`, `build.rs`, `gear.rs`, `buffs.rs` |
| [pages.md](pages.md) | changing a request, an answer, the report of a fight, the WASM's functions |
| [precompute.md](precompute.md) | changing what is solved ahead, or what a team is solved again for |
| [rules.md](rules.md) | switching a rule of the game on, or asking whether one is worth modelling |
| [speed.md](speed.md) | any change meant to make the engine faster, and any that could make it slower |

writing a kit is not here: `docs/resonators.md`, `docs/rotations.md`, `docs/echoes.md`.

# layout
in `engine/`:

| path | what it holds |
| --- | --- |
| `src/engine/` | the simulation, one file by subject: the next table |
| `src/resonators/` | one file per resonator, in a folder per attribute; `mod.rs` lists every loadout, `teams.rs` every team, and `shared.rs` has what several kits do alike |
| `src/weapons/`, `src/echoes/` | weapons by type; echoes and sonata sets by region, main stats and substats |
| `src/solve/` | the build search, and what a fight scores: the table after |
| `build.rs` | turns `actions/`, `names/`, `buffs/`, `passives/` and `bullets/` of `data/` into tables at compile time, makes `resonator!` from what the kits declare, and keeps the sources' text for the precompute (`docs/engine/data.md`) |
| `build/` | what `build.rs` makes a kit's presses, sequences and inherents with (`docs/engine/data.md` # presses, # pieces) |
| `src/buffs.rs` | what a kit takes from `data/buffs/`, and a piece of gear from its entry's `rows` |
| `src/bullets.rs` | what it takes from `data/bullets/`: how long a bullet lives, when it hits and fires others |
| `src/cooldowns.rs` | what they take from `data/passives/` and an entry's `passives`, and of a skill from `actions/`: cooldowns, charges, the next stage's window |
| `src/gear/seconds.rs` | the one place that reads the data's seconds, as an exact `Time` (`engine/time.rs`) or as frames |
| `src/gear.rs` | reads the echoes, sonatas and weapons of `data/gear/`, and what each resonator is from `data/resonators.json` |
| `src/site/` | what a page asks and is answered (`docs/engine/pages.md`), the precompute (`docs/engine/precompute.md`) and the `kits` command |
| `src/wasm.rs` | the functions the WASM exports |
| `src/main.rs` | the command line below |
| `tests/` | every test: # tests |

in `src/engine/`:

| files | subject |
| --- | --- |
| `action.rs`, `effect.rs`, `resonator.rs`, `rotation.rs` | what a kit declares |
| `title.rs` | what a press is called: a move, its stage, a note |
| `frames.rs` | a press as the game's data has it (`Play`), and the tables `build.rs` makes of them |
| `height.rs` | how high a play has whoever makes it, and when they come down |
| `buttons.rs` | each button's branches in the game's order, and the pick of the first that fits (`docs/engine/data.md` # button tables) |
| `picks.rs` | what those tables give a fight, asked before the presses' own fields |
| `mechanics.rs` | the game's own rules |
| `fight.rs`, `run.rs`, `clock.rs`, `schedule.rs`, `valid.rs` | the fight and its clock |
| `facts.rs` | what a question of the watch looked at, and what has changed since |
| `gauges.rs`, `stamina.rs` | the bars, and how much ER a Liberation needs; the stamina bar |
| `eval.rs`, `stats.rs`, `columns.rs`, `totals.rs` | the damage math: a hit's stats, then many main stats at once, then many hits too |
| `layers.rs` | the effects a fight is played beside |
| `sleep.rs` | which effects are held and asleep, and what waking does |
| `room.rs` | what a fight takes over from the last one, emptied |
| `trace.rs` | the record of a fight, for whoever shows it |

in `src/solve/`:

| files | subject |
| --- | --- |
| `search.rs`, `rows.rs`, `filters.rs`, `cost.rs` | the build search: the best build, the rows compared with it, what is compared, what a team may spend |
| `breakplan.rs` | when to Tune Break |
| `every.rs`, `forecast.rs`, `dealt.rs` | a team's best build at every price |
| `fought.rs` | the fights a team was played in |
| `team.rs`, `play.rs`, `blow.rs`, `outfits.rs`, `print.rs` | playing one, and what it scores |
| `loadout.rs` | what a loadout may wear (`Loadout`) and one choice of it (`Pick`) |

# commands
from `engine/`:

```
cargo build --release                            # `--profile quick` while working on a kit, `solve` in the precompute
cargo test --release
cargo run --release -- trace builds.txt          # every moment of each fight, then its totals
cargo run --release -- bench builds.txt 20       # how long a team takes, over 20 rounds
cargo run --release -- solve requests.txt        # one JSON request a line, one answer a line
cargo run --release -- kits                      # every press of every kit and echo as JSON, for the data export's look.py, check.py and inputcheck.py
cargo run --release -- precompute <folder>       # every team's solves: `npm run precompute`. given a stamp and a second
                                                 # folder too, only those not kept there. `--states <state> ...` for only some
                                                 # (docs/engine/precompute.md)
cargo rustc --release --target wasm32-unknown-unknown --lib --crate-type cdylib
```

`builds.txt` has a line `F ` per build, then a member each of
`loadout:weapon.set.mainstat.sequence.refinement.rotation.high.matrix`: the loadout's id, places in its lists, and 0 or
1 for high substats and for the matrix. what follows a `#` is a remark.

- `trace` ends each fight on `T`, its DPS, its seconds, the damage of each section, each member's ER as worn/needed and
  how many hits it had, or on `E` and why it can't be played
- the profiles are in `Cargo.toml`: `release` is one codegen unit and what the site's WASM is built with, `quick`
  compiles in a fraction of the time and is what the dev server builds, `solve` runs as fast as `release` and builds
  again quickly
- what a rebuild waits for: `cargo build --profile solve --timings` after an edit, which writes a page with the build script's
  run and each crate's compile under `target/cargo-timings/`
  - `build.rs` runs at each change of `src/` or `data/`. unoptimized and on one thread it took as long as the crate, so `dev`,
    `quick` and `solve` optimize it, and it makes each kit's presses on a thread of its own. pieces stay one by one: whether one
    sleeps goes by the rows of the kits before it
  - a change to it that is to leave all it writes as it was: `python tools/generated.py same`. with the same files and the same
    `src/` it is the same engine, with no solve to run
  - tests unwind on a panic and link the program too, so a profile that aborts compiles the library twice for them. `quick`
    and `solve` unwind
  - most of the rest in `solve` is thin LTO: one unit's change optimizes others again. `lto = "off"` spares that and makes
    the solver more than half again as slow
- `checked` is `quick` with the debug checks on, which no other profile has: an answer that was kept is asked again. after a change of what
  a press asks, of what a fight writes or of its clock, `cargo test --profile checked --test rated --test page`. `quick` alone is not
  enough there: an answer kept past a charge coming back fails five tests of `rated` in `checked` and none in `quick`
- the features are in `Cargo.toml` too: the game's rules and the Tune Break plans (`docs/engine/rules.md` # switching one). a command builds those in `default` unless told otherwise
- the requests of `solve` are `docs/engine/pages.md` # what a page asks
- what a change moves in the teams' solves: `python tools/measure.py run`, which builds and solves both sides in one call, with the
  tests and the count of instructions where asked. `tools/solves.py` is the same by hand, and follows up on it (`trace`, `pays`)
- **nothing is solved that is not named**: `--teams` and `--states` are asked for, and `python tools/measure.py touched` reads the
  change and says whose teams it can move. the top of `measure.py` says what both take

  | when | teams | states | with |
  | --- | --- | --- | --- |
  | a step in between | those the change can move. `sample` where it reaches everybody: the engine, the generator, what kits share | `default`, or those it is about | the tests of what changed |
  | a hand-back | the same | `four` | those tests, and `--count` where speed is in question |
  | a landing, and the last step of a change that reaches everybody | `all` | `four` | the tests, `--count` |

  - the report begins with what is solved and what is not, and with how many teams the change can reach, told by the two programs
    themselves (`docs/engine/precompute.md` # kept solves). it names those of them that were not solved: 0 moved says nothing of them
  - any change outside `src/resonators/`, `src/weapons/`, `src/echoes/` and `data/` reaches every team by that
  - a solve is the same asked for alone or with all others. of a few teams it is asked for as a page asks, as older commits have to
    answer too, and the program has no list of teams to take
  - `--count` counts a sample of its own whatever `--teams` says: every 25th team and one for each loadout those leave out. a total
    can only be held against one of the same teams, so it is not narrowed (`docs/engine/speed.md` # counted)
- `measure.py` builds every copy of the repo in a small pool of warm folders, its slots, as the path decides what is compiled
  again: rustc's incremental files are worth nothing to the same tree in another folder, copied or linked. a build takes the
  free slot whose last tree differs in the fewest files, so copies that measure at once each come back to their own. who waits
  longest is next. the last line of a step says what it waited and what each part took
  - a slot's first build compiles the whole engine whatever it is given. only the crates it depends on are copied from
    another slot, which takes no time and little room and saves a fifth of that build. a copy of a whole slot is no faster
    than a cold build
  - the tests are built with the program, in the same hold of a slot. apart, another copy's tree was in between and they compiled the
    engine anew. they, and the answers of a tree, are kept with its program, so the same commit is built, tested and solved once
  - how many slots there are and how many GB of memory are kept for a build is one file for all copies, read at each build:
    `python tools/measure.py limits`. a build writes most of a GB, and once the drive can't follow, more of them at once only
    take longer. where the system can't promise more memory a compiler dies, in any copy: a build and `rated` start once there is room
    beside what the others keep, and say that they wait for it
  - without `--count` or `--optimized` both sides and their tests are built with the `solve` profile changed by the environment (`FAST` in
    `measure.py`): few optimizations, no LTO, many units. a one-kit change takes the compiler a quarter of the work, which is more than
    the slower solves cost, those of all teams in four states too. no answer differs between the two builds. with no optimization at all
    both the compiler and the solves take longer. NTFS compression of a slot saves a third of what is written, and no time
  - each build of a slot drops what rustc took along from session to session and no longer reads (`trimmed` in `solves.py`)
  - a slot is not kept from step to step: it would stand idle while the step solves and tests
  - not one folder for all: cargo locks it for the length of a build. not a `target` for each copy, nor sccache, which leaves
    incremental crates out: both save those crates alone, and the first fills the disk. a slot grows to a few GB with its tests
  - a `target` shared through `CARGO_TARGET_DIR` takes one copy's program for another's, as cargo tells them apart by the
    times of the sources. non-incremental builds write half as much and take half as long again after a small change

# tests
all in `tests/`, as one inside `src/` is not run (`test = false` in `Cargo.toml`: it would compile the crate a second
time). 59 of them:

| file | what it holds the engine to |
| --- | --- |
| `teams.rs` | team and loadout lists that hold together: each loadout an id of its own, every listed team with rotations that go together. every press has what the data lacks from its kit, comes out as the data has it, and takes a tag its kit writes on a hit. a held press comes out as its resonator's own blueprint times it, and a press leaves her where its play has her on the frame it is cut |
| `gear.rs` | `data/gear/` read whole |
| `buttons.rs` | the pick of a button's table on small lists, and every resonator's tables: no branch that can never be met, every split of a hold or a release longer than a tap, and no written press whose every way asks what the export could not read |
| `rated.rs` | builds scored from a shared fight against their own. an effect that comes and goes pays the same whichever way it is summed. a timer stands still from the frame what it goes by runs out. a press comes out the same asked on every frame or only where it counts, and by the time stop as it is where one changes under the press before it. a press that asks for so many stacks comes out at those alone, and a held input once its button was down as long as the press asks, or, shut out until later, on the first frame that takes it. a trial gone on with ends as one from the start. a fight goes the same in the room of one like it. a fight pays every hit all that its trace lists, each effect asked by itself, for every loadout with each of its weapons and echo sets. a motion stop holds a buff that pauses as long as the bullets shot under it. whoever comes in under one is held by it where that rule is on. a tick lands on the first frame at or past its time and keeps the rest for the next |
| `sleep.rs` | what is held and asleep pays nothing, its time running on, and its ticks wake as its row says |
| `page.rs` | answers that don't turn on what was asked before |
| `every.rs` | the best build at a price against every build tried by hand, for three kinds of team |
| `reach.rs` | what each loadout has against what it is said to come from, and that no two loadouts come from the same |

- `rated.rs` plays random teams from a fixed seed, so a run repeats. a new kit joins it by being in `LOADOUTS` or
  `TEAMS`
- no test compares an answer with an older engine's: that is by hand, `docs/engine/speed.md` # same answers
