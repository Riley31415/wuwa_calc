import { TEAMS, filters, results, rowFromKey, solvedRows, admitBuild } from "./model.js";
import type { TeamRow } from "./model.js";
import { applyHash, syncHash, hashTeam, pageUrl, reopenDetail, tagTeam, gearShut, tagFilters } from "./state/hash.js";
import { discardRestoredSolves, loadSolves, saveSolves } from "./state/solvestore.js";
import { wireSourcePanels } from "./ui/panels.js";
import { renderDetail, previewBackdrop, redrawBackdrop } from "./detail/detail.js";
import { tracedRun } from "./detail/traced.js";
import { onSwitch, onSolve } from "./detail/pickmenu.js";
import type { Attempt } from "./detail/pickmenu.js";
import { cancelQueued, paint } from "./state/pool.js";
import { overlayHide, ensureBestPicks, solveQuiet } from "./state/loading.js";
import { showError } from "./ui/errors.js";
import { BANNERS_KEY } from "./ui/banners.js";
import { wirePeebToggle } from "./ui/portraits.js";
import { wireThemeToggle } from "./ui/theme.js";
import { addFooter } from "./ui/footer.js";

const app = document.getElementById("app")!;
const calcLink = document.getElementById("calcLink") as HTMLAnchorElement;

async function show(row: TeamRow, stale = (): boolean => false): Promise<void> {
  const run = await tracedRun(row);
  if (stale()) return;
  results.set(row.key, run);
  renderDetail(row.key);
  overlayHide();
}

let generation = 0;

async function switchTo(teamKey: string, attempts: Attempt[], undo: () => void): Promise<void> {
  const gen = ++generation;
  const stale = (): boolean => gen !== generation;
  cancelQueued();
  document.body.classList.add("switching");
  try {
    await paint();
    await pick(teamKey, attempts, undo, stale);
  } finally {
    if (!stale()) document.body.classList.remove("switching");
  }
}
async function pick(teamKey: string, attempts: Attempt[], undo: () => void, stale: () => boolean): Promise<void> {
  try {
    for (const attempt of attempts) {
      if (!attempt.setUp()) continue;
      await ensureBestPicks([[[[teamKey, TEAMS[teamKey]!]], structuredClone(filters)]], stale);
      if (stale()) return;
      saveSolves();
      const row = attempt.choose(solvedRows(teamKey));
      if (!row) continue;
      admitBuild(row.members, row.combo);
      reopenDetail(row.key);
      await show(row, stale);
      return;
    }
  } catch (err) {
    if (!stale()) showError(err);
    return;
  }
  undo();
  overlayHide();
}

async function bootDetail(): Promise<boolean> {
  let key = hashTeam();
  const pending = key && !rowFromKey(key) ? tagTeam(key) : null;
  if (pending) {
    await solveQuiet(pending, gearShut(tagFilters(key!)));
    key = hashTeam();
  }
  const row = key ? rowFromKey(key) : null;
  if (!key || !row) return false;
  await show(row);
  return true;
}

function showUnknown(): void {
  overlayHide();
  app.innerHTML = `<main class="unknownteam"><img src="./assets/webp/gifs/phrolova-syndrome.gif" alt="" width="249" `
    + `height="312"><div><h1>Unknown or Invalid Team!</h1></div></main>`;
  addFooter(app);
}

function wireBannerToggle(): void {
  const toggle = document.getElementById("bannerToggle")!;
  const set = (on: boolean): void => {
    toggle.setAttribute("aria-checked", String(on));
    document.body.classList.toggle("nobanners", !on);
  };
  set(!document.body.classList.contains("nobanners"));
  toggle.addEventListener("click", () => {
    const on = toggle.getAttribute("aria-checked") !== "true";
    set(on);
    try {
      localStorage.setItem(BANNERS_KEY, on ? "on" : "off");
    } catch {}
    redrawBackdrop();
  });
}

async function boot(): Promise<void> {
  onSwitch(switchTo);
  onSolve(solveQuiet);
  wireThemeToggle();
  wireBannerToggle();
  wirePeebToggle(() => {
    const key = hashTeam(), main = app.querySelector("main");
    if (!key || !results.has(key) || !main) return;
    const y = main.scrollTop, x = main.scrollLeft;
    renderDetail(key);
    app.querySelector("main")?.scrollTo(x, y);
  });
  const syncCalc = (): void => {
    calcLink.href = pageUrl(null);
  };
  calcLink.addEventListener("pointerdown", syncCalc);
  calcLink.addEventListener("focus", syncCalc);
  applyHash();
  syncCalc();
  const named = hashTeam();
  const teamKey = named && (TEAMS[named.split("-")[0]!] ? named.split("-")[0]! : tagTeam(named));
  if (teamKey) previewBackdrop(TEAMS[teamKey]!);
  await loadSolves();
  let shown = await bootDetail().catch((err: unknown) => {
    if (!discardRestoredSolves()) throw err;
    console.warn("restored solves failed to load; solving the roster here instead", err);
    return null;
  });
  if (shown === null) shown = await bootDetail();
  addEventListener("hashchange", () => location.reload());
  if (!shown) {
    showUnknown();
    return;
  }
  syncHash();

  wireSourcePanels(app);
}

boot().catch(showError);
