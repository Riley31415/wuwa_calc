import type { TeamRun } from "../game/run.js";
import { fightIn } from "./traced.js";

// In the order the engine lists them.
const SUBSTATS = ["Crit Rate", "Crit DMG", "Energy Regen", "ATK%", "Flat ATK", "HP%", "Flat HP", "DEF%", "Flat DEF",
  "Basic", "Heavy", "Skill", "Liberation"];

export interface SubstatGain { name: string; value: number; pct: number; dmg: number }

export const substatGains = (run: TeamRun): SubstatGain[][] => fightIn(run).substats.map((own) =>
  own.map(([value, dmg], k) => ({ name: SUBSTATS[k]!, value, dmg, pct: dmg / run.fightTotal * 100 })));
