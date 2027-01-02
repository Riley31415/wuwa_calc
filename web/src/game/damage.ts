import { fight } from "./catalog.js";
import { EnemyStat, KEYED, Stat } from "./stats.js";
import type { Scaling } from "./stats.js";

export const {
  level: RESONATOR_LEVEL, enemyDef: ENEMY_DEF, ownDef: OWN_DEF, maxOfftune: ENEMY_MAX_OFFTUNE,
  // At the resonator's level.
  dot: DOT_CONSTANT, tune: TUNE_CONSTANT,
} = fight;

// What a hit is paid of each stat, then the part of its Damage Bonus that came for Basic.
export type StatRow = readonly number[];

// A total a hair under a whole number is that number.
const floored = (n: number): number => Math.floor(n + 1e-7);
export const foldStat = (stats: StatRow, base: Stat, bonus: Stat, flat: Stat): number => {
  const whole = floored(stats[base]!);
  return floored(whole + whole * stats[bonus]! / 100 + stats[flat]!);
};

const pierces = (scaling: Scaling): number => (scaling === "Dot" ? 0 : 1);
// The game floors the reduced DEF, then takes the pen (off base) unfloored.
export const effectiveShred = (stats: StatRow, scaling: Scaling): number => {
  const pierce = pierces(scaling);
  const left = Math.floor(ENEMY_DEF * (1 - stats[EnemyStat.DefReduce]! / 100))
    - ENEMY_DEF * pierce * stats[Stat.DefPen]! / 100;
  return 1 - (1 - pierce * stats[Stat.DefIgnore]! / 100) * left / ENEMY_DEF;
};
export const effectiveRes = (stats: StatRow, scaling: Scaling): number =>
  -stats[Stat.ResIgnore]! * pierces(scaling) - stats[EnemyStat.ResReduce]!;
export const defFactorOf = (stats: StatRow, scaling: Scaling): number =>
  OWN_DEF / (OWN_DEF + (1 - effectiveShred(stats, scaling)) * ENEMY_DEF);
const resFactorOf = (res: number): number => (res < 0 ? 1 - res / 2 : res < 0.8 ? 1 - res : 1 / (1 + 5 * res));

export interface DamageFactors {
  finalStat: number;
  amp: number;
  bonus: number;
  tuneBreakBoost: number;
  res: number;
  keyed: number[];
  reduce: number;
  matrix: number;
  crit: number;
}
// What each of a hit's stats multiplies it by, for a page to name: the damage itself is the engine's.
export function damageFactors(stats: StatRow, scaling: Scaling, finalStat: number): DamageFactors {
  const tune = scaling === "Tune" || scaling === "Concord";
  const special = tune || scaling === "Dot";
  const critDmg = stats[Stat.CritDmg]! / 100 || 1;
  const critRate = Math.min(1, stats[Stat.CritRate]! / 100);
  return {
    finalStat: Math.floor(finalStat),
    amp: tune ? 1 : 1 + stats[Stat.Amp]! / 100,
    bonus: special ? 1 : 1 + stats[Stat.DmgBonus]! / 100,
    tuneBreakBoost: tune ? 1 + stats[Stat.TBB]! / 100 : 1,
    res: resFactorOf(effectiveRes(stats, scaling) / 100),
    keyed: KEYED.map((stat) => 1 + stats[stat]! / 100),
    reduce: Math.max(0, 1 - stats[Stat.DamageReduce]! / 100),
    matrix: 1 / (1 + stats[Stat.MatrixEqualizer]! / 100),
    crit: 1 - critRate + critDmg * critRate,
  };
}
