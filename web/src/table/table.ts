import { app, focusAfterDraw, focusAfter, setScoped, setCompare, withRowCap, togglePin, setFilter, redrawPins } from "./tableactions.js";
import { resetWindow, toggleHue, drawWindow, comparisonTable, setBaseline, personalOpen } from "./tableview.js";
import { clearPops } from "../ui/dom.js";
import { fitSide } from "../ui/sidefit.js";
import { syncHash } from "../state/hash.js";
import { scopedKey, axisOpen, AXES } from "../game/picks.js";
import type { Axis, TeamCost } from "../game/picks.js";
import { filters, visibleRows, resonatorFilters, OPTION_FILTER_MAPS, comparable, memberBare, tagText, MATRIX_RESONATORS, pinnedRows } from "../model.js";
import type { ResonatorFilter, OptionKind } from "../model.js";
import { focusSearch, clearSearch, searchHits, searchChoice, cycleSearch, drawSearch, AXIS_LABEL, scopedLabel } from "./filterbar.js";
import type { SearchKind, SearchHit } from "./filterbar.js";
import { drawKeeping, teamMode, setTeamMode } from "../ui/options.js";
import { addFooter } from "../ui/footer.js";
import { cellRun, MENU_AXES, buildAxisItem, scopedItems, rankItems, showMenu } from "./tablemenus.js";
import type { MenuItem } from "./tablemenus.js";
import { clearBlock } from "./tableblock.js";
import { overlay } from "../state/loading.js";
import { syncPageError } from "../ui/errors.js";


let tableScrollTop = 0;
export const rememberTableScroll = (): void => {
  if (app.querySelector(".tgrid")) tableScrollTop = app.querySelector("main")?.scrollTop ?? 0;
};

// Loading redraws the table several times, so the search bar keeps focus until the first input.
// Never on a touch screen, where focusing it opens the keyboard
let openingFocus = !matchMedia("(pointer: coarse)").matches;
for (const type of ["pointerdown", "keydown", "wheel"]) {
  addEventListener(type, () => { openingFocus = false; }, { capture: true, once: true });
}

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
    if (document.querySelector<HTMLInputElement>("#optionSearch")?.value.trim()) drawSearch();
    return;
  }
  sideDrawn = sig;
  drawKeeping(app, html);
  addFooter(app);
}

const scrollWired = new WeakSet<HTMLElement>();

