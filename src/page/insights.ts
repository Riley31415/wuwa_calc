import { carry, chosenCost, params } from "./state/carried.js";
import { Tier, filtersOf, readCatalog, solveAll, solvedOf } from "./state/rust.js";
import type { Build, Cost, Filters, Job, Member, Pick, Team } from "./state/rust.js";
import { teamCode } from "./state/teamcode.js";
import { CLICK, esc } from "./ui/dom.js";
import { showError } from "./ui/errors.js";
import { fmt } from "./ui/format.js";
import { HUES } from "./ui/hues.js";
import { COST_CODE, costRow, segment, setRow, setTeamMode, teamMode } from "./ui/options.js";
import { drawPage } from "./ui/pageframe.js";
import { portrait, wirePeebToggle } from "./ui/portraits.js";
import { wireThemeToggle } from "./ui/theme.js";

type Subject = "main DPS" | "support";
interface Tab { label: string; subject: Subject; note: string; costs: Cost[] }
interface CostTab extends Tab { kind: "cost"; after: Cost }
// `link` is what the team page needs in its address to solve the upgraded build too
interface Upgrade { filters: Partial<Filters>; link: [param: string, value: string] }
interface UpgradeTab extends Tab { kind: "upgrade"; open: (who: Member) => Upgrade; taken: (pick: Pick) => boolean }
type Insight = CostTab | UpgradeTab;
interface Try { team: Team; who: Member }
interface Ranked extends Try { before: Build; after: Build; percent: number }
const nameOf = (m: Member): string => m.loadout.resonator.name;
const compactName = (m: Member): string => nameOf(m).replace(/ /g, "");
const mainOf = (team: Team): Member => team.find((m) => m.main)!;
const signedAt = (who: Member, sequence: string): Upgrade => ({ link: ["c", `${compactName(who)}${sequence}R1`],
  filters: { scoped: [{ resonator: nameOf(who), on: "rank", axis: "refines",
    value: `${sequence} ${who.loadout.weapons[0]!.ranks[0]!.label}`.trim() }] } });
const COST_NOTE = "Team Cost is the team before the upgrade.";
const S0R1 = "Before: every limited resonator is S0 with their signature at R1.";
const UPGRADES: Insight[] = [
  { kind: "upgrade", label: "High-Roll Substats", subject: "main DPS", note: COST_NOTE,
    costs: ["s0r1", "s0r0", "s0r1mdps", "s2r1mdps", "s3r1mdps", "s6r1mdps", "s6r1mdps_s2r1", "s6r5mdps", "s6r5"],
    taken: (pick) => pick.highSubs,
    open: (who) => ({ filters: { substats: [nameOf(who)] }, link: ["cb", compactName(who)] }) },
  { kind: "cost", label: "Main DPS Signature", subject: "main DPS", costs: ["s0r0"], after: "s0r1mdps",
    note: "Before: every limited resonator is S0 with no signature." },
  { kind: "upgrade", label: "Support Signature", subject: "support", costs: ["s0r1mdps"],
    note: "Before: the main DPS is S0R1, everyone else is S0 with no signature.",
    taken: (pick) => pick.weapon === 0, open: (who) => signedAt(who, "") },
];
const MAIN_SEQUENCES = ([["S2", "s2r1mdps"], ["S3", "s3r1mdps"], ["S6", "s6r1mdps"]] as const).map(
  ([label, after]): Insight => ({ kind: "cost", label, subject: "main DPS", costs: ["s0r1"], after, note: S0R1 }));
const SUPPORT_SEQUENCES = [1, 2].map((sequence): Insight => ({ kind: "upgrade", label: `S${sequence}`,
  subject: "support", note: COST_NOTE, costs: ["s0r1", "s2r1mdps", "s3r1mdps", "s6r1mdps", "s6r5mdps"],
  taken: (pick) => pick.sequence === sequence, open: (who) => signedAt(who, `S${sequence}`) }));
const INSIGHTS = [...UPGRADES, ...MAIN_SEQUENCES, ...SUPPORT_SEQUENCES], TAB_KEY = "wuwa.insight";
const idOf = ({ subject, label }: Insight): string => `${subject}: ${label}`;
const byId = (id: string): HTMLElement => document.getElementById(id)!, app = byId("app");
let insight = INSIGHTS.find((i) => idOf(i) === sessionStorage.getItem(TAB_KEY)) ?? INSIGHTS[0]!;
let scope = "best", query = "";
let teams: Team[] = [], tries: Try[] = [];
const costBefore = ({ costs }: Insight): Cost => costs.find((cost) => cost === chosenCost()) ?? costs[0]!;
const jobFor = (team: Team, cost: Cost, open: Partial<Filters> = {}): Job =>
  ({ team, filters: { ...filtersOf(team, cost, params.has("mx")), ...open } });
