import { clearBlock, wireCellSelect } from "./detailcells.js";
import type { Report, Column } from "../report.js";
import { esc, clearPops, zoom } from "../ui/dom.js";
import { ENERGY_UNIT } from "../../engine/def/stats.js";
import type { Gear } from "../../engine/def/gear.js";
import { TUNE_BREAK_ENEMY } from "../../engine/def/tunebreak.js";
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

const app = document.getElementById("app")!;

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

type Tab = "team" | "contribution" | "distribution" | "substats";
const TABS: [Tab, string][] = [["team", "Team Gear"], ["distribution", "Node Priority"],
  ["substats", "Substat Value"], ["contribution", "Damage Chart"]];
const VIEW_KEY = "wuwa.teamViews";
const savedViews = ((): { tab?: string; log?: string; rot?: string } => {
  try { return JSON.parse(localStorage.getItem(VIEW_KEY) ?? "{}") as { tab?: string; log?: string; rot?: string }; }
  catch { return {}; }
})();
const saveViews = (): void => {
  try {
    localStorage.setItem(VIEW_KEY, JSON.stringify({ tab, log: logView, rot: rotView }));
  } catch {}
};
let tab: Tab = TABS.find(([k]) => k === savedViews.tab)?.[0] ?? "team";

let logView: "resources" | "stats" = savedViews.log === "stats" ? "stats" : "resources";
let rotView: "full" | "loop" = savedViews.rot === "loop" ? "loop" : "full";
function shownColumns(run: TeamRun): Column[] {
  return viewColumns(shownReport(run), detailFor(run).report, logView);
}
function viewColumns(report: Report, full: Report, view: "resources" | "stats"): Column[] {
  if (view === "stats") return report.columns.filter((c) => !RESOURCE_COLUMN(c.key));
  const gauges = report.columns.filter((c) => c.key.startsWith("gauge:"));
  const slots = Math.max(0, ...[...forteUse(full).values()].map((g) => g.length));
  const width = Math.max(...gauges.map((c) => c.width ?? 0), 6);
  const cells = Math.max(slots, 1.5);
  const forte: Column = { ...gauges[0]!, key: FORTE_KEY, label: "forte", full: "Forte",
    width: width * cells + (cells - 1) };
  const after = report.columns.some((c) => c.key === "concerto") ? "concerto" : gauges[0]?.key;
  return report.columns.flatMap((c) => [
    ...(STAT_COLUMNS.has(c.key) || c.key.startsWith("gauge:") ? [] : RUNNING_COLUMNS.has(c.key)
      ? [{ ...c, width: width * 1.5 + 0.5 }] : [c]),
    ...(c.key === after && slots ? [forte] : []),
  ]);
}
function barsOf(run: TeamRun, report: Report): Bars | null {
  const gauge = report.columns.find((c) => c.key.startsWith("gauge:")) ?? { key: GAUGE_KEYS[0]!, label: "", digits: 2 };
  return {
    energyCap: new Map(run.members.map((m) => [m.name, (m.loadout.resonator.maxEnergy ?? 0) / ENERGY_UNIT])),
    forte: forteUse(report),
    gauge,
  };
}
let shownKey = "";

export function previewBackdrop(members: Member[]): void {
  const backdrop = backdropArt(members);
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
  const art = b.art.map((src) => `url("${src}")`).join(", "), frame = b.set ? `url("${b.set.dir}firstframe.webp")` : "";
  if (artEl.style.backgroundImage !== art || (stage && stage.style.backgroundImage !== frame)) {
    el.classList.add("waiting");
    artEl.style.backgroundImage = art;
    el.style.setProperty("--fx", String(b.focus));
    for (const [i, name] of ["--x", "--y", "--w", "--a"].entries()) {
      if (b.set) el.style.setProperty(name, String(b.set.at[i]));
      else el.style.removeProperty(name);
    }
    if (stage && b.set) stage.style.backgroundImage = frame;
    const current = (): boolean => backdrop.isConnected && artEl.style.backgroundImage === art;
    const load = (src: string): Promise<void> => Object.assign(new Image(), { src }).decode();
    void Promise.all([...b.art.map(load), b.set && load(`${b.set.dir}firstframe.webp`).catch(() => {})]).then(() => {
      if (current()) backdrop.classList.remove("waiting");
    }, () => {
      if (current()) showBackdrop(null);
    });
  }
  if (stage && b.set) animateBackdrop(stage, b.set.dir, { art: b.art[0]!, at: b.set.at });
  pinBackdrop();
}

