/**
 * Hover panels: the markup every popover is built from (stat traces, action info, held buffs,
 * damage breakdowns, loadouts, the DPR table) and `wireSourcePanels`, which opens them.
 */
import { Stat, Attribute, Type, Subtype, Cast, Input, scopedStat, splitStat, isPercent, statLabel, TAG_NAME, NODE_NAME, statDisplayScale, splitStop, atDelays, isHeldInput } from "../engine/stats.js";
import type { StatKey, Tag } from "../engine/stats.js";
import { iconOf, iconNamed } from "./icons.js";
import type { StatEntry } from "../engine/state.js";
import { Sonata, Weapon } from "../engine/gear.js";
import type { Buff, Gear } from "../engine/gear.js";
import { menuStats, panelStats } from "../engine/context.js";
import { substatRollBuffs, litStats, Substat } from "../echoes/substats.js";
import { erRollsFor } from "../solve/teamrun.js";
import { mainstatSlotBuffs } from "../echoes/mainstats.js";
import { TUNE_BREAK_ENEMY } from "../resonators/tunebreak.js";
import { Echo } from "../echoes/echoes.js";
import type { HeldBuff } from "../engine/state.js";
import type { ChainGroup, ResolvedSnapshot } from "../engine/evaluate.js";
import { fmt, fmtExact, fmtPct } from "./display.js";
import type { Column, TraceEntry, InfoEntry, RowHit } from "./display.js";
import type { Member, Combo } from "../solve/solver.js";
import { loadoutName } from "../solve/solver.js";
import { hitsOf } from "../solve/teamrun.js";
import type { TeamRun } from "../solve/teamrun.js";
import { results, FALLBACK_HUE, weaponHue } from "./model.js";
import { SUBSTAT_LABEL } from "./substatvalue.js";
import type { SubstatGain } from "./substatvalue.js";
import type { Action } from "../engine/rotation.js";

export const esc = (s: unknown): string => String(s)
  .replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");

/** A touch screen has no click, so nothing the page asks for is spelt as one there. The two
 *  wordings every such line is built from, settled once: the pointer cannot change mid-session. */
const coarse = matchMedia("(pointer: coarse)").matches;
export const CLICK = coarse ? "Tap" : "Click";
export const CLICKING = coarse ? "tapping" : "clicking";

/** A panel parked as its cell's `data-pop` attribute — a string the parser scans but never builds;
 *  `wireSourcePanels` parses it on first hover. Single-quoted so the markup's own `"` stay raw. */
export const lazyPop = (html: string): string => (html
  ? ` data-pop='${html.replace(/&/g, "&amp;").replace(/'/g, "&#39;")}'` : "");

/** A panel not even *built* until first hover — `buildPop()` gets the kind and key then. */
export const deferredPop = (kind: string, key: string): string => ` data-pop-kind="${kind}" data-pop-key="${esc(key)}"`;

function buildPop(kind: string, key: string): string {
  if (kind === "dpr") {
    const run = results.get(key);
    return run ? `<span class="pop dpr">${dprTable(run)}</span>` : "";
  }
  return "";
}

/** How many viewport px one page px is: under a `zoom` on `html`, rects are viewport px while
 *  clientWidth/scrollTop/style px are page px. Measured, so a zoom put back needs no change here. */
export const zoom = (): number => {
  const w = document.body.clientWidth;
  return w ? document.body.getBoundingClientRect().width / w : 1;
};
/** `getBoundingClientRect()` in page px. */
export const rect = (el: Element): DOMRect => {
  const r = el.getBoundingClientRect(), z = zoom();
  return z === 1 ? r : new DOMRect(r.x / z, r.y / z, r.width / z, r.height / z);
};

/** Where a copied block is headed: a picture of it, Discord's plain text, or a spreadsheet's cells. */
export type CopyMode = "image" | "discord" | "sheets";

/** What Ctrl+C copies a block as on every page: the copy button pressed last, kept across reloads —
 *  an image until one is. */
const COPY_MODE_KEY = "wuwa.copyMode";
export function copyModeNow(): CopyMode {
  try {
    const kept = localStorage.getItem(COPY_MODE_KEY);
    if (kept === "sheets" || kept === "discord") return kept;
  } catch { /* no storage */ }
  return "image";
}
export function keepCopyMode(mode: CopyMode): void {
  try {
    localStorage.setItem(COPY_MODE_KEY, mode);
  } catch { /* no storage */ }
}
/** The copy buttons under a finished block, each `data-copy` its mode. */
export const COPY_ITEMS = ([["image", "Copy as Image"], ["sheets", "Copy to Sheets"], ["discord", "Copy to Discord"]] as const)
  .map(([mode, label]) => `<button type="button" class="ctxitem" data-copy="${mode}">${label}</button>`).join("");

/** Copy a block of cells, with an HTML table for spreadsheets and rich editors, which split it into
 *  cells. Its plain text is, for Discord, padded to each column's longest in a ``` block, which lines
 *  up in a fixed-width font; for Sheets, tab-separated, which a paste splits into cells too. */
export function copyBlock(rows: string[][], mode: CopyMode = "discord"): void {
  const wide = rows[0]?.map((_, c) => Math.max(...rows.map((r) => r[c]!.length))) ?? [];
  const text = rows.map((r) => r.map((t, c) => t.padEnd(wide[c]!)).join("  ").trimEnd()).join("\n");
  const plain = mode === "sheets" ? rows.map((r) => r.join("\t")).join("\n") : "```\n" + text + "\n```";
  const html = `<table>${rows.map((r) => `<tr>${r.map((t) => `<td>${esc(t)}</td>`).join("")}</tr>`).join("")}</table>`;
  const clip = navigator.clipboard;
  if (!clip) return;
  const write = typeof ClipboardItem === "undefined"
    ? clip.writeText(plain)
    : clip.write([new ClipboardItem({
      "text/plain": new Blob([plain], { type: "text/plain" }),
      "text/html": new Blob([html], { type: "text/html" }),
    })]);
  write.catch(() => clip.writeText(plain).catch(() => { /* nowhere to put it */ }));
}

