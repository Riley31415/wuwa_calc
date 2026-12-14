/**
 * Resonator portraits and weapon art (wuwalab.com), echo previews and sonata emblems (nanoka.cc): each
 * Gear's image is res/<kind>/<its id>.webp, shown before a name everywhere but the action log. A piece
 * with no id, or no file under it (a custom kit or weapon), shows res/icon_unknown.webp.
 */
import { Sonata, Sonata1pc, Sonata2pc, Sonata3pc } from "../../engine/def/gear.js";
import type { Gear } from "../../engine/def/gear.js";
import { Resonator, Weapon, Mainslot } from "../../engine/def/resonator.js";
import type { Loadout } from "../../engine/def/loadout.js";
import { ALL_TEAMS } from "../../resonators/teams.js";

const UNKNOWN = "./res/icon_unknown.webp";

/** The res/ folder a Gear's kind keeps its pictures in, null for a kind with none. */
const dirOf = (g: Gear): string | null =>
  g instanceof Resonator ? "resonators" : g instanceof Weapon ? "weapons" : g instanceof Mainslot ? "echoes"
  : g instanceof Sonata || g instanceof Sonata1pc || g instanceof Sonata2pc || g instanceof Sonata3pc ? "sonatas"
    : null;

/** `g`'s image as an inline `<img class="icon">` (or `cls`) — the question mark where it has none — or ""
 *  for a kind that has no pictures. */
export const iconOf = (g: Gear | null | undefined): string => imageOf(g, "icon");
/** A loadout's resonator icon, its `_alt` peeb where the loadout asks (`Loadout.useAltIcon`). */
export const loadoutIcon = (l: Loadout): string => imageOf(l.resonator, "icon", l.useAltIcon);
function imageOf(g: Gear | null | undefined, cls: string, alt = false): string {
  const dir = g ? dirOf(g) : null;
  if (!dir) return "";
  if (g!.id && dir === "resonators") {
    return `<img class="${cls}" data-res="${g!.id}"${alt ? " data-alt" : ""} ${resonatorSrc(g!.id, false, alt)} `
      + `alt="" loading="lazy" `
      + `decoding="async" onerror="this.onerror=null;this.srcset='';this.src='${UNKNOWN}'">`;
  }
  const src = g!.id ? `./res/${dir}/${g!.id}.webp` : UNKNOWN;
  return `<img class="${cls}" src="${src}" alt="" loading="lazy" decoding="async" `
    + `onerror="this.onerror=null;this.src='${UNKNOWN}'">`;
}

/* ------------------------------------------------------------------------------ peeb icons */

/** Peeb mode: every resonator drawn as their peeb (res/peebs, by @yumetheyumyum) rather than their art.
 *  The body's `peebs`, which each page's own head script sets from localStorage before the first paint. */
// not by @yumetheyumyum: artist unknown 1206, 1207, 1409 (+_alt), 1410, 1506 (+_alt), 1508, 1508_alt_alt;
// artist account deleted 1209, 1210, 1412, iris
const peebs = (): boolean => document.body.classList.contains("peebs");
/** A resonator's src (and srcset) in the mode the page is in; `portrait` the 80px copies (`portraitNamed`),
 *  `alt` the peeb's `_alt` picture (only peebs have one). */
function resonatorSrc(id: number, portrait: boolean, alt: boolean): string {
  if (peebs()) return `src="./res/peebs/${id}${alt ? "_alt" : ""}.png"`;
  if (!portrait) return `src="./res/resonators/${id}.webp"`;
  return `src="./res/resonators/80/${id}.webp" `
    + `srcset="./res/resonators/80/${id}.webp 1x, ./res/resonators/160/${id}.webp 2x"`;
}
/** The switch at the nav's right end (`#peebToggle`): every resonator on the page swapped in place, then
 *  `redraw` for whatever the page holds as markup. */
