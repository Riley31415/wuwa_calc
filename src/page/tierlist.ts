/**
 * The Tier List page (tierlist.html): every resonator at the best team DPR (or DPS) they reach, in three
 * blocks — Main DPS (the team's main DPS), Sub DPS (not its main DPS, 1 vigor) and Support (not its
 * main DPS, 2 vigor), at the link's Team Cost and with Matrix Buffs on or off as the link says.
 * Rows are banded into tiers holding roughly as many of each block each, cut per Team Cost on the
 * solves without Matrix.
 */
import { portraitNamed, wirePeebToggle } from "./ui/icons.js";
import { wireThemeToggle } from "./ui/theme.js";
import { fmt } from "./display.js";
import { defaultFilters, hasBuild, bestKey } from "../solve/solver.js";
import type { Filters, TeamCost } from "../solve/solver.js";
import { TEAMS, RESONATOR_HUE, FALLBACK_HUE, bestPicks, filters, MATRIX_RESONATORS, weaponPart, memberTag, roleOf } from "./model.js";
import { applyHash, syncHash, resonatorUrl } from "./state/hash.js";
import { loadSolves, saveSolves } from "./state/solvestore.js";
import { settingsBox, teamMode, setTeamMode, closedHelp } from "./ui/options.js";
import { paint } from "./state/pool.js";
import { overlay, overlayHide, ensureBestPicks, redrawWaits } from "./state/loading.js";
import { showError } from "./ui/errors.js";
import { dprOf, buildOf, drawPage, wireHelp, clearBuilds } from "./ui/roster.js";
import { esc } from "./ui/dom.js";
import { lift } from "./ui/layer.js";
import { rect, zoom } from "./ui/dom.js";

const app = document.getElementById("app")!;

/** A resonator's best team in one block: its Team Avg DPR or DPS (`teamMode`) and the team, for the card and its
 *  hover. */
interface Entry { name: string; figure: number; teamKey: string }
/** The step every tier cut lands on, by what the tiers rank. */
const CUT_STEP = { dpr: 100_000, dps: 4_000 };
const BLOCKS = ["Main DPS", "Sub DPS", "Support"] as const;
/** The tiers, best first. Where each starts is worked out per Team Cost (`cutsOf`). */
const TIERS = [
  { name: "T0", color: "var(--error)" },
  { name: "T1", color: "var(--notice)" },
  { name: "T2", color: "var(--energy)" },
  { name: "T3", color: "var(--good)" },
  { name: "T4", color: "var(--link)" },
];
/** The lowest figure each tier but the last takes, best first, the same for every block: always a
 *  multiple of `CUT_STEP`. */
let cuts: number[] = [];
const tierOf = (figure: number): number => {
  const at = cuts.findIndex((from) => figure >= from);
  return at < 0 ? TIERS.length - 1 : at;
};

/**
 * One set of cut points for every block, so a figure is the same tier in any: of every choice of cuts on the
 * `CUT_STEP` grid, the one leaving each tier nearest an even share of each block — a block's misses taken as
 * fractions of its own size, then weighed by that size, so each resonator counts once and the 8 or so Supports
 * (who crowd the top) pull on the cuts no more than their number. A threshold, so a team's three members (who
 * share a figure) never split.
 */
