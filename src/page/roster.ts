/**
 * What the roster pages (tierlist.ts, the clones tool) share: a team's figure, its solved build, and
 * the page around their tables — the README beside a heading and one grid.
 */
import { solvedRows, filters } from "./model.js";
import type { TeamRow } from "./model.js";
import { README } from "./readme.js";
import { watchTeamLinks } from "./banners.js";
import { drawKeeping, closedHelp, toggleHelp } from "./options.js";
import { overlay } from "./loading.js";
import { syncPageError } from "./errors.js";
import { fitSide } from "./sidefit.js";

// the Tier List's team links keep their art for the team page to fetch first
watchTeamLinks();
addEventListener("resize", fitSide);

export const esc = (s: string): string => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;")
  .replace(/"/g, "&quot;");

/** Team Avg DPR, the figure the main table ranks by. */
export const dprOf = (sectionTotals: number[]): number =>
  Math.floor(sectionTotals.reduce((a, b) => a + b, 0) / Math.max(1, sectionTotals.length));

/** A team at its solved build under the page's filters, as the table runs it — dropped whenever the
 *  filters move (`clearBuilds`). */
const builds = new Map<string, TeamRow | null>();
export const clearBuilds = (): void => builds.clear();
export function buildOf(teamKey: string): TeamRow | null {
  if (!builds.has(teamKey)) builds.set(teamKey, solvedRows(teamKey, filters)[0] ?? null);
  return builds.get(teamKey)!;
}

/** A note box in the aside: `label` opening and closing its `lead` then `lines` (markup), open unless `closedHelp`
 *  has `id`. The `lead` lines are left out of the width `fitSide()` measures. */
export function noteBox(id: string, label: string, lines: readonly string[], lead: readonly string[] = []): string {
  const open = !closedHelp.has(id);
  return `<div class="tcopt note${open ? " open" : ""}" data-note="${id}"><div class="tcopt-head">`
    + `<button type="button" class="tcopt-name" data-help="${id}" `
        + `aria-expanded="${open}">${label}<span class="arrow">›</span></button></div>`
    + `<div class="tcopt-desc"${open ? "" : " hidden"}><ul>`
      + lead.map((l) => `<li class="lead">${l}</li>`).join("")
      + `${lines.map((l) => `<li>${l}</li>`).join("")}</ul></div></div>`;
}

/** The page: the aside's README, the page's own `lead` lines at its top, then its `boxes` (Settings); `heading`'s
 *  markup over the table, and a grid of `columns` tracks with `head` as its heading row and `body` its rows. Keeps
 *  the scroll. */
export function drawPage(app: HTMLElement, boxes: string, heading: string, columns: number, head: string,
    body: string, lead: readonly string[] = []): void {
  const scroll = app.querySelector("main")?.scrollTop ?? 0;
  // the Team Cost select stays put, so its open list survives the redraws a load makes
  drawKeeping(app, `<main><div class="tclayout">`
    + `<aside class="tcside"><div class="tcfilters"><div class="tcfilter-row `
        + `note">${noteBox("readme", "README", README, lead)}${boxes}</div></div></aside>`
    + `<div class="tcbody"><div class="errorspot"></div>`
    + `<h2 class="summary-label" id="teamCount">${heading}</h2>`
    + `<div class="tcwrap"><div class="tgrid" style="grid-template-columns:repeat(${columns}, max-content)">`
    + `<div class="trow thead">${head}</div>${body}</div></div></div></div></main>`);
  syncPageError();
  // the loading sits under the README and the boxes, put back where the aside was redrawn
  const row = app.querySelector(".tcfilter-row");
  if (row && overlay.parentElement !== row) {
    row.append(overlay);
  }
  // the aside beside the table or stacked above it, and the heading's height for the pinned column headings
  fitSide();
  app.querySelector<HTMLElement>("main")!.scrollTop = scroll;
}

/** Every aside box's name opening and closing its description, redrawing the page with `redraw`. */
export function wireHelp(app: HTMLElement, redraw: () => void): void {
  app.addEventListener("click", (e) => {
    const id = (e.target as Element).closest<HTMLElement>(".tcopt-name[data-help]")?.dataset.help;
    if (!id) return;
    toggleHelp(id);
    redraw();
  });
}
