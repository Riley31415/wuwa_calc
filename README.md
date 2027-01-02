# [Phrololab.com](https://phrololab.com)

The source of Phrololab, a Wuthering Waves damage calculator. Each resonator's kit is modelled action by action,
every team plays its rotation on a frame clock, and a search picks each team's best weapons, echoes and stats.

The engine, kits and solver are Rust: they solve every team ahead of time, and run as WASM on the pages for the rest.
The pages are plain TypeScript with no framework and no runtime dependencies.

The game's data is in the repo, so all of it builds, tests and serves from a clone. What writes that data from the game, the data export, is
not public; `docs/` names its tools and docs by their path in it (`calc_export/`, `docs/calc/`).

## Layout

| path | what it holds |
| --- | --- |
| `engine/` | the engine, kits, gear and solver |
| `data/` | game data, written by the data export and never by hand: `resonators.json`, and by resonator id their `actions/`, `buffs/`, `passives/`, `bullets/`, `inputs/`, `tags/`, `names/` and `nodes/`; echoes, sonatas and weapons in `gear/` |
| `web/src/` | the pages and the UI they share |
| `web/build/` | source checks, the line wrapper, and what makes and checks `web/dist/` |
| `web/kept/` | each team's solves from the last precompute, to use again: not in git |
| `web/dist/` | everything built, and the dev server's `logs/`: not in git |
| `tools/` | the dev server, private copies to work in (`copies.py`), a measure of a change in one call, on the teams it is asked for (`measure.py`), what a change moves in the solves (`solves.py`), what it costs in instructions (`count.py`) and in stack (`frames.py`), the kits against the presses and pieces the data makes (`generated.py`), the resonators' previews and test page (`banners/`) and internal tools |
| `assets/` | `webp/` is what the site serves, `raw/` the originals |

## Docs

| doc | read before |
| --- | --- |
| [resonators.md](docs/resonators.md) | adding, changing or re-syncing a kit |
| [kits.md](docs/kits.md) | trusting or replacing a number: what is by hand, and the known gaps |
| [rotations.md](docs/rotations.md) | writing or changing a rotation |
| [echoes.md](docs/echoes.md) | adding or changing an echo |
| [engine/overview.md](docs/engine/overview.md) | working in `engine/`: its layout, commands and tests |
| [engine/fight.md](docs/engine/fight.md) | writing hooks, gains, stats or timers; changing how a press plays, or the trace |
| [engine/transitions.md](docs/engine/transitions.md) | setting a press's input or priority, writing timings; changing blocks, cuts or swaps |
| [engine/damage.md](docs/engine/damage.md) | changing a stat, what a hit is paid, or how its damage is worked out |
| [engine/shared-fights.md](docs/engine/shared-fights.md) | adding state to `Fight`, or gear that changes how a fight goes |
| [engine/search.md](docs/engine/search.md) | changing how the best build is found, or `every` |
| [engine/data.md](docs/engine/data.md) | reading something new from `data/` |
| [engine/pages.md](docs/engine/pages.md) | changing a request, an answer, the report of a fight or the WASM's functions |
| [engine/precompute.md](docs/engine/precompute.md) | changing what is solved ahead, or what a team is solved again for |
| [engine/rules.md](docs/engine/rules.md) | switching a rule of the game on, or asking what one is worth |
| [engine/speed.md](docs/engine/speed.md) | any change meant to make the engine faster, or that could make it slower |
| [site.md](docs/site.md) | building or publishing the site, adding a page |
| [assets.md](docs/assets.md) | adding or changing an icon, a gif or a font |
| [banners.md](docs/banners.md) | adding or changing a resonator's art |
| [extract/actions.md](docs/extract/actions.md) | reading `data/actions/`, `bullets/` or `resonators.json`, or asking what of a play is left to the kit |
| [extract/inputs.md](docs/extract/inputs.md) | reading `data/inputs/` or `tags/`, or asking how the game takes a press |
| [extract/names.md](docs/extract/names.md) | reading `data/names/`, or asking what a note or a handle says |
| [extract/gear.md](docs/extract/gear.md) | reading `data/gear/`, `buffs/`, `passives/` or `nodes/` |
| [pending.md](docs/pending.md) | picking up the move to data-made kits: what is done but not merged, what is next, what is open |

## License

Source-available under the [PolyForm Shield License 1.0.0](LICENSE.md): fork it and build on it, but don't use it to run
a competing product, such as a copy of this site. It covers only the code: game content belongs to Kuro Games, and the art
and media in `assets/` to their owners.
