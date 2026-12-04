/** The solved-teams cache: shipped solves, the dev build's saved ones, and whether a stored solve still fits. */
import { unpack } from "../solve/shipped.js";
import type { PackedSave } from "../solve/shipped.js";
import { defaultFilters, AXES, costLevel, member, axisOpen, eligibleWeapons, sequenceLevels, shownWeapons, refineLevels, shownExtraLevels, filterSignature, bestKey, picksKey } from "../solve/solver.js";
import type { Pick, SolveSave, Member, Filters, TeamCost, ScopedCompare, Solved } from "../solve/solver.js";
import { teamAt } from "../resonators/teams.js";
import { TUNE_BREAK_ENEMY } from "../resonators/tunebreak.js";
import { bestPicks, picksCache, results, filters, TEAMS } from "./model.js";

/* --------------------------------------------------------------- solves kept across page loads */
/** Solves are kept in sessionStorage keyed on the build: under dev.py the build is `/__solvestamp`'s
 *  hash of everything the solver reaches bar the kits, plus a hash per kit checked team by team, so
 *  a kit edit re-solves only its teams and a UI edit none; on a static host it is the shipped
 *  `dist/solves/index.json` stamp (a hash of the bundle), whose files are loaded first and
 *  sessionStorage restored on top. The calculator and tier list do not share saves; closing the tab
 *  clears them. Over quota, the save drops. */
const SOLVES_KEY = "wuwa.solves.session.v1";
const LEGACY_SOLVES_KEY = "wuwa.solves.v1";
const solveScope = document.body.classList.contains("tierpage") ? "tierlist" : "calculator";
let buildStamp: string | null = null;
/** dev.py only: resonator name -> hash of their kit, as of this page load's bundle. */
let kitStamps: Record<string, string> | null = null;
type DevSave = SolveSave & { kits?: Record<string, string>; };
type SessionSave = { scope: string; save: DevSave };
export let solvesDirty = false;
/** Shipped states as filter signature -> the files holding its keys, and what has been pulled in.
 *  More than one file when a state shares keys with another (precompute.ts solves each key once). */
let shippedStates: Record<string, string | string[]> | null = null;
const shippedFetched = new Set<string>();
const shippedFiles = new Set<string>();
/** Keys that came from shipped files — never re-saved to localStorage (tens of MB). */
const shippedKeys = new Set<string>();
/** Did solve key `k` come from a shipped file. */
export const isShipped = (k: string): boolean => shippedKeys.has(k);
let restoredSolves = false;
/** Throw away every solve not computed this session, for a restored solve that blew up past the
 *  checks. `false` if nothing was restored — the error was ours. */
