/** Pure helpers over an Action's frames and bullets: what a cut costs, where a timing aims. */
import type { TeamMember } from "../state/member.js";
import { bankBar } from "../state/gauges.js";
import type { Bullet } from "./actiondef.js";
import type { Action } from "./action.js";
import { Timing, INPUT_PRECISION, splitStop } from "./actiondef.js";

/** A press's frames as the clock charges them, planned at timing `t` (null: played out): `action` the frames to the
 *  frame
 *  its cut aims at, `global` the input delay after it; the next press starts at their sum. */
export function cancelCost(a: Action, t: Timing | null): { action: number; timestop: number; global: number;
    total: number; } {
  const full = a.animFrames;
  // the whole press's frames, a cast part holding none of its bullets
  const whole = a.half === "cast" ? a.formOf ?? a : a;
  let aim = full, delay = 0;
  // a background press (an Outro, a swap, a hit beside the fight) takes none of the clock; a summon, or a press on
  // no button, plays its animation out
  if (whole.timing === Timing.Background) aim = 0;
  else if (whole.timing === Timing.Summon || whole.timing === Timing.Full) aim = full;
  else if (t === Timing.Instant) [aim, delay] = [0, INPUT_PRECISION];
  else if (t === Timing.LastCommit || t === Timing.Auto) [aim, delay] = [whole.cutFrame, INPUT_PRECISION];
  else if (t === Timing.FirstHit) [aim, delay] = [whole.bullets.length
    ? Math.min(...whole.bullets.map((h) => h.hitFrame)) : whole.cutFrame, INPUT_PRECISION];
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
/** The frame timing `t` (`frame` for timed) aims `a` at: 0, its first hit, its last commit, or the frame written. */
export const timingTarget = (a: Action, t: Timing, frame: number): number => t === Timing.Instant ? 0
  : t === Timing.Timed ? frame
  : t === Timing.FirstHit && a.bullets.length ? Math.min(...a.bullets.map((h) => h.hitFrame)) : a.cutFrame;
/** The compile-time rules on `a` meaning to hand over at `t`, null where it may: a first-hit one with no bullet, a
 *  timed one off a whole frame. */
export function timingProblem(a: Action, t: Timing, frame = 0): string | null {
  if (t === Timing.FirstHit && !a.bullets.length) return "it has no bullet to hit";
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
