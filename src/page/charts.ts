/** The damage distribution charts: pies, the team bar chart, and their hover wiring. */
import { Substat } from "../echoes/substats.js";
import type { ChainGroup, ResolvedSnapshot } from "../engine/score/result.js";
import { Type, TAG_NAME, NODE_NAME, Input, Cast } from "../engine/def/stats.js";
import { atDelays } from "../engine/def/actiondef.js";
import type { Subtype } from "../engine/def/stats.js";
import { TUNE_BREAK_ENEMY } from "../resonators/tunebreak.js";
import { loadoutName } from "../solve/solver.js";
import type { TeamRun } from "../solve/teamrun.js";
import { fmt } from "./display.js";
import { esc, lazyPop } from "./dom.js";
import { lift } from "./layer.js";
import { iconOf } from "./icons.js";
import { eachHit } from "./popovers.js";
import { SUBSTAT_LABEL } from "./substatvalue.js";
import type { SubstatGain } from "./substatvalue.js";

/* --------------------------------------------------------------------- damage distribution */
/** One wedge of a pie. `color: null` draws no wedge at all — the node pie's own share of damage
 *  that carries no node, left as a gap in the circle rather than a slice of its own. */
interface Slice { label: string; value: number; color: string | null; }
/** A resonator's two pies over the whole fight. */
interface PieCell { total: number; types: Slice[]; nodes: Slice[]; }
/** The team's damage over time: every hit on a time axis, and the actions that led it. */
interface TeamChart { total: number; bars: Bar[]; acts: BarAction[]; }
/** One hit of the rotation, in the order it was cast, the real frames its press played, and which
 *  of the figure's actions it is. */
interface Bar { dmg: number; frames: number; color: string; act: number; }
/** One action's whole contribution to a figure, folded over every cast of it. */
interface BarAction { name: string; color: string; dmg: number; casts: number; }
/** The label the team's own row wears. */
export const TEAM_ROW = "Team Total";
/**
 * A slice's colour, struck off the resonator's own rather than out of a table: the biggest slice
 * wears their colour exactly, and each one after it — that is, each step round the pie — is turned
 * an even share of the wheel further on, so no two are alike however many there are. The lift
 * alternates the lightness either side of theirs on top of that, which keeps neighbours apart even
 * where the turn is small (a pie of ten) or the colour too grey for a turn to show (the enemy's).
 *
 * Full strength, the resonator's own saturation: what takes the wedges back off the page is the
 * opacity index.css draws them at — as far down as the ranking's own bands are mixed, so the two
 * panes carry one weight — which leaves the leader pointing at each one at full strength.
 */
function sliceColor(base: string, i: number, n: number): string {
  const [h, sat, l] = toHsl(base);
  const lift = i === 0 ? 0 : (i % 2 ? 8 : -8);
  return `hsl(${((h + (i * 360) / n) % 360).toFixed(1)} ${sat.toFixed(1)}%`
    + ` ${Math.min(92, Math.max(22, l + lift)).toFixed(1)}%)`;
}
/** `#rrggbb` as `[hue, saturation, lightness]` — the resonator colours are all written as hex. */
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
/** Subtype first, so a coordinated Liberation reads "Coordinated Liberation" — the Subtype qualifies
 *  the Type the way an adjective qualifies its noun, not the other way round. */
const typeLabel = (type: Type | null, subtype: Subtype | null): string => [subtype, type].filter((t): t is Type
  | Subtype => t !== null).map((t) => TAG_NAME[t]).join(" ") || "Untyped";
/** One figure's two breakdowns. The type key is the Type and Subtype bits in one word, which is
 *  what they already are (stats.ts's tag bands) — the effective Type an override left, since
 *  that is the type the hit was actually paid as. */
