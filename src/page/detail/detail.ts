import { clearBlock, wireCellSelect } from "./detailcells.js";
import type { Report, Column } from "../report.js";
import { esc, clearPops, zoom } from "../ui/dom.js";
import { ENERGY_UNIT } from "../../engine/def/stats.js";
import type { Gear } from "../../engine/def/gear.js";
import { TUNE_BREAK_ENEMY } from "../../resonators/tunebreak.js";
import type { ResolvedSnapshot } from "../../engine/score/result.js";
import { erRollsFor } from "../../solve/teamrun.js";
import type { TeamRun } from "../../solve/teamrun.js";
import type { Member } from "../../solve/solver.js";
import { results, detailFor } from "../model.js";
import { hashParams } from "../state/hash.js";
import { backdropArt, keepBackdrop, type Backdrop } from "../ui/banners.js";
import { animateBackdrop } from "./backdropanim.js";
import { dprTable, summaryTable, loadoutTable, dropPanel } from "../ui/panels.js";
import { distributionTable, substatValueTable, wireDistribution } from "./charts.js";
import { equippedGear } from "../ui/popovers.js";
import { rememberTableScroll } from "../table/table.js";
import { canPick } from "./pickmenu.js";
import { substatGains, cachedGains } from "./substatvalue.js";
import { showError, syncPageError } from "../ui/errors.js";
import { loopReport, energyRequirements, rotationTable, forteUse, FORTE_KEY, RUNNING_COLUMNS, GAUGE_KEYS, STAT_COLUMNS } from "./detailrows.js";
import { RESOURCE_COLUMN } from "../report.js";
import type { Bars } from "./detailrows.js";
import { wireBlockSelect, distCopy, clearTableSel } from "./detailcopy.js";
import { wireColumnDrag } from "./detailcolumns.js";
import { wireLogScroll } from "./logscroll.js";
import { tabButtons, selectTab } from "../ui/tabs.js";
/**
 * The detail page: the DPR and energy tables, the action log grid, and the log's draggable
 * column order (kept in localStorage) with its pointer handlers.
 */

const app = document.getElementById("app")!;

/** The report the log is showing: the whole fight, or Loop 1 alone (its tabs). */
// Loop 1 alone is the full fight's rows and columns, so the two views are one width
const shownReport = (run: TeamRun): Report => (rotView === "loop" ? loopReport(run) : detailFor(run).report);

function page(run: TeamRun): string {
  const report = shownReport(run);
  const lines = run.rotationLines!;
  const { members } = run;
  const slotHue = new Map([...members.map((m): [string, string] => [m.name, m.color]), [TUNE_BREAK_ENEMY.name,
    TUNE_BREAK_ENEMY.color]]);
  const erRolls = erRollsFor(run.teamKey, run.members, run.combo);
  const gearByMember = new Map(members.map((m, i): [string, Gear[]] => [m.name, equippedGear(m, run.combo[i]!,
    erRolls[i]!).map(([, g]) => g)]));
  // where each loop begins: its first press row, read off the rows as a cut dash folds into its press; short rows
  // are skipped, since a follow-up fold wears its last hit's snap, maybe the next loop's. The loop view has none
  const starts = new Map<number, number>();
  if (rotView === "full") {
    const sectionOf = new Map<ResolvedSnapshot, number>();
    lines.forEach((sec, k) => {
      for (const l of sec) sectionOf.set(l.snap, k);
    });
    let at = 0;
    report.rows.forEach((row, i) => {
      if (row.short) return;
      const k = sectionOf.get(row.line.snap) ?? at;
      if (k <= at) return;
      at = k;
      starts.set(i, k);
    });
  }

  const panes: Record<Tab, string> = {
    team: loadoutTable(run, energyRequirements(run), (slot, kind) => canPick(run, slot, kind)),
    contribution: dprTable(run, lines),
    distribution: distributionTable(run, lines),
    substats: substatValueTable(run, cachedGains(run) ?? null),
  };
  return `<main>
  <div class="rtables">
    <div class="rtabs" role="tablist">${tabButtons("tab", TABS, tab, true)}</div>
    <div class="rpanes">${TABS.map(([key]) => `<div class="rpane${key === tab ? " on" : ""}" data-pane="${key}" `
      + `id="pane-${key}" role="tabpanel" aria-labelledby="tab-${key}">${panes[key]}</div>`).join("")}</div>
    ${summaryTable(run)}
    ${run.error !== undefined ? `<div class="runerr-banner" title="Click to copy">${esc(run.error)}</div>` : ""}
    ${run.warning !== undefined ? `<pre class="error-box pageerror">${esc(run.warning)}</pre>` : ""}
    <div class="errorspot"></div>
  </div>
  <div class="rotation-block">
    <div class="logbar">
      <div class="rtabs" role="tablist">${tabButtons("rot", [["full", "Full Rotation"], ["loop", "Loop Rotation"]],
        rotView)}</div>
      <div class="rtabs" role="tablist">${tabButtons("log", [["resources", "Resources"], ["stats", "Stats"]],
        logView)}</div>
    </div>
    ${rotationTable({ ...report, columns: shownColumns(run) }, slotHue, gearByMember, starts, logView === "resources"
      ? barsOf(run, report) : null)}
    <div class="logscroll" hidden><div></div></div>
  </div>
</main>`;
}

