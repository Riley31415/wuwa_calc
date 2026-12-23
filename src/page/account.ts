import { Tier, filtersOf, readCatalog, solveAll, solvedOf } from "./state/rust.js";
import type { Cost, Job, Loadout, Member, Team, Weapon } from "./state/rust.js";
import { esc } from "./ui/dom.js";
import { showError } from "./ui/errors.js";
import { fmt } from "./ui/format.js";
import { HUES } from "./ui/hues.js";
import { segment, setRow } from "./ui/options.js";
import { drawPage } from "./ui/pageframe.js";
import { portrait, wirePeebToggle } from "./ui/portraits.js";
import { wireThemeToggle } from "./ui/theme.js";

interface Held { sequence: number; weapon: number; rank: number }
type Account = Map<string, Held>;
interface Option { weapon: Weapon; rank: number }
interface Card { resonator: Loadout["resonator"]; signature: Weapon | null; standard: Weapon; options: Option[];
  refined: Option[] }
interface Played extends Held { member: Member; rotations: number }
interface Plan { team: Team; dpr: number }
interface Item { name: string; label: string; detail: string; art: string; who: string; copies: number; held: Held }
interface Try { item: Item; team: Team; held: Account }
interface Advice { item: Item; plan: Plan; gain: number; rate: number }
const app = document.getElementById("app")!, STORE = "wuwa.account.v2", LISTED = 10, TEAMS_TRIED = 5;
const SEQUENCES = [0, 1, 2, 3, 4, 5, 6], RANKS = [0, 1, 2, 3, 4], GOALS = [2, 3, 6];
const CROWN = `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M3 7l5 4 4-7 4 7 5-4-2 11H5zM5 21h14"/></svg>`;
const ELEMENTS = { Glacio: 4, Fusion: 3, Electro: 2, Aero: 1, Spectro: 5, Havoc: 6 };
const PRESETS: [cost: Cost, sequence: number, signature: boolean][] = [["s6r1mdps", 6, false], ["s3r1mdps", 3, false],
  ["s2r1mdps", 2, false], ["s0r1", 0, true], ["s0r0", 0, false]];
const SETTINGS: [key: "matrix" | "size", label: string, halves: [string, string][]][] = [
  ["matrix", "Matrix Kits", [["on", "Enabled"], ["off", "Disabled"]]],
  ["size", "Teams", [["1", "1"], ["2", "2"], ["3", "3"]]],
];
const README = [
  `<span class="readme-lead">Click the resonators you own, then set each one's sequence and weapon.</span>`,
  "Your account starts with every 4-star, Rover and standard resonator.",
  "Your best lineup is your highest DPR teams that share no resonator.",
  "Pulls are ranked by the lineup DPR they add per copy. A new resonator counts at S0 on a standard weapon.",
];
const RESET = "Reset your account to every 4-star, Rover and standard resonator? This replaces everything you entered.";
const nameOf = ({ loadout }: Member): string => loadout.resonator.name;
const isLimited = ({ tier }: { tier: Tier }): boolean => tier === Tier.Limited;
const standardAt = ({ weapons }: Loadout): number => Math.max(0, weapons.findIndex((w) => !isLimited(w)));
const { loadouts, teams } = await readCatalog(), fielded = new Set(teams.flat().map(nameOf));
const cards = new Map<string, Card>();
for (const loadout of loadouts) {
  const { resonator, weapons } = loadout, top = weapons[0]!, standard = weapons[standardAt(loadout)]!;
  const signature = isLimited(top) ? top : null;
  const card = cards.get(resonator.name) ?? { resonator, signature, standard, options: [],
    refined: [signature, standard].flatMap((weapon) => (weapon ? RANKS.slice(1, weapon.ranks.length) : [])
      .map((rank) => ({ weapon: weapon!, rank }))) };
  card.options.push(...weapons.filter(({ id }) => !card.options.some(({ weapon }) => weapon.id === id))
    .map((weapon) => ({ weapon, rank: 0 })));
  cards.set(resonator.name, card);
}
const shown = [...cards].filter(([name]) => fielded.has(name)).sort(([a], [b]) => a.localeCompare(b));
const fresh = (standard: Weapon): Held => ({ sequence: 0, weapon: standard.id, rank: 0 });
const defaultAccount = (): Account => new Map([...cards].filter(([, { resonator }]) => !isLimited(resonator))
  .map(([name, card]) => [name, { ...fresh(card.standard), sequence: card.resonator.tier === Tier.FreeS6 ? 6 : 0 }]));
