/**
 * The comparison page: the filter aside (boxes, chips, search), the table itself drawn as a
 * scroll window over the sorted rows, and every click/change handler for it.
 */
import { app, focusAfterDraw, focusAfter, setScoped, setCompare, withRowCap, togglePin, setFilter, redrawPins } from "./tableactions.js";
import { resetWindow, toggleHue, drawWindow, comparisonTable, setBaseline, personalOpen } from "./tableview.js";
import { rect, clearPops } from "./dom.js";
import { syncHash } from "./hash.js";
import { scopedKey, axisOpen, AXES } from "../solve/solver.js";
import type { Axis, TeamCost } from "../solve/solver.js";
import { filters, visibleRows, resonatorFilters, OPTION_FILTER_MAPS, settleLevels, comparable, memberTag, joinTag, weaponPart, carryTags, MATRIX_RESONATORS, pinnedRows } from "./model.js";
import type { ResonatorFilter, OptionKind } from "./model.js";
import { focusSearch, clearSearch, searchHits, searchChoice, cycleSearch, drawSearch, AXIS_LABEL, scopedLabel } from "./filterbar.js";
import type { SearchKind, SearchHit } from "./filterbar.js";
import { drawKeeping, teamMode, setTeamMode } from "./options.js";
import { cellRun, MENU_AXES, sequenceItem, scopedItems, rankItems, showMenu } from "./tablemenus.js";
import type { MenuItem } from "./tablemenus.js";
import { clearBlock } from "./tableblock.js";
import { overlay } from "./loading.js";

/** Beside the table the aside must not set the page's height: its own height is taken back off
 *  as a negative bottom margin, so the table alone decides. */
const sideFit = new ResizeObserver((entries) => {
  for (const e of entries) {
    const el = e.target as HTMLElement;
    el.style.marginBottom = el.closest(".tclayout")?.classList.contains("stack") ? "" : `-${el.offsetHeight}px`;
  }
});

/** Beside the table while it leaves one column of boxes (`--side`) plus its scrollbar, else stacked
 *  above it. Measured, since the table's width depends on which columns are open. */
export function fitSide(): void {
  const layout = app.querySelector<HTMLElement>(".tclayout");
  const side = app.querySelector<HTMLElement>(".tcside");
  const head = app.querySelector<HTMLElement>(".tgrid .trow.thead");
  const first = head?.firstElementChild, last = head?.lastElementChild;
  const main = app.querySelector<HTMLElement>("main");
  if (!layout || !side || !first || !last || !main) return;
  layout.classList.remove("stack");
  main.classList.remove("stack");
  main.style.paddingRight = "";
  main.style.paddingLeft = "";
  side.style.width = "";
  side.style.marginInline = "";
  const row = getComputedStyle(layout).flexDirection === "row";
  // beside the table the boxes' right edge lines up with the icon switch's in the nav (index.css `.topnav`), and
  // the table may reach as near the left edge
  const nav = document.querySelector<HTMLElement>(".topnav"), box = side.querySelector<HTMLElement>(".tcopt");
  if (row && nav && box) {
    // off the nav's own padding rather than the switch's box, whose `--sbw` margin is the last frame's (layer.ts)
    const edge = parseFloat(getComputedStyle(nav).paddingRight), gutter = main.offsetWidth - main.clientWidth;
    const shift = document.documentElement.clientWidth - edge - gutter - rect(box).right;
    main.style.paddingRight = `${Math.max(0, parseFloat(getComputedStyle(main).paddingRight) - shift)}px`;
    main.style.paddingLeft = `${edge}px`;
  }
  // off the header's outer cells, not `scrollWidth`, which would chase the aside's own width
  const table = rect(last).right - rect(first).left;
  let room = layout.clientWidth;
  // the table's gap from the aside: the centring band's own (`.tclayout::before`) comes off its width
  const beside = room - table - (parseFloat(getComputedStyle(layout).columnGap) || 0);
  // the browser's own scrollbar, always reserved (`scrollbar-gutter` in index.css)
  const need = parseFloat(getComputedStyle(main).getPropertyValue("--side")) + side.offsetWidth - side.clientWidth;
  const stacked = !(row && beside >= need);
  if (!stacked) room = beside;
  else {
    main.style.paddingRight = "";
    main.style.paddingLeft = "";
    layout.classList.add("stack");
    main.classList.add("stack");
    const cs = getComputedStyle(main);
    room = main.clientWidth - parseFloat(cs.paddingLeft) - parseFloat(cs.paddingRight);
    // above the table the aside is only as wide as the table it stands over, and the two centre
    // together, so the README and the search bar keep the table's own edges. A table wider than
    // the scrollport has no slack to centre in: the aside spans the scrollport and stays hard
    // left, which is what its sideways-sticky needs (the stacked rules in index.css).
    side.style.width = `${Math.min(room, table)}px`;
    side.style.marginInline = table < room ? "auto" : "0";
  }
  // short of the top strip's room (`--navh`), which <main> runs up under
  side.style.maxHeight = stacked ? "" : `calc(${main.clientHeight}px - var(--navh, 0px))`;
  side.style.marginBottom = stacked ? "" : `-${side.offsetHeight}px`;
  // the count heading pins to the top of <main> and the column headings pin under it, so they need
  // its height: the hint beside the count wraps on a narrow window, which no CSS rule can know.
  // Floored, not offsetHeight's rounding: rounded up, the subpixel gap under the heading shows rows through it
  const label = app.querySelector<HTMLElement>(".tcbody > .summary-label");
  if (label) main.style.setProperty("--headtop", `${Math.floor(label.getBoundingClientRect().height)}px`);
  sideFit.disconnect();
  sideFit.observe(side);
}

