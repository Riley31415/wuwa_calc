/** What a table gesture changes: filters, compares, pins and scoped options, each capped by the row limit. */
import { scopedKey } from "../../solve/solver.js";
import type { Axis, ScopedCompare } from "../../solve/solver.js";
import { fmt } from "../display.js";
import { syncHash } from "../state/hash.js";
import { lift, dismissOn } from "../ui/layer.js";
import { ROW_CAP, prospectiveRows, teamRows, results, setVisibleRows, filters, resonatorFilters, OPTION_FILTER_MAPS, buildFilters, pruneGearFilters, pinnedRows } from "../model.js";
import type { ResonatorFilter } from "../model.js";

export const app = document.getElementById("app")!;
/** Set by index.ts: the re-expand-and-redraw every committed filter change ends in, and the redraw in place. */
let refresh: () => Promise<void> = async () => { };
let redraw: () => void = () => { };
export const onRefresh = (fn: () => Promise<void>, draw: () => void): void => {
  refresh = fn;
  redraw = draw;
};
/** Where to put the focus once the next redraw is done (`renderComparison`): a bubble by its own
 *  `chipSig`, null for the search bar, undefined to leave the focus wherever it already is. Only
 *  the bar's own flows book one — a checkbox toggled or a filter set from a table menu redraws
 *  without the caret jumping into the bar behind it. */
export let focusAfterDraw: string | null | undefined;
export const focusAfter = (to: string | null | undefined): void => {
  focusAfterDraw = to;
};
/* --------------------------------------------------------------------------- filter changes */
/** Where the reader's last input landed, which is where a refusal has to answer them — the pointer
 *  for a click, the near corner of whatever is focused for a key. Captured, so it is read before
 *  the handler that goes on to make the change. */
let lastPoint: [number, number] = [0, 0];
addEventListener("pointerdown", (e) => { lastPoint = [e.clientX, e.clientY]; }, true);
addEventListener("keydown", () => {
  const r = (document.activeElement as HTMLElement | null)?.getBoundingClientRect();
  if (r && (r.width || r.height)) lastPoint = [r.left, r.bottom];
}, true);
/** The refusal a change over `ROW_CAP` gets, popped where the reader asked for it rather than in
 *  the filter bar they may not be looking at. Takes itself down on the next click, key or scroll,
 *  the way a menu does. */
export function rowCapWarning(total: number | null): void {
  document.querySelector(".rowcap")?.remove();
  if (total === null) return;
  const pop = document.createElement("div");
  pop.className = "ctxmenu rowcap";
  pop.textContent = `That would open ${fmt(total)} rows, which is over the ${fmt(ROW_CAP)} cap.`
    + ` Try using less comparisons, removing a resonator, or hiding resonators.`;
  lift(pop);
  // kept whole inside the viewport, wherever the reader's last input landed
  const [x, y] = lastPoint;
  const r = pop.getBoundingClientRect();
  pop.style.left = `${Math.max(6, Math.min(x, innerWidth - r.width - 6))}px`;
  pop.style.top = `${Math.max(6, Math.min(y, innerHeight - r.height - 6))}px`;
  const close = (): void => {
    pop.remove();
    stop();
  };
  const stop = dismissOn([["click", close], ["keydown", close], ["scroll", close]]);
}
/** Commit one filter change or refuse it: `change` mutates the state and returns its undo, which
 *  runs when the prospective row count would cross `ROW_CAP`. Every way to change a filter goes
 *  through here — clearing a filter can widen the table as much as setting one narrowed it.
 *  `apply` is what a committed change ends in: the full solve-and-run pass by default. */
export function withRowCap(change: () => () => void, apply: () => void = () => void refresh()): void {
  const undo = change();
  const total = prospectiveRows();
  if (total > ROW_CAP) {
    undo();
    rowCapWarning(total);
    focusAfterDraw = undefined;
    return;
  }
  rowCapWarning(null);
  syncHash();
  apply();
}
/** A pin change solves and runs nothing: a pinned row is already on screen and an unpinned one only
 *  leaves, so the table redraws in place with no overlay — the full pass only for a row never run. */
export function redrawPins(): void {
  const rows = teamRows();
  if (!rows.every((row) => results.has(row.key))) {
    void refresh();
    return;
  }
  setVisibleRows(rows);
  redraw();
}
/** Toggle one filter: same mode clears it, a different mode switches it. */
export function setFilter(map: Map<string, ResonatorFilter>, name: string, mode: ResonatorFilter): void {
  withRowCap(() => {
    const was = map.get(name);
    if (was === mode) map.delete(name); else map.set(name, mode);
    return () => { if (was === undefined) map.delete(name); else map.set(name, was); };
  });
}
/** Toggle a resonator's compare on an axis; turning one off drops gear filters only it could have
 *  set. Closing the Weapon column closes a refines compare with it. */
export function setCompare(name: string, axis: Axis): void {
  withRowCap(() => {
    const on = !filters[axis].includes(name);
    const paired: Axis[] = axis === "refines" && on ? ["weapons"]
      : axis === "weapons" && !on ? ["refines"] : [];
    const before = new Map<Axis, string[]>();
    for (const a of [axis, ...paired]) {
      before.set(a, [...filters[a]]);
      const at = filters[a].indexOf(name);
      if (on && at < 0) filters[a].push(name);
      if (!on && at >= 0) filters[a].splice(at, 1);
    }
    const maps = [resonatorFilters, ...Object.values(OPTION_FILTER_MAPS)] as Map<string, ResonatorFilter>[];
    const kept = maps.map((map) => [...map]);
    // either way: closing a compare strands the picks only it offered
    pruneGearFilters();
    return () => {
      for (const [a, list] of before) filters[a] = list;
      maps.forEach((map, i) => {
        map.clear();
        for (const [n, mode] of kept[i]!) map.set(n, mode);
      });
    };
  });
}
/** Pin or unpin one exact row: a pinned row is listed whatever the other filters say. */
export function togglePin(key: string): void {
  withRowCap(() => {
    const was = pinnedRows.has(key);
    if (was) pinnedRows.delete(key);
    else pinnedRows.add(key);
    return () => {
      if (was) pinnedRows.add(key);
      else pinnedRows.delete(key);
    };
  }, redrawPins);
}
export function setScoped(s: ScopedCompare): void {
  withRowCap(() => {
    const key = scopedKey(s);
    const at = filters.scoped.findIndex((x) => scopedKey(x) === key);
    if (at >= 0) filters.scoped.splice(at, 1); else filters.scoped.push(s);
    return () => {
      if (at >= 0) filters.scoped.splice(at, 0, s); else filters.scoped.pop();
    };
  });
}
/** Set the cost chip on `s`'s build (a `rankShow`) to `mode`: shown beside the cost's own build, hidden, or none. */
export function setBuild(s: ScopedCompare, mode: ResonatorFilter | null): void {
  withRowCap(() => {
    const key = scopedKey(s), scoped = [...filters.scoped], hidden = buildFilters.get(key);
    filters.scoped = filters.scoped.filter((x) => scopedKey(x) !== key);
    buildFilters.delete(key);
    if (mode === "include") filters.scoped.push(s);
    if (mode === "exclude") buildFilters.set(key, mode);
    return () => {
      filters.scoped = scoped;
      if (hidden) buildFilters.set(key, hidden);
      else buildFilters.delete(key);
    };
  });
}
