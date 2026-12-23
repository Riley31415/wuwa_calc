import { runOf, teamOf, unpackScore } from "../game/run.js";
import type { Score, TeamRun } from "../game/run.js";
import type { TeamRow } from "../model.js";
import { askNow } from "../state/ask.js";
import { fightOf } from "../game/trace.js";
import type { Fight, Trace } from "../game/trace.js";
import { buildReport } from "../report.js";
import type { Report } from "../report.js";

const UNFOUGHT: Fight = { sections: [[]], needs: [], erRolls: [], substats: [] };
const REPORTS = new WeakMap<Fight, Report>();

export const traceOf = ({ members, picks }: Pick<TeamRun, "members" | "picks">): Promise<Trace> =>
  askNow<Trace>({ team: teamOf(members), picks, trace: true });

const UNSCORED: Score = { dps: 0, fightTotal: 0, fightBySlot: [], sectionTotals: [], sectionBySlot: [], seconds: 0,
  sectionSeconds: [] };

// Plays a team's fight press by press, for `fightIn` and `reportOf`. One that stops has none.
export async function tracedRun({ teamKey, members, combo, picks }: TeamRow): Promise<TeamRun> {
  try {
    const trace = await traceOf({ members, picks });
    return { ...runOf(teamKey, members, combo, picks, unpackScore(trace.score)), fight: fightOf(members, trace) };
  } catch (error) {
    const said = error instanceof Error ? error.message : String(error);
    return runOf(teamKey, members, combo, picks, { ...UNSCORED, error: said });
  }
}
export const fightIn = (run: TeamRun): Fight => run.fight ?? UNFOUGHT;
export function reportOf(run: TeamRun): Report {
  const fight = fightIn(run);
  let report = REPORTS.get(fight);
  if (!report) REPORTS.set(fight, (report = buildReport(fight.sections.flat())));
  return report;
}
