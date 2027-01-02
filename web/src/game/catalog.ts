import { readCatalogFile } from "../state/catalogfile.js";
import { HUES } from "../ui/hues.js";
import { FULL_NAME, HUNDREDTHS, OTHER_ICON, RELEASE, RETIRED } from "./looks.js";
import { Rarity, Stat, statLabel } from "./stats.js";
import type { Attribute, StatKey, WeaponType } from "./stats.js";

export type StatLine = readonly [key: StatKey, value: number];
export type GearKind = "resonator" | "weapon" | "mainslot" | "sonata" | "other";
export interface Gear {
  kind: GearKind;
  id: number;
  name: string;
  stats: StatLine[];
  // The buffs it hands out.
  gives: string[];
}
export interface Weapon extends Gear { base: string; tier: Rarity; refinement: number }
export interface Resonator extends Gear {
  altName?: string;
  element: Attribute;
  weapon: WeaponType;
  release: number;
  color: string;
  tier: Rarity;
  maxEnergy: number;
  maxForte: number[];
  forteScale: number[];
  talents: Gear[];
  matrix: Gear | null;
}
export interface EchoLoadout {
  label: string;
  mainslot: Gear;
  sets: Gear[];
  two: Gear | null;
  requires: number[];
  mainstats: number[];
}
export interface MainstatBuild {
  name: string;
  slots: number[];
  pieces: Gear[];
  fallback: boolean;
}
export interface Rolled { key: StatKey; value: number; count: number }
export interface Spread { name: string; prefix: string; er: number; rolls: Rolled[] }
export interface Loadout {
  id: number;
  resonator: Resonator;
  mode: Gear | null;
  sequences: Gear[];
  weapons: Weapon[];
  refinements: Weapon[][];
  echoLoadouts: EchoLoadout[];
  mainstats: MainstatBuild[];
  substats: Spread[];
  highSubstats: Spread[];
  // How many there are to pick from at each sequence, 0 to 6.
  rotations: number[];
  minSequence: number;
  minEr: number;
  minCritRate: number;
  useAltIcon: boolean;
}
export interface TeamEntry { loadouts: Loadout[]; mdps: boolean[]; shown: boolean }

type RawLine = [stat: number, value: number, tag: number];
interface RawGear { id: number | null; name: string; stats: RawLine[]; gives?: string[] }
interface RawResonator extends RawGear {
  id: number;
  element: number;
  weapon: number;
  tier: number;
  maxEnergy: number;
  maxForte: number[];
  gear: RawGear[];
  matrix: RawGear | null;
}
interface RawSpread { er: number; rolls: [stat: number, value: number, tag: number, count: number][] }
interface RawLoadout {
  id: number;
  resonator: RawResonator;
  mode: RawGear | null;
  sequences: RawGear[];
  weapons: { tier: number; ranks: (RawGear & { rank: number })[] }[];
  sets: { label: string; mainslot: RawGear; sonatas: RawGear[]; two: RawGear | null; requires: number[];
    mainstats: number[] }[];
  mainstats: number[][];
  fallbacks: number;
  substats: [normal: RawSpread[], high: RawSpread[]];
  rotations: number[];
  minEr: number;
  minCritRate: number;
}
interface RawMain { name: string; cost: number; stats: RawLine[] }
interface Catalog {
  loadouts: RawLoadout[];
  kitless: RawResonator[];
  teams: { members: [id: number, main: boolean][]; shown: boolean }[];
  mains: RawMain[];
  // What the engine deals by, whoever fights.
  fight: { level: number; ownDef: number; enemyDef: number; maxOfftune: number; dot: number; tune: number };
}

const FALLBACK_HUE = "#ff0000";
const catalog = await readCatalogFile<Catalog>();
export const engineStamp = catalog.stamp;
export const fight = catalog.fight;

export const keyOf = (stat: number, tag: number): StatKey => stat | tag << 6;
const linesOf = (stats: RawLine[]): StatLine[] => stats.map(([stat, value, tag]) => [keyOf(stat, tag), value]);
const gearOf = (kind: GearKind, { id, name, stats, gives = [] }: RawGear): Gear =>
  ({ kind, id: id ?? 0, name, stats: linesOf(stats), gives });

const resonators = new Map<number, Resonator>();
function resonatorOf(raw: RawResonator): Resonator {
  const { id, maxForte, gear, matrix } = raw, hundredths = HUNDREDTHS.get(id);
  let made = resonators.get(id);
  if (!made) resonators.set(id, (made = {
    ...gearOf("resonator", raw), altName: FULL_NAME.get(id), element: raw.element << 6, weapon: raw.weapon,
    release: RELEASE.get(id) ?? 0, color: HUES.get(id) ?? FALLBACK_HUE, tier: raw.tier, maxEnergy: raw.maxEnergy,
    maxForte, forteScale: maxForte.map((_, i) => (hundredths?.includes(i) ? 0.01 : 1)),
    talents: gear.map((g) => gearOf("other", g)), matrix: matrix && gearOf("other", matrix),
  }));
  return made;
}

