/** `buildReport()`: a traced run's rows folded into the detail page's report — columns, rows and their parts. */
import type { ChainGroup, ResolvedSnapshot } from "../engine/score/result.js";
import { Input, RESOURCE_NAME, Cast } from "../engine/def/stats.js";
import { Timing } from "../engine/def/actiondef.js";
import type { Scaling, Type } from "../engine/def/stats.js";
import { tagOf, FORTE_GAUGES, rowValues, landedMv, putTag, clockAt, actionInfo, swappedIn, decimalsOf, fmtPctCell, PAD_DIGITS_COLUMNS, fmt, digitsOf, GROUPED_COLUMNS, gaugeSuffix } from "./display.js";
import type { RawRow, Sources, RowHit, InfoEntry, RowValues } from "./display.js";
import { cellChars, esc } from "./ui/dom.js";
import type { LogCell } from "./ui/dom.js";

/** A column the log's Resources view keeps (its gauges), its heading centred over their bars. */
export const RESOURCE_COLUMN = (key: string): boolean => key === "concerto" || key === "energy" || key === "offtune" ||
  key.startsWith("gauge:");

export interface Column {
  key: string;
  label: string;
  /** The heading its panel opens with — `label` is abbreviated to fit the grid. */
  full?: string;
  /** What `full` reads as when nothing feeds the column (the ignore column with no penetration). */
  fullEmpty?: string;
  /** No Total row of its own — atk/hp/def end on their Final section. */
  noTotal?: boolean;
  align?: "left";
  digits?: number;
  percent?: boolean;
  hideIfZero?: boolean;
  /** Character width, measured from what the report holds; page/detail.ts sizes grid tracks off it. */
  width?: number;
}

export interface ReportRow {
  line: ChainGroup;
  raw: RawRow;
  sources: Sources;
  buffed: Set<string>;
  hits: RowHit[];
  info: InfoEntry[];
  scaling: Scaling | null;
  short: boolean;
  parts: ReportPart[];
}
/** One member of a chain, shown indented under its own row. */
export interface ReportPart extends RowValues {
  info: InfoEntry[];
  type: Type | null;
  scaling: Scaling | null;
  isShown: boolean;
  short: boolean;
  /** Its own cast — a queued follow-up can land on anybody, so its held buffs are its own. */
  snap: ResolvedSnapshot;
}

export interface Report {
  columns: Column[];
  rows: ReportRow[];
  total: number;
}
/** The inputs a dash or jump cut puts in, by the cut press's `nextInput` (the tag's DASH/JUMP word). */
const DASH_INPUTS = new Set<Input>([Input.Dash, Input.SuccessfulDodge]);
const viaInputs = (next: Input): Set<Input> | null => (DASH_INPUTS.has(next) ? DASH_INPUTS : next === Input.Jump
  ? new Set([Input.Jump]) : null);
/** A press cut into a dash or jump folded into one group with that dash or jump, read the way its tag is
 *  (`tagOf()`): the next own untriggered press, past any triggered hit between them, on the cut's input. */
function foldCutDashes(lines: ChainGroup[]): ChainGroup[] {
  const out = lines.slice();
  for (let i = 0; i < out.length; i++) {
    const line = out[i]!, snap = line.snap;
    const via = viaInputs(snap.nextInput);
    if (!via || line.aggregate || line.spill || !tagOf(snap)) continue;
    let k = i + 1;
    while (k < out.length && (out[k]!.aggregate || out[k]!.snap.triggered)) k++;
    const dash = out[k];
    if (!dash || dash.isChain || dash.spill || dash.fieldKey !== undefined || dash.snap.member !== snap.member ||
      !via.has(dash.snap.action.input)) continue;
    const parts = line.isChain ? line.parts : [{ snap, dmg: { avg: line.avg } }];
    out[i] = {
      ...line, isChain: true,
      parts: [...parts, { snap: dash.snap, dmg: { avg: dash.avg } }],
      members: [...(line.members?.length ? line.members : [snap]), dash.snap],
      mv: line.mv + dash.mv, avg: line.avg + dash.avg,
    };
    out.splice(k, 1);
  }
  return out;
}
/** The presses the next press shown after is a Tune Break: their tags read BREAK, whatever the cut was taken for (a
 *  swap's can come just ahead of the break a full bar queues, the swap played after it). */
