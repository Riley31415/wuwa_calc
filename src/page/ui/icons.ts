import { Sonata, Sonata1pc, Sonata2pc, Sonata3pc } from "../../engine/def/gear.js";
import type { Gear } from "../../engine/def/gear.js";
import { Resonator, Weapon, Mainslot } from "../../engine/def/resonator.js";
import type { Loadout } from "../../engine/def/loadout.js";
import { ALL_TEAMS } from "../../resonators/teams.js";
import { UNKNOWN, portrait, resonatorSrc } from "./portraits.js";

const dirOf = (g: Gear): string | null =>
  g instanceof Resonator ? "resonators" : g instanceof Weapon ? "weapons" : g instanceof Mainslot ? "echoes"
  : g instanceof Sonata || g instanceof Sonata1pc || g instanceof Sonata2pc || g instanceof Sonata3pc ? "sonatas"
    : null;

export const iconOf = (g: Gear | null | undefined): string => imageOf(g, "icon");
export const loadoutIcon = (l: Loadout): string => imageOf(l.resonator, "icon", l.useAltIcon);
function imageOf(g: Gear | null | undefined, cls: string, alt = false): string {
  const dir = g ? dirOf(g) : null;
  if (!dir) return "";
  if (g!.id && dir === "resonators") {
    return `<img class="${cls}" data-res="${g!.id}"${alt ? " data-alt" : ""} ${resonatorSrc(g!.id, false, alt)} `
      + `alt="" loading="lazy" `
      + `decoding="async" onerror="this.onerror=null;this.srcset='';this.src='${UNKNOWN}'">`;
  }
  const src = g!.id ? `./assets/${dir}/${g!.id}.webp` : UNKNOWN;
  return `<img class="${cls}" src="${src}" alt="" loading="lazy" decoding="async" `
    + `onerror="this.onerror=null;this.src='${UNKNOWN}'">`;
}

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

export const iconNamed = (name: string, cls = "icon"): string => imageOf(gearNamed().get(name), cls);
export function portraitNamed(name: string, cls: string, alt = false): string {
  const id = gearNamed().get(name)?.id;
  return id ? portrait(id, cls, alt) : imageOf(undefined, cls);
}
export const ICON_SLOT = `<span class="icon"></span>`;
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
export const echoLabelHtml = (label: string, esc: (s: string) => string): string =>
  label.split(" + ").map((part) => iconNamed(part) + esc(part)).join(" + ");
