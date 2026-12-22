import { Substat } from "../../echoes/substats.js";
import type { ChainGroup, ResolvedSnapshot } from "../../engine/score/result.js";
import { Type, TAG_NAME, NODE_NAME, Input, Cast } from "../../engine/def/stats.js";
import { atDelays } from "../../engine/def/actiondef.js";
import type { Subtype } from "../../engine/def/stats.js";
import { TUNE_BREAK_ENEMY } from "../../engine/def/tunebreak.js";
import { loadoutName } from "../../solve/solver.js";
import type { TeamRun } from "../../solve/teamrun.js";
import { fmt } from "../display.js";
import { esc, lazyPop } from "../ui/dom.js";
import { lift } from "../ui/layer.js";
import { loadoutIcon } from "../ui/icons.js";
import { eachHit } from "../ui/popovers.js";
import { SUBSTAT_LABEL } from "./substatvalue.js";
import type { SubstatGain } from "./substatvalue.js";

interface Slice { label: string; value: number; color: string | null; }
interface PieCell { total: number; types: Slice[]; nodes: Slice[]; }
interface TeamChart { total: number; bars: Bar[]; acts: BarAction[]; }
interface Bar { dmg: number; frames: number; color: string; act: number; }
interface BarAction { name: string; color: string; dmg: number; casts: number; }
export const TEAM_ROW = "Team Total";
function sliceColor(base: string, i: number, n: number): string {
  const [h, sat, l] = toHsl(base);
  const lift = i === 0 ? 0 : (i % 2 ? 8 : -8);
  return `hsl(${((h + (i * 360) / n) % 360).toFixed(1)} ${sat.toFixed(1)}%`
    + ` ${Math.min(92, Math.max(22, l + lift)).toFixed(1)}%)`;
}
function toHsl(hex: string): [number, number, number] {
  const word = parseInt(hex.slice(1), 16);
  const r = ((word >> 16) & 255) / 255, g = ((word >> 8) & 255) / 255, b = (word & 255) / 255;
  const max = Math.max(r, g, b), min = Math.min(r, g, b), spread = max - min;
  const l = (max + min) / 2;
  if (!spread) return [0, 0, l * 100];
  const h = max === r ? (g - b) / spread + (g < b ? 6 : 0)
    : max === g ? (b - r) / spread + 2
      : (r - g) / spread + 4;
  return [h * 60, (spread / (1 - Math.abs(2 * l - 1))) * 100, l * 100];
}
const typeLabel = (type: Type | null, subtype: Subtype | null): string => [subtype, type].filter((t): t is Type
  | Subtype => t !== null).map((t) => TAG_NAME[t]).join(" ") || "Untyped";
