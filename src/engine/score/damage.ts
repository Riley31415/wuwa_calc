import type { Action } from "../def/action.js";
import { Stat, EnemyStat, Scaling, MV_UNIT } from "../def/stats.js";
import type { StatRow } from "../state/row.js";

export interface Snapshot {
  action: Action;
  stat(key: Stat | EnemyStat): number;
  stats: StatRow;
  atk: number;
  hp: number;
  def: number;
  amp: number;
  subtypeAmp: number;
  subtypeCritRate: number;
  subtypeCritDmg: number;
  subtypeUniqueAmp1: number;
  subtypeUniqueAmp2: number;
  subtypeDamageReduce: number;
  dmgBonus: number;
  enemyRes: number;
  enemyDef: number;
}

export const RESONATOR_LEVEL = 90;

// A 4-cost enemy's bar (3- and 1-cost ones are lower), x10000.
export const ENEMY_MAX_OFFTUNE = 392_000;

const DOT_BY_LEVEL = [
  11, 11, 12, 12, 13, 14, 14, 15, 15, 16, 17, 17, 18, 19, 20, 20, 21, 22, 23, 24,
  27, 31, 35, 38, 42, 45, 49, 53, 56, 60, 63, 65, 68, 70, 73, 75, 78, 80, 83, 85,
  99, 114, 128, 143, 157, 172, 186, 200, 215, 229, 245, 259, 275, 290, 305, 320, 335, 350, 365, 380,
  443, 505, 568, 630, 693, 755, 818, 880, 943, 1005, 1105, 1205, 1305, 1405, 1505, 1605, 1705, 1805, 1905, 2005,
  2171, 2338, 2505, 2672, 2839, 3006, 3173, 3340, 3507, 3674, 3715, 3755, 3796, 3837, 3878, 3919, 3959, 4000, 4041,
  4082,
];

// By resonator level, times the enemy's max off-tune: each is n / 392000 cut to 15 digits, so the
// product is rounded. Levels 2 and 4 are speculative.
const TUNE_BY_LEVEL = [
  0.000079081632653, 0.000084183673469, 0.000089285714286, 0.000089285714286, 0.000089285714286,
  0.000094387755102, 0.000099489795918, 0.000104591836735, 0.000109693877551, 0.000114795918367,
  0.000125, 0.000130102040816, 0.000137755102041, 0.000142857142857, 0.000147959183673,
  0.000155612244898, 0.000163265306122, 0.000168367346939, 0.000178571428571, 0.000211734693878,
  0.000252551020408, 0.000267857142857, 0.000283163265306, 0.000295918367347, 0.000334183673469,
  0.000349489795918, 0.000397959183673, 0.000454081632653, 0.000484693877551, 0.000533163265306,
  0.000584183673469, 0.000630102040816, 0.000678571428571, 0.000729591836735, 0.000780612244898,
  0.000831632653061, 0.000882653061224, 0.000936224489796, 0.000992346938776, 0.001048469387755,
  0.001061224489796, 0.001140306122449, 0.001216836734694, 0.001298469387755, 0.001400510204082,
  0.001535714285714, 0.001678571428571, 0.001834183673469, 0.002, 0.002176020408163,
  0.002364795918367, 0.002566326530612, 0.00277806122449, 0.003005102040816, 0.003244897959184,
  0.0035, 0.003770408163265, 0.004053571428571, 0.004354591836735, 0.004673469387755,
  0.005007653061224, 0.005362244897959, 0.005734693877551, 0.006125, 0.006535714285714,
  0.006969387755102, 0.007420918367347, 0.007897959183673, 0.008395408163265, 0.008918367346939,
  0.009464285714286, 0.010035714285714, 0.010632653061224, 0.011257653061224, 0.011910714285714,
  0.012589285714286, 0.013298469387755, 0.014038265306122, 0.014808673469388, 0.015609693877551,
  0.01644387755102, 0.017313775510204, 0.018214285714286, 0.01915306122449, 0.020127551020408,
  0.021140306122449, 0.022188775510204, 0.02327806122449, 0.024408163265306, 0.025579081632653,
];

