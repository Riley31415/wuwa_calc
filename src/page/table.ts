/**
 * The comparison page: the filter aside (boxes, chips, search), the table itself drawn as a
 * scroll window over the sorted rows, and every click/change handler for it.
 */
import { Rarity } from "../engine/stats.js";
import { fmt } from "./display.js";
import { iconOf, ICON_SLOT } from "./icons.js";
import { loadoutName, sequenceLevels, scopedKey, axisUsed, compares, shownRanks, rankShown, rankValue, weaponBase, echoLines, echoLabel, axisOpen, AXES } from "../solve/solver.js";
import type { Member, Combo, Axis, TeamCost, ScopedCompare } from "../solve/solver.js";
import type { TeamRun } from "../solve/teamrun.js";
import {
  TEAMS,
  filters,
  results,
  visibleRows,
  setVisibleRows,
  teamRows,
  ROW_CAP,
  resonatorFilters,
  OPTION_FILTER_MAPS,
  pruneGearFilters,
  settleLevels,
  comparable,
  prospectiveRows,
  sequenceTag,
  refineTag,
  costTag,
  included,
  memberTag,
  joinTag,
  weaponPart,
  carryTags,
  syncTagShows,
  syncHash,
  MATRIX_RESONATORS,
  pinnedRows,
  memberLabel,
  weaponHue,
} from "./model.js";
import type { ResonatorFilter, OptionKind, TeamRow } from "./model.js";
import type { SearchKind, SearchHit } from "./filterbar.js";
import { esc, deferredPop, rect, zoom, clearPops, subsLabel, CLICK, dropPanel, holdPanels, copyBlock, copyModeNow, keepCopyMode, COPY_ITEMS } from "./panels.js";
import { HOLD, watchTouch, swallowClick, grabDot, makeDot } from "./cellpick.js";
import type { CopyMode } from "./panels.js";
import { snapshotCells } from "./snapshot.js";
import { drawKeeping } from "./options.js";
import { memberOfId, BANNERS } from "./banners.js";

const app = document.getElementById("app")!;

import { focusSearch, clearSearch, searchHits, searchChoice, cycleSearch, drawSearch, comparisonFilters, AXIS_LABEL, scopedLabel } from "./filterbar.js";

/** Set by index.ts: the re-expand-and-redraw every committed filter change ends in. */
let refresh: () => Promise<void> = async () => {};
export const onRefresh = (fn: () => Promise<void>): void => { refresh = fn; };

/* --------------------------------------------------------------------------- filter changes */

/** Where the reader's last input landed, which is where a refusal has to answer them — the pointer
 *  for a click, the near corner of whatever is focused for a key. Captured, so it is read before
 *  the handler that goes on to make the change. */
let lastPoint: [number, number] = [0, 0];
addEventListener("pointerdown", (e) => { lastPoint = [e.clientX, e.clientY]; }, true);
addEventListener("keydown", () => {
  const r = (document.activeElement as HTMLElement | null)?.getBoundingClientRect();
  if (r && (r.width || r.height)) lastPoint = [r.left, r.bottom];
}, true);

/** The refusal a change over `ROW_CAP` gets, popped where the reader asked for it rather than in
 *  the filter bar they may not be looking at. Takes itself down on the next click, key or scroll,
 *  the way a menu does. */
export function rowCapWarning(total: number | null): void {
  document.querySelector(".rowcap")?.remove();
  if (total === null) return;
  const pop = document.createElement("div");
  pop.className = "ctxmenu rowcap";
  pop.textContent = `That would open ${fmt(total)} rows, which is over the ${fmt(ROW_CAP)} cap.`
    + ` Try using less comparisons, removing a resonator, or hiding resonators.`;
  document.body.appendChild(pop);
  // kept whole inside the viewport, wherever the reader's last input landed
  const [x, y] = lastPoint;
  const r = pop.getBoundingClientRect();
  pop.style.left = `${Math.max(6, Math.min(x, innerWidth - r.width - 6))}px`;
  pop.style.top = `${Math.max(6, Math.min(y, innerHeight - r.height - 6))}px`;
  const close = (): void => {
    pop.remove();
    removeEventListener("click", close, true);
    removeEventListener("keydown", close, true);
    removeEventListener("scroll", close, true);
  };
  // deferred, or the click that asked for the change would take it down in the same tick
  setTimeout(() => {
    addEventListener("click", close, true);
    addEventListener("keydown", close, true);
    addEventListener("scroll", close, true);
  });
}

/** Commit one filter change or refuse it: `change` mutates the state and returns its undo, which
 *  runs when the prospective row count would cross `ROW_CAP`. Every way to change a filter goes
 *  through here — clearing a filter can widen the table as much as setting one narrowed it.
 *  `apply` is what a committed change ends in: the full solve-and-run pass by default. */
function withRowCap(change: () => () => void, apply: () => void = () => void refresh()): void {
  const undo = change();
  syncTagShows();
  const total = prospectiveRows();
  if (total > ROW_CAP) {
    undo();
    syncTagShows();
    rowCapWarning(total);
    focusAfterDraw = undefined;
    return;
  }
  rowCapWarning(null);
  syncHash();
  apply();
}

/** A pin change solves and runs nothing: a pinned row is already on screen and an unpinned one only
 *  leaves, so the table redraws in place with no overlay — the full pass only for a row never run. */
function redrawPins(): void {
  const rows = teamRows();
  if (!rows.every((row) => results.has(row.key))) {
    void refresh();
    return;
  }
  setVisibleRows(rows);
  renderComparison();
}

/** Toggle one filter: same mode clears it, a different mode switches it. */
function setFilter(map: Map<string, ResonatorFilter>, name: string, mode: ResonatorFilter): void {
  withRowCap(() => {
    const was = map.get(name);
    if (was === mode) map.delete(name); else map.set(name, mode);
    return () => { if (was === undefined) map.delete(name); else map.set(name, was); };
  });
}

/** Toggle a resonator's compare on an axis; turning one off drops gear filters only it could have
 *  set. Closing the Weapon column closes a refines compare with it. */
function setCompare(name: string, axis: Axis): void {
  withRowCap(() => {
    const on = !filters[axis].includes(name);
    const paired: Axis[] = axis === "refines" && on ? ["weapons"]
      : axis === "weapons" && !on ? ["refines"] : [];
    const before = new Map<Axis, string[]>();
    for (const a of [axis, ...paired]) {
      before.set(a, [...filters[a]]);
      const at = filters[a].indexOf(name);
      if (on && at < 0) filters[a].push(name);
      if (!on && at >= 0) filters[a].splice(at, 1);
    }
    const maps = [resonatorFilters, ...Object.values(OPTION_FILTER_MAPS)] as Map<string, ResonatorFilter>[];
    const kept = maps.map((map) => [...map]);
    // either way: closing a compare strands the picks only it offered, and the levels only it opened
    pruneGearFilters();
    settleLevels();
    return () => {
      for (const [a, list] of before) filters[a] = list;
      maps.forEach((map, i) => {
        map.clear();
        for (const [n, mode] of kept[i]!) map.set(n, mode);
      });
    };
  });
}

/** Pin or unpin one exact row: a pinned row is listed whatever the other filters say. */
function togglePin(key: string): void {
  withRowCap(() => {
    const was = pinnedRows.has(key);
    if (was) pinnedRows.delete(key);
    else pinnedRows.add(key);
    return () => {
      if (was) pinnedRows.add(key);
      else pinnedRows.delete(key);
    };
  }, redrawPins);
}

function setScoped(s: ScopedCompare): void {
  withRowCap(() => {
    const key = scopedKey(s);
    const at = filters.scoped.findIndex((x) => scopedKey(x) === key);
    if (at >= 0) filters.scoped.splice(at, 1); else filters.scoped.push(s);
    return () => {
      if (at >= 0) filters.scoped.splice(at, 0, s); else filters.scoped.pop();
    };
  });
}

/** The order the resonator menu offers its compares in — the chain ahead of the gear picks, and
 *  the substat spread appended after these, being the whole build's investment rather than a pick.
 *  Its own list rather than `AXES`: that one is the order a filter set serialises in
 *  (solver.ts's own `filterSignature` and the per-member solve keys), so it cannot be shuffled for
 *  a menu's sake. Refines are absent — a weapon's own are compared from its cell (`openOptionMenu`). */
const MENU_AXES: Axis[] = ["weapons", "sequences", "echoes", "mainstats"];

/** `alt` is what the right button does on this line; without one the right button is inert
 *  there, so a second right press on a menu it just opened leaves the menu standing. */
export interface MenuItem { label: string; run: () => void; alt?: () => void; sub?: MenuItem[] }

/** The scoped compares a pick can open: refines on a weapon pick alone, and only where its rank
 *  list has >1 entry; sonatas and main stats where the resonator has options; an echo opens main
 *  stats alone. */
function scopedItems(resonator: string, on: ScopedCompare["on"], value: string): (MenuItem & { axis: ScopedCompare["axis"] })[] {
  const ranks = (): boolean => Object.values(TEAMS).some((members) => members.some((m) => m.name === resonator
    && m.loadout.refinements.some((r) => r.length > 1 && weaponBase(r[0]!) === value)));
  const axes: ScopedCompare["axis"][] = on === "echo" ? ["mainstats"]
    : on === "weapon" ? ["refines", "echoes", "mainstats"] : ["echoes", "mainstats"];
  const s = (axis: ScopedCompare["axis"]): ScopedCompare => ({ resonator, on, value, axis });
  const set = (axis: ScopedCompare["axis"]): boolean => filters.scoped.some((x) => scopedKey(x) === scopedKey(s(axis)));
  // the resonator's own refines compare already runs every rank on every weapon, so a rank scoped
  // to one pick has nothing left to add — offered only while it is the one already set, so it can
  // still be turned back off from here
  return axes.filter((axis) => (axis === "refines"
    ? ranks() && (set(axis) || !filters.refines.includes(resonator))
    : comparable(resonator, axis))).map((axis) => ({
    axis,
    label: `${set(axis) ? "Stop comparing" : "Compare"} ${scopedLabel(s(axis))} ${AXIS_LABEL[axis].toLowerCase()}`,
    run: () => setScoped(s(axis)),
  }));
}

/** "Show X Rk" for each rank of the weapon member `pos` wears that no otherwise identical row on
 *  screen runs, and "Stop showing" on a row a shown rank put there. None while every rank is
 *  compared on that row. Each stands at the row's own chain level alone (`rankValue`). */
function rankItems(run: TeamRun, pos: number): MenuItem[] {
  const [m, combo] = [run.members[pos]!, run.combo[pos]!];
  // the entries standing at this row's level, by the weapon rank they show
  const here = filters.scoped.filter((s) => s.resonator === m.name && s.on === "rank"
    && rankShown(s.value).sequence === combo.sequence);
  const own = here.find((s) => rankShown(s.value).weapon === combo.weapon.name);
  const stop: MenuItem[] = own ? [{ label: `Stop showing ${joinTag(m.name, combo.sequence, combo.weapon.name)}`, run: () => setScoped(own) }] : [];
  // every rank of this weapon for this resonator, at any level: the weapon's own scoped refines compare
  const all: ScopedCompare = { resonator: m.name, on: "weapon", value: weaponBase(combo.weapon), axis: "refines" };
  const allSet = filters.scoped.some((s) => scopedKey(s) === scopedKey(all));
  if (compares(m, filters, "refines", combo)) {
    return [...(allSet ? [{ label: `Stop comparing ${weaponBase(combo.weapon)} refinements`, run: () => setScoped(all) }] : []), ...stop];
  }
  const ranks = m.loadout.refinements.find((r) => r.some((w) => w.name === combo.weapon.name)) ?? [];
  // a combo key's fifth part is the rank (solver.ts's own `comboOf()`)
  const unranked = (c: Combo): string => c.key.split(".").filter((_, k) => k !== 4).join(".");
  const twin = (other: TeamRun): boolean => other.teamKey === run.teamKey
    && other.combo.every((c, k) => (k === pos ? unranked(c) === unranked(combo) : c.key === run.combo[k]!.key));
  const shown = new Set([
    ...(tableView?.sorted ?? []).filter(([, other]) => twin(other)).map(([, other]) => other.combo[pos]!.weapon.name),
    ...here.map((s) => rankShown(s.value).weapon),
    combo.weapon.name,
  ]);
  const show = ranks.filter((w) => !shown.has(w.name)).map((w) => ({
    label: `Show ${w.name}`,
    run: () => setScoped({ resonator: m.name, on: "rank", value: rankValue(w.name, combo.sequence), axis: "refines" }),
  }));
  // the ranks gather under one line that opens them to its right on hover; pressed, it compares them all
  return [...(show.length ? [{ label: `Compare ${weaponBase(combo.weapon)} refinements`, run: () => setScoped(all), sub: show }] : []), ...stop];
}