function readAccount(): Account {
  try {
    const saved = Object.entries(JSON.parse(localStorage.getItem(STORE)!) as Record<string, Held>);
    const valid = saved.every(([, { sequence, weapon, rank }]) =>
      SEQUENCES.includes(sequence) && Number.isInteger(weapon) && RANKS.includes(rank));
    return valid ? new Map(saved) : defaultAccount();
  } catch {
    return defaultAccount();
  }
}
let account = readAccount(), solving = false;
const removed: Account = new Map();
const chosen = { matrix: new URLSearchParams(location.hash.slice(1)).has("mx") ? "on" : "off", size: "2" };
const presetJob = (team: Team, cost: Cost): Job => ({ team, filters: filtersOf(team, cost, chosen.matrix === "on") });
function playedBy(member: Member, held: Account): Played[] {
  const own = held.get(nameOf(member)), { weapons, rotations } = member.loadout;
  if (!own || !rotations[own.sequence]) return [];
  const weapon = weapons.findIndex(({ id }) => id === own.weapon);
  const worn = weapon < 0 ? { weapon: standardAt(member.loadout), rank: 0 }
    : { weapon, rank: Math.min(own.rank, weapons[weapon]!.ranks.length - 1) };
  return [{ ...own, ...worn, member, rotations: rotations[own.sequence]! }];
}
// echoes, main stats and rotations come from the preset nearest to what the main DPS holds
function jobsFor(team: Team, held: Account): Job[] {
  const played = team.flatMap((member) => playedBy(member, held)), lead = played.find(({ member }) => member.main);
  if (!lead || played.length < team.length) return [];
  const signed = lead.weapon === 0 && isLimited(lead.member.loadout.weapons[0]!);
  const near = PRESETS.filter(([, sequence, signature]) => lead.sequence >= sequence && (signed || !signature));
  const [base] = [...near, ...PRESETS].flatMap(([cost]) => solvedOf(presetJob(team, cost)).slice(0, 1));
  return base ? [{ team, filters: { cost: "s0r0", matrix: [] }, picks: base.picks.map((pick, i) => {
    const { sequence, weapon, rank, rotations } = played[i]!;
    return { ...pick, sequence, weapon, rank, rotation: Math.min(pick.rotation, rotations - 1) };
  }) }] : [];
}
const plansFor = (team: Team, held: Account): Plan[] =>
  jobsFor(team, held).flatMap(solvedOf).map(({ dpr }) => ({ team, dpr }));
const ownPlans = (): Plan[] => teams.flatMap((team) => plansFor(team, account)).sort((a, b) => b.dpr - a.dpr);
const total = (plans: Plan[]): number => plans.reduce((sum, plan) => sum + plan.dpr, 0);
const apart = (a: Plan, b: Plan): boolean => !a.team.some((m) => b.team.some((other) => nameOf(other) === nameOf(m)));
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
function itemsFor({ resonator, signature, standard }: Card): Item[] {
  const { id, name } = resonator, own = account.get(name);
  const character = { name, detail: "", art: portrait(id, "acctart"), who: name };
  if (!own) return [{ ...character, label: `${name} S0`, copies: 1, held: fresh(standard) }];
  const next = SEQUENCES.filter((to) => to === own.sequence + 1 || (to > own.sequence && GOALS.includes(to)));
  const items = (isLimited(resonator) ? next : []).map((to): Item => ({ ...character, copies: to - own.sequence,
    label: `${name} S${own.sequence} → S${to}`, held: { ...own, sequence: to } }));
  if (!signature || [...account.values()].some(({ weapon }) => weapon === signature.id)) return items;
  return [...items, { name: signature.name, label: `${signature.name} R1`, detail: `for ${name}`, who: name, copies: 1,
    art: `<img class="acctart" src="./assets/weapons/${signature.id}.webp" alt="" loading="lazy">`,
    held: { ...own, weapon: signature.id, rank: 0 } }];
}
function triesFor(plans: Plan[]): Try[] {
  const best = plans.map(({ team }) => team);
  return [...cards.values()].flatMap(itemsFor).flatMap((item) => {
    const held = new Map([...account, [item.who, item.held]]), owned = account.has(item.who);
    const theirs = (owned ? best : teams).filter((team) => team.some((m) => nameOf(m) === item.who));
    return (owned ? theirs.slice(0, TEAMS_TRIED) : theirs).map((team) => ({ item, team, held }));
  });
}
function adviceFor(plans: Plan[], present: number): Advice[] {
  const worstFirst = triesFor(plans).flatMap(({ item, team, held }) => plansFor(team, held).map((plan) => {
    const gain = total([plan, ...lineupOf(plans.filter((other) => apart(plan, other)), +chosen.size - 1)]) - present;
    return { item, plan, gain, rate: gain / item.copies };
  })).filter(({ gain }) => gain > 0).sort((a, b) => a.rate - b.rate);
  return [...new Map(worstFirst.map((row) => [row.item.name, row])).values()].sort((a, b) => b.rate - a.rate);
}
const noneHtml = (text: string): string => `<p>${solving ? "Still solving..." : text}</p>`;
const teamHtml = ({ team }: Plan): string => `<span class="acctteam">${team.map((m) =>
  `<span>${portrait(m.loadout.resonator.id, "acctface")}${esc(nameOf(m))}</span>`).join(" / ")}</span>`;