/** The tables' tabs; every pane is drawn, stacked in one cell so the box keeps the biggest one's size. */
type Tab = "team" | "contribution" | "distribution" | "substats";
const TABS: [Tab, string][] = [["team", "Team Gear"], ["distribution", "Node Priority"],
  ["substats", "Substat Value"], ["contribution", "Damage Chart"]];
/** The three tab choices, kept in localStorage across loads; one not recognised falls back. */
const VIEW_KEY = "wuwa.teamViews";
const savedViews = ((): { tab?: string; log?: string; rot?: string } => {
  try { return JSON.parse(localStorage.getItem(VIEW_KEY) ?? "{}") as { tab?: string; log?: string; rot?: string }; }
  catch { return {}; }
})();
const saveViews = (): void => {
  try {
    localStorage.setItem(VIEW_KEY, JSON.stringify({ tab, log: logView, rot: rotView }));
  } catch { /* no storage */ }
};
let tab: Tab = TABS.find(([k]) => k === savedViews.tab)?.[0] ?? "team";

/** The log shows its resource bars by default, or the damage stats in their place (its tabs). */
let logView: "resources" | "stats" = savedViews.log === "stats" ? "stats" : "resources";
/** ...over the whole fight, or Loop 1 alone. */
let rotView: "full" | "loop" = savedViews.rot === "loop" ? "loop" : "full";
/** The log's columns for the view: the stats, or the resources with every forte gauge folded into
 *  one column as wide as the most gauges a member uses, which each member's bars share evenly. */