/** "Compare sequences" with each level this row's member could run, at the row's own weapon and
 *  rank, beside it to show one at a time ("Show Phrolova S3"). Pressed, it opens the whole ladder. */
function sequenceItem(resonator: string, row: { run: TeamRun; pos: number } | undefined): MenuItem {
  const item: MenuItem = {
    label: `${filters.sequences.includes(resonator) ? "Stop comparing" : "Compare"} ${resonator} ${AXIS_LABEL.sequences.toLowerCase()}`,
    run: () => setCompare(resonator, "sequences"),
  };
  if (!row || filters.sequences.includes(resonator)) return item;
  const [m, combo] = [row.run.members[row.pos]!, row.run.combo[row.pos]!];
  const shown = new Set(filters.scoped.filter((s) => s.resonator === m.name && s.on === "rank" && rankShown(s.value).weapon === combo.weapon.name)
    .map((s) => rankShown(s.value).sequence));
  const ladder = sequenceLevels(m, { ...filters, sequences: [...filters.sequences, m.name] });
  const show = ladder.filter((n) => n !== combo.sequence && !shown.has(n)).map((n) => ({
    label: `Show ${m.name} S${n}`,
    run: () => setScoped({ resonator: m.name, on: "rank", value: rankValue(combo.weapon.name, n), axis: "refines" }),
  }));
  return show.length ? { ...item, sub: show } : item;
}
/** The run a cell's row is and the position `resonator` holds in it, for a menu opened on it. */
function cellRun(el: HTMLElement, resonator: string): { run: TeamRun; pos: number } | undefined {
  const run = results.get(el.closest<HTMLElement>(".trow")?.dataset.team ?? "");
  const pos = run?.members.findIndex((m) => m.name === resonator) ?? -1;
  return run && pos >= 0 ? { run, pos } : undefined;
}

/** The menu at the pointer; any other click, a scroll or Escape takes it down, `onClose` after. */
export function showMenu(x: number, y: number, items: MenuItem[], onClose?: () => void): HTMLElement {
  document.querySelector(".ctxmenu")?.dispatchEvent(new Event("closemenu"));
  document.querySelector(".ctxmenu")?.remove();
  const menu = document.createElement("div");
  menu.className = "ctxmenu";
  // a line with a `sub` carries its own hidden card of lines, shown beside it while hovered
  menu.innerHTML = items.map((it, i) => (it.sub
    ? `<button type="button" class="ctxitem hassub" data-i="${i}">${esc(it.label)}</button>`
      + `<div class="ctxmenu ctxsub" data-of="${i}" hidden>${it.sub.map((s, k) =>
        `<button type="button" class="ctxitem" data-i="${i}" data-s="${k}">${esc(s.label)}</button>`).join("")}</div>`
    : `<button type="button" class="ctxitem" data-i="${i}">${esc(it.label)}</button>`)).join("");
  document.body.appendChild(menu);
  // the first line sits under the pointer, even where that runs the rest of the menu off the
  // bottom: lifting it to fit would put the pointer over a line the reader never aimed for
  menu.style.left = `${Math.max(6, Math.min(x, innerWidth - menu.getBoundingClientRect().width - 6))}px`;
  menu.style.top = `${y}px`;
  /** Open `line`'s card at its right edge (its left where the window runs out), every other one shut. */
  const openSub = (line: HTMLElement | null): void => {
    for (const sub of menu.querySelectorAll<HTMLElement>(".ctxsub")) {
      if (!line || sub.dataset.of !== line.dataset.i) {
        sub.hidden = true;
        continue;
      }
      sub.hidden = false;
      const at = line.getBoundingClientRect(), box = menu.getBoundingClientRect(), w = sub.getBoundingClientRect().width;
      sub.style.left = `${box.right + w + 6 > innerWidth ? Math.max(6, box.left - w) : box.right}px`;
      sub.style.top = `${at.top}px`;
    }
  };
  menu.addEventListener("mouseover", (e) => {
    const line = (e.target as Element).closest<HTMLElement>(".ctxitem");
    if (line && !line.dataset.s) openSub(line.classList.contains("hassub") ? line : null);
  });
  const close = (): void => {
    menu.remove();
    removeEventListener("click", onOutside, true);
    removeEventListener("contextmenu", onOutside, true);
    removeEventListener("keydown", onKey, true);
    removeEventListener("scroll", close, true);
    onClose?.();
  };
  /** A press on one of the lines. Bound to the menu itself and live the moment it is on screen,
   *  so the second press of a double lands on the first line however fast it comes — only the
   *  dismissal below has to be deferred. */
  const onItem = (e: Event): void => {
    const item = (e.target as Element).closest<HTMLElement>(".ctxitem");
    if (!item || !menu.contains(item)) return;
    e.stopPropagation();
    e.preventDefault();
    const parent = items[Number(item.dataset.i)]!;
    // a left press on a line with a card runs the line itself (the card opens on hover); a right
    // press opens the card, for a touch that has no hover
    if (parent.sub && item.dataset.s === undefined && e.type === "contextmenu") {
      openSub(item);
      return;
    }
    const it = item.dataset.s === undefined ? parent : parent.sub![Number(item.dataset.s)]!;
    const run = e.type === "contextmenu" ? it.alt : it.run;
    // a right press on a line with no `alt` is inert, menu and all — so pressing the right button
    // twice over a cell opens that cell's menu and leaves it standing
    if (!run) return;
    close();
    run();
  };
  menu.addEventListener("click", onItem);
  menu.addEventListener("contextmenu", onItem);
  const onOutside = (e: Event): void => { if (!(e.target as Element).closest(".ctxmenu")) close(); };
  const onKey = (e: KeyboardEvent): void => { if (e.key === "Escape") close(); };
  menu.addEventListener("closemenu", close);
  // deferred, or the press that opened it would close it in the same tick
  setTimeout(() => {
    addEventListener("click", onOutside, true);
    addEventListener("contextmenu", onOutside, true);
    addEventListener("keydown", onKey, true);
    addEventListener("scroll", close, true);
  });
  return menu;
}

/* ------------------------------------------------------------------------------ the table */

const PIN_MARK = `<svg class="pinmark" viewBox="0 0 24 24" aria-hidden="true"><path d="M16 9V4h1a1 1 0 0 0 0-2H7a1 1 0 0 0 0 2h1v5a3 3 0 0 1-3 3v2h5.97v7l1 1 1-1v-7H19v-2a3 3 0 0 1-3-3z"/></svg>`;
/** The row's Pin toggle: lit while the row is pinned (`pinnedRows`). */
const pinCell = (key: string): string => {
  const on = pinnedRows.has(key);
  return `<div class="c pin${on ? " on" : ""}" data-pin="${esc(key)}"`
    + ` title="${CLICK} to ${on ? "unpin this row" : "pin this row, shown whatever the other filters say"}">${PIN_MARK}</div>`;
};

/** A gear pick cell; `data-kind`/`data-value` are what the click handlers filter on. Empty when
 *  the axis is open at this position but not for this member. */
function optionCell(kind: OptionKind | "weapon", value: string, color: string, lines: string[] = [value], resonator = "", icons: string[] = [], ink = ""): string {
  // the wash is the member's; a weapon's text reads in its own colour (`weaponHue`)
  const style = ink ? `--mem:${color};color:${ink}` : `--mem:${color}`;
  if (!value) return `<div class="c option" style="${style}"></div>`;
  return `<div class="c option" data-kind="${kind}" data-value="${esc(value)}"${resonator ? ` data-resonator="${esc(resonator)}"` : ""} style="${style}">${lines.map((line, k) => (icons[k] ?? "") + esc(line)).join("<br>")}</div>`;
}

let hueShown = true;
/** Which positions show a Personal DPR column of their own, opened and shut on that position's Slot
 *  heading. It opens itself only for a new Sequences or Weapons compare; every Compare % column shows
 *  only while it is open, being a share of that figure. */
const personalOpen = [false, false, false];
/** The `axis|position` Compare columns standing on the last draw — a key arriving is the edge
 *  `personalOpen` opens on, so each new Compare opens the figure it is a share of. */
const cmpDrawn = new Set<string>();
/** What the team column reads, switched by clicking its heading — and what the table ranks by: the
 *  damage a complete rotation does on average (DPR, beside how long one takes), or the whole 2 minute
 *  fight's damage per second (DPS). */
export let teamMode: "dpr" | "dps" = "dpr";
const TEAM_HEAD = { dpr: "Team Avg DPR", dps: "Team DPS" };
export const teamFigure = (run: TeamRun): number => Math.floor(teamMode === "dpr"
  ? run.sectionTotals.reduce((a, b) => a + b, 0) / Math.max(1, run.sectionTotals.length)
  : run.fightTotal / run.seconds);
/** One member's share of those sections, always per section whatever the team column reads. */
export const personalFigure = (run: TeamRun, name: string): number =>
  Math.floor(run.sectionBySlot.reduce((a, by) => a + (by.get(name) ?? 0), 0) / Math.max(1, run.sectionTotals.length));
/** Beside DPR, Loop 1's length (the log's LOOP 1, the rotation after the opening one) as a dimmed
 *  subscript — plain for the sizing row. DPS reads alone. */
const loopTime = (run: TeamRun): string => `${(run.sectionSeconds[1] ?? run.sectionSeconds[0] ?? 0).toFixed(1)}s`;
const teamText = (run: TeamRun): string => (run.error !== undefined ? "error" : fmt(teamFigure(run)) + (teamMode === "dpr" ? loopTime(run) : ""));
// a team whose solve threw reads "error", the message on hover; its row still opens to the log so far
const teamHtml = (run: TeamRun): string => (run.error !== undefined ? `<span class="runerr" title="${esc(run.error)}">error</span>`
  : fmt(teamFigure(run)) + (teamMode === "dpr" ? `<sub class="looptime">${loopTime(run)}</sub>` : ""));
/** A compare's share, one decimal truncated — never rounded up to a gain it didn't make. */
export const pctTrunc = (ratio: number): string => `${fmt(Math.trunc(ratio * 1000) / 10, 1, true)}%`;

interface TableView {
  sorted: (readonly [string, TeamRun])[];
  ranks: RowRank[];
  head: string;
  /** The zero-height sizing row, for the team column's current mode (see `teamMode`). */
  ghost: () => string;
  rowHtml: (key: string, run: TeamRun, rank: RowRank) => string;
  /** Lines per row (echo cells stack a line per set) and the running extra-line count above each. */
  lines: number[];
  extra: number[];
}
interface RowRank { hue: number; pct: string; pinned: boolean }
let tableView: TableView | null = null;