function cutIntoBreak(lines: ChainGroup[]): Set<ResolvedSnapshot> {
  // a triggered hit between them aside; the auto-generated break is itself a triggered press. a tune response casts as
  // a Tune Break too, but only a break is on its input
  const pressed = lines.filter((line) => !line.aggregate)
    .flatMap((line) => (line.isChain ? line.parts.map((p) => p.snap) : [line.snap]))
    .filter((s) => !s.triggered || s.action.input === Input.TuneBreak);
  const out = new Set<ResolvedSnapshot>();
  for (let i = 0; i + 1 < pressed.length; i++)
    if (pressed[i + 1]!.action.input === Input.TuneBreak) out.add(pressed[i]!);
  return out;
}
/** The presses whose next own press is an Outro with an animation (Lynae's): that Outro cuts them as any press does
 *  rather than swapping, so their tags read CANCEL, not SWAP. */
function cutIntoAnimatedOutro(lines: ChainGroup[]): Set<ResolvedSnapshot> {
  const snaps = lines.filter((line) => !line.aggregate)
    .flatMap((line) => (line.isChain ? line.parts.map((p) => p.snap) : [line.snap]));
  const out = new Set<ResolvedSnapshot>();
  for (let i = 0; i < snaps.length; i++) {
    const s = snaps[i]!;
    if (s.triggered || s.action.cast === Cast.Outro) continue;
    // past other members' rows, triggered hits and waits (`waitFor()`: no input, no cast) to their next press
    const passed = (n: ResolvedSnapshot): boolean => n.member !== s.member || (n.action.cast !== Cast.Outro &&
      (n.triggered || (n.action.input === Input.Background && n.action.cast === Cast.None)));
    let k = i + 1;
    while (k < snaps.length && passed(snaps[k]!)) k++;
    let outro = snaps[k]?.action;
    if (!outro || outro.cast !== Cast.Outro) continue;
    // a cast part holds no frames of its own: the Outro's are its whole press's
    while (outro.formOf) outro = outro.formOf;
    if (outro.animFrames > 0) out.add(s);
  }
  return out;
}
/** The forte gauges are shown under their generic names: the table holds a whole team. The clock
 *  reads from `origin`, the frame shown as 0.00s. */
