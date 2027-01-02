# damage
How a hit's stats are worked out and what it deals: the stats, what effects pay and in which order, the formula, and the
two ways to work many hits out at once. When a hit lands and what its hooks do is `docs/engine/fight.md`, how hits are
kept and builds scored from them `docs/engine/shared-fights.md`.

| file in `engine/src/engine/` | what it holds |
| --- | --- |
| `stats.rs` | `Stat`, `Tag`, `Row`, `Paid`, and the formula: `Factors`, `Dealt` |
| `effect.rs` | what an effect pays (`Pay`, `Effect::pay`), `Convert`, `Trigger` |
| `eval.rs` | `Fight::stats`: what everything held pays the running hit |
| `columns.rs` | one hit's stats on many main stats at once, exact |
| `totals.rs` | many hits on the same stats at once, not rounded one by one |

# stats
A percent is written as itself (20.0 is 20%), a motion value in hundredths of one (10000 is 100%), as `AddMv` is.

| stat | what it does |
| --- | --- |
| `BaseAtk`, `BonusAtk`, `FlatAtk`, and those of HP and DEF | what a hit scales with |
| `CritRate`, `CritDmg`, `DmgBonus`, `Amp` | # the formula |
| `Amp9`, `Amp3203` and the like | an amplify by a key of the game's (its row's `amps`), a factor for each key: what has one key adds up. `AmpStrain` is Tune Strain's, which has no row |
| `DamageReduce`, `MatrixEqualizer` | a factor each. `DamageReduce` below 0 raises the damage. `MatrixEqualizer` is ours: it takes the token everybody has in the Matrix (`matrix_stats!`) out again, so that a team with a Matrix Buff compares with one without |
| `AddMv`, `MulMv` | added to the motion value, then what that is raised by. several `MulMv` add up |
| `ResIgnore`, `ResReduce` | off the enemy's RES. what it has of every element is a `ResReduce` below 0 (`BASE_RESISTANCE`) |
| `DefReduce`, `DefPen`, `DefIgnore` | off the enemy's DEF |
| `TBB` | Tune Break Boost: a factor of hits that scale as `Tune` or `Concord` |
| `OfftuneBuildup`, `OfftuneMult`, `HitEnergyMult`, `ER` | no damage: `docs/engine/fight.md` # gauges |
| `HealingBonus`, `HealingReceived` | shown, and read by nothing |
| `BasicDmgBonus` | the share of `DmgBonus` that came in on Basic (`split`). the stat itself has it too |

- a base stat stands for its bonus and flat wherever it is read (`Stat::folds`, `Row::read`)
- `Stat::off_echoes`: no main stat or substat adds to it (`TBB`, `OfftuneBuildup`)
- `Stat::steers`: a fight goes by it, not its damage alone (`OfftuneBuildup`, `OfftuneMult`, `HitEnergyMult`). effects
  beside a fight can't pay one (`docs/engine/shared-fights.md` # what puts one out)

## tags
- a hit has one word: its element in bits 0 to 5, its type in 6 to 11, its subtype in 12 to 17 (`Tag::word`)
- a line of stats is `(Stat, amount, Tag)`, and counts on a hit whose word has that tag in its place (`Tag::tags`).
  `ANY` counts on all

# a row
A `Row` is a hit's stats: a number for each `Stat`, and the word that says which lines count.
- `Row::add` leaves out a line whose tag isn't the hit's, and counts one with a subtype a second time in its share
- a `Payment` is what a function of an effect's gets (`apply`): it can add, and not read. what was paid before it
  differs between a fight, a shared one and a trace
- `Row::log` keeps each line and whose it is, in a trace alone

