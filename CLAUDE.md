# general
- never change the engine (`src/engine/`, the solver, the run harness) unless I specifically tell you to. a kit request, a check or a search is kit-side or scratch-side work; where it seems to need an engine change, say so and ask
- avoid creating special cases unless I specifically tell you to. Systems should be generalized and simple.
- do not read TODO.md
- comments: 1-2 lines max
- read web pages as a human would; never screenshot them
- DO NOT stage changes, commit changes, or push changes to git
- use LF for newlines not CRLF
- `.ts` code: no line over 120 columns (an import stays on one line, however long), no file over 1000 lines, no cycle of value imports — `npm run check` tests all three, `npm run wrap` breaks long lines
- no header comment on a resonator file: what explains a buff or action goes above it

# where the rest lives
- `docs/resonators.md` — implementing a kit: reading its text, gauges and conditions, buff wording, naming, units, and sourcing/importing its numbers (wuwalab, nanoka, encore, frames, concerto): before adding, changing or re-syncing a kit or an echo
- `docs/rotations.md` — SWAPIN and Intro chains, `ResonanceMode`, `after`/`notAfter`, positions: before writing or changing a rotation
- `docs/betakit.md` — frame, hit and priority assumptions for a kit with only its text: before adding or changing one
- `docs/banners.md` — static and animated banner art: sources, `tools/banners/setup.py`, coverage: before adding or changing a resonator's art
- `docs/engine.md` — how a press plays (cuts, hold/mash and `heldInput`, priority, echo casts, hooks, timers): before writing hooks or cuts
