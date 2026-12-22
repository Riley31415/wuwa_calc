import { Buff } from "../engine/def/gear.js";
import type { StatLine } from "../engine/def/gear.js";
import { Stat, Type, scopedStat, statLabel } from "../engine/def/stats.js";
import type { StatKey, Tag } from "../engine/def/stats.js";

const ROLL_BUFFS = new WeakMap<Spread, Buff[]>();
export const substatRollBuffs = (spread: Spread): Buff[] => ROLL_BUFFS.get(spread) ?? [];
const rollBuffsOf = (prefix: string, counts: Map<Substat, number>, p: number): Buff[] =>
  [...counts].sort((a, b) => b[1] - a[1] || a[0] - b[0])
    .flatMap(([s, n]) => {
      const { stat, tag } = ROLL[s];
      const value = rollAt(s, p);
      const line: StatLine = tag === undefined ? [stat, value] : [stat, value, tag];
      const name = `${prefix} - ${statLabel(tag === undefined ? stat : scopedStat(tag, stat))}`;
      return Array.from({ length: n }, () => new Buff({ name, stats: [line] }));
    });

export enum Substat { CritRate, CritDmg, Er, AtkPct, FlatAtk, HpPct, FlatHp, DefPct, FlatDef, Basic, Heavy, Skill,
  Liberation }

const PCT = [6.4, 7.1, 7.9, 8.6, 9.4, 10.1, 10.9, 11.6];
const WEIGHTS = [7, 8, 21, 25, 18, 15, 6, 3];
const CRIT_WEIGHTS = [70, 70, 70, 24, 24, 24, 9, 9];

const ROLL: Record<Substat, { stat: Stat; tag?: Tag; values: number[]; weights: number[]; label: string }> = {
  [Substat.CritRate]: { stat: Stat.CritRate, values: [6.3, 6.9, 7.5, 8.1, 8.7, 9.3, 9.9, 10.5], weights: CRIT_WEIGHTS,
    label: "Crit Rate" },
  [Substat.CritDmg]: { stat: Stat.CritDmg, values: [12.6, 13.8, 15, 16.2, 17.4, 18.6, 19.8, 21], weights: CRIT_WEIGHTS,
    label: "Crit Dmg" },
  [Substat.Er]: { stat: Stat.ER, values: [6.8, 7.6, 8.4, 9.2, 10, 10.8, 11.6, 12.4], weights: WEIGHTS, label: "ER" },
  [Substat.AtkPct]: { stat: Stat.BonusAtk, values: PCT, weights: WEIGHTS, label: "ATK" },
  [Substat.FlatAtk]: { stat: Stat.FlatAtk, values: [30, 40, 50, 60], weights: [7, 54, 39, 3], label: "ATK" },
  [Substat.HpPct]: { stat: Stat.BonusHp, values: PCT, weights: WEIGHTS, label: "HP" },
  [Substat.FlatHp]: { stat: Stat.FlatHp, values: [320, 360, 390, 430, 470, 510, 540, 580], weights: WEIGHTS,
    label: "HP" },
  [Substat.DefPct]: { stat: Stat.BonusDef, values: [8.1, 9, 10, 10.9, 11.8, 12.8, 13.8, 14.7], weights: WEIGHTS,
    label: "DEF" },
  [Substat.FlatDef]: { stat: Stat.FlatDef, values: [40, 50, 60, 70], weights: [15, 46, 33, 9], label: "DEF" },
  [Substat.Basic]: { stat: Stat.DmgBonus, tag: Type.Basic, values: PCT, weights: WEIGHTS, label: "Basic" },
  [Substat.Heavy]: { stat: Stat.DmgBonus, tag: Type.Heavy, values: PCT, weights: WEIGHTS, label: "Heavy" },
  [Substat.Skill]: { stat: Stat.DmgBonus, tag: Type.Skill, values: PCT, weights: WEIGHTS, label: "Skill" },
  [Substat.Liberation]: { stat: Stat.DmgBonus, tag: Type.Liberation, values: PCT, weights: WEIGHTS,
    label: "Liberation" },
};

export const rollSpread = (s: Substat): Readonly<typeof ROLL[Substat]> => ROLL[s];

export const rollLine = (s: Substat, value: number): StatLine => {
  const { stat, tag } = ROLL[s];
  return tag === undefined ? [stat, value] : [stat, value, tag];
};

export class Spread {
  constructor(readonly name: string, readonly rolls: readonly (readonly [Substat, number])[]) {}
}

const rollsAt = (counts: Map<Substat, number>, p: number): [Substat, number][] =>
  [...counts].flatMap(([s, n]) => Array.from({ length: n }, (): [Substat, number] => [s, rollAt(s, p)]));

export const rolledPiece = (name: string, lines: readonly (readonly [Substat, number])[]): Spread => new Spread(name,
  lines);

export const rollAt = (s: Substat, p: number): number => {
  const { values, weights } = ROLL[s];
  const target = p * weights.reduce((a, b) => a + b, 0);
  let seen = 0;
  for (let i = 0; i < values.length; i++) {
    seen += weights[i]!;
    if (seen >= target) return values[i]!;
  }
  return values[values.length - 1]!;
};

const SHAPE = [5, 5, 2, 2, 2];

// [ER rolls, ER's place in the priority order, the shape worn]. The third ER roll is bought off
// the second-best stat; a bar that needs more than three wants an ER 3-cost instead.
const PROMOTIONS: [number, number, number[]][] = [[2, 2, SHAPE], [3, 2, [5, 4, 3, 2, 2]]];

