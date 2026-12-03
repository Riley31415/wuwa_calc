/** The comparison table's context menus: what a cell offers, and the menu itself. */
import { weaponBase, scopedKey, rankShown, compares, sequenceLevels, costBuild } from "../solve/solver.js";
import type { Axis, ScopedCompare, Combo, Member } from "../solve/solver.js";
import type { TeamRun } from "../solve/teamrun.js";
import { esc } from "./dom.js";
import { lift, dismissOn } from "./layer.js";
import { scopedLabel, AXIS_LABEL } from "./filterbar.js";
import { TEAMS, filters, comparable, rankTag, results, resonatorFilters, joinTag, weaponPart, memberTag, bareTag, included, showTags, tagText } from "./model.js";
import { tableView } from "./tableview.js";
import { setScoped, setCompare, withRowCap } from "./tableactions.js";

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
/** "Show X Rk" for each rank of the weapon member `pos` wears that no otherwise identical row on
 *  screen runs, and "Stop showing" on a row a shown rank put there. None while every rank is
 *  compared on that row. Each stands at the row's own chain level alone (`rankValue`). */
export function rankItems(run: TeamRun, pos: number): MenuItem[] {
  const [m, combo] = [run.members[pos]!, run.combo[pos]!];
  // the entries standing at this row's level, by the weapon rank they show
  const here = filters.scoped.filter((s) => s.resonator === m.name && s.on === "rank"
    && rankShown(s.value).sequence === combo.sequence);
  const own = here.find((s) => rankShown(s.value).weapon === combo.weapon.name);
  const stop: MenuItem[] = own ? [{ label: `Stop showing ${rankTag(m.name, own.value)}`, run: () => stopShowing(own) }]
    : [];
  // every rank of this weapon for this resonator, at any level: the weapon's own scoped refines compare
  const all: ScopedCompare = { resonator: m.name, on: "weapon", value: weaponBase(combo.weapon), axis: "refines" };
  const allSet = filters.scoped.some((s) => scopedKey(s) === scopedKey(all));
  if (compares(m, filters, "refines", combo)) {
    return [...(allSet ? [{ label: `Stop comparing ${weaponBase(combo.weapon)} refinements`,
      run: () => setScoped(all) }] : []), ...stop];
  }
  const ranks = m.loadout.refinements.find((r) => r.some((w) => w.name === combo.weapon.name)) ?? [];
  // a combo key's fifth part is the rank (solver.ts's own `comboOf()`)
  const unranked = (c: Combo): string => c.key.split(".").filter((_, k) => k !== 4).join(".");
  const twin = (other: TeamRun): boolean => other.teamKey === run.teamKey
    && other.combo.every((c, k) => (k === pos ? unranked(c) === unranked(combo) : c.key === run.combo[k]!.key));
  const shown = new Set([
    ...(tableView?.sorted ?? []).filter(([, other]) => twin(other)).map(([, other]) => other.combo[pos]!.weapon.name),
    ...here.map((s) => rankShown(s.value).weapon),
    combo.weapon.name,
  ]);
  const show = ranks.filter((w) => !shown.has(w.name)).map((w) => {
    const tag = joinTag(m.name, combo.sequence, weaponPart(m, w), m.mainDps);
    return { label: `Show ${tagText(tag)}`, run: () => showBeside(m, combo, tag) };
  });
  // the ranks gather under one line that opens them to its right on hover; pressed, it compares them all
  return [...(show.length ? [{ label: `Compare ${weaponBase(combo.weapon)} refinements`, run: () => setScoped(all),
    sub: show }] : []), ...stop];
}
/** "Compare sequences" with each level this row's member could run, at the row's own weapon and
 *  rank, beside it to show one at a time ("Show Phrolova S3"). Pressed, it opens the whole ladder. */
export function sequenceItem(resonator: string, row: { run: TeamRun; pos: number; } | undefined): MenuItem {
  const item: MenuItem = {
    label: `${filters.sequences.includes(resonator) ? "Stop comparing" : "Compare"} ${resonator} `
      + `${AXIS_LABEL.sequences.toLowerCase()}`,
    run: () => setCompare(resonator, "sequences"),
  };
  if (!row || filters.sequences.includes(resonator)) return item;
  const [m, combo] = [row.run.members[row.pos]!, row.run.combo[row.pos]!];
  const shown = new Set(filters.scoped.filter((s) => s.resonator === m.name && s.on === "rank" && rankShown(s.value)
    .weapon === combo.weapon.name)
    .map((s) => rankShown(s.value).sequence));
  // the level the cost builds at this weapon and rank is on screen without a show
  const b = costBuild(m, filters.cost, m.mainDps);
  if (b && m.loadout.refinements[b.weapon]![b.refine]!.name === combo.weapon.name) shown.add(b.sequence);
  const ladder = sequenceLevels(m, { ...filters, sequences: [...filters.sequences, m.name] });
  const show = ladder.filter((n) => n !== combo.sequence && !shown.has(n)).map((n) => {
    const tag = joinTag(m.name, n, weaponPart(m, combo.weapon), m.mainDps);
    return { label: `Show ${tagText(tag)}`, run: () => showBeside(m, combo, tag) };
  });
  return show.length ? { ...item, sub: show } : item;
}
/** A "Show" line: `tag` as an include, beside the row's own build — included with it where their role has none. */
function showBeside(m: Member, combo: Combo, tag: string): void {
  const add = [tag, ...(included(bareTag(tag)) ? [] : [memberTag(m, combo)])];
  const was = add.map((t) => resonatorFilters.get(t));
  withRowCap(() => {
    for (const t of add) resonatorFilters.set(t, "include");
    return () => add.forEach((t, i) => (was[i] ? resonatorFilters.set(t, was[i]) : resonatorFilters.delete(t)));
  });
}
/** "Stop showing": the include tags that put the rank there come off (an older hand show is its own entry). */
function stopShowing(s: ScopedCompare): void {
  const tags = showTags(s);
  if (!tags.length) {
    setScoped(s);
    return;
  }
  withRowCap(() => {
    for (const t of tags) resonatorFilters.delete(t);
    return () => tags.forEach((t) => resonatorFilters.set(t, "include"));
  });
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
