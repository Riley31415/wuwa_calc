import { rect } from "./dom.js";

const app = document.getElementById("app")!;

export function fitSide(): void {
  const layout = app.querySelector<HTMLElement>(".tclayout");
  const side = app.querySelector<HTMLElement>(".tcside");
  const head = app.querySelector<HTMLElement>(".tgrid .trow.thead");
  const first = head?.firstElementChild, last = head?.lastElementChild;
  const main = app.querySelector<HTMLElement>("main");
  if (!layout || !side || !first || !last || !main) return;
  const readme = side.querySelector<HTMLElement>('.tcopt[data-note="readme"]');
  if (readme) {
    const probe = readme.cloneNode(true) as HTMLElement;
    probe.classList.add("measure");
    probe.style.cssText = "position: absolute; visibility: hidden; flex: none; width: max-content; max-width: none";
    probe.querySelectorAll(".lead").forEach((li) => li.remove());
    readme.after(probe);
    document.documentElement.style.setProperty("--side", `${Math.ceil(rect(probe).width)}px`);
    probe.remove();
  }
  layout.classList.remove("stack");
  main.classList.remove("stack");
  main.style.paddingRight = "";
  main.style.paddingLeft = "";
  side.style.width = "";
  side.style.marginInline = "";
  side.style.height = "";
  // room for the column's own scrollbar, only where it has one
  layout.style.removeProperty("--sidebar");
  if (side.scrollHeight > side.clientHeight) layout.style.setProperty("--sidebar", "var(--sb, 17px)");
  const row = getComputedStyle(layout).flexDirection === "row";
  const button = document.getElementById("siteMenu"), nav = button?.parentElement;
  const box = side.querySelector<HTMLElement>(".tcopt");
  if (row && button && nav && box) {
    const shift = rect(button).right - rect(box).right;
    main.style.paddingRight = `${Math.max(0, parseFloat(getComputedStyle(main).paddingRight) - shift)}px`;
    main.style.paddingLeft = getComputedStyle(nav).paddingLeft;
  }
  // Not scrollWidth, which would include the aside's own width
  const table = parseFloat(getComputedStyle(head!.parentElement!).minWidth) || rect(last).right - rect(first).left;
  const gap = parseFloat(getComputedStyle(layout).columnGap) || 0;
  const beside = layout.clientWidth - table - gap;
  const need = parseFloat(getComputedStyle(main).getPropertyValue("--side")) + side.offsetWidth - side.clientWidth;
  const stacked = !(row && beside >= need);
  if (!stacked) layout.style.setProperty("--tableroom", `${rect(layout).width - gap - need}px`);
  else {
    main.style.paddingRight = "";
    main.style.paddingLeft = "";
    layout.classList.add("stack");
    main.classList.add("stack");
    const cs = getComputedStyle(main);
    const room = main.clientWidth - parseFloat(cs.paddingLeft) - parseFloat(cs.paddingRight);
    layout.style.setProperty("--tableroom", `${room}px`);
    const wide = rect(last).right - rect(first).left;
    side.style.width = `${Math.min(room, wide)}px`;
    side.style.marginInline = wide < room ? "auto" : "0";
  }
  side.style.height = stacked ? "" : `calc(${main.clientHeight}px - var(--navh, 0px))`;
  // Floored: rounded up, rows show through a subpixel gap under the heading
  const label = app.querySelector<HTMLElement>(".tcbody > .summary-label");
  if (label) main.style.setProperty("--headtop", `${Math.floor(label.getBoundingClientRect().height)}px`);
}
