/** The hook phases of one action: the captured rosters, the phase runners and the conversion log a variant replays. */
import type { Action } from "../def/action.js";
import type { Gear } from "../def/gear.js";
import type { TeamMember } from "../state/member.js";
import type { StatRow } from "../state/row.js";
import { ctx, replay, moved, hookReads } from "../state/runtime.js";
import type { State } from "../state/state.js";

export const capList: Gear[][] = [[], [], []];
export const capCounts: number[][] = [[], [], []];
export const capHooks: number[][][] = [[], [], []];
export const capFns: (() => void)[][][] = [[], [], []];
/** Take the three pools as they stand right now, for the phases that follow to run on. A Gear is
 *  only ever in one pool — a self buff is local, a team buff global, a debuff on the enemy — so
 *  the three are simply visited in turn, local first. */
let capSlot: TeamMember | null = null, capState: State | null = null, capVersion = -1;
/** The phases (bit per phase) some captured Gear has a hook for. */
export let capPhases = 0;
export function capture(slot: TeamMember, state: State): void {
  // the pools' arrays are only ever replaced, so unchanged ones are the very arrays captured last
  if (slot === capSlot && state === capState && ctx.poolVersion === capVersion) return;
  capSlot = slot;
  capState = state;
  capVersion = ctx.poolVersion;
  // the phases walk these very arrays, so a write after this copies them first (`Pool.share()`)
  slot.stacks.share();
  state.globalStacks.share();
  state.enemyStacks.share();
  let pool = slot.stacks;
  capList[0] = pool.list; capCounts[0] = pool.counts; capHooks[0] = pool.hooks; capFns[0] = pool.fns;
  pool = state.globalStacks;
  capList[1] = pool.list; capCounts[1] = pool.counts; capHooks[1] = pool.hooks; capFns[1] = pool.fns;
  pool = state.enemyStacks;
  capList[2] = pool.list; capCounts[2] = pool.counts; capHooks[2] = pool.hooks; capFns[2] = pool.fns;
  capPhases = slot.stacks.phases | state.globalStacks.phases | pool.phases;
}
/** Which of `runPhase()`'s phases run for the action being evaluated: a cast half the cast's
 *  (`updateBuffs`) and no stat phase, a queued hit only the hit's, a whole press both. */
export const CAST_PHASES = 1 << 1;
export const HIT_PHASES = (1 << 0) | (1 << 2) | (1 << 3) | (1 << 4) | (1 << 6) | (1 << 7);
/** The onHit grants, on a part that lands a hit. */
export const ON_HIT_PHASES = 1 << 8;
export const END_PHASES = 1 << 5;
export let phaseMask = CAST_PHASES | HIT_PHASES | ON_HIT_PHASES | END_PHASES;
/** Which phases the part about to be evaluated runs (`evaluate()`, a press's end). */
export const setPhaseMask = (mask: number): void => {
  phaseMask = mask;
};
/** Run one phase's hook on every captured Gear that has it, with the "current" pointers aimed at
 *  each in turn. `withStacks` hands each hook its own captured stack count (see `frozenStacks()`);
 *  afterAction runs without, reading the live count instead, since it is the one phase that
 *  runs after a gear may already have spent itself down. */
export function runPhase(p: number, withStacks: boolean): void {
  if (!(((phaseMask & capPhases) >> p) & 1)) return;
  ctx.inStats = ((STAT_PHASES >> p) & 1) === 1;
  ctx.inEnd = p === 5;
  ctx.inConst = p === 6;
  try {
    runHooks(p, withStacks);
  } finally {
    ctx.inStats = false;
    ctx.inEnd = false;
    ctx.inConst = false;
  }
}
/** applyStats, convertStats, lateConvertStats, constantStats: stats only. */
const STAT_PHASES = (1 << 2) | (1 << 3) | (1 << 4) | (1 << 6);
function runHooks(p: number, withStacks: boolean): void {
  for (let q = 0; q < 3; q++) {
    const list = capList[q]!, counts = capCounts[q]!, hooks = capHooks[q]![p]!, fns = capFns[q]![p]!;
    for (let i = 0, m = hooks.length; i < m; i++) {
      const k = hooks[i]!;
      ctx.buff = list[k]!;
      if (withStacks) ctx.stacks = counts[k]!;
      fns[i]!();
    }
  }
}
/** One call of a conversion hook as the real build ran it: who ran, at what count, the reads it made
 *  (`hookReads` [r0, r1)) and the journal writes [w0, w1) it left. */
