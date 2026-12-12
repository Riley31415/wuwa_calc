/** The action log's cell selection: a block of cells picked, tracked, and copied. */
import { clearColumn, doubled, logColumns, cellBox, openedOnto } from "./detailcolumns.js";
import { fmt, clockAt } from "../display.js";
import { makeDot, grabDot, HOLD, swallowClick, watchTouch } from "../ui/cellpick.js";
import { dropCopyMenu, copyAs, showCopyMenu, clearTableSel } from "./detailcopy.js";
import { esc, rect, copyModeNow, zoom } from "../ui/dom.js";
import type { CopyMode } from "../ui/dom.js";
import { dropPanel, drivePanel, holdPanels, panelOpenOn } from "../ui/panels.js";

/** What the held block is worth, in place of the cell panel a column carries the rest of the
 *  time: the avg cells' total and — off-tune being the one bar the whole team fills — what
 *  the
 *  block gained of it: each row's balance less the one it was entered on, added up, so the run
 *  reads from the balance standing before the block (0 at the top of the run) and the Tune Break
 *  that takes the whole bar drops out rather than reading as a loss across it. Energy generated
 *  adds up each row's own press's raw energy: no ER, multiplier or shared gain. A member's own concerto and forte are
 *  left to their columns; nothing else
 *  in the block earns a line,
 *  and a block with no line at all has no panel. An opened group's own row is left out where the
 *  block holds the rows it opened onto (`doubled`). */
function blockPanel(sel: CellSel): string {
  let dmg = 0, dmgCells = 0;
  let gained = 0, tuneCells = 0, tuneDigits = 2;
  let energy = 0, energyCells = 0, energyDigits = 2;
  const held = new Set(sel.rows.slice(sel.r0, sel.r1 + 1));
  const rows = blockCells(sel);
  for (let i = 0; i < rows.length; i++) {
    if (doubled(sel.rows[sel.r0 + i]!, held)) continue;
    for (const c of rows[i]!) {
      if (c.dataset.avg !== undefined) {
        dmg += Number(c.dataset.avg) || 0;
        dmgCells++;
        continue;
      }
      if (c.dataset.val === undefined) continue;
      const col = logColumns[[...c.parentElement!.children].indexOf(c)]!;
      // energy: each row's own unbuffed generation (`gen:energy`), its Liberation's spend left out
      if (col.key === "energy") {
        energy += Number(c.dataset.gen) || 0;
        energyDigits = col.digits ?? 2;
        energyCells++;
        continue;
      }
      if (col.key !== "offtune") continue;
      gained += (Number(c.dataset.val) || 0) - (Number(c.dataset.before) || 0);
      tuneDigits = col.digits ?? 2;
      tuneCells++;
    }
  }
  const lines: [string, string][] = dmgCells > 1 ? [["Total Dmg", fmt(dmg, 0)]] : [];
  if (energyCells) lines.push(["Energy Generated", fmt(energy, energyDigits, true, false)]);
  if (tuneCells) lines.push(["Offtune Buildup", fmt(gained, tuneDigits, true, false)]);
  if (!lines.length) return "";
  return `<span class="pop stat blocksum"><table>`
    + lines.map(([k, v]) => `<tr><td class="k">${esc(k)}</td><td class="v">${esc(v)}</td></tr>`).join("")
    + `</table></span>`;
}
/** The block a press picked out: what it can reach, read once at the press, and the two corners it
 *  spans — `ar`/`ac` where the press landed and stays, `fr` the row the pointer has taken the other
 *  one to. `r0`..`c1` are the two corners put in order. */