const rowOf = (id: number, cells: string[]): string => `<div class="trow" role="row" style="--mem:${HUES.get(id)!}">`
  + `${cells.map((cell, i) => `<div class="c ${i ? "num" : "name"}" role="cell">${cell}</div>`).join("")}</div>`;
function adviceRow({ item, plan, gain, rate }: Advice, present: number): string {
  const pull = `<b>${esc(item.label)}</b><span>${esc(item.detail)}</span>${teamHtml(plan)}`;
  return rowOf(cards.get(item.who)!.resonator.id, [`${item.art}<span class="acctpull">${pull}</span>`,
    `+${fmt(gain)}${present ? `<small>+${fmt(gain / present * 100, 1)}%</small>` : ""}`,
    `${item.copies}<small>+${fmt(rate)} each</small>`]);
}
function section(title: string, all: Advice[], present: number): string {
  const rows = all.slice(0, LISTED).map((row) => adviceRow(row, present)).join("");
  const note = rows && `<small>Top ${Math.min(LISTED, all.length)} of ${all.length}, by DPR per copy</small>`;
  const heads = [title + note, "Lineup DPR", "Copies"].map((head, i) =>
    `<div class="c${i ? " num" : ""}" role="columnheader">${head}</div>`).join("");
  return `<div class="tgrid" role="table" aria-label="${title}"><div class="trow thead" role="row">${heads}</div>`
    + `${rows || noneHtml("Nothing adds DPR here.")}</div>`;
}
const byId = (id: string): HTMLElement => document.getElementById(id)!;
function drawAdvice(): void {
  const plans = ownPlans(), lineup = lineupOf(plans, Number(chosen.size)), present = total(lineup);
  const advice = adviceFor(plans, present), teamRows = lineup.map((plan) =>
    rowOf(plan.team.find((m) => m.main)!.loadout.resonator.id, [teamHtml(plan), fmt(plan.dpr)])).join("");
  byId("present").textContent = present ? `${fmt(present)} DPR` : "";
  byId("advice").innerHTML = `<div class="tgrid">${teamRows || noneHtml("You can't fill a whole team yet.")}</div>`
    + section("Characters to Pull", advice.filter(({ item }) => item.name === item.who), present)
    + section("Weapons for Resonators You Own", advice.filter(({ item }) => item.name !== item.who), present);
}
const selectHtml = (name: string, part: "sequence" | "weapon", options: string): string =>
  `<select data-name="${esc(name)}" data-part="${part}" aria-label="${esc(name)} ${part}">${options}</select>`;
const optionHtml = (value: string, text: string, on: boolean): string =>
  `<option value="${value}"${on ? " selected" : ""}>${esc(text)}</option>`;
