import type { Action } from "../def/action.js";
import type { Gear } from "../def/gear.js";
import type { TeamMember } from "../state/member.js";
import type { StatRow } from "../state/row.js";
import { ctx, replay, moved } from "../state/runtime.js";
import type { State } from "../state/state.js";

export const capList: Gear[][] = [[], [], []];
export const capCounts: number[][] = [[], [], []];
export const capHooks: number[][][] = [[], [], []];
export const capFns: (() => void)[][][] = [[], [], []];
let capSlot: TeamMember | null = null, capState: State | null = null, capVersion = -1;
export let capPhases = 0;
export function capture(slot: TeamMember, state: State): void {
  // A pool replaces a shared array on write: same version, same arrays as already captured.
  if (slot === capSlot && state === capState && ctx.poolVersion === capVersion) return;
  capSlot = slot;
  capState = state;
  capVersion = ctx.poolVersion;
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
// Phase bits: 0 updateDebuffs, 1 updateBuffs, 2 applyStats, 3 convertStats, 4 lateConvertStats,
// 5 afterAction, 6 constantStats, 7 grants on an infliction, 8 onHit.
export const CAST_PHASES = 1 << 1;
export const HIT_PHASES = (1 << 0) | (1 << 2) | (1 << 3) | (1 << 4) | (1 << 6) | (1 << 7);
export const ON_HIT_PHASES = 1 << 8;
export const END_PHASES = 1 << 5;
export let phaseMask = CAST_PHASES | HIT_PHASES | ON_HIT_PHASES | END_PHASES;
export const setPhaseMask = (mask: number): void => {
  phaseMask = mask;
};
export function runPhase(p: number, withStacks: boolean): void {
  if (!(((phaseMask & capPhases) >> p) & 1)) return;
  ctx.inStats = ((STAT_PHASES >> p) & 1) === 1;
  ctx.converting = ((CONVERT_PHASES >> p) & 1) === 1;
  ctx.inEnd = p === 5;
  ctx.inConst = p === 6;
  try {
    runHooks(p, withStacks);
  } finally {
    ctx.inStats = false;
    ctx.converting = false;
    ctx.inEnd = false;
    ctx.inConst = false;
  }
}
const CONVERT_PHASES = (1 << 3) | (1 << 4);
const STAT_PHASES = (1 << 2) | CONVERT_PHASES | (1 << 6);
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
interface HookCall { fn: () => void; buff: Gear; stacks: number; w0: number; w1: number; }
const hookLog: HookCall[] = [];
export let hookLogLen = 0;
export const clearHookLog = (): void => {
  hookLogLen = 0;
};
export function hasConversions(action: Action): boolean {
  if (action.convertStatsFn || action.lateConvertStatsFn) return true;
  for (let q = 0; q < 3; q++) if (capHooks[q]![3]!.length || capHooks[q]![4]!.length) return true;
  return false;
}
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
  const w0 = replay.length;
  ctx.buff = buff;
  ctx.stacks = stacks;
  ctx.inStats = ctx.converting = true;
  try {
    fn();
  } finally {
    ctx.inStats = ctx.converting = false;
  }
  let call = hookLog[hookLogLen];
  if (!call) hookLog[hookLogLen] = call = { fn, buff, stacks, w0, w1: 0 };
  call.fn = fn;
  call.buff = buff;
  call.stacks = stacks;
  call.w0 = w0;
  call.w1 = replay.length;
  hookLogLen++;
}
export function conversionsRead(indices: readonly number[]): boolean {
  for (let h = 0; h < hookLogLen; h++) for (const r of hookLog[h]!.buff.statReads) if (indices.includes(r)) return true;
  return false;
}
// A logged call that reads no index this row differs at would run the same: its journaled writes
// go in. Any other runs again, and every index either version wrote then counts as differing.
export function replayConversions(diff: number[], eff: StatRow): void {
  const key = ++moved.key, at = moved.at;
  for (let d = 0; d < diff.length; d++) at[diff[d]!] = key;
  const index = replay.index, value = replay.value;
  for (let h = 0; h < hookLogLen; h++) {
    const call = hookLog[h]!;
    let rerun = false;
    for (const r of call.buff.statReads) if (at[r] === key) rerun = true;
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
    ctx.inStats = ctx.converting = true;
    ctx.trackWrites = true;
    try {
      call.fn();
    } finally {
      ctx.inStats = ctx.converting = false;
      ctx.trackWrites = false;
    }
  }
}
export function runGlobals(state: State, slot: TeamMember, hit: boolean): void {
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
  // Both read before either runs: a hook here may put up another team-wide or enemy buff.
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
export function actionHook(fn: (() => void) | undefined, p: number): void {
  if (!fn || !((phaseMask >> p) & 1)) return;
  ctx.buff = ctx.act;
  ctx.stacks = 1;
  ctx.inStats = ((STAT_PHASES >> p) & 1) === 1;
  ctx.converting = ((CONVERT_PHASES >> p) & 1) === 1;
  ctx.inEnd = p === 5;
  try {
    fn();
  } finally {
    ctx.inStats = false;
    ctx.converting = false;
    ctx.inEnd = false;
  }
}
