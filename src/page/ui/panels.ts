/**
 * Hover panels: the markup every popover is built from (stat traces, action info, held buffs,
 * damage breakdowns, loadouts, the DPR table) and `wireSourcePanels`, which opens them.
 */
import { iconOf, iconNamed, loadoutIcon } from "./icons.js";
import { Sonata } from "../../engine/def/gear.js";
import type { Gear } from "../../engine/def/gear.js";
import { Weapon } from "../../engine/def/resonator.js";
import { substatRollBuffs, litStats } from "../../echoes/substats.js";
import { erRollsFor } from "../../solve/teamrun.js";
import type { TeamRun } from "../../solve/teamrun.js";
import { mainstatSlotBuffs } from "../../echoes/mainstats.js";
import { TUNE_BREAK_ENEMY } from "../../resonators/tunebreak.js";
import { Echo } from "../../echoes/echoes.js";
import type { ChainGroup } from "../../engine/score/result.js";
import { fmt } from "../display.js";
import { loadoutName } from "../../solve/solver.js";
import { results, weaponHue } from "../model.js";
import { esc, clearPops, rect, zoom } from "./dom.js";
import { lift } from "./layer.js";
import { resonatorPopover, piecePopover, statsPanel, declaredRows, menuStatRows, eachHit } from "./popovers.js";
import type { PanelRow } from "./popovers.js";
import { TEAM_ROW, teamChart, teamCell } from "../detail/charts.js";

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
export function loadoutTable(run: TeamRun, needs?: Map<string, Map<string, string>>, pickable?: (slot: number,
    kind: PickKind) => boolean): string {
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
    member.loadout.pieces(combo.weapon, combo.echo, combo.mainstat, combo.sequence, combo.matrix !== null,
      combo.highSubs, n)
      .flatMap((g) => (g instanceof Echo ? [g, ...g.sources] : [g]))));

  // the resonator herself, under her own name, with any chain level and mode: her kit's own
  // pieces, which are every piece she holds that isn't one of the build picks the rows below list
  const head = `<div class="rtrow rthead"><div class="c lbl">Resonator</div>`
    + builds.map((b) => {
      const hover = resonatorPopover(run, kitOf(b), equipped, b.member.name, slotHue);
      return `<div class="c mem${hover ? " has" : ""}"${hover}${pick(b.slot, "sequences")} style="--mem:`
        + `${b.member.color}">`
        + `${loadoutIcon(b.member.loadout)}${esc(loadoutName(b.member.loadout, b.combo.sequence ||
          undefined))}</div>`;
    }).join("")
    + `</div>`;
  const row = (label: string, cells: string[]): string =>
    `<div class="rtrow"><div class="c lbl">${esc(label)}</div>${cells.join("")}</div>`;
  const gearCell = (owner: string, g: Gear | null, pieces?: Gear[], picks = ""): string => {
    if (!g) return `<div class="c"></div>`;
    const hover = piecePopover(run, pieces ?? [g], owner, slotHue);
    // a weapon reads in its own colour, on its own ground (`weaponHue`, index.css `.wpn`)
    const hue = g instanceof Weapon ? ` wpn" style="--mem:${weaponHue(g)}` : "";
    return `<div class="c${hover ? " has" : ""}${hue}"${hover}${picks}>${iconOf(g)}${esc(g.name)}</div>`;
  };

  const rows: string[] = [];
  rows.push(row("Weapon", builds.map((b) => gearCell(b.member.name, b.combo.weapon, undefined,
    pick(b.slot, "weapons")))));
  rows.push(row("Mainslot", builds.map((b) => gearCell(b.member.name, b.combo.echo.mainslot, undefined,
    pick(b.slot, "mainslot")))));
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
  const spreadCell = (piece: { name: string }, owner: string, stats: PanelRow[], heading: string, noStat = false,
      picks = ""): string => {
    const hover = statsPanel(stats, [], owner, slotHue, heading, noStat);
    return `<div class="c has"${hover}${picks}>${esc(piece.name)}</div>`;
  };
  rows.push(row("Mainstats", builds.map((b) =>
    spreadCell(b.combo.mainstat, b.member.name,
      declaredRows(mainstatSlotBuffs(b.combo.mainstat), b.member.name, false), "Mainstats & Secondary Stats", false,
        pick(b.slot, "mainstats")))));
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

