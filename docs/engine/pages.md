# pages
How a page asks the engine and what it gets back: `engine/src/site/` but for the precompute's files, and
`engine/src/wasm.rs`. How the fight of a trace is recorded is `docs/engine/fight.md`, how a best build is found
`docs/engine/search.md`.

| file | what it does |
| --- | --- |
| `mod.rs` | `solve`: reads a request, picks what answers it, keeps the fights for the next one |
| `request.rs` | the team, picks and filters of a request, checked |
| `scored.rs` | builds as they are, a build on every main stat, what a substat roll is worth |
| `report.rs` | a traced fight as the detail page shows it |
| `pack.rs` | a solve in few characters |
| `json.rs` | JSON straight to bytes |
| `catalog.rs` | all there is to pick from |
| `kits.rs` | the `kits` command: every press that hits, every dodge and Tune Break, and every press with all it is made of, for the data export's `check.py` and `inputcheck.py` to hold against the game. not in the WASM |

# the `kits` command
a kit's `presses` are what an input can give, `played` its other actions: what a press or a buff plays, and what stands in for
another press. each has what lets it out (`input`, `priority`, `after`, `holds`, ...), `item`, its static in the kit's file or the
one it is another form of (none for what the engine gives everybody), and `made`, all else a `Press` is worked out to:

- its frames, blocks and stops, `shots` with element, type, scaling and what each gives, what the cast `gives` and `empties`,
  stamina, `renames`, node, pace, and the cooldown with its charges and the presses it is shared `with`
- `hooks` are the fields its action, its effect and each shot have written, by name: that a press has `on_cast`, not what that does

so a press made another way is the same press where its entry in two `kits` files is the same, with no solve, as long as the
code of its hooks is not touched

# what a page asks
one JSON request, one JSON answer, `{"error": why}` where it can't be met. picks have to be one a member, each a place
in the lists of what their loadout has:

| request | answer |
| --- | --- |
| `{"catalog": true}` | every loadout with its options, every team, the costs |
| `{"team": [[loadout id, main DPS], ...], "filters": {...}, "picks": null, "listed": true}` | the solve, packed as in `web/dist/solves/`. `picks` in place of null, one a member, are taken for the best build, and nothing is searched for but its main stats and what the filters compare |
| `{"team": [...], "builds": [picks, ...]}` | each of these builds as it is, nothing searched for, packed like a solve |
| `{"team": [...], "picks": [...], "mainstatsOf": 1}` | that build on every main stat this member may take, the best first |
| `{"trace": true, "team": [...], "picks": [...]}` | the fight press by press: # the report of a fight |

- a pick is `{"weapon", "refine", "echo", "mainstat", "sequence", "rotation", "matrix", "highSubs"}`: places in the
  loadout's lists, `echo` a set's, `sequence` 0 to 6, and the last two true or left out
- `filters` has `cost` (a name of `COSTS`), `matrix` (whose Matrix is on, by name), and by axis who is compared on it:
  `weapons`, `echoes`, `mainstats`, `sequences`, `refines`, `substats`. `scoped` compares on part of an axis:
  `{"resonator", "on", "value", "axis"}` with `on` one of `sequence`, `refine`, `weapon`, `weaponRank` and `echo`.
  `rank` has no axis and lists one more build, `"S2 Stringmaster R1"`
- `listed` left out is true. with false, a team whose best build can't fill an Energy bar gets an empty solve in place
  of an error. only the precompute asks so, for teams nobody listed by name
- a pick past its list, picks for another number of members and a `mainstatsOf` past the team are errors that say which
  (`request::place`). so is a loadout or a cost that isn't there
- a new option that changes a fight has to be in the team or in a pick: # speed, kept fights

## how much it may ask
rows multiply: each member's weapons x ranks x sets x main stats, times the next member's. three limits, each for what the
others can't see:

| limit | where | what it stops |
| --- | --- | --- |
| `ROW_CAP` | `web/src/model.ts` | what a page lists over all its teams, by `estimatedRowCount`. a menu undoes a change that goes past it (`withRowCap`, `take`). `solveMissing` in `web/src/state/loading.ts` refuses the same for a link, which no menu checked, before any worker is asked |
| `MOST_BUILDS` | `rows.rs` | one team's rows with all that is scored beside them, counted from the options alone, before anything is reserved for them (`Rows::at_most`) |
| `MOST_FIGHTS` | `rows.rs` | what the count can't tell: at other sequences the rotations are searched again on every set, so a few hundred builds can take ten thousand fights and more, each of them kept |

