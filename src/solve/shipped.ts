/**
 * The shipped solves' file format (`dist/solves/*.json`): a `SolveSave`'s solves and picks packed without loss — picks
 * as numbers, each score's names once, and every figure the others give left out. `unpack(pack(x))` is `x`.
 */
import type { Pick, Solved } from "./solver.js";
import type { RowScore } from "./teamrun.js";

/** A packed file: `v` tells it from the plain `{ solves, picks }` shipped before. */
export interface PackedSave { v: 2; solves: [string, PackedSolved][]; picks: [string, number[]][] }
/** picks, rows (0: the picks themselves), scores, then hidden rows and their scores where the solve has them. */
type PackedSolved = [number[], (number[] | 0)[], PackedScore[], (number[][] | null)?, (PackedScore[] | null)?];
/** names, fightTotal, seconds, fightBySlot, sectionTotals, sectionBySlot, sectionSeconds (in frames where that is
 *  exact, else "s" and the seconds), then total and bySlot only where they are not the fight's over its seconds, then
 *  the error. */
type PackedScore = [string[], number, number, number[], number[], number[][], number[] | ["s", ...number[]] | null,
  number | null, number[] | null, string?];

const packPicks = (picks: readonly Pick[]): number[] =>
  picks.flatMap((p) => [p.weapon, p.echo, p.mainstat, p.sequence, p.refine, (p.matrix ? 1 : 0) | (p.highSubs ? 2 : 0)]);
const unpackPicks = (flat: readonly number[]): Pick[] => {
  const out: Pick[] = [];
  for (let i = 0; i < flat.length; i += 6) {
    out.push({
      weapon: flat[i]!, echo: flat[i + 1]!, mainstat: flat[i + 2]!, sequence: flat[i + 3]!, refine: flat[i + 4]!,
      matrix: (flat[i + 5]! & 1) !== 0, highSubs: (flat[i + 5]! & 2) !== 0,
    });
  }
  return out;
};
const same = (a: readonly number[], b: readonly number[]): boolean => a.length === b.length &&
  a.every((v, i) => v === b[i]);

function packScore(s: RowScore): PackedScore {
  const names: string[] = [];
  const at = (name: string): number => {
    const i = names.indexOf(name);
    return i >= 0 ? i : names.push(name) - 1;
  };
  const pairs = (by: readonly [string, number][]): number[] => by.flatMap(([n, v]) => [at(n), v]);
  const fight = pairs(s.fightBySlot);
  const sections = s.sectionBySlot.map(pairs);
  const by = pairs(s.bySlot);
  // the per-second figures are the fight's over its seconds, wherever that division gives them back exactly
  const perSecond = s.seconds > 0 && s.bySlot.length === s.fightBySlot.length
    && s.bySlot.every(([n, v], i) => s.fightBySlot[i]![0] === n && s.fightBySlot[i]![1] / s.seconds === v);
  const frames = s.sectionSeconds?.map((v) => Math.round(v * 60));
  const inFrames = !!frames && frames.every((f, i) => f / 60 === s.sectionSeconds![i]);
  const out: PackedScore = [names, s.fightTotal, s.seconds, fight, s.sectionTotals, sections,
    s.sectionSeconds === undefined ? null : inFrames ? frames! : ["s", ...s.sectionSeconds],
    s.seconds > 0 && s.fightTotal / s.seconds === s.total ? null : s.total, perSecond ? null : by];
  if (s.error !== undefined) out.push(s.error);
  return out;
}
function unpackScore(p: PackedScore): RowScore {
  const [names, fightTotal, seconds, fight, sectionTotals, sections, secs, total, by, error] = p;
  const pairs = (flat: readonly number[]): [string, number][] => {
    const out: [string, number][] = [];
    for (let i = 0; i < flat.length; i += 2) out.push([names[flat[i]!]!, flat[i + 1]!]);
    return out;
  };
  const fightBySlot = pairs(fight);
  const out: RowScore = {
    total: total ?? fightTotal / seconds,
    bySlot: by ? pairs(by) : fightBySlot.map(([n, v]): [string, number] => [n, v / seconds]),
    sectionTotals, sectionBySlot: sections.map(pairs), fightTotal, fightBySlot, seconds,
  };
  if (secs) out.sectionSeconds = secs[0] === "s" ? (secs.slice(1) as number[]) : (secs as number[]).map((v) => v / 60);
  if (error !== undefined) out.error = error;
  return out;
}

export function pack(save: { solves: [string, Solved][]; picks: [string, Pick[]][] }): PackedSave {
  return {
    v: 2,
    solves: save.solves.map(([key, s]): [string, PackedSolved] => {
      const picks = packPicks(s.picks);
      const out: PackedSolved = [picks, s.rows.map((r) => {
        const flat = packPicks(r);
        return same(flat, picks) ? 0 : flat;
      }), s.scores.map(packScore)];
      if (s.hidden !== undefined || s.hiddenScores !== undefined) {
        out.push(s.hidden ? s.hidden.map(packPicks) : null, s.hiddenScores ? s.hiddenScores.map(packScore) : null);
      }
      return [key, out];
    }),
    picks: save.picks.map(([key, p]): [string, number[]] => [key, packPicks(p)]),
  };
}
/** A shipped file as the page reads it, packed or plain. */
export function unpack(file: PackedSave | { solves: [string, Solved][]; picks: [string, Pick[]][] }):
    { solves: [string, Solved][]; picks: [string, Pick[]][] } {
  if (!("v" in file)) return file;
  return {
    solves: file.solves.map(([key, [picks, rows, scores, hidden, hiddenScores]]): [string, Solved] => {
      const out: Solved = { picks: unpackPicks(picks), rows: rows.map((r) => unpackPicks(r === 0 ? picks : r)),
        scores: scores.map(unpackScore) };
      if (hidden) out.hidden = hidden.map(unpackPicks);
      if (hiddenScores) out.hiddenScores = hiddenScores.map(unpackScore);
      return [key, out];
    }),
    picks: file.picks.map(([key, p]): [string, Pick[]] => [key, unpackPicks(p)]),
  };
}
