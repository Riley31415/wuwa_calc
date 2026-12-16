/** Block selection and copy on the detail page's small tables, and the copy menu. */
import { watchTouch, HOLD, swallowClick } from "../ui/cellpick.js";
import { rect, COPY_ITEMS, keepCopyMode, copyBlock, copyModeNow } from "../ui/dom.js";
import type { CopyMode } from "../ui/dom.js";
import { lift } from "../ui/layer.js";
import { snapshotCells } from "../ui/snapshot.js";
import { holdPanels } from "../ui/panels.js";

/* ------------------------------------------------------------------- table blocks */
/** A block of Damage Chart's or Distribution's cells: `ar`/`ac` where the press landed, `r0`..`c1`
 *  the corners in order, `copy` what Ctrl+C makes of it. Taking it puts down the log's block, and
 *  the log's takes it. */
interface TableSel {
  table: HTMLElement; cells: HTMLElement[][]; ar: number; ac: number; r0: number; r1: number; c0: number; c1: number;
  box: HTMLElement; copy: (sel: TableSel) => string[][];
}
let tableSel: TableSel | null = null;
export function clearTableSel(): void {
  if (tableSel) dropCopyMenu();
  tableSel?.box.remove();
  tableSel = null;
}
/** Where `cell` sits in the table's rows and columns, or null for anything else. */
function cellAt(cells: HTMLElement[][], cell: Element | null): [number, number] | null {
  for (let r = 0; r < cells.length; r++) {
    const c = cells[r]!.indexOf(cell as HTMLElement);
    if (c >= 0) return [r, c];
  }
  return null;
}
function aimTableSel(r: number, c: number): void {
  const sel = tableSel;
  if (!sel) return;
  sel.r0 = Math.min(sel.ar, r);
  sel.r1 = Math.max(sel.ar, r);
  sel.c0 = Math.min(sel.ac, c);
  sel.c1 = Math.max(sel.ac, c);
  const t = rect(sel.table), a = rect(sel.cells[sel.r0]![sel.c0]!), b = rect(sel.cells[sel.r1]![sel.c1]!);
  Object.assign(sel.box.style, { left: `${a.left - t.left}px`, top: `${a.top - t.top}px`,
    width: `${b.right - a.left}px`, height: `${b.bottom - a.top}px` });
}
/* ------------------------------------------------------------------- copy buttons */
/** The copy buttons under a finished block, any table's (`.teamcopy`, so table.ts's own handler leaves
 *  them be): `copyFor` copies the block they stand under, `placeMenu` hangs them back under it, flush
 *  with its right edge. */
let copyMenu: HTMLElement | null = null;
let copyFor: ((mode: CopyMode) => void) | null = null;
let placeMenu: (() => void) | null = null;
const MENU_GAP = 4;
export function dropCopyMenu(): void {
  copyMenu?.remove();
  copyMenu = null;
  copyFor = null;
  placeMenu = null;
}
/** Hang the buttons under `box`, the block's outline, `head` (the block's sum) over them in the same menu. */
export function showCopyMenu(box: HTMLElement, copy: (mode: CopyMode) => void, head = ""): void {
  dropCopyMenu();
  const menu = document.createElement("div");
  menu.className = "copymenu teamcopy";
  menu.innerHTML = head + COPY_ITEMS;
  lift(menu);
  copyMenu = menu;
  copyFor = copy;
  placeMenu = () => {
    if (!box.isConnected) {
      dropCopyMenu();
      return;
    }
    const b = rect(box), menuTop = b.bottom + MENU_GAP;
    menu.style.left = `${b.right - menu.offsetWidth}px`;
    menu.style.top = `${menuTop}px`;
    // cut off where it rises past what is pinned at the top: the nav, the pinned log tabs, its grid's headings
    const pinned = [document.querySelector(".topnav"), document.querySelector(".logpinned > .logbar.pinned"),
      box.parentElement?.querySelector(":scope > .r.head")];
    const floor = Math.max(0, ...pinned.map((el) => (el ? rect(el).bottom : 0)));
    menu.style.clipPath = floor > menuTop ? `inset(${floor - menuTop}px -40px -40px)` : "";
  };
  placeMenu();
}
document.addEventListener("click", (e) => {
  const mode = (e.target as Element).closest<HTMLElement>(".teamcopy .ctxitem")?.dataset.copy as CopyMode | undefined;
  if (!mode || !copyFor) return;
  keepCopyMode(mode);
  copyFor(mode);
  dropCopyMenu();
});
// a press off the buttons puts them down (the block stays); a scroll carries them with their block
addEventListener("pointerdown", (e) => {
  if (copyMenu && !copyMenu.contains(e.target as Node)) dropCopyMenu();
}, true);
let menuRaf = 0;
addEventListener("scroll", () => {
  if (!placeMenu || menuRaf) return;
  menuRaf = requestAnimationFrame(() => {
    menuRaf = 0;
    placeMenu?.();
  });
}, true);
/** The page's colour under `el`: the first ancestor painting one. */
function backdropOf(el: Element): string {
  for (let at: Element | null = el; at; at = at.parentElement) {
    const bg = getComputedStyle(at).backgroundColor;
    if (bg !== "transparent" && !/^rgba\(.*,\s*0\)$/.test(bg)) return bg;
  }
  return getComputedStyle(document.body).backgroundColor;
}
/** Copy a block as `mode`: its text rows, or a picture of its cells as they stand on the page, `heads` on top. */
export function copyAs(mode: CopyMode, rows: () => string[][], cells: () => HTMLElement[],
    heads: () => HTMLElement[] = () => []): void {
  const shot = cells();
  // a single cell is a figure to paste: Sheets' plain text, whatever the mode
  if (mode !== "image" || shot.length === 1) {
    copyBlock(rows(), shot.length === 1 ? "sheets" : mode);
    return;
  }
  const clip = navigator.clipboard;
  if (!clip || typeof ClipboardItem === "undefined" || !shot.length) return;
  const png = snapshotCells(shot, backdropOf(shot[0]!), heads());
  clip.write([new ClipboardItem({ "image/png": png })]).catch(() => { });
}
/** A table block's own cells, a row at a time. */
const tableCells = (sel: TableSel): HTMLElement[] => sel.cells.slice(sel.r0, sel.r1 + 1)
  .flatMap((row) => row.slice(sel.c0, sel.c1 + 1));
