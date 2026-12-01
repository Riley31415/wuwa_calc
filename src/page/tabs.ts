/** Tab lists: buttons marked as tabs, the chosen one the only stop in the Tab order, arrows between them. */

/** A tab list's buttons, `data-<attr>="<key>"` each; with `panes` each is `<attr>-<key>` and names its pane
 *  (`pane-<key>`). Ids only there: the log's lists are drawn twice (detail.ts's pinned copy). */
export function tabButtons(attr: string, tabs: readonly (readonly [string, string])[], on: string,
    panes = false): string {
  return tabs.map(([key, label]) => `<button type="button" role="tab" class="rtab${key === on ? " on" : ""}" `
    + `data-${attr}="${key}" aria-selected="${key === on}" tabindex="${key === on ? 0 : -1}"`
    + `${panes ? ` id="${attr}-${key}" aria-controls="pane-${key}"` : ""}>${label}</button>`).join("");
}

/** Mark `tab` chosen in its list, in place. */
export function selectTab(tab: HTMLElement): void {
  for (const t of tab.closest('[role="tablist"]')?.querySelectorAll<HTMLElement>('[role="tab"]') ?? []) {
    t.classList.toggle("on", t === tab);
    t.setAttribute("aria-selected", String(t === tab));
    t.tabIndex = t === tab ? 0 : -1;
  }
}

// arrows, Home and End move focus along a list; Enter or Space (the button's own click) chooses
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