const OLD_TUNE_BY_LEVEL = [
  0.000079477599, 0.000084438532, 0.000089340976, 0.000089771389, 0.000089712757,
  0.000094505245, 0.000099726371, 0.000104890178, 0.000109998241, 0.000115052083,
  0.000125232136, 0.000130153036, 0.000137818172, 0.000143089339, 0.000148308886,
  0.000155768935, 0.000163611726, 0.00016865827, 0.000178620511, 0.000211824688,
  0.0002527404, 0.000267931112, 0.000283423567, 0.000296134553, 0.000334570451,
  0.0003495518, 0.000398241082, 0.000454263326, 0.000484854374, 0.000533581431,
  0.000584442305, 0.000630203019, 0.000678957212, 0.000729828774, 0.000780701229,
  0.000831995298, 0.00088287934, 0.000936255787, 0.000992509271, 0.001048738612,
  0.00106125634, 0.001140399864, 0.001216918907, 0.00129851653, 0.001400815288,
  0.00153599567, 0.001678958625, 0.0018343942, 0.002000192932, 0.002176250307,
  0.002364822726, 0.002566568766, 0.002778237024, 0.003005177757, 0.003244918086,
  0.003500040655, 0.003770785253, 0.004053938945, 0.004354741549, 0.004673793314,
  0.005007892219, 0.005362582738, 0.005735041589, 0.006125115496, 0.006536027269,
  0.006969466407, 0.007421145687, 0.007897968969, 0.008395655414, 0.008918463698,
  0.009464350412, 0.01003606575, 0.01063267337, 0.01125798866, 0.0119110599,
  0.01258949951, 0.01329853744, 0.01403830191, 0.01480892225, 0.01560981234,
  0.01644396755, 0.01731399621, 0.01821430927, 0.01915319941, 0.02012756472,
  0.02114033041, 0.02218912119, 0.02327824995, 0.02440849083, 0.025579218,
];

export const DOT_CONSTANT = DOT_BY_LEVEL[RESONATOR_LEVEL - 1]!;
export const TUNE_CONSTANT = Math.round(TUNE_BY_LEVEL[RESONATOR_LEVEL - 1]! * ENEMY_MAX_OFFTUNE);

export const mvPercent = (snapshot: Snapshot): number =>
  (snapshot.action.mv + snapshot.stats[Stat.AddMv]!)
  * (1 + snapshot.stats[Stat.MulMv]! / 100);

const notDotFor = (snapshot: Snapshot): number =>
  (snapshot.action.scaling !== Scaling.Dot ? 1 : 0);

// The game floors the reduced DEF, then subtracts the pen (off base) unfloored.
const shredOf = (stats: StatRow, notDot: number, base: number): number =>
  1 - ((1 - notDot * stats[Stat.DefIgnore]! / 100) * (Math.floor(base * (1 - stats[EnemyStat.DefReduce]! / 100))
    - base * notDot * stats[Stat.DefPen]! / 100)) / base;
const resOf = (stats: StatRow, notDot: number, enemyRes: number): number =>
  (enemyRes / 100 - stats[Stat.ResIgnore]! / 100 * notDot - stats[EnemyStat.ResReduce]! / 100) * 100;
const resFactorFrom = (finalRes: number): number =>
  (finalRes < 0 ? 1 - finalRes / 2
    : finalRes < 0.8 ? 1 - finalRes
    : 1 / (1 + 5 * finalRes));
    
export const OWN_DEF = 800 + RESONATOR_LEVEL * 8;
const defFactorFrom = (finalDef: number): number => OWN_DEF / (OWN_DEF + finalDef);

export function effectiveShred(snapshot: Snapshot): number {
  return shredOf(snapshot.stats, notDotFor(snapshot), snapshot.enemyDef);
}

export function effectiveRes(snapshot: Snapshot): number {
  return resOf(snapshot.stats, notDotFor(snapshot), snapshot.enemyRes);
}

export function resFactorOf(snapshot: Snapshot): number {
  return resFactorFrom(effectiveRes(snapshot) / 100);
}

export function defFactorOf(snapshot: Snapshot): number {
  return defFactorFrom((1 - effectiveShred(snapshot)) * snapshot.enemyDef);
}