/** Where the table was scrolled to when a detail page replaced it. */
export let tableScrollTop = 0;
export const rememberTableScroll = (): void => {
  if (app.querySelector(".tgrid")) tableScrollTop = app.querySelector("main")?.scrollTop ?? 0;
};

/** Whether the caret still belongs to the search bar by default. The load draws the table two or
 *  three times as it solves, and it is the last of those that has to end with the bar focused, so
 *  this stays on until the reader does something rather than counting draws. Their first event
 *  closes it out, and from then on a redraw leaves the focus wherever it is. Never on a touch
 *  screen: there focusing the bar throws the on-screen keyboard up over the page. */
let openingFocus = !matchMedia("(pointer: coarse)").matches;
for (const type of ["pointerdown", "keydown", "wheel"]) {
  addEventListener(type, () => { openingFocus = false; }, { capture: true, once: true });
}

/** The filter aside's markup as last drawn, the search bar's text and results left out: a redraw that leaves it
 *  the same (rows arriving mid-load) swaps the table alone, so focus, caret, chip and scroll stay. */
let sideDrawn: string | null = null;
const sideSig = (side: Element): string => {
  const copy = side.cloneNode(true) as Element;
  copy.querySelector("#searchResults")!.innerHTML = "";
  copy.querySelector("#optionSearch")!.removeAttribute("value");
  return copy.outerHTML;
};
function drawPage(html: string): void {
  const tpl = document.createElement("template");
  tpl.innerHTML = html;
  const fresh = tpl.content.querySelector(".tcside"), freshBody = tpl.content.querySelector(".tcbody");
  const live = app.querySelector(".tcside"), liveBody = app.querySelector(".tcbody");
  const sig = fresh ? sideSig(fresh) : null;
  if (live && liveBody && freshBody && sig !== null && sig === sideDrawn) {
    liveBody.replaceWith(freshBody);
    // the hits read the rows on screen, so the list alone follows them
    if (document.querySelector<HTMLInputElement>("#optionSearch")?.value.trim()) drawSearch();
    return;
  }
  sideDrawn = sig;
  // the Team Cost select stays put, so its open list survives a redraw that changes the aside
  drawKeeping(app, html);
}

/** The <main> elements whose scroll already redraws the window. */
const scrollWired = new WeakSet<HTMLElement>();

