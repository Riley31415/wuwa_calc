export function tabButtons(attr: string, tabs: readonly (readonly [string, string])[], on: string,
    panes = false): string {
  return knobFor(tabs.length, tabs.findIndex(([key]) => key === on))
    + tabs.map(([key, label]) => `<button type="button" role="tab" `
    + `class="rtab${key === on ? " on" : ""}" data-${attr}="${key}" aria-selected="${key === on}" `
    + `tabindex="${key === on ? 0 : -1}"${panes ? ` id="${attr}-${key}" aria-controls="pane-${key}"` : ""}>`
    + `${label}</button>`).join("");
}

export const knobFor = (n: number, i: number): string => `<span class="knob" style="--n: ${n}; --i: ${i}"></span>`;

export function selectTab(tab: HTMLElement): void {
  const list = tab.closest('[role="tablist"]');
  const tabs = [...list?.querySelectorAll<HTMLElement>('[role="tab"]') ?? []];
  for (const t of tabs) {
    t.classList.toggle("on", t === tab);
    t.setAttribute("aria-selected", String(t === tab));
    t.tabIndex = t === tab ? 0 : -1;
  }
  list?.querySelector<HTMLElement>(":scope > .knob")?.style.setProperty("--i", String(tabs.indexOf(tab)));
  if (list) noteKnob(list, false);
}

const lastOn = new Map<string, number>();
function noteKnob(list: Element, slide: boolean): void {
  const buttons = [...list.children].filter((c): c is HTMLElement => c.tagName === "BUTTON");
  const on = buttons.findIndex((b) => b.classList.contains("on"));
  const key = `${Object.keys(buttons[0]?.dataset ?? {})[0]}${list.closest(".pinned") ? " pinned" : ""}`;
  const was = lastOn.get(key);
  lastOn.set(key, on);
  const knob = list.querySelector<HTMLElement>(":scope > .knob");
  if (!slide || was === undefined || was === on || on < 0 || !knob) return;
  knob.animate([{ transform: `translateX(${was * 100}%)` }, { transform: `translateX(${on * 100}%)` }],
    { duration: 180, easing: "ease-out" });
}
addEventListener("click", (e) => {
  const on = (e.target as Element | null)?.closest?.(".rtabs > button.on, div.seg > button.on");
  const parts = on?.parentElement?.querySelectorAll<HTMLElement>(":scope > button");
  if (parts?.length !== 2) return;
  e.stopImmediatePropagation();
  const other = parts[0] === on ? parts[1]! : parts[0]!;
  other.dispatchEvent(new MouseEvent("click", { bubbles: true, cancelable: true, detail: e.detail }));
}, true);
new MutationObserver((records) => {
  for (const r of records) {
    for (const n of r.addedNodes) {
      if (!(n instanceof Element)) continue;
      const sel = ".rtabs, div.seg";
      const lists = n.matches(sel) ? [n] : n.firstElementChild ? n.querySelectorAll(sel) : [];
      for (const l of lists) {
        noteKnob(l, true);
        keepHover(l);
      }
    }
  }
}).observe(document.documentElement, { childList: true, subtree: true });

let px = -1, py = -1;
for (const type of ["pointermove", "pointerdown"]) {
  addEventListener(type, (e) => {
    px = (e as PointerEvent).clientX;
    py = (e as PointerEvent).clientY;
  }, { passive: true });
}
// `:hover` reaches a new element some frames late, so a switch redrawn under the pointer would
// flash: `.hover` lights it until then
function keepHover(list: Element): void {
  const parts = [list, ...list.children] as HTMLElement[];
  for (const el of parts) el.style.transition = "none";
  const at = document.elementFromPoint(px, py);
  for (const el of at && list.contains(at) ? [list, at.closest("button")] : []) {
    if (!el || !list.contains(el)) continue;
    el.classList.add("hover");
    el.addEventListener("pointerleave", () => el.classList.remove("hover"), { once: true });
  }
  for (const el of parts) void getComputedStyle(el).color;
  for (const el of parts) el.style.transition = "";
}

addEventListener("keydown", (e) => {
  const tab = (e.target as Element | null)?.closest?.<HTMLElement>('[role="tab"]');
  const all = [...tab?.closest('[role="tablist"]')?.querySelectorAll<HTMLElement>('[role="tab"]') ?? []];
  const i = tab ? all.indexOf(tab) : -1;
  if (i < 0) return;
  const to = ({ ArrowRight: i + 1, ArrowLeft: i - 1 + all.length, Home: 0, End: all.length - 1 } as
    Record<string, number | undefined>)[e.key];
  if (to === undefined) return;
  e.preventDefault();
  all[to % all.length]!.focus();
});
