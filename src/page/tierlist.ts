/**
 * The Tier List page (tierlist.html): every resonator at the best team DPR they reach, in three
 * blocks — Main DPS (the team's main DPS), Sub DPS (not its main DPS, 1 vigor) and Support (not its
 * main DPS, 2 vigor), at the link's Team Cost and with Matrix Buffs on or off as the link says.
 * Rows are banded into tiers holding roughly as many Main and Sub DPS each, cut per Team Cost on the
 * solves without Matrix; Supports fall in wherever their DPR lands.
 */
import { portraitNamed, wirePeebToggle } from "./icons.js";
import { fmt } from "./display.js";
import { defaultFilters, hasBuild, bestKey } from "../solve/solver.js";
import type { Filters, TeamCost } from "../solve/solver.js";
import { TEAMS, RESONATOR_HUE, FALLBACK_HUE, bestPicks, filters, MATRIX_RESONATORS, weaponPart, roleOf } from "./model.js";
import { applyHash, syncHash } from "./hash.js";
import { loadSolves, saveSolves } from "./solvestore.js";
import { costBox, matrixBox } from "./options.js";
import { paint } from "./pool.js";
import { overlayPhase, overlayHide, showError, ensureBestPicks, redrawWaits } from "./loading.js";
import { esc, dprOf, pageOf, buildOf, drawPage, wireHelp, openHelp, clearBuilds } from "./roster.js";

const app = document.getElementById("app")!;

/** A resonator's best team in one block: its Team Avg DPR and the team, for the card and the link. */
interface Entry { name: string; dpr: number; teamKey: string }
/** The step every tier cut lands on: 100k DPR. */
const CUT_STEP = 100_000;
const BLOCKS = ["Main DPS", "Sub DPS", "Support"] as const;
/** The tiers, best first. Where each starts is worked out per Team Cost (`cutsOf`). */
const TIERS = [
  { name: "T0", color: "var(--red)" },
  { name: "T1", color: "#f0883e" },
  { name: "T2", color: "var(--amber)" },
  { name: "T3", color: "var(--mint)" },
  { name: "T4", color: "var(--accent)" },
];
/** The lowest figure each tier but the last takes, best first, the same for every block: always a
 *  multiple of `CUT_STEP`. */
let cuts: number[] = [];
const tierOf = (dpr: number): number => {
  const at = cuts.findIndex((from) => dpr >= from);
  return at < 0 ? TIERS.length - 1 : at;
};

/**
 * One set of cut points for both `main` and `sub`, so a DPR is the same tier in either: of every
 * choice of cuts on the 100k grid, the one leaving each tier nearest an even share of the Main DPS
 * and an even share of the Sub DPS — each block's misses weighed as fractions of its own size, so
 * every tier keeps close to the ratio of the two totals while the tiers stay even top to bottom. A
 * threshold, so a team's three members (who share a DPR) never split.
 */
