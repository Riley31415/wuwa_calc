import { baseSequence } from "../engine/def/gear.js";
import type { Matrix } from "../engine/def/gear.js";
import type { Weapon } from "../engine/def/resonator.js";
import type { Loadout, EchoLoadout } from "../engine/def/loadout.js";
import { teamPlayable } from "../engine/def/rotation.js";
import { Rarity } from "../engine/def/stats.js";
import { runTeam, scoreOf, erRollsFor, shortOf, deriveRun, errorScore, withShort } from "./teamrun.js";
import type { TeamRun, RowScore, VariantRun, RunError } from "./teamrun.js";
import type { State } from "../engine/state/state.js";
import { teamAt } from "../resonators/teams.js";
import { critLineOf, erFallback, erThrees, Mainstat } from "../echoes/mainstats.js";
import type { MainstatBuild } from "../echoes/mainstats.js";

export interface Member {
  name: string;
  color: string;
  loadout: Loadout;
  mainDps: boolean;
}

export const loadoutName = (l: Loadout, level?: number): string =>
  `${l.resonator.name}${level === undefined ? "" : ` S${level}`}${l.mode ? ` (${l.mode.name.split(" ").pop()})` : ""}`;

export const member = (loadout: Loadout, mainDps = false): Member =>
  ({ name: loadout.resonator.name, color: loadout.resonator.color, loadout, mainDps });

// `build` is `key` without the main stat; `group` also spans the echo picks one run can score.
export interface Combo { weapon: Weapon; echo: EchoLoadout; mainstat: MainstatBuild; sequence: number; matrix: Matrix
  | null; highSubs: boolean; rotation: number; key: string; build: string; group: string; }

export type Axis = "weapons" | "echoes" | "mainstats" | "substats" | "sequences" | "refines";
export const AXES: Axis[] = ["weapons", "echoes", "mainstats", "sequences", "refines", "substats"];

// sN/rN: chain level and weapon rank, one main DPS's alone where the name has `mdps`, else
// everyone's; a trailing `_sNrN` is what everyone else gets.
export const TEAM_COSTS = ["s0r0", "s0r1mdps", "s0r1",
  "s2r1mdps", "s3r1mdps", "s6r1mdps", "s6r1mdps_s2r1", "s6r5mdps", "s6r5"] as const;
export type TeamCost = typeof TEAM_COSTS[number];

export interface Filters {
  matrix: string[];
  cost: TeamCost;
  weapons: string[]; echoes: string[]; mainstats: string[]; substats: string[]; sequences: string[]; refines: string[];
  scoped: ScopedCompare[];
}

export interface ScopedCompare { resonator: string; on: "sequence" | "refine" | "weapon" | "weaponRank" | "echo"
  | "rank"; value: string; axis: "refines" | "echoes" | "mainstats" }
export const scopedKey = (s: ScopedCompare): string => `${s.resonator}~${s.on}~${s.value}~${s.axis}`;

export const weaponBase = (w: Weapon): string => w.name.replace(/ R\d$/, "");

export interface Gate { weapon: Weapon; sequence: number; echo: EchoLoadout }
export const gateOf = (l: Loadout, p: Pick): Gate => ({ weapon: l.refinements[p.weapon]![p.refine]!,
  sequence: p.sequence, echo: l.echoLoadouts[p.echo]! });

export function scopedOpen(m: Member, f: Filters, axis: Axis, gate: Gate): boolean {
  const l = m.loadout;
  return f.scoped.some((s) => s.resonator === l.resonator.name && s.axis === axis && s.on !== "rank" && (
    s.on === "sequence" ? +s.value === gate.sequence
    : s.on === "refine" ? gate.weapon.refinement === +s.value
    : s.on === "weapon" ? weaponBase(gate.weapon) === s.value
    : s.on === "weaponRank" ? gate.weapon.name === s.value
    : echoLabel(l, gate.echo) === s.value));
}
export const axisUsed = (m: Member, f: Filters, axis: Axis): boolean =>
  axisOpen(m, f, axis) || f.scoped.some((s) => s.resonator === m.loadout.resonator.name && s.axis === axis &&
    s.on !== "rank");

export function rankShown(value: string): { weapon: string; sequence: number } {
  const at = /^S(\d) (.*)$/.exec(value);
  return at ? { weapon: at[2]!, sequence: +at[1]! } : { weapon: value, sequence: 0 };
}
export const rankValue = (weapon: string, sequence: number): string => (sequence ? `S${sequence} ${weapon}` : weapon);

export function shownRanks(m: Member, f: Filters): [number, number, number][] {
  const l = m.loadout;
  return f.scoped.flatMap((s): [number, number, number][] => {
    if (s.resonator !== l.resonator.name || s.on !== "rank") return [];
    const { weapon: name, sequence } = rankShown(s.value);
    const weapon = l.refinements.findIndex((ranks) => ranks.some((w) => w.name === name));
    return weapon < 0 ? [] : [[weapon, l.refinements[weapon]!.findIndex((w) => w.name === name), sequence]];
  });
}
export const shownExtraLevels = (m: Member, f: Filters, own: number): [number, number, number][] =>
  shownRanks(m, f).filter(([, , s]) => s !== own && s >= m.loadout.minSequence && s <= m.loadout.sequences.length);
export const shownWeapons = (m: Member, f: Filters, listed: number[]): number[] =>
  [...new Set(shownRanks(m, f).map(([w]) => w))].filter((w) => !listed.includes(w));
export const compares = (m: Member, f: Filters, axis: Axis, gate: Gate): boolean =>
  axisOpen(m, f, axis) || scopedOpen(m, f, axis, gate);

