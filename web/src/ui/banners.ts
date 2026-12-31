import { TEAMS, rowFromKey } from "../model.js";
import { keyOfTag, pageUrl } from "../state/hash.js";
import type { Member } from "../game/picks.js";

const BANNER_ART = new Set<number>([1102, 1104, 1105, 1107, 1108, 1109, 1110, 1203, 1205, 1206, 1207, 1208, 1209, 1210,
  1211, 1212, 1213, 1301, 1302, 1304, 1305, 1306, 1308, 1309, 1311, 1312, 1404, 1405, 1406, 1407, 1409, 1410, 1411,
  1412, 1413, 1501, 1503, 1505, 1506, 1507, 1508, 1509, 1510, 1511, 1512, 1513, 1603, 1604, 1606, 1607, 1608, 1610]);

const STATIC_BANNER = new Set<number>([1104, 1203, 1405, 1503]);
const ROVERS = new Set<number>([1309, 1406, 1501, 1604]);

export function bannerLayers(id: number): string[] {
  if (ROVERS.has(id)) return ["./assets/webp/banners/alt/rover.webp"];
  return STATIC_BANNER.has(id) ? ["art", "backdrop"].map((layer) => `./assets/webp/banners/static/${id}/${layer}.webp`)
    : [`./assets/webp/banners/drip/${id}.webp`];
}

export function previewUrls(r: { id: number | string }): [scale: number, url: string][] {
  return [1, 1.5, 2].map((x) => [x, `./assets/webp/banners/preview/${r.id}@${x}x.webp`]);
}

type Place = readonly [x: number, y: number, w: number, a: number];
export const ANIMATED_ART = new Map<number, Place>([
  [1105, [0.185, -0.2182, 0.7347, 1.7778]], [1107, [0.2029, -0.1329, 0.7311, 1.7778]],
  [1108, [0.1983, -0.1352, 0.7283, 1.7778]], [1109, [0.2241, -0.325, 0.807, 1.7778]],
  [1110, [0.2365, -0.2296, 0.777, 1.7778]], [1205, [0.0317, -0.5217, 0.9427, 1.7778]],
  [1206, [0.2194, -0.2565, 0.7854, 1.7778]], [1207, [0.1041, -0.3502, 0.969, 1.7778]],
  [1208, [0.0848, -0.3545, 1.0571, 1.7778]], [1209, [0.0939, -0.52, 1.1511, 1.7778]],
  [1210, [0.007, -0.4708, 1.2799, 1.7778]], [1211, [0.1208, -0.2258, 0.9074, 1.7778]],
  [1212, [0.1626, -0.2152, 0.8459, 1.7778]], [1213, [0.0672, -0.5492, 1.1595, 1.7778]],
  [1302, [0.1115, -0.1534, 0.7828, 1.7778]], [1304, [0.0034, -0.2775, 0.9847, 1.7778]],
  [1305, [0.1453, -0.3068, 0.8602, 1.7778]], [1306, [0.128, -0.3771, 0.9614, 1.7778]],
  [1308, [0.1303, -0.5078, 0.9331, 1.7778]], [1311, [0.2199, -0.1575, 0.7791, 1.7778]],
  [1312, [0.1618, -0.1191, 0.8863, 1.7778]], [1404, [0.2139, -0.2347, 0.8139, 1.7778]],
  [1407, [0.185, -0.179, 0.7822, 1.7778]], [1409, [0.1159, -0.3515, 1.01, 1.7778]],
  [1410, [0.2233, -0.2792, 0.7866, 1.7778]], [1411, [0.0789, -0.4708, 1.0738, 1.7778]],
  [1412, [0.2317, -0.2985, 0.7685, 1.7778]], [1413, [0.1895, -0.191, 0.8288, 1.7778]],
  [1505, [0.1045, -0.2707, 0.8573, 1.7778]], [1506, [0.1844, -0.3447, 0.8683, 1.7778]],
  [1507, [0.0757, -0.2809, 0.8526, 1.7778]], [1508, [0.1033, -0.5974, 1.0659, 1.7778]],
  [1509, [0.1551, -0.3558, 0.9018, 1.7778]], [1510, [0.24, -0.1737, 0.7377, 1.7778]],
  [1511, [0.2129, -0.3802, 0.9285, 1.7778]], [1512, [0.1788, -0.1879, 0.8648, 1.7778]],
  [1513, [0.1642, -0.3259, 0.9811, 1.7778]], [1603, [-0.0014, -0.359, 1.0108, 1.7778]],
  [1606, [0.2484, -0.134, 0.7125, 1.7778]], [1607, [0.1438, -0.3528, 0.9587, 1.7778]],
  [1608, [0.0508, -0.2304, 0.9393, 1.7778]], [1610, [0.2191, -0.2132, 0.7645, 1.7778]],
]);

