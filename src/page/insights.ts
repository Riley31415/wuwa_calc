import { Tier, filtersOf, listedTeams, solveAll, solvedOf } from "./state/rust.js";
import type { Cost, Filters, Job, Member, Pick, Team } from "./state/rust.js";
import { CLICK, esc } from "./ui/dom.js";
import { showError } from "./ui/errors.js";
import { fmt } from "./ui/format.js";
import { HUES } from "./ui/hues.js";
import { segment, setRow, setTeamMode, teamMode } from "./ui/options.js";
import { drawPage } from "./ui/pageframe.js";
import { portrait, wirePeebToggle } from "./ui/portraits.js";
import { wireThemeToggle } from "./ui/theme.js";

const COST_LINK = { s0r0: "&tc=r0", s0r1mdps: "&tc=r1m", s0r1: "" };
interface Tab { label: string; ranks: string; note: string;
  before: keyof typeof COST_LINK; takers: (team: Team) => Member[] }
interface CostTab extends Tab { kind: "cost"; after: Cost }
interface UpgradeTab extends Tab { kind: "upgrade"; open: (takers: Member[]) => Partial<Filters>;
  taken: (pick: Pick) => boolean }
type Insight = CostTab | UpgradeTab;
interface Gain { who: Member; damage: number }
interface Ranked extends Gain { team: Team; before: number; percent: number }
const SUPPORTS = new Set(["Shorekeeper", "Mornye", "Suisui", "Lily", "Verina", "Buling", "Baizhi", "Lucielle"]);
const FREE_SEQUENCE = { [Tier.Limited]: "", [Tier.FreeS6]: "S6 ", [Tier.FreeS2]: "S2 ", [Tier.FreeS0]: "" };
const nameOf = (m: Member): string => m.loadout.resonator.name;
const mainOf = (team: Team): Member => team.find((m) => m.main)!;
const signatureSubs = (team: Team): Member[] =>
  team.filter((m) => !m.main && !SUPPORTS.has(nameOf(m)) && m.loadout.weapons[0]!.tier === Tier.Limited);
const ON_MAIN = { takers: (team: Team) => [mainOf(team)] } satisfies Partial<Tab>;
const UPGRADES: Insight[] = [
  { ...ON_MAIN, kind: "upgrade", label: "High-Roll Substats", before: "s0r1",
    ranks: "gained when the main DPS of an S0R1 team gets high-roll substats.",
    note: "S0R1 is every limited resonator at S0 with their signature at R1.",
    taken: (pick) => pick.highSubs, open: (takers) => ({ substats: takers.map(nameOf) }) },
  { ...ON_MAIN, kind: "cost", label: "Main DPS Signature", before: "s0r0", after: "s0r1mdps",
    ranks: "gained when the main DPS of an S0R0 team gets their signature.",
    note: "S0R0 is every limited resonator at S0 with no signature." },
  { kind: "upgrade", label: "Sub DPS Signature", before: "s0r1mdps",
    ranks: "gained when a sub DPS gets their signature, after the main DPS has theirs.",
    note: "Everyone is S0. Teams with no sub DPS signature to get are not listed.",
    takers: signatureSubs, taken: (pick) => pick.weapon === 0,
    open: (takers) => ({ scoped: takers.map((m) => ({ resonator: nameOf(m), on: "rank", axis: "refines",
      value: FREE_SEQUENCE[m.loadout.resonator.tier] + m.loadout.weapons[0]!.ranks[0]!.label })) }) },
];
const SEQUENCES = ([["S2", "s2r1mdps"], ["S3", "s3r1mdps"], ["S6", "s6r1mdps"]] as const).map(
  ([label, after]): Insight => ({ ...ON_MAIN, kind: "cost", label, before: "s0r1", after,
    ranks: `gained when the main DPS of an S0R1 team goes to ${label}.`,
    note: "Rover is not listed as a main DPS: their sequences are free.",
    takers: (team) => [mainOf(team)].filter((m) => m.loadout.resonator.tier !== Tier.FreeS6) }));
const INSIGHTS = [...UPGRADES, ...SEQUENCES], TAB_KEY = "wuwa.insight";
const byId = (id: string): HTMLElement => document.getElementById(id)!, app = byId("app");
const FLAGS = [["matrix", "mx", "on"], ["mode", "dps", "dps"]] as const;
const params = new URLSearchParams([...new URLSearchParams(location.hash.slice(1))]
  .filter(([key]) => FLAGS.some(([, flag]) => flag === key)));