interface HookCall { fn: () => void; buff: Gear; stacks: number; r0: number; r1: number; w0: number; w1: number; }
const hookLog: HookCall[] = [];
export let hookLogLen = 0;
/** Empty the conversion log ahead of a varied action's convert phase. */
export const clearHookLog = (): void => {
  hookLogLen = 0;
};
/** Whether the part being evaluated has a conversion to run: its own, or a captured Gear's. */
export function hasConversions(action: Action): boolean {
  if (action.convertStatsFn || action.lateConvertStatsFn) return true;
  for (let q = 0; q < 3; q++) if (capHooks[q]![3]!.length || capHooks[q]![4]!.length) return true;
  return false;
}
/** A conversion phase as `actionHook` + `runPhase` run it, each call logged (`hookLog`). */
export function logPhase(own: (() => void) | undefined, p: number): void {
  if (!((phaseMask >> p) & 1)) return;
  if (own) logCall(own, ctx.act!, 1);
  if (!((capPhases >> p) & 1)) return;
  for (let q = 0; q < 3; q++) {
    const list = capList[q]!, counts = capCounts[q]!, hooks = capHooks[q]![p]!, fns = capFns[q]![p]!;
    for (let i = 0, m = hooks.length; i < m; i++) logCall(fns[i]!, list[hooks[i]!]!, counts[hooks[i]!]!);
  }
}
function logCall(fn: () => void, buff: Gear, stacks: number): void {
  const r0 = hookReads.length, w0 = replay.length;
  ctx.buff = buff;
  ctx.stacks = stacks;
  ctx.inStats = true;
  try {
    fn();
  } finally {
    ctx.inStats = false;
  }
  let call = hookLog[hookLogLen];
  if (!call) hookLog[hookLogLen] = call = { fn, buff, stacks, r0, r1: 0, w0, w1: 0 };
  call.fn = fn;
  call.buff = buff;
  call.stacks = stacks;
  call.r0 = r0;
  call.r1 = hookReads.length;
  call.w0 = w0;
  call.w1 = replay.length;
  hookLogLen++;
}
/** A replayable dry variant's conversions onto its own row `eff` (`slot.effective`): a logged call
 *  that read no index this row differs at would run down the same path, so its journaled writes go
 *  in as they were, in order; one that did runs again, and every index either version wrote then
 *  differs too. The row comes out as re-running every call would leave it. */
export function replayConversions(diff: number[], eff: StatRow): void {
  const key = ++moved.key, at = moved.at;
  for (let d = 0; d < diff.length; d++) at[diff[d]!] = key;
  const index = replay.index, value = replay.value, read = hookReads.index;
  for (let h = 0; h < hookLogLen; h++) {
    const call = hookLog[h]!;
    let rerun = false;
    for (let r = call.r0; r < call.r1; r++) {
      if (at[read[r]!] !== key) continue;
      rerun = true;
      break;
    }
    if (!rerun) {
      for (let k = call.w0; k < call.w1; k++) {
        const i = index[k]!;
        eff[i] = eff[i]! + value[k]!;
      }
      continue;
    }
    for (let k = call.w0; k < call.w1; k++) at[index[k]!] = key;
    ctx.buff = call.buff;
    ctx.stacks = call.stacks;
    ctx.inStats = true;
    ctx.trackWrites = true;
    try {
      call.fn();
    } finally {
      ctx.inStats = false;
      ctx.trackWrites = false;
    }
  }
}
/** Every slot's own held gear's global watcher, then the team's and the enemy's — `updateGlobal` on
 *  the cast, `hitGlobal` on the hit. A locally-held gear runs as its own holder (`ctx.slot`), with
 *  `frozenStacks()` reading its live count (-1: this walks live hook sets, not a frozen roster). */
export function runGlobals(state: State, slot: TeamMember, hit: boolean): void {
  // each slot's own hooks for this side alone (`castHooks`/`hitHooks`)
  for (const s of state.slots) {
    const hooks = hit ? s.hitHooks : s.castHooks;
    if (!hooks.size) continue;
    for (const h of hooks) {
      ctx.slot = s;
      ctx.buff = h.gear;
      ctx.stacks = -1;
      (hit ? h.hit : h.cast)!();
    }
  }
  ctx.slot = slot;
  // both lists read before either runs: a hook here may put up another team-wide or enemy buff,
  // which lands in a new array (see `Pool`) — the ones in hand are the roster as it stood
  const globalHooks = state.globalStacks.globalHooks, enemyHooks = state.enemyStacks.globalHooks;
  state.globalStacks.shareGlobals();
  state.enemyStacks.shareGlobals();
  for (let i = 0; i < globalHooks.length; i++) {
    const h = globalHooks[i]!;
    ctx.buff = h.gear;
    (hit ? h.hit : h.cast)?.();
  }
  for (let i = 0; i < enemyHooks.length; i++) {
    const h = enemyHooks[i]!;
    ctx.buff = h.gear;
    (hit ? h.hit : h.cast)?.();
  }
  ctx.buff = null;
}
/** Run one of the acting Action's own hooks (see the `Action` class), with the "current" pointers
 *  aimed at the action itself: whatever it grants is attributed through it and every stat it
 *  contributes is sourced to its own name. Called first in each phase, ahead of every held Gear's
 *  own hook, so an action's own effect is in place before anything reacting to it looks. */
export function actionHook(fn: (() => void) | undefined, p: number): void {
  if (!fn || !((phaseMask >> p) & 1)) return;
  ctx.buff = ctx.act;
  ctx.stacks = 1;
  ctx.inStats = ((STAT_PHASES >> p) & 1) === 1;
  ctx.inEnd = p === 5;
  try {
    fn();
  } finally {
    ctx.inStats = false;
    ctx.inEnd = false;
  }
}
