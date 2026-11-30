# cleanup + optimization pass (Nov 29 2026) — things to check

Nothing is staged or committed. Everything below is in the working tree.

## how it was verified
Baseline = HEAD built into a scratch folder. Compared against it, after the last change:
- every team's `solveTeam()` output at the default cost: 1136 / 1136 hashes identical
- every team traced (the detail page's path) at S0, S2 and S6: 3666 / 3666 runs identical (lines, stats, held buffs,
  gauges, frames, the report's rows and columns)
- the four pages in a headless browser (table, a team page, value, tier list): same rendered text and the same HTML
  length as HEAD's bundle; no page errors
- the same gestures on both builds' table and team pages (a name menu's Hide, a sequences compare solved in the
  browser, clear, the DPR/DPS and slot headings, a search pick, every detail tab): same text after each
- `logs/shipcheck.mjs`: all 1222 teams covered in every shipped state
- `logs/smoke.py` against the dev server, minus its weapons-compare step (see "found on the way")
- `npm run check`: no line over 120, no file over 1000, no import cycle

Formatting was checked separately: the compiled JS of every file is token-for-token what it was before the
reformatting passes (comments aside).

## what changed, in short
- **layout**: `src/tuning`, `src/explorer` → `tools/`. The engine went from 8 files to 37, none over 1000 lines, in
  five folders: `def/` (what a kit declares), `hooks/` (what a kit calls from a hook; `hooks/context.ts` is the
  barrel), `state/` (the fight as it stands), `play/` (the clock), `score/` (one action's numbers). The
  page's four oversized files were split the same way (`table*`, `detail*`, `panels`/`popovers`/`charts`/`dom`,
  `model`/`solvestore`/`hash`, `display`/`report`). README's file table is rewritten to match.
- **import cycles**: the value-import graph is now acyclic. Gone with them: `ctx.bankLoose`, `ctx.waitFor`,
  `ctx.castMarker`, `DEFAULT_PRESSES.fallbacks`, the duck-typed `ActionGroup`/`TimedStep` checks in `run()`.
  `DEFAULT_PRESSES.tuneBreak` stays (tunebreak.ts is kit-side and registers itself).
- **rules**: 120 columns and 1000 lines everywhere in `.ts`; added to CLAUDE.md with `npm run check` / `npm run wrap`
  (`tools/check.mjs`, `tools/wrap.cjs`) and a ruler in `.vscode/settings.json`.
- **resonator headers**: removed from all 58 kit files.
- **engine speed**: 42% less solve time on the full roster (107.5 → 62.3 ms/team, single thread, this machine),
  results bit-identical.
- **bundle**: minified (main chunk 1.66 MB → 0.90 MB; it is parsed by the page and by each of its workers).
- **shipped solves**: packed losslessly, 26.7 MB → 7.5 MB (gzip 2.63 → 1.73 MB).

## decisions I made that you may want to reverse
1. **`context.ts` is now a barrel.** The kit API was split into `reads.ts`, `statwrite.ts`, `stacks.ts`, `queue.ts`
   and the gauge calls of `gauges.ts`; `context.ts` re-exports all of them (plus `equip`/`equipEnemy`) so a kit keeps
   one import line. Engine files import the real module. If you would rather kits import the real modules too, the
   barrel can go.
2. **Kit files now import from more engine modules** (`resonator.js`, `loadout.js`, `action.js`, `rotation.js`,
   `buffs.js`, ...) because `gear.ts` and `rotation.ts` were split. Purely mechanical.
3. **Resonator headers.** I moved only the modelling caveats (gaps, guesses, "not modelled", PREDICTED) to a 1-2 line
   comment above the action/buff/resonator they concern — 28 notes across 25 kits. Everything else in the headers
   (kit summaries, sourcing notes) is gone from the tree; it is in git history. The headers of `status.ts`,
   `unison.ts`, `tunebreak.ts` and `teams.ts` are untouched (shared modules, not kits) — say if those should go too.
4. **Engine comments were not shortened** to the 1-2 line rule; only the ones made wrong by the move were rewritten.
   There are also ~45 places where two doc comments sit back to back (the first usually an orphan from an older
   refactor, e.g. `reads.ts:14`, `member.ts:315/334/336`, `state.ts:31-34`). They predate this pass; I left them
   rather than guess which is stale.
