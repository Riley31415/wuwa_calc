import { fits, teamAt, wearable } from "../game/catalog.js";
import { defaultFilters, AXES, costLevel, member, axisOpen, eligibleWeapons, sequenceLevels, shownWeapons, refineLevels, shownExtraLevels, filterSignature, bestKey, picksKey } from "../game/picks.js";
import type { Pick, Member, Filters, TeamCost, ScopedCompare } from "../game/picks.js";
import { unpack, unpackPicks } from "../game/run.js";
import type { Packed, Solved } from "../game/run.js";
import { TUNE_BREAK_ENEMY } from "../game/trace.js";
import { bestPicks, picksCache, results, filters, TEAMS } from "../model.js";
import { engineStamp } from "./ask.js";

interface Shipped { solves: [key: string, solved: Packed][]; picks: [key: string, flat: number[]][] }
// What the browser solved itself, kept for as long as the engine is the same one.
interface Kept { engine: string; solves: [key: string, solved: Solved][]; picks: [key: string, picks: Pick[]][] }

const SOLVES_KEY = "wuwa.solves.v2";
let engine: string | null = null;
let solvesDirty = false;
let shippedStates: Record<string, string | string[]> | null = null;
const shippedFetched = new Set<string>();
const shippedFiles = new Set<string>();
const shippedKeys = new Set<string>();
export const isShipped = (k: string): boolean => shippedKeys.has(k);
let restoredSolves = false;
export function discardRestoredSolves(): boolean {
  if (!restoredSolves) return false;
  restoredSolves = false;
  bestPicks.clear(); picksCache.clear(); results.clear();
  shippedKeys.clear(); shippedStates = null; shippedFiles.clear(); shippedFetched.clear();
  try { localStorage.removeItem(SOLVES_KEY); } catch {}
  return true;
}
function filtersOfKey(key: string, members: Member[]): Filters {
  const [, cost, bits] = key.split("|");
  const f = defaultFilters();
  f.cost = cost as TeamCost;
  (bits ?? "").split(",").forEach((entry, i) => {
    const m = members[i];
    if (!m) return;
    const [head, scoped] = entry.split(":");
    const b = head!.startsWith("m") ? head!.slice(1) : head!;
    if (head!.startsWith("m")) f.matrix.push(m.loadout.resonator.name);
    AXES.forEach((a, k) => { if (b[k] === "1") f[a].push(m.loadout.resonator.name); });
    for (const s of (scoped ?? "").split(";").filter(Boolean)) {
      const [on, value, axis] = s.split("~") as [ScopedCompare["on"], string, ScopedCompare["axis"]];
      f.scoped.push({ resonator: m.loadout.resonator.name, on, value, axis });
    }
  });
  return f;
}
function picksFit(key: string, picks: Pick[]): boolean {
  const team = teamAt(key.split("|")[0]!);
  if (!team) return false;
  return picks.length === team.loadouts.length && picks.every((p, i) => {
    const l = team.loadouts[i]!;
    return p.weapon < l.weapons.length && p.refine < (l.refinements[p.weapon]?.length ?? 0) &&
      fits(l, p.echo, p.mainstat) && wearable(l.echoLoadouts[p.echo]!, team.loadouts)
      && p.sequence >= l.minSequence && p.rotation < l.rotations[p.sequence]!;
  });
}
function levelsFit(key: string, picks: Pick[]): boolean {
  const [slot, cost] = key.split("|");
  const team = teamAt(slot!);
  return !!team && picks.every((p, i) => {
    const l = team.loadouts[i]!;
    return p.sequence <= Math.max(costLevel(member(l, team.mdps[i]!), cost as TeamCost, true) ?? 0, l.minSequence);
  });
}
function namesFit(key: string, solved: Solved): boolean {
  const team = teamAt(key.split("|")[0]!);
  if (!team) return false;
  if (solved.scores.some((s) => s.error !== undefined)) return true;
  const members = team.loadouts.map((l, i) => member(l, team.mdps[i]!));
  const names = new Set([...members.map((m) => m.name), TUNE_BREAK_ENEMY.name]);
  const dps = members.filter((m) => m.mainDps).map((m) => m.name);
  return solved.scores.every((s) => s.fightBySlot.every(([n]) => names.has(n)) &&
    dps.every((d) => s.fightBySlot.some(([n]) => n === d)));
}
const movedTeams = (solves: [string, Solved][]): Set<string> => new Set(solves.filter(([k, v]) => !namesFit(k, v))
  .map(([k]) => k.split("|")[0]!));
