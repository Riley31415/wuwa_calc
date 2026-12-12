/**
 * The Clones page (clones.html): every resonator as a team of three of themself (teams.ts) at the link's Team Cost,
 * Matrix Buffs on or off. One row per resonator and mode, on whichever loadout of theirs does the most; "view
 * rotation" opens the team beside it (team.html, the site's own team page over the same roster).
 */
import { iconOf, wirePeebToggle } from "../../src/page/ui/icons.js";
import { fmt } from "../../src/page/display.js";
import { hasBuild, bestKey, loadoutName } from "../../src/solve/solver.js";
import type { TeamCost, Member } from "../../src/solve/solver.js";
import type { RowScore } from "../../src/solve/teamrun.js";
import { TEAMS, bestPicks, filters, MATRIX_RESONATORS, memberLabel } from "../../src/page/model.js";
import { applyHash, syncHash, pageUrl } from "../../src/page/state/hash.js";
import { loadSolves, saveSolves } from "../../src/page/state/solvestore.js";
import { settingsBox, closedHelp } from "../../src/page/ui/options.js";
import { paint, solveAll, cancelQueued } from "../../src/page/state/pool.js";
import { overlayPhase, overlayHide, barReset, barProgress, redrawWaits } from "../../src/page/state/loading.js";
import { showError } from "../../src/page/ui/errors.js";
import { buildOf, drawPage, wireHelp, clearBuilds, dprOf } from "../../src/page/ui/roster.js";
import { esc } from "../../src/page/ui/dom.js";

const app = document.getElementById("app")!;

/** The team every row is measured against in the Compare column (click its cell) — null for the weakest shown —
 *  and whether that column is coloured by rank (click its heading), as on the main table. */
let baseline: string | null = null;
let hued = true;
/** Both kept in the browser, read back as the page opens. */
const VIEW_KEY = "wuwa.clones.view";
try {
  const kept = JSON.parse(localStorage.getItem(VIEW_KEY) ?? "{}") as { baseline?: string; hued?: boolean };
  if (typeof kept.baseline === "string") baseline = kept.baseline;
  if (kept.hued === false) hued = false;
} catch {
  // no storage, or a stale shape: the defaults stand
}
function keepView(): void {
  try {
    localStorage.setItem(VIEW_KEY, JSON.stringify({ baseline, hued }));
  } catch {
    // no storage: the view holds for this page only
  }
}

/** A resonator and mode at their best loadout: the team, and its solve's score on its best build. */
interface Entry { teamKey: string; leader: Member; score: RowScore }
/** Team DPR, the figure the rows are ranked by: the average damage of the fight's 4 rotations. */
const figure = (s: RowScore): number => (s.error !== undefined ? -1 : dprOf(s.sectionTotals));

/** A team's name in the table: its leader's, less the clone number ("Hsin (Flare)"). */
const nameOf = (leader: Member): string => loadoutName(leader.loadout).replace(" #1", "");

/** One entry per name the table shows ("Hsin (Flare)"), the best of the loadouts under it, best first. */
function entries(): Entry[] {
  const best = new Map<string, Entry>();
  for (const [teamKey, members] of Object.entries(TEAMS)) {
    const score = bestPicks.get(bestKey(teamKey, members, filters))?.scores[0];
    if (!score) continue;
    const name = nameOf(members[0]!), held = best.get(name);
    if (!held || figure(score) > figure(held.score)) best.set(name, { teamKey, leader: members[0]!, score });
  }
  return [...best.values()].sort((a, b) => figure(b.score) - figure(a.score) ||
    a.leader.name.localeCompare(b.leader.name));
}

