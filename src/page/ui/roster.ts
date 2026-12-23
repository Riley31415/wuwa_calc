import { solvedRows } from "../model.js";
import type { TeamRow } from "../model.js";
import type { Filters } from "../game/picks.js";
import { watchTeamLinks } from "./banners.js";

watchTeamLinks();

export const dprOf = (sectionTotals: number[]): number =>
  Math.floor(sectionTotals.reduce((a, b) => a + b, 0) / Math.max(1, sectionTotals.length));

const builds = new Map<string, TeamRow | null>();
export const clearBuilds = (): void => builds.clear();
export function buildOf(teamKey: string, filters: Filters): TeamRow | null {
  if (!builds.has(teamKey)) builds.set(teamKey, solvedRows(teamKey, filters)[0] ?? null);
  return builds.get(teamKey)!;
}