function cutsOf(main: Entry[], sub: Entry[]): number[] {
  const cutsNeeded = TIERS.length - 1;
  const lists = [main, sub].map((b) => b.map((e) => e.dpr)).filter((d) => d.length);
  const all = lists.flat();
  if (all.length < 2) return [];
  // every multiple of the step strictly inside the figures, best first; each block's count at or above it
  const top = Math.floor(Math.max(...all) / CUT_STEP), bottom = Math.ceil(Math.min(...all) / CUT_STEP);
  const grid: number[] = [];
  for (let k = top; k >= bottom; k--) grid.push(k * CUT_STEP);
  if (grid.length < cutsNeeded) return grid;
  const above = grid.map((cut) => lists.map((d) => d.filter((x) => x >= cut).length));
  const sizes = lists.map((d) => d.length);
  // the misses of a tier running from cut index `a` (or the top, -1) down to cut index `b` (or the bottom)
  const miss = (a: number, b: number): number => lists.reduce((sum, _, i) => {
    const count = (b < grid.length ? above[b]![i]! : sizes[i]!) - (a < 0 ? 0 : above[a]![i]!);
    return sum + (count / sizes[i]! - 1 / TIERS.length) ** 2;
  }, 0);
  // best[t][j]: the least miss for the first t + 1 tiers with tier t ending at cut j; from[t][j] the cut before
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
/** Whether the last load finished: until then every tier stands, empty or not. */
let ranked = false;

/** The page's filter state: the reader's Team Cost, and every Matrix or none. */
const tierFilters = (): Filters => ({ ...defaultFilters(), cost: filters.cost, matrix: [...filters.matrix] });
/** The same with no Matrix: what the tiers are cut on. */
const plainFilters = (): Filters => ({ ...defaultFilters(), cost: filters.cost });

/** Each block's resonators at their best team under `f`, best first. */
function blocksOf(f: Filters): Entry[][] {
  const best = BLOCKS.map(() => new Map<string, Entry>());
  for (const [teamKey, members] of Object.entries(TEAMS)) {
    if (!members.every((m) => hasBuild(m, f))) continue;
    const score = bestPicks.get(bestKey(teamKey, members, f))?.scores[0];
    if (!score) continue;
    const dpr = dprOf(score.sectionTotals);
    for (const m of members) {
      const block = best[{ mdps: 0, subdps: 1, support: 2 }[roleOf(m)]]!;
      if ((block.get(m.name)?.dpr ?? -1) < dpr) block.set(m.name, { name: m.name, dpr, teamKey });
    }
  }
  return best.map((block) => [...block.values()].sort((a, b) => b.dpr - a.dpr || a.name.localeCompare(b.name)));
}

/** The table under the page's filters, tiered by the cuts its Team Cost gives without Matrix Buffs —
 *  the same cuts either way, so turning the Matrix on shows who it lifts a tier. The cuts balance the
 *  Main and Sub DPS (`cutsOf`); Supports fall in wherever their DPR lands on them. */
function compute(): void {
  const [main, sub] = blocksOf(plainFilters());
  cuts = cutsOf(main!, sub!);
  blocks = blocksOf(tierFilters());
}

/** What a member costs in their best team: chain level and their signature's rank, "S0" at S0 on
 *  anything else ("S0", "R1", "S2R1", "S6"). */
function costOf(e: Entry): string {
  const row = buildOf(e.teamKey);
  const at = row ? row.members.findIndex((m) => m.name === e.name) : -1;
  if (!row || at < 0) return "";
  const combo = row.combo[at]!, part = weaponPart(row.members[at]!, combo.weapon);
  return ((combo.sequence ? `S${combo.sequence}` : "") + (/^R\d$/.test(part) ? part : "")) || "S0";
}

function render(): void {
  // a card: the portrait on the resonator's colour with its bar under it, their cost over its corner, and
  // the best team's figure centred beneath, linking to that team, with a green arrow where Matrix Buffs
  // are on and their kit has one
  const matrixOn = filters.matrix.length > 0;
  const card = (e: Entry): string => {
    const href = pageOf(e.teamKey);
    const hue = RESONATOR_HUE.get(e.name) ?? FALLBACK_HUE;
    const cost = costOf(e);
    const mx = matrixOn && MATRIX_RESONATORS.has(e.name) ? `<span class="tcard-up" title="Matrix Buff">▲</span>` : "";
    const tag = href ? "a" : "div";
    const alt = TEAMS[e.teamKey]!.find((m) => m.name === e.name)?.loadout.useAltIcon;
    return `<${tag} class="tcard"${href ? ` href="${esc(href)}"` : ""} style="--mem:${hue}" title="`
      + `${esc(e.name)}${cost ? ` ${cost}` : ""}">`
      + `<span class="tcard-art">`
        + `${portraitNamed(e.name, "tcard-img", alt)}`
        + `${cost ? `<span class="tcard-cost">${esc(cost)}</span>` : ""}</span>`
      + `<span class="tcard-dpr">${fmt(e.dpr)}${mx}</span></${tag}>`;
  };
  // a row per tier: its name down the first column, then each block's cards wrapping in its own column
  const body = TIERS.map((tier, t) => {
    const inTier = BLOCKS.map((_, i) => (blocks[i] ?? []).filter((e) => tierOf(e.dpr) === t));
    // still loading, every tier stands; once ranked, an empty tier is left out
    if (ranked && !inTier.some((b) => b.length)) return "";
    const band = t > 0 ? " bandstart" : "";
    return `<div class="trow"><div class="c tier${band}" style="--tier:${tier.color}">${tier.name}</div>`
      + inTier.map((b) =>
        `<div class="c tiergap${band}"></div><div class="c tiercards${band}">${b.map(card).join("")}</div>`).join("")
      + `</div>`;
  }).join("");
  const head = `<div class="c"></div>` + BLOCKS.map((title) =>
    `<div class="c tiergap"></div><div class="c tierhead">${title}</div>`).join("");
  const boxes = matrixBox(filters.matrix.length > 0, openHelp.has("matrix")) + costBox(filters.cost,
    openHelp.has("cost"));
  drawPage(app, boxes, "", BLOCKS.length * 2 + 1, head, body);
}

wireHelp(app, render);

// both options live in the link, as the main page's do (`tc=`, `mx=`)
app.addEventListener("change", (e) => {
  const el = e.target as HTMLInputElement | HTMLSelectElement;
  if (el.id === "cost") filters.cost = el.value as TeamCost;
  else if (el.id === "matrixToggle") filters.matrix = (el as HTMLInputElement).checked ? [...MATRIX_RESONATORS] : [];
  else return;
  syncHash(null);
  clearBuilds();
  load().catch(showError);
});

/** Which `load()` is the live one: an option changed while the last is still solving takes over. */
let generation = 0;

/** Solve whatever the filters need that isn't in hand, then rank and draw. */
async function load(): Promise<void> {
  const gen = ++generation;
  ranked = false;
  // the tiers re-cut and re-filled as teams land, at most every 250ms
  const filling = setInterval(() => {
    // a click on a card, or its menu, is not cut off by the card being drawn again under it
    if (gen !== generation || redrawWaits()) return;
    compute();
    render();
  }, 250);
  try {
    // the plain solves as well as the page's own: the tiers are cut on those
    for (const f of filters.matrix.length ? [plainFilters(), tierFilters()] : [plainFilters()]) {
      const teams = Object.entries(TEAMS).filter(([, members]) => members.every((m) => hasBuild(m, f)));
      await ensureBestPicks(teams, f, () => gen !== generation);
      if (gen !== generation) return;
    }
  } finally {
    clearInterval(filling);
  }
  saveSolves();
  await paint();
  ranked = true;
  compute();
  render();
  overlayHide();
}

async function boot(): Promise<void> {
  overlayPhase("Initializing…", true);
  // the options from the link as the main page reads them (`tc=`, `mx=`; s0r1 and no Matrix without
  // them), written back as they read; the team pages its links open run the same
  applyHash();
  syncHash(null);
  // a link typed in over the page is a page of its own
  addEventListener("hashchange", () => location.reload());
  // the boxes and the tier headings up first, every tier empty until the solves are in
  render();
  wirePeebToggle(render);
  await loadSolves();
  await load();
}

boot().catch(showError);