const copyTable = (sel: TableSel, mode: CopyMode): void => copyAs(mode, () => sel.copy(sel), () => tableCells(sel));
/** A press and drag picks a block of the table's cells, a tap one cell on a finger. Damage Chart's
 *  chart row is no cell of the grid. A hold, a drag or a long press hangs the copy buttons under it. */
export function wireBlockSelect(table: HTMLElement | null, copy: (sel: TableSel) => string[][],
    clearBlock: () => void): void {
  clearTableSel();
  if (!table) return;
  const cells = [...table.querySelectorAll<HTMLElement>(":scope > .rtrow:not(.dist)")].map((r) =>
    [...r.children] as HTMLElement[]);
  let moved = false, pressedAt = 0;
  const buttons = (): void => {
    const sel = tableSel;
    if (sel) showCopyMenu(sel.box, (mode) => copyTable(sel, mode));
  };
  const start = (r: number, c: number): void => {
    clearBlock();
    clearTableSel();
    const box = table.appendChild(document.createElement("div"));
    box.className = "cellbox";
    tableSel = { table, cells, ar: r, ac: c, r0: r, r1: r, c0: c, c1: c, box, copy };
    aimTableSel(r, c);
  };
  table.addEventListener("pointerdown", (e) => {
    const at = cellAt(cells, (e.target as Element).closest(".c"));
    if (e.button !== 0 || !at) return;
    if (e.pointerType === "touch") {
      watchTouch(e, cells[at[0]]![at[1]]!, () => start(...at), () => {
        start(...at);
        buttons();
      });
      return;
    }
    e.preventDefault();
    start(...at);
    moved = false;
    pressedAt = performance.now();
    // followed on the window for the press, not captured: a capture reads as leaving the cell and takes its hover panel
    addEventListener("pointermove", move);
    addEventListener("pointerup", end);
    addEventListener("pointercancel", end);
  });
  const move = (e: PointerEvent): void => {
    // the cell under any hover panel still up over it
    const under = document.elementsFromPoint(e.clientX, e.clientY).find((el) => table.contains(el));
    const at = cellAt(cells, under?.closest(".c") ?? null);
    if (!at) return;
    // a press keeps its cell's panel; a drag off the cell takes it down until the release
    if (!moved && tableSel && (at[0] !== tableSel.ar || at[1] !== tableSel.ac)) {
      moved = true;
      holdPanels(true);
    }
    aimTableSel(...at);
  };
  const end = (): void => {
    removeEventListener("pointermove", move);
    removeEventListener("pointerup", end);
    removeEventListener("pointercancel", end);
    if (moved) holdPanels(false);
    // a quick press that stayed on its cell was a click; anything else opens no cell's menu
    if (moved || performance.now() - pressedAt >= HOLD) {
      buttons();
      swallowClick();
    }
  };
}
// a press anywhere off the table (or its copy buttons) puts its block down
addEventListener("pointerdown", (e) => {
  const target = e.target as Element;
  if (tableSel && !tableSel.table.contains(target) && !target.closest?.(".teamcopy")) clearTableSel();
}, true);
/** Distribution's block as text rows: a member's column is two (each slice's name, then its share),
 *  a pie row as many lines as its longest pie, the label and the name on its first. */
export function distCopy(sel: TableSel): string[][] {
  const out: string[][] = [];
  for (let r = sel.r0; r <= sel.r1; r++) {
    const row = sel.cells[r]!.slice(sel.c0, sel.c1 + 1);
    const slices = row.map((c) => (c.dataset.slices ? JSON.parse(c.dataset.slices) as [string, string][] : null));
    const n = Math.max(1, ...slices.map((s) => s?.length ?? 0));
    for (let i = 0; i < n; i++) {
      out.push(row.flatMap((c, k) => {
        const text = i ? "" : (c.textContent ?? "").trim();
        if (sel.c0 + k === 0) return [text];
        const s = slices[k];
        return s ? (s[i] ?? ["", ""]) : [text, ""];
      }));
    }
  }
  return out;
}
addEventListener("keydown", (e) => {
  if (!tableSel || e.key !== "c" || !(e.ctrlKey || e.metaKey) || e.altKey) return;
  const loose = getSelection();
  if (loose && !loose.isCollapsed) return;
  e.preventDefault();
  copyTable(tableSel, copyModeNow());
});
