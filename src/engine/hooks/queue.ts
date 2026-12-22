import type { Action } from "../def/action.js";
import { castFrame } from "./reads.js";
import type { Buff } from "../def/gear.js";
import type { Resonator } from "../def/resonator.js";
import { noteMutation, ctx, pendingQueue } from "../state/runtime.js";
import { attribute, inheritPiece, asSource } from "./stacks.js";
import type { HeldBuff } from "../state/state.js";
import { Cast, Input, INPUT_NAME } from "../def/stats.js";
import { Timing } from "../def/actiondef.js";
import { insertByDue, timedEntry, sortByDue } from "../state/timed.js";

export function queueOutro(buff: Buff): void {
  noteMutation(buff.engineId, 3e6);
  if (ctx.dryRun) return;
  attribute(buff);
  ctx.state!.outroQueue.push(buff);
}
export function queueQTE(buff: Buff, team = false): void {
  noteMutation(buff.engineId, 3e6 + 1);
  if (ctx.dryRun) return;
  attribute(buff);
  (team ? ctx.state!.qteTeamQueue : ctx.state!.qteQueue).push(buff);
}
const queuedBy = (): HeldBuff | null => {
  const gear = ctx.buff;
  if (!gear?.name) return null;
  return { name: gear.name, source: ctx.state!.sourceOf.get(gear) ?? ctx.slot!.name, left: 0 };
};
const queueable = (a: Action): boolean => a.timing === Timing.Background || a.input === Input.Auto;
function backgroundOnly(action: Action): void {
  if (queueable(action)) return;
  const a = action.resolveFn ? action.resolveFn() : action;
  if (!a || a.cast === Cast.TuneBreak || queueable(a)) return;
  throw new Error(`${ctx.buff?.name ?? "a hook"} queued ${action.name}, a press on ${INPUT_NAME[a.input]} — only an `
    + `Input.Background or Input.Auto press may be queued; write it in the rotation`);
}
// Pins ctx.slot, not state.active: in updateGlobal() that is the gear's holder, not the actor.
export function queue(action: Action, delay = 0): void {
  backgroundOnly(action);
  inheritPiece(action);
  noteMutation(action.engineId, 4e6);
  if (ctx.dryRun) return;
  const slot = ctx.state!.slots.indexOf(ctx.slot!);
  if (!delay) {
    queueOnSlot(slot, action);
    return;
  }
  insertByDue(ctx.state!.timed, timedEntry((ctx.tickAt ?? castFrame()) + delay, action, slot, queuedBy(), false,
    undefined, undefined, undefined, undefined));
}
function queueOnSlot(slot: number, action: Action): void {
  if (ctx.tickAt === null) {
    pendingQueue.push({ action, slot, by: queuedBy(), event: false });
    return;
  }
  insertByDue(ctx.state!.timed, timedEntry(ctx.tickAt, action, slot, queuedBy(), false, undefined, undefined, undefined,
    undefined));
}
export function queueOnIntro(action: Action): void {
  backgroundOnly(action);
  inheritPiece(action);
  noteMutation(action.engineId, 7e6);
  if (ctx.dryRun) return;
  ctx.state!.introQueue.push({ action, slot: ctx.state!.slots.indexOf(ctx.slot!), by: queuedBy(), event: false });
}
// slot -1: runs on whoever is on field when it plays, not on whoever queued it.
export function queueEvent(action: Action): void {
  backgroundOnly(action);
  inheritPiece(action);
  noteMutation(action.engineId, 5e6);
  if (ctx.dryRun) return;
  pendingQueue.push({ action, slot: -1, by: queuedBy(), event: true });
}
export function queueOn(resonator: Resonator, action: Action): void {
  backgroundOnly(action);
  inheritPiece(action);
  noteMutation(action.engineId, 6e6);
  if (ctx.dryRun) return;
  queueOnSlot(ctx.state!.slots.indexOf(ctx.state!.memberOf(resonator)), action);
}
export function queueOnBehindNext(resonator: Resonator, action: Action): void {
  backgroundOnly(action);
  inheritPiece(action);
  noteMutation(action.engineId, 9e6);
  if (ctx.dryRun) return;
  const state = ctx.state!;
  state.behindNext.push({ action, slot: state.slots.indexOf(state.memberOf(resonator)), by: queuedBy(),
    at: ctx.tickAt ?? castFrame(), stamp: ctx.actionStamp });
}
export function applyOn(resonator: Resonator | null, fn: () => void): void {
  if (ctx.dryRun) return;
  const slot = resonator ? ctx.state!.slots.indexOf(ctx.state!.memberOf(resonator)) : ctx.state!
    .slots.indexOf(ctx.slot!);
  if (ctx.tickAt === null) {
    const prev = ctx.slot;
    ctx.slot = ctx.state!.slots[slot]!;
    try { fn(); } finally { ctx.slot = prev; }
    return;
  }
  insertByDue(ctx.state!.timed, timedEntry(ctx.tickAt, null, slot, queuedBy(), undefined, fn, undefined, undefined,
    undefined));
}
export function sendOthersOff(): void {
  const state = ctx.state!, prev = ctx.slot, now = state.real;
  for (const member of state.slots) {
    if (member === prev) continue;
    if (!ctx.dryRun) {
      const slot = state.slots.indexOf(member);
      for (const end of state.timed.filter((h) => h.behind && h.slot === slot && h.due > now)) {
        state.timed = state.timed.filter((h) => {
          if (h === end || h.into === null || h.into !== end.into || h.action?.half !== "hit") return true;
          const b = h.action.formOf!.bullets[h.action.hitIndex]!;
          if (h.at! - b.hitFrame + b.commitFrame <= now) return true;
          if (h.into.pending) h.into.pending--;
          return false;
        });
        end.due = now;
      }
      sortByDue(state.timed);
      member.endsAt = Math.min(member.endsAt, now);
    }
    const r = member.resonator;
    if (!r?.sentOff) continue;
    ctx.slot = member;
    try { asSource(r, r.sentOff); } finally { ctx.slot = prev; }
  }
}
export function cancelHits(presses: Set<Action>): void {
  if (ctx.dryRun) return;
  const state = ctx.state!;
  const cut = (a: Action | null): boolean => {
    for (let x = a; x; x = x.formOf) if (presses.has(x)) return true;
    return false;
  };
  state.timed = state.timed.filter((h) => {
    if (!cut(h.action)) return true;
    if (h.action?.half === "hit" && h.into?.pending) h.into.pending--;
    return false;
  });
}
export function withMoment(act: Action, fn: () => void): void {
  const prev = ctx.act;
  ctx.act = act;
  ctx.actionStamp++;
  try { fn(); } finally { ctx.act = prev; }
}
export function fireHeldGrants(): void {
  const slot = ctx.slot!, prevBuff = ctx.buff;
  for (const gear of [...slot.stacks.list]) {
    if (!gear.fireGrantsFn || !slot.isHeld(gear)) continue;
    ctx.buff = gear;
    gear.fireGrantsFn();
  }
  ctx.buff = prevBuff;
}
