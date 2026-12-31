import { keyOf } from "./catalog.js";
import type { StatLine } from "./catalog.js";
import { foldStat } from "./damage.js";
import type { StatRow } from "./damage.js";
import type { Member, Pick } from "./picks.js";
import type { PackedScore } from "./run.js";
import { splitTags, Stat } from "./stats.js";
import type { Attribute, Cast, Input, Node, Position, Scaling, StatKey, Subtype, Type } from "./stats.js";

export const TUNE_BREAK_ENEMY = { name: "Tune Break", color: "#c9d2de" };
export const HIT_PRECISION = 10;
// A second in the units of the engine's `Time`.
const TIME_UNITS = 6000;

// Bars read Energy, Concerto, Forte 1 to 3, Offtune.
export const enum Bar { Energy, Concerto, Forte, Offtune = 5, DirectOfftune }
type Bars = number[];
type Said = [text: number, owner: number | null];

interface RawBullet { at: number; commit: number; mv: number; gives: Bars; word: number }
interface RawPress {
  name: string;
  inputs: Input[];
  node: Node;
  cast: Cast;
  subcast: Cast;
  scaling: Scaling;
  pace: "Pressed" | "Summon" | "Background";
  field: boolean;
  gives: Bars;
  empties: boolean[];
  bullets: RawBullet[];
  ends: Position | null;
  castPriority: number | null;
  animPriority: [frame: number, level: number][];
  chainFrame: number | null;
  breakPoint: number | null;
  endSkill: number;
  opensAt: number;
  cutFrame: number;
  blocks: Record<string, number>;
  blockedCasts: [cast: string, until: number][];
  outroBuff: number;
  timeStop: [from: number, to: number] | null;
  motionStop: [from: number, to: number] | null;
}
interface RawRow {
  press: number;
  who: number;
  from: number;
  at: number;
  game: number;
  frames: number;
  frozen: number;
  active: boolean;
  opens: boolean;
  triggered: boolean;
  before: Bars;
  after: Bars;
  short: boolean[];
  moved: [...Said, when: "cast" | "hit" | "between" | "shared", at: number, gains: number[]][];
  hits: [bullet: number, real: number, game: number, mv: number, average: number, plain: number, crit: number][];
  word: number;
  stats: number[];
  paid: [...Said, stat: number, tag: number, value: number][];
  held: [...Said, left: number, tick: number | null][][];
  wait?: string;
  by?: Said;
  cut?: [at: number, delay: number, into: Input | null, timing: string | null];
}
interface RawLine {
  name: string;
  parts: number[];
  rows: number[];
  shown: number;
  spills: boolean;
  field: number | null;
  sumsField: boolean;
}
export interface Trace {
  members: string[];
  energy: { worn: number; need: number; filled: { hits: number; flat: number; shared: number[]; spent: number }
    | null }[];
  erRolls: [normal: number, high: number][];
  substats: [value: number, lost: number][][];
  score: PackedScore;
  presses: RawPress[];
  texts: string[];
  gameRows: string[][];
  rows: RawRow[];
  sections: RawLine[][];
}

export interface Tags { element: Attribute | null; type: Type | null; subtype: Subtype | null }
export interface Bullet extends Tags { at: number; commit: number; mv: number; gives: Bars }
export interface Press extends Omit<RawPress, "bullets"> { bullets: Bullet[]; input: Input }
export interface StatEntry { stat: StatKey; value: number; source: string; owner: string | null }
// Its times in seconds.
export interface Held { name: string; owner: string; left: number; tick: number | null; gameRows: string[] }
export interface Gain { source: string; owner: string | null; when: RawRow["moved"][number][2]; at: number;
  gains: number[] }
export interface Hit { bullet: number; at: number; clock: number; avg: number; plain: number; crit: number }
export type TimingKind = "Implied" | "Commit" | "Instant" | "Hit";
export interface Cut { at: number; delay: number; into: Input | null; timing: TimingKind; nth: number }

export interface Snap extends Tags {
  press: Press;
  name: string;
  member: string;
  // Whose damage it counts as: a Tune Break's is the enemy's.
  slot: string;
  source: Held | null;
  at: number;
  // The fight's clock, which a time stop holds.
  clock: number;
  frames: number;
  frozen: number;
  active: boolean;
  opens: boolean;
  triggered: boolean;
  cut: Cut | null;
  before: Bars;
  after: Bars;
  short: boolean[];
  maxForte: number[];
  forteScale: number[];
  gains: Gain[];
  hits: Hit[];
  mv: number;
  avg: number;
  stats: StatRow;
  entries: StatEntry[];
  held: { own: Held[]; team: Held[]; enemy: Held[] };
}
// What the log shows as one line: a press, the stages of a move, or all of a field's hits.
export interface Line {
  name: string;
  snap: Snap;
  parts: Snap[];
  members: Snap[];
  mv: number;
  avg: number;
  spill: boolean;
  aggregate: boolean;
  field: number | null;
}
export interface EnergyNeed {
  bar: number | null;
  constant: number;
  gen: { own: number; shared: [ally: string, amount: number][] } | null;
}
export interface Fight {
  sections: Line[][];
  needs: EnergyNeed[];
  // Each member's, on normal and on high substats.
  erRolls: [normal: number, high: number][];
  substats: [value: number, lost: number][][];
}

