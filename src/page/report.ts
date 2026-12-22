import type { ChainGroup, ResolvedSnapshot } from "../engine/score/result.js";
import { Input, RESOURCE_NAME, Cast } from "../engine/def/stats.js";
import { Timing } from "../engine/def/actiondef.js";
import type { Scaling, Type } from "../engine/def/stats.js";
import { tagOf, FORTE_GAUGES, rowValues, landedMv, putTag, clockAt, actionInfo, swappedIn, decimalsOf, fmtPctCell, PAD_DIGITS_COLUMNS, fmt, digitsOf, GROUPED_COLUMNS, gaugeSuffix } from "./display.js";
import type { RawRow, Sources, RowHit, InfoEntry, RowValues } from "./display.js";
import { cellChars, esc } from "./ui/dom.js";
import type { LogCell } from "./ui/dom.js";

export const RESOURCE_COLUMN = (key: string): boolean => key === "concerto" || key === "energy" || key === "offtune" ||
  key.startsWith("gauge:");

export interface Column {
  key: string;
  label: string;
  full?: string;
  fullEmpty?: string;
  noTotal?: boolean;
  align?: "left";
  digits?: number;
  percent?: boolean;
  hideIfZero?: boolean;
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
export interface ReportPart extends RowValues {
  info: InfoEntry[];
  type: Type | null;
  scaling: Scaling | null;
  isShown: boolean;
  short: boolean;
  snap: ResolvedSnapshot;
}

export interface Report {
  columns: Column[];
  rows: ReportRow[];
  total: number;
}
const DASH_INPUTS = new Set<Input>([Input.Dash, Input.SuccessfulDodge]);
const viaInputs = (next: Input): Set<Input> | null => (DASH_INPUTS.has(next) ? DASH_INPUTS : next === Input.Jump
  ? new Set([Input.Jump]) : null);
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
function cutIntoBreak(lines: ChainGroup[]): Set<ResolvedSnapshot> {
  const pressed = lines.filter((line) => !line.aggregate)
    .flatMap((line) => (line.isChain ? line.parts.map((p) => p.snap) : [line.snap]))
    .filter((s) => !s.triggered || s.action.input === Input.TuneBreak);
  const out = new Set<ResolvedSnapshot>();
  for (let i = 0; i + 1 < pressed.length; i++)
    if (pressed[i + 1]!.action.input === Input.TuneBreak) out.add(pressed[i]!);
  return out;
}
function cutIntoAnimatedOutro(lines: ChainGroup[]): Set<ResolvedSnapshot> {
  const snaps = lines.filter((line) => !line.aggregate)
    .flatMap((line) => (line.isChain ? line.parts.map((p) => p.snap) : [line.snap]));
  const out = new Set<ResolvedSnapshot>();
  for (let i = 0; i < snaps.length; i++) {
    const s = snaps[i]!;
    if (s.triggered || s.action.cast === Cast.Outro) continue;
    const passed = (n: ResolvedSnapshot): boolean => n.member !== s.member || (n.action.cast !== Cast.Outro &&
      (n.triggered || (n.action.input === Input.Background && n.action.cast === Cast.None)));
    let k = i + 1;
    while (k < snaps.length && passed(snaps[k]!)) k++;
    let outro = snaps[k]?.action;
    if (!outro || outro.cast !== Cast.Outro) continue;
    while (outro.formOf) outro = outro.formOf;
    if (outro.animFrames > 0) out.add(s);
  }
  return out;
}
export function buildReport(lines: ChainGroup[], origin = 0): Report {
  lines = foldCutDashes(lines);
  const intoBreak = cutIntoBreak(lines), intoOutro = cutIntoAnimatedOutro(lines);
  const nextOf = (snap: ResolvedSnapshot): Input => (intoBreak.has(snap) ? Input.TuneBreak : intoOutro.has(snap)
    ? Input.Intro : snap.nextInput);
  const columns: Column[] = [
    { key: "member", label: "member", align: "left" },
    { key: "action", label: "action", align: "left" },
    { key: "time", label: "time", noTotal: true, full: "Time" },
    { key: "avg", label: "avg dmg", full: "Final Damage" },
    { key: "mv", label: "mv%", digits: 2, percent: true, full: "Motion Value" },
    { key: "scaler", label: "scaler", noTotal: true },
    { key: "dmgBonus", label: "dmg%", digits: 2, percent: true, full: "Dmg Bonus" },
    { key: "amp", label: "amp%", digits: 2, percent: true, full: "Amplification" },
    { key: "cr", label: "cr%", digits: 2, percent: true, full: "Crit Rate" },
    { key: "cd", label: "cd%", digits: 2, percent: true, full: "Crit Dmg" },
    {
      key: "effDef", label: "shred%", digits: 2, percent: true, noTotal: true, full: "DEF Ignore",
      fullEmpty: "DEF Shred"
    },
    { key: "effRes", label: "res%", digits: 2, percent: true, full: "Enemy RES" },
    { key: "dealt", label: "vuln%", digits: 2, percent: true, noTotal: true, full: "Vulnerability" },
    { key: "concerto", label: "concerto", digits: 2, hideIfZero: true, full: "Concerto" },
    { key: "energy", label: "energy", digits: 2, hideIfZero: true, full: "Energy" },
    { key: "offtune", label: "offtune", digits: 2, hideIfZero: true, full: "OffTune" },
    ...FORTE_GAUGES.map((key) => ({
      key: `gauge:${RESOURCE_NAME[key]}`, label: RESOURCE_NAME[key], digits: 2, hideIfZero: true,
      full: RESOURCE_NAME[key],
    })),
  ];

  const isShort = (snap: ResolvedSnapshot) => snap.action.timing === Timing.Background ||
    snap.action.input === Input.Auto;
  const isShortLine = (line: ChainGroup) => isShort(line.members?.[0] ?? line.snap);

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
    putTag(raw, snap, !line.members?.length && swappedIn(snap), nextOf(snap));
    const members = line.members?.length ? line.members : [snap];
    const pressed = members.filter((m) => !isShort(m));
    const end = pressed.length ? endOf(pressed[pressed.length - 1]!) : Math.max(...members.map(endOf));
    raw.time = clockAt(end - origin);
    raw["end:time"] = end;
    return {
      line, raw, sources, buffed, hits,
      info: actionInfo(snap),
      scaling: snap.action.scaling,
      short: isShortLine(line) || raw["tagkind:action"] === "swapin",
      parts: line.isChain ? line.parts.map((p) => partOf(p.snap, p.dmg.avg, snap)) : [],
    };
  });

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
  const text = (r: { raw: RawRow; }, c: Column, caret: string): string => {
    const tag = c.key === "action" ? r.raw["tag:action"] : undefined;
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
    const room = c.align !== "left" && !RESOURCE_COLUMN(c.key) ? 1 : 0;
    return { ...c, width: Math.max(...widths.slice(at - n, at)) + room };
  });

  return {
    columns: sized, rows,
    total: rows.reduce((n, r) => n + (r.line.aggregate ? 0 : Number(r.raw.avg) || 0), 0),
  };
}