function cutsOf(entries: Entry[][]): number[] {
  const cutsNeeded = TIERS.length - 1, step = CUT_STEP[teamMode];
  const lists = entries.map((b) => b.map((e) => e.figure)).filter((d) => d.length);
  const all = lists.flat();
  if (all.length < 2) return [];
  // every multiple of the step strictly inside the figures, best first; each block's count at or above it
  const top = Math.floor(Math.max(...all) / step), bottom = Math.ceil(Math.min(...all) / step);
  const grid: number[] = [];
  for (let k = top; k >= bottom; k--) grid.push(k * step);
  if (grid.length < cutsNeeded) return grid;
  const above = grid.map((cut) => lists.map((d) => d.filter((x) => x >= cut).length));
  const sizes = lists.map((d) => d.length);
  // the misses of a tier running from cut index `a` (or the top, -1) down to cut index `b` (or the bottom)
  const miss = (a: number, b: number): number => lists.reduce((sum, _, i) => {
    const count = (b < grid.length ? above[b]![i]! : sizes[i]!) - (a < 0 ? 0 : above[a]![i]!);
    return sum + sizes[i]! / all.length * (count / sizes[i]! - 1 / TIERS.length) ** 2;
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
    const figure = teamMode === "dpr" ? dprOf(score.sectionTotals) : Math.floor(score.total);
    for (const m of members) {
      const block = best[{ mdps: 0, subdps: 1, support: 2 }[roleOf(m)]]!;
      if ((block.get(m.name)?.figure ?? -1) < figure) block.set(m.name, { name: m.name, figure, teamKey });
    }
  }
  return best.map((block) => [...block.values()].sort((a, b) => b.figure - a.figure
    || a.name.localeCompare(b.name)));
}

/** The table under the page's filters, tiered by the cuts its Team Cost gives without Matrix Buffs —
 *  the same cuts either way, so turning the Matrix on shows who it lifts a tier. The cuts balance all three
 *  blocks (`cutsOf`). */
function compute(): void {
  cuts = cutsOf(blocksOf(plainFilters()));
  blocks = blocksOf(tierFilters());
}

/** What `name` costs in `teamKey`'s build: chain level and their signature's rank, "S0" at S0 on
 *  anything else ("S0", "R1", "S2R1", "S6"). */
function costOf(teamKey: string, name: string): string {
  const row = buildOf(teamKey);
  const at = row ? row.members.findIndex((m) => m.name === name) : -1;
  if (!row || at < 0) return "";
  const combo = row.combo[at]!, part = weaponPart(row.members[at]!, combo.weapon);
  return ((combo.sequence ? `S${combo.sequence}` : "") + (/^R\d$/.test(part) ? part : "")) || "S0";
}

/** `name`'s tag as `teamKey`'s build has them ("Phrolova S2R1"), for a card linking to that build. */
function tagOf(teamKey: string, name: string): string {
  const row = buildOf(teamKey);
  const at = row ? row.members.findIndex((m) => m.name === name) : -1;
  return row && at >= 0 ? memberTag(row.members[at]!, row.combo[at]!) : name;
}

/** A member's portrait on their colour with its bar under it and their cost in `teamKey` over its corner. */
function artOf(teamKey: string, name: string, cls: string): string {
  const hue = RESONATOR_HUE.get(name) ?? FALLBACK_HUE;
  const cost = costOf(teamKey, name);
  const alt = TEAMS[teamKey]!.find((m) => m.name === name)?.loadout.useAltIcon;
  return `<span class="${cls}" style="--mem:${hue}">${portraitNamed(name, "tcard-img", alt)}`
    + `${cost ? `<span class="tcard-cost">${esc(cost)}</span>` : ""}</span>`;
}

/** Nothing drawn, the boot gif up, until a card is in hand or a `done` load found none. */
let drawn = false;
function render(done = false): void {
  if (!drawn && !blocks.some((b) => b.length) && !done) return;
  drawn = true;
  closeTeam();
  // a card: the resonator's art and the best team's figure centred beneath, linking to the main page on
  // them alone at that team's build, with a green arrow where Matrix Buffs are on and their kit has one
  const matrixOn = filters.matrix.length > 0;
  const card = (e: Entry): string => {
    const mx = matrixOn && MATRIX_RESONATORS.has(e.name) ? `<span class="tcard-up" title="Matrix Buff">▲</span>` : "";
    return `<a class="tcard" href="${esc(resonatorUrl(tagOf(e.teamKey, e.name)))}" data-team="${esc(e.teamKey)}" `
      + `aria-label="${esc(e.name)}">${artOf(e.teamKey, e.name, "tcard-art")}`
      + `<span class="tcard-dpr">${fmt(e.figure)}${mx}</span></a>`;
  };
  // a row per tier: its name down the first column, then each block's cards wrapping in its own column
  // a tier no resonator is in is left out, loading or not; the line between tiers runs over every row but the
  // first shown
  const shown = TIERS.map((tier, t) => ({ tier,
    inTier: BLOCKS.map((_, i) => (blocks[i] ?? []).filter((e) => tierOf(e.figure) === t)) }))
    .filter(({ inTier }) => inTier.some((b) => b.length));
  const body = shown.map(({ tier, inTier }, row) => {
    const band = row > 0 ? " bandstart" : "";
    return `<div class="trow"><div class="c tier${band}" style="--tier:${tier.color}">${tier.name}</div>`
      + inTier.map((b) =>
        `<div class="c tiergap${band}"></div><div class="c tiercards${band}">${b.map(card).join("")}</div>`).join("")
      + `</div>`;
  }).join("");
  const head = `<div class="c"></div>` + BLOCKS.map((title) =>
    `<div class="c tiergap"></div><div class="c tierhead">${title}</div>`).join("");
  const boxes = settingsBox({ cost: filters.cost, open: !closedHelp.has("settings"), mode: true,
    matrix: filters.matrix.length > 0 });
  const figure = teamMode.toUpperCase();
  drawPage(app, boxes, "", BLOCKS.length * 2 + 1, head, body, [
    `<span class="readme-lead">This Tier List automatically ranks each character based on their best team's `
      + `${figure}.</span>`,
    `Tier cutoffs are auto generated multiples of ${fmt(CUT_STEP[teamMode])} ${figure} that roughly equalize the `
      + `number of resonators in each tier.`,
    "Hover a resonator to see the best team used for placement.",
    "Click a resonator to see their teams in that role.",
  ]);
}

wireHelp(app, () => render());

/** The open hover: the best team's three portraits by the pointer, and the card it belongs to. */
let teamPop: HTMLElement | null = null, teamHome: Element | null = null;
function closeTeam(): void {
  teamPop?.remove();
  teamPop = teamHome = null;
}
// a card hovered shows the team that placed it up and to the right of the pointer, following it, and none
// while the tiers still load under the blur; open, it holds the 250ms redraws off (`redrawWaits`)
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
  // its bottom left corner on the pointer's tip, the corner across from it where the window runs out
  const z = zoom(), x = e.clientX / z, y = e.clientY / z, p = rect(teamPop!), EDGE = 6;
  const right = x + p.width <= innerWidth / z - EDGE, up = y - p.height >= EDGE;
  teamPop!.style.left = `${Math.max(EDGE, right ? x : x - p.width)}px`;
  teamPop!.style.top = `${up ? y - p.height : y}px`;
});
app.addEventListener("pointerout", (e) => {
  if (teamHome && !teamHome.contains(e.relatedTarget as Node | null)) closeTeam();
});

