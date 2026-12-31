import { portraitNamed } from "./ui/icons.js";
import { wirePeebToggle } from "./ui/portraits.js";
import { wireThemeToggle } from "./ui/theme.js";
import { fmt } from "./ui/format.js";
import { defaultFilters, hasBuild, bestKey } from "./game/picks.js";
import type { Filters, TeamCost } from "./game/picks.js";
import { TEAMS, RESONATOR_HUE, FALLBACK_HUE, bestPicks, filters, MATRIX_RESONATORS, weaponPart, memberTag, roleOf } from "./model.js";
import { applyHash, syncHash, pageUrl, resonatorUrl } from "./state/hash.js";
import { loadSolves, saveSolves } from "./state/solvestore.js";
import { settingsBox, teamMode, setTeamMode } from "./ui/options.js";
import { paint } from "./state/pool.js";
import { overlay, overlayHide, ensureBestPicks, redrawWaits } from "./state/loading.js";
import { showError } from "./ui/errors.js";
import { dprOf, buildOf, clearBuilds } from "./ui/roster.js";
import { drawPage } from "./ui/pageframe.js";
import { esc } from "./ui/dom.js";
import { lift } from "./ui/layer.js";
import { rect, zoom } from "./ui/dom.js";

const app = document.getElementById("app")!;

interface Entry { name: string; figure: number; teamKey: string }
const CUT_STEP = { dpr: 100_000, dps: 4_000 };
const BLOCKS = ["Main DPS", "Sub DPS", "Support"] as const;
const TIERS = [
  { name: "T0", color: "var(--error)" },
  { name: "T1", color: "var(--notice)" },
  { name: "T2", color: "var(--energy)" },
  { name: "T3", color: "var(--good)" },
  { name: "T4", color: "var(--link)" },
];
let cuts: number[] = [];
const tierOf = (figure: number): number => {
  const at = cuts.findIndex((from) => figure >= from);
  return at < 0 ? TIERS.length - 1 : at;
};

const short = (n: number): string => (n >= 1e6 ? `${(n / 1e6).toFixed(1)}m` : `${Math.round(n / 1e3)}k`);
const cutText = (tier: number): string => {
  const from = cuts[tier], above = cuts[tier - 1];
  return from !== undefined ? `${short(from)}+` : above !== undefined ? `<${short(above)}` : "";
};

// Picks the cuts that leave each tier closest to an even share of every block, by dynamic
// programming. Blocks are weighted by size, so the few Supports don't dominate
function cutsOf(entries: Entry[][]): number[] {
  const cutsNeeded = TIERS.length - 1, step = CUT_STEP[teamMode];
  const lists = entries.map((b) => b.map((e) => e.figure)).filter((d) => d.length);
  const all = lists.flat();
  if (all.length < 2) return [];
  const top = Math.floor(Math.max(...all) / step), bottom = Math.ceil(Math.min(...all) / step);
  const grid: number[] = [];
  for (let k = top; k >= bottom; k--) grid.push(k * step);
  if (grid.length < cutsNeeded) return grid;
  const above = grid.map((cut) => lists.map((d) => d.filter((x) => x >= cut).length));
  const sizes = lists.map((d) => d.length);
  const miss = (a: number, b: number): number => lists.reduce((sum, _, i) => {
    const count = (b < grid.length ? above[b]![i]! : sizes[i]!) - (a < 0 ? 0 : above[a]![i]!);
    return sum + sizes[i]! / all.length * (count / sizes[i]! - 1 / TIERS.length) ** 2;
  }, 0);
  // best[t][j]: least miss with tier t ending at cut j; from[t][j]: the cut before it
  const best = Array.from({ length: cutsNeeded }, () => new Array<number>(grid.length).fill(Infinity));
  const from = Array.from({ length: cutsNeeded }, () => new Array<number>(grid.length).fill(-1));
  for (let j = 0; j < grid.length; j++) best[0]![j] = miss(-1, j);
  for (let t = 1; t < cutsNeeded; t++) {
    for (let j = t; j < grid.length; j++) {
      for (let i = t - 1; i < j; i++) {
        const v = best[t - 1]![i]! + miss(i, j);
        if (v < best[t]![j]!) {
          best[t]![j] = v;
          from[t]![j] = i;
        }
      }
    }
  }
  let end = -1, least = Infinity;
  for (let j = cutsNeeded - 1; j < grid.length; j++) {
    const v = best[cutsNeeded - 1]![j]! + miss(j, grid.length);
    if (v < least) {
      least = v;
      end = j;
    }
  }
  const out: number[] = [];
  for (let t = cutsNeeded - 1, j = end; t >= 0; j = from[t]![j]!, t--) out.unshift(grid[j]!);
  return out;
}
let blocks: Entry[][] = [];

