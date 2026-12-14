# [Phrololab](https://phrololab.com)

The source of Phrololab, a Wuthering Waves damage calculator. Each resonator's kit is modelled
action by action, every team plays its rotation on a frame clock, and a search picks each team's
best weapons, echoes and stats. The site compares those teams in a table, with a detail page per
team and a tier list.

Plain TypeScript with no framework and no runtime dependencies: `tsc` compiles `src/` into
`dist/src/`, and esbuild bundles that into `dist/bundle/` for the pages.

## Running it

```
python tools/dev.py            # compilers + server; then http://127.0.0.1:8731/index.html
npm run build                  # tsc into dist/src/, then esbuild into dist/bundle/
npm run precompute             # solve every team into dist/solves/ for the published site
npm run check                  # the source rules (line length, file length, import cycles)
```

The pages have to be served, not opened off disk, since browsers block module imports on `file://`.
Use `127.0.0.1` rather than `localhost`: the server binds IPv4 only, and on Windows `localhost`
tries IPv6 first and stalls on every connection.

## Layout

| path | what it holds |
| --- | --- |
| `index.html`, `team.html`, `tierlist.html` | the three pages: the comparison table, one team, the tier list |
| `src/engine/` | the simulation: what a kit declares (`def/`), the API its hooks call (`hooks/`), the fight's state (`state/`), the clock (`play/`) and the damage math (`score/`) |
| `src/resonators/` | one file per resonator, in a folder per attribute; `teams.ts` lists every team |
| `src/weapons/` | weapons, one file per weapon type |
| `src/echoes/` | echoes and sonata sets by region, plus main-stat and substat builds |
| `src/solve/` | the build search, the DOM-free team run it scores, and the offline precompute |
| `src/page/` | the site: the table, detail, team and tier list pages and the UI they share |
| `tools/` | source checks, the line wrapper, the bundle stamp, banner setup and internal tools |
| `dist/` | the bundled pages (`bundle/`) and the precomputed `solves/` |
| `res/` (`fonts/`, `gifs/` inside), `vendor/` | art, fonts, gifs and the vendored Spine runtime for animated banners |

## Docs

- [docs/resonators.md](docs/resonators.md) — implementing a kit: reading its text, gauges, buffs,
  naming, where its numbers come from, and the assumptions for a kit known only from its text
- [docs/rotations.md](docs/rotations.md) — writing a rotation: Intro chains, swap-ins, positions
- [docs/engine.md](docs/engine.md) — how a press plays out: fight length, casts and bullets, hooks, gains and
  stats, timers, buffs built from the game's own rows
- [docs/transitions.md](docs/transitions.md) — inputs, priority, dashes and dodges, the swap cooldown, and cuts:
  timings, the watch, buffers, holds, swaps
- [docs/echoes.md](docs/echoes.md) — echo casts (summons, transforms, chains) and echo data
- [docs/banners.md](docs/banners.md) — static and animated banner art

## License

The code is source-available under the [PolyForm Shield License 1.0.0](LICENSE.md): fork it, learn
from it and build on it, but don't use it to run a competing product, such as a copy of this site.
That license covers only the code. Wuthering Waves game content belongs to Kuro Games, and all the
art and media in `res/` belong to their owners; none of it is licensed here. See
[LICENSE.md](LICENSE.md) for the details.
