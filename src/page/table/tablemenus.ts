/** The comparison table's context menus: what a cell offers, and the menu itself. */
import { weaponBase, scopedKey, compares, sequenceLevels } from "../../solve/solver.js";
import type { Axis, ScopedCompare, Member } from "../../solve/solver.js";
import type { TeamRun } from "../../solve/teamrun.js";
import type { Weapon } from "../../engine/def/resonator.js";
import { esc } from "../ui/dom.js";
import { lift, dismissOn } from "../ui/layer.js";
import { scopedLabel, AXIS_LABEL } from "./filterbar.js";
import { TEAMS, filters, comparable, rankTag, results, rankShow, costShows, buildFilters, joinTag } from "../model.js";
import { setScoped, setCompare, setBuild } from "./tableactions.js";

/** The order the resonator menu offers its compares in — the chain ahead of the gear picks, and
 *  the substat spread appended after these, being the whole build's investment rather than a pick.
 *  Its own list rather than `AXES`: that one is the order a filter set serialises in
 *  (solver.ts's own `filterSignature` and the per-member solve keys), so it cannot be shuffled for
 *  a menu's sake. Refines are absent — a weapon's own are compared from its cell (`openOptionMenu`). */
export const MENU_AXES: Axis[] = ["weapons", "sequences", "echoes", "mainstats"];
/** `alt` is what the right button does on this line; without one the right button is inert
 *  there, so a second right press on a menu it just opened leaves the menu standing. */
export interface MenuItem { label: string; run: () => void; alt?: () => void; sub?: MenuItem[]; }
/** The scoped compares a pick can open: refines on a weapon pick alone, and only where its rank
 *  list has >1 entry; sonatas and main stats where the resonator has options; an echo opens main
 *  stats alone. */
export function scopedItems(resonator: string, on: ScopedCompare["on"],
    value: string): (MenuItem & { axis: ScopedCompare["axis"]; })[] {
  const ranks = (): boolean => Object.values(TEAMS).some((members) => members.some((m) => m.name === resonator
    && m.loadout.refinements.some((r) => r.length > 1 && weaponBase(r[0]!) === value)));
  const axes: ScopedCompare["axis"][] = on === "echo" ? ["mainstats"]
    : on === "weapon" ? ["refines", "echoes", "mainstats"] : ["echoes", "mainstats"];
  const s = (axis: ScopedCompare["axis"]): ScopedCompare => ({ resonator, on, value, axis });
  const set = (axis: ScopedCompare["axis"]): boolean => filters.scoped.some((x) => scopedKey(x) === scopedKey(s(axis)));
  // the resonator's own refines compare already runs every rank on every weapon, so a rank scoped
  // to one pick has nothing left to add — offered only while it is the one already set, so it can
  // still be turned back off from here
  return axes.filter((axis) => (axis === "refines"
    ? ranks() && (set(axis) || !filters.refines.includes(resonator))
    : comparable(resonator, axis))).map((axis) => ({
      axis,
      label: `${set(axis) ? "Stop comparing" : "Compare"} ${scopedLabel(s(axis))} ${AXIS_LABEL[axis].toLowerCase()}`,
      run: () => setScoped(s(axis)),
    }));
}
/** One build's line in a Sequences, Weapons or refinements card: "Hide" where it is on screen (the cost mode runs
 *  it, or a cost chip shows it), else "Show" — whose right press hides it instead. `named`: the tag names the weapon
 *  by name, signature and the cost's bare standard alike, for a card whose lines differ by weapon or rank. */
function buildLine(m: Member, weapon: Weapon, sequence: number, named = false): MenuItem {
  const s = rankShow(m.name, weapon.name, sequence), key = scopedKey(s), own = costShows(m, weapon.name, sequence);
  const tag = named ? joinTag(m.name, sequence, `${weaponBase(weapon)} R${weapon.refinement}`)
    : rankTag(m.name, s.value);
  return filters.scoped.some((x) => scopedKey(x) === key) || own && !buildFilters.has(key)
    ? { label: `Hide ${tag} teams`, run: () => setBuild(s, own ? "exclude" : null) }
    : { label: `Show ${tag} teams`, run: () => setBuild(s, own ? null : "include"), alt: () => setBuild(s, "exclude") };
}
/** "Compare X refinements" with every rank of the weapon member `pos` wears beside it, at the row's own level
 *  (`buildLine`). Pressed, it compares them all. */
