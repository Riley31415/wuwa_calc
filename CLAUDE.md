# general
- never change the engine (`src/engine/`, the solver, the run harness) unless I specifically tell you to. a kit request, a check or a search is kit-side or scratch-side work; where it seems to need an engine change, say so and ask
- avoid creating special cases unless I specifically tell you to. Systems should be generalized and simple.
- do not read TODO.md
- comments: 1-2 lines max
- read web pages as a human would; never screenshot them. If a page cannot be fetched automatically (WebFetch or a
  web-fetch agent refused, a Cloudflare check), get its data with
  `python C:/Users/Riley/Documents/python/wuwa_krillion/tools/browse.py URL [selector]`: it opens the installed Chrome
  on a hidden desktop of its own, so it never takes focus (Playwright, a kept profile), and prints the page's text;
  `#mw-content-text` gives a wiki article alone. Runs may overlap (each locks its own profile); it waits out bot
  checks and scrolls until the text stops growing. Reddit asks a human to prove itself, so it cannot be read.
  The wiki is https://wutheringwaves.wiki.gg/
- DO NOT stage changes, commit changes, or push changes to git
- use LF for newlines not CRLF
- the dev server (`tools/dev.py`, 127.0.0.1:8731) runs as the VS Code task `dev server` (`.vscode/tasks.json`, started when the folder opens); never start it, or any other long-lived server, from Claude (a Claude task dies with the session, a separate window pops up): if it is down, tell me to run the task
- `.ts` code: no line over 120 columns (an import stays on one line, however long), no file over 1000 lines, no cycle of value imports — `npm run check` tests all three, `npm run wrap` breaks long lines
- no header comment on a resonator file: what explains a buff or action goes above it

# where the rest lives
- `docs/resonators.md` — implementing a kit: reading its text, gauges and conditions, buff wording, naming, units, and sourcing/importing its numbers (wuwalab, nanoka, encore, frames, concerto): before adding, changing or re-syncing a kit or an echo; its # beta kits: frame, hit and priority assumptions for a kit with only its text
- `docs/rotations.md` — SWAPIN and Intro chains, `ResonanceMode`, `after`/`notAfter`, positions: before writing or changing a rotation
- `docs/banners.md` — static and animated banner art: sources, `tools/banners/setup.py`, coverage: before adding or changing a resonator's art
- `docs/engine.md` — fight length, a press's cast and bullets, cast/hit/end hooks, gains, stat hooks, Outro handoffs, the timers: before writing hooks, gains or stats
- `docs/transitions.md` — inputs and `Timing` kinds, priority, dashes and dodges, the swap cooldown, and cuts: timings, the watch, buffers, hold/mash and `heldInput`, swaps, the Tune Break as a cut: before setting a press's input, priority or no-swap frames, or writing timings or cuts
- `docs/echoes.md` — echo casts (summons, transforms, pseudo-transforms, chains) and echo/sonata data: before adding or changing an echo