function shownColumns(run: TeamRun): Column[] {
  return viewColumns(shownReport(run), detailFor(run).report, logView);
}
// `full` sizes the forte column, so Loop 1 alone and the full fight match
function viewColumns(report: Report, full: Report, view: "resources" | "stats"): Column[] {
  if (view === "stats") return report.columns.filter((c) => !RESOURCE_COLUMN(c.key));
  const gauges = report.columns.filter((c) => c.key.startsWith("gauge:"));
  const slots = Math.max(0, ...[...forteUse(full).values()].map((g) => g.length));
  const width = Math.max(...gauges.map((c) => c.width ?? 0), 6);
  // never under a slot and a half wide, the same as the columns beside it, however few gauges it holds
  const cells = Math.max(slots, 1.5);
  const forte: Column = { ...gauges[0]!, key: FORTE_KEY, label: "forte", full: "Forte",
    width: width * cells + (cells - 1) };
  // concerto, energy and off-tune each a forte slot and a half wide, and forte right after concerto
  // (where the fight banked no concerto, forte keeps the gauges' own place)
  const after = report.columns.some((c) => c.key === "concerto") ? "concerto" : gauges[0]?.key;
  return report.columns.flatMap((c) => [
    ...(STAT_COLUMNS.has(c.key) || c.key.startsWith("gauge:") ? [] : RUNNING_COLUMNS.has(c.key)
      ? [{ ...c, width: width * 1.5 + 0.5 }] : [c]),
    ...(c.key === after && slots ? [forte] : []),
  ]);
}
/** The bars' caps off the run's own resonators. */
function barsOf(run: TeamRun, report: Report): Bars | null {
  const gauge = report.columns.find((c) => c.key.startsWith("gauge:")) ?? { key: GAUGE_KEYS[0]!, label: "", digits: 2 };
  return {
    energyCap: new Map(run.members.map((m) => [m.name, (m.loadout.resonator.maxEnergy ?? 0) / ENERGY_UNIT])),
    forte: forteUse(report),
    gauge,
  };
}
let shownKey = "";

/** The page's backdrop, fixed and blurred under the tables: the first main DPS's art, else the first member's with
 *  any (banners.ts `backdropArt`); none having art leaves the plain background. Shown before the run too. */
export function previewBackdrop(members: Member[]): void {
  const backdrop = backdropArt(members);
  // kept for team.html's head script, which puts it up first on this team's next load
  const code = hashParams().get("t");
  if (code) keepBackdrop(code, backdrop);
  showBackdrop(backdrop);
}
const setBackdrop = (run: TeamRun): void => previewBackdrop(run.members);
function showBackdrop(b: Backdrop | null): void {
  let el = document.querySelector<HTMLElement>("body > .backdrop");
  document.body.classList.toggle("backdropped", b !== null);
  if (!b) {
    animateBackdrop(null, null);
    el?.remove();
    return;
  }
  if (!el) {
    el = document.body.appendChild(document.createElement("div"));
    el.className = "backdrop waiting";
  }
  const backdrop = el;
  // the art (index.css `.art`), and a set's stage over it
  const part = (name: string): HTMLElement => backdrop.querySelector<HTMLElement>(`.${name}`)
    ?? Object.assign(backdrop.appendChild(document.createElement("div")), { className: name });
  const artEl = part("art");
  let stage = el.querySelector<HTMLElement>(".stage");
  if (!b.set) {
    animateBackdrop(null, null);
    stage?.remove();
    stage = null;
  } else {
    stage = part("stage");
  }
  // set only where it changes (the head script may have it up already); a change waits for its images again
  const art = `url("${b.art}")`, frame = b.set ? `url("${b.set.dir}firstframe.webp")` : "";
  if (artEl.style.backgroundImage !== art || (stage && stage.style.backgroundImage !== frame)) {
    el.classList.add("waiting");
    artEl.style.backgroundImage = art;
    // where the art's subject sits, and a set's stage on the art: what frames both (index.css); a banner is 16:9
    el.style.setProperty("--fx", String(b.focus));
    for (const [i, name] of ["--x", "--y", "--w", "--a"].entries()) {
      if (b.set) el.style.setProperty(name, String(b.set.at[i]));
      else el.style.removeProperty(name);
    }
    if (stage && b.set) stage.style.backgroundImage = frame;
    // the art and the set's first frame shown together, once both are in; art that fails leaves the page's own
    // background
    const current = (): boolean => backdrop.isConnected && artEl.style.backgroundImage === art;
    const load = (src: string): Promise<void> => Object.assign(new Image(), { src }).decode();
    void Promise.all([load(b.art), b.set && load(`${b.set.dir}firstframe.webp`).catch(() => {})]).then(() => {
      if (current()) backdrop.classList.remove("waiting");
    }, () => {
      if (current()) showBackdrop(null);
    });
  }
  // then the set itself, over the art, in place of its first frame once it draws
  if (stage && b.set) animateBackdrop(stage, b.set.dir, { art: b.art, at: b.set.at });
  pinBackdrop();
}