export function wirePeebToggle(redraw: () => void): void {
  const toggle = document.getElementById("peebToggle");
  if (!toggle) return;
  toggle.setAttribute("aria-checked", String(peebs()));
  toggle.addEventListener("click", () => {
    const on = !peebs();
    document.body.classList.toggle("peebs", on);
    toggle.setAttribute("aria-checked", String(on));
    try {
      localStorage.setItem("wuwa.peebs", on ? "on" : "off");
    } catch {
      // no storage: the switch holds for this page only
    }
    for (const img of document.querySelectorAll<HTMLImageElement>("img[data-res]")) {
      const tpl = document.createElement("template");
      tpl.innerHTML = `<img ${resonatorSrc(+img.dataset.res!, img.hasAttribute("data-portrait"),
        img.hasAttribute("data-alt"))}>`;
      const fresh = tpl.content.firstElementChild as HTMLImageElement;
      img.onerror = () => {
        img.onerror = null;
        img.srcset = "";
        img.src = UNKNOWN;
      };
      img.srcset = fresh.getAttribute("srcset") ?? "";
      img.src = fresh.getAttribute("src")!;
    }
    redraw();
  });
  // the credit beside it presses the switch too, all but its link
  toggle.parentElement?.querySelector(".peebcredit")?.addEventListener("click", e => {
    if (!(e.target as Element).closest("a")) toggle.click();
  });
}

/** Every resonator, weapon (each rank's name and the bare one), mainslot and set piece the roster
 *  fields, by name — for the cells and chips that carry only a name. Built on first use. */
let named: Map<string, Gear> | null = null;
function gearNamed(): Map<string, Gear> {
  if (named) return named;
  named = new Map();
  const add = (g: Gear | null | undefined, name = g?.name): void => {
    if (g && name && !named!.has(name)) named!.set(name, g);
  };
  for (const { loadouts } of ALL_TEAMS) for (const l of loadouts) {
    add(l.resonator);
    for (const w of l.refinements.flat()) {
      add(w);
      add(w, w.name.replace(/ R\d$/, ""));
    }
    for (const e of l.echoLoadouts) {
      add(e.mainslot);
      for (const g of e.sets) add(g);
    }
  }
  return named;
}

/** The image of whatever the roster fields under `name`, or "". */
export const iconNamed = (name: string, cls = "icon"): string => imageOf(gearNamed().get(name), cls);
/** A resonator's portrait at 80px, from copies pre-shrunk to 80 and 160 (res/resonators/80, /160)
 *  so neither a 1x nor a 2x screen resamples it much; the question mark where they have none. `alt` as
 *  `loadoutIcon`'s. */
export function portraitNamed(name: string, cls: string, alt = false): string {
  const id = gearNamed().get(name)?.id;
  if (!id) return imageOf(undefined, cls);
  return `<img class="${cls}" data-res="${id}"${alt ? " data-alt" : ""} data-portrait ${resonatorSrc(id, true, alt)}`
    + ` width="80" height="80" alt="" loading="lazy" decoding="async" `
      + `onerror="this.onerror=null;this.srcset='';this.src='${UNKNOWN}'">`;
}
/** An icon's blank space, for a row that only sizes columns (table.ts's ghost row). */
export const ICON_SLOT = `<span class="icon"></span>`;
/** A weapon's art off a filter tag ("Changli S1 Blazing Brilliance R1"): the longest weapon name the
 *  tag ends on, its rank aside. */
export function weaponIconByName(tag: string): string {
  const bare = tag.replace(/ R\d$/, "");
  let best: Gear | undefined, len = 0;
  for (const [name, g] of gearNamed()) {
    if (g instanceof Weapon && name.length > len && (bare === name || bare.endsWith(` ${name}`))) {
      best = g;
      len = name.length;
    }
  }
  return iconOf(best);
}
/** An echo pick's label ("Set 5pc + Mainslot") escaped, each part behind its own image. */
export const echoLabelHtml = (label: string, esc: (s: string) => string): string =>
  label.split(" + ").map((part) => iconNamed(part) + esc(part)).join(" + ");