export function renderComparison(): void {
  clearPops();
  const scrollTop = app.querySelector(".tgrid") ? (app.querySelector("main")?.scrollTop ?? 0) : tableScrollTop;
  clearBlock();
  drawPage(comparisonTable(visibleRows));
  syncPageError();
  const row = app.querySelector(".tcsearchrow");
  if (row && overlay.parentElement !== row) {
    row.append(overlay);
  }
  app.className = "";
  resetWindow();
  fitSide();
  drawWindow(true, scrollTop);
  const main = app.querySelector("main")!;
  main.scrollTop = scrollTop;
  if (openingFocus && focusAfterDraw === undefined) focusAfter(null);
  const back = focusAfterDraw;
  focusAfter(undefined);
  if (back !== undefined) {
    const chip = back === null ? undefined
      : [...app.querySelectorAll<HTMLElement>(CHIP_RING)].find((el) => chipSig(el) === back);
    if (chip) chip.focus({ preventScroll: true }); else focusSearch();
  }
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
document.addEventListener("click", (e) => {
  const slot = (e.target as Element).closest<HTMLElement>(".c.slothead")?.dataset.slot;
  if (slot === undefined) return;
  personalOpen[Number(slot)] = !personalOpen[Number(slot)];
  renderComparison();
});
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
    const was = filters.cost;
    filters.cost = select.value as TeamCost;
    return () => {
      filters.cost = was;
      select.value = was;
    };
  });
});
document.addEventListener("click", (e) => {
  const on = (e.target as Element).closest<HTMLElement>(".seg [data-matrix]")?.dataset.matrix === "on";
  if (!(e.target as Element).closest(".seg [data-matrix]") || on === filters.matrix.length > 0) return;
  withRowCap(() => {
    const was = filters.matrix;
    filters.matrix = on ? [...MATRIX_RESONATORS] : [];
    return () => { filters.matrix = was; };
  });
});
const openNameMenu = (el: HTMLElement, x: number, y: number): void => {
  const resonator = el.dataset.resonator ?? "";
  const row = cellRun(el, resonator);
  const compareItem = (axis: Axis): MenuItem => ({
    label: `${filters[axis].includes(resonator) ? "Stop comparing" : "Compare"} ${resonator} `
      + `${AXIS_LABEL[axis].toLowerCase()}`,
    run: () => setCompare(resonator, axis),
  });
  const who = row ? memberBare(row.run.members[row.pos]!) : resonator;
  const items: MenuItem[] = [
    ...(resonatorFilters.get(who) === "include" ? [] : [{
      label: `Show ${tagText(who)} teams`,
      run: () => setFilter(resonatorFilters, who, "include"),
      alt: () => setFilter(resonatorFilters, who, "exclude"),
    }]),
    { label: `Hide ${tagText(who)} teams`, run: () => setFilter(resonatorFilters, who, "exclude") },
    ...MENU_AXES.flatMap((axis) => (comparable(resonator, axis) ? [axis === "sequences" || axis === "weapons"
      ? buildAxisItem(resonator, axis, row) : compareItem(axis)] : [])),
    ...(comparable(resonator, "substats") ? [compareItem("substats")] : []),
    ...(el.dataset.sequence ? scopedItems(resonator, "sequence", el.dataset.seqGate ?? "")
      .sort((a, b) => AXES.indexOf(a.axis) - AXES.indexOf(b.axis)) : []),
    ...(row && !axisOpen(row.run.members[row.pos]!, filters, "weapons") ? rankItems(row.run, row.pos) : []),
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
document.addEventListener("click", openNameMenuAt);
document.addEventListener("contextmenu", openNameMenuAt);

const optionPick = (e: Event): [OptionKind | "weapon", string] | undefined => {
  const el = (e.target as Element).closest<HTMLElement>(".c.option");
  const kind = el?.dataset.kind as OptionKind | "weapon" | undefined;
  const value = el?.dataset.value;
  return kind && value ? [kind, value] : undefined;
};
const openOptionMenu = (e: MouseEvent): void => {
  const pick = optionPick(e);
  if (!pick) return;
  e.preventDefault();
  const [x, y] = [e.clientX, e.clientY];
  const [kind, key] = pick;
  const el = (e.target as Element).closest<HTMLElement>(".c.option")!;
  const resonator = el.dataset.resonator ?? "";
  const row = cellRun(el, resonator);
  const base = kind === "weapon" ? key.replace(/ R\d$/, "") : key;
  const ranked = kind === "weapon" && (filters.refines.includes(resonator)
    || filters.scoped.some((s) => s.resonator === resonator && s.axis === "refines"));
  const axis = kind === "weapon" ? "weapons" : "echoes";
  const word = kind === "weapon" ? "weapons" : "sonatas";
  const items: MenuItem[] = [
    ...(kind === "weapon" ? [] : [
      { label: `Show only ${key}`, run: () => setFilter(OPTION_FILTER_MAPS[kind], key, "include"),
        alt: () => setFilter(OPTION_FILTER_MAPS[kind], key, "exclude") },
      { label: `Hide ${key}`, run: () => setFilter(OPTION_FILTER_MAPS[kind], key, "exclude") },
    ]),
    ...(resonator && kind === "weapon" ? scopedItems(resonator, "weapon", base).flatMap((it) =>
      (it.axis === "refines" && row ? rankItems(row.run, row.pos) : [it])) : []),
    ...(resonator && ranked ? scopedItems(resonator, "weaponRank", key) : []),
    ...(resonator && kind === "echo" ? scopedItems(resonator, "echo", key) : []),
    ...(filters[axis].includes(resonator) ? [{ label: `Stop comparing ${word}`, run: () => setCompare(resonator,
      axis) }] : []),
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
const takeSearchHit = (hit: SearchHit): void => {
  const coarse = matchMedia("(pointer: coarse)").matches;
  clearSearch();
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

const chipSig = (el: HTMLElement): string => (el.classList.contains("clearall") ? "clearall"
  : el.classList.contains("clearpins") ? "clearpins"
  : [el.dataset.axis, el.dataset.scoped, el.dataset.pin, el.dataset.kind, el.dataset.resonator,
    el.dataset.value].join("\0"));

const CHIP_RING = ".tcchips .rchip, .tcchips .clearall, .tcpins .rchip, .tcpins .clearpins";
const tabRing = (): HTMLElement[] => {
  const search = document.querySelector<HTMLElement>("#optionSearch");
  return search ? [search, ...document.querySelectorAll<HTMLElement>(CHIP_RING)] : [];
};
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
  if (at < 0 && (el?.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(el?.tagName ?? ""))) return;
  e.preventDefault();
  ring[at < 0 ? Math.min(1, ring.length - 1) : Math.min(Math.max(at + step, 0), ring.length - 1)]!.focus();
});

// Clicks by hand: the button's own Enter activation comes later and races the redraw's focus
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

document.addEventListener("keydown", (e) => {
  if (e.key !== "Enter" || e.ctrlKey || e.metaKey || e.altKey) return;
  const el = e.target as HTMLElement | null;
  if (el && (["INPUT", "TEXTAREA", "SELECT", "BUTTON", "A"].includes(el.tagName) || el.isContentEditable)) return;
  const search = document.querySelector<HTMLInputElement>("#optionSearch");
  if (!search) return;
  e.preventDefault();
  focusSearch();
});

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
