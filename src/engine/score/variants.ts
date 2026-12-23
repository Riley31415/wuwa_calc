import type { Action } from "../def/action.js";
import { avgFromFactors, damageFactorsInto, FACTOR_COUNT, foldStat } from "./damage.js";
import type { Gear } from "../def/gear.js";
import type { PieceSwap, TeamMember, VariantAt, VariantMemo } from "../state/member.js";
import { replayConversions, actionHook, runPhase, capList, capHooks, capCounts } from "./phases.js";
import { statRow, SUBTYPE_UNIQUE_AMP1_INDEX, SUBTYPE_UNIQUE_AMP2_INDEX, SUBTYPE_DAMAGE_REDUCE_INDEX, SUBTYPE_CRIT_RATE_INDEX, SUBTYPE_CRIT_DMG_INDEX, SUBTYPE_AMP_INDEX, ZERO_STATS, BASIC_DMG_BONUS_INDEX } from "../state/row.js";
import type { StatRow } from "../state/row.js";
import { ctx, readAny, READ_APPLY, READ_CONVERT, replay, READ_AFTER, RESOURCE_STATS } from "../state/runtime.js";
import { enemyRes, enemyDef, FightSnapshot } from "../state/state.js";
import type { State } from "../state/state.js";
import { Scaling, Stat } from "../def/stats.js";

