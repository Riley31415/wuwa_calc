/** Block selection on the comparison table: picking, tracking and copying a block of cells. */
import { setBaseline, rowHeight, tableView, lineHeight, baselineTeam } from "./tableview.js";
import { teamMode } from "../ui/options.js";
import { makeDot, grabDot, watchTouch, HOLD, swallowClick } from "../ui/cellpick.js";
import { rect, COPY_ITEMS, zoom, copyBlock, copyModeNow, keepCopyMode } from "../ui/dom.js";
import type { CopyMode } from "../ui/dom.js";
import { dropPanel, holdPanels } from "../ui/panels.js";
import { snapshotCells } from "../ui/snapshot.js";
import { app } from "./tableactions.js";

/* ------------------------------------------------------------------------------ cell block */
/** A block of cells picked out: rows index the sorted table (-1 the heading), columns are tracks.
 *  `touch` gives it the dot (cellpick.ts). */
interface Block { ar: number; ac: number; r0: number; r1: number; c0: number; c1: number; touch: boolean; }
let block: Block | null = null;
let blockBox: HTMLElement | null = null;
let blockDot: HTMLElement | null = null;
/** The edges the dot sits on while it is dragged; null, the block's own bottom-right. */
let dotAt: [number, number] | null = null;
/** A mouse press that picked its cell: when, whether it reached another — a click or a hold — and
 *  whether that cell alone was the block already. */
let blockPress: { at: number; scale: number; moved: boolean; again: boolean; } | null = null;
let blocking = false;
let bx = 0, by = 0;
/** The copy buttons under a finished block (`showCopyMenu`). */
let copyMenu: HTMLElement | null = null;
const rowTopOf = (i: number): number => i * rowHeight + tableView!.extra[i]! * lineHeight;
export function clearBlock(): void {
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
    setBaseline(bottom);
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
  const was = block;
  clearBlock();
  if (e.button !== 0 || !cell || !grid || !tableView?.sorted.length) return;
  const scale = zoom();
  [bx, by] = [e.clientX / scale, e.clientY / scale];
  const [row, col] = blockCellAt(grid, bx, by);
  const again = !!was && was.r0 === was.r1 && was.c0 === was.c1 && was.r0 === row && was.c0 === col;
  blockPress = { at: performance.now(), scale, moved: false, again };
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
  // a quick press that never left its cell was a click: its click goes on, unless the cell was the
  // one picked already — then it shuts the pick and its menu
  if (!press.moved && performance.now() - press.at < HOLD) {
    if (!press.again) return;
    clearBlock();
    document.querySelector(".ctxmenu")?.dispatchEvent(new Event("closemenu"));
    swallowClick();
    return;
  }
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
  // a single cell is a figure to paste: Sheets' plain text, whatever the mode
  if (block.r0 === block.r1 && c0 === c1) mode = "sheets";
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
  copy.querySelectorAll<HTMLElement>(".thead > .c").forEach((c) => {
    c.style.position = "relative";
    c.style.top = "0";
  });
  grid.parentElement!.appendChild(copy);
  const cells = [...copy.querySelectorAll<HTMLElement>(":scope > .trow:not(.tghost)")]
    .flatMap((row) => [...row.children].slice(c0, c1 + 1) as HTMLElement[]);
  const png = snapshotCells(cells, getComputedStyle(grid.parentElement!).backgroundColor).finally(() => copy.remove());
  clip.write([new ClipboardItem({ "image/png": png })]).catch(() => { });
}
/** Ctrl+C copies the block as the copy button pressed last did. */
addEventListener("keydown", (e) => {
  if (e.key === "Escape") clearBlock();
  if (!block || !tableView || e.key !== "c" || !(e.ctrlKey || e.metaKey) || e.altKey || !app.querySelector(".tgrid"))
    return;
  const loose = getSelection();
  if (loose && !loose.isCollapsed) return;
  e.preventDefault();
  copyTableBlock(copyModeNow());
});
document.addEventListener("click", (e) => {
  // the team page's buttons are detail.ts's own (`.teamcopy`)
  const mode = (e.target as Element).closest<HTMLElement>(".copymenu:not(.teamcopy) .ctxitem")?.dataset.copy as CopyMode
    | undefined;
  if (!mode) return;
  keepCopyMode(mode);
  copyTableBlock(mode);
  copyMenu?.remove();
  copyMenu = null;
});
