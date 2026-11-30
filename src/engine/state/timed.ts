/** The clock's queue of timed entries (`State.timed`), kept sorted by due frame. */
import type { Result } from "../score/result.js";
import type { Action } from "../def/action.js";
import type { HeldBuff } from "./state.js";

/** One entry on the fight's clock (`State.timed`): a queued hit, a press's end, or a function.
 *  `cut`: on a press's end, whether its watch cut it short or it left on a swap — what `pressCut()` reads there. */
export interface Timed { due: number; action: Action | null; slot: number; into: Result | null; by: HeldBuff | null;
  away?: boolean; apply?: () => void; frames?: number; closes?: boolean; triggered?: boolean; cut?: boolean;
  watched?: boolean; behind?: boolean; at?: number; }
/** A clock entry with every field set, in one order — the queue's readers then see one shape. */
export function timedEntry(
  due: number, action: Action | null, slot: number, by: HeldBuff | null, away: boolean | undefined, apply: (() => void)
    | undefined,
  frames: number | undefined, closes: boolean | undefined, triggered: boolean | undefined
): Timed {
  return { due, action, slot, into: null, by, away, apply, frames, closes, triggered, cut: undefined,
    watched: undefined, behind: undefined, at: undefined };
}
/** `list` sorted by `due`, ties kept in order — the order a stable `sort()` leaves, without its call. */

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
/** `item` into `list` (sorted by `due`) behind every entry due no later — a push and a stable sort. */
export function insertByDue<T extends { due: number; }>(list: T[], item: T): void {
  let k = list.length;
  list.push(item);
  while (k > 0 && list[k - 1]!.due > item.due) {
    list[k] = list[k - 1]!;
    k--;
  }
  list[k] = item;
}