export function buildReport(lines: ChainGroup[], origin = 0): Report {
  lines = foldCutDashes(lines);
  const intoBreak = cutIntoBreak(lines), intoOutro = cutIntoAnimatedOutro(lines);
  // into an animated Outro the arrival's Intro follows, which has no word of its own: the tag reads CANCEL
  const nextOf = (snap: ResolvedSnapshot): Input => (intoBreak.has(snap) ? Input.TuneBreak : intoOutro.has(snap)
    ? Input.Intro : snap.nextInput);
  const columns: Column[] = [
    { key: "member", label: "member", align: "left" },
    { key: "action", label: "action", align: "left" },
    // the clock as the row's own press ends, counting up from 0.00s (`clockAt`)
    { key: "time", label: "time", noTotal: true, full: "Time" },
    { key: "avg", label: "avg dmg", full: "Final Damage" },
    { key: "mv", label: "mv%", digits: 2, percent: true, full: "Motion Value" },
    // whichever stat the action scales off, blank where it scales off a constant
    { key: "scaler", label: "scaler", noTotal: true },
    { key: "dmgBonus", label: "dmg%", digits: 2, percent: true, full: "Dmg Bonus" },
    { key: "amp", label: "amp%", digits: 2, percent: true, full: "Amplification" },
    { key: "cr", label: "cr%", digits: 2, percent: true, full: "Crit Rate" },
    { key: "cd", label: "cd%", digits: 2, percent: true, full: "Crit Dmg" },
    // both halves carry their own section heading, so `full` is only the empty-panel one
    // its panel ends on the defense factor's formula and results rather than a Total
    {
      key: "effDef", label: "shred%", digits: 2, percent: true, noTotal: true, full: "DEF Ignore",
      fullEmpty: "DEF Shred"
    },
    { key: "effRes", label: "res%", digits: 2, percent: true, full: "Enemy RES" },
    { key: "dealt", label: "vuln%", digits: 2, percent: true, noTotal: true, full: "Vulnerability" },
    // digits match nanoka's precision; offtune is /10000 (RESOURCE_SCALE) and reads to two like
    // the rest — its own panel is where the finer figures are, printed in full
    { key: "concerto", label: "concerto", digits: 2, hideIfZero: true, full: "Concerto" },
    { key: "energy", label: "energy", digits: 2, hideIfZero: true, full: "Energy" },
    { key: "offtune", label: "offtune", digits: 2, hideIfZero: true, full: "OffTune" },
    // two decimals, the same as concerto and energy: a gauge is fed in fractions of a point
    ...FORTE_GAUGES.map((key) => ({
      key: `gauge:${RESOURCE_NAME[key]}`, label: RESOURCE_NAME[key], digits: 2, hideIfZero: true,
      full: RESOURCE_NAME[key],
    })),
  ];

  // a short (dimmed) row is a press nobody presses: background (a coordinated hit, a field tick, an Outro, a swap) or
  // one that plays itself (`Input.Auto`); a folded row is short when its first member is
  const isShort = (snap: ResolvedSnapshot) => snap.action.timing === Timing.Background ||
    snap.action.input === Input.Auto;
  const isShortLine = (line: ChainGroup) => isShort(line.members?.[0] ?? line.snap);

  // a press ends where its animation ran out, or was cut or swapped out of (the swap delay a swap out
  // charges it included); an Outro where its animation does; a triggered one, a field's, where its last hit landed
  const endOf = (s: ResolvedSnapshot): number => (s.action.cast === Cast.Outro ? s.frame + s.action.animFrames
    : s.triggered && s.hitAt !== undefined ? s.hitAt : s.frame + s.frames + (s.swapFrames ?? 0));
  const partOf = (snap: ResolvedSnapshot, avg: number, shown: ResolvedSnapshot): ReportPart => {
    const part = rowValues(snap, { mv: landedMv(snap), avg });
    part.raw.action = snap.action.name;
    putTag(part.raw, snap, undefined, nextOf(snap));
    const end = endOf(snap);
    part.raw.time = clockAt(end - origin);
    part.raw["end:time"] = end;
    return {
      ...part,
      info: actionInfo(snap),
      type: snap.type, scaling: snap.action.scaling, isShown: snap === shown, snap, short: isShort(snap),
    };
  };

  const rows: ReportRow[] = lines.map((line) => {
    const snap = line.snap;
    const { raw, sources, buffed, hits } = rowValues(snap, { mv: line.mv, avg: line.avg }, line.members ?? []);
    raw.action = line.id;
    // a group is cut where its last press is, so only a lone press's cut reads as its swap-in's
    putTag(raw, snap, !line.members?.length && swappedIn(snap), nextOf(snap));
    // a group or a field's run ends when its last press does, whatever snap the row reads — its last
    // untriggered one, unless every press was triggered
    const members = line.members?.length ? line.members : [snap];
    const pressed = members.filter((m) => !isShort(m));
    const end = pressed.length ? endOf(pressed[pressed.length - 1]!) : Math.max(...members.map(endOf));
    raw.time = clockAt(end - origin);
    raw["end:time"] = end;
    return {
      line, raw, sources, buffed, hits,
      // `snap.type`, not `action.type`: the type it was actually evaluated as (typeOverride)
      info: actionInfo(snap),
      scaling: snap.action.scaling,
      // a lone swap-in press cut at once (SWAPIN CANCEL) is a beat the swap stands for, dimmed alike
      short: isShortLine(line) || raw["tagkind:action"] === "swapin",
      parts: line.isChain ? line.parts.map((p) => partOf(p.snap, p.dmg.avg, snap)) : [],
    };
  });

  // A forte gauge's decimals are that resonator's own, not the column's: one kit's bar moves in
  // whole points and another's in hundredths, and a single count for the column would print
  // `4.00/5` down a bar that never leaves whole numbers. Every row of one member shares a count, so
  // their own cells still line up; the stamp is what `digitsOf` reads back.
  for (const key of FORTE_GAUGES.map((k) => `gauge:${RESOURCE_NAME[k]}`)) {
    const per = new Map<string, number>();
    const note = (r: { raw: RawRow; }) => {
      const v = r.raw[key];
      if (typeof v !== "number") return;
      const member = String(r.raw.member ?? "");
      per.set(member, Math.max(per.get(member) ?? 0, decimalsOf(v)));
    };
    for (const r of rows) { note(r); r.parts.forEach(note); }
    const stamp = (r: { raw: RawRow; }) => { r.raw[`digits:${key}`] = per.get(String(r.raw.member ?? "")) ?? 0; };
    for (const r of rows) { stamp(r); r.parts.forEach(stamp); }
  }

  // drop resource columns nobody moved — a chain's parts count
  const moved = (r: { raw: RawRow; }, key: string) => Math.abs(Number(r.raw[key]) || 0) > 1e-9;
  const used = columns.filter((c) => !c.hideIfZero
    || rows.some((r) => moved(r, c.key) || r.parts.some((p) => moved(p, c.key))));

  const shown = (r: { raw: RawRow; }, c: Column): string => {
    const v = r.raw[c.key];
    return typeof v === "number"
      ? (c.percent ? `${fmtPctCell(v, c.key, PAD_DIGITS_COLUMNS.has(c.key))}%` : fmt(v, digitsOf(r.raw, c),
        PAD_DIGITS_COLUMNS.has(c.key), GROUPED_COLUMNS.has(c.key))) + gaugeSuffix(r.raw, c.key)
      : String(v ?? "");
  };
  // every column as wide as its widest cell lays out, heading included, in the cells' own fonts and classes
  // (detailrows.ts): a name with its cancel tag boxed beside it and a group's caret (▸ shut, the ▾ an opened group's
  // first part carries), a figure right-aligned, the bold avg dmg, a part's indented name, a resource heading centred
  const text = (r: { raw: RawRow; }, c: Column, caret: string): string => {
    const tag = c.key === "action" ? r.raw["tag:action"] : undefined;
    // its kind's class too: the box's border is drawn in that kind's colour, and without one it has none
    const kind = String(r.raw["tagkind:action"] ?? "cancel");
    return (tag ? `<span class="ctag ctag-${kind}">${esc(String(tag).toUpperCase())}</span>` : "") + esc(shown(r, c))
      + (c.key === "action" && caret ? `<span class="caret">${caret}</span>` : "");
  };
  const cellsOf = (c: Column): LogCell[] => {
    const num = c.align === "left" ? "" : "num";
    const own = (part: boolean): string => (c.key === "action" ? (part ? "name" : "action")
      : c.key === "avg" || c.key === "member" ? c.key : "");
    const body = (r: { raw: RawRow; }, caret: string, part: boolean): LogCell => ({ html: text(r, c, caret),
      cls: `${num} ${own(part)}`, col: c.key, head: false });
    return [{ html: esc(c.label), cls: `${num} ${RESOURCE_COLUMN(c.key) ? "rhead" : ""}`, col: c.key, head: true },
      ...rows.flatMap((r) => [body(r, r.parts.length ? "▸" : "", false), ...r.parts.map((p) => body(p, "▾", true))])];
  };
  const cells = used.map(cellsOf);
  const widths = cellChars(cells.flat());
  let at = 0;
  const sized: Column[] = used.map((c, i) => {
    const n = cells[i]!.length;
    at += n;
    // a figure column keeps a character's room to its left, so it doesn't butt against the column before
    const room = c.align !== "left" && !RESOURCE_COLUMN(c.key) ? 1 : 0;
    return { ...c, width: Math.max(...widths.slice(at - n, at)) + room };
  });

  // a field summary restates hits already counted on their own rows (`aggregate`)
  return {
    columns: sized, rows,
    total: rows.reduce((n, r) => n + (r.line.aggregate ? 0 : Number(r.raw.avg) || 0), 0),
  };
}