const jobsOf = (tab: Insight, { team, who }: Try): Job[] => (tab.kind === "cost"
  ? [jobFor(team, costBefore(tab)), jobFor(team, tab.after)]
  : [jobFor(team, costBefore(tab), tab.open(who).filters)]);
function takersOf(team: Team): Member[] {
  if (insight.subject === "support") return team.filter((m) => !m.main && m.loadout.resonator.tier === Tier.Limited);
  const main = mainOf(team), sequenced = MAIN_SEQUENCES.includes(insight);
  return sequenced && main.loadout.resonator.tier === Tier.FreeS6 ? [] : [main];
}
function pairOf(tab: Insight, tried: Try): (Build | undefined)[] {
  const [builds = [], upgraded = []] = jobsOf(tab, tried).map(solvedOf), at = tried.team.indexOf(tried.who);
  if (tab.kind === "cost") return [builds[0], upgraded[0]];
  return [builds.find(({ picks }) => !tab.taken(picks[at]!)), builds.find(({ picks }) => tab.taken(picks[at]!))];
}
function rankedOf(tried: Try): Ranked[] {
  const [before, after] = pairOf(insight, tried);
  return before && after ? [{ ...tried, before, after, percent: (after[teamMode] / before[teamMode] - 1) * 100 }] : [];
}
function ranking(): Ranked[] {
  const all = tries.flatMap(rankedOf).sort((a, b) => a.after[teamMode] - b.after[teamMode]);
  const bestTeams = new Map(all.map((row) => [nameOf(row.who), row]));
  return (scope === "all" ? all : [...bestTeams.values()]).sort((a, b) => b.percent - a.percent);
}
function found({ team }: Ranked): boolean {
  const names = team.map(nameOf).join(" ").toLowerCase();
  return query.toLowerCase().split(" ").every((word) => names.includes(word));
}
function teamUrl(team: Team, { picks }: Build, cost: Cost, link?: Upgrade["link"]): string {
  const url = new URLSearchParams(params);
  url.set("tc", COST_CODE[cost]);
  if (link) url.set(...link);
  url.set("t", teamCode(team.map(({ loadout }, i) => {
    const { sequence, weapon, rank, highSubs } = picks[i]!, { id, name, ranks } = loadout.weapons[weapon]!;
    return { loadout, sequence, highSubs, weapon: { id, name, refinement: Number(ranks[rank]!.label.at(-1)) } };
  }), picks.some((pick) => pick.matrix)));
  return `./team#${url}`;
}
function labelOf({ loadout: { resonator, mode, weapons } }: Member, { weapon, rank, sequence }: Pick): string {
  const { tier, ranks } = weapons[weapon]!, marked = tier === Tier.Limited || (tier === Tier.FreeS6 && weapon === 0);
  const cost = `${sequence ? `S${sequence}` : ""}${marked ? ranks[rank]!.label.slice(-2) : ""}`;
  return [resonator.name, mode && `(${mode.name.split(" ").pop()!})`, cost].filter(Boolean).join(" ");
}
const memberHtml = (m: Member, pick: Pick, taker: boolean): string =>
  `<div class="c name res${taker ? " taker" : ""}" style="--mem:${HUES.get(m.loadout.resonator.id)!}">`
  + `${portrait(m.loadout.resonator.id, "icon")}<span class="res-label">${esc(labelOf(m, pick))}</span></div>`;
const rowHtml = (team: string, numbers: string): string => `<div class="sec">${team}${numbers}</div>`;
const buildHtml = (build: Build, url: string, label: string): string =>
  `<a class="c num gotodetail" href="${esc(url)}" `
  + `aria-label="${esc(label)}">${fmt(build[teamMode])}<span class="arrow">›</span></a>`;
