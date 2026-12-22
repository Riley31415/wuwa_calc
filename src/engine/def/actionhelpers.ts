import type { Bullet } from "./actiondef.js";
import type { Action } from "./action.js";
import { Timing, INPUT_PRECISION, splitStop } from "./actiondef.js";

export function cancelCost(a: Action, t: Timing | null, n = 0): { action: number; timestop: number; global: number;
    total: number; } {
  const full = a.animFrames;
  const whole = a.half === "cast" ? a.formOf ?? a : a;
  let aim = full, delay = 0;
  if (whole.timing === Timing.Background) aim = 0;
  else if (whole.timing === Timing.Summon) aim = full;
  else if (t === Timing.Instant || t === Timing.InstaSwap) [aim, delay] = [0, INPUT_PRECISION];
  else if (t === Timing.Commit || t === Timing.Implied) [aim, delay] = [bulletTarget(whole, Timing.Commit, n),
    INPUT_PRECISION];
  else if (t === Timing.Hit) [aim, delay] = [bulletTarget(whole, Timing.Hit, n), INPUT_PRECISION];
  const action = Math.min(aim, full), global = aim - action + delay;
  const timestop = splitStop(a.timestopFrom, a.timestop, action, action + global).own;
  return { action, timestop, global, total: action - timestop + global };
}
export const listOf = <T>(l: T | readonly T[]): (() => readonly T[]) => Array.isArray(l) ? () => l as readonly T[]
  : () => [l as T];
export const names = (l: readonly { name: string; }[]): string => l.map((g) => g.name).join(", ");
const counted = (a: Action, t: Timing.Hit | Timing.Commit): readonly Bullet[] =>
  (t === Timing.Hit ? a.bullets.filter((h) => h.mv > 0) : a.bullets);
export function bulletTarget(a: Action, t: Timing.Hit | Timing.Commit, n: number): number {
  const of = counted(a, t);
  if (!of.length || (t === Timing.Commit && (n === 0 || n === of.length))) return a.cutFrame;
  const frames = of.map((h) => (t === Timing.Hit ? h.hitFrame : h.commitFrame)).sort((x, y) => x - y);
  return frames[n > 0 ? n - 1 : frames.length - 1 + n] ?? a.cutFrame;
}
export function timingProblem(a: Action, t: Timing, frame = 0): string | null {
  if (t === Timing.Hit && !counted(a, t).length) return "it has no bullet to hit";
  const count = t === Timing.Hit || t === Timing.Commit ? counted(a, t).length : 0;
  if (count && (!Number.isInteger(frame) || frame > count || frame <= -count))
    return `.${t}(${frame}) names no ${t} — it has ${count}: 1 to ${count}, or 0 (the last) to -${count - 1}`;
  if (t === Timing.Timed && (!Number.isInteger(frame) || frame < 0))
    return `a timed cut needs a whole frame, not ${frame}`;
  return null;
}