export function discardRestoredSolves(): boolean {
  if (!restoredSolves) return false;
  restoredSolves = false;
  bestPicks.clear(); picksCache.clear(); results.clear();
  shippedKeys.clear(); shippedStates = null; shippedFiles.clear(); shippedFetched.clear();
  try { sessionStorage.removeItem(SOLVES_KEY); } catch { /* no storage */ }
  return true;
}
/** The filter state a `bestKey()` was made under, read back off the key. */
function filtersOfKey(key: string, members: Member[]): Filters {
  const [, cost, bits] = key.split("|");
  const f = defaultFilters();
  f.cost = cost as TeamCost;
  (bits ?? "").split(",").forEach((entry, i) => {
    const m = members[i];
    if (!m) return;
    const [head, scoped] = entry.split(":");
    // the member's own Matrix bit leads their entry, the six axis bits follow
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
  // a pick the team no longer meets the prerequisite of is stale too (`EchoLoadout.requires()`)
  const roster = team.loadouts.map((l) => l.resonator);
  return picks.length === team.loadouts.length && picks.every((p, i) => {
    const l = team.loadouts[i]!;
    return p.weapon < l.weapons.length && p.refine < (l.refinements[p.weapon]?.length ?? 0) &&
      !!l.echoLoadouts[p.echo]?.fits(roster) && p.mainstat < l.mainstats.length && l.fits(p.echo, p.mainstat)
      && p.sequence >= l.minSequence;
  });
}
/** Whether no pick sits above the chain level its key's cost can give that member (held grant or an
 *  S6-only build's floor): a pick carried over from a team now at another slot (a Rover's S6) does. */
function levelsFit(key: string, picks: Pick[]): boolean {
  const [slot, cost] = key.split("|");
  const team = teamAt(slot!);
  return !!team && picks.every((p, i) => {
    const l = team.loadouts[i]!;
    return p.sequence <= Math.max(costLevel(member(l, team.mdps[i]!), cost as TeamCost, true) ?? 0, l.minSequence);
  });
}
/** Whether a solve's scores name this team: every slot one of its members (or the tune break),
 *  every main DPS among them. A solve saved before teams were added names whoever sat there then. */
function namesFit(key: string, solved: Solved): boolean {
  const team = teamAt(key.split("|")[0]!);
  if (!team) return false;
  // a solve that threw names nobody: nothing to check it against
  if (solved.scores.some((s) => s.error !== undefined)) return true;
  const members = team.loadouts.map((l, i) => member(l, team.mdps[i]!));
  const names = new Set([...members.map((m) => m.name), TUNE_BREAK_ENEMY.name]);
  const dps = members.filter((m) => m.mainDps).map((m) => m.name);
  return solved.scores.every((s) => s.bySlot.every(([n]) => names.has(n)) &&
    dps.every((d) => s.bySlot.some(([n]) => n === d)));
}
/** The team slots a save's solves show to have moved (`namesFit`): every solve and pick it filed under
 *  them belongs to another team, the picks too, which carry no names of their own. */
const movedTeams = (solves: [string, Solved][]): Set<string> => new Set(solves.filter(([k, v]) => !namesFit(k, v))
  .map(([k]) => k.split("|")[0]!));
/** Does a solve made by other code (shipped, localStorage, a stale worker) fit this build: every
 *  pick indexes inside its loadout, every score names this team, and the rows carry exactly the
 *  sequence x rank cross `sequenceLevels()`/`refineLevels()` open now. */
export function solveFits(key: string, solved: Solved, f?: Filters): boolean {
  const team = teamAt(key.split("|")[0]!);
  if (!team) return false;
  // a team the solver dropped (an orSupport()-added one short on ER) is saved empty, and stands as solved
  if (!solved.picks.length && !solved.rows.length) return true;
  const members = team.loadouts.map((l, i) => member(l, team.mdps[i]!));
  f ??= filtersOfKey(key, members);
  if (!picksFit(key, solved.picks) || !solved.rows.every((r) => picksFit(key, r)) ||
    !(solved.hidden ?? []).every((r) => picksFit(key, r))) return false;
  if (!levelsFit(key, solved.picks) || !namesFit(key, solved)) return false;
  // a solve that threw is one row on the cost's own build, whatever the compares open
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
/** Pull in the shipped solves for one filter state, once — every file its keys were written to, and
 *  each file only the first time any state names it. Never overwrites a live solve. Each entry is
 *  checked against the filters its own key was made under, since a shared file carries another
 *  state's keys too (`solveFits` reads them back off the key). */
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
      // revalidated, not refetched: an unchanged file comes back as a 304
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
    } catch { /* missing or stale — that state solves here */ }
  }
}

export async function loadSolves(): Promise<void> {
  const restore = (saved: DevSave): void => {
    if (saved.stamp !== buildStamp) return;
    // under dev.py, a team is kept only while every member's kit hashes as it did when it was saved
    const kitsSame = (key: string): boolean => !kitStamps || !!teamAt(key.split("|")[0]!)?.loadouts
      .every((l) => saved.kits?.[l.resonator.name] === kitStamps![l.resonator.name]);
    // kit hashes miss a team list that grew around unchanged kits: the solves' names catch that
    const moved = movedTeams(saved.solves);
    for (const [k, v] of saved.solves) {
      // one saved before errored solves were left out is dropped here too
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
    try { localStorage.removeItem(LEGACY_SOLVES_KEY); } catch { /* old cache unavailable */ }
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
    const raw = sessionStorage.getItem(SOLVES_KEY);
    if (raw) {
      const cached = JSON.parse(raw) as SessionSave;
      if (cached.scope === solveScope) restore(cached.save);
      else sessionStorage.removeItem(SOLVES_KEY);
    }
  } catch { /* no stamp, no storage, or a stale shape */ }
}

export function saveSolves(): void {
  if (buildStamp === null || !solvesDirty) return;
  solvesDirty = false;
  try {
    const save: DevSave = {
      stamp: buildStamp,
      // a solve that threw is solved again next load: what threw may sit outside every stamp
      solves: [...bestPicks].filter(([k, v]) => !shippedKeys.has(k) && !v.scores.some((s) => s.error !== undefined)),
      picks: [...picksCache],
      ...(kitStamps ? { kits: kitStamps } : {}),
    };
    sessionStorage.setItem(SOLVES_KEY, JSON.stringify({ scope: solveScope, save }));
  } catch { /* over quota — solved again next load */ }
}
export function storeSolved(teamKey: string, solved: Solved, f: Filters = filters): void {
  bestPicks.set(bestKey(teamKey, TEAMS[teamKey]!, f), solved);
  // a solve that threw has no best build: kept as one, its picks would be handed back as known and skip the
  // search that throws, and the team would read as solved
  if (solved.scores.some((s) => s.error !== undefined)) picksCache.delete(picksKey(teamKey, TEAMS[teamKey]!, f));
  else picksCache.set(picksKey(teamKey, TEAMS[teamKey]!, f), solved.picks);
  solvesDirty = true;
}
