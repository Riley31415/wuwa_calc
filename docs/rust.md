# rust
The engine, kits, gear, solver and precompute of `src/`, ported to `src_rust/` to run as WASM. The site still runs
`src/`; only the pages (`src/page/`) have no Rust side. The game rules both follow are in the other docs: this one holds
what is only true of the port.

# layout
`src_rust/src/` mirrors `src/`: `engine/`, `resonators/`, `weapons/`, `echoes/`, `solve/`. on top of those:

| path | what it holds |
| --- | --- |
| `build.rs` | turns `import/` into tables at compile time; a kit names its rows with `play(M1310, "...")` |
| `src/site/` | what a page asks and is answered: solves, a traced fight, the catalog, the precompute |
| `src/wasm.rs` | the functions the WASM exports |
| `src/main.rs` | the command line below |
| `tests/` | team and loadout lists that hold together, and rated main stats against their own fights |

# commands
from `src_rust/`:

```
cargo build --release                            # `--profile quick` in its place while working on a kit
cargo test --release
cargo run --release -- trace builds.txt          # every moment of each fight, then its totals
cargo run --release -- bench builds.txt 20       # how long a team takes, over 20 rounds
cargo run --release -- solve requests.txt        # one JSON request a line, one answer a line
cargo run --release -- precompute <folder>       # every team's solves, as `npm run precompute` writes them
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
| `{"team": [[loadout id, main DPS], ...], "filters": {...}, "picks": null, "listed": true}` | the solve, packed as in `dist/solves/` |
| `{"trace": true, "team": [...], "picks": [...]}` | the fight press by press |

WASM: `room(bytes)` gives the address to write the request at, `solve()` runs it and gives the answer's length,
`answer()` its address. the page provides `progress(share)` and `panicked(address, length)` in a module named `page`.

# how it is built
- one fight rates every ER tier and main stat of a build: nothing in a fight depends on them. what they have a part in
  is settled after it (`Fight::converted`, `Regen::need`), and a second fight plays only to be shown
- a stat that turns into another is data, a `Convert` on the gear, not a hook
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

a traced fight names some lines another way: groups are made by one rule (`Move 1` + `Move 2` reads `Move 12`), where a
few kits in `src/` word their own.
