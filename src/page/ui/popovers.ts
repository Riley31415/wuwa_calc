/** The hover panels' markup: a cell's stat breakdown, hits, frames, buffs, and a piece of gear's stats. */
import type { Action } from "../../engine/def/action.js";
import type { Gear, Buff } from "../../engine/def/gear.js";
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
// energy's cast section ahead of its hits' and their multiplier (display.ts)
const SECTION_ORDER = ["base", "bonus", "flat", "final", "cast", "energy"];
const SECTION_RANK = (key: string | null): number => {
  if (key === null) return -1;
  const word = key.split(" ")[0]!.toLowerCase();
  const i = SECTION_ORDER.indexOf(word);
  return i === -1 ? SECTION_ORDER.length + 1 : i;
};

/** The frame column's cell: `n`f after the row's start `origin`, blank for a row with no frame. */
const frameCell = (frame: number | undefined, origin: number): string => `<td class="f">${frame === undefined ? ""
  : `${frame - origin}f`}</td>`;
const panelRow = (r: TraceEntry, slotHue: Map<string, string>,
    { noSource = false, digits, origin, wide = false }:
    { noSource?: boolean; digits?: number; origin?: number; wide?: boolean } = {}): string => {
  const own = r.owner !== undefined ? (slotHue.get(r.owner ?? "") ?? TUNE_BREAK_ENEMY.color) : null;
  const label = r.label ?? (r.stat !== undefined ? statLabel(r.stat) : "");
  const source = (r.count ?? 1) > 1 ? `${r.source} x${r.count}` : r.source;
  // the panel is the exact figure unless the row asks for a length — a derived ratio does, since
  // its decimals run as long as the division does
  // a percent reads to two decimals, rounded
  // `digits` rounds every plain figure in the panel (energy's gains, to two)
  const d = r.digits ?? (r.mult ? undefined : digits);
  const show = (v: number): string => (unit(r) ? fmtPct(v) : d === undefined ? fmtExact(v) : fmt(v, d, true));
  const value = `<td class="v">`
    + `${r.text !== undefined ? esc(r.text) : r.mult ? `&times;${show(r.value)}` : `${show(r.value)}${unit(r)}`}</td>`;
  // a formula shares the label's cell, flush right, so a short label leaves its long formula the room
  const key = `<td class="k"${wide ? ` colspan="2"` : ""}>${r.formula !== undefined
    ? `<span class="fx"><span>${esc(label)}</span><span class="f">${esc(r.formula)}</span></span>` : esc(label)}</td>`;
  if (r.summary) return `<tr class="sum${r.joined ? " joined" : ""}">${key}${value}</tr>`;
  const at = origin !== undefined ? frameCell(r.frame, origin) : wide ? "<td></td>" : "";
  return noSource
    ? `<tr><td class="k">${esc(label)}</td>${at}${value}</tr>`
    : `<tr><td class="s"${own ? ` style="--own:${own}"` : ""}>${esc(source || label)}</td>${at}${value}</tr>`;
};
/** A stat column's panel: rows grouped by section, then the Total. An empty list is still a panel;
 *  only `undefined` (never traced) has none.
 *  `empty` replaces the heading a panel with nothing feeding it opens with — for a cell whose
 *  answer varies by row rather than by column (a dot/tune hit's own scaling constant). */
export function popover(col: Column, rows: TraceEntry[] | undefined, total: number | string | null | undefined,
    slotHue: Map<string, string>, suffix = "", empty = "", start?: number): string {
  if (!rows) return "";
  const noSource = col.key === "avg";
  // energy's gains read to two decimals; every other panel is exact
  const digits = col.key === "energy" ? 2 : undefined;
  // a panel whose rows carry frames gets a column of them, counted from the row's start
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
  // `empty` is a sentence about this row's own scaling, not a label over a group of rows, so it
  // reads in the rows' own type (`.sec.plain`) rather than the heading's small uppercase
  const titled = sections.length ? body
    : `<tr class="sec${empty ? " plain" : ""}"><td colspan="${cols}">`
    + `${esc(empty || (col.fullEmpty ?? col.full ?? col.label))}</td></tr>`;
  const sum = col.noTotal ? "" : `<tr class="sum"><td class="k"${cols === 3 ? ` colspan="2"` : ""}>Total</td>`
    + `<td class="v">${col.percent ? `${fmtPct(total)}%` : digits !== undefined && typeof total === "number"
      ? fmt(total, digits, true) : fmtExact(total)}${esc(suffix)}</td></tr>`;
  // what follows the Total opens a heading wherever its section changes (energy's Energy Regen)
  const tail = after.map((r, i) => (r.section && r.section !== after[i - 1]?.section
    ? `<tr class="sec"><td colspan="${cols}">${esc(r.section)}</td></tr>` : "") + row(r)).join("");
  return lazyPop(`<span class="pop stat${col.key === "avg" ? " damage" : ""}"><table>${titled}`
    + `${before.map(row).join("")}${sum}${tail}</table></span>`);
}
/** The avg cell's hover: every damaging hit the row landed — on average, on a crit, on none — each
 *  numbered within its own press (a group's start again at 1), then their totals under a rule. */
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
/** The Time cell's hover, laid out like a stat panel: each on-field press the row covers, in order,
 *  at the frames it played (to its cut, less any time stop), each followed by what cutting it cost,
 *  footed to the frames the clock charged: a press's full frames, less its time stop. */