const tierFilters = (): Filters => ({ ...defaultFilters(), cost: filters.cost, matrix: [...filters.matrix] });
const plainFilters = (): Filters => ({ ...defaultFilters(), cost: filters.cost });

function blocksOf(f: Filters): Entry[][] {
  const best = BLOCKS.map(() => new Map<string, Entry>());
  for (const [teamKey, members] of Object.entries(TEAMS)) {
    if (!members.every((m) => hasBuild(m, f))) continue;
    const score = bestPicks.get(bestKey(teamKey, members, f))?.scores[0];
    if (!score) continue;
    const figure = teamMode === "dpr" ? dprOf(score.sectionTotals) : Math.floor(score.dps);
    for (const m of members) {
      const block = best[{ mdps: 0, subdps: 1, support: 2 }[roleOf(m)]]!;
      if ((block.get(m.name)?.figure ?? -1) < figure) block.set(m.name, { name: m.name, figure, teamKey });
    }
  }
  return best.map((block) => [...block.values()].sort((a, b) => b.figure - a.figure
    || a.name.localeCompare(b.name)));
}

function compute(): void {
  cuts = cutsOf(blocksOf(plainFilters()));
  blocks = blocksOf(tierFilters());
}

function costOf(teamKey: string, name: string): string {
  const row = buildOf(teamKey, tierFilters());
  const at = row ? row.members.findIndex((m) => m.name === name) : -1;
  if (!row || at < 0) return "";
  const combo = row.combo[at]!, part = weaponPart(row.members[at]!, combo.weapon);
  return ((combo.sequence ? `S${combo.sequence}` : "") + (/^R\d$/.test(part) ? part : "")) || "S0";
}

function tagOf(teamKey: string, name: string): string {
  const row = buildOf(teamKey, tierFilters());
  const at = row ? row.members.findIndex((m) => m.name === name) : -1;
  return row && at >= 0 ? memberTag(row.members[at]!, row.combo[at]!) : name;
}

function artOf(teamKey: string, name: string, cls: string): string {
  const hue = RESONATOR_HUE.get(name) ?? FALLBACK_HUE;
  const cost = costOf(teamKey, name);
  const alt = TEAMS[teamKey]!.find((m) => m.name === name)?.loadout.useAltIcon;
  return `<span class="${cls}" style="--mem:${hue}">${portraitNamed(name, "tcard-img", alt)}`
    + `${cost ? `<span class="tcard-cost">${esc(cost)}</span>` : ""}</span>`;
}

let drawn = false;
function render(done = false): void {
  if (!drawn && !blocks.some((b) => b.length) && !done) return;
  drawn = true;
  closeTeam();
  const matrixOn = filters.matrix.length > 0;
  const card = (e: Entry): string => {
    const mx = matrixOn && MATRIX_RESONATORS.has(e.name) ? `<span class="tcard-up" title="Matrix Buff">▲</span>` : "";
    return `<div class="tcard" data-team="${esc(e.teamKey)}">`
      + `<a href="${esc(resonatorUrl(tagOf(e.teamKey, e.name)))}" aria-label="${esc(e.name)}">`
      + `${artOf(e.teamKey, e.name, "tcard-art")}</a>`
      + `<a class="tcard-dpr gotodetail" href="${esc(pageUrl(buildOf(e.teamKey, tierFilters())?.key ?? null))}" `
      + `aria-label="${esc(e.name)}'s best team: ${fmt(e.figure)}">${fmt(e.figure)}${mx}`
      + `<span class="arrow">›</span></a></div>`;
  };
  const shown = TIERS.map((tier, t) => ({ tier, cut: cutText(t),
    inTier: BLOCKS.map((_, i) => (blocks[i] ?? []).filter((e) => tierOf(e.figure) === t)) }))
    .filter(({ inTier }) => inTier.some((b) => b.length));
  const body = shown.map(({ tier, cut, inTier }, row) => {
    const band = row > 0 ? " bandstart" : "";
    return `<div class="trow"><div class="c tier${band}" style="--tier:${tier.color}">${tier.name}`
      + `<span class="tiercut">${esc(cut)}</span></div>`
      + inTier.map((b) =>
        `<div class="c tiergap${band}"></div><div class="c tiercards${band}">${b.map(card).join("")}</div>`).join("")
      + `</div>`;
  }).join("");
  const head = `<div class="c"></div>` + BLOCKS.map((title) =>
    `<div class="c tiergap"></div><div class="c tierhead">${title}</div>`).join("");
  const boxes = settingsBox({ cost: filters.cost, mode: true, matrix: filters.matrix.length > 0 });
  const figure = teamMode.toUpperCase();
  drawPage(app, boxes, "", head, body, [
    `<span class="readme-lead">This Tier List automatically ranks each character based on their best team's `
      + `${figure}.</span>`,
    `Tier cutoffs are auto generated multiples of ${fmt(CUT_STEP[teamMode])} ${figure} that roughly equalize the `
      + `number of resonators in each tier.`,
    "Hover a resonator to see the best team used for placement.",
    "Click a resonator to see their teams in that role, or their number to view that best team's details.",
  ]);
}

