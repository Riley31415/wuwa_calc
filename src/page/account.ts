import { Rarity, Attribute } from "../engine/def/stats.js";
import { baseSequence } from "../engine/def/gear.js";
import type { Resonator } from "../engine/def/resonator.js";
import { TEAM_COSTS, bestKey, costBuild, defaultFilters, hasBuild, isSignature, weaponBase } from "../solve/solver.js";
import type { Filters, Member, TeamCost } from "../solve/solver.js";
import { TEAMS, MATRIX_RESONATORS, bestPicks, filters, teamWanted, weaponHue } from "./model.js";
import { fmt } from "./display.js";
import { applyHash, syncHash } from "./state/hash.js";
import { ensureBestPicks, overlayHide, redrawWaits } from "./state/loading.js";
import { cancelQueued } from "./state/pool.js";
import { loadSolves, saveSolves } from "./state/solvestore.js";
import { esc } from "./ui/dom.js";
import { showError } from "./ui/errors.js";
import { iconNamed, portraitNamed, wirePeebToggle } from "./ui/icons.js";
import { segment, setRow } from "./ui/options.js";
import { dprOf, drawPage } from "./ui/roster.js";
import { wireThemeToggle } from "./ui/theme.js";

type Levels = Map<string, number>;
interface Account { resonators: Levels; weapons: Levels }
interface Piece { name: string; hue: string; copies: number }
type Item = Piece & ({ kind: "resonator"; sequence: number } | { kind: "weapon"; rank: number });
interface Plan { teamKey: string; members: Member[]; missing: Item[]; dpr: number }
interface Advice { item: Item; plan: Plan; gain: number; copies: number }
interface Card { resonator: Resonator; signature: string | null }

const app = document.getElementById("app")!;
const STORE = "wuwa.account.v1";
const LISTED = 20, SOLVE_DELAY = 500;
const CROWN = `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M3 7l4.5 4L12 4l4.5 7L21 7l-2 11H5zM5 21h14"/></svg>`;
const ELEMENTS = [[Attribute.Aero, "Aero"], [Attribute.Electro, "Electro"], [Attribute.Fusion, "Fusion"],
  [Attribute.Glacio, "Glacio"], [Attribute.Havoc, "Havoc"], [Attribute.Spectro, "Spectro"]] as const;

const teams = Object.entries(TEAMS).filter(([key, members]) => teamWanted(key, members));
const cards = new Map(Object.values(TEAMS).flat().filter((m) => m.loadout.resonator.tier !== Rarity.FreeS6)
  .map(({ name, loadout }): [string, Card] => [name, { resonator: loadout.resonator,
    signature: isSignature(loadout, 0) ? weaponBase(loadout.weapons[0]!) : null }]));
const signatures = new Set([...cards.values()].flatMap((card) => card.signature ?? []));

function readLevels(value: unknown, known: { has(name: string): boolean }, min: number, max: number): Levels {
  if (typeof value !== "object" || value === null) return new Map();
  return new Map(Object.entries(value).filter((entry: [string, unknown]): entry is [string, number] =>
    known.has(entry[0]) && typeof entry[1] === "number" && Number.isInteger(entry[1])
    && entry[1] >= min && entry[1] <= max));
}
function readAccount(text: string): Account {
  let saved: unknown;
  try {
    saved = JSON.parse(text);
  } catch {
    saved = null;
  }
  const { resonators, weapons } = { resonators: null, weapons: null, ...(typeof saved === "object" ? saved : null) };
  return { resonators: readLevels(resonators, cards, 0, 6), weapons: readLevels(weapons, signatures, 1, 5) };
}
const account = readAccount(localStorage.getItem(STORE) ?? "{}");
let size = 2;

const isMissing = ({ name }: Member): boolean => cards.has(name) && !account.resonators.has(name);
const reachable = (): [string, Member[]][] => (account.resonators.size
  ? teams.filter(([, members]) => members.filter(isMissing).length <= 1) : []);
const filtersAt = (cost: TeamCost): Filters => ({ ...defaultFilters(), cost, matrix: filters.matrix });

function missingOf(m: Member, cost: TeamCost): Item[] {
  const { sequence, weapon, refine } = costBuild(m, cost, m.mainDps)!, items: Item[] = [];
  const wielded = m.loadout.refinements[weapon]![refine]!, base = weaponBase(wielded), rank = wielded.refinement;
  const ownedSequence = cards.has(m.name) ? account.resonators.get(m.name) ?? -1 : sequence;
  const ownedRank = wielded.tier === Rarity.Limited ? account.weapons.get(base) ?? 0 : rank;
  if (sequence > ownedSequence) items.push({ kind: "resonator", name: m.name, hue: m.color, sequence,
    copies: sequence - ownedSequence });
  if (rank > ownedRank) items.push({ kind: "weapon", name: base, hue: weaponHue(wielded), rank,
    copies: rank - ownedRank });
  return items;
}

