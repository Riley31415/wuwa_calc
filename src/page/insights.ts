import { Rarity } from "../engine/def/stats.js";
import { costBuild, defaultFilters, scopedKey } from "../solve/solver.js";
import type { Combo, Filters, Member, TeamCost } from "../solve/solver.js";
import { fmt } from "./display.js";
import { MATRIX_RESONATORS, TEAMS, filters, rankShow, results, roleOf, solvedRows, teamWanted } from "./model.js";
import type { TeamRow } from "./model.js";
import { applyHash, pageUrl, syncHash } from "./state/hash.js";
import { ensureBestPicks, overlayHide, redrawWaits } from "./state/loading.js";
import { cancelQueued } from "./state/pool.js";
import { loadSolves, saveSolves } from "./state/solvestore.js";
import { esc } from "./ui/dom.js";
import { showError } from "./ui/errors.js";
import { loadoutIcon, wirePeebToggle } from "./ui/icons.js";
import { segment, setRow } from "./ui/options.js";
import { dprOf, drawPage } from "./ui/roster.js";
import { tabButtons } from "./ui/tabs.js";
import { wireThemeToggle } from "./ui/theme.js";

interface Stop { cost: TeamCost; nodes: number }
interface Tab { label: string; before: TeamCost; gains: string[]; lead: string[] }
interface CostTab extends Tab { kind: "costs"; stops: Stop[] }
interface UpgradeTab extends Tab { kind: "upgrade"; role: "mdps" | "subdps"; open: Partial<Filters>; who?: string }
type Insight = CostTab | UpgradeTab;
interface Step { name: string; nodes: number; row: TeamRow }
interface Gain { name: string; row: TeamRow; dpr: number; percent: number; perNode: number }
interface Ranked { row: TeamRow; before: number; gains: Gain[]; best: Gain }

const app = document.getElementById("app")!;
const LISTED = Object.entries(TEAMS).filter(([key, members]) => teamWanted(key, members));
const mainOf = (members: Member[]): Member => members.find((m) => m.mainDps)!;

const subSignatures = LISTED.flatMap(([, members]) => members).flatMap((m) => {
  const signature = m.loadout.refinements[0]![0]!, home = costBuild(m, "s0r1mdps", false);
  return home && roleOf(m) === "subdps" && signature.tier === Rarity.Limited
    ? [rankShow(m.name, signature.name, home.sequence)] : [];
});

const INSIGHTS: Insight[] = [
  { kind: "costs", label: "Main DPS Signature", before: "s0r0", gains: ["Gain"],
    stops: [{ cost: "s0r1mdps", nodes: 1 }],
    lead: ["Before: S0 team, no signature weapons.", "After: the main DPS gets their signature at R1."] },
  { kind: "upgrade", label: "Sub DPS Signature", before: "s0r1mdps", gains: ["Gain"], role: "subdps", who: "Sub DPS",
    open: { scoped: [...new Map(subSignatures.map((s) => [scopedKey(s), s])).values()] },
    lead: ["Before: S0 team, only the main DPS on their signature at R1.",
      "After: one sub DPS also gets their signature at R1. The best one is named."] },
  { kind: "costs", label: "Sequences", before: "s0r1", gains: ["S2", "S3", "S6"],
    stops: [{ cost: "s2r1mdps", nodes: 2 }, { cost: "s3r1mdps", nodes: 3 }, { cost: "s6r1mdps", nodes: 6 }],
    lead: ["Before: S0R1 team.", "After: the main DPS at S2, S3 or S6.",
      "Ranked by gain per sequence. The best stop is highlighted, and After is its DPR."] },
  { kind: "upgrade", label: "High-Roll Substats", before: "s0r1", gains: ["Gain"], role: "mdps",
    open: { substats: [...new Set(LISTED.map(([, members]) => mainOf(members).name))] },
    lead: ["Before: S0R1 team, standard substats.", "After: the main DPS gets high-roll substats."] },
];

const TAB_KEY = "wuwa.insight";
let insight = INSIGHTS.find((i) => i.label === sessionStorage.getItem(TAB_KEY)) ?? INSIGHTS[0]!;
let scope: "best" | "all" = "best";

const filtersAt = (cost: TeamCost, open: Partial<Filters> = {}): Filters =>
  ({ ...defaultFilters(), matrix: [...filters.matrix], cost, ...open });
const statesOf = (tab: Insight): Filters[] => (tab.kind === "costs"
  ? [tab.before, ...tab.stops.map((s) => s.cost)].map((cost) => filtersAt(cost)) : [filtersAt(tab.before, tab.open)]);

const playable = (teamKey: string, f: Filters): TeamRow[] =>
  solvedRows(teamKey, f).filter((row) => results.get(row.key)!.error === undefined);

function upgraded(m: Member, combo: Combo, cost: TeamCost): boolean {
  const home = costBuild(m, cost, m.mainDps)!;
  return combo.highSubs || combo.weapon !== m.loadout.refinements[home.weapon]![home.refine];
}

function stepsOf(tab: Insight, teamKey: string): { before: TeamRow | undefined; after: Step[] } {
  if (tab.kind === "costs") {
    const [before, ...rows] = statesOf(tab).map((f) => playable(teamKey, f)[0]);
    const after = rows.flatMap((row, i) => (row ? [{ name: tab.gains[i]!, nodes: tab.stops[i]!.nodes, row }] : []));
    return { before, after: after.length === tab.stops.length ? after : [] };
  }
  const rows = playable(teamKey, filtersAt(tab.before, tab.open)).map((row) =>
    ({ row, changed: row.members.filter((m, i) => upgraded(m, row.combo[i]!, tab.before)) }));
  return {
    before: rows.find(({ changed }) => !changed.length)?.row,
    after: rows.flatMap(({ row, changed }) => (changed.length === 1 && roleOf(changed[0]!) === tab.role
      ? [{ name: changed[0]!.name, nodes: 1, row }] : [])),
  };
}

