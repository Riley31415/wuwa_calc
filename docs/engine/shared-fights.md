# shared fights
One fight scores every build that goes the same way, and a second one plays only to be shown (`Fights::replayed`). This
doc is how a fight is shared, how its hits are kept, and how builds are scored from it. Which builds are asked for is
`docs/engine/search.md`, how a hit's stats and damage are worked out `docs/engine/damage.md`.

| file | what it holds |
| --- | --- |
| `engine/layers.rs` | the effects a fight is played beside: `Layers`, `Layer`, `Check` |
| `engine/room.rs` | what a fight takes from the last one: `keeps_room!` |
| `solve/fought.rs` | every fight of one team, and which of them a build gets: `Fought`, `settle` |
| `solve/team.rs` | setting a fight up and playing it (`Fights`), and a build's score (`Scored`, `Run`) |
| `solve/play.rs` | one fight and what it scores: `Play` |
| `solve/blow.rs` | its hits in flat tables (`Blows`), and what each deals (`Averages`) |
| `solve/outfits.rs` | what a member's main stats and substats add: `Outfits` |
| `solve/dealt.rs` | a member's damage on every way to dress at once: `Dealt`, `Workings` |
| `solve/print.rs` | `Print`: 128 bits to look something up by, in place of comparing it. `ByParts`: a cheap hash for maps by builds, which keep and compare the whole key |

# what never changes a fight
- main stats, substats and ER tiers never change a fight: each is rated after it (`Play::scored`, `Regen::need`)
- weapons, sonatas, sequence nodes and the Matrix often don't either: `Worn` in `loadout.rs`. a `Choice` is one of them
  and who wears it
- main echoes, rotations and the holds of a planned Tune Break always have fights of their own. the first two are a
  `timeline`: each member's main echo, and the number of their rotation. two sequences with the same rotation written
  out share its number (`Kit::written`), and so its fights
- a timeline does not say who the members are, so a `Fought` is for one team and never used for another

# layers
Where the builds to come differ in a weapon, a set's sonatas, a node or the Matrix (`Fought::expect`), each choice there
is a layer. its effects run beside the fight, reading it, and what they pay a hit, its Concerto and its Energy are kept
apart. a build is then the fight plus its own layers.
- layer 0 is the fight itself (`FIGHT`). `Fight::layer` is whose hook is running, and a `Held` has the layer it is held
  in
- where a slot has any layer, everything for it is one, what the build itself wears too: the fight has nothing in that
  slot (`Fights::set_up`)
- a layer's buffs are in the same `Pool` as the fight's. the fight sees its own, a layer the fight's and its own
  (`Pool::find`)
- `Layer` keeps who put up its effects, the Concerto it adds to each member, the Energy it adds to each stretch between
  two spends (`Extra`), and everything it ever paid a hit, each once (`Added`). `Layers::hits` says for each hit which
  layers paid it, and what
- a layer's ER is on top of what the hits give (`Paying::er`), but for what its wearer always has: that is rated after
  the fight

## what puts one out
A layer that would change the fight is marked as out (`Layers::meet` with `FIGHT`, asked by `Layers::is_out`). its hooks
and ticks stop running, and no build that wears it is scored from that fight.

| what its effects do | where that is noticed |
| --- | --- |
| queues or cancels a press, changes a cooldown, a Forte bar, a chain or a maximum, sends others off | `Fight::is_beside` |
| gives a hit another type | `Fight::retype` |
| puts up, spends or takes a buff that the fight holds too | `Fight::may_change`, `Fight::meet_holders` |
| gives anything but Concerto and Energy, or less than 0 of them | `Fight::gain_beside` |
| pays a stat a fight goes by: off-tune, or the Energy of hits | `Stat::steers` |
| adds a motion value to a hit that deals nothing in the fight | `Fight::meet_makers` |
| with it, what the fight's own effects did would not have happened, or would have paid less | # the fight's own effects |
| its Concerto or Energy would turn a spend into a gain | `Fight::bank_beside`, `Fight::fill_beside` |

- taking a layer for out where it is not costs a fight, never a wrong number. the other way round is a wrong number
- while a press waits for its next one, only what the fight itself holds is watched for running out (`next_own_expiry`):
  what a layer holds can't let a press out

