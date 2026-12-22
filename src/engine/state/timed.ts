import type { Result } from "../score/result.js";
import type { Action } from "../def/action.js";
import type { HeldBuff } from "./state.js";

export interface Timed { due: number; action: Action | null; slot: number; into: Result | null; by: HeldBuff | null;
  away?: boolean; apply?: () => void; frames?: number; closes?: boolean; triggered?: boolean; cut?: boolean;
  behind?: boolean; at?: number; }
export function timedEntry(
  due: number, action: Action | null, slot: number, by: HeldBuff | null, away: boolean | undefined, apply: (() => void)
    | undefined,
  frames: number | undefined, closes: boolean | undefined, triggered: boolean | undefined
): Timed {
  return { due, action, slot, into: null, by, away, apply, frames, closes, triggered, cut: undefined,
    behind: undefined, at: undefined };
}

export function dropUnspawned(timed: Timed[], row: Result | null, now: number): Timed[] {
  return timed.filter((h) => {
    if (h.into === null || h.into !== row || h.action?.half !== "hit") return true;
    const b = h.action.formOf!.bullets[h.action.hitIndex]!;
    if (h.at! - b.hitFrame + b.commitFrame <= now) return true;
    if (h.into.pending) h.into.pending--;
    return false;
  });
}
export function sortByDue<T extends { due: number; }>(list: T[]): void {
  for (let i = 1; i < list.length; i++) {
    const x = list[i]!;
    let k = i;
    while (k > 0 && list[k - 1]!.due > x.due) {
      list[k] = list[k - 1]!;
      k--;
    }
    list[k] = x;
  }
}
export function insertByDue<T extends { due: number; }>(list: T[], item: T): void {
  let k = list.length;
  list.push(item);
  while (k > 0 && list[k - 1]!.due > item.due) {
    list[k] = list[k - 1]!;
    k--;
  }
  list[k] = item;
}
