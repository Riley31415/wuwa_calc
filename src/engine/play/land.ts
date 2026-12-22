import type { Action } from "../def/action.js";
import type { TeamMember } from "../state/member.js";
import { isCast } from "../hooks/reads.js";
import { hitDamage, gaugeDelta } from "../score/result.js";
import type { ResolvedSnapshot, HitDamage, GaugeStep, Result } from "../score/result.js";
import { ctx } from "../state/runtime.js";
import type { GainAdd } from "../state/runtime.js";
import type { State } from "../state/state.js";
import { newStep } from "./steps.js";
import type { Step } from "./steps.js";
import { Cast } from "../def/stats.js";
import { timedEntry, insertByDue } from "../state/timed.js";
import type { Timed } from "../state/timed.js";
import type { ActionField } from "../def/field.js";

export const endHeld = new WeakSet<Result>();
export function concertoFilledAt(state: State, outro: Action): number | null {
  const slot = state.slot;
  if (outro.paysOn(slot, null)) return null;
  const bars = [slot.energy, slot.concerto, ...slot.forte];
  for (const h of state.timed) {
    if (h.slot !== state.active || !h.action) continue;
    for (const b of h.action.bullets) bars[1] = bars[1]! + b.concerto;
    if (outro.paysOn(slot, bars)) return h.due;
  }
  return null;
}
export function queueHits(state: State, whole: Action, castAt: number, away: boolean): Timed[] {
  const split: Timed[] = [];
  for (let k = 0; k < whole.bullets.length; k++) {
    const due = castAt + whole.hitDelay(k);
    const hit = timedEntry(due, whole.hitPart(k), state.active, null, away, undefined, 0, undefined, false);
    hit.at = due;
    split.push(hit);
  }
  for (const h of split) insertByDue(state.timed, h);
  return split;
}
export function queueEnd(state: State, whole: Action, split: Timed[], castAt: number, swaps: boolean, away: boolean,
  triggered: boolean, holdShift: number, watched = false): Timed {
  for (const h of split) {
    h.frames = ctx.actFrames;
    h.triggered = triggered;
  }
  let last = castAt;
  for (const h of split) last = Math.max(last, h.due);
  const plays = whole.castsInstantly || swaps;
  const stops = castAt + (plays || watched ? whole.animFrames : ctx.actReal) + holdShift;
  const end = timedEntry(Math.max(last, stops), whole.endPart(), state.active, null, away, undefined, ctx.actFrames,
    true, triggered);
  end.cut = swaps;
  end.behind = swaps;
  insertByDue(state.timed, end);
  return end;
}
export function hitsLeft(state: State, row: Result): Timed[] {
  const left = state.timed.filter((h) => h.into === row && h.action?.half === "hit");
  row.pending = 0;
  return left;
}
export function endLeft(state: State, row: Result, swaps: boolean): Timed | null {
  const end = state.timed.find((h) => h.into === row && h.action?.half === "end");
  if (end) end.cut = end.behind = swaps;
  return end ?? null;
}
export function dropPast(state: State, until: number): void {
  state.timed = state.timed.filter((h) => h.due <= until);
  state.behindNext = state.behindNext.filter((b) => b.at <= until);
}
export function dropUncommitted(state: State, split: Timed[], whole: Action, cut: number): Timed[] {
  return split.filter((h) => {
    if (whole.bullets[h.action!.hitIndex]!.commitFrame <= cut) return true;
    state.timed.splice(state.timed.indexOf(h), 1);
    return false;
  });
}
export function takeBehindNext(state: State, stamp: number, motionAdd: number): Step[] {
  const held: Step[] = [];
  state.behindNext = state.behindNext.filter((b) => {
    if (b.stamp >= stamp) return true;
    const s = newStep(b.action, b.slot, b.by, null, false, null, true, b.at);
    s.holdShift = motionAdd;
    held.push(s);
    return false;
  });
  return held;
}
export function leaveField(state: State, slot: TeamMember): void {
  state.stamina.leave(state.gameOf(Math.max(state.real, state.playsTo)));
  slot.fades = slot.endsAt > Math.max(state.real, state.playsTo);
  let left = state.lastOwn && state.lastOwn.member === slot.name ? state.lastOwn.action : null;
  while (left && left.formOf) left = left.formOf;
  slot.swapReadyAt = left && isCast(left, Cast.Intro) ? -Infinity : Math.max(state.real, state.playsTo) + 60;
}
export const CAST_KEEPS = new Set(["action", "member", "slot", "triggered", "group", "groupEnd", "groupSpill", "source",
  "queued",
  "frame", "realStarts", "frames", "cutAt", "nextInput", "timing", "timedFrame", "active", "timestopBanked",
    "swapIn", "delays",
  "energyBefore", "concertoBefore", "offtuneBefore", "forteBefore", "gain", "adds", "seq", "gaugeLog", "position",
    "pending"]);
// A marker bullet (no damage) landing last must not replace the stats the damage was dealt on.
const DAMAGE_KEEPS = new Set(["type", "stat", "stats", "atk", "hp", "def", "amp", "subtypeAmp", "subtypeCritRate",
  "subtypeCritDmg", "subtypeUniqueAmp1", "subtypeUniqueAmp2", "subtypeDamageReduce", "dmgBonus", "enemyRes", "enemyDef",
  "entries", "heldLocal", "heldGlobal", "heldEnemy"]);
const END_KEEPS = new Set(["heldLocal", "heldGlobal", "heldEnemy"]);
export function landHit(row: Result, hit: Result, at: number): void {
  const summed = row.hitAt !== undefined, avg = row.avg, mv = row.mv;
  if (ctx.tracing) {
    const r = row as unknown as Record<string, unknown>, h = hit as unknown as Record<string, unknown>;
    const fields = r.opensFields as ActionField[] | undefined;
    const steps = (r.gaugeLog as GaugeStep[] | undefined) ??
      [{ seq: r.seq as number, delta: gaugeDelta(row as ResolvedSnapshot), at: row.realStarts, hit: -1 }];
    steps.push({ seq: h.seq as number, delta: gaugeDelta(hit as ResolvedSnapshot), at: hit.realStarts,
      hit: hit.action.hitIndex });
    const marker = hit.action.mv === 0 && summed && mv !== 0;
    const ended = endHeld.has(row);
    for (const k of Object.keys(h)) {
      if (!CAST_KEEPS.has(k) && !(marker && DAMAGE_KEEPS.has(k)) && !(ended && END_KEEPS.has(k))) r[k] = h[k];
    }
    r.gaugeLog = steps;
    if (hit.action.mv > 0) r.hitLog = [...(r.hitLog as HitDamage[] | undefined) ?? [],
      { ...hitDamage(hit as ResolvedSnapshot), at: hit.realStarts }];
    const g = r.gain as number[] | null, hg = h.gain as number[] | null;
    if (hg) r.gain = g ? g.map((v, n) => v + hg[n]!) : hg.slice();
    r.adds = [...(r.adds as GainAdd[]), ...(h.adds as GainAdd[])];
    if (fields) r.opensFields = [...fields, ...(h.opensFields as ActionField[])];
  } else {
    row.mv = hit.mv;
    row.avg = hit.avg;
    row.starts = hit.starts;
    row.ends = hit.ends;
  }
  if (summed) {
    row.avg += avg;
    row.mv += mv;
  }
  row.hitAt = at;
}
