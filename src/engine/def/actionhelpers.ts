/** Pure helpers over an Action's frames and bullets: what a cut costs, where a timing aims. */
import type { TeamMember } from "../state/member.js";
import { bankBar } from "../state/gauges.js";
import type { Bullet } from "./actiondef.js";
import type { Action } from "./action.js";
import { Timing, INPUT_PRECISION, splitStop } from "./actiondef.js";

/** A press's frames as the clock charges them, planned at timing `t` (null: played out): `action` the frames to the
 *  frame
 *  its cut aims at, `global` the input delay after it; the next press starts at their sum. */
export function cancelCost(a: Action, t: Timing | null, n = 0): { action: number; timestop: number; global: number;
    total: number; } {
  const full = a.animFrames;
  // the whole press's frames, a cast part holding none of its bullets
  const whole = a.half === "cast" ? a.formOf ?? a : a;
  let aim = full, delay = 0;
  // a background press (an Outro, a swap, a hit beside the fight) takes none of the clock; a summon plays its
  // animation out
  if (whole.timing === Timing.Background) aim = 0;
  else if (whole.timing === Timing.Summon) aim = full;
  else if (t === Timing.Instant || t === Timing.InstaSwap) [aim, delay] = [0, INPUT_PRECISION];
  else if (t === Timing.Commit || t === Timing.Implied) [aim, delay] = [bulletTarget(whole, Timing.Commit, n),
    INPUT_PRECISION];
  else if (t === Timing.Hit) [aim, delay] = [bulletTarget(whole, Timing.Hit, n), INPUT_PRECISION];
  // never past its end: what the cut runs on past it is delay with nothing playing
  const action = Math.min(aim, full), global = aim - action + delay;
  const timestop = splitStop(a.timestopFrom, a.timestop, action, action + global).own;
  return { action, timestop, global, total: action - timestop + global };
}
export const listOf = <T>(l: T | readonly T[]): (() => readonly T[]) => Array.isArray(l) ? () => l as readonly T[]
  : () => [l as T];
export const names = (l: readonly { name: string; }[]): string => l.map((g) => g.name).join(", ");
/** Is `a` (or what it is a part or cut of) a transform echo's press (`transformFrames`)? */
export const transforms = (a: Action): boolean => {
  while (a.formOf) a = a.formOf;
  return a.transformFrames > 0;
};
/** A bullet's gain on bar `k` — energy, concerto, forte 1-5. */
export const barGain = (b: Bullet, k: number): number => (k === 0 ? b.energy : k === 1 ? b.concerto : k === 2 ? b.forte1
  : k === 3 ? b.forte2 : k === 4 ? b.forte3 : k === 5 ? b.forte4 : b.forte5);
/** The bullets `.hit(n)` / `.commit(n)` count: a hit is a bullet dealing damage (a gauge event or a heal is none),
 *  a commit any bullet's. */
const counted = (a: Action, t: Timing.Hit | Timing.Commit): readonly Bullet[] =>
  (t === Timing.Hit ? a.bullets.filter((h) => h.mv > 0) : a.bullets);
/** The frame `.hit(n)` / `.commit(n)` aims `a` at: its nth hit or commit to land, each counted in frame order, -1 the
 *  last, -2 the one before — `n` 0 the first hit, or the last commit (`cutFrame`). With none, its last commit. */
export function bulletTarget(a: Action, t: Timing.Hit | Timing.Commit, n: number): number {
  const of = counted(a, t);
  if (!of.length || (t === Timing.Commit && (n === 0 || n === -1 || n === of.length))) return a.cutFrame;
  const frames = of.map((h) => (t === Timing.Hit ? h.hitFrame : h.commitFrame)).sort((x, y) => x - y);
  return frames[n < 0 ? frames.length + n : Math.max(1, n) - 1] ?? a.cutFrame;
}
/** The frame timing `t` (`frame` for timed, `n` for a hit or commit) aims `a` at: 0, its nth hit or commit, or the
 *  frame written. */
export const timingTarget = (a: Action, t: Timing, frame: number): number =>
  t === Timing.Instant || t === Timing.InstaSwap ? 0
  : t === Timing.Timed ? frame
  : t === Timing.Hit || t === Timing.Commit ? bulletTarget(a, t, frame) : a.cutFrame;
/** The compile-time rules on `a` meaning to hand over at `t`, null where it may: a hit with no bullet, a hit or commit
 *  past its last bullet, a timed one off a whole frame. */
export function timingProblem(a: Action, t: Timing, frame = 0): string | null {
  if (t === Timing.Hit && !counted(a, t).length) return "it has no bullet to hit";
  const count = t === Timing.Hit || t === Timing.Commit ? counted(a, t).length : 0;
  if (count && frame !== 0 && (!Number.isInteger(frame) || Math.abs(frame) > count))
    return `.${t}(${frame}) names no ${t} — it has ${count}: 1 to ${count}, or -1 (the last) to -${count}`;
  if (t === Timing.Timed && (!Number.isInteger(frame) || frame < 0))
    return `a timed cut needs a whole frame, not ${frame}`;
  return null;
}

/** The frame a hold of `press` pays `next`'s bars (`paysOn()`) as its cast and bullets bank them (0 on the cast; its
 *  last bullet where never). */
export function holdPays(press: Action, owner: TeamMember, bars: readonly number[], cap: readonly number[],
  next: Action | null): number {
  if (!next || !next.validFn) return 0;
  const cast = press.castGains, reset = press.resetBars;
  const g = bars.map((v, k) => bankBar(k, v, cast[k]!, reset[k]!, cap));
  if (next.paysOn(owner, g)) return 0;
  let last = press.bullets.length ? 0 : press.animFrames;
  for (const b of [...press.bullets].sort((x, y) => x.hitFrame - y.hitFrame)) {
    for (let k = 0; k < 7; k++) g[k] = bankBar(k, g[k]!, barGain(b, k), false, cap);
    if (next.paysOn(owner, g)) return Math.min(b.hitFrame, press.animFrames);
    last = b.hitFrame;
  }
  return Math.min(last, press.animFrames);
}