interface CellSel {
  grid: HTMLElement;
  rows: HTMLElement[];
  /** Each row's top and bottom inside the grid, filled in as the drag first reaches it. Nothing
   *  reflows the table under a held press, so a row measured once is measured for good — and the
   *  measuring is what costs: a row far enough off screen is laid out only when something asks it
   *  for its box (`content-visibility`), and a quick drag sweeps a hundred of them. */
  span: ([number, number] | undefined)[];
  /** Every column in the order it is shown, each with its own edges *inside* the grid — which a
   *  scroll moves the grid by and leaves these alone — and the place its cell sits in a row. */
  cols: { key: string; nth: number; left: number; right: number; }[];
  ar: number;
  ac: number;
  fr: number;
  r0: number;
  r1: number;
  c0: number;
  c1: number;
  /** Picked by a finger, which gives it the dot (`grabCellDot`). */
  touch: boolean;
  /** While the dot is dragged, the edges it sits on. */
  dot?: [number, number];
  /** The forte bar the press landed on: a block of that one cell is that bar alone. */
  bar?: HTMLElement;
}
/** Where a press landed: the rows and columns it found and its own cell among them. */
type CellAt = Pick<CellSel, "rows" | "cols" | "ar" | "ac">;
/** The block of cells a press ran over — a reading marker like the singled-out column, and the
 *  same one: taking either takes the other off. */
let cellSel: CellSel | null = null;
let cellSelBox: HTMLElement | null = null;
let cellSelDot: HTMLElement | null = null;
/** Whether a press is down on the log, where its pointer last was in page px, and the page's own
 *  zoom as the press found it — read again on every report, it costs a look at the table's layout
 *  for each one, which is what a pointer handler must do least of. */
let holding = false;
let px = 0;
let py = 0;
let pressScale = 1;

export function clearBlock(): void {
  if (cellSel) dropCopyMenu();
  restoreTimes();
  cellSel = null;
  cellSelBox?.remove();
  cellSelBox = null;
  cellSelDot?.remove();
  cellSelDot = null;
}
/** Time cells a block of rows has re-clocked to its own start, each with the text it had. */
const retimed = new Map<HTMLElement, string>();
let retimedKey = "";
function restoreTimes(): void {
  for (const [cell, html] of retimed) cell.innerHTML = html;
  retimed.clear();
  retimedKey = "";
}
/** A block of rows through the time column re-clocks the whole column from 0 where it starts: each cell the
 *  frames run up to its row, less those before the block; an opened group's own row reads its last row's. */
function retimeBlock(sel: CellSel): void {
  const t = sel.cols.findIndex((c) => c.key === "time");
  const on = !barOf(sel) && sel.r0 !== sel.r1 && t >= sel.c0 && t <= sel.c1;
  const key = on ? String(sel.r0) : "";
  if (key === retimedKey) return;
  restoreTimes();
  if (!on) return;
  retimedKey = key;
  const nth = sel.cols[t]!.nth, rows = sel.rows, held = new Set(rows);
  const skip = rows.map((r) => doubled(r, held));
  let run = 0;
  const upTo = rows.map((r, i) => (run += skip[i] ? 0 : Number((r.children[nth] as HTMLElement).dataset.frames) || 0));
  const at = new Map(rows.map((r, i) => [r, i]));
  const base = sel.r0 ? upTo[sel.r0 - 1]! : 0;
  rows.forEach((r, i) => {
    const cell = r.children[nth] as HTMLElement | undefined;
    if (cell?.dataset.frames === undefined) return;
    const last = skip[i] ? Math.max(i, ...openedOnto(r).map((o) => at.get(o) ?? -1)) : i;
    const frames = upTo[last]! - base;
    retimed.set(cell, cell.innerHTML);
    cell.textContent = frames < 0 ? `-${clockAt(-frames)}` : clockAt(frames);
  });
}
/** Where row `i` sits inside the grid, measured on the first ask and kept after (`span`). */
function rowSpan(sel: CellSel, i: number, gridTop: number): [number, number] {
  const seen = sel.span[i];
  if (seen) return seen;
  const r = rect(sel.rows[i]!);
  const at: [number, number] = [r.top - gridTop, r.bottom - gridTop];
  sel.span[i] = at;
  return at;
}
/** Take the block from the press's own corner out to `row`/`col` and redraw it. */
function aimBlock(sel: CellSel, row: number, col: number, gridTop: number): void {
  sel.fr = row;
  sel.r0 = Math.min(sel.ar, row);
  sel.r1 = Math.max(sel.ar, row);
  sel.c0 = Math.min(sel.ac, col);
  sel.c1 = Math.max(sel.ac, col);
  const top = rowSpan(sel, sel.r0, gridTop)[0];
  const left = sel.cols[sel.c0]!.left;
  const box = cellSelBox ?? (cellSelBox = cellBox(sel.grid));
  // one forte bar picked out of its cell: the box covers that bar's own share, gap halves included
  const bar = barOf(sel);
  const g = bar ? rect(sel.grid) : null, b = bar ? rect(bar) : null;
  box.style.left = `${b ? b.left - g!.left - 3 : left}px`;
  box.style.top = `${top}px`;
  box.style.width = `${b ? b.width + 6 : sel.cols[sel.c1]!.right - left}px`;
  box.style.height = `${rowSpan(sel, sel.r1, gridTop)[1] - top}px`;
  retimeBlock(sel);
  paintCellDot(sel, gridTop);
}
/* Edges for the dot, inside the grid: row edge `r` is row `r`'s top, column edge `c` column `c`'s left,
   the last of each the far side. */
