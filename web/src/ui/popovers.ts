import { foldStat } from "../game/damage.js";
import type { Gear, StatLine } from "../game/catalog.js";
import type { Combo } from "../game/picks.js";
import type { TeamRun } from "../game/run.js";
import { isPercent, statLabel, Attribute, Type, Subtype, scopedStat, Stat, splitStat, statDisplayScale } from "../game/stats.js";
import type { StatKey } from "../game/stats.js";
import { HIT_PRECISION, TUNE_BREAK_ENEMY } from "../game/trace.js";
import type { Held, Line, Snap, StatEntry } from "../game/trace.js";
import { fmtPct, fmtExact, fmt } from "../display.js";
import type { TraceEntry, RowHit, InfoEntry } from "../display.js";
import type { Column } from "../report.js";
import { esc, lazyPop } from "./dom.js";
import { FALLBACK_HUE } from "../model.js";

const unit = (r: TraceEntry): string => ((r.percent ?? (r.stat !== undefined ? isPercent(r.stat) : false)) ? "%" : "");
const SECTION_ORDER = ["base", "bonus", "flat", "final", "cast", "energy"];
const SECTION_RANK = (key: string | null): number => {
  if (key === null) return -1;
  const word = key.split(" ")[0]!.toLowerCase();
  const i = SECTION_ORDER.indexOf(word);
  return i === -1 ? SECTION_ORDER.length + 1 : i;
};

const frameCell = (frame: number | undefined, origin: number): string => `<td class="f">${frame === undefined ? ""
  : `${frame - origin}f`}</td>`;
const panelRow = (r: TraceEntry, slotHue: Map<string, string>,
    { noSource = false, digits, origin, wide = false }:
    { noSource?: boolean; digits?: number; origin?: number; wide?: boolean } = {}): string => {
  const own = r.owner !== undefined ? (slotHue.get(r.owner ?? "") ?? TUNE_BREAK_ENEMY.color) : null;
  const label = r.label ?? (r.stat !== undefined ? statLabel(r.stat) : "");
  const source = (r.count ?? 1) > 1 ? `${r.source} x${r.count}` : r.source;
  const d = r.digits ?? (r.mult ? undefined : digits);
  const show = (v: number): string => (unit(r) ? fmtPct(v) : d === undefined ? fmtExact(v) : fmt(v, d, true));
  const value = `<td class="v">`
    + `${r.text !== undefined ? esc(r.text) : r.mult ? `&times;${show(r.value)}` : `${show(r.value)}${unit(r)}`}</td>`;
  const key = `<td class="k"${wide ? ` colspan="2"` : ""}>${r.formula !== undefined
    ? `<span class="fx"><span>${esc(label)}</span><span class="f">${esc(r.formula)}</span></span>` : esc(label)}</td>`;
  if (r.summary) return `<tr class="sum${r.joined ? " joined" : ""}">${key}${value}</tr>`;
  const at = origin !== undefined ? frameCell(r.frame, origin) : wide ? "<td></td>" : "";
  return noSource
    ? `<tr><td class="k">${esc(label)}</td>${at}${value}</tr>`
    : `<tr><td class="s"${own ? ` style="--own:${own}"` : ""}>${esc(source || label)}</td>${at}${value}</tr>`;
};
export function popover(col: Column, rows: TraceEntry[] | undefined, total: number | string | null | undefined,
    slotHue: Map<string, string>, suffix = "", empty = "", start?: number): string {
  if (!rows) return "";
  const noSource = col.key === "avg";
  const digits = col.key === "energy" ? 2 : undefined;
  const origin = start !== undefined && rows.some((r) => r.frame !== undefined) ? start : undefined;
  const wide = origin !== undefined;
  const cols = wide ? 3 : 2;
  const row = (r: TraceEntry) => panelRow(r, slotHue, { noSource, digits, origin, wide });

  const before = rows.filter((r) => r.place === "beforeTotal");
  const after = rows.filter((r) => r.place === "afterTotal");
  const listed = rows.filter((r) => !r.place);

  const bySection = new Map<string | null, TraceEntry[]>();
  for (const r of listed) {
    const key = r.section ?? null;
    if (!bySection.has(key)) bySection.set(key, []);
    bySection.get(key)!.push(r);
  }
  const sections = [...bySection]
    .map(([key, group]) => ({ key, rows: group }))
    .sort((a, b) => SECTION_RANK(a.key) - SECTION_RANK(b.key));

  const body = sections.map(({ key,
    rows: group }) => `<tr class="sec"><td colspan="${cols}">${esc(key ?? col.full ?? col.label)}</td></tr>`
    + group.map(row).join("")).join("");
  const titled = sections.length ? body
    : `<tr class="sec${empty ? " plain" : ""}"><td colspan="${cols}">`
    + `${esc(empty || (col.fullEmpty ?? col.full ?? col.label))}</td></tr>`;
  const sum = col.noTotal ? "" : `<tr class="sum"><td class="k"${cols === 3 ? ` colspan="2"` : ""}>Total</td>`
    + `<td class="v">${col.percent ? `${fmtPct(total)}%` : digits !== undefined && typeof total === "number"
      ? fmt(total, digits, true) : fmtExact(total)}${esc(suffix)}</td></tr>`;
  const tail = after.map((r, i) => (r.section && r.section !== after[i - 1]?.section
    ? `<tr class="sec"><td colspan="${cols}">${esc(r.section)}</td></tr>` : "") + row(r)).join("");
  return `<span class="pop stat${col.key === "avg" ? " damage" : ""}"><table>${titled}`
    + `${before.map(row).join("")}${sum}${tail}</table></span>`;
}
export function hitsPopover(hits: RowHit[], slotHue: Map<string, string>, origin: number): string {
  if (!hits.length) return "";
  const figures = (v: number[]): string => v.map((x) => `<td class="v">${fmt(x, 0)}</td>`).join("");
  const total = hits.reduce((t, h) => [t[0]! + h.avg, t[1]! + h.crit, t[2]! + h.plain], [0, 0, 0]);
  return `<span class="pop stat hits"><table>`
    + `<tr class="sec"><td>Hits</td><td></td><td>Avg</td><td>Crit</td><td>Base</td></tr>`
    + hits.map((h) => `<tr><td class="s" style="--own:${slotHue.get(h.owner) ?? TUNE_BREAK_ENEMY.color}">`
      + `${esc(h.source)}</td>${frameCell(h.at, origin)}${figures([h.avg, h.crit, h.plain])}</tr>`).join("")
    + `<tr class="sum"><td class="k" colspan="2">Total</td>${figures(total)}</tr>`
    + `</table></span>`;
}

