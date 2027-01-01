# Handoff

For a session that picks this work up with none of the earlier chat. It is temporary: fold what lasts into
[pending.md](../pending.md) and the other docs, and delete this folder when the work below is done.

## The goal

Every resonator's data is exported from the game and converted to this repo's `data/` by the data export, so the
hand-written kit files shrink to what is truly one-off, and rotations stay as written. [pending.md](../pending.md) is the
list of what is done, next and open.

## How the work is run

- The main chat coordinates; agents code. Types: `coder`, `investigator`, `reader` (user folder), `exporter`, `kit`
  (`.claude/agents/`). An agent works in a private copy (`python tools/copies.py make <task>`), hands back a report, and
  lands on the real tree only after the main chat accepts it. The main chat checks and commits one group of work per
  commit, and pushes.
- Checks by the main chat before each commit: the changed files match the report, the diff names no private repository,
  `cargo fmt --check` in `engine/`.
- A change is measured with `python tools/measure.py run` on the four states (3,588 solves); `--states all` is 16,146.
  The cpu line and `--count` are the speed checks; no separate speed race.
- Presses the generator makes from the data are counted with `python -I tools/generated.py count`, and one press's
  causes with `why <id>`.
- Results may move only where the game's own code or data shows the kit or engine was wrong; each move is reported with
  the rows that say so. Engine changes are allowed for this work when minimal and measured.
- What is correct to the game but changes how teams play goes in as a cargo feature, off by default.
- The disk: nothing above 80% active time, one heavy reader or writer at a time (the user's global rules). On the day
  this was written all agents were stopped for it; see the data export's `docs/handoff/`.

## State when this was written

Branch `llm`, head `1156a43f`, pushed, tree clean but for the files of this folder.

| work | state | where |
| --- | --- | --- |
| Kit-side joins (Lily, Hiyuki, Sigrika, Hsin, Zhezhi, then others) and four kit follow-ups | stopped mid-work | [kit-joins.md](kit-joins.md) |
| Generator causes (Lucy, Chisa) | landed in `1156a43f`; the measure was not repeated in the real tree after landing | below |
| Rows with no giver, the Rover tag, effects 127 and 128 | stopped mid-work | the data export's `docs/handoff/givers.md` |
| No hand frame overrides in `data/`; game paks read in place | running or stopped | the data export's `docs/handoff/overrides-and-paks.md` |
| Stated source in the game's own shapes | landed in `c03e2a13` | [extract/gear.md](../extract/gear.md) |

### Left by the generator work (`1156a43f`)

Presses: 1,430 whole, 425 whole but for what the kit adds, 258 not whole. Nobody has taken these:

- For the data export: a release polled in an ability's tick is missing for six Chisa skills and one of Lucy's; three
  Lingyang skills sum two rows that exclude each other; one Taoqi row has no gains; one Lucy tag has no entry; Aemeath's
  mech plunge has no landing frame.
- Generator causes still open: fields that live inside a press, plays handed on by a check, mirrored montages, Calcharo's
  shadow casts and kept chains, Zhezhi's "which montage", place among others for Aero Rover and Lynae.
- About ten kits still hand-write presses the generator now makes as begun ones, as Verina did.
- The 425 "whole but for what the kit adds" are tracked nowhere yet.

### Decisions the user has made that are not yet in a doc

- No filler options for rotations until how teams play and choose among several rotations is reworked. A re-tune
  replaces an old rotation in place.
- No hand-written frame overrides feed `data/`: what the game cannot say is written in the kit code.
- Waybreaker's kit takes whatever the export gives; its old hand-written kit is unverified.
- Aalto's Mist shots are left for last.
- A press that can never happen needs no row, but summoned and off-field actions that can be triggered keep theirs.
- A rotation that asks for a press the game would not allow stops the fight, or fails at compile time.

### Reversible choices taken while the user was away

Each followed the game's data against the kit; the user may still object: Yinlin's Raging Storm Energy removed, Hsin's
Concerto gain only on her two Liberations, Mortefi's Burning Rhapsody at the game's frame, Luuk's mid-air count, Qiuyuan's
Flowing Panacea, Lucy's SQL hit frames.

### Not run since many result-moving changes

The browser check of the WASM, `npm run precompute`, `--profile solve --test every`, the `checked` profile. The dev
server is started by the user's VS Code task, never by an agent.

### Housekeeping

Stale folders may remain in `%TEMP%/phrololab_measure`, `%TEMP%/phrololab_copies` and `%TEMP%/phrololab_generated`
(`python tools/copies.py list`, `python -I tools/generated.py clean`). A copy named in a handoff file here is still
needed.
