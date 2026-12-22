import { scopedKey } from "../../solve/solver.js";
import type { Axis, ScopedCompare } from "../../solve/solver.js";
import { fmt } from "../display.js";
import { syncHash } from "../state/hash.js";
import { lift, dismissOn } from "../ui/layer.js";
import { ROW_CAP, prospectiveRows, teamRows, results, setVisibleRows, filters, resonatorFilters, OPTION_FILTER_MAPS, buildFilters, pruneGearFilters, pinnedRows } from "../model.js";
import type { ResonatorFilter } from "../model.js";

export const app = document.getElementById("app")!;
let refresh: () => Promise<void> = async () => { };
let redraw: () => void = () => { };
export const onRefresh = (fn: () => Promise<void>, draw: () => void): void => {
  refresh = fn;
  redraw = draw;
};
export let focusAfterDraw: string | null | undefined;
export const focusAfter = (to: string | null | undefined): void => {
  focusAfterDraw = to;
};
let lastPoint: [number, number] = [0, 0];
addEventListener("pointerdown", (e) => { lastPoint = [e.clientX, e.clientY]; }, true);
addEventListener("keydown", () => {
  const r = (document.activeElement as HTMLElement | null)?.getBoundingClientRect();
  if (r && (r.width || r.height)) lastPoint = [r.left, r.bottom];
}, true);
export function rowCapWarning(total: number | null): void {
  document.querySelector(".rowcap")?.remove();
  if (total === null) return;
  const pop = document.createElement("div");
  pop.className = "ctxmenu rowcap";
  pop.textContent = `That would open ${fmt(total)} rows, which is over the ${fmt(ROW_CAP)} cap.`
    + ` Try using less comparisons, removing a resonator, or hiding resonators.`;
  lift(pop);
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
export function redrawPins(): void {
  const rows = teamRows();
  if (!rows.every((row) => results.has(row.key))) {
    void refresh();
    return;
  }
  setVisibleRows(rows);
  redraw();
}
export function setFilter(map: Map<string, ResonatorFilter>, name: string, mode: ResonatorFilter): void {
  withRowCap(() => {
    const was = map.get(name);
    if (was === mode) map.delete(name); else map.set(name, mode);
    return () => { if (was === undefined) map.delete(name); else map.set(name, was); };
  });
}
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
