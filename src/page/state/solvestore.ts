import { unpack } from "../../solve/shipped.js";
import type { PackedSave } from "../../solve/shipped.js";
import { defaultFilters, AXES, costLevel, member, axisOpen, eligibleWeapons, sequenceLevels, shownWeapons, refineLevels, shownExtraLevels, filterSignature, bestKey, picksKey } from "../../solve/solver.js";
import type { Pick, SolveSave, Member, Filters, TeamCost, ScopedCompare, Solved } from "../../solve/solver.js";
import { teamAt } from "../../resonators/teams.js";
import { TUNE_BREAK_ENEMY } from "../../engine/def/tunebreak.js";
import { bestPicks, picksCache, results, filters, TEAMS } from "../model.js";

const SOLVES_KEY = "wuwa.solves.v1";
let buildStamp: string | null = null;
let kitStamps: Record<string, string> | null = null;
type DevSave = SolveSave & { kits?: Record<string, string>; };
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
  const roster = team.loadouts.map((l) => l.resonator);
  return picks.length === team.loadouts.length && picks.every((p, i) => {
    const l = team.loadouts[i]!;
    return p.weapon < l.weapons.length && p.refine < (l.refinements[p.weapon]?.length ?? 0) &&
      !!l.echoLoadouts[p.echo]?.fits(roster) && p.mainstat < l.mainstats.length && l.fits(p.echo, p.mainstat)
      && p.sequence >= l.minSequence && p.rotation < l.rotationsAt(p.sequence).length;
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
  return solved.scores.every((s) => s.bySlot.every(([n]) => names.has(n)) &&
    dps.every((d) => s.bySlot.some(([n]) => n === d)));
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
    !(solved.hidden ?? []).every((r) => picksFit(key, r))) return false;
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
      const res = await fetch(`./dist/solves/${file}`, { cache: "no-cache" });
      if (!res.ok) continue;
      const saved = unpack((await res.json()) as PackedSave);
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

export async function loadSolves(): Promise<void> {
  const restore = (saved: DevSave): void => {
    if (saved.stamp !== buildStamp) return;
    const kitsSame = (key: string): boolean => !kitStamps || !!teamAt(key.split("|")[0]!)?.loadouts
      .every((l) => saved.kits?.[l.resonator.name] === kitStamps![l.resonator.name]);
    const moved = movedTeams(saved.solves);
    for (const [k, v] of saved.solves) {
      if (v.scores.some((s) => s.error !== undefined)) continue;
      if (kitsSame(k) && !moved.has(k.split("|")[0]!) && solveFits(k, v)) {
        bestPicks.set(k, v);
        restoredSolves = true;
      }
    }
    for (const [k, v] of saved.picks) if (kitsSame(k) && !moved.has(k.split("|")[0]!) && picksFit(k, v) &&
        levelsFit(k, v)) {
      picksCache.set(k, v);
      restoredSolves = true;
    }
  };
  try {
    const live = await fetch("/__solvestamp", { cache: "no-store" }).catch(() => null);
    if (live?.ok) {
      const dev = (await live.json()) as { global: string; kits: Record<string, string>; };
      buildStamp = `dev:${dev.global}`;
      kitStamps = dev.kits;
    } else {
      const idx = await fetch("./dist/solves/index.json", { cache: "no-cache" });
      if (!idx.ok) return;
      const meta = (await idx.json()) as { stamp: string; states: Record<string, string | string[]>; };
      buildStamp = meta.stamp;
      shippedStates = meta.states;
      await loadShipped(filters);
    }
    const raw = localStorage.getItem(SOLVES_KEY);
    if (raw) restore(JSON.parse(raw) as SolveSave);
  } catch {}
}

export function saveSolves(): void {
  if (buildStamp === null || !solvesDirty) return;
  solvesDirty = false;
  try {
    const save: DevSave = {
      stamp: buildStamp,
      solves: [...bestPicks].filter(([k, v]) => !shippedKeys.has(k) && !v.scores.some((s) => s.error !== undefined)),
      picks: [...picksCache],
      ...(kitStamps ? { kits: kitStamps } : {}),
    };
    localStorage.setItem(SOLVES_KEY, JSON.stringify(save));
  } catch {}
}
export function storeSolved(teamKey: string, solved: Solved, f: Filters = filters): void {
  bestPicks.set(bestKey(teamKey, TEAMS[teamKey]!, f), solved);
  // Picks cached from a solve that threw would skip the search that throws, and read as solved
  if (solved.scores.some((s) => s.error !== undefined)) picksCache.delete(picksKey(teamKey, TEAMS[teamKey]!, f));
  else picksCache.set(picksKey(teamKey, TEAMS[teamKey]!, f), solved.picks);
  solvesDirty = true;
}