/** Open panels are parked in <body> and outlive the page they belong to. */
export const clearPops = (): void => { document.body.querySelectorAll(":scope > .pop").forEach((el) => el.remove()); };

const unit = (r: TraceEntry): string => ((r.percent ?? (r.stat !== undefined ? isPercent(r.stat) : false)) ? "%" : "");

// energy's cast section ahead of its hits' and their multiplier (display.ts)
const SECTION_ORDER = ["base", "bonus", "flat", "final", "cast", "energy"];
const SECTION_RANK = (key: string | null): number => {
  if (key === null) return -1;
  const word = key.split(" ")[0]!.toLowerCase();
  const i = SECTION_ORDER.indexOf(word);
  return i === -1 ? SECTION_ORDER.length + 1 : i;
};

export const panelRow = (r: TraceEntry, slotHue: Map<string, string>, { noSource = false, digits }: { noSource?: boolean; digits?: number } = {}): string => {
  const own = r.owner !== undefined ? (slotHue.get(r.owner ?? "") ?? TUNE_BREAK_ENEMY.color) : null;
  const label = r.label ?? (r.stat !== undefined ? statLabel(r.stat) : "");
  const source = (r.count ?? 1) > 1 ? `${r.source} x${r.count}` : r.source;
  // the panel is the exact figure unless the row asks for a length — a derived ratio does, since
  // its decimals run as long as the division does
  // a percent reads to two decimals, rounded
  // `digits` rounds every plain figure in the panel (energy's gains, to two)
  const d = r.digits ?? (r.mult ? undefined : digits);
  const show = (v: number): string => (unit(r) ? fmtPct(v) : d === undefined ? fmtExact(v) : fmt(v, d, true));
  const value = `<td class="v">${r.text !== undefined ? esc(r.text)
    : r.mult ? `&times;${show(r.value)}` : `${show(r.value)}${unit(r)}`}</td>`;
  if (r.summary) return `<tr class="sum${r.joined ? " joined" : ""}"><td class="k">${esc(label)}</td>${value}</tr>`;
  return noSource
    ? `<tr><td class="k">${esc(label)}</td>${value}</tr>`
    : `<tr><td class="s"${own ? ` style="--own:${own}"` : ""}>${esc(source || label)}</td>${value}</tr>`;
};

/** A stat column's panel: rows grouped by section, then the Total. An empty list is still a panel;
 *  only `undefined` (never traced) has none. */
/** `empty` replaces the heading a panel with nothing feeding it opens with — for a cell whose
 *  answer varies by row rather than by column (a dot/tune hit's own scaling constant). */
export function popover(col: Column, rows: TraceEntry[] | undefined, total: number | string | null | undefined, slotHue: Map<string, string>, suffix = "", empty = ""): string {
  if (!rows) return "";
  const noSource = col.key === "avg";
  // energy's gains read to two decimals; every other panel is exact
  const digits = col.key === "energy" ? 2 : undefined;
  const row = (r: TraceEntry) => panelRow(r, slotHue, { noSource, digits });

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

  const body = sections.map(({ key, rows: group }) =>
    `<tr class="sec"><td colspan="2">${esc(key ?? col.full ?? col.label)}</td></tr>`
    + group.map(row).join("")).join("");
  // `empty` is a sentence about this row's own scaling, not a label over a group of rows, so it
  // reads in the rows' own type (`.sec.plain`) rather than the heading's small uppercase
  const titled = sections.length ? body
    : `<tr class="sec${empty ? " plain" : ""}"><td colspan="2">`
      + `${esc(empty || (col.fullEmpty ?? col.full ?? col.label))}</td></tr>`;
  const sum = col.noTotal ? "" : `<tr class="sum"><td class="k">Total</td>`
    + `<td class="v">${col.percent ? `${fmtPct(total)}%` : digits !== undefined && typeof total === "number" ? fmt(total, digits, true) : fmtExact(total)}${esc(suffix)}</td></tr>`;
  // what follows the Total opens a heading wherever its section changes (energy's Energy Regen)
  const tail = after.map((r, i) => (r.section && r.section !== after[i - 1]?.section
    ? `<tr class="sec"><td colspan="2">${esc(r.section)}</td></tr>` : "") + row(r)).join("");
  return lazyPop(`<span class="pop stat${col.key === "avg" ? " damage" : ""}"><table>${titled}`
    + `${before.map(row).join("")}${sum}${tail}</table></span>`);
}

/** The avg cell's hover: every damaging hit the row landed — on average, on a crit, on none — each
 *  numbered within its own press (a group's start again at 1), then their totals under a rule. */
