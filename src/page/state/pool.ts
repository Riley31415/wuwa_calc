import { solveTeam, bestKey, picksKey, isProgress } from "../../solve/solver.js";
import type { Member, Solved, SolveRequest, SolveResponse, SolveProgress, Filters, Pick } from "../../solve/solver.js";
import { picksCache } from "../model.js";
import { storeSolved, solveFits } from "./solvestore.js";

// Two frames, not one: the first callback runs before its frame is painted
export const paint = (): Promise<void> =>
  new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(() => resolve())));

let lastPaint = performance.now();
export async function breathe(): Promise<void> {
  if (performance.now() - lastPaint <= 50) return;
  await paint();
  lastPaint = performance.now();
}

const WORKER_LIMIT = 8;
const pool: Worker[] = [];
let workerCap: number | undefined;

interface Job {
  id: number; key: string; members: Member[]; f: Filters; known: Pick[] | null;
  onShare: (share: number) => void; done: () => void;
}
const queue: Job[] = [];
const busy = new Map<Worker, Job>();
const inFlight = new Map<string, Promise<void>>();
let jobId = 0;

function dropWorkers(): void {
  for (const w of pool) w.terminate();
  pool.length = 0;
  workerCap = 0;
  queue.unshift(...busy.values());
  busy.clear();
  void drainHere();
}

function fillWorkers(): void {
  workerCap ??= Math.max(1, Math.min(WORKER_LIMIT, (navigator.hardwareConcurrency || 4) - 1));
  for (const w of pool) if (!busy.has(w)) handOut(w);
  while (queue.length && pool.length < workerCap) {
    try {
      const build = document.documentElement.dataset.build || Date.now();
      const w = new Worker(new URL(`./solver.js?v=${build}`, import.meta.url), { type: "module" });
      pool.push(w);
      listen(w);
      handOut(w);
    } catch (err) {
      console.warn("Workers unavailable, optimizing on the main thread instead:", err);
      workerCap = pool.length;
    }
  }
  if (!pool.length) void drainHere();
}

function listen(w: Worker): void {
  w.onmessage = ({ data }: MessageEvent<SolveResponse | SolveProgress>) => {
    const job = busy.get(w);
    if (!job || data.id !== job.id) return;
    if (isProgress(data)) {
      job.onShare(data.share);
      return;
    }
    const solved: Solved = { picks: data.picks, rows: data.rows, scores: data.scores, hidden: data.hidden ?? [],
      hiddenScores: data.hiddenScores ?? [] };
    if (solveFits(bestKey(job.key, job.members, job.f), solved)) {
      settle(w, job, solved);
      return;
    }
    console.warn(`the workers are on a different build than this page (first seen on ${job.key});`
      + ` solving the rest here. Reload once the rebuild has landed.`);
    dropWorkers();
  };
  w.onerror = (e) => {
    const job = busy.get(w);
    e.preventDefault();
    if (!job) return;
    console.warn(`worker failed on ${job.key}, solving it here:`, e.message);
    settle(w, job, solveTeam(job.key, job.members, job.f, job.known));
  };
}

function settle(w: Worker, job: Job, solved: Solved): void {
  storeSolved(job.key, solved, job.f);
  busy.delete(w);
  job.done();
  handOut(w);
}

function handOut(w: Worker): void {
  const job = queue.shift();
  if (!job) return;
  busy.set(w, job);
  const request: SolveRequest = { id: job.id, teamKey: job.key, filters: job.f, picks: job.known };
  w.postMessage(request);
}

let draining = false;
async function drainHere(): Promise<void> {
  if (draining) return;
  draining = true;
  for (let job = queue.shift(); job; job = queue.shift()) {
    storeSolved(job.key, solveTeam(job.key, job.members, job.f, job.known, job.onShare), job.f);
    job.done();
    await breathe();
  }
  draining = false;
}

export function cancelQueued(): void {
  for (const job of queue.splice(0)) job.done();
}

export function solveAll(teams: [string, Member[]][], f: Filters, share: (members: Member[],
    part: number) => void): Promise<void> {
  const waits = teams.map(([key, members]) => {
    const bk = bestKey(key, members, f);
    const out = inFlight.get(bk);
    if (out) return out.then(() => share(members, 1));
    const solved = new Promise<void>((resolve) => queue.push({
      id: jobId++, key, members, f, known: picksCache.get(picksKey(key, members, f)) ?? null,
      onShare: (part) => share(members, part),
      done: () => {
        inFlight.delete(bk);
        share(members, 1);
        resolve();
      },
    }));
    inFlight.set(bk, solved);
    return solved;
  });
  fillWorkers();
  return Promise.all(waits).then(() => undefined);
}
