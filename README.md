# [Phrololab](https://phrololab.com)

The source of Phrololab, a Wuthering Waves damage calculator. Each resonator's kit is modelled
action by action, every team plays its rotation on a frame clock, and a search picks each team's
best weapons, echoes and stats. The site compares those teams in a table, with a detail page per
team and a tier list.

Plain TypeScript with no framework and no runtime dependencies: `tsc` compiles `src/` into
`dist/src/`, and esbuild bundles that into `dist/bundle/` for the pages.

## Running it

```
python tools/dev.py            # compile, serve and hot-reload at http://127.0.0.1:8731/index.html (VS Code task "dev server")
npm run build                  # tsc into dist/src/, then esbuild into dist/bundle/
npm run precompute             # solve every team into dist/solves/ for the published site
npm run check                  # the source rules: line length, file length, import cycles
npm run wrap                   # break the lines `check` finds too long
```

The Rust engine, from `src_rust/` (`builds.txt` has a line `F ` per build, then
`weapon.set.mainstat.sequence.refinement.rotation.high` for each member, all by their place in the loadout's lists):

```
cargo run --release -- trace builds.txt      # every moment of each fight, then its totals
cargo run --release -- bench builds.txt 20   # how long a team takes, over 20 rounds
```

`dev.py` also takes a port (`dev.py 9000`), `--serve-only` (no compilers) and `--detach` (run in the background).
It restarts itself in its own terminal when `dev.py` is saved or the process on its port ends.
Its logs go to `logs/`, which is not in git.

The pages have to be served, not opened off disk, since browsers block module imports on `file://`.
Use `127.0.0.1` rather than `localhost`: the server binds IPv4 only, and on Windows `localhost`
tries IPv6 first and stalls on every connection.

`dist/bundle/` and `dist/solves/` are committed: GitHub Pages serves the site straight off the branch, with no CI step.

## Where the numbers come from

The source of truth is the game itself: its code and data, extracted by the sibling repo wuwa_extract, which also writes
`import/`. [wuwalab](https://wuwalab.com/), [iriscalcs](https://iriscalcs.moe/) and the kit text on encore.moe and nanoka.cc
are supporting sources, for cross-checks and for what the game's data can't settle yet. Where one disagrees with the game,
the game wins. How each is read: [resonators.md](docs/resonators.md) # sources.

## Layout

| path | what it holds |
| --- | --- |
| `index.html`, `team.html`, `tierlist.html`, `resonators.html` | the pages: the comparison table, one team, the tier list, every resonator by region |
| `src/engine/` | the simulation: what a kit declares (`def/`), the API its hooks call (`hooks/`), the fight's state (`state/`), the clock (`play/`) and the damage math (`score/`) |
| `src/resonators/` | one file per resonator, in a folder per attribute; `teams.ts` lists every team, `timed.ts` puts `import/` on a kit's presses |
| `import/` | game data written by wuwa_extract, never by hand: one file per resonator, named by its id |
| `src/weapons/` | weapons, one file per weapon type |
| `src/echoes/` | echoes and sonata sets by region, plus main-stat and substat builds |
| `src/solve/` | the build search, the DOM-free team run it scores, and the offline precompute |
| `src_rust/` | the engine in Rust, to replace `src/` as WASM: so far one team's kits (Verina, Sanhua, Encore), not on the site; `build.rs` reads `import/` |
| `src/page/` | the site: the table, detail, team and tier list pages and the UI they share |
| `tools/` | source checks, the line wrapper, the bundle stamp, banner setup and internal tools |
| `dist/` | the bundled pages (`bundle/`) and the precomputed `solves/` |
| `assets/` (`fonts/`, `gifs/` inside), `vendor/` | art, fonts, gifs and the vendored Spine runtime for animated banners |

## Docs

| doc | what it covers | read before |
| --- | --- | --- |
| [resonators.md](docs/resonators.md) | implementing a kit: conditions, inputs, gauges, buff wording, naming, units, importing its numbers, kits known only from their text | adding, changing or re-syncing a kit |
| [kits.md](docs/kits.md) | where each kit's numbers come from, where the game's code and text differ, and the known gaps in kits, echoes and weapons | trusting or replacing a number |
| [rotations.md](docs/rotations.md) | writing a rotation: Intro and swap-in chains, several rotations on one loadout, what a press may follow, positions | writing or changing a rotation |
| [engine.md](docs/engine.md) | how a press plays out: fight length, casts and bullets, hooks, gains and stats, timers | writing hooks, gains or stats |
| [transitions.md](docs/transitions.md) | how a press hands over to the next: inputs, priority, blocks, dodges, the swap cooldown, cuts | setting a press's input or priority, writing timings |
| [echoes.md](docs/echoes.md) | echo casts (summons, transforms, chains) and where echo and sonata data comes from | adding or changing an echo |
| [banners.md](docs/banners.md) | static and animated banner art, and the tools that prepare it | adding or changing a resonator's art |
| [tools/explorer](tools/explorer/README.md) | the rotation optimizers | running a rotation search |

## License

The code is source-available under the [PolyForm Shield License 1.0.0](LICENSE.md): fork it, learn
from it and build on it, but don't use it to run a competing product, such as a copy of this site.
That license covers only the code. Wuthering Waves game content belongs to Kuro Games, and all the
art and media in `assets/` belong to their owners; none of it is licensed here. See
[LICENSE.md](LICENSE.md) for the details.
