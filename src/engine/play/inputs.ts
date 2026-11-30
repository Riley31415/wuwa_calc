/** Which press an input gives a member now: their kit's own by `inputPriority`, then the defaults. */
import type { TeamMember } from "../state/member.js";
import type { Action } from "../def/action.js";
import { ctx } from "../state/runtime.js";
import { Input, INPUTS } from "../def/stats.js";
import type { Position } from "../def/stats.js";

/** The presses `member` can make on `input`, highest `inputPriority` first: their kit's own and the defaults
 *  (`Resonator.inputActions()`); an echo's off the mainslot. */
export function inputActions(member: TeamMember, input: Input): readonly Action[] {
  if (input === Input.Echo) return member.mainslot ? byPriority(member.mainslot.actions) : NO_ACTIONS;
  return member.resonator?.inputActions(input) ?? NO_ACTIONS;
}
const NO_ACTIONS: readonly Action[] = [];
const SORTED = new WeakMap<readonly Action[], readonly Action[]>();
/** `list` highest `inputPriority` first (stable), made once per list. */
const byPriority = (list: readonly Action[]): readonly Action[] => {
  let out = SORTED.get(list);
  if (!out) SORTED.set(list, (out = [...list].sort((a, b) => b.inputPriority - a.inputPriority)));
  return out;
};
/** The press `member` makes on `input` following `prev` (undefined: their own last press): the highest valid
 *  one with a charge ready, else the first valid one waiting on its cooldown (which the engine waits out) —
 *  null where none is valid. */
export function pickInput(member: TeamMember, input: Input, prev?: Action | null): Action | null {
  const valid = inputActions(member, input).filter((a) => a.availableOn(member, null, prev));
  return valid.find((a) => a.ready(member)) ?? valid[0] ?? null;
}
/** The press `member` opens on arriving with no Intro, standing `at`: their highest valid `Input.SwapIn`
 *  press, its chain waived — null where none is. */
export function swapInPress(member: TeamMember, at: Position): Action | null {
  return inputActions(member, Input.SwapIn).find((a) => validFor(member, a, Input.SwapIn, at)) ?? null;
}
/** Is `a` valid for `member` on `input` in full, whatever mode the caller reads in — a `SwapIn` read as an
 *  arrival reads it (chain waived, at `at`). */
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
/** Every press `member` could make now, on every input, cooldowns counted: a rotation search's moves. */
export function availableActions(member: TeamMember): Action[] {
  const out: Action[] = [];
  for (const input of INPUTS) {
    for (const a of inputActions(member, input))
      if (a.ready(member) && validFor(member, a, input) && !out.includes(a)) out.push(a);
  }
  return out;
}
/** The inputs on which more than one of `member`'s presses is valid now, cooldowns counted — two at one
 *  `inputPriority`; none, in a kit whose priorities are written right. Not checked during a run; a search may. */
export function inputConflicts(member: TeamMember): { input: Input; actions: Action[]; }[] {
  const out: { input: Input; actions: Action[]; }[] = [];
  // the ties are what it lists: read without refusing them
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
/** Set while `inputConflicts()` reads: a tie on an input is listed rather than thrown. */
export let tiesAllowed = false;