export function framesPopover(snaps: ResolvedSnapshot[]): string {
  const line = (k: string, v: string | number,
    cls = ""): string => `<tr${cls}><td class="k">${esc(k)}</td><td class="v">${v}</td></tr>`;
  const rows: string[] = [];
  let total = 0, banks = 0;
  for (const s of snaps) {
    // an off-field press is on nobody's clock: it lists nothing
    if (!s.active) continue;
    // a split press's row shows its cast, which played none of the hit's frames
    const press = s.hitAt !== undefined ? s.action.castPart() : s.action;
    // at the delays it played at: its own rotation's, not the defaults standing now; a press its watch cut played the
    // cut the engine solved for it
    const solved = s.cutAt >= 0 && s.cutAt !== press.animFrames;
    const cost = atDelays(s.delays, () => (solved ? press.holdCost(s.cutAt) : press.cost()));
    total += cost.total - s.timestopBanked;
    // a solved cut's last frames are the next press's input coming out (`inputDelay`), off the end of what it played,
    // as are an unwatched wait's
    const delay = solved || s.cutAt < 0 ? Math.min(s.inputDelay ?? 0, cost.action + cost.global) : 0;
    const delayPast = Math.min(delay, cost.global);
    // "(c)" only where the cut, its input delay in, ends short of the whole animation
    if (solved) {
      const name = s.cutAt < press.animFrames ? `${s.action.name} (c)` : s.action.name;
      if (cost.action - (delay - delayPast)) rows.push(line(name, cost.action - (delay - delayPast)));
    } else rows.push(line(s.action.name, cost.action - (delay - delayPast)));
    // the world stood still for part of it: the clock takes it back off
    if (cost.timestop) rows.push(line("Timestop", -cost.timestop));
    // the cut it paid, right under it
    if (cost.global - delayPast) rows.push(line("Cancel Timing", cost.global - delayPast));
    // ...and the input it waited out: its precision first, then a held input's buffer
    if (delay) rows.push(line("Input Delay", Math.min(delay, s.delays.precision)));
    const hold = delay - s.delays.precision;
    if (hold > 0) rows.push(line("Hold Input", hold));
    // ...all of it played inside an earlier press's time stop, as far as that still stood
    if (s.timestopBanked) rows.push(line("Banked Timestop", -s.timestopBanked));
    // the next resonator coming in, charged to the row that handed the field over
    if (s.swapFrames) rows.push(line("Swap Delay", s.swapFrames));
    total += s.swapFrames ?? 0;
    banks += splitStop(press.timestopFrom, press.timestop, cost.action, cost.action + cost.global).banked;
  }
  return lazyPop(`<span class="pop frames"><table><tr class="sec"><td colspan="2">Active Frames</td></tr>`
    + rows.join("")
    + line("Total", total, ' class="sum"')
    // time stop outlasting the press, carried to the ones after it
    + (banks ? line("Timestop Banked", banks) : "")
    + `</table></span>`);
}
/** Kill switch for the Gear section of the buffs popover — code kept for a one-line flip back. */
const GEAR_SECTION_ENABLED = false;
/** The resonator-name hover in the action log: every buff held once the action resolved, in
 *  local/global/enemy columns, coloured by the kit that granted it (`State.sourceOf`). */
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
  // a timed buff shows what it has left, dimmed, after its name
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
/* ------------------------------------------------------------------------ damage breakdown */
/** Every real hit on `slot`: a folded row is walked through its members (its own snapshot is only
 *  the last cast), spill follow-ups are lines of their own, an `aggregate` summary is skipped. */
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
/* ---------------------------------------------------------------------------------- loadout */
/** A member's equipped gear for one combo, labelled by slot — inherents, weapon, mainslot, sets,
 *  the five echoes wearing the main stats and substats. Matrix is left out: it is a filter on the
 *  resonator, not a build pick. */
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
/** Dmg Bonus scope buckets for the menu stats — each keeps only its biggest line. */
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
/** The build's constant stats as the game's character screen shows them (`menuStats()`), zeros dropped. */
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
  // Tune Break Boost is a count of points, not a percentage
  push(statLabel(Stat.TBB), get(Stat.TBB), false);
  pushBest(ATTRIBUTE_SCOPES);
  pushBest(CORE_TYPE_SCOPES);
  pushBest(OTHER_SCOPES);
  return rows;
}

