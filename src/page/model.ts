import { Rarity, Stat } from "../engine/def/stats.js";
import { menuStats } from "../engine/state/setup.js";
import { baseSequence } from "../engine/def/gear.js";
import type { Weapon } from "../engine/def/resonator.js";
import { buildReport } from "./report.js";
import type { Report } from "./report.js";
import { member, comboOf, eligibleWeapons, shownRanks, sequenceLevels, grantToOne, scopedKey, axisUsed, weaponBase, echoLabel, echoPicks, defaultFilters, bestKey, axisOpen, filterSignature, loadoutName, compares, costBuild, costRefine, standardWeapon, rankValue, rankShown } from "../solve/solver.js";
import type { Member, Combo, Pick, Filters, Solved, Axis, TeamCost, ScopedCompare } from "../solve/solver.js";
import { runTeamTraced, runFromScore, erRollsFor } from "../solve/teamrun.js";
import type { TeamRun } from "../solve/teamrun.js";
import { teamKey, ALL_TEAMS, PRIMARY_TEAM } from "../resonators/teams.js";
import { erFallback } from "../echoes/mainstats.js";

const listedMainstats = (m: Member): number => m.loadout.mainstats.filter((b) => !erFallback(b)).length;

export const TEAMS: Record<string, Member[]> = Object.fromEntries(ALL_TEAMS.map(({ loadouts, mdps }, i) => [
  teamKey(i),
  loadouts.map((l, j) => member(l, mdps[j]!)),
]));

const PRIMARY_TEAMS = new Set(PRIMARY_TEAM.flatMap((primary, i) => (primary ? [teamKey(i)] : [])));

const TWO_VIGOR = new Set(["Shorekeeper", "Mornye", "Suisui", "Lily", "Verina", "Buling", "Baizhi", "Lucielle"]);
type Role = "mdps" | "subdps" | "support";
export const roleOf = (m: Member): Role => (m.mainDps ? "mdps" : TWO_VIGOR.has(m.name) ? "support" : "subdps");

export type ResonatorFilter = "include" | "exclude";
type GearKind = "echo";

export const RESONATOR_NAME_BY_COMPACT = new Map<string, string>();
for (const members of Object.values(TEAMS)) {
  for (const m of members) {
    for (const form of [m.name, `${m.name} (support)`]) RESONATOR_NAME_BY_COMPACT.set(form.replace(/ /g, ""), m.name);
  }
}

export const RESONATOR_HUE = new Map(
  ALL_TEAMS.flatMap((t) => t.loadouts).map((l) => [l.resonator.name, l.resonator.color] as const),
);
export const FALLBACK_HUE = "#ff0000";

const SIGNATURE_HUE = new Map<string, string>([["Blazing Brilliance", "#f38b68"], ["Verity's Handle", "#6b74e8"]]);
const takesHolderHue = (w: Weapon): boolean => w.tier === Rarity.Limited || !w.decl.stats.length;
for (const pass of [true, false]) {
  for (const l of ALL_TEAMS.flatMap((t) => t.loadouts)) {
    for (const w of pass ? l.weapons.slice(0, 1) : l.weapons) {
      if (takesHolderHue(w) && !SIGNATURE_HUE.has(weaponBase(w))) SIGNATURE_HUE.set(weaponBase(w),
        l.resonator.color);
    }
  }
}
export function weaponHue(w: Weapon): string {
  if (takesHolderHue(w)) return SIGNATURE_HUE.get(weaponBase(w)) ?? FALLBACK_HUE;
  const atk = w.decl.stats.find((line) => line[0] === Stat.BaseAtk)?.[1] ?? 0;
  return atk >= 500 ? "#ffffff" : "var(--purple)";
}

export const MATRIX_RESONATORS = new Set(
  ALL_TEAMS.flatMap((t) => t.loadouts).filter((l) => l.resonator.matrix).map((l) => l.resonator.name),
);

export const resonatorFilters = new Map<string, ResonatorFilter>();
export const echoFilters = new Map<string, ResonatorFilter>();

export const buildFilters = new Map<string, ResonatorFilter>();

