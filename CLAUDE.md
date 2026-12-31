@README.md

# Project Specific
- never `git checkout --`, `git restore`, `git stash` or `git reset --hard`, not even on one file: the tree carries
  uncommitted work. read committed content with `git show HEAD:<path>`
- never start `tools/dev.py` or any other long-lived server (a Claude task dies with the session, a separate window pops
  up): if it is down, tell me to run its VS Code task. to restart a running one, end the python process on its port
- an agent's brief says only what its definition (`.claude/agents/`) and this file do not: the goal, what is already
  ruled out, the files it is about, what to hand back
- what a change moves is measured with `python tools/solves.py`, `base` before it and `diff` after it. the top of a
  tool says its commands
- a private copy is made and removed with `python tools/copies.py`; a whole measure is `python tools/measure.py run`,
  never a script of your own that chains the tools
- a scratch build (a cargo `--target-dir`, a copy of the engine, generated answers made outside the repo) is deleted as
  soon as it is no longer needed, not only at the end
- never change the engine (`engine/src/engine/`, the solver, the run harness) unless I specifically
  tell you to. a kit request, a check or a search is kit-side or scratch-side work; where it seems to need an engine
  change, say so and ask. significant engine changes must be optimized and benchmarked for speed.
- avoid creating special cases unless I specifically tell you to. systems should be generalized and simple
- `.rs`: `rustfmt` clean; tests run in `engine/` with `cargo test --profile quick <part of a test's name>`
- no images under `tools/`: the site's go in `assets/`, a tool's working ones in `web/dist/`
- `data/` is written by the data export's `calc_export/calcdata/`, never by hand
- a lasting rule goes in this file, a lasting fact in `docs/`. every fact lives in one place; anywhere else links to it
  (`docs/engine/fight.md` # timers) instead of repeating it
- docs hold what spans files: how the parts fit, what a kit's author has to know, what was measured, what was tried and
  dropped. what one file or function does is in its code and comments, not in a doc, and a comment never only points to
  a doc
- a new doc gets a row in the README's index
- a comment is 1-2 lines, and only on highly complex or confusing parts: no file headers, section dividers or docstrings
  but those of the scripts in `tools/`. better names come before a comment. an enum member may have a
  one-line description where its name does not explain it
- never remove a `TODO` or commented-out code that is parked on purpose (a team row, a rotation, a loadout), unless I ask
- what a comment used to record about a kit goes in `docs/`: its placeholder, predicted or unconfirmed numbers in
  `docs/kits.md` # gaps
- how the game behaves is never a guess or a question for me: confirm it in the game's own code and data with
  the data export (the folder `DATA_EXPORT` names, else the one this repo sits in; read its `CLAUDE.md` and README
  first), its `calc_export/look.py` before any script of your own, on the live client unless live lacks the data. where
  its docs and exports don't answer, dig deeper: the decompiled C#, the assets, the native exe. do what the code does
- never change a number to match a supporting source against the game
- where a kit differs from the game's code or data, fix it to match without asking: as a step of its own, with what it
  moved measured and reported
- only what is still open after that is unknown: say what was tried, and list it in `docs/kits.md` # gaps
