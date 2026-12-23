import { fmt } from "../ui/format.js";
import type { Answered, Asked } from "./rustworker.js";

export const enum Tier { Limited, FreeS6, FreeS2, FreeS0 }
export interface Weapon { id: number; name: string; tier: Tier; ranks: { label: string }[] }
export interface Loadout {
  id: number;
  resonator: { id: number; name: string; element: number; tier: Tier };
  sequences: unknown[];
  rotations: number[];
  weapons: Weapon[];
}
export interface Member { loadout: Loadout; main: boolean }
export type Team = Member[];
export type Cost = "s0r0" | "s0r1mdps" | "s0r1" | "s2r1mdps" | "s3r1mdps" | "s6r1mdps" | "s6r1mdps_s2r1" | "s6r5mdps"
  | "s6r5";
export interface Filters {
  cost: Cost;
  matrix: string[];
  substats?: string[];
  scoped?: { resonator: string; on: "rank"; axis: "refines"; value: string }[];
}
export interface Pick {
  weapon: number;
  echo: number;
  mainstat: number;
  sequence: number;
  rank: number;
  rotation: number;
  matrix: boolean;
  highSubs: boolean;
}
export interface Job { team: Team; filters: Filters; picks?: Pick[] }
export interface Build { picks: Pick[]; dpr: number; dps: number }

interface Catalog { loadouts: Loadout[]; teams: { members: [id: number, main: boolean][]; shown: boolean }[] }
type PackedScore = [names: string[], damage: number, tenths: number, fight: number[], sections: number[],
  bySection: unknown[], frames: number[], dpsTenths: number, ...rest: unknown[]];
type Packed = [best: number[], rows: (number[] | 0)[], scores: PackedScore[], ...hidden: unknown[]] | { error: string };
interface Shipped { solves: [key: string, packed: Packed][] }
interface Waiting extends Asked { done: (text: string) => void; failed: (error: Error) => void }

const WORKERS = Math.max(1, Math.min(8, navigator.hardwareConcurrency - 1));
const PICK = 6, MATRIX = 1, HIGH_SUBS = 2, ROTATION = 2, ERROR = 8, REDRAW = 400;
const compiling = WebAssembly.compileStreaming(fetch(new URL("../wasm/phrololab.wasm", import.meta.url),
  { cache: "no-cache" }));
const queue: Waiting[] = [], idle: Worker[] = [];
let asked = 0, workers = 0;

function startWorker(): Worker {
  workers++;
  const build = document.documentElement.dataset.build ?? "";
  return new Worker(new URL(`./rustworker.js?v=${build}`, import.meta.url), { type: "module" });
}
function handOut(): void {
  while (queue.length && (idle.length || workers < WORKERS)) {
    const worker = idle.pop() ?? startWorker(), { done, failed, ...message } = queue.shift()!;
    worker.onmessage = ({ data }: MessageEvent<Answered>) => {
      idle.push(worker);
      if (data.kind === "answer") done(data.text);
      else failed(new Error(data.why));
      handOut();
    };
    worker.onerror = (e) => { failed(new Error(e.message)); };
    worker.postMessage(message satisfies Asked);
  }
}
async function ask(request: unknown): Promise<string> {
  const compiled = await compiling;
  return new Promise((done, failed) => {
    queue.push({ id: asked++, request, compiled, done, failed });
    handOut();
  });
}

const known = new Map<number, Team>();
export async function readCatalog(): Promise<{ loadouts: Loadout[]; teams: Team[]; listed: Team[] }> {
  const { loadouts, teams } = JSON.parse(await ask({ catalog: true })) as Catalog;
  const byId = new Map(loadouts.map((l) => [l.id, l]));
  for (const [at, { members }] of teams.entries()) {
    known.set(at, members.map(([id, main]) => ({ loadout: byId.get(id)!, main })));
  }
  return { loadouts, teams: [...known.values()], listed: [...known.values()].filter((_, at) => teams[at]!.shown) };
}
export const listedTeams = async (): Promise<Team[]> => (await readCatalog()).listed;

