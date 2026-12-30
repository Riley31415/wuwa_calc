@README.md

# rules
- everything above `# Project Specific` is word for word the same in `../{bnb,sl,wuwa}_*/CLAUDE.md`: whoever changes a line
  there makes the same change in all of them. What holds for one repo only goes in its `# Project Specific`, which wins
  where the two differ
- main chats always include a description for Bash and Python commands
- do not read TODO.md
- never stage, commit or push to git; LF newlines, not CRLF
- no memories: never write to or rely on the auto-memory folder; anything worth keeping goes in `docs/`

# orchestrators and fable
- use opus agents on medium for coding and parallelization
- when managing several agents, watch the bash and python scratch scripts they write, and turn the patterns that recur
  into general use tools
- when agents run the same or slow tests again and again, have an agent streamline those tests
- agents clean up their own scratchpads once their entire task is complete

# documentation
- read the doc for an area (in `docs/`, or the folder's README) before working in it, and update it when what it
  describes changes
- docs hold what was found out and what follows from it: how a thing works, which asset, class or function says so, how
  to get its data, what was decided and why, what is open. Not what can be known by simply reading the code
- docs: no data tables, and no specific values from the game's data or the code that may change across versions (stats,
  ids, counts, sizes, offsets, rows of a table). Name the tool and command that exports them instead
- every tool starts with a comment or docstring: what it does, its commands, what it writes. Keep it current; usage goes
  there, not in the README
- otherwise code is self documenting: minimal or no comments except on very complex code blocks or functions

# source of truth
- game logic comes only from the game's own code and data, read fully: the decompiled code, the native client, the
  assets and config tables. Cite the class, struct or asset, nothing else
- never infer: a value or rule filled in from what is usual, similar or likely is not an answer. Dig deeper: decode,
  decompile or disassemble
- before calling anything unreadable or "server-side", say what was tried and what stopped it, and try another route (the
  calling code, an open source tool, the assets)
- when sources conflict (game data, kit text, other sites), dig until it is explained: decode rows, trace the code,
  compare similar cases
- values of our own, for what the game's files do not hold, are kept in the one place made for them and nowhere else
- game installs, clients and raw game files are read-only: look freely, but open or copy them only through the repo's own
  tools; never edit, mount or export in place. Every agent brief states this
- patches to a client change as little as possible and take the simplest route

# code
- general before specific: extend what covers every case rather than a one-off, or say why not
- before building new tooling, check whether an open source tool exists, and decide whether to integrate it or build our
  own after it
- new scripts go in the folder for their purpose. What a tool can easily make again stays out of git; what took long runs
  or work by hand is tracked
- run only the tests of the part that changed, as you work; no full run at the end
- a server started for a test never opens a window: run it in the background with its output in a file (`CREATE_NO_WINDOW`;
  not `DETACHED_PROCESS`, which gives its children windows)
- always optimize intense compute, in the browser too: use the GPU when possible (and check that its usage is high),
  vectorize, hash incrementally, run in parallel; review the code and profile a small trial slice before any large run
- an intensive task gets at most half the cores still free (the first 8 of 16, the next beside it 4, and so on)
- if a task runs longer than expected, find out why, cancel, and restart if necessary
- rust where possible for latency dependent and heavy CPU compute tasks (not tool scripts); rust wasm may be used in the
  browser
- a rust rebuild after a small change takes seconds: keep builds incremental, `lto = "off"` and many codegen units; if one
  takes a minute, find out why. Do not optimize a build further unless the program or its tests run too slow
- reuse one rust target folder for a task, never a fresh one for each build, and delete it at the end

# Project Specific
- never `git checkout --`, `git restore`, `git stash` or `git reset --hard`, not even on one file: the tree carries
  uncommitted work. read committed content with `git show HEAD:<path>`
- never start `tools/dev.py` or any other long-lived server (a Claude task dies with the session, a separate window pops
  up): if it is down, tell me to run its VS Code task. to restart a running one, end the python process on its port
- an agent's brief points to `docs/agents.md` for how to look the game up, measure a change and keep scratch, and
  says only what that doc does not
- a scratch build (a cargo `--target-dir`, a copy of the engine, generated answers made outside the repo) is deleted as
  soon as it is no longer needed, not only at the end
- never change the engine (`engine/src/engine/`, the solver, the run harness) unless I specifically
  tell you to. a kit request, a check or a search is kit-side or scratch-side work; where it seems to need an engine
  change, say so and ask. significant engine changes must be optimized and benchmarked for speed.
- avoid creating special cases unless I specifically tell you to. systems should be generalized and simple
- no cycles of value imports (`npm run check`)
- `.rs`: `rustfmt` clean; tests run in `engine/` with `cargo test --profile quick <part of a test's name>`
- no images under `tools/` or `extract/`: the site's go in `assets/`, a tool's working ones in `web/dist/`
- `extract/data/` is written by `extract/engine/`, never by hand
- a lasting rule goes in this file, a lasting fact in `docs/`. every fact lives in one place; anywhere else links to it
  (`docs/engine/fight.md` # timers) instead of repeating it
- docs hold what spans files: how the parts fit, what a kit's author has to know, what was measured, what was tried and
  dropped. what one file or function does is in its code and comments, not in a doc, and a comment never only points to
  a doc
- a new doc gets a row in the README's index
- a comment is 1-2 lines, and only on highly complex or confusing parts: no file headers, section dividers or docstrings
  but those of the scripts in `tools/` and `extract/`. better names come before a comment. an enum member may have a
  one-line description where its name does not explain it
- never remove a `TODO` or commented-out code that is parked on purpose (a team row, a rotation, a loadout), unless I ask
- what a comment used to record about a kit goes in `docs/`: its placeholder, predicted or unconfirmed numbers in
  `docs/kits.md` # gaps
- how the game behaves is never a guess or a question for me: confirm it in the game's own code and data with
  `C:/Users/Riley/Documents/python/wuwa_extract` (read its `CLAUDE.md` and README first), `python -I extract/look.py`
  before any script of your own (`docs/agents.md`). where its docs and exports don't answer, dig deeper: the decompiled
  C#, the assets, the native exe. do what the code does
- never change a number to match a supporting source against the game
- where a kit differs from the game's code or data, fix it to match without asking: as a step of its own, with what it
  moved measured and reported
- only what is still open after that is unknown: say what was tried, and list it in `docs/kits.md` # gaps