let teamPop: HTMLElement | null = null, teamHome: Element | null = null;
function closeTeam(): void {
  teamPop?.remove();
  teamPop = teamHome = null;
}
app.addEventListener("pointermove", (e) => {
  const home = (e.target as Element).closest<HTMLElement>(".tcard[data-team]");
  if (!home || !overlay.hidden) {
    closeTeam();
    return;
  }
  if (home !== teamHome) {
    closeTeam();
    const teamKey = home.dataset.team!;
    teamPop = document.createElement("div");
    teamPop.className = "pop tteam";
    teamPop.innerHTML = TEAMS[teamKey]!.map((m) => artOf(teamKey, m.name, "tcard-art")).join("");
    lift(teamPop);
    teamHome = home;
  }
  const z = zoom(), x = e.clientX / z, y = e.clientY / z, p = rect(teamPop!), EDGE = 6;
  const right = x + p.width <= innerWidth / z - EDGE, up = y - p.height >= EDGE;
  teamPop!.style.left = `${Math.max(EDGE, right ? x : x - p.width)}px`;
  teamPop!.style.top = `${up ? y - p.height : y}px`;
});
app.addEventListener("pointerout", (e) => {
  if (teamHome && !teamHome.contains(e.relatedTarget as Node | null)) closeTeam();
});

app.addEventListener("change", (e) => {
  const el = e.target as HTMLSelectElement;
  if (el.id !== "cost") return;
  filters.cost = el.value as TeamCost;
  syncHash(null);
  clearBuilds();
  load().catch(showError);
});
app.addEventListener("click", (e) => {
  const half = (e.target as Element).closest<HTMLElement>(".seg button");
  const { mode, matrix } = half?.dataset ?? {};
  if (mode === "dpr" || mode === "dps") {
    if (mode === teamMode) return;
    setTeamMode(mode);
    syncHash(null);
    compute();
    render();
    return;
  }
  if (!matrix || (matrix === "on") === filters.matrix.length > 0) return;
  filters.matrix = matrix === "on" ? [...MATRIX_RESONATORS] : [];
  syncHash(null);
  clearBuilds();
  load().catch(showError);
});

let generation = 0;

async function load(): Promise<void> {
  const gen = ++generation;
  const filling = setInterval(() => {
    if (gen !== generation || redrawWaits()) return;
    compute();
    render();
  }, 250);
  try {
    const states = filters.matrix.length ? [plainFilters(), tierFilters()] : [plainFilters()];
    await ensureBestPicks(states.map((f) => [Object.entries(TEAMS).filter(([, members]) =>
      members.every((m) => hasBuild(m, f))), f]), () => gen !== generation);
    if (gen !== generation) return;
  } finally {
    clearInterval(filling);
  }
  saveSolves();
  await paint();
  compute();
  render(true);
  overlayHide();
}

async function boot(): Promise<void> {
  applyHash();
  syncHash(null);
  addEventListener("hashchange", () => location.reload());
  wireThemeToggle();
  wirePeebToggle(() => render());
  await loadSolves();
  compute();
  render();
  await load();
}

boot().catch(showError);