export function dryVariants(slot: TeamMember, action: Action, pre: StatRow, post2: StatRow, replay2: number,
    applyMoved: boolean): boolean {
  const primaryEff = slot.effective, variantEff = slot.variantEff;
  let at = slot.lastAtTag === ctx.tagWord ? slot.lastAt! : slot.variantAt.get(ctx.tagWord);
  if (at === undefined) {
    at = variantBasesOf(slot);
    slot.variantAt.set(ctx.tagWord, at);
  }
  slot.lastAtTag = ctx.tagWord;
  slot.lastAt = at;
  let anyDry = false;
  const clean = !readAny(at.union, READ_APPLY | READ_CONVERT);
  if (clean) for (let v = 0; v < slot.variants.length; v++) slot.variantDry[v] = false;
  for (let v = 0; v < slot.variants.length && !clean; v++) {
    const diff = at.diffs[v]!, vbase = at.bases[v]!;
    slot.variantDry[v] = readAny(diff, READ_APPLY | READ_CONVERT);
    if (!slot.variantDry[v]) continue;
    const eff = (variantEff[v] ??= statRow());
    if (!anyDry) { anyDry = true; ctx.dryRun = true; }
    const replayable = !applyMoved && !readAny(diff, READ_APPLY);
    if (replayable) sparseRow(diff, vbase, eff, post2, pre, 0, replay2);
    else for (let i = 0; i < eff.length; i++) eff[i] = pre[i]! + vbase[i]!;
    slot.effective = eff;
    if (replayable) replayConversions(diff, eff);
    else {
      actionHook(action.applyStatsFn, 2);
      runPhase(2, true);
      actionHook(action.convertStatsFn, 3);
      runPhase(3, true);
      actionHook(action.lateConvertStatsFn, 4);
      runPhase(4, true);
    }
    for (let r = 0; r < RESOURCE_LIST.length; r++) {
      const s = RESOURCE_LIST[r]!;
      if (eff[s] !== primaryEff[s]) slot.variantUnsafe[v] = true;
    }
  }
  if (anyDry) { ctx.dryRun = false; slot.effective = primaryEff; }
  return anyDry;
}
export function scorePart(slot: TeamMember, action: Action, effective: StatRow, pre: StatRow, constRow: StatRow | null,
    anyDry: boolean): number[] {
  const at = slot.lastAt!;
  if (!anyDry) return scoreVariants(slot, action, at, effective, pre, constRow);
  const variantAvg: number[] = [];
  for (let v = 0; v < slot.variants.length; v++) {
    variantAvg.push(slot.variantDry[v] ? avgOf(action, slot.variantEff[v]!) : scoreVariant(slot, v, action, at,
      effective, pre));
  }
  return variantAvg;
}
// The real build's afterAction runs first, from the banked fight. A variant it would run
// differently for reruns it dry from that same fight, then the real result is put back.
export function scoreWithAfter(state: State, slot: TeamMember, action: Action, effective: StatRow, pre: StatRow,
    constRow: StatRow | null, anyDry: boolean): number[] {
  const variantAt = slot.lastAt!, variantEff = slot.variantEff;
  ctx.guarded = true;
  const [banked, done] = (state.snapshots ??= [new FightSnapshot(state), new FightSnapshot(state)]);
  const replay4 = replay.length;
  const post4 = slot.post4;
  post4.set(effective);
  banked.take(state);
  ctx.mutHash = 0;
  ctx.recording = true;
  ctx.readPhase = READ_AFTER;
  actionHook(action.afterActionFn, 5);
  runPhase(5, false);
  ctx.recording = false;
  ctx.buff = null;
  const primaryHash = ctx.mutHash;
  const pure = !anyDry && !readAny(variantAt.union, READ_AFTER);
  const variantAvg = pure ? scoreVariants(slot, action, variantAt, effective, pre, constRow) : [];
  let anyDone = false;
  for (let v = 0; v < slot.variants.length && !pure; v++) {
    const eff = (variantEff[v] ??= statRow());
    const diff = variantAt.diffs[v]!, vbase = variantAt.bases[v]!;
    const dry = slot.variantDry[v]!;
    if (!dry && !readAny(diff, READ_AFTER)) {
      variantAvg.push(scoreVariant(slot, v, action, variantAt, effective, pre));
      continue;
    }
    if (!dry) {
      sparseRow(diff, vbase, eff, post4, pre, 0, replay4);
      if (resourceMoved(diff, eff, post4)) slot.variantUnsafe[v] = true;
    }
    if (!anyDone) { anyDone = true; done.take(state); ctx.dryRun = true; }
    slot.effective = eff;
    banked.restore(state);
    ctx.mutHash = 0;
    ctx.stacks = -1;
    actionHook(action.afterActionFn, 5);
    runPhase(5, false);
    if (ctx.mutHash !== primaryHash) slot.variantUnsafe[v] = true;
    variantAvg.push(avgOf(action, eff));
  }
  if (anyDone) { ctx.dryRun = false; done.restore(state); ctx.buff = null; slot.effective = effective; }
  ctx.guarded = false;
  return variantAvg;
}
export function anyNonZero(list: number[]): boolean {
  for (let i = 0; i < list.length; i++) if (list[i] !== 0) return true;
  return false;
}
export function avgOf(action: Action, eff: StatRow): number {
  factorsOf(ONE, 0, action.scaling, eff);
  return avgFromFactors(ONE, 0, action.scaling, action.mv);
}
export function factorsOf(out: Float64Array, k: number, scaling: Scaling | null, eff: StatRow): void {
  damageFactorsInto(
    out, k, scaling, eff,
    scaling === Scaling.Atk ? foldStat(eff, Stat.BaseAtk, Stat.BonusAtk, Stat.FlatAtk) : 0,
    scaling === Scaling.Hp ? foldStat(eff, Stat.BaseHp, Stat.BonusHp, Stat.FlatHp) : 0,
    scaling === Scaling.Def ? foldStat(eff, Stat.BaseDef, Stat.BonusDef, Stat.FlatDef) : 0,
    eff[Stat.Amp]!, eff[SUBTYPE_AMP_INDEX]!, eff[Stat.DmgBonus]!,
    eff[SUBTYPE_CRIT_RATE_INDEX]!, eff[SUBTYPE_CRIT_DMG_INDEX]!,
    eff[SUBTYPE_UNIQUE_AMP1_INDEX]!, eff[SUBTYPE_UNIQUE_AMP2_INDEX]!, eff[SUBTYPE_DAMAGE_REDUCE_INDEX]!,
    enemyRes(), enemyDef()
  );
}
// The same additions in the same order as a run wearing the piece, so floats match to the bit.
export function sparseRow(diff: number[], vbase: StatRow, eff: StatRow, from: StatRow, pre: StatRow, k0: number,
    k1: number): void {
  eff.set(from);
  chainJournal();
  const value = replay.value;
  for (let d = 0; d < diff.length; d++) {
    const i = diff[d]!;
    let x = pre[i]! + vbase[i]!;
    for (let k = chainHeadOf(i); k >= 0 && k < k1; k = chainNext[k]!) if (k >= k0) x = x + value[k]!;
    eff[i] = x;
  }
}
export let chainNext = new Int32Array(256);
export const chainHead = new Int32Array(64), chainHeadKey = new Int32Array(64);
export let chainKey = 0, chainLen = -1, chainStamp = -1;
export function chainJournal(): void {
  const n = replay.length;
  if (chainStamp === ctx.readStamp && chainLen === n) return;
  chainStamp = ctx.readStamp;
  chainLen = n;
  chainKey++;
  if (chainNext.length < n) chainNext = new Int32Array(n * 2);
  const index = replay.index;
  for (let k = n - 1; k >= 0; k--) {
    const i = index[k]!;
    chainNext[k] = chainHeadKey[i] === chainKey ? chainHead[i]! : -1;
    chainHead[i] = k;
    chainHeadKey[i] = chainKey;
  }
}
export const chainHeadOf = (i: number): number => (chainHeadKey[i] === chainKey ? chainHead[i]! : -1);
export const RESOURCE_LIST = Int32Array.from(RESOURCE_STATS);
export const DAMAGE_READS: Record<Scaling, boolean[]> = (() => {
  const atk = [Stat.BaseAtk, Stat.BonusAtk, Stat.FlatAtk], hp = [Stat.BaseHp, Stat.BonusHp, Stat.FlatHp],
    def = [Stat.BaseDef, Stat.BonusDef, Stat.FlatDef];
  const never = [Stat.ER, Stat.HealingBonus, Stat.HealingReceived, BASIC_DMG_BONUS_INDEX, ...RESOURCE_STATS];
  const reads = (...skip: number[]): boolean[] => {
    const row = Array.from(ZERO_STATS, () => true);
    for (const i of [...never, ...skip]) row[i] = false;
    return row;
  };
  const statless = reads(...atk, ...hp, ...def);
  return {
    [Scaling.Fixed]: Array.from(ZERO_STATS, () => false), [Scaling.Atk]: reads(...hp, ...def),
    [Scaling.Hp]: reads(...atk, ...def), [Scaling.Def]: reads(...atk, ...hp), [Scaling.Dot]: statless,
    [Scaling.Tune]: statless, [Scaling.Concord]: statless,
  };
})();
export const patchAt: number[] = [], patchWas: number[] = [];
export let variantMoved = false;
export function variantFactors(slot: TeamMember, v: number, scaling: Scaling | null, diff: number[], vbase: StatRow,
  from: StatRow, pre: StatRow,
  out: Float64Array, k: number): boolean {
  chainJournal();
  const value = replay.value, k1 = replay.length;
  const reads = scaling === null ? null : DAMAGE_READS[scaling]!;
  let moved = false, dealt = false;
  for (let d = 0; d < diff.length; d++) {
    const i = diff[d]!;
    let x = pre[i]! + vbase[i]!;
    for (let j = chainHeadOf(i); j >= 0 && j < k1; j = chainNext[j]!) x = x + value[j]!;
    patchAt[d] = x;
    if (x !== from[i]) {
      if (RESOURCE_MASK[i]) moved = true;
      if (reads !== null && reads[i]) dealt = true;
    }
  }
  variantMoved = moved;
  if (moved) slot.variantUnsafe[v] = true;
  if (!dealt) return false;
  for (let d = 0; d < diff.length; d++) {
    const i = diff[d]!;
    patchWas[d] = from[i]!;
    from[i] = patchAt[d]!;
  }
  factorsOf(out, k, scaling, from);
  for (let d = 0; d < diff.length; d++) from[diff[d]!] = patchWas[d]!;
  return true;
}
export const dealsPrimary = (dealt: boolean, mv: number, from: StatRow, at: VariantAt, v: number): boolean => !dealt ||
  (mv === 0 && from[Stat.AddMv] === 0 && !at.addMv[v]);