export const subsLabel = (combo: Combo): string => (combo.highSubs ? "High Invest" : "ChemX32");
/**
 * The display-only buffs a spread carries — one per substat roll, one per main-stat echo (see
 * echoes/substats.ts and echoes/mainstats.ts) — as panel rows, one per stat each declares.
 * `fold` merges identical names into an `xN` line, which is what a substat spread wants: twenty-
 * five one-stat rolls, five of them Crit Rate. A main-stat build reads echo by echo instead, so
 * two 3-cost Fusion slots stay two lines apiece.
 */
export function declaredRows(buffs: Buff[], owner: string, fold: boolean, lit: StatKey[] = []): PanelRow[] {
  const rowsOf = (b: Buff): StatEntry[] => b.decl.stats.map((line) => {
    const [stat, value, tag] = line as readonly [Stat, number, Tag?];
    return { stat: tag === undefined ? stat : scopedStat(tag, stat), value, source: b.name, owner, gear: b };
  });
  if (!fold) return buffs.flatMap(rowsOf);
  // on the stats as well as the name — nothing guarantees one name is one stat, and two rolls
  // reading as one line would lose whichever of them came second
  const by = new Map<string, { rows: StatEntry[]; n: number; }>();
  for (const b of buffs) {
    const rows = rowsOf(b);
    const key = `${b.name} ${rows.map((e) => e.stat).join(",")}`;
    const seen = by.get(key);
    if (seen) seen.n++;
    else by.set(key, { rows, n: 1 });
  }
  // a folded line reads what the whole spread put into that stat, the count saying how it got
  // there, and a lone roll dims as the spread's small change — except the ones the build asked for
  // at a single roll, which `lit` names (echoes/substats.ts's `litStats`)
  return [...by.values()].flatMap(({ rows, n }) => rows.map((e): PanelRow => ({
    ...e, value: e.value * n, source: `${e.source} x${n}`,
    dim: n === 1 && !lit.includes(e.stat)
  })));
}
/**
 * What the buffs `pieces` put up over the run are worth, each taken at the most it ever gave.
 * Measured off the run's own trace rather than declared: a buff that stacks reads at the stacks
 * the fight actually reached, and one that never landed doesn't read at all. `State.grantedBy` is
 * what ties a buff back to the piece behind it, however many grants deep it sits.
 */