// A pinch zoom scales fixed boxes with the page: counter it so the backdrop holds still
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

let played = false;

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
  const logBar = app.querySelector<HTMLElement>(".logbar"), main = app.querySelector<HTMLElement>("main")!;
  if (logBar) {
    const pinned = app.insertBefore(logBar.cloneNode(true) as HTMLElement, main);
    pinned.classList.add("pinned");
    const nav = document.querySelector<HTMLElement>(".topnav");
    const head = logBar.parentElement!.querySelector<HTMLElement>(".gridwrap .grid > .r.head")!;
    const wrap = head.closest<HTMLElement>(".gridwrap")!;
    const pad = parseFloat(getComputedStyle(logBar).paddingTop);
    const pin = (): void => {
      // Every layout read comes before the first write, so scrolling never forces a reflow
      const at = logBar.getBoundingClientRect(), box = app.getBoundingClientRect(), z = zoom();
      const top = nav ? nav.getBoundingClientRect().bottom : main.getBoundingClientRect().top;
      const logEnd = head.getBoundingClientRect().top;
      const tabs = at.height - pad * z, end = logEnd - top - tabs, on = at.top + pad * z < top && end + tabs >= 1;
      const cut = Math.max(0, logEnd - main.getBoundingClientRect().top) / z;
      wrap.classList.toggle("offtop", wrap.getBoundingClientRect().bottom <= top);
      if (end < 0) main.style.setProperty("--logend", `${cut}px`);
      else main.style.removeProperty("--logend");
      app.classList.toggle("logpinned", on);
      if (on) {
        pinned.style.left = `${(at.left - box.left) / z}px`;
        pinned.style.width = `${at.width / z}px`;
        pinned.style.top = `calc(var(--navh, 0px) + ${Math.min(0, end) / z}px)`;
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
  const lbl = app.querySelector<HTMLElement>(".rtable.loadout .c.lbl");
  if (lbl) app.querySelector<HTMLElement>(".rpanes")?.style.setProperty("--lblw",
    `${lbl.getBoundingClientRect().width / zoom()}px`);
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

function fillSubstats(): void {
  const key = shownKey, run = results.get(key);
  if (!run || run.error !== undefined || cachedGains(run)) return;
  void substatGains(run, () => shownKey !== key || results.get(key) !== run).then((gains) => {
    const pane = app.querySelector<HTMLElement>('.rpane[data-pane="substats"]');
    if (gains && pane && shownKey === key && results.get(key) === run) pane.innerHTML = substatValueTable(run, gains);
  }).catch(showError);
}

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

function fitPies(root: HTMLElement): void {
  const pies = [...root.querySelectorAll<SVGSVGElement>(".rtable.distpies svg.pie")].map((svg) => {
    const vb = svg.viewBox.baseVal, b = svg.getBBox();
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

app.addEventListener("click", (e) => {
  const box = (e.target as HTMLElement).closest<HTMLElement>(".runerr-banner");
  if (!box) return;
  getSelection()?.selectAllChildren(box);
  navigator.clipboard?.writeText(box.textContent ?? "").catch(() => { });
});

app.addEventListener("click", (e) => {
  const btn = (e.target as HTMLElement).closest<HTMLElement>(".rtab[data-log], .rtab[data-rot]");
  if (!btn || !shownKey) return;
  const log = btn.dataset.log as typeof logView | undefined, rot = btn.dataset.rot as typeof rotView | undefined;
  if ((log ?? logView) === logView && (rot ?? rotView) === rotView) return;
  logView = log ?? logView;
  rotView = rot ?? rotView;
  saveViews();
  const y = app.querySelector("main")?.scrollTop ?? 0, x = app.querySelector("main")?.scrollLeft ?? 0;
  renderDetail(shownKey);
  app.querySelector("main")?.scrollTo(x, y);
  const sel = `${btn.closest(".pinned") ? ".logbar.pinned" : "main .logbar"} `
    + `.rtab[data-${log ? "log" : "rot"}="${log ?? rot}"]`;
  if (e.detail === 0) requestAnimationFrame(() => app.querySelector<HTMLElement>(sel)?.focus({ preventScroll: true }));
});
