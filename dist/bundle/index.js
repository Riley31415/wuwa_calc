import {
  focusSearch,
  onRefresh,
  renderComparison,
  wireSourcePanels
} from "./chunk-MGNKKD4J.js";
import {
  TEAMS,
  applyHash,
  barProgress,
  barReset,
  bestPicks,
  breathe,
  cancelQueued,
  discardRestoredSolves,
  ensureBestPicks,
  filters,
  hashParams,
  loadSolves,
  overlayHide,
  overlayPhase,
  pageUrl,
  paint,
  redrawWaits,
  results,
  saveSolves,
  setVisibleRows,
  showError,
  syncHash,
  teamRows,
  teamWanted,
  visibleRows,
  watchTeamLinks,
  workerPool
} from "./chunk-QOIYFZWO.js";
import {
  bestKey,
  runTeam
} from "./chunk-3ZNKLAHO.js";

// dist/src/page/index.js
var app = document.getElementById("app");
function leaveForTeam() {
  const params = hashParams();
  if (!params.get("t") && !params.get("team"))
    return false;
  location.replace(`./team${location.hash.replace(/(^#|&)team=/, "$1t=")}`);
  return true;
}
async function runMissing(rows, stale) {
  const missing = rows.filter((row) => !results.has(row.key));
  if (!missing.length)
    return;
  overlayPhase("Running Rotations\u2026", true);
  const cached = rows.length - missing.length;
  barProgress(cached, rows.length);
  for (let i = 0; i < missing.length; i++) {
    if (stale())
      return;
    const row = missing[i];
    results.set(row.key, runTeam(row.teamKey, row.members, row.combo));
    barProgress(cached + i + 1, rows.length);
    await breathe();
  }
  await paint();
}
var generation = 0;
var route = () => {
  renderComparison();
};
function drawInHand() {
  const search = document.querySelector("#optionSearch");
  const typing = !!search && document.activeElement === search;
  if (redrawWaits() || typing && search.value)
    return;
  const rows = teamRows().filter((row) => results.has(row.key));
  if (rows.length === visibleRows.length && rows.every((row, i) => row.key === visibleRows[i].key))
    return;
  setVisibleRows(rows);
  route();
  if (typing)
    focusSearch();
}
async function refresh() {
  const gen = ++generation;
  const stale = () => gen !== generation;
  cancelQueued();
  const f = structuredClone(filters);
  barReset();
  const filling = setInterval(() => {
    if (!stale())
      drawInHand();
  }, 250);
  try {
    const inPlay = Object.entries(TEAMS).filter(([key, members]) => teamWanted(key, members));
    const solving = inPlay.some(([key, members]) => !bestPicks.has(bestKey(key, members, f)));
    if (solving)
      workerPool();
    if (solving || !visibleRows.length) {
      setVisibleRows(teamRows().filter((row) => results.has(row.key)));
      route();
    }
    await ensureBestPicks(inPlay, f, stale);
    if (stale())
      return;
    saveSolves();
    const rows = teamRows();
    const cached = rows.filter((row) => results.has(row.key));
    const missing = cached.length !== rows.length;
    if (!missing && cached.length) {
      setVisibleRows(cached);
      route();
    } else if (!missing) {
      setVisibleRows([]);
      route();
    }
    await runMissing(rows, stale);
    if (stale())
      return;
    if (missing) {
      setVisibleRows(rows);
      route();
    }
  } catch (err) {
    if (stale())
      return;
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
async function boot() {
  if (leaveForTeam())
    return;
  addEventListener("hashchange", leaveForTeam);
  onRefresh(refresh);
  wireSourcePanels(app);
  watchTeamLinks();
  document.addEventListener("click", (e) => {
    const el = e.target.closest(".gotodetail");
    if (el?.dataset.team)
      location.assign(pageUrl(el.dataset.team));
  });
  applyHash();
  await loadSolves();
  await refresh();
  syncHash(null);
  const idle = globalThis.requestIdleCallback ?? ((fn) => setTimeout(fn, 500));
  idle(() => {
    workerPool();
  });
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
