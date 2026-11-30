/**
 * The bars: how a gain banks (`bank`), the ER requirement's windows, and the kit-side gauge reads and writes.
 */
import type { TeamMember } from "./member.js";
import { ctx, noteBackground, noteMutation } from "./runtime.js";
import type { State } from "./state.js";

/** A bar after `delta` banks on it, the way evaluate() banks every one — energy, concerto, forte,
 *  off-tune alike. It fills past `cap` freely; a spend starts from the cap rather than the overrun
 *  (0 is no cap); a bar left below empty is short, and the next gain starts it from 0. */
export const bank = (bar: number, delta: number, cap: number): number => (delta > 0 && bar < 0 ? 0 : delta < 0 &&
  cap > 0 && bar > cap ? cap : bar) + delta;
/** `bank()` for bar `k` of a press (0 energy, 1 concerto, 2-6 forte), a forte gauge's `resetForteN`
 *  emptying it first. `cap` is the member's own, bar by bar (`Resonator.caps`). */
export const bankBar = (k: number, g: number, delta: number, reset: boolean,
  cap: readonly number[]): number => bank(reset ? 0 : g, delta, cap[k]!);
/** No gauge capped: energy, concerto, forte 1-5, as `Resonator.caps` reads. */
export const NO_CAPS: readonly number[] = [0, 0, 0, 0, 0, 0, 0];
/** ER points a build is allowed to come up short by with nothing backing them. A bar that misses
 *  by a hair misses on the worst single window of the run, and buying a whole roll — 9.2 points, a
 *  crit roll's worth of damage off the spread — to cover two of them is a trade nobody would make.
 *  Both halves of it have to move together: `evaluate.ts`'s requirement guard forgives this much,
 *  and `teamrun.ts`'s `erRollsWanted` discounts the same much off what it asks for. Forgive without
 *  discounting and the count still buys the roll; discount without forgiving and the run keeps
 *  failing on a bar the count has already declared paid for, which never converges.
 *
 *  Never a `Stat.Er`: the kits that read Energy Regen back as damage (Sigrika, Brant, Mornye) would
 *  be paid for slack the build does not actually carry. */
export const ER_TOLERANCE = 0.0;
/** Thrown by a Liberation that fires on a bar its build could never have filled, so the run can be
 *  abandoned where it stands rather than finished — caught by `runTeam`, which raises the ER tier
 *  and starts again. A marker, not an error: it carries nothing and never leaves teamrun. */
export const ER_SHORT = { erShort: true, member: "", need: 0 };
/** Gauges read as held, for a slot with no resonator. */
export const UNIT_FORTE: [number, number, number, number, number] = [1, 1, 1, 1, 1];
/** The bar `erWindow` replays at constant ER `c`: from full through every window of `w`, each
 *  closing on its spend — null where it falls below empty. */
export function erBar(w: readonly number[], max: number, c: number): number | null {
  let bar = max;
  for (let k = 0; k < w.length; k += 4) {
    bar = bank(bank(bar, w[k]! * c / 100 + w[k + 1]!, max), w[k + 2]! * c / 100 + w[k + 3]!, max);
    if (bar < -1e-9) return null;
  }
  return bar;
}
/**
 * The ER requirement (teamrun.ts's `erRollsFor`), fed one step of `slot`'s own energy at a time: `a`
 * what the constant ER scales (the hits' own at 100%; teammates' halves go straight into the open
 * window), `b` the rest (the ER buffs' share of the hits, then `flat`: flat gains, a spend). A step that may spend
 * closes a window (`TeamMember.erWindows`), and the
 * requirement is then the least constant ER at which the bar — replayed from full, through every
 * window so far the way `bank` banks it — never falls below empty: monotone in the ER, so it is
 * searched for. Any spend counts, a Liberation's or not. A member whose bar no ER could keep up
 * (nothing of their own to scale) asks nothing; one past 1000% asks that.
 */
