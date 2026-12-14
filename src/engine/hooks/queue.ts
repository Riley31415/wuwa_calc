/** What a hook queues: Outro handoffs, follow-up casts, timed effects, and hits cancelled or sent off field. */
import type { Action } from "../def/action.js";
import { castFrame } from "./reads.js";
import type { Buff } from "../def/gear.js";
import type { Resonator } from "../def/resonator.js";
import { noteMutation, ctx, pendingQueue } from "../state/runtime.js";
import { attribute, inheritPiece, asSource } from "./stacks.js";
import type { HeldBuff } from "../state/state.js";
import { Genre, Input, INPUT_NAME } from "../def/stats.js";
import { Timing } from "../def/actiondef.js";
import { insertByDue, timedEntry, sortByDue } from "../state/timed.js";

/** Publish a Buff for whoever intros next — adopted the moment their Intro is cast, before its own
 *  updateBuffs()/applyStats()/convertStats() run. For a handoff that isn't the Outro's own buff (a
 *  sonata's, an echo's, a marker); an Outro's own buffs land on the Intro's QTE frame (`queueQTE`). */
export function queueOutro(buff: Buff): void {
  // attributed here, at the outro that publishes it — not when the next resonator adopts it,
  // which would credit the buff to whoever received it rather than whoever handed it over
  noteMutation(buff.engineId, 3e6);
  if (ctx.dryRun) return;
  attribute(buff);
  ctx.state!.outroQueue.push(buff);
}
/** An Outro's own buff for whoever intros next — landing on their Intro's QTE frame (`qteFrames`),
 *  its duration starting there. `team`: it lands on the whole team (the team pool) instead. */
export function queueQTE(buff: Buff, team = false): void {
  noteMutation(buff.engineId, 3e6 + 1);
  if (ctx.dryRun) return;
  attribute(buff);
  (team ? ctx.state!.qteTeamQueue : ctx.state!.qteQueue).push(buff);
}
/** Whichever Gear's hook is running right now, as the same `{ name, source }` pair a held buff
 *  reports itself with — what a follow-up queued from it names as having triggered it
 *  (`ResolvedSnapshot.source`). `ctx.buff` is every kind of Gear at once here, which is
 *  exactly the point: the acting Action is one too, so a hit a cast spawns names that cast, a hit a
 *  buff spawns names the buff, and one a weapon or sonata spawns names the piece.
 *
 *  `.name`, not `toString()`: a stacking buff's "x3" is a fact about this instant, not about what
 *  did the triggering. `source` is whose kit it belongs to — `sourceOf` for anything that was
 *  granted, and otherwise the slot it ran on, which is what a plain cast or an equipped piece is
 *  “from”. Same value `HeldBuff.source` carries, so the report colours it the same way. */
const queuedBy = (): HeldBuff | null => {
  const gear = ctx.buff;
  if (!gear?.name) return null;
  return { name: gear.name, source: ctx.state!.sourceOf.get(gear) ?? ctx.slot!.name, left: 0 };
};
/** A kit may only queue a press nobody presses: `Input.Background` (`Timing.Background`) or `Input.Auto`.
 *  A press on a button is written in the rotation; the Tune Break (the engine's own, through its placeholder) aside. */
const queueable = (a: Action): boolean => a.timing === Timing.Background || a.input === Input.Auto;
function backgroundOnly(action: Action): void {
  if (queueable(action)) return;
  const a = action.resolveFn ? action.resolveFn() : action;
  if (!a || a.genre === Genre.TuneBreak || queueable(a)) return;
  throw new Error(`${ctx.buff?.name ?? "a hook"} queued ${action.name}, a press on ${INPUT_NAME[a.input]} — only an `
    + `Input.Background or Input.Auto press may be queued; write it in the rotation`);
}
/** Captures which slot queued it — `ctx.slot`, not `state.active`: they're the same slot in
 *  every ordinary updateBuffs()/applyStats()/convertStats() call, but they can genuinely differ inside
 *  updateGlobal() (a locally-held gear reacting to a teammate's own turn runs with `ctx.slot`
 *  switched to *its own* holder, not whoever's actually acting — see evaluate()'s own updateGlobal
 *  phase). Pinning to `ctx.slot` is what lets a follow-up like this still land on its own
 *  caller's slot when queued that way (Phrolova's Maestro drawing a Hecate note off a teammate's
 *  own Echo Skill cast, say) instead of misfiring on whoever triggered it. Also covers the
 *  original reason this was pinned at all: an Outro right after can advance `state.active` before
 *  this runs, so without pinning to *some* fixed slot, a follow-up would misfire on whoever's turn
 *  it happens to be by then (matches the old engine's `ctx.queue()`).
 *  `delay` frames on puts it on the clock instead, cast that many frames into this press's own
 *  animation — its time stop standing still for it, as for the press's own bullets — or after the
 *  tick queuing it. It lands behind the press's own hits on that frame. */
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
  // animation frames on the real timer, which no time stop holds
  insertByDue(ctx.state!.timed, timedEntry((ctx.tickAt ?? castFrame()) + delay, action, slot, queuedBy(), false,
    undefined, undefined, undefined, undefined));
}
/** Behind the action being evaluated — or, queued from a tick, at the tick's own frame. */
function queueOnSlot(slot: number, action: Action): void {
  if (ctx.tickAt === null) {
    pendingQueue.push({ action, slot, by: queuedBy(), event: false });
    return;
  }
  insertByDue(ctx.state!.timed, timedEntry(ctx.tickAt, action, slot, queuedBy(), false, undefined, undefined, undefined,
    undefined));
}
/** Queue an action behind the *next Intro anyone casts* rather than behind this action — for a
 *  cast that outlives its own caster's visit (a transform echo pressed just before swapping out
 *  finishes on the incoming resonator's time). Pinned to the queuing slot the same way `queue()`
 *  is, so it lands on its own owner however far the field has moved on by then. */