/** The whole page's markup: the aside and the table shell. Rows are drawn by `drawWindow()`. */
function comparisonTable(rows: TeamRow[]): string {
  const seq = (run: TeamRun): number => run.combo.reduce((n, c) => n + c.sequence, 0);
  // a tie is the rank buying nothing, and the row that paid for it is the one that answers
  // "is R5 worth it" — so the higher rank stands above the one it drew with rather than under it
  const rank = (run: TeamRun): number => run.combo.reduce((n, c) => n + c.weapon.refinement, 0);
  // Main stats and substats reach nobody but the member wearing them (solver.ts's own
  // `rowPicks()`), so rows differing only on those are one build in different rolls and belong
  // together, and they nest outside in, each level's key extending the one before it: the team,
  // then what the whole build is invested in — the substat spread, then the chain level — then the
  // gear it wears, the weapon, the rank it is at, and the sonata inside that. The main-stat rolls
  // are what is left inside the innermost group, ordered on their own totals. Every group stands
  // where its own best row would have stood, ties falling back to the deeper chain exactly as two
  // tied rows did before, so Team DPR runs down within a group rather than down the whole column.
  // (A combo's key is `weapon.echo.mainstat.sN.rN[.m][.h]` — see solver.ts's own `comboOf()`;
  // Matrix is the table's own box, the same on every row, so it never tells two groups apart.)
  const LEVELS: ((c: Combo, p: string[]) => string)[] = [
    (c) => (c.highSubs ? "h" : ""),
    (_, p) => p[3]!,
    (_, p) => p[0]!,
    (_, p) => p[4]!,
    (_, p) => p[1]!,
  ];
  // pinned rows stand above the rest, grouped and ordered among themselves as the rest are
  const keyed = rows.map((row) => {
    const run = results.get(row.key)!;
    const pinned = pinnedRows.has(row.key);
    const parts = run.combo.map((c) => c.key.split("."));
    const keys = [`${pinned ? "pin|" : ""}${run.teamKey}`];
    for (const level of LEVELS) keys.push(`${keys[keys.length - 1]}|${run.combo.map((c, i) => level(c, parts[i]!)).join("-")}`);
    return { pair: [row.key, run] as const, run, keys, pinned };
  });
  const groupBest = new Map<string, TeamRun>();
  for (const { run, keys } of keyed) for (const k of keys) {
    const held = groupBest.get(k);
    if (!held || teamFigure(run) > teamFigure(held)) groupBest.set(k, run);
  }
  const sorted = keyed.sort((a, b) => {
    if (a.pinned !== b.pinned) return a.pinned ? -1 : 1;
    for (let i = 0; i < a.keys.length; i++) {
      const [ka, kb] = [a.keys[i]!, b.keys[i]!];
      if (ka === kb) continue;
      const [ra, rb] = [groupBest.get(ka)!, groupBest.get(kb)!];
      return teamFigure(rb) - teamFigure(ra) || seq(rb) - seq(ra) || rank(rb) - rank(ra) || (ka < kb ? -1 : 1);
    }
    return teamFigure(b.run) - teamFigure(a.run) || seq(b.run) - seq(a.run) || rank(b.run) - rank(a.run);
  }).map((k) => k.pair);

  // column order, left to right — the same order the name menu offers the compares in
  // (solver.ts's own AXES), with the substat spread last: it is the whole build's investment
  // rather than one of the picks beside it
  const GEAR_AXES = ["weapons", "echoes", "mainstats", "substats"] as const;
  type GearAxis = typeof GEAR_AXES[number];
  type CmpAxis = GearAxis | "sequences" | "refines";
  const CMP_AXES: readonly CmpAxis[] = [...GEAR_AXES, "sequences", "refines"];
  const shows = (m: Member, axis: CmpAxis): boolean => axisUsed(m, filters, axis);
  const showsRow = (m: Member, axis: CmpAxis, combo: Combo): boolean => compares(m, filters, axis, combo);
  const AXIS_HEAD: Record<GearAxis, string> = { weapons: "Weapon", echoes: "Echo Set", mainstats: "Mainstats", substats: "Substats" };

  // Gear compares: a row measures against its "twins" — same gear everywhere but main stats
  // (free for everyone) and, on the compared member, the one axis. Teammates' sonatas are held
  // (they can buff the member); the solver's hidden rows supply baselines the table never shows.
  // Refines have a column of their own beside this one, so a sequence compare holds the rank
  // rather than folding it in. The closed-echo re-search settles each level's build on its own,
  // so a row's twin — the baseline level in *its* sets — is a hidden row the solver runs for it
  // (solver.ts's `rowPicks()`), never a row wearing other sets.
  const gearKey = (c: Combo, axis: CmpAxis | null): string => {
    const [w, e, , seq, ref, ...rest] = c.key.split(".");
    const anyRank = axis === "weapons" || axis === "refines";
    return [axis === "weapons" ? "*" : w, axis === "echoes" ? "*" : e, "*", axis === "sequences" ? "*" : seq, anyRank ? "*" : ref, rest.includes("m"), axis === "substats" || axis === null ? "*" : rest.includes("h")].join("|");
  };
  const twinKey = (run: TeamRun, pos: number, axis: CmpAxis): string =>
    `${run.teamKey}|${pos}|${axis}|${run.combo.map((c, k) => gearKey(c, k === pos ? axis : null)).join("-")}`;
  // which axes have a column at each position, off the rows on screen
  const openAt: Record<CmpAxis, boolean[]> = { weapons: [false, false, false], echoes: [false, false, false], mainstats: [false, false, false], substats: [false, false, false], sequences: [false, false, false], refines: [false, false, false] };
  for (const row of rows) {
    row.members.forEach((m, pos) => {
      for (const axis of CMP_AXES) if (shows(m, axis)) openAt[axis][pos] = true;
    });
  }
  // ...and a column only earns its place while there is more than one option left behind it. A
  // compare filtered down to a single level or set (`sr=Jinhsi S1` with Jinhsi's sequences open)
  // repeats the one pick down the table with nothing to measure it against, so it closes again.
  // Counted per member rather than per position: a position several resonators share keeps its
  // column as long as any one of them still has a choice there.
  const optionOf = (axis: CmpAxis, m: Member, c: Combo): string =>
    axis === "weapons" ? c.weapon.name
      : axis === "echoes" ? echoLabel(m.loadout, c.echo)
        : axis === "mainstats" ? c.mainstat.name
          : axis === "substats" ? subsLabel(c)
            : axis === "sequences" ? String(c.sequence)
              : String(c.weapon.refinement);
  const seenAt = new Map<string, Set<string>>();
  for (const row of rows) {
    row.members.forEach((m, pos) => {
      for (const axis of CMP_AXES) {
        if (!shows(m, axis)) continue;
        const key = `${axis}|${pos}|${m.name}`;
        let seen = seenAt.get(key);
        if (!seen) seenAt.set(key, seen = new Set());
        seen.add(optionOf(axis, m, row.combo[pos]!));
      }
    });
  }
  // ...except the Weapon column, which keeps its cell on a single weapon so the reader can still
  // read which one is running — only the Compare beside it goes.
  const soloWeapon = [false, false, false];
  for (const axis of CMP_AXES) {
    openAt[axis].forEach((open, pos) => {
      if (!open) return;
      const choices = [...seenAt].some(([key, seen]) => key.startsWith(`${axis}|${pos}|`) && seen.size > 1);
      if (choices) return;
      if (axis === "weapons") soloWeapon[pos] = true;
      else openAt[axis][pos] = false;
    });
  }
  // a shown rank can put two weapons in a team's rows that the name would read alike, so the Weapon
  // column opens on them (no Compare). A signature's rank rides on the name, a standard's never does
  const worn = new Map<string, Map<string, Set<string>>>();
  for (const row of rows) {
    row.members.forEach((m, pos) => {
      if (axisOpen(m, filters, "weapons") || !shownRanks(m, filters).length) return;
      const key = `${row.teamKey}|${pos}`, c = row.combo[pos]!;
      const reads = `${c.sequence}${c.weapon.tier === Rarity.Limited ? `R${c.weapon.refinement}` : ""}`;
      const byName = worn.get(key) ?? new Map<string, Set<string>>();
      worn.set(key, byName.set(reads, (byName.get(reads) ?? new Set()).add(c.weapon.name)));
    });
  }
  const multiWeapon = new Set([...worn].filter(([, byName]) => [...byName.values()].some((seen) => seen.size > 1)).map(([key]) => key));
  // ...and a weapon the tag has to name (neither their signature nor their standard at the cost's rank)
  // is read in that column whatever else the team's rows wear
  for (const row of rows) {
    row.members.forEach((m, pos) => {
      const part = axisOpen(m, filters, "weapons") ? "" : weaponPart(m, row.combo[pos]!.weapon);
      if (part && !/^R\d$/.test(part)) multiWeapon.add(`${row.teamKey}|${pos}`);
    });
  }
  for (const key of multiWeapon) {
    const pos = Number(key.slice(key.lastIndexOf("|") + 1));
    if (!openAt.weapons[pos]) soloWeapon[pos] = true;
    openAt.weapons[pos] = true;
  }
  /** Whether this row's member at `pos` has a Weapon cell of their own. */
  const weaponCell = (run: TeamRun, m: Member, pos: number): boolean =>
    axisOpen(m, filters, "weapons") || multiWeapon.has(`${run.teamKey}|${pos}`);
  // the Personal column, which the reader holds (`personalOpen`), opens itself only for a new
  // Sequences or Weapons column: those are what it is read against by eye
  for (let i = 0; i < personalOpen.length; i++) for (const axis of CMP_AXES) {
    const key = `${axis}|${i}`;
    if (!openAt[axis][i]) cmpDrawn.delete(key);
    else if (!cmpDrawn.has(key)) {
      cmpDrawn.add(key);
      if (axis === "sequences" || axis === "weapons") personalOpen[i] = true;
    }
  }
  const dprAt = (i: number): boolean => !!personalOpen[i];
  /** Whether this axis draws a Compare cell at this position: only beside the Personal figure it is a
   *  share of, and never where there is nothing to measure — a Weapon column standing on one weapon,
   *  or a refine one beside a Weapon Compare that already measures against R1. */
  const cmpOpen = (axis: CmpAxis, i: number): boolean =>
    !openAt[axis][i] ? false
    : axis === "weapons" ? !soloWeapon[i]
    : axis === "refines" ? !cmpOpen("weapons", i)
    : true;
  const cmpAt = (axis: CmpAxis, i: number): boolean => dprAt(i) && cmpOpen(axis, i);
  // indexed only for the axes and positions with a Compare on screen, over the teams on screen —
  // `results` holds every run of the session, and the default table has no compare at all
  const onScreen = new Set(rows.map((r) => r.key));
  const teamsOnScreen = new Set(rows.map((r) => r.teamKey));
  const openAxes = CMP_AXES.filter((axis) => openAt[axis].some((_, pos) => cmpAt(axis, pos)));
  // which options each team still has on screen at a compared position: a twin wearing one the
  // filters took off the table stands for nothing the reader can see, so it can't hold a baseline
  const offeredAt = new Map<string, Set<string>>();
  for (const row of rows) {
    row.members.forEach((m, pos) => {
      for (const axis of openAxes) {
        if (!cmpAt(axis, pos)) continue;
        const key = `${axis}|${pos}|${row.teamKey}`;
        let seen = offeredAt.get(key);
        if (!seen) offeredAt.set(key, seen = new Set());
        seen.add(optionOf(axis, m, row.combo[pos]!));
      }
    });
  }
  const twins = new Map<string, { combo: Combo; dpr: number; shown: boolean; offered: boolean }[]>();
  for (const [key, run] of results) {
    if (!openAxes.length || !teamsOnScreen.has(run.teamKey)) continue;
    run.members.forEach((m, pos) => {
      for (const axis of openAxes) {
        if (!cmpAt(axis, pos)) continue;
        const twin = twinKey(run, pos, axis);
        const list = twins.get(twin) ?? [];
        const offered = offeredAt.get(`${axis}|${pos}|${run.teamKey}`)?.has(optionOf(axis, m, run.combo[pos]!)) ?? false;
        list.push({ combo: run.combo[pos]!, dpr: personalFigure(run, m.name), shown: onScreen.has(key), offered });
        twins.set(twin, list);
      }
    });
  }
  // the baseline: the best twin wearing the axis's own baseline — the weapon picked below at the
  // rank the cost hands out (R5 under an R5 cost), any sonata/main stat, the default subs, the
  // lowest chain level — on screen or run by the solver beside them
  // a shown rank puts other ranks beside the row as a rank compare does, so it reads the same way
  const ranked = (m: Member): boolean => axisUsed(m, filters, "refines") || shownRanks(m, filters).length > 0;
  const bestOf = (pool: { combo: Combo; dpr: number }[], run: TeamRun, pos: number, axis: CmpAxis): number => {
    // the loadout's leftmost standard weapon, the one it runs with no signature (CLAUDE.md), where
    // the table shows it; else the best standard one; with none, `gearRatio` falls to the worst
    const shownWeapons = axis === "weapons" ? [...offeredAt.get(`weapons|${pos}|${run.teamKey}`) ?? []].map((n) => n.replace(/ R\d$/, "")) : [];
    const leftmost = run.members[pos]!.loadout.weapons.find((w) => w.tier !== Rarity.Limited);
    const baseWeapon = leftmost && shownWeapons.includes(weaponBase(leftmost)) ? leftmost : undefined;
    let base = -Infinity;
    for (const t of pool) {
      if (axis === "weapons") {
        if (t.combo.weapon.tier === Rarity.Limited || (baseWeapon && weaponBase(t.combo.weapon) !== weaponBase(baseWeapon))) continue;
        // with no rank column every twin already runs at the cost's rank; with one, lower ranks
        // share the pool and R1 is the baseline
        if (ranked(run.members[pos]!) && t.combo.key.split(".")[4] !== "r0") continue;
      }
      if (axis === "refines" && t.combo.key.split(".")[4] !== "r0") continue;
      if (axis === "substats" && t.combo.highSubs) continue;
      if (axis === "sequences" && (t.combo.sequence !== sequenceLevels(run.members[pos]!, filters)[0]
        || (!ranked(run.members[pos]!) && t.combo.key.split(".")[4] !== "r0"))) continue;
      if (t.dpr > base) base = t.dpr;
    }
    return base;
  };
  const gearRatio = (run: TeamRun, pos: number, axis: CmpAxis): number | null => {
    const dpr = personalFigure(run, run.members[pos]!.name);
    const all = twins.get(twinKey(run, pos, axis)) ?? [];
    const shown = all.filter((t) => t.shown);
    const offered = all.filter((t) => t.offered);
    // a hidden twin counts as much as one on screen: a standard weapon run on this row's own sets
    // can beat every one the table lists on them (another's row settling on other sets)
    const base = bestOf([...shown, ...offered], run, pos, axis);
    if (base > 0) return dpr / base;
    // ...and with the baseline itself filtered away the weakest option still on the table takes its
    // place, so the column reads against something on screen rather than a row nobody can see
    const left = shown.length ? shown : offered;
    if (!left.length) return null;
    const low = Math.min(...left.map((t) => t.dpr));
    return low > 0 ? dpr / low : null;
  };
  const gearCompare = (run: TeamRun, pos: number, axis: CmpAxis): string => {
    const ratio = gearRatio(run, pos, axis);
    return ratio == null ? "" : pctTrunc(ratio);
  };

  const rowHtml = (key: string, run: TeamRun, rank: RowRank): string => {
    const grand = teamFigure(run);
    const memberNames = run.members.map((m) => m.name).join("|");
    const memberCell = (m: Member, combo: Combo, i: number) => {
      // the level and rank ride on the name cell as filter tags wherever the rows differ on them;
      // with a Weapon column open the rank is that cell's business
      const seqTag = sequenceTag(m, combo);
      const inCell = weaponCell(run, m, i);
      const refTag = axisUsed(m, filters, "refines") && !inCell ? refineTag(m, combo) : null;
      const name = `<div class="c name res" data-resonator="${esc(m.name)}"`
        + (seqTag ? ` data-sequence="${esc(seqTag)}" data-seq-gate="${combo.sequence}"` : "")
        + (refTag ? ` data-refine="${esc(refTag)}" data-ref-gate="${combo.weapon.refinement}"` : "")
        + ` style="--mem:${m.color};color:${m.color}">`
        + `${iconOf(m.loadout.resonator)}<span class="res-label">${esc(memberLabel(m, combo, inCell))}</span>`
        + `</div>`;
      const dpr = dprAt(i) ? `<div class="c num slotdpr" style="--mem:${m.color}">${fmt(personalFigure(run, m.name))}</div>` : "";
      const seqCmp = cmpAt("sequences", i) ? `<div class="c num slotcompare" style="--mem:${m.color}">${axisOpen(m, filters, "sequences") ? gearCompare(run, i, "sequences") : ""}</div>` : "";
      const refCmp = cmpAt("refines", i) ? `<div class="c num slotcompare" style="--mem:${m.color}">${compares(m, filters, "refines", combo) ? gearCompare(run, i, "refines") : ""}</div>` : "";
      const gear = GEAR_AXES.map((axis) => {
        if (!openAt[axis][i]) return "";
        const open = axis === "weapons" ? inCell : showsRow(m, axis, combo);
        const cell = axis === "weapons" ? optionCell("weapon", open ? combo.weapon.name : "", m.color, [combo.weapon.name], m.name, [iconOf(combo.weapon)], open ? weaponHue(combo.weapon) : "")
          : axis === "echoes" ? optionCell("echo", open ? echoLabel(m.loadout, combo.echo) : "", m.color, open ? echoLines(m.loadout, combo.echo) : [], m.name, open ? [...combo.echo.sets, combo.echo.mainslot].map(iconOf) : [])
          // Neither a main-stat roll nor a substat spread is ever filtered on — they reach nobody
          // but their own wearer, so "every team using this roll" says nothing. Their cells carry
          // the axis instead, and their menu only turns the compare that opened the column back
          // off (`openStatMenu`).
          : `<div class="c option"${open ? ` data-stat="${axis}" data-resonator="${esc(m.name)}"` : ""} style="--mem:${m.color}">`
            + `${open ? esc(axis === "mainstats" ? combo.mainstat.name : subsLabel(combo)) : ""}</div>`;
        return cell + (cmpAt(axis, i) ? `<div class="c num slotcompare" style="--mem:${m.color}">${open ? gearCompare(run, i, axis) : ""}</div>` : "");
      }).join("");
      return name + seqCmp + refCmp + gear + dpr;
    };
    const memberCells = run.members.map((m, i) => memberCell(m, run.combo[i]!, i)).join("");
    return `<div class="trow${rank.pinned ? " isbaseline" : ""}" style="--hue:${rank.hue}" data-team="${esc(key)}" data-team-key="${esc(run.teamKey)}"`
      + ` data-members="${esc(memberNames)}" data-total="${grand}">`
      + memberCells
      + `<div class="c num total teamdpr" title="${CLICK} to view the team's damage breakdown"${deferredPop("dpr", key)}>${teamHtml(run)}</div>`
      + `<div class="c num total baseline" data-team="${esc(key)}" title="${CLICK} to measure every team against this one">${rank.pct}</div>`
      + `<div class="c gotodetail" data-team="${esc(key)}">view rotation<span class="arrow">›</span></div>`
      + pinCell(key)
      + `</div>`;
  };

  const memberHead = (n: number, i: number) => `<div class="c slothead${dprAt(i) ? " open" : ""}" data-slot="${i}"`
    + ` title="${CLICK} to ${dprAt(i) ? "hide" : "show"} this slot's Personal DPR">Slot ${n}<span class="arrow">›</span></div>`
    + (cmpAt("sequences", i) ? `<div class="c num">Compare</div>` : "")
    + (cmpAt("refines", i) ? `<div class="c num">Compare</div>` : "")
    + GEAR_AXES.map((axis) => (openAt[axis][i] ? `<div class="c">${AXIS_HEAD[axis]}</div>${cmpAt(axis, i) ? `<div class="c num">Compare</div>` : ""}` : "")).join("")
    + (dprAt(i) ? `<div class="c num">Personal</div>` : "");
  const head = `<div class="trow thead">`
    + memberHead(3, 0) + memberHead(2, 1) + memberHead(1, 2)
    + `<div class="c num dprhead" title="${CLICK} to switch between DPR and DPS">${TEAM_HEAD[teamMode]}</div>`
    + `<div class="c num huehead" title="${CLICK} to colour the column by rank">Compare</div>`
    + `<div class="c"></div>`
    + `<div class="c pinhead">Pin</div>`
    + `</div>`;

  // one grid track per column rendered above, position by position
  const posCols = (i: number) => `max-content${cmpAt("sequences", i) ? " max-content" : ""}${cmpAt("refines", i) ? " max-content" : ""}${GEAR_AXES.map((axis) => (openAt[axis][i] ? ` max-content${cmpAt(axis, i) ? " max-content" : ""}` : "")).join("")}${dprAt(i) ? " max-content" : ""}`;
  const gridStyle = `grid-template-columns:${posCols(0)} ${posCols(1)} ${posCols(2)} max-content max-content max-content max-content`;

  const rowLines = (run: TeamRun): number => Math.max(1, ...run.members.map((m, i) =>
    (openAt.echoes[i] && axisOpen(m, filters, "echoes")) ? echoLines(m.loadout, run.combo[i]!.echo).length : 1));
  const lines = sorted.map(([, run]) => rowLines(run));
  const extra: number[] = [0];
  for (const n of lines) extra.push(extra[extra.length - 1]! + n - 1);
  const ranks = rankAll(sorted);

  // the widest cell per column over *every* row (the tracks are max-content, and a long name
  // scrolling into the window would otherwise widen the table under the reader) — --mono, so the
  // longest string is the widest
  const widest = (a: string, b: string): string => (b.length > a.length ? b : a);
  const blank = (): string[] => ["", "", ""];
  const wide = {
    name: blank(), dpr: blank(), seqcmp: blank(), refcmp: blank(), total: "", pct: "",
    gear: { weapons: blank(), echoes: blank(), mainstats: blank(), substats: blank() } as Record<GearAxis, string[]>,
    cmp: { weapons: blank(), echoes: blank(), mainstats: blank(), substats: blank() } as Record<GearAxis, string[]>,
  };
  sorted.forEach(([, run], i) => {
    run.members.forEach((m, pos) => {
      const combo = run.combo[pos]!;
      wide.name[pos] = widest(wide.name[pos]!, memberLabel(m, combo, weaponCell(run, m, pos)));
      wide.dpr[pos] = widest(wide.dpr[pos]!, fmt(personalFigure(run, m.name)));
      if (axisOpen(m, filters, "sequences")) wide.seqcmp[pos] = widest(wide.seqcmp[pos]!, gearCompare(run, pos, "sequences"));
      if (compares(m, filters, "refines", combo)) wide.refcmp[pos] = widest(wide.refcmp[pos]!, gearCompare(run, pos, "refines"));
      for (const axis of GEAR_AXES) {
        if (!(axis === "weapons" ? weaponCell(run, m, pos) : showsRow(m, axis, combo))) continue;
        const text = axis === "weapons" ? [combo.weapon.name] : axis === "echoes" ? echoLines(m.loadout, combo.echo)
          : axis === "mainstats" ? [combo.mainstat.name] : [subsLabel(combo)];
        for (const line of text) wide.gear[axis][pos] = widest(wide.gear[axis][pos]!, line);
        if (showsRow(m, axis, combo)) wide.cmp[axis][pos] = widest(wide.cmp[axis][pos]!, gearCompare(run, pos, axis));
      }
    });
    wide.total = widest(wide.total, teamText(run));
    wide.pct = widest(wide.pct, ranks[i]!.pct);
  });
  // a zero-height ghost row (index.css `.tghost`) sizing every track to its final width
  const ghostPos = (i: number) =>
    `<div class="c name res">${ICON_SLOT}<span class="res-label">${esc(wide.name[i]!)}</span></div>`
    + (cmpAt("sequences", i) ? `<div class="c num slotcompare">${esc(wide.seqcmp[i]!)}</div>` : "")
    + (cmpAt("refines", i) ? `<div class="c num slotcompare">${esc(wide.refcmp[i]!)}</div>` : "")
    + GEAR_AXES.map((axis) => (openAt[axis][i]
      ? `<div class="c option">${axis === "weapons" || axis === "echoes" ? ICON_SLOT : ""}${esc(wide.gear[axis][i]!)}</div>${cmpAt(axis, i) ? `<div class="c num slotcompare">${esc(wide.cmp[axis][i]!)}</div>` : ""}` : "")).join("")
    + (dprAt(i) ? `<div class="c num slotdpr">${esc(wide.dpr[i]!)}</div>` : "");
  // no `.teamdpr` on the ghost's Total cell: `drawWindow()` measures the row pitch off it
  // the heading is as wide as the figures under it can be too
  const ghost = (): string => `<div class="trow tghost" aria-hidden="true">`
    + ghostPos(0) + ghostPos(1) + ghostPos(2)
    + `<div class="c num total">${esc(widest(wide.total, TEAM_HEAD[teamMode]))}</div>`
    + `<div class="c num total baseline">${esc(wide.pct)}</div>`
    + `<div class="c gotodetail">view rotation<span class="arrow">›</span></div>`
    + `<div class="c pin">${PIN_MARK}</div>`
    + `</div>`;
  tableView = { sorted, ranks, head, ghost, rowHtml, lines, extra };
  return `<main><div class="tclayout">`
    + `<aside class="tcside">${comparisonFilters()}</aside>`
    + `<div class="tcbody">`
    + `<h2 class="summary-label" id="teamCount">${fmt(sorted.length)} teams`
    + `<span class="hint">${CLICK} on a Resonator to filter and compare sequences, weapons, echoes</span></h2>`
    + `<div class="tcwrap"><div class="tgrid${hueShown ? " hued" : ""}" style="${gridStyle}">${head}${ghost()}</div></div>`
    + `</div></div></main>`;
}

