import type { Action } from "../../engine/def/action.js";
import type { Gear, Buff } from "../../engine/def/gear.js";
import { rowName } from "../../engine/score/result.js";
import type { ResolvedSnapshot, ChainGroup } from "../../engine/score/result.js";
import type { StatEntry } from "../../engine/state/row.js";
import { menuStats, panelStats } from "../../engine/state/setup.js";
import type { HeldBuff } from "../../engine/state/state.js";
import { isPercent, statLabel, Attribute, Type, Subtype, scopedStat, Stat, splitStat, statDisplayScale } from "../../engine/def/stats.js";
import { atDelays, splitStop } from "../../engine/def/actiondef.js";
import type { StatKey, Tag } from "../../engine/def/stats.js";
import { TUNE_BREAK_ENEMY } from "../../engine/def/tunebreak.js";
import type { Member, Combo } from "../../solve/solver.js";
import { hitsOf } from "../../solve/teamrun.js";
import type { TeamRun } from "../../solve/teamrun.js";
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
  return lazyPop(`<span class="pop stat${col.key === "avg" ? " damage" : ""}"><table>${titled}`
    + `${before.map(row).join("")}${sum}${tail}</table></span>`);
}
export function hitsPopover(hits: RowHit[], slotHue: Map<string, string>, origin: number): string {
  if (!hits.length) return "";
  const figures = (v: number[]): string => v.map((x) => `<td class="v">${fmt(x, 0)}</td>`).join("");
  const total = hits.reduce((t, h) => [t[0]! + h.avg, t[1]! + h.crit, t[2]! + h.noCrit], [0, 0, 0]);
  return lazyPop(`<span class="pop stat hits"><table>`
    + `<tr class="sec"><td>Hits</td><td></td><td>Avg</td><td>Crit</td><td>Base</td></tr>`
    + hits.map((h) => `<tr><td class="s" style="--own:${slotHue.get(h.owner) ?? TUNE_BREAK_ENEMY.color}">`
      + `${esc(h.source)}</td>${frameCell(h.frame, origin)}${figures([h.avg, h.crit, h.noCrit])}</tr>`).join("")
    + `<tr class="sum"><td class="k" colspan="2">Total</td>${figures(total)}</tr>`
    + `</table></span>`);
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
  return lazyPop(`<span class="pop info"><table>${rows}</table></span>`);
}
export function framesPopover(snaps: ResolvedSnapshot[]): string {
  const line = (k: string, v: string | number,
    cls = ""): string => `<tr${cls}><td class="k">${esc(k)}</td><td class="v">${v}</td></tr>`;
  const rows: string[] = [];
  let total = 0, banks = 0;
  for (const s of snaps) {
    if (!s.active) continue;
    const press = s.hitAt !== undefined ? s.action.castPart() : s.action;
    const solved = s.cutAt >= 0 && s.cutAt !== press.endSkill;
    const cost = atDelays(s.delays, () => (s.wait ? press.holdCost(s.wait.frames) : solved ? press.holdCost(s.cutAt)
      : press.cost()));
    total += cost.total - s.timestopBanked;
    const delay = solved || s.cutAt < 0 ? Math.min(s.inputDelay ?? 0, cost.action + cost.global) : 0;
    const delayPast = Math.min(delay, cost.global);
    if (solved) {
      const name = s.cutAt < press.opensAt ? `${s.action.name} (c)` : s.action.name;
      if (cost.action - (delay - delayPast)) rows.push(line(name, cost.action - (delay - delayPast)));
    } else rows.push(line(rowName(s), cost.action - (delay - delayPast)));
    if (cost.timestop) rows.push(line("Timestop", -cost.timestop));
    if (cost.global - delayPast) rows.push(line("Cancel Timing", cost.global - delayPast));
    if (delay) rows.push(line("Input Delay", Math.min(delay, s.delays.precision)));
    const hold = delay - s.delays.precision;
    if (hold > 0) rows.push(line("Hold Input", hold));
    if (s.timestopBanked) rows.push(line("Banked Timestop", -s.timestopBanked));
    if (s.swapFrames) rows.push(line("Swap Delay", s.swapFrames));
    total += s.swapFrames ?? 0;
    banks += splitStop(press.timestopFrom, press.timestop, cost.action, cost.action + cost.global).banked;
  }
  return lazyPop(`<span class="pop frames"><table><tr class="sec"><td colspan="2">Active Frames</td></tr>`
    + rows.join("")
    + line("Total", total, ' class="sum"')
    + (banks ? line("Timestop Banked", banks) : "")
    + `</table></span>`);
}
const GEAR_SECTION_ENABLED = false;
export function buffsPopover(member: string, gear: Gear[], local: HeldBuff[], global: HeldBuff[], enemy: HeldBuff[],
    slotHue: Map<string, string>): string {
  const showGear = GEAR_SECTION_ENABLED && gear.length > 0;
  if (!showGear && !local.length && !global.length && !enemy.length) {
    return lazyPop(`<span class="pop buffs"><table><tr class="sec"><td>No buffs</td></tr></table></span>`);
  }
  const order = [...slotHue.keys()];
  const rank = (b: HeldBuff) => { const i = order.indexOf(b.source); return i === -1 ? order.length : i; };
  const sorted = (buffs: HeldBuff[]) => [...buffs]
    .sort((a, b) => rank(a) - rank(b) || a.source.localeCompare(b.source) || a.name.localeCompare(b.name));
  const left = (frames: number) => (frames > 0 ? ` <span class="left">(${Math.floor(frames / 6) / 10}s)</span>` : "");
  const row = (name: string, hue: string,
    frames = 0) => `<tr><td class="s" style="--own:${hue}">${esc(name)}${left(frames)}</td></tr>`;
  const own = slotHue.get(member) ?? FALLBACK_HUE;
  const gearSection = showGear
    ? `<tr class="sec"><td>Gear</td></tr>` + gear.map((g) => row(g.name, own)).join("")
    : "";
  const section = (heading: string, buffs: HeldBuff[]) => (buffs.length
    ? `<tr class="sec"><td>${esc(heading)}</td></tr>`
    + sorted(buffs).map((b) => row(b.name, slotHue.get(b.source) ?? TUNE_BREAK_ENEMY.color, b.left)).join("")
    : "");
  const columns = [
    gearSection + section("Local buffs", local),
    section("Global buffs", global),
    section("Enemy debuffs", enemy),
  ].filter(Boolean).map((rows) => `<table>${rows}</table>`).join("");
  return lazyPop(`<span class="pop buffs"><div class="cols">${columns}</div></span>`);
}
export function eachHit(lines: ChainGroup[], slot: string | null, fn: (snap: ResolvedSnapshot,
    avg: number) => void): void {
  const mine = (snap: ResolvedSnapshot) => slot === null || snap.slot === slot;
  for (const line of lines) {
    if (line.aggregate) continue;
    if (!line.isChain) { if (mine(line.snap)) fn(line.snap, line.avg); continue; }
    const members = new Set(line.members ?? []);
    for (const p of line.parts) if (members.has(p.snap) && mine(p.snap)) fn(p.snap, p.dmg.avg);
  }
}
export function equippedGear(member: Member, combo: Combo, erRolls = 1): [string, Gear][] {
  const l = member.loadout;
  const r = l.resonator;
  return [...(r.inherent1 ? [["Inherent", r.inherent1] as [string, Gear]] : []),
  ...(r.inherent2 ? [["Inherent", r.inherent2] as [string, Gear]] : []),
  ["Weapon", combo.weapon], ["Mainslot", combo.echo.mainslot],
  ...combo.echo.sets.map((g, i): [string, Gear] => [i === 0 ? "Sonata" : "", g]),
  ...l.echoes.worn(combo.echo, combo.mainstat, l.spread(combo.highSubs, erRolls))
    .map((g): [string, Gear] => ["Echo", g])];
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
export function menuStatRows(member: Member, combo: Combo, erRolls: number): { label: string; value: string; }[] {
  const l = member.loadout;
  const pieces = l.pieces(combo.weapon, combo.echo, combo.mainstat, combo.sequence, combo.matrix !== null,
    combo.highSubs, erRolls);
  const entries = menuStats(pieces);
  const totals = new Map<number, number>();
  for (const e of entries) totals.set(e.stat, (totals.get(e.stat) ?? 0) + e.value);
  const get = (key: number) => totals.get(key) ?? 0;
  const folded = panelStats(pieces);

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

  push("HP", folded.hp, false);
  push("ATK", folded.atk, false);
  push("DEF", folded.def, false);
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
export function declaredRows(buffs: Buff[], owner: string, fold: boolean, lit: StatKey[] = []): PanelRow[] {
  const rowsOf = (b: Buff): StatEntry[] => b.decl.stats.map((line) => {
    const [stat, value, tag] = line as readonly [Stat, number, Tag?];
    return { stat: tag === undefined ? stat : scopedStat(tag, stat), value, source: b.name, owner, gear: b };
  });
  if (!fold) return buffs.flatMap(rowsOf);
  const by = new Map<string, { rows: StatEntry[]; n: number; }>();
  for (const b of buffs) {
    const rows = rowsOf(b);
    const key = `${b.name} ${rows.map((e) => e.stat).join(",")}`;
    const seen = by.get(key);
    if (seen) seen.n++;
    else by.set(key, { rows, n: 1 });
  }
  return [...by.values()].flatMap(({ rows, n }) => rows.map((e): PanelRow => ({
    ...e, value: e.value * n, source: `${e.source} x${n}`,
    dim: n === 1 && !lit.includes(e.stat)
  })));
}
function buffStats(run: TeamRun, keep: (root: Gear, e: StatEntry, slot: string) => boolean): StatEntry[] {
  const grantedBy = run.state?.grantedBy;
  if (!grantedBy || !run.rotationLines) return [];
  const rootOf = (g: Gear): Gear => grantedBy.get(g) ?? (g as Partial<Action>).mainslot ?? g;
  const peak = new Map<Gear, Map<StatKey, StatEntry>>();
  const hit = new Map<Gear, Map<StatKey, StatEntry>>();
  for (const section of run.rotationLines) {
    for (const line of section) {
      for (const snap of hitsOf(line)) {
        hit.clear();
        for (const e of snap.entries) {
          if (!e.gear || e.value === 0 || !keep(rootOf(e.gear), e, snap.slot)) continue;
          let byStat = hit.get(e.gear);
          if (!byStat) hit.set(e.gear, byStat = new Map());
          const had = byStat.get(e.stat);
          byStat.set(e.stat, had ? { ...had, value: had.value + e.value } : e);
        }
        for (const [gear, stats] of hit) {
          let byStat = peak.get(gear);
          if (!byStat) peak.set(gear, byStat = new Map());
          for (const [stat, e] of stats) if (e.value > (byStat.get(stat)?.value ?? 0)) byStat.set(stat, e);
        }
      }
    }
  }
  return [...peak.values()].flatMap((byStat) => [...byStat.values()]);
}
const lineKey = (e: StatEntry): string => `${e.gear?.engineId} ${e.stat} ${e.value}`;
const constantKeys = (stats: StatEntry[]): Set<string> => new Set(stats.map(lineKey));
export type PanelRow = StatEntry & { dim?: boolean; };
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
export function piecePopover(run: TeamRun, pieces: Gear[], owner: string, slotHue: Map<string, string>): string {
  const own = new Set(pieces);
  const stats = menuStats(pieces);
  const constant = constantKeys(stats);
  const grantedOn = run.state?.grantedOn;
  const grantedBy = run.state?.grantedBy;
  const order = new Map(pieces.map((g, i): [Gear, number] => [g, i]));
  const rank = (e: StatEntry) => order.get((e.gear ? grantedBy?.get(e.gear) : undefined) ?? e.gear!) ?? 0;
  const mine = (e: StatEntry, slot: string) => (grantedOn?.get(e.gear!) ?? slot) === owner;
  const buffs = buffStats(run, (root, e, slot) => own.has(root) && !constant.has(lineKey(e)) && mine(e, slot));
  return statsPanel(stats, buffs.sort((a, b) => rank(a) - rank(b)), owner, slotHue);
}
export function resonatorPopover(run: TeamRun, kit: Gear[], equipped: Set<Gear>, owner: string, slotHue: Map<string,
    string>): string {
  const own = new Set(kit);
  const stats = menuStats(kit);
  const constant = constantKeys(stats);
  const mine = (root: Gear, e: StatEntry) => e.owner === owner && (own.has(root) || !equipped.has(root)) &&
    !constant.has(lineKey(e));
  const order = new Map(kit.map((g, i): [Gear, number] => [g, i]));
  const rank = (e: StatEntry) => order.get((e.gear ? run.state?.grantedBy.get(e.gear) : undefined) ?? e.gear!) ?? 0;
  return statsPanel(stats, buffStats(run, mine).sort((a, b) => rank(a) - rank(b)), owner, slotHue);
}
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
