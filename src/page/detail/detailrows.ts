/** The detail page's action log: one row per press, its gauges and bars, and the ER requirement lines. */
import { RATE_SECTIONS, fmtPctCell, PAD_DIGITS_COLUMNS, fmt, digitsOf, GROUPED_COLUMNS, fmtPct, clockAt } from "../display.js";
import type { RawRow } from "../display.js";
import { RESOURCE_COLUMN } from "../report.js";
import type { Report, Column, ReportRow, ReportPart } from "../report.js";
import { ER_TOLERANCE } from "../../engine/state/gauges.js";
import type { Gear } from "../../engine/def/gear.js";
import type { ChainGroup, ResolvedSnapshot } from "../../engine/score/result.js";
import { menuStats } from "../../engine/state/setup.js";
import { Genre, SCALING_NAME, Resource, RESOURCE_NAME, CONCERTO_UNIT, ENERGY_UNIT, statLabel, Stat } from "../../engine/def/stats.js";
import { ENEMY_MAX_OFFTUNE, TUNE_BREAK_ENEMY } from "../../engine/def/tunebreak.js";
import { hitsOf, erRollsFor } from "../../solve/teamrun.js";
import type { TeamRun } from "../../solve/teamrun.js";
import { esc, lazyPop } from "../ui/dom.js";
import { FALLBACK_HUE, detailFor } from "../model.js";
import { infoPopover, framesPopover, buffsPopover, hitsPopover, popover } from "../ui/popovers.js";

/* ------------------------------------------------------------------------------ action log */
const BUFF_UNDERLINE_COLUMNS = new Set(["mv", "energy", "concerto", "offtune"]);
export const RUNNING_COLUMNS = new Set(["concerto", "energy", "offtune"]);
const isRunning = (key: string): boolean => RUNNING_COLUMNS.has(key) || key.startsWith("gauge:");
/** A grid track: the column's character width times --cw, plus the cell padding. */
export const colWidth = (c: Column): string => {
  const num = c.align === "left" ? 0 : 1;
  return `calc(var(--cw) * ${c.width ?? 0} + var(--cpad) + var(--npad) * ${num})`;
};
function cell(col: Column, { cls = [], html = "", pop = "", style = "", attr = "" }: { cls?: string[]; html?: string;
    pop?: string; style?: string; attr?: string; } = {}): string {
  const classes = ["c", col.align === "left" ? "" : "num", ...cls].filter(Boolean).join(" ");
  return `<span class="${classes}"${style ? ` style="${style}"` : ""}${attr}${pop}>${html}</span>`;
}
/** One row of the log. A running column is blank where the row left it exactly as it came in
 *  (`before:`), unless something fed it; `buffed` underlines a cell a buff actually moved, or a
 *  counter whose before + moved ≠ after (set outright: an outro's wipe, a clamped gauge). */
function stepRow(
  columns: Column[], row: ReportRow | ReportPart, slotHue: Map<string, string>, gearByMember: Map<string, Gear[]>,
  { part = false, caret = true, bars = null }: { part?: boolean; caret?: boolean; bars?: Bars | null; } = {}
): string {
  const snap = "line" in row ? row.line.snap : row.snap;
  const aggregate = "line" in row && !!row.line.aggregate;
  return columns.map((col) => {
    if (!bars || aggregate || !(col.key === FORTE_KEY || RUNNING_COLUMNS.has(col.key))) {
      return cell(col, cellParts(col, row, slotHue, gearByMember, part, caret));
    }
    // the resource view: each running figure over a bar of its own, filled to the gauge's cap
    if (col.key !== FORTE_KEY) {
      const p = cellParts(col, row, slotHue, gearByMember, part, caret);
      const cap = col.key === "energy" ? bars.energyCap.get(snap.member) ?? 0 : col.key === "concerto" ? CONCERTO_CAP
        : OFFTUNE_CAP;
      return cell(col, { cls: ["barcell"], attr: p.attr, pop: p.pop,
        html: barHtml([{ color: BAR_COLOR[col.key]!, fill: Number(row.raw[col.key]) / cap, text: p.html,
        cls: p.cls }]) });
    }
    // ...and the forte column: the member's own gauges sharing its width evenly, each in their colour
    const hue = slotHue.get(snap.member) ?? FALLBACK_HUE;
    const gauges = bars.forte.get(snap.member) ?? [];
    return cell(col, {
      cls: ["barcell"], html: barHtml(gauges.map(({ key, cap }) => {
        const name = key.slice("gauge:".length);
        const p = cellParts({ ...bars.gauge, key, label: name, full: name }, row, slotHue, gearByMember, part, caret);
        return { color: hue, fill: Number(row.raw[key]) / cap, text: p.html, cls: p.cls, pop: p.pop };
      }))
    });
  }).join("");
}
/** One column's cell content: its figure, classes, panel and data. A running column is blank where
 *  the row left it as it came in. */