export function hitsPopover(hits: RowHit[]): string {
  if (!hits.length) return "";
  const row = (label: string, v: number[], cls = ""): string =>
    `<tr${cls}><td class="k">${esc(label)}</td>${v.map((x) => `<td class="v">${fmt(x, 0)}</td>`).join("")}</tr>`;
  const total = hits.reduce((t, h) => [t[0]! + h.avg, t[1]! + h.crit, t[2]! + h.noCrit], [0, 0, 0]);
  return lazyPop(`<span class="pop stat hits"><table>`
    + `<tr class="sec"><td>Hits</td><td>Avg</td><td>Crit</td><td>Base</td></tr>`
    + hits.map((h) => row(`Hit ${h.n}`, [h.avg, h.crit, h.noCrit])).join("")
    + row("Total", total, ' class="sum"')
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
  const line = (k: string, v: string | number, cls = ""): string => `<tr${cls}><td class="k">${esc(k)}</td><td class="v">${v}</td></tr>`;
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
    // a solved cut's last frames are the next press's input coming out (`inputDelay`), off the end of what it played
    const delay = solved ? Math.min(s.inputDelay ?? 0, cost.action + cost.global) : 0;
    const delayPast = Math.min(delay, cost.global);
    // "(c)" only where the cut, its input delay in, ends short of the whole animation
    if (solved) {
      const name = s.cutAt < press.animFrames ? `${s.action.name} (c)` : s.action.name;
      if (cost.action - (delay - delayPast)) rows.push(line(name, cost.action - (delay - delayPast)));
    } else rows.push(line(s.action.name, cost.action));
    // the world stood still for part of it: the clock takes it back off
    if (cost.timestop) rows.push(line("Timestop", -cost.timestop));
    // the cut it paid, right under it
    if (cost.global - delayPast) rows.push(line("Cancel Timing", cost.global - delayPast));
    // ...and the input it waited out: its precision, then a held input's buffer — all of it the hold's
    // where the next press is a held input
    const held = isHeldInput(s.nextInput);
    if (delay && !held) rows.push(line("Input Delay", Math.min(delay, s.delays.precision)));
    const hold = held ? delay : delay - s.delays.precision;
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
export function buffsPopover(member: string, gear: Gear[], local: HeldBuff[], global: HeldBuff[], enemy: HeldBuff[], slotHue: Map<string, string>): string {
  const showGear = GEAR_SECTION_ENABLED && gear.length > 0;
  if (!showGear && !local.length && !global.length && !enemy.length) {
    return lazyPop(`<span class="pop buffs"><table><tr class="sec"><td>No buffs</td></tr></table></span>`);
  }
  const order = [...slotHue.keys()];
  const rank = (b: HeldBuff) => { const i = order.indexOf(b.source); return i === -1 ? order.length : i; };
  const sorted = (buffs: HeldBuff[]) => [...buffs]
    .sort((a, b) => rank(a) - rank(b) || a.source.localeCompare(b.source) || a.name.localeCompare(b.name));
  // a timed buff shows what it has left, dimmed, after its name
  const left = (frames: number) => (frames > 0 ? ` <span class="left">(${Math.round(frames / 6) / 10}s)</span>` : "");
  const row = (name: string, hue: string, frames = 0) => `<tr><td class="s" style="--own:${hue}">${esc(name)}${left(frames)}</td></tr>`;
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
function eachHit(lines: ChainGroup[], slot: string | null, fn: (snap: ResolvedSnapshot, avg: number) => void): void {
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
    ...l.echoes.worn(combo.echo, combo.mainstat, l.spread(combo.highSubs, erRolls)).map((g): [string, Gear] => ["Echo", g])];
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
function menuStatRows(member: Member, combo: Combo, erRolls: number): { label: string; value: string }[] {
  const l = member.loadout;
  const pieces = l.pieces(combo.weapon, combo.echo, combo.mainstat, combo.sequence, combo.matrix !== null, combo.highSubs, erRolls);
  const entries = menuStats(pieces);
  const totals = new Map<number, number>();
  for (const e of entries) totals.set(e.stat, (totals.get(e.stat) ?? 0) + e.value);
  const get = (key: number) => totals.get(key) ?? 0;
  const folded = panelStats(pieces);

  const rows: { label: string; value: string }[] = [];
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
function declaredRows(buffs: Buff[], owner: string, fold: boolean, lit: StatKey[] = []): PanelRow[] {
  const rowsOf = (b: Buff): StatEntry[] => b.decl.stats.map((line) => {
    const [stat, value, tag] = line as readonly [Stat, number, Tag?];
    return { stat: tag === undefined ? stat : scopedStat(tag, stat), value, source: b.name, owner, gear: b };
  });
  if (!fold) return buffs.flatMap(rowsOf);
  // on the stats as well as the name — nothing guarantees one name is one stat, and two rolls
  // reading as one line would lose whichever of them came second
  const by = new Map<string, { rows: StatEntry[]; n: number }>();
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
  return [...by.values()].flatMap(({ rows, n }) => rows.map((e): PanelRow =>
    ({ ...e, value: e.value * n, source: `${e.source} x${n}`,
       dim: n === 1 && !lit.includes(e.stat) })));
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
type PanelRow = StatEntry & { dim?: boolean };

/** One line of a loadout panel: what granted it, in that kit's own colour and left bar (the same
 *  reading a concerto or energy source gets in the action log), then the stat and the value. */
const statRow = (e: PanelRow, owner: string, slotHue: Map<string, string>, noStat = false): string => {
  const percent = isPercent(e.stat);
  const stat = splitStat(e.stat)[0];
  // the cell's own member, not the entry's `owner`: every panel here is one member's piece and is
  // filtered to what that member put up, while `owner` is `State.sourceOf` — one entry per Gear, so
  // a sonata two of them wear reads as whoever equipped it last
  return `<tr class="stat${e.dim ? " one" : ""}"><td class="s" style="--own:${slotHue.get(owner) ?? FALLBACK_HUE}">${esc(e.source)}</td>`
    + (noStat ? "" : `<td class="k">${esc(statLabel(e.stat))}</td>`)
    + `<td class="v">${percent ? `${fmtPct(e.value / statDisplayScale(stat))}%` : fmt(e.value / statDisplayScale(stat))}</td></tr>`;
};

/** A loadout cell's hover: what the pieces grant the character screen (`menuStats()`), and under
 *  it what their buffs are worth at their peak. Nothing of either — a chain node that only changes
 *  a cast — gets no panel at all. */
function piecePopover(run: TeamRun, pieces: Gear[], owner: string, slotHue: Map<string, string>): string {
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
function resonatorPopover(run: TeamRun, kit: Gear[], equipped: Set<Gear>, owner: string, slotHue: Map<string, string>): string {
  const own = new Set(kit);
  const stats = menuStats(kit);
  const constant = constantKeys(stats);
  const mine = (root: Gear, e: StatEntry) =>
    e.owner === owner && (own.has(root) || !equipped.has(root)) && !constant.has(lineKey(e));
  // a cast's own buff roots in nothing on the list, and reads with the resonator's
  const order = new Map(kit.map((g, i): [Gear, number] => [g, i]));
  const rank = (e: StatEntry) => order.get((e.gear ? run.state?.grantedBy.get(e.gear) : undefined) ?? e.gear!) ?? 0;
  return statsPanel(stats, buffStats(run, mine).sort((a, b) => rank(a) - rank(b)), owner, slotHue);
}

/** `noStat` drops the middle column, for a list whose sources already name their own stat (a
 *  substat spread: "ChemX32 - Crit Dmg" beside a Crit Dmg column said it twice). */
function statsPanel(stats: PanelRow[], buffs: PanelRow[], owner: string, slotHue: Map<string, string>, heading = "Stats", noStat = false): string {
  const row = (e: PanelRow) => statRow(e, owner, slotHue, noStat);
  const cols = noStat ? 2 : 3;
  if (!stats.length && !buffs.length) return "";
  return lazyPop(`<span class="pop gear"><table>`
    + (stats.length ? `<tr class="sec"><td colspan="${cols}">${esc(heading)}</td></tr>${stats.map(row).join("")}` : "")
    + (buffs.length ? `<tr class="sec"><td colspan="${cols}">Buffs</td></tr>${buffs.map(row).join("")}` : "")
    + `</table></span>`);
}

/** A cell of the Equipment table a click swaps from where it stands (page/pickmenu.ts) — the
 *  resonator's own heading picks the chain level. */
export type PickKind = "sequences" | "weapons" | "mainslot" | "sonata" | "mainstats" | "substats";

/**
 * Loadouts: a column per member, the pieces a build is made of down the side. Each gear cell
 * hovers what that piece grants and Substats its roll spread; the chain level and Resonance Mode
 * ride on the name, whose hover carries theirs. The menu stats are a footer row that opens one
 * member's whole list at a time — a dozen rows of their own crowded out the pieces, and three
 * builds rarely show the same ones. `pickable` says which cells open a menu of other picks.
 */
export function loadoutTable(run: TeamRun, needs?: Map<string, Map<string, string>>, pickable?: (slot: number, kind: PickKind) => boolean): string {
  const erRolls = erRollsFor(run.teamKey, run.members, run.combo);
  const builds = run.members.map((m, i) => ({ member: m, combo: run.combo[i]!, erRolls: erRolls[i]!, slot: i }));
  const slotHue = new Map([...run.members.map((m): [string, string] => [m.name, m.color]),
    [TUNE_BREAK_ENEMY.name, TUNE_BREAK_ENEMY.color]]);
  const kitOf = ({ member, combo }: typeof builds[number]): Gear[] => {
    const l = member.loadout, r = l.resonator;
    return [r, r.talent, r.inherent1, r.inherent2, combo.matrix, l.mode, ...l.sequences.slice(0, combo.sequence)]
      .filter((g): g is Gear => g != null);
  };
  const pick = (slot: number, kind: PickKind): string =>
    (pickable?.(slot, kind) ? ` data-pick="${kind}" data-slot="${slot}"` : "");
  // everything anybody on the team holds — what tells a kit's own buff (put up by a cast, which
  // nobody equips) apart from a piece's
  const equipped = new Set(builds.flatMap(({ member, combo, erRolls: n }) =>
    member.loadout.pieces(combo.weapon, combo.echo, combo.mainstat, combo.sequence, combo.matrix !== null, combo.highSubs, n)
      .flatMap((g) => (g instanceof Echo ? [g, ...g.sources] : [g]))));

  // the resonator herself, under her own name, with any chain level and mode: her kit's own
  // pieces, which are every piece she holds that isn't one of the build picks the rows below list
  const head = `<div class="rtrow rthead"><div class="c lbl">Resonator</div>`
    + builds.map((b) => {
      const hover = resonatorPopover(run, kitOf(b), equipped, b.member.name, slotHue);
      return `<div class="c mem${hover ? " has" : ""}"${hover}${pick(b.slot, "sequences")} style="--mem:${b.member.color}">`
        + `${iconOf(b.member.loadout.resonator)}${esc(loadoutName(b.member.loadout, b.combo.sequence || undefined))}</div>`;
    }).join("")
    + `</div>`;
  const row = (label: string, cells: string[]): string =>
    `<div class="rtrow"><div class="c lbl">${esc(label)}</div>${cells.join("")}</div>`;
  const gearCell = (owner: string, g: Gear | null, pieces?: Gear[], picks = ""): string => {
    if (!g) return `<div class="c"></div>`;
    const hover = piecePopover(run, pieces ?? [g], owner, slotHue);
    // a weapon reads in its own colour (`weaponHue`)
    const hue = g instanceof Weapon ? ` style="--mem:${weaponHue(g)};color:${weaponHue(g)}"` : "";
    return `<div class="c${hover ? " has" : ""}"${hover}${picks}${hue}>${iconOf(g)}${esc(g.name)}</div>`;
  };

  const rows: string[] = [];
  rows.push(row("Weapon", builds.map((b) => gearCell(b.member.name, b.combo.weapon, undefined, pick(b.slot, "weapons")))));
  rows.push(row("Mainslot", builds.map((b) => gearCell(b.member.name, b.combo.echo.mainslot, undefined, pick(b.slot, "mainslot")))));
  // one row, named for the build's own set: the rest of it (a 3pc's 2pc beside it, a 5pc's own 2pc
  // half) reads inside that cell's panel, the way a 5pc's always has
  rows.push(row("Sonata", builds.map((b) => {
    const sets = b.combo.echo.sets;
    const pieces = sets.flatMap((g): Gear[] => (g instanceof Sonata ? [g, g.sonata2pc] : [g]));
    return gearCell(b.member.name, sets[0] ?? null, pieces, pick(b.slot, "sonata"));
  })));
  // Both spreads are their own list rather than a piece plus what it granted: five echoes' own
  // main and secondary stats, and the twenty-five rolls folded by stat. All Stats — nothing here
  // is granted mid-fight — and no collapsed totals above them, which only said the same sums twice.
  const spreadCell = (piece: { name: string }, owner: string, stats: PanelRow[], heading: string, noStat = false, picks = ""): string => {
    const hover = statsPanel(stats, [], owner, slotHue, heading, noStat);
    return `<div class="c has"${hover}${picks}>${esc(piece.name)}</div>`;
  };
  rows.push(row("Mainstats", builds.map((b) =>
    spreadCell(b.combo.mainstat, b.member.name,
      declaredRows(mainstatSlotBuffs(b.combo.mainstat), b.member.name, false), "Mainstats & Secondary Stats", false, pick(b.slot, "mainstats")))));
  rows.push(row("Substats", builds.map((b) => {
    const l = b.member.loadout;
    const piece = l.spread(b.combo.highSubs, b.erRolls);
    const rolls = substatRollBuffs(piece);
    const lit = litStats(l.resonator.maxEnergy);
    return spreadCell(piece, b.member.name, declaredRows(rolls, b.member.name, true, lit),
      `Substats (${rolls.length} lines)`, true, pick(b.slot, "substats"));
  })));
  // the menu stats are the row, not a hover off it: one member's whole list per cell
  rows.push(row("Menu Stats", builds.map((b) => {
    // Energy Regen and Crit Rate say in their own labels what is asked of them — detail.ts renders
    // those figures, since the ER requirement is the run's and not the build's
    const req = needs?.get(b.member.name);
    const stats = menuStatRows(b.member, b.combo, b.erRolls)
      .map((r) => {
        const need = req?.get(r.label);
        const label = need ? `${esc(r.label)} ${need}` : esc(r.label);
        return `<tr><td class="k">${label}</td><td class="v">${esc(r.value)}</td></tr>`;
      }).join("");
    return `<div class="c menustats"><table>${stats}</table></div>`;
  })));

  return `<div class="rtable loadout" style="--cols:${builds.length}">${head}${rows.join("")}</div>`;
}

/* -------------------------------------------------------------------------------- DPR table */

/** Damage per rotation: a row per member, Tune Break and Total, over the opener and loops 1-3 (however
 *  many more the 2 minutes fit), then the whole fight. With `lines` (the detail page) the team's damage
 *  over the whole fight fills a row under it; the comparison table's Total DPR hover passes none. */
export function dprTable(run: TeamRun, lines?: ChainGroup[][]): string {
  // An errored fight has no figures of its own: every rotation it reached is read off its log, hit by
  // hit, the one it stopped in standing at 0 since it never finished
  const errored = run.error !== undefined && lines ? lines : null;
  const sectionBySlot = errored ? errored.map((sec, k) => {
    const by = new Map<string, number>();
    if (k < errored.length - 1) eachHit(sec, null, (snap, avg) => by.set(snap.slot, (by.get(snap.slot) ?? 0) + avg));
    return by;
  }) : run.sectionBySlot;
  const sectionTotals = errored ? sectionBySlot.map((by) => [...by.values()].reduce((a, b) => a + b, 0)) : run.sectionTotals;
  const fightBySlot = errored ? new Map<string, number>() : run.fightBySlot;
  if (errored) for (const by of sectionBySlot) for (const [slot, v] of by) fightBySlot.set(slot, (fightBySlot.get(slot) ?? 0) + v);
  const grand = errored ? sectionTotals.reduce((a, b) => a + b, 0) : run.fightTotal;
  // the opener and loops 1-3 shown
  const whole = Math.min(sectionTotals.length, 4);
  const slotHue = new Map([...run.members.map((m): [string, string] => [m.name, m.color]),
    [TUNE_BREAK_ENEMY.name, TUNE_BREAK_ENEMY.color]]);
  const sections = ["Opener", ...Array.from({ length: whole - 1 }, (_, i) => `Loop ${i + 1}`)];
  const head = `<div class="rtrow rthead">`
    + `<div class="c"></div>`
    + sections.map((n) => `<div class="c num">${n}</div>`).join("")
    + `<div class="c num tot">Total</div>`
    + `</div>`;
  const valueCell = (value: number, cls = ""): string => `<div class="c num${cls}">${fmt(value)}</div>`;
  const rowLabel = (slot: string, mem: string): string => `<div class="c name"${mem}>${iconNamed(slot)}${esc(slot)}</div>`;

  const dataRow = (slot: string, color: string): string => `<div class="rtrow">`
    + rowLabel(slot, ` style="--mem:${color}"`)
    + sectionBySlot.slice(0, whole).map((by) => valueCell(by.get(slot) ?? 0)).join("")
    + valueCell(fightBySlot.get(slot) ?? 0, " tot")
    + `</div>`;

  const memberRows = run.members.map((m) => dataRow(m.name, m.color)).join("");
  const tuneBreakRow = dataRow(TUNE_BREAK_ENEMY.name, TUNE_BREAK_ENEMY.color);
  const totalRow = `<div class="rtrow total">`
    + rowLabel(TEAM_ROW, "")
    + sectionTotals.slice(0, whole).map((v) => valueCell(v)).join("")
    + valueCell(grand, " tot")
    + `</div>`;

  const chartRow = lines ? `<div class="rtrow dist"><div class="c distbody">${teamChart(teamCell(lines, slotHue))}</div></div>` : "";
  // every row but the chart's to its own content, the chart to whatever height the pane leaves
  const rowsCss = lines ? `;grid-template-rows:repeat(${run.members.length + 3}, max-content) 1fr` : "";
  return `<div class="rtable dpr" style="--secs:${whole + 1}${rowsCss}">`
    + `${head}${memberRows}${tuneBreakRow}${totalRow}${chartRow}</div>`;
}

/** The team's headline beside the tabbed tables: DPS, DPR, and each member's share of the first 4
 *  rotations, under a heading. Its rows take Contribution's heights (detail.ts's `sizeSummary`). */
export function summaryTable(run: TeamRun): string {
  const dpr = Math.floor(run.sectionTotals.reduce((a, b) => a + b, 0) / Math.max(1, run.sectionTotals.length));
  const by = run.sectionBySlot.slice(0, 4);
  const share = (slot: string): number => by.reduce((a, s) => a + (s.get(slot) ?? 0), 0);
  const slices = [...run.members.map((m) => ({ value: share(m.name), color: m.color })),
    { value: share(TUNE_BREAK_ENEMY.name), color: TUNE_BREAK_ENEMY.color }].filter((s) => s.value > 0);
  const total = slices.reduce((a, s) => a + s.value, 0);
  return `<div class="rtable tsum">`
    + `<div class="rtrow rthead"><div class="c">Summary</div></div>`
    + `<div class="tdps"><span class="fig big"><b>${fmt(Math.floor(run.total))}</b><span>DPS</span></span><span class="over">${fmt(run.seconds / 60, 1)}min</span></div>`
    + `<div class="tdpr"><span class="fig mid"><b>${fmt(dpr)}</b><span>AVG DPR</span></span></div>`
    + `<div class="tpie">${total > 0 ? donutSvg(slices, total) : `<p class="nodist">No damage.</p>`}</div>`
    + `</div>`;
}

/** Ring segments clockwise from twelve o'clock, painted as the pies' wedges, each share's % set just
 *  outside it in its colour. */
function donutSvg(slices: { value: number; color: string }[], total: number): string {
  const r = 116, w = 50, pad = 62, size = 2 * (r + pad), c = size / 2, f = (n: number): string => n.toFixed(2);
  const at = (turn: number, rad: number): [number, number] =>
    [c + rad * Math.sin(turn * 2 * Math.PI), c - rad * Math.cos(turn * 2 * Math.PI)];
  let turn = 0;
  const parts = slices.map(({ value, color }, i) => {
    const from = turn, share = value / total;
    turn += share;
    const mid = from + share / 2, [lx, ly] = at(mid, r + 24);
    const anchor = Math.abs(Math.sin(mid * 2 * Math.PI)) < 0.2 ? "middle" : Math.sin(mid * 2 * Math.PI) > 0 ? "start" : "end";
    const label = `<text class="pc" style="--i:${i}" x="${f(lx)}" y="${f(ly)}" fill="${color}" text-anchor="${anchor}" dominant-baseline="middle">${Math.ceil(share * 100)}%</text>`;
    if (share > 0.999) return `<circle class="seg" style="--i:${i}" cx="${c}" cy="${c}" r="${r - w / 2}" fill="none" stroke="${color}" stroke-width="${w}"/>${label}`;
    const [ox0, oy0] = at(from, r), [ox1, oy1] = at(turn, r), [ix1, iy1] = at(turn, r - w), [ix0, iy0] = at(from, r - w);
    const big = share > 0.5 ? 1 : 0;
    // slides out along its own middle on hover, as a pie's wedge does
    const [dx, dy] = at(mid, 7);
    return `<path class="seg" style="--i:${i};--ox:${f(dx - c)}px;--oy:${f(dy - c)}px" d="M${f(ox0)},${f(oy0)} A${r},${r} 0 ${big},1 ${f(ox1)},${f(oy1)} L${f(ix1)},${f(iy1)}`
      + ` A${r - w},${r - w} 0 ${big},0 ${f(ix0)},${f(iy0)} Z" fill="${color}" stroke="${color}"/>${label}`;
  }).join("");
  return `<svg class="donut" viewBox="0 0 ${size} ${size}" font-size="20" role="img" style="--c:${c}px ${c}px">${parts}</svg>`;
}

/* ----------------------------------------------------------------------------- wiring */

/** The one panel the page drives itself rather than leaving to the click: the action log's
 *  avg-cell sum, shown while a block of them is dragged over (detail.ts's `wireCellSelect`).
 *  Installed by `wireSourcePanels`, which owns the placing and the single open panel. */
let driver: { show: (cell: Element, html: string, beside?: Element) => void; hide: () => void; hold: (on: boolean) => void; pinnedOn: (cell: Element) => boolean } | null = null;

/** Show `html` over `cell` in place of whatever that cell carries, until `dropPanel()` or the next
 *  click anywhere. Safe to call on every pointer move: it rebuilds and re-places, which is how the
 *  sum keeps up with the drag. With `beside` (a block's copy buttons) it stands to that one's left
 *  instead, a small gap off it and level with its top. */
export const drivePanel = (cell: Element, html: string, beside?: Element): void => driver?.show(cell, html, beside);
export const dropPanel = (): void => driver?.hide();
/** Shut the panels for as long as a press is down — nothing the pointer crosses mid-drag opens one
 *  (detail.ts's `wireCellSelect`), and a driven panel is still free to stand. */
export const holdPanels = (on: boolean): void => driver?.hold(on);
/** Does a clicked-open panel stand on `cell` (or a part of it) right now? */
export const panelOpenOn = (cell: Element): boolean => driver?.pinnedOn(cell) ?? false;

/**
 * Open a cell's panel on hover. A closed panel is detached and kept in `built` (only the open one
 * is ever in the document — hundreds of parked panels were re-styled on every pass). The action
 * log's cells and the Team Avg DPR cell open on a click instead, and stay open until the next
 * click elsewhere (`clickOpen`).
 */
export function wireSourcePanels(root: HTMLElement): void {
  const GAP = 4, EDGE = 6;
  let open: HTMLElement | null = null;
  let openHome: Element | null = null;
  let pinned = false;

  clearPops();
  const built = new WeakMap<Element, HTMLElement>();

  const close = (): void => {
    open?.remove();
    open = null;
    openHome = null;
    pinned = false;
  };

  const place = (cell: Element, pop: HTMLElement, beside?: Element): void => {
    if (pop.parentElement !== document.body) document.body.appendChild(pop);
    pop.style.visibility = "hidden";
    pop.style.display = "block";
    const c = rect(cell);
    const p = rect(pop);
    const winW = innerWidth / zoom(), winH = innerHeight / zoom();
    // comparison table: off the cell's left edge, viewport-bounded. Detail page: numeric columns
    // hang off the right edge, text columns the left, clamped to the table's own left edge.
    const onTable = !!cell.closest(".tcwrap");
    const natural = !onTable && cell.classList.contains("num") ? c.right - p.width : c.left;
    const wrap = onTable ? null : cell.closest(".gridwrap");
    const tableLeft = wrap ? rect(wrap).left : EDGE;
    const minLeft = Math.max(EDGE, tableLeft);
    const left = Math.max(minLeft, Math.min(natural, winW - p.width - EDGE));
    const above = c.top - p.height - GAP;
    const below = c.bottom + GAP;
    const fitsBelow = below + p.height <= winH - EDGE;
    const top = fitsBelow ? below : Math.max(EDGE, above);
    const by = beside ? rect(beside) : null;
    pop.style.left = `${by ? Math.max(EDGE, by.left - GAP - p.width) : left}px`;
    pop.style.top = `${by ? by.top : top}px`;
    pop.style.visibility = "";
    open = pop;
    openHome = cell;
  };

  /** What inside the hovered cell owns a panel: the cell itself for nearly everything, but a panel
   *  can hang off one part of a cell instead (the Energy Regen label's own figure), and then that
   *  part is what the panel is placed against. `built` is checked on the way up as well as the
   *  attributes, since building a panel takes its `data-pop` off again. */
  const homeIn = (target: Element, cell: Element): Element => {
    for (let el: Element | null = target; el && el !== cell; el = el.parentElement) {
      const data = (el as HTMLElement).dataset;
      if (built.has(el) || data?.pop !== undefined || data?.popKind !== undefined) return el;
    }
    return cell;
  };

  const panelIn = (target: EventTarget | null): { cell: Element | null; pop: HTMLElement | null } => {
    const cell = (target as Element | null)?.closest?.(".c") ?? null;
    if (!cell) return { cell: null, pop: null };
    const home = homeIn(target as Element, cell);
    if (open && openHome === home) return { cell: home, pop: open };
    const kept = built.get(home);
    if (kept) return { cell: home, pop: kept };
    const data = (home as HTMLElement).dataset;
    const markup = data?.pop ?? (data?.popKind ? buildPop(data.popKind, data.popKey ?? "") : undefined);
    if (!markup) return { cell: home, pop: null };
    const box = document.createElement("div");
    box.innerHTML = markup;
    home.removeAttribute("data-pop");
    const pop = box.firstElementChild as HTMLElement | null;
    if (pop) built.set(home, pop);
    return { cell: home, pop };
  };

  // while a driven panel stands it is the only one: the hover handlers below all stand down, and
  // nothing but `dropPanel()` or the next click takes it off the screen. `held` is the press's own
  // shutter — no panel of any kind while the pointer is down.
  let driven = false;
  let held = false;
  driver = {
    show: (cell, html, beside) => {
      close();
      driven = true;
      const box = document.createElement("div");
      box.innerHTML = html;
      const pop = box.firstElementChild as HTMLElement | null;
      if (pop) place(cell, pop, beside);
    },
    hide: () => {
      driven = false;
      close();
    },
    hold: (on) => {
      held = on;
      if (on) close();
    },
    pinnedOn: (cell) => pinned && !!openHome && cell.contains(openHome),
  };

  /** Cells whose panel waits for a click and then stays put. The whole action log reads this way:
   *  its cells are pressed and dragged over to pick a block out (detail.ts's `wireCellSelect`), and
   *  a panel opening under the pointer on the way would fight that. */
  const clickOpen = (cell: Element): boolean => !!cell.closest(".grid") || cell.classList.contains("teamdpr");

  document.addEventListener("mouseover", (e) => {
    if (driven || held || pinned) return;
    if (open && open.contains(e.target as Node)) return;
    const hovered = (e.target as Element | null)?.closest?.(".c") ?? null;
    // a panel hung off one part of the cell (a forte bar) stays while the pointer is in that cell
    if (hovered && clickOpen(hovered)) { if (!openHome || !hovered.contains(openHome)) close(); return; }
    const { cell, pop } = panelIn(e.target);
    if (pop === open) return;
    close();
    if (pop) place(cell!, pop);
  });

  document.addEventListener("mouseout", (e) => {
    if (driven || held || pinned) return;
    const to = e.relatedTarget as Node | null;
    if (to && (root.contains(to) || (open && open.contains(to)))) return;
    close();
  });

  addEventListener("click", (e) => {
    if (held) return;
    // a driven panel (the block's sum) is read, not clicked: any click takes it off and goes no
    // further, the same way a pinned one swallows the click that closes it
    if (driven) {
      driven = false;
      close();
      return;
    }
    if (pinned) {
      if (open?.contains(e.target as Node)) return;
      const onHome = !!openHome?.contains(e.target as Node);
      close();
      // the click that closes a panel on its own cell does only that: a cut's tag sits in a group's
      // name, whose row would otherwise open or close under it
      if (onHome) {
        e.preventDefault();
        return;
      }
    }
    // a captured press (the log's cell select) lands its click on the cell or its row: read the
    // deepest cell part under the pointer instead, so a panel hung off one bar of a cell opens
    let target = e.target as Element | null;
    const under = document.elementsFromPoint(e.clientX, e.clientY).find((el) => el.closest(".c") && target?.contains?.(el));
    if (under) target = under;
    const { cell, pop } = panelIn(target);
    if (!cell) return;
    const onCaret = !!(e.target as Element | null)?.closest?.(".caret");
    // a group's name has no panel, so its click falls through to the row's label and expands it
    if (clickOpen(cell) && !onCaret && pop) {
      e.preventDefault();
      const same = openHome === cell;
      close();
      if (!same) { place(cell, pop); pinned = true; }
      return;
    }
    if (cell.querySelector(":scope > .caret")) close();
  });

  addEventListener("scroll", () => { if (!driven) close(); }, true);
  addEventListener("resize", () => { if (!driven) close(); });
}

/* --------------------------------------------------------------------- damage distribution */

/** One wedge of a pie. `color: null` draws no wedge at all — the node pie's own share of damage
 *  that carries no node, left as a gap in the circle rather than a slice of its own. */
interface Slice { label: string; value: number; color: string | null }
/** A resonator's two pies over the whole fight. */
interface PieCell { total: number; types: Slice[]; nodes: Slice[] }
/** The team's damage over time: every hit on a time axis, and the actions that led it. */
interface TeamChart { total: number; bars: Bar[]; acts: BarAction[] }
/** One hit of the rotation, in the order it was cast, the real frames its press played, and which
 *  of the figure's actions it is. */
interface Bar { dmg: number; frames: number; color: string; act: number }
/** One action's whole contribution to a figure, folded over every cast of it. */
interface BarAction { name: string; color: string; dmg: number; casts: number }
/** The label the team's own row wears. */
const TEAM_ROW = "Team Total";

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
const typeLabel = (type: Type | null, subtype: Subtype | null): string =>
  [subtype, type].filter((t): t is Type | Subtype => t !== null).map((t) => TAG_NAME[t]).join(" ") || "Untyped";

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
    const curve = (dx: number, dy: number): string =>
      `M${f(px + dx)},${f(py + dy)} C${f(bx + dx)},${f(by + dy)} ${tail}`;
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

  return `<svg class="pie" viewBox="0 0 ${width} ${f(height)}" font-size="${font}" role="img" style="--c:${cx}px ${f(cy)}px">${groups}${labels}</svg>`;
}


/**
 * The team's own figure: every hit of the sections it covers, in cast order and in its caster's
 * colour, each pointing at the action it came from, folded over every cast of it for the hover.
 */
function teamCell(sections: ChainGroup[][], slotHue: Map<string, string>): TeamChart {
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
        at = acts.push({ name: act.name, color: slotHue.get(snap.slot) ?? TUNE_BREAK_ENEMY.color, dmg: 0, casts: 0 }) - 1;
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
  const lit = (hex: string): string => `#${[1, 3, 5].map((k) => Math.min(255, Math.round(parseInt(hex.slice(k, k + 2), 16) * 1.35))
    .toString(16).padStart(2, "0")).join("")}`;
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
    + `<line class="axis" vector-effect="non-scaling-stroke" x1="${left}" y1="${top + plotH}" x2="${width - right}" y2="${top + plotH}"/>`
    + rects
    + `</svg>`;
}

/** `.chartwrap` is what the drawing is sized against rather than the drawing itself: an svg with a
 *  viewBox asks for the height its own ratio comes to, which would otherwise set the row's. */
function teamChart(chart: TeamChart): string {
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
    + `${iconOf(m.loadout.resonator)}${esc(loadoutName(m.loadout, run.combo[i]!.sequence || undefined))}</div>`).join("")
  + `</div>`;

/** What one roll of each substat is worth to each member, as a bar chart: the y axis (share of the
 *  team total) down the label column, shared by every member's own run of bars beside it. `gains`
 *  null while they are still being worked out (substatvalue.ts). */
export function substatValueTable(run: TeamRun, gains: SubstatGain[][] | null): string {
  const wrap = (body: string): string =>
    `<div class="rtable memcols substatval" style="--cols:${run.members.length}">${memberHead(run)}${body}</div>`;
  const note = (text: string): string => wrap(`<div class="rtrow"><div class="c tbdbody"><p class="nodist">${text}</p></div></div>`);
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
  const grid = ticks.map((t) => `<span class="svgrid${Math.abs(t) < 1e-9 ? " zero" : ""}" style="bottom:${at(t)}%"></span>`).join("");

  const axis = `<div class="c lbl svaxis"><div class="svtitle">% of Team Total Damage Gained</div><div class="svcol">`
    + `<div class="svplot">${ticks.map((t) => `<span class="svtick" style="bottom:${at(t)}%">${fmt(t, digits, true)}%</span>`).join("")}</div>`
    + `<div class="svx"></div></div></div>`;
  const flat = new Set([Substat.FlatAtk, Substat.FlatHp, Substat.FlatDef]);
  const cells = run.members.map((m, i) => {
    const own = shown[i]!;
    const bars = own.map((g) => {
      const name = SUBSTAT_LABEL[g.sub];
      const pop = lazyPop(`<span class="pop note">${esc(`${name} (${fmt(g.value, 1)}${flat.has(g.sub) ? "" : "%"}): ${fmt(g.pct, 2, true)}% of team total, ${fmt(g.dmg)} dmg`)}</span>`);
      const from = at(Math.min(0, g.pct)), to = at(Math.max(0, g.pct));
      return `<span class="svbar has"${pop}><i${g.pct < 0 ? ` class="neg"` : ""} style="bottom:${from}%;height:${to - from}%"></i></span>`;
    }).join("");
    const labels = own.map((g) => `<span><b>${esc(SUBSTAT_LABEL[g.sub])}</b></span>`).join("");
    return `<div class="c svcell" style="--mem:${m.color}"><div class="svplot">${grid}<div class="svbars">${bars}</div></div>`
      + `<div class="svx">${labels}</div></div>`;
  }).join("");
  return wrap(`<div class="rtrow svrow">${axis}${cells}</div>`
    + `<div class="rtrow"><div class="c lbl"></div><div class="c svnote">Substat values are calculated by removing one substat and measuring the damage loss.</div></div>`);
}

/** Each member's damage by type and by node over all four rotations: a column per member under
 *  their name, as Equipment lays them out, the two pies a row each filling the pane's height. */
export function distributionTable(run: TeamRun, lines: ChainGroup[][]): string {
  const flat = lines.flat();
  const cells = run.members.map((m) => distCell(flat, m.name, m.color));
  const pieRow = (label: string, slices: (c: PieCell) => Slice[]): string =>
    `<div class="rtrow pierow"><div class="c lbl">${label}</div>`
    // each slice's name and share, for a copied block (detail.ts's `distCopy`)
    + cells.map((c) => `<div class="c piecell" data-slices="${esc(JSON.stringify(c.total > 0
      ? slices(c).map((s) => [s.label, `${fmt((s.value / c.total) * 100, 1)}%`]) : []))}">${c.total > 0
      ? `<div class="chartwrap">${pieSvg(slices(c), c.total)}</div>` : `<p class="nodist">No damage.</p>`}</div>`).join("")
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
    document.body.append(barPop);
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
interface BarGeometry { lefts: number[]; acts: number[]; byAct: Map<number, SVGRectElement[]> }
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
