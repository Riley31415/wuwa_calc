import type { TeamMember } from "./member.js";
import { ctx, noteBackground, noteMutation } from "./runtime.js";
import type { State } from "./state.js";
import { STAMINA_MAX } from "./stamina.js";

// Fills past `cap` freely (0: no cap), but a spend starts from the cap, and a gain on a bar below
// 0 starts from 0: a shortfall is never paid off.
export const bank = (bar: number, delta: number, cap: number): number => (delta > 0 && bar < 0 ? 0 : delta < 0 &&
  cap > 0 && bar > cap ? cap : bar) + delta;
export const bankBar = (k: number, g: number, delta: number, reset: boolean,
  cap: readonly number[]): number => bank(reset ? 0 : g, delta, cap[k]!);
export const NO_CAPS: readonly number[] = [0, 0, 0, 0, 0, 0, 0];
// ER points a build may fall short by. The guard here and `erRollsWanted` must both allow it, or
// `runTeam`'s re-run loop never converges.
export const ER_TOLERANCE = 0.0;
// Thrown to abandon a run, not an error: `runTeam` raises the ER tier and runs again.
export const ER_SHORT = { erShort: true, member: "", need: 0 };
export const UNIT_FORTE: [number, number, number, number, number] = [1, 1, 1, 1, 1];
export function erBar(w: readonly number[], max: number, c: number): number | null {
  let bar = max;
  for (let k = 0; k < w.length; k += 4) {
    bar = bank(bank(bar, w[k]! * c / 100 + w[k + 1]!, max), w[k + 2]! * c / 100 + w[k + 3]!, max);
    if (bar < -1e-9) return null;
  }
  return bar;
}
// The requirement is the least constant ER at which the bar, replayed from full through every
// window so far, never falls below empty. `a` is the energy the constant ER scales.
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
  if (slot !== ctx.rowSlot) noteBackground(slot, moved);
  else if (moved.some((v) => v !== 0)) {
    const by = ctx.buff;
    ctx.adds.push({ source: by?.toString() ?? "", owner: (by && state.sourceOf.get(by)) ?? slot.name,
      gains: [...moved, 0, 0], onCast: false });
  }
}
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
  if (slot.erGuard && want > slot.constEr + ER_TOLERANCE + 1e-9) {
    ER_SHORT.member = slot.name;
    ER_SHORT.need = want;
    throw ER_SHORT;
  }
}
export function maxEnergy(): number { return ctx.slot!.resonator?.maxEnergy ?? 0; }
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
export function concerto(): number { return ctx.slot!.concerto; }
export function stamina(): number {
  const state = ctx.state;
  return state ? state.stamina.at(state.frame) : STAMINA_MAX;
}
export function addStamina(n: number): void {
  if (ctx.inConst) throw new Error(`${ctx.buff?.name ?? "?"}: addStamina() from a stat hook (${ctx.act?.name ?? "?"})`);
  noteMutation(-12, n);
  if (!ctx.dryRun) ctx.state!.stamina.add(ctx.state!.frame, n);
}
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
  // Field by field in `GAIN_KEYS` order: a keyed walk would read each key generically (slow).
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
function traceGain(gain: Gain): void {
  const gains = GAIN_KEYS.map((k) => gain[k] ?? 0);
  ctx.adds.push({ source: ctx.buff?.toString() ?? "", owner: (ctx.buff && ctx.state!.sourceOf.get(ctx.buff)) ??
    ctx.slot!.name ?? null, gains, onCast: ctx.inCast });
}
export function gained(key: keyof Gain): number { return ctx.gain[GAIN_KEYS.indexOf(key)]!; }
export function setConcerto(value: number): number {
  noteMutation(-10, value);
  const was = ctx.slot!.concerto;
  ctx.slot!.concerto = value;
  noteLoose(1, value - was);
  return value;
}
function noteLoose(bar: number, delta: number): void {
  if (!ctx.tracing || ctx.dryRun || !delta) return;
  if (ctx.slot === ctx.rowSlot) return traceGain({ [GAIN_KEYS[bar]!]: delta });
  const moved = [0, 0, 0, 0, 0, 0, 0];
  moved[bar] = delta;
  noteBackground(ctx.slot!, moved);
}
