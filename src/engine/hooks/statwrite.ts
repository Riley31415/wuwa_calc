import { foldStat } from "../score/damage.js";
import type { Gear, StatLine, Trigger } from "../def/gear.js";
import type { TeamMember } from "../state/member.js";
import { SUBTYPE_AMP_INDEX, SUBTYPE_CRIT_RATE_INDEX, SUBTYPE_CRIT_DMG_INDEX, SUBTYPE_UNIQUE_AMP1_INDEX, SUBTYPE_UNIQUE_AMP2_INDEX, SUBTYPE_DAMAGE_REDUCE_INDEX, BASIC_DMG_BONUS_INDEX } from "../state/row.js";
import type { StatRow } from "../state/row.js";
import { ctx, recordWrite, moved } from "../state/runtime.js";
import { Stat, STAT_NAME, tagBand, scopedStat, SUBTYPE_BITS, Type } from "../def/stats.js";
import type { EnemyStat, Tag, StatKey } from "../def/stats.js";

// Frozen at the phase's start: a buff that revoked itself this action still pays its full count.
// -1 means no phase is running, so the live count is read.
export function frozenStacks(): number {
  return ctx.stacks >= 0 ? ctx.stacks : ctx.slot!.stacksOf(ctx.buff!);
}
export const atStacks = (n: number): Trigger => () => frozenStacks() >= n;
function write(effective: StatRow, index: number, value: number): void {
  effective[index] = effective[index]! + value;
  ctx.wrote++;
  if (ctx.recording) recordWrite(index, value);
  if (ctx.trackWrites) moved.at[index] = moved.key;
}
export function pushStat(stat: Stat | EnemyStat, tag: Tag | undefined, value: number): void {
  const slot = ctx.slot!;

  if (tag === undefined || (ctx.tagWord & tagBand(tag)) === tag) {
    write(slot.effective, stat, value);
    if (tag !== undefined) writeSplits(slot.effective, stat, tag, value);
  }

  if (ctx.tracing) traceEntry(slot, tag === undefined ? stat : scopedStat(tag, stat), value);
}
function writeSplits(effective: StatRow, stat: Stat | EnemyStat, tag: Tag, value: number): void {
  if ((tag & SUBTYPE_BITS) !== 0) {
    if (stat === Stat.Amp) write(effective, SUBTYPE_AMP_INDEX, value);
    else if (stat === Stat.CritRate) write(effective, SUBTYPE_CRIT_RATE_INDEX, value);
    else if (stat === Stat.CritDmg) write(effective, SUBTYPE_CRIT_DMG_INDEX, value);
    else if (stat === Stat.UniqueAmp1) write(effective, SUBTYPE_UNIQUE_AMP1_INDEX, value);
    else if (stat === Stat.UniqueAmp2) write(effective, SUBTYPE_UNIQUE_AMP2_INDEX, value);
    else if (stat === Stat.DamageReduce) write(effective, SUBTYPE_DAMAGE_REDUCE_INDEX, value);
  }
  if (stat === Stat.DmgBonus && tag === Type.Basic) write(effective, BASIC_DMG_BONUS_INDEX, value);
}
export interface CompiledLines { stats: Int32Array; values: Float64Array; tags: Int32Array; bands: Int32Array; }
export function compileLines(lines: readonly StatLine[]): CompiledLines {
  const n = lines.length;
  const out: CompiledLines = { stats: new Int32Array(n), values: new Float64Array(n), tags: new Int32Array(n),
    bands: new Int32Array(n) };
  lines.forEach(([stat, value, tag], i) => {
    out.stats[i] = stat;
    out.values[i] = value;
    out.tags[i] = tag ?? 0;
    out.bands[i] = tag === undefined ? 0 : tagBand(tag);
  });
  return out;
}
// pushStat() inlined, as this runs on every hit: keep both adding the same values in order.
export function payLines(lines: CompiledLines, perStack: boolean, n: number): void {
  const { stats, values, tags, bands } = lines;
  if (ctx.tracing) {
    for (let i = 0; i < stats.length; i++) pushStat(stats[i]!, tags[i]! || undefined, perStack ? values[i]! * n
      : values[i]!);
    return;
  }
  const effective = ctx.slot!.effective, word = ctx.tagWord;
  for (let i = 0; i < stats.length; i++) {
    const tag = tags[i]!;
    if (tag !== 0 && (word & bands[i]!) !== tag) continue;
    const stat = stats[i]!, value = perStack ? values[i]! * n : values[i]!;
    write(effective, stat, value);
    if (tag !== 0) writeSplits(effective, stat, tag, value);
  }
}
function traceEntry(slot: TeamMember, key: StatKey, value: number): void {
  slot.entries.push({
    stat: key, value,
    source: ctx.buff?.toString() ?? "",
    owner: (ctx.buff && ctx.state!.sourceOf.get(ctx.buff)) ?? slot.name ?? null,
    gear: ctx.buff ?? null,
  });
  slot.totals.set(key, (slot.totals.get(key) ?? 0) + value);
}
export function addStat(stat: Stat, value: number, tag?: Tag): void {
  pushStat(stat, tag, value);
}
export function addEnemyStat(stat: EnemyStat, value: number, tag?: Tag): void {
  pushStat(stat, tag, value);
}
function read(index: number): number {
  if (!ctx.converting || !ctx.buff!.statReads.includes(index)) {
    throw new Error(`${ctx.buff?.name ?? "?"}: reads ${STAT_NAME[index as Stat] ?? "Basic Dmg Bonus"} — only `
      + `convertStats/lateConvertStats read a stat, one listed in \`readsStats\``);
  }
  return ctx.slot!.effective[index]!;
}
export function getStat(stat: Stat): number { return read(stat); }
export function pct(stat: Stat): number { return getStat(stat) / 100; }
export function finalStat(base: Stat.BaseAtk | Stat.BaseHp | Stat.BaseDef): number {
  const bonus = Stat.BonusAtk + base, flat = Stat.FlatAtk + base;
  read(base);
  return foldStat(ctx.slot!.effective, base, bonus, flat);
}
export function basicDmgBonus(): number { return read(BASIC_DMG_BONUS_INDEX); }
export function addStatAs(gear: Gear, stat: Stat, value: number, tag?: Tag): void {
  const prev = ctx.buff, prevStacks = ctx.stacks;
  ctx.buff = gear;
  ctx.stacks = -1;
  try { pushStat(stat, tag, value); } finally { ctx.buff = prev; ctx.stacks = prevStacks; }
}
