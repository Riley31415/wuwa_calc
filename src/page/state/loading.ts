/**
 * What both pages that solve share: the loading overlay and its bar, the pass that solves the teams
 * a page needs, and the one-team solve a pick menu asks for out of sight. Errors are errors.ts's.
 */
import { fmt } from "../display.js";
import { hasBuild, bestKey } from "../../solve/solver.js";
import type { Member, Filters } from "../../solve/solver.js";
import { TEAMS, bestPicks, estimatedRowCount } from "../model.js";
import { loadShipped, saveSolves, isShipped } from "./solvestore.js";
import { paint, solveAll } from "./pool.js";
import { showError } from "../ui/errors.js";

/* ---------------------------------------------------------------------------------- overlay */

export const overlay = document.getElementById("loading")!;
const overlayStatus = overlay.querySelector<HTMLElement>(".status-text")!;
const overlayCount = overlay.querySelector<HTMLElement>(".progress-count")!;
const overlayFill = overlay.querySelector<HTMLElement>(".progress-fill")!;

/** A phase with real work behind it (`now`) puts the overlay up at once; a render-only change
 *  waits 100ms so a quick redraw doesn't flash it. */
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
/** Put a phase up and let the browser actually draw it: `overlayPhase()` only sets the flag, and a
 *  phase that blocks the thread on the next line never gives the 100ms timer a frame to fire in —
 *  which is why a long render used to run behind a page that simply froze. `rows` is how much work
 *  is coming: a redraw small enough to be over before the overlay would have shown keeps the
 *  delayed form and doesn't flash — a render ran ~60ms at 700 rows (Oct 2026), so ~1000 is 100ms. */
const OVERLAY_ROWS = 1_000;
async function overlayNow(text: string, rows = Infinity): Promise<void> {
  overlayPhase(text, rows >= OVERLAY_ROWS);
  await paint();
}

/** Whether a redraw mid-load should wait: a press still down, whose click it would land between (the
 *  row under it replaced), or a menu or panel open that it would take down. */
let pressing = false;
addEventListener("pointerdown", () => { pressing = true; }, true);
addEventListener("pointerup", () => { pressing = false; }, true);
addEventListener("pointercancel", () => { pressing = false; }, true);
export const redrawWaits = (): boolean => pressing || !!document.querySelector("body > .pop, .ctxmenu");

/** The overlay down. */
export function overlayHide(): void {
  clearTimeout(overlayTimer);
  overlayTimer = undefined;
  overlay.hidden = true;
}

/** Each team whose solve threw here, by solve key, once: its error goes up on the error screen. A shipped one
 *  only keeps its error row: precompute already reported it. */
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


/** The bar counts the rows the teams being solved open, from empty on each pass. */
export function barReset(): void { overlayFill.style.width = "0%"; overlayCount.textContent = ""; }
export function barProgress(done: number, total: number): void {
  overlayFill.style.width = `${total ? (done / total) * 100 : 100}%`;
  overlayCount.textContent = `${fmt(done)} / ${fmt(total)}`;
}

/** The teams in play under one filter state: a page solves one or more of these, on one bar. */
export type SolvePass = [inPlay: [string, Member[]][], f: Filters];

/** Solve every team in play whose answer isn't in hand, every pass at once — the bar counts the rows they
 *  are opening. Stops where a newer pass has started. Every team in play whose solve threw, saved or new,
 *  has its error put up (`reportErrored`).
 *  @returns whether anything was solved. */
export async function ensureBestPicks(passes: SolvePass[], stale: () => boolean): Promise<boolean> {
  const solved = await solveMissing(passes, stale);
  if (!stale()) for (const [inPlay, f] of passes) reportErrored(inPlay, f);
  return solved;
}

async function solveMissing(passes: SolvePass[], stale: () => boolean): Promise<boolean> {
  for (const [, f] of passes) await loadShipped(f);
  if (stale()) return false;

  // a role with no weapon it may hold, or no chain level its rotation covers, has no build, and
  // its teams drop out; the heaviest teams (most rows to open) go first so the pool's tail isn't
  // one worker on a 5x team. A team two passes give one key (no member either changes) is solved once.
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
    return { f, teams, rowsOf };
  }).filter((job) => job.teams.length);
  if (!jobs.length) return false;

  // the rows these teams are about to open, not the teams themselves: one team with every axis
  // compared is a thousand rows of work and "0 / 1" says nothing about it. A team's own share
  // lands when its solve comes back, so the bar steps by whatever that team was worth.
  const total = jobs.reduce((n, job) => job.teams.reduce((m, [, members]) => m + job.rowsOf(members), n), 0);
  await overlayNow("Running Calculations...");
  if (stale()) return false;
  let done = 0;
  // the bar is the newest pass's alone: an older one's teams finishing behind it move nothing
  const progress = (): void => {
    if (!stale()) barProgress(done, total);
  };
  progress();

  // A team's own share of the bar, filled in as its solve reports how far in it is — one team with
  // every axis compared is the whole phase, and without this the bar sits at zero for all of it.
  // Counted per team and pass so a report can only ever move that team's own part forward.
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

/** One team solved under `f` with no overlay and no redraw — what an open pick menu reads its Compare
 *  figures off (pickmenu.ts). */
export async function solveQuiet(teamKey: string, f: Filters): Promise<void> {
  const members = TEAMS[teamKey]!;
  await loadShipped(f);
  if (bestPicks.has(bestKey(teamKey, members, f)) || !members.every((m) => hasBuild(m, f))) return;
  await solveAll([[teamKey, members]], f, () => {});
  saveSolves();
}

