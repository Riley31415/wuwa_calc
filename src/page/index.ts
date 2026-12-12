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
import { breathe, cancelQueued } from "./state/pool.js";
import { runTeam } from "../solve/teamrun.js";
import { TEAMS, filters, results, bestPicks, teamWanted, teamRows, setVisibleRows, visibleRows } from "./model.js";
import type { TeamRow } from "./model.js";
import { applyHash, syncHash, hashParams, pageUrl } from "./state/hash.js";
import { discardRestoredSolves, loadSolves, saveSolves } from "./state/solvestore.js";
import { wireSourcePanels } from "./ui/panels.js";
import { renderComparison } from "./table/table.js";
import { onRefresh } from "./table/tableactions.js";
import { watchTeamLinks } from "./ui/banners.js";
import { wirePeebToggle } from "./ui/icons.js";
import { wireThemeToggle } from "./ui/theme.js";
import { overlayHide, barReset, ensureBestPicks, redrawWaits } from "./state/loading.js";
import { showError } from "./ui/errors.js";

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

/** Run each row no solve scored (a pinned build the solves don't list), the calculations' last step. Stops where
 *  a newer pass has started; what it ran is kept. */
async function runPins(rows: TeamRow[], stale: () => boolean): Promise<void> {
  for (const row of rows) {
    if (results.has(row.key)) continue;
    if (stale()) return;
    results.set(row.key, runTeam(row.teamKey, row.members, row.combo));
    await breathe();
  }
}

/** Which `refresh()` pass is the live one: an older pass checks it after every wait and stops. */
let generation = 0;

/** Nothing drawn, the boot gif up, until a row is in hand or a `done` pass found none. */
let drawn = false;
const route = (done = false): void => {
  if (!drawn && !visibleRows.length && !done) return;
  drawn = true;
  renderComparison();
};

/** A mid-pass redraw: every row in hand that the filters keep. It swaps the table alone and leaves the
 *  filter aside as it stands (`drawPage`); held back while a click, menu or panel is under way. */
function drawInHand(): void {
  const rows = teamRows().filter((row) => results.has(row.key));
  if (rows.length === visibleRows.length && rows.every((row, i) => row.key === visibleRows[i]!.key)) return;
  setVisibleRows(rows);
  route();
}

/**
 * Re-expand every team under the current filters, solve whatever that opened and run the pins no solve
 * scored, redraw. A change that opened nothing new still redraws under the overlay — building the markup
 * isn't free, and every phase here blocks the thread, so the overlay is painted before each one starts.
 */
async function refresh(): Promise<void> {
  // a search made while one is still running takes over: the old pass's teams still in line are
  // dropped, and it stops at its next step — anything it already solved or ran is kept
  const gen = ++generation;
  const stale = (): boolean => gen !== generation;
  cancelQueued();
  const f = structuredClone(filters);
  barReset();
  // the table fills in as teams land, at most every 250ms, rather than all at once at the end; a tick
  // with no solve or run landed since the last draw has nothing new (a pin redraws on its own)
  let drawnSolves = -1, drawnRuns = -1;
  const filling = setInterval(() => {
    if (stale() || redrawWaits() || (drawnSolves === bestPicks.size && drawnRuns === results.size)) return;
    drawInHand();
    drawnSolves = bestPicks.size;
    drawnRuns = results.size;
  }, 250);
  try {
    const inPlay = Object.entries(TEAMS).filter(([key, members]) => teamWanted(key, members));
    const solving = inPlay.some(([key, members]) => !bestPicks.has(bestKey(key, members, f)));
    // the rows the new filters drop go at once, the ones they keep stay up
    if (solving || !visibleRows.length) {
      setVisibleRows(teamRows().filter((row) => results.has(row.key)));
      route();
    }

    await ensureBestPicks([[inPlay, f]], stale);
    if (stale()) return;
    saveSolves();
    const rows = teamRows();
    await runPins(rows, stale);
    if (stale()) return;
    setVisibleRows(rows);
    route(true);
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
  onRefresh(refresh, () => route());
  wireThemeToggle();
  wirePeebToggle(() => route());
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
  // the boot gif up until the saved solves are in: the page is first drawn by `refresh()` with every row they
  // hold, the bar over it for the rest; none held, it waits on the first row solved
  await loadSolves();
  await refresh();
  syncHash(null);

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
