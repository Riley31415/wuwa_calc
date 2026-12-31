# precompute
Every team solved ahead of time, so that a page only asks for what a visitor changes: `precompute.rs`, `states.rs`,
`kept.rs` and `reach.rs` in `engine/src/site/`. The commands around it are `docs/site.md`.

# a run
`phrololab precompute <folder> [stamp] [kept solves]` solves every team of `TEAMS` in every state it differs in, and
writes 19 files. It exits with 1 where a team has no valid build, and names the team and why.
`phrololab precompute <folder> --states <state> ...` solves only the states named, by their files' names below, and
writes those files and an `index.json`. nothing is kept or read then: a kept team is all its states.

- a state (`State`) is one of the 9 costs of `COSTS`, with everybody's Matrix or without: how the site first shows a
  team at it. a team nobody has a Matrix in is solved without it alone
- a thread takes a team at a time, all its states, on as many threads as the processor has
- a team's states share one `Fought` (`states::solved`). every build that any of them may ask for is announced first
  (`Search::expect_best`), then each state is solved, so a fight is played once for all the states that need it
  (`docs/engine/shared-fights.md` # which fight a build gets)
- `npm run precompute` runs the tests first and stops where one fails, then this with `web/kept/`, beside the WASM and
  the pages. it builds for `x86-64-v3` (AVX2) where the processor has all of it, and says which it did: the solves are
  the same either way. GitHub promises no processor for its runners, so `web/build/solved.mjs` asks each one

what it writes, to `web/dist/solves/`:

| file | what it has |
| --- | --- |
| `s6r5.json`, ... | a cost without the Matrix: `solves` and `picks`, by key, and `v`, the format (`pack::VERSION`). the default cost's (`DEFAULT_COST`) is `default.json` |
| `s6r5_mx.json`, ... | the same with everybody's Matrix, only the teams that have one |
| `index.json` | `stamp`, a hash of the engine's sources, and `states`: the files that answer each set of filters |

- a solve is packed as a page's (`docs/engine/pages.md` # a solve, packed), a pick is its best build alone, which a page
  starts from when it compares
- the keys are the site's own (`bestKey` and `picksKey` in `web/src/game/picks.ts`, `State::keys` here):
  `t<place in TEAMS>|<cost>|`, then for each member what they are compared on, here nothing: six zeros with commas
  between in `solves`, one zero each in `picks`, an `m` ahead of whoever has their Matrix on. the filters in
  `index.json` are `filterSignature` there. all are written in both, so a change to one is made in the other
- what is written goes by state and by the team's place in the list, whichever thread was done first

# kept solves
The precompute solves a team again only where something it comes from has changed. The others it takes from `web/kept/`,
which has a file a team, named by a hash of all that team's solves come from. It says how many it took, and drops the
files of teams that changed or left. A team with an error is never kept. `Reach` and `Kept` know nothing of what is
solved, so another precompute can keep its own in a folder of its own.

- a file is written as its team is solved, under another name until it is whole, and the old ones are dropped at the
  end: a run that is stopped keeps what it had solved
- without a second folder nothing is kept and nothing is read

What a team comes from is told by `Reach` from the sources the program was built with (`src/site/reach.rs`: its
comments say how each kind of source is read):
- a change to the engine, the solver, `build.rs`, `Cargo.toml`, `Cargo.lock` or the compiler solves every team again, as
  does a build with other features (`docs/engine/rules.md` # switching one). so does a comment in a file
  outside `src/`; one inside `src/` solves none
- a change in `src/resonators/`, `src/weapons/`, `src/echoes/` or to an entry of `data/` solves only the teams with a
  loadout that reaches it. what `resonator!` fills in counts as named by the kit's `Resonator`, and the order a file
  declares things in counts too
- a change to what only answers a page (`src/site/` but for what a solve goes through, `src/main.rs`, `src/wasm.rs`)
  solves none
- it stops with a panic, naming the file, at code it can't follow: a renamed module, a `pub use` with `as` or `*`, a
  macro given a module, an `include!` in a kit, `site` named where a solve goes through
- a file `src/gear.rs` reads has to be under `data/`
- `tests/reach.rs` holds it to what each loadout really has
- how a solve is built (`x86-64-v3`, the profile) is not part of it: the solves are the same

To solve every team again: `npm run precompute fresh` here, one more on `SOLVES` in the workflow for the site.

# speed
Figures are over all 1378 teams with nothing kept, on a Ryzen 7 5800X3D (8 cores, 16 threads). Most of a run's time is
fights and what they score: those are `docs/engine/shared-fights.md`, `docs/engine/fight.md` and
`docs/engine/damage.md`. The whole before and after is `docs/engine/speed.md`.

## what is done
**Only the teams that changed.** what a single edit solves again, as tried:

| edit | teams |
| --- | --- |
| a comment in `src/`, `site/report.rs`, `site/mod.rs` | 0 |
| an outro or a rotation of Zhezhi | 24 |
| Sanhua's outro | 79 |
| the Stringmaster | 552 |
| a constant of the engine, a margin of the solver, `site/json.rs` | 1378 |

- what must stay true: a team's key turns on all its solves come from. a key that misses something keeps a wrong solve
  without a word. one that has too much only solves teams for nothing
- it was wrong for a while. `json!` named `$crate::site::json`, `Reach` followed `site` into `mod.rs` and from there
  into every page, so every loadout came from the same text and 1378 teams had 6 keys: a run from an empty folder wrote
  18 of its 19 files with other teams' solves. since then a solve's file that names `site` is a panic, and the ids are
  in the key
- guarded by `a_loadout_reaches_all_it_has` and `no_two_loadouts_come_from_the_same` (`tests/reach.rs`). the first going
  slow is a sign too: with that fault it took 4.5 s, not 0.6
- the tests don't run a precompute. after a change here, run one into an empty kept folder, again, and after an edit to
  a kit: each has to write the same files as a run with nothing kept

**The states of a team share its fights.** of the 18, 6 play nearly all: the 12 others added 245 fights to 64,213. a
build nobody announced costs a fight more, never a wrong number.

**The largest teams first** (`much_to_search`). what is left at the end is then small, so no thread plays a long team
while the others are done. a team's size is guessed from its sets and rotations: ordering by the time each really took
is no better (20.94 s replayed against 20.92).
- what must stay true: the order decides only who is solved when
- 2.1% off the wall time, and 7% off the peak memory (317 to 294 MB)

**Few allocations.** an allocation costs far more on 16 threads than on one: by all signs the threads wait for each
other over the heap, as fewer allocations and a heap for each thread both cured it. wall time, before the largest teams
went first:

| threads | commit be6ef00 | with 87% of its allocations gone |
| --- | --- | --- |
| 8 | 21.7 s | 19.7 s |
| 12 | 22.1 s | 17.5 s |
| 16 | 21.9 s | 16.7 s |

- most of what removed them is in: the room of the last fight, hits in flat tables, gear lists that are iterators
  (`docs/engine/shared-fights.md` # speed, `docs/engine/search.md` # speed)
- a second thread on a core adds 12 to 18% here, whatever the allocator: 16 threads can't be much more than that over 8,
  and now they are close to it
- the threads share nothing else that is written often: `PLANS` is locked some 10,000 times in a run, the rest is made
  once and then read

## tried, not worth it
| what | why not |
| --- | --- |
| a heap for each thread | 1.29 times as fast on commit be6ef00, at twice the memory. with the allocations gone 11.2 to 11.1 s, for 740 MB in place of 264 |
| splitting a team across threads | the longest is 2.3 s of one thread, so it only binds once a whole run nears that |
