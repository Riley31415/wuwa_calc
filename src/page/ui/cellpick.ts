import { dropPanel } from "./panels.js";
import { zoom } from "./dom.js";

export const HOLD = 500;

let touching = false;
let shutting: PointerEvent | null = null;
addEventListener("pointerdown", (e) => {
  touching = e.pointerType === "touch";
  const open = document.querySelector(".ctxmenu, body > .pop");
  shutting = touching && open && !open.contains(e.target as Node) ? e : null;
}, true);
addEventListener("contextmenu", (e) => {
  if (!touching) return;
  e.preventDefault();
  e.stopImmediatePropagation();
}, true);

export function swallowClick(wait = 0): void {
  const swallow = (e: Event): void => {
    e.preventDefault();
    e.stopPropagation();
  };
  addEventListener("click", swallow, { capture: true, once: true });
  setTimeout(() => removeEventListener("click", swallow, true), wait);
}

let watch: {
  event: PointerEvent; x: number; y: number; w: number; h: number;
  tap: () => void; long: () => void;
  timer: ReturnType<typeof setTimeout>;
  fired: boolean; scrolled: boolean;
} | null = null;

export function watchTouch(e: PointerEvent, cell: Element | null, tap: () => void, long: () => void = () => {}): void {
  if (watch?.event === e || shutting === e) return;
  if (watch) clearTimeout(watch.timer);
  const r = cell?.getBoundingClientRect();
  const w = {
    event: e, x: e.clientX, y: e.clientY, w: r?.width ?? 0, h: r?.height ?? 0, tap, long, fired: false, scrolled: false,
    timer: setTimeout(() => {
      if (watch !== w) return;
      w.fired = true;
      if (cell) w.long();
    }, HOLD),
  };
  watch = w;
}
export function touchScrolled(): void {
  if (watch) watch.scrolled = true;
}
// Scrolling cancels the pointer, but touch events still report the finger
addEventListener("pointercancel", (e) => {
  if (e.pointerType === "touch") touchScrolled();
}, true);
addEventListener("touchmove", (e) => {
  const t = e.touches[0];
  if (!watch || watch.fired || !t) return;
  if (Math.abs(t.clientX - watch.x) <= watch.w && Math.abs(t.clientY - watch.y) <= watch.h) return;
  clearTimeout(watch.timer);
  watch = null;
}, { passive: true, capture: true });
addEventListener("touchend", () => {
  if (shutting) {
    shutting = null;
    dropPanel();
    swallowClick(600);
    return;
  }
  const w = watch;
  if (!w) return;
  watch = null;
  clearTimeout(w.timer);
  if (w.fired) swallowClick(600);
  else if (!w.scrolled) w.tap();
}, true);

function scrollerOf(el: Element, axis: "x" | "y"): Element {
  for (let at: Element | null = el.parentElement; at; at = at.parentElement) {
    const s = getComputedStyle(at);
    const flow = axis === "x" ? s.overflowX : s.overflowY;
    const room = axis === "x" ? at.scrollWidth > at.clientWidth : at.scrollHeight > at.clientHeight;
    if (room && (flow === "auto" || flow === "scroll")) return at;
  }
  return document.scrollingElement ?? document.documentElement;
}

export interface DotGrid {
  grid: Element;
  corners(): [[number, number], [number, number]];
  edgeAt(x: number, y: number): [number, number];
  edgePoint(r: number, c: number): [number, number];
  limits(): [[number, number], [number, number]];
  aim(from: [number, number], to: [number, number]): void;
  done(): void;
}

const EDGE = 48, STEP = 18;

export function grabDot(e: PointerEvent, host: DotGrid): void {
  e.preventDefault();
  e.stopPropagation();
  (e.target as Element).setPointerCapture?.(e.pointerId);
  const [from] = host.corners();
  let cx = e.clientX, cy = e.clientY;
  let to = host.corners()[1];
  const sx = scrollerOf(host.grid, "x"), sy = scrollerOf(host.grid, "y");
  const [[rFirst, cFirst], [rLast, cLast]] = host.limits();
  const [ax, ay] = host.edgePoint(from[0], from[1]);
  const past = (edge: number, after: boolean, first: number, last: number): number =>
    (after ? (edge < last ? edge + 1 : edge - 1) : (edge > first ? edge - 1 : edge + 1));
  const aim = (): void => {
    const z = zoom(), x = cx / z, y = cy / z;
    const at = host.edgeAt(x, y);
    if (at[0] === from[0]) at[0] = past(from[0], y >= ay, rFirst, rLast);
    if (at[1] === from[1]) at[1] = past(from[1], x >= ax, cFirst, cLast);
    if (at[0] === to[0] && at[1] === to[1]) return;
    to = at;
    host.aim(from, to);
  };
  let raf = 0;
  const roll = (): void => {
    raf = 0;
    const speed = (near: number): number => (near < EDGE ? Math.ceil(STEP * (1 - Math.max(0, near) / EDGE)) : 0);
    const dx = speed(innerWidth - cx) - speed(cx), dy = speed(innerHeight - cy) - speed(cy);
    if (!dx && !dy) return;
    sx.scrollLeft += dx;
    sy.scrollTop += dy;
    aim();
    raf = requestAnimationFrame(roll);
  };
  const move = (m: PointerEvent): void => {
    if (m.pointerId !== e.pointerId) return;
    [cx, cy] = [m.clientX, m.clientY];
    aim();
    if (!raf) raf = requestAnimationFrame(roll);
  };
  const up = (u: PointerEvent): void => {
    if (u.pointerId !== e.pointerId) return;
    removeEventListener("pointermove", move);
    removeEventListener("pointerup", up);
    removeEventListener("pointercancel", up);
    if (raf) cancelAnimationFrame(raf);
    swallowClick(600);
    host.done();
  };
  addEventListener("pointermove", move);
  addEventListener("pointerup", up);
  addEventListener("pointercancel", up);
}

export function makeDot(parent: Element, grab: (e: PointerEvent) => void): HTMLElement {
  const dot = parent.appendChild(document.createElement("div"));
  dot.className = "celldot";
  dot.addEventListener("pointerdown", grab);
  return dot;
}