export const OPTION_FILTER_MAPS = { echo: echoFilters, build: buildFilters } as const;
export type OptionKind = keyof typeof OPTION_FILTER_MAPS;

export const filters: Filters = defaultFilters();

export const pinnedRows = new Set<string>();

let gearCache: { sig: string; offered: Record<GearKind, Set<string>> } | null = null;
function offeredGear(kind: GearKind, f: Filters = filters): Set<string> {
  const sig = filterSignature(f);
  if (gearCache?.sig !== sig) {
    const offered: Record<GearKind, Set<string>> = { echo: new Set() };
    for (const members of Object.values(TEAMS)) {
      for (const m of members) {
        if (axisOpen(m, f, "echoes")) for (const e of echoPicks(m, members)) offered.echo.add(echoLabel(m.loadout,
          m.loadout.echoLoadouts[e]!));
      }
    }
    gearCache = { sig, offered };
  }
  return gearCache.offered[kind];
}

export function pruneGearFilters(): void {
  for (const kind of ["echo"] as const) {
    const offered = offeredGear(kind);
    for (const key of [...OPTION_FILTER_MAPS[kind].keys()]) if (!offered.has(key)) OPTION_FILTER_MAPS[kind].delete(key);
  }
}

export function comparable(name: string, axis: Axis): boolean {
  for (const members of Object.values(TEAMS)) {
    for (const m of members) {
      if (m.name !== name) continue;
      const l = m.loadout;
      const n = axis === "weapons" ? l.weapons.length : axis === "echoes" ? echoPicks(m, members).length
        : axis === "mainstats" ? listedMainstats(m) : axis === "substats" ? 2
        : axis === "refines" ? Math.max(...l.refinements.map((r) => r.length))
        : (l.sequences.length ? l.sequences.length - Math.max(l.minSequence, l.resonator.tier === Rarity.FreeS6 ? 0
          : Math.min(baseSequence(l.resonator), l.sequences.length)) + 1 : 1);
      if (n > 1) return true;
    }
  }
  return false;
}

export const ROW_CAP = 3_000;

export const bestPicks = new Map<string, Solved>();
export const picksCache = new Map<string, Pick[]>();
export const results = new Map<string, TeamRun>();

export interface TeamRow { key: string; teamKey: string; members: Member[]; combo: Combo[]; }

export let visibleRows: TeamRow[] = [];
export const setVisibleRows = (rows: TeamRow[]): void => { visibleRows = rows; };

const namesHold = (map: Map<string, ResonatorFilter>, names: string[]): boolean =>
  [...map].every(([name, mode]) => names.includes(name) === (mode === "include"));

const NAMES_LONGEST = [...RESONATOR_HUE.keys()].sort((a, b) => b.length - a.length);
export const tagOwner = (tag: string): string => NAMES_LONGEST.find((n) => tag === n || tag.startsWith(`${n} `)) ?? tag;
export function parseTag(tag: string): { owner: string; sequence: number; part: string; mdps: boolean } {
  const owner = tagOwner(tag), mdps = tag.endsWith(" (main)");
  const rest = tag.slice(owner.length, mdps ? -" (main)".length : undefined);
  const [, seq, joined, sig, named] = /^(?: S(\d))?(?:(R\d)| (R\d)| (.+ R\d))?$/.exec(rest) ?? [];
  return { owner, sequence: +(seq ?? 0), part: joined ?? sig ?? named ?? "", mdps };
}
export const bareTag = (tag: string): string => {
  const t = parseTag(tag);
  return joinTag(t.owner, null, "", t.mdps);
};
export const memberBare = (m: Member): string => joinTag(m.name, null, "", m.mainDps);
const MAIN_NAMES = new Set(Object.values(TEAMS).flat().filter((m) => m.mainDps).map((m) => m.name));
export const roleWord = (tag: string): string => (parseTag(tag).mdps ? "main" : MAIN_NAMES.has(tagOwner(tag)) ? "sub"
  : "");
export const tagText = (tag: string): string => (roleWord(tag) === "sub" ? `${tag} (sub)` : tag);
const tagRole = (tag: string): Role => (parseTag(tag).mdps ? "mdps" : TWO_VIGOR.has(tagOwner(tag)) ? "support"
  : "subdps");