export const filtersOf = (team: Team, cost: Cost, matrix: boolean): Filters =>
  ({ cost, matrix: matrix ? team.map((m) => m.loadout.resonator.name) : [] });
const keyOf = ({ team, filters, picks }: Job): string =>
  JSON.stringify([team.map(({ loadout, main }) => [loadout.id, main]), filters, picks]);
const solved = new Map<string, Build[]>();
export const solvedOf = (job: Job): Build[] => solved.get(keyOf(job)) ?? [];

function unpacked(packed: Packed): Build[] {
  if ("error" in packed) throw new Error(packed.error);
  const [best, rows, scores] = packed;
  return scores.flatMap((score, i) => {
    if (typeof score[ERROR] === "string") return [];
    const flat = rows[i] || best, sections = score[4], dpsTenths = score[7];
    const picks = Array.from({ length: flat.length / PICK }, (_, m): Pick => {
      const [weapon = 0, echo = 0, mainstat = 0, sequence = 0, rank = 0, flags = 0] = flat.slice(m * PICK);
      return { weapon, echo, mainstat, sequence, rank, rotation: flags >> ROTATION, matrix: (flags & MATRIX) > 0,
        highSubs: (flags & HIGH_SUBS) > 0 };
    });
    return [{ picks, dpr: Math.floor(sections.reduce((a, b) => a + b, 0) / sections.length),
      dps: Math.floor(dpsTenths / 10) }];
  });
}

async function readShipped(cost: Cost, matrix: boolean): Promise<void> {
  const name = cost === "s0r1" ? "default" : cost;
  const files = await Promise.all((matrix ? [name, `${name}_mx`] : [name]).map((file) =>
    fetch(`./solves/${file}.json`, { cache: "no-cache" })));
  if (!files.every((file) => file.ok)) return;
  const read = await Promise.all(files.map((file) => file.json() as Promise<Shipped>));
  for (const [key, packed] of read.flatMap(({ solves }) => solves)) {
    const team = known.get(Number.parseInt(key.slice(1)));
    if (team) solved.set(keyOf({ team, filters: filtersOf(team, cost, matrix) }), unpacked(packed));
  }
}
const shipped = new Map<string, Promise<void>>();
async function shippedFor({ filters: { cost, matrix, substats, scoped }, picks }: Job): Promise<void> {
  if (substats ?? scoped ?? picks) return;
  const key = `${cost}|${matrix.length > 0}`;
  if (!shipped.has(key)) shipped.set(key, readShipped(cost, matrix.length > 0));
  await shipped.get(key);
}

const bar = document.getElementById("loading")!;
function showProgress(done: number, all: number): void {
  bar.hidden = done === all;
  bar.querySelector(".status-text")!.textContent = "Running Calculations...";
  bar.querySelector(".progress-count")!.textContent = `${fmt(done)} / ${fmt(all)}`;
  bar.querySelector<HTMLElement>(".progress-fill")!.style.width = `${done / all * 100}%`;
}

let latest = 0;
// Drops what an earlier call still has queued: that call then never ends
export async function solveAll(jobs: Job[], redraw: () => void): Promise<void> {
  const run = ++latest;
  queue.length = 0;
  await Promise.all(jobs.map(shippedFor));
  if (run !== latest) return new Promise(() => undefined);
  const missing = jobs.filter((job) => !solved.has(keyOf(job)));
  let done = 0, drawn = performance.now();
  showProgress(0, missing.length);
  await Promise.all(missing.map(async (job) => {
    const { team, filters, picks } = job;
    const text = await ask({ team: team.map(({ loadout, main }) => [loadout.id, main]), filters,
      picks: picks?.map((pick) => ({ ...pick, refine: pick.rank })) ?? null });
    solved.set(keyOf(job), unpacked(JSON.parse(text) as Packed));
    if (run !== latest) return;
    showProgress(++done, missing.length);
    if (performance.now() - drawn < REDRAW) return;
    redraw();
    drawn = performance.now();
  })).finally(() => { bar.hidden ||= run === latest; });
  if (run === latest) redraw();
}