/** A banner shows its resonator's teams; a sub-banner shows each of its resonators' teams and compares
 *  the banner's on its axis. Each only adds what is missing, under the cost (`costTag`). */
document.addEventListener("click", (e) => {
  const el = (e.target as Element).closest<HTMLElement>(".banner");
  const banner = BANNERS.find((b) => b.id === +(el?.dataset.banner ?? NaN));
  const m = banner && memberOfId(banner.id);
  if (!el || !banner || !m) return;
  const sub = el.dataset.sub === undefined ? undefined : banner.subs?.[+el.dataset.sub];
  withRowCap(() => {
    const kept = [...resonatorFilters], before = sub ? [...filters[sub.compare]] : [];
    for (const id of sub?.show ?? [banner.id]) {
      const who = memberOfId(id);
      if (who && !included(who.name)) resonatorFilters.set(costTag(who), "include");
    }
    if (sub && !filters[sub.compare].includes(m.name)) filters[sub.compare].push(m.name);
    settleLevels();
    return () => {
      resonatorFilters.clear();
      for (const [n, mode] of kept) resonatorFilters.set(n, mode);
      if (sub) filters[sub.compare] = before;
    };
  });
});

/* ------------------------------------------------------------------------ scroll window */

let rowHeight = 30;
let lineHeight = 17;
let measured = false;
const OVERSCAN = 40;
let drawnFrom = -1, drawnTo = -1;

