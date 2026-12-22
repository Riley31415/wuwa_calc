import type { TeamMember } from "../state/member.js";
import type { Action } from "../def/action.js";
import { ctx } from "../state/runtime.js";
import { Input, INPUTS } from "../def/stats.js";
import type { Position } from "../def/stats.js";

export function inputActions(member: TeamMember, input: Input): readonly Action[] {
  if (input === Input.Echo) return member.mainslot ? byPriority(member.mainslot.actions) : NO_ACTIONS;
  return member.resonator?.inputActions(input) ?? NO_ACTIONS;
}
const NO_ACTIONS: readonly Action[] = [];
const SORTED = new WeakMap<readonly Action[], readonly Action[]>();
const byPriority = (list: readonly Action[]): readonly Action[] => {
  let out = SORTED.get(list);
  if (!out) SORTED.set(list, (out = [...list].sort((a, b) => b.inputPriority - a.inputPriority)));
  return out;
};
export function pickInput(member: TeamMember, input: Input, prev?: Action | null): Action | null {
  const valid = inputActions(member, input).filter((a) => a.availableOn(member, null, prev));
  return valid.find((a) => a.ready(member)) ?? valid[0] ?? null;
}
export function swapInPress(member: TeamMember, at: Position): Action | null {
  return inputActions(member, Input.SwapIn).find((a) => validFor(member, a, Input.SwapIn, at)) ?? null;
}
function validFor(member: TeamMember, a: Action, input: Input, at?: Position | null): boolean {
  const chain = ctx.validChainFree, stand = ctx.validAnyStand, buff = ctx.validAnyBuff;
  ctx.validChainFree = input === Input.SwapIn;
  ctx.validAnyStand = ctx.validAnyBuff = false;
  try {
    return input === Input.SwapIn ? a.availableOn(member, null, null, at) : a.availableOn(member, null);
  } finally {
    ctx.validChainFree = chain;
    ctx.validAnyStand = stand;
    ctx.validAnyBuff = buff;
  }
}
export function availableActions(member: TeamMember): Action[] {
  const out: Action[] = [];
  for (const input of INPUTS) {
    for (const a of inputActions(member, input))
      if (a.ready(member) && validFor(member, a, input) && !out.includes(a)) out.push(a);
  }
  return out;
}
export function inputConflicts(member: TeamMember): { input: Input; actions: Action[]; }[] {
  const out: { input: Input; actions: Action[]; }[] = [];
  tiesAllowed = true;
  try {
    for (const input of INPUTS) {
      const valid = inputActions(member, input).filter((a) => a.ready(member) && validFor(member, a, input));
      if (valid.length > 1) out.push({ input, actions: valid });
    }
  } finally {
    tiesAllowed = false;
  }
  return out;
}
export let tiesAllowed = false;
