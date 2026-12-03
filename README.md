# wuwa_calc

A Wuthering Waves damage calculator. Pure TypeScript, no framework, no bundler — `tsc` compiles
everything under `src/` into `dist/`, mirrored one level deeper (`src/engine/def/gear.ts` →
`dist/src/engine/def/gear.js`).

```
python dev.py                  # compilers + server; then http://127.0.0.1:8731/index.html
npm run build                  # tsc into dist/src/, then esbuild into dist/bundle/
npm run precompute             # solve every team, write dist/solves/ for the published site
npx tsc --noEmit               # just typecheck
```

Has to be served, not opened off disk — browsers block module imports on `file://` URLs. Use
`127.0.0.1`, not `localhost`: the server binds IPv4 only, and on Windows `localhost` tries IPv6
first and stalls ~200ms on *every* connection.

| path | role |
| --- | --- |
| `src/engine/def/` | what a kit declares |
| `def/stats.ts` | the stat vocabulary (`Stat`, `Attribute`, `Type`, `Cast`, `Node`, `Scaling`, `Input`) |
| `def/gear.ts` | the `Gear` class tree a kit declares its pieces with (`Buff`, `Sequence`, the sonata sets, ...) |
| `def/resonator.ts` / `loadout.ts` | `Resonator`, `Mainslot`, `Weapon`; `Loadout` and `EchoLoadout` |
| `def/actiondef.ts` / `action.ts` | what a kit writes to declare a press, with `Timing` and the input delays, and the `Action` family: presses, groups, timings, DASH/JUMP, Intro entries, SWAP |
| `def/actionhelpers.ts` / `conditions.ts` / `dodge.ts` / `markers.ts` / `field.ts` | cut costs and timing targets; a def's conditions as one handler; the dodge lockout; the never-cast rotation markers; `ActionField` |
| `def/rotation.ts` | `Rotation`: a kit's written array compiled into its action chains, and the checks on it |
| `src/engine/hooks/` | what a kit calls from inside a hook |
| `hooks/context.ts` | the kit-facing API in one import, re-exporting `reads.ts` (the current cast/hit/member, triggers), `statwrite.ts` (`addStat`, `getStat`), `stacks.ts` (grants, spends, revokes), `queue.ts` (handoffs, follow-ups) and the gauge calls of `state/gauges.ts` |
| `hooks/buffs.ts` | buff builders kits share: `handoff()`, `coordinatedBuff()` |
| `src/engine/state/` | the fight as it stands |
| `state/runtime.ts` | `ctx`, the ambient "current" pointers and per-action scratch every hook runs against |
| `state/pool.ts` / `member.ts` / `state.ts` / `timed.ts` | a pool of held gear, a team member, the fight's state, and the clock's queue |
| `state/row.ts` | a stat row |
| `state/gauges.ts` | how a bar banks, the ER requirement's windows, the forte/concerto reads and `addGain()` |
| `state/setup.ts` | team setup: `equip()`, and a loadout's stats read cold for the menus |
| `src/engine/play/` | the clock |
| `play/fight.ts` | the scheduler that plays the rotations round the team (`runRotations`) |
| `play/run.ts` / `steps.ts` / `land.ts` / `transition.ts` / `inputs.ts` | `run()` playing one visit on the clock; its step queue; queued hits and ends; the watch that solves each cut; which press an input gives |
| `src/engine/score/` | one action's numbers |
| `score/evaluate.ts` / `phases.ts` / `variants.ts` / `result.ts` | one action through its phases; the phase runners; main-stat variant scoring; `Result` and the traced snapshot |
| `score/damage.ts` | the damage formula over a stat row |
| `src/resonators/teams.ts` | every team the comparison table runs (`ALL_TEAMS`) |
| `src/solve/solver.ts` | the filter/pick vocabulary and the build search; also the Worker entry point |
| `src/solve/teamrun.ts` | the DOM-free engine run the search scores (`runTeam`) and the lines/totals read off it |
| `src/solve/breakplan.ts` | Tune Break placement: for S0 Mornye beside a Rupture or Strain applier, how many ready presses each break waits out, searched once per team and chain levels |
| `src/solve/precompute.ts` | solves the whole roster offline into `dist/solves/`, one file per filter state, so the published site opens with no search; each key is solved once and `index.json` names the files a state needs |
| `src/solve/packing.ts` | the Value page's exact vigor-capacitated packing |
| `src/echoes/mainstats.ts` / `substats.ts` | echo main-stat builds (`mainstats()`/`mainstatOptions()`) and substat spreads (`substats()`/`chem()`) |
| `src/resonators/<attribute>/*.ts` | one folder per attribute (`aero`, `electro`, `fusion`, `glacio`, `havoc`, `spectro`): one file per resonator — actions, buffs, the Resonator itself, talents, inherent skills, sequences, rotations and loadouts (Hsin's rotations sit in `hsin_rotations.ts`) |
| `src/echoes/<region>.ts` | mainslot echoes and sonata sets, one file per region that introduced them (grouped by region, unlike the resonator folders; Black Shores' Fallacy lives in `jinzhou.ts`) |
| `src/weapons/*.ts` | signature and standard weapons, grouped by weapon type |
| `src/page/index.ts` | the table page's entry: boot, routing, the solve/run passes |
| `src/page/model.ts` / `solvestore.ts` / `hash.ts` | page state with no DOM (teams, filter maps, which rows exist); the solved-teams cache (shipped and saved); the URL hash |
| `src/page/display.ts` / `report.ts` | a traced row's values and formatting; `buildReport()`, the report the detail page renders |
| `src/page/dom.ts` / `popovers.ts` / `panels.ts` / `charts.ts` | shared DOM helpers; hover-panel markup; the loadout/DPR/summary tables and panel wiring; the distribution charts |
| `src/page/filterbar.ts` | the filter aside: option/help boxes, chips, the search bar |
| `src/page/table.ts` + `tableactions.ts` / `tablemenus.ts` / `tableview.ts` / `tableblock.ts` | the comparison page: drawing and search; filter/pin changes; context menus; the table's markup and scroll window; block selection and copy |
| `src/page/detail.ts` + `detailrows.ts` / `detailcolumns.ts` / `detailcells.ts` / `detailcopy.ts` | the detail page: tabs and tables; the action log's rows; its columns (order, drag); cell selection; block copy |
| `src/page/team.ts` | the team page (`team.html`, served at `/team#t=<team code>`): one team's rotation and loadout; a missing or unknown code goes to the table |
| `src/page/value.ts` | the Value page (`value.html`, `/value`): what each resonator is worth to the account the reader owns, packed by `src/solve/packing.ts` |
| `src/page/tierlist.ts` | the Tier List page (`tierlist.html`, `/tierlist`): each resonator's best team DPR as main DPS, sub DPS (1 vigor) and support (2 vigor) |
| `src/page/roster.ts` | what the Value and Tier List pages share: vigor, a team's figure, build, page and labels, the README-and-table shell |
| `src/page/loading.ts` / `pool.ts` | the loading overlay and solve pass, and the worker pool, shared by the pages |
| `tools/check.mjs`, `tools/wrap.cjs`, `tools/stamp.mjs` | the source rules (`npm run check`), the line wrapper (`npm run wrap`), and the build id written into the pages after each bundle |
| `tools/tuning/`, `tools/explorer/` | internal tools built with the rest, never bundled: the substat tuning simulator and the rotation explorer |

`index.html` is the page itself and loads `./dist/bundle/index.js` plus `index.css` beside it, and
`images/` (favicon, loading gifs, resonator and weapon art); `dev.py` serves the repo root, so the source tree and `dist/` are
reachable from it too.

## The engine

A `Gear` is anything equippable that can react to actions: `Buff`, `Debuff`, `Talent`,
`Inherent`, `Sequence`, `ResonanceMode`, `Weapon`, `Mainslot`, `Sonata`/`Sonata3pc`/`Sonata1pc`/`Sonata2pc`, `Action`,
and `Resonator` itself — all plain subclasses, nothing added. A `Resonator` is just a `Gear`
that also carries element/weapon type/base stats/`maxEnergy`/color.

```ts
export const THRENODIAN_LEVIATHAN = new Mainslot({
  name: "Reminiscence: Threnodian - Leviathan",
  action: ACTION_THRENODIAN_LEVIATHAN,
  stats: [[Stat.DmgBonus, 12, Attribute.Havoc], [Stat.DmgBonus, 12, Type1.Liberation]],
});
```

Most gear is declared as data and compiled into the hooks below (`gear.ts`): `stats` (flat lines;
on a `Buff` they pay while held, `perStack`, gated by `when`, `early` to pay in `updateBuffs`),
`until: "outro" | "swap" | "afterSwap"` (when a Buff is revoked), and `grants` (`{ on, buff, stacks,
to }` — a trigger from `reads.ts`'s `onCast`/`onType`/`onInflict`/`onApplied`/`either`/`both`,
the Buff to grant — the declaring Buff itself when left out, or a thunk for one declared further
down — and `to: "team" | "enemy" | "next"` for a team buff, a debuff, or an outro handoff).
Whatever the form doesn't fit stays a closure on one of these hooks, which run at different points
in `evaluate()`, for whichever Gear is actually held (locally, globally, or on the enemy) when an
action resolves. In order:

- `combatStart` — once, at `equip()` time, never mid-fight (a resonator's own base stats).
- `updateDebuffs` — what this cast *inflicts* (a Negative Status, a Shifting, the shield/heal
  markers), first of all so everything downstream can see it.
- `updateGlobal` — runs for every slot's own held gear on every action, `currentSlot` switched to
  that gear's own holder — how a self-held buff reacts to a *teammate's* action without being
  promoted to a real team-wide buff.
- `updateBuffs` — grant/revoke/queue/spend for the acting slot's own gear. Never a stat.
- `constantStats` — flat, unconditional contributions (cached per action tag word).
- `applyStats` — conditional stat contributions, `addStat(stat, value, tag?)`.
- `convertStats` / `lateConvertStats` — for a buff that reads a value some other gear's own
  `applyStats()` just produced (an HP fold, a threshold check against a running total).
  `lateConvertStats` runs a phase later again, for a conversion that would otherwise race another
  gear's `convertStats()`.
- `afterAction` — cleanup once the row is resolved.

`addStat`'s optional third argument scopes it to an attribute or damage type (`Type1`/`Type2`) —
the running totals sum both the bare and the matching scoped entries for whatever action is
resolving. `node`/`cast`/`scaling` never participate in scoping. A debuff that changes the
*enemy's* own stat (Res Reduce, Def Reduce) uses `addEnemyStat()` instead.

Grants come in one flavour per pool: `applyCurrent`/`revokeSelf` (this slot),
`applyTeam`/`revokeTeam` (team-wide), `applyEnemy`/`revokeEnemy` (on the target),
plus `addBuff(resonator, …)` to pay out onto one specific member regardless of whose turn it is.

## Actions

```ts
const Intro = chisaAction("Intro - Reverberance - Return", {
  node: Node.Intro, cast: Cast.Intro, type: Type1.Intro,
  mv: 95.43, energy: 10, concerto: 10, offtune: 6400, forte1: 20,
});
```

`mv`/`energy`/`concerto`/`offtune`/`forte1`-`forte5` are the action's own declared baseline,
banked automatically every time it resolves — a kit never mutates its own running total or
gauge directly from an action, and a forte delta goes on the action rather than through a manual
set call. A buff that needs to contribute *on top* of the declared amount (a proc, a conditional
refund) does it through `Stat.AddEnergy`/`AddConcerto`/`AddOfftune`/`AddForte1`-`5`, so the
contribution still traces back to whichever buff granted it.

`active: false` marks a cast that doesn't hold the field (an outro, an off-field follow-up), which
is what every "lost on switching out" buff keys off via `lostOnSwap()`. `resetEnergy` marks the
real button-press Liberation that spends the bar.

`queue(action)`/`queueOn(resonator, action)` splice a follow-up in directly after the current
one; `queueEvent(action)` puts an engine-level event (a Tune Break) ahead of them, unpinned;
`queueOutro(buff)` hands a buff to whoever the outro queue delivers it to next.

## Rotations

A rotation is up to three *action chains* — one per way of arriving on field — written as a
single flat array that `Rotation`'s constructor splits apart on its markers:

```ts
new Rotation([
  START_COMBAT_NON_OPENER, Skill, START_COMBAT_NON_OPENER,  // the fight's own first seconds
  OPENER, BA1, BA2,                                         // leading the team, no Intro to cast
  INTRO, Liberation, ECHO_OUTRO, OUTRO_NEXT,                 // every visit after
]);
```

The `OPENER` chain runs *through* the `INTRO` marker without casting it and carries on into the
same tail, so the body a resonator repeats is written once. `INTRO`/`ECHO_ONFIELD`/`ECHO_OUTRO`/`ECHO_CANCEL` resolve at run
time against whatever the acting slot actually has equipped; `OUTRO_NEXT`/`OUTRO_LAST` choose
which way the field is handed on. Only slot 1 can use an `OPENER`.

Every rotation must reach 100 concerto, or its outro can't fire.

## Conventions

- Forte gauges (`forte1()`-`forte5()`) have no floor or ceiling of their own — a kit clamps its
  own real bounds itself (`setForte1`…) only where the mechanic actually needs one.
- A short window (≤20s): a self buff is lost after the outro action gains stats (checked in
  `convertStats()`, after `applyStats()` has already paid out); a team buff is lost on the
  applier's own next intro. A window ≥21s is permanent uptime once granted, never revoked. A
  buff whose text says "lost on swap" is checked with `lostOnSwap()` in `updateBuffs()` instead.
- Flat, unconditional equipment stats go in `stats: [...]`; anything conditional stays in
  `applyStats`.
- ICD-gated passives ("triggers once every 0.5s") fire on every qualifying action instead —
  there's no real-time clock here.
- A live per-hit ramp that only makes sense against real-time state this engine doesn't track
  (a trigger tied to a teammate's own unspecified cast rate, a per-hit stacking buff inside an
  already-lumped multi-hit window) is left undocumented as a no-op rather than approximated —
  flagged in the file, not guessed at.
- A resonator's own file is ordered actions, then buffs/talent/inherents/sequences, then the
  `Resonator` itself, then its talent-tree bonus, then a sample rotation, then its loadout(s).
- How much of a resonance chain a build holds is set by the resonator's own `tier` (stats.ts's
  own `Tier`, turned into a level by `baseSequence()`): `Tier.Limited` (the default, a
  banner-only 5-star) is costed at S0, `Tier.Standard` (Encore, Jianxin, Verina) at S2, and
  `Tier.Free` (4-stars and the Rovers) at S6, their whole chain. For the first two that level is a baseline, not a ceiling —
  with that role's Sequences box open every level from it up to S6 gets a row of its own — so a
  kit above S0 declares its nodes as a `sequences` list of `Sequence` pieces, sliced to the level
  a row runs at.

## Adding a resonator

One file in the resonator's own region folder (`src/resonators/v<patch><region>/`). nanoka.cc is
the source of truth; cite the character page in the file header, and where a gauge isn't exposed
there, note the fallback used. Never invent a missing forte value.

Export the `Loadout` as the resonator's bare name (`LUPA`; a mode variant as `LYNAE_RUPTURE`), the
`Resonator` itself as `LUPA_RESONATOR` — a `Loadout` names the resonator, its talent, both inherents, every viable
weapon (best signature first, best standard second), the `EchoLoadout` options, the main-stat
builds, a substat spread, and the `Rotation`. Then register it in `src/resonators/teams.ts`: add it
to `LOADOUTS` (which is also how a Worker resolves a team it was handed by name) and, once it has
a team to run in, to `TEAMS`. A fully-ported resonator with no team yet is normal, not a stub.

`RESONATORS.md` tracks who is still unimplemented.