export function erWindow(slot: TeamMember, a: number, buffed: number, flat: number): void {
  const b = buffed + flat;
  if (b >= 0) {
    slot.erA += a;
    slot.erB += b;
    slot.erHit += a;
    slot.erFlat += flat;
    return;
  }
  closeErWindow(slot, a, b, flat);
}
/** A gain made outside any press — a buff's tick, a timed `applyOn()`, a press's end — banked onto
 *  `slot`'s bars where it is made, the way `evaluate()` banks a press's flat gains: no stat runs, so
 *  none of it is scaled by ER or shared, and no row lists it. */
export function bankLoose(state: State, slot: TeamMember, gain: Gain): void {
  const cap = slot.resonator?.caps ?? NO_CAPS;
  const bars = (): number[] => [slot.shownEr >= 0 ? slot.shownEnergy : slot.energy, slot.concerto, ...slot.forte];
  const was = ctx.tracing ? bars() : null;
  const energy = gain.energy ?? 0;
  if (energy) {
    slot.energy = bank(slot.energy, energy, cap[0]!);
    if (slot.shownEr >= 0) slot.shownEnergy = bank(slot.shownEnergy, energy, cap[0]!);
    erWindow(slot, 0, 0, energy);
  }
  if (gain.concerto) slot.concerto = bank(slot.concerto, gain.concerto, cap[1]!);
  const forte = [gain.forte1, gain.forte2, gain.forte3, gain.forte4, gain.forte5];
  for (let i = 0; i < 5; i++) {
    if (forte[i]) slot.forte[i] = bank(slot.forte[i]!, forte[i]!, cap[2 + i]!);
  }
  if (gain.directOfftune) state.offtune = bank(state.offtune, gain.directOfftune, state.enemy.resonator?.maxOfftune ??
    0);
  if (!was) return;
  const moved = bars().map((v, i) => v - was[i]!);
  // inside a row of this member's (a tick landing mid-press) the row's own bars already show it: it
  // only needs its source on the row
  if (slot !== ctx.rowSlot) noteBackground(slot, moved);
  else if (moved.some((v) => v !== 0)) {
    const by = ctx.buff;
    ctx.adds.push({ source: by?.toString() ?? "", owner: (by && state.sourceOf.get(by)) ?? slot.name,
      gains: [...moved, 0, 0], onCast: false });
  }
}
/** `erWindow()`'s spending step: the window closes, and the requirement is solved again over every one. */
export function closeErWindow(slot: TeamMember, a: number, b: number, flat: number): void {
  const w = slot.erWindows;
  w.push(slot.erA, slot.erB, a, b);
  slot.erParts.push({
    hit: slot.erHit + a, flat: slot.erFlat + Math.max(0, flat), got: slot.erGot, spend: Math.max(0, -flat),
  });
  slot.erA = 0;
  slot.erB = 0;
  slot.erHit = 0;
  slot.erFlat = 0;
  slot.erGot = [];
  const max = slot.resonator?.maxEnergy ?? 0;
  const holds = (c: number): boolean => erBar(w, max, c) !== null;
  let want = 0;
  if (!holds(0)) {
    let scaled = 0;
    for (let k = 0; k < w.length; k += 4) scaled += w[k]! + w[k + 2]!;
    let lo = 0, hi = 1000;
    if (scaled <= 0) hi = 0;
    else if (holds(hi)) {
      for (let n = 0; n < 50; n++) {
        const mid = (lo + hi) / 2;
        if (holds(mid)) hi = mid;
        else lo = mid;
      }
    }
    want = hi;
  }
  if (want > slot.erWorst) slot.erWorst = want;
  slot.erWants.push(want);
  // Nothing after this point can make the bar have held, so the rest of the fight is run on a
  // build that cannot cast what its rotation lists. Bail here and let teamrun re-equip.
  if (slot.erGuard && want > slot.constEr + ER_TOLERANCE + 1e-9) {
    ER_SHORT.member = slot.name;
    ER_SHORT.need = want;
    throw ER_SHORT;
  }
}
export function maxEnergy(): number { return ctx.slot!.resonator?.maxEnergy ?? 0; }
/** The acting resonator's own forte gauges, 1-5 — plain numbers, not a Buff's stack count
 *  (Jingran's Qi is `forte1()`, his Mingfire is `forte2()`). No ceiling — a kit's own declared
 *  `forte1`/`forte2` deltas on an action can be negative when consumed, and this can run negative
 *  too (a spend the bar couldn't cover, flagged red by evaluate()) — but a gain never pays that
 *  shortfall off: the bar was empty, not in debt, so `add` of a positive amount starts from 0, the
 *  same as evaluate()'s own banking. One tiny factory rather than five hand-written copies. */