export function renderComparison(): void {
  clearPops();
  const scrollTop = app.querySelector(".tgrid") ? (app.querySelector("main")?.scrollTop ?? 0) : tableScrollTop;
  clearBlock();
  drawPage(comparisonTable(visibleRows));
  // the loading sits under the search and banners, put back where the aside was redrawn; an error keeps the screen
  const row = app.querySelector(".tcsearchrow");
  if (row && overlay.parentElement !== row && overlay.querySelector<HTMLElement>(".loading-error")?.hidden) {
    row.append(overlay);
  }
  app.className = "";
  resetWindow();
  fitSide();
  drawWindow(true, scrollTop);
  const main = app.querySelector("main")!;
  main.scrollTop = scrollTop;
  // the page opens with the caret in the search bar, so a filter is one word away (`openingFocus`)
  if (openingFocus && focusAfterDraw === undefined) focusAfter(null);
  // whichever bubble Enter stepped on to, if it is still there — the search bar otherwise, and
  // nothing at all where the redraw came from somewhere with no claim on the focus
  const back = focusAfterDraw;
  focusAfter(undefined);
  if (back !== undefined) {
    const chip = back === null ? undefined
      : [...app.querySelectorAll<HTMLElement>(CHIP_RING)].find((el) => chipSig(el) === back);
    if (chip) chip.focus({ preventScroll: true }); else focusSearch();
  }
  // <main> outlives a redraw now (`drawKeeping` keeps the select's ancestors): wired once
  if (!scrollWired.has(main)) {
    scrollWired.add(main);
    let queued = false;
    main.addEventListener("scroll", () => {
      if (queued) return;
      queued = true;
      requestAnimationFrame(() => { queued = false; drawWindow(); });
    }, { passive: true });
  }
}

/* ------------------------------------------------------------------------------- handlers */

addEventListener("resize", () => { fitSide(); drawWindow(true); });

document.addEventListener("click", (e) => {
  const key = (e.target as Element).closest<HTMLElement>(".c.pin")?.dataset.pin;
  if (key) togglePin(key);
});
document.addEventListener("click", (e) => {
  const el = (e.target as Element).closest<HTMLElement>(".c.baseline");
  if (el?.dataset.team) setBaseline(el.dataset.team);
});
document.addEventListener("click", (e) => {
  if (!(e.target as Element).closest(".c.huehead")) return;
  document.querySelector(".tgrid")?.classList.toggle("hued", toggleHue());
});
/** A Slot heading opens or shuts that position's Personal DPR column. A whole track comes and goes,
 *  so the table is drawn again rather than toggled on a class. */
document.addEventListener("click", (e) => {
  const slot = (e.target as Element).closest<HTMLElement>(".c.slothead")?.dataset.slot;
  if (slot === undefined) return;
  personalOpen[Number(slot)] = !personalOpen[Number(slot)];
  renderComparison();
});
/** The Settings box's DPR/DPS switch: what the team column reads and ranks by (`teamMode`), every figure and its
 *  width — kept in the link. */
document.addEventListener("click", (e) => {
  const mode = (e.target as Element).closest<HTMLElement>(".seg [data-mode]")?.dataset.mode as "dpr" | "dps"
    | undefined;
  if (!mode || mode === teamMode) return;
  setTeamMode(mode);
  syncHash();
  renderComparison();
});
document.addEventListener("change", (e) => {
  const select = e.target as HTMLSelectElement;
  if (select.id !== "cost") return;
  withRowCap(() => {
    const was = filters.cost, kept = [...resonatorFilters];
    filters.cost = select.value as TeamCost;
    // each tag follows the resonator to the build the new cost runs them at (`carryTags`)
    carryTags(was, filters.cost);
    settleLevels();
    return () => {
      filters.cost = was;
      select.value = was;
      resonatorFilters.clear();
      for (const [n, mode] of kept) resonatorFilters.set(n, mode);
    };
  });
});
/** The Settings box's Matrix switch: every kit with a Matrix runs it, replacing the old build rather than adding
 *  rows. */
