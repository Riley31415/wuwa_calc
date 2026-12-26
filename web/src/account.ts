import { carry, params } from "./state/carried.js";
import { TWO_VIGOR, lineupOf } from "./state/lineup.js";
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
interface Plan { team: Team; names: string[]; dps: number }
interface Item { name: string; label: string; detail: string; art: string; who: string; copies: number; held: Held }
interface Advice { item: Item; played: Plan[]; gain: number; rate: number }
const app = document.getElementById("app")!, STORE = "wuwa.account.v2", LISTED = 10;
const SEQUENCES = [0, 1, 2, 3, 4, 5, 6], RANKS = [0, 1, 2, 3, 4], GOALS = [2, 3, 6];
const ELEMENTS = { Glacio: 4, Fusion: 3, Electro: 2, Aero: 1, Spectro: 5, Havoc: 6 };
const PRESETS: [cost: Cost, sequence: number, signature: boolean][] = [["s6r1mdps", 6, false], ["s3r1mdps", 3, false],
  ["s2r1mdps", 2, false], ["s0r1", 0, true], ["s0r0", 0, false]];
const README = [
  `<span class="readme-lead">Click the resonators you own, then set each one's sequence and weapon.</span>`,
  "Your account starts with every 4-star, Rover and standard resonator.",
  "Your best lineup is the set of teams that gets the highest total DPS out of your whole account.",
  "Each team costs its resonators 1 Vigor, as in Endstate Matrix. "
    + `${[...TWO_VIGOR].join(", ")} have 2, everyone else has 1. Rover's forms share theirs.`,
  "Pulls are ranked by the lineup DPS they add per copy. A new resonator counts at S0 on a standard weapon.",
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
let account = readAccount(), latest = 0;
const removed: Account = new Map();
const presetJob = (team: Team, cost: Cost): Job => ({ team, filters: filtersOf(team, cost, params.has("mx")) });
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
  jobsFor(team, held).flatMap(solvedOf).map(({ dps }) => ({ team, names: team.map(nameOf), dps }));
const ownPlans = (): Plan[] => teams.flatMap((team) => plansFor(team, account));
const total = (plans: Plan[]): number => plans.reduce((sum, plan) => sum + plan.dps, 0);
function itemsFor({ resonator, signature, standard }: Card): Item[] {
  const { id, name } = resonator, own = account.get(name);
  const character = { name, detail: "", art: portrait(id, "acctart"), who: name };
  if (!own) return [{ ...character, label: `${name} S0`, copies: 1, held: fresh(standard) }];
  const next = SEQUENCES.filter((to) => to === own.sequence + 1 || (to > own.sequence && GOALS.includes(to)));
  const items = (isLimited(resonator) ? next : []).map((to): Item => ({ ...character, copies: to - own.sequence,
    label: `${name} S${own.sequence} → S${to}`, held: { ...own, sequence: to } }));
  if (!signature || [...account.values()].some(({ weapon }) => weapon === signature.id)) return items;
  return [...items, { name: signature.name, label: `${signature.name} R1`, detail: `for ${name}`, who: name, copies: 1,
    art: `<img class="acctart" src="./assets/webp/weapons/${signature.id}.webp" alt="" loading="lazy">`,
    held: { ...own, weapon: signature.id, rank: 0 } }];
}
const heldWith = ({ who, held }: Item): Account => new Map([...account, [who, held]]);
const teamsOf = ({ who }: Item): Team[] => teams.filter((team) => team.some((m) => nameOf(m) === who));
function adviceOn(item: Item, plans: Plan[], present: number): Advice[] {
  const gained = teamsOf(item).flatMap((team) => plansFor(team, heldWith(item)));
  const lineup = lineupOf([...plans.filter(({ names }) => !names.includes(item.who)), ...gained], present);
  const gain = total(lineup) - present, played = lineup.filter(({ names }) => names.includes(item.who));
  return gain > 0 ? [{ item, played, gain, rate: gain / item.copies }] : [];
}
const noneHtml = (text: string): string => `<p>${text}</p>`;
const teamHtml = ({ team }: Plan): string => `<span class="acctteam">${team.map((m) =>
  `<span>${portrait(m.loadout.resonator.id, "acctface")}${esc(nameOf(m))}</span>`).join(" / ")}</span>`;
const rowOf = (id: number, cells: string[]): string => `<div class="trow" role="row" style="--mem:${HUES.get(id)!}">`
  + `${cells.map((cell, i) => `<div class="c ${i ? "num" : "name"}" role="cell">${cell}</div>`).join("")}</div>`;
function adviceRow({ item, played, gain, rate }: Advice, present: number): string {
  const pull = `<b>${esc(item.label)}</b><span>${esc(item.detail)}</span>${played.map(teamHtml).join("")}`;
  return rowOf(cards.get(item.who)!.resonator.id, [`${item.art}<span class="acctpull">${pull}</span>`,
    `+${fmt(gain)}${present ? `<small>+${fmt(gain / present * 100, 1)}%</small>` : ""}`,
    `${item.copies}<small>+${fmt(rate)} each</small>`]);
}
const tableHtml = (heads: string[], body: string): string => `<div class="tcwrap"><div class="tgrid" role="table">`
  + `<div class="trow thead" role="row">${heads.map((head, i) =>
    `<div class="c${i ? " num" : ""}" role="columnheader">${head}</div>`).join("")}</div>${body}</div></div>`;
function pullsHtml(title: string, all: Advice[] | null, present: number): string {
  const rows = all?.slice(0, LISTED).map((row) => adviceRow(row, present)).join("");
  const note = rows && `<small>Top ${Math.min(LISTED, all!.length)} of ${all!.length}, by DPS per copy</small>`;
  return tableHtml([title + (note ?? ""), "Lineup DPS", "Copies"],
    rows || noneHtml(all ? "Nothing adds DPS here." : "Still solving..."));
}
const byId = (id: string): HTMLElement => document.getElementById(id)!;
let lineup: Plan[] = [], advice: Advice[] | null = null;
function drawAdvice(): void {
  const present = total(lineup), pulls = (character: boolean): Advice[] | null =>
    advice && advice.filter(({ item }) => (item.name === item.who) === character);
  const teamRows = lineup.map((plan) =>
    rowOf(plan.team.find((m) => m.main)!.loadout.resonator.id, [teamHtml(plan), fmt(plan.dps)])).join("");
  byId("advice").innerHTML = tableHtml(["Your Best Lineup", present ? `${fmt(present)} DPS` : ""],
    teamRows || noneHtml(advice ? "You can't fill a whole team yet." : "Still solving..."))
    + pullsHtml("Characters to Pull", pulls(true), present)
    + pullsHtml("Weapons for Resonators You Own", pulls(false), present);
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
const settingRows = (): string => setRow("Matrix Kits",
  segment("mx", "Matrix Kits", [["true", "Enabled"], ["", "Disabled"]], params.get("mx") ?? ""));
function fill(host: Element, html: string): void {
  const at = [...host.querySelectorAll("button, select")].indexOf(document.activeElement!);
  host.innerHTML = html;
  host.querySelectorAll<HTMLElement>("button, select")[at]?.focus({ preventScroll: true });
}
function drawTitle(): void {
  document.title = `Phrololab - ${params.has("mx") ? "Matrix Maxxer" : "Account DPS Maxxer"}`;
}
async function solve(): Promise<void> {
  const run = ++latest;
  advice = null;
  await solveAll(teams.flatMap((team) => PRESETS.map(([cost]) => presetJob(team, cost))), () => undefined);
  await solveAll(teams.flatMap((team) => jobsFor(team, account)), () => undefined);
  const plans = ownPlans(), items = [...cards.values()].flatMap(itemsFor), found: Advice[] = [];
  lineup = lineupOf(plans).sort((a, b) => b.dps - a.dps);
  drawAdvice();
  await solveAll(items.flatMap((item) => teamsOf(item).flatMap((team) => jobsFor(team, heldWith(item)))),
    () => undefined);
  for (const item of items) {
    found.push(...adviceOn(item, plans, total(lineup)));
    await new Promise((resume) => { setTimeout(resume); });
    if (run !== latest) return;
  }
  const worstFirst = found.sort((a, b) => a.rate - b.rate);
  advice = [...new Map(worstFirst.map((row) => [row.item.name, row])).values()].sort((a, b) => b.rate - a.rate);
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
    carry(setting);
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
  + `<div class="setrows" id="settings">${settingRows()}</div></div>`, "", "<div></div><div></div>",
`<div id="account">${tableHtml([`Your Account<button type="button" id="reset">Reset to default</button>`],
  `<div id="entry">${entryHtml()}</div>`)}</div><div id="advice"></div>`, README);
wireThemeToggle();
wirePeebToggle(drawAdvice);
carry({});
drawTitle();
solve().catch(showError);
drawAdvice();