let insight = INSIGHTS.find((i) => i.label === sessionStorage.getItem(TAB_KEY)) ?? INSIGHTS[0]!;
let scope = "best", query = "", solving = true;
let teams: Team[] = [];
setTeamMode(params.has("dps") ? "dps" : "dpr");
function jobsOf(tab: Insight, team: Team): Job[] {
  const job = (cost: Cost, open: Partial<Filters> = {}): Job =>
    ({ team, filters: { ...filtersOf(team, cost, params.has("mx")), ...open } });
  const takers = tab.takers(team);
  if (!takers.length) return [];
  return tab.kind === "cost" ? [job(tab.before), job(tab.after)] : [job(tab.before, tab.open(takers))];
}
function gainsOf(tab: Insight, team: Team): { before: number | undefined; after: Gain[] } {
  const [builds = [], upgraded = []] = jobsOf(tab, team).map(solvedOf), takers = tab.takers(team);
  if (tab.kind === "cost") {
    return { before: builds[0]?.[teamMode],
      after: upgraded.slice(0, 1).map((build) => ({ who: takers[0]!, damage: build[teamMode] })) };
  }
  const rows = builds.map((build) =>
    ({ damage: build[teamMode], took: takers.filter((m) => tab.taken(build.picks[team.indexOf(m)]!)) }));
  return { before: rows.find(({ took }) => !took.length)?.damage,
    after: rows.flatMap(({ damage, took: [who, ...others] }) =>
      (who && !others.length ? [{ who, damage }] : [])) };
}
function rankedOf(team: Team): Ranked[] {
  const { before, after } = gainsOf(insight, team);
  if (!before || !after.length) return [];
  const best = after.reduce((a, b) => (b.damage > a.damage ? b : a));
  return [{ team, before, ...best, percent: (best.damage / before - 1) * 100 }];
}
function ranking(): Ranked[] {
  const all = teams.flatMap(rankedOf).sort((a, b) => a.damage - b.damage);
  const bestTeams = new Map(all.map((row) => [nameOf(mainOf(row.team)), row]));
  return (scope === "all" ? all : [...bestTeams.values()]).sort((a, b) => b.percent - a.percent);
}
function found({ team }: Ranked): boolean {
  const names = team.map(nameOf).join(" ").toLowerCase();
  return query.toLowerCase().split(" ").every((word) => names.includes(word));
}
function linkOf(team: Team): string {
  const [main, ...others] = [mainOf(team), ...team.filter((m) => !m.main)].map((m) =>
    encodeURIComponent(nameOf(m).replace(/ /g, "")));
  const kept = params.size ? `&${params}` : "";
  return `./#m=${main}&r=${others.join(",")}${COST_LINK[insight.before]}${kept}`;
}
const memberHtml = (m: Member, taker: boolean): string =>
  `<div class="c name res${taker ? " taker" : ""}" style="--mem:${HUES.get(m.loadout.resonator.id)!}">`
  + `${portrait(m.loadout.resonator.id, "icon")}<span class="res-label">${esc(nameOf(m))}</span></div>`;
const rowHtml = (rank: string, team: string, numbers: string[]): string =>
  `<div class="c num rank">${rank}</div>${team}${numbers.map((text) => `<div class="c num">${text}</div>`).join("")}`;
