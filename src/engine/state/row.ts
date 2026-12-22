import type { Gear } from "../def/gear.js";
import { STAT_COUNT } from "../def/stats.js";
import type { StatKey } from "../def/stats.js";

export interface StatEntry { stat: StatKey; value: number; source: string; owner: string | null; gear: Gear | null; }
// Slots past the real stats: `pushStat()` keeps the part of a stat that came in under one scope
// here, since the total has every matching scope already summed in.
export const SUBTYPE_AMP_INDEX = STAT_COUNT;
export const BASIC_DMG_BONUS_INDEX = STAT_COUNT + 1;
export const SUBTYPE_CRIT_RATE_INDEX = STAT_COUNT + 2;
export const SUBTYPE_CRIT_DMG_INDEX = STAT_COUNT + 3;
export const SUBTYPE_UNIQUE_AMP1_INDEX = STAT_COUNT + 4;
export const SUBTYPE_UNIQUE_AMP2_INDEX = STAT_COUNT + 5;
export const SUBTYPE_DAMAGE_REDUCE_INDEX = STAT_COUNT + 6;
export type StatRow = Float64Array;
export const STAT_ROW_LENGTH = STAT_COUNT + 7;
export const statRow = (): StatRow => new Float64Array(STAT_ROW_LENGTH);
export const ZERO_STATS: StatRow = statRow();
