# [Phrololab.com](https://phrololab.com)

The source of Phrololab, a Wuthering Waves damage calculator. Each resonator's kit is modelled
action by action, every team plays its rotation on a frame clock, and a search picks each team's
best weapons, echoes and stats. The site compares those teams in a table, with a detail page per
team and a tier list.

The pages are plain TypeScript with no framework and no runtime dependencies: esbuild bundles `web/src/`,
and `tsc` only checks the types. The engine, kits and solver are Rust, in `engine/`: it solves
every team ahead of time, and runs as WASM on the pages for whatever they ask past that.

## Running it

```
python tools/dev.py            # compile, serve and hot-reload at http://127.0.0.1:8731/index.html (VS Code task "dev server")
```

The rest runs from `web/`, the only part with Node packages (`npm install` there once):

```
npm run build                  # check the types, then build the pages into web/solved/: about 10 seconds
npm run wasm                   # build engine/ into web/solved/wasm/
npm run precompute             # all of web/solved/: test the Rust, build its WASM, solve the teams that changed, build the pages
npm run solved                 # whether web/solved/ still matches engine/, import/ and web/src/
npm run check                  # the source rules: line length, file length, import cycles
npm run wrap                   # break the lines `check` finds too long
```

The Rust has its own commands: [rust.md](docs/rust.md) # commands.

`dev.py` also takes a port (`dev.py 9000`), `--serve-only` (no compilers) and `--detach` (run in the background).
It restarts itself in its own terminal when `dev.py` is saved or the process on its port ends.
Its logs sit beside what they are about: type errors in `web/page/tsc.log`, the bundler's in
`web/page/esbuild.log`, and the Rust's in `engine/target/cargo.log`.

The pages have to be served, not opened off disk, since browsers block module imports on `file://`.
Use `127.0.0.1` rather than `localhost`: the server binds IPv4 only, and on Windows `localhost`
tries IPv6 first and stalls on every connection.

`dev.py` also rebuilds the WASM whenever `engine/` or `import/` changes, with the `quick` profile: 5 to 10 seconds
from save to page, after a first build of about a minute. The solves it serves are those of the last precompute.

## Publishing

A push to `main` runs `.github/workflows/deploy.yml`, which makes the site and puts it, with `assets/` but its `raw/`, on GitHub Pages. For a
change to `engine/` or `import/` it runs `npm run precompute`: the Rust tests, the release WASM, every team's solves and the
pages. It starts from the `engine/target/` of the last such run, which makes compiling faster, and from its solves, so that only
the teams the change can reach are solved again ([rust.md](docs/rust.md) # kept solves). Any other push takes the solves and
WASM of the last run that succeeded, and runs `npm run build` for the pages alone.
Where a test fails, or a team has no valid build (it is named in the log), the deploy stops and leaves the site as it was.

The same commands make `web/solved/` here, which the dev server takes its solves from. They write `web/solved/hashes.json`: for
the engine's part and the pages' part, a hash of the sources and one of what was made from them. `npm run solved` checks
them, and the deploy runs it before publishing.

The deploy's Rust version is `RUSTUP_TOOLCHAIN` in the workflow. The repo's Pages source has to be "GitHub Actions".

## Visits

[GoatCounter](https://phrololab.goatcounter.com) counts visits, and nothing else: the `count.js` tag ends the `<head>` of each
page in `web/src/`. Its `path` setting gives a page one row, however it is reached (`/team`, `/team.html`, any query);
a new page needs the tag with its own path. `count.js` skips local addresses, so the dev server is not counted.

## Where the numbers come from

The source of truth is the game itself: its code and data, extracted by the sibling repo wuwa_extract, which also writes
`import/`. [wuwalab](https://wuwalab.com/), [iriscalcs](https://iriscalcs.moe/) and the kit text on encore.moe and nanoka.cc
are supporting sources, for cross-checks and for what the game's data can't settle yet. Where one disagrees with the game,
the game wins. How each is read: [resonators.md](docs/resonators.md) # sources.

## Layout

| path | what it holds |
| --- | --- |
| `engine/` | the engine, kits, gear and solver, in Rust: [rust.md](docs/rust.md) # layout |
| `import/` | game data written by wuwa_extract, never by hand: every resonator's actions in `actions/`, a file each, named by its id, the numbers of their buffs in `buffs/`, what each of them is in `resonators.json` (element, weapon type, energies, stats, talents), and every mainslot echo, sonata and weapon in `gear/` |
| `web/src/` | the pages and the UI they share, each page an `.html` (`__BUILD__` standing for the build's stamp) and the `.ts` it loads: the comparison table, one team, the tier list, every resonator by region, pull advice for an account, teams ranked by what an investment adds. the last two are off the site for now: `DISABLED` in `web/build/pages.mjs` |
| `web/build/` | source checks, the line wrapper, the page stamp, and what makes and checks `web/solved/` |
| `web/solved/` | the whole published site but for `assets/`: the pages, the WASM and the solves. built and committed, never edited |
| `web/kept/` | each team's solves from the last precompute, to use again: not in git |
| `web/page/` | what the dev server builds, none of it in git: its copy of the site in `site/`, its logs, and what the pages and scripts of `tools/` use |
| `tools/` | the dev server, banner setup and internal tools |
| `assets/` | `webp/` is the art, font and gifs the site serves, `raw/` their originals, beside the vendored Spine runtime for animated banners: [assets.md](docs/assets.md) |

## Docs

| doc | what it covers | read before |
| --- | --- | --- |
| [resonators.md](docs/resonators.md) | implementing a kit: conditions, inputs, gauges, buff wording, naming, units, importing its numbers, kits known only from their text | adding, changing or re-syncing a kit |
| [kits.md](docs/kits.md) | what each kit still has by hand and why, where the game's code and text differ, and the known gaps in kits, echoes and weapons | trusting or replacing a number |
| [rotations.md](docs/rotations.md) | writing a rotation: Intro and swap-in chains, several rotations on one loadout, what a press may follow, positions | writing or changing a rotation |
| [engine.md](docs/engine.md) | how a press plays out: fight length, casts and bullets, hooks, gains and stats, timers | writing hooks, gains or stats |
| [transitions.md](docs/transitions.md) | how a press hands over to the next: inputs, priority, blocks, dodges, the swap cooldown, cuts | setting a press's input or priority, writing timings |
| [echoes.md](docs/echoes.md) | echo casts (summons, transforms, chains) and where echo and sonata data comes from | adding or changing an echo |
| [rust.md](docs/rust.md) | the Rust: layout, commands, how gear is written, what a page asks of it, which rules are off | working in `engine/` |
| [assets.md](docs/assets.md) | what is in `assets/`, what the site serves and what it is made from | adding or changing an icon, a gif or a font |
| [banners.md](docs/banners.md) | static and animated banner art, and the tools that prepare it | adding or changing a resonator's art |

## License

The code is source-available under the [PolyForm Shield License 1.0.0](LICENSE.md): fork it, learn
from it and build on it, but don't use it to run a competing product, such as a copy of this site.
That license covers only the code. Wuthering Waves game content belongs to Kuro Games, and all the
art and media in `assets/` belong to their owners; none of it is licensed here. See
[LICENSE.md](LICENSE.md) for the details.