function cellParts(
  col: Column, row: ReportRow | ReportPart, slotHue: Map<string, string>, gearByMember: Map<string, Gear[]>,
    part: boolean, caret: boolean
): { cls: string[]; html: string; pop: string; style: string; attr: string; } {
  {
    const v = row.raw[col.key];
    const sources = row.sources[col.key];
    // a resource cell carries its balance and the one the row was entered on, blank or not, for
    // the block a press runs down the column to read the gain over (`blockPanel`) — except where
    // the balance is the row's own spend rather than a step in the run: an Outro spends concerto,
    // the Tune Break takes the whole off-tune bar, and a block read across either would say so
    let attr = "";
    if (isRunning(col.key)) {
      if ("line" in row && row.line.aggregate) return { cls: [], html: "", pop: "", style: "", attr: "" };
      const act = ("line" in row ? row.line.snap : row.snap).action, cast = act.genre;
      // a Tune Break's response casts as one too, but only the break drains the bar
      const spend = col.key === "offtune" ? cast === Genre.TuneBreak && act.castOfftune < 0
        : col.key === "energy" ? act.castEnergy < 0
          : col.key === "concerto" && cast === Genre.Outro;
      const before = Number(row.raw[`before:${col.key}`]) || 0;
      if (!spend) attr = ` data-val="${Number(v) || 0}" data-before="${before}"`;
      // energy's block total reads what each row's own press generated, unbuffed: no ER, nothing shared
      if (!spend && col.key === "energy") attr += ` data-gen="${Number(row.raw["gen:energy"]) || 0}"`;
      const fed = (sources ?? []).some((r) => !RATE_SECTIONS.has(r.section ?? ""));
      const moved = (raw: typeof row.raw): boolean => Math.abs((Number(raw[col.key]) ||
        0) - (Number(raw[`before:${col.key}`]) || 0)) >= 1e-9;
      // a group shows a gauge only where one of its own presses moved it: off-tune and shared energy
      // also move between them, off another member's hits
      const blank = "parts" in row && row.parts.length
        ? !row.parts.some((p) => moved(p.raw) || (p.sources[col.key] ?? []).some((r) => !RATE_SECTIONS.has(r.section ??
          "")))
        : !fed && !moved(row.raw);
      if (blank) return { cls: [], html: "", pop: "", style: "", attr };
    }
    const cls: string[] = [];
    if (col.key === "action") cls.push(part ? "name" : "action");
    if (col.key === "avg") cls.push("avg");
    if (col.key === "member") cls.push("member");
    if (BUFF_UNDERLINE_COLUMNS.has(col.key) && row.buffed.has(col.key)) cls.push("buffed");
    // a gauge this cast wipes before its own delta lands — the panel carries the CLEAR row that
    // says so (display.ts), and the underline is what points at it
    if (col.key.startsWith("gauge:") && Number(row.raw[`clear:${col.key}`])) cls.push("buffed");
    // every bar alike: outside the cast's condition, or left below empty
    if (isRunning(col.key) && Number(row.raw[`short:${col.key}`])) cls.push("negative");

    const text = (col.percent && typeof v === "number" ? `${fmtPctCell(v, col.key, PAD_DIGITS_COLUMNS.has(col.key))}%`
      : esc(fmt(v, digitsOf(row.raw, col), PAD_DIGITS_COLUMNS.has(col.key), GROUPED_COLUMNS.has(col.key))));
    let html = sources && text ? `<span class="has">${text}</span>` : text;
    if (col.key === "action" && caret && !part && "parts" in row && row.parts.length) {
      html = `${html}<span class="caret">▸</span>`;
    }
    const tag = col.key === "action" ? String(row.raw["tag:action"] ?? "") : "";
    // the tag's own box, coloured by where the cut fell (`tagOf()`): its panel names the timing meant
    if (tag) {
      const kind = String(row.raw["tagkind:action"] ?? "cancel"), note = String(row.raw["tagnote:action"] ?? "");
      const tagPop = lazyPop(`<span class="pop note">${esc(note)}</span>`);
      html = `<span class="ctag ctag-${kind}"${tagPop}>${esc(tag.toUpperCase())}</span>${html}`;
    }
    const suffix = col.key === "mv" && row.scaling !== null ? ` ${SCALING_NAME[row.scaling]}` : "";
    // the frame column counts from where the row's press, or its group's first, was cast: on the real timer, so
    // frames inside a time stop still count
    const start = Math.min(...("line" in row ? (row.line.members?.length ? row.line.members : [row.line.snap])
      : [row.snap]).map((s) => s.realStarts));
    let pop = "";
    if (col.key === "action") {
      // a group's name is its expand control, no panel
      const group = "parts" in row && row.parts.length > 0;
      pop = group ? "" : infoPopover(row.info, slotHue);
    } else if (col.key === "time") {
      const snaps = "line" in row ? (row.line.members?.length ? row.line.members : [row.line.snap]) : [row.snap];
      pop = framesPopover(snaps);
    } else if (col.key === "member") {
      const snap = "line" in row ? row.line.snap : row.snap;
      const gear = gearByMember.get(snap.member) ?? [];
      pop = buffsPopover(snap.member, gear, snap.heldLocal, snap.heldGlobal, snap.heldEnemy, slotHue);
    } else if (col.key === "avg") {
      pop = text ? hitsPopover(row.hits, slotHue, start) : "";
    } else if (text) {
      // a running counter's panel foots to what this action moved it by, not the balance
      pop = popover(col, sources, row.raw[`moved:${col.key}`] ?? v, slotHue, suffix,
        String(row.raw[`empty:${col.key}`] ?? ""), start);
    }

    // the name wears the row's hue: the enemy's gray on a Tune Break, though it names who was on field
    const mem = col.key === "member" ? rowHue("line" in row ? row.line.snap : row.snap, slotHue)
      : slotHue.get(String(v)) ?? FALLBACK_HUE;
    const style = col.key === "member" ? `--mem:${mem}`
      : col.key === "avg" ? `--mem:${slotHue.get(String(row.raw["member"] ?? "")) ?? FALLBACK_HUE}` : "";
    // the figure itself, unformatted, for the run a press down the column adds up (`blockPanel`)
    if (col.key === "avg" && typeof v === "number") attr = ` data-avg="${v}"`;
    // ...and the frames the row's presses took, for the time a block of them spent
    if (col.key === "time") {
      const snaps = "line" in row ? (row.line.members?.length ? row.line.members : [row.line.snap]) : [row.snap];
      // time off the field isn't the fight's: a press made by someone not on field adds none of its
      // own frames, though the swap frames a handoff row carries are the fight's all the same
      const frames = snaps.reduce((n, s) => n + (s.active ? s.frames : 0) + (s.swapFrames ?? 0), 0);
      attr = ` data-frames="${frames}"`;
    }
    return { cls, html, pop, style, attr };
  }
}
/* ------------------------------------------------------------------------------ resource bars */
/** The resource view's single forte column, standing in for every gauge column. */
export const FORTE_KEY = "forte";
export const GAUGE_KEYS = [Resource.Forte1, Resource.Forte2, Resource.Forte3, Resource.Forte4,
  Resource.Forte5].map((r) => `gauge:${RESOURCE_NAME[r]}`);