// every setting lives in the link, as the main page's do (`tc=`, `mx=`, `dps=`); the cost and the Matrix solve
// again, DPR or DPS only ranks again what is in hand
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

/** Which `load()` is the live one: an option changed while the last is still solving takes over. */
let generation = 0;

/** Solve whatever the filters need that isn't in hand, then rank and draw. */
async function load(): Promise<void> {
  const gen = ++generation;
  // the tiers re-cut and re-filled as teams land, at most every 250ms
  const filling = setInterval(() => {
    // a click on a card, or its menu, is not cut off by the card being drawn again under it
    if (gen !== generation || redrawWaits()) return;
    compute();
    render();
  }, 250);
  try {
    // the plain solves as well as the page's own, on one bar: the tiers are cut on those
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
  // the options from the link as the main page reads them (`tc=`, `mx=`; s0r1 and no Matrix without
  // them), written back as they read; the team pages its links open run the same
  applyHash();
  syncHash(null);
  // a link typed in over the page is a page of its own
  addEventListener("hashchange", () => location.reload());
  wireThemeToggle();
  wirePeebToggle(() => render());
  // the boot gif up until the saved solves are in, then the tiers they fill, the bar over them for the rest; none
  // filled, it waits on the first card solved
  await loadSolves();
  compute();
  render();
  await load();
}

boot().catch(showError);
