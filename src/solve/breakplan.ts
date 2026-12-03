/** Tune Break placement: how many ready presses each break waits out, for S0 Mornye beside a Rupture or Strain
 *  applier — searched once per team and chain levels on a reference build, so every run plays it. */
import { placedBreaks } from "../resonators/tunebreak.js";
import { MORNYE } from "../resonators/fusion/mornye.js";
import type { TeamRun } from "./teamrun.js";
import type { Member, Combo } from "./solver.js";

/** `runTeam()`, handed in by teamrun.ts: this file sits under it. */
export type Fight = (teamKey: string, members: Member[], combo: Combo[]) => TeamRun;

/** Each team and chain levels' placement, null where nothing is placed. */
const PLANS = new Map<string, readonly number[] | null>();
/** The holds a search's own runs play, in place of the team's placement. */
let trying: readonly number[] | null = null;

/** The holds `combo`'s fight plays, searched the first time its team and chain levels are asked: null for none. */
export function breakPlan(teamKey: string, members: Member[], combo: Combo[], fight: Fight): readonly number[] | null {
  if (trying) return trying;
  // her Interfered Marker's 8s rides on where the break lands; from S1 Inversion lays it for 20s, break or not
  if (!members.some((m, i) => m.loadout.resonator === MORNYE.resonator && combo[i]!.sequence === 0)) return null;
  const key = `${teamKey}|${combo.map((c) => `${c.sequence}${c.matrix ? "m" : ""}`).join(",")}`;
  let plan = PLANS.get(key);
  if (plan === undefined) {
    const found = searchBreaks(teamKey, members, referenceCombo(members, combo), fight).holds;
    PLANS.set(key, plan = found.some((h) => h > 0) ? found : null);
  }
  return plan;
}

/** The build a placement is searched on: everyone's first weapon at R1, first echo set the team allows and first main
 *  stat it takes, at `combo`'s chain levels and Matrix. A placement moves with the timeline, which builds barely do. */
function referenceCombo(members: Member[], combo: Combo[]): Combo[] {
  const team = members.map((m) => m.loadout.resonator);
  return members.map((m, i) => {
    const l = m.loadout, c = combo[i]!;
    const echo = Math.max(0, l.echoLoadouts.findIndex((e) => e.fits(team)));
    const mainstat = Math.max(0, l.mainstats.findIndex((_, k) => l.fits(echo, k)));
    const key = `ref.e${echo}.s${c.sequence}${c.matrix ? ".m" : ""}`;
    return { ...c, weapon: l.refinements[0]![0]!, echo: l.echoLoadouts[echo]!, mainstat: l.mainstats[mainstat]!,
      highSubs: false, key, build: key, group: key };
  });
}

/** One placement's fight: its DPR and each break's real frame. */
interface Trial { dpr: number; at: number[]; shifted: boolean }

/** The best-DPR placement, a break at a time (each hold 1-12 presses, at most 20s late; the rest of the roster gained
 *  nothing past that, nor from a second pass), the later breaks at their first chance. */
export function searchBreaks(teamKey: string, members: Member[], combo: Combo[], fight: Fight): {
  holds: number[]; greedy: number; best: number; runs: number } {
  const key = `${teamKey}#breaks`, seen = new Map<string, Trial | null>();
  let runs = 0;
  const trial = (holds: readonly number[]): Trial | null => {
    let end = holds.length;
    while (end > 0 && holds[end - 1] === 0) end--;
    const id = holds.slice(0, end).join(",");
    if (seen.has(id)) return seen.get(id)!;
    let out: Trial | null = null;
    trying = holds;
    runs++;
    try {
      // each placement measures its own ER requirement (keyed by the combo) off the guess the last one left
      const run = fight(key, members, combo.map((c, i) => (i ? c : { ...c, key: `${c.key}|${id}` })));
      const placed = placedBreaks(run.state!)!;
      const first = run.sectionTotals.slice(0, 4);
      const dpr = first.reduce((a, b) => a + b, 0) / Math.max(1, first.length);
      out = { dpr, at: placed.at, shifted: placed.shifted };
    } catch {
      // a placement the fight can't play is simply not one
    } finally {
      trying = null;
    }
    seen.set(id, out);
    return out;
  };
  const none = trial([]);
  if (!none || !none.shifted) return { holds: [], greedy: none?.dpr ?? 0, best: none?.dpr ?? 0, runs };
  let holds: number[] = [], best = none;
  for (let k = 0; k < best.at.length; k++) {
    const from = holds.slice();
    while (from.length <= k) from.push(0);
    // break k at its first chance, the earlier ones placed
    const soonest = best.at[k]!;
    for (let w = 1; w <= 12; w++) {
      const t = trial(from.map((h, j) => (j === k ? w : h)));
      if (!t) continue;
      // held past the fight's end, or too long: holding longer only goes further
      if (t.at.length <= k || t.at[k]! - soonest > 60 * 20) break;
      if (t.dpr > best.dpr) {
        best = t;
        holds = from.map((h, j) => (j === k ? w : h));
      }
    }
  }
  return { holds, greedy: none.dpr, best: best.dpr, runs };
}