document.addEventListener("click", (e) => {
  const on = (e.target as Element).closest<HTMLElement>(".seg [data-matrix]")?.dataset.matrix === "on";
  if (!(e.target as Element).closest(".seg [data-matrix]") || on === filters.matrix.length > 0) return;
  withRowCap(() => {
    const was = filters.matrix;
    filters.matrix = on ? [...MATRIX_RESONATORS] : [];
    return () => { filters.matrix = was; };
  });
});
/* A double press needs no machinery of its own: a menu opens at the pointer with its first line
 * under the cursor, so the second press simply lands on that line. Left presses it, right runs its
 * `alt` — which on "Show X" is the hide. Any speed: there is no interval to beat. */
/** The cell reads "Suoming S6R1": the resonator's own lines first, whole, then a block for each
 *  narrower reading of the cell — everything about "Suoming S6", then everything about "Suoming
 *  R1". Grouped by what a line is about rather than by axis, so the top of the menu is only ever
 *  the resonator and nothing has to be read past to reach it. */
const openNameMenu = (el: HTMLElement, x: number, y: number): void => {
  const resonator = el.dataset.resonator ?? "";
  const row = cellRun(el, resonator);
  const compareItem = (axis: Axis): MenuItem => ({
    label: `${filters[axis].includes(resonator) ? "Stop comparing" : "Compare"} ${resonator} `
      + `${AXIS_LABEL[axis].toLowerCase()}`,
    run: () => setCompare(resonator, axis),
  });
  // one block per tag the cell carries: its own two filters, then the compares scoped to it in the
  // same axis order the resonator's own lines above read in (`scopedItems` offers its own)
  // the resonator as this row runs them, level and weapon, as their tag reads (`memberTag`)
  const label = row ? memberTag(row.run.members[row.pos]!, row.run.combo[row.pos]!) : resonator;
  const items: MenuItem[] = [
    // nothing to offer once they are already the ones shown — the bubble is where that comes back off
    ...(resonatorFilters.get(label) === "include" ? [] : [{
      label: `Show ${label}`,
      run: () => setFilter(resonatorFilters, label, "include"),
      alt: () => setFilter(resonatorFilters, label, "exclude"),
    }]),
    { label: `Hide ${label}`, run: () => setFilter(resonatorFilters, label, "exclude") },
    // every axis this resonator has more than one option on, the substat spread last of all —
    // it is the one that says how the whole build is invested rather than which pick it wears.
    // A kit with no chain nodes yet says so where its sequence compare would sit, and the line
    // does nothing when pressed.
    // refines are not among them: a weapon's are compared from its own cell (`openOptionMenu`),
    // and a rank shown one at a time below
    ...MENU_AXES.flatMap((axis) => (comparable(resonator, axis) ? [axis === "sequences" ? sequenceItem(resonator, row)
      : compareItem(axis)]
      : axis === "sequences" ? [{ label: "Sequences Not Implemented!", run: () => {} }] : [])),
    ...(comparable(resonator, "substats") ? [compareItem("substats")] : []),
    // the level's own show and hide are the two lines up top
    ...(el.dataset.sequence ? scopedItems(resonator, "sequence", el.dataset.seqGate ?? "")
      .sort((a, b) => AXES.indexOf(a.axis) - AXES.indexOf(b.axis)) : []),
    // with no weapon compare the row's own weapon takes its other ranks from here
    ...(row && !axisOpen(row.run.members[row.pos]!, filters, "weapons") ? rankItems(row.run, row.pos) : []),
    // the rank rides in the tag above; what is left is the compares scoped to it
    ...(el.dataset.refine ? scopedItems(resonator, "refine", el.dataset.refGate ?? "")
      .sort((a, b) => AXES.indexOf(a.axis) - AXES.indexOf(b.axis)) : []),
  ];
  showMenu(x, y, items);
};
const openNameMenuAt = (e: MouseEvent): void => {
  const el = (e.target as Element).closest<HTMLElement>(".c.name.res");
  if (!el?.dataset.resonator) return;
  e.preventDefault();
  openNameMenu(el, e.clientX, e.clientY);
};
// A press, either button — never a hover: the menu used to open itself after a second over a name,
// which put it in the way of anyone reading the row rather than asking for it.
document.addEventListener("click", openNameMenuAt);
document.addEventListener("contextmenu", openNameMenuAt);