const slotWord = ({ name, cost }: RawMain): string => (cost === 1 ? name.toLowerCase() : name);
const slotPieces = catalog.mains.map((main): Gear => {
  const lines = linesOf(main.stats);
  return { kind: "other", id: 0, name: `${main.cost}C ${statLabel(lines[0]![0])}`, stats: lines,
    gives: [`${main.cost}C ${slotWord(main)}`] };
});
function mainstatOf(slots: number[], fallback: boolean): MainstatBuild {
  const mains = slots.map((s) => catalog.mains[s]!);
  return { name: `${mains.map((m) => m.cost).join("")} ${mains.map(slotWord).join(" ")}`, slots, fallback,
    pieces: slots.map((s) => slotPieces[s]!) };
}

const CRITS = [Stat.CritRate, Stat.CritDmg];
const NAMED = 5;
const lineWord = (key: StatKey): string => {
  if (key === Stat.ER) return "ER";
  return statLabel(key).replace(/^Flat |%$| Dmg Bonus$/g, "");
};
// A spread is named by the stats it was asked for, ER among them only where the kit named it.
function spreadsOf(raw: RawSpread[], prefix: string, high: boolean): Spread[] {
  const placeOfEr = raw[0]!.rolls.findIndex(([stat]) => stat === Stat.ER);
  const ownEr = placeOfEr >= 0 && (high ? raw.length === 1 : placeOfEr < NAMED);
  return raw.map(({ er, rolls }) => {
    const all = rolls.map(([stat, value, tag, count]): Rolled => ({ key: keyOf(stat, tag), value, count }));
    const named = (high && !ownEr ? all.filter(({ key }) => key !== Stat.ER) : all).slice(0, NAMED);
    const words = named.filter(({ key }) => !CRITS.includes(key) && (key !== Stat.ER || ownEr))
      .map(({ key }) => lineWord(key));
    return { name: `${prefix} - ${[...new Set(words)].join(" ")}`, prefix, er, rolls: all };
  });
}

function loadoutOf(raw: RawLoadout): Loadout {
  const refinements = raw.weapons.map(({ tier, ranks }) => ranks.map((r): Weapon =>
    ({ ...gearOf("weapon", r), name: `${r.name} R${r.rank}`, base: r.name, tier, refinement: r.rank })));
  return {
    id: raw.id, resonator: resonatorOf(raw.resonator), mode: raw.mode && gearOf("other", raw.mode),
    sequences: raw.sequences.map((g) => gearOf("other", g)), refinements, weapons: refinements.map((r) => r[0]!),
    echoLoadouts: raw.sets.map((set) => ({
      label: set.label, mainslot: gearOf("mainslot", set.mainslot), requires: set.requires, mainstats: set.mainstats,
      sets: set.sonatas.map((g) => gearOf("sonata", g)), two: set.two && gearOf("sonata", set.two),
    })),
    mainstats: raw.mainstats.map((slots, k) => mainstatOf(slots, k >= raw.fallbacks)),
    substats: spreadsOf(raw.substats[0], "ChemX32", false),
    highSubstats: spreadsOf(raw.substats[1], "High Invest", true),
    rotations: raw.rotations, minSequence: raw.rotations.findIndex((n) => n > 0), minEr: raw.minEr,
    minCritRate: raw.minCritRate, useAltIcon: OTHER_ICON.has(raw.id),
  };
}

const loadouts = new Map(catalog.loadouts.map((raw) => [raw.id, loadoutOf(raw)]));
export const KITLESS: Resonator[] = catalog.kitless.map(resonatorOf);
export const ALL_TEAMS: TeamEntry[] = catalog.teams.map(({ members, shown }) =>
  ({ loadouts: members.map(([id]) => loadouts.get(id)!), mdps: members.map(([, main]) => main), shown }));
export const teamKey = (at: number): string => `t${at}`;
export const teamAt = (key: string): TeamEntry | undefined =>
  (/^t\d+$/.test(key) ? ALL_TEAMS[+key.slice(1)] : undefined);
export const currentLoadout = (id: number): number => RETIRED.get(id) ?? id;

export const fits = (l: Loadout, echo: number, mainstat: number): boolean =>
  !!l.echoLoadouts[echo]?.mainstats.includes(mainstat);
export const wearable = (e: EchoLoadout, team: Loadout[]): boolean =>
  !e.requires.length || team.some((l) => e.requires.includes(l.resonator.id));
export const spreadOf = (l: Loadout, high: boolean, erRolls: number): Spread => {
  const tiers = high ? l.highSubstats : l.substats;
  return tiers.find((t) => t.er >= erRolls) ?? tiers.at(-1)!;
};
export const baseSequence = ({ tier }: Resonator): number =>
  ({ [Rarity.Limited]: 0, [Rarity.FreeS0]: 0, [Rarity.FreeS6]: 6, [Rarity.FreeS2]: 2 })[tier];
