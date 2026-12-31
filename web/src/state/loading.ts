import { fmt } from "../ui/format.js";
import { hasBuild, bestKey } from "../game/picks.js";
import type { Member, Filters } from "../game/picks.js";
import { ROW_CAP, overCap, TEAMS, bestPicks, estimatedRowCount } from "../model.js";
import { loadShipped, saveSolves, isShipped } from "./solvestore.js";
import { paint, solveAll } from "./pool.js";
import { showError } from "../ui/errors.js";

export const overlay = document.getElementById("loading")!;
const overlayStatus = overlay.querySelector<HTMLElement>(".status-text")!;
const overlayCount = overlay.querySelector<HTMLElement>(".progress-count")!;
const overlayFill = overlay.querySelector<HTMLElement>(".progress-fill")!;

let overlayTimer: ReturnType<typeof setTimeout> | undefined;
export function overlayPhase(text: string, now = false): void {
  overlayStatus.textContent = text;
  if (!overlay.hidden) return;
  if (now) { clearTimeout(overlayTimer); overlayTimer = undefined; overlay.hidden = false; return; }
  if (overlayTimer === undefined) overlayTimer = setTimeout(() => {
    overlayTimer = undefined;
    overlay.hidden = false;
  }, 100);
}
// About 100ms of rendering, the overlay's own delay: a smaller redraw would only flash it
const OVERLAY_ROWS = 1_000;
async function overlayNow(text: string, rows = Infinity): Promise<void> {
  overlayPhase(text, rows >= OVERLAY_ROWS);
  await paint();
}

let pressing = false;
addEventListener("pointerdown", () => { pressing = true; }, true);
addEventListener("pointerup", () => { pressing = false; }, true);
addEventListener("pointercancel", () => { pressing = false; }, true);
export const redrawWaits = (): boolean => pressing || !!document.querySelector("body > .pop, .ctxmenu");

export function overlayHide(): void {
  clearTimeout(overlayTimer);
  overlayTimer = undefined;
  overlay.hidden = true;
}

const reported = new Set<string>();
function reportErrored(inPlay: [string, Member[]][], f: Filters): void {
  for (const [key, members] of inPlay) {
    const bk = bestKey(key, members, f);
    const error = bestPicks.get(bk)?.scores.find((s) => s.error !== undefined)?.error;
    if (error === undefined || reported.has(bk) || isShipped(bk)) continue;
    reported.add(bk);
    showError(`${members.map((m) => m.name).join(" / ")}: ${error}`);
  }
}


export function barReset(): void { overlayFill.style.width = "0%"; overlayCount.textContent = ""; }
export function barProgress(done: number, total: number): void {
  overlayFill.style.width = `${total ? (done / total) * 100 : 100}%`;
  overlayCount.textContent = `${fmt(done)} / ${fmt(total)}`;
}

export type SolvePass = [inPlay: [string, Member[]][], f: Filters];

export async function ensureBestPicks(passes: SolvePass[], stale: () => boolean): Promise<boolean> {
  const solved = await solveMissing(passes, stale);
  if (!stale()) for (const [inPlay, f] of passes) reportErrored(inPlay, f);
  return solved;
}

async function solveMissing(passes: SolvePass[], stale: () => boolean): Promise<boolean> {
  for (const [, f] of passes) await loadShipped(f);
  if (stale()) return false;

  const seen = new Set<string>();
  const jobs = passes.map(([inPlay, f]) => {
    const rowsOf = (members: Member[]): number => (members.every((m) => hasBuild(m, f))
      ? estimatedRowCount(members, f) : 0);
    const teams = inPlay.filter(([key, members]) => {
      const bk = bestKey(key, members, f);
      if (bestPicks.has(bk) || seen.has(bk) || !members.every((m) => hasBuild(m, f))) return false;
      seen.add(bk);
      return true;
    }).map((t) => [t, rowsOf(t[1])] as const).sort((a, b) => b[1] - a[1]).map(([t]) => t);
    return { f, teams, rowsOf, rows: teams.reduce((n, [, members]) => n + rowsOf(members), 0) };
  }).filter((job) => job.teams.length);
  if (!jobs.length) return false;

  // The menus undo what goes over the cap, a link does not
  const most = Math.max(...jobs.map((job) => job.rows));
  if (most > ROW_CAP) {
    showError(overCap(most));
    return false;
  }

  const total = jobs.reduce((n, job) => n + job.rows, 0);
  await overlayNow("Running Calculations...");
  if (stale()) return false;
  let done = 0;
  const progress = (): void => {
    if (!stale()) barProgress(done, total);
  };
  progress();

  const share = (rowsOf: (members: Member[]) => number): ((members: Member[], part: number) => void) => {
    const counted = new Map<Member[], number>();
    return (members, part) => {
      const at = Math.min(rowsOf(members), Math.floor(rowsOf(members) * part));
      const was = counted.get(members) ?? 0;
      if (at <= was) return;
      counted.set(members, at);
      done += at - was;
      progress();
    };
  };

  await Promise.all(jobs.map((job) => solveAll(job.teams, job.f, share(job.rowsOf))));
  if (stale()) return false;
  await paint();
  return true;
}

export async function solveQuiet(teamKey: string, f: Filters): Promise<void> {
  const members = TEAMS[teamKey]!;
  await loadShipped(f);
  if (bestPicks.has(bestKey(teamKey, members, f)) || !members.every((m) => hasBuild(m, f))) return;
  await solveAll([[teamKey, members]], f, () => {});
  saveSolves();
}
