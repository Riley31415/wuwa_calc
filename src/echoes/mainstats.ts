import { Buff } from "../engine/def/gear.js";
import type { StatLine } from "../engine/def/gear.js";
import { Stat, Attribute, scopedStat, statLabel, STAT_NAME, TAG_NAME } from "../engine/def/stats.js";
import type { Tag } from "../engine/def/stats.js";

export const enum Mainstat {
  CR4, CD4, ATK4, HP4, DEF4,
  ER3, ATK3, HP3, DEF3,
  Glacio3, Fusion3, Electro3, Aero3, Spectro3, Havoc3,
  ATK1, HP1, DEF1,
}

const ELEMENTS: Mainstat[] = [
  Mainstat.Glacio3, Mainstat.Fusion3, Mainstat.Electro3, Mainstat.Aero3, Mainstat.Spectro3, Mainstat.Havoc3,
];

type MainEntry = readonly [Stat, number] | readonly [Stat, number, Tag];

const MAIN: Record<Mainstat, MainEntry> = {
  [Mainstat.CR4]: [Stat.CritRate, 22], [Mainstat.CD4]: [Stat.CritDmg, 44],
  [Mainstat.ATK4]: [Stat.BonusAtk, 33], [Mainstat.HP4]: [Stat.BonusHp, 33], [Mainstat.DEF4]: [Stat.BonusDef, 41.8],
  [Mainstat.ER3]: [Stat.ER, 32], [Mainstat.ATK3]: [Stat.BonusAtk, 30],
  [Mainstat.HP3]: [Stat.BonusHp, 30], [Mainstat.DEF3]: [Stat.BonusDef, 38],
  [Mainstat.Glacio3]:  [Stat.DmgBonus, 30, Attribute.Glacio],
  [Mainstat.Fusion3]:  [Stat.DmgBonus, 30, Attribute.Fusion],
  [Mainstat.Electro3]: [Stat.DmgBonus, 30, Attribute.Electro],
  [Mainstat.Aero3]:    [Stat.DmgBonus, 30, Attribute.Aero],
  [Mainstat.Spectro3]: [Stat.DmgBonus, 30, Attribute.Spectro],
  [Mainstat.Havoc3]:   [Stat.DmgBonus, 30, Attribute.Havoc],
  [Mainstat.ATK1]: [Stat.BonusAtk, 18], [Mainstat.HP1]: [Stat.BonusHp, 22.8], [Mainstat.DEF1]: [Stat.BonusDef, 18],
};

const SECONDARY: Record<number, readonly [Stat, number]> =
  { 4: [Stat.FlatAtk, 150], 3: [Stat.FlatAtk, 100], 1: [Stat.FlatHp, 2280] };

// Reads the enum's order: every 4-cost, then every 3-cost, then every 1-cost.
export const costOf = (key: Mainstat): number => (key <= Mainstat.DEF4 ? 4 : key <= Mainstat.Havoc3 ? 3 : 1);

export const mainLines = (key: Mainstat): StatLine[] => [MAIN[key], SECONDARY[costOf(key)]!];

const label = (key: Mainstat): string => {
  const [stat, , tag] = MAIN[key];
  const text = tag ? TAG_NAME[tag] : STAT_NAME[stat].replace("%", "");
  const word = text.includes(" ") ? text.split(" ").map((part) => part[0]).join("") : text;
  return costOf(key) === 1 ? word.toLowerCase() : word;
};

export const slotName = (key: Mainstat): string => {
  const [stat, , tag] = MAIN[key];
  return `${costOf(key)}C ${statLabel(tag ? scopedStat(tag, stat) : stat)}`;
};

const SLOT_BUFFS = new WeakMap<MainstatBuild, Buff[]>();
export const mainstatSlotBuffs = (build: MainstatBuild): Buff[] => SLOT_BUFFS.get(build) ?? [];

// A 43311 build the solver may prune: its 4-cost moves only crit, so CR vs CD ranks alike over all
// 3-costs, and ele/ele, atk/ele, atk/atk rise then fall. HP and ER feed conversions: never pruned.
export interface CritLine {
  four: Mainstat;
  atk: number;
  element: Mainstat | null;
  ones: string;
}
const CRIT_LINES = new WeakMap<MainstatBuild, CritLine>();
export const critLineOf = (build: MainstatBuild): CritLine | undefined => CRIT_LINES.get(build);

const critLine = (slots: Mainstat[]): CritLine | undefined => {
  if (slots.map(costOf).join("") !== "43311") return undefined;
  const [four, a, b] = slots as [Mainstat, Mainstat, Mainstat];
  if (four !== Mainstat.CR4 && four !== Mainstat.CD4) return undefined;
  const threes = [a, b];
  if (!threes.every((k) => k === Mainstat.ATK3 || ELEMENTS.includes(k))) return undefined;
  const elements = threes.filter((k) => k !== Mainstat.ATK3);
  if (elements.length === 2 && elements[0] !== elements[1]) return undefined;
  return { four, atk: 2 - elements.length, element: elements[0] ?? null, ones: slots.slice(3).join(",") };
};

