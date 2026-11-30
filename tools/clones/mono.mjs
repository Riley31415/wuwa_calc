// One clone team in the terminal: its solved build, its damage by member and its first rows.
// <node 20+> tools/clones/mono.mjs [name] [cost] [rows]   e.g.   node tools/clones/mono.mjs Lupa s0r1 40
import { dist } from "./node.mjs";

// solver.js ends on a worker's `self.onmessage`
globalThis.self = globalThis;
const [name = "Lupa", cost = "s0r1", rows = "40"] = process.argv.slice(2);
const solver = await dist("src/solve/solver");
const teamrun = await dist("src/solve/teamrun");
const { ALL_TEAMS, teamKey } = await dist("tools/clones/teams");

const at = ALL_TEAMS.findIndex((t) => solver.loadoutName(t.loadouts[0]).replace(" #1", "") === name);
if (at < 0) throw new Error(`no loadout reads "${name}": ${ALL_TEAMS.map((t) => solver.loadoutName(t.loadouts[0]).replace(" #1", "")).join(", ")}`);
const members = ALL_TEAMS[at].loadouts.map((l, i) => solver.member(l, ALL_TEAMS[at].mdps[i]));

const began = Date.now();
const solved = solver.solveTeam(teamKey(at), members, { ...solver.defaultFilters(), cost });
// a solve that threw still runs on the cost's own build, for its log as far as it got
if (solved.scores[0]?.error) console.log(`solve threw: ${solved.scores[0].error}`);
const combo = solved.picks.map((p, i) => solver.comboOf(members[i].loadout, p));
const run = teamrun.runTeamTraced(teamKey(at), members, combo);

console.log(`${members.map((m) => m.name).join(" / ")} at ${cost}, solved in ${((Date.now() - began) / 1000).toFixed(1)}s`);
members.forEach((m, i) => {
  const c = combo[i];
  console.log(`  ${m.name}: S${c.sequence} ${c.weapon.name}, ${solver.echoLabel(m.loadout, c.echo)}`);
});
const dpr = run.sectionTotals.reduce((a, b) => a + b, 0) / (run.sectionTotals.length || 1);
console.log(`DPS ${Math.round(run.total)}   DPR ${Math.round(dpr)}   rotations ${run.sectionSeconds.map((s) => s.toFixed(2)).join(", ")}s`);
for (const [slot, dps] of run.bySlot) console.log(`  ${slot.padEnd(12)} ${String(Math.round(dps)).padStart(7)}`);
if (run.error) console.log(`threw: ${run.error}`);
console.log(`\nfirst ${rows} rows`);
for (const line of (run.rotationLines ?? []).flat().slice(0, Number(rows))) {
  const s = line.snap;
  console.log(`  ${(s.starts / 60).toFixed(2).padStart(6)}s  ${s.slot.padEnd(10)} ${line.id.padEnd(46)} ${Math.round(line.avg)}`);
}