export const scalerValue = (stats: StatRow, scaling: Scaling): number =>
  (scaling === "Hp" ? foldStat(stats, Stat.BaseHp, Stat.BonusHp, Stat.FlatHp)
    : scaling === "Def" ? foldStat(stats, Stat.BaseDef, Stat.BonusDef, Stat.FlatDef)
    : foldStat(stats, Stat.BaseAtk, Stat.BonusAtk, Stat.FlatAtk));

const tagsOf = (word: number): Tags => {
  const [element, type, subtype] = splitTags(keyOf(0, word));
  return { element, type, subtype };
};
function cutOf([at, delay, into, timing]: NonNullable<RawRow["cut"]>): Cut {
  const [, kind, nth] = /^(\w+)(?:\((-?\d+)\))?$/.exec(timing ?? "Implied")!;
  return { at, delay, into, timing: kind as TimingKind, nth: +(nth ?? 0) };
}
const sum = <T>(of: T[], value: (one: T) => number): number => of.reduce((n, one) => n + value(one), 0);

export function fightOf(members: Member[], trace: Trace): Fight {
  const names = members.map((m) => m.name);
  const nameOf = (who: number | null): string => names[who ?? names.length] ?? TUNE_BREAK_ENEMY.name;
  const ownerOf = (who: number | null): string | null => (who === null ? null : nameOf(who));
  const text = (at: number): string => trace.texts[at]!;
  const presses = trace.presses.map((p): Press => ({ ...p, input: p.inputs[0]!,
    bullets: p.bullets.map(({ word, ...b }) => ({ ...b, ...tagsOf(word) })) }));

  const snaps = trace.rows.map((row): Snap => {
    const press = presses[row.press]!, { maxForte, forteScale } = members[row.who]!.loadout.resonator;
    const heldOf = (pool: number): Held[] => (row.held[pool] ?? []).map(([name, owner, left, tick]) =>
      ({ name: text(name), owner: nameOf(owner), left: left / TIME_UNITS,
        tick: tick === null ? null : tick / TIME_UNITS, gameRows: trace.gameRows[name]! }));
    return {
      ...tagsOf(row.word), press, name: row.wait ?? press.name, member: nameOf(row.who), slot: nameOf(row.from),
      source: row.by ? { name: text(row.by[0]), owner: nameOf(row.by[1]), left: 0, tick: null,
        gameRows: trace.gameRows[row.by[0]]! } : null,
      at: row.at, clock: row.game, frames: row.frames, frozen: row.frozen, active: row.active, opens: row.opens,
      triggered: row.triggered, cut: row.cut ? cutOf(row.cut) : null, before: row.before, after: row.after,
      short: row.short, maxForte, forteScale,
      gains: row.moved.map(([name, owner, when, at, gains]) =>
        ({ source: text(name), owner: ownerOf(owner), when, at, gains })),
      hits: row.hits.map(([bullet, at, clock, , avg, plain, crit]) => ({ bullet, at, clock, avg, plain, crit })),
      mv: sum(row.hits, (hit) => hit[3]), avg: sum(row.hits, (hit) => hit[4]), stats: row.stats,
      entries: row.paid.map(([name, owner, stat, tag, value]) =>
        ({ stat: keyOf(stat, tag), value, source: text(name), owner: ownerOf(owner) })),
      held: { own: heldOf(0), team: heldOf(1), enemy: heldOf(2) },
    };
  });
  const lineOf = (line: RawLine): Line => {
    const own = line.rows.map((at) => snaps[at]!);
    return { name: line.name, snap: snaps[line.shown]!, parts: line.parts.map((at) => snaps[at]!), members: own,
      mv: sum(own, (s) => s.mv), avg: sum(own, (s) => s.avg), spill: line.spills, aggregate: line.sumsField,
      field: line.field };
  };
  return {
    sections: trace.sections.map((lines) => lines.map(lineOf)),
    needs: trace.energy.map(({ worn, need, filled }, who) => ({
      constant: worn, bar: need > 0 ? need : null,
      gen: filled && { own: filled.hits + filled.flat,
        shared: filled.shared.map((n, ally): [string, number] => [nameOf(ally), n]).filter((_, ally) => ally !== who) },
    })),
    erRolls: trace.erRolls, substats: trace.substats,
  };
}