function cardHtml(name: string, { resonator, standard, options, refined }: Card): string {
  const held = account.get(name), button = `<button type="button" data-own="${esc(name)}" aria-pressed="${!!held}">`
    + `${portrait(resonator.id, "acctart")}<span>${esc(name)}</span></button>`;
  if (!held) return button;
  const worn = options.some(({ weapon }) => weapon.id === held.weapon) ? held : fresh(standard);
  const weapons = (of: Option[]): string => of.map(({ weapon: { id, ranks }, rank }) =>
    optionHtml(`${id}:${rank}`, ranks[rank]!.label, id === worn.weapon && rank === worn.rank)).join("");
  return button + selectHtml(name, "sequence", SEQUENCES.map((s) => optionHtml(`${s}`, `S${s}`, s === held.sequence))
    .join("")) + selectHtml(name, "weapon", weapons(options)
    + (refined.length ? `<optgroup label="Refinements">${weapons(refined)}</optgroup>` : ""));
}
const entryHtml = (): string => Object.entries(ELEMENTS).map(([label, element]) => {
  const own = shown.filter(([, { resonator }]) => resonator.element === element).map(([name, card]) =>
    `<div class="acctcard" style="--mem:${HUES.get(card.resonator.id)!}">${cardHtml(name, card)}</div>`);
  return `<h3>${label}</h3><div class="acctcards">${own.join("")}</div>`;
}).join("");
const settingRows = (): string => SETTINGS.map(([key, label, halves]) =>
  setRow(label, segment(key, label, halves, chosen[key]))).join("");
const heading = (): string => `${CROWN}${chosen.matrix === "on" ? "Matrix Maxxer" : "Account DPS Maxxer"}`;
function fill(host: Element, html: string): void {
  const at = [...host.querySelectorAll("button, select")].indexOf(document.activeElement!);
  host.innerHTML = html;
  host.querySelectorAll<HTMLElement>("button, select")[at]?.focus({ preventScroll: true });
}
function drawTitle(): void {
  history.replaceState(null, "", chosen.matrix === "on" ? "#mx=true" : location.pathname);
  byId("teamCount").innerHTML = heading();
  document.title = `Phrololab - ${byId("teamCount").textContent}`;
}
async function solve(): Promise<void> {
  solving = true;
  await solveAll(teams.flatMap((team) => PRESETS.map(([cost]) => presetJob(team, cost))), () => undefined);
  await solveAll(teams.flatMap((team) => jobsFor(team, account)), () => undefined);
  await solveAll(triesFor(ownPlans()).flatMap(({ team, held }) => jobsFor(team, held)), drawAdvice);
  solving = false;
  drawAdvice();
}
function save(): void {
  localStorage.setItem(STORE, JSON.stringify(Object.fromEntries(account)));
  solve().catch(showError);
}
app.addEventListener("change", ({ target }) => {
  const { value, dataset: { name, part } } = target as HTMLSelectElement, held = account.get(name!)!;
  const [weapon = 0, rank = 0] = value.split(":").map(Number);
  account.set(name!, part === "sequence" ? { ...held, sequence: Number(value) } : { ...held, weapon, rank });
  save();
});
function toggle(name: string, card: Card, host: Element): void {
  const held = account.get(name);
  if (held) removed.set(name, held);
  if (!account.delete(name)) account.set(name, removed.get(name) ?? fresh(card.standard));
  fill(host, cardHtml(name, card));
  save();
}
app.addEventListener("click", ({ target }) => {
  const button = (target as Element).closest("button");
  if (!button) return;
  const { own = "", ...setting } = button.dataset, card = cards.get(own);
  if (card) toggle(own, card, button.parentElement!);
  else if (button.id !== "reset") {
    Object.assign(chosen, setting);
    fill(byId("settings"), settingRows());
    drawTitle();
    solve().catch(showError);
  } else if (confirm(RESET)) {
    account = defaultAccount();
    byId("entry").innerHTML = entryHtml();
    save();
  }
});
drawPage(app, `<div class="tcopt settings"><div class="tcopt-head"><span class="tcopt-name">SETTINGS</span></div>`
  + `<div class="setrows" id="settings">${settingRows()}</div></div>`, heading(),
`<div class="c">Your Account<button type="button" id="reset">Reset to default</button></div>`
  + `<div class="c">Your Best Lineup<span id="present" role="status"></span></div>`,
`<div id="entry">${entryHtml()}</div><div id="advice"></div>`, README);
wireThemeToggle();
wirePeebToggle(drawAdvice);
drawTitle();
solve().catch(showError);
drawAdvice();