## two that meet
Two layers that have to do with each other don't add up, so they are marked together (`Layers::meet`): both hold the
same buff, or one asks what the other put up, spent, gave or handed over (`seen`, `counted`, `gained_of`, `is_handed`).
- no build that wears both is scored from that fight. of the two, the one with fewer others for its slot goes into the
  fight (`Play::gives_way`): a node, say, so that every rank of a weapon stays beside it

## the fight's own effects
Where one of the fight's own effects reads a node (`is_held`, a `Change`'s or a `Convert`'s `when`), it is asked again
with that node in it, and what it does otherwise goes to the node's layer (`Fight::apart`).
- `Fight::asked` asks with none of them and notes the ones the answer looked at: 1 question in 1,000 looks at any, so this
  one costs next to nothing when it doesn't. every one looked at is then asked with by itself, and every two together
  (`Fight::asked_with`)
- two that come to what each does alone go on side by side. otherwise they meet, and three or more looked at in one
  question always do
- this is for what an effect pays (`pay_fight`), whether a `Change` happens (`layers_where`) and a `Convert`'s stacks
  (`converts_fight`). a hook that asks `is_held` in its own code marks the node as out, as nothing can tell what else
  the hook would do

## Concerto
Concerto marks nothing. the fight goes by the Concerto of the build it was played for (`Layers::lead`), and wherever
other layers would have answered a `Need` otherwise (`Fight::bar_meets`), it keeps a `Check`: how much a build may have
to go the same way. a build shares the fight if it is within all of them (`Play::agrees`), so the refinements of a
weapon that gives Concerto mostly share one.
- a question that asks for Concerto on its way to something else goes through `Fight::hedged`: when the next press is
  let out (`Fight::ask`), and whether a Tune Break is ready. it is asked again on both sides of each amount that matters
  to it, and a `Check` is kept only where the answer itself is another
- `hedged` takes what makes two answers alike. for the next press that is `Watch::takes_alike`: the same cut on every
  frame until something changes, not the same numbers

# which fight a build gets
`Fought::score` looks among the fights on the build's timeline and holds, and plays one where none will do (`settle`).
1. what the fight has to have in it (its core) starts as those of the build's choices that are in `Fought::steering`
2. of the fights with that core, one will do where every choice is a layer or in its core (`Play::layers_of`), its
   checks agree (`Play::agrees`) and nothing worn is out or gives way (`Play::stuck`)
3. what was stuck goes into the core, and it looks again, until nothing the build wears is marked
4. where no fight is left to look at, one is played beside whatever the builds with that core differ in (`differing`)

- `steering`: a piece that changed one fight mostly changes the team's others too, on another rotation or hold. so a
  team's fights remember every one that did. a build that wears one starts from a fight with it in, and it is no longer
  put beside any
- tell every build that may be asked for (`Fought::expect`) before the first is scored: a fight has layers only for what
  it knew of, and a build it did not know of often needs one more
- `expect` tells of the plain build too, where Tune Breaks are planned
- a fight that stops on an error is kept as well, with why: a build that would share it fails the same

# forks
A trial of a planned Tune Break (`docs/engine/transitions.md` # the Tune Break) goes as the one before it up to the
press that one's break came out of. so a trial keeps its fight as it stood ahead of that press (`PlacedBreak::fork`),
and the next goes on from a copy of it (`Fights::go_on`).
- `Fight::keep_fork` makes the copy, with the running `Watch` in it, ahead of a press that the next break may cut and
  could come out of. only a trial has any (`Fights::keeps_forks`), and the fight that stays in `Fought` drops them
  (`Placed::forget_forks`)
- whatever a fight goes by has to be on `Fight`, how far it is along the rotations too (`Course`), or a copy goes on
  without it
- a fork has the layers of the fight it was taken from, and its copy takes no room from the last fight

# the room of the last fight
A fight takes the room of the team's last one (`Fight::new`), so that its lists are seldom made anew. what is taken is
named in a `keeps_room!`, which empties it, and all else starts afresh: a new field needs nothing, and can't bring
anything along from the last fight.
- `Fight`, `Clock`, `Pool`, `Layers`, `Layer`, `Added` and `Paying` have one. what follows `each of` is a list whose
  items keep their own room too
- a `Member` is made anew, and takes four emptied lists in `Member::take_room`
- the last fight is `Fought::last_fight`, or the solver's own in `every`. a fight that is shown starts from an empty one

# how hits are kept
- hits that are paid alike are told once, as an `Alike`, when they land (`Fight::alike_to`): the same member, scaling,
  stats and layers' pay. each `Landed` is a frame, a press, a motion value and its `Alike`
- stats are looked for among all a member was ever paid (`Fight::keep`), as effects that aren't steady are asked on every
  hit and nothing says that they paid the same. rows that are equal have the same sum (`Row::mark`), so only those are
  compared in whole. as numbers, not as bytes: 0 and -0 are one, and a row told twice would be two hits where there is one
- `sort_blows` leaves out what lands past the end of the fight. of the rest, those alike with the same motion value are
  one `Hit`: how many of them land in each section, the Tune Break's apart from the others
- a `Play` keeps them in flat tables (`Blows`), of which a `Blow` is one place. the fight itself is not kept, only what
  a score reads: the blows, the Energy, who met whom, the checks and the sections
- a `Blow` has a `Print` of all it is paid. a print is taken for the thing itself, so all that changes a number has to
  go into it

# scores
A build is scored from a fight by its layers there (`Play::scored`): `Scored` has every member on every main stat, the
ER they need and the sections.
- no two members' main stats have to do with each other, so a team on any of them is a sum (`Scored::on`,
  `Scored::dps_on`)