// a gear pick cell, keyed by `data-kind`/`data-value` so one pair of handlers covers every axis
const optionPick = (e: Event): [Map<string, ResonatorFilter>, string] | undefined => {
  const el = (e.target as Element).closest<HTMLElement>(".c.option");
  const kind = el?.dataset.kind as OptionKind | "weapon" | undefined;
  const value = el?.dataset.value;
  return kind && value ? [kind === "weapon" ? resonatorFilters : OPTION_FILTER_MAPS[kind], value] : undefined;
};
/** A weapon cell reads "Verdant Summit R3": the weapon and, while ranks are what the rows differ
 *  by, the weapon at that rank each get their own lines. */
const openOptionMenu = (e: MouseEvent): void => {
  const pick = optionPick(e);
  if (!pick) return;
  e.preventDefault();
  const [x, y] = [e.clientX, e.clientY];
  const [map, key] = pick;
  const el = (e.target as Element).closest<HTMLElement>(".c.option")!;
  const kind = el.dataset.kind as OptionKind | "weapon";
  const resonator = el.dataset.resonator ?? "";
  const row = cellRun(el, resonator);
  const base = kind === "weapon" ? key.replace(/ R\d$/, "") : key;
  // a weapon filters as the member's tag wearing it, at the level they wear it at (`memberTag`)
  const tag = (name: string): string => {
    if (kind !== "weapon" || !row) return name;
    const m = row.run.members[row.pos]!, w = m.loadout.refinements.flat().find((x) => x.name === name);
    return w ? joinTag(m.name, row.run.combo[row.pos]!.sequence, weaponPart(m, w), m.mainDps) : name;
  };
  const ranked = kind === "weapon" && (filters.refines.includes(resonator)
    || filters.scoped.some((s) => s.resonator === resonator && s.axis === "refines"));
  const axis = kind === "weapon" ? "weapons" : "echoes";
  const word = kind === "weapon" ? "weapons" : "sonatas";
  const items: MenuItem[] = [
    // the pick's own filters lead, so "Show only" is the top line whatever else the cell offers; a
    // weapon filters at the rank its cell reads
    { label: `Show only ${tag(key)}`, run: () => setFilter(map, tag(key), "include"), alt: () => setFilter(map,
      tag(key), "exclude") },
    { label: `Hide ${tag(key)}`, run: () => setFilter(map, tag(key), "exclude") },
    // the weapon's own refines compare, its ranks one at a time beside it (`rankItems`)
    ...(resonator && kind === "weapon" ? scopedItems(resonator, "weapon", base).flatMap((it) =>
      (it.axis === "refines" && row ? rankItems(row.run, row.pos) : [it])) : []),
    ...(resonator && ranked ? scopedItems(resonator, "weaponRank", key) : []),
    ...(resonator && kind === "echo" ? scopedItems(resonator, "echo", key) : []),
    // ...and last, the compares that opened this column, offered back as a way to close it
    ...(filters[axis].includes(resonator) ? [{ label: `Stop comparing ${word}`, run: () => setCompare(resonator,
      axis) }] : []),
    // a refines compare left on from an old link can still be closed here
    ...(kind === "weapon" && filters.refines.includes(resonator)
      ? [{ label: `Stop comparing ${AXIS_LABEL.refines.toLowerCase()}`, run: () => setCompare(resonator, "refines") }]
        : []),
    ...filters.scoped.filter((s) => s.resonator === resonator && s.axis === axis)
      .map((s) => ({ label: `Stop comparing ${scopedLabel(s)} ${word}`, run: () => setScoped(s) })),
  ];
  showMenu(x, y, items);
};
document.addEventListener("click", openOptionMenu);
document.addEventListener("contextmenu", openOptionMenu);