// an outfit's set, played only for a resonator with none of their own
export const SKIN_ART = new Map<number, Place>([[1102, [0.0505, -0.3452, 0.8992, 2.5361]]]);

function setOf(id: number): Backdrop["set"] {
  const own = ANIMATED_ART.get(id), at = own ?? SKIN_ART.get(id);
  return at ? { dir: `./assets/webp/banners/${own ? "animated" : "skins"}/${id}/`, at } : null;
}

const BANNER_FOCUS = new Map<number, number>([[1104, 0.612], [1203, 0.666], [1405, 0.672], [1503, 0.685]]);

export function bannerFocus(id: number): number {
  const at = setOf(id)?.at;
  return at ? at[0]! + at[2]! / 2 : BANNER_FOCUS.get(id) ?? 0.5;
}

export interface Backdrop { art: string[]; focus: number; set: { dir: string; at: readonly number[] } | null }

export function backdropArt(members: Member[]): Backdrop | null {
  const has = members.filter((m) => BANNER_ART.has(m.loadout.resonator.id));
  const best = (has.find((m) => m.mainDps) ?? has.find((m) => !SKIN_ART.has(m.loadout.resonator.id)) ?? has[0])?.loadout
    .resonator;
  if (!best) return null;
  const set = setOf(best.id), focus = bannerFocus(best.id);
  return set ? { art: [`${set.dir}plate.webp`], focus, set }
    : { art: bannerLayers(best.id), focus, set: null };
}

const BANNERS_KEY = "wuwa.banners";
const bannersOff = (): boolean => {
  try { return localStorage.getItem(BANNERS_KEY) === "off"; }
  catch { return false; }
};
export function wireBannerToggle(redraw: () => void): void {
  const toggle = document.getElementById("bannerToggle")!;
  const set = (on: boolean): void => {
    toggle.setAttribute("aria-checked", String(on));
    document.body.classList.toggle("nobanners", !on);
  };
  set(!bannersOff());
  toggle.addEventListener("click", () => {
    const on = toggle.getAttribute("aria-checked") !== "true";
    set(on);
    try {
      localStorage.setItem(BANNERS_KEY, on ? "on" : "off");
    } catch {}
    redraw();
  });
}

const BACKDROP_KEY = "wuwa.bannerlayers";
export function keepBackdrop(code: string, backdrop: Backdrop | null): void {
  try {
    const kept = JSON.parse(localStorage.getItem(BACKDROP_KEY) ?? "{}") as Record<string, Backdrop | null>;
    if (JSON.stringify(kept[code]) === JSON.stringify(backdrop)) return;
    delete kept[code];
    kept[code] = backdrop;
    const codes = Object.keys(kept);
    for (const old of codes.slice(0, Math.max(0, codes.length - 300))) delete kept[old];
    localStorage.setItem(BACKDROP_KEY, JSON.stringify(kept));
  } catch {}
}

function stashBackdrop(href: string): void {
  const code = new URLSearchParams(new URL(href, location.href).hash.slice(1)).get("t");
  if (!code) return;
  const key = keyOfTag(code), members = rowFromKey(key)?.members ?? TEAMS[key.split("-")[0]!];
  if (!members) return;
  const backdrop = backdropArt(members);
  keepBackdrop(code, backdrop);
  if (bannersOff()) return;
  for (const src of backdrop?.art ?? []) new Image().src = src;
  if (backdrop?.set) new Image().src = `${backdrop.set.dir}firstframe.webp`;
}

export function watchTeamLinks(): void {
  addEventListener("pointerdown", (e) => {
    const target = e.target as Element | null;
    const row = target?.closest?.<HTMLElement>(".gotodetail[data-team]");
    if (row) {
      stashBackdrop(pageUrl(row.dataset.team!));
      return;
    }
    const link = target?.closest?.<HTMLAnchorElement>("a[href]");
    if (link && /(^|\/)team(\.html)?#/.test(link.getAttribute("href") ?? "")) stashBackdrop(link.href);
  }, true);
}

export function rolesOfId(id: number): Member[] {
  const all = Object.values(TEAMS).flat().filter((m) => m.loadout.resonator.id === id);
  return [true, false].flatMap((main) => all.find((m) => m.mainDps === main) ?? []);
}