const BAR_COLOR: Record<string, string> = {
  concerto: "var(--concerto)", energy: "var(--energy)", offtune: "var(--offtune)",
};
const CONCERTO_CAP = 10000 / CONCERTO_UNIT, OFFTUNE_CAP = ENEMY_MAX_OFFTUNE / 10000;
/** What the bars need: each member's energy cap, the forte gauges they use with each one's cap,
 *  and a gauge column to format any of the five by. */
export interface Bars {
  energyCap: Map<string, number>;
  forte: Map<string, { key: string; cap: number; }[]>;
  gauge: Column;
}
/** Every gauge each member uses in the report — capped, or ever off zero — with its cap; an
 *  uncapped gauge fills to the most it held. */
export function forteUse(report: Report): Map<string, { key: string; cap: number; }[]> {
  const seen = new Map<string, { caps: number[]; peak: number[]; }>();
  const read = (snap: ResolvedSnapshot, raw: Report["rows"][number]["raw"]): void => {
    const m = seen.get(snap.member) ?? { caps: [0, 0, 0, 0, 0], peak: [0, 0, 0, 0, 0] };
    seen.set(snap.member, m);
    GAUGE_KEYS.forEach((key, i) => {
      if (snap.maxForte[i]) m.caps[i] = snap.maxForte[i]! * snap.forteScale[i]!;
      m.peak[i] = Math.max(m.peak[i]!, Math.abs(Number(raw[key]) || 0));
    });
  };
  for (const row of report.rows) {
    if (row.line.aggregate) continue;
    read(row.line.snap, row.raw);
    for (const p of row.parts) read(p.snap, p.raw);
  }
  const out = new Map<string, { key: string; cap: number; }[]>();
  for (const [member, { caps, peak }] of seen) {
    const used = GAUGE_KEYS.flatMap((key, i) => (caps[i] || peak[i]! > 1e-9 ? [{ key, cap: caps[i] || peak[i]! }]
      : []));
    if (used.length) out.set(member, used);
  }
  return out;
}
/** Bars side by side, each filled to its share of its cap, its figure over it in its own colour. */
const barHtml = (bars: { color: string; fill: number; text: string; cls: string[]; pop?: string }[]): string =>
  `<span class="rbars">${bars.map((b) => `<span class="rbar${b.text ? "" : " empty"}" style="--bar:${b.color};--fill:`
    + `${Math.max(0, Math.min(1, b.fill || 0))}"${b.pop ?? ""}>`
    + `<span class="rfill"></span><span `
      + `class="rtext${b.cls.length ? ` ${b.cls.join(" ")}` : ""}">${b.text}</span></span>`).join("")}</span>`;

/** The hue a log row wears: its member's, but the enemy's gray on a Tune Break — nobody's damage,
 *  though it still names whoever was on field. */
const rowHue = (snap: ResolvedSnapshot, slotHue: Map<string, string>): string => snap.slot === TUNE_BREAK_ENEMY.name
  ? TUNE_BREAK_ENEMY.color : slotHue.get(snap.member) ?? FALLBACK_HUE;
/** An opened group's rows, each in its *own* member's hue (a follow-up can land on anybody). */
function partRows(
  columns: Column[], parts: ReportPart[], slotHue: Map<string, string>, gearByMember: Map<string, Gear[]>,
  fieldOf: Map<ResolvedSnapshot, number>, bars: Bars | null
): string {
  return parts.map((p) => {
    const hue = rowHue(p.snap, slotHue);
    const field = fieldOf.get(p.snap);
    const mark = field === undefined ? "" : ` data-fh="${field}"`;
    return `<div class="r${p.short ? " short" : ""}" style="--m:${hue}"${mark}>`
      + `${stepRow(columns, p, slotHue, gearByMember, { part: true, bars })}</div>`;
  }).join("");
}
/** Where a loop begins: a short row of the table's own columns, LOOP n centred in the action one. Not selectable
 *  (`.loop`). */
const loopBar = (columns: Column[],
  n: number): string => `<div class="step loopbar" aria-hidden="true"><div class="r short loop">`
  + columns.map((c) => cell(c, { cls: c.key === "action" ? ["action"] : [], html: c.key === "action" ? `LOOP ${n}`
    : "" })).join("")
  + `</div></div>`;
/** The whole team's rotation as one grid. A group's block holds its parts (shown open) and its
 *  spill follow-ups (shown closed); a field's summons swap with its summary row by a stylesheet
 *  keyed on the summary's checkbox, since they are scattered through the section. */
export function rotationTable(report: Report, slotHue: Map<string, string>, gearByMember: Map<string, Gear[]>,
    starts: Map<number, number>, bars: Bars | null): string {
  const columns = report.columns;
  const cols = columns.map(colWidth).join(" ");
  // the resources' headings sit centred over their bars
  const head = columns.map((c) => cell(c, { html: esc(c.label), cls: RESOURCE_COLUMN(c.key) || c.key === FORTE_KEY
    ? ["rhead"] : [] })).join("");

  const fieldIds = new Map<string, number>();
  const fieldId = (key: string): number => {
    const seen = fieldIds.get(key);
    if (seen !== undefined) return seen;
    fieldIds.set(key, fieldIds.size);
    return fieldIds.size - 1;
  };
  const fieldOf = new Map<ResolvedSnapshot, number>();
  for (const row of report.rows) {
    const line = row.line;
    if (line.fieldKey === undefined || line.aggregate) continue;
    const id = fieldId(line.fieldKey);
    for (const snap of hitsOf(line)) fieldOf.set(snap, id);
  }

  const out: string[] = [];
  let spilling = false;
  const closeBlock = () => { if (spilling) { out.push("</div></div>"); spilling = false; } };
  report.rows.forEach((row, i) => {
    const loop = starts.get(i);
    if (loop !== undefined) { closeBlock(); out.push(loopBar(columns, loop)); }
    const snap = row.line.snap;
    const hue = rowHue(snap, slotHue);
    const style = ` style="--m:${hue}"`;
    const cells = stepRow(columns, row, slotHue, gearByMember, { bars });
    const shortCls = row.short ? " short" : "";
    const key = row.line.fieldKey;
    const mark = key === undefined || row.line.aggregate ? "" : ` data-fh="${fieldId(key)}"`;
    if (row.line.aggregate) {
      closeBlock();
      const id = `fg${fieldId(key!)}`;
      out.push(`<div class="step chain"${style}>`
        + `<input class="tgl" type="checkbox" id="${id}">`
        + `<label class="r${shortCls}" for="${id}">${cells}</label>`
        + `</div>`);
      return;
    }
    if (row.line.spill && spilling) {
      if (row.parts.length) {
        const id = `x${i}`;
        out.push(`<div class="chain"${style}${mark}>`
          + `<input class="tgl" type="checkbox" id="${id}">`
          + `<label class="r${shortCls}" for="${id}">${cells}</label>`
          + `<div class="parts">${partRows(columns, row.parts, slotHue, gearByMember, fieldOf, bars)}</div>`
          + `</div>`);
        return;
      }
      out.push(`<div class="r${shortCls}"${style}${mark}>`
        + `${stepRow(columns, row, slotHue, gearByMember, { caret: false, bars })}</div>`);
      return;
    }
    closeBlock();
    if (!row.parts.length) {
      out.push(`<div class="step"${style}${mark}><div class="r${shortCls}">${cells}</div></div>`);
      return;
    }
    const id = `x${i}`;
    out.push(`<div class="step chain"${style}${mark}>`
      + `<input class="tgl" type="checkbox" id="${id}">`
      + `<label class="r${shortCls}" for="${id}">${cells}</label>`
      + `<div class="parts">${partRows(columns, row.parts, slotHue, gearByMember, fieldOf, bars)}</div>`
      + `<div class="spill">`);
    spilling = true;
  });
  closeBlock();

  const fieldRules = [...fieldIds.values()].map((n) => `.grid:has(#fg${n}:checked) .step[data-fh="${n}"]{display:block}`
    + `.grid:has(#fg${n}:checked) .r[data-fh="${n}"]{display:grid}`).join("");
  const totalRow = columns.map((c) => cell(c)).join("");

  return `<div class="gridwrap">${fieldRules ? `<style>${fieldRules}</style>` : ""}<div class="grid" `
    + `style="--cols:${cols}">
    <div class="r head">${head}</div><div class="headroom"></div>
    ${out.join("")}
    <div class="r totalrow">${totalRow}</div>
  </div></div>`;
}
/* ---------------------------------------------------------------------------------- energy */
/**
 * What each member's Liberations asked of their constant ER — the most any one of them wanted, which
 * the Energy Regen menu stat carries in its own label. Its colour says whether what the build wears
 * covers it.
 */
