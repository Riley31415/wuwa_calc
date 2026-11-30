import {
  buildOf,
  clearBuilds,
  dprOf,
  drawPage,
  esc,
  openHelp,
  pageOf,
  wireHelp
} from "./chunk-Q67N72NT.js";
import {
  FALLBACK_HUE,
  MATRIX_RESONATORS,
  RESONATOR_HUE,
  TEAMS,
  applyHash,
  bestPicks,
  costBox,
  ensureBestPicks,
  filters,
  fmt,
  loadSolves,
  matrixBox,
  overlayHide,
  overlayPhase,
  paint,
  portraitNamed,
  redrawWaits,
  roleOf,
  saveSolves,
  showError,
  syncHash,
  weaponPart,
  wirePeebToggle
} from "./chunk-G2DQTGK5.js";
import {
  bestKey,
  defaultFilters,
  hasBuild
} from "./chunk-WJYNEJW2.js";

// dist/src/page/tierlist.js
var app = document.getElementById("app");
var CUT_STEP = 1e5;
var BLOCKS = ["Main DPS", "Sub DPS", "Support"];
var TIERS = [
  { name: "T0", color: "#e5484d" },
  { name: "T1", color: "#f0883e" },
  { name: "T2", color: "#f0b444" },
  { name: "T3", color: "#45d6a4" },
  { name: "T4", color: "#5b9cff" }
];
var cuts = [];
var tierOf = (dpr) => {
  const at = cuts.findIndex((from) => dpr >= from);
  return at < 0 ? TIERS.length - 1 : at;
};
function cutsOf(main, sub) {
  const cutsNeeded = TIERS.length - 1;
  const lists = [main, sub].map((b) => b.map((e) => e.dpr)).filter((d) => d.length);
  const all = lists.flat();
  if (all.length < 2)
    return [];
  const top = Math.floor(Math.max(...all) / CUT_STEP), bottom = Math.ceil(Math.min(...all) / CUT_STEP);
  const grid = [];
  for (let k = top; k >= bottom; k--)
    grid.push(k * CUT_STEP);
  if (grid.length < cutsNeeded)
    return grid;
  const above = grid.map((cut) => lists.map((d) => d.filter((x) => x >= cut).length));
  const sizes = lists.map((d) => d.length);
  const miss = (a, b) => lists.reduce((sum, _, i) => {
    const count = (b < grid.length ? above[b][i] : sizes[i]) - (a < 0 ? 0 : above[a][i]);
    return sum + (count / sizes[i] - 1 / TIERS.length) ** 2;
  }, 0);
  const best = Array.from({ length: cutsNeeded }, () => new Array(grid.length).fill(Infinity));
  const from = Array.from({ length: cutsNeeded }, () => new Array(grid.length).fill(-1));
  for (let j = 0; j < grid.length; j++)
    best[0][j] = miss(-1, j);
  for (let t = 1; t < cutsNeeded; t++) {
    for (let j = t; j < grid.length; j++) {
      for (let i = t - 1; i < j; i++) {
        const v = best[t - 1][i] + miss(i, j);
        if (v < best[t][j]) {
          best[t][j] = v;
          from[t][j] = i;
        }
      }
    }
  }
  let end = -1, least = Infinity;
  for (let j = cutsNeeded - 1; j < grid.length; j++) {
    const v = best[cutsNeeded - 1][j] + miss(j, grid.length);
    if (v < least) {
      least = v;
      end = j;
    }
  }
  const out = [];
  for (let t = cutsNeeded - 1, j = end; t >= 0; j = from[t][j], t--)
    out.unshift(grid[j]);
  return out;
}
var blocks = [];
var ranked = false;
var tierFilters = () => ({ ...defaultFilters(), cost: filters.cost, matrix: [...filters.matrix] });
var plainFilters = () => ({ ...defaultFilters(), cost: filters.cost });
function blocksOf(f) {
  const best = BLOCKS.map(() => /* @__PURE__ */ new Map());
  for (const [teamKey, members] of Object.entries(TEAMS)) {
    if (!members.every((m) => hasBuild(m, f)))
      continue;
    const score = bestPicks.get(bestKey(teamKey, members, f))?.scores[0];
    if (!score)
      continue;
    const dpr = dprOf(score.sectionTotals);
    for (const m of members) {
      const block = best[{ mdps: 0, subdps: 1, support: 2 }[roleOf(m)]];
      if ((block.get(m.name)?.dpr ?? -1) < dpr)
        block.set(m.name, { name: m.name, dpr, teamKey });
    }
  }
  return best.map((block) => [...block.values()].sort((a, b) => b.dpr - a.dpr || a.name.localeCompare(b.name)));
}
function compute() {
  const [main, sub] = blocksOf(plainFilters());
  cuts = cutsOf(main, sub);
  blocks = blocksOf(tierFilters());
}
function costOf(e) {
  const row = buildOf(e.teamKey);
  const at = row ? row.members.findIndex((m) => m.name === e.name) : -1;
  if (!row || at < 0)
    return "";
  const combo = row.combo[at], part = weaponPart(row.members[at], combo.weapon);
  return (combo.sequence ? `S${combo.sequence}` : "") + (/^R\d$/.test(part) ? part : "") || "S0";
}
function render() {
  const matrixOn = filters.matrix.length > 0;
  const card = (e) => {
    const href = pageOf(e.teamKey);
    const hue = RESONATOR_HUE.get(e.name) ?? FALLBACK_HUE;
    const cost = costOf(e);
    const mx = matrixOn && MATRIX_RESONATORS.has(e.name) ? `<span class="tcard-up" title="Matrix Buff">\u25B2</span>` : "";
    const tag = href ? "a" : "div";
    return `<${tag} class="tcard"${href ? ` href="${esc(href)}"` : ""} style="--mem:${hue}" title="${esc(e.name)}${cost ? ` ${cost}` : ""}"><span class="tcard-art">${portraitNamed(e.name, "tcard-img")}${cost ? `<span class="tcard-cost">${esc(cost)}</span>` : ""}</span><span class="tcard-dpr">${fmt(e.dpr)}${mx}</span></${tag}>`;
  };
  const body = TIERS.map((tier, t) => {
    const inTier = BLOCKS.map((_, i) => (blocks[i] ?? []).filter((e) => tierOf(e.dpr) === t));
    if (ranked && !inTier.some((b) => b.length))
      return "";
    const band = t > 0 ? " bandstart" : "";
    return `<div class="trow"><div class="c tier${band}" style="--tier:${tier.color}">${tier.name}</div>` + inTier.map((b) => `<div class="c tiergap${band}"></div><div class="c tiercards${band}">${b.map(card).join("")}</div>`).join("") + `</div>`;
  }).join("");
  const head = `<div class="c"></div>` + BLOCKS.map((title) => `<div class="c tiergap"></div><div class="c tierhead">${title}</div>`).join("");
  const boxes = matrixBox(filters.matrix.length > 0, openHelp.has("matrix")) + costBox(filters.cost, openHelp.has("cost"));
  drawPage(app, boxes, "", BLOCKS.length * 2 + 1, head, body);
}
wireHelp(app, render);
app.addEventListener("change", (e) => {
  const el = e.target;
  if (el.id === "cost")
    filters.cost = el.value;
  else if (el.id === "matrixToggle")
    filters.matrix = el.checked ? [...MATRIX_RESONATORS] : [];
  else
    return;
  syncHash(null);
  clearBuilds();
  load().catch(showError);
});
var generation = 0;
async function load() {
  const gen = ++generation;
  ranked = false;
  const filling = setInterval(() => {
    if (gen !== generation || redrawWaits())
      return;
    compute();
    render();
  }, 250);
  try {
    for (const f of filters.matrix.length ? [plainFilters(), tierFilters()] : [plainFilters()]) {
      const teams = Object.entries(TEAMS).filter(([, members]) => members.every((m) => hasBuild(m, f)));
      await ensureBestPicks(teams, f, () => gen !== generation);
      if (gen !== generation)
        return;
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
async function boot() {
  overlayPhase("Initializing\u2026", true);
  applyHash();
  syncHash(null);
  addEventListener("hashchange", () => location.reload());
  render();
  wirePeebToggle(render);
  await loadSolves();
  await load();
}
boot().catch(showError);