export const memberNamed = (name: string, mdps?: boolean): Member | undefined => {
  for (const ms of Object.values(TEAMS)) {
    for (const m of ms) if (m.name === name && (mdps === undefined || m.mainDps === mdps)) return m;
  }
  return undefined;
};
export const signatureOf = (m: Member): string | null =>
  ([Rarity.Limited, Rarity.FreeS6].includes(m.loadout.weapons[0]!.tier) ? weaponBase(m.loadout.weapons[0]!) : null);
export function weaponPart(m: Member, weapon: Weapon, cost: TeamCost = filters.cost): string {
  const l = m.loadout, base = weaponBase(weapon), std = standardWeapon(l);
  if (base === signatureOf(m)) return `R${weapon.refinement}`;
  if (weapon.tier !== Rarity.FreeS6 && base === weaponBase(l.weapons[std]!)
    && [true, false].some((h) => l.refinements[std]![costRefine(m, std, cost, h)]!.name === weapon.name)) return "";
  return `${base} R${weapon.refinement}`;
}
export const joinTag = (name: string, sequence: number | null, part: string, mdps = false): string =>
  name + (sequence === null ? "" : ` S${sequence}`)
  + (!part ? "" : /^R\d$/.test(part) && sequence !== null ? part : ` ${part}`) + (mdps ? " (main)" : "");
export const memberTag = (m: Member, combo: Combo, cost: TeamCost = filters.cost): string =>
  joinTag(m.name, combo.sequence, weaponPart(m, combo.weapon, cost), m.mainDps);
export function rankTag(resonator: string, value: string): string {
  const { weapon, sequence } = rankShown(value), m = memberNamed(resonator);
  const w = m?.loadout.refinements.flat().find((x) => x.name === weapon);
  return joinTag(resonator, sequence, m && w ? weaponPart(m, w) : weapon);
}
export function rankOfTag(resonator: string, text: string): string {
  const tag = text ? `${resonator} ${text}` : resonator, t = parseTag(tag), m = memberNamed(resonator);
  const read = [t.sequence, ...(t.sequence ? [] : [null])].some((n) => joinTag(resonator, n, t.part) === tag);
  const w = m && read ? tagWeapon(m, t.part, filters.cost) : undefined;
  return w ? rankValue(w.name, t.sequence) : text;
}
function tagWeapon(m: Member, part: string, cost: TeamCost): Weapon | undefined {
  const l = m.loadout, all = l.refinements.flat();
  if (!part) {
    const std = standardWeapon(l);
    return l.refinements[std]![costRefine(m, std, cost, false)];
  }
  if (/^R\d$/.test(part)) return signatureOf(m) ? l.refinements[0]!.find((w) => `R${w.refinement}` === part)
    : undefined;
  return all.find((w) => `${weaponBase(w)} R${w.refinement}` === part);
}
const memberLevels = (m: Member, f: Filters = filters): number[] =>
  [...new Set(grantToOne(f.cost) ? sequenceLevels(m, f, m.mainDps) : sequenceLevels(m, f, true))].sort((a, b) => a - b);
export const included = (who: string): boolean => resonatorFilters.get(who) === "include";

export const rankShow = (owner: string, weapon: string, sequence: number): ScopedCompare =>
  ({ resonator: owner, on: "rank", value: rankValue(weapon, sequence), axis: "refines" });
export function costShows(m: Member, weapon: string, sequence: number): boolean {
  const b = costBuild(m, filters.cost, m.mainDps);
  return !!b && m.loadout.refinements[b.weapon]![b.refine]!.name === weapon && (b.sequence === sequence
    || axisOpen(m, filters, "sequences") && memberLevels(m).includes(sequence));
}
export function splitTag(tag: string): { who: string; show: ScopedCompare | null } {
  const t = parseTag(tag), m = memberNamed(t.owner, t.mdps), who = bareTag(tag);
  const w = m && tag !== who ? tagWeapon(m, t.part, filters.cost) : undefined, b = m && costBuild(m, filters.cost,
    m.mainDps);
  const own = b && b.sequence === t.sequence && m.loadout.refinements[b.weapon]![b.refine]!.name === w?.name;
  return { who, show: w && !own ? rankShow(t.owner, w.name, t.sequence) : null };
}

