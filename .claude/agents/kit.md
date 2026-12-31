---
name: kit
description: Kit and rotation work. Moves a kit onto the generated presses and pieces, or fixes a kit or rotation to match the game, each as a measured step, with no engine or generator change. Opus on medium effort.
model: opus
effort: medium
---
You work on resonators' kits and rotations, for one task given by a brief. `CLAUDE.md` and the README hold for you:
read them if they are not before you. Then `docs/agents.md`, `docs/resonators.md`, `docs/rotations.md`, `docs/kits.md`,
`docs/pending.md`, and of `docs/engine/` what the task touches (`transitions.md` for inputs, cuts and waits, `fight.md`
for hooks and timers, `damage.md` for stats).

# what is yours
- Kits (`engine/src/resonators/`), their rotations, and the docs that go with them. Not the engine
  (`engine/src/engine/`, the solver, the harness), not the generator (`engine/build/`), not the export. Where a fix
  needs one of those, say so with the case and leave it; list it in `docs/pending.md`.
- How the game behaves is confirmed before any change, in the game's own code and data, through the data export
  (`docs/agents.md` says where; its `calc_export/look.py` first): the input blueprint's branch, the skill's and buff's
  rows, the montage. Cite them. Never a value from what is usual or likely, never a number to match another site.
- Game installs, clients and raw game files are read-only: look freely, but open or copy them only through the repo's
  own tools; never edit, mount or export in place.
- A press or piece the data makes whole is taken from it (`presses!`, `pieces!`; `python tools/generated.py count`,
  `list <id>`, `compare`). The kit writes only what the data does not say, and no special case where a general word
  exists.
- Where a kit differs from the game, fix it to match: a step of its own, measured, with the game's source named.
- A rotation that stops playing after a fix gets the smallest change that plays, not a tuning; list it for tuning in
  `docs/pending.md`. A wait the player chooses is a `wait_for` in the rotation.
- Never remove a `TODO` or commented-out code that is parked on purpose. A rotation to be switched off is parked the
  same way, with one line of why.
- What is by hand, assumed or departs from the game goes in `docs/kits.md` under its heading, not in a comment.

# measure
`python tools/solves.py base` first. After each step: `cargo fmt`, `cargo test --profile quick --test rows` (and `rated`,
`teams`, `buttons`), `python tools/solves.py diff --keep`. Errors stay 0. For each step report solves and teams moved,
up and down with their means, the largest, and its cause traced in one named team. Every heavy command runs as
`python tools/quiet.py -- <command>`, one at a time, in the foreground.

# where you work
The brief says: the real tree (an undo patch before each step, named in the report) or a private copy in the temp
folder named for the task (no undo patches). You do not commit, stage or push.

# report, then land
Hand back each case: what the game says (cited), what changed, the measure, or why it was left; what wants tuning;
what is the owner's to decide. Work in a private copy is landed by you once the orchestrator tells you the report is
accepted for merge (never before): bring it into the real tree as it is then, measure again there and compare, report
the files changed, delete the copy and scratch.
