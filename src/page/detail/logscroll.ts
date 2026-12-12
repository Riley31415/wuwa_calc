/** The action log's own sideways scroll: the log is clipped to the page's width and slid under a scrollbar of its
 *  own, so the rest of the page holds still. <main> stays the only vertical scroller, which the headings pin to,
 *  and the headings' pin is ended on the total row (`--tail`). */
import { touchScrolled } from "../ui/cellpick.js";

/** Where the log was slid to, kept across redraws (a tab, a column shown) as <main>'s own place is. */
let kept = 0;
let sizes: ResizeObserver | null = null;

export function wireLogScroll(root: HTMLElement): void {
  sizes?.disconnect();
  sizes = null;
  const block = root.querySelector<HTMLElement>(".rotation-block");
  const wrap = block?.querySelector<HTMLElement>(":scope > .gridwrap");
  const bar = block?.querySelector<HTMLElement>(":scope > .logscroll");
  if (!block || !wrap || !bar) return;
  const room = bar.firstElementChild as HTMLElement;

  // a transform, not a scroll box: a box scrolling either way would take the headings' pin from <main>
  const slide = (): void => {
    kept = bar.scrollLeft;
    wrap.style.transform = kept ? `translateX(${-kept}px)` : "";
  };
  bar.addEventListener("scroll", slide, { passive: true });
  const total = wrap.querySelector<HTMLElement>(".grid > .r.totalrow");
  const fit = (): void => {
    // the headings' pin ends on the total row's top (index.css `--tail`)
    if (total) wrap.style.setProperty("--tail", `${total.offsetHeight}px`);
    room.style.width = `${wrap.offsetWidth}px`;
    bar.hidden = wrap.offsetWidth <= block.clientWidth;
    // no room of its own at the log's end, so the page's run-out still ends with the log just gone (index.css)
    bar.style.marginBottom = bar.hidden ? "" : `${-bar.offsetHeight}px`;
    bar.scrollLeft = bar.hidden ? 0 : kept;
    slide();
  };
  sizes = new ResizeObserver(fit);
  sizes.observe(block);
  sizes.observe(wrap);

  // a sideways wheel or trackpad over the log moves it; an upright one scrolls the page as ever
  wrap.addEventListener("wheel", (e) => {
    const dx = e.deltaX || (e.shiftKey ? e.deltaY : 0);
    if (bar.hidden || !dx || Math.abs(dx) < Math.abs(e.deltaY) && !e.shiftKey) return;
    e.preventDefault();
    bar.scrollLeft += e.deltaMode === WheelEvent.DOM_DELTA_LINE ? dx * 40 : dx;
  }, { passive: false });

  // a finger: upright is the page's own scroll (`touch-action: pan-y`), sideways slides the log, and a press
  // that slid is no tap
  let finger: { id: number; x: number; from: number; moved: boolean; } | null = null;
  wrap.addEventListener("pointerdown", (e) => {
    if (e.pointerType !== "touch" || bar.hidden) return;
    finger = { id: e.pointerId, x: e.clientX, from: bar.scrollLeft, moved: false };
  });
  wrap.addEventListener("pointermove", (e) => {
    if (finger?.id !== e.pointerId) return;
    const dx = e.clientX - finger.x;
    if (!finger.moved && Math.abs(dx) < 6) return;
    if (!finger.moved) touchScrolled();
    finger.moved = true;
    bar.scrollLeft = finger.from - dx;
  });
  const lift = (e: PointerEvent): void => {
    if (finger?.id === e.pointerId) finger = null;
  };
  wrap.addEventListener("pointerup", lift);
  wrap.addEventListener("pointercancel", lift);
}