export function echoLines(l: Loadout, echo: EchoLoadout): string[] {
  const showMainslot = l.echoLoadouts.some((e) => e.sonata === echo.sonata && e.mainslot !== echo.mainslot);
  const lines = echo.sets.map((g) => g.name);
  if (showMainslot) lines.push(echo.mainslot.name);
  return lines;
}
export const echoLabel = (l: Loadout, echo: EchoLoadout): string => echoLines(l, echo).join(" + ");
export function echoPicks(m: Member, members: Member[]): number[] {
  const team = members.map((t) => t.loadout.resonator);
  return m.loadout.echoLoadouts.flatMap((e, i) => (e.fits(team) ? [i] : []));
}

export const defaultFilters = (): Filters => ({
  matrix: [], cost: "s0r1", weapons: [], echoes: [], mainstats: [], substats: [], sequences: [], refines: [],
    scoped: [],
});

export const axisOpen = (m: Member, filters: Filters, axis: Axis): boolean =>
  filters[axis].includes(m.loadout.resonator.name);

export const matrixOn = (m: Member, filters: Filters): boolean =>
  m.loadout.resonator.matrix != null && filters.matrix.includes(m.loadout.resonator.name);

export const filterSignature = (f: Filters): string =>
  [[...f.matrix].sort().join("+"), f.cost, ...AXES.map((a) => [...f[a]].sort().join("+")), f.scoped.map(scopedKey)
    .sort().join("+")].join(",");

export const bestKey = (teamKey: string, members: Member[], filters: Filters): string => {
  const scoped = (m: Member): string => {
    const own = filters.scoped.filter((s) => s.resonator === m.loadout.resonator.name)
      .map((s) => `${s.on}~${s.value}~${s.axis}`).sort();
    return own.length ? `:${own.join(";")}` : "";
  };
  const one = (m: Member): string =>
    (matrixOn(m, filters) ? "m" : "") + AXES.map((a) => (axisOpen(m, filters, a) ? "1" : "0")).join("") + scoped(m);
  return `${teamKey}|${filters.cost}|${members.map(one).join(",")}`;
};

export const picksKey = (teamKey: string, members: Member[], filters: Filters): string =>
  `${teamKey}|${filters.cost}|`
    + `${members.map((m) => (matrixOn(m, filters) ? "m" : "") + (axisOpen(m, filters, "weapons") ? "1" : "0"))
      .join("")}`;

// `rotation` counts through the loadout's options at that sequence.
export interface Pick { weapon: number; echo: number; mainstat: number; sequence: number; refine: number;
  matrix: boolean; highSubs: boolean; rotation: number; }

export const fitPick = (l: Loadout, p: Pick): Pick =>
  (l.fits(p.echo, p.mainstat) ? p : { ...p, mainstat: l.mainstats.findIndex((_, k) => l.fits(p.echo, k)) });

const COMBOS = new WeakMap<Loadout, Map<number, Combo>>();
export const comboOf = (l: Loadout, p: Pick): Combo => {
  let made = COMBOS.get(l);
  if (!made) COMBOS.set(l, (made = new Map()));
  const id = (((((p.weapon * 64 + p.echo) * 1024 + p.mainstat) * 8 + p.sequence) * 8 + p.refine) * 16 + p.rotation) * 4
    + (p.matrix ? 2 : 0) + (p.highSubs ? 1 : 0);
  let combo = made.get(id);
  if (!combo) made.set(id, (combo = makeCombo(l, p)));
  return combo;
};
function makeCombo(l: Loadout, p: Pick): Combo {
  const matrix = p.matrix && l.resonator.matrix ? l.resonator.matrix : null;
  const rest = `.s${p.sequence}.r${p.refine}.o${p.rotation}${matrix ? ".m" : ""}${p.highSubs ? ".h" : ""}`;
  return {
    weapon: l.refinements[p.weapon]![p.refine]!, echo: l.echoLoadouts[p.echo]!, mainstat: l.mainstats[p.mainstat]!,
    sequence: p.sequence, matrix, highSubs: p.highSubs, rotation: p.rotation,
    key: `${p.weapon}.${p.echo}.${p.mainstat}${rest}`,
    build: `${p.weapon}.${p.echo}${rest}`,
    group: `${p.weapon}.e${echoGroup(l, p.echo)}${rest}`,
  };
}

const ECHO_GROUPS = new WeakMap<Loadout, number[]>();
function echoGroup(l: Loadout, echo: number): number {
  let groups = ECHO_GROUPS.get(l);
  if (!groups) {
    const shapes = l.echoLoadouts.map((e) => e.pieces().map((g) => (g.constantOnly ? "*" : g.engineId)).join(","));
    ECHO_GROUPS.set(l, (groups = shapes.map((s) => shapes.indexOf(s))));
  }
  return groups[echo]!;
}

const costGrant = (cost: TeamCost, holds: boolean): { sequence: number; refine: number } => {
  const [, sequence, rank, mdps, rest = "0", restRank = "1"] = /^s(\d)r(\d)(mdps)?(?:_s(\d)r(\d))?$/.exec(cost)!;
  return mdps && !holds ? { sequence: +rest, refine: Math.max(0, +restRank - 1) } : { sequence: +sequence!,
    refine: Math.max(0, +rank! - 1) };
};

export const grantToOne = (cost: TeamCost): boolean => cost.includes("mdps");

export function costLevel(m: Member, cost: TeamCost, holds: boolean): number | null {
  const l = m.loadout;
  const max = l.sequences.length;
  if (!max) return l.minSequence ? null : 0;
  const at = Math.min(Math.max(Math.min(baseSequence(l.resonator), max), costGrant(cost, holds).sequence), max);
  return at < l.minSequence ? null : at;
}