export function infoPopover(info: InfoEntry[] | undefined, slotHue: Map<string, string>): string {
  if (!info?.length) return "";
  const rows = info.map((e) => {
    if (e.source !== undefined) {
      const hue = slotHue.get(e.source) ?? TUNE_BREAK_ENEMY.color;
      return `<tr><td class="k">${esc(e.label)}</td><td class="v s" style="--own:${hue}">${esc(e.value)}</td></tr>`;
    }
    return `<tr><td class="k">${esc(e.label)}</td><td class="v">${esc(e.value)}</td></tr>`;
  }).join("");
  return `<span class="pop info"><table>${rows}</table></span>`;
}
export function framesPopover(snaps: Snap[]): string {
  const line = (k: string, v: string | number,
    cls = ""): string => `<tr${cls}><td class="k">${esc(k)}</td><td class="v">${v}</td></tr>`;
  const played = snaps.filter((s) => s.active);
  let banked = 0;
  const rows = played.flatMap(({ name, press, cut, frames, frozen }) => {
    const early = cut !== null && cut.at < press.opensAt, whole = cut === null || cut.at === press.endSkill;
    const delay = whole ? 0 : Math.min(cut.delay, frames), input = Math.min(delay, HIT_PRECISION), hold = delay - input;
    const [from, to] = press.timeStop ?? [0, 0], stop = from > 0 && from >= frames ? 0 : to - from;
    const own = stop && Math.max(0, Math.min(to, frames) - from);
    // Their next press ends it, and so does a swap once the skill has: any other leaves the rest to who comes in.
    if (cut?.into === "SwapOut" && frames < press.endSkill) banked += stop - own;
    return [
      ...(whole || frames > delay ? [line(early ? `${name} (c)` : name, frames - delay)] : []),
      ...(own ? [line("Timestop", -own)] : []),
      ...(frozen > own ? [line("Banked Timestop", own - frozen)] : []),
      ...(input ? [line("Input Delay", input)] : []),
      ...(hold ? [line("Hold Input", hold)] : []),
    ];
  });
  const total = played.reduce((n, s) => n + s.frames - s.frozen, 0);
  return `<span class="pop frames"><table><tr class="sec"><td colspan="2">Active Frames</td></tr>`
    + rows.join("") + line("Total", total, ' class="sum"') + (banked ? line("Timestop Banked", banked) : "")
    + `</table></span>`;
}
export function buffsPopover({ own, team, enemy }: Snap["held"], slotHue: Map<string, string>): string {
  if (!own.length && !team.length && !enemy.length) {
    return `<span class="pop buffs"><table><tr class="sec"><td>No buffs</td></tr></table></span>`;
  }
  const order = [...slotHue.keys()];
  const rank = (b: Held) => { const i = order.indexOf(b.owner); return i === -1 ? order.length : i; };
  const sorted = (buffs: Held[]) => [...buffs]
    .sort((a, b) => rank(a) - rank(b) || a.owner.localeCompare(b.owner) || a.name.localeCompare(b.name));
  const left = (seconds: number) => (seconds > 0
    ? ` <span class="left">(${Math.floor(seconds * 10) / 10}s)</span>` : "");
  const said = ({ name, tick }: Held) => (tick === null ? name
    : `${name} (tick in ${Math.round(tick * 10) / 10}s)`);
  const rows = (b: Held) => (b.gameRows.length ? ` title="${esc(b.gameRows.join(", "))}"` : "");
  const row = (b: Held) => `<tr${rows(b)}>`
    + `<td class="s" style="--own:${slotHue.get(b.owner) ?? TUNE_BREAK_ENEMY.color}">`
    + `${esc(said(b))}${left(b.left)}</td></tr>`;
  const section = (heading: string, buffs: Held[]) => (buffs.length
    ? `<table><tr class="sec"><td>${esc(heading)}</td></tr>${sorted(buffs).map(row).join("")}</table>` : "");
  return `<span class="pop buffs"><div class="cols">`
    + section("Local buffs", own) + section("Global buffs", team) + section("Enemy debuffs", enemy)
    + `</div></span>`;
}
export function eachHit(lines: Line[], slot: string | null, fn: (snap: Snap) => void): void {
  for (const line of lines) {
    if (line.aggregate) continue;
    for (const snap of line.parts.length ? line.parts.filter((p) => line.members.includes(p)) : [line.snap]) {
      if (slot === null || snap.slot === slot) fn(snap);
    }
  }
}
const ATTRIBUTE_SCOPES = [
  Attribute.Aero, Attribute.Electro, Attribute.Fusion, Attribute.Glacio,
  Attribute.Spectro, Attribute.Havoc, Attribute.Physical,
];
const CORE_TYPE_SCOPES = [Type.Basic, Type.Heavy, Type.Skill, Type.Liberation];
const OTHER_SCOPES = [
  Type.Intro, Type.Outro, Type.Echo, Type.Status, Type.Break, Type.Rupture,
  Type.Concord, Type.Hack, Type.Utility,
  Subtype.Coordinated, Subtype.SpectroFrazzle, Subtype.AeroErosion, Subtype.FusionBurst,
  Subtype.GlacioChafe, Subtype.ElectroFlare,
];
export function menuStatRows(lines: readonly StatLine[]): { label: string; value: string; }[] {
  const totals = new Map<StatKey, number>();
  for (const [key, value] of lines) totals.set(key, (totals.get(key) ?? 0) + value);
  const get = (key: StatKey) => totals.get(key) ?? 0;
  const panel = Array.from({ length: Stat.BonusDef + 1 }, (_, stat) => get(stat));

  const rows: { label: string; value: string; }[] = [];
  const push = (label: string, value: number, percent: boolean) => {
    if (!value) return;
    rows.push({ label, value: percent ? `${fmtPct(value)}%` : fmt(value) });
  };
  const pushBest = (scopes: (Attribute | Type | Subtype)[]) => {
    let bestTag: Attribute | Type | Subtype | null = null, bestValue = 0;
    for (const tag of scopes) {
      const v = get(scopedStat(tag, Stat.DmgBonus));
      if (v > bestValue) { bestValue = v; bestTag = tag; }
    }
    if (bestTag !== null) push(statLabel(scopedStat(bestTag, Stat.DmgBonus)), bestValue, true);
  };

  push("HP", foldStat(panel, Stat.BaseHp, Stat.BonusHp, Stat.FlatHp), false);
  push("ATK", foldStat(panel, Stat.BaseAtk, Stat.BonusAtk, Stat.FlatAtk), false);
  push("DEF", foldStat(panel, Stat.BaseDef, Stat.BonusDef, Stat.FlatDef), false);
  push(statLabel(Stat.ER), get(Stat.ER), true);
  push(statLabel(Stat.CritRate), get(Stat.CritRate), true);
  push(statLabel(Stat.CritDmg), get(Stat.CritDmg), true);
  push(statLabel(Stat.TBB), get(Stat.TBB), false);
  pushBest(ATTRIBUTE_SCOPES);
  pushBest(CORE_TYPE_SCOPES);
  pushBest(OTHER_SCOPES);
  return rows;
}