const edgeTop = (sel: CellSel, r: number, gridTop: number): number => (r < sel.rows.length ? rowSpan(sel, r, gridTop)[0]
  : rowSpan(sel, sel.rows.length - 1, gridTop)[1]);
const edgeLeft = (sel: CellSel, c: number): number => (c < sel.cols.length ? sel.cols[c]!.left
  : sel.cols[sel.cols.length - 1]!.right);
/** A finger's block wears its dot on the corner being dragged, the bottom-right at rest. */
function paintCellDot(sel: CellSel, gridTop: number): void {
  if (!sel.touch) return;
  // in the log's block rather than its grid, so the log's clip never cuts it at the table's edge
  const block = sel.grid.closest(".rotation-block") ?? sel.grid;
  const dot = cellSelDot ?? (cellSelDot = makeDot(block, grabCellDot));
  const [r, c] = sel.dot ?? [sel.r1 + 1, sel.c1 + 1];
  const g = rect(sel.grid), b = rect(block);
  dot.style.left = `${g.left - b.left + edgeLeft(sel, c)}px`;
  dot.style.top = `${g.top - b.top + edgeTop(sel, r, gridTop)}px`;
}
/** The edges nearest page point `x`/`y`, walked from the last row reached as `trackBlock` walks. */
function edgeAt(sel: CellSel, x: number, y: number): [number, number] {
  const g = rect(sel.grid);
  const at = y - g.top, n = sel.rows.length;
  let r = Math.min(Math.max(sel.fr, 0), n);
  while (r < n && edgeTop(sel, r + 1, g.top) <= at) r++;
  while (r > 0 && edgeTop(sel, r, g.top) > at) r--;
  if (r < n && edgeTop(sel, r + 1, g.top) - at < at - edgeTop(sel, r, g.top)) r++;
  sel.fr = Math.min(r, n - 1);
  let c = 0;
  for (let k = 1; k <= sel.cols.length; k++)
    if (Math.abs(edgeLeft(sel, k) - (x - g.left)) < Math.abs(edgeLeft(sel, c) - (x - g.left))) c = k;
  return [r, c];
}
/** The dot pressed: the block's far corner follows the finger. */
function grabCellDot(e: PointerEvent): void {
  const sel = cellSel;
  if (!sel) return;
  dropPanel();
  dropCopyMenu();
  // groups may have opened since: the block's rows are found again by element
  const rows = [...sel.grid.querySelectorAll<HTMLElement>(".r:not(.head)")].filter((r) => r.offsetParent);
  const r0 = rows.indexOf(sel.rows[sel.r0]!), r1 = rows.indexOf(sel.rows[sel.r1]!);
  if (r0 < 0 || r1 < 0) {
    clearBlock();
    return;
  }
  Object.assign(sel, { rows, span: [], r0, r1, fr: r1 });
  grabDot(e, {
    grid: sel.grid,
    corners: () => [[sel.r0, sel.c0], [sel.r1 + 1, sel.c1 + 1]],
    edgeAt: (x, y) => edgeAt(sel, x, y),
    edgePoint: (r, c) => {
      const g = rect(sel.grid);
      return [g.left + edgeLeft(sel, c), g.top + edgeTop(sel, r, g.top)];
    },
    limits: () => [[0, 0], [sel.rows.length, sel.cols.length]],
    aim: (from, to) => {
      sel.dot = to;
      sel.ar = Math.min(from[0], to[0]);
      sel.ac = Math.min(from[1], to[1]);
      aimBlock(sel, Math.max(from[0], to[0]) - 1, Math.max(from[1], to[1]) - 1, rect(sel.grid).top);
      sel.fr = to[0];
    },
    done: () => {
      sel.dot = undefined;
      const gridTop = rect(sel.grid).top;
      paintCellDot(sel, gridTop);
      logButtons(sel);
    },
  });
}
/** The forte bar a block of one cell stands for, if the press picked one out. */
const barOf = (sel: CellSel): HTMLElement | undefined => (sel.bar && sel.r0 === sel.r1 && sel.c0 === sel.c1 &&
  sel.r0 === sel.ar && sel.c0 === sel.ac ? sel.bar : undefined);