/** A pinch zoom scales a fixed box with the page: the backdrop is held over the visual viewport at its unzoomed
 *  size instead (its 16px rim kept), so it sits still as on a desktop. */
function pinBackdrop(): void {
  const el = document.querySelector<HTMLElement>("body > .backdrop"), vv = window.visualViewport;
  if (!el || !vv) return;
  const s = vv.scale, style = el.style;
  if (s === 1) {
    style.inset = style.width = style.height = style.transform = style.transformOrigin = "";
    return;
  }
  style.inset = "0 auto auto 0";
  style.width = `${vv.width * s + 32}px`;
  style.height = `${vv.height * s + 32}px`;
  style.transformOrigin = "0 0";
  style.transform = `translate(${vv.offsetLeft - 16 / s}px, ${vv.offsetTop - 16 / s}px) scale(${1 / s})`;
}
window.visualViewport?.addEventListener("resize", pinBackdrop);
window.visualViewport?.addEventListener("scroll", pinBackdrop);

/** Has the page drawn once yet: the first draw plays the open pane's and the summary's charts in. */
let played = false;

/** Replay a box's chart animations (index.css `.play`): off, a reflow, and back on. */
function play(el: Element | null): void {
  if (!el) return;
  el.classList.remove("play");
  void (el as HTMLElement).offsetWidth;
  el.classList.add("play");
}

