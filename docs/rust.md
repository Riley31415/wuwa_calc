# rust
The engine, kits, gear, solver and precompute of `src/`, ported to `src_rust/` to run as WASM. The account and
insights pages run on it, through `src/page/state/rust.ts` and `npm run wasm`; the other pages still run `src/`, on
solves precomputed in Rust. The game rules both follow are in the other docs: this one holds what is only true of the
port.

# layout
`src_rust/src/` mirrors `src/`: `engine/`, `resonators/`, `weapons/`, `echoes/`, `solve/`. the engine is one folder of
fewer, larger files: what `src/engine/` splits by step is one file by subject. on top of those:

| path | what it holds |
| --- | --- |
| `build.rs` | turns `import/` into tables at compile time; a kit names its rows with `play(M1310, "...")` |
| `src/gear.rs` | reads the echoes, sonatas and weapons of `import/gear/` (# gear), and the base stats and talents of `import/resonators.json` (# resonators) |
| `src/site/` | what a page asks and is answered: solves, a traced fight, the catalog, the precompute |
| `src/wasm.rs` | the functions the WASM exports |
| `src/main.rs` | the command line below |
| `tests/` | team and loadout lists that hold together, and rated main stats against their own fights |

# resonators
- base stats and talents are in no kit: `import/resonators.json` has them by the resonator's id, and
  `Resonator::stats()` and `Resonator::talents()` read it. what a loadout has past them goes on its gear (the
  Waybreaker's mechsuit level is its weapon)
- a play's hits bring their damage type, one each. a cast gives none: a hit the kit writes by hand (`At::Frame`,
  `At::BehindEach`) needs a `kind`, on its bullet or on its action. an action's `kind` also stands over its plays'
- a play that deals another type in some state has its own key: name that one, not a `kind` (Camellya's Pruning)

# gear
`import/gear/` holds every 3- and 4-cost echo, every sonata and every weapon of 4 stars or more, which wuwa_extract
writes from the game's rows (its `docs/gear.md`: making the files, what each row means, what makes one special).
`src/gear.rs` embeds the files and reads an entry the first time it is used, then keeps it.

A name in `src/echoes/` or `src/weapons/` is one line:
```rust
HERON_MAINSLOT [HERON] = echo_with("Impermanence Heron", heron);        // its casts in brackets, in order
MOONLIT_CLOUDS = sonata("Moonlit Clouds");
VERDANT_SUMMIT = weapon(Rarity::Limited, "Verdant Summit");             // its tier is not in the game's data
```

- an entry has its stats, casts and buffs. a buff says what it is given `on`, `to` whom, for how many `seconds`. one
  given on an Outro only while something else is `ready` has the seconds of that too. a list of five numbers is one a
  refinement
- `"special": true`: it does something this doesn't fit. its stats, cost and frames are there and its buffs are not:
  they are written in Rust, with `echo_with`, `sonata_with` or `weapon_with`. without, using it panics with its name
- `echo_with` takes a function that edits the mainslot and its casts. it also corrects one that isn't special
- `sonata_with` and `weapon_with` take what the last piece or the weapon does as `Gear`, in place of the entry's
  buffs. the entry's name and stats are added to it
- a weapon only had at one refinement is another name: `MARCATO_R5 = only(&MARCATO[4])`

# commands
from `src_rust/`:

```
cargo build --release                            # `--profile quick` in its place while working on a kit
cargo test --release
cargo run --release -- trace builds.txt          # every moment of each fight, then its totals
cargo run --release -- bench builds.txt 20       # how long a team takes, over 20 rounds
cargo run --release -- solve requests.txt        # one JSON request a line, one answer a line
cargo run --release -- precompute <folder>       # every team's solves: `npm run precompute`
cargo rustc --release --target wasm32-unknown-unknown --lib --crate-type cdylib
```

`builds.txt` has a line `F ` per build, then a member each of
`loadout:weapon.set.mainstat.sequence.refinement.rotation.high.matrix`: the loadout's id, places in its lists, and 0 or
1 for high substats and for the matrix. what follows a `#` is a remark.

# what a page asks
one JSON request, one JSON answer, `{"error": why}` where it can't be met:

| request | answer |
| --- | --- |
| `{"catalog": true}` | every loadout with its options, every team, the costs |
| `{"team": [[loadout id, main DPS], ...], "filters": {...}, "picks": null, "listed": true}` | the solve, packed as in `shipped/solves/`. `picks` in place of null, one a member, scores that build alone |
| `{"trace": true, "team": [...], "picks": [...]}` | the fight press by press, and the ER each member wears and needs, with who filled the bar for the Liberation that asks for most |

WASM: `room(bytes)` gives the address to write the request at, `solve()` runs it and gives the answer's length,
`answer()` its address. the page provides `progress(share)` and `panicked(address, length)` in a module named `page`.

# how it is built
- one fight rates every ER tier and main stat of a build: nothing in a fight depends on them. what they have a part in
  is settled after it (`Fight::converted`, `Regen::need`), and a second fight plays only to be shown
- a stat that turns into another is data, a `Convert` on the gear, not a hook
- the order everybody takes the field in is a list worked out before the fight (`round` in `schedule.rs`): who, whether
  it is their pre-visit, and whether the rotation closes with it. `Fight::next` is who comes in after
- a hit's stats are worked out before its own hooks run, so what it applies never raises it. a buff that turns hits into
  another type says so as data (`Gear::retypes`)
- everything given to a bar is a list of `(Kind, amount)`: a cast's, a bullet's and a `Change`'s alike
- an enum that can be left out has a value for it (`Position::Any`, `Trigger::Never`, `Kind::None`), and a priority of 0
  is none. on a bullet the tag `ANY` takes its action's, `NONE` has none

# where it differs from `src/`
each is a fault of `src/` that the port does not carry:
- a high-substats build is held to its Energy need like any other. `src/solve/teamrun.ts` skips `highSubs` members in
  its guard and in its check for a rerun
- a tick inside a long wait lands on its own frame, with the buffs and stacks of that frame. `src/` runs the whole wait
  first
- an end hook reads the stacks held at the end, not those its last hit froze
- the end of a cast stays with the resonator who cast it, also when they have swapped out
- sums a hair under a whole number are rounded down only past 1e-7, so no ATK or ER point is lost to a float
- ER worn to exactly its need leaves no window open
- a resonator who hands over and comes straight back in does not wait for their own Intro's cooldown
- a team led by the only member with a `.previsit()` is refused: `src/` plays the leader's pre-visit off their own Outro.
  a team with one way to put its rotations together is checked by `playable()` like any other

# what is switched off
rules of the game that `src/` plays, written in the port too but off: each has a switch in `rules`, in `engine/mod.rs`.
a rule switched on plays as in `src/`. switching them off changed no result in the best builds of every team at S0R1 and
S6R5 (2,661) and picked no other build:

| switch | the rule |
| --- | --- |
| `STAMINA` | the stamina bar (`engine/stamina.rs`), with every cost, gain and drain a kit or `import/` has |
| `SWAP_COOLDOWN` | nobody is swapped back to within 60 frames |
| `FADE` | whoever leaves stays there 18 frames longer |

`src/` also has a wait of its own for a plain swap's input and for an Outro's Concerto. the port has neither: every press
is held until it is valid, an Outro for its bar like any other (`Wait Outro - ...` in the log), and its 10 frames of
input are part of the press it cuts.

in 4,200 random fights, `FADE` refuses one that plays without it and the others change none. a kit writes its stamina as
it always did: it does nothing until the switch is on.

# what each rule is worth
what a team's DPS moves by with one rule taken out, over the best builds of the teams on the site (752): the change one
build in a hundred exceeds, then the largest. nothing left in the port stays under 1% for all of them.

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

a traced fight names some lines another way: groups are made by one rule (`Move 1` + `Move 2` reads `Move 12`), where a
few kits in `src/` word their own.