export const ONE = new Float64Array(FACTOR_COUNT);
export function scoreVariant(slot: TeamMember, v: number, action: Action, at: VariantAt, from: StatRow,
    pre: StatRow): number {
  const dealt = variantFactors(slot, v, action.scaling, at.diffs[v]!, at.bases[v]!, from, pre, ONE, 0);
  return dealsPrimary(dealt, action.mv, from, at, v) ? avgOf(action, from) : avgFromFactors(ONE, 0, action.scaling,
    action.mv);
}
export let primaryAvg = NaN;
export const clearPrimaryAvg = (): void => {
  primaryAvg = NaN;
};
export function scoreVariants(slot: TeamMember, action: Action, at: VariantAt, from: StatRow, pre: StatRow,
    base: StatRow | null): number[] {
  const n = slot.variants.length, scaling = action.scaling, mv = action.mv;
  let memo = at.memo, fresh = false;
  if (memo === null || !memoHolds(memo, scaling, from, pre, base)) {
    const prev = at.memo2;
    if (prev !== null && memoHolds(prev, scaling, from, pre, base)) {
      at.memo2 = memo;
      at.memo = memo = prev;
    } else {
      memo = keep(at, n, scaling, from, pre, base);
      fresh = true;
      factorsOf(memo.factors, n * FACTOR_COUNT, scaling, from);
      memo.unsafe.length = 0;
      for (let v = 0; v < n; v++) {
        memo.dealt[v] = variantFactors(slot, v, scaling, at.diffs[v]!, at.bases[v]!, from, pre, memo.factors,
          v * FACTOR_COUNT);
        if (variantMoved) memo.unsafe.push(v);
      }
    }
  }
  // A reused memo must still flag its unsafe variants on this run.
  if (!fresh) for (let u = 0; u < memo.unsafe.length; u++) slot.variantUnsafe[memo.unsafe[u]!] = true;
  if (!fresh && memo.out !== null && memo.mv === mv) {
    primaryAvg = memo.primary;
    return memo.out;
  }
  const f = memo.factors, primary = avgFromFactors(f, n * FACTOR_COUNT, scaling, mv);
  memo.primary = primaryAvg = primary;
  const out: number[] = [];
  for (let v = 0; v < n; v++)
    out.push(dealsPrimary(memo.dealt[v]!, mv, from, at, v) ? primary : avgFromFactors(f, v * FACTOR_COUNT, scaling,
    mv));
  memo.mv = mv;
  memo.out = out;
  return out;
}
export function memoHolds(memo: VariantMemo, scaling: Scaling | null, eff: StatRow, pre: StatRow, base: StatRow
    | null): boolean {
  if (memo.scaling !== scaling || memo.length !== replay.length) return false;
  const index = replay.index, value = replay.value;
  for (let k = 0; k < memo.length; k++) if (memo.index[k] !== index[k] || memo.value[k] !== value[k]) return false;
  if (base !== null && base === memo.base && pre === ZERO_STATS && memo.zeroPre) return true;
  const mEff = memo.eff, mPre = memo.pre;
  for (let i = 0; i < eff.length; i++) if (mEff[i] !== eff[i] || mPre[i] !== pre[i]) return false;
  return true;
}
export function keep(at: VariantAt, n: number, scaling: Scaling | null, eff: StatRow, pre: StatRow, base: StatRow
    | null): VariantMemo {
  const memo = at.memo2 ?? {
    scaling, eff: statRow(), pre: statRow(), index: [], value: [], length: 0,
      factors: new Float64Array((n + 1) * FACTOR_COUNT), dealt: [], mv: 0, out: null,
    base: null, zeroPre: false, unsafe: [], primary: 0,
  };
  at.memo2 = at.memo;
  at.memo = memo;
  memo.scaling = scaling;
  memo.out = null;
  memo.base = base;
  memo.zeroPre = pre === ZERO_STATS;
  memo.eff.set(eff);
  memo.pre.set(pre);
  const len = replay.length;
  for (let k = 0; k < len; k++) {
    memo.index[k] = replay.index[k]!;
    memo.value[k] = replay.value[k]!;
  }
  memo.length = len;
  return memo;
}
export function resourceMoved(diff: number[], eff: StatRow, from: StatRow): boolean {
  for (let d = 0; d < diff.length; d++) { const i = diff[d]!; if (RESOURCE_MASK[i] && eff[i] !== from[i]) return true; }
  return false;
}
export const RESOURCE_MASK: boolean[] = Array.from(ZERO_STATS, () => false);
for (const s of RESOURCE_STATS) RESOURCE_MASK[s] = true;
// A swapped piece stands at the held one's position, so the additions run in a real run's order.
function constBaseOf(slot: TeamMember, swaps: readonly PieceSwap[] | null): StatRow {
  const live = slot.effective;
  slot.effective = statRow();
  ctx.inConst = true;
  try {
    for (let q = 0; q < 3; q++) {
      const list = capList[q]!, counts = capCounts[q]!, hooks = capHooks[q]![6]!;
      for (let i = 0, m = hooks.length; i < m; i++) {
        const k = hooks[i]!;
        let gear = list[k]!;
        if (swaps) gear = swapped(gear, swaps);
        ctx.buff = gear; ctx.stacks = counts[k]!;
        gear.constantStatsFn!();
      }
    }
  } finally {
    ctx.inConst = false;
  }
  const base = slot.effective;
  slot.effective = live;
  return base;
}
// A cached hit also replays what a real call leaves behind: the write count and the current Gear.
interface CachedBase { row: StatRow; wrote: number; buff: Gear | null; stacks: number; }
interface Roster { any: boolean; bases: Map<string, CachedBase>; plain: Map<number, CachedBase>; variants: Map<string,
  Map<number, VariantAt>>; }
