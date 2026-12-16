/**
 * The Settings box every page shows in its aside: DPR or DPS, Matrix Buffs and the Team Cost. Markup and the
 * DPR/DPS state — each page wires its own handlers (table.ts on the main page, tierlist.ts).
 */
import type { TeamCost } from "../../solve/solver.js";
import { knobFor } from "./tabs.js";

/** What a team is ranked and read by: the average damage of its first 4 rotations (DPR), or their damage per
 *  second (DPS). Carried in the link (`dps=true`). */
export let teamMode: "dpr" | "dps" = "dpr";
export const setTeamMode = (mode: "dpr" | "dps"): void => {
  teamMode = mode;
};

const COST_HELP = [
  "s0r0 team: no signatures, best standard or 4* weapon at R1. Rover and 4* resonators are S6.",
  "s0r1 mdps +r0 supports: the main DPS gets their signature at R1, everyone else as s0r0.",
  "s0r1 team: every limited resonator on their signature at R1.",
  "s2r1 / s3r1 / s6r1 mdps: the main DPS at that sequence, everyone else S0R1.",
  "s6r1 mdps +s2r1 supports: the main DPS at S6R1, everyone else S2R1.",
  "s6r5 mdps +s0r1 supports: the main DPS at S6R5, everyone else S0R1.",
  "s6r5 team: everyone S6R5.",
];

const COST_LABEL: [TeamCost, string][] = [
  ["s0r0", "s0r0 team"], ["s0r1mdps", "s0r1 mdps +r0 supports"], ["s0r1", "s0r1 team"],
  ["s2r1mdps", "s2r1 mdps +r1 supports"], ["s3r1mdps", "s3r1 mdps +r1 supports"],
  ["s6r1mdps", "s6r1 mdps +r1 supports"],
  ["s6r1mdps_s2r1", "s6r1 mdps +s2r1 supports"], ["s6r5mdps", "s6r5 mdps +s0r1 supports"], ["s6r5", "s6r5 team"],
];

/** A two-way switch: `attr`'s two values, the one `on` lit (`data-<attr>` on each half). */
const segment = (attr: string, label: string, halves: [string, string][], on: string): string =>
  `<div class="seg" role="group" aria-label="${label}">${knobFor(halves.length, halves.findIndex(([v]) => v === on))}`
  + halves.map(([value, text]) => `<button type="button" data-${attr}="${value}" aria-pressed="${value === on}"`
    + `${value === on ? ` class="on"` : ""}>${text}</button>`).join("")
  + `</div>`;

/** One Settings line: its label, then its control, every line's control starting level with the others'. */
const setRow = (label: string, control: string): string =>
  `<div class="setrow"><span class="setlabel">${label}</span>${control}</div>`;

/** The Settings box, a line each: Numbers, DPR/DPS (`data-mode`) where `mode`; Matrix on or off (`data-matrix`) where
 *  `matrix` is given; Team Cost, its select (`#cost`). */
export function settingsBox(opts: { cost: TeamCost; mode?: boolean; matrix?: boolean }): string {
  const { cost, mode = false, matrix } = opts;
  return `<div class="tcopt settings">`
    + `<div class="tcopt-head"><span class="tcopt-name">SETTINGS</span></div>`
    + `<div class="setrows">`
    + (mode ? setRow("Numbers", segment("mode", "DPR or DPS", [["dpr", "DPR"], ["dps", "DPS"]], teamMode)) : "")
    + (matrix === undefined ? "" : setRow("Matrix Kits",
      segment("matrix", "Matrix Buffs", [["on", "Enabled"], ["off", "Disabled"]], matrix ? "on" : "off")))
    + setRow("Team Cost", `<select id="cost" class="tcselect" aria-label="Team Cost">`
      + COST_LABEL.map(([value,
        label]) => `<option value="${value}"${cost === value ? " selected" : ""}>${label}</option>`).join("")
      + `</select>`)
    + `</div>`
    + `</div>`;
}

/**
 * `host.innerHTML = html`, but the Team Cost select (`#cost`) on the page now stays the same element:
 * a native select's open list shuts the moment its element leaves the document, and the pages redraw
 * many times while they load. Everything around it is swapped for the new markup, level by level down
 * from `host`: each ancestor stays and takes the new one's attributes, its other children are replaced,
 * and the select takes the new value only where the cost changed. Its handlers are delegated
 * (`change` on the document), so nothing is wired twice.
 */
export function drawKeeping(host: HTMLElement, html: string): void {
  const live = host.querySelector<HTMLSelectElement>("select#cost");
  const tpl = document.createElement("template");
  tpl.innerHTML = html;
  const fresh = tpl.content.querySelector<HTMLSelectElement>("select#cost");
  if (!live || !fresh) {
    host.innerHTML = html;
    return;
  }
  // the two paths from the host down to each select
  const liveChain: Node[] = [], freshChain: Node[] = [];
  for (let n: Node | null = live; n && n !== host; n = n.parentNode) liveChain.unshift(n);
  for (let n: Node | null = fresh; n && n !== tpl.content; n = n.parentNode) freshChain.unshift(n);
  if (liveChain.length !== freshChain.length) {
    host.innerHTML = html;
    return;
  }
  let liveAt: Node = host, freshAt: Node = tpl.content;
  for (let i = 0; i < liveChain.length; i++) {
    const keep = liveChain[i]!, next = freshChain[i]!;
    for (const c of [...liveAt.childNodes]) if (c !== keep) liveAt.removeChild(c);
    const kids = [...freshAt.childNodes], at = kids.indexOf(next as ChildNode);
    for (const c of kids.slice(0, at)) liveAt.insertBefore(c, keep);
    for (const c of kids.slice(at + 1)) liveAt.appendChild(c);
    if (keep !== live) {
      const el = keep as Element, now = next as Element;
      for (const a of [...el.attributes]) if (!now.hasAttribute(a.name)) el.removeAttribute(a.name);
      for (const a of [...now.attributes]) if (el.getAttribute(a.name) !== a.value) el.setAttribute(a.name, a.value);
    }
    liveAt = keep;
    freshAt = next;
  }
  if (live.value !== fresh.value) live.value = fresh.value;
}