5. **Hsin is one file again** (967 lines). To fit: every comment cut to two lines, the 25 identical placeholder
   bullets of Reign at Ease built with `Array.from`, the mode-only Flare inflicts declared once (`FLARE_1`/`FLARE_5`),
   and the checks a condition already implies dropped (a `MODE_UNISON`/`MODE_FLARE` test inside that mode's own hook
   or on a press that `holds` the mode; a second `castForte1`). Same solves, and the same 150 traced Hsin runs at
   S0/S2/S6. Left alone: the kit sets `formOf` on its two Source Intent Intros although action.ts calls that field
   engine-owned, and the commented-out rotation lines.
6. **Dead members removed**: `Action.castBars()`, `Action.blocks()`, `Action.standsOn()`, `TeamMember.total()`,
   `Result.endsLoop`, damage.ts's `Snapshot.chain`/`chainOf`, and `Action.holdPays()`'s two never-passed parameters
   (it is now `holdPays()` in `actionhelpers.ts`). Kept although nothing calls them, since they read as API:
   `.held()`, `.full()`, `.timedDash()`, `.timedJump()`, `.inFirstSlot()`, `Rotation.withDelays()`. Not touched:
   the constructor's "X is gone" guards.
7. **Formatting choices of the wrapper** (`tools/wrap.cjs`): greedy fill with a 2-space continuation; an unbraced
   `if`/`for` body goes on its own line; a one-line `{ a; b; }` that ran long gets real lines; a long template literal
   is split into two literals joined by `+` (the only non-whitespace change — 60-odd strings); a long comment line is
   refilled, which left some comments ragged (a short line mid-paragraph). Some wrapped members read a little deep
   (a continuation inside an interface or object literal sits 2 in from its siblings). The automated move also
   normalised a few things on the declarations it touched: a `;` after the last member of an inline type, no trailing
   comma in a parameter list, imports regrouped as one value line and one type line per module.
8. **`dist/solves/*.json` were rewritten in place** in the packed format (`src/solve/shipped.ts`, `"v": 2`) with
   `precompute.js repack` — no re-solve, the same solves. The loader reads both formats. `precompute` now writes the
   packed one and refuses to write a file that does not unpack to exactly what it was given.
9. **`fetch` of the shipped solves is `cache: "no-cache"`** (revalidate, 304 when unchanged) instead of `"no-store"`
   (re-download every visit). On the dev server nothing changes (it sends no-store).
10. **Minified bundle + source maps.** `dev.py` and `npm run bundle` now pass `--minify --sourcemap`; `.gitignore`
    leaves `dist/bundle/*.map` out. **The dev server that was already running still has the old flags** — restart it,
    or it will keep writing an unminified bundle on the next edit. I ran `npm run bundle` at the end so the tree's
    bundle is the minified one.
11. **`Pool.delete()` now bumps `ctx.poolVersion` for every gear** (before: only one with hooks). It only causes a
    few more roster re-captures; the watch's condition memo needs it.
12. **`logs/` harnesses I patched** (they are yours, gitignored): `tracecheck.mjs` (`buildReport` moved to
    `page/report.js`) and `shipcheck.mjs` (packed files, `solvestore.js`). `er3_detail.mjs` imports `menuStats` from
    `engine/gear.js`, which was already wrong at HEAD — it is `engine/setup.js` now.
13. **New state for the optimizations** (you prefer no new fields, so listing them): `ctx.validMemo`; on the watch
    `target`, `first`, `listedFor`/`listed`, `memo`/`key`, `read`, `given`, `tb`, `cutAhead`, `strideTo`; the methods
    `Action.met()`, `Pool.ticksIn()`, `State.ticksIn()`. And four one-line setters where a module-level `let` is now
    written from another file (`setPhaseMask`, `clearHookLog`, `clearPrimaryAvg`, `setWatching`), plus the page's
    `focusAfter`, `resetWindow`, `toggleHue`, `toggleTeamMode`, `clearColumn`.