function solvedPlans(): Plan[] {
  const inPlay = reachable();
  return TEAM_COSTS.map(filtersAt).flatMap((f) => inPlay.flatMap(([teamKey, members]) => {
    const score = members.every((m) => hasBuild(m, f)) && bestPicks.get(bestKey(teamKey, members, f))?.scores[0];
    return score ? [{ teamKey, members, missing: members.flatMap((m) => missingOf(m, f.cost)),
      dpr: dprOf(score.sectionTotals) }] : [];
  })).sort((a, b) => b.dpr - a.dpr);
}

const total = (plans: Plan[]): number => plans.reduce((sum, plan) => sum + plan.dpr, 0);
const apart = (a: Plan, b: Plan): boolean => !a.members.some((m) => b.members.some((other) => other.name === m.name));

// `plans` run from the highest DPR down, so the search stops once the best cannot be beaten
function lineupOf(plans: Plan[], count: number): Plan[] {
  let best: Plan[] = [];
  for (const [at, plan] of plans.entries()) {
    if (plan.dpr * count <= total(best)) break;
    const lineup = [plan, ...lineupOf(plans.slice(at + 1).filter((other) => apart(plan, other)), count - 1)];
    if (total(lineup) > total(best)) best = lineup;
  }
  return best;
}

function adviceFor(plans: Plan[], met: Plan[], present: number): Advice[] {
  const ranked = plans.filter((plan) => plan.missing.length).map((plan) => ({
    plan, copies: plan.missing.reduce((sum, item) => sum + item.copies, 0),
    gain: total([plan, ...lineupOf(met.filter((other) => apart(plan, other)), size - 1)]) - present,
  })).filter(({ gain }) => gain > 0).sort((a, b) => b.gain / b.copies - a.gain / a.copies);
  const best = new Map<string, Advice>();
  for (const bundle of ranked) for (const item of bundle.plan.missing) {
    if (!best.has(labelOf(item))) best.set(labelOf(item), { item, ...bundle });
  }
  return [...best.values()];
}

function labelOf(item: Item): string {
  switch (item.kind) {
    case "resonator": return `${item.name} S${item.sequence}`;
    case "weapon": return `${item.name} R${item.rank}`;
  }
}
const artOf = (item: Item): string => (item.kind === "resonator" ? portraitNamed : iconNamed)(item.name, "acctart");

function teamArt({ members }: Plan): string {
  const names = esc(members.map((m) => m.name).join(" / "));
  return `<span class="acctteam" role="img" aria-label="${names}" title="${names}">`
    + `${members.map((m) => portraitNamed(m.name, "acctart", m.loadout.useAltIcon)).join("")}</span>`;
}
const rowOf = (hue: string, cells: [string, string, string, string]): string =>
  `<div class="trow" style="--mem:${hue}"><div class="c name">${cells[0]}</div><div class="c num">${cells[1]}</div>`
  + `<div class="c num">${cells[2]}</div><div class="c">${cells[3]}</div></div>`;

function section(heads: [string, string, string, string], rows: string[], empty: string): string {
  return `<div class="trow thead">${heads.map((head, i) => `<div class="c${i % 3 ? " num" : ""}">${head}</div>`)
    .join("")}</div>${rows.join("") || `<div class="trow"><div class="c acctwide">${empty}</div></div>`}`;
}

function resultsHtml(): string {
  if (!account.resonators.size) return `<div class="trow"><div class="c acctwide">`
    + `Click the resonators you own above to see which pulls add the most DPR.</div></div>`;
  const plans = solvedPlans();
  const met = [...new Map(plans.filter((plan) => !plan.missing.length).reverse()
    .map((plan) => [plan.teamKey, plan])).values()].sort((a, b) => b.dpr - a.dpr);
  const lineup = lineupOf(met, size), present = total(lineup), advice = adviceFor(plans, met, present);
  const adviceRow = ({ item, plan, gain, copies }: Advice): string => {
    const others = plan.missing.filter((other) => other !== item).map(labelOf).join(", ");
    return rowOf(item.hue, [`${artOf(item)}<span>${esc(labelOf(item))}`
      + `${others && `<small>with ${esc(others)}</small>`}</span>`,
    `+${fmt(gain)}${present ? `<small>+${fmt(gain / present * 100, 1)}%</small>` : ""}`, `${copies}`, teamArt(plan)]);
  };
  const listOf = (title: string, kind: Item["kind"]): string => section([title, "Gain", "Copies", "For"],
    advice.filter(({ item }) => item.kind === kind).slice(0, LISTED).map(adviceRow), "Nothing solved adds DPR yet.");
  return section(["Current Lineup", "DPR", "", "Team"], lineup.map((plan) => rowOf(
    plan.members.find((m) => m.mainDps)!.color,
    [`<span>${esc(plan.members.map((m) => m.name).join(" / "))}</span>`, fmt(plan.dpr), "", teamArt(plan)])),
  "No full team yet.") + listOf("Characters", "resonator") + listOf("Weapons", "weapon");
}