export function rankItems(run: TeamRun, pos: number): MenuItem[] {
  const [m, combo] = [run.members[pos]!, run.combo[pos]!];
  // every rank of this weapon for this resonator, at any level: the weapon's own scoped refines compare
  const all: ScopedCompare = { resonator: m.name, on: "weapon", value: weaponBase(combo.weapon), axis: "refines" };
  const allSet = filters.scoped.some((s) => scopedKey(s) === scopedKey(all));
  // their whole refines compare (an older link's) is closed from the Weapon column's own line
  if (compares(m, filters, "refines", combo) && !allSet) return [];
  const ranks = m.loadout.refinements.find((r) => r.some((w) => w.name === combo.weapon.name)) ?? [];
  const sub = ranks.map((w) => buildLine(m, w, combo.sequence, true));
  return [{ label: `${allSet ? "Stop comparing" : "Compare"} ${weaponBase(combo.weapon)} refinements`,
    run: () => setScoped(all), ...(sub.length ? { sub } : {}) }];
}
/** "Compare sequences" or "Compare weapons" with the options beside it (`buildLine`): every level this row's
 *  member has a rotation for at the row's own weapon and rank, or every weapon of theirs at the row's own level and
 *  rank. Pressed, it opens the compare. */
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
/** The run a cell's row is and the position `resonator` holds in it, for a menu opened on it. */
export function cellRun(el: HTMLElement, resonator: string): { run: TeamRun; pos: number; } | undefined {
  const run = results.get(el.closest<HTMLElement>(".trow")?.dataset.team ?? "");
  const pos = run?.members.findIndex((m) => m.name === resonator) ?? -1;
  return run && pos >= 0 ? { run, pos } : undefined;
}
/** The menu at the pointer; any other click, a scroll or Escape takes it down, `onClose` after. */
export function showMenu(x: number, y: number, items: MenuItem[], onClose?: () => void): HTMLElement {
  document.querySelector(".ctxmenu")?.dispatchEvent(new Event("closemenu"));
  document.querySelector(".ctxmenu")?.remove();
  const menu = document.createElement("div");
  menu.className = "ctxmenu";
  // a line with a `sub` carries its own hidden card of lines, shown beside it while hovered
  menu.innerHTML = items.map((it, i) => (it.sub
    ? `<button type="button" class="ctxitem hassub" data-i="${i}">${esc(it.label)}</button>`
    + `<div class="ctxmenu ctxsub" data-of="${i}" hidden>${it.sub.map((s, k) => `<button type="button" class="ctxitem" `
      + `data-i="${i}" data-s="${k}">${esc(s.label)}</button>`).join("")}</div>`
    : `<button type="button" class="ctxitem" data-i="${i}">${esc(it.label)}</button>`)).join("");
  lift(menu);
  // the first line sits under the pointer, even where that runs the rest of the menu off the
  // bottom: lifting it to fit would put the pointer over a line the reader never aimed for
  menu.style.left = `${Math.max(6, Math.min(x, innerWidth - menu.getBoundingClientRect().width - 6))}px`;
  menu.style.top = `${y}px`;
  /** Open `line`'s card at its right edge (its left where the window runs out), every other one shut. */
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
  /** A press on one of the lines. Bound to the menu itself and live the moment it is on screen,
   *  so the second press of a double lands on the first line however fast it comes — only the
   *  dismissal below has to be deferred. */
  const onItem = (e: Event): void => {
    const item = (e.target as Element).closest<HTMLElement>(".ctxitem");
    if (!item || !menu.contains(item)) return;
    e.stopPropagation();
    e.preventDefault();
    const parent = items[Number(item.dataset.i)]!;
    // a left press on a line with a card runs the line itself (the card opens on hover); a right
    // press opens the card, for a touch that has no hover
    if (parent.sub && item.dataset.s === undefined && e.type === "contextmenu") {
      openSub(item);
      return;
    }
    const it = item.dataset.s === undefined ? parent : parent.sub![Number(item.dataset.s)]!;
    const run = e.type === "contextmenu" ? it.alt : it.run;
    // a right press on a line with no `alt` is inert, menu and all — so pressing the right button
    // twice over a cell opens that cell's menu and leaves it standing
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