export const costRefine = (m: Member, weapon: number, cost: TeamCost, holds: boolean): number =>
  Math.min(costGrant(cost, holds).refine, m.loadout.refinements[weapon]!.length - 1);

export function refineLevels(m: Member, filters: Filters, p: Pick, listed = true): number[] {
  const ranks = m.loadout.refinements[p.weapon]!;
  if (compares(m, filters, "refines", gateOf(m.loadout, p))) return ranks.map((_, i) => i);
  const shown = shownRanks(m, filters).filter(([w, , s]) => w === p.weapon && s === p.sequence).map(([, r]) => r);
  const own = listed ? [Math.min(p.refine, ranks.length - 1)] : [];
  return [...new Set([...own, ...shown])].sort((a, b) => a - b);
}

export function sequenceLevels(m: Member, filters: Filters, holds = true): number[] {
  const l = m.loadout;
  const max = l.sequences.length;
  if (!axisOpen(m, filters, "sequences") || !max) {
    const at = costLevel(m, filters.cost, holds);
    return at === null ? [] : [at];
  }
  const base = Math.min(baseSequence(l.resonator), max);
  const from = Math.max(l.minSequence, l.resonator.tier === Rarity.FreeS6 ? 0 : base);
  return Array.from({ length: max - from + 1 }, (_, i) => from + i);
}

export const hasBuild = (m: Member, filters: Filters): boolean =>
  eligibleWeapons(m, filters).length > 0 && sequenceLevels(m, filters, !grantToOne(filters.cost) || m.mainDps)
    .length > 0;

export const isSignature = (l: Loadout, i: number): boolean => l.weapons[i]!.tier === Rarity.Limited;
export const standardWeapon = (l: Loadout): number => Math.max(0,
  l.weapons.findIndex((w) => w.tier !== Rarity.Limited));

export function weaponOptions(m: Member, filters: Filters, sig: boolean): number[] {
  const l = m.loadout;
  if (axisOpen(m, filters, "weapons")) return l.weapons.map((_, i) => i);
  return [sig ? 0 : standardWeapon(l)];
}

export const sigForAll = (cost: TeamCost): boolean => cost !== "s0r0" && cost !== "s0r1mdps";

export const sigAllowed = (i: number, holder: number | null, cost: TeamCost): boolean =>
  sigForAll(cost) || (cost === "s0r1mdps" && i === holder);

export const sigHolder = (members: Member[], picks: Pick[]): number | null => {
  const i = picks.findIndex((p, k) => isSignature(members[k]!.loadout, p.weapon));
  return i < 0 ? null : i;
};

export function eligibleWeapons(m: Member, filters: Filters): number[] {
  return weaponOptions(m, filters, sigForAll(filters.cost));
}

let trialCache = new Map<string, TeamRun>();
let cachedTeam: string | null = null;
let bases = new Map<string, TeamRun[]>();
const groupKey = (teamKey: string, combo: Combo[]): string => `${teamKey}-${combo.map((c) => c.group).join("-")}`;
function derived(teamKey: string, members: Member[], combo: Combo[], variants: (Combo[] | null)[] | null): TeamRun
    | null {
  for (const from of bases.get(groupKey(teamKey, combo)) ?? []) {
    const run = deriveRun(teamKey, members, combo, from, variants);
    if (run) return run;
  }
  return null;
}
function erShort(teamKey: string, members: Member[], picks: Pick[], i: number, n: number): boolean {
  const l = members[i]!.loadout, p = picks[i]!;
  const k = erThrees(l.mainstats[p.mainstat]!) === n ? p.mainstat
    : l.mainstats.findIndex((b, k) => erThrees(b) === n && l.fits(p.echo, k));
  if (k < 0) return false;
  const combo = picks.map((q, j) => comboOf(members[j]!.loadout, j === i ? { ...q, mainstat: k } : q));
  return shortOf(teamKey, members, combo)[i] === "er";
}
function erAllowed(teamKey: string, members: Member[], picks: Pick[], i: number): number {
  if (!members[i]!.loadout.mainstats.some(erFallback)) return 0;
  let n = 0;
  while (n < 2 && erShort(teamKey, members, picks, i, n)) n++;
  return n;
}
const offered = (l: Loadout, k: number, allowed: number): boolean =>
  !erFallback(l.mainstats[k]!) || erThrees(l.mainstats[k]!) <= allowed;

function groupAlts(teamKey: string, members: Member[], picks: Pick[], i: number): Combo[] {
  const m = members[i]!, p = picks[i]!, l = m.loadout, group = echoGroup(l, p.echo), out: Combo[] = [];
  const allowed = erAllowed(teamKey, members, picks, i);
  for (const echo of echoPicks(m, members)) {
    if (echoGroup(l, echo) !== group) continue;
    for (let k = 0; k < l.mainstats.length; k++) {
      if ((echo !== p.echo || k !== p.mainstat) && l.fits(echo, k) && offered(l, k, allowed)) {
        out.push(comboOf(l, { ...p, echo, mainstat: k }));
      }
    }
  }
  return out;
}
function baseRun(teamKey: string, members: Member[], picks: Pick[], combo: Combo[]): TeamRun {
  const run = runTeam(teamKey, members, combo, false, members.map((_, i) => groupAlts(teamKey, members, picks, i)));
  const at = groupKey(teamKey, combo);
  bases.set(at, [...(bases.get(at) ?? []), run]);
  return run;
}
class VariantScore implements TeamRun {
  state: State | null = null;
  rotationLines = null;
  variantRuns: VariantRun[][] = [];
  total: number;
  seconds: number;
  warning?: string;
  constructor(public teamKey: string, public members: Member[], public combo: Combo[],
      private readonly variant: VariantRun, public sectionSeconds: number[]) {
    this.total = variant.total;
    this.seconds = variant.seconds;
    withShort(this);
  }
  get bySlot(): Map<string, number> { return this.variant.bySlot; }
  get sectionTotals(): number[] { return this.variant.sectionTotals; }
  get sectionBySlot(): Map<string, number>[] { return this.variant.sectionBySlot; }
  get fightTotal(): number { return this.variant.fightTotal; }
  get fightBySlot(): Map<string, number> { return this.variant.fightBySlot; }
}

