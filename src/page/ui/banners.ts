/**
 * Banners: wuwalab's official hero or splash art for each resonator who has one, never a piece credited
 * to an artist (res/banners/<id>.webp, 1920 wide). Shown as tabs above the table while no filter is
 * set, and behind a team page as its backdrop.
 */
import { TEAMS, rowFromKey } from "../model.js";
import { keyOfTag, pageUrl } from "../state/hash.js";
import type { Member, Axis } from "../../solve/solver.js";

/** Every resonator with art in res/banners/<id>.webp. */
const BANNER_ART = new Set<number>([1104, 1105, 1107, 1108, 1109, 1110, 1203, 1205, 1206, 1207, 1208, 1209, 1210, 1211,
  1212, 1213, 1301, 1302, 1304, 1305, 1306, 1308, 1309, 1311, 1312, 1404, 1405, 1406, 1407, 1409, 1410, 1411, 1412,
  1413, 1501, 1503, 1505, 1506, 1507, 1508, 1509, 1510, 1511, 1512, 1513, 1603, 1606, 1607, 1608, 1610]);

/** A tab under a banner, cut from the next strip of the same art: it shows the teams of `show` (resonator
 *  ids) with the banner's resonator compared on `compare`. */
interface SubBanner { title: string; show: number[]; compare: Axis }
/** The banners while no filter is set, newest first: who, the line over their art, and the tabs
 *  beneath it. */
export const BANNERS: { id: number; title: string; subs?: SubBanner[] }[] = [
  { id: 1213, title: "Anna Calcs" },
  { id: 1513, title: "Lucielle Calcs" },
];

/** A resonator's banner art, or null where they have none. */
export function bannerUrl(r: { id: number }): string | null {
  return BANNER_ART.has(r.id) ? `./res/banners/${r.id}.webp` : null;
}

/** Every resonator with an animated set in res/animated/<id>/, and where its stage (the square it draws in) sits on
 *  their banner (tools/banners/setup.py fit): its left and top over the banner's width and height, its side over the
 *  banner's width, and the banner's width over its height. The set: Spine 4.1 skel, atlas and texture pages,
 *  plate.webp (the banner with the set painted out, to play it over), firstframe.webp (its idle's first frame as
 *  backdropanim.ts draws it over the plate); the fit is made with its setup-pose still (tools/banners/still/<id>.webp).
 *  docs/banners.md has how a set is added. */
export const ANIMATED_ART = new Map<number, readonly [number, number, number, number]>([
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

/** Where the subject's centre sits across a banner with no animated set, over its width: the convene character
 *  layer's alpha centroid (docs/banners.md). Unlisted: the middle. A set's banner centres on its stage. */
const BANNER_FOCUS = new Map<number, number>([[1104, 0.612], [1203, 0.666], [1405, 0.672], [1503, 0.685]]);

/** Where the subject's centre sits across `id`'s banner, over its width: its set's stage centre, else its focus. */
export function bannerFocus(id: number): number {
  const at = ANIMATED_ART.get(id);
  return at ? at[0]! + at[2]! / 2 : BANNER_FOCUS.get(id) ?? 0.5;
}

/** A team page's backdrop: its art, where its subject's centre sits across it (over its width: index.css frames on
 *  it), and the set played over it (its folder, and its stage on the art). */
export interface Backdrop { art: string; focus: number; set: { dir: string; at: readonly number[] } | null }

/** The backdrop for `members`: the first main DPS's, else the first member's with art. Their set's plate with the set
 *  over it where they have one, else their banner; null where none has a banner. */
export function backdropArt(members: Member[]): Backdrop | null {
  const has = members.filter((m) => bannerUrl(m.loadout.resonator));
  const best = (has.find((m) => m.mainDps) ?? has[0])?.loadout.resonator;
  if (!best) return null;
  const at = ANIMATED_ART.get(best.id), dir = `./res/animated/${best.id}/`;
  const focus = bannerFocus(best.id);
  return at ? { art: `${dir}plate.webp`, focus, set: { dir, at } } : { art: bannerUrl(best)!, focus, set: null };
}

/** Each team code's backdrop (null for none), for team.html's head script to fetch and put up before the CSS and
 *  the bundle load — kept by the team page itself and by every link into it, as it is pressed. */
const BACKDROP_KEY = "wuwa.backdrops";
export function keepBackdrop(code: string, backdrop: Backdrop | null): void {
  try {
    const kept = JSON.parse(localStorage.getItem(BACKDROP_KEY) ?? "{}") as Record<string, Backdrop | null>;
    if (JSON.stringify(kept[code]) === JSON.stringify(backdrop)) return;
    delete kept[code];
    kept[code] = backdrop;
    // the 300 last kept, oldest out first
    const codes = Object.keys(kept);
    for (const old of codes.slice(0, Math.max(0, codes.length - 300))) delete kept[old];
    localStorage.setItem(BACKDROP_KEY, JSON.stringify(kept));
  } catch { /* no storage */ }
}

/** A link into a team page pressed: its backdrop kept for the head script, and its images' fetch started now. */
function stashBackdrop(href: string): void {
  const code = new URLSearchParams(new URL(href, location.href).hash.slice(1)).get("t");
  if (!code) return;
  // a code leaving its gear to a solve not yet to hand still names its team, ahead of the "-"
  const key = keyOfTag(code), members = rowFromKey(key)?.members ?? TEAMS[key.split("-")[0]!];
  if (!members) return;
  const backdrop = backdropArt(members);
  keepBackdrop(code, backdrop);
  if (backdrop) new Image().src = backdrop.art;
  if (backdrop?.set) new Image().src = `${backdrop.set.dir}firstframe.webp`;
}

/** Keep the art of every team link as it is pressed: the main table's "view rotation" (`.gotodetail`)
 *  and any link into team.html (the Tier List's cards). Capture, ahead of the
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