/** The team every row is measured against — null for the weakest on screen. Survives redraws. */
let baselineTeam: string | null = null;
/** One monotonic hue ramp: red at the best, green at the baseline, purple at the worst. */
const BEST_HUE = 0, BASELINE_HUE = 120, WORST_HUE = 280;

function setBaseline(team: string | null): void {
  baselineTeam = baselineTeam === team ? null : team;
  if (tableView) { tableView.ranks = rankAll(tableView.sorted); drawWindow(true); }
}

/** Ranked over the sorted rows as data (only a window is in the DOM); the ratio spreads straight. */
function rankAll(sorted: TableView["sorted"]): RowRank[] {
  const totals = sorted.map(([, run]) => teamFigure(run));
  const pinned = baselineTeam == null ? -1 : sorted.findIndex(([key]) => key === baselineTeam);
  const base = pinned >= 0 ? totals[pinned]! : Math.min(...totals);
  const maxRatio = Math.max(...totals.map((t) => (base ? t / base : 1)), 1);
  const minRatio = Math.min(...totals.map((t) => (base ? t / base : 1)), 1);
  return totals.map((t, i) => {
    const ratio = base ? t / base : 1;
    const away = ratio >= 1
      ? (maxRatio > 1 ? (ratio - 1) / (maxRatio - 1) : 0)
      : (minRatio < 1 ? (1 - ratio) / (1 - minRatio) : 0);
    const hue = ratio >= 1
      ? BASELINE_HUE - away * (BASELINE_HUE - BEST_HUE)
      : BASELINE_HUE + away * (WORST_HUE - BASELINE_HUE);
    return { hue, pct: pctTrunc(ratio), pinned: i === pinned };
  });
}

/** Draw the rows around the scroll position: head, a spacer, ~100 rows, a spacer. Redraws only
 *  once the viewport eats into the overscan. `scrollTop`: the position a render is about to restore. */
export function drawWindow(force = false, scrollTop?: number): void {
  const view = tableView;
  const main = app.querySelector("main");
  const grid = main?.querySelector<HTMLElement>(".tgrid");
  if (!view || !main || !grid) return;
  const n = view.sorted.length;
  const top = scrollTop ?? main.scrollTop;
  const headCell = grid.querySelector(".thead .c");
  const headH = headCell ? rect(headCell).height : 0;
  const rowsTop = rect(grid).top - rect(main).top + main.scrollTop + headH;
  const rowTop = (i: number): number => i * rowHeight + view.extra[i]! * lineHeight;
  const rowAt = (y: number): number => {
    let lo = 0, hi = n;
    while (lo < hi) { const mid = (lo + hi) >> 1; if (rowTop(mid + 1) <= y) lo = mid + 1; else hi = mid; }
    return lo;
  };
  const seenFrom = Math.max(0, rowAt(top - rowsTop));
  const seenTo = Math.min(n, rowAt(top + main.clientHeight - rowsTop) + 1);
  const inside = seenFrom >= drawnFrom + (drawnFrom > 0 ? OVERSCAN / 2 : 0)
    && seenTo <= drawnTo - (drawnTo < n ? OVERSCAN / 2 : 0);
  if (!force && inside) return;
  const from = Math.max(0, seenFrom - OVERSCAN), to = Math.min(n, seenTo + OVERSCAN);

  const spacer = (a: number, b: number): string => (b > a ? `<div class="vspace" style="height:${rowTop(b) - rowTop(a)}px"></div>` : "");
  let body = "";
  for (let i = from; i < to; i++) {
    const [key, run] = view.sorted[i]!;
    body += view.rowHtml(key, run, view.ranks[i]!);
  }
  grid.innerHTML = view.head + view.ghost() + spacer(0, from) + body + spacer(to, n);
  drawnFrom = from; drawnTo = to;

  // measure the real pitch off the rows just drawn, and redo the spacers once if the guess was off
  if (!measured && to - from >= 2) {
    measured = true;
    const cells = [...grid.querySelectorAll<HTMLElement>(".trow:not(.thead) > .c.teamdpr")];
    const heights = cells.slice(0, -1).map((c, j): [number, number] =>
      [rect(cells[j + 1]!).top - rect(c).top, view.lines[from + j]!]);
    const single = heights.find(([, k]) => k === 1), stacked = heights.find(([, k]) => k > 1);
    const base = single ? single[0] : stacked ? stacked[0] - lineHeight * (stacked[1] - 1) : rowHeight;
    const perLine = stacked ? (stacked[0] - base) / (stacked[1] - 1) : lineHeight;
    if (Math.abs(base - rowHeight) > 0.25 || Math.abs(perLine - lineHeight) > 0.25) {
      rowHeight = base; lineHeight = perLine;
      drawWindow(true, scrollTop);
    }
  }
}

/* ------------------------------------------------------------------------------ cell block */

/** A block of cells picked out: rows index the sorted table (-1 the heading), columns are tracks.
 *  `touch` gives it the dot (cellpick.ts). */
interface Block { ar: number; ac: number; r0: number; r1: number; c0: number; c1: number; touch: boolean }
let block: Block | null = null;
let blockBox: HTMLElement | null = null;
let blockDot: HTMLElement | null = null;
/** The edges the dot sits on while it is dragged; null, the block's own bottom-right. */
let dotAt: [number, number] | null = null;
/** A mouse press that picked its cell: when, and whether it reached another — a click or a hold. */
let blockPress: { at: number; scale: number; moved: boolean } | null = null;
let blocking = false;
let bx = 0, by = 0;
/** The copy buttons under a finished block (`showCopyMenu`). */
let copyMenu: HTMLElement | null = null;

const rowTopOf = (i: number): number => i * rowHeight + tableView!.extra[i]! * lineHeight;

function clearBlock(): void {
  block = null;
  dotAt = null;
  blockBox?.remove();
  blockBox = null;
  blockDot?.remove();
  blockDot = null;
  copyMenu?.remove();
  copyMenu = null;
}

/** The cell pressed, where a block can hold it: never the heading, the rotation link or Pin (the last two tracks). */
function pickable(target: Element): Element | null {
  const cell = target.closest?.(".tgrid .c");
  const row = cell?.parentElement;
  if (!cell || !row || row.classList.contains("thead")) return null;
  const at = [...row.children].indexOf(cell);
  return at < row.children.length - 2 ? cell : null;
}

/** The row and track under page point `x`/`y`: the row its height puts there, never the heading. */
function blockCellAt(grid: HTMLElement, x: number, y: number): [number, number] {
  const heads = [...grid.querySelectorAll(".thead > .c")].map(rect);
  // the rotation link and Pin (the last two tracks) are never in a block: a drag stops beside them
  let col = 0;
  while (col < heads.length - 3 && x >= heads[col + 1]!.left) col++;
  const at = y - rect(grid).top - heads[0]!.height;
  let lo = 0, hi = tableView!.sorted.length - 1;
  while (lo < hi) {
    const mid = (lo + hi + 1) >> 1;
    if (rowTopOf(mid) <= at) lo = mid;
    else hi = mid - 1;
  }
  return [lo, col];
}

/** The row and track edges nearest page point `x`/`y` (cellpick.ts's `DotGrid`), from the heading's
 *  first row's top to the last row's bottom, and from the table's left to the rotation link's left. */
function blockEdgeAt(grid: HTMLElement, x: number, y: number): [number, number] {
  const heads = [...grid.querySelectorAll(".thead > .c")].map(rect);
  const n = tableView!.sorted.length;
  const at = y - rect(grid).top;
  const edgeY = (e: number): number => (e < 0 ? 0 : heads[0]!.height + rowTopOf(e));
  let lo = 0, hi = n;
  while (lo < hi) {
    const mid = (lo + hi + 1) >> 1;
    if (edgeY(mid) <= at) lo = mid;
    else hi = mid - 1;
  }
  const row = lo < n && edgeY(lo + 1) - at < at - edgeY(lo) ? lo + 1 : lo;
  let col = 0;
  for (let c = 1; c < heads.length - 1; c++) if (Math.abs(heads[c]!.left - x) < Math.abs(heads[col]!.left - x)) col = c;
  return [row, col];
}

/** The copy buttons' gap (px) under the outline, as the hover panels', and the further drop past the dot. */
const MENU_GAP = 4, DOT_CLEAR = 6;

/** Draw the block's outline over its cells, inside the table's wrap — the grid itself is redrawn
 *  under every scroll window. The heading is outlined where it sits unpinned. */
function paintBlock(): void {
  const wrap = app.querySelector<HTMLElement>(".tcwrap");
  const grid = wrap?.querySelector<HTMLElement>(".tgrid");
  if (!block || !wrap || !grid) return;
  const heads = [...grid.querySelectorAll(".thead > .c")].map(rect);
  const w = rect(wrap), g = rect(grid);
  const y = (i: number): number => (i < 0 ? 0 : heads[0]!.height + rowTopOf(i));
  if (!blockBox?.isConnected) {
    blockBox = wrap.appendChild(document.createElement("div"));
    blockBox.className = "cellbox";
  }
  const top = g.top - w.top + y(block.r0);
  blockBox.style.left = `${heads[block.c0]!.left - w.left}px`;
  blockBox.style.top = `${top}px`;
  blockBox.style.width = `${heads[block.c1]!.right - heads[block.c0]!.left}px`;
  blockBox.style.height = `${g.top - w.top + y(block.r1 + 1) - top}px`;
  // the dot rides the corner being dragged, the bottom-right at rest
  if (block.touch) {
    if (!blockDot?.isConnected) blockDot = makeDot(wrap, grabBlockDot);
    const [r, c] = dotAt ?? [block.r1 + 1, block.c1 + 1];
    blockDot.style.left = `${heads[c]!.left - w.left}px`;
    blockDot.style.top = `${g.top - w.top + y(r)}px`;
  }
  // the copy buttons hang under the block's bottom edge, flush with its right one
  // they sit in `.tcbody`, outside the wrap's clip, so they can hang past the table's bottom
  if (copyMenu) {
    const h = rect(copyMenu.parentElement!);
    copyMenu.style.left = `${heads[block.c1]!.right - h.left - copyMenu.offsetWidth}px`;
    copyMenu.style.top = `${g.top - h.top + y(block.r1 + 1) + MENU_GAP + (block.touch ? DOT_CLEAR : 0)}px`;
  }
}

/** Under a finished block holding any column but the rotation link and Pin: Copy as Image, Copy to
 *  Sheets and Copy to Discord, each copying the block and becoming what Ctrl+C copies as from then on. */
function showCopyMenu(): void {
  const wrap = app.querySelector<HTMLElement>(".tcwrap");
  const tracks = app.querySelectorAll(".tgrid .thead > .c").length;
  // the rotation link and Pin are the last two tracks, and neither is ever copied
  if (!block || !wrap || block.c0 > tracks - 3) return;
  copyMenu?.remove();
  copyMenu = wrap.parentElement!.appendChild(document.createElement("div"));
  copyMenu.className = "copymenu";
  copyMenu.innerHTML = COPY_ITEMS;
  paintBlock();
}

/** A block of rows over the Compare column measures it against its bottom row; one Compare cell's
 *  own click sets the baseline itself. */
function measureFromBlock(grid: HTMLElement): void {
  if (!block || block.r1 <= block.r0 || !tableView) return;
  const compare = [...grid.querySelectorAll(".thead > .c")].findIndex((c) => c.classList.contains("huehead"));
  const bottom = tableView.sorted[block.r1]?.[0];
  if (bottom && block.c0 <= compare && compare <= block.c1 && baselineTeam !== bottom) {
    baselineTeam = bottom;
    tableView.ranks = rankAll(tableView.sorted);
    drawWindow(true);
  }
}