export class ErSpread {
  readonly tiers: { rolls: number; piece: Spread }[];
  readonly named: Substat[];
  readonly noEr: Spread | null;

  constructor(named: Substat[], tiers: { rolls: number; piece: Spread }[], noEr: Spread | null = null) {
    this.named = named;
    this.tiers = tiers;
    this.noEr = noEr;
  }

  at(rolls: number): Spread {
    return (this.tiers.find((t) => t.rolls >= rolls) ?? this.tiers[this.tiers.length - 1]!).piece;
  }
}

export function spreadCounts(named: readonly Substat[], shape: readonly number[] = SHAPE): Map<Substat, number> {
  const counts = new Map<Substat, number>();
  named.slice(0, shape.length).forEach((s, i) => counts.set(s, shape[i]!));
  for (let s = Substat.CritRate; s <= Substat.Liberation; s++) if (!counts.has(s)) counts.set(s, 1);
  return counts;
}

function spreadPiece(named: Substat[], shape: number[] = SHAPE, ownEr = false): Spread {
  const counts = spreadCounts(named, shape);
  const labels = [...new Set(named.slice(0, shape.length)
    .filter((s) => s > Substat.CritDmg && (s !== Substat.Er || ownEr))
    .map((s) => ROLL[s].label))];
  const piece = new Spread(`ChemX32 - ${labels.join(" ")}`, rollsAt(counts, 0.5));
  ROLL_BUFFS.set(piece, rollBuffsOf("ChemX32", counts, 0.5));
  return piece;
}

export const litStats = (maxEnergy: number): StatKey[] => (maxEnergy ? [Stat.ER] : []);

// The highest percentile at which an ER roll still lands on 10%.
const HIGH_PERCENTILE = ROLL[Substat.Er].weights.filter((_, i) => ROLL[Substat.Er].values[i]! <= 10)
  .reduce((a, b) => a + b, 0)
  / ROLL[Substat.Er].weights.reduce((a, b) => a + b, 0);

const ER_ROLL = rollAt(Substat.Er, 0.5), HIGH_ER_ROLL = rollAt(Substat.Er, HIGH_PERCENTILE);
export const erRollValue = (highSubs = false): number => (highSubs ? HIGH_ER_ROLL : ER_ROLL);

export const tierRoll = (s: Substat, highSubs: boolean): number => rollAt(s, highSubs ? HIGH_PERCENTILE : 0.5);

export function substats(sub1: Substat, sub2: Substat, sub3: Substat, sub4: Substat, sub5: Substat,
    sub6: Substat): ErSpread {
  const named = [sub1, sub2, sub3, sub4, sub5, sub6];
  if (new Set(named).size !== 6) throw new Error(`substats(${named.join(", ")}): six distinct stats`);
  const own = named.indexOf(Substat.Er);
  const held = own < 0 ? 1 : SHAPE[own]!;
  const rest = named.filter((s) => s !== Substat.Er);
  const tiers = [{ rolls: held, piece: spreadPiece(named, SHAPE, own >= 0) }];
  for (const [rolls, place, shape] of PROMOTIONS) {
    if (rolls > held) tiers.push({ rolls, piece: spreadPiece([...rest.slice(0, place), Substat.Er,
      ...rest.slice(place)].slice(0, 5), shape, own >= 0) });
  }
  return new ErSpread(named, tiers);
}

const HIGH_SHAPE = [5, 5, 5, 4, 3, 2, 1];

// [ER rolls, ER's place in `HIGH_SHAPE`]
const HIGH_PROMOTIONS: [number, number][] = [[1, 6], [2, 5], [3, 4], [4, 3]];

function highPiece(named: Substat[], extras: Substat[], ownEr = false): Spread {
  const counts = new Map<Substat, number>();
  named.forEach((s, i) => counts.set(s, HIGH_SHAPE[i] ?? 1));
  for (const [s, n] of counts)
    if (n > 5) throw new Error(`highSubs(): ${ROLL[s].label} rolls ${n} times, a build has five echoes`);
  const labels = [...new Set(named.filter((s) => s > Substat.CritDmg && !extras.includes(s) && (s !== Substat.Er ||
    ownEr))
    .map((s) => ROLL[s].label))];
  const piece = new Spread(`High Invest - ${labels.join(" ")}`, rollsAt(counts, HIGH_PERCENTILE));
  ROLL_BUFFS.set(piece, rollBuffsOf("High Invest", counts, HIGH_PERCENTILE));
  return piece;
}

export function highSubs(sub1: Substat, sub2: Substat, sub3: Substat, sub4: Substat, sub5: Substat, sub6: Substat,
    sub7: Substat): ErSpread {
  const named = [sub1, sub2, sub3, sub4, sub5, sub6, sub7];
  if (new Set(named).size !== 7) throw new Error(`highSubs(${named.join(", ")}): seven distinct stats`);
  const own = named.indexOf(Substat.Er);
  if (own >= 0) return new ErSpread(named, [{ rolls: HIGH_SHAPE[own]!, piece: highPiece(named, [sub6, sub7], true) }]);
  const six = named.slice(0, 6);
  return new ErSpread(named, HIGH_PROMOTIONS.map(([rolls, place]) => (
    { rolls, piece: highPiece([...six.slice(0, place), Substat.Er, ...six.slice(place)], [sub6, sub7]) })),
  highPiece(named, [sub6, sub7]));
}