/** Damage per rotation: a row per member, Tune Break and Total, over the opener and loops 1-3, then the
 *  whole fight. With `lines` (the detail page) the team's damage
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
  const sectionTotals = errored ? sectionBySlot.map((by) => [...by.values()].reduce((a, b) => a + b, 0))
    : run.sectionTotals;
  const fightBySlot = errored ? new Map<string, number>() : run.fightBySlot;
  if (errored) for (const by of sectionBySlot) for (const [slot, v] of by) fightBySlot.set(slot,
    (fightBySlot.get(slot) ?? 0) + v);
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
  const rowLabel = (slot: string, mem: string,
    icon = iconNamed(slot)): string => `<div class="c name"${mem}>${icon}${esc(slot)}</div>`;

  const dataRow = (slot: string, color: string, icon?: string): string => `<div class="rtrow">`
    + rowLabel(slot, ` style="--mem:${color}"`, icon)
    + sectionBySlot.slice(0, whole).map((by) => valueCell(by.get(slot) ?? 0)).join("")
    + valueCell(fightBySlot.get(slot) ?? 0, " tot")
    + `</div>`;

  const memberRows = run.members.map((m) => dataRow(m.name, m.color, loadoutIcon(m.loadout))).join("");
  const tuneBreakRow = dataRow(TUNE_BREAK_ENEMY.name, TUNE_BREAK_ENEMY.color);
  const totalRow = `<div class="rtrow total">`
    + rowLabel(TEAM_ROW, "")
    + sectionTotals.slice(0, whole).map((v) => valueCell(v)).join("")
    + valueCell(grand, " tot")
    + `</div>`;

  const chartRow = lines
    ? `<div class="rtrow dist"><div class="c distbody">${teamChart(teamCell(lines, slotHue))}</div></div>` : "";
  // every row but the chart's to its own content, the chart to whatever height the pane leaves
  const rowsCss = lines ? `;grid-template-rows:repeat(${run.members.length + 3}, max-content) 1fr` : "";
  return `<div class="rtable dpr" style="--secs:${whole + 1}${rowsCss}">`
    + `${head}${memberRows}${tuneBreakRow}${totalRow}${chartRow}</div>`;
}

/** The team's headline beside the tabbed tables: DPS, DPR, and each member's share of the first 4
 *  rotations, under a heading. Its rows take Damage Chart's heights (detail.ts's `sizeSummary`). */