function render(): void {
  const list = entries();
  // one hue ramp over the ratios: red at the best, green at the baseline, purple at the worst
  const totals = list.filter((e) => e.score.error === undefined).map((e) => figure(e.score));
  const pinned = list.find((e) => e.teamKey === baseline && e.score.error === undefined);
  const base = pinned ? figure(pinned.score) : Math.min(...totals);
  const ratioOf = (s: RowScore): number => (base > 0 ? figure(s) / base : 1);
  const most = Math.max(1, ...totals.map((t) => (base > 0 ? t / base : 1)));
  const least = Math.min(1, ...totals.map((t) => (base > 0 ? t / base : 1)));
  const body = list.map(({ teamKey, leader, score }) => {
    const ratio = ratioOf(score), failed = score.error !== undefined;
    const hue = ratio >= 1 ? 120 - (most > 1 ? (ratio - 1) / (most - 1) : 0) * 120
      : 120 + (least < 1 ? (1 - ratio) / (1 - least) : 0) * 160;
    // one decimal truncated, never rounded up to a gain it did not make
    const pct = failed ? "" : `${fmt(Math.trunc(ratio * 1000) / 10, 1, true)}%`;
    const row = buildOf(teamKey);
    const label = (row ? memberLabel(leader, row.combo[0]!, false) : nameOf(leader)).replace(" #1", "");
    // a team whose solve threw reads "error", the message on hover; its row still opens to the log so far
    const total = score.error !== undefined ? `<span class="runerr" title="${esc(score.error)}">error</span>`
      : fmt(figure(score));
    return `<div class="trow${pinned?.teamKey === teamKey ? " isbaseline" : ""}" style="--hue:${hue}">`
      + `<div class="c name res" style="--mem:${leader.color};color:${leader.color}">`
        + `${iconOf(leader.loadout.resonator)}<span class="res-label">${esc(label)} x3</span></div>`
      + `<div class="c num total teamdpr">${total}</div>`
      + `<div class="c num total baseline"${failed ? "" : ` data-team="${esc(teamKey)}"`} `
        + `title="Click to measure every team against this one">${pct}</div>`
      + (row ? `<div class="c gotodetail" data-team="${esc(row.key)}">view rotation<span class="arrow">›</span></div>`
        : `<div class="c"></div>`)
      + `</div>`;
  }).join("");
  const head = `<div class="c">Resonator</div>`
    + `<div class="c num">Team Avg DPR</div>`
    + `<div class="c num huehead" title="Click to colour the column by rank">Compare</div><div class="c"></div>`;
  const boxes = settingsBox({ cost: filters.cost, open: !closedHelp.has("settings"), matrix: filters.matrix.length > 0 });
  drawPage(app, boxes, "", 4, head, body);
  app.querySelector(".tgrid")?.classList.toggle("hued", hued);
}

wireHelp(app, render);

app.addEventListener("click", (e) => {
  const at = e.target as Element;
  const measured = at.closest<HTMLElement>(".c.baseline")?.dataset.team;
  if (at.closest(".huehead") || measured) {
    if (measured) baseline = baseline === measured ? null : measured;
    else hued = !hued;
    keepView();
    render();
    return;
  }
  // the tool's own team page, with the cost and Matrix the table is on (the paths are off the page's <base>)
  const team = at.closest<HTMLElement>(".gotodetail")?.dataset.team;
  if (team) location.assign(`tools/clones/team.html${pageUrl(team).replace(/^\.\/team/, "")}`);
});

// both options live in the link, as the main page's do (`tc=`, `mx=`)
const settingChanged = (): void => {
  syncHash(null);
  clearBuilds();
  load().catch(showError);
};
app.addEventListener("change", (e) => {
  const el = e.target as HTMLSelectElement;
  if (el.id !== "cost") return;
  filters.cost = el.value as TeamCost;
  settingChanged();
});
app.addEventListener("click", (e) => {
  const matrix = (e.target as Element).closest<HTMLElement>(".seg [data-matrix]")?.dataset.matrix;
  if (!matrix || (matrix === "on") === filters.matrix.length > 0) return;
  filters.matrix = matrix === "on" ? [...MATRIX_RESONATORS] : [];
  settingChanged();
});

/** Which `load()` is the live one: an option changed while the last is still solving takes over. */
let generation = 0;

/** Solve every team the filters give a build that isn't in hand, the table filling as they land. A team whose
 *  solve threw keeps its row, reading "error", rather than going up on the loading screen. */
async function load(): Promise<void> {
  const gen = ++generation;
  cancelQueued();
  const f = structuredClone(filters);
  const missing = Object.entries(TEAMS).filter(([key, members]) => members.every((m) => hasBuild(m, f)) &&
    !bestPicks.has(bestKey(key, members, f)));
  if (missing.length) {
    overlayPhase("Running Calculations...", true);
    barReset();
    await paint();
    const done = new Set<Member[]>();
    const filling = setInterval(() => {
      // a click on a row is not cut off by the row being drawn again under it
      if (gen === generation && !redrawWaits()) render();
    }, 250);
    try {
      await solveAll(missing, f, (members, part) => {
        if (part < 1 || gen !== generation) return;
        done.add(members);
        barProgress(done.size, missing.length);
      });
    } finally {
      clearInterval(filling);
    }
    if (gen !== generation) return;
    saveSolves();
  }
  render();
  overlayHide();
}

async function boot(): Promise<void> {
  overlayPhase("Initializing…", true);
  // `tc=` and `mx=` from the link (s0r1 and no Matrix without them), written back as they read
  applyHash();
  syncHash(null);
  addEventListener("hashchange", () => location.reload());
  render();
  wirePeebToggle(render);
  await loadSolves();
  await load();
}

boot().catch(showError);
