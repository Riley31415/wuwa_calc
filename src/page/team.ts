/**
 * The team page (team.html): one team's rotation and loadout, named by the `t=` code in the hash
 * beside the filters it was opened under. A page with no team, or one this roster doesn't have,
 * goes to the comparison page.
 */
import { runTeamTraced } from "../solve/teamrun.js";
import { TEAMS, filters, results, rowFromKey, solvedRows, admitBuild } from "./model.js";
import { applyHash, syncHash, hashTeam, pageUrl, reopenDetail, tagTeam, gearShut, tagFilters } from "./hash.js";
import { discardRestoredSolves, loadSolves, saveSolves } from "./solvestore.js";
import { wireSourcePanels } from "./panels.js";
import { renderDetail, previewBackdrop } from "./detail.js";
import { onSwitch, onSolve } from "./pickmenu.js";
import type { Attempt } from "./pickmenu.js";
import { paint, workerPool, cancelQueued } from "./pool.js";
import { overlayPhase, overlayNow, overlayHide, showError, barReset, ensureBestPicks, solveQuiet } from "./loading.js";
import { portraitNamed, wirePeebToggle } from "./icons.js";
import type { Member } from "../solve/solver.js";

const app = document.getElementById("app")!;
const calcLink = document.getElementById("calcLink") as HTMLAnchorElement;

const show = (key: string): void => {
  renderDetail(key);
};

/** Which `switchTo()` pass is the live one: an older pass checks it after every wait and stops. */
let generation = 0;

/** A pick (pickmenu.ts): solve the one team under each try's filters in turn and open the first row
 *  one names. `undo` puts the filters back if none. */
async function switchTo(teamKey: string, attempts: Attempt[], undo: () => void): Promise<void> {
  const gen = ++generation;
  const stale = (): boolean => gen !== generation;
  cancelQueued();
  barReset();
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
      await overlayNow("Running Rotation…", 1);
      if (stale()) return;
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

/** The hash's team, run and drawn. A team code leaving gear to the solver reads back once that one
 *  team is solved with its gear compares shut. False where the hash names no team this roster has. */
async function bootDetail(): Promise<boolean> {
  let key = hashTeam();
  const pending = key && !rowFromKey(key) ? tagTeam(key) : null;
  if (pending) {
    overlayPhase("Solving Team…", true);
    await paint();
    // a code carrying its own Matrix flag is solved with every Matrix on
    await solveQuiet(pending, gearShut(tagFilters(key!)));
    key = hashTeam();
  }
  const row = key ? rowFromKey(key) : null;
  if (!key || !row) return false;
  overlayPhase("Running Rotation…", true);
  await paint();
  // a fight that throws still opens, on its log as far as it got
  results.set(key, runTeamTraced(row.teamKey, row.members, row.combo));
  renderDetail(key);
  overlayHide();
  return true;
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

/** The nav's Team third: each member's icon, in the team's order. */
function showTeamIcons(members: Member[]): void {
  document.getElementById("teamIcon")!.outerHTML = members
    .map((m) => portraitNamed(m.loadout.resonator.name, "teamicon", m.loadout.useAltIcon)).join("");
}

async function boot(): Promise<void> {
  onSwitch(switchTo);
  onSolve(solveQuiet);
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
  if (teamKey) {
    previewBackdrop(TEAMS[teamKey]!);
    showTeamIcons(TEAMS[teamKey]!);
  }
  await loadSolves();
  let shown = await bootDetail().catch((err: unknown) => {
    if (!discardRestoredSolves()) throw err;
    console.warn("restored solves failed to load; solving the roster here instead", err);
    return null;
  });
  // a restored solve that no longer fit is retried once without any
  if (shown === null) shown = await bootDetail();
  if (!shown) {
    location.replace("./");
    return;
  }
  // the code as it reads, a gear part that didn't read gone
  syncHash();
  const idle = globalThis.requestIdleCallback ?? ((fn: () => void) => setTimeout(fn, 500));
  idle(() => { workerPool(); });

  // only a real navigation gets here — `syncHash()` writes fire nothing: another team's link was typed in
  addEventListener("hashchange", () => location.reload());
  wireSourcePanels(app);
}

boot().catch(showError);