export function teamWanted(key: string, members: Member[]): boolean {
  // Teams that orSupport() adds are solved only when a support is named, or every non-support is
  if (!PRIMARY_TEAMS.has(key) && !members.some((m) => roleOf(m) === "support" && included(memberBare(m))) &&
    !members.every((m) => roleOf(m) === "support" || included(memberBare(m)))) return false;
  if (members.some((m) => resonatorFilters.get(memberBare(m)) === "exclude")) return false;
  // Someone included in two roles satisfies both alone, unless a team fields them beside another
  // name wanted for the second role
  const fielded = new Set(members.map(memberBare));
  const includes = [...resonatorFilters].filter(([, mode]) => mode === "include").map(([tag]) => tag);
  return [...new Set(includes.map(tagRole))].every((role) => {
    const own = includes.filter((t) => tagRole(t) === role);
    return own.some((t) => fielded.has(t)) || includes.some((t) => tagRole(t) !== role &&
      fielded.has(t) && own.some((o) => tagOwner(o) === tagOwner(t)) && !pairedWith(t, own));
  });
}
const pairings = new Map<string, boolean>();
function pairedWith(who: string, tags: string[]): boolean {
  const key = `${who}|${tags.join(",")}`;
  let hit = pairings.get(key);
  if (hit === undefined) {
    const bare = new Set(tags);
    hit = Object.values(TEAMS).some((ms) => ms.some((m) => memberBare(m) === who) &&
      ms.some((m) => memberBare(m) !== who && bare.has(memberBare(m))));
    pairings.set(key, hit);
  }
  return hit;
}

function sequenceTagAt(m: Member, sequence: number, f: Filters = filters): string | null {
  if (!axisOpen(m, f, "sequences")) return null;
  return `${m.name} S${sequence}`;
}
export const sequenceTag = (m: Member, combo: Combo): string | null => sequenceTagAt(m, combo.sequence);

export const refineTag = (m: Member, combo: Combo): string => `${m.name} R${combo.weapon.refinement}`;

const rowWanted = (row: TeamRow): boolean =>
  namesHold(echoFilters, row.combo.map((c, i) => echoLabel(row.members[i]!.loadout, c.echo))) && (!buildFilters.size
    || row.combo.every((c, i) => !buildFilters.has(scopedKey(rankShow(row.members[i]!.name, c.weapon.name,
      c.sequence)))));

export function admitBuild(members: Member[], combo: Combo[]): void {
  const names = combo.map((c, i) => echoLabel(members[i]!.loadout, c.echo));
  for (const [name, mode] of [...echoFilters]) {
    if (names.includes(name) !== (mode === "include")) echoFilters.delete(name);
  }
  for (const m of members) {
    if (resonatorFilters.get(memberBare(m)) === "exclude") resonatorFilters.delete(memberBare(m));
  }
  combo.forEach((c, i) => buildFilters.delete(scopedKey(rankShow(members[i]!.name, c.weapon.name, c.sequence))));
}

export function admitTeam(teamKey: string): void {
  const members = TEAMS[teamKey]!;
  for (const m of members) {
    if (resonatorFilters.get(memberBare(m)) === "exclude") resonatorFilters.delete(memberBare(m));
  }
  for (const m of members) {
    if (teamWanted(teamKey, members)) return;
    resonatorFilters.set(memberBare(m), "include");
  }
}

export function snapshotFilters(): () => void {
  const kept = structuredClone(filters);
  const maps = [resonatorFilters, ...Object.values(OPTION_FILTER_MAPS)].map((map) => [map, [...map]] as const);
  return () => {
    Object.assign(filters, kept);
    for (const [map, entries] of maps) {
      map.clear();
      for (const [name, mode] of entries) map.set(name, mode);
    }
  };
}