export function summaryTable(run: TeamRun): string {
  const dpr = Math.floor(run.sectionTotals.reduce((a, b) => a + b, 0) / Math.max(1, run.sectionTotals.length));
  const by = run.sectionBySlot.slice(0, 4);
  const share = (slot: string): number => by.reduce((a, s) => a + (s.get(slot) ?? 0), 0);
  const slices = [...run.members.map((m) => ({ value: share(m.name), color: m.color })),
    { value: share(TUNE_BREAK_ENEMY.name), color: TUNE_BREAK_ENEMY.color }].filter((s) => s.value > 0);
  const total = slices.reduce((a, s) => a + s.value, 0);
  // the thousands commas set small, so they don't stand as tall as the digits
  const big = (n: number): string => fmt(n).replace(/,/g, `<span class="sep">,</span>`);
  return `<div class="rtable tsum">`
    + `<div class="rtrow rthead"><div class="c">Summary</div></div>`
    + `<div class="tdps"><span class="fig big"><b>${big(Math.floor(run.total))}</b><span>DPS</span></span><span `
        + `class="over">${fmt(run.seconds, 1, true)} sec</span></div>`
    + `<div class="tdpr"><span class="fig mid"><b>${big(dpr)}</b><span>DPR</span></span><span `
        + `class="over">${fmt(run.sectionSeconds.slice(0, 4).reduce((a, b) => a + b, 0)
          / Math.max(1, Math.min(4, run.sectionSeconds.length)), 1, true)} sec</span></div>`
    + `<div class="tpie">${total > 0 ? donutSvg(slices, total) : ""}</div>`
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
    const anchor = Math.abs(Math.sin(mid * 2 * Math.PI)) < 0.2 ? "middle" : Math.sin(mid * 2 * Math.PI) > 0 ? "start"
      : "end";
    const label = `<text class="pc" style="--i:${i};--mem:${color}" x="${f(lx)}" y="${f(ly)}" text-anchor="`
      + `${anchor}" dominant-baseline="middle">${Math.floor(share * 100)}%</text>`;
    if (share > 0.999) return `<circle class="seg" `
      + `style="--i:${i};--mem:${color}" cx="${c}" cy="${c}" r="${r - w / 2}" fill="none" stroke-width="${w}"/>`
        + `${label}`;
    const [ox0, oy0] = at(from, r), [ox1, oy1] = at(turn, r), [ix1, iy1] = at(turn, r - w), [ix0, iy0] = at(from,
      r - w);
    const big = share > 0.5 ? 1 : 0;
    // slides out along its own middle on hover, as a pie's wedge does
    const [dx, dy] = at(mid, 7);
    return `<path class="seg" style="--i:${i};--mem:${color};`
      + `--ox:${f(dx - c)}px;--oy:${f(dy - c)}px" d="M${f(ox0)},${f(oy0)} A${r},${r} 0 ${big},1 `
        + `${f(ox1)},${f(oy1)} L${f(ix1)},${f(iy1)}`
      + ` A${r - w},${r - w} 0 ${big},0 ${f(ix0)},${f(iy0)} Z"/>${label}`;
  }).join("");
  return `<svg class="donut" viewBox="0 0 ${size} ${size}" font-size="20" role="img" `
    + `style="--c:${c}px ${c}px">${parts}</svg>`;
}

/* ----------------------------------------------------------------------------- wiring */

/** The one panel the page drives itself rather than leaving to the click: the action log's
 *  avg-cell sum, shown while a block of them is dragged over (detailcells.ts's `wireCellSelect`).
 *  Installed by `wireSourcePanels`, which owns the placing and the single open panel. */
let driver: { show: (cell: Element, html: string, beside?: Element) => void; hide: () => void;
  hold: (on: boolean) => void; pinnedOn: (cell: Element) => boolean } | null = null;

/** Show `html` over `cell` in place of whatever that cell carries, until `dropPanel()` or the next
 *  click anywhere. Safe to call on every pointer move: it rebuilds and re-places, which is how the
 *  sum keeps up with the drag. With `beside` (a block's copy buttons) it stands to that one's left
 *  instead, a small gap off it and level with its top. */
export const drivePanel = (cell: Element, html: string, beside?: Element): void => driver?.show(cell, html, beside);
export const dropPanel = (): void => driver?.hide();
/** Shut the panels for as long as a press is down — nothing the pointer crosses mid-drag opens one
 *  (detailcells.ts's `wireCellSelect`), and a driven panel is still free to stand. */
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
    lift(pop);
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
   *  its cells are pressed and dragged over to pick a block out (detailcells.ts's `wireCellSelect`), and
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
    const under = document.elementsFromPoint(e.clientX, e.clientY).find((el) => el.closest(".c") &&
      target?.contains?.(el));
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
export function buildPop(kind: string, key: string): string {
  if (kind === "dpr") {
    const run = results.get(key);
    return run ? `<span class="pop dpr">${dprTable(run)}</span>` : "";
  }
  return "";
}