export function renderDetail(key: string): void {
  shownKey = key;
  rememberTableScroll();
  clearPops();
  const run = results.get(key)!;
  setBackdrop(run);
  app.innerHTML = page(run);
  app.className = "";
  // Scrolled past, the log's tabs stand in a copy outside <main> while <main> is masked off under it:
  // the mask holds still as the page scrolls, so no row ever shows behind the tabs (index.css)
  const logBar = app.querySelector<HTMLElement>(".logbar"), main = app.querySelector<HTMLElement>("main")!;
  if (logBar) {
    const pinned = app.insertBefore(logBar.cloneNode(true) as HTMLElement, main);
    pinned.classList.add("pinned");
    const nav = document.querySelector<HTMLElement>(".topnav");
    const head = logBar.parentElement!.querySelector<HTMLElement>(".gridwrap .grid > .r.head")!;
    const wrap = head.closest<HTMLElement>(".gridwrap")!;
    // the padding over the tabs, which the pinned copy drops: it takes over once the tabs themselves reach the nav
    const pad = parseFloat(getComputedStyle(logBar).paddingTop);
    const pin = (): void => {
      // every read before the first write, so a scroll never forces a layout
      const at = logBar.getBoundingClientRect(), box = app.getBoundingClientRect(), z = zoom();
      // under the nav, which <main> runs up beneath
      const top = nav ? nav.getBoundingClientRect().bottom : main.getBoundingClientRect().top;
      // pushed up and off by the column headings, which leave once no action row is left under them (logscroll.ts)
      const logEnd = head.getBoundingClientRect().top;
      const tabs = at.height - pad * z, end = logEnd - top - tabs, on = at.top + pad * z < top && end + tabs >= 1;
      // the masked strip ends no lower than the headings, so what is left of the log runs on uncut (index.css)
      const cut = Math.max(0, logEnd - main.getBoundingClientRect().top) / z;
      // wholly behind the nav, the log drops its shadow too (index.css)
      wrap.classList.toggle("offtop", wrap.getBoundingClientRect().bottom <= top);
      if (end < 0) main.style.setProperty("--logend", `${cut}px`);
      else main.style.removeProperty("--logend");
      app.classList.toggle("logpinned", on);
      if (on) {
        pinned.style.left = `${(at.left - box.left) / z}px`;
        pinned.style.width = `${at.width / z}px`;
        pinned.style.top = `calc(var(--navh, 0px) + ${Math.min(0, end) / z}px)`;
        // cut off at the nav's bottom as it goes, never over the nav (its shadow kept at the other sides)
        pinned.style.clipPath = end < 0 ? `inset(${-end / z}px -40px -40px)` : "";
      }
    };
    main.addEventListener("scroll", pin, { passive: true });
    pin();
  }
  wireColumnDrag(app, shownColumns(run), clearBlock);
  wireLogScroll(app);
  wireCellSelect(app);
  wireDistribution(app);
  wireBlockSelect(app.querySelector<HTMLElement>(".rtable.distpies"), distCopy, clearBlock);
  for (const table of [".rtable.dpr", ".rtable.loadout"]) {
    wireBlockSelect(app.querySelector<HTMLElement>(table), (sel) =>
      sel.cells.slice(sel.r0, sel.r1 + 1).map((row) => row.slice(sel.c0, sel.c1 + 1)
        .map((c) => (c.textContent ?? "").trim())), clearBlock);
  }
  // Node Priority's and Substat Value's label column as wide as Team Gear's, before the pies fit to their cells
  const lbl = app.querySelector<HTMLElement>(".rtable.loadout .c.lbl");
  if (lbl) app.querySelector<HTMLElement>(".rpanes")?.style.setProperty("--lblw",
    `${lbl.getBoundingClientRect().width / zoom()}px`);
  // ...and every column exactly Team Gear's, off its cells at full precision, so switching tabs never
  // shifts one by a fraction
  const heads = [...app.querySelectorAll<HTMLElement>(".rpanes .rtable.loadout > .rtrow:first-child > .c")];
  if (heads.length) {
    const cols = heads.map((c) => `${c.getBoundingClientRect().width / zoom()}px`).join(" ");
    app.querySelectorAll<HTMLElement>(".rpanes .rtable:not(.loadout)").forEach((t) => {
      if (t.querySelector(":scope > .rtrow:first-child")?.children.length === heads.length)
        t.style.gridTemplateColumns = cols;
    });
  }
  sizeSummary(app, heads[1]);
  fitPies(app);
  if (!played) {
    played = true;
    play(app.querySelector(".rpane.on"));
    play(app.querySelector(".rtable.tsum"));
  }
  if (tab === "substats") fillSubstats();
  syncPageError();
}

/** Substat Value's runs, made the first time its tab opens on a team, then drawn into it. */
function fillSubstats(): void {
  const key = shownKey, run = results.get(key);
  // an errored team's fight stops short: nothing to run it against
  if (!run || run.error !== undefined || cachedGains(run)) return;
  void substatGains(run, () => shownKey !== key || results.get(key) !== run).then((gains) => {
    const pane = app.querySelector<HTMLElement>('.rpane[data-pane="substats"]');
    if (gains && pane && shownKey === key && results.get(key) === run) pane.innerHTML = substatValueTable(run, gains);
  }).catch(showError);
}

/** The summary one member column wide, its heading as tall as Damage Chart's, its DPS and DPR cells halving the
 *  member, Tune Break and Total rows between them; the donut takes the rest. Font sizes are fixed (index.css). */
function sizeSummary(root: HTMLElement, col: HTMLElement | undefined): void {
  const sum = root.querySelector<HTMLElement>(".rtable.tsum");
  const rows = [...root.querySelectorAll<HTMLElement>(".rtable.dpr > .rtrow:not(.dist) > .c:first-child")];
  if (!sum || !col || rows.length < 3) return;
  const h = (a: HTMLElement, b: HTMLElement): number => (b.getBoundingClientRect().bottom - a.getBoundingClientRect()
    .top) / zoom();
  const total = rows[rows.length - 1]!;
  sum.style.width = `${col.getBoundingClientRect().width / zoom()}px`;
  const half = h(rows[1]!, total) / 2;
  sum.style.gridTemplateRows = `${h(rows[0]!, rows[0]!)}px ${half}px ${half}px 1fr`;
}