const SLOTS = 5, COST_CAP = 12;

export class MainstatBuild {
  constructor(readonly name: string, readonly slots: readonly Mainstat[]) {}
}

export function mainstats(...slots: Mainstat[]): MainstatBuild {
  slots = [...slots].sort((a, b) => costOf(b) - costOf(a));
  const spec = slots.map((key) => `${label(key)}${costOf(key)}`).join(" ");
  if (slots.length !== SLOTS) throw new Error(`mainstats(${spec}): ${slots.length} echoes, expected ${SLOTS}`);
  const cost = slots.reduce((n, key) => n + costOf(key), 0);
  if (cost > COST_CAP) throw new Error(`mainstats(${spec}): costs ${cost}, over the ${COST_CAP} cap`);

  const build = new MainstatBuild(`${slots.map(costOf).join("")} ${slots.map(label).join(" ")}`, slots);
  SLOT_BUFFS.set(build, slots.map((key) => new Buff({ name: slotName(key), stats: mainLines(key) })));
  const line = critLine(slots);
  if (line) CRIT_LINES.set(build, line);
  return build;
}

const ER_FALLBACK = new WeakSet<MainstatBuild>();
export const erFallback = (build: MainstatBuild): boolean => ER_FALLBACK.has(build);
export const erThrees = (build: MainstatBuild): number => build.slots.filter((k) => k === Mainstat.ER3).length;

const multisets = <T>(keys: T[], n: number): T[][] =>
  (n === 0 ? [[]] : keys.flatMap((key, i) => multisets(keys.slice(i), n - 1).map((rest) => [key, ...rest])));

export function mainstatOptions(...options: Mainstat[]): MainstatBuild[] {
  const c4 = options.filter((key) => costOf(key) === 4);
  const c3 = options.filter((key) => costOf(key) === 3);
  const c1 = options.filter((key) => costOf(key) === 1);
  const builds: MainstatBuild[] = [];
  for (const four of c4) for (const three of multisets(c3, 2)) for (const one of multisets(c1, 2)) {
    builds.push(mainstats(four, ...three, ...one));
  }
  for (const four of multisets(c4, 2)) for (const one of multisets(c1, 3)) builds.push(mainstats(...four, ...one));
  if (c1.includes(Mainstat.HP1)) {
    for (const four of c4) for (const one of multisets(c1, 4)) builds.push(mainstats(four, ...one));
  }
  // ER 3-costs the list left out go last, so saved build indices hold
  if (!c3.includes(Mainstat.ER3)) {
    for (const four of c4) for (const three of multisets([...c3, Mainstat.ER3], 2)) {
      if (!three.includes(Mainstat.ER3)) continue;
      for (const one of multisets(c1, 2)) {
        const build = mainstats(four, ...three, ...one);
        ER_FALLBACK.add(build);
        builds.push(build);
      }
    }
  }
  return builds;
}

const ones = (n: number): Mainstat[][] => multisets([Mainstat.ATK1, Mainstat.HP1], n);

const C3_KEYS: Array<Mainstat | null> = [null, Mainstat.ER3, Mainstat.ATK3];
const C4_KEYS = [Mainstat.CR4, Mainstat.CD4, Mainstat.ATK4, Mainstat.HP4];

const elements = (spec: Array<Mainstat | null>): Mainstat[][] =>
  spec.includes(null) ? ELEMENTS.map((e) => spec.map((key) => key ?? e)) : [spec as Mainstat[]];

export const ALL_MAINSTATS: MainstatBuild[] = [];
const build = (...slots: Mainstat[]): void => { ALL_MAINSTATS.push(mainstats(...slots)); };

for (const c4 of C4_KEYS) {
  for (const pair of multisets(C3_KEYS, 2)) {
    for (const c3 of elements(pair)) for (const c1 of ones(2)) build(c4, ...c3, ...c1);
  }
  for (const key of C3_KEYS) {
    for (const c3 of elements([key])) for (const c1 of ones(3)) build(c4, ...c3, ...c1);
  }
}

for (const c4 of multisets(C4_KEYS, 2)) for (const c1 of ones(3)) build(...c4, ...c1);

for (const c4 of C4_KEYS) for (const c1 of ones(4)) build(c4, ...c1);
for (const c1 of ones(SLOTS)) build(...c1);

for (const c4 of [Mainstat.CR4, Mainstat.CD4, Mainstat.DEF4]) build(c4, Mainstat.ER3, Mainstat.ER3, Mainstat.DEF1,
  Mainstat.DEF1);