/** A main-stat or substat cell: nothing filters on either (see the cells themselves), so the menu
 *  is the compares that opened the column — the resonator's own and any scoped to one of their
 *  picks — offered back as a way to close it. The substat cell also offers their main stats, the
 *  column right after it. */
const openStatMenu = (e: MouseEvent): void => {
  const el = (e.target as Element).closest<HTMLElement>(".c.option[data-stat]");
  if (!el) return;
  e.preventDefault();
  const [x, y] = [e.clientX, e.clientY];
  const axis = el.dataset.stat as "mainstats" | "substats";
  const resonator = el.dataset.resonator ?? "";
  const word = axis === "mainstats" ? "mainstats" : "substats";
  const items: MenuItem[] = [
    ...(filters[axis].includes(resonator)
      ? [{ label: `Stop comparing ${word}`, run: () => setCompare(resonator, axis) }] : []),
    ...filters.scoped.filter((s) => s.resonator === resonator && s.axis === axis)
      .map((s) => ({ label: `Stop comparing ${scopedLabel(s)} ${word}`, run: () => setScoped(s) })),
    ...(axis === "substats" && comparable(resonator, "mainstats") ? [{
      label: `${filters.mainstats.includes(resonator) ? "Stop comparing" : "Compare"} ${resonator} mainstats`,
      run: () => setCompare(resonator, "mainstats"),
    }] : []),
  ];
  showMenu(x, y, items);
};
document.addEventListener("click", openStatMenu);
document.addEventListener("contextmenu", openStatMenu);

// a search result: either button takes it — a compare opens that axis, every other kind joins the
// include pool. Both are undone on the chip it makes, never from here.
const applySearchHit = (hit: SearchHit): void => {
  if (hit.kind === "compare") { if (hit.resonator && hit.axis) setCompare(hit.resonator, hit.axis); return; }
  setFilter(hit.kind === "resonator" ? resonatorFilters : OPTION_FILTER_MAPS[hit.kind], hit.value, "include");
};
const searchPick = (e: Event): SearchHit | undefined => {
  const el = (e.target as Element).closest<HTMLElement>(".sresult");
  const kind = el?.dataset.kind as SearchKind | undefined;
  const value = el?.dataset.value;
  if (!kind || !value) return undefined;
  return { kind, value, axis: el!.dataset.axis as Axis | undefined, resonator: el!.dataset.resonator };
};
/** Take a hit and settle the focus after it: back in the bar, so the next filter is one word away.
 *  Never on a touch screen — there the bar holding focus keeps the on-screen keyboard up over the
 *  table, so it gives the focus up instead (the same test `openingFocus` makes). */
const takeSearchHit = (hit: SearchHit): void => {
  const coarse = matchMedia("(pointer: coarse)").matches;
  clearSearch();
  // booked before the hit, which is what redraws and reads it
  if (!coarse) focusAfter(null);
  applySearchHit(hit);
  if (coarse) document.querySelector<HTMLInputElement>("#optionSearch")?.blur();
  else focusSearch();
};
const addSearchHit = (e: Event): void => {
  const hit = searchPick(e);
  if (!hit) return;
  e.preventDefault();
  takeSearchHit(hit);
};
document.addEventListener("click", addSearchHit);
document.addEventListener("contextmenu", addSearchHit);

