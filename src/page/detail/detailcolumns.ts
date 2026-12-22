import type { Column } from "../report.js";
import { colWidth } from "./detailrows.js";
import { rect, zoom } from "../ui/dom.js";

const COLUMN_ORDER_KEY = "wuwa.logColumns";
const savedOrder = (): string[] => {
  try { return JSON.parse(localStorage.getItem(COLUMN_ORDER_KEY) ?? "[]") as string[]; }
  catch { return []; }
};
function orderedKeys(columns: Column[]): string[] {
  const out = savedOrder().filter((k) => columns.some((c) => c.key === k));
  columns.forEach((c, i) => {
    if (out.includes(c.key)) return;
    const prev = columns.slice(0, i).reverse().find((p) => out.includes(p.key));
    out.splice(prev ? out.indexOf(prev.key) + 1 : 0, 0, c.key);
  });
  return out;
}
export let logColumns: Column[] = [];
let logOrder: string[] = [];
let logStyle: HTMLStyleElement | null = null;
function applyColumnOrder(root: HTMLElement): void {
  const grid = root.querySelector<HTMLElement>(".gridwrap .grid");
  if (!grid || !logColumns.length) return;
  const at = new Map(logOrder.map((k, i) => [k, i]));
  const visual = [...logColumns].sort((a, b) => at.get(a.key)! - at.get(b.key)!);
  grid.style.setProperty("--cols", visual.map(colWidth).join(" "));
  const rules = logColumns.map((c, i) => `.grid .r>.c:nth-child(${i + 1}){order:${at.get(c.key)}}`);
  if (!logStyle) logStyle = document.head.appendChild(document.createElement("style"));
  logStyle.textContent = rules.join("");
}
interface ColumnDrag {
  key: string;
  nth: number;
  order: string[];
  width: Map<string, number>;
  home: number;
  span: number;
  startX: number;
  scale: number;
  at: number;
}
function offsetsOf(order: string[], width: Map<string, number>): Map<string, number> {
  const out = new Map<string, number>();
  let x = 0;
  for (const key of order) { out.set(key, x); x += width.get(key) ?? 0; }
  return out;
}
function columnBox(grid: HTMLElement, left: number, width: number): HTMLElement {
  const box = grid.appendChild(document.createElement("div"));
  box.className = "colbox";
  box.style.left = `${left}px`;
  box.style.width = `${width}px`;
  return box;
}
export let selected: string | null = null;
let selBox: HTMLElement | null = null;
function trackBox(grid: HTMLElement, key: string): { left: number; width: number; } | null {
  const cell = grid.querySelector<HTMLElement>(`:scope > .r.head > .c[data-col="${CSS.escape(key)}"]`);
  if (!cell) return null;
  const g = rect(grid);
  const c = rect(cell);
  return { left: c.left - g.left, width: c.width };
}
export function clearColumn(): void {
  selected = null;
  selBox?.parentElement?.querySelector(":scope > .r.head > .c.colsel")?.classList.remove("colsel");
  selBox?.remove();
  selBox = null;
}
function paintSelection(root: HTMLElement, clearBlock: () => void): void {
  selBox?.remove();
  selBox = null;
  const grid = root.querySelector<HTMLElement>(".gridwrap .grid");
  grid?.querySelectorAll(":scope > .r.head > .c.colsel").forEach((c) => c.classList.remove("colsel"));
  if (!selected) return;
  clearBlock();
  const track = grid && trackBox(grid, selected);
  if (!grid || !track) return;
  selBox = columnBox(grid, track.left, track.width);
  grid.querySelector(`:scope > .r.head > .c[data-col="${CSS.escape(selected)}"]`)?.classList.add("colsel");
}
export function cellBox(grid: HTMLElement): HTMLElement {
  const box = grid.appendChild(document.createElement("div"));
  box.className = "cellbox";
  return box;
}
export function doubled(row: HTMLElement, held: Set<HTMLElement>): boolean {
  return openedOnto(row).some((r) => held.has(r));
}
export function openedOnto(row: HTMLElement): HTMLElement[] {
  const chain = row.parentElement;
  const tgl = chain?.classList.contains("chain")
    ? chain.querySelector<HTMLInputElement>(":scope > .tgl")
    : null;
  if (!tgl?.checked) return [];
  const field = tgl.id.startsWith("fg") ? tgl.id.slice(2) : "";
  const opened = field
    ? chain!.closest(".grid")!.querySelectorAll<HTMLElement>(`.r[data-fh="${field}"], [data-fh="${field}"] .r`)
    : chain!.querySelectorAll<HTMLElement>(":scope > .parts .r");
  return [...opened];
}
// Only the rules' transforms change during a drag: rewriting the sheet, or setting a custom
// property on the grid, restyles every cell each frame
let dragStyle: HTMLStyleElement | null = null;
let liftRule: CSSStyleRule | null = null;
let liftBox: HTMLElement | null = null;
const slideRules = new Map<string, CSSStyleRule>();
// Eased by hand: CSS transitions on this many cells more than doubled the frame time
const slideNow = new Map<string, number>();
const slideTo = new Map<string, number>();
let slideRaf = 0;
function stepSlides(): void {
  slideRaf = 0;
  let moving = false;
  for (const [key, rule] of slideRules) {
    const to = slideTo.get(key) ?? 0;
    const at = slideNow.get(key) ?? 0;
    if (at === to) continue;
    const next = Math.abs(to - at) < 0.5 ? to : at + (to - at) * 0.3;
    slideNow.set(key, next);
    rule.style.transform = `translateX(${next}px)`;
    if (next !== to) moving = true;
  }
  if (moving) slideRaf = requestAnimationFrame(stepSlides);
}
function openDrag(grid: HTMLElement, d: ColumnDrag, clearBlock: () => void): void {
  const nth = (key: string): number => logColumns.findIndex((c) => c.key === key) + 1;
  const others = d.order.filter((k) => k !== d.key);
  const rules = [
    `.grid .r>.c:nth-child(${d.nth}){transform:translateX(0px);transition:none;z-index:6;`
    + "background-color:var(--m-action)}",
    `.grid .r>.c.member:nth-child(${d.nth})`
    + "{background-color:var(--mem-surface)}",
    `.grid .r.head>.c:nth-child(${d.nth}):not(.colsel),.grid .r.totalrow>.c:nth-child(${d.nth})`
    + "{background-color:var(--border)}",
  ];
  const slideAt = rules.length;
  for (const key of others) rules.push(`.grid .r>.c:nth-child(${nth(key)}){transform:translateX(0px)}`);

  if (!dragStyle) dragStyle = document.head.appendChild(document.createElement("style"));
  dragStyle.textContent = rules.join("");
  const sheet = dragStyle.sheet;
  liftRule = (sheet?.cssRules[0] as CSSStyleRule | undefined) ?? null;
  slideRules.clear();
  slideNow.clear();
  slideTo.clear();
  others.forEach((key, i) => {
    const rule = sheet?.cssRules[slideAt + i] as CSSStyleRule | undefined;
    if (rule) slideRules.set(key, rule);
  });

  clearBlock();
  const track = trackBox(grid, d.key);
  liftBox = columnBox(grid, track?.left ?? d.home, track?.width ?? d.width.get(d.key)!);
  liftBox.style.transition = "none";
  grid.querySelector(`:scope > .r.head > .c[data-col="${CSS.escape(d.key)}"]`)?.classList.add("colsel");
  if (selBox && selected === d.key) selBox.style.display = "none";
}
function slideDrag(d: ColumnDrag): void {
  const from = offsetsOf(d.order, d.width);
  const rest = d.order.filter((k) => k !== d.key);
  rest.splice(d.at, 0, d.key);
  const to = offsetsOf(rest, d.width);
  for (const key of slideRules.keys()) slideTo.set(key, to.get(key)! - from.get(key)!);
  if (!slideRaf) slideRaf = requestAnimationFrame(stepSlides);
  if (selBox && selected && selected !== d.key) {
    selBox.style.transform = `translateX(${to.get(selected)! - from.get(selected)!}px)`;
  }
}
function closeDrag(): void {
  if (slideRaf) cancelAnimationFrame(slideRaf);
  slideRaf = 0;
  dragStyle?.remove();
  dragStyle = null;
  liftRule = null;
  liftBox?.remove();
  liftBox = null;
  slideRules.clear();
}
export function wireColumnDrag(root: HTMLElement, columns: Column[], clearBlock: () => void): void {
  logColumns = columns;
  logOrder = orderedKeys(columns);
  closeDrag();
  selected = null;
  selBox = null;
  applyColumnOrder(root);

  const head = root.querySelector<HTMLElement>(".gridwrap .grid > .r.head");
  if (!head) return;
  const cells = [...head.querySelectorAll<HTMLElement>(":scope > .c")];
  cells.forEach((el, i) => { el.dataset.col = columns[i]!.key; });

  let drag: ColumnDrag | null = null;
  let lifted = false;
  let settling = false;
  let moveX = 0;
  let moveRaf = 0;
  const LIFT_AT = 3;

  head.addEventListener("pointerdown", (e) => {
    const cell = (e.target as HTMLElement).closest<HTMLElement>(".c[data-col]");
    if (e.button !== 0 || drag || settling || !cell) return;
    e.preventDefault();
    cell.setPointerCapture(e.pointerId);
    const width = new Map(cells.map((c) => [c.dataset.col!, rect(c).width]));
    const key = cell.dataset.col!;
    const offsets = offsetsOf(logOrder, width);
    const scale = zoom();
    drag = {
      key,
      nth: cells.indexOf(cell) + 1,
      order: logOrder,
      width,
      home: offsets.get(key)!,
      span: [...width.values()].reduce((n, w) => n + w, 0),
      startX: e.clientX / scale,
      scale,
      at: logOrder.indexOf(key),
    };
    lifted = false;
  });

  const aimDrag = (): void => {
    moveRaf = 0;
    if (!drag) return;
    const w = drag.width.get(drag.key)!;
    const dx = Math.min(drag.span - w - drag.home, Math.max(-drag.home, moveX - drag.startX));
    const { width, key } = drag;
    const rest = drag.order.filter((k) => k !== key);
    const edge = drag.home + dx;
    let at = drag.at;
    let slot = rest.slice(0, at).reduce((n, k) => n + width.get(k)!, 0);
    for (; ;) {
      const after = rest[at];
      if (after !== undefined && edge - slot > width.get(after)! / 2) {
        slot += width.get(after)!;
        at++;
        continue;
      }
      const before = rest[at - 1];
      if (before !== undefined && slot - edge > width.get(before)! / 2) {
        slot -= width.get(before)!;
        at--;
        continue;
      }
      break;
    }
    if (at !== drag.at) {
      drag.at = at;
      slideDrag(drag);
    }
    if (liftRule) liftRule.style.transform = `translateX(${dx}px)`;
    if (liftBox) liftBox.style.transform = `translateX(${dx}px)`;
  };

  head.addEventListener("pointermove", (e) => {
    if (!drag) return;
    moveX = e.clientX / drag.scale;
    if (!lifted) {
      if (Math.abs(moveX - drag.startX) < LIFT_AT) return;
      lifted = true;
      document.body.classList.add("coldrag");
      openDrag(head.parentElement as HTMLElement, drag, clearBlock);
    }
    if (!moveRaf) moveRaf = requestAnimationFrame(aimDrag);
  });

  const drop = (): void => {
    if (!drag) return;
    if (moveRaf) {
      cancelAnimationFrame(moveRaf);
      aimDrag();
    }
    const d = drag;
    drag = null;
    document.body.classList.remove("coldrag");
    const next = d.order.filter((k) => k !== d.key);
    next.splice(d.at, 0, d.key);
    logOrder = next;
    const full = savedOrder(), shown = new Set(next);
    let j = 0;
    const merged = full.filter((k) => shown.has(k)).length === next.length ? full.map((k) => (shown.has(k) ? next[j++]!
      : k)) : [...next, ...full.filter((k) => !shown.has(k))];
    try { localStorage.setItem(COLUMN_ORDER_KEY, JSON.stringify(merged)); } catch {}
    const rest = offsetsOf(next, d.width).get(d.key)! - offsetsOf(d.order, d.width).get(d.key)!;
    settling = true;
    if (liftRule) {
      liftRule.style.transition = "transform .16s ease";
      liftRule.style.transform = `translateX(${rest}px)`;
    }
    if (liftBox) {
      liftBox.style.transition = "";
      liftBox.style.transform = `translateX(${rest}px)`;
    }
    setTimeout(() => {
      settling = false;
      closeDrag();
      applyColumnOrder(root);
      paintSelection(root, clearBlock);
    }, 170);
  };

  head.addEventListener("pointerup", () => {
    if (!drag) return;
    if (lifted) { drop(); return; }
    selected = selected === drag.key ? null : drag.key;
    drag = null;
    paintSelection(root, clearBlock);
  });

  head.addEventListener("pointercancel", () => {
    if (lifted) drop();
    else drag = null;
  });
}
