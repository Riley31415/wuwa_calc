# [Phrololab.com](https://phrololab.com)

The source of Phrololab, a Wuthering Waves damage calculator. Each resonator's kit is modelled action by action,
every team plays its rotation on a frame clock, and a search picks each team's best weapons, echoes and stats.

The engine, kits and solver are Rust: they solve every team ahead of time, and run as WASM on the pages for the rest.
The pages are plain TypeScript with no framework and no runtime dependencies.

## Layout

| path | what it holds |
| --- | --- |
| `engine/` | the engine, kits, gear and solver |
| `blood_engine/` | a trial of the Blood language: the engine's damage math ported to it, beside a Rust twin to time it against |
| `import/` | game data written by wuwa_extract, never by hand: `resonators.json`, and by resonator id their `actions/` and `buffs/`; echoes, sonatas and weapons in `gear/` |
| `web/src/` | the pages and the UI they share |
| `web/build/` | source checks, the line wrapper, and what makes and checks `web/dist/` |
| `web/kept/` | each team's solves from the last precompute, to use again: not in git |
| `web/dist/` | everything built, and the dev server's `logs/`: not in git |
| `tools/` | the dev server, banner setup and internal tools |
| `assets/` | `webp/` is what the site serves, `raw/` the originals |

## Docs

| doc | read before |
| --- | --- |
| [resonators.md](docs/resonators.md) | adding, changing or re-syncing a kit |
| [kits.md](docs/kits.md) | trusting or replacing a number: what is by hand, and the known gaps |
| [rotations.md](docs/rotations.md) | writing or changing a rotation |
| [engine.md](docs/engine.md) | writing hooks, gains, stats or timers |
| [transitions.md](docs/transitions.md) | setting a press's input or priority, writing timings |
| [echoes.md](docs/echoes.md) | adding or changing an echo |
| [rust.md](docs/rust.md) | working in `engine/` |
| [blood.md](docs/blood.md) | working in `blood_engine/`, or weighing Blood against Rust |
| [site.md](docs/site.md) | building or publishing the site, adding a page |
| [assets.md](docs/assets.md) | adding or changing an icon, a gif or a font |
| [banners.md](docs/banners.md) | adding or changing a resonator's art |

## License

Source-available under the [PolyForm Shield License 1.0.0](LICENSE.md): fork it and build on it, but don't use it to run
a competing product, such as a copy of this site. It covers only the code: game content belongs to Kuro Games, and the art
and media in `assets/` to their owners.