export function energyRequirements(run: TeamRun): Map<string, Map<string, string>> {
  const { needs } = detailFor(run);
  const erOf = erRollsFor(run.teamKey, run.members, run.combo);

  const cells = new Map<string, Map<string, string>>();
  run.members.forEach((m, idx) => {
    const own = new Map<string, string>();
    cells.set(m.name, own);
    const combo = run.combo[idx]!;
    const { bar, minEr, constant, gen } = needs.get(m.name)!;
    // One hover row per line — its label, its figure in a right-aligned column, then any note — a
    // requirement's figure green where the build's character screen covers it and red where it
    // falls short; the label carries the higher of them.
    const row = (what: string, figure: string,
      note = ""): string =>
      `<tr><td class="k">${esc(what)}</td><td class="v">${figure}</td><td class="n">${note}</td></tr>`;
    const line = (what: string, need: number, held: number): { html: string; met: boolean; } => {
      const met = need <= held + ER_TOLERANCE;
      return { met, html: row(what, `<span class="${met ? "need-met" : "need-miss"}">${fmtPct(need)}%</span>`, met
        ? "(Met)" : "(Not Met)") };
    };
    const tag = (need: number, met: boolean, lines: string[]): string => {
      const tip = lazyPop(`<span class="pop tip"><table>${lines.join("")}</table></span>`);
      return `<span class="erneed has"${tip}>> <span class="erreq ${met ? "er-met" : "er-under"}">`
        + `${fmtPct(need)}%</span></span>`;
    };
    if (bar != null || minEr) {
      const lines: { html: string; met: boolean; }[] = [];
      if (minEr) lines.push(line("Energy Regen requirement for kit", minEr, constant));
      if (bar != null) lines.push(line("Energy Regen requirement", bar, constant));
      // what went into the spend that asked it, before any ER: their own gen (flat gains in), then
      // each ally's half
      if (bar != null && gen) {
        const pt = (v: number): string => fmt(v / ENERGY_UNIT, 2, true);
        const gained = (text: string, v: number) => ({ met: true, html: row(text, pt(v)) });
        lines.push(
          gained(`${m.name} energy gen`, gen.hit + gen.flat),
          ...gen.shared.map(([ally, v]) => gained(`${ally} energy shared`, v)),
          gained("Total energy gen", gen.hit + gen.flat + gen.shared.reduce((n, [, v]) => n + v, 0))
        );
      }
      const need = Math.max(bar ?? 0, minEr);
      own.set(statLabel(Stat.ER), tag(need, need <= constant + ER_TOLERANCE, lines.map((l) => l.html)));
    }
    // and the kit's own Crit Rate minimum, against what the character screen shows
    const minCr = m.loadout.minCritRate;
    if (minCr) {
      const cr = menuStats(m.loadout.pieces(combo.weapon, combo.echo, combo.mainstat, combo.sequence,
        combo.matrix !== null, combo.highSubs, erOf[idx]!))
        .reduce((n, e) => n + (e.stat === Stat.CritRate ? e.value : 0), 0);
      const kit = line("Kit Crit Rate Requirement", minCr, cr);
      own.set(statLabel(Stat.CritRate), tag(minCr, kit.met, [kit.html]));
    }
  });

  return cells;
}
/* ------------------------------------------------------------------------------------ page */
/** Loop 1 alone: the full fight's own rows that hold its presses, their clock re-read from its first press. A field
 *  opened in the opener is left out with all its hits; one opened in Loop 1 keeps every hit, later loops' included. */