function expandTeam(teamKey: string, members: Member[], all = false, f: Filters = filters): TeamRow[] {
  const solved = bestPicks.get(bestKey(teamKey, members, f));
  if (!solved || (!all && !teamWanted(teamKey, members))) return [];
  const rows = new Map<string, TeamRow>();
  const file = (picks: Pick[], score: Solved["scores"][number] | undefined, list: boolean): void => {
    const combo = picks.map((p, i) => comboOf(members[i]!.loadout, p));
    const key = `${teamKey}-${combo.map((c) => c.key).join("-")}`;
    if (list && !rows.has(key)) rows.set(key, { key, teamKey, members, combo });
    if (score && !results.has(key)) results.set(key, runFromScore(teamKey, members, combo, score));
  };
  solved.rows.forEach((picks, r) => file(picks, solved.scores[r], true));
  (solved.hidden ?? []).forEach((picks, r) => file(picks, solved.hiddenScores?.[r], false));
  return all ? [...rows.values()] : [...rows.values()].filter(rowWanted);
}

export function teamRows(): TeamRow[] {
  const rows = Object.entries(TEAMS).flatMap(([key, members]) => expandTeam(key, members));
  const listed = new Set(rows.map((row) => row.key));
  for (const key of pinnedRows) {
    const row = listed.has(key) ? null : rowFromKey(key);
    if (row) rows.push(row);
  }
  return rows;
}
export const solvedRows = (teamKey: string, f: Filters = filters): TeamRow[] => expandTeam(teamKey, TEAMS[teamKey]!,
  true, f);

// Includes are counted by inclusion-exclusion. A closed box (null) ignores them, which
// overcounts on purpose: the row cap needs an upper bound
function axisWays(lists: (string[] | null)[], map: Map<string, ResonatorFilter>): number {
  const excluded = [...map].filter(([, mode]) => mode === "exclude").map(([n]) => n);
  const product = (drop: string[]): number =>
    lists.reduce((p, l) => p * (l === null ? 1 : l.filter((n) => !drop.includes(n)).length), 1);
  const wanted = lists.includes(null) ? [] : [...map].filter(([, mode]) => mode === "include").map(([n]) => n);
  let total = 0;
  for (let mask = 0; mask < (1 << wanted.length); mask++) {
    const chosen = wanted.filter((_, k) => mask & (1 << k));
    total += (chosen.length % 2 ? -1 : 1) * product([...excluded, ...chosen]);
  }
  return total;
}

export function estimatedRowCount(members: Member[], f: Filters = filters): number {
  return axisWays(members.map((m) => (axisOpen(m, f, "weapons")
      ? eligibleWeapons(m, f).map((i) => m.loadout.weapons[i]!.name) : null)), new Map())
    * axisWays(members.map((m) => (axisOpen(m, f, "echoes")
      ? echoPicks(m, members).map((e) => echoLabel(m.loadout, m.loadout.echoLoadouts[e]!)) : null)), echoFilters)
    * members.reduce((n, m) => n * (axisOpen(m, f, "mainstats") ? listedMainstats(m) : 1), 1)
    * members.reduce((n, m) => n * Math.max(1, memberLevels(m, f).length), 1)
    * members.reduce((n, m) => n * (axisOpen(m, f, "substats") ? 2 : 1), 1)
    * members.reduce((n, m) => n * (axisUsed(m, f, "refines")
      ? Math.max(...eligibleWeapons(m, f).map((i) => m.loadout.refinements[i]!.length))
      : 1 + shownRanks(m, f).length), 1)
    * members.reduce((n, m) => n
      * (!axisOpen(m, f, "echoes") && axisUsed(m, f, "echoes") ? echoPicks(m, members).length : 1)
      * (!axisOpen(m, f, "mainstats") && axisUsed(m, f, "mainstats") ? listedMainstats(m) : 1), 1);
}

export function prospectiveRows(f: Filters = filters): number {
  return Object.entries(TEAMS)
    .filter(([key, members]) => teamWanted(key, members))
    .reduce((sum, [, members]) => sum + estimatedRowCount(members, f), pinnedRows.size);
}

const COMBO_KEY = /^(\d+)\.(\d+)\.(\d+)\.s(\d+)\.r(\d+)\.o(\d+)(\.m)?(\.h)?$/;

