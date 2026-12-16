/** The stat writes and reads a hook makes: `addStat`, compiled stat lines, `getStat`. */
import { foldStat } from "../score/damage.js";
import type { Gear, StatLine } from "../def/gear.js";
import type { TeamMember } from "../state/member.js";
import { SUBTYPE_AMP_INDEX, SUBTYPE_CRIT_RATE_INDEX, SUBTYPE_CRIT_DMG_INDEX, SUBTYPE_UNIQUE_AMP1_INDEX, SUBTYPE_UNIQUE_AMP2_INDEX, SUBTYPE_DAMAGE_REDUCE_INDEX, BASIC_DMG_BONUS_INDEX } from "../state/row.js";
import type { StatRow } from "../state/row.js";
import { ctx, recordWrite, moved, recordRead } from "../state/runtime.js";
import { Stat, tagBand, scopedStat, SUBTYPE_BITS, Type } from "../def/stats.js";
import type { EnemyStat, Tag, StatKey } from "../def/stats.js";

/** This buff's own stack count — frozen at the start of the phase (see `capture()`), not a live
 *  re-read. A buff that revokes itself in `updateBuffs()` still reports its true held count to its own
 *  `applyStats()` this same action, matching the old engine's `apply(ctx, stacks)` — `stacks` was a
 *  parameter bound once, never re-read mid-action either.
 *
 *  Carried alongside `ctx.buff` rather than looked up in a frozen Map: the engine walks the
 *  held roster one gear at a time and already knows each one's frozen count as it goes, so handing
 *  that count over directly removes the only reason that Map had to exist. -1 means "no phase is
 *  running" — a display() called outside one falls back to the live count. */
export function frozenStacks(): number {
  return ctx.stacks >= 0 ? ctx.stacks : ctx.slot!.stacksOf(ctx.buff!);
}
/** One addition into `effective`, journaled while the applyStats phase is being recorded. */
function write(effective: StatRow, index: number, value: number): void {
  effective[index] = effective[index]! + value;
  ctx.wrote++;
  if (ctx.recording) recordWrite(index, value);
  if (ctx.trackWrites) moved.at[index] = moved.key;
}
/** Shared write path for addStat()/addEnemyStat() — pushes the trace entry and bumps the running
 *  total, keyed off whatever string the caller already resolved (plain or scoped). Source (which
 *  Gear) and owner (whose *kit* granted it — `State.sourceOf`, not whoever's turn it happens to
 *  be) are read off the "current" pointers, not passed in — every call site stays exactly as
 *  terse as before, but the report can still trace every value back to what granted it and colour
 *  it by that kit. Falls back to whoever's actually acting only if this Gear was somehow never
 *  attributed (shouldn't happen — every grant path calls `attribute()`). */
export function pushStat(stat: Stat | EnemyStat, tag: Tag | undefined, value: number): void {
  const slot = ctx.slot!;

  // The formula-facing total: an unscoped contribution always counts, a scoped one only when its
  // own tag is the action's in that band — `ctx.tagWord` masked to the tag's six bits is the
  // tag itself. Folding that test in here is what lets `get()` and the snapshot's own `stat()`
  // be a single read rather than a re-sum over every scope.
  if (tag === undefined || (ctx.tagWord & tagBand(tag)) === tag) {
    write(slot.effective, stat, value);
    if (tag !== undefined) writeSplits(slot.effective, stat, tag, value);
  }

  if (ctx.tracing) traceEntry(slot, tag === undefined ? stat : scopedStat(tag, stat), value);
}
/** A matched scoped line's own subtotals beside its stat. The part of an amplification scoped to a
 *  Negative Status (see SUBTYPE_AMP_INDEX) — only an amplification that carried a scope at all
 *  reaches here, so it costs nothing on the ordinary path — and the same for crit, the only crit a
 *  dot/tune row reads, and the scoped unique amps and Damage Reduce, the only ones a dot row reads;
 *  and the Basic-scoped part of DMG Bonus (see BASIC_DMG_BONUS_INDEX). */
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
/** A Gear's `stats` lines compiled once (gear.ts's `Buff`): each stat, value, tag (0 for none) and the
 *  band that tag is tested in — what `payLines()` adds, in order. */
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
/** `addStat()` for each of `lines` (times `n` where `perStack`): the very additions in the very order,
 *  with the checks a held buff's own lines never need made once — the generic path while tracing.
 *  Run on every hit a buff pays on. */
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
/** The scoped running total and the per-entry record the report's own hover panels read, traced
 *  only. `toString()`, not `.name` directly — a maxStacks > 1 Gear reads "Name xN" (see Gear's own
 *  toString()), so those panels show the stack count behind every value. */