/** The block's own cells, a row of them at a time — a picked-out forte bar alone. */
function blockCells(sel: CellSel): HTMLElement[][] {
  const bar = barOf(sel);
  if (bar) return [[bar]];
  const out: HTMLElement[][] = [];
  for (let r = sel.r0; r <= sel.r1; r++) {
    const cells = sel.rows[r]!.children;
    out.push(sel.cols.slice(sel.c0, sel.c1 + 1).map((c) => cells[c.nth] as HTMLElement));
  }
  return out;
}
/**
 * Aim the block at wherever the pointer now is. Called on a move and on a scroll alike: a scroll
 * under a held press slides the rows past a pointer that has not moved at all, which grows the
 * block exactly as reaching further down the table with the pointer would.
 *
 * The row is walked from the one the pointer was over last — rows run down the table in order, and
 * neither a move nor a scroll shifts it by more than a few — rather than measured up front, since
 * the whole table would then have to be laid out before the first move.
 */
function trackBlock(): void {
  const sel = cellSel;
  if (!sel) return;
  const g = rect(sel.grid);
  const y = py - g.top;
  let row = Math.min(Math.max(sel.fr, 0), sel.rows.length - 1);
  while (row < sel.rows.length - 1 && y > rowSpan(sel, row, g.top)[1]) row++;
  while (row > 0 && y < rowSpan(sel, row, g.top)[0]) row--;
  // a loop bar cannot end a block: the pointer over one reads as the row before it going down, after it going up
  if (sel.rows[row]!.classList.contains("loop")) row = Math.min(Math.max(row + (row > sel.ar ? -1 : 1), 0),
    sel.rows.length - 1);
  const x = px - g.left;
  let col = 0;
  while (col < sel.cols.length - 1 && x >= sel.cols[col + 1]!.left) col++;
  aimBlock(sel, row, col, g.top);

  // the panel rides the cell under the pointer; a block with nothing to say is the outline alone
  const html = sel.r0 === sel.r1 ? "" : blockPanel(sel);
  if (!html) {
    dropPanel();
    return;
  }
  drivePanel(sel.rows[row]!.children[sel.cols[col]!.nth]!, html);
}
/** The block is re-aimed a frame at a time. A mouse reports itself far oftener than the screen is
 *  drawn, and each aim reads the table's own layout back, which is the one thing a pointer handler
 *  must not do more than it has to. */
