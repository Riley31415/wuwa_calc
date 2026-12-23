# [Phrololab](https://phrololab.com)

The source of Phrololab, a Wuthering Waves damage calculator. Each resonator's kit is modelled
action by action, every team plays its rotation on a frame clock, and a search picks each team's
best weapons, echoes and stats. The site compares those teams in a table, with a detail page per
team and a tier list.

The pages are plain TypeScript with no framework and no runtime dependencies: esbuild bundles `src/` into
`dist/site/bundle/`, and `tsc` only checks the types. The engine, kits and solver are Rust, in `src_rust/`: it solves
every team ahead of time, and runs as WASM on the account and insights pages. The main table, team, tier list and
resonators pages still run the older TypeScript engine in `src/`, which goes once they have moved to the Rust.

## Running it

```
python tools/dev.py            # compile, serve and hot-reload at http://127.0.0.1:8731/index.html (VS Code task "dev server")
npm run build                  # check the types, then bundle src/ and the pages of site/ into dist/site/
npm run wasm                   # build src_rust/ into shipped/wasm/, for the account and insights pages
npm run precompute             # test the Rust, build its WASM and solve every team, into shipped/
npm run shipped                # whether shipped/ still matches src_rust/ and import/
npm run check                  # the source rules: line length, file length, import cycles
npm run wrap                   # break the lines `check` finds too long
```

The Rust has its own commands: [rust.md](docs/rust.md) # commands.

`dev.py` also takes a port (`dev.py 9000`), `--serve-only` (no compilers) and `--detach` (run in the background).
It restarts itself in its own terminal when `dev.py` is saved or the process on its port ends.
Its logs sit beside what they are about: type errors in `dist/tsc.log`, the bundler's in `dist/esbuild.log`, and the
Rust's in `src_rust/target/cargo.log`.

The pages have to be served, not opened off disk, since browsers block module imports on `file://`.
Use `127.0.0.1` rather than `localhost`: the server binds IPv4 only, and on Windows `localhost`
tries IPv6 first and stalls on every connection.

`dev.py` also rebuilds the WASM whenever `src_rust/` or `import/` changes, with the `quick` profile: 5 to 10 seconds
from save to page, after a first build of about a minute. The solves it serves are those of the last precompute.

## Publishing

What the Rust makes is committed, in `shipped/`: `npm run precompute` runs the Rust tests, then builds the release WASM
and every team's solves there. Run it and commit `shipped/` before publishing a change to `src_rust/` or `import/`:
nothing else rebuilds them. It fails, naming the team, where one has no valid build.

At its end it writes `shipped/hashes.json`: a hash of `src_rust/` and `import/`, and one of what it made. The workflow
runs `npm run shipped` first, which stops it, and leaves the site as it was, where either no longer matches.

A push to `main` runs `.github/workflows/deploy.yml`, which compiles no Rust: it builds the pages and puts `dist/site/`
with `shipped/`, `assets/` and `vendor/` on GitHub Pages.

## Where the numbers come from

The source of truth is the game itself: its code and data, extracted by the sibling repo wuwa_extract, which also writes
`import/`. [wuwalab](https://wuwalab.com/), [iriscalcs](https://iriscalcs.moe/) and the kit text on encore.moe and nanoka.cc
are supporting sources, for cross-checks and for what the game's data can't settle yet. Where one disagrees with the game,
the game wins. How each is read: [resonators.md](docs/resonators.md) # sources.

## Layout

| path | what it holds |
| --- | --- |
| `site/` | the pages, `__BUILD__` standing for the build's stamp: the comparison table, one team, the tier list, every resonator by region, pull advice for an account, teams ranked by what an investment adds |
| `src/engine/` | the simulation: what a kit declares (`def/`), the API its hooks call (`hooks/`), the fight's state (`state/`), the clock (`play/`) and the damage math (`score/`) |
| `src/resonators/` | one file per resonator, in a folder per attribute; `teams.ts` lists every team, `timed.ts` puts `import/` on a kit's presses |
| `import/` | game data written by wuwa_extract, never by hand: one file per resonator, named by its id, the base stats and talents of all of them in `resonators.json`, and every mainslot echo, sonata and weapon in `gear/` |
| `src/weapons/` | weapons, one file per weapon type |
| `src/echoes/` | echoes and sonata sets by region, plus main-stat and substat builds |
| `src/solve/` | the build search and the DOM-free team run it scores |
| `src_rust/` | the engine, kits and solver in Rust, to replace those of `src/`; every solve and the WASM come from it |
| `src/page/` | the site: the table, detail, team and tier list pages and the UI they share |
| `tools/` | source checks, the line wrapper, the bundle stamp, banner setup and internal tools |
| `shipped/` | the WASM and the solves the site is published with, written by `npm run precompute` |
| `dist/` | the rest of what is built, none of it in git: the pages in `site/`, `dev.py`'s logs, and what the pages and scripts of `tools/` use |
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
| [rust.md](docs/rust.md) | the Rust port: commands, what a page asks of it, where it differs from `src/` | working in `src_rust/` |
| [banners.md](docs/banners.md) | static and animated banner art, and the tools that prepare it | adding or changing a resonator's art |

## License

The code is source-available under the [PolyForm Shield License 1.0.0](LICENSE.md): fork it, learn
from it and build on it, but don't use it to run a competing product, such as a copy of this site.
That license covers only the code. Wuthering Waves game content belongs to Kuro Games, and all the
art and media in `assets/` belong to their owners; none of it is licensed here. See
[LICENSE.md](LICENSE.md) for the details.
