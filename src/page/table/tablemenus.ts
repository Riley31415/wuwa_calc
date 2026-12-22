import { weaponBase, scopedKey, compares, sequenceLevels } from "../../solve/solver.js";
import type { Axis, ScopedCompare, Member } from "../../solve/solver.js";
import type { TeamRun } from "../../solve/teamrun.js";
import type { Weapon } from "../../engine/def/resonator.js";
import { esc } from "../ui/dom.js";
import { lift, dismissOn } from "../ui/layer.js";
import { scopedLabel, AXIS_LABEL } from "./filterbar.js";
import { TEAMS, filters, comparable, rankTag, results, rankShow, costShows, buildFilters, joinTag } from "../model.js";
import { setScoped, setCompare, setBuild } from "./tableactions.js";

export const MENU_AXES: Axis[] = ["weapons", "sequences", "echoes", "mainstats"];
export interface MenuItem { label: string; run: () => void; alt?: () => void; sub?: MenuItem[]; }
export function scopedItems(resonator: string, on: ScopedCompare["on"],
    value: string): (MenuItem & { axis: ScopedCompare["axis"]; })[] {
  const ranks = (): boolean => Object.values(TEAMS).some((members) => members.some((m) => m.name === resonator
    && m.loadout.refinements.some((r) => r.length > 1 && weaponBase(r[0]!) === value)));
  const axes: ScopedCompare["axis"][] = on === "echo" ? ["mainstats"]
    : on === "weapon" ? ["refines", "echoes", "mainstats"] : ["echoes", "mainstats"];
  const s = (axis: ScopedCompare["axis"]): ScopedCompare => ({ resonator, on, value, axis });
  const set = (axis: ScopedCompare["axis"]): boolean => filters.scoped.some((x) => scopedKey(x) === scopedKey(s(axis)));
  return axes.filter((axis) => (axis === "refines"
    ? ranks() && (set(axis) || !filters.refines.includes(resonator))
    : comparable(resonator, axis))).map((axis) => ({
      axis,
      label: `${set(axis) ? "Stop comparing" : "Compare"} ${scopedLabel(s(axis))} ${AXIS_LABEL[axis].toLowerCase()}`,
      run: () => setScoped(s(axis)),
    }));
}
function buildLine(m: Member, weapon: Weapon, sequence: number, named = false): MenuItem {
  const s = rankShow(m.name, weapon.name, sequence), key = scopedKey(s), own = costShows(m, weapon.name, sequence);
  const tag = named ? joinTag(m.name, sequence, `${weaponBase(weapon)} R${weapon.refinement}`)
    : rankTag(m.name, s.value);
  return filters.scoped.some((x) => scopedKey(x) === key) || own && !buildFilters.has(key)
    ? { label: `Hide ${tag} teams`, run: () => setBuild(s, own ? "exclude" : null) }
    : { label: `Show ${tag} teams`, run: () => setBuild(s, own ? null : "include"), alt: () => setBuild(s, "exclude") };
}
export function rankItems(run: TeamRun, pos: number): MenuItem[] {
  const [m, combo] = [run.members[pos]!, run.combo[pos]!];
  const all: ScopedCompare = { resonator: m.name, on: "weapon", value: weaponBase(combo.weapon), axis: "refines" };
  const allSet = filters.scoped.some((s) => scopedKey(s) === scopedKey(all));
  if (compares(m, filters, "refines", combo) && !allSet) return [];
  const ranks = m.loadout.refinements.find((r) => r.some((w) => w.name === combo.weapon.name)) ?? [];
  const sub = ranks.map((w) => buildLine(m, w, combo.sequence, true));
  return [{ label: `${allSet ? "Stop comparing" : "Compare"} ${weaponBase(combo.weapon)} refinements`,
    run: () => setScoped(all), ...(sub.length ? { sub } : {}) }];
}
export function buildAxisItem(resonator: string, axis: "sequences" | "weapons",
    row: { run: TeamRun; pos: number; } | undefined): MenuItem {
  const item: MenuItem = {
    label: `${filters[axis].includes(resonator) ? "Stop comparing" : "Compare"} ${resonator} `
      + `${AXIS_LABEL[axis].toLowerCase()}`,
    run: () => setCompare(resonator, axis),
  };
  if (!row) return item;
  const [m, combo] = [row.run.members[row.pos]!, row.run.combo[row.pos]!];
  const sub = axis === "sequences"
    ? sequenceLevels(m, { ...filters, sequences: [...filters.sequences, m.name] }).map((n) => buildLine(m,
      combo.weapon, n))
    : m.loadout.refinements.map((ranks) => buildLine(m, ranks[Math.min(combo.weapon.refinement, ranks.length) - 1]!,
      combo.sequence, true));
  return sub.length ? { ...item, sub } : item;
}
export function cellRun(el: HTMLElement, resonator: string): { run: TeamRun; pos: number; } | undefined {
  const run = results.get(el.closest<HTMLElement>(".trow")?.dataset.team ?? "");
  const pos = run?.members.findIndex((m) => m.name === resonator) ?? -1;
  return run && pos >= 0 ? { run, pos } : undefined;
}
export function showMenu(x: number, y: number, items: MenuItem[], onClose?: () => void): HTMLElement {
  document.querySelector(".ctxmenu")?.dispatchEvent(new Event("closemenu"));
  document.querySelector(".ctxmenu")?.remove();
  const menu = document.createElement("div");
  menu.className = "ctxmenu";
  menu.innerHTML = items.map((it, i) => (it.sub
    ? `<button type="button" class="ctxitem hassub" data-i="${i}">${esc(it.label)}</button>`
    + `<div class="ctxmenu ctxsub" data-of="${i}" hidden>${it.sub.map((s, k) => `<button type="button" class="ctxitem" `
      + `data-i="${i}" data-s="${k}">${esc(s.label)}</button>`).join("")}</div>`
    : `<button type="button" class="ctxitem" data-i="${i}">${esc(it.label)}</button>`)).join("");
  lift(menu);
  // May run off the bottom on purpose: moving it up would put another line under the pointer
  menu.style.left = `${Math.max(6, Math.min(x, innerWidth - menu.getBoundingClientRect().width - 6))}px`;
  menu.style.top = `${y}px`;
  const openSub = (line: HTMLElement | null): void => {
    for (const sub of menu.querySelectorAll<HTMLElement>(".ctxsub")) {
      if (!line || sub.dataset.of !== line.dataset.i) {
        sub.hidden = true;
        continue;
      }
      sub.hidden = false;
      const at = line.getBoundingClientRect(), box = menu.getBoundingClientRect(), w = sub.getBoundingClientRect()
        .width;
      sub.style.left = `${box.right + w + 6 > innerWidth ? Math.max(6, box.left - w) : box.right}px`;
      sub.style.top = `${at.top}px`;
    }
  };
  menu.addEventListener("mouseover", (e) => {
    const line = (e.target as Element).closest<HTMLElement>(".ctxitem");
    if (line && !line.dataset.s) openSub(line.classList.contains("hassub") ? line : null);
  });
  const close = (): void => {
    menu.remove();
    stop();
    onClose?.();
  };
  const onItem = (e: Event): void => {
    const item = (e.target as Element).closest<HTMLElement>(".ctxitem");
    if (!item || !menu.contains(item)) return;
    e.stopPropagation();
    e.preventDefault();
    const parent = items[Number(item.dataset.i)]!;
    if (parent.sub && item.dataset.s === undefined && e.type === "contextmenu") {
      openSub(item);
      return;
    }
    const it = item.dataset.s === undefined ? parent : parent.sub![Number(item.dataset.s)]!;
    const run = e.type === "contextmenu" ? it.alt : it.run;
    if (!run) return;
    close();
    run();
  };
  menu.addEventListener("click", onItem);
  menu.addEventListener("contextmenu", onItem);
  const onOutside = (e: Event): void => { if (!(e.target as Element).closest(".ctxmenu")) close(); };
  const stop = dismissOn([["click", onOutside], ["contextmenu", onOutside],
    ["keydown", (e) => { if ((e as KeyboardEvent).key === "Escape") close(); }], ["scroll", close]]);
  menu.addEventListener("closemenu", close);
  return menu;
}
