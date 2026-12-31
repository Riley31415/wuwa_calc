import { syncPageError } from "./errors.js";
import { addFooter } from "./footer.js";
import { drawKeeping } from "./options.js";
import { readme } from "./readme.js";
import { fitSide } from "./sidefit.js";

const overlay = document.getElementById("loading")!;

addEventListener("resize", fitSide);

function noteBox(id: string, label: string, lines: readonly string[], lead: readonly string[] = []): string {
  return `<div class="tcopt note" data-note="${id}"><div class="tcopt-head">`
    + `<span class="tcopt-name">${label}</span></div>`
    + `<div class="tcopt-desc"><ul>`
      + lead.map((l) => `<li class="lead">${l}</li>`).join("")
      + `${lines.map((l) => `<li>${l}</li>`).join("")}</ul></div></div>`;
}

export function drawPage(app: HTMLElement, boxes: string, heading: string, head: string,
    body: string, lead: readonly string[] = []): void {
  const scroll = app.querySelector("main")?.scrollTop ?? 0;
  drawKeeping(app, `<main><div class="tclayout">`
    + `<aside class="tcside"><div class="tcfilters"><div class="tcfilter-row `
        + `note">${noteBox("readme", "README", readme(), lead)}${boxes}</div></div></aside>`
    + `<div class="tcbody"><div class="errorspot"></div>`
    + `<h2 class="summary-label" id="teamCount">${heading}</h2>`
    + `<div class="tcwrap"><div class="tgrid">`
    + `<div class="trow thead">${head}</div>${body}</div></div></div></div></main>`);
  addFooter(app);
  syncPageError();
  const row = app.querySelector(".tcfilter-row");
  if (row && overlay.parentElement !== row) {
    row.append(overlay);
  }
  fitSide();
  app.querySelector<HTMLElement>("main")!.scrollTop = scroll;
}