let trackRaf = 0;
function queueTrack(): void {
  if (trackRaf) return;
  trackRaf = requestAnimationFrame(() => {
    trackRaf = 0;
    trackBlock();
  });
}
/** Aim it now, rather than a frame from now — for the last aim of a press, whose frame would land
 *  after everything the release goes on to do. */
function flushTrack(): void {
  if (!trackRaf) return;
  cancelAnimationFrame(trackRaf);
  trackRaf = 0;
  trackBlock();
}
// a scroll under a held press is a reach down the table; the panels' own scroll handler leaves a
// driven panel alone, so the sum rides it out as well
addEventListener("scroll", () => {
  if (holding) queueTrack();
}, true);
/** A group's row is the label for its toggle, so a click anywhere along it would open the group:
 *  only its name does, and a click on a figure is left to that cell's panel alone. Capture, and on
 *  the window, so it still stands under `swallowClick`'s own stopPropagation. */
addEventListener("click", (e) => {
  const target = e.target as Element | null;
  if (target?.closest?.(".gridwrap .grid .chain > label.r") && !target.closest(".c.action")) e.preventDefault();
}, true);
/** A group's toggle keeps focus only when Tab walked to it: one a click focused would light its
 *  ring (`.tgl:focus-visible`) on the next key pressed — a Ctrl+C or a screenshot's shortcut. */
let tabbed = false;
addEventListener("keydown", (e) => {
  if (e.key === "Tab") tabbed = true;
}, true);
addEventListener("pointerdown", () => {
  tabbed = false;
}, true);
addEventListener("focusin", (e) => {
  const t = e.target as Element | null;
  if (!tabbed && t instanceof HTMLInputElement && t.matches(".gridwrap .tgl")) t.blur();
}, true);
/** A cell's text as copied: a cut's tag, drawn ahead of the action's name, follows it. */
function copyText(c: HTMLElement): string {
  const tags = [...c.querySelectorAll(":scope > .ctag")];
  const name = [...c.childNodes].filter((n) => !tags.includes(n as Element)).map((n) => n.textContent ?? "").join("")
    .replace(/[▸▾]/g, "").trim();
  // in reading order, left to right: the floats stand reversed
  return [name, ...tags.reverse().map((t) => (t.textContent ?? "").trim())].join(" ");
}
/** Ctrl+C takes a copy of the block, a row to a line and a tab between columns — the figures as the
 *  table sets them, so what lands in a spreadsheet reads the way the log does. The block's column
 *  headings lead it as its first line. */
addEventListener("keydown", (e) => {
  if (!cellSel || e.key !== "c" || !(e.ctrlKey || e.metaKey) || e.altKey) return;
  const loose = getSelection();
  if (loose && !loose.isCollapsed) return;
  e.preventDefault();
  copyLog(cellSel, copyModeNow());
});
/** The block's column headings, as its first line copies them. */
function logHeads(sel: CellSel): HTMLElement[] {
  const head = sel.grid.querySelector<HTMLElement>(":scope > .r.head")!.children;
  return barOf(sel) ? [head[sel.cols[sel.c0]!.nth] as HTMLElement] : sel.cols.slice(sel.c0, sel.c1 + 1)
    .map((c) => head[c.nth] as HTMLElement);
}
/** Copy the log's block as `mode`, its column headings leading. As text the loop bars are left out; as a
 *  picture they stand as the log draws them, the headings laid on top of the block wherever they are scrolled. */
