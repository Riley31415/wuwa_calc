import type { Input, Scaling, Type } from "./game/stats.js";
import type { Line, Snap } from "./game/trace.js";
import { tagOf, FORTE_GAUGES, rowValues, putTag, clockAt, actionInfo, decimalsOf, fmtPctCell, PAD_DIGITS_COLUMNS, fmt, digitsOf, GROUPED_COLUMNS, gaugeSuffix } from "./display.js";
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
  line: Line;
  raw: RawRow;
  sources: Sources;
  buffed: Set<string>;
  hits: RowHit[];
  info: InfoEntry[];
  scaling: Scaling;
  short: boolean;
  parts: ReportPart[];
}
export interface ReportPart extends RowValues {
  info: InfoEntry[];
  type: Type | null;
  scaling: Scaling;
  isShown: boolean;
  short: boolean;
  snap: Snap;
}

export interface Report {
  columns: Column[];
  rows: ReportRow[];
  total: number;
}
const gaugeName = (key: string): string => key.slice("gauge:".length);

function foldCutDodges(lines: Line[]): Line[] {
  const out = lines.slice();
  for (let i = 0; i < out.length; i++) {
    const line = out[i]!, { snap } = line, into = snap.cut?.into;
    if ((into !== "Dodge" && into !== "Jump") || line.aggregate || line.spill || !tagOf(snap)) continue;
    let k = i + 1;
    while (k < out.length && (out[k]!.aggregate || out[k]!.snap.triggered)) k++;
    const dodge = out[k];
    if (!dodge || dodge.parts.length || dodge.spill || dodge.field !== null || dodge.snap.member !== snap.member ||
      dodge.snap.press.input !== into) continue;
    out[i] = {
      ...line, parts: [...(line.parts.length ? line.parts : [snap]), dodge.snap],
      members: [...line.members, dodge.snap], mv: line.mv + dodge.mv, avg: line.avg + dodge.avg,
    };
    out.splice(k, 1);
  }
  return out;
}
const pressesOf = (lines: Line[]): Snap[] =>
  lines.flatMap((line) => (line.aggregate ? [] : line.parts.length ? line.parts : [line.snap]));
function cutIntoBreak(lines: Line[]): Set<Snap> {
  const pressed = pressesOf(lines).filter((s) => !s.triggered || s.press.input === "TuneBreak");
  return new Set(pressed.filter((_, i) => pressed[i + 1]?.press.input === "TuneBreak"));
}
function cutIntoAnimatedOutro(lines: Line[]): Set<Snap> {
  const snaps = pressesOf(lines), out = new Set<Snap>();
  snaps.forEach((s, i) => {
    if (s.triggered || s.press.cast === "Outro") return;
    const passed = (n: Snap): boolean => n.member !== s.member || (n.press.cast !== "Outro" &&
      (n.triggered || (n.press.input === "None" && n.press.cast === "None")));
    const next = snaps.slice(i + 1).find((n) => !passed(n));
    if (next?.press.cast === "Outro" && next.press.endSkill > 0) out.add(s);
  });
  return out;
}
export function buildReport(lines: Line[], origin = 0): Report {
  lines = foldCutDodges(lines);
  const intoBreak = cutIntoBreak(lines), intoOutro = cutIntoAnimatedOutro(lines);
  const nextOf = (snap: Snap): Input | undefined => (intoBreak.has(snap) ? "TuneBreak"
    : intoOutro.has(snap) ? "Intro" : snap.cut?.into ?? undefined);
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
      key, label: gaugeName(key), digits: 2, hideIfZero: true, full: gaugeName(key),
    })),
  ];

  const isShort = ({ press }: Snap): boolean => press.pace === "Background" || press.input === "Auto";
  const isShortLine = (line: Line) => isShort(line.members[0]!);

  const endOf = (s: Snap): number => (s.press.cast === "Outro" ? s.clock + s.press.endSkill
    : s.triggered && s.hits.length ? s.hits.at(-1)!.clock : s.clock + s.frames - s.frozen);
  const partOf = (snap: Snap, shown: Snap): ReportPart => {
    const part = rowValues(snap, snap);
    part.raw.action = snap.name;
    putTag(part.raw, snap, undefined, nextOf(snap));
    const end = endOf(snap);
    part.raw.time = clockAt(end - origin);
    part.raw["end:time"] = end;
    return {
      ...part,
      info: actionInfo(snap),
      type: snap.type, scaling: snap.press.scaling, isShown: snap === shown, snap, short: isShort(snap),
    };
  };

  const rows: ReportRow[] = lines.map((line) => {
    const { snap, members } = line, lone = members.length === 1;
    const { raw, sources, buffed, hits } = rowValues(snap, line, lone ? [] : line.members);
    raw.action = line.name;
    putTag(raw, snap, lone && snap.opens, nextOf(snap));
    const pressed = members.filter((m) => !isShort(m));
    const end = pressed.length ? endOf(pressed[pressed.length - 1]!) : Math.max(...members.map(endOf));
    raw.time = clockAt(end - origin);
    raw["end:time"] = end;
    return {
      line, raw, sources, buffed, hits,
      info: actionInfo(snap),
      scaling: snap.press.scaling,
      short: isShortLine(line) || raw["tagkind:action"] === "swapin",
      parts: line.parts.map((p) => partOf(p, snap)),
    };
  });

  for (const key of FORTE_GAUGES) {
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