const dpr = (run: TeamRun): number => {
  const first = run.sectionTotals.slice(0, 4);
  return first.reduce((a, b) => a + b, 0) / Math.max(1, first.length);
};

let scoreCache = new Map<string, Map<number, TeamRun[]>>();
let levelRotations = new Map<string, number[]>();

const trialKey = (teamKey: string, combo: Combo[]): string => `${teamKey}-${combo.map((c) => c.key).join("-")}`;

function trialRun(teamKey: string, members: Member[], picks: Pick[]): TeamRun {
  const combo = members.map((m, i) => comboOf(m.loadout, picks[i]!));
  const key = trialKey(teamKey, combo);
  let hit = trialCache.get(key);
  if (!hit) {
    hit = derived(teamKey, members, combo, null) ?? baseRun(teamKey, members, picks, combo);
    hit.state = null;
    trialCache.set(key, hit);
  }
  return hit;
}

function scoreMainstats(teamKey: string, members: Member[], picks: Pick[], who: number[], prune = true): Map<number,
    TeamRun[]> {
  const combo = members.map((m, i) => comboOf(m.loadout, picks[i]!));
  const key = `${trialKey(teamKey, combo)}|${who.join(",")}|${prune ? "p" : ""}`;
  let out = scoreCache.get(key);
  if (!out) scoreCache.set(key, out = scoreMainstatsRun(teamKey, members, picks, who, combo, prune));
  return out;
}

function scoreMainstatsRun(teamKey: string, members: Member[], picks: Pick[], who: number[], combo: Combo[],
    prune: boolean): Map<number, TeamRun[]> {
  const alts = members.map((m, i) => {
    if (!who.includes(i)) return null;
    const l = m.loadout, allowed = erAllowed(teamKey, members, picks, i);
    return l.mainstats.map((_, k) => k).filter((k) => k !== picks[i]!.mainstat && l.fits(picks[i]!.echo, k)
      && offered(l, k, allowed));
  });
  const variants = alts.map((a, i) => a && a.map((k) => comboOf(members[i]!.loadout, { ...picks[i]!, mainstat: k })));
  let run = derived(teamKey, members, combo, variants);
  let carried = variants;
  if (!run) {
    // The whole group can stand in only where it records the same hits: each member has variants in
    // both lists or in neither.
    const group = members.map((_, i) => groupAlts(teamKey, members, picks, i));
    const covers = members.every((_, i) => !!variants[i]?.length === (group[i]!.length > 0));
    if (covers) carried = group;
    run = runTeam(teamKey, members, combo, false, carried);
    if (covers || members.every((m, i) => m.loadout.mainstats.length < 2 || who.includes(i))) {
      const at = groupKey(teamKey, combo);
      bases.set(at, [...(bases.get(at) ?? []), run]);
    } else run.base = undefined;
  }
  run.state = null;
  trialCache.set(trialKey(teamKey, combo), run);
  const out = new Map<number, TeamRun[]>();
  for (const i of who) {
    const scores: TeamRun[] = [];
    scores[picks[i]!.mainstat] = run;
    const unsafe = new Set<number>();
    const at = carried[i] === variants[i] ? null : new Map(carried[i]!.map((c, n) => [c.key, n]));
    alts[i]!.forEach((k, v) => {
      const alt = variants[i]![v]!;
      const variant = run.variantRuns[i]![at ? at.get(alt.key)! : v]!;
      if (variant.unsafe) {
        unsafe.add(k);
        return;
      }
      const c = combo.map((x, j) => (j === i ? alt : x));
      const scored = new VariantScore(teamKey, members, c, variant, run.sectionSeconds);
      trialCache.set(trialKey(teamKey, c), scored);
      scores[k] = scored;
    });
    const total = (k: number): number => {
      if (!scores[k]) scores[k] = trialRun(teamKey, members, picks.map((p, j) => (j === i ? { ...p, mainstat: k }
        : p)));
      return dpr(scores[k]!);
    };
    const skip = prune ? pruneMainstats(members[i]!.loadout, picks[i]!.echo, scores, total) : new Set<number>();
    for (const k of unsafe) if (!skip.has(k)) total(k);
    out.set(i, scores);
  }
  return out;
}

