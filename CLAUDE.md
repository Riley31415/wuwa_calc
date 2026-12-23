@README.md

The README above has the commands, the layout and the index of `docs/`. Read the doc listed for an area before working
in it. This file holds only the working rules.

# scope
- never change the engine (`src_rust/src/engine/`, `src/engine/`, the solver, the run harness) unless I specifically
  tell you to. a kit request, a check or a search is kit-side or scratch-side work; where it seems to need an engine
  change, say so and ask
- avoid creating special cases unless I specifically tell you to. systems should be generalized and simple
- do not read TODO.md
- DO NOT stage changes, commit changes, or push changes to git
- never `git checkout --`, `git restore`, `git stash` or `git reset --hard`, not even on one file: the tree carries
  uncommitted work. read committed content with `git show HEAD:<path>`
- no task (an agent, a batch, a benchmark) runs past 10 minutes: size it to fit, and stop one that goes over
- run `npm run precompute` only when I ask; stale solves between edits are fine. the deploy refuses a `shipped/` that
  does not match `src_rust/` and `import/`, so say when a change leaves it stale
- never start `tools/dev.py` or any other long-lived server (a Claude task dies with the session, a separate window pops
  up). it runs as the VS Code task `dev server`, started when the folder opens: if it is down, tell me to run the task. to restart
  a running one, end the python process listening on 8731: the task starts it again in its own terminal

# code
- code is self documenting: no comments, except on highly complex or confusing parts (1-2 lines). that includes file
  headers, section dividers and docstrings. better names come before a comment
- never remove a `TODO` or commented-out code that is parked on purpose (a team row, a rotation, a loadout), unless I ask
- an enum member may have a one-line description where its name does not explain it
- what a comment used to record goes in `docs/`: a kit's placeholder, predicted or unconfirmed numbers in
  `docs/kits.md` # gaps
- `.ts`: no line over 120 columns (an import stays on one line, however long), no file over 1000 lines, no cycle of
  value imports: `npm run check` tests all three, `npm run wrap` breaks long lines
- `.rs`: `rustfmt` clean, and `cargo test --profile quick` in `src_rust/` passes
- until the last pages move to the Rust, a kit is in both `src/` and `src_rust/`: a change to one goes in the other too
- LF newlines, not CRLF
- no images under `tools/`: the site's go in `assets/`, a tool's working ones in `dist/`

# sources
- the source of truth is the game's code and data, read with `C:/Users/Riley/Documents/python/wuwa_extract`. wuwalab, iris,
  and kit text (in game, encore, nanoka) are supporting sources only: never change a number to match one against the game
- where a supporting source and the game disagree, dig until the difference is explained, then keep the game's. how each
  is read: `docs/resonators.md` # sources

# unknowns
- how the game behaves is never a guess or a question for me: confirm it in the game's own code and data with
  `C:/Users/Riley/Documents/python/wuwa_extract` (read its `CLAUDE.md` and README first). where its docs and exports don't
  answer, dig deeper: the decompiled C#, the assets, the native exe. do what the code does and name the class or asset
- only what is still open after that is unknown: say what was tried, and list it in `docs/kits.md` # gaps

# docs and memory
- do not use memories: never write or rely on them. a lasting rule goes in this file, a lasting fact in `docs/`
- every fact lives in one place; anywhere else links to it (`docs/engine.md` # timers) instead of repeating it
- a new doc gets a row in the README's index

# web pages
- read web pages as a human would; never screenshot them
- where a page cannot be fetched automatically (WebFetch or a web-fetch agent refused, a Cloudflare check), run
  `python C:/Users/Riley/Documents/python/wuwa_krillion/tools/browse.py URL [selector]`: it prints the page's text from
  a hidden Chrome that never takes focus, waiting out bot checks. runs may overlap. Reddit cannot be read
- the wiki is https://wutheringwaves.wiki.gg/ (`#mw-content-text` selects the article alone)
