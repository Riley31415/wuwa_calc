# rust
The engine, kits, gear, solver and precompute, in `engine/`. Every page asks it for its teams, compiled to WASM
(`web/src/state/rust.ts`, `npm run wasm` in `web/`), and the precompute runs it natively. The game's rules are in the other docs:
this one is about the program.

# layout
in `engine/`:

| path | what it holds |
| --- | --- |
| `src/engine/` | the simulation, one file by subject: what a kit declares (`action.rs`, `gear.rs`, `resonator.rs`, `rotation.rs`), the game's own rules (`mechanics.rs`), the fight and its clock (`fight.rs`, `run.rs`, `clock.rs`, `schedule.rs`, `valid.rs`), the damage math (`eval.rs`, `stats.rs`, `columns.rs` for many main stats at once, `totals.rs` for many hits too) and its record (`trace.rs`), and the gear a fight is played beside (`layers.rs`) |
| `src/resonators/` | one file per resonator, in a folder per attribute; `mod.rs` lists every loadout, `teams.rs` every team, and `shared.rs` has what several kits do alike |
| `src/weapons/`, `src/echoes/` | weapons by type; echoes and sonata sets by region, main stats and substats |
| `src/solve/` | the build search (`search.rs`, `rows.rs`), a team's best build at every price (`every.rs`, `forecast.rs`, `dealt.rs`), the fights a team was played in (`fought.rs`), and what one of them scores (`play.rs`, `blow.rs`, `outfits.rs`, `team.rs`) |
| `build.rs` | turns `import/actions/` and `import/buffs/` into tables at compile time; a kit names their rows with `play(M1310, "...")` and `buff(B1310, "...")` |
| `src/buffs.rs` | what a kit takes from `import/buffs/` (# buffs) |
| `src/gear.rs` | reads the echoes, sonatas and weapons of `import/gear/` (# gear), and what each resonator is from `import/resonators.json` (# resonators) |
| `src/site/` | what a page asks and is answered: solves, a traced fight, the catalog; the precompute (# kept solves) and the `kits` command |
| `src/wasm.rs` | the functions the WASM exports |
| `src/main.rs` | the command line below |
| `tests/` | every test, as one inside `src/` is not run: team and loadout lists that hold together, `import/gear/` read whole, builds scored from a shared fight against their own, gear that comes and goes paying the same whichever way it is summed, a timer standing still with what it goes by, a press coming out the same asked on every frame or only where it counts, a trial gone on with ending as one from the start, answers that don't turn on what was asked before, the best build at a price against every build tried by hand, what each loadout has against what it is said to come from, and that no two come from the same |

# resonators
- `import/resonators.json` has, by its id, what every resonator of the game is, its kit written or not: element, weapon
  type, body, max Energy, Forte caps, base stats and talents. a kit writes none of them: `r.element()`, `r.stats()` and
  the like read them. what a loadout has past them goes on its gear (the Waybreaker's mechsuit level is its weapon)
- a Forte cap there is 0 where no play fills or spends the gauge. a kit that counts a gauge in units of its own, or
  leaves one out, gives its three caps as `max_forte: Some(..)`
- `body: Some(..)` is for a kit that plays another body's moves than its id's (Spectro Rover, id 1501 with the female
  1502's)
- a play's hits bring their element, damage type, subtype and scaling, one each. a cast gives none: a hit the kit writes by hand
  (`At::Frame`, `At::BehindEach`) needs them on its bullet or on its action. an action's also stand over its plays'
- a play that deals another type in some state has its own key: name that one, not a `kind` (Camellya's Pruning)

# buffs
`import/buffs/<resonator id>.json` has the numbers of a resonator's buffs, by the game's row, which wuwa_extract writes
(its `docs/gear.md` # Resonators: what each number is read from, and what is left out). what gives a buff, when it works
and what ends it early are the kit's:
```rust
static S1_CRIT: Gear = Gear { name: "Sanhua S1: Solitude's Embrace", ..buff(B1102, "1102901002") };
static CHANGLI_OUTRO: Gear = Gear {
    name: "Changli: Outro",
    stats: &[line(B1205, "2002202011"), line(B1205, "2002202012")],
    ..buff(B1205, "2002202011")
};
```
- `buff` is the whole of it: its stat, paid for each stack, its time, its stacks and how they run out, and whether a swap
  ends it. a field the kit writes stands over the row's
- `line` is a row's stat alone, for worn gear with a `when`, or for one of the several rows the game makes a buff of
- `"S5"` is what a sequence multiplies its moves' rates by, `"S3 12101201"` where each skill has its own. the engine adds
  every `MulMv` a hit has (`engine/stats.rs`), so it stands as it is only on a move no other `MulMv` is on
- a row it lacks fails the build. before using one, read what it asks for: `src/phrololab/buffs.py <slug> --show` there
- only Sanhua and Changli are written this way so far

# gear
`import/gear/` holds every 3- and 4-cost echo, every sonata and every weapon of 4 stars or more, which wuwa_extract
writes from the game's rows (its `docs/gear.md`: making the files, what each row means, what makes one special).
`src/gear.rs` embeds the files and reads an entry the first time it is used, then keeps it. An entry is kept by the
game's id, an echo's its monster's, and has its English `name`.

A name in `src/echoes/` or `src/weapons/` is one line, with that id:
```rust
HERON_MAINSLOT [HERON] = echo_with(6000052, heron);        // its casts in brackets, in order
MOONLIT_CLOUDS = sonata(8, MOONLIT_CLOUDS_FIVE);
VERDANT_SUMMIT = weapon(Rarity::Limited, 21010016, VERDANT_SUMMIT_GEAR); // its tier is not in the game's data
```

- an entry has only what always holds: its stats, an echo's cost and casts, a sonata's echoes, a weapon's type. a list
  of five numbers is one a refinement. every buff is written in Rust
- `sonata` takes what its last piece does as `Gear`, `weapon` what it does at each of its five refinements (`ranks!`).
  the entry's name and stats are added to it
- `echo` is for one that only deals damage. an entry with `"buffs": true` does more, and using it through `echo` panics
  with its name: `echo_with` takes a function that edits the mainslot and its casts. it also corrects any other echo
- `readies_outro!` writes the edit of an echo that only readies a buff for the next Outro, `gives_at` has a cast give its
  buffs that many frames in, whether it hits or not
- `gaze!`, `CONCERTO_ON_SKILL` and `after_tune_break!` (a buff for each wearer as anybody's Tune Break ends) are effects
  several weapons share (`weapons/shared.rs`)
- a weapon only had at one refinement is another name: `MARCATO_R5 = only(&MARCATO[4])`

# commands
from `engine/`:

```
cargo build --release                            # `--profile quick` in its place while working on a kit, `solve` in the precompute
cargo test --release
cargo run --release -- trace builds.txt          # every moment of each fight, then its totals
cargo run --release -- bench builds.txt 20       # how long a team takes, over 20 rounds
cargo run --release -- solve requests.txt        # one JSON request a line, one answer a line
cargo run --release -- kits                      # every press of every kit and echo as JSON, for wuwa_extract to check
cargo run --release -- precompute <folder>       # every team's solves: `npm run precompute`. given a stamp and a second
                                                 # folder too, only those not kept there (# kept solves)
cargo rustc --release --target wasm32-unknown-unknown --lib --crate-type cdylib
```

`builds.txt` has a line `F ` per build, then a member each of
`loadout:weapon.set.mainstat.sequence.refinement.rotation.high.matrix`: the loadout's id, places in its lists, and 0 or
1 for high substats and for the matrix. what follows a `#` is a remark.

`npm run precompute` builds for `x86-64-v3` (AVX2) where the processor has all of it, and says which it did: the solves are
the same either way. GitHub promises no processor for its runners, so `web/build/solved.mjs` asks each one.

# what a page asks
one JSON request, one JSON answer, `{"error": why}` where it can't be met. picks have to be one a member, each a place in
the lists of what their loadout has:

| request | answer |
| --- | --- |
| `{"catalog": true}` | every loadout with its options, every team, the costs |
| `{"team": [[loadout id, main DPS], ...], "filters": {...}, "picks": null, "listed": true}` | the solve, packed as in `web/dist/solves/`. `picks` in place of null, one a member, scores that build alone |
| `{"team": [...], "builds": [picks, ...]}` | each of these builds as it is, nothing searched for, packed like a solve |
| `{"team": [...], "picks": [...], "mainstatsOf": 1}` | that build on every main stat this member may take, the best first |
| `{"trace": true, "team": [...], "picks": [...]}` | the fight press by press (`src/site/report.rs`): its rows with the stats, gauges and buffs behind them, the ER each member wears and needs, with who filled the bar for the Liberation that asks for most, their ER rolls and substats, and the score as a solve's row has it |

a solve and a trace are written straight to bytes (`src/site/json.rs`): its `json!` is written as serde_json's, but builds
no tree. the keys go out in the order they are written in, and one with `IfAny` is left out where it has nothing.

the fights of the team last asked for are kept (`LATEST` in `src/site/mod.rs`), and the next request for it starts from
them. past `MOST_KEPT` of them none are, as a page's memory never shrinks. an answer never turns on what was asked before.

WASM: `room(bytes)` gives the address to write the request at, `solve()` runs it and gives the answer's length,
`answer()` its address. the page provides `progress(share)` and `panicked(address, length)` in a module named `page`.

# how it is built
- one fight scores every build that goes the same way (# shared fights), and a second one plays only to be shown
- a stat that turns into another is data, a `Convert` on the gear, not a hook
- the order everybody takes the field in is a list worked out before the fight (`round` in `schedule.rs`): who, whether
  it is their pre-visit, and whether the rotation closes with it. `Fight::next` is who comes in after
- a hit's stats are worked out before its own hooks run, so what it applies never raises it. a buff that turns hits into
  another type says so as data (`Gear::retypes`)
- a trace keeps what something is called as a `Name` (`engine/trace.rs`): the gear and its stacks, put into words only
  where the report shows it, as it shows one moment a row. only what goes by how the fight stands (`Shows::By`) is
  worded at once
- what gear pays every hit of a kind the same is summed once for it, and again only once gear like that changed: worn
  gear's constant stats, and what goes by nothing but its own stacks (`Trigger::is_steady`: a new trigger has to say). a
  `Pool` counts its own changes, so no code has to tell of one (`AsOf` in `eval.rs`). a trace sums each gear by itself
- a press that waits for its next one asks what it can cut only on the frames an answer counts on
  (`Watch::counts_from`): from 10 before where it aims, and on those `Open` notes by themselves (`Open::before_last`,
  `Open::replays`). a step that varies (it falls back on what it last was), or a planned Tune Break on a full bar, asks on
  every frame. whatever else is made to turn on a frame's answer goes into one of these
- everything given to a bar is a list of `(Kind, amount)`: a cast's, a bullet's and a `Change`'s alike
- an enum that can be left out has a value for it (`Position::Any`, `Trigger::Never`, `Kind::None`), and a priority of 0
  is none. on a bullet the tag `ANY` takes its action's, `NONE` has none

# shared fights
- a fight takes the room of the team's last one (`Fight::new`), so that its lists are seldom made anew. what is taken is
  named in a `keeps_room!` (`engine/room.rs`), which empties it, and all else starts afresh: a new field needs nothing, and
  can't bring anything along from the last fight
- hits that are paid alike are told once, as an `Alike`, when they land. a `Play` keeps the hits in flat tables (`Blows`),
  of which a `Blow` is one place
- main stats, substats and ER tiers never change a fight: each is rated after it (`Play::scored`, `Regen::need`)
- weapons, sonatas, sequence nodes and the Matrix often don't either. where the builds to come differ in one
  (`Fought::expect`), each is a layer: its gear runs beside the fight, reading it, and what it pays a hit, its Concerto
  and its Energy are kept apart (`engine/layers.rs`). a build is then the fight plus its own layers
- where the fight's own gear reads a node (`is_held`, a `Change`'s or a `Convert`'s `when`), it is asked again with that
  node in it, and what it does otherwise goes to the node's layer (`Layers::apart`)
- a layer that would change the fight, or have to do with another layer, is marked (`Layers::meet`): it would move a
  cooldown or a Forte bar, make a hit, or both hold the same buff. a build that wears one gets a fight with that gear in
  it, and so on until nothing it wears is marked. of two that only have to do with each other, the one with fewer others
  for its slot goes into the fight (`Play::gives_way`): a node, say, so that every rank of a weapon stays beside it
- a piece that changed one fight mostly changes the team's others too, on another rotation or hold. so a team's fights
  remember every one that did (`Fought::steering`): a build that wears one starts from a fight with it in, and it is no
  longer put beside any. taking one for steering where it is not costs a fight, never a wrong number
- Concerto marks nothing. the fight goes by the Concerto of the build it was played for (`Layers::lead`), and wherever
  other layers would have answered a `Need` otherwise, it keeps a `Check`: how much a build may have to go the same way.
  a build shares the fight if it is within all of them, so the refinements of a weapon that gives Concerto mostly share
  one
- a question that asks for Concerto on its way to something else (when the next press is let out) goes through
  `Fight::hedged`: it is asked again on both sides of each amount that matters to it, and a `Check` is kept only where
  the answer itself is another
- while a press waits for its next one, only what the fight itself holds is watched for running out (`next_own_expiry`):
  what a layer holds can't let a press out
- so anything new on `Fight` that changes how it goes has to ask `is_beside()` first, and anything that reads what gear
  put up has to go through `seen`, `gained_of` or `bar_meets`
- a trial of a planned Tune Break (`docs/transitions.md` # the Tune Break) goes as the one before it up to the press that
  one's break came out of. so a trial keeps its fight as it stood ahead of that press (`PlacedBreak::fork`), and the next
  goes on from a copy of it (`Fights::go_on`). whatever a fight goes by has to be on `Fight`, how far it is along the
  rotations too (`Course`), or a copy goes on without it
- main echoes, rotations and the holds of a planned Tune Break always have fights of their own. two sequences with the
  same rotation written out share its number (`Kit::written`), and so its fights
- a member's score is kept by their own build and the layers that reach their hits or Energy, so it is worked out once
  however the others are built. what a hit deals is kept past the fight too, by all that pays it (`Averages`)

# every price
`every` (`solve/every.rs`) gives a team's best build at every price at once: each member at any sequence, with no
signature or one at any rank, with the Matrix or without. nothing uses it yet but `tests/every.rs`.
- it takes the builds in groups, not one by one: those on the same rotations, main echoes and Tune Break holds play one
  fight, and those that go another way are split off into groups with fights of their own
- most groups would win nothing, so a `Forecast` says which to play. it takes the logarithm of a team's damage for a sum of
  effects, one for each two and each three of what makes a team: every member's sets and rotation, and their price
- until every three of those that can go together were in some fight, it plays the group that shows the most new ones. then
  it plays what may come within `MARGIN` of the best known at any price, a `BATCH` at a time, and works the effects out
  again after each. what is left is forecast to lose everywhere
- a three that was in few teams so far gets the benefit of the doubt (`DOUBT`): two nodes, or a node and a rotation, can be
  worth 30% more together, and no pair of them shows it. the forecast only looks at builds without a signature or with the
  best, as the ranks between are in the same fights
- of a weapon's refinements, only the lowest and the highest are layers in a fight. what those between pay is worked out
  from the two (`Fights::by_ends`, `Layers::put_between`), so every number of a weapon has to grow evenly with its rank.
  Solar Flame's are rounded and so a hair off
- in a fight, a member's damage is worked out once for each way they are dressed and each way the others' gear reaches
  them (`Dealt`). a team's is then a sum of three numbers
- hits on the same stats are one sum (`Together`), worked out on every main stat in one loop (`engine/totals.rs`). what
  is worn is either light, a number to add to the stat, the bonus or the Crits, or heavy: where the hits stand
  (`Stand`), with the enemy's DEF and RES in it, is only worked out again for another heavy layer
- what hits came to is kept for the team's other fights (`Workings`), as most of them have the same ones again
- a `Best` has what each member deals over the whole fight without the Tune Break's, and the Tune Break's on its own:
  together they are the team's damage
- it looks at every set and rotation that is not dropped. `Search::best` drops a rotation that trails by
  `ROTATION_MARGIN`, so it can find less. `SKIP_GEAR_PREDICTED_BEHIND_BY` beside it trades exactness for speed, and is off:
  on a rotation after the first, the first gear tried tells how its DPS compares with the first rotation's. the DPS of
  the rest is predicted by that ratio, and what is predicted to trail the best so far by more than this share is skipped.
  nothing bounds how far off a prediction is, so any value below 1 can pick a worse build. at 1 nothing is skipped, as no
  DPS is below 0
- it is not exact: a hit is not floored by itself but taken to lose half a point, which moves the DPS by 0.004% at most.
  and a forecast can be wrong: against playing whatever came within 5% at the first and last sequences, 300 teams
  (26,644,320 prices) had 100 prices lower, by 0.28% at most, and 252 higher. with `DOUBT` at 0.03 or less some were 2% lower
- all 1378 teams have 124,021,800 prices, 90,572,832 without the Matrix. a team takes about 2 s of one core, for some
  180 fights. slowest are those whose nodes really change the fight: Ciaccona, Lynae and Qingxiao have 1,831 fights, for
  about 15 s

# kept solves
The precompute solves a team again only where something it comes from has changed. The others it takes from `web/kept/`,
which has a file a team, named by a hash of all that team's solves come from. It says how many it took, and drops the
files of teams that changed or left. A team with an error is never kept. `Reach` and `Kept` know nothing of what is solved,
so another precompute can keep its own in a folder of its own.

What a team comes from (`src/site/reach.rs`), read from the sources the program was built with, comments left out:
- for every team alike: all of `src/` that is not named below, `build.rs`, `Cargo.toml`, `Cargo.lock`, the compiler, and
  any file of `import/` it does not know. so a change to the engine or the solver solves every team again
- of `src/site/`, only `states.rs` (a team solved at every cost), `kept.rs`, `reach.rs` and what they name: the rest
  answers a page
- `src/resonators/`, `src/weapons/` and `src/echoes/` are read item by item. a loadout reaches the item with its id, and
  from each item whatever that names: in its own file, in another by its module (`shared::deals`, a `use`, a `*`), and in
  a macro it uses. a file's `use` lines count for each of its items
- an item nothing can be told to name (an `impl`, a macro that is not in `DECLARING`) counts for every team
- a resonator's file in `actions/` or `buffs/` is reached by its table's name (`M1310`), an entry of `resonators.json` or
  `gear/` by its id written as a number, a sonata's as `sonata(8, ..)`
- the resonators an echo set `requires` are not followed: `EchoSet::fits` only asks whether one of them is on the team, and
  then they are reached as a member. anything else that reads `requires` in a solve has to change this
- the team's own row: its members in order, who is the main DPS, and whether it is shown. its place in the list is not kept

It stops with a panic at what it can't tell: a module renamed with `as`, a `pub use` with `as` or `*`, a macro that is given
a module (`$name::`), a `mod` with an attribute, an `include!` in a kit, or `site` named in the engine or in
a file of `src/site/` that a solve goes through. a file `src/gear.rs` reads has to be under `import/`.
`tests/reach.rs` holds it to what each loadout really has. how a solve is built (`x86-64-v3`, the profile) is not part of
it: the solves are the same.

To solve every team again: `npm run precompute fresh` here, one more on `SOLVES` in the workflow for the site.

# what is switched off
rules of the game that are written but off: each has a switch in `rules`, in `engine/mod.rs`. switching them off changed no result in the best builds of every team at S0R1 and
S6R5 (2,661) and picked no other build:

| switch | the rule |
| --- | --- |
| `STAMINA` | the stamina bar (`engine/stamina.rs`), with every cost, gain and drain a kit or `import/` has |
| `SWAP_COOLDOWN` | nobody is swapped back to within 60 frames |
| `FADE` | whoever leaves stays there 18 frames longer |

nothing waits by a rule of its own: every press is held until it is valid, an Outro for its bar like any other
(`Wait Outro - ...` in the log), and a swap's 10 frames of input are part of the press it cuts.

in 4,200 random fights, `FADE` refuses one that plays without it and the others change none. a kit writes its stamina as
it always did: it does nothing until the switch is on.

# what each rule is worth
what a team's DPS moves by with one rule taken out, over the best builds of the teams on the site (752): the change one
build in a hundred exceeds, then the largest. nothing left stays under 1% for all of them.

| rule | 1 in 100 | largest |
| --- | --- | --- |
| a press is mashed rather than timed | 1.0% | 2.0% |
| a press on cooldown is mashed until it is back | 0.8% | 1.5% |
| a hold takes longer than a tap | 1.3% | 1.8% |
| an Outro's buff starts a few frames into the swap | 1.3% | 2.1% |
| a summon gives way at once to a press that stops time | 1.0% | 4.2% |
| BreakPoint frames | 0.3% | 3.3% |
| a field's ticks are held by another's motion stop | 0.8% | 2.2% |
| blocks on input, dodge and morph | 2.4% | 4.3% |
| when to Tune Break is planned ahead (`breakplan.rs`) | 2.1% | 5.4% |
| whoever has the field lets Hecate's attacks finish before Phrolova ends them | 4.9% | 8.1% |
| hits take time to travel | 8.9% | 10.8% |
| motion stops | 9.4% | 11.1% |
| each kind of block has its own frame | 7.1% | 10.0% |
| each hit lands on its own frame, not all on one | | 26% |

a timestop is worth 44%, and a hit that a cut loses 15%. ignoring where a press can be made from (ground or air)
changes almost nothing, but 880 of the 2,661 rotations are then refused.
