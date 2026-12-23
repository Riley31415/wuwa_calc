import { baseSequence, fits, wearable } from "./catalog.js";
import type { EchoLoadout, Gear, Loadout, MainstatBuild, Weapon } from "./catalog.js";
import { Rarity } from "./stats.js";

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

export interface Combo {
  weapon: Weapon;
  echo: EchoLoadout;
  mainstat: MainstatBuild;
  sequence: number;
  matrix: Gear | null;
  highSubs: boolean;
  rotation: number;
  key: string;
}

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

export interface Gate { weapon: Weapon; sequence: number; echo: EchoLoadout }
export const gateOf = (l: Loadout, p: Pick): Gate => ({ weapon: l.refinements[p.weapon]![p.refine]!,
  sequence: p.sequence, echo: l.echoLoadouts[p.echo]! });

export function scopedOpen(m: Member, f: Filters, axis: Axis, gate: Gate): boolean {
  const l = m.loadout;
  return f.scoped.some((s) => s.resonator === l.resonator.name && s.axis === axis && s.on !== "rank" && (
    s.on === "sequence" ? +s.value === gate.sequence
    : s.on === "refine" ? gate.weapon.refinement === +s.value
    : s.on === "weapon" ? gate.weapon.base === s.value
    : s.on === "weaponRank" ? gate.weapon.name === s.value
    : gate.echo.label === s.value));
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

export const echoLines = (echo: EchoLoadout): string[] => echo.label.split(" + ");
export function echoPicks(m: Member, members: Member[]): number[] {
  const team = members.map((t) => t.loadout);
  return m.loadout.echoLoadouts.flatMap((e, i) => (wearable(e, team) ? [i] : []));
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
  (fits(l, p.echo, p.mainstat) ? p : { ...p, mainstat: l.echoLoadouts[p.echo]!.mainstats[0]! });

const COMBOS = new WeakMap<Loadout, Map<string, Combo>>();
export function comboOf(l: Loadout, p: Pick): Combo {
  const matrix = p.matrix ? l.resonator.matrix : null;
  const key = `${p.weapon}.${p.echo}.${p.mainstat}.s${p.sequence}.r${p.refine}.o${p.rotation}`
    + `${matrix ? ".m" : ""}${p.highSubs ? ".h" : ""}`;
  let made = COMBOS.get(l);
  if (!made) COMBOS.set(l, (made = new Map()));
  let combo = made.get(key);
  if (!combo) made.set(key, (combo = {
    weapon: l.refinements[p.weapon]![p.refine]!, echo: l.echoLoadouts[p.echo]!, mainstat: l.mainstats[p.mainstat]!,
    sequence: p.sequence, matrix, highSubs: p.highSubs, rotation: p.rotation, key,
  }));
  return combo;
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

export const sigForAll = (cost: TeamCost): boolean => cost !== "s0r0" && cost !== "s0r1mdps";

export const eligibleWeapons = (m: Member, filters: Filters): number[] =>
  (axisOpen(m, filters, "weapons") ? m.loadout.weapons.map((_, i) => i)
    : [sigForAll(filters.cost) ? 0 : standardWeapon(m.loadout)]);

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
