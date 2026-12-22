import { runFixed } from "../../solve/teamrun.js";
import type { TeamRun } from "../../solve/teamrun.js";
import { Gear } from "../../engine/def/gear.js";
import { addStat } from "../../engine/hooks/context.js";
import type { Stat } from "../../engine/def/stats.js";
import { Substat, rollLine, tierRoll } from "../../echoes/substats.js";

export const SUBSTAT_LABEL: Record<Substat, string> = {
  [Substat.CritRate]: "Crit Rate", [Substat.CritDmg]: "Crit DMG", [Substat.Er]: "Energy Regen",
  [Substat.AtkPct]: "ATK%", [Substat.FlatAtk]: "Flat ATK", [Substat.HpPct]: "HP%", [Substat.FlatHp]: "Flat HP",
  [Substat.DefPct]: "DEF%", [Substat.FlatDef]: "Flat DEF", [Substat.Basic]: "Basic", [Substat.Heavy]: "Heavy",
  [Substat.Skill]: "Skill", [Substat.Liberation]: "Liberation",
};

export interface SubstatGain { sub: Substat; value: number; pct: number; dmg: number }

const GAINS = new WeakMap<TeamRun, SubstatGain[][]>();
export const cachedGains = (run: TeamRun): SubstatGain[][] | undefined => GAINS.get(run);

export async function substatGains(run: TeamRun, stale: () => boolean): Promise<SubstatGain[][] | null> {
  const seen = GAINS.get(run);
  if (seen) return seen;
  const { teamKey, members, combo } = run;
  const base = runFixed(teamKey, members, combo).fightTotal;
  const out: SubstatGain[][] = [];
  for (let i = 0; i < members.length; i++) {
    await new Promise((r) => setTimeout(r));
    if (stale()) return null;
    const own: SubstatGain[] = [];
    for (let s = Substat.CritRate; s <= Substat.Liberation; s++) {
      const value = tierRoll(s, combo[i]!.highSubs);
      const [stat, v, tag] = rollLine(s, value);
      const less = new Gear({ name: "Substat Value", constantStats: () => addStat(stat as Stat, -v, tag) });
      const total = runFixed(teamKey, members, combo, members.map((_, j) => (j === i ? [less] : []))).fightTotal;
      own.push({ sub: s, value, dmg: base - total, pct: ((base - total) / base) * 100 });
    }
    out.push(own);
  }
  GAINS.set(run, out);
  return out;
}