function levelSelect(id: string, label: string, options: string[], at: number): string {
  return `<select id="${esc(id)}" aria-label="${esc(label)}">${options.map((text, i) =>
    `<option value="${i}"${i === at ? " selected" : ""}>${text}</option>`).join("")}</select>`;
}
function cardHtml([name, { resonator, signature }]: [string, Card]): string {
  const sequence = account.resonators.get(name);
  const levels = sequence === undefined ? "" : `<span class="acctlevels">`
    + levelSelect(`sequence:${name}`, `${name} sequence`, ["S0", "S1", "S2", "S3", "S4", "S5", "S6"], sequence)
    + (signature === null ? "" : levelSelect(`weapon:${signature}:${name}`, `${name} signature, ${signature}`,
      ["–", "R1", "R2", "R3", "R4", "R5"], account.weapons.get(signature) ?? 0)) + `</span>`;
  return `<div class="acctcard" style="--mem:${resonator.color}"><button type="button" class="tcard-art" `
    + `id="own:${esc(name)}" data-own="${esc(name)}" aria-pressed="${sequence !== undefined}" title="${esc(name)}" `
    + `aria-label="Own ${esc(name)}">${portraitNamed(name, "tcard-img")}</button>${levels}</div>`;
}

function draw(): void {
  const focused = document.activeElement?.id, matrix = filters.matrix.length > 0;
  const title = matrix ? "Matrix Maxxer" : "Account DPS Maxxer";
  document.title = `Phrololab - ${title}`;
  const settings = `<div class="tcopt settings"><div class="tcopt-head"><span class="tcopt-name">SETTINGS</span></div>`
    + `<div class="setrows">${setRow("Matrix Kits", segment("matrix", "Matrix Buffs",
      [["on", "Enabled"], ["off", "Disabled"]], matrix ? "on" : "off"))}${setRow("Teams", segment("size",
      "Teams in the lineup", [["1", "1"], ["2", "2"], ["3", "3"]], String(size)))}</div></div>`;
  const groups = ELEMENTS.map(([element, label]) => `<h3>${label}</h3><div class="acctcards">${[...cards]
    .filter(([, { resonator }]) => resonator.element === element).map(cardHtml).join("")}</div>`).join("");
  drawPage(app, settings, `${CROWN}${title}`, `<div class="c acctwide">Your Account</div>`,
    `<div class="trow"><div class="c acctwide">${groups}</div></div><div id="advice">${resultsHtml()}</div>`, [
      `<span class="readme-lead">Click what you own, then set sequences and signature ranks.</span>`,
      "Your lineup is your best teams that share no resonator.",
      "Pulls are ranked by the lineup DPR they add per copy, counting everything the team still needs.",
      "4-stars, Rover and standard weapons count as owned.",
    ]);
  if (focused) document.getElementById(focused)?.focus({ preventScroll: true });
}

let generation = 0, waiting = 0;
async function load(): Promise<void> {
  const gen = ++generation, stale = (): boolean => gen !== generation;
  const drawAdvice = (): void => { document.getElementById("advice")!.innerHTML = resultsHtml(); };
  const filling = setInterval(() => { if (!stale() && !redrawWaits()) drawAdvice(); }, SOLVE_DELAY);
  try {
    const inPlay = reachable();
    await ensureBestPicks(TEAM_COSTS.map((cost) => [inPlay, filtersAt(cost)]), stale);
  } finally {
    clearInterval(filling);
  }
  if (stale()) return;
  saveSolves();
  drawAdvice();
  overlayHide();
}
function changed(): void {
  generation++;
  cancelQueued();
  draw();
  clearTimeout(waiting);
  waiting = setTimeout(() => { load().catch(showError); }, SOLVE_DELAY);
}
function setLevel(levels: Levels, name: string, level: number | null): void {
  if (level === null) levels.delete(name);
  else levels.set(name, level);
  localStorage.setItem(STORE, JSON.stringify({ resonators: Object.fromEntries(account.resonators),
    weapons: Object.fromEntries(account.weapons) }));
  changed();
}

app.addEventListener("change", ({ target }) => {
  if (!(target instanceof HTMLSelectElement)) return;
  const [kind, name] = target.id.split(":"), level = Number(target.value);
  if (kind === "sequence") setLevel(account.resonators, name!, level);
  else setLevel(account.weapons, name!, level || null);
});
app.addEventListener("click", ({ target }) => {
  const { own, size: count, matrix } = (target as Element).closest("button")?.dataset ?? {};
  if (own) setLevel(account.resonators, own, account.resonators.has(own) ? null
    : baseSequence(cards.get(own)!.resonator));
  if (count) {
    size = Number(count);
    draw();
  }
  if (matrix) {
    filters.matrix = matrix === "on" ? [...MATRIX_RESONATORS] : [];
    syncHash(null);
    changed();
  }
});

async function boot(): Promise<void> {
  applyHash();
  syncHash(null);
  addEventListener("hashchange", () => location.reload());
  wireThemeToggle();
  wirePeebToggle(draw);
  await loadSolves();
  draw();
  await load();
}
boot().catch(showError);