function distCell(lines: ChainGroup[], slot: string, hue: string): PieCell {
  const types = new Map<number, Slice>();
  const nodes = new Map<number, Slice>();
  let total = 0;
  let nodeless = 0;
  eachHit(lines, slot, (snap, avg) => {
    total += avg;
    const subtype = snap.action.lastDamage?.subtype ?? null;
    const type = snap.type === Type.Status && subtype !== null ? null : snap.type;
    const key = (type ?? 0) | (subtype ?? 0);
    const slice = types.get(key);
    if (slice) slice.value += avg;
    else types.set(key, { label: typeLabel(type, subtype), value: avg, color: "" });

    const node = snap.action.node;
    if (node === null) { nodeless += avg; return; }
    const cur = nodes.get(node);
    if (cur) cur.value += avg;
    else nodes.set(node, { label: NODE_NAME[node], value: avg, color: "" });
  });

  const ranked = (by: Map<number, Slice>): Slice[] => {
    const out = [...by.values()].filter((v) => v.value > 0).sort((a, b) => b.value - a.value);
    for (const [i, slice] of out.entries()) slice.color = sliceColor(hue, i, out.length);
    return out;
  };
  const gap: Slice[] = nodeless > 0 ? [{ label: "None", value: nodeless, color: null }] : [];
  return { types: ranked(types), nodes: [...ranked(nodes), ...gap], total };
}
function pieSvg(slices: Slice[], total: number): string {
  const font = 20, glyph = font * 0.515, mono = font * 0.6;
  const rail = Math.ceil(Math.max(11 * glyph, 8 * mono));
  const r = 120, lead = 28, lh = Math.round(font * 1.06), pitch = lh + 4;
  const width = 2 * (rail + r + lead + 19);
  const height = Math.max(2 * r + 34, Math.round(width * 0.6));
  const cx = width / 2;
  const cy = height / 2;
  const f = (n: number): string => n.toFixed(2);
  const pct = (s: Slice): string => `(${fmt(s.value / total * 100, 1)}%)`;

  const wrapAt = 11;
  const linesOf = (label: string): string[] => {
    const words = label.split(" ");
    if (label.length <= wrapAt || words.length < 2) return [label];
    let best: string[] = [label], widest = Infinity;
    for (let i = 1; i < words.length; i++) {
      const pair = [words.slice(0, i).join(" "), words.slice(i).join(" ")];
      const longest = Math.max(...pair.map((t) => t.length));
      if (longest < widest) { widest = longest; best = pair; }
    }
    return best;
  };

  const angle = (turn: number): number => (1 / 8 - 0.25 - turn) * Math.PI * 2;

  let turn = 0;
  const arcs = slices.map((s) => {
    const from = turn;
    const share = s.value / total;
    turn += share;
    const a = angle(from + share / 2);
    return { s, from, share, a, ox: Math.cos(a) * 7, oy: Math.sin(a) * 7, side: Math.cos(a) >= 0 ? 1 : -1, y: 0 };
  });

  const linesFor = (s: Slice): string[] => [...linesOf(s.label), pct(s)];
  const boxH = (l: (typeof arcs)[number]): number => linesFor(l.s).length * lh;
  const point = (a: number, rad: number): [number, number] => [cx + rad * Math.cos(a), cy + rad * Math.sin(a)];

  for (const side of [1, -1]) {
    const column = arcs.filter((l) => l.side === side).sort((a, b) => Math.sin(a.a) - Math.sin(b.a));
    let ceiling = 10;
    for (const l of column) {
      const half = boxH(l) / 2;
      l.y = Math.max(cy + (r + lead - 10) * Math.sin(l.a), ceiling + half);
      ceiling = l.y + half + (pitch - lh);
    }
    let floor = height - 10;
    for (const l of [...column].reverse()) {
      const half = boxH(l) / 2;
      l.y = Math.min(l.y, floor - half);
      floor = l.y - half - (pitch - lh);
    }
  }

  const wedge = ({ s, from, share }: (typeof arcs)[number]): string => {
    if (s.color === null) return "";
    if (share > 0.999) return `<circle class="wedge" cx="${cx}" cy="${f(cy)}" r="${r}"/>`;
    const [x0, y0] = point(angle(from), r);
    const [x1, y1] = point(angle(from + share), r);
    return `<path class="wedge" d="M${cx},${f(cy)} L${f(x0)},${f(y0)}`
      + ` A${r},${r} 0 ${share > 0.5 ? 1 : 0},0 ${f(x1)},${f(y1)} Z"/>`;
  };

  const leader = ({ a, side, y, ox, oy }: (typeof arcs)[number]): string => {
    const [px, py] = point(a, r);
    const [bx, by] = point(a, r + lead - 14);
    const out = cx + side * (r + lead);
    const tail = `${f(out - side * 30)},${f(y)} ${f(out)},${f(y)}`;
    const curve = (dx: number,
      dy: number): string => `M${f(px + dx)},${f(py + dy)} C${f(bx + dx)},${f(by + dy)} ${tail}`;
    return `<path class="leader" d="${curve(0, 0)}" style="--d-out:path('${curve(ox, oy)}')"`
      + ` fill="none" stroke="var(--text-dim)" stroke-width="2" stroke-linecap="round"/>`;
  };

  const groups = arcs.map((arc, i) => `<g class="slice" style="${arc.s.color ? `--mem:${arc.s.color};` : ""}`
    + `--ox:${f(arc.ox)}px;--oy:${f(arc.oy)}px;--i:${i}">${wedge(arc)}${leader(arc)}</g>`).join("");

  const labels = arcs.map(({ s, side, y }, i) => {
    const at = cx + side * (r + lead);
    const x = f(at + side * 7);
    const lines = linesFor(s);
    const last = lines.length - 1;
    const top = y - (last * lh) / 2;
    return `<text text-anchor="${side > 0 ? "start" : "end"}" dominant-baseline="middle" style="--i:${i}">`
      + lines.map((t, i) => `<tspan class="${i === last ? "pc" : "nm"}" x="${x}"`
        + ` y="${f(top + i * lh)}">${esc(t)}</tspan>`).join("")
      + `</text>`;
  }).join("");

  return `<svg class="pie" `
    + `viewBox="0 0 ${width} ${f(height)}" font-size="${font}" role="img" style="--c:${cx}px ${f(cy)}px">`
      + `${groups}${labels}</svg>`;
}
export function teamCell(sections: ChainGroup[][], slotHue: Map<string, string>): TeamChart {
  const bars: Bar[] = [];
  const acts: BarAction[] = [];
  const by = new Map<string, number>();
  let total = 0;
  sections.forEach((lines) => {
    let own = 0;
    const field = new Map<string, number>();
    eachHit(lines, null, (snap, avg) => {
      own += avg;
      if (snap.action.input !== Input.Background && snap.action.cast !== Cast.Outro) return;
      const key = `${snap.slot} ${snap.action.name}`;
      field.set(key, (field.get(key) ?? 0) + avg);
    });
    const actOf = (snap: ResolvedSnapshot, dmg: number): number => {
      let act = snap.action;
      while (act.formOf) act = act.formOf;
      const key = `${snap.slot} ${act.name}`;
      let at = by.get(key);
      if (at === undefined) {
        at = acts.push({ name: act.name, color: slotHue.get(snap.slot) ?? TUNE_BREAK_ENEMY.color, dmg: 0,
          casts: 0 }) - 1;
        by.set(key, at);
      }
      acts[at]!.dmg += dmg;
      acts[at]!.casts++;
      return at;
    };
    for (const line of lines) {
      if (line.aggregate) {
        if (line.avg <= 0) continue;
        const at = actOf(line.snap, line.avg);
        bars.push({ dmg: line.avg, frames: 0, color: acts[at]!.color, act: at });
        continue;
      }
      eachHit([line], null, (snap, avg) => {
        if (avg <= 0) return;
        total += avg;
        if (line.fieldKey !== undefined) return;
        if ((field.get(`${snap.slot} ${snap.action.name}`) ?? Infinity) < own * 0.02) return;
        const at = actOf(snap, avg);
        const off = !snap.active || snap.action.input === Input.Background;
        const cost = atDelays(snap.delays, () => snap.action.cost());
        let root = snap.action;
        while (root.formOf) root = root.formOf;
        const frames = off ? root.animFrames : cost.action + cost.global;
        bars.push({ dmg: avg, frames, color: acts[at]!.color, act: at });
      });
    }
  });
  return { total, bars, acts };
}
function barChart(bars: Bar[]): string {
  const width = 480, height = 210, left = 2, right = 2, top = 10, foot = 12;
  const plotW = width - left - right, plotH = height - top - foot;
  const f = (n: number): string => n.toFixed(2);
  const peak = Math.max(...bars.map((b) => b.dmg));
  const weights = bars.map((b) => Math.max(b.frames, 60));
  const unit = plotW / weights.reduce((a, w) => a + w, 0);
  let x = left;
  const rects = bars.map((b, i) => {
    const h = (b.dmg / peak) * plotH, slot = weights[i]! * unit;
    const rect = `<rect data-act="${b.act}" x="${f(x)}" y="${f(top + plotH - h)}"`
      + ` width="${f(Math.max(slot * 0.9, 0.6))}" height="${f(h)}" style="--mem:${b.color}"/>`;
    x += slot;
    return rect;
  }).join("");
  return `<svg class="bars" viewBox="0 0 ${width} ${height}" preserveAspectRatio="none" role="img">`
    + `<line class="axis" `
      + `vector-effect="non-scaling-stroke" x1="${left}" y1="${top + plotH}" x2="${width - right}" y2="`
        + `${top + plotH}"/>`
    + rects
    + `</svg>`;
}
export function teamChart(chart: TeamChart): string {
  if (chart.total <= 0) return `<p class="nodist">No damage.</p>`;
  shownChart = chart;
  return `<figure class="piefig"><figcaption>Team Damage Over Time</figcaption>`
    + `<div class="chartwrap">${barChart(chart.bars)}</div></figure>`;
}
let shownChart: TeamChart | null = null;
const memberHead = (run: TeamRun): string => `<div class="rtrow rthead"><div class="c lbl">Resonator</div>`
  + run.members.map((m, i) => `<div class="c mem" style="--mem:${m.color}">`
    + `${loadoutIcon(m.loadout)}${esc(loadoutName(m.loadout, run.combo[i]!.sequence || undefined))}</div>`)
      .join("")
  + `</div>`;
