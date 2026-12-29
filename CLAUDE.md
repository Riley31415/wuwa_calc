Always include a description for Bash and Python commands.

@README.md

Read the doc in `docs/` for an area before working in it, and update it when what it describes changes.

# scope
- do not read TODO.md
- DO NOT stage changes, commit changes, or push changes to git
- never `git checkout --`, `git restore`, `git stash` or `git reset --hard`, not even on one file: the tree carries
  uncommitted work. read committed content with `git show HEAD:<path>`
- never start `tools/dev.py` or any other long-lived server (a Claude task dies with the session, a separate window pops
  up): if it is down, tell me to run its VS Code task. to restart a running one, end the python process on its port
- orchestrators and fable: use opus agents on medium for coding and parallelization unless directed otherwise.
- an agent's brief points to `docs/agents.md` for how to look the game up, measure a change and keep scratch, and
  says only what that doc does not
- scratch builds are deleted, not left: a cargo `--target-dir`, a copy of the engine or generated answers made outside
  the repo goes as soon as it is no longer needed, and all of them before the task ends. only patches, reports and
  scripts stay. an agent deletes its own; whoever coordinates agents puts this rule in each brief and checks it was done

# code
- never change the engine (`engine/src/engine/`, the solver, the run harness) unless I specifically
  tell you to. a kit request, a check or a search is kit-side or scratch-side work; where it seems to need an engine
  change, say so and ask. significant engine changes must be optimized and benchmarked for speed.
- avoid creating special cases unless I specifically tell you to. systems should be generalized and simple
- no cycles of value imports (`npm run check`)
- `.rs`: `rustfmt` clean, and `cargo test --profile quick` in `engine/` passes
- LF newlines, not CRLF
- no images under `tools/` or `extract/`: the site's go in `assets/`, a tool's working ones in `web/dist/`
- `extract/data/` is written by `extract/engine/`, never by hand

# documentation
- do not use memories: never write or rely on them. a lasting rule goes in this file, a lasting fact in `docs/`
- every fact lives in one place; anywhere else links to it (`docs/engine/fight.md` # timers) instead of repeating it
- docs hold what spans files: how the parts fit, what a kit's author has to know, what was measured, what was tried and
  dropped. what one file or function does is in its code and comments, not in a doc
- a new doc gets a row in the README's index
- code is self documenting: no comments, except on highly complex or confusing parts (1-2 lines). that includes file
  headers, section dividers and docstrings. better names come before a comment
- never remove a `TODO` or commented-out code that is parked on purpose (a team row, a rotation, a loadout), unless I ask
- an enum member may have a one-line description where its name does not explain it
- a script in `tools/` or `extract/` starts with what it does, its commands and what it writes: its usage is there,
  not in a doc
- a comment never only points to a doc: what is about that one file or function is said there, in the comment, and
  `docs/` does not repeat it
- what a comment used to record about a kit goes in `docs/`: its placeholder, predicted or unconfirmed numbers in
  `docs/kits.md` # gaps

# unknowns
- never infer anything, dig deeper: a value or rule filled in from what is usual, similar or likely is not an answer
- how the game behaves is never a guess or a question for me: confirm it in the game's own code and data with
  `C:/Users/Riley/Documents/python/wuwa_extract` (read its `CLAUDE.md` and README first), `python -I extract/look.py`
  before any script of your own (`docs/agents.md`). where its docs and exports don't
  answer, dig deeper: the decompiled C#, the assets, the native exe. do what the code does and name the class or asset
- where a supporting source and the game disagree, dig until the difference is explained, and never change a number to
  match one against the game
- where a kit differs from the game's code or data, fix it to match without asking: as a step of its own, with what it
  moved measured and reported
- only what is still open after that is unknown: say what was tried, and list it in `docs/kits.md` # gaps
