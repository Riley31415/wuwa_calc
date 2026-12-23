import { EnemyStat, Stat } from "./stats.js";
import type { Scaling } from "./stats.js";

export const RESONATOR_LEVEL = 90;
export const ENEMY_DEF = 1592, OWN_DEF = 800 + 8 * RESONATOR_LEVEL;
export const ENEMY_MAX_OFFTUNE = 392_000;
// At the resonator's level.
export const DOT_CONSTANT = 3674, TUNE_CONSTANT = 10027;

// What a hit is paid of each stat, then the part of some that came under a tag of their own.
export type StatRow = readonly number[];
export const enum Part {
  SubtypeAmp = EnemyStat.DefReduce + 1,
  BasicDmgBonus,
  SubtypeCritRate,
  SubtypeCritDmg,
  SubtypeUniqueAmp1,
  SubtypeUniqueAmp2,
  SubtypeDamageReduce,
}

// A total a hair under a whole number is that number.
const floored = (n: number): number => Math.floor(n + 1e-7);
export const foldStat = (stats: StatRow, base: Stat, bonus: Stat, flat: Stat): number => {
  const whole = floored(stats[base]!);
  return whole + floored(whole * stats[bonus]! / 100) + stats[flat]!;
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
  uniqueAmp1: number;
  uniqueAmp2: number;
  reduce: number;
  matrix: number;
  crit: number;
}
// What each of a hit's stats multiplies it by, for a page to name: the damage itself is the engine's.
export function damageFactors(stats: StatRow, scaling: Scaling, finalStat: number): DamageFactors {
  const dot = scaling === "Dot", tune = scaling === "Tune" || scaling === "Concord";
  const part = (whole: Stat, own: Part): number => stats[dot ? own : whole]! / 100;
  const special = dot || tune;
  const critDmg = special ? stats[Part.SubtypeCritDmg]! / 100 || 1 : stats[Stat.CritDmg]! / 100;
  const critRate = Math.min(1, stats[special ? Part.SubtypeCritRate : Stat.CritRate]! / 100);
  return {
    finalStat: Math.floor(finalStat),
    amp: tune ? 1 : 1 + part(Stat.Amp, Part.SubtypeAmp),
    bonus: special ? 1 : 1 + stats[Stat.DmgBonus]! / 100,
    tuneBreakBoost: tune ? 1 + stats[Stat.TBB]! / 100 : 1,
    res: resFactorOf(effectiveRes(stats, scaling) / 100),
    uniqueAmp1: 1 + part(Stat.UniqueAmp1, Part.SubtypeUniqueAmp1),
    uniqueAmp2: 1 + part(Stat.UniqueAmp2, Part.SubtypeUniqueAmp2),
    reduce: Math.max(0, 1 - part(Stat.DamageReduce, Part.SubtypeDamageReduce)),
    matrix: dot ? 1 : 1 / (1 + stats[Stat.MatrixEqualizer]! / 100),
    crit: 1 - critRate + critDmg * critRate,
  };
}