// a chip press must not take focus off the search bar (a grey blink across a solve)
document.addEventListener("mousedown", (e) => {
  if ((e.target as Element).closest?.(".rchip")) e.preventDefault();
});
const removeChip = (e: Event): void => {
  const chip = (e.target as Element).closest<HTMLElement>(".rchip");
  if (!chip) return;
  e.preventDefault();
  const axis = chip.dataset.axis as Axis | undefined;
  if (axis) { setCompare(chip.dataset.resonator ?? "", axis); return; }
  const pin = chip.dataset.pin;
  if (pin) {
    togglePin(pin);
    return;
  }
  const scoped = chip.dataset.scoped;
  if (scoped) { const s = filters.scoped.find((x) => scopedKey(x) === scoped); if (s) setScoped(s); return; }
  const name = chip.dataset.resonator;
  const kind = chip.dataset.kind as OptionKind | undefined;
  const map = name ? resonatorFilters : kind ? OPTION_FILTER_MAPS[kind] : undefined;
  const key = name ?? chip.dataset.value;
  const was = map && key ? map.get(key) : undefined;
  if (!map || !key || was === undefined) return;
  withRowCap(() => {
    map.delete(key);
    return () => map.set(key, was);
  });
};
document.addEventListener("click", removeChip);
document.addEventListener("contextmenu", removeChip);
document.addEventListener("click", (e) => {
  if (!(e.target as Element).closest(".clearall")) return;
  // every bubble goes with the filters, Clear Filters itself included, so the caret has nowhere
  // left to stand — back to the search bar, except on a touch screen, where focusing it throws the
  // on-screen keyboard up over the page (the same test `openingFocus` makes)
  if (!matchMedia("(pointer: coarse)").matches) focusAfter(null);
  withRowCap(() => {
    const maps = [resonatorFilters, ...(Object.values(OPTION_FILTER_MAPS) as Map<string, ResonatorFilter>[])];
    const kept = maps.map((map) => [...map]);
    const compares = AXES.map((axis) => [...filters[axis]]);
    const scoped = [...filters.scoped];
    for (const map of maps) map.clear();
    for (const axis of AXES) filters[axis] = [];
    filters.scoped = [];
    return () => {
      maps.forEach((map, i) => { for (const [n, mode] of kept[i]!) map.set(n, mode); });
      AXES.forEach((axis, i) => { filters[axis] = compares[i]!; });
      filters.scoped = scoped;
    };
  });
});

// Clear Pins leaves the filters alone, and Clear Filters the pins
document.addEventListener("click", (e) => {
  if (!(e.target as Element).closest(".clearpins")) return;
  if (!matchMedia("(pointer: coarse)").matches) focusAfter(null);
  withRowCap(() => {
    const pins = [...pinnedRows];
    pinnedRows.clear();
    return () => {
      for (const key of pins) pinnedRows.add(key);
    };
  }, redrawPins);
});

/** A bubble's identity across the redraw its own removal starts — its dataset is what makes one,
 *  and the two Clear buttons have none of their own. */
const chipSig = (el: HTMLElement): string => (el.classList.contains("clearall") ? "clearall"
  : el.classList.contains("clearpins") ? "clearpins"
  : [el.dataset.axis, el.dataset.scoped, el.dataset.pin, el.dataset.kind, el.dataset.resonator,
    el.dataset.value].join("\0"));

/** Every bubble and both Clear buttons, in page order. */
const CHIP_RING = ".tcchips .rchip, .tcchips .clearall, .tcpins .rchip, .tcpins .clearpins";
/** The filter bar's own Tab ring: the search bar, then every bubble it has set, then Clear
 *  Filters, the pins and Clear Pins, and round again. */
const tabRing = (): HTMLElement[] => {
  const search = document.querySelector<HTMLElement>("#optionSearch");
  return search ? [search, ...document.querySelectorAll<HTMLElement>(CHIP_RING)] : [];
};
// Tab walks that ring — from the bar with nothing to walk in it (the hits come first, see below),
// from a bubble, or with nothing focused at all, which lands on the search bar. From anywhere else
// it is left alone: a checkbox or the cost select keeps its own Tab, so the keyboard is never
// trapped in the bar. A ring of just the bar still swallows the press rather than letting it walk
// out of the page — there is nowhere else in the bar to be.
document.addEventListener("keydown", (e) => {
  if (e.key !== "Tab") return;
  const el = e.target as HTMLElement | null;
  if (el?.id === "optionSearch" && searchHits().length) return;
  const ring = tabRing();
  const at = el ? ring.indexOf(el) : -1;
  if (!ring.length || (at < 0 && el !== document.body)) return;
  e.preventDefault();
  ring[at < 0 ? (e.shiftKey ? ring.length - 1 : 0) : (at + (e.shiftKey ? -1 : 1) + ring.length) % ring.length]!.focus();
});