function forteGauge(i: 0 | 1 | 2 | 3 | 4) {
  return {
    get: (): number => ctx.slot!.forte[i],
    set: (value: number): number => {
      noteMutation(-1 - i, value);
      const was = ctx.slot!.forte[i]!;
      ctx.slot!.forte[i] = value;
      noteLoose(2 + i, value - was);
      return value;
    },
    add: (delta: number): number => {
      noteMutation(-1 - i, delta);
      const was = ctx.slot!.forte[i]!;
      ctx.slot!.forte[i] = Math.max(delta > 0 ? 0 : -Infinity, was) + delta;
      noteLoose(2 + i, ctx.slot!.forte[i]! - was);
      return ctx.slot!.forte[i]!;
    },
  };
}
export const { get: forte1, set: setForte1, add: addForte1 } = forteGauge(0);
export const { get: forte2, set: setForte2, add: addForte2 } = forteGauge(1);
export const { get: forte3, set: setForte3, add: addForte3 } = forteGauge(2);
export const { get: forte4, set: setForte4, add: addForte4 } = forteGauge(3);
export const { get: forte5, set: setForte5, add: addForte5 } = forteGauge(4);
/** The target's own gauges, 1-5 — the same plain numbers as a member's forte, but on the enemy
 *  (`State.enemy`) rather than whoever is acting, for a debuff that keeps a clock of its own on
 *  the target (status.ts's Electro Flare and Aero Erosion: seconds to their next tick).
 *  Never banked by evaluate() — only a kit moves them. */
function enemyGauge(i: 0 | 1 | 2 | 3 | 4) {
  return {
    get: (): number => ctx.state!.enemy.forte[i],
    set: (value: number): number => { noteMutation(-6 - i, value); return (ctx.state!.enemy.forte[i] = value); },
    add: (delta: number): number => {
      noteMutation(-6 - i, delta);
      return (ctx.state!.enemy.forte[i] = ctx.state!.enemy.forte[i] + delta);
    },
  };
}
export const { get: enemyForte1, set: setEnemyForte1, add: addEnemyForte1 } = enemyGauge(0);
export const { get: enemyForte2, set: setEnemyForte2, add: addEnemyForte2 } = enemyGauge(1);
export const { get: enemyForte3, set: setEnemyForte3, add: addEnemyForte3 } = enemyGauge(2);
export const { get: enemyForte4, set: setEnemyForte4, add: addEnemyForte4 } = enemyGauge(3);
export const { get: enemyForte5, set: setEnemyForte5, add: addEnemyForte5 } = enemyGauge(4);
/** The acting resonator's own running Concerto Energy — same "a kit clamps its own gauge's real
 *  bounds itself, by calling this directly" shape as `setForteN` above (Camellya's own Ephemeral:
 *  "requires full Concerto, consumes 70" only makes sense against a clamped-to-100 starting
 *  point, not whatever this run happens to have overshot to). Read-only everywhere else — a kit
 *  still never *adds* to this directly, same as forte; evaluate() alone banks what a press and
 *  `addGain()` bring into it. */
export function concerto(): number { return ctx.slot!.concerto; }
/** What a hook adds to the part of the press it runs on — "casting X restores N Concerto" from a
 *  cast hook, "+30 Substance when it hits" from a hit's — banked with that part's own gains. Flat:
 *  none of it is scaled by ER or shared with the team, bar `offtune`, which is built like a hit's
 *  own (Off-Tune Buildup Rate and its multiplier) and so a hit's alone; `directOfftune` lands on
 *  the bar as it is. A cast hook (updateGlobal, updateBuffs, a cast grant) or a hit's own ahead of
 *  its damage (updateDebuffs, hitGlobal, an infliction's grant) banks with that part; anywhere else
 *  (a buff's tick, afterAction) banks onto the bars as it is made, unlisted (`bankLoose()`), and
 *  builds no `offtune`. A stat hook never adds. */
