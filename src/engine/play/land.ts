/** Queued hits and ends: splitting a press onto the clock, landing a hit on its row, dropping what a cut lost. */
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

/** Rows whose buffs are their press's end's: a hit landing after keeps its own out (`landHit()`). */
export const endHeld = new WeakSet<Result>();
/** The real frame the active member's `outro` turns valid as their Concerto banks the hits of theirs still
 *  on the clock; null where it already is, or never will be. */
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
/** `whole`'s hits on the clock, each at its own frame from `castAt` (`at` keeps it where a motion
 *  stop's hold moves `due` on). */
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
/** Each hit carries its press's length, and the end (afterAction) is where the press stops: a cut one at
 *  its cut and delay, ahead of any committed hit still to land, else past its last hit — a watched one where its
 *  animation runs out, until its cut comes (`applyCut()`). */
export function queueEnd(state: State, whole: Action, split: Timed[], castAt: number, swaps: boolean, away: boolean,
  triggered: boolean, holdShift: number, watched = false): Timed {
  for (const h of split) {
    h.frames = ctx.actFrames;
    h.triggered = triggered;
  }
  let last = castAt;
  for (const h of split) last = Math.max(last, h.due);
  // a swap cuts nothing: the press plays on behind it to its own end
  const plays = whole.castsInstantly || swaps;
  const stops = castAt + (plays || watched ? whole.animFrames : ctx.actReal) + holdShift;
  const end = timedEntry(Math.max(last, stops), whole.endPart(), state.active, null, away, undefined, ctx.actFrames,
    true, triggered);
  // a swap leaves it cut from its cast; any other press is cut once its watch cuts it (`applyCut()`)
  end.cut = swaps;
  // ...and a swap's plays on behind it, until its owner presses again
  end.behind = swaps;
  insertByDue(state.timed, end);
  return end;
}
/** A flush's end: what would land past `until` never does. */
export function dropPast(state: State, until: number): void {
  state.timed = state.timed.filter((h) => h.due <= until);
  state.behindNext = state.behindNext.filter((b) => b.at <= until);
}
/** `split`'s hits a hold let go of at `cut` before their commit, off the clock: the ones still landing. */
export function dropUncommitted(state: State, split: Timed[], whole: Action, cut: number): Timed[] {
  return split.filter((h, k) => {
    if (whole.bullets[k]!.commitFrame <= cut) return true;
    state.timed.splice(state.timed.indexOf(h), 1);
    return false;
  });
}
/** What waited for the next rotation press, queued by an evaluation before `stamp`, as steps held by `motionAdd`. */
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
/** `slot` leaving the field: 60 real frames before a swap may bring them back — none where they left
 *  during their own Intro (a swap cancel out of it). */
export function leaveField(state: State, slot: TeamMember): void {
  let left = state.lastOwn && state.lastOwn.member === slot.name ? state.lastOwn.action : null;
  while (left && left.formOf) left = left.formOf;
  slot.swapReadyAt = left && isCast(left, Cast.Intro) ? -Infinity : Math.max(state.real, state.playsTo) + 60;
}
/** What a queued hit's row keeps of its cast when a hit lands: who pressed it, how and when, the
 *  gauges it walked in with, and its count of hits still to land (`lastHit()`). The damage and motion
 *  value sum across its hits; the stats, buffs and gauge readings are the last one's. */
export const CAST_KEEPS = new Set(["action", "member", "slot", "triggered", "group", "groupEnd", "groupSpill", "source",
  "queued",
  "frame", "realStarts", "frames", "cutAt", "nextInput", "timing", "timedFrame", "active", "timestopBanked",
    "swapIn", "delays",
  "energyBefore", "concertoBefore", "offtuneBefore", "forteBefore", "gain", "adds", "seq", "gaugeLog", "position",
    "pending"]);
/** What a row reads off the last hit that dealt something: a marker bullet landing after it moves
 *  the gauges but leaves the stats the damage paid on. */
const DAMAGE_KEEPS = new Set(["type", "stat", "stats", "atk", "hp", "def", "amp", "subtypeAmp", "subtypeCritRate",
  "subtypeCritDmg", "subtypeUniqueAmp1", "subtypeUniqueAmp2", "subtypeDamageReduce", "dmgBonus", "enemyRes", "enemyDef",
  "entries", "heldLocal", "heldGlobal", "heldEnemy"]);
/** What a row whose press has ended keeps of its own against a hit landing after (`pressEnd()`). */
const END_KEEPS = new Set(["heldLocal", "heldGlobal", "heldEnemy"]);
/** Add one of a split press's hits, landed at `at`, into its cast row. */
export function landHit(row: Result, hit: Result, at: number): void {
  // the first hit replaces what the cast dealt; each after it adds on
  const summed = row.hitAt !== undefined, avg = row.avg, mv = row.mv;
  if (ctx.tracing) {
    const r = row as unknown as Record<string, unknown>, h = hit as unknown as Record<string, unknown>;
    const fields = r.opensFields as ActionField[] | undefined;
    const steps = (r.gaugeLog as GaugeStep[] | undefined) ??
      [{ seq: r.seq as number, delta: gaugeDelta(row as ResolvedSnapshot), at: row.realStarts, hit: -1 }];
    // stamped on the real timer, so a hit inside a time stop still reads its own frame (the report's frame column)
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
    // what hooks added sums over the press, every part's own
    const g = r.gain as number[] | null, hg = h.gain as number[] | null;
    if (hg) r.gain = g ? g.map((v, n) => v + hg[n]!) : hg.slice();
    r.adds = [...(r.adds as GainAdd[]), ...(h.adds as GainAdd[])];
    if (fields) r.opensFields = [...fields, ...(h.opensFields as ActionField[])];
  } else {
    // a lean row carries only these past what it keeps of its cast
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