14. **`tools/explorer/build/`** (the patched dist copy) was deleted in the move; `node tools/explorer/prepare.mjs`
    rebuilds it.

## the engine optimizations, and what they rest on
All in `src/engine/transition.ts` (+ small supports in `action.ts`, `pool.ts`, `state.ts`, `run.ts`):
- the watch no longer builds strings/closures per frame, and its timing target is worked out once
- **condition memo**: while the pools' version, the chain, the stand, concerto/forte and off-tune are unchanged, a
  press's own conditions are not evaluated again (`ctx.validMemo`, `Action.met()`)
- **read-ahead** (`readAhead()` / `quietFor()`): the watch reads the frames nothing can change on in one go and the
  clock strides to the first frame that can change, or to the cut. docs/engine.md has the rule.

**The assumption to keep in mind when writing kits:** a press's conditions, a `resolve` function and `breakFor()`
read the fight (buffs, bars, positions, cooldowns), never a timer. All 28 resolvers and `breakReady()` do today. One
that read `elapsed()`, `leftOnTeam()`, `tickInEnemy()` or a frame number would now be read once a stride instead of
once a frame.

Second pass (same day), each checked against a twin build of the same tree without it:
- **Tick stamps, fixed.** A tick's hook ran with `state.frame` still on the frame the clock's step started from, so
  a timed buff it granted directly was stamped early by the length of that step: one frame under a watched press,
  up to a whole stride under an unwatched one. `State.runTicks()` now puts the clock on the tick's own frame while it
  fires. Only a tick that grants a timed buff itself is touched (a heal window's `applyOn` was already queued at the
  right frame): 6 of 1136 solves move, all Baizhi's Rejuvenating Flow, all up, the largest +0.096%; 36 of 3666
  traced runs. **This is the one change in the whole pass that moves results.**
- **The stride now ends on the tick's frame** instead of the frame before it (it needed the fix above): identical
  on every solve and every traced run.
- **The "fast tickers" were Rebecca's**, not Baizhi/Suisui/Mornye as I wrote before — their `every` is in seconds.
  Hot Hand's regen ticked every 6 frames for the whole fight and Overlimit every 12 past its cap; both clocks now
  stand while there is nothing to do (`every: () => ... ? 0 : 6`). Identical results on all 139 Rebecca teams and
  their 417 traced runs, 10-15% less solve time on them. What is left of her cost is real work: the turret's hits.
  Tried and not kept: Hot Hand at 10 a second instead of 1 per 6 frames — also identical at the default cost,
  another ~8% on her teams (about 1% of the roster), but the bar would read in steps of 10.
- **A traced `runTeam()` does not depend on what ran before it** — I had blamed teamrun's ER caches, wrongly. The
  one thing that moved was `fieldKey`, the label tying a field's hits to its summary row: it came off a counter
  that ran for the whole process. It now counts inside each run (`collapseFields()`), so the same picks trace the
  same every time; totals, lines, ER and every other field were already identical cold or after 100 other teams.

## measured
Single thread, node 24, this machine, `solveTeam` at the default cost:
| build | ms/team (first 200 teams, interleaved) | full roster |
| --- | --- | --- |
| HEAD / after cleanup | 145-155 | 107.5 |
| + memo, no per-frame allocation | 119 | |
| + read-ahead | 97 | 67.2 |
| + read-ahead through resolvers and a full off-tune bar | 91 | 62.3 |

On those 200 teams the watch used to record 17.5M frames one clock step each; it now steps 2.8M and reads 14.7M
ahead. Of the 1.16M frames that still cannot be read ahead, 0.91M are waiting on a tick due within two frames.