function buffStats(run: TeamRun, keep: (root: Gear, e: StatEntry, slot: string) => boolean): StatEntry[] {
  const grantedBy = run.state?.grantedBy;
  if (!grantedBy || !run.rotationLines) return [];
  // a piece that pays out of its own applyStats() — Starfield Calibrator's Skill Concerto — is
  // its own source, so it stands in for the root nothing granted it; an echo's cast is its mainslot's
  const rootOf = (g: Gear): Gear => grantedBy.get(g) ?? (g as Partial<Action>).mainslot ?? g;
  // per buff, per stat, the entry that gave the most — Map order is first-seen, so the rows come
  // out in the order the fight put the buffs up
  const peak = new Map<Gear, Map<StatKey, StatEntry>>();
  // one hit's worth of a buff's stat is every entry it wrote there summed: a buff paying the same stat
  // in two parts (Pact of Neonlight Leap's flat ATK and its Tune Break Boost share) peaks as the whole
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
/** The Stats section is what a piece grants unconditionally (`menuStats()`), so the Buffs section
 *  must not print those same lines a second time — a resonator's own base stats, a weapon's flat
 *  ATK. Keyed on the value as well, so a piece that also adds to that stat mid-fight (a threshold,
 *  a Concerto on a cast) keeps the part the Stats section never showed. */
const lineKey = (e: StatEntry): string => `${e.gear?.engineId} ${e.stat} ${e.value}`;
const constantKeys = (stats: StatEntry[]): Set<string> => new Set(stats.map(lineKey));
/** A panel line — a trace entry, plus `dim` for the ones a spread only rolled once. */
export type PanelRow = StatEntry & { dim?: boolean; };
/** One line of a loadout panel: what granted it, in that kit's own colour and left bar (the same
 *  reading a concerto or energy source gets in the action log), then the stat and the value. */
const statRow = (e: PanelRow, owner: string, slotHue: Map<string, string>, noStat = false): string => {
  const percent = isPercent(e.stat);
  const stat = splitStat(e.stat)[0];
  // the cell's own member, not the entry's `owner`: every panel here is one member's piece and is
  // filtered to what that member put up, while `owner` is `State.sourceOf` — one entry per Gear, so
  // a sonata two of them wear reads as whoever equipped it last
  return `<tr class="stat${e.dim ? " one" : ""}"><td class="s" `
    + `style="--own:${slotHue.get(owner) ?? FALLBACK_HUE}">${esc(e.source)}</td>`
    + (noStat ? "" : `<td class="k">${esc(statLabel(e.stat))}</td>`)
    + `<td class="v">${percent ? `${fmtPct(e.value / statDisplayScale(stat))}%`
      : fmt(e.value / statDisplayScale(stat))}</td></tr>`;
};
/** A loadout cell's hover: what the pieces grant the character screen (`menuStats()`), and under
 *  it what their buffs are worth at their peak. Nothing of either — a chain node that only changes
 *  a cast — gets no panel at all. */
export function piecePopover(run: TeamRun, pieces: Gear[], owner: string, slotHue: Map<string, string>): string {
  const own = new Set(pieces);
  const stats = menuStats(pieces);
  const constant = constantKeys(stats);
  const grantedOn = run.state?.grantedOn;
  const grantedBy = run.state?.grantedBy;
  // a panel over several pieces reads in their own order rather than in the order the fight
  // happened to put them up — a chain's nodes S1 first, then S2. `menuStats` already walks
  // `pieces`, so only the buffs need it; the sort is stable, so one piece's own keep fight order
  const order = new Map(pieces.map((g, i): [Gear, number] => [g, i]));
  const rank = (e: StatEntry) => order.get((e.gear ? grantedBy?.get(e.gear) : undefined) ?? e.gear!) ?? 0;
  // whose copy of the piece this is: two members wearing one sonata share the Gear, so a branch
  // written for the other one (Song of Feathered Trace's two feathers) would otherwise read on
  // both cells. A piece paying out of its own hook grants nothing, so that falls back to the slot
  // the line was actually recorded on.
  const mine = (e: StatEntry, slot: string) => (grantedOn?.get(e.gear!) ?? slot) === owner;
  const buffs = buffStats(run, (root, e, slot) => own.has(root) && !constant.has(lineKey(e)) && mine(e, slot));
  return statsPanel(stats, buffs.sort((a, b) => rank(a) - rank(b)), owner, slotHue);
}
/** The resonator's own hover, under her name: her kit's flat stats, and the buffs the kit itself
 *  brings — the ones her talents, inherents, chain nodes and Resonance Mode put up, plus everything
 *  her own casts do, a cast belonging to no equipped piece. Anything rooted in a piece somebody
 *  equipped is that piece's, and reads on its own cell (or on its owner's column) rather than twice.
 *  `kit` is in the order it reads in: the resonator's own pieces, then the mode, then S1 up. */
export function resonatorPopover(run: TeamRun, kit: Gear[], equipped: Set<Gear>, owner: string, slotHue: Map<string,
    string>): string {
  const own = new Set(kit);
  const stats = menuStats(kit);
  const constant = constantKeys(stats);
  const mine = (root: Gear, e: StatEntry) => e.owner === owner && (own.has(root) || !equipped.has(root)) &&
    !constant.has(lineKey(e));
  // a cast's own buff roots in nothing on the list, and reads with the resonator's
  const order = new Map(kit.map((g, i): [Gear, number] => [g, i]));
  const rank = (e: StatEntry) => order.get((e.gear ? run.state?.grantedBy.get(e.gear) : undefined) ?? e.gear!) ?? 0;
  return statsPanel(stats, buffStats(run, mine).sort((a, b) => rank(a) - rank(b)), owner, slotHue);
}
/** `noStat` drops the middle column, for a list whose sources already name their own stat (a
 *  substat spread: "ChemX32 - Crit Dmg" beside a Crit Dmg column said it twice). */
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