export interface DamageFactors {
  scaling: Scaling | null;
  finalMv: number;
  finalStat: number;
  ampFactor: number;
  bonusFactor: number;
  tbbFactor: number;
  resFactor: number;
  defFactor: number;
  uniqueAmp1Factor: number;
  uniqueAmp2Factor: number;
  reduceFactor: number;
  matrixFactor: number;
  critFactor: number;
  critMult: number;
  noCrit: number;
  crit: number;
  avg: number;
}

export function damageFactors(snapshot: Snapshot): DamageFactors {
  const { action } = snapshot;
  const s = (k: Stat) => snapshot.stats[k]! / 100;
  const { scaling } = action;

  if (scaling === null) {
    return {
      scaling: null, finalMv: 0, finalStat: 0,
      ampFactor: 1, bonusFactor: 1, tbbFactor: 1, resFactor: 1, defFactor: 1, uniqueAmp1Factor: 1, uniqueAmp2Factor: 1,
      reduceFactor: 1, matrixFactor: 1,
      critFactor: 1, critMult: 1,
      noCrit: 0, crit: 0, avg: 0,
    };
  }

  if (scaling === Scaling.Fixed) {
    return {
      scaling, finalMv: action.mv / MV_UNIT, finalStat: 100,
      ampFactor: 1, bonusFactor: 1, tbbFactor: 1, resFactor: 1, defFactor: 1, uniqueAmp1Factor: 1, uniqueAmp2Factor: 1,
      reduceFactor: 1, matrixFactor: 1,
      critFactor: 1, critMult: 1,
      noCrit: Math.floor(action.mv / MV_UNIT), crit: Math.floor(action.mv / MV_UNIT),
        avg: Math.floor(action.mv / MV_UNIT),
    };
  }

  const notDot = scaling !== Scaling.Dot ? 1 : 0;
  const notTune = scaling !== Scaling.Tune && scaling !== Scaling.Concord ? 1 : 0;

  const finalStat = Math.floor(
    scaling === Scaling.Atk ? snapshot.atk
    : scaling === Scaling.Hp ? snapshot.hp
    : scaling === Scaling.Def ? snapshot.def
    : scaling === Scaling.Dot ? DOT_CONSTANT
    : notTune === 0 ? TUNE_CONSTANT
    : NaN
  );

  const finalMv = mvPercent(snapshot) / (100 * MV_UNIT);

  const ampFactor = 1 + ((notDot ? snapshot.amp : snapshot.subtypeAmp) / 100) * notTune;
  const bonusFactor = 1 + (snapshot.dmgBonus / 100) * notDot * notTune;
  const tbbFactor = 1 + (snapshot.stats[Stat.TBB]! / 100) * (1 - notTune);
  const resFactor = resFactorOf(snapshot);
  const defFactor = scaling === Scaling.Concord ? 1 : defFactorOf(snapshot);
  const uniqueAmp1Factor = 1 + (notDot ? s(Stat.UniqueAmp1) : snapshot.subtypeUniqueAmp1 / 100);
  const uniqueAmp2Factor = 1 + (notDot ? s(Stat.UniqueAmp2) : snapshot.subtypeUniqueAmp2 / 100);
  const reduceFactor = Math.max(0, 1 - (notDot ? s(Stat.DamageReduce) : snapshot.subtypeDamageReduce / 100));
  const matrixFactor = 1 / (1 + notDot * s(Stat.MatrixEqualizer));

  const special = !(notDot * notTune);
  const critMult = special ? (snapshot.subtypeCritDmg ? snapshot.subtypeCritDmg / 100 : 1) : s(Stat.CritDmg);
  const cr = special ? snapshot.subtypeCritRate / 100 : s(Stat.CritRate);
  const critFactor = cr >= 1 ? critMult : (1 - cr) + critMult * cr;

  const noCrit = finalMv * finalStat * ampFactor * bonusFactor * tbbFactor
    * resFactor * defFactor * uniqueAmp1Factor * uniqueAmp2Factor * reduceFactor * matrixFactor;

  // The game floors the number it deals; the factors stay exact.
  return {
    scaling, finalMv, finalStat,
    ampFactor, bonusFactor, tbbFactor, resFactor, defFactor, uniqueAmp1Factor, uniqueAmp2Factor, reduceFactor,
    matrixFactor,
    critFactor, critMult,
    noCrit: Math.floor(noCrit),
    crit: Math.floor(noCrit * critMult),
    avg: Math.floor(noCrit * critFactor),
  };
}