export interface Gain {
  energy?: number; concerto?: number; forte1?: number; forte2?: number; forte3?: number; forte4?: number;
    forte5?: number;
  offtune?: number; directOfftune?: number;
}
const GAIN_KEYS = ["energy", "concerto", "forte1", "forte2", "forte3", "forte4", "forte5", "offtune",
  "directOfftune"] as const;
export function addGain(gain: Gain): void {
  if (ctx.inConst) throw new Error(`${ctx.buff?.name ?? "?"}: addGain() from a stat hook (${ctx.act?.name ?? "?"})`);
  if (!ctx.inCast && !ctx.inHit) {
    if (gain.offtune) throw new Error(`${ctx.buff?.name ?? "?"}: addGain({ offtune }) outside a hit — nothing runs a `
      + `stat to build it, use directOfftune (${ctx.act?.name ?? "?"})`);
    noteMutation(-11, gain.energy ?? 0);
    if (!ctx.dryRun) bankLoose(ctx.state!, ctx.slot!, gain);
    return;
  }
  if (ctx.inCast && gain.offtune) throw new Error(`${ctx.buff?.name ?? "?"}: addGain({ offtune }) from a cast `
    + `hook — a `
    + `cast runs no stat to build it, use directOfftune (${ctx.act?.name ?? "?"})`);
  // `GAIN_KEYS`' order, field by field: a keyed walk over the literal would read each key generically
  const g = ctx.gain;
  g[0] = g[0]! + (gain.energy ?? 0);
  g[1] = g[1]! + (gain.concerto ?? 0);
  g[2] = g[2]! + (gain.forte1 ?? 0);
  g[3] = g[3]! + (gain.forte2 ?? 0);
  g[4] = g[4]! + (gain.forte3 ?? 0);
  g[5] = g[5]! + (gain.forte4 ?? 0);
  g[6] = g[6]! + (gain.forte5 ?? 0);
  g[7] = g[7]! + (gain.offtune ?? 0);
  g[8] = g[8]! + (gain.directOfftune ?? 0);
  if (ctx.tracing) traceGain(gain);
}
/** `addGain()`'s trace entry, apart so an untraced call allocates no closure scope for it. */
function traceGain(gain: Gain): void {
  const gains = GAIN_KEYS.map((k) => gain[k] ?? 0);
  ctx.adds.push({ source: ctx.buff?.toString() ?? "", owner: (ctx.buff && ctx.state!.sourceOf.get(ctx.buff)) ??
    ctx.slot!.name ?? null, gains, onCast: ctx.inCast });
}
/** What hooks have added to this part of the press so far (`addGain()`). */
export function gained(key: keyof Gain): number { return ctx.gain[GAIN_KEYS.indexOf(key)]!; }
export function setConcerto(value: number): number {
  noteMutation(-10, value);
  const was = ctx.slot!.concerto;
  ctx.slot!.concerto = value;
  noteLoose(1, value - was);
  return value;
}
/** A bar (energy, concerto, forte 1-5) set or added on a member outside any row of theirs: their
 *  next row carries it (`noteBackground`). On the row's own member it is a line of that row, as
 *  `addGain()`'s is (Suoming's Rift Cleaver setting Delusion to 0). */
function noteLoose(bar: number, delta: number): void {
  if (!ctx.tracing || ctx.dryRun || !delta) return;
  // `bar` indexes `GAIN_KEYS` alike: energy, concerto, forte 1-5
  if (ctx.slot === ctx.rowSlot) return traceGain({ [GAIN_KEYS[bar]!]: delta });
  const moved = [0, 0, 0, 0, 0, 0, 0];
  moved[bar] = delta;
  noteBackground(ctx.slot!, moved);
}