const ROSTERS = new Map<string, Roster>();
let rosterBases = 0;
const SLOT_ROSTERS = new WeakMap<TeamMember, { version: number; roster: Roster; }>();
function rosterOf(slot: TeamMember): Roster {
  const known = SLOT_ROSTERS.get(slot);
  if (known && known.version === ctx.constVersion) return known.roster;
  let key = "", any = false;
  for (let q = 0; q < 3; q++) {
    const list = capList[q]!, counts = capCounts[q]!, hooks = capHooks[q]![6]!;
    for (let i = 0; i < hooks.length; i++) key += `${list[hooks[i]!]!.engineId}x${counts[hooks[i]!]!},`;
    if (hooks.length) any = true;
    key += "|";
  }
  if (rosterBases > 50000) {
    ROSTERS.clear();
    rosterBases = 0;
  }
  let roster = ROSTERS.get(key);
  if (!roster) ROSTERS.set(key, (roster = { any, bases: new Map(), plain: new Map(), variants: new Map() }));
  SLOT_ROSTERS.set(slot, { version: ctx.constVersion, roster });
  return roster;
}
export function cachedBase(slot: TeamMember, swaps: readonly PieceSwap[] | null): StatRow {
  const roster = rosterOf(slot);
  const plain = swaps === null;
  const key = plain ? "" : `${ctx.tagWord}#${swapKey(swaps)}`;
  let hit = plain ? roster.plain.get(ctx.tagWord) : roster.bases.get(key);
  if (hit === undefined) {
    const wrote = ctx.wrote;
    const row = constBaseOf(slot, swaps);
    hit = { row, wrote: ctx.wrote - wrote, buff: roster.any ? ctx.buff : null, stacks: ctx.stacks };
    if (plain) roster.plain.set(ctx.tagWord, hit);
    else roster.bases.set(key, hit);
    rosterBases++;
    return row;
  }
  ctx.wrote += hit.wrote;
  if (hit.buff) {
    ctx.buff = hit.buff;
    ctx.stacks = hit.stacks;
  }
  return hit.row;
}
export function variantBasesOf(slot: TeamMember): VariantAt {
  const roster = rosterOf(slot);
  if (slot.variantRoster !== roster) {
    const key = (slot.variantKey ??= slot.variants.map(swapKey).join(","));
    let table = roster.variants.get(key);
    if (!table) roster.variants.set(key, (table = new Map()));
    slot.variantRoster = roster;
    slot.variantTable = table;
  }
  let made = slot.variantTable!.get(ctx.tagWord);
  if (made) return made;
  const base = slot.constBase.get(ctx.tagWord)!;
  made = { bases: [], diffs: [], union: [], addMv: [], memo: null, memo2: null };
  for (let v = 0; v < slot.variants.length; v++) {
    const vbase = cachedBase(slot, slot.variants[v]!), diff: number[] = [];
    for (let i = 0; i < vbase.length; i++) if (vbase[i] !== base[i]) diff.push(i);
    made.bases.push(vbase);
    made.diffs.push(diff);
    made.addMv.push(diff.includes(Stat.AddMv));
    for (const i of diff) if (!made.union.includes(i)) made.union.push(i);
  }
  slot.variantTable!.set(ctx.tagWord, made);
  rosterBases++;
  return made;
}
function swapped(gear: Gear, swaps: readonly PieceSwap[]): Gear {
  for (const [from, to] of swaps) if (gear === from) return to;
  return gear;
}
const swapKey = (swaps: readonly PieceSwap[]): string => swaps.map(([from, to]) => `${from.engineId}>${to.engineId}`)
  .join("+");
