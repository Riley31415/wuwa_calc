# search
A solve is a team's best build at a cost, and a row for each build it is compared with. This doc is how the best build
is found (`Search`), which rows there are (`rows.rs`), when Tune Breaks are planned (`breakplan.rs`), and the best build
at every price at once (`every`). How one fight scores many of these builds is `docs/engine/shared-fights.md`.

| file | what it holds |
| --- | --- |
| `solve/loadout.rs` | what a resonator may be built with (`Loadout`), worked out once (`Kit`), and one build of it (`Pick`) |
| `solve/cost.rs` | what a team may spend: `Cost`, `COSTS` |
| `solve/filters.rs` | what builds are compared by: `Filters`, `Compared` |
| `solve/search.rs` | the best build: `Search`, `Bare`, `Found` |
| `solve/rows.rs` | a whole solve and its rows: `solve`, `Rows` |
| `solve/breakplan.rs` | how long to hold each Tune Break off: `break_plan` |
| `solve/every.rs`, `solve/forecast.rs` | the best build at every price, and which fights are worth playing for it |

# builds
- a `Pick` is one build of a loadout, everything by its place in the loadout's lists: weapon, refinement, set, main
  stats, sequence, rotation, Matrix, high substats. `Picks` are a team's, one a member
- the solver takes a place as it comes. one from a page is checked where its request is read: `docs/engine/pages.md`
- `Loadout::kit` works a loadout out once for all fights: its substat spreads, its main stats, and for each echo set the
  moves, the rotations at every sequence and the main stats that fit
- a set fits a team by who is on it (`EchoSet::fits`, `Search::sets`), and main stats fit a set by its 4-cost echoes
  (`EchoSet::takes`). `fitted` puts a pick on the first main stats that fit where its own don't

## costs
- a `Cost` buys a sequence and a weapon rank, for everybody alike or more for one main DPS (`main_only`). where several
  members are marked as main DPS, `Search::trials` tries it on each
- rank 0 is no signature: the first weapon on the list that is not `Limited` (`standard_weapon`). else it is the first
  on the list, at that rank
- a member has at least the sequence that the game gives away (`base_sequence`). where that and the cost come to less
  than the first sequence they have a rotation at, the team has no build at that cost

## Energy and main stats
Main stats, substats and ER are picked after the fight, from what it says each member needs.
- `Scored::needs` is the least constant ER that fills every Liberation. `Pick::er_rolls_past` turns it, or the loadout's
  `min_er` where that is more, into ER substats past what the build has, and `Spread::tier` into the substats worn
- a build leaves its member short of Energy where that takes more ER rolls than a spread carries, and of Crit Rate where
  it shows less than the loadout's `min_crit_rate` (`Bare::short`)
- main stats that give a 3-cost to ER although the loadout does not list it come last (`Kit::fallbacks`). they are
  offered only as far as the others fall short: one ER 3-cost where none falls short, two where one does
  (`Bare::offered`)
- a member takes the best that leaves them short of nothing, or else the best there is (`Bare::best`): nothing in a
  fight stops a Liberation on an empty bar
- a team that leaves nobody short beats any that does, and then more DPS wins (`Found::beats`)

# the best build
`Search::best` takes every build of the first rotations that the cost lets the team pick from: each member's sets, and
their weapons where those are compared. it says all of them ahead (`Fought::expect`), on every way to put the rotations
together that can be played (`Search::rotations`), then:
1. scores every build on the first rotations, each member on their best main stats (`Search::settled`), and ranks them
2. on every other rotations, tries them in that order. gear ranks nearly alike on every rotation, so the best mostly
   comes first
3. keeps the best build of all rotations

A team that fails on its first rotations fails there alone: another way to put them together may still play. what is
wrong is only told where none does (`Failed`).

## rotations after the first
Two shares cut the work there, and both can lose a better build:
- `ROTATION_MARGIN` (0.18): a rotation that trails the best of all by more than this on the first one's best builds is
  not searched. its own best build can be worth far more than the first one's (25% seen, where a member wears another
  set on the rotation that wins), so no share under 1 is safe
- `SKIP_GEAR_PREDICTED_BEHIND_BY` (0.2) trades exactness for speed: the first gear tried tells how its DPS compares
  with the first rotation's. the DPS of the rest is predicted by that ratio, and what is predicted to trail the best so
  far by more than this share is skipped. a rotation that trails by more than it on that first gear has all the rest
  skipped, so it drops the same rotations the margin would, one step later
