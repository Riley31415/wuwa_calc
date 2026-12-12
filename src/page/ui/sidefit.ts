/** Where the aside stands on every page that has one: beside the table, or stacked above it. */
import { rect } from "./dom.js";

const app = document.getElementById("app")!;

/** Beside the table the aside must not set the page's height: its own height is taken back off
 *  as a negative bottom margin, so the table alone decides. */
const sideFit = new ResizeObserver((entries) => {
  for (const e of entries) {
    const el = e.target as HTMLElement;
    el.style.marginBottom = el.closest(".tclayout")?.classList.contains("stack") ? "" : `-${el.offsetHeight}px`;
  }
});

/** Beside the table while it leaves one column of boxes (`--side`) plus its scrollbar, else stacked
 *  above it. Measured, since the table's width depends on which columns are open. */
export function fitSide(): void {
  const layout = app.querySelector<HTMLElement>(".tclayout");
  const side = app.querySelector<HTMLElement>(".tcside");
  const head = app.querySelector<HTMLElement>(".tgrid .trow.thead");
  const first = head?.firstElementChild, last = head?.lastElementChild;
  const main = app.querySelector<HTMLElement>("main");
  if (!layout || !side || !first || !last || !main) return;
  // the column's width (`--side`): the README's longest line unwrapped, off a hidden copy of its box (open or shut)
  const readme = side.querySelector<HTMLElement>('.tcopt[data-note="readme"]');
  if (readme) {
    const probe = readme.cloneNode(true) as HTMLElement;
    probe.classList.add("measure");
    // inline, so no stacked or phone rule (a `max-width: 100%`) caps it at the column's width as it stands
    probe.style.cssText = "position: absolute; visibility: hidden; flex: none; width: max-content; max-width: none";
    probe.querySelector(".tcopt-desc")?.removeAttribute("hidden");
    // a page's own lines at the top wrap to the default README's width rather than set it
    probe.querySelectorAll(".lead").forEach((li) => li.remove());
    side.append(probe);
    document.documentElement.style.setProperty("--side", `${Math.ceil(rect(probe).width)}px`);
    probe.remove();
  }
  layout.classList.remove("stack");
  main.classList.remove("stack");
  main.style.paddingRight = "";
  main.style.paddingLeft = "";
  side.style.width = "";
  side.style.marginInline = "";
  const row = getComputedStyle(layout).flexDirection === "row";
  // beside the table the boxes' right edge lines up with the icon switch's in the nav (index.css `.topnav`), and
  // the table may reach as near the left edge
  const nav = document.querySelector<HTMLElement>(".topnav"), box = side.querySelector<HTMLElement>(".tcopt");
  if (row && nav && box) {
    // off the nav's own padding rather than the switch's box, whose `--sbw` margin is the last frame's (layer.ts)
    const edge = parseFloat(getComputedStyle(nav).paddingRight), gutter = main.offsetWidth - main.clientWidth;
    const shift = document.documentElement.clientWidth - edge - gutter - rect(box).right;
    main.style.paddingRight = `${Math.max(0, parseFloat(getComputedStyle(main).paddingRight) - shift)}px`;
    main.style.paddingLeft = `${edge}px`;
  }
  // off the header's outer cells, not `scrollWidth`, which would chase the aside's own width; a table that may
  // shrink (a `min-width` on its grid, the Tier List's) is held to the narrowest it may get beside the aside
  const table = parseFloat(getComputedStyle(head!.parentElement!).minWidth) || rect(last).right - rect(first).left;
  // the table's gap from the aside: the centring band's own (`.tclayout::before`) comes off its width
  const gap = parseFloat(getComputedStyle(layout).columnGap) || 0;
  const beside = layout.clientWidth - table - gap;
  // the browser's own scrollbar, always reserved (`scrollbar-gutter` in index.css)
  const need = parseFloat(getComputedStyle(main).getPropertyValue("--side")) + side.offsetWidth - side.clientWidth;
  const stacked = !(row && beside >= need);
  // the width the table has to itself, beside the aside or under it (`--tableroom`, the Tier List's columns snap to it)
  if (!stacked) layout.style.setProperty("--tableroom", `${rect(layout).width - gap - need}px`);
  else {
    main.style.paddingRight = "";
    main.style.paddingLeft = "";
    layout.classList.add("stack");
    main.classList.add("stack");
    const cs = getComputedStyle(main);
    const room = main.clientWidth - parseFloat(cs.paddingLeft) - parseFloat(cs.paddingRight);
    layout.style.setProperty("--tableroom", `${room}px`);
    // above the table the aside is only as wide as the table it stands over, and the two centre
    // together, so the README and the search bar keep the table's own edges. A table wider than
    // the scrollport has no slack to centre in: the aside spans the scrollport and stays hard
    // left, which is what its sideways-sticky needs (the stacked rules in index.css). Measured again: a table
    // that may shrink takes its own width back once the aside is off its side.
    const wide = rect(last).right - rect(first).left;
    side.style.width = `${Math.min(room, wide)}px`;
    side.style.marginInline = wide < room ? "auto" : "0";
  }
  // short of the top strip's room (`--navh`), which <main> runs up under
  side.style.maxHeight = stacked ? "" : `calc(${main.clientHeight}px - var(--navh, 0px))`;
  side.style.marginBottom = stacked ? "" : `-${side.offsetHeight}px`;
  // the count heading pins to the top of <main> and the column headings pin under it, so they need
  // its height: the hint beside the count wraps on a narrow window, which no CSS rule can know.
  // Floored, not offsetHeight's rounding: rounded up, the subpixel gap under the heading shows rows through it
  const label = app.querySelector<HTMLElement>(".tcbody > .summary-label");
  if (label) main.style.setProperty("--headtop", `${Math.floor(label.getBoundingClientRect().height)}px`);
  sideFit.disconnect();
  sideFit.observe(side);
}
