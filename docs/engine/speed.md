# speed
How to tell whether a change made the engine faster and left its answers alone, what the last round of it came to, and
what holds in every part. What was done in a part, and what a change there must keep true, is in that part's doc
under # speed.

# when a change is taken
- its answers are the same bytes as before, or every number is within 0.01% where only the rounding of a sum moved. a
  build picked in another's place counts as the same only where its DPS is within that too
- a fix that moves answers is a change by itself, with what it moves written down. it never rides along with speed
- what moves an answer for speed is the owner's to choose, with what it costs measured over every team:
  `SKIP_GEAR_PREDICTED_BEHIND_BY` is one, `ROTATION_MARGIN` beside it an older one (`docs/engine/search.md` # rotations
  after the first)
- it has to pay for its lines. 1 to 3% of a run for a hundred lines and more was taken back or left out each time, and
  a gain under 10% is not worth a change that every kit, or every kit's author, then has to follow
- what it relies on is written in the part's doc, with the test that fails where it is broken

# same answers
Put a copy of the engine from before the change in a folder outside the repo, and build both the same way:
```
git archive HEAD engine import | tar -x -C <folder>    # from the repo's root, with the change not committed yet
cargo build --profile solve --manifest-path <folder>/engine/Cargo.toml --target-dir <folder>/target
```
then compare byte for byte what the two write (the commands: `docs/engine/overview.md` # commands):

| what | how | what it alone catches |
| --- | --- | --- |
| the whole precompute | `precompute <folder> x` with one stamp and no kept solves: 19 files | a kind of fight that few teams have |
| page requests | `solve requests.txt`: every form in `docs/engine/pages.md`, with traces, comparisons on each axis, teams with planned Tune Breaks, the Matrix, and members of teams that are not listed | filters, reports, and what no DPS shows |
| the same requests in another order | grouped by team, shuffled, and each in a process of its own | what the last request left behind |
| the same through the WASM | the release build in Node, called as `web/src/state/rustworker.ts` does | the page's build |
| `trace builds.txt`, `kits` | random builds | a press or a hit that moved where no total did |
| the tests | `cargo test --profile quick`, and with the checks of what is kept on, `--profile checked` | |
| kept solves, after a change to `src/site/` or `src/resonators/teams.rs` | `docs/engine/precompute.md` # speed | a team with another's solves |

- a sample is not enough: one change passed 120 teams and 90 traces, then panicked in the whole precompute, on fights
  that are refused
- the listed teams are not enough: one moved the time to a buff's next tick in the traces of teams nobody listed, and
  passed all else. 35 of 51,784 requests showed it
- the tests are not enough: they hold the engine to itself, not to the one before it. for a rule that has a test, break
  the rule on purpose in a copy and see the test fail
- native and WASM gave the same bytes for every request tried
- the copy and its build are deleted afterwards

# how fast
| what | how | says |
| --- | --- | --- |
| the precompute | as above: wall time, CPU time and peak memory, on all threads | the whole of it. it takes no number of threads |
| page requests | `solve`, on one thread. each request alone in a process, then all in one | a first request, and one asked again |
| the WASM | the same in Node, a new process for each first request | what a visitor waits for, but for the download |
| one fight | `bench builds.txt 20`, one thread: a fight a build, with no layers and no search but for a planned Tune Break's, in the first round | the fight alone |

- take turns: one engine, then the other, round by round, five rounds or more. look at the least and the median, and
  call it a difference only where the two ranges don't touch
- nothing else may run. with other work on every core the same precompute took 25 to 33 s in place of 12. its CPU time
  moved by some 5%, so on a busy machine that is the one to compare, or better the process's cycles
  (`QueryProcessCycleTime`), which moved by 3%
- between two copies of one engine on a quiet machine, a total differs by up to 1.6%, a single request by 5%, and a
  short run on one thread by 2 to 4%. a gain of 1.5% in 3 rounds was gone in 6
- one thread and 16 answer different questions: what saves allocations showed 2% on one thread and 12% on 16
- a count doesn't have noise: fights, presses, layers. no command prints them, so add a counter in the copy
  (`Fought::played_fights` has a team's fights). it tells whether a change does what it was meant to where the clock
  can't

# counted
A difference of 1 or 2% that a race can't place is found by counting instructions, which come out the same each time: `python
tools/count.py base` before the change, `diff` after it. its top says how it is run and what it needs. it solves a slice of the
teams in four states under DynamoRIO, built as the precompute builds, and holds the two sides against each other by source line.
the slice is the same whatever teams `measure.py run --teams` solves beside it.
`--requests <file>` counts what a page asks in their place: the slice compares nothing, so what a comparison spends beside its
fights hardly shows in it.
- it counts work, not time: what a memory access or a real mispredicted branch costs is still the race's to say
- by function it misleads, as another build inlines other functions. by line it holds
- where `chkstk.asm` is among the files that moved, a function that runs often has more than a page of stack, and that is checked at each
  call: `python tools/frames.py <before> <after>` names it, from two built programs. it may be one the change does not touch, as what is
  inlined into it turned. what helps is to keep the large and rare part out of it (`#[cold]`, `#[inline(never)]`)
- an allocation counts for less than it takes: the count has an allocator of a few instructions, where Windows' own heap was 7%
  of all instructions on four teams. so a change that saves allocations still wants a race
- what made two counts of one program differ, and what holds it still now: the seed of std's hash maps (`client.rs` of
  `tools/count/` answers for the system), the heap's own work and where it puts things (the allocator of `driver.rs`), where
  the stack starts (`driver.rs` begins at a page's edge) and where the program is loaded (linked at one address)
- until December 2026 it counted under `valgrind --tool=cachegrind` in WSL, a musl build. **a figure of one counter is not to be
  compared with one of the other**: 624852b -> 90d2f8e is -12.3% now and was -9.24%, as a call takes more instructions in the
  Windows build and that change took calls out. 18f20fe -> 331c8aa is -8.27% and was -8.29%. old figures are marked with the
  counter that gave them, not converted
- a tree against itself is 0.0M apart, whatever each target folder was built from before
- two builds of the same sources are not always the same program: commit 4e0a612 against ff48e94 counted -10.016% on target
  folders built on from earlier sources and -9.987% built from nothing (5M of a side), each the same again when the same two
  programs were counted twice more. so 0.1 to 0.2 points between two measures of one change is the build's, not the change's
- the counted build keeps the 16 code units and the thin LTO of `solve`. more units compile a one-kit change sooner, but a change of the
  generator or the data takes as long as before, and the count then says other things of a change: of one commit +0.23% with 64 and with
  256, -0.01% with 16. without LTO a side counts 63% more, so it is another program. counts of builds with other settings are
  not to be compared
- an edit anywhere can turn what the compiler inlines elsewhere, always the same way for the same sources: picking the teams by an
  edit of `precompute.rs`, as was done before the tool, moved 68M (0.4%, valgrind) of commit 624852b, 184M of it on the one line of
  `library/core/src/slice/cmp.rs` that calls `memcmp`. so a difference under some 0.5% is only the change's where the lines it
  touches show it
- until January 2027 an effect's bit among the watch's facts was its index, given on first use in the whole process, modulo 64. one
  effect more moved the index of all after it, so other pairs shared a bit and the watch asked again for nothing: a split of one
  state of Hiyuki's counted +44.3M (+0.264%) in one process and -7.0M with `--teams`. now each fight gives the bits, and only to
  what a question of the watch reads (`Changes`): -30.3M (-0.181%) in one process and -194.5M (-1.044%) with `--teams`, and the same
  split is -6.8M in both. older figures of changes that add or take away effects may be off by as much
  - in the slice a fight puts up 97 effects on average (at most 135) and the watch reads 15 (at most 23). of those 12 shared a bit
    with another of the fight, and none does now, so a wider mask has nothing to win
  - the bit is looked up only while the watch asks (`Fight::is_asking`). looked up at every read, it cost more than the asks
    it saved (+63.1M), and kept in the pools' `Place` more still (+236.1M). the read has to stay inlined (+74.7M where it was not)
- the slice is every 25th team, which leaves 8 of the 74 loadouts out, and 7 teams more that have those (9% more to count). a
  slice of 40 teams would have every loadout too, for two thirds of the work, but it leans to the odd teams
- a split slice makes the team list, the gear and the kits' tables again in each process: 8 processes add 270M (1.3%) to a side,
  and move the difference by less than 1% of itself (-2,507M whole, -2,503M in 8). it is split by how long each team
  took, so anew after each `base`, and the total in 8 moves by some 0.1% with that. both sides of a `diff` share one split, but
  totals of two are only compared with `--split 1`
- sampling the threads from outside gave too few samples to tell 1% apart: a thread at idle priority is slow to be stopped

the figures below are valgrind's (`callgrind`), of every 25th team alone, in one process (`--every 25 --split 1`).

the amplify keys and the rounding, of 17,807M instructions before them:

| | M |
| --- | --- |
| all of it | +105 |
| `Tag::pays` on every line paid | about +80 |
| the sums over main stats, `Columns` | +3 |
| a hit rounded as a Crit and as none, its rate made exact | +1 |
| the keys' product in `Factors::new` | +2 |
| a `Row` one stat longer, copied and compared | +15 |
| `Row::pay` with a loop that calls nothing | -143, so 38 under before |

what a question that finds nothing costs, of 18,322M before (# a team pays only for what it uses):

| | M |
| --- | --- |
| a question to the fight's own effects that looks at no layer keeps no list (`Fight::asked`) | -542 |
| an effect's two lookups, the fight's place and the layers', side by side in one list (`Place`) | -612 |
| no walk where nothing converts, no search for the next hook, no ask for a Tune Break on a bar that isn't full | -436 |

no team of the slice takes more instructions than before. four states of every team, five rounds in turns, medians: 89.9 and
82.0 s of CPU, and the ranges don't touch.

expiry, telling hits apart and ticks, of 16,745M before, each step on top of the last. the parts' docs have what must stay
true (`docs/engine/fight.md` # speed, `docs/engine/shared-fights.md` # how hits are kept):

| | M |
| --- | --- |
| each pool keeps when its first runs out, and only one that is due or lost its first is looked through (`Pool::run_out`). that nothing is due is seen without a call | -678 |
| a hit's stats are looked for by their sum first (`Row::mark`), compared in whole after, and no `Row` is copied on its way. like hits are looked for among those with the same stats alone (`Alike::before`) | -418 |
| what ticks is gone through in place, a pool is passed by unless something of its own runs out, and moving its clocks says the next tick too (`tick_pool`). the time stops still to end are a slice (`Clock::live`) | -469 |

no solve of the slice takes more instructions than before, whatever it ticks or lets run out. four states of every team,
five rounds in turns, medians: 88.8 and 82.8 s of CPU, on a computer that other builds shared, so the ranges just touch.

the watch's answers kept while what they looked at stands (`docs/engine/transitions.md` # the watch), by the slice of
`count.py diff --split 1`:

| | counter | |
| --- | --- | --- |
| the prototype, on commit 5373e37 | valgrind | 16,260.4M to 14,750.8M, -9.28% |
| the same, on commit 80e4f56 | DynamoRIO | 15,953.6M to 14,384.2M, -9.84% |
| as it went in, on commit 3384da9 | DynamoRIO | 15,847.9M to 14,303.1M, -9.75% |
| as committed, 4e0a612 against ff48e94, built from nothing | DynamoRIO | 15,842.3M to 14,260.1M, -9.99% |

- writes that can't leave out what they change (`Told`) cost nothing to be seen: 12.9M (0.1%) less with them
- the search for cut frames was 19.2% of the instructions, and 10.0% are left of it (`callgrind`). over every team in four states it asks
  7.6M times, not 27.5M, for 4.45M presses
- the prototype took 7.6% of the precompute's processor time: 8 pairs in turns on a busy machine, all between -7.2% and -11.4%
- a store of whole searches across fights was not built: 4.45M searches are 18,233 different ones, but what is known as a press begins picks
  the wrong cut in 1.1% of them, so it would have to check at every change anyway. it can win no more than the 10.0% that is left
- searches worked out as the engine builds, by pairs of presses, could win 2.5% at most, and a member's whole visit from a tape
  little past that store: the hooks, hits and timers have to run

tried and dropped: letting every tick be a moment that what asks who inflicts sees. the answers are those of `Fire::Do` alone, at +0.82%, most of it
for Rebecca's and Cartethyia's ticks, which nobody asks of.

tried and dropped: finding where the hits still to land that are due end by halving their list, sorted by due (-27M).

the trace's work (its moment, rosters, worn lines and the row it shows) stands out of line behind one question in
`evaluate`, where each evaluation used to read the bars for it, and the function's stack is under a page again: on the
same tree +0.42% went to -0.43%, so -0.85% by itself. the generated dodges, the lockout by its rows and the landing that
ends it cost those +0.42%, measured before it. a later head had taken most of the trace's part by itself, which left the
whole at +0.06%. what brought it under the base, to -0.03%: what an effect pays and credits is put in place in its loop,
the clock's question in `set_clock` in place with `stand` out of line (left to the compiler, `stand` goes into `set_clock`,
which then is a call at each thing that lands: +0.5%), and `stands_until` is a plain fold.

# a team pays only for what it uses
A system that a team never uses costs it the question whether it does. what a team uses can't be told ahead: hooks are
functions, and the search changes gear and nodes from fight to fight. so it is told as the fight goes, and can't be wrong:
- an effect has a bit for each phase it does something in, set as it is put up, and a pool has those of all it holds
  (`Pool::phases`). a walk for a phase that no pool has ends at once. a new system asks its bit first, before anything
  that costs
- `stats` leaves its converts out by such a bit, and a debug build stops where one is left out that shouldn't be
- an engine compiled for each set of systems was weighed and left. with every retype, uneven timer, paused timer, sleeper
  and trace compiled out, fights of the teams that use none of them take 3.5% fewer instructions, and those are 96 of
  1,378 teams. leaving the layers out too gives 10.6%, but the search needs them. each set would be the engine's loop once
  more in the program, and all kits as well, as their hooks take a `Fight`
- what no team pays for unless it is held: the enemy's statuses, Shiftings, Unison, the features that are off
  (`docs/engine/rules.md`)

# before and after
Commit be6ef00 against the engine 18 steps later, on a quiet machine: Ryzen 7 5800X3D (8 cores, 16 threads), Windows 11,
Rust 1.98.1. two of the steps were still in that were taken back later. the least of the runs:

| | before | after |
| --- | --- | --- |
| precompute, 16 threads: wall | 20.85 s | 10.78 s |
| its CPU | 262.1 s | 166.2 s |
| its peak memory | 665 MB | 292 MB |
| every team on one thread | 140.4 s | 87.8 s |
| 24 page requests, native, each the first of its process | 1395 ms | 779 ms |
| the same asked again in one process | 747 ms | 309 ms |
| 24 page requests, WASM, each the first of its process | 2712 ms | 1959 ms |
| the same asked again in one instance | 862 ms | 379 ms |

- all answers were the same bytes, but for the shown time to a buff's next tick in 2 traces of 148,268 requests: the fix
  of an older fault (`docs/engine/fight.md`, timers that go by a buff)
- after the fixes that followed: 11.77 s of wall, 169.2 s of CPU, 293 MB, the median of 6 on a busier machine
- **not timed again on a quiet machine since**: the reused lists were taken out (1 to 2.5% more CPU), gear predicted to
  trail is skipped (6.1% fewer fights), and 200 kept fights in place of 100
- slower than before: the first request after another team's, by about 0.5 ms (`docs/engine/pages.md` # speed), and
  loading the WASM, which is 2% larger, by 0.1 ms
- the round before it is commits 9440005 and 05940dd: far more shared by layers, sums over many main stats at once,
  solves kept from the last run, AVX2. all the docs recorded of it is what `every` took
  (`docs/engine/search.md` # speed)
- `Play::key`, the data's name of a play, which only the `kits` command reads: three builds in turns, six rounds, the
  medians, on a machine that was not quite quiet by the end. more than half of the difference is there with the longer
  command and no field, so a table beside the plays could win back 0.8% at most. the ranges touch, and a race before it
  had 0.8% on the CPU and 1.6% on one fight

  | | precompute's CPU | one fight |
  | --- | --- | --- |
  | without either | 190.0 s (187.7 to 195.5) | 1216 us (1210 to 1224) |
  | the longer `kits` command alone | 192.0 s (188.6 to 193.7) | 1231 us (1220 to 1251) |
  | the command and the field | 193.4 s (190.1 to 194.9) | 1239 us (1219 to 1267) |

  the field stays. raced against a table of the names beside the plays, found by what a play has, six rounds in turns:
  190.3 s of CPU with the field (187.7 to 194.8), 193.3 s with the table (192.1 to 196.4). one fight said nothing, 1497
  to 2006 us against 1499 to 2569, as other work took half the machine and more all along. the table can't always tell
  plays apart either: 366 of the 2570 a kit reads have more than one name in it, so the check of the inputs would not run
  the same
- times of the game's timers kept exact (`docs/engine/fight.md` # timers) cost nothing to be seen. counted in processor
  cycles too, as other work took half the machine: a wait for a core adds nothing to those. the whole precompute, medians:

  | | runs in turns | its CPU before, after | its cycles before, after |
  | --- | --- | --- | --- |
  | before the change, and with it | 3 | 191.7, 195.1 s | |
  | the same two | 6 | 190.7, 192.6 s | 653.0, 654.9 G |
  | the same, built again | 6 | 190.5, 190.9 s | 647.3, 645.6 G |
  | with the kits' cooldown readers giving a `Duration` | 8 | 191.3, 195.6 s | 647.7, 664.6 G |
  | as it stands | 6 | 190.5, 193.2 s | 647.3, 655.3 G |

  the readers run as the engine is compiled, so the fourth plays the very fights of the third with the same code: two
  builds of one engine can be 2% apart by where the compiler puts things. what a stride asks stays in whole frames
  (`Spent::next_at`, `Pool::known_tick`): a time is made a frame as its timer is set
- a stat for each amplify key, and a hit rounded up as a Crit and as none in place of one floor (`docs/engine/damage.md`): four rounds in turns, four
  states, medians 85.9 and 87.6 s of CPU, 292.9 and 297.8 Gcycles. what it cost was counted afterwards (# counted): next to nothing in the
  keys or the rounding, nearly all in what `Tag::pays` asked of every line paid. with that taken out of the loop (`Row::pay`), four rounds of all
  three in turns:

  | | its CPU | its cycles |
  | --- | --- | --- |
  | before | 87.5 s (85.8 to 88.6) | 296.9 G (292.8 to 300.4) |
  | keys and rounding | 88.4 s (87.5 to 89.0) | 299.3 G (295.8 to 301.7) |
  | with the loop | 87.8 s (86.2 to 90.7) | 298.4 G (293.0 to 304.7) |
- the no-swap hold ending with its play, the camera's blocks (`jump` and `echo` beside `swap` and `dodge`), no swap
  hold through a time stop and the window rule past a play's end (`docs/engine/transitions.md`) cost nothing to be seen.
  whole precomputes in turns, medians, other work taking 16 to 97% of the machine:

  | | runs in turns | its CPU before, after | its cycles before, after |
  | --- | --- | --- | --- |
  | a cut ends the no-swap hold | 6 | 192.8, 192.6 s | 654.2, 652.4 G |
  | the camera's blocks | 6 | 193.8, 192.6 s | 659.0, 653.7 G |
  | no hold through a time stop | 6 | 192.6, 195.4 s | 653.7, 661.5 G |
  | the window rule | 6 | 195.4, 196.0 s | 661.5, 666.0 G |
  | the last two again: before, one, both | 8 | 193.8, 193.2, 194.3 s | 658.2, 655.9, 659.9 G |
- buffs that are held but asleep (`docs/engine/fight.md` # asleep), kits and gear with them, against the tree before.
  whole precomputes in turns, medians, 6 runs each, other work on the machine. the last row on 8 cores and below normal
  priority, both sides:
- what sleeps, looked after for less: -97.0M (-0.580%), and the kits' next states that sleep cost +16.2M, not +36.6M. a pool
  keeps marks of the rows each effect has, and looks only at those whose marks meet, which is most of it (teams with Buling:
  4 to 7%). who is on the field is asked only where a sleeper goes by it, and a state of the team's that works for all of them
  runs as one that can't sleep

  | | `release`: cycles before, after | `solve`: cycles before, after |
  | --- | --- | --- |
  | as first merged | 619.0, 643.5 G (+4.0%) | 681.8, 687.0 G (+0.8%) |
  | no forced inlining, and a gain or loss asks only who asks after it | 619.2, 629.5 G (+1.7%) | 672.1, 691.5 G (+2.9%) |
  | the same, `Fight::collect` alone forced inline | 629.1, 637.5 G (+1.3%) | 676.6, 687.8 G (+1.7%) |

  the last is what stands. the two profiles want opposite things of the inlining, so a change to those functions is raced
  in both: `solve` has 16 code units and `release`, which the page's WASM is built with, one. a plain `#[inline]` on
  `collect` and `run_ticks` gave +3.8% and +1.1%. one fight by `bench` said nothing: its pairs were 7 to 16% apart
- the button tables (`docs/engine/data.md` # button tables) in place of the fields they repeat, for the kits that were on them then: +21% instructions
  as first written, +3.2% on top of the kept answers (# counted, one process). what brought it down, most first:
  - what a button comes down to is kept for each stretch of a play, and the tables are found by the resonator's place, not by its address
  - a press that shares its skill is asked by its own fields only against the others of it that come before it
  - one walk stands for every press of a step, and the frame that turns an answer is noted as it is asked, not looked for afterwards
  - bits for the skills a branch names and for the buffs behind a tag, in place of lists
  - presses in a row that stand on the same thing (`holds`, first) are passed over together while it is not held (-0.11% on the slice, -0.5% on a team of Phrolova's)
  - what a branch or a press asks to be held is noted once for the member, the team and the enemy, then looked for in each (-0.26%; Phrolova's teams
    0.3 to 0.6%)

  tried and left out, each worth 0.1% or less, or a loss: the same pass over presses in a row for an input that
  no button is read for (+0.02%), the frames an input next turns on kept by themselves, a list of the presses each
  input can give, and looking ahead through a tag's coming turns for the first that changes its number. what is left has no line above
  0.1%; the teams of Galbrena stay furthest behind, as her Basics ask for four tags of many buffs each at every press. one standing
  for all tags whose buffs hang together (nine of hers in two, `buttons::Kept`) took 4.8% off her teams, just under 0.5% off the slice and next to
  nothing off the others. most of the rest is the walk of her branches. a bit kept for each held tag was thought of and not built: a walk asks for a tag
  once, so it saves no more than that one look, and every layer would have to keep it
- the last eight kits on the button tables, +0.6%, and what paid for it, -0.4% in all: a press keeps its root and a bit for each action it is a form
  of, so most of what it is asked to be and is not is passed over without a walk (`Press::is`), `level_ends` and the tags' buffs go without chained
  iterators, a walk's answer is read without what it would take to walk again, and a tag none of whose buffs runs out asks for no time
- a frame that moves a bar is no hit, so no effect is run for it, and what asks after a status runs only where one was given (-1.0%)

# where to read what was done
| doc | its # speed has |
| --- | --- |
| [fight.md](fight.md) | the clock's strides, the watch asking only on frames that count, tick clocks that move together |
| [damage.md](damage.md) | steady effects summed once, sums over main stats and over hits, what other effects pay |
| [shared-fights.md](shared-fights.md) | trials that go on from a fork, effects that steer, the room of the last fight, hits in flat tables |
| [search.md](search.md) | builds said ahead, gear that is skipped, plans without repeats, gear lists as iterators |
| [pages.md](pages.md) | fights kept between requests, names worded late, JSON to bytes, and what the pages could still gain |
| [precompute.md](precompute.md) | teams kept from the last run, the largest first, what threads give |

taken back or turned down, so nobody tries them again without a new reason:

| what | why | doc |
| --- | --- | --- |
| rotations that differ only in an opener nobody plays share fights | taken back: about 0.5%, for a rule written in two places and a catalog 4 ms slower | [shared-fights.md](shared-fights.md) |
| lists and buffers used again within a fight | taken back: 1 to 2% of the wall time for 106 lines | [shared-fights.md](shared-fights.md) |
| layers that gained nothing left out of the sweep | no gain: 1.5% in a first race of 3 rounds, none in one of 6 | [shared-fights.md](shared-fights.md) |
| layers with their own version of a buff | slower: 13% fewer fights, 8 to 10% more time on the precompute and 16% on a page | [shared-fights.md](shared-fights.md) |
| effects that the press alone decides on asked once, not once a layer | no gain: 1.3% more CPU on the whole precompute | [damage.md](damage.md) |
| remembering what effects that aren't steady pay | 2 to 3% on one thread, 0 to 2% on a page, for 288 lines over 32 files and a rule every kit would have to follow | [damage.md](damage.md) |
| function hooks that say when they apply | 3 to 4% on one thread, for 74 files and four new triggers | [fight.md](fight.md) |
| the phases of what a pool holds in a list of their own, beside `held` | slower: +3.6% instructions walked with `zip`, +6.1% by index | |
| `Cast` and `Held` among the triggers that `Trigger::met` answers in place | slower than with `Always`, `Never` and `Stacks` alone: +1.1% instructions with `Cast`, +0.6% with `Held` or with both | |

# what holds in every part
- **a rule is built in, not remembered.** a new field of `Fight` starts afresh by itself (`keeps_room!`), a `Pool`
  counts its own changes, a new `Trigger` doesn't compile until `is_steady` says what it is, an `apply` hook gets a
  `Payment` it can only add to. an optimization that needs whoever comes next to know of it breaks later without a word
- **a wrong guess costs time, never a number.** what steers a fight, the order of teams, a build nobody announced: each
  only picks what is tried first. one that could cost a number is the owner's choice
- **ask only where the answer can change**: at the frames that decide, when what is held changed, when the next tick is
  due. the loop already went from event to event, and most of what it asked there came out as before
- **all that a fight goes by is on `Fight`**, or a copy of it goes another way
- **nothing is worked out in words, lists or trees that nobody reads**: names, a report's rows, JSON
- **an allocation is dear on many threads**: `docs/engine/precompute.md` # speed
- **nothing goes by who the resonator or the team is.** what is only true of today's kits is not taken