function teamHtml({ team, who, before, damage, percent }: Ranked, rank: string): string {
  const gain = `${percent > 0 ? "+" : ""}${fmt(percent, 1, true)}%`;
  const label = `${team.map(nameOf).join(", ")}: ${nameOf(who)} upgraded, ${gain}, `
    + `${fmt(before)} to ${fmt(damage)} ${teamMode.toUpperCase()}`;
  return `<div class="trow${percent < 0 ? " loss" : ""}"><a class="sec" href="${esc(linkOf(team))}" `
    + `aria-label="${esc(label)}">`
    + rowHtml(rank, team.map((m) => memberHtml(m, m === who)).join(""), [fmt(before), fmt(damage), gain])
    + "</a></div>";
}
function drawRows(): void {
  const shown = ranking().map((row, i) => ({ row, rank: solving ? "–" : `${i + 1}` })).filter(({ row }) => found(row));
  const none = solving ? "No match solved yet." : "No match in this list. Teams without a valid build are left out.";
  byId("rows").innerHTML = shown.map(({ row, rank }) => teamHtml(row, rank)).join("")
    || `<div class="trow"><div class="c none">${none}</div></div>`;
  const count = byId("count"), status = solving ? "Still solving, the order can change" : `Teams: ${shown.length}`;
  if (count.textContent !== status) count.textContent = status;
}
function draw(): void {
  const views = (label: string, tabs: Insight[]): string =>
    segment("view", label, tabs.map((tab) => [tab.label, tab.label]), insight.label);
  const unit = teamMode.toUpperCase();
  const boxes = `<div class="tcopt settings"><div class="tcopt-head"><span class="tcopt-name">SETTINGS</span></div>`
    + `<div class="setrows">`
    + setRow("Numbers", segment("mode", "DPR or DPS", [["dpr", "DPR"], ["dps", "DPS"]], teamMode))
    + setRow("Teams", segment("scope", "Teams", [["best", "Best per main DPS"], ["all", "All teams"]], scope))
    + setRow("Matrix Kits", segment("matrix", "Matrix Buffs", [["on", "Enabled"], ["off", "Disabled"]],
      params.has("mx") ? "on" : "off")) + `</div></div><div class="tcsearchrow"><div class="tcsearch"><input `
    + `type="search" value="${esc(query)}" placeholder="Find a resonator" aria-label="Find a resonator"></div></div>`;
  const heading = `<div class="insightviews">${views("Upgrade", UPGRADES)}<span>Sequences</span>`
    + `${views("Main DPS sequence", SEQUENCES)}</div><div class="insightline"><span>${unit} ${insight.ranks}</span>`
    + `<span id="count" role="status"></span></div>`;
  const head = `<div class="sec">${rowHtml("#", [1, 2, 3].map((slot) => `<div class="c">Slot ${slot}</div>`).join(""),
    ["Before", "After", "Gain"])}</div>`;
  drawPage(app, boxes, heading, head, `<div id="rows"></div>`, [
    `<span class="readme-lead">Teams ranked by how much ${unit} an upgrade adds.</span>`,
    `${CLICK} a team to open it in the calculator.`,
    `Best per main DPS shows each one's highest ${unit} team after the upgrade.`, insight.note]);
  drawRows();
}
const focusKey = (el: Element): string | null => el.ariaLabel ?? el.textContent;
function keepingFocus(redrawn: () => void): void {
  const focused = app.querySelector(":is(a, button):focus"), key = focused && focusKey(focused);
  redrawn();
  if (key) [...app.querySelectorAll<HTMLElement>("a, button")].find((el) => focusKey(el) === key)
    ?.focus({ preventScroll: true });
}
// a redraw under a pressed row would lose its click
const redraw = (): void => {
  if (byId("rows").matches(":active")) setTimeout(redraw, 100);
  else keepingFocus(drawRows);
};
async function load(): Promise<void> {
  solving = true;
  keepingFocus(draw);
  await solveAll(teams.flatMap((team) => jobsOf(insight, team)), redraw);
  solving = false;
  redraw();
}
app.addEventListener("input", ({ target }) => {
  query = (target as HTMLInputElement).value.trim();
  drawRows();
});
function setFlags(pressed: DOMStringMap): void {
  for (const [setting, flag, on] of FLAGS) {
    if (pressed[setting] === on) params.set(flag, "true");
    else if (pressed[setting]) params.delete(flag);
  }
  setTeamMode(params.has("dps") ? "dps" : "dpr");
}
app.addEventListener("click", ({ target }) => {
  const button = (target as Element).closest<HTMLElement>(".seg button");
  if (!button || button.classList.contains("on")) return;
  insight = INSIGHTS.find((i) => i.label === button.dataset.view) ?? insight;
  scope = button.dataset.scope ?? scope;
  setFlags(button.dataset);
  sessionStorage.setItem(TAB_KEY, insight.label);
  history.replaceState(null, "", params.size ? `#${params}` : location.pathname);
  load().catch(showError);
});
wireThemeToggle();
wirePeebToggle(drawRows);
draw();
listedTeams().then((listed) => {
  teams = listed;
  return load();
}).catch(showError);