function trackTableBlock(): void {
  const grid = app.querySelector<HTMLElement>(".tgrid");
  if (!blocking || !grid || !tableView?.sorted.length) return;
  const [row, col] = blockCellAt(grid, bx, by);
  if (!block) block = { ar: row, ac: col, r0: row, r1: row, c0: col, c1: col, touch: false };
  if ((row !== block.ar || col !== block.ac) && blockPress) blockPress.moved = true;
  block.r0 = Math.min(block.ar, row);
  block.r1 = Math.max(block.ar, row);
  block.c0 = Math.min(block.ac, col);
  block.c1 = Math.max(block.ac, col);
  measureFromBlock(grid);
  paintBlock();
}

let blockRaf = 0;
const queueBlock = (): void => {
  if (blockRaf) return;
  blockRaf = requestAnimationFrame(() => {
    blockRaf = 0;
    trackTableBlock();
  });
};

/** Pick the cell a finger picked out (cellpick.ts's `watchTouch`), dot and all. */
function pickTouched(row: number, col: number): void {
  clearBlock();
  block = { ar: row, ac: col, r0: row, r1: row, c0: col, c1: col, touch: true };
  paintBlock();
}

/** The dot pressed: the block's far corner follows the finger, the copy buttons back on release. */
function grabBlockDot(e: PointerEvent): void {
  const grid = app.querySelector<HTMLElement>(".tgrid");
  const held = block;
  if (!grid || !held) return;
  copyMenu?.remove();
  copyMenu = null;
  grabDot(e, {
    grid,
    corners: () => [[held.r0, held.c0], [held.r1 + 1, held.c1 + 1]],
    edgeAt: (x, y) => blockEdgeAt(grid, x, y),
    edgePoint: (r, c) => {
      const heads = [...grid.querySelectorAll(".thead > .c")].map(rect);
      return [heads[c]!.left, rect(grid).top + (r < 0 ? 0 : heads[0]!.height + rowTopOf(r))];
    },
    limits: () => [[0, 0], [tableView!.sorted.length, grid.querySelectorAll(".thead > .c").length - 2]],
    aim: (from, to) => {
      const [r0, r1] = from[0] <= to[0] ? [from[0], to[0]] : [to[0], from[0]];
      const [c0, c1] = from[1] <= to[1] ? [from[1], to[1]] : [to[1], from[1]];
      dotAt = to;
      block = { ar: r0, ac: c0, r0, r1: r1 - 1, c0, c1: c1 - 1, touch: true };
      paintBlock();
    },
    done: () => {
      dotAt = null;
      measureFromBlock(grid);
      showCopyMenu();
    },
  });
}

/** A mouse picks its cell on the press: a quick release there is a click (its menu opens), a hold or
 *  drag a block (copy buttons). A finger: tap = pick + menu, long press = pick + copy buttons. */
addEventListener("pointerdown", (e) => {
  const target = e.target as Element;
  // the copy buttons and the dot work on the block standing
  if (target.closest?.(".copymenu, .celldot")) return;
  const cell = pickable(target);
  const grid = app.querySelector<HTMLElement>(".tgrid");
  if (e.pointerType === "touch") {
    if (!cell || !grid || !tableView?.sorted.length) {
      watchTouch(e, null, clearBlock);
      return;
    }
    const scale = zoom();
    const [row, col] = blockCellAt(grid, e.clientX / scale, e.clientY / scale);
    watchTouch(e, cell, () => pickTouched(row, col), () => {
      pickTouched(row, col);
      showCopyMenu();
    });
    return;
  }
  clearBlock();
  if (e.button !== 0 || !cell || !grid || !tableView?.sorted.length) return;
  const scale = zoom();
  blockPress = { at: performance.now(), scale, moved: false };
  [bx, by] = [e.clientX / scale, e.clientY / scale];
  blocking = true;
  dropPanel();
  holdPanels(true);
  trackTableBlock();
});
addEventListener("pointermove", (e) => {
  if (!blockPress || e.pointerType === "touch") return;
  bx = e.clientX / blockPress.scale;
  by = e.clientY / blockPress.scale;
  queueBlock();
});
const endBlockPress = (e: PointerEvent): void => {
  const press = blockPress;
  if (!press || e.pointerType === "touch") return;
  if (blockRaf) {
    cancelAnimationFrame(blockRaf);
    blockRaf = 0;
    trackTableBlock();
  }
  blockPress = null;
  blocking = false;
  holdPanels(false);
  // a quick press that never left its cell was a click: its click goes on
  if (!press.moved && performance.now() - press.at < HOLD) return;
  showCopyMenu();
  swallowClick();
};
addEventListener("pointerup", endBlockPress);
addEventListener("pointercancel", endBlockPress);
addEventListener("scroll", () => {
  if (blocking) queueBlock();
}, true);

/** A cell's text as it reads: an echo cell's lines joined, the loop time and arrows left off. */
const cellText = (c: Element): string => {
  c.querySelectorAll("sub, .arrow").forEach((el) => el.remove());
  c.querySelectorAll("br").forEach((br) => br.replaceWith(" / "));
  return (c.textContent ?? "").trim();
};

/** Copy the block as `mode`, a row to a line — rows off the scroll window are drawn for it on the
 *  side. The rotation-link and Pin columns (the last two tracks) are left out, headings and all.
 *  For Sheets, DPR's rotation time is a column of its own beside it, in plain seconds. */
function copyTableBlock(mode: CopyMode): void {
  const view = tableView;
  const tracks = app.querySelectorAll(".tgrid .thead > .c").length;
  if (!block || !view) return;
  const c0 = Math.max(block.c0, 0), c1 = Math.min(block.c1, tracks - 3);
  if (c0 > c1) return;
  if (mode === "image") {
    copyTableImage(block.r0, block.r1, c0, c1);
    return;
  }
  const tpl = document.createElement("template");
  const lines: string[][] = [];
  // the heading leads every copy, the block's own rows after it
  for (let i = Math.min(block.r0, -1); i <= block.r1; i = i < 0 ? Math.max(block.r0, 0) : i + 1) {
    const at = view.sorted[i];
    tpl.innerHTML = i < 0 ? view.head : view.rowHtml(at![0], at![1], view.ranks[i]!);
    const cells = [...tpl.content.firstElementChild!.children].slice(c0, c1 + 1);
    lines.push(cells.flatMap((c) => {
      if (mode !== "sheets" || teamMode !== "dpr") return [cellText(c)];
      if (c.classList.contains("dprhead")) return [cellText(c), "Loop Time"];
      if (!c.classList.contains("teamdpr")) return [cellText(c)];
      const time = (c.querySelector(".looptime")?.textContent ?? "").replace(/s$/, "");
      return [cellText(c), time];
    }));
  }
  copyBlock(lines, mode);
}

/** Copy rows `r0`..`r1` over tracks `c0`..`c1` as a picture under their headings, as the table draws
 *  them: the rows are drawn into a copy of the grid out of sight, with the same columns, and painted
 *  off that (`snapshotCells`). */
function copyTableImage(r0: number, r1: number, c0: number, c1: number): void {
  const view = tableView;
  const grid = app.querySelector<HTMLElement>(".tgrid");
  const clip = navigator.clipboard;
  if (!view || !grid || !clip || typeof ClipboardItem === "undefined") return;
  const copy = grid.cloneNode(false) as HTMLElement;
  // the heading, then the block's own rows: none of the rows above it
  let html = view.ghost() + view.head;
  for (let i = Math.max(r0, 0); i <= r1; i++) {
    const at = view.sorted[i]!;
    html += view.rowHtml(at[0], at[1], view.ranks[i]!);
  }
  copy.innerHTML = html;
  copy.querySelectorAll("img").forEach((img) => { img.loading = "eager"; });
  // out of sight but laid out; the heading stops sticking, so it sits where its row is
  Object.assign(copy.style, { position: "fixed", left: "-100000px", top: "0", pointerEvents: "none" });
  copy.querySelectorAll<HTMLElement>(".thead > .c").forEach((c) => { c.style.position = "relative"; c.style.top = "0"; });
  grid.parentElement!.appendChild(copy);
  const cells = [...copy.querySelectorAll<HTMLElement>(":scope > .trow:not(.tghost)")]
    .flatMap((row) => [...row.children].slice(c0, c1 + 1) as HTMLElement[]);
  const png = snapshotCells(cells, getComputedStyle(grid.parentElement!).backgroundColor).finally(() => copy.remove());
  clip.write([new ClipboardItem({ "image/png": png })]).catch(() => { /* nowhere to put it */ });
}

/** Ctrl+C copies the block as the copy button pressed last did. */
addEventListener("keydown", (e) => {
  if (e.key === "Escape") clearBlock();
  if (!block || !tableView || e.key !== "c" || !(e.ctrlKey || e.metaKey) || e.altKey || !app.querySelector(".tgrid")) return;
  const loose = getSelection();
  if (loose && !loose.isCollapsed) return;
  e.preventDefault();
  copyTableBlock(copyModeNow());
});
document.addEventListener("click", (e) => {
  // the team page's buttons are detail.ts's own (`.teamcopy`)
  const mode = (e.target as Element).closest<HTMLElement>(".copymenu:not(.teamcopy) .ctxitem")?.dataset.copy as CopyMode | undefined;
  if (!mode) return;
  keepCopyMode(mode);
  copyTableBlock(mode);
  copyMenu?.remove();
  copyMenu = null;
});

/** Beside the table the aside must not set the page's height: its own height is taken back off
 *  as a negative bottom margin, so the table alone decides. */
const sideFit = new ResizeObserver((entries) => {
  for (const e of entries) {
    const el = e.target as HTMLElement;
    el.style.marginBottom = el.closest(".tclayout")?.classList.contains("stack") ? "" : `-${el.offsetHeight}px`;
  }
});

/** Beside the table while it leaves ≥370px (one column of boxes plus scrollbar), else stacked
 *  above it. Measured, since the table's width depends on which columns are open. */
export function fitSide(): void {
  const layout = app.querySelector<HTMLElement>(".tclayout");
  const side = app.querySelector<HTMLElement>(".tcside");
  const head = app.querySelector<HTMLElement>(".tgrid .trow.thead");
  const first = head?.firstElementChild, last = head?.lastElementChild;
  const main = app.querySelector<HTMLElement>("main");
  if (!layout || !side || !first || !last || !main) return;
  layout.classList.remove("stack");
  main.classList.remove("stack");
  // off the header's outer cells, not `scrollWidth`, which would chase the aside's own width
  const table = rect(last).right - rect(first).left;
  let room = layout.clientWidth;
  const beside = room - table - (parseFloat(getComputedStyle(layout).columnGap) || 0);
  const stacked = !(getComputedStyle(layout).flexDirection === "row" && beside >= 370);
  if (!stacked) room = beside;
  else {
    layout.classList.add("stack");
    main.classList.add("stack");
    const cs = getComputedStyle(main);
    room = main.clientWidth - parseFloat(cs.paddingLeft) - parseFloat(cs.paddingRight);
    // above the table the aside is only as wide as the table it stands over, and the two centre
    // together, so the README and the search bar keep the table's own edges. A table wider than
    // the scrollport has no slack to centre in: the aside spans the scrollport and stays hard
    // left, which is what its sideways-sticky needs (the stacked rules in index.css).
    side.style.width = `${Math.min(room, table)}px`;
    side.style.marginInline = table < room ? "auto" : "0";
  }
  side.style.maxHeight = stacked ? "" : `${main.clientHeight}px`;
  if (!stacked) {
    side.style.width = "";
    side.style.marginInline = "";
  }
  side.style.marginBottom = stacked ? "" : `-${side.offsetHeight}px`;
  // the count heading pins to the top of <main> and the column headings pin under it, so they need
  // its height: the hint beside the count wraps on a narrow window, which no CSS rule can know
  const label = app.querySelector<HTMLElement>(".tcbody > .summary-label");
  if (label) main.style.setProperty("--headtop", `${label.offsetHeight}px`);
  sideFit.disconnect();
  sideFit.observe(side);
}

/** Where the table was scrolled to when a detail page replaced it. */
export let tableScrollTop = 0;
export const rememberTableScroll = (): void => {
  if (app.querySelector(".tgrid")) tableScrollTop = app.querySelector("main")?.scrollTop ?? 0;
};