/** A pie's frame keeps room round it for any label: cut it to what its own labels reach, then draw
 *  every pie at the one scale that fits the most cramped of them in its cell (Team Gear sets the
 *  cells' size), no bigger than 0.6. */
function fitPies(root: HTMLElement): void {
  const pies = [...root.querySelectorAll<SVGSVGElement>(".rtable.distpies svg.pie")].map((svg) => {
    const vb = svg.viewBox.baseVal, b = svg.getBBox();
    // a hovered wedge slides 7 out, which the vertical pad leaves room for
    const left = Math.max(vb.x, b.x - 6), right = Math.min(vb.x + vb.width, b.x + b.width + 6);
    const top = Math.max(vb.y, b.y - 9), bottom = Math.min(vb.y + vb.height, b.y + b.height + 9);
    svg.setAttribute("viewBox", `${left} ${top} ${right - left} ${bottom - top}`);
    const wrap = svg.parentElement as HTMLElement, cell = wrap.parentElement!;
    return { wrap, w: right - left, h: bottom - top, room: [cell.clientWidth - 8, cell.clientHeight - 8] as const };
  });
  const scale = Math.min(0.6, ...pies.map((p) => Math.min(p.room[0] / p.w, p.room[1] / p.h)));
  for (const p of pies) {
    p.wrap.style.width = `${Math.floor(p.w * scale)}px`;
    p.wrap.style.height = `${Math.floor(p.h * scale)}px`;
  }
}

// a tab shows its pane in place; nothing is redrawn
app.addEventListener("click", (e) => {
  const btn = (e.target as HTMLElement).closest<HTMLElement>(".rtab[data-tab]");
  if (!btn) return;
  tab = btn.dataset.tab as Tab;
  saveViews();
  dropPanel();
  clearTableSel();
  selectTab(btn);
  for (const el of app.querySelectorAll<HTMLElement>(".rpane")) el.classList.toggle("on", el.dataset.pane === tab);
  play(app.querySelector(".rpane.on"));
  if (tab === "substats") fillSubstats();
});

// a click on the error banner selects the whole message and copies it
app.addEventListener("click", (e) => {
  const box = (e.target as HTMLElement).closest<HTMLElement>(".runerr-banner");
  if (!box) return;
  getSelection()?.selectAllChildren(box);
  navigator.clipboard?.writeText(box.textContent ?? "").catch(() => { });
});

// the log's tabs, Full / Loop Rotation and Resources / Stats: the page drawn again with the other rows or columns
app.addEventListener("click", (e) => {
  const btn = (e.target as HTMLElement).closest<HTMLElement>(".rtab[data-log], .rtab[data-rot]");
  if (!btn || !shownKey) return;
  const log = btn.dataset.log as typeof logView | undefined, rot = btn.dataset.rot as typeof rotView | undefined;
  if ((log ?? logView) === logView && (rot ?? rotView) === rotView) return;
  logView = log ?? logView;
  rotView = rot ?? rotView;
  saveViews();
  // the page scrolls inside <main>, which the redraw replaces: carry its place across
  const y = app.querySelector("main")?.scrollTop ?? 0, x = app.querySelector("main")?.scrollLeft ?? 0;
  renderDetail(shownKey);
  app.querySelector("main")?.scrollTo(x, y);
  // a key's choice (a click of no presses) keeps focus on its tab, in whichever copy of the bar it was: a frame on,
  // once the scroll above has pinned the copy again
  const sel = `${btn.closest(".pinned") ? ".logbar.pinned" : "main .logbar"} `
    + `.rtab[data-${log ? "log" : "rot"}="${log ?? rot}"]`;
  if (e.detail === 0) requestAnimationFrame(() => app.querySelector<HTMLElement>(sel)?.focus({ preventScroll: true }));
});