export function solveFits(key: string, solved: Solved, f?: Filters): boolean {
  const team = teamAt(key.split("|")[0]!);
  if (!team) return false;
  if (!solved.picks.length && !solved.rows.length) return true;
  const members = team.loadouts.map((l, i) => member(l, team.mdps[i]!));
  f ??= filtersOfKey(key, members);
  if (!picksFit(key, solved.picks) || !solved.rows.every((r) => picksFit(key, r)) ||
    !solved.hidden.every((r) => picksFit(key, r))) return false;
  if (!levelsFit(key, solved.picks) || !namesFit(key, solved)) return false;
  if (solved.scores.some((s) => s.error !== undefined)) return true;
  const expected = members.reduce((n, m, i) => {
    const pairs = new Set<string>();
    const weapons = axisOpen(m, f, "weapons") ? eligibleWeapons(m, f) : [solved.picks[i]!.weapon];
    const levels = axisOpen(m, f, "sequences") ? sequenceLevels(m, f) : [solved.picks[i]!.sequence];
    for (const sequence of levels) for (const weapon of [...weapons, ...shownWeapons(m, f, weapons)]) {
      for (const refine of refineLevels(m, f, { ...solved.picks[i]!, weapon, sequence },
        weapons.includes(weapon))) pairs.add(`${sequence}.${refine}`);
    }
    if (!axisOpen(m, f, "sequences")) for (const [, refine, sequence] of shownExtraLevels(m, f, solved.picks[i]!
      .sequence)) pairs.add(`${sequence}.${refine}`);
    return n * pairs.size;
  }, 1);
  const patterns = new Set(solved.rows.map((r) => r.map((p) => `${p.sequence}.${p.refine}`).join(".")));
  return patterns.size === expected;
}
export async function loadShipped(f: Filters): Promise<void> {
  const sig = filterSignature(f);
  if (!shippedStates || shippedFetched.has(sig)) return;
  shippedFetched.add(sig);
  const entry = shippedStates[sig];
  if (!entry) return;
  for (const file of typeof entry === "string" ? [entry] : entry) {
    if (shippedFiles.has(file)) continue;
    shippedFiles.add(file);
    try {
      // "no-cache" still caches: it revalidates, and an unchanged file is a 304
      const res = await fetch(`./solves/${file}`, { cache: "no-cache" });
      if (!res.ok) continue;
      const { solves, picks } = (await res.json()) as Shipped;
      const saved = { solves: solves.map(([key, solved]): [string, Solved] => [key, unpack(solved)]),
        picks: picks.map(([key, flat]): [string, Pick[]] => [key, unpackPicks(flat)]) };
      const moved = movedTeams(saved.solves);
      for (const [k, v] of saved.solves) if (!bestPicks.has(k) && !moved.has(k.split("|")[0]!) && solveFits(k, v)) {
        bestPicks.set(k, v);
        shippedKeys.add(k);
        restoredSolves = true;
      }
      for (const [k, v] of saved.picks) if (!picksCache.has(k) && !moved.has(k.split("|")[0]!) && picksFit(k, v) &&
          levelsFit(k, v)) {
        picksCache.set(k, v);
        restoredSolves = true;
      }
    } catch {}
  }
}

function restore(saved: Kept): void {
  if (saved.engine !== engine) return;
  for (const [k, v] of saved.solves) if (solveFits(k, v)) {
    bestPicks.set(k, v);
    restoredSolves = true;
  }
  for (const [k, v] of saved.picks) if (picksFit(k, v) && levelsFit(k, v)) {
    picksCache.set(k, v);
    restoredSolves = true;
  }
}
export async function loadSolves(): Promise<void> {
  engine = await engineStamp;
  try {
    const index = await fetch("./solves/index.json", { cache: "no-cache" });
    if (index.ok) shippedStates = ((await index.json()) as { states: Record<string, string | string[]> }).states;
    await loadShipped(filters);
    const kept = localStorage.getItem(SOLVES_KEY);
    if (kept) restore(JSON.parse(kept) as Kept);
  } catch {}
}

const errored = (solved: Solved): boolean => solved.scores.some((s) => s.error !== undefined);
export function saveSolves(): void {
  if (engine === null || !solvesDirty) return;
  solvesDirty = false;
  try {
    localStorage.setItem(SOLVES_KEY, JSON.stringify({
      engine, solves: [...bestPicks].filter(([k, v]) => !shippedKeys.has(k) && !errored(v)), picks: [...picksCache],
    } satisfies Kept));
  } catch {}
}
export function storeSolved(teamKey: string, solved: Solved, f: Filters = filters): void {
  bestPicks.set(bestKey(teamKey, TEAMS[teamKey]!, f), solved);
  // Picks cached from a solve that threw would skip the search that throws, and read as solved
  if (errored(solved)) picksCache.delete(picksKey(teamKey, TEAMS[teamKey]!, f));
  else picksCache.set(picksKey(teamKey, TEAMS[teamKey]!, f), solved.picks);
  solvesDirty = true;
}