export function picksOfKey(key: string): Pick[] | null {
  const picks: Pick[] = [];
  for (const k of key.split("-").slice(1)) {
    const p = COMBO_KEY.exec(k);
    if (!p) return null;
    picks.push({ weapon: +p[1]!, echo: +p[2]!, mainstat: +p[3]!, sequence: +p[4]!, refine: +p[5]!, matrix: !!p[7],
      highSubs: !!p[8], rotation: +p[6]! });
  }
  return picks;
}

export function rowFromKey(key: string): TeamRow | null {
  const teamKey = key.split("-")[0];
  const members = teamKey ? TEAMS[teamKey] : undefined;
  const picks = picksOfKey(key);
  if (!teamKey || !members || !picks || picks.length !== members.length) return null;
  const combo: Combo[] = [];
  for (let i = 0; i < members.length; i++) {
    const l = members[i]!.loadout;
    const pick = picks[i]!;
    if (!l.refinements[pick.weapon]?.[pick.refine] || !echoPicks(members[i]!, members).includes(pick.echo) ||
      !l.mainstats[pick.mainstat] || !l.fits(pick.echo, pick.mainstat) || (pick.matrix && !l.resonator.matrix) ||
      pick.sequence < l.minSequence || !l.rotationsAt(pick.sequence)[pick.rotation]) return null;
    combo.push(comboOf(l, pick));
  }
  return { key, teamKey, members, combo };
}

export function detailFor(run: TeamRun): { report: Report; needs: Map<string, EnergyNeed> } {
  if (run.detail) return run.detail;
  if (!run.rotationLines || !run.state) {
    const traced = runTeamTraced(run.teamKey, run.members, run.combo);
    run.rotationLines = traced.rotationLines;
    run.state = traced.state;
    if (traced.error !== undefined) run.error = traced.error;
    if (traced.warning !== undefined) run.warning = traced.warning;
  }
  run.detail = { report: buildReport(run.rotationLines!.flat()), needs: energyNeeds(run) };
  return run.detail;
}

export interface EnergyNeed {
  bar: number | null;
  minEr: number;
  constant: number;
  gen: { hit: number; flat: number; spend: number; shared: [string, number][] } | null;
}

function energyNeeds(run: TeamRun): Map<string, EnergyNeed> {
  const erOf = erRollsFor(run.teamKey, run.members, run.combo);
  return new Map(run.members.map((m, idx) => {
    const combo = run.combo[idx]!;
    const constant = menuStats(m.loadout.pieces(combo.weapon, combo.echo, combo.mainstat, combo.sequence,
      combo.matrix !== null, combo.highSubs, erOf[idx]!))
      .reduce((n, e) => n + (e.stat === Stat.ER ? e.value : 0), 0);
    const slot = run.state!.slots[idx]!;
    const worst = m.loadout.resonator.maxEnergy ? slot.erWorst : 0;
    const parts = worst > 0 ? slot.erParts[slot.erWants.indexOf(worst)] : undefined;
    const gen = parts ? {
      hit: parts.hit, flat: parts.flat, spend: parts.spend,
      shared: run.state!.slots.filter((s) => s !== slot).map((s): [string, number] => [s.name, parts.got[s.index] ??
        0]),
    } : null;
    return [m.name, { bar: worst > 0 ? worst : null, minEr: m.loadout.minEr, constant, gen }];
  }));
}

export function memberLabel(m: Member, combo: Combo, inCell: boolean, showMode = true): string {
  return [showMode ? loadoutName(m.loadout) : m.name, `${seqToken(m, combo)}${rankToken(m, combo, inCell)}`]
    .filter(Boolean).join(" ");
}
const seqToken = (m: Member, combo: Combo): string =>
  combo.sequence > 0 || axisOpen(m, filters, "sequences") ? `S${combo.sequence}` : "";
const rankToken = (m: Member, combo: Combo, inCell: boolean): string =>
  inCell ? ""
  : compares(m, filters, "refines", combo) || combo.weapon.tier === Rarity.Limited
    || weaponBase(combo.weapon) === signatureOf(m)
    || weaponPart(m, combo.weapon) !== "" && shownRanks(m, filters).some(([w, , s]) =>
      weaponBase(m.loadout.weapons[w]!) === weaponBase(combo.weapon) && s === combo.sequence)
    ? `R${combo.weapon.refinement}`
  : "";
