import { spreadOf } from "./catalog.js";
import type { Gear, Loadout, Rolled, StatLine } from "./catalog.js";
import type { Combo } from "./picks.js";
import type { TeamRun } from "./run.js";
import { scopedStat, Stat, Type } from "./stats.js";
import type { StatKey } from "./stats.js";

export interface Worn { kit: Gear[]; pieces: Gear[]; rolls: Rolled[]; prefix: string; spread: string;
  lines: StatLine[] }
const SUBSTATS: StatKey[] = [Stat.CritRate, Stat.CritDmg, Stat.ER, Stat.BonusAtk, Stat.FlatAtk, Stat.BonusHp,
  Stat.FlatHp, Stat.BonusDef, Stat.FlatDef, ...[Type.Basic, Type.Heavy, Type.Skill, Type.Liberation].map((type) =>
    scopedStat(type, Stat.DmgBonus))];
function wornBy(l: Loadout, combo: Combo, erRolls: number): Worn {
  const { weapon, echo, mainstat, matrix, sequence, highSubs } = combo, { resonator, mode, sequences } = l;
  const { rolls, prefix, name: spread } = spreadOf(l, highSubs, erRolls);
  const kit = [resonator, ...resonator.talents, matrix, mode, ...sequences.slice(0,
    sequence)].filter((g) => g !== null);
  const pieces = [weapon, echo.mainslot, ...echo.sets, echo.two, ...mainstat.pieces].filter((g) => g !== null);
  const lines = [...[...kit, ...pieces].flatMap((g) => g.stats),
    ...rolls.map(({ key, value, count }): StatLine => [key, value * count])];
  const byCount = [...rolls].sort((a, b) => b.count - a.count || SUBSTATS.indexOf(a.key) - SUBSTATS.indexOf(b.key));
  return { kit, pieces, rolls: byCount, prefix, spread, lines };
}
export function wornIn({ members, combo, fight }: TeamRun, i: number): Worn {
  const worn = combo[i]!;
  return wornBy(members[i]!.loadout, worn, fight?.erRolls[i]?.[worn.highSubs ? 1 : 0] ?? 0);
}