export function queueOnIntro(action: Action): void {
  backgroundOnly(action);
  inheritPiece(action);
  noteMutation(action.engineId, 7e6);
  if (ctx.dryRun) return;
  ctx.state!.introQueue.push({ action, slot: ctx.state!.slots.indexOf(ctx.slot!), by: queuedBy(), event: false });
}
/** Queue an action that belongs to nobody — the three ways an engine-level event differs from a
 *  resonator's own follow-up, which is all the Tune Break needs to be one (tunebreak.ts):
 *
 *  - *behind* everything this action already queued, because a break resolves the press it went
 *    off on rather than interrupting it: every follow-up that press spawned lands first, banking
 *    its own off-tune onto the still-full bar, and the break drops the overshoot when it comes;
 *  - *unpinned* (slot -1, exactly like a rotation entry), so it runs on whoever is on field when it
 *    resolves rather than on whoever queued it. That's the difference on a break that goes off on
 *    an Outro: the handoff has landed by then, and the break is the incoming resonator's to eat;
 *  - *after the press playing*, never part-way through it: cast once it has run out, wherever the
 *    clock then stands, and at the fight's end one already cast holds the end back until it plays. */
export function queueEvent(action: Action): void {
  backgroundOnly(action);
  inheritPiece(action);
  noteMutation(action.engineId, 5e6);
  if (ctx.dryRun) return;
  pendingQueue.push({ action, slot: -1, by: queuedBy(), event: true });
}
/** Same as `queue()`, but attributed to one specific resonator's own slot regardless of whose
 *  turn it actually is or who's reacting — for a kit reacting through `updateGlobal()` (so
 *  `ctx.slot` is its own holder, not the real actor) that still wants the follow-up to land on
 *  whoever it's actually for. Resolved via `State.memberOf()`, same "throws rather than silently
 *  no-opping" contract as `addBuff()`. */
export function queueOn(resonator: Resonator, action: Action): void {
  backgroundOnly(action);
  inheritPiece(action);
  noteMutation(action.engineId, 6e6);
  if (ctx.dryRun) return;
  queueOnSlot(ctx.state!.slots.indexOf(ctx.state!.memberOf(resonator)), action);
}
/** Queue `action` on `resonator`'s slot behind the next rotation press anyone casts: on this very
 *  frame, but cast — and listed — after that press, whether or not it is an Intro (the Hecate
 *  attack Phrolova's own swap-out sets going plays behind whoever comes in). */
export function queueOnBehindNext(resonator: Resonator, action: Action): void {
  backgroundOnly(action);
  inheritPiece(action);
  noteMutation(action.engineId, 9e6);
  if (ctx.dryRun) return;
  const state = ctx.state!;
  state.behindNext.push({ action, slot: state.slots.indexOf(state.memberOf(resonator)), by: queuedBy(),
    at: ctx.tickAt ?? castFrame(), stamp: ctx.actionStamp });
}
/** Run `fn` on `resonator`'s slot (the current one for null) — now, or, from a tick, at the tick's
 *  own frame (`State.timed`), with no press of its own: a heal window's heal. */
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
/** Send every other member off the field (Augusta's Everbright Protector): a press of theirs still
 *  playing behind a swap is cut here — its end lands now, its bullets committed by now still land,
 *  the rest never do — then each one's own `sentOff` runs on their slot, as their own kit. */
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
/** Take back every hit and end still queued of a press in `presses` (or a form of one): an attack
 *  cut off mid-animation keeps what already landed and nothing after (Phrolova's Hecate). */
export function cancelHits(presses: Set<Action>): void {
  if (ctx.dryRun) return;
  const state = ctx.state!;
  const cut = (a: Action | null): boolean => {
    for (let x = a; x; x = x.formOf) if (presses.has(x)) return true;
    return false;
  };
  state.timed = state.timed.filter((h) => {
    if (!cut(h.action)) return true;
    // a hit taken back is no hit still to come: the last that landed read `lastHit()` or none will
    if (h.action?.half === "hit" && h.into?.pending) h.into.pending--;
    return false;
  });
}
/** Run `fn` as a moment of its own, outside any press: `act` stands in for the action (one with no
 *  cast or type, so no "on cast" trigger holds), and a fresh stamp means only what `fn` applies
 *  reads as applied. */
export function withMoment(act: Action, fn: () => void): void {
  const prev = ctx.act;
  ctx.act = act;
  ctx.actionStamp++;
  try { fn(); } finally { ctx.act = prev; }
}
/** Fire the declared on-cast grants of every Gear the current slot holds, where their triggers
 *  hold — how "on heal" gear answers a heal that lands outside any press. */
export function fireHeldGrants(): void {
  const slot = ctx.slot!, prevBuff = ctx.buff;
  for (const gear of [...slot.stacks.list]) {
    if (!gear.fireGrantsFn || !slot.isHeld(gear)) continue;
    ctx.buff = gear;
    gear.fireGrantsFn();
  }
  ctx.buff = prevBuff;
}