/** Whether the caret still belongs to the search bar by default. The load draws the table two or
 *  three times as it solves, and it is the last of those that has to end with the bar focused, so
 *  this stays on until the reader does something rather than counting draws. Their first event
 *  closes it out, and from then on a redraw leaves the focus wherever it is. Never on a touch
 *  screen: there focusing the bar throws the on-screen keyboard up over the page. */
let openingFocus = !matchMedia("(pointer: coarse)").matches;
for (const type of ["pointerdown", "keydown", "wheel"]) {
  addEventListener(type, () => { openingFocus = false; }, { capture: true, once: true });
}

/** The filter aside's markup as last drawn, the search bar's text and results left out: a redraw that leaves it
 *  the same (rows arriving mid-load) swaps the table alone, so focus, caret, chip and scroll stay. */
let sideDrawn: string | null = null;
const sideSig = (side: Element): string => {
  const copy = side.cloneNode(true) as Element;
  copy.querySelector("#searchResults")!.innerHTML = "";
  copy.querySelector("#optionSearch")!.removeAttribute("value");
  return copy.outerHTML;
};
function drawPage(html: string): void {
  const tpl = document.createElement("template");
  tpl.innerHTML = html;
  const fresh = tpl.content.querySelector(".tcside"), freshBody = tpl.content.querySelector(".tcbody");
  const live = app.querySelector(".tcside"), liveBody = app.querySelector(".tcbody");
  const sig = fresh ? sideSig(fresh) : null;
  if (live && liveBody && freshBody && sig !== null && sig === sideDrawn) {
    liveBody.replaceWith(freshBody);
    // the hits read the rows on screen, so the list alone follows them
    if (document.querySelector<HTMLInputElement>("#optionSearch")?.value.trim()) drawSearch();
    return;
  }
  sideDrawn = sig;
  // the Team Cost select stays put, so its open list survives a redraw that changes the aside
  drawKeeping(app, html);
}

/** The <main> elements whose scroll already redraws the window. */
const scrollWired = new WeakSet<HTMLElement>();

export function renderComparison(): void {
  clearPops();
  const scrollTop = app.querySelector(".tgrid") ? (app.querySelector("main")?.scrollTop ?? 0) : tableScrollTop;
  clearBlock();
  drawPage(comparisonTable(visibleRows));
  app.className = "";
  measured = false;
  drawnFrom = drawnTo = -1;
  fitSide();
  drawWindow(true, scrollTop);
  const main = app.querySelector("main")!;
  main.scrollTop = scrollTop;
  // the page opens with the caret in the search bar, so a filter is one word away (`openingFocus`)
  if (openingFocus) focusAfterDraw ??= null;
  // whichever bubble Enter stepped on to, if it is still there — the search bar otherwise, and
  // nothing at all where the redraw came from somewhere with no claim on the focus
  const back = focusAfterDraw;
  focusAfterDraw = undefined;
  if (back !== undefined) {
    const chip = back === null ? undefined
      : [...app.querySelectorAll<HTMLElement>(CHIP_RING)].find((el) => chipSig(el) === back);
    if (chip) chip.focus({ preventScroll: true }); else focusSearch();
  }
  // <main> outlives a redraw now (`drawKeeping` keeps the select's ancestors): wired once
  if (!scrollWired.has(main)) {
    scrollWired.add(main);
    let queued = false;
    main.addEventListener("scroll", () => {
      if (queued) return;
      queued = true;
      requestAnimationFrame(() => { queued = false; drawWindow(); });
    }, { passive: true });
  }
}

/* ------------------------------------------------------------------------------- handlers */

addEventListener("resize", () => { fitSide(); drawWindow(true); });

document.addEventListener("click", (e) => {
  const key = (e.target as Element).closest<HTMLElement>(".c.pin")?.dataset.pin;
  if (key) togglePin(key);
});
document.addEventListener("click", (e) => {
  const el = (e.target as Element).closest<HTMLElement>(".c.baseline");
  if (el?.dataset.team) setBaseline(el.dataset.team);
});
document.addEventListener("click", (e) => {
  if (!(e.target as Element).closest(".c.huehead")) return;
  hueShown = !hueShown;
  document.querySelector(".tgrid")?.classList.toggle("hued", hueShown);
});
/** A Slot heading opens or shuts that position's Personal DPR column. A whole track comes and goes,
 *  so the table is drawn again rather than toggled on a class. */
document.addEventListener("click", (e) => {
  const slot = (e.target as Element).closest<HTMLElement>(".c.slothead")?.dataset.slot;
  if (slot === undefined) return;
  personalOpen[Number(slot)] = !personalOpen[Number(slot)];
  renderComparison();
});
/** The team column's heading switches what it reads (`teamMode`) — every figure and its width. */
document.addEventListener("click", (e) => {
  if (!(e.target as Element).closest(".c.dprhead")) return;
  teamMode = teamMode === "dpr" ? "dps" : "dpr";
  renderComparison();
});
document.addEventListener("change", (e) => {
  const select = e.target as HTMLSelectElement;
  if (select.id !== "cost") return;
  withRowCap(() => {
    const was = filters.cost, kept = [...resonatorFilters];
    filters.cost = select.value as TeamCost;
    // each tag follows the resonator to the build the new cost runs them at (`carryTags`)
    carryTags(was, filters.cost);
    settleLevels();
    return () => {
      filters.cost = was;
      select.value = was;
      resonatorFilters.clear();
      for (const [n, mode] of kept) resonatorFilters.set(n, mode);
    };
  });
});
/** The Matrix Buffs box: every kit with a Matrix runs it, replacing the old build rather than adding rows. */
document.addEventListener("change", (e) => {
  const box = e.target as HTMLInputElement;
  if (box.id !== "matrixToggle") return;
  withRowCap(() => {
    const was = filters.matrix;
    filters.matrix = box.checked ? [...MATRIX_RESONATORS] : [];
    return () => { filters.matrix = was; box.checked = was.length > 0; };
  });
});
/* A double press needs no machinery of its own: a menu opens at the pointer with its first line
 * under the cursor, so the second press simply lands on that line. Left presses it, right runs its
 * `alt` — which on "Show X" is the hide. Any speed: there is no interval to beat. */
/** The cell reads "Suoming S6R1": the resonator's own lines first, whole, then a block for each
 *  narrower reading of the cell — everything about "Suoming S6", then everything about "Suoming
 *  R1". Grouped by what a line is about rather than by axis, so the top of the menu is only ever
 *  the resonator and nothing has to be read past to reach it. */
const openNameMenu = (el: HTMLElement, x: number, y: number): void => {
  const resonator = el.dataset.resonator ?? "";
  const row = cellRun(el, resonator);
  const compareItem = (axis: Axis): MenuItem => ({
    label: `${filters[axis].includes(resonator) ? "Stop comparing" : "Compare"} ${resonator} ${AXIS_LABEL[axis].toLowerCase()}`,
    run: () => setCompare(resonator, axis),
  });
  // one block per tag the cell carries: its own two filters, then the compares scoped to it in the
  // same axis order the resonator's own lines above read in (`scopedItems` offers its own)
  // the resonator as this row runs them, level and weapon, as their tag reads (`memberTag`)
  const label = row ? memberTag(row.run.members[row.pos]!, row.run.combo[row.pos]!) : resonator;
  const items: MenuItem[] = [
    // nothing to offer once they are already the ones shown — the bubble is where that comes back off
    ...(resonatorFilters.get(label) === "include" ? [] : [{
      label: `Show ${label}`,
      run: () => setFilter(resonatorFilters, label, "include"),
      alt: () => setFilter(resonatorFilters, label, "exclude"),
    }]),
    { label: `Hide ${label}`, run: () => setFilter(resonatorFilters, label, "exclude") },
    // every axis this resonator has more than one option on, the substat spread last of all —
    // it is the one that says how the whole build is invested rather than which pick it wears.
    // A kit with no chain nodes yet says so where its sequence compare would sit, and the line
    // does nothing when pressed.
    // refines are not among them: a weapon's are compared from its own cell (`openOptionMenu`),
    // and a rank shown one at a time below
    ...MENU_AXES.flatMap((axis) => (comparable(resonator, axis) ? [axis === "sequences" ? sequenceItem(resonator, row) : compareItem(axis)]
      : axis === "sequences" ? [{ label: "Sequences Not Implemented!", run: () => {} }] : [])),
    ...(comparable(resonator, "substats") ? [compareItem("substats")] : []),
    // the level's own show and hide are the two lines up top
    ...(el.dataset.sequence ? scopedItems(resonator, "sequence", el.dataset.seqGate ?? "").sort((a, b) => AXES.indexOf(a.axis) - AXES.indexOf(b.axis)) : []),
    // with no weapon compare the row's own weapon takes its other ranks from here
    ...(row && !axisOpen(row.run.members[row.pos]!, filters, "weapons") ? rankItems(row.run, row.pos) : []),
    // the rank rides in the tag above; what is left is the compares scoped to it
    ...(el.dataset.refine ? scopedItems(resonator, "refine", el.dataset.refGate ?? "").sort((a, b) => AXES.indexOf(a.axis) - AXES.indexOf(b.axis)) : []),
  ];
  showMenu(x, y, items);
};
const openNameMenuAt = (e: MouseEvent): void => {
  const el = (e.target as Element).closest<HTMLElement>(".c.name.res");
  if (!el?.dataset.resonator) return;
  e.preventDefault();
  openNameMenu(el, e.clientX, e.clientY);
};
// A press, either button — never a hover: the menu used to open itself after a second over a name,
// which put it in the way of anyone reading the row rather than asking for it.
document.addEventListener("click", openNameMenuAt);
document.addEventListener("contextmenu", openNameMenuAt);

// a gear pick cell, keyed by `data-kind`/`data-value` so one pair of handlers covers every axis
const optionPick = (e: Event): [Map<string, ResonatorFilter>, string] | undefined => {
  const el = (e.target as Element).closest<HTMLElement>(".c.option");
  const kind = el?.dataset.kind as OptionKind | "weapon" | undefined;
  const value = el?.dataset.value;
  return kind && value ? [kind === "weapon" ? resonatorFilters : OPTION_FILTER_MAPS[kind], value] : undefined;
};
/** A weapon cell reads "Verdant Summit R3": the weapon and, while ranks are what the rows differ
 *  by, the weapon at that rank each get their own lines. */
const openOptionMenu = (e: MouseEvent): void => {
  const pick = optionPick(e);
  if (!pick) return;
  e.preventDefault();
  const [x, y] = [e.clientX, e.clientY];
  const [map, key] = pick;
  const el = (e.target as Element).closest<HTMLElement>(".c.option")!;
  const kind = el.dataset.kind as OptionKind | "weapon";
  const resonator = el.dataset.resonator ?? "";
  const row = cellRun(el, resonator);
  const base = kind === "weapon" ? key.replace(/ R\d$/, "") : key;
  // a weapon filters as the member's tag wearing it, at the level they wear it at (`memberTag`)
  const tag = (name: string): string => {
    if (kind !== "weapon" || !row) return name;
    const m = row.run.members[row.pos]!, w = m.loadout.refinements.flat().find((x) => x.name === name);
    return w ? joinTag(m.name, row.run.combo[row.pos]!.sequence, weaponPart(m, w)) : name;
  };
  const ranked = kind === "weapon" && (filters.refines.includes(resonator)
    || filters.scoped.some((s) => s.resonator === resonator && s.axis === "refines"));
  const axis = kind === "weapon" ? "weapons" : "echoes";
  const word = kind === "weapon" ? "weapons" : "sonatas";
  const items: MenuItem[] = [
    // the pick's own filters lead, so "Show only" is the top line whatever else the cell offers; a
    // weapon filters at the rank its cell reads
    { label: `Show only ${tag(key)}`, run: () => setFilter(map, tag(key), "include"), alt: () => setFilter(map, tag(key), "exclude") },
    { label: `Hide ${tag(key)}`, run: () => setFilter(map, tag(key), "exclude") },
    // the weapon's own refines compare, its ranks one at a time beside it (`rankItems`)
    ...(resonator && kind === "weapon" ? scopedItems(resonator, "weapon", base).flatMap((it) =>
      (it.axis === "refines" && row ? rankItems(row.run, row.pos) : [it])) : []),
    ...(resonator && ranked ? scopedItems(resonator, "weaponRank", key) : []),
    ...(resonator && kind === "echo" ? scopedItems(resonator, "echo", key) : []),
    // ...and last, the compares that opened this column, offered back as a way to close it
    ...(filters[axis].includes(resonator) ? [{ label: `Stop comparing ${word}`, run: () => setCompare(resonator, axis) }] : []),
    // a refines compare left on from an old link can still be closed here
    ...(kind === "weapon" && filters.refines.includes(resonator)
      ? [{ label: `Stop comparing ${AXIS_LABEL.refines.toLowerCase()}`, run: () => setCompare(resonator, "refines") }] : []),
    ...filters.scoped.filter((s) => s.resonator === resonator && s.axis === axis)
      .map((s) => ({ label: `Stop comparing ${scopedLabel(s)} ${word}`, run: () => setScoped(s) })),
  ];
  showMenu(x, y, items);
};
document.addEventListener("click", openOptionMenu);
document.addEventListener("contextmenu", openOptionMenu);

