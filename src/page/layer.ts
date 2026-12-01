/** What floats over the page (menus, panels, the overlay) in the browser's top layer, in one fixed order. */

/** Bottom to top, by class (the overlay by id): an element lifted goes under every open one after it here. */
const ORDER = ["ctxmenu", "pickbox", "pop", "teamcopy", "loading", "barpop"];
const rankOf = (el: Element): number => ORDER.findIndex((k) => el.classList.contains(k) || el.id === k);

/** Put `el` on top of the page at its own `left`/`top`, under whatever ranks above it (`ORDER`). */
export function lift(el: HTMLElement): void {
  if (el.parentElement !== document.body) document.body.append(el);
  el.popover = "manual";
  if (el.matches(":popover-open")) el.hidePopover();
  el.showPopover();
  const rank = rankOf(el);
  const over = [...document.querySelectorAll<HTMLElement>(":popover-open")].filter((o) => rankOf(o) > rank);
  for (const o of over.sort((a, b) => rankOf(a) - rankOf(b))) {
    o.hidePopover();
    o.showPopover();
  }
}

/** Listen for what takes a floating element down, from the next tick (the press that opened it would
 *  otherwise close it at once); the function returned stops listening. Captured, so nothing stops them. */
export function dismissOn(listeners: [string, (e: Event) => void][]): () => void {
  let on = false;
  const timer = setTimeout(() => {
    on = true;
    for (const [type, fn] of listeners) addEventListener(type, fn, true);
  });
  return () => {
    clearTimeout(timer);
    if (on) for (const [type, fn] of listeners) removeEventListener(type, fn, true);
  };
}

// the overlay, while it stands over the whole page rather than in a search column (table.ts, roster.ts)
const overlay = document.getElementById("loading");
if (overlay?.parentElement === document.body) lift(overlay);

/** The browser's own scrollbar thickness as `--sb`, which the filter aside always reserves (index.css `.tcside`). */
function syncScrollbar(): void {
  const probe = document.createElement("div");
  probe.style.cssText = "position: absolute; visibility: hidden; width: 100px; overflow: scroll";
  document.body.append(probe);
  document.documentElement.style.setProperty("--sb", `${probe.offsetWidth - probe.clientWidth}px`);
  probe.remove();
}
syncScrollbar();
// zooming fires a resize and may change the thickness
addEventListener("resize", syncScrollbar);
/** <main>'s scrollbar width as `--sbw`, so the corner switches stand off it rather than the window edge (index.css
 *  `.bannertoggle`, `.peebbar`). Only as a frame shows it: a redraw's midway state never reaches a ResizeObserver. */
const gutter = new ResizeObserver(([e]) => {
  const main = e!.target as HTMLElement;
  document.documentElement.style.setProperty("--sbw", `${main.offsetWidth - main.clientWidth}px`);
});
// a redraw may swap in a new <main>
let watched: Element | null = null;
const app = document.getElementById("app");
if (app) new MutationObserver(() => {
  const main = app.querySelector("main");
  if (main === watched) return;
  gutter.disconnect();
  watched = main;
  if (main) gutter.observe(main);
  else document.documentElement.style.setProperty("--sbw", "0px");
}).observe(app, { childList: true });