## found on the way (not caused by this pass — HEAD does the same)
- **Compare Lily weapons: Static Mist cannot fill her Concerto below S3.** Every one of her 128 teams throws with
  it at S0 and S2 and runs at S3 and S6; Lullaby and Cadenza run everywhere. Lullaby pays +8 Concerto on the
  Liberation, Cadenza +8 on the Skill, S3 +10 on the Liberation; Static Mist pays none, so she stands at 93 (96.9 on
  some teams) where the others just clear 100. The throw is the watch's: `Liberation.insta()` waits for an Outro
  that never becomes available (`recordFrame()` gets `SWAP` from the input, never the Outro) and gives up at its
  horizon. docs/rotations.md says a short Outro "never filled, it warns", and `run()` still has that path
  (`outroWaits()`, "cast as it stands"), but no watched press can reach it. The solve then keeps the whole team as
  one errored row, so one weapon that cannot Outro takes the compare down with it. Not changed — three ways out, yours
  to pick: (a) kit: 7 more Concerto in her rotation, or Static Mist off her list; (b) engine: the watch lets a short
  Outro out as `run()` would play it, so the row shows red instead of throwing; (c) solver: a candidate whose run
  throws is dropped like one `shortOf()` rejects.
- `logs/menusmoke.py` and `logs/matrixsmoke.py` wait for `.c.name.res[data-resonator='...']`, which the table no
  longer renders; both time out on HEAD's bundle too.
- `team.html` logs `<link rel=preload> has an invalid href value` twice on load.

## not done / ideas
- **Cache-busting by build id, done.** `tools/stamp.mjs` hashes `index.css` and `dist/bundle/*.js` and writes the id
  into the four pages (`<html data-build>`, the stylesheet's and the entry script's `?v=`); `npm run bundle` and
  `dev.py` (after each rebuild, inside the same hot reload) both run it, and the worker's entry is loaded under the
  same id. A page that has not changed is now a 304 instead of a download. Smaller than I made it sound: the entries
  are 1-70 KB (the code is in the content-hashed chunks), so this is mostly the 112 KB stylesheet. An id left stale
  (a bundle committed from a dev server started before this change) is no worse than a bare name: Pages revalidates
  after its ten minutes either way.
- **Windowing the team page's action log: measured, not done.** Of a ~500 ms load the log costs about 27 ms to build
  and 16 ms to parse: 1.2 MB of its 2.4 MB is panels parked in `data-pop` attributes the parser only scans, and
  rows off screen are already skipped (`content-visibility`). The time is the traced run (186 ms), `buildReport`
  (35 ms) and the kits loading. Windowing would have to carry the checkbox-driven expansions, the spill blocks and
  copy for at most ~40 ms.
- `precompute` itself is unchanged apart from the packing; it gets the engine speedup for free.
- The two-listener order difference: on the table and team pages the `lastPoint` pointer/key recorders
  (`tableactions.ts`) now register before `cellpick.ts`'s touch watchers instead of after. They do not read each
  other; every other listener registers in the same order as before.

## third pass (same day)
- **`Sonata*.size`** deleted: nothing read them, and the classes stay distinct to the compiler through their private
  `echoesFn` (a wrong `EchoLoadout` overload still fails to compile).
- **Doubled doc comments: all 40 resolved.** Most were not stale but displaced — the comment of a declaration that
  had moved away from it (`available()`, `pieces()`, `runRotations()`, `pushStat()`, `runPhase()`, `variantFactors()`,
  `scoreVariants()`, `spendCooldown()`, `arrive()`, `advance()`, the `Pool` and `State` classes, ...): each is back
  above what it describes. Two on one declaration became one (Trigger, StatEntry, GainAdd, HitRecord, Combo, Blaze,
  Ghost Shroud, ...). Deleted as stale: steps.ts's old `run()` text, gauges.ts's "no multi-hit chain" note on
  ChainGroup and its second NO_CAPS line, pool.ts's copy of `constVersion`'s doc, row.ts's `effective` note ("the two
  extra slots", now six), the older of Camellya's two on Ephemeral (it described a clamp the kit no longer has).
  Compiled output is token-identical. **Still not done: shortening the engine's long comments to two lines.**
- **Imports are outside the 120-column rule** (`tools/check.mjs`, `tools/wrap.cjs`, CLAUDE.md) and the 191 wrapped
  ones are back on one line each.
- **`Timing`, the input delays (`DELAYS`, `INPUT_PRECISION`, `HOLD_BUFFER`, `setDelays`, ...) and `splitStop()`** moved
  from `def/stats.ts` to `def/actiondef.ts` (action.ts is 950 lines, so not there). Same solve hashes on 1144 teams.