export const subsLabel = (combo: Combo): string => (combo.highSubs ? "High Invest" : "ChemX32");
export interface PanelRow { source: string; stat: StatKey; value: number; dim?: boolean }
const statsOf = (pieces: Gear[]): PanelRow[] =>
  pieces.flatMap((g) => g.stats.map(([stat, value]) => ({ source: g.name, stat, value })));

const baseOf = (piece: Gear & { base?: string }): string => piece.base ?? piece.name;
const unstacked = (source: string): string => source.replace(/( x\d+| \[[^\]]*\])+$/, "");
// Whether a stat came from a piece or a buff it hands out: one is named for its gear, and says so of its stacks.
function isFrom(piece: Gear, source: string): boolean {
  const said = unstacked(source), own = baseOf(piece), { name, gives } = piece;
  return said === name || gives.includes(said) || said === own || [":", " R", " ("].some((by) =>
    said.startsWith(own + by));
}
// The most each buff gave of each stat on one hit.
function buffStats(run: TeamRun, keep: (e: StatEntry) => boolean): PanelRow[] {
  const peak = new Map<string, PanelRow>();
  eachHit(run.fight?.sections.flat() ?? [], null, (snap) => {
    const hit = new Map<string, PanelRow>();
    for (const e of snap.entries) {
      if (!e.value || !keep(e)) continue;
      const key = `${unstacked(e.source)}|${e.stat}`, had = hit.get(key);
      hit.set(key, had ? { ...had, value: had.value + e.value } : { source: e.source, stat: e.stat, value: e.value });
    }
    for (const [key, e] of hit) if (e.value > (peak.get(key)?.value ?? 0)) peak.set(key, e);
  });
  return [...peak.values()];
}
const statRow = (e: PanelRow, owner: string, slotHue: Map<string, string>, noStat = false): string => {
  const percent = isPercent(e.stat);
  const stat = splitStat(e.stat)[0];
  // Not the entry's own owner: two members wearing one sonata share its Gear, and the last
  // to equip it is recorded
  return `<tr class="stat${e.dim ? " one" : ""}"><td class="s" `
    + `style="--own:${slotHue.get(owner) ?? FALLBACK_HUE}">${esc(e.source)}</td>`
    + (noStat ? "" : `<td class="k">${esc(statLabel(e.stat))}</td>`)
    + `<td class="v">${percent ? `${fmtPct(e.value / statDisplayScale(stat))}%`
      : fmt(e.value / statDisplayScale(stat))}</td></tr>`;
};
function buffsOf(run: TeamRun, pieces: Gear[], owner: string, others: Gear[] | null): PanelRow[] {
  const constant = new Set(pieces.flatMap((g) => g.stats.map(([stat, value]) => `${baseOf(g)}|${stat}|${value}`)));
  const from = (source: string): number => pieces.findIndex((g) => isFrom(g, source));
  const buffs = buffStats(run, (e) => e.owner === owner && !constant.has(`${e.source}|${e.stat}|${e.value}`)
    && (from(e.source) >= 0 || !!others && !others.some((g) => isFrom(g, e.source))));
  return buffs.sort((a, b) => Math.max(0, from(a.source)) - Math.max(0, from(b.source)));
}
export const piecePopover = (run: TeamRun, pieces: Gear[], owner: string, slotHue: Map<string, string>): string =>
  statsPanel(statsOf(pieces), buffsOf(run, pieces, owner, null), owner, slotHue);
// Every buff of theirs that none of what they wear hands out.
export const resonatorPopover = (run: TeamRun, kit: Gear[], worn: Gear[], owner: string, slotHue: Map<string,
    string>): string => statsPanel(statsOf(kit), buffsOf(run, kit, owner, worn), owner, slotHue);
export function statsPanel(stats: PanelRow[], buffs: PanelRow[], owner: string, slotHue: Map<string, string>,
    heading = "Stats", noStat = false): string {
  const row = (e: PanelRow) => statRow(e, owner, slotHue, noStat);
  const cols = noStat ? 2 : 3;
  if (!stats.length && !buffs.length) return "";
  return lazyPop(`<span class="pop gear"><table>`
    + (stats.length ? `<tr class="sec"><td colspan="${cols}">${esc(heading)}</td></tr>${stats.map(row).join("")}` : "")
    + (buffs.length ? `<tr class="sec"><td colspan="${cols}">Buffs</td></tr>${buffs.map(row).join("")}` : "")
    + `</table></span>`);
}