/** A main-stat or substat cell: nothing filters on either (see the cells themselves), so the menu
 *  is the compares that opened the column — the resonator's own and any scoped to one of their
 *  picks — offered back as a way to close it. The substat cell also offers their main stats, the
 *  column right after it. */
const openStatMenu = (e: MouseEvent): void => {
  const el = (e.target as Element).closest<HTMLElement>(".c.option[data-stat]");
  if (!el) return;
  e.preventDefault();
  const [x, y] = [e.clientX, e.clientY];
  const axis = el.dataset.stat as "mainstats" | "substats";
  const resonator = el.dataset.resonator ?? "";
  const word = axis === "mainstats" ? "mainstats" : "substats";
  const items: MenuItem[] = [
    ...(filters[axis].includes(resonator)
      ? [{ label: `Stop comparing ${word}`, run: () => setCompare(resonator, axis) }] : []),
    ...filters.scoped.filter((s) => s.resonator === resonator && s.axis === axis)
      .map((s) => ({ label: `Stop comparing ${scopedLabel(s)} ${word}`, run: () => setScoped(s) })),
    ...(axis === "substats" && comparable(resonator, "mainstats") ? [{
      label: `${filters.mainstats.includes(resonator) ? "Stop comparing" : "Compare"} ${resonator} mainstats`,
      run: () => setCompare(resonator, "mainstats"),
    }] : []),
  ];
  showMenu(x, y, items);
};
document.addEventListener("click", openStatMenu);
document.addEventListener("contextmenu", openStatMenu);

// a search result: either button takes it — a compare opens that axis, every other kind joins the
// include pool. Both are undone on the chip it makes, never from here.
const applySearchHit = (hit: SearchHit): void => {
  if (hit.kind === "compare") { if (hit.resonator && hit.axis) setCompare(hit.resonator, hit.axis); return; }
  setFilter(hit.kind === "resonator" ? resonatorFilters : OPTION_FILTER_MAPS[hit.kind], hit.value, "include");
};
const searchPick = (e: Event): SearchHit | undefined => {
  const el = (e.target as Element).closest<HTMLElement>(".sresult");
  const kind = el?.dataset.kind as SearchKind | undefined;
  const value = el?.dataset.value;
  if (!kind || !value) return undefined;
  return { kind, value, axis: el!.dataset.axis as Axis | undefined, resonator: el!.dataset.resonator };
};
/** Take a hit and settle the focus after it: back in the bar, so the next filter is one word away.
 *  Never on a touch screen — there the bar holding focus keeps the on-screen keyboard up over the
 *  table, so it gives the focus up instead (the same test `openingFocus` makes). */
const takeSearchHit = (hit: SearchHit): void => {
  const coarse = matchMedia("(pointer: coarse)").matches;
  clearSearch();
  // booked before the hit, which is what redraws and reads it
  if (!coarse) focusAfterDraw = null;
  applySearchHit(hit);
  if (coarse) document.querySelector<HTMLInputElement>("#optionSearch")?.blur();
  else focusSearch();
};
const addSearchHit = (e: Event): void => {
  const hit = searchPick(e);
  if (!hit) return;
  e.preventDefault();
  takeSearchHit(hit);
};
document.addEventListener("click", addSearchHit);
document.addEventListener("contextmenu", addSearchHit);

// a chip press must not take focus off the search bar (a grey blink across a solve)
document.addEventListener("mousedown", (e) => {
  if ((e.target as Element).closest?.(".rchip")) e.preventDefault();
});
const removeChip = (e: Event): void => {
  const chip = (e.target as Element).closest<HTMLElement>(".rchip");
  if (!chip) return;
  e.preventDefault();
  const axis = chip.dataset.axis as Axis | undefined;
  if (axis) { setCompare(chip.dataset.resonator ?? "", axis); return; }
  const pin = chip.dataset.pin;
  if (pin) {
    togglePin(pin);
    return;
  }
  const scoped = chip.dataset.scoped;
  if (scoped) { const s = filters.scoped.find((x) => scopedKey(x) === scoped); if (s) setScoped(s); return; }
  const name = chip.dataset.resonator;
  const kind = chip.dataset.kind as OptionKind | undefined;
  const map = name ? resonatorFilters : kind ? OPTION_FILTER_MAPS[kind] : undefined;
  const key = name ?? chip.dataset.value;
  const was = map && key ? map.get(key) : undefined;
  if (!map || !key || was === undefined) return;
  withRowCap(() => {
    map.delete(key);
    return () => map.set(key, was);
  });
};
document.addEventListener("click", removeChip);
document.addEventListener("contextmenu", removeChip);
document.addEventListener("click", (e) => {
  if (!(e.target as Element).closest(".clearall")) return;
  // every bubble goes with the filters, Clear Filters itself included, so the caret has nowhere
  // left to stand — back to the search bar, except on a touch screen, where focusing it throws the
  // on-screen keyboard up over the page (the same test `openingFocus` makes)
  if (!matchMedia("(pointer: coarse)").matches) focusAfterDraw = null;
  withRowCap(() => {
    const maps = [resonatorFilters, ...(Object.values(OPTION_FILTER_MAPS) as Map<string, ResonatorFilter>[])];
    const kept = maps.map((map) => [...map]);
    const compares = AXES.map((axis) => [...filters[axis]]);
    const scoped = [...filters.scoped];
    for (const map of maps) map.clear();
    for (const axis of AXES) filters[axis] = [];
    filters.scoped = [];
    return () => {
      maps.forEach((map, i) => { for (const [n, mode] of kept[i]!) map.set(n, mode); });
      AXES.forEach((axis, i) => { filters[axis] = compares[i]!; });
      filters.scoped = scoped;
    };
  });
});

// Clear Pins leaves the filters alone, and Clear Filters the pins
document.addEventListener("click", (e) => {
  if (!(e.target as Element).closest(".clearpins")) return;
  if (!matchMedia("(pointer: coarse)").matches) focusAfterDraw = null;
  withRowCap(() => {
    const pins = [...pinnedRows];
    pinnedRows.clear();
    return () => {
      for (const key of pins) pinnedRows.add(key);
    };
  }, redrawPins);
});

/** A bubble's identity across the redraw its own removal starts — its dataset is what makes one,
 *  and the two Clear buttons have none of their own. */
const chipSig = (el: HTMLElement): string => (el.classList.contains("clearall") ? "clearall"
  : el.classList.contains("clearpins") ? "clearpins"
  : [el.dataset.axis, el.dataset.scoped, el.dataset.pin, el.dataset.kind, el.dataset.resonator, el.dataset.value].join("\0"));
/** Where to put the focus once the next redraw is done (`renderComparison`): a bubble by its own
 *  `chipSig`, null for the search bar, undefined to leave the focus wherever it already is. Only
 *  the bar's own flows book one — a checkbox toggled or a filter set from a table menu redraws
 *  without the caret jumping into the bar behind it. */
let focusAfterDraw: string | null | undefined;

/** Every bubble and both Clear buttons, in page order. */
const CHIP_RING = ".tcchips .rchip, .tcchips .clearall, .tcpins .rchip, .tcpins .clearpins";
/** The filter bar's own Tab ring: the search bar, then every bubble it has set, then Clear
 *  Filters, the pins and Clear Pins, and round again. */
const tabRing = (): HTMLElement[] => {
  const search = document.querySelector<HTMLElement>("#optionSearch");
  return search ? [search, ...document.querySelectorAll<HTMLElement>(CHIP_RING)] : [];
};
// Tab walks that ring — from the bar with nothing to walk in it (the hits come first, see below),
// from a bubble, or with nothing focused at all, which lands on the search bar. From anywhere else
// it is left alone: a checkbox or the cost select keeps its own Tab, so the keyboard is never
// trapped in the bar. A ring of just the bar still swallows the press rather than letting it walk
// out of the page — there is nowhere else in the bar to be.
document.addEventListener("keydown", (e) => {
  if (e.key !== "Tab") return;
  const el = e.target as HTMLElement | null;
  if (el?.id === "optionSearch" && searchHits().length) return;
  const ring = tabRing();
  const at = el ? ring.indexOf(el) : -1;
  if (!ring.length || (at < 0 && el !== document.body)) return;
  e.preventDefault();
  ring[at < 0 ? (e.shiftKey ? ring.length - 1 : 0) : (at + (e.shiftKey ? -1 : 1) + ring.length) % ring.length]!.focus();
});

// The arrows walk the same ring as one axis — left/up back towards the search bar, right/down on
// towards Clear Filters — and stop at its ends rather than wrapping the way Tab does. An arrow
// pressed with nothing in the ring focused is the way in: it lands on the first bubble, or on the
// bar itself where no filter is set. In the bar the up/down pair belongs to the hits while there
// are any, and left/right to the caret while there is text for it to move through.
document.addEventListener("keydown", (e) => {
  const step = e.key === "ArrowLeft" || e.key === "ArrowUp" ? -1
    : e.key === "ArrowRight" || e.key === "ArrowDown" ? 1 : 0;
  if (!step || e.ctrlKey || e.metaKey || e.altKey || e.shiftKey) return;
  const ring = tabRing();
  if (!ring.length) return;
  const el = e.target as HTMLElement | null;
  const at = el ? ring.indexOf(el) : -1;
  if (at === 0) {
    const vertical = e.key === "ArrowUp" || e.key === "ArrowDown";
    if (vertical && searchHits().length) {
      e.preventDefault();
      cycleSearch(step);
      return;
    }
    if (!vertical && (el as HTMLInputElement).value) return;
  }
  // a field, a select or an editor keeps its own arrows, so the keyboard is never taken off them
  if (at < 0 && (el?.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(el?.tagName ?? ""))) return;
  e.preventDefault();
  ring[at < 0 ? Math.min(1, ring.length - 1) : Math.min(Math.max(at + step, 0), ring.length - 1)]!.focus();
});

// Enter or Backspace on a bubble takes it off and steps on to the one after it, or to the search
// bar where it was the last — so a run of them clears without reaching for the mouse.
// Both ask for the click themselves rather than leaving Enter to the button's own activation:
// that lands a tick later, and the booking of where the focus goes next raced the redraw.
document.addEventListener("keydown", (e) => {
  if ((e.key !== "Enter" && e.key !== "Backspace") || e.ctrlKey || e.metaKey || e.altKey) return;
  const chip = (e.target as Element).closest<HTMLElement>(".rchip");
  if (!chip) return;
  e.preventDefault();
  const ring = tabRing();
  const next = ring[ring.indexOf(chip) + 1];
  focusAfterDraw = next?.classList.contains("rchip") ? chipSig(next) : null;
  chip.click();
});

// Enter anywhere else on the page puts the caret in the search bar, so a filter is always one
// keystroke away. Only from something that does nothing with Enter itself: a control that has its
// own meaning for it (a field, a menu item, a link) keeps it.
document.addEventListener("keydown", (e) => {
  if (e.key !== "Enter" || e.ctrlKey || e.metaKey || e.altKey) return;
  const el = e.target as HTMLElement | null;
  if (el && (["INPUT", "TEXTAREA", "SELECT", "BUTTON", "A"].includes(el.tagName) || el.isContentEditable)) return;
  const search = document.querySelector<HTMLInputElement>("#optionSearch");
  if (!search) return;
  e.preventDefault();
  focusSearch();
});

// In the search bar: Tab walks the hits (Shift+Tab back), Enter takes whichever it stopped on —
// the first while it has not been pressed. Tab is taken over outright, so the focus never leaves
// the bar mid-search; Escape or a click away is how the list is left.
document.addEventListener("keydown", (e) => {
  if ((e.target as HTMLElement).id !== "optionSearch") return;
  if (e.key === "Tab" && searchHits().length) {
    e.preventDefault();
    cycleSearch(e.shiftKey ? -1 : 1);
    return;
  }
  if (e.key !== "Enter") return;
  const hit = searchChoice();
  if (!hit) return;
  e.preventDefault();
  takeSearchHit(hit);
});