- the ER a member needs is the fight's Energy with their layers' put in (`Play::need`, `Regen::with`). it picks their
  substat tier, and so what they wear (`Outfits::place`)
- a member's score is kept by their own build and the layers that reach their hits or Energy (`Play::reach`,
  `Play::rated`), so it is worked out once however the others are built
- what a hit deals is kept past the fight too, by all that pays it (`Averages`), as another fight of the team has most
  of the same hits. each hit is rounded by itself, so the sums are exact

## every way to dress at once
`every` (`docs/engine/search.md` # every price) has thousands of builds a fight, and scores them together:
- in a fight, a member's damage is worked out once for each way they are dressed and each way the others' effects reach
  them (`Dealt`). a team's is then a sum of three numbers
- hits on the same stats are one sum (`Together`), worked out on every main stat in one loop (`engine/totals.rs`). what
  is worn is either light, a number to add to the stat, the bonus or the Crits, or heavy: where the hits stand
  (`Stand`), with the enemy's DEF and RES in it, is only worked out again for another heavy layer
- what hits came to is kept for the team's other fights (`Workings`), as most of them have the same ones again
- this one is not exact: a hit is not rounded by itself but taken to gain half a point, which moves the DPS by 0.004% at
  most

# adding to the fight
- anything new on `Fight` that changes how it goes has to ask `is_beside()` first, and return where it says yes
- anything that reads what an effect put up has to go through `seen` (`stacks_on`, `is_held`, `held`), `counted`,
  `gained_of` or `bar_meets`
- a hook of a worn effect never writes a field of `Fight` or a `Member` itself, as a layer's would go past all of this.
  a press's own hook may: only the fight presses
- a new stat that a fight goes by, not its damage alone, goes into `Stat::steers`
- a question that may turn on Concerto and picks what happens next goes through `hedged`, with an `alike` that is only
  true where the fight goes on the same
- a new piece of a build that a fight goes by is a `Worn`, with a `Slot` of its own, or a part of `timeline`. in
  neither, two builds share a fight they should not
- state goes on `Fight`, not into a local of `Schedule` or of `play_steps` (# forks)
- a list worth keeping between fights goes into its `keeps_room!` (# the room of the last fight)

# speed
Each is measured against the step before it. "one thread" is every 12th team, the least of 5 rounds; "whole" is all 1378
teams on 16 threads. every one left all answers the same bytes.

| what | what it gave |
| --- | --- |
| trials go on from forks, and none repeats the one before (`Placed`, `Course`) | 64,213 to 60,625 fights, one thread -9.1% |
| what steers is remembered (`Fought::steering`) | 641,565 to 202,145 layers for 494 more fights, one thread -13.2% |
| a fight takes the last one's room (`keeps_room!`) | whole: wall -12%, CPU -1%. one thread -1.8% |
| hits in flat tables (`Alike`, `Blows`) | whole: wall -6%, CPU -3.0%, peak memory 417 to 317 MB. one thread -3.1% |

Beside the fights, of the instructions of 70 comparison requests and of the slice of `tools/count.py`, one on top of the other (valgrind, `docs/engine/speed.md` # counted):

| what | requests | slice |
| --- | --- | --- |
| who could stand beside a new fight is gathered once, not for each slot of gear (`differing`), and a main stat is named only for a row that has a warning | -12.2% | -0.7% |
| maps by builds hash cheaply (`ByParts`) | -9.0% | -0.7% |
| which layers are worn is marked once for a member, their lines listed once for a `Blow`, and the sums lie by section and then by main stat (`Play::rate`) | -3.5% | -0.2% |

What each stands on, and what guards it. the tests are in `engine/tests/rated.rs`:
- sharing at all: a layer reads the fight and never the other way round. without it, each build alone would take 2.23
  times the play time. `a_build_deals_in_a_shared_fight_what_it_does_in_its_own` scores four random builds of each of
  500 random teams both ways
- forks: all state is on `Fight`. `a_trial_gone_on_with_ends_as_one_from_the_start` fails on a fork without its watch. a
  copy takes about 15 us, and 5,830 trials went on from one
- `steering` only picks what is tried first: each build is still checked against the fight it gets. so a wrong guess
  can't be seen in an answer, only in the count of fights (`Fought::played_fights`)
- the room: nothing is kept that is not emptied. `a_fight_goes_the_same_in_the_room_of_one_like_it` fails where
  `raises`, `handed`, `rows` or `hits` are carried over
- flat tables: a `Blow` holds all its hits are paid, the `Print` included. the first test above and
  `engine/tests/every.rs` go through them. one more case to try by hand is a fight that is refused: an early version
  passed a sample and then panicked on those

- `ByParts`: a poor hash costs time and can't mix two builds up. nothing may go by the order of such a map, as of any other
  (`docs/engine/search.md` # the order of groups)

The room matters far more on many threads than on one: `docs/engine/precompute.md` # speed has why, and why there is
no heap for each thread.

## why there are still so many fights
Counted before those steps, over the whole precompute: 43.8% of the 64,213 fights were the first on their timeline and
holds, and 56.1% were there because effects that were out had to go into the fight. Of those 36,005, sequence nodes
alone were behind 34,194. Concerto checks caused 26.

What puts a node out comes in pairs, so taking one kind away gains little. fights that would go at most, simulated:

| if this no longer put a layer out | fights |
| --- | --- |
| it queues an extra attack | -10.9% |
| a hook of the kit asks whether it is held | -9.1% |
| both | -21.8% |

## tried, and not taken
| what | why not |
| --- | --- |
| what the fight's effects answer for each layer put into one kept buffer, and the lists of a stride kept | 1 to 2% of the wall for 106 lines. was in, and taken back |
| rotations that differ only in an opener nobody plays share their fights | about -0.5% over all, and the catalog took 4 ms longer. it said a second time who can come in by a swap, beside `Schedule::chain`. was in, and taken back |
| numbering rotations by what they compile to, not how they are written | no fight saved |
| leaving layers that gained nothing out of the sweep over them | no gain |
| a layer holding its own version of a buff (its own stacks, expiry, tick clock, or none), with a hook run again only for the layers it looked at | same solves for all 1378 teams and 13.0% fewer fights (61,113 to 53,186), but slower: the whole precompute on one thread +8 to 10%, 24 page requests +16%, and +20% on teams that save no fight, which is what noting every look of every hook run and payer costs. built whole, +1227 -434 lines. buff versions could save 19.4% of fights at most, and 13% fewer fights gives back about 9% of the time, so it loses even at that. the rest of the 56.5% that are replays need layers that make their own hits (22%), or press and fill bars differently and have to be played |
| a helper that runs a hook's own block for a node in that node's layer | 0.4% fewer fights with five kits converted: something later mostly puts the node out anyway |
| going on with any later fight from a saved state, as a trial does | what a fight shares with an earlier one on its timeline before they part is 4.1% of all presses |
| going on from another rotation's fight where both start alike | at most 7% of presses, for a copy at every visit of every fight. not built |
| a fork at every frame a break might be asked for | 346,612 copies took 4 s. asking first whether one is ready (`ready_break`) leaves 34,204 |
| stopping a trial once its break is too late | about 0.5%. another plan with a later limit could share that fight, so it has to be whole |
| playing trials without layers | 1% at most, by estimate |
| sharing what hits deal between teams | 84% of what is worked out is worked out only once over all teams as it is: about 0.2% at most |
| remembering `Outfits::place` by substats, ER and need | 0.8% at most |
| an arena for each fight | reuse removes what it would. not built |
