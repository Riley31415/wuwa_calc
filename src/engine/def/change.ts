import { applyCurrent, applyTeam, applyEnemy, revokeCurrent, revokeTeam, revokeEnemy, removeStack, removeStackTeam, removeStackEnemy } from "../hooks/stacks.js";
import { queue, queueOutro, queueQTE } from "../hooks/queue.js";
import { addGain } from "../state/gauges.js";
import type { Gain } from "../state/gauges.js";
import type { Action } from "./action.js";
import type { Buff, Trigger } from "./gear.js";

type Late<T> = T | (() => T);
const read = <T extends object>(of: Late<T>): T => (typeof of === "function" ? of() : of);
enum Holder { Self, Team, Enemy, Next, QTE }
interface Held { buff: Late<Buff>; n?: number; by: Holder }
// Bare is one's own: all of it for `takes`, one stack for `gives`.
export type Move = Late<Buff> | readonly [Late<Buff>, number] | Held;
export interface Change {
  when?: Trigger;
  takes?: readonly Move[];
  gives?: readonly Move[];
  gains?: Gain;
  plays?: readonly Late<Action>[];
}

const held = (by: Holder) => (buff: Late<Buff>, n?: number): Held => ({ buff, n, by });
export const toTeam = held(Holder.Team), toEnemy = held(Holder.Enemy), toNext = held(Holder.Next);
export const toQTE = held(Holder.QTE), fromTeam = toTeam, fromEnemy = toEnemy;

const heldOf = (m: Move): Held => (Array.isArray(m) ? { buff: m[0], n: m[1], by: Holder.Self }
  : "by" in m ? m as Held : { buff: m as Late<Buff>, by: Holder.Self });
const GIVE: Record<Holder, (buff: Buff, n: number) => void> = {
  [Holder.Self]: applyCurrent, [Holder.Team]: applyTeam, [Holder.Enemy]: applyEnemy,
  [Holder.Next]: (buff, n) => { for (let i = 0; i < n; i++) queueOutro(buff); },
  [Holder.QTE]: (buff, n) => { for (let i = 0; i < n; i++) queueQTE(buff); },
};
const never = (): never => { throw new Error("a buff on its way to the next resonator can't be taken"); };
const TAKE: Record<Holder, [all: (buff: Buff) => void, some: (buff: Buff, n: number) => void]> = {
  [Holder.Self]: [revokeCurrent, removeStack], [Holder.Team]: [revokeTeam, removeStackTeam],
  [Holder.Enemy]: [revokeEnemy, removeStackEnemy], [Holder.Next]: [never, never], [Holder.QTE]: [never, never],
};

function changer({ when, takes = [], gives = [], gains, plays = [] }: Change): () => void {
  const taken = takes.map(heldOf), given = gives.map(heldOf);
  return () => {
    if (when && !when()) return;
    for (const { buff, n, by } of taken) {
      const [all, some] = TAKE[by];
      if (n === undefined) all(read(buff));
      else some(read(buff), n);
    }
    for (const { buff, n = 1, by } of given) GIVE[by](read(buff), n);
    if (gains) addGain(gains);
    for (const action of plays) queue(read(action));
  };
}
export function changes(of: Change | readonly Change[]): () => void {
  const each = (Array.isArray(of) ? of as readonly Change[] : [of as Change]).map(changer);
  return each.length === 1 ? each[0]! : () => { for (const change of each) change(); };
}