function teamHtml({ team, who, before, after, percent }: Ranked): string {
  const cost = costBefore(insight), names = `${team.map(nameOf).join(", ")}, ${nameOf(who)}`;
  const upgraded = insight.kind === "cost" ? teamUrl(team, after, insight.after)
    : teamUrl(team, after, cost, insight.open(who).link);
  return `<div class="trow${percent < 0 ? " loss" : ""}">`
    + rowHtml(team.map((m, i) => memberHtml(m, after.picks[i]!, m === who)).join(""),
      buildHtml(before, teamUrl(team, before, cost), `${names} before: ${fmt(before[teamMode])}`)
      + buildHtml(after, upgraded, `${names} after: ${fmt(after[teamMode])}`)
      + `<div class="c num">${percent > 0 ? "+" : ""}${fmt(percent, 1, true)}%</div>`) + "</div>";
}
function drawRows(): void {
  byId("rows").innerHTML = ranking().filter(found).map(teamHtml).join("");
}
function draw(): void {
  const views = (label: string, tabs: Insight[]): string =>
    segment("view", label, tabs.map((tab) => [idOf(tab), tab.label]), idOf(insight));
  const unit = teamMode.toUpperCase();
  const boxes = `<div class="tcopt settings"><div class="tcopt-head"><span class="tcopt-name">SETTINGS</span></div>`
    + `<div class="setrows">`
    + setRow("Numbers", segment("mode", "DPR or DPS", [["dpr", "DPR"], ["dps", "DPS"]], teamMode))
    + setRow("Teams", segment("scope", "Teams", [["best", `Best per ${insight.subject}`], ["all", "All teams"]], scope))
    + setRow("Matrix Kits", segment("matrix", "Matrix Buffs", [["on", "Enabled"], ["off", "Disabled"]],
      params.has("mx") ? "on" : "off"))
    + (insight.costs.length > 1 ? costRow(costBefore(insight), insight.costs) : "")
    + `</div></div><div class="tcsearchrow"><div class="tcsearch"><input type="search" value="${esc(query)}" `
    + `placeholder="Find a resonator" aria-label="Find a resonator"></div></div>`;
  const heading = `<div class="insightviews">${views("Upgrade", UPGRADES)}`
    + `<span>Main DPS</span>${views("Main DPS sequence", MAIN_SEQUENCES)}`
    + `<span>Support</span>${views("Support sequence", SUPPORT_SEQUENCES)}</div>`;
  const head = rowHtml([1, 2, 3].map((slot) => `<div class="c">Slot ${slot}</div>`).join(""),
    ["Before", "After", "Gain"].map((title) => `<div class="c num">${title}</div>`).join(""));
  drawPage(app, boxes, heading, head, `<div id="rows"></div>`, [
    `<span class="readme-lead">Teams ranked by how much ${unit} an upgrade adds.</span>`,
    `${CLICK} Before or After to view that team's details.`,
    `Best per ${insight.subject} shows each one's highest ${unit} team after the upgrade.`, insight.note]);
  drawRows();
}
const focusKey = (el: Element): string | null =>
  el.ariaLabel ?? el.getAttribute("data-view") ?? el.textContent;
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
function load(): Promise<void> {
  tries = teams.flatMap((team) => takersOf(team).map((who) => ({ team, who })));
  setTeamMode(params.has("dps") ? "dps" : "dpr");
  keepingFocus(draw);
  return solveAll(tries.flatMap((tried) => jobsOf(insight, tried)), redraw);
}
app.addEventListener("input", ({ target }) => {
  if (!(target instanceof HTMLInputElement)) return;
  query = target.value.trim();
  drawRows();
});
app.addEventListener("change", ({ target }) => {
  if (!(target instanceof HTMLSelectElement)) return;
  carry({ tc: COST_CODE[target.value as Cost] });
  load().catch(showError);
});
app.addEventListener("click", ({ target }) => {
  const button = (target as Element).closest<HTMLElement>(".seg button:not(.on)");
  if (!button) return;
  const { view, mode, matrix } = button.dataset;
  insight = INSIGHTS.find((i) => idOf(i) === view) ?? insight;
  scope = button.dataset.scope ?? scope;
  if (mode) carry({ dps: mode === "dps" ? "true" : null });
  if (matrix) carry({ mx: matrix === "on" ? "true" : null });
  sessionStorage.setItem(TAB_KEY, idOf(insight));
  load().catch(showError);
});
carry({});
setTeamMode(params.has("dps") ? "dps" : "dpr");
wireThemeToggle();
wirePeebToggle(drawRows);
draw();
readCatalog().then(({ listed }) => {
  teams = listed;
  return load();
}).catch(showError);