- the last two are the engine's, so no page, link or tool gets past them. the answer is a solve with one row, the best build
  with why as its error. the pages show it as any other, but for a pick menu, which has no percentages then
- `estimatedRowCount` is no upper bound: it leaves out main stats that only who is short of Energy is listed on, all that is not
  listed, and with an echo filter on, the sets that are solved but not shown. `Rows::at_most` is one:
  `a_request_comes_to_no_more_builds_than_it_is_counted_for` (`tests/page.rs`)
- `MOST_BUILDS` is above the most that the menus let through for any team without an echo filter, counted for every team and
  every set of axes at s0r1 (no `scoped` ones). raising `ROW_CAP`, or longer lists of gear, need that counted again
- a pick menu's percentages (`showRatios`) open one more comparison than is listed, so they may pass `ROW_CAP`, and stop at the
  engine's limits
- kept fights count too, so a request within `MOST_KEPT` fights of the limit can be met or not by what was asked before

# a solve, packed
`[best, rows, scores, hidden rows, hidden scores]` (`pack::packed`). hidden rows are not listed: the listed ones are
measured against them. `web/src/game/run.ts` reads it (`unpack`), and `web/src/state/rust.ts` for the account and
insights pages: a change here is made in both.

- a build is six numbers a member: weapon, set, main stat, sequence, refinement, and flags (1 the Matrix, 2 high
  substats, the rotation from 4 on). a row that is the best build is `0`
- a score is `[names, damage, seconds, by member, sections, by section, frames, dps, error, warning]`, the last two left
  out where there is neither, the error null ahead of a warning. damage by member is pairs of a place in `names` and an
  amount. seconds and DPS are in tenths, cut and never rounded up, a section's length in frames
- a build that can't be played has only its error
- `VERSION` is written into the precompute's files as `v`. no page reads it

# the report of a fight
`report::report` words a traced fight for the detail page, `web/src/game/trace.ts` reads it. the build is scored first,
from a fight that is kept if there is one, then played once more with a trace.

| key | what it has |
| --- | --- |
| `rows` | each press, with the stats, gauges and buffs behind it: when, how long and how cut, its hits, what it was paid by whom, what moved the bars, what was held |
| `presses` | what the page says of a press wherever it is played (its frames, blocks, bullets), once each. a row has its place |
| `sections` | the lines of the log, by section, each with the rows it opens into |
| `energy` | the ER each member wears and needs, with who filled the bar for the Liberation that asks for most |
| `erRolls`, `substats` | how many ER rolls each takes, on their substats and on high ones; what the fight loses with one roll less of each substat |
| `score` | the score as a solve's row has it |
| `members`, `texts` | the members' names; every name said, once each. all else has places in it |
| `gameRows` | beside each of `texts`, the game's rows of the effect it names (`Effect::rows`) as text (`row_text`: a buff's number, `passive 1511710007`, `tag -648310348`, `S3`), none for a press or an effect that names none. the page shows them where a held buff is hovered |

- a line is a press by itself, the stages of one move pressed in a row (`Move 1` to `Move 3` read `Move 123`,
  a note any of them has said once behind it), or one summon over and over (`x5`). all a field dealt is summed once more
  under the press that laid it
- the bars before and after a press are as if every press landed whole, in the order they were cast, whenever its hits
  came (`Report::bars`)
- a press past the fight's end has a row and no line
- a row shows the stats of its last hit that dealt anything
- how long a held buff has left and when it next ticks are exact, in the units of `Time`: `trace.ts` makes seconds of them

# JSON
- a solve and a trace are written straight to bytes (`src/site/json.rs`): its `json!` is written as serde_json's, but
  builds no tree. the keys go out in the order they are written in, and one with `IfAny` is left out where it has
  nothing
- what can be written is `Say`. `Each` is a list of an iterator, `Number` a number that goes without its `.0` where it
  is whole