export function substatValueTable(run: TeamRun, gains: SubstatGain[][] | null): string {
  const wrap = (body: string): string =>
    `<div class="rtable memcols substatval" style="--cols:${run.members.length}">${memberHead(run)}${body}</div>`;
  const note = (text: string): string =>
    wrap(`<div class="rtrow"><div class="c tbdbody"><p class="nodist">${text}</p></div></div>`);
  if (run.error !== undefined) return note("No values: this team's fight stops before it finishes.");
  if (!gains) return note("Calculating…");
  const shown = gains.map((own) => own.filter((g) => Math.abs(g.dmg) >= 1));
  const all = shown.flat().map((g) => g.pct);
  if (!all.length) return note("No substat changes the team's damage.");
  const lo = Math.min(0, ...all), hi = Math.max(0, ...all);
  const raw = (hi - lo) / 4, mag = 10 ** Math.floor(Math.log10(raw)), n = raw / mag;
  const step = (n <= 1 ? 1 : n <= 2 ? 2 : n <= 2.5 ? 2.5 : n <= 5 ? 5 : 10) * mag;
  const floor = Math.floor(lo / step + 1e-9) * step, t1 = hi + 0.5;
  const t0 = lo < 0 && -lo < step / 4 ? lo : floor;
  const first = Math.ceil(t0 / step - 1e-9) * step;
  const ticks = Array.from({ length: Math.floor((t1 - first) / step + 1e-9) + 1 }, (_, k) => first + k * step);
  const digits = step < 0.1 ? 2 : step < 1 ? 1 : 0;
  const at = (v: number): number => ((v - t0) / (t1 - t0)) * 100;
  const grid = ticks.map((t) =>
    `<span class="svgrid" style="bottom:${at(t)}%"></span>`).join("");

  const axis = `<div class="c lbl svaxis"><div class="svtitle">% of Team Total Damage Gained</div><div class="svcol">`
    + `<div class="svplot">${ticks.map((t) => `<span class="svtick" `
      + `style="bottom:${at(t)}%">${fmt(t, digits, true)}%</span>`).join("")}</div>`
    + `<div class="svx"></div></div></div>`;
  const flat = new Set([Substat.FlatAtk, Substat.FlatHp, Substat.FlatDef]);
  const cells = run.members.map((m, i) => {
    const own = shown[i]!;
    const bars = own.map((g) => {
      const name = SUBSTAT_LABEL[g.sub];
      const pop = lazyPop(`<span class="pop note">`
        + `${esc(`${name} (${fmt(g.value, 1)}${flat.has(g.sub) ? "" : "%"}): ${fmt(g.pct, 2, true)}% of team total, `
          + `${fmt(g.dmg)} dmg`)}</span>`);
      const from = at(Math.min(0, g.pct)), to = at(Math.max(0, g.pct));
      return `<span class="svbar has"${pop}><i${g.pct < 0 ? ` class="neg"` : ""} style="bottom:${from}%;height:`
        + `${to - from}%"></i></span>`;
    }).join("");
    const labels = own.map((g) => `<span><b>${esc(SUBSTAT_LABEL[g.sub])}</b></span>`).join("");
    return `<div class="c svcell" `
      + `style="--mem:${m.color}"><div class="svplot">${grid}<div class="svbars">${bars}</div></div>`
      + `<div class="svx">${labels}</div></div>`;
  }).join("");
  return wrap(`<div class="rtrow svrow">${axis}${cells}</div>`
    + `<div class="rtrow"><div class="c lbl"></div><div class="c svnote">Substat values are calculated by removing one `
      + `substat and measuring the damage loss.</div></div>`);
}