// Skips builds a cheaper one proves can't win: once CR4 and CD4 are ranked on one pair, the
// loser's others; atk/atk once atk/ele loses to ele/ele, and the reverse. A tie skips nothing.
function pruneMainstats(l: Loadout, echo: number, scores: TeamRun[], total: (k: number) => number): Set<number> {
  const skip = new Set<number>();
  const lines = l.mainstats.map((build, k) => ({ k, line: critLineOf(build) })).filter((x) => x.line &&
    l.fits(echo, x.k));
  const at = (four: Mainstat, atk: number, element: Mainstat | null, ones: string): number | undefined =>
    lines.find(({ line }) => line!.four === four && line!.atk === atk && line!.element === element && line!
      .ones === ones)?.k;
  const pairs = lines.filter(({ line }) => line!.four === Mainstat.CR4)
    .map(({ k, line }) => [k, at(Mainstat.CD4, line!.atk, line!.element, line!.ones)] as const)
    .filter((pair): pair is readonly [number, number] => pair[1] !== undefined)
    .sort((a, b) => Number(!scores[a[0]]) + Number(!scores[a[1]]) - Number(!scores[b[0]]) - Number(!scores[b[1]]));
  let four: Mainstat | null = null;
  if (pairs.length) {
    const [cr, cd] = pairs[0]!;
    const tcr = total(cr), tcd = total(cd);
    if (tcr !== tcd) {
      four = tcr > tcd ? Mainstat.CR4 : Mainstat.CD4;
      for (const { k, line } of lines) if (line!.four !== four && !scores[k]) skip.add(k);
    }
  }
  for (const { line } of lines) {
    if (line!.atk !== 1 || (four !== null && line!.four !== four)) continue;
    const { four: f, element, ones } = line!;
    const ae = at(f, 1, element, ones)!, ee = at(f, 0, element, ones), aa = at(f, 2, null, ones);
    if (ee === undefined || aa === undefined) continue;
    const tae = total(ae);
    if (!scores[ee] && scores[aa] && tae < total(aa)) {
      skip.add(ee);
      continue;
    }
    if (tae < total(ee) && !scores[aa]) skip.add(aa);
  }
  return skip;
}

// By the team's total, not the wearer's: ER that lands a support's Liberation pays off on others.
function rankedMainstats(scores: TeamRun[]): { mainstat: number; total: number }[] {
  const ranked: { mainstat: number; total: number }[] = [];
  scores.forEach((run, k) => ranked.push({ mainstat: k, total: dpr(run) }));
  return ranked.sort((a, b) => b.total - a.total);
}

const mainstatFills = (teamKey: string, members: Member[], picks: Pick[], i: number) => (mainstat: number): boolean => {
  const combo = picks.map((p, j) => comboOf(members[j]!.loadout, j === i ? { ...p, mainstat } : p));
  return shortOf(teamKey, members, combo)[i] === null;
};

// Nothing in the fight stops a Liberation on an empty bar, so an over-budget build scores
// highest: the best one whose bar fills is taken ahead of it.
function bestMainstats(teamKey: string, members: Member[], picks: Pick[], who: number[]): Pick[] {
  const scores = scoreMainstats(teamKey, members, picks, who);
  return picks.map((p, i) => {
    if (!who.includes(i)) return p;
    const ranked = rankedMainstats(scores.get(i)!), fills = mainstatFills(teamKey, members, picks, i);
    const index = (ranked.find((r) => fills(r.mainstat)) ?? ranked[0])?.mainstat ?? p.mainstat;
    return index === p.mainstat ? p : { ...p, mainstat: index };
  });
}

// Rounds, as one member's main stats move what another's are worth.
function settleMainstats(teamKey: string, members: Member[], picks: Pick[], who: number[]): Pick[] {
  let out = picks;
  for (let round = 0; round < 4; round++) {
    const next = bestMainstats(teamKey, members, out, who);
    const held = next.every((p, i) => p.mainstat === out[i]!.mainstat);
    out = next;
    if (held) break;
  }
  return out;
}

const fillsAll = (teamKey: string, members: Member[], picks: Pick[]): boolean =>
  shortOf(teamKey, members, picks.map((p, i) => comboOf(members[i]!.loadout, p))).every((s) => s === null);

const withRotations = (picks: Pick[], rotations: number[]): Pick[] =>
  picks.map((p, i) => (p.rotation === rotations[i] ? p : { ...p, rotation: rotations[i]! }));

const rotationsOf = (picks: Pick[]): number[] => picks.map((p) => p.rotation);

function rotationOptions(members: Member[], at: Pick[]): number[][] {
  const lists = members.map((m, i) => m.loadout.rotationsAt(at[i]!.sequence));
  const options = cartesian(lists.map((list) => list.map((_, k) => k)));
  if (options.length === 1) return options;
  const names = members.map((m) => m.name);
  return options.filter((option) => teamPlayable(option.map((k, i) => lists[i]![k]!), names) === null);
}

interface Found { picks: Pick[]; total: number; dps: number; fills: boolean }
const better = (a: Found, b: Found | null): boolean =>
  !b || (a.fills && !b.fills) || (a.fills === b.fills && a.total > b.total);
const outplays = (a: Found, b: Found | null): boolean =>
  !b || (a.fills && !b.fills) || (a.fills === b.fills && a.dps > b.dps);

function settledRun(teamKey: string, members: Member[], trial: Pick[]): Found {
  const picks = settleMainstats(teamKey, members, trial, members.map((_, i) => i));
  const run = trialRun(teamKey, members, picks);
  return { picks, total: dpr(run), dps: run.total, fills: fillsAll(teamKey, members, picks) };
}

// How far a build may trail on the first rotation, and a rotation on that one's best builds, and still be searched.
const GEAR_MARGIN = 0.03, ROTATION_MARGIN = 0.05;

