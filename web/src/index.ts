import { bestKey } from "./game/picks.js";
import { runOf, scoreBuilds } from "./game/run.js";
import { cancelQueued } from "./state/pool.js";
import { loadEngine } from "./state/ask.js";
import { TEAMS, filters, results, bestPicks, teamWanted, teamRows, setVisibleRows, visibleRows } from "./model.js";
import type { TeamRow } from "./model.js";
import { applyHash, syncHash, hashParams, pageUrl } from "./state/hash.js";
import { discardRestoredSolves, loadSolves, saveSolves } from "./state/solvestore.js";
import { slideEnd } from "./state/slide.js";
import { wireSourcePanels } from "./ui/panels.js";
import { renderComparison } from "./table/table.js";
import { onRefresh } from "./table/tableactions.js";
import { watchTeamLinks } from "./ui/banners.js";
import { wireSiteMenu } from "./ui/sitemenu.js";
import { overlayHide, barReset, ensureBestPicks, redrawWaits } from "./state/loading.js";
import { showError } from "./ui/errors.js";

const app = document.getElementById("app")!;
void loadEngine();

function leaveForTeam(): boolean {
  const params = hashParams();
  if (!params.get("t") && !params.get("team")) return false;
  location.replace(`./team${location.hash.replace(/(^#|&)team=/, "$1t=")}`);
  return true;
}

// A pinned build no solve lists
async function runPins(rows: TeamRow[]): Promise<void> {
  await Promise.all(rows.filter((row) => !results.has(row.key)).map(async ({ key, teamKey, members, combo, picks }) => {
    const [score] = await scoreBuilds(members, [picks]);
    results.set(key, runOf(teamKey, members, combo, picks, score!));
  }));
}

let generation = 0;

let drawn = false;
const route = (done = false): void => {
  if (!drawn && !visibleRows.length && !done) return;
  drawn = true;
  renderComparison();
};

function drawInHand(): void {
  const rows = teamRows().filter((row) => results.has(row.key));
  if (rows.length === visibleRows.length && rows.every((row, i) => row.key === visibleRows[i]!.key)) return;
  setVisibleRows(rows);
  route();
}

async function refresh(): Promise<void> {
  const gen = ++generation;
  const stale = (): boolean => gen !== generation;
  cancelQueued();
  const f = structuredClone(filters);
  barReset();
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
    if (solving || !visibleRows.length) {
      setVisibleRows(teamRows().filter((row) => results.has(row.key)));
      route();
    }

    await ensureBestPicks([[inPlay, f]], stale);
    if (stale()) return;
    saveSolves();
    const rows = teamRows();
    await runPins(rows);
    if (stale()) return;
    setVisibleRows(rows);
    route(true);
  } catch (err) {
    if (stale()) return;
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
  addEventListener("hashchange", leaveForTeam);
  onRefresh(refresh, () => route());
  wireSiteMenu(() => route());
  wireSourcePanels(app);
  watchTeamLinks();
  document.addEventListener("click", (e) => {
    const el = (e.target as Element).closest<HTMLElement>(".gotodetail");
    if (el?.dataset.team) location.assign(pageUrl(el.dataset.team));
  });
  applyHash();
  syncHash(null);
  await slideEnd();
  await loadSolves();
  await refresh();

  addEventListener("hashchange", () => {
    if (applyHash()) {
      void refresh();
      return;
    }
    syncHash();
    route();
  });
}

boot().catch(showError);
