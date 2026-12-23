import { ask, askNow } from "../state/ask.js";
import type { Combo, Filters, Member, Pick } from "./picks.js";
import type { Fight } from "./trace.js";

type Shares = [name: string, damage: number][];
export interface Score {
  dps: number;
  fightTotal: number;
  fightBySlot: Shares;
  sectionTotals: number[];
  sectionBySlot: Shares[];
  seconds: number;
  sectionSeconds: number[];
  error?: string;
  warning?: string;
}
export interface Solved { picks: Pick[]; rows: Pick[][]; scores: Score[]; hidden: Pick[][]; hiddenScores: Score[] }

export interface TeamRun {
  teamKey: string;
  members: Member[];
  combo: Combo[];
  picks: Pick[];
  total: number;
  bySlot: Map<string, number>;
  sectionTotals: number[];
  sectionBySlot: Map<string, number>[];
  fightTotal: number;
  fightBySlot: Map<string, number>;
  seconds: number;
  sectionSeconds: number[];
  error?: string;
  warning?: string;
  fight?: Fight;
}

// Damage goes as pairs of a name's place in the names and an amount.
export type PackedScore = [names: string[], damage: number, tenths: number, fight: number[], sections: number[],
  bySection: number[][], frames: number[], dpsTenths: number, error?: string | null, warning?: string];
// A row is 0 where it is the best one.
export type Packed = [best: number[], rows: (number[] | 0)[], scores: PackedScore[], hidden?: number[][] | null,
  hiddenScores?: PackedScore[] | null];

const PICK = 6, MATRIX = 1, HIGH_SUBS = 2, ROTATION = 2, FPS = 60;

export function unpackPicks(flat: number[]): Pick[] {
  return Array.from({ length: flat.length / PICK }, (_, m): Pick => {
    const [weapon, echo, mainstat, sequence, refine, flags] = flat.slice(m * PICK) as
      [number, number, number, number, number, number];
    return { weapon, echo, mainstat, sequence, refine, matrix: (flags & MATRIX) > 0, highSubs: (flags & HIGH_SUBS) > 0,
      rotation: flags >> ROTATION };
  });
}
export function unpackScore([names, damage, tenths, fight, sections, bySection, frames, dpsTenths, error,
    warning]: PackedScore): Score {
  const shares = (flat: number[]): Shares =>
    Array.from({ length: flat.length / 2 }, (_, i) => [names[flat[2 * i]!]!, flat[2 * i + 1]!]);
  return {
    dps: dpsTenths / 10, fightTotal: damage, fightBySlot: shares(fight), sectionTotals: sections,
    sectionBySlot: bySection.map(shares), seconds: tenths / 10, sectionSeconds: frames.map((f) => f / FPS),
    ...(error ? { error } : {}), ...(warning ? { warning } : {}),
  };
}
export function unpack([best, rows, scores, hidden, hiddenScores]: Packed): Solved {
  return {
    picks: unpackPicks(best), rows: rows.map((row) => unpackPicks(row || best)), scores: scores.map(unpackScore),
    hidden: (hidden ?? []).map(unpackPicks), hiddenScores: (hiddenScores ?? []).map(unpackScore),
  };
}

export function runOf(teamKey: string, members: Member[], combo: Combo[], picks: Pick[], score: Score): TeamRun {
  const { dps, fightTotal, seconds, sectionTotals, sectionSeconds, error, warning } = score;
  return {
    teamKey, members, combo, picks, total: dps, fightTotal, seconds, sectionTotals, sectionSeconds, error, warning,
    bySlot: new Map(score.fightBySlot.map(([name, v]) => [name, seconds > 0 ? v / seconds : 0])),
    fightBySlot: new Map(score.fightBySlot), sectionBySlot: score.sectionBySlot.map((by) => new Map(by)),
  };
}

export const teamOf = (members: Member[]): [id: number, main: boolean][] =>
  members.map((m) => [m.loadout.id, m.mainDps]);

// Null where it was dropped before its turn came.
export async function solveTeam(members: Member[], filters: Filters, picks: Pick[] | null,
    on: { onShare: (share: number) => void; onDrop: () => void }): Promise<Solved | null> {
  const text = await ask({ team: teamOf(members), filters, picks }, on);
  if (text === null) return null;
  const answer = JSON.parse(text) as Packed | { error: string };
  if ("error" in answer) throw new Error(answer.error);
  return unpack(answer);
}
export async function scoreBuilds(members: Member[], builds: Pick[][]): Promise<Score[]> {
  return unpack(await askNow<Packed>({ team: teamOf(members), builds })).scores;
}
// One of a team's members on every main-stat build they may take, the best first.
export async function mainstatsOf({ members, picks }: TeamRun, who: number): Promise<Solved> {
  return unpack(await askNow<Packed>({ team: teamOf(members), picks, mainstatsOf: who }));
}
