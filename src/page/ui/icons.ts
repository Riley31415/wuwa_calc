import { Sonata, Sonata1pc, Sonata2pc, Sonata3pc } from "../../engine/def/gear.js";
import type { Gear } from "../../engine/def/gear.js";
import { Resonator, Weapon, Mainslot } from "../../engine/def/resonator.js";
import type { Loadout } from "../../engine/def/loadout.js";
import { ALL_TEAMS } from "../../resonators/teams.js";

const UNKNOWN = "./assets/icon_unknown.webp";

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

const peebs = (): boolean => document.body.classList.contains("peebs");
function resonatorSrc(id: number, portrait: boolean, alt: boolean): string {
  if (peebs()) return `src="./assets/peebs/${id}${alt ? "_alt" : ""}.png"`;
  if (!portrait) return `src="./assets/resonators/${id}.webp"`;
  return `src="./assets/resonators/80/${id}.webp" `
    + `srcset="./assets/resonators/80/${id}.webp 1x, ./assets/resonators/160/${id}.webp 2x"`;
}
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
    } catch {}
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
  toggle.parentElement?.querySelector(".peebcredit")?.addEventListener("click", e => {
    if (!(e.target as Element).closest("a")) toggle.click();
  });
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
  if (!id) return imageOf(undefined, cls);
  return `<img class="${cls}" data-res="${id}"${alt ? " data-alt" : ""} data-portrait ${resonatorSrc(id, true, alt)}`
    + ` width="80" height="80" alt="" loading="lazy" decoding="async" `
      + `onerror="this.onerror=null;this.srcset='';this.src='${UNKNOWN}'">`;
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