# what a hit is paid
`Fight::stats` adds it all up, ahead of the hit's own hooks: what they put up comes too late for it
(`docs/engine/fight.md` # sides of a press).
1. constants: the member's base stats, what every resonator has (`INNATE`), the main echo's own stats, and worn effects
   that pay always (`Effect::constant`)
2. steady effects, which go by their own stacks alone (# sums that are kept)
3. the press's own effect, then all else held, by the member, the team and the enemy, each asked now
4. what turns one stat into another (# converts)

- main stats and substats are not in it: they never change a fight, so they go on after (`Paid::on`). only a fight that
  is shown has them on the member (`Member::echoes`)
- a trace asks steady effects in step 3, each by itself, as it shows who paid what. so a sum may come out a hair apart,
  which `floored` takes in
- an effect reads its stacks as the phase started (`Fight::stacks`), and `Pay::by` puts a line down to another effect

## another type
A buff that turns its holder's hits into another type says so as data (`Effect::retypes`: a `Trigger` and a tag), as a
hit's word has to be known before anything is paid. `Fight::retype` asks each in the order they are held, on hits with a
motion value. the new tag takes the place of the old one of its kind (`Tag::over`).

## converts
A stat that turns into another is data, a `Convert` on the effect, never a hook: main stats go on after the fight, and
it has to be worked out again with them.
- `from` is read past `over`. `per` is given for every whole `step` of that, or for any part of one where `step` is 0,
  up to `most`. it adds to `to`
- it counts once, or with `each` as often as the member, the team and the enemy have stacks of that effect. `when` is
  asked as the hit lands, like any effect's
- a `late` one reads what the others gave. it goes after all that aren't
- on a hit, those whose `from` no main stat adds to go first (`Paid::turned`), then the main stats and substats, then
  the rest (`Paid::on`). so one that reads `TBB` or `OfftuneBuildup`, late or not, can't go by what one that reads ATK
  or ER gives
- a fight itself applies those of the first kind alone, to off-tune (`bank_part`)

# the formula
`Factors::new` makes everything but the motion value of a row, `Factors::dealt` a hit of it:

```
stat    = floored(whole(base) + whole(base) * bonus + flat)
plain   = (mv + AddMv) * (1 + MulMv) / 10000
        * stat * amp * bonus * boost * res * def * keyed * reduce * matrix
average = ceiled(plain) * (1 - rate) + ceiled(plain * crit) * rate      with the rate 100% at most
```

| | a hit on ATK, HP or DEF | `Dot` | `Tune` | `Concord` |
| --- | --- | --- | --- | --- |
| stat | its own | `DOT` | `TUNE` | `TUNE` |
| amp | `Amp` | on its subtype alone | none | none |
| bonus | `DmgBonus` | none | none | none |
| boost | none | none | `TBB` | `TBB` |
| res | both | `ResReduce` alone | both | both |
| def | all three | `DefReduce` alone | all three | left out |
| keyed, reduce | the stats | on its subtype alone | the stats | the stats |
| matrix | yes | no | yes | yes |
| rate, crit | `CritRate`, `CritDmg` | on its subtype alone | on its subtype or its Tune type alone | as `Tune` |

- what counts on its subtype alone is left out as it is paid (`Tag::pays`), by what its word says of its scaling

- `Fixed` deals its motion value over 100 and nothing more. `None` deals nothing
- res: with x the RES left, `1 - x / 2` below 0, `1 - x` below 0.8, else `1 / (1 + 5x)`
- def: `OWN_DEF / (OWN_DEF + left)`. left is `ENEMY_DEF` less `DefReduce`, floored, less `DefPen` of `ENEMY_DEF`, times `1 -
  DefIgnore`. these, `DOT` and `TUNE` are in `levels.rs` (`docs/engine/data.md` # levels)
- reduce is `1 - DamageReduce`, 0 at least. matrix is `1 / (1 + MatrixEqualizer)`
- a `CritDmg` of 0 is worth no Crit at all
- a hit is rounded once, up, as all of it is multiplied (`Calculation.CalculateFormula`: `Math.Ceiling`, for every kind
  of formula, Negative Statuses and fixed amounts too), and `CalculateHurt` before it rounds nothing. the Crit is rolled
  before that, so a hit is one whole number or another, and its average is that of the two. the rate goes into it to the
  nearest 2^-20, so that every average and every sum of them is exact: a team's damage must not differ by the order its
  hits are added in, or by what was asked before (`page.rs`, `rated.rs`)
- an attribute is floored once, with its percents and flats in (`BaseAttributeComponent.EvaluateModifiers`). a buff on
  the attribute as a hit reads it (effect 1) goes on after that floor and unrounded in the game, where a `Row` has it in
  the sum: up to a point of a stat apart
- `floored` adds 1e-7 first, and `ceiled` takes as much off, as percents summed in another order land a hair beside the
  whole number they make. the game's own rates are single floats a hair under theirs (0.0001 is 9.9999997e-5), so a
  product that should be whole is not one over there either. `whole` has no such hair
- the factors are multiplied in one fixed order (`Factors::by`). another order rounds otherwise, and a ceiling turns that
  into a point

# many main stats at once
`Columns::averages` works out what one hit's stats deal on every main stat of every way to dress, for any number of
motion values. each hit is rounded as `Factors::dealt` does it.
- an `Added` is what main stats and substats add on hits of one word: a column for each stat, a place for each main
  stat, padded to a multiple of 4 (`LANES`)
- only stats that differ from the row have a column (`apart`). what all hits have in common is worked out once
  (`Columns::settle`), and the enemy's part again only where it changes from one place to the next
- a convert that can't reach the hit is left out (`reaching`), and so is a stat neither the formula nor a convert reads
- the order is the one of # converts

# many hits at once
`Totals` is for `every`, which rates so many builds that hits can't be rounded one by one. how it is used, and how far
off it is, is `docs/engine/shared-fights.md` # every way to dress at once.
- a `Together` is hits on the same stats: their motion values summed, and how many they are. each is taken to gain half
  a point by its ceiling
- `Counts` splits what is worn beside the fight. light is what only has to be added to the bonus and flat of the stat,
  `DmgBonus`, the Crits or the motion value (`Light`). heavy is the rest, and all that has a convert. where a convert
  reads what another gives, or where one or the main stats give what all of a hit is multiplied by, nothing is light
- a `Stand` is where hits stand with all that is heavy: the same on every main stat, a number for each, or a loop to run
  with the light on top (`Totals::add`)
- where a convert reads what another gives, each main stat is worked out by itself (`one_by_one`)

# sums that are kept
What effects pay every hit of a kind the same is summed once for it, and again only once effects like that changed.
- `Member::constants` has the sums of constants, `Member::steady` those with steady effects on top, one for each word
- steady is an effect that goes by nothing but its own stacks (`Trigger::is_steady`): it has no `apply`, and each `when`
  is `Always`, `Never` or `Stacks`. anything else is asked on every hit
- a `Pool` counts its own changes to effects of either kind, in `set` and `remove`, the only ways to change it. an
  `AsOf` is a sum with the counts of the three pools it was made from, and holds while they stand
- it keeps what each layer's steady effects paid too. a layer that has gone out of the fight since is left out as it is
  paid (`Layers::pay`)
- a constant effect of a layer counts as steady there: `Member::constants` is the fight's own

# adding to it
- a new `Trigger` does not compile until `is_steady` says whether it goes by its own stacks alone. a steady one that
  reads anything else pays old numbers
- an effect that pays in a new way needs its phase in `Effect::phases_used`: `CONSTANT`, `STEADY` or `APPLY`
- a new `Stat` the formula reads goes into `Factors::new` and into `Factors::HELD`, `ON_STAT` or `OFF_STAT` as well:
  `Columns` and `Totals` leave out what those don't name. sets of stats are 64 bits, and there are 39 stats. `STATS`
  goes by the last one, and the pages have a list of their own in the same order (`web/src/game/stats.ts`)
- one that main stats or substats add to must not be in `Stat::off_echoes`, one that a fight goes by has to be in
  `Stat::steers`
- a change to the formula or to the order of converts is made in all of `Paid`, `Factors`, `Columns` and `Totals`

# speed
"one thread" is the CPU of every 12th team, the least of 5 rounds, against the step before; "whole" is the CPU of the
precompute on 16 threads. the tests are in `engine/tests/`.

| what | what has to stay true | guarded by | measured |
| --- | --- | --- | --- |
| steady effects are summed once (`Trigger::is_steady`, `AsOf`) | # sums that are kept | `gear_that_comes_and_goes_pays_the_same_however_it_is_summed` in `rated.rs`: a made-up weapon puts one buff up as a constant, a steady and an asked effect. it fails where a pool forgets to count a change, or an `If` is called steady. `a_fight_pays_every_hit_all_that_its_trace_lists` plays 342 teams plain and traced, and holds each hit's stats to the sum of the lines its trace lists: it alone fails where a worn piece's constant stats are left out of the sum. it plays no layers, and no kit puts up a constant effect mid-fight, so those two are the other tests' | one thread -6.6%, whole -8.1%, its wall -5.3% |
| a hit is worked out on all main stats at once (`Columns`) | the same order and the same rounding as `Paid::on` and `Factors::dealt` | `every.rs` holds it to `Totals`, within 0.01% of a team's damage | not by itself |
| hits on the same stats are one sum (`Totals`) | a loop with no branch over columns of one length (`on_stat`), or it is not made into vector instructions | `every.rs`, the same way | not by itself |
| a hit that nothing but its tags leaves anything out for is paid in a loop that calls nothing (`Row::pay`) | what `Tag::pays` asks beyond the tag, and the trace's log, stay in `pay_each`: a call in the loop makes every payer save registers | `rated.rs`: a trace pays by `pay_each`, a plain fight by the loop | the slice in `docs/engine/speed.md` # counted: instructions -0.8% (valgrind) |
| a floor and a ceiling without a call (`whole`, `ceiled`) | only for numbers from 0 to 2^51 | no test of its own | not by itself |

## where the time goes
Before steady effects were kept, a precompute summed the stats of 44.4M hits, 692 a fight, with 19 payers each. 54% of
the payers were steady, and 70% of the sums had the same payers and stacks as that member's last hit of the same word.

What is left is asking the effects that aren't steady: 8.5% of one thread's time. in 84.5% of the sums none of it pays
anything else than on that member's last hit of the same kind. over every 14th team, 2.69M sums:

| what it goes by | asked | same answer as last time | pays nothing | share of the time (estimate) |
| --- | --- | --- | --- | --- |
| who holds what (`Held`, `Team`, `Enemy`) | 2.59M | 94% | 36% | 1.6% |
| the press (`Action`, `Cast`, `SwapOut`) | 4.09M | 93% | 80% | 1.0% |
| who is on field (`Active`) | 1.36M | 95% | 45% | 0.2% |
| one bullet, or the hit's type | 0.33M | 95% | 86% | 0.1% |
| the press's own effect with nothing to pay | 2.62M | always | always | 0.8% |
| a function in `If` | 1.57M | 96% | 19% | 1.2% |
| a function in `apply` | 3.59M | 95% | 43% | 1.7% |
| collecting them, and the loop | | | | about 2% |

## tried, and not taken
**What effects that aren't steady pay, remembered.** Every question a payer asks went through a view of the fight that
notes what the answer goes by, and a sum was kept for as long as none of that changed. all answers stayed the same
bytes, but it is not worth it:
- 2 to 3% of one thread's time on the precompute (every 28th team, 6 rounds), 0 to 2% on a page's requests. of the 7%
  there is to gain, making keys and copying rows took about half, and only 58% of the sums were found again
- 288 more lines over 32 files, and every kit's functions would have to ask through that view
- whoever adds a question to the view has to say truly what it goes by. an earlier version was tried with one part of
  the key left out on purpose, and every test passed
- for declared conditions alone, with functions still asked on every hit, it gained nothing (1.006 of the time)

**Effects the press alone decides on, asked once.** A trigger answered from the press and what the moment put up where
those are enough, so that such effects were not asked again for each layer. no gain: 7.94 s against 7.89 without on one
thread, and 1.3% more CPU on the whole precompute.