function distCell(lines: ChainGroup[], slot: string, hue: string): PieCell {
  const types = new Map<number, Slice>();
  const nodes = new Map<number, Slice>();
  let total = 0;
  let nodeless = 0;
  eachHit(lines, slot, (snap, avg) => {
    total += avg;
    // A status ladder carries Status on top of its own Subtype — the Subtype is the whole name anyone
    // reads it by, so Status drops out and the hit wears that status's own alone shade.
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

  // a rotation marker — a swap, a start-of-combat, an intro placeholder — is a line of the log with
  // no damage and no type of its own, and has no wedge to show for it
  // biggest first, which is both the order they are drawn in and the order they are coloured in
  const ranked = (by: Map<number, Slice>): Slice[] => {
    const out = [...by.values()].filter((v) => v.value > 0).sort((a, b) => b.value - a.value);
    for (const [i, slice] of out.entries()) slice.color = sliceColor(hue, i, out.length);
    return out;
  };
  const gap: Slice[] = nodeless > 0 ? [{ label: "None", value: nodeless, color: null }] : [];
  return { types: ranked(types), nodes: [...ranked(nodes), ...gap], total };
}
/**
 * Wedges anticlockwise from twelve o'clock, colour alone dividing them, every one named off a
 * leader that runs out at the wedge's own angle and turns horizontal at the rail. The biggest is
 * drawn first, so it is the one that opens to the left. Swept over the cell's
 * whole total rather than over the slices, so a node pie whose slices fall short of it leaves the
 * rest of the circle unpainted — and that open share is led out and named like any other.
 *
 * A wedge and its own leader are one group: hovering the wedge slides the wedge out, and the
 * leader redraws with only its rim end following — the far end stays pinned to its label, so the
 * line stretches rather than sliding off the words it points at.
 */
function pieSvg(slices: Slice[], total: number): string {
  // Sized to the half of the row it gets, so it draws at very near 1:1 rather than being scaled
  // down into it — wide enough that a leader's label clears the pie beside it (index.css pays for
  // that width by holding the row to a minimum, which is what sets the table's own width).
  // One frame for every pie on the team, not one sized to each member's own labels: a frame that
  // grew with the longest label drew the same pie at anything from 77 to 126 real pixels depending
  // on who was selected, and moved its title with it. `rail` is the room each side is given for a
  // label — enough for the longest that can't be wrapped ("Liberation (74.9%)") — and the rest of
  // the frame is the pie, which is therefore the same size for everyone.
  // The share drops under its own name rather than running on after it, which is what keeps the
  // frame near the shape of the space it is drawn into: a rail wide enough for "Liberation (78.6%)"
  // on one line made the frame twice as wide as it was tall, so it scaled to the pane's width and
  // left the height under it empty. Stacked, the frame is about 8:5 like the pane, and the same
  // pane draws it half again as big.
  // The label type is the svg's own, so the rail below is measured in the size the labels are
  // actually set in — sans runs about 0.515em a glyph, the mono share about 0.6 — rather than
  // against a size index.css could drift away from.
  const font = 20, glyph = font * 0.515, mono = font * 0.6;
  // the rail holds the longest line a wrap can leave standing, and the share under it
  const rail = Math.ceil(Math.max(11 * glyph, 8 * mono));
  const r = 120, lead = 28, lh = Math.round(font * 1.06), pitch = lh + 4;
  const width = 2 * (rail + r + lead + 19);
  // Transition to the shape of the half-row it is drawn into (about 8:5), not to the tallest label stack
  // that could ever turn up: sized off the stack the frame came out twice as deep as the pane and
  // the row grew to hold the empty part. At this depth a column still takes seven labels, where the
  // most any figure has actually shown is four.
  const height = Math.max(2 * r + 34, Math.round(width * 0.6));
  const cx = width / 2;
  const cy = height / 2;
  const f = (n: number): string => n.toFixed(2);
  const pct = (s: Slice): string => `(${fmt(s.value / total * 100, 1)}%)`;

  // A label long enough to widen the frame reads on two lines instead of one long rail — the rail
  // is the whole of what the frame has to be wide enough for, so wrapping "Coordinated Liberation"
  // is what buys the pie beside it its own room. Split where the longer of the two lines comes out
  // shortest; a single word has nowhere to break and stays as it is.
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

  // Where a wedge that far round the pie sits: twelve o'clock turned an eighth of a turn — 45° —
  // clockwise, and anticlockwise from there, so the biggest wedge opens to the left of it.
  const angle = (turn: number): number => (1 / 8 - 0.25 - turn) * Math.PI * 2;

  // where each wedge starts, and the angle its own leader runs out at
  let turn = 0;
  const arcs = slices.map((s) => {
    const from = turn;
    const share = s.value / total;
    turn += share;
    const a = angle(from + share / 2);
    // how far out of the circle this one slides when it is hovered, straight down its own angle
    return { s, from, share, a, ox: Math.cos(a) * 7, oy: Math.sin(a) * 7, side: Math.cos(a) >= 0 ? 1 : -1, y: 0 };
  });

  // a label's own lines: its name, wrapped where it has to be, and its share under it
  const linesFor = (s: Slice): string[] => [...linesOf(s.label), pct(s)];
  const boxH = (l: (typeof arcs)[number]): number => linesFor(l.s).length * lh;
  const point = (a: number, rad: number): [number, number] => [cx + rad * Math.cos(a), cy + rad * Math.sin(a)];

  // labels down each side in the order their wedges stand, pushed apart to the pitch off the top
  // and then held off the floor — so a run of thin slices spreads rather than piling up
  for (const side of [1, -1]) {
    const column = arcs.filter((l) => l.side === side).sort((a, b) => Math.sin(a.a) - Math.sin(b.a));
    // `y` is the middle of the label's own box, one line tall or two, so each pass walks the box's
    // near edge and leaves `pitch - lh` of air between one box and the next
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
    // stroked in its own colour as well as filled: the fill is faint, the edge is what reads
    const paint = ` fill="${s.color}" stroke="${s.color}"`;
    if (share > 0.999) return `<circle class="wedge" cx="${cx}" cy="${f(cy)}" r="${r}"${paint}/>`;
    const [x0, y0] = point(angle(from), r);
    const [x1, y1] = point(angle(from + share), r);
    // sweep 0: the arc runs the way the angles do, which here is anticlockwise
    return `<path class="wedge" d="M${cx},${f(cy)} L${f(x0)},${f(y0)}`
      + ` A${r},${r} 0 ${share > 0.5 ? 1 : 0},0 ${f(x1)},${f(y1)} Z"${paint}/>`;
  };

  // One curve rather than a bend: it leaves the rim at the wedge's own angle and eases round to
  // meet the rail level, so a label pushed well off its natural line still reads as pointing at its
  // own slice. The two handles are what hold those two tangents.
  //
  // `--d-out` is the same curve with its rim end — and the handle holding that end's tangent —
  // moved out by the wedge's own offset; index.css swaps to it on hover, and the two interpolate
  // because they are the same two commands either way.
  const leader = ({ s, a, side, y, ox, oy }: (typeof arcs)[number]): string => {
    const [px, py] = point(a, r);
    const [bx, by] = point(a, r + lead - 14);
    const out = cx + side * (r + lead);
    const tail = `${f(out - side * 30)},${f(y)} ${f(out)},${f(y)}`;
    const curve = (dx: number,
      dy: number): string => `M${f(px + dx)},${f(py + dy)} C${f(bx + dx)},${f(by + dy)} ${tail}`;
    return `<path class="leader" d="${curve(0, 0)}" style="--d-out:path('${curve(ox, oy)}')"`
      + ` fill="none" stroke="${s.color ?? "var(--faint)"}" stroke-width="2" stroke-linecap="round"/>`;
  };

  const groups = arcs.map((arc, i) => `<g class="slice" style="--ox:${f(arc.ox)}px;--oy:${f(arc.oy)}px;--i:${i}">`
    + `${wedge(arc)}${leader(arc)}</g>`).join("");

  // Every line carries the rail's own `x`, which is what starts it as a chunk of its own — without
  // it a second line would run on from where the first ended rather than sitting under it.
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
/**
 * The team's own figure: every hit of the sections it covers, in cast order and in its caster's
 * colour, each pointing at the action it came from, folded over every cast of it for the hover.
 */
export function teamCell(sections: ChainGroup[][], slotHue: Map<string, string>): TeamChart {
  const bars: Bar[] = [];
  const acts: BarAction[] = [];
  const by = new Map<string, number>();
  let total = 0;
  sections.forEach((lines) => {
    // an OFF_FIELD action or an Outro outside a field dealing under 2% of its own section is noise on
    // the axis: its hits still count toward the total, they just take no bar
    let own = 0;
    const field = new Map<string, number>();
    eachHit(lines, null, (snap, avg) => {
      own += avg;
      if (snap.action.input !== Input.Background && snap.action.cast !== Cast.Outro) return;
      const key = `${snap.slot} ${snap.action.name}`;
      field.set(key, (field.get(key) ?? 0) + avg);
    });
    // the action a bar counts toward: a dash-cancel, a swap-out and a Unison outro are the same press
    // as the cast they came from, so they fold with it rather than as a form of their own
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
      // a field's window (a turret, coordinated attacks) is one bar where its summary row sits, under
      // the cast that opened it; its hits count toward the total as their own lines
      if (line.aggregate) {
        if (line.avg <= 0) continue;
        const at = actOf(line.snap, line.avg);
        bars.push({ dmg: line.avg, frames: 0, color: acts[at]!.color, act: at });
        continue;
      }
      eachHit([line], null, (snap, avg) => {
        // A swap, a start of combat, a field going up, a triggered line that lands nothing: an action
        // of the log with no damage to show. It takes no slot on the axis either — a run of them is
        // what used to read as a hole in the chart.
        if (avg <= 0) return;
        total += avg;
        if (line.fieldKey !== undefined) return;
        if ((field.get(`${snap.slot} ${snap.action.name}`) ?? Infinity) < own * 0.02) return;
        const at = actOf(snap, avg);
        // real frames, time stop and all: a press played off field (an Outro, a summon) runs its whole
        // animation, the rest their time on field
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
/** Every hit in the order it was cast, one bar each — the shape of the rotation rather than a
 *  total. Nothing is named on it: the bars are read against each other, not off a scale. */
function barChart(bars: Bar[]): string {
  const width = 480, height = 210, left = 2, right = 2, top = 10, foot = 12;
  const plotW = width - left - right, plotH = height - top - foot;
  const f = (n: number): string => n.toFixed(2);
  const peak = Math.max(...bars.map((b) => b.dmg));
  // a bar's share of the axis is its press's frames, over a floor of a second that keeps a hit with
  // none (a summon's, an Outro's) readable
  const weights = bars.map((b) => Math.max(b.frames, 60));
  const unit = plotW / weights.reduce((a, w) => a + w, 0);
  // a lit bar's fill: its colour brightened by 1.35, the way a CSS brightness() filter would read
  // without the filter's repaint, which dragged on every hover move
  const lit = (hex: string): string => `#`
    + `${[1, 3, 5].map((k) => Math.min(255, Math.round(parseInt(hex.slice(k, k + 2), 16) * 1.35)).toString(16)
      .padStart(2, "0")).join("")}`;
  let x = left;
  const rects = bars.map((b, i) => {
    const h = (b.dmg / peak) * plotH, slot = weights[i]! * unit;
    const rect = `<rect data-act="${b.act}" x="${f(x)}" y="${f(top + plotH - h)}"`
      + ` width="${f(Math.max(slot * 0.9, 0.6))}" height="${f(h)}" fill="${b.color}" style="--lit:${lit(b.color)}"/>`;
    x += slot;
    return rect;
  }).join("");
  // Drawn to whatever box the pane leaves rather than to its own ratio — a chart held to 480:210
  // left the pane's slack empty. Nothing here is a shape
  // that stretching would lie about: the bars are the figures, and the axis holds its own weight
  // (`non-scaling-stroke`) instead of thickening with the box.
  return `<svg class="bars" viewBox="0 0 ${width} ${height}" preserveAspectRatio="none" role="img">`
    + `<line class="axis" `
      + `vector-effect="non-scaling-stroke" x1="${left}" y1="${top + plotH}" x2="${width - right}" y2="`
        + `${top + plotH}"/>`
    + rects
    + `</svg>`;
}
/** `.chartwrap` is what the drawing is sized against rather than the drawing itself: an svg with a
 *  viewBox asks for the height its own ratio comes to, which would otherwise set the row's. */
export function teamChart(chart: TeamChart): string {
  if (chart.total <= 0) return `<p class="nodist">No damage.</p>`;
  shownChart = chart;
  return `<figure class="piefig"><figcaption>Team Damage Over Time</figcaption>`
    + `<div class="chartwrap">${barChart(chart.bars)}</div></figure>`;
}
/** The team chart on show, which its bars' hover reads their actions back off. */
let shownChart: TeamChart | null = null;
/** The Resonator heading row Node Priority and Substat Value share: each member's icon and name. */
const memberHead = (run: TeamRun): string => `<div class="rtrow rthead"><div class="c lbl">Resonator</div>`
  + run.members.map((m, i) => `<div class="c mem" style="--mem:${m.color}">`
    + `${iconOf(m.loadout.resonator)}${esc(loadoutName(m.loadout, run.combo[i]!.sequence || undefined))}</div>`)
      .join("")
  + `</div>`;
/** What one roll of each substat is worth to each member, as a bar chart: the y axis (share of the
 *  team total) down the label column, shared by every member's own run of bars beside it. `gains`
 *  null while they are still being worked out (substatvalue.ts). */
export function substatValueTable(run: TeamRun, gains: SubstatGain[][] | null): string {
  const wrap = (body: string): string =>
    `<div class="rtable memcols substatval" style="--cols:${run.members.length}">${memberHead(run)}${body}</div>`;
  const note = (text: string): string =>
    wrap(`<div class="rtrow"><div class="c tbdbody"><p class="nodist">${text}</p></div></div>`);
  if (run.error !== undefined) return note("No values: this team's fight stops before it finishes.");
  if (!gains) return note("Calculating…");
  // a stat moving the total by under a point of damage is the sum's own rounding, not a gain
  const shown = gains.map((own) => own.filter((g) => Math.abs(g.dmg) >= 1));
  const all = shown.flat().map((g) => g.pct);
  if (!all.length) return note("No substat changes the team's damage.");
  // round ticks over the range, which takes in zero
  const lo = Math.min(0, ...all), hi = Math.max(0, ...all);
  const raw = (hi - lo) / 4, mag = 10 ** Math.floor(Math.log10(raw)), n = raw / mag;
  const step = (n <= 1 ? 1 : n <= 2 ? 2 : n <= 2.5 ? 2.5 : n <= 5 ? 5 : 10) * mag;
  // a sliver under zero (a roll whose loss gains a hair) runs the axis past 0 without a tick of its own;
  // the top is the tallest bar with half a percentage point over it, ticks only as far as that
  const floor = Math.floor(lo / step + 1e-9) * step, t1 = hi + 0.5;
  const t0 = lo < 0 && -lo < step / 4 ? lo : floor;
  const first = Math.ceil(t0 / step - 1e-9) * step;
  const ticks = Array.from({ length: Math.floor((t1 - first) / step + 1e-9) + 1 }, (_, k) => first + k * step);
  const digits = step < 0.1 ? 2 : step < 1 ? 1 : 0;
  const at = (v: number): number => ((v - t0) / (t1 - t0)) * 100;
  const grid = ticks.map((t) =>
    `<span class="svgrid${Math.abs(t) < 1e-9 ? " zero" : ""}" style="bottom:${at(t)}%"></span>`).join("");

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

/** Each member's damage by type and by node over all four rotations: a column per member under
 *  their name, as Equipment lays them out, the two pies a row each filling the pane's height. */
export function distributionTable(run: TeamRun, lines: ChainGroup[][]): string {
  const flat = lines.flat();
  const cells = run.members.map((m) => distCell(flat, m.name, m.color));
  const pieRow = (label: string,
    slices: (c: PieCell) => Slice[]): string => `<div class="rtrow pierow"><div class="c lbl">${label}</div>`
    // each slice's name and share, for a copied block (detailcopy.ts's `distCopy`)
    + cells.map((c) => `<div class="c piecell" `
      + `data-slices="${esc(JSON.stringify(c.total > 0 ? slices(c)
        .map((s) => [s.label, `${fmt((s.value / c.total) * 100, 1)}%`]) : []))}">${c.total > 0
        ? `<div class="chartwrap">${pieSvg(slices(c), c.total)}</div>` : `<p class="nodist">No damage.</p>`}</div>`)
          .join("")
    + `</div>`;
  return `<div class="rtable memcols distpies" style="--cols:${run.members.length}">`
    + `${memberHead(run)}${pieRow("Damage", (c) => c.types)}${pieRow("Node", (c) => c.nodes)}</div>`;
}
/** The popup a hovered bar opens at the cursor: its action's colour bar and wash, the name with
 *  every cast of it summed, and its share of the figure the chart is for. One, made on first use;
 *  rebuilt and measured only when the action changes, and otherwise just moved. */
let barPop: HTMLElement | null = null;
let barPopAct: BarAction | null = null, barPopSize = { width: 0, height: 0 };
function showBarPop(act: BarAction, total: number, x: number, y: number): void {
  if (!barPop) {
    barPop = document.createElement("div");
    barPop.className = "barpop";
    // once: it ranks over everything that floats, so nothing lifted later covers it (layer.ts)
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
  // its bottom-right corner on the pointer, or its bottom-left where the viewport runs out first
  const { width, height } = barPopSize;
  barPop.style.left = `${x - width < 0 ? x : x - width}px`;
  barPop.style.top = `${y - height}px`;
}
const hideBarPop = (): void => {
  if (!barPop) return;
  barPop.hidden = true;
  barPopAct = null;
};
/** A chart's bars as the hover reads them, read off the svg once: each bar's left edge in view units,
 *  its action, and every bar of each action. */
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
/** Hovering the chart: the bar under the cursor's own column (the bars are too thin to aim at),
 *  every bar of the same action lit, and the popup for that action — one update a frame. */
function wireBarHover(body: HTMLElement): void {
  // keyed on the bars themselves, which a redrawn chart (another figure clicked) never shares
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
    // the column under the cursor is the bar: its own slot runs from its left edge to the next's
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
/** The team chart's bar hover. */
export function wireDistribution(root: HTMLElement): void {
  const body = root.querySelector<HTMLElement>(".c.distbody");
  if (body) wireBarHover(body);
}
