import type { TeamMember } from "../state/member.js";
import type { Action } from "../def/action.js";
import { ctx } from "../state/runtime.js";
import { Input } from "../def/stats.js";
import type { Contest, Position } from "../def/stats.js";

export function inputActions(member: TeamMember, contest: Contest): readonly Action[] {
  if (contest === Input.Echo) return member.mainslot ? byPriority(member.mainslot.actions) : NO_ACTIONS;
  return member.resonator?.inputActions(contest) ?? NO_ACTIONS;
}
const NO_ACTIONS: readonly Action[] = [];
const SORTED = new WeakMap<readonly Action[], readonly Action[]>();
const byPriority = (list: readonly Action[]): readonly Action[] => {
  let out = SORTED.get(list);
  if (!out) SORTED.set(list, (out = [...list].sort((a, b) => b.inputPriority - a.inputPriority)));
  return out;
};
export function pickInput(member: TeamMember, contest: Contest, prev?: Action | null): Action | null {
  const valid = inputActions(member, contest).filter((a) => a.availableOn(member, null, prev));
  return valid.find((a) => a.ready(member)) ?? valid[0] ?? null;
}
export function swapInPress(member: TeamMember, at: Position): Action | null {
  const chain = ctx.validChainFree, stand = ctx.validAnyStand, buff = ctx.validAnyBuff;
  ctx.validChainFree = true;
  ctx.validAnyStand = ctx.validAnyBuff = false;
  try {
    return inputActions(member, Input.SwapIn).find((a) => a.availableOn(member, null, null, at)) ?? null;
  } finally {
    ctx.validChainFree = chain;
    ctx.validAnyStand = stand;
    ctx.validAnyBuff = buff;
  }
}