// The arrows walk the same ring as one axis — left/up back towards the search bar, right/down on
// towards Clear Filters — and stop at its ends rather than wrapping the way Tab does. An arrow
// pressed with nothing in the ring focused is the way in: it lands on the first bubble, or on the
// bar itself where no filter is set. In the bar the up/down pair belongs to the hits while there
// are any, and left/right to the caret while there is text for it to move through.
document.addEventListener("keydown", (e) => {
  const step = e.key === "ArrowLeft" || e.key === "ArrowUp" ? -1
    : e.key === "ArrowRight" || e.key === "ArrowDown" ? 1 : 0;
  if (!step || e.ctrlKey || e.metaKey || e.altKey || e.shiftKey) return;
  const ring = tabRing();
  if (!ring.length) return;
  const el = e.target as HTMLElement | null;
  const at = el ? ring.indexOf(el) : -1;
  if (at === 0) {
    const vertical = e.key === "ArrowUp" || e.key === "ArrowDown";
    if (vertical && searchHits().length) {
      e.preventDefault();
      cycleSearch(step);
      return;
    }
    if (!vertical && (el as HTMLInputElement).value) return;
  }
  // a field, a select or an editor keeps its own arrows, so the keyboard is never taken off them
  if (at < 0 && (el?.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(el?.tagName ?? ""))) return;
  e.preventDefault();
  ring[at < 0 ? Math.min(1, ring.length - 1) : Math.min(Math.max(at + step, 0), ring.length - 1)]!.focus();
});

// Enter or Backspace on a bubble takes it off and steps on to the one after it, or to the search
// bar where it was the last — so a run of them clears without reaching for the mouse.
// Both ask for the click themselves rather than leaving Enter to the button's own activation:
// that lands a tick later, and the booking of where the focus goes next raced the redraw.
document.addEventListener("keydown", (e) => {
  if ((e.key !== "Enter" && e.key !== "Backspace") || e.ctrlKey || e.metaKey || e.altKey) return;
  const chip = (e.target as Element).closest<HTMLElement>(".rchip");
  if (!chip) return;
  e.preventDefault();
  const ring = tabRing();
  const next = ring[ring.indexOf(chip) + 1];
  focusAfter(next?.classList.contains("rchip") ? chipSig(next) : null);
  chip.click();
});

// Enter anywhere else on the page puts the caret in the search bar, so a filter is always one
// keystroke away. Only from something that does nothing with Enter itself: a control that has its
// own meaning for it (a field, a menu item, a link) keeps it.
document.addEventListener("keydown", (e) => {
  if (e.key !== "Enter" || e.ctrlKey || e.metaKey || e.altKey) return;
  const el = e.target as HTMLElement | null;
  if (el && (["INPUT", "TEXTAREA", "SELECT", "BUTTON", "A"].includes(el.tagName) || el.isContentEditable)) return;
  const search = document.querySelector<HTMLInputElement>("#optionSearch");
  if (!search) return;
  e.preventDefault();
  focusSearch();
});

// In the search bar: Tab walks the hits (Shift+Tab back), Enter takes whichever it stopped on —
// the first while it has not been pressed. Tab is taken over outright, so the focus never leaves
// the bar mid-search; Escape or a click away is how the list is left.
document.addEventListener("keydown", (e) => {
  if ((e.target as HTMLElement).id !== "optionSearch") return;
  if (e.key === "Tab" && searchHits().length) {
    e.preventDefault();
    cycleSearch(e.shiftKey ? -1 : 1);
    return;
  }
  if (e.key !== "Enter") return;
  const hit = searchChoice();
  if (!hit) return;
  e.preventDefault();
  takeSearchHit(hit);
});