export const foldStat = (stats: StatRow, base: Stat, bonus: Stat, flat: Stat): number => {
  const b = Math.floor(stats[base]!);
  return b + Math.floor(b * stats[bonus]! / 100) + stats[flat]!;
};

const F_ADD_MV = 0, F_MUL_MV = 1, F_STAT = 2, F_AMP = 3, F_BONUS = 4, F_TBB = 5, F_RES = 6, F_DEF = 7, F_UA1 = 8,
  F_UA2 = 9, F_REDUCE = 10, F_MATRIX = 11, F_CRIT = 12;
export const FACTOR_COUNT = 13;

// The same expressions in the same order as `damageFactors()`, so both round alike.
export function damageFactorsInto(
  out: Float64Array, at: number, scaling: Scaling | null, stats: StatRow, atk: number, hp: number, def: number,
  amp: number, subtypeAmp: number, dmgBonus: number, subtypeCritRate: number, subtypeCritDmg: number,
  subtypeUniqueAmp1: number, subtypeUniqueAmp2: number, subtypeDamageReduce: number, enemyRes: number, enemyDef: number,
): void {
  if (scaling === null || scaling === Scaling.Fixed) return;
  const notDot = scaling !== Scaling.Dot ? 1 : 0;
  const notTune = scaling !== Scaling.Tune && scaling !== Scaling.Concord ? 1 : 0;
  out[at + F_STAT] = Math.floor(
    scaling === Scaling.Atk ? atk
    : scaling === Scaling.Hp ? hp
    : scaling === Scaling.Def ? def
    : scaling === Scaling.Dot ? DOT_CONSTANT
    : notTune === 0 ? TUNE_CONSTANT
    : NaN
  );
  out[at + F_ADD_MV] = stats[Stat.AddMv]!;
  out[at + F_MUL_MV] = 1 + stats[Stat.MulMv]! / 100;
  out[at + F_AMP] = 1 + ((notDot ? amp : subtypeAmp) / 100) * notTune;
  out[at + F_BONUS] = 1 + (dmgBonus / 100) * notDot * notTune;
  out[at + F_TBB] = 1 + (stats[Stat.TBB]! / 100) * (1 - notTune);
  out[at + F_RES] = resFactorFrom(resOf(stats, notDot, enemyRes) / 100);
  out[at + F_DEF] = scaling === Scaling.Concord ? 1 : defFactorFrom((1 - shredOf(stats, notDot, enemyDef)) * enemyDef);
  out[at + F_UA1] = 1 + (notDot ? stats[Stat.UniqueAmp1]! : subtypeUniqueAmp1) / 100;
  out[at + F_UA2] = 1 + (notDot ? stats[Stat.UniqueAmp2]! : subtypeUniqueAmp2) / 100;
  out[at + F_REDUCE] = Math.max(0, 1 - (notDot ? stats[Stat.DamageReduce]! : subtypeDamageReduce) / 100);
  out[at + F_MATRIX] = 1 / (1 + notDot * stats[Stat.MatrixEqualizer]! / 100);
  const special = !(notDot * notTune);
  const critMult = special ? (subtypeCritDmg ? subtypeCritDmg / 100 : 1) : stats[Stat.CritDmg]! / 100;
  const cr = special ? subtypeCritRate / 100 : stats[Stat.CritRate]! / 100;
  out[at + F_CRIT] = cr >= 1 ? critMult : (1 - cr) + critMult * cr;
}

export function avgFromFactors(f: Float64Array, at: number, scaling: Scaling | null, mv: number): number {
  if (scaling === null) return 0;
  if (scaling === Scaling.Fixed) return Math.floor(mv / MV_UNIT);
  const finalMv = (mv + f[at + F_ADD_MV]!) * f[at + F_MUL_MV]! / (100 * MV_UNIT);
  const noCrit = finalMv * f[at + F_STAT]! * f[at + F_AMP]! * f[at + F_BONUS]! * f[at + F_TBB]!
    * f[at + F_RES]! * f[at + F_DEF]! * f[at + F_UA1]! * f[at + F_UA2]! * f[at + F_REDUCE]!
    * f[at + F_MATRIX]!;
  return Math.floor(noCrit * f[at + F_CRIT]!);
}
