import { placedBreaks } from "../engine/def/tunebreak.js";
import { MORNYE } from "../resonators/fusion/mornye.js";
import type { TeamRun } from "./teamrun.js";
import type { Member, Combo } from "./solver.js";

export type Fight = (teamKey: string, members: Member[], combo: Combo[]) => TeamRun;

const PLANS = new Map<string, readonly number[] | null>();
let trying: readonly number[] | null = null;

export function breakPlan(teamKey: string, members: Member[], combo: Combo[], fight: Fight): readonly number[] | null {
  if (trying) return trying;
  // Only at S0 does her Interfered Marker (8s) ride on where the break lands: from S1 Inversion
  // lays it for 20s, break or not.
  if (!members.some((m, i) => m.loadout.resonator === MORNYE.resonator && combo[i]!.sequence === 0)) return null;
  const key = `${teamKey}|${combo.map((c) => `${c.sequence}.${c.rotation}${c.matrix ? "m" : ""}`).join(",")}`;
  let plan = PLANS.get(key);
  if (plan === undefined) {
    const found = searchBreaks(teamKey, members, referenceCombo(members, combo), fight).holds;
    PLANS.set(key, plan = found.some((h) => h > 0) ? found : null);
  }
  return plan;
}

function referenceCombo(members: Member[], combo: Combo[]): Combo[] {
  const team = members.map((m) => m.loadout.resonator);
  return members.map((m, i) => {
    const l = m.loadout, c = combo[i]!;
    const echo = Math.max(0, l.echoLoadouts.findIndex((e) => e.fits(team)));
    const mainstat = Math.max(0, l.mainstats.findIndex((_, k) => l.fits(echo, k)));
    const key = `ref.e${echo}.s${c.sequence}.o${c.rotation}${c.matrix ? ".m" : ""}`;
    return { ...c, weapon: l.refinements[0]![0]!, echo: l.echoLoadouts[echo]!, mainstat: l.mainstats[mainstat]!,
      highSubs: false, key, build: key, group: key };
  });
}

interface Trial { dpr: number; at: number[]; shifted: boolean }

// Greedy, a break at a time: holds past 12 presses or 20s, or a second pass, gained nothing.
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
      const run = fight(key, members, combo.map((c, i) => (i ? c : { ...c, key: `${c.key}|${id}` })));
      const placed = placedBreaks(run.state!)!;
      const first = run.sectionTotals.slice(0, 4);
      const dpr = first.reduce((a, b) => a + b, 0) / Math.max(1, first.length);
      out = { dpr, at: placed.at, shifted: placed.shifted };
    } catch {} finally {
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
    const soonest = best.at[k]!;
    for (let w = 1; w <= 12; w++) {
      const t = trial(from.map((h, j) => (j === k ? w : h)));
      if (!t) continue;
      if (t.at.length <= k || t.at[k]! - soonest > 60 * 20) break;
      if (t.dpr > best.dpr) {
        best = t;
        holds = from.map((h, j) => (j === k ? w : h));
      }
    }
  }
  return { holds, greedy: none.dpr, best: best.dpr, runs };
}