- neither drops anything while the best so far leaves somebody short
- nothing bounds how far off a prediction is, so any value below 1 can pick a worse build. at 1 nothing is skipped, as
  no DPS is below 0

What the skip costs, measured with the margin at 1.0 (at or above the skip's share the margin drops nothing more),
over all 1378 teams (15,786 solves, 66,647 fights at 1). every solve that changed lost DPS:

| skipped where predicted behind by | fights | solves lower | most lost |
| --- | --- | --- | --- |
| 0.25 | -2.8% | 0 | |
| **0.20** | -3.7% | 0 | |
| 0.18 | -4.0% | 0 | |
| 0.17 | -4.3% | 1 | 0.59% |
| 0.15 | -4.9% | 2 | 0.59% |
| 0.10 | -8.5% | 3 | 3.66% |
| 0.07 | -13.5% | 7 | 6.41% |
| 0.05 | -17.7% | 15 | 15.32% |
| 0.03 | -22.7% | 36 | 17.38% |

The 7 at 0.07 are Spectro Rover / Zani teams and Baizhi / Chisa / Cartethyia, none at the default cost. At 0.2 no
solve is lower today, and the smallest share that loses none is 0.18. A new kit or a filter can change a solve at any
share below 1: one day's kit corrections added two of the 7. measure again after adding kits, and before lowering it.

What the margin costs beside the skip at 0.2, against both at 1.0:

| margin | solves lower | most lost |
| --- | --- | --- |
| 1.0 or 0.20 | 0 | |
| **0.18** | 0 | |
| 0.17 or 0.16 | 1 | 0.59% |
| 0.13 | 2 | 0.97% |
| 0.07 | 4 | 5.13% |

The 4 are in three Spectro Rover / Zani teams, with Mornye (5.13% at s6r5, 3.66%), Ciaccona (0.97%) and Suisui (0.59%),
and the skip has no part in them: a rotation is dropped on its first gear, before anything of it is skipped, and 0.07
loses the same 4 with the skip at 1.0. 0.18 is the smallest margin that loses none, found by halving between 0.07 and
0.20, so the shares between those in the table were not played. Solving every team takes 3.2% less CPU time with both at
0.2 than with both at 1.0, and 5.9% less with the margin at 0.07.

# the rows
`rows::solve` finds the best build, unless the request brings it, and plays everything it is compared with (`all_rows`).
- a best build that leaves somebody short is an error (`refused`). where the team was never listed by name and it is
  Energy they are short of, it is no build at all
- `Compared` is what a member is compared by: weapons, echoes, main stats, sequences, refinements, substats (`Axis`),
  each everywhere or only on some of their builds (`Where`), and weapons at a rank and sequence asked for by name. what
  nobody asked to compare is as in the best build, but main stats, which each build picks for itself
- where anything is compared, a member whose echoes are not has each build's own best set found (`Rows::own_echoes`)
- at other sequences than the best build's, the rotations are searched again on every set (`Rows::rerotated`). at its
  own they stay
- two builds alike but for their main stats, rotation and Matrix are one row (`Listed`)
- `Solved::hidden` has builds that are not listed: what a listed one is measured against (`Rows::twins`), such as the
  same build at rank 1 or on a standard weapon
- a row that can be played but leaves somebody short has a warning

# Tune Break plans
What a plan is, and how the search for one goes from break to break, is `docs/engine/transitions.md` # the Tune Break.
- `break_plan` is asked before a build is scored (`Fought::score`). only a team with a loadout below its
  `times_breaks_below` has one: `is_planned`. in a build without the feature `break-plan` no team has
  (`docs/engine/rules.md` # what is switched on)
- a plan is for the loadouts, sequences, rotations and Matrix of a team, and worked out on a plain build of those: the
  first weapon at rank 1, the first set and main stats that fit, no high substats (`plain`). so all gear shares it
- `PLANS` keeps every plan for as long as the program runs, for all threads
- a trial is a fight of the team's like any other (`Fought::trial`), so two plans, or a plan and a real build, share
  fights. an empty list (`Holds`) is no plan
- where the first trial lays no Shifting (`Placed::shifted`), there is nothing to plan

# every price
`every` (`solve/every.rs`) gives a team's best build at every price at once: each member at any sequence, with no
signature or one at any rank, with the Matrix or without. nothing uses it yet but `tests/every.rs`.
- it looks at every set and rotation that is not dropped by its forecast. `Search::best` drops some too (# rotations
  after the first), so it can find less
- a `Best` has what each member deals over the whole fight without the Tune Break's, and the Tune Break's on its own:
  together they are the team's damage
- how the builds of a group are scored is `docs/engine/shared-fights.md` # every way to dress at once
- all 1378 teams have 124,021,800 prices, 90,572,832 without the Matrix. a team takes about 2 s of one core, for some
  180 fights. slowest are those whose nodes really change the fight: the most any team plays is about 2,200, and
  Ciaccona / Lynae / Qingxiao took about 15 s for 1,831 when the forecast came in

## groups
- it takes the builds in groups, not one by one: those on the same rotations, main echoes and Tune Break holds play one
  fight (`by_rotation`, `by_plan`), and those that go another way are split off into groups with fights of their own
  (`Solver::play`, `Classes`)
- of a weapon's refinements, only the lowest and the highest are layers in a fight. what those between pay is worked out
  from the two (`Fights::by_ends`, `Layers::put_between`), so every number of a weapon has to grow evenly with its rank.
  Solar Flame's are rounded and so a hair off

## the forecast
Most groups would win nothing, so a `Forecast` says which to play. it takes the logarithm of a team's damage for a sum
of effects, one for each two and each three of what makes a team: every member's sets and rotation, and their price.
- until every three of those that can go together were in some fight, it plays the group that shows the most new ones
- then it plays what may come within `MARGIN` of the best known at any price, an eighth of those at a time (`BATCH`),
  the most hopeful first, and works the effects out again after each. what is left is forecast to lose everywhere, and
  is not played
- a three that was in few fights so far gets the benefit of the doubt (`DOUBT`): two nodes, or a node and a rotation, can
  be worth 30% more together, and no pair of them shows it. by fights, not by the teams noted from them: one fight notes
  hundreds, and all go its way
- the effects of three are worked out in several sweeps (`SWEEPS_OF_THREE`), each held back by `DISBELIEF`. in one sweep the
  first of them took what was due to the last
- the forecast only looks at builds without a signature or with the best, as the ranks between are in the same fights

## how far off it is
A forecast can be wrong, so `every` misses some prices. it never gives more than there is, but for rounding. against
playing every group, over all 124,021,800 prices, with one sweep and `DOUBT` at 0.04 for each team noted:

| `MARGIN` | fights, all teams | prices too low |
| --- | --- | --- |
| **0.01** | about 255,000 | 4,116 in 7 teams, by 1.60% at most |
| 0.02 | 275,000 | 18 |
| 0.03 | 293,000 | 18, by 0.63% at most (one order tried) |
| no forecast | 411,000 | 0 |

- 3,506 of the 4,116 are Lily / Rebecca / Jinhsi, the 1.60% too
- which prices it misses goes by which groups play first: at 0.01 other orders had 806 to 3,815 too low, and at 0.02
  another had 3,524. so a wider margin is no sure cure. for Mornye / Denia / Qingxiao the forecast put the winning group
  15% behind. only playing every group is exact, and the most fights any team takes then goes to 6,480
- with `DOUBT` at 0.03 or less, some prices of the 300 teams tried were 2% lower
- before a page uses `every`, choose between a miss and those fights
- its test sees few misses: `tests/every.rs` tries about 12 prices each of four teams by hand. it saw one in December 2026,
  Lily / Jianxin / Xiangli Yao at two rotations of his

what the sweeps and the doubt by fights changed, `MARGIN` at 0.01, over all teams at commit 9b6e4fe (492,844 fights without
the forecast). "shuffled" plays the groups in another order:

| | fights | prices too low | shuffled |
| --- | --- | --- | --- |
| one sweep, `DOUBT` 0.04 by teams | 306,069 | 7,740 in 2 teams, by 1.50% at most | 17,054 in 7 teams, by 0.72% at most |
| five sweeps alone | 305,907 | 2,702 in another team, by 0.39% | |
| **five sweeps, `DOUBT` 0.005 by fights** | 294,664 | 0 | 8,434 in 2 teams, by 0.72% at most |

- so it still misses: which teams goes by the order. of five teams that some order missed, in six orders, it missed
  6 of the 30 pairs of team and order, one sweep 16
- a larger doubt buys safety with fights. on every 11th team, against one sweep: 0.005 takes 3.7% fewer, 0.0075 2.3% more,
  0.01 7.3% more, 0.015 15.7% more. on those five teams 0.01 still missed one in two of six orders, 0.015 none
- `MARGIN` at 0.02 with five sweeps and the old doubt missed in four of those six orders

## the order of groups
Another order plays other groups first, so the `Forecast` is fitted differently and drops other groups. so groups go by
the first place of their main echo in the loadout's own `sets`, never by where the echo is in memory
(`Solver::by_rotation`): every build of the same source then gives the same answer. by address, the folder it was built
in or the profile changed the order: 14 and 24 of 1378 teams came out differently, mostly as another build of the same
DPS, 4 of them in DPS.

**An address, or the order of a `HashMap` or `HashSet`, may be looked up or compared for equality, never used to order
work.** no test can guard it: addresses don't change within one program. to check, build the same source in two folders
and in another profile, and compare. where the crate has either, and why no answer turns on it:

| where | what | why not |
| --- | --- | --- |
| `EchoSet::takes` | sorted by address, to drop repeats | only the count is used |
| `timeline`, `Outfits`, cooldown keys (`Recharge`) | part of a key, or an address as one | only looked up or compared |
| `Print` of a `Convert` (`blow.rs`) | its address | only looked up, and one address is one content |
| `same_converts`, `Totals` | compared by address | at worst the same sum is worked out twice |
| `differing` in `fought.rs` | goes through a `HashSet` | sorted by value right after |
| `Fought::played_fights` | goes through a `HashMap` | a sum of counts |
| `Classes` in `every.rs` | goes through a `HashMap` | whether any has it, or sorted after |
| `Id` in `effect.rs` | numbers in order of first use, so threads change them | only a place in a table |
| `PLANS` | shared by all threads | a plan comes from what its key holds |
| `reach.rs` | goes through a `HashSet` | gathered into a `BTreeSet` |
| `precompute.rs` | threads finish in any order | sorted by state and team |

# speed
A solve's time is its fights: working out what builds deal from them was 3.5% of it. counted before any of the steps
below, the precompute's 64,213 fights were asked for by:

| by | fights |
| --- | --- |
| every build on the first rotations | 27,786 |
| the other rotations | 26,855 |
| the search for Tune Break plans, 9,015 of them in 46 teams | 9,572 |
| settling, refusing and listing rows | 0: all known by then |

What makes it fast:

| what | what has to stay true | guarded by | measured |
| --- | --- | --- | --- |
| all builds are said ahead: `expect_best`, `expect_trials`, `Rows::expect` | whatever may be scored is said before the first is | nothing: a build not said costs a fight, not a wrong answer | |
| gear skipped on later rotations | the table in # rotations after the first | nothing: count again with new kits | one thread, whole precompute: CPU 189 to 177 s, one run on a busy machine |
| a plan's trials go on from the one before, and skip those that would repeat it | `docs/engine/shared-fights.md` # forks | `a_trial_gone_on_with_ends_as_one_from_the_start` | on the teams with Mornye, 43% less CPU before it was landed. over all: the same doc's # speed |
| gear lists are iterators, and the main stats that fit a set are worked out once (`Pick::slots`, `SetKit::fitting_mainstats`) | the order of `Pick::slots` is the order gear is put on | nothing: a build scored alone goes through the same list | whole precompute, 16 threads: CPU -3.2%. one thread -3.1% |
| `every` plays groups, not builds, and only what the forecast lets through | # every price | `tests/every.rs`, but for misses | 590 fights and 9 s a team by groups alone, 180 and 2 s with the forecast, `Totals` and `Workings` |

The groups that lose were first left out another way: sets and rotations that trailed by 0.05 at the first and last
sequences. that took 260 fights a team, and 3,682 for Ciaccona / Lynae / Qingxiao, about twice what they took with the
forecast.

## tried, and not taken
| what | why not |
| --- | --- |
| a bound on a build's DPS that proves a fight needless | none found: a fight's length, Energy and buffs all move with the effect, and the ratio the skip goes by is off by -12.5% to +20% at the extremes |
| `ROTATION_MARGIN` at 0.03 | about 7% of the fights other rotations ask for, but 2 searches changed, one by 4.6% (simulated) |
| the `Forecast` in place of `Search::best` | not a bound, and about 180 fights a team against 47. it pays for 90,000 prices, not for 18 solves |
| holding a break off fewer presses (`MOST_HELD`) | 1,083 of 12,223 trials changed their plan, on holds all the way to 12 |
| longer holds, or going over the breaks a second time | gained nothing |
| one plan for all teams with the same planned member | not exact: a plan goes by all three |

Sending the page the plans that the precompute found is in `docs/engine/pages.md` # measured, not done.