// Each rotation on the best gear of its own, then the best of those by DPS, as damage a rotation only favours the
// longer one. Gear ranks nearly alike on every rotation: the first tries it all, the others what came close on it.
// One that throws can't be played in this team.
function searchGear(teamKey: string, members: Member[], trials: Pick[][]): Found {
  let best: Found | null = null, ranked: { trial: Pick[]; found: Found }[] | null = null, threw: unknown;
  for (const rotations of rotationOptions(members, trials[0]!)) {
    try {
      const tried: { trial: Pick[]; found: Found }[] = [];
      let own: Found | null = null;
      const enough = ranked ? ranked[0]!.found.total * (1 - GEAR_MARGIN) : 0;
      for (const [k, trial] of (ranked?.map((r) => r.trial) ?? trials).entries()) {
        if (ranked && own?.fills && ranked[k]!.found.total < enough) continue;
        const found = settledRun(teamKey, members, withRotations(trial, rotations));
        tried.push({ trial, found });
        if (better(found, own)) own = found;
        if (best?.fills && own!.dps < best.dps * (1 - ROTATION_MARGIN)) break;
      }
      ranked ??= tried.sort((a, b) => (better(a.found, b.found) ? -1 : 1));
      if (outplays(own!, best)) best = own;
    } catch (e) {
      threw ??= e;
    }
  }
  if (!best) throw threw;
  return best;
}

export function grantHolders(members: Member[], filters: Filters): number[] {
  if (!grantToOne(filters.cost)) return members.map((_, i) => i);
  return members.flatMap((m, i) => (m.mainDps ? [i] : []));
}

export function costBuild(m: Member, cost: TeamCost, holds: boolean): { sequence: number; weapon: number;
    refine: number } | null {
  const held = !grantToOne(cost) || holds;
  const sequence = costLevel(m, cost, held);
  if (sequence === null) return null;
  const weapon = sigForAll(cost) || (cost === "s0r1mdps" && held) ? 0 : standardWeapon(m.loadout);
  return { sequence, weapon, refine: costRefine(m, weapon, cost, held) };
}

export function optimizeTeam(teamKey: string, members: Member[], filters: Filters): Pick[] | null {
  const one = grantToOne(filters.cost);
  const holders: (number | null)[] = one ? grantHolders(members, filters) : [];
  if (!holders.length) holders.push(null);
  let best: Found | null = null;
  for (const holder of holders) {
    const options = members.map((m, i) => {
      const holds = !one || holder === i;
      const base = sequenceLevels(m, filters, !one || holds)[0];
      if (base === undefined) return [];
      const level = one && holds ? costLevel(m, filters.cost, true) : null;
      const sequence = level === null ? base : Math.max(level, base);
      const list: Pick[] = [];
      for (const weapon of weaponOptions(m, filters, sigAllowed(i, holder, filters.cost))) {
        for (const echo of echoPicks(m, members)) {
          list.push(fitPick(m.loadout, { weapon, echo, mainstat: 0, sequence, refine: costRefine(m, weapon,
            filters.cost, holds), matrix: matrixOn(m, filters), highSubs: false, rotation: 0 }));
        }
      }
      return list;
    });
    const trials = cartesian(options);
    if (!trials.length) continue;
    const found = searchGear(teamKey, members, trials);
    if (better(found, best)) best = found;
  }
  if (!best) {
    const without = members.filter((m) => !hasBuild(m, filters)).map((m) => m.name);
    console.warn(
      `${teamKey}: no build for ${without.length ? without.join(", ") : "a member"} under these filters, so no rows`);
    return null;
  }
  const picks = best.picks;
  const combo = picks.map((p, j) => comboOf(members[j]!.loadout, p));
  const short = shortOf(teamKey, members, combo);
  const built = members.map((m, j) => `${m.name} s${picks[j]!.sequence}r${picks[j]!.refine + 1} `
    + `${m.loadout.refinements[picks[j]!.weapon]![picks[j]!.refine]!.name.replace(/ R\d$/, "")}`).join(", ");
  for (let i = 0; i < members.length; i++) {
    if (short[i] === null) continue;
    const l = members[i]!.loadout;
    const rolls = erRollsFor(teamKey, members, combo)[i]!;
    if (short[i] === "cr") {
      throw new Error(`${members[i]!.name} on ${teamKey} (${built}) cannot reach their ${l.minCritRate}% Crit Rate: `
        + `no weapon, echo and main stat on their list shows that much on the character screen`);
    }
    const asked = l.minEr ? ` (their kit asks for ${l.minEr}% at least)` : "";
    const why =
      `${members[i]!.name} on ${teamKey} (${built}) cannot fill their Energy bar${asked}: ${rolls} ER rolls wanted `
      + `on ${l.mainstats[picks[i]!.mainstat]!.name}, ${l.substat.tiers[l.substat.tiers.length - 1]!.rolls} is all `
      + `a spread carries`;
    if (teamAt(teamKey)?.shown === false) {
      console.warn(`${why}; the team is only orSupport()-added, so it is dropped`);
      return null;
    }
    throw new Error(why);
  }
  return picks;
}

export const teamFromKey = (key: string): Member[] => {
  const team = teamAt(key);
  if (!team) throw new Error(`no team is named ${key}`);
  return team.loadouts.map((l, i) => member(l, team.mdps[i]!));
};

function cartesian<T>(lists: T[][]): T[][] {
  return lists.reduce<T[][]>((acc, list) => acc.flatMap((picked) => list.map((item) => [...picked, item])), [[]]);
}