const loopReports = new WeakMap<TeamRun, Report>();
export function loopReport(run: TeamRun): Report {
  const seen = loopReports.get(run);
  if (seen) return seen;
  // a run fresh off a pick is untraced: detailFor re-runs it for the lines
  const full = detailFor(run).report;
  const [, loop = [], ...later] = run.rotationLines!;
  const opened = new Set(loop.filter((l) => l.aggregate).map((l) => l.fieldKey));
  const snapsOf = (l: ChainGroup): ResolvedSnapshot[] => (l.members?.length ? l.members : [l.snap]);
  const held = new Set([
    ...loop.filter((l) => l.aggregate || l.fieldKey === undefined || opened.has(l.fieldKey)),
    ...later.flat().filter((l) => !l.aggregate && l.fieldKey !== undefined && opened.has(l.fieldKey)),
  ].flatMap(snapsOf));
  const first = loop.find((l) => !l.aggregate);
  const origin = first ? Math.min(...snapsOf(first).map((s) => s.frame)) : 0;
  const clocked = <R extends { raw: RawRow; }>(r: R): R => ({ ...r, raw: { ...r.raw,
    time: clockAt(Number(r.raw["end:time"]) - origin) } });
  const rows = full.rows.filter((r) => snapsOf(r.line).some((s) => held.has(s)))
    .map((r) => ({ ...clocked(r), parts: r.parts.map(clocked) }));
  const total = rows.reduce((n, r) => n + (r.line.aggregate ? 0 : Number(r.raw.avg) || 0), 0);
  const report = { ...full, rows, total };
  loopReports.set(run, report);
  return report;
}
/** The columns the log's Resources view leaves to the Stats view (mv% shows in both). */
export const STAT_COLUMNS = new Set(["scaler", "dmgBonus", "amp", "cr", "cd", "effDef", "effRes", "dealt"]);