function copyLog(sel: CellSel, mode: CopyMode): void {
  const heads = logHeads(sel);
  copyAs(mode,
    () => [heads.map(copyText), ...blockCells(sel).filter((row) => !row[0]?.parentElement?.classList.contains("loop"))
      .map((row) => row.map(copyText))],
    () => blockCells(sel).flat(), () => heads);
}
/** Hang the copy buttons under the log's block, its sum standing to their left. */
function logButtons(sel: CellSel): void {
  if (!cellSelBox) return;
  const html = sel.r0 === sel.r1 ? "" : blockPanel(sel);
  const corner = sel.rows[sel.r1]!.children[sel.cols[sel.c1]!.nth]!;
  showCopyMenu(cellSelBox, (mode) => copyLog(sel, mode), html ? (menu) => drivePanel(corner, html, menu) : undefined);
}
/** Pick a block of log cells with the table's gestures (cellpick.ts): a click or tap opens the cell's
 *  panel, a hold or drag is a block, whose sum (`blockPanel`) stands once the press lets go. */
export function wireCellSelect(root: HTMLElement): void {
  clearBlock();
  holding = false;
  const grid = root.querySelector<HTMLElement>(".gridwrap .grid");
  if (!grid) return;
  /** When the mouse's press went down: a click or a hold. */
  let pressedAt = 0;
  /** The press went down on the cell whose panel stood: its click only closes it. */
  let closing = false;
  /** ...on the one cell already picked alone: its click puts it down. */
  let again = false;
  /** ...on a group name's right side, from its ▸ or ▾ on: the group opens or closes with nothing picked. */
  let bare = false;

  /** The log's rows and columns as a press finds them (a group may have opened), and its cell among them. */
  const measure = (cell: HTMLElement): CellAt | null => {
    const g = rect(grid);
    const cols = [...grid.querySelectorAll<HTMLElement>(":scope > .r.head > .c[data-col]")]
      .map((h, nth) => {
        const r = rect(h);
        return { key: h.dataset.col!, nth, left: r.left - g.left, right: r.right - g.left };
      })
      .sort((a, b) => a.left - b.left);
    const row = cell.closest<HTMLElement>(".r")!;
    // the heading is never in a block: a copy writes the headings on top itself
    const rows = [...grid.querySelectorAll<HTMLElement>(".r:not(.head)")].filter((r) => r.offsetParent);
    const ar = rows.indexOf(row);
    const ac = cols.findIndex((c) => c.nth === [...row.children].indexOf(cell));
    return ar < 0 || ac < 0 ? null : { rows, cols, ar, ac };
  };

  /** Pick the one cell `at` names, putting down any block or singled-out column. */
  const pick = (at: CellAt, touch: boolean, bar?: HTMLElement): void => {
    dropPanel();
    clearTableSel();
    clearColumn();
    clearBlock();
    cellSel = { grid, ...at, span: [], fr: at.ar, r0: at.ar, r1: at.ar, c0: at.ac, c1: at.ac, touch, bar };
    aimBlock(cellSel, at.ar, at.ac, rect(grid).top);
  };

  const end = (): void => {
    flushTrack();
    if (!holding) return;
    holding = false;
    holdPanels(false);
    const sel = cellSel!;
    const one = sel.r0 === sel.r1 && sel.c0 === sel.c1;
    // a quick press that stayed on its cell was a click: it opens the cell's panel
    if (one && performance.now() - pressedAt < HOLD) {
      dropPanel();
      if (closing || again) swallowClick();
      if (again) clearBlock();
      return;
    }
    // a hold or a drag: its click would open a panel over the sum, or the group it set out from
    if (one) dropPanel();
    swallowClick();
    logButtons(sel);
  };

  grid.addEventListener("pointerdown", (e) => {
    const target = e.target as HTMLElement;
    const cell = target.closest<HTMLElement>(".r:not(.head):not(.loop) > .c");
    const caret = cell?.querySelector<HTMLElement>(":scope > .caret:not(.uncaret)");
    // left uncaptured, its click reaches the row's label and opens the group, or the ▾'s and closes it
    bare = e.button === 0 && !holding && (!!target.closest(".uncaret")
      || !!caret && e.clientX / zoom() >= rect(caret).left);
    if (bare) return;
    // a cut's tag box is a panel of its own, not the start of a block: left uncaptured, its click
    // lands on the tag rather than the cell
    // the ▾ is left uncaptured too, so its click reaches its label and closes the group
    if (e.button !== 0 || holding || !cell || target.closest(".ctag, .celldot, .uncaret")) return;
    const at = measure(cell);
    if (!at) return;
    // a forte cell holding two or more bars picks the one under the pointer
    const bar = cell.querySelectorAll(".rbar").length > 1 ? target.closest<HTMLElement>(".rbar:not(.empty)") ??
      undefined : undefined;
    closing = panelOpenOn(cell);
    const was = cellSel;
    again = !!was && was.r0 === was.r1 && was.c0 === was.c1 && was.rows[was.r0] === at.rows[at.ar] &&
      was.cols[was.c0]!.nth === at.cols[at.ac]!.nth && was.bar === bar;
    if (e.pointerType === "touch") {
      const tap = (): void => {
        if (again) {
          dropPanel();
          clearBlock();
          swallowClick(600);
          return;
        }
        pick(at, true, bar);
        // a tap's click comes after the finger lifts, so it is waited for as a long press's is
        if (closing) swallowClick(600);
      };
      watchTouch(e, cell, tap, () => {
        pick(at, true, bar);
        logButtons(cellSel!);
      });
      return;
    }
    e.preventDefault();
    cell.setPointerCapture(e.pointerId);
    holdPanels(true);
    pressScale = zoom();
    px = e.clientX / pressScale;
    py = e.clientY / pressScale;
    pressedAt = performance.now();
    pick(at, false, bar);
    holding = true;
  });

  /** An open group's first row on screen, chain or field alike: a field's hits are scattered, so
   *  its rows are found by mark, and only those not inside a closed group count. */
  const firstRow = (tgl: HTMLInputElement): HTMLElement | undefined => {
    const rows = tgl.id.startsWith("fg")
      ? [...grid.querySelectorAll<HTMLElement>(`[data-fh="${tgl.id.slice(2)}"]`)].map((el) => el.matches(".r") ? el
        : el.querySelector<HTMLElement>(".r"))
      : [...tgl.parentElement!.querySelectorAll<HTMLElement>(":scope > .parts > .r")];
    return rows.find((r): r is HTMLElement => !!r?.offsetParent);
  };

  // every open group's first row on screen carries the ▾ that closes it, over the name cell's right side;
  // opening a group selects that row's name, closing it selects the group's own again
  grid.addEventListener("change", (e) => {
    const tgl = e.target as HTMLInputElement;
    if (!tgl.matches(".tgl")) return;
    grid.querySelectorAll(".uncaret").forEach((u) => u.remove());
    for (const open of grid.querySelectorAll<HTMLInputElement>(".tgl:checked")) {
      firstRow(open)?.querySelector(".c.action, .c.name")
        ?.insertAdjacentHTML("beforeend", `<label class="caret uncaret" for="${open.id}">▾</label>`);
    }
    // the rows moved under any block standing, so it goes rather than sit off its cells
    if (bare) {
      bare = false;
      dropPanel();
      clearBlock();
      return;
    }
    const cell = tgl.checked
      ? grid.querySelector<HTMLElement>(`.uncaret[for="${tgl.id}"]`)?.parentElement ?? null
      : grid.querySelector<HTMLElement>(`label.r[for="${tgl.id}"] > .c.action`);
    const at = cell && measure(cell);
    if (at) pick(at, false);
  });

  // a key toggling a group is never the bare press's
  grid.addEventListener("keydown", () => {
    bare = false;
  });

  grid.addEventListener("pointermove", (e) => {
    if (!holding || e.pointerType === "touch") return;
    px = e.clientX / pressScale;
    py = e.clientY / pressScale;
    queueTrack();
  });

  grid.addEventListener("pointerup", end);
  grid.addEventListener("pointercancel", end);
}
