/**
 * Banners: wuwalab's official hero or splash art for each resonator who has one, never a piece credited
 * to an artist (images/banners/<id>.webp, 1920 wide). Shown as tabs above the table while no filter is
 * set, and behind a team page as its backdrop.
 */
import { TEAMS, rowFromKey } from "./model.js";
import { keyOfTag, pageUrl } from "./hash.js";
import type { Member, Axis } from "../solve/solver.js";

/** Every resonator with art in images/banners/: by id, or by lowercase name until their id is known. */
export const BANNER_ART = new Set<number | string>(["anna", "lucielle", 1103, 1105, 1107, 1108, 1109, 1110, 1205,
  1206, 1207, 1208, 1209, 1210, 1211, 1212, 1301, 1304, 1306, 1308, 1309, 1311, 1312, 1406, 1407, 1409, 1410, 1411,
  1412, 1413, 1501, 1503, 1505, 1506, 1507, 1508, 1509, 1510, 1511, 1512, 1603, 1606, 1607, 1608, 1610]);

/** A tab under a banner, cut from the next strip of the same art: it shows the teams of `show` (resonator
 *  ids) with the banner's resonator compared on `compare`. */
export interface SubBanner { title: string; show: number[]; compare: Axis }
/** The banners while no filter is set, newest first: who, the line over their art, and the tabs
 *  beneath it. */
export const BANNERS: { id: number; title: string; subs?: SubBanner[] }[] = [
  { id: 1213, title: "Anna Calcs" },
  { id: 1513, title: "Lucielle Calcs" },
];

/** A resonator's banner art, by id or else by name, or null where they have none. */
export function bannerUrl(r: { id: number; name: string }): string | null {
  const key = BANNER_ART.has(r.id) ? r.id : BANNER_ART.has(r.name.toLowerCase()) ? r.name.toLowerCase() : null;
  return key === null ? null : `./images/banners/${key}.webp`;
}

/** Every resonator with an animated set in images/animated/<id>/: Spine 4.1 skel, atlas, texture pages,
 *  firstframe.webp, its idle's first frame as backdropanim.ts draws it over the backdrop's ground (captured off that
 *  player), and still.webp, the older setup-pose still, no longer shown. */
export const ANIMATED_ART = new Set<number>([1105, 1107, 1108, 1109, 1110, 1205, 1206, 1207, 1208, 1209, 1210, 1211,
  1212, 1302, 1304, 1305, 1306, 1308, 1311, 1312, 1404, 1407, 1409, 1410, 1411, 1412, 1413, 1505, 1506, 1507, 1508,
  1509, 1510, 1511, 1512, 1603, 1606, 1607, 1608, 1610]);

/** The art behind a team page for `members`: the first main DPS's, else the first member's with any, their
 *  animated set's first frame where they have one (detail.ts plays the set over it); null where none has art. */
export function backdropArt(members: Member[]): string | null {
  const art = members.filter((m) => ANIMATED_ART.has(m.loadout.resonator.id) || bannerUrl(m.loadout.resonator));
  const best = (art.find((m) => m.mainDps) ?? art[0])?.loadout.resonator;
  if (!best) return null;
  return ANIMATED_ART.has(best.id) ? `./images/animated/${best.id}/firstframe.webp` : bannerUrl(best);
}

/** Each team code's backdrop ("" for none), for team.html's head script to fetch before the CSS and
 *  the bundle load — kept by the team page itself and by every link into it, as it is pressed. */
const BACKDROP_KEY = "wuwa.backdrops";
export function keepBackdrop(code: string, art: string | null): void {
  try {
    const kept = JSON.parse(localStorage.getItem(BACKDROP_KEY) ?? "{}") as Record<string, string>;
    if (kept[code] === (art ?? "")) return;
    delete kept[code];
    kept[code] = art ?? "";
    // the 300 last kept, oldest out first
    const codes = Object.keys(kept);
    for (const old of codes.slice(0, Math.max(0, codes.length - 300))) delete kept[old];
    localStorage.setItem(BACKDROP_KEY, JSON.stringify(kept));
  } catch { /* no storage */ }
}

/** A link into a team page pressed: its art kept for the head script, and its fetch started now. */
export function stashBackdrop(href: string): void {
  const code = new URLSearchParams(new URL(href, location.href).hash.slice(1)).get("t");
  if (!code) return;
  // a code leaving its gear to a solve not yet to hand still names its team, ahead of the "-"
  const key = keyOfTag(code), members = rowFromKey(key)?.members ?? TEAMS[key.split("-")[0]!];
  if (!members) return;
  const art = backdropArt(members);
  keepBackdrop(code, art);
  if (art) new Image().src = art;
}

/** Keep the art of every team link as it is pressed: the main table's "view rotation" (`.gotodetail`)
 *  and any link into team.html (the Tier List's cards, the Value page's). Capture, ahead of the
 *  navigation the press goes on to make. */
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

/** A roster member of resonator `id` for each role they field, mdps first. */
export function rolesOfId(id: number): Member[] {
  const all = Object.values(TEAMS).flat().filter((m) => m.loadout.resonator.id === id);
  return [true, false].flatMap((main) => all.find((m) => m.mainDps === main) ?? []);
}
/** A roster member of resonator `id`, for their name, colour and filter tag: their mdps role where they have one. */
export const memberOfId = (id: number): Member | undefined => rolesOfId(id)[0];