function buildsOf(m: Member, members: Member[], home: Pick, f: Filters, sig: boolean): Pick[] {
  const l = m.loadout;
  const weapons = axisOpen(m, f, "weapons") ? weaponOptions(m, f, sig) : [home.weapon];
  const subs = axisOpen(m, f, "substats") ? [false, true] : [home.highSubs];
  const sequences = axisOpen(m, f, "sequences") ? sequenceLevels(m, f) : [home.sequence];
  const picks: Pick[] = [];
  for (const weapon of [...weapons, ...shownWeapons(m, f, weapons)]) for (const sequence of sequences) {
    const at = { ...home, weapon, sequence, refine: Math.min(home.refine, l.refinements[weapon]!.length - 1) };
    const echoes = compares(m, f, "echoes", gateOf(l, at)) ? echoPicks(m, members) : [home.echo];
    for (const refine of refineLevels(m, f, at,
        weapons.includes(weapon))) for (const echo of echoes) for (const highSubs of subs) {
      picks.push(fitPick(l, { ...at, refine, echo, highSubs }));
    }
  }
  if (!axisOpen(m, f, "sequences")) for (const [weapon, refine, sequence] of shownExtraLevels(m, f, home.sequence)) {
    const at = { ...home, weapon, sequence, refine };
    const echoes = compares(m, f, "echoes", gateOf(l, at)) ? echoPicks(m, members) : [home.echo];
    for (const echo of echoes) for (const highSubs of subs) picks.push(fitPick(l, { ...at, echo, highSubs }));
  }
  return picks;
}

function rowPicks(
  teamKey: string, members: Member[], best: Pick[], filters: Filters, onProgress?: (share: number) => void,
): { rows: Pick[][]; hidden: Pick[][] } {
  const hidden: Pick[][] = [];
  const mainstatsOpen = (picks: Pick[]): number[] =>
    members.map((_, i) => i).filter((i) => compares(members[i]!, filters, "mainstats", gateOf(members[i]!.loadout,
      picks[i]!)));

  const settle = (picks: Pick[]): Pick[] => {
    const open = mainstatsOpen(picks);
    const closed = members.map((_, i) => i).filter((i) => !open.includes(i));
    return closed.length ? settleMainstats(teamKey, members, picks, closed) : picks;
  };
  const rerotated = (picks: Pick[]): Pick[] => {
    const levels = (of: Pick[]): string => of.map((p) => p.sequence).join(".");
    if (levels(picks) === levels(best)) return withRotations(picks, rotationsOf(best));
    const key = [levels(picks), ...best.map((p, i) => comboOf(members[i]!.loadout, p).key)].join("-");
    let rotations = levelRotations.get(key);
    if (!rotations) {
      const options = rotationOptions(members, picks);
      const trials = cartesian(members.map((m, i) => echoPicks(m, members).map((echo) => fitPick(m.loadout,
        { ...best[i]!, sequence: picks[i]!.sequence, echo }))));
      levelRotations.set(key, rotations = options.length > 1
        ? rotationsOf(searchGear(teamKey, members, trials).picks) : options[0]!);
    }
    return withRotations(picks, rotations);
  };

  const compared = members.some((m) => AXES.some((a) => axisUsed(m, filters, a)) || shownRanks(m, filters).length > 0);
  const pinEchoes = (picks: Pick[]): Pick[] => {
    let out = picks;
    const closedEchoes = members.map((_, i) => i).filter((i) => !compares(members[i]!, filters, "echoes",
      gateOf(members[i]!.loadout, picks[i]!)));
    const reroll = (trial: Pick[], i: number): { picks: Pick[]; total: number } => {
      const rolled = bestMainstats(teamKey, members, trial, members.map((_, k) => k).filter((k) => !mainstatsOpen(trial)
        .includes(k)));
      return { picks: rolled, total: dpr(trialRun(teamKey, members, rolled)) };
    };
    for (const i of closedEchoes) {
      const echoes = echoPicks(members[i]!, members);
      if (echoes.length < 2) continue;
      const home = out[i]!;
      const incumbent = reroll(out, i);
      let winner = home;
      let bestTotal = incumbent.total;
      for (const echo of echoes) {
        if (echo === home.echo) continue;
        const trial = reroll(out.map((p, j) => (j === i ? fitPick(members[i]!.loadout, { ...home, echo }) : p)), i);
        hidden.push(trial.picks);
        if (trial.total > bestTotal) {
          bestTotal = trial.total;
          winner = trial.picks[i]!;
        }
      }
      hidden.push(incumbent.picks);
      out = out.map((p, j) => (j === i ? winner : p));
    }
    return out;
  };

  const holder = sigHolder(members, best);
  const builds = cartesian(members.map((m, i) => buildsOf(m, members, best[i]!, filters, sigAllowed(i, holder,
    filters.cost)))).map(rerotated);
  const seen = new Map<string, Pick[]>();
  for (const picks of builds) {
    const key = picks.map((p) => `${p.weapon}.${p.echo}.s${p.sequence}.r${p.refine}${p.highSubs ? ".h" : ""}`)
      .join("-");
    if (!seen.has(key)) seen.set(key, picks);
  }

  const rows: Pick[][] = [];
  const baselines = new Set<string>();
  let built = 0;
  for (const build of seen.values()) {
    onProgress?.(built++ / seen.size);
    const settled = settle(compared ? pinEchoes(build) : build);
    // A compared row measures against its axis's baseline in the row's own settled sets, a build the
    // re-search doesn't otherwise run.
    const twinOf = (i: number, change: Partial<Pick>): void => {
      const twin = rerotated(settled.map((q, j) => (j === i ? { ...q, ...change } : q)));
      const key = twin.map((q) => `${q.weapon}.${q.echo}.s${q.sequence}.r${q.refine}${q.highSubs ? ".h" : ""}`)
        .join("-");
      if (baselines.has(key)) return;
      baselines.add(key);
      hidden.push(settle(twin));
    };
    members.forEach((m, i) => {
      const p = settled[i]!;
      const ranked = axisUsed(m, filters, "refines");
      if (axisOpen(m, filters, "sequences") && p.sequence !== sequenceLevels(m, filters)[0]!) twinOf(i,
        { sequence: sequenceLevels(m, filters)[0]! });
      if (ranked && p.refine !== 0) twinOf(i, { refine: 0 });
      if (axisOpen(m, filters, "weapons")) {
        for (const w of eligibleWeapons(m, filters)) {
          if (w === p.weapon || m.loadout.weapons[w]!.tier === Rarity.Limited) continue;
          twinOf(i, { weapon: w, refine: ranked ? 0 : Math.min(p.refine, m.loadout.refinements[w]!.length - 1) });
        }
      }
      if (axisOpen(m, filters, "substats") && p.highSubs) twinOf(i, { highSubs: false });
    });
    const open = mainstatsOpen(settled);
    if (!open.length) { rows.push(settled); continue; }
    const scores = scoreMainstats(teamKey, members, settled, open, false);
    const top = new Map<number, number[]>();
    for (const i of open) {
      top.set(i, rankedMainstats(scores.get(i)!).map((r) => r.mainstat));
    }
    for (const mainstats of cartesian(members.map((_, i) => top.get(i) ?? [settled[i]!.mainstat]))) {
      rows.push(settled.map((p, i) => ({ ...p, mainstat: mainstats[i]! })));
    }
  }
  return { rows, hidden };
}