function rankedOf(tab: Insight, teamKey: string): Ranked[] {
  const { before: row, after } = stepsOf(tab, teamKey);
  if (!row || !after.length) return [];
  const dprAt = (at: TeamRow): number => dprOf(results.get(at.key)!.sectionTotals);
  const before = dprAt(row);
  const gains = after.map((step): Gain => {
    const dpr = dprAt(step.row), percent = (dpr / before - 1) * 100;
    return { name: step.name, row: step.row, dpr, percent, perNode: percent / step.nodes };
  });
  const best = gains.reduce((a, b) => (b.perNode > a.perNode ? b : a));
  return [{ row, before, gains: tab.kind === "costs" ? gains : [best], best }];
}

function ranking(): Ranked[] {
  const all = LISTED.flatMap(([teamKey]) => rankedOf(insight, teamKey)).sort((a, b) => b.best.perNode - a.best.perNode);
  if (scope === "all") return all;
  const seen = new Set<string>();
  return all.filter(({ row }) => seen.size < seen.add(mainOf(row.members).name).size);
}

const memberCell = (m: Member): string => `<div class="c name res" style="--mem:${m.color}" title="${esc(m.name)}">`
  + `${loadoutIcon(m.loadout)}<span class="res-label">${esc(m.name)}</span></div>`;
const gainCell = (gain: Gain, best: Gain): string =>
  `<div class="c num${gain === best ? " best" : ""}${gain.percent < 0 ? " negative" : ""}">`
  + `${gain.percent > 0 ? "+" : ""}${fmt(gain.percent, 1, true)}%</div>`;
const rowHtml = ({ row, before, gains, best }: Ranked, i: number): string =>
  `<div class="trow"><a class="sec" href="${esc(pageUrl(best.row.key))}"><div class="c num">${i + 1}</div>`
  + row.members.map(memberCell).join("")
  + (insight.kind === "upgrade" && insight.who ? `<div class="c">${esc(best.name)}</div>` : "")
  + `<div class="c num">${fmt(before)}</div><div class="c num">${fmt(best.dpr)}</div>`
  + `${gains.map((gain) => gainCell(gain, best)).join("")}</a></div>`;

function render(): void {
  const tabbed = document.activeElement?.closest<HTMLElement>("[data-insight]")?.dataset.insight;
  const who = insight.kind === "upgrade" && insight.who;
  const boxes = `<div class="tcopt settings"><div class="tcopt-head"><span class="tcopt-name">SETTINGS</span></div>`
    + `<div class="setrows">`
    + setRow("Teams", segment("scope", "Teams", [["best", "Best per main DPS"], ["all", "All teams"]], scope))
    + setRow("Matrix Kits", segment("matrix", "Matrix Buffs", [["on", "Enabled"], ["off", "Disabled"]],
      filters.matrix.length ? "on" : "off")) + `</div></div>`;
  const tabs = tabButtons("insight", INSIGHTS.map((i) => [i.label, i.label] as const), insight.label);
  const head = `<div class="c num">#</div><div class="c team">Team</div>${who ? `<div class="c">${who}</div>` : ""}`
    + ["Before", "After", ...insight.gains].map((title) => `<div class="c num">${title}</div>`).join("");
  app.style.setProperty("--cols", `${who ? "var(--who) " : ""}repeat(2, var(--dpr)) `
    + `repeat(${insight.gains.length}, var(--gain))`);
  drawPage(app, boxes, `<div class="rtabs" role="tablist" aria-label="Investment">${tabs}</div>`, head,
    ranking().map(rowHtml).join(""), insight.lead);
  if (tabbed) app.querySelector<HTMLElement>(`[data-insight="${tabbed}"]`)?.focus();
}

let generation = 0;
async function load(): Promise<void> {
  const gen = ++generation, stale = (): boolean => gen !== generation;
  cancelQueued();
  render();
  const filling = setInterval(() => {
    if (!stale() && !redrawWaits()) render();
  }, 500);
  try {
    await ensureBestPicks(statesOf(insight).map((f) => [LISTED, f]), stale);
  } finally {
    clearInterval(filling);
  }
  if (stale()) return;
  saveSolves();
  render();
  overlayHide();
}

app.addEventListener("click", (e) => {
  const button = (e.target as Element).closest<HTMLElement>("[data-insight], .seg button");
  if (!button || button.classList.contains("on")) return;
  const { insight: label, scope: teams, matrix } = button.dataset;
  if (label) insight = INSIGHTS.find((i) => i.label === label)!;
  if (teams) scope = teams === "all" ? "all" : "best";
  if (matrix) filters.matrix = matrix === "on" ? [...MATRIX_RESONATORS] : [];
  sessionStorage.setItem(TAB_KEY, insight.label);
  syncHash(null);
  load().catch(showError);
});

async function boot(): Promise<void> {
  applyHash();
  syncHash(null);
  addEventListener("hashchange", () => location.reload());
  wireThemeToggle();
  wirePeebToggle(render);
  await loadSolves();
  await load();
}
boot().catch(showError);
