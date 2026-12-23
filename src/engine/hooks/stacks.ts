import type { Action } from "../def/action.js";
import type { Gear, Buff, Debuff, Trigger } from "../def/gear.js";
import type { Resonator } from "../def/resonator.js";
import { ctx, guardMutation, recordConsumed } from "../state/runtime.js";

export function stacksOf(gear: Gear): number { return ctx.slot!.stacksOf(gear); }
export function isHeld(gear: Gear): boolean { return ctx.slot!.isHeld(gear); }
export const whileHeld = (gear: Gear): Trigger => () => isHeld(gear);
export const teamHas = (gear: Gear): Trigger => () => stacksOfTeam(gear) > 0;
export const enemyHas = (gear: Gear): Trigger => () => stacksOfEnemy(gear) > 0;
export function holds(...gears: Gear[]): boolean {
  if (ctx.validAnyBuff) return true;
  const slot = ctx.slot!, state = ctx.state!;
  for (const g of gears) if (!(slot.isHeld(g) || state.globalStacks.has(g) || state.enemyStacks.has(g))) return false;
  return true;
}
export function lacks(...gears: Gear[]): boolean {
  if (ctx.validAnyBuff) return true;
  const slot = ctx.slot!, state = ctx.state!;
  for (const g of gears) if (slot.isHeld(g) || state.globalStacks.has(g) || state.enemyStacks.has(g)) return false;
  return true;
}
export function attribute(gear: Gear): void {
  const inherited = ctx.buff ? ctx.state!.sourceOf.get(ctx.buff) : undefined;
  ctx.state!.sourceOf.set(gear, inherited ?? ctx.slot!.name);
  inheritPiece(gear);
}
export function inheritPiece(gear: Gear): void {
  if (!ctx.tracing || !ctx.buff) return;
  // First put-up wins: a handoff is re-applied on the receiver's Outro, which isn't its source.
  const state = ctx.state!;
  if (!state.grantedOn.has(gear)) state.grantedOn.set(gear, ctx.slot!.name);
  const piece = (ctx.buff as Partial<Action>).mainslot ?? ctx.buff;
  if (!state.grantedBy.has(gear)) state.grantedBy.set(gear, state.grantedBy.get(ctx.buff) ?? piece);
}

export function applyCurrent(buff: Buff, n = 1): number {
  attribute(buff);
  return ctx.slot!.addStack(buff, n);
}

export function setStacksSelf(buff: Buff, n: number): number {
  attribute(buff);
  return ctx.slot!.setStacks(buff, n);
}
export function removeStack(buff: Buff, n = 1): number { return ctx.slot!.removeStack(buff, n); }
export function revokeCurrent(buff: Buff): void { ctx.slot!.revoke(buff); }
export function extendCurrent(buff: Buff, frames: number): void {
  guardMutation();
  ctx.slot!.stacks.extend(buff, frames);
}
export function currentGear(): Gear { return ctx.buff!; }
export function lostOnSwap(): void {
  if (ctx.act!.swapOut) revokeCurrent(currentGear() as Buff);
}
export function wears(name: string): boolean {
  return ctx.slot!.resonator?.name === name;
}
export function asSource<T>(gear: Gear, fn: () => T): T {
  const prev = ctx.buff, prevStacks = ctx.stacks;
  ctx.buff = gear;
  ctx.stacks = -1;
  try { return fn(); } finally { ctx.buff = prev; ctx.stacks = prevStacks; }
}
export function asActor<T>(fn: () => T): T {
  const prev = ctx.slot;
  ctx.slot = ctx.state!.slot;
  try { return fn(); } finally { ctx.slot = prev; }
}

export function stacksOfTeam(gear: Gear): number { return ctx.state!.stacksOfGlobal(gear); }
export function applyTeam(buff: Buff, n = 1): number {
  attribute(buff);
  return ctx.state!.addStackGlobal(buff, n);
}
export function removeStackTeam(buff: Buff, n = 1): number { return ctx.state!.removeStackGlobal(buff, n); }
export function leftOnTeam(buff: Buff): number {
  return ctx.state!.globalStacks.left(buff);
}
export function revokeTeam(buff: Buff): void { ctx.state!.revokeGlobal(buff); }

export function stacksOfEnemy(gear: Gear): number { return ctx.state!.stacksOfEnemy(gear); }
export function applyEnemy(debuff: Debuff, n = 1): number {
  if (debuff.barredBy && stacksOfEnemy(debuff.barredBy)) return stacksOfEnemy(debuff);
  attribute(debuff);
  return ctx.state!.addStackEnemy(debuff, n);
}
export function removeStackEnemy(debuff: Debuff, n = 1): number { return ctx.state!.removeStackEnemy(debuff, n); }
export function consume(debuff: Debuff, n = 1): number {
  const before = ctx.state!.stacksOfEnemy(debuff);
  const after = ctx.state!.removeStackEnemy(debuff, n);
  recordConsumed(debuff, before - after);
  return after;
}
export function revokeEnemy(debuff: Debuff): void { ctx.state!.revokeEnemy(debuff); }
export function maxStackIncrease(debuff: Debuff, n = 1): void {
  ctx.state!.increaseMaxEnemy(debuff, n, ctx.buff?.name ?? ctx.slot!.name);
}
export function dropMaxStackIncrease(debuff: Debuff): void {
  ctx.state!.dropMaxEnemy(debuff, ctx.buff?.name ?? ctx.slot!.name);
}
export function addBuff(resonator: Resonator, buff: Buff, n = 1): number {
  attribute(buff);
  return ctx.state!.memberOf(resonator).addStack(buff, n);
}
export function revokeBuff(resonator: Resonator, buff: Buff): void {
  ctx.state!.memberOf(resonator).revoke(buff);
}
export function applyOthers(buff: Buff, n = 1): void {
  attribute(buff);
  for (const s of ctx.state!.slots) if (s !== ctx.slot) s.addStack(buff, n);
}