function useTeam(teamKey: string): void {
  if (teamKey === cachedTeam) return;
  trialCache = new Map();
  scoreCache = new Map();
  levelRotations = new Map();
  bases = new Map();
  cachedTeam = teamKey;
}

export function mainstatRanking(teamKey: string, members: Member[], picks: Pick[], i: number): { mainstat: number;
    run: TeamRun }[] {
  useTeam(teamKey);
  const scores = scoreMainstats(teamKey, members, picks, [i], false).get(i)!;
  return rankedMainstats(scores).map((r) => ({ mainstat: r.mainstat, run: scores[r.mainstat]! }));
}

export function solveTeam(
  teamKey: string, members: Member[], filters: Filters, known: Pick[] | null = null,
  onProgress?: (share: number) => void,
): Solved {
  useTeam(teamKey);
  try {
    const picks = known ?? optimizeTeam(teamKey, members, filters);
    if (!picks) return { picks: [], rows: [], scores: [], hidden: [], hiddenScores: [] };
    const { rows, hidden } = rowPicks(teamKey, members, picks, filters, (s) => onProgress?.(s / 2));
    const score = (row: Pick[]): RowScore => {
      const combo = members.map((m, i) => comboOf(m.loadout, row[i]!));
      return scoreOf(trialCache.get(trialKey(teamKey, combo)) ?? runTeam(teamKey, members, combo));
    };
    const scores = rows.map((row, i) => {
      onProgress?.(0.5 + i / 2 / rows.length);
      return score(row);
    });
    const hiddenScores = hidden.map(score);
    return { picks, rows, scores, hidden, hiddenScores };
  } catch (e) {
    console.warn(`${teamKey}: the solve threw; kept as one errored row\n${(e as Error).stack ?? e}`);
    const threw = (e as RunError).combo;
    const holder = grantToOne(filters.cost) ? grantHolders(members, filters)[0] ?? null : null;
    const picks = members.map((m, i) => {
      // A combo key reads `weapon.echo.mainstat.sN.rN.oN`, then `.m` / `.h`.
      const k = threw?.[i]?.key.split(".");
      if (k) return { weapon: +k[0]!, echo: +k[1]!, mainstat: +k[2]!, sequence: +k[3]!.slice(1),
        refine: +k[4]!.slice(1), matrix: matrixOn(m, filters), highSubs: threw![i]!.highSubs,
        rotation: threw![i]!.rotation };
      const own = costBuild(m, filters.cost, !grantToOne(filters.cost) || holder === i)!;
      // Keys in Pick's own order, so the row packs and unpacks to the same text.
      return fitPick(m.loadout, { weapon: own.weapon, echo: echoPicks(m, members)[0] ?? 0, mainstat: 0,
        sequence: own.sequence, refine: own.refine, matrix: matrixOn(m, filters), highSubs: false, rotation: 0 });
    });
    return { picks, rows: [picks], scores: [errorScore(e instanceof Error ? e.message : String(e))], hidden: [],
      hiddenScores: [] };
  }
}

export interface SolveRequest { id: number; teamKey: string; filters: Filters; picks: Pick[] | null }

export interface Solved { picks: Pick[]; rows: Pick[][]; scores: RowScore[]; hidden?: Pick[][];
  hiddenScores?: RowScore[] }

export interface SolveResponse extends Solved { id: number }
export interface SolveProgress { id: number; share: number }
export const isProgress = (m: SolveResponse | SolveProgress): m is SolveProgress => "share" in m;

export interface SolveSave { stamp: string; solves: [string, Solved][]; picks: [string, Pick[]][] }

// `document` is what a worker scope lacks; `self` keeps node (precompute) out.
if (typeof document === "undefined" && typeof self !== "undefined") {
  const ctx = self as unknown as {
    onmessage: ((e: MessageEvent<SolveRequest>) => void) | null;
    postMessage: (message: SolveResponse | SolveProgress) => void;
  };
  ctx.onmessage = ({ data }) => {
    let sent = 0;
    const solved = solveTeam(data.teamKey, teamFromKey(data.teamKey), data.filters, data.picks, (share) => {
      if (share - sent < 0.01) return;
      sent = share;
      ctx.postMessage({ id: data.id, share });
    });
    ctx.postMessage({ id: data.id, ...solved });
  };
}
