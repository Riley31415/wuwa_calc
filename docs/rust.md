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

# found while porting
kits are ported as `src/` has them, so these stand on both sides unless they say otherwise:
- Lucielle: `Quick Draw: Flash` and `Perfect` are missing from `actions`, so the S1 shot and S4 do nothing
- Chisa: Discordance and Falltone are not in `actions`
- Baizhi: the line that grants Euphonia is parked (its field is hard to pick up), so S6, which rests on it, does nothing
- Lingyang S6 pays on every Basic hit, not only up to frames 53, 48 and 90
- Qingxiao: Mindlock is applied twice per Interfered
- Sigrika: a rotation of 14122 (`SR_ROTATION_DOUBLE`) can't be played
- Zani: `ZANI_ROTATION_SWAP` can't be played below S6 but is listed from S0
- Changli's `START_LAST` and Havoc Rover's `BA2` after a swap in are often refused
- Jiyan's two rotations are the same
- Taoqi S4 is reached only through the parked Parry; Jianxin's Special Chi Counter can't be cast
- Mortefi: the energy the Liberation costs counts as energy from hits
- Electro Rover's tune break stops time for 91 frames but lasts 90
- Phrolova: a commanded Enhanced Hecate gives no Aftersound
- empty: Lucy S5 and inherents, Suisui S4, Lily S4 and S5
- `teams.ts` lists 8 teams twice, once for each of Anna's two loadouts
- only in `src/`: `RED_SPRING` throws for a sword user who heals; Phrolova's Notes running out on a tick throws