- the catalog, `kits` and the precompute's index still go through serde_json's `Value`. so does reading a request
- whoever uses `json!` imports the module too (`use super::json::{self, json}`): the macro may not name `site`, as a
  solve goes through `pack.rs` (`docs/engine/precompute.md` # speed)

# WASM
`room(bytes)` gives the address to write the request at, `solve()` runs it and gives the answer's length, `answer()` its
address. the page provides `progress(share)` and `panicked(address, length)` in a module named `page`.

- `web/src/state/rustworker.ts` calls them, a worker an instance, one request at a time. `web/src/state/ask.ts` starts
  up to 8 workers, one less than the cores, and hands a request to the worker that came free last. they share the
  compiled code, and nothing the engine made or keeps
- `progress` is a share of the rows of a solve: up to a half while they are found, then while they are scored. the
  worker passes it on every 100 ms at most
- a panic calls `panicked` with its text, then aborts. the worker answers with the text and drops the instance, with all
  it kept: the next request starts a new one
- an instance's memory never shrinks

# speed
Figures are from a Ryzen 7 5800X3D, the WASM under Node 26. no browser and no phone was measured. How to compare and
time a change: `docs/engine/speed.md`.

## what is done
**Kept fights** (`LATEST` and `MOST_KEPT` in `src/site/mod.rs`). the fights of the team last asked for are kept, and the
next request for it starts from them. past `MOST_KEPT` of them none are, as a page's memory never shrinks. an answer
never turns on what was asked before.
- a request takes them out before it starts, so another team's are dropped by then. they are counted once it is answered
- what must stay true: whatever a request can say that changes a fight is in the team, which `Latest` compares (each
  loadout and who is the main DPS), or in a pick, which `Fought` tells apart. the cost and the comparisons are not kept
- guarded by `an_answer_is_the_same_whatever_was_asked_before` (`tests/page.rs`): it fails where the team is not
  compared
- measured at a cap of 100, in WASM over 30 teams of 4 or more requests: `mainstatsOf` 316 to 12 ms in all, later solves
  -23%, single builds -21%, later traces -13%, `builds` -11%. a team's first solve gains nothing
- the first request after another team's pays for dropping its fights: some 0.02 to 0.04 ms, 0.65 at most
- it helps the team page. on pages that ask about many teams a worker seldom gets the same team twice running (0 to 3%
  of requests), so it buys next to nothing there and costs 0 to 6 MB over all workers

the cap is 200: about 18% faster than 100 on short visits to a team, for up to 66 MB more on the worst visit tried. 9
visits of 85 requests in all on one worker, on a busy machine, so the times are rough:

| cap | requests that start from kept fights | time | team page, one team over 3 workers |
| --- | --- | --- | --- |
| 0 | 0% | 8.4 s | 279 MB |
| 25 | 74% | 7.9 s | |
| 50 | 82% | 7.2 s | |
| 100 | 82% | 7.2 s | 303 MB |
| 200 | 88% | 5.9 s | 369 MB |
| none | 89% | 5.9 s | 373 MB |

- with no cap, 57 requests to one team in one worker take 538 MB, where they take 258 at any cap up to 200
- a cap in bytes would be exact, as a fight holds from 0.05 to over 1.5 MB, but takes counting in several files to win
  back 20 MB at most
- the largest memory seen is not from this: comparing up to 3,000 rows at once took one worker to 642 MB with nothing
  kept, before a row and the answer's text took less

**A row holds no fight, and the answer's text gets its room at once** (`Run::traced`, `ROW_BYTES` in `pack.rs`). a listed row had
an empty place for a traced fight in it, twelve times what the rest of it takes: that is a pointer now. text that outgrows its
buffer is moved to one twice as large, and is there twice until it has moved: a solve reserves by its number of rows
instead. the memory of a new worker, in WASM:

| rows, and builds not listed | before | the pointer | and the room |
| --- | --- | --- | --- |
| 3,000 and 44,778 | 181 MB | 138 | 112 |
| 4,500 and 47,548 | 281 MB | 234 | 184 |
| 40,500 and 47,635, refused since | 347 MB | 267 | 231 |
| 243,000 and 47,688, refused since | 1,122 MB | 858 | 498 |

**A trace scores from the kept fight** (`traced`). the solve before it has played that build mostly, so the trace plays
one fight, not two.

**Names are worded where they are shown** (`Name` in `engine/trace.rs`). a trace notes the effect and its stacks, and
`Said::text` words them: the report shows one moment a row, while a trace has a source at every moment.
- what must stay true: a name that goes by how the fight stands is `Shows::By`, which is worded at once. any other has
  to come from the effect and its stacks alone
- 60 traces: 2.02 to 1.67 s natively (-17%), -19% in WASM

**Answers go straight to bytes** (`json.rs`). 60 traces: 1.67 to 1.06 s natively (-36%), -36% in WASM. it replaced
building a `Value` for every row and dropping it again.

no test guards the words of a report or the order of its keys: compare traces byte for byte with an engine from before
the change.

## where the time goes
in WASM at commit be6ef00, before all of the above, a first request against the same one asked again:

| request | first in a new worker | code compiled, engine new | again |
| --- | --- | --- | --- |
| catalog | 73 ms | 36 | 15 |
| the slowest solve | 361 ms | 298 | 299 |
| a trace | 134 ms | 68 | 45 |
| `mainstatsOf` | 49 ms | 10.8 | 8.3 |
| the fastest solve | 42 ms | 7.2 | 4.7 |

- 35 to 65 ms of nearly every first request is the browser's: it compiles a function the first time it runs. a page has
  no switch for it
- the engine's own first use is small but for two things: the catalog makes every kit and every team, and a team with
  planned Tune Breaks has them worked out (`docs/engine/search.md` # Tune Break plans)
- the catalog is 644 KB of JSON, a trace 448 KB in the middle and 830 at most, a solve some hundred bytes. passing a
  trace from the worker takes 1 ms, parsing it 4.4: the worker is not what is slow

## measured, not done
choices for the owner. the gains were measured in Node or modelled there, some before what is done above:

| what | gain | cost |
| --- | --- | --- |
| **strip the WASM's symbols**: `-C strip=symbols` in `wasm()` of `web/build/solved.mjs`, as the dev server has it | 5.2% less to download (705 to 669 KB gzip). no change in speed | a browser's profiler shows no function names. a panic's text is the same |
| **start with 32 MB**: `--initial-memory=33554432` | a first catalog 76 to 67.5 ms, a first trace 116 to 106 | a worker that only solves small teams starts at 32 MB, not 4. the catalog is a file now, so only traces gain |
| **ship the planned Tune Breaks**: the precompute writes the 1,286 it works out, the page sends a team's with its request, the engine takes them as known | a first solve of a team with Mornye 181 to 75 ms, a first trace 143 to 84. a team with no plan gains nothing | 2.2 KB (gzip), some 60 lines in Rust and TypeScript. `web/kept/` has to keep a team's plans beside its solves. a plan has to come from the engine the WASM was built from. one that is missing costs time, never a wrong answer |
| **warm up a second worker**: after the first answer is drawn, send an idle worker a trace and a comparison of a fast team | the next small solve in another worker from about 60 ms to between 6 and 20, a trace from about 100 to 40 | 100 ms of a core. never in the worker that is asked next: it made the first trace slower (93 to 110 ms). to be checked in real browsers |
| **give the insights page the best build it has**: its `substats` and `scoped` requests send no picks, though the shipped solve has them | on the slowest of six teams 369 to 78 ms, on four typical ones within 2 ms | a few lines in `web/src/state/rust.ts`. `scoped` was not tried, and the page is off (`DISABLED` in `web/build/pages.mjs`) |
| **send a team's requests to one worker** | only the insights page's support views: 30% less on a stretch of 90 requests. the team page does it already | requests wait for that worker while others are idle |

## tried, not worth it
| what | why not |
| --- | --- |
| keeping the lines of what a member always wears worded too | 3.5% off a trace natively, 1% in WASM, for more code |
| a list of free memory for each thread, in WASM | 2% |
| fat LTO, `simd128`, both, `opt-level` 2 | within the noise. `simd128` would also ask for Safari 16.4 |
| `opt-level` `s` | 17% smaller before gzip, about 12% slower |
| warming up in the same worker, ahead of the first request | slower: see above |

not tried: `wasm-opt`, and threads inside one instance, which need headers for cross-origin isolation.
