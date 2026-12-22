import { solvedRows, filters } from "../model.js";
import type { TeamRow } from "../model.js";
import { readme } from "./readme.js";
import { watchTeamLinks } from "./banners.js";
import { drawKeeping } from "./options.js";
import { overlay } from "../state/loading.js";
import { syncPageError } from "./errors.js";
import { fitSide } from "./sidefit.js";

watchTeamLinks();
addEventListener("resize", fitSide);

export const dprOf = (sectionTotals: number[]): number =>
  Math.floor(sectionTotals.reduce((a, b) => a + b, 0) / Math.max(1, sectionTotals.length));

const builds = new Map<string, TeamRow | null>();
export const clearBuilds = (): void => builds.clear();
export function buildOf(teamKey: string): TeamRow | null {
  if (!builds.has(teamKey)) builds.set(teamKey, solvedRows(teamKey, filters)[0] ?? null);
  return builds.get(teamKey)!;
}

function noteBox(id: string, label: string, lines: readonly string[], lead: readonly string[] = []): string {
  return `<div class="tcopt note" data-note="${id}"><div class="tcopt-head">`
    + `<span class="tcopt-name">${label}</span></div>`
    + `<div class="tcopt-desc"><ul>`
      + lead.map((l) => `<li class="lead">${l}</li>`).join("")
      + `${lines.map((l) => `<li>${l}</li>`).join("")}</ul></div></div>`;
}

export function drawPage(app: HTMLElement, boxes: string, heading: string, columns: number, head: string,
    body: string, lead: readonly string[] = []): void {
  const scroll = app.querySelector("main")?.scrollTop ?? 0;
  drawKeeping(app, `<main><div class="tclayout">`
    + `<aside class="tcside"><div class="tcfilters"><div class="tcfilter-row `
        + `note">${noteBox("readme", "README", readme(), lead)}${boxes}</div></div></aside>`
    + `<div class="tcbody"><div class="errorspot"></div>`
    + `<h2 class="summary-label" id="teamCount">${heading}</h2>`
    + `<div class="tcwrap"><div class="tgrid" style="grid-template-columns:repeat(${columns}, max-content)">`
    + `<div class="trow thead">${head}</div>${body}</div></div></div></div></main>`);
  syncPageError();
  const row = app.querySelector(".tcfilter-row");
  if (row && overlay.parentElement !== row) {
    row.append(overlay);
  }
  fitSide();
  app.querySelector<HTMLElement>("main")!.scrollTop = scroll;
}
