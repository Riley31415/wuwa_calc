/**
 * The team page (team.html): one team's rotation and loadout, named by the `t=` code in the hash
 * beside the filters it was opened under. A page with no team, or one this roster doesn't have,
 * says so in place of the tables.
 */
import { runTeamTraced } from "../solve/teamrun.js";
import { TEAMS, filters, results, rowFromKey, solvedRows, admitBuild } from "./model.js";
import { applyHash, syncHash, hashTeam, pageUrl, reopenDetail, tagTeam, gearShut, tagFilters } from "./hash.js";
import { discardRestoredSolves, loadSolves, saveSolves } from "./solvestore.js";
import { wireSourcePanels } from "./panels.js";
import { renderDetail, previewBackdrop } from "./detail.js";
import { onSwitch, onSolve } from "./pickmenu.js";
import type { Attempt } from "./pickmenu.js";
import { workerPool, cancelQueued, paint } from "./pool.js";
import { overlayHide, ensureBestPicks, solveQuiet } from "./loading.js";
import { showError } from "./errors.js";
import { wirePeebToggle } from "./icons.js";
import { wireThemeToggle } from "./theme.js";

const app = document.getElementById("app")!;
const calcLink = document.getElementById("calcLink") as HTMLAnchorElement;

const show = (key: string): void => {
  renderDetail(key);
};

/** Which `switchTo()` pass is the live one: an older pass checks it after every wait and stops. */
let generation = 0;

/** A pick (pickmenu.ts): solve the one team under each try's filters in turn and open the first row
 *  one names, with no loading bar but the page's gif up (index.css `.switching`). `undo` puts the filters
 *  back if none. */
async function switchTo(teamKey: string, attempts: Attempt[], undo: () => void): Promise<void> {
  const gen = ++generation;
  const stale = (): boolean => gen !== generation;
  cancelQueued();
  document.body.classList.add("switching");
  try {
    // drawn before the solve and run block the thread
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
      await ensureBestPicks([[teamKey, TEAMS[teamKey]!]], structuredClone(filters), stale);
      if (stale()) return;
      saveSolves();
      const row = attempt.choose(solvedRows(teamKey));
      if (!row) continue;
      // a teammate re-picked past the guess the pick was costed on can still trip a filter
      admitBuild(row.members, row.combo);
      reopenDetail(row.key);
      show(row.key);
      overlayHide();
      return;
    }
  } catch (err) {
    if (!stale()) showError(err);
    return;
  }
  undo();
  overlayHide();
}

/** The hash's team, run and drawn, with no loading bar: the page's gif stays up until it is. A team code
 *  leaving gear to the solver reads back once that one team is solved with its gear compares shut. False
 *  where the hash names no team this roster has. */
async function bootDetail(): Promise<boolean> {
  let key = hashTeam();
  const pending = key && !rowFromKey(key) ? tagTeam(key) : null;
  if (pending) {
    // a code carrying its own Matrix flag is solved with every Matrix on
    await solveQuiet(pending, gearShut(tagFilters(key!)));
    key = hashTeam();
  }
  const row = key ? rowFromKey(key) : null;
  if (!key || !row) return false;
  // a fight that throws still opens, on its log as far as it got
  results.set(key, runTeamTraced(row.teamKey, row.members, row.combo));
  renderDetail(key);
  overlayHide();
  return true;
}

/** No code, or one naming no team this roster has: the page with no tables, in their place an error's box with its own
 *  sticker and the line alone (index.css). */
function showUnknown(): void {
  overlayHide();
  app.innerHTML = `<main class="unknownteam"><div><img src="./images/phrolova-syndrome.gif" alt="" width="249" `
    + `height="312"><h1>Unknown or Invalid Team</h1></div></main>`;
}

/** The banner switch: on shows the team's backdrop, off hides it (team.html reads the same key at
 *  first paint). */
const BANNERS_KEY = "wuwa.banners";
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
    } catch {
      // no storage: the switch holds for this page only
    }
  });
}

async function boot(): Promise<void> {
  onSwitch(switchTo);
  onSolve(solveQuiet);
  wireThemeToggle();
  wireBannerToggle();
  // the team drawn again in the other icons, where it is already up
  wirePeebToggle(() => {
    const key = hashTeam(), main = app.querySelector("main");
    if (!key || !results.has(key) || !main) return;
    const y = main.scrollTop, x = main.scrollLeft;
    renderDetail(key);
    app.querySelector("main")?.scrollTo(x, y);
  });
  // the Calculator half takes the filters as they are when it is pressed, a pick here having moved them
  const syncCalc = (): void => {
    calcLink.href = pageUrl(null);
  };
  calcLink.addEventListener("pointerdown", syncCalc);
  calcLink.addEventListener("focus", syncCalc);
  applyHash();
  syncCalc();
  // the art up while the solves load and the team runs, off the members the link already names
  const named = hashTeam();
  const teamKey = named && (TEAMS[named.split("-")[0]!] ? named.split("-")[0]! : tagTeam(named));
  if (teamKey) previewBackdrop(TEAMS[teamKey]!);
  await loadSolves();
  let shown = await bootDetail().catch((err: unknown) => {
    if (!discardRestoredSolves()) throw err;
    console.warn("restored solves failed to load; solving the roster here instead", err);
    return null;
  });
  // a restored solve that no longer fit is retried once without any
  if (shown === null) shown = await bootDetail();
  // only a real navigation gets here — `syncHash()` writes fire nothing: another team's link was typed in
  addEventListener("hashchange", () => location.reload());
  if (!shown) {
    showUnknown();
    return;
  }
  // the code as it reads, a gear part that didn't read gone
  syncHash();
  const idle = globalThis.requestIdleCallback ?? ((fn: () => void) => setTimeout(fn, 500));
  idle(() => { workerPool(); });

  wireSourcePanels(app);
}

boot().catch(showError);
