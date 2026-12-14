/** A stat row: every stat by index, plus the split slots `pushStat()` derives. */
import type { Gear } from "../def/gear.js";
import { STAT_COUNT } from "../def/stats.js";
import type { StatKey } from "../def/stats.js";

/** One stat contribution, tagged with what granted it and who was acting — `addStat()` fills
 *  `source`/`owner` in automatically from the "current" pointers, so no call site anywhere has
 *  to pass them. Feeds the report's own hover-trace panels (runtime.ts's `ctx.tracing()`/`explain()`).
 *  `gear` is what contributed the value — the same Gear `source` names, kept as the object so the
 *  report can ask what granted *it* (`State.grantedBy`). Trace-only, like the entry itself. */
export interface StatEntry { stat: StatKey; value: number; source: string; owner: string | null; gear: Gear | null; }
/** One slot past the real stats, holding the part of `Stat.Amp` that came in scoped to a `Subtype`.
 *  Dot damage is amplified by that part alone — a buff scoped to Aero Erosion pays into an Aero
 *  Erosion tick, plain or element-scoped amplification does not (see damage.ts's own `ampFactor`)
 *  — and by the time the formula reads `Stat.Amp` every matching scope has already been summed
 *  into it, so the split has to happen here, where the tag is still in hand. Not a `Stat` of its
 *  own: nothing grants it, `pushStat()` derives it from the ordinary `addStat(Stat.Amp, n, tag)`
 *  a kit already writes. */
export const SUBTYPE_AMP_INDEX = STAT_COUNT;
/** The slot after that: the part of `Stat.DmgBonus` that came in scoped to `Type.Basic` — what
 *  a kit means by "Basic Attack DMG Bonus from every source" (Rebecca's S6 converts 40% of it).
 *  Kept the same way as the amp split above: derived by `pushStat()` off the ordinary tagged
 *  `addStat`, only on an action the scope actually matched, and never granted directly. */
export const BASIC_DMG_BONUS_INDEX = STAT_COUNT + 1;
/** Two more after that: the parts of `Stat.CritRate` and `Stat.CritDmg` that came in scoped to a
 *  `Subtype` — the only crit a dot or tune hit reads (Hsin's S6 makes Electro Flare crit at a fixed
 *  80%/230%; everything else on the resonator's own line leaves those rows uncritting). Derived
 *  by `pushStat()` the same way as the amp split above. */
export const SUBTYPE_CRIT_RATE_INDEX = STAT_COUNT + 2;
export const SUBTYPE_CRIT_DMG_INDEX = STAT_COUNT + 3;
/** And two more: the parts of `Stat.TotalDmg` and `Stat.DamageTaken` scoped to a `Subtype` — the
 *  only "deals N% more" / "takes N% more" a dot row reads, split off exactly as the amp above. */
export const SUBTYPE_TOTAL_DMG_INDEX = STAT_COUNT + 4;
export const SUBTYPE_DAMAGE_TAKEN_INDEX = STAT_COUNT + 5;
/** And the part of `Stat.Amp2` scoped to a `Subtype`, the only one a dot row reads, as for `Stat.Amp`. */
export const SUBTYPE_AMP2_INDEX = STAT_COUNT + 6;
/** One stat row: every stat plus the split slots above, indexed by the stat itself. */
export type StatRow = Float64Array;
export const STAT_ROW_LENGTH = STAT_COUNT + 7;
/** A fresh all-zero row. Untraced runs reuse each slot's rows, so only a traced run allocates per action. */
export const statRow = (): StatRow => new Float64Array(STAT_ROW_LENGTH);
/** What every action's own `effective` starts as; read-only. */
export const ZERO_STATS: StatRow = statRow();