export function distributionTable(run: TeamRun, lines: ChainGroup[][]): string {
  const flat = lines.flat();
  const cells = run.members.map((m) => distCell(flat, m.name, m.color));
  const pieRow = (label: string,
    slices: (c: PieCell) => Slice[]): string => `<div class="rtrow pierow"><div class="c lbl">${label}</div>`
    + cells.map((c) => `<div class="c piecell" `
      + `data-slices="${esc(JSON.stringify(c.total > 0 ? slices(c)
        .map((s) => [s.label, `${fmt((s.value / c.total) * 100, 1)}%`]) : []))}">${c.total > 0
        ? `<div class="chartwrap">${pieSvg(slices(c), c.total)}</div>` : `<p class="nodist">No damage.</p>`}</div>`)
          .join("")
    + `</div>`;
  return `<div class="rtable memcols distpies" style="--cols:${run.members.length}">`
    + `${memberHead(run)}${pieRow("Damage", (c) => c.types)}${pieRow("Node", (c) => c.nodes)}</div>`;
}
let barPop: HTMLElement | null = null;
let barPopAct: BarAction | null = null, barPopSize = { width: 0, height: 0 };
function showBarPop(act: BarAction, total: number, x: number, y: number): void {
  if (!barPop) {
    barPop = document.createElement("div");
    barPop.className = "barpop";
    lift(barPop);
  }
  barPop.hidden = false;
  if (act !== barPopAct) {
    barPopAct = act;
    barPop.style.setProperty("--own", act.color);
    barPop.innerHTML = `<span class="nm">${esc(act.name)}${act.casts > 1 ? ` x${act.casts}` : ""}</span>`
      + `<span class="v">${fmt(act.dmg)}</span><span class="pct">${fmt((act.dmg / total) * 100, 1)}%</span>`;
    barPopSize = barPop.getBoundingClientRect();
  }
  const { width, height } = barPopSize;
  barPop.style.left = `${x - width < 0 ? x : x - width}px`;
  barPop.style.top = `${y - height}px`;
}
const hideBarPop = (): void => {
  if (!barPop) return;
  barPop.hidden = true;
  barPopAct = null;
};
interface BarGeometry { lefts: number[]; acts: number[]; byAct: Map<number, SVGRectElement[]>; }
const BAR_GEOMETRY = new WeakMap<SVGSVGElement, BarGeometry>();
function barGeometry(svg: SVGSVGElement): BarGeometry {
  let g = BAR_GEOMETRY.get(svg);
  if (g) return g;
  g = { lefts: [], acts: [], byAct: new Map() };
  for (const r of svg.querySelectorAll<SVGRectElement>("rect[data-act]")) {
    const act = Number(r.dataset.act);
    g.lefts.push(r.x.baseVal.value);
    g.acts.push(act);
    const own = g.byAct.get(act);
    if (own) own.push(r);
    else g.byAct.set(act, [r]);
  }
  BAR_GEOMETRY.set(svg, g);
  return g;
}
function wireBarHover(body: HTMLElement): void {
  let lit: SVGRectElement[] = [];
  const light = (rects: SVGRectElement[]): void => {
    if (rects === lit) return;
    for (const r of lit) r.classList.remove("lit");
    for (const r of rects) r.classList.add("lit");
    lit = rects;
  };
  const NONE: SVGRectElement[] = [];
  let last: MouseEvent | null = null, queued = false;
  const update = (): void => {
    queued = false;
    const e = last;
    if (!e) return;
    const svg = (e.target as Element).closest<SVGSVGElement>("svg.bars");
    const g = svg ? barGeometry(svg) : null;
    if (!svg || !g || !shownChart || !g.lefts.length) {
      light(NONE);
      hideBarPop();
      return;
    }
    const box = svg.getBoundingClientRect(), view = svg.viewBox.baseVal;
    const at = ((e.clientX - box.left) / box.width) * view.width;
    let lo = 0, hi = g.lefts.length - 1;
    while (lo < hi) {
      const mid = (lo + hi + 1) >> 1;
      if (g.lefts[mid]! <= at) lo = mid;
      else hi = mid - 1;
    }
    const act = g.acts[lo]!;
    light(g.byAct.get(act) ?? NONE);
    showBarPop(shownChart.acts[act]!, shownChart.total, e.clientX, e.clientY);
  };
  body.addEventListener("mousemove", (e) => {
    last = e;
    if (queued) return;
    queued = true;
    requestAnimationFrame(update);
  });
  body.addEventListener("mouseleave", () => {
    last = null;
    light(NONE);
    hideBarPop();
  });
}
export function wireDistribution(root: HTMLElement): void {
  const body = root.querySelector<HTMLElement>(".c.distbody");
  if (body) wireBarHover(body);
}
