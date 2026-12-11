/**
 * The comparison page's entry point: boot, routing, and the solve/run passes a filter change
 * drives. What lives where:
 *   page/model.ts    teams, filters, which rows exist, caches, saved solves, the URL hash
 *   page/loading.ts  the loading overlay and the pass that solves the teams a page needs
 *   page/panels.ts   hover-panel markup and wiring
 *   page/table.ts    the comparison page and its handlers
 *   page/team.ts     the team page (team.html), the detail view of one team
 *   solve/solver.ts  the build search (also the Worker entry); solve/teamrun.ts the engine run it scores
 */
import { bestKey } from "../solve/solver.js";
import { paint, breathe, workerPool, cancelQueued } from "./pool.js";
import { runTeam } from "../solve/teamrun.js";
import { TEAMS, filters, results, bestPicks, teamWanted, teamRows, setVisibleRows, visibleRows } from "./model.js";
import type { TeamRow } from "./model.js";
import { applyHash, syncHash, hashParams, pageUrl } from "./hash.js";
import { discardRestoredSolves, loadSolves, saveSolves } from "./solvestore.js";
import { wireSourcePanels } from "./panels.js";
import { renderComparison } from "./table.js";
import { onRefresh } from "./tableactions.js";
import { watchTeamLinks } from "./banners.js";
import { wirePeebToggle } from "./icons.js";
import { wireThemeToggle } from "./theme.js";
import { overlayPhase, overlayHide, barReset, barProgress, ensureBestPicks, redrawWaits } from "./loading.js";
import { showError } from "./errors.js";

const app = document.getElementById("app")!;

/** A link written for the team's old home on this page (`#team=code`, or `#t=code`) goes to its own
 *  page, with the filters it carried. True where it did, and the rest of the load has no business here. */
function leaveForTeam(): boolean {
  const params = hashParams();
  if (!params.get("t") && !params.get("team")) return false;
  location.replace(`./team${location.hash.replace(/(^#|&)team=/, "$1t=")}`);
  return true;
}

/* ------------------------------------------------------------------------------ the passes */

/** Run every row the filters opened that hasn't been run — the bar measures the whole table.
 *  Stops where a newer pass has started; what it ran is kept. */
async function runMissing(rows: TeamRow[], stale: () => boolean): Promise<void> {
  const missing = rows.filter((row) => !results.has(row.key));
  if (!missing.length) return;
  overlayPhase("Running Rotations…", true);
  const cached = rows.length - missing.length;
  barProgress(cached, rows.length);
  for (let i = 0; i < missing.length; i++) {
    if (stale()) return;
    const row = missing[i]!;
    results.set(row.key, runTeam(row.teamKey, row.members, row.combo));
    barProgress(cached + i + 1, rows.length);
    await breathe();
  }
  await paint();
}

/** Which `refresh()` pass is the live one: an older pass checks it after every wait and stops. */
let generation = 0;

const route = (): void => {
  renderComparison();
};

/** A mid-pass redraw: every row in hand that the filters keep. It swaps the table alone and leaves the
 *  filter aside as it stands (`drawPage`); held back while a click, menu or panel is under way. */
function drawInHand(): void {
  if (redrawWaits()) return;
  const rows = teamRows().filter((row) => results.has(row.key));
  if (rows.length === visibleRows.length && rows.every((row, i) => row.key === visibleRows[i]!.key)) return;
  setVisibleRows(rows);
  route();
}

/**
 * Re-expand every team under the current filters, solve and run whatever that opened, redraw. A
 * change that opened nothing new still redraws under the overlay — building the markup isn't free,
 * and every phase here blocks the thread, so the overlay is painted before each one starts.
 */
async function refresh(): Promise<void> {
  // a search made while one is still running takes over: the old pass's teams still in line are
  // dropped, and it stops at its next step — anything it already solved or ran is kept
  const gen = ++generation;
  const stale = (): boolean => gen !== generation;
  cancelQueued();
  const f = structuredClone(filters);
  barReset();
  // the table fills in as teams land, at most every 250ms, rather than all at once at the end
  const filling = setInterval(() => {
    if (!stale()) drawInHand();
  }, 250);
  try {
    const inPlay = Object.entries(TEAMS).filter(([key, members]) => teamWanted(key, members));
    // workers come up while the table draws, but only if there is something to solve
    const solving = inPlay.some(([key, members]) => !bestPicks.has(bestKey(key, members, f)));
    if (solving) workerPool();
    // the rows the new filters drop go at once, the ones they keep stay up
    if (solving || !visibleRows.length) {
      setVisibleRows(teamRows().filter((row) => results.has(row.key)));
      route();
    }

    await ensureBestPicks(inPlay, f, stale);
    if (stale()) return;
    saveSolves();
    const rows = teamRows();
    const cached = rows.filter((row) => results.has(row.key));
    const missing = cached.length !== rows.length;
    // drawn as it loads, so the last draw is no phase of its own
    if (!missing && cached.length) {
      setVisibleRows(cached);
      route();
    } else if (!missing) {
      setVisibleRows([]);
      route();
    }
    await runMissing(rows, stale);
    if (stale()) return;
    if (missing) {
      setVisibleRows(rows);
      route();
    }
  } catch (err) {
    if (stale()) return;
    // a restored solve that no longer fits is retried once without any (the usual published-site break)
    if (discardRestoredSolves()) {
      console.warn("restored solves failed to load; solving the roster here instead", err);
      setVisibleRows([]);
      await refresh();
      return;
    }
    showError(err);
    return;
  } finally {
    clearInterval(filling);
  }
  overlayHide();
}

async function boot(): Promise<void> {
  if (leaveForTeam()) return;
  // listening from the first moment: a link typed in over a table still loading is no less a team's
  addEventListener("hashchange", leaveForTeam);
  onRefresh(refresh, renderComparison);
  wireThemeToggle();
  wirePeebToggle(renderComparison);
  // the rows' panels and links work from the first rows drawn, while the rest still load
  wireSourcePanels(app);
  // a team link pressed keeps its art for the team page to fetch first
  watchTeamLinks();
  // a team's rotation is a page of its own, opened with the filters the table is on
  document.addEventListener("click", (e) => {
    const el = (e.target as Element).closest<HTMLElement>(".gotodetail");
    if (el?.dataset.team) location.assign(pageUrl(el.dataset.team));
  });
  applyHash();
  // the filters and the table's frame up first, as on every page; the rows once the solves are in
  route();
  await loadSolves();
  await refresh();
  syncHash(null);
  // the pool the first compare would otherwise wait on, brought up once the table is on screen
  // (a roster served whole from the shipped solves never asks for it during boot)
  const idle = globalThis.requestIdleCallback ?? ((fn: () => void) => setTimeout(fn, 500));
  idle(() => { workerPool(); });

  // only a real navigation gets here — `syncHash()` writes fire nothing
  addEventListener("hashchange", () => {
    if (applyHash()) {
      void refresh();
      return;
    }
    // a hash that moved nothing is written back as it reads
    syncHash();
    route();
  });
}

boot().catch(showError);
