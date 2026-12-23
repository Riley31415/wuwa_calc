const ORDER = ["ctxmenu", "pop", "teamcopy", "loading", "barpop"];
const rankOf = (el: Element): number => ORDER.findIndex((k) => el.classList.contains(k) || el.id === k);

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

// Listens from the next tick, or the press that opened the element would close it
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

const overlay = document.getElementById("loading");
if (overlay?.parentElement === document.body) lift(overlay);

function syncScrollbar(): void {
  const probe = document.createElement("div");
  probe.style.cssText = "position: absolute; visibility: hidden; width: 100px; overflow: scroll";
  document.body.append(probe);
  document.documentElement.style.setProperty("--sb", `${probe.offsetWidth - probe.clientWidth}px`);
  probe.remove();
}
syncScrollbar();
addEventListener("resize", syncScrollbar);
const gutter = new ResizeObserver(([e]) => {
  const main = e!.target as HTMLElement;
  document.documentElement.style.setProperty("--sbw", `${main.offsetWidth - main.clientWidth}px`);
});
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