function traceEntry(slot: TeamMember, key: StatKey, value: number): void {
  slot.entries.push({
    stat: key, value,
    source: ctx.buff?.toString() ?? "",
    owner: (ctx.buff && ctx.state!.sourceOf.get(ctx.buff)) ?? slot.name ?? null,
    gear: ctx.buff ?? null,
  });
  slot.totals.set(key, (slot.totals.get(key) ?? 0) + value);
}
/** Contribute a personal stat — optionally scoped (`addStat(Stat.DmgBonus, 12, Attribute.Havoc)`).
 *  For the attacker's own line only; a debuff that changes the *enemy's* own stat (Res Reduce,
 *  Def Reduce) is `addEnemyStat()` instead, below. */
export function addStat(stat: Stat, value: number, tag?: Tag): void {
  pushStat(stat, tag, value);
}
/** Contribute to an `EnemyStat` — a real debuff on the target (Res Reduce, Def Reduce) that every
 *  attacker reads identically, not a personal modifier. Its own function (not `addStat`) so a kit
 *  can't reach for `Stat.ResIgnore`-style attacker-side stats when it actually means a target-side
 *  one, or vice versa — same split as the two enums themselves (see `EnemyStat` in stats.ts). Still
 *  folds into the acting resonator's own running totals underneath, same as any other enemy
 *  debuff (`State.enemyStacks`'s own gear runs through this same acting slot every action, so
 *  every attacker ends up reading the identical number). */
export function addEnemyStat(stat: EnemyStat, value: number, tag?: Tag): void {
  pushStat(stat, tag, value);
}
/** Running total for the action being evaluated, including any scoped variant matching it — one
 *  lookup, since `pushStat()` already folded every matching scope in as it was written. */
export function getStat(stat: Stat): number {
  if (ctx.recording) recordRead(stat);
  return ctx.slot!.effective[stat]!;
}
export function pct(stat: Stat): number { return getStat(stat) / 100; }
/** The acting resonator's final ATK, HP or DEF (named by its `Stat.Base*`), folded as the engine
 *  folds it — for a kit that converts off the whole stat (Jingran's HP steps). */
export function finalStat(base: Stat.BaseAtk | Stat.BaseHp | Stat.BaseDef): number {
  const bonus = Stat.BonusAtk + base, flat = Stat.FlatAtk + base;
  if (ctx.recording) {
    recordRead(base);
    recordRead(bonus);
    recordRead(flat);
  }
  return foldStat(ctx.slot!.effective, base, bonus, flat);
}
/** The Basic Attack DMG Bonus alone — every `addStat(Stat.DmgBonus, n, Type.Basic)` this action
 *  counted, and nothing plain or element-scoped. The one scoped subtotal kept outside tracing
 *  (see state.ts's own BASIC_DMG_BONUS_INDEX); 0 on an action the scope didn't match. */
export function basicDmgBonus(): number {
  if (ctx.recording) recordRead(BASIC_DMG_BONUS_INDEX);
  return ctx.slot!.effective[BASIC_DMG_BONUS_INDEX]!;
}
/** `asSource(gear, () => addStat(stat, value, tag))` with no closure to allocate — for a hook paying
 *  on every hit. */
export function addStatAs(gear: Gear, stat: Stat, value: number, tag?: Tag): void {
  const prev = ctx.buff, prevStacks = ctx.stacks;
  ctx.buff = gear;
  ctx.stacks = -1;
  try { pushStat(stat, tag, value); } finally { ctx.buff = prev; ctx.stacks = prevStacks; }
}
