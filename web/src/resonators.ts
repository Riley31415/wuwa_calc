import { KITLESS } from "./game/catalog.js";
import type { Resonator } from "./game/catalog.js";
import { Attribute, Rarity } from "./game/stats.js";
import { TEAMS, memberBare } from "./model.js";
import { applyHash, syncHash, resonatorUrl } from "./state/hash.js";
import { slideEnd } from "./state/slide.js";
import { previewUrls, rolesOfId } from "./ui/banners.js";
import { esc } from "./ui/dom.js";
import { selectTab, tabButtons } from "./ui/tabs.js";
import { wireSiteMenu } from "./ui/sitemenu.js";

type Listed = Pick<Resonator, "id" | "name" | "altName" | "color" | "element" | "release" | "tier">;
interface Unreleased { id: string; name: string; color: string; release: number }
type Shown = Listed | Unreleased;

const UNRELEASED: Unreleased[] = [
  { id: "amethyst", name: "Amethyst", color: "#7cc8e0", release: 4.11 },
  { id: "cairn", name: "Cairn", color: "#c04a52", release: 4.11 },
  { id: "gordia", name: "Gordia", color: "#c8485c", release: 4.21 },
  { id: "iya", name: "I.YA", color: "#7ab8f0", release: 4.21 },
  { id: "april", name: "April", color: "#e8a08c", release: 4.31 },
  { id: "simulsys", name: "Simulsys", color: "#d8bc80", release: 4.31 },
];

const REGIONS = [
  { name: "New Federation", from: 4.0 },
  { name: "Mengzhou", from: 3.5 },
  { name: "Lahai-Roi", from: 3.0 },
  { name: "Septimont", from: 2.4 },
  { name: "Rinascita", from: 2.0 },
  { name: "Huanglong", from: 1.0 },
];

const ATTRIBUTES = new Map([
  ["Glacio", Attribute.Glacio], ["Fusion", Attribute.Fusion], ["Electro", Attribute.Electro],
  ["Aero", Attribute.Aero], ["Spectro", Attribute.Spectro], ["Havoc", Attribute.Havoc],
]);

const isRover = (r: Listed): boolean => r.name.endsWith("Rover");
const isStandard = (r: Listed): boolean => r.release === 1 && r.tier !== Rarity.Limited && !isRover(r);
const kits = new Set<Listed>(Object.values(TEAMS).flat().map((m) => m.loadout.resonator));
const resonators = [...kits, ...KITLESS]
  .sort((a, b) => b.release - a.release || a.name.localeCompare(b.name));

const regional: Shown[] = [...UNRELEASED, ...resonators.filter((r) => !isStandard(r))]
  .sort((a, b) => b.release - a.release);
const standard = resonators.filter(isStandard);
const fiveStars = standard.filter((r) => r.tier !== Rarity.FreeS6);
const fourStars = standard.filter((r) => r.tier === Rarity.FreeS6);

function bannerOf(r: Shown): string {
  const name = esc("altName" in r && r.altName || r.name), urls = previewUrls(r);
  // absolute: a url() in a custom property resolves against the stylesheet, not the page
  const set = urls.map(([scale, url]) => `url('${new URL(url, document.baseURI).href}') ${scale}x`);
  const style = `style="--mem:${r.color};--art:image-set(${set})"`;
  const plain = (cls: string): string =>
    `<div class="banner nokit${cls}" ${style}><span class="banner-title">${name}</span></div>`;
  if (typeof r.id === "string") return plain(" unreleased");
  if (!kits.has(r as Listed)) return plain("");
  return `<a class="banner" href="${esc(resonatorUrl(...rolesOfId(r.id).map(memberBare)))}" ${style}>`
    + `<span class="banner-title">${name}<span class="arrow">›</span></span></a>`;
}

const grid = (listed: Shown[]): string => `<div class="regionbanners">${listed.map(bannerOf).join("")}</div>`;
const section = (name: string, listed: Shown[]): string =>
  `<section class="region"><h2>${name}</h2>${grid(listed)}</section>`;

function byRegion(): string {
  const sections = REGIONS.map(({ name, from }, i) => {
    const until = REGIONS[i - 1]?.from ?? Infinity;
    return section(name, regional.filter((r) => r.release >= from && r.release < until));
  });
  return [...sections, section("Standard", [...fiveStars, ...fourStars])].join("");
}

function listing(view: string): string {
  const attribute = ATTRIBUTES.get(view);
  if (attribute === undefined) return byRegion();
  return `<section class="region">${grid(resonators.filter((r) => r.element === attribute))}</section>`;
}

const iconed = (view: string): string => (!ATTRIBUTES.has(view) ? view
  : `<img src="./assets/webp/elements/${view.toLowerCase()}.webp" alt="" width="22" height="22"><span>${view}</span>`);

const VIEW_KEY = "wuwa.resonatorview";
const VIEWS = ["Region", ...ATTRIBUTES.keys()];
const kept = sessionStorage.getItem(VIEW_KEY) ?? "";
const first = VIEWS.includes(kept) ? kept : "Region";

applyHash();
syncHash(null);
addEventListener("hashchange", () => location.reload());

const main = document.querySelector("#app > main")!;
const nearing = new IntersectionObserver((entries) => {
  for (const { target, isIntersecting } of entries) {
    if (!isIntersecting) continue;
    target.classList.add("near");
    nearing.unobserve(target);
  }
}, { root: main, rootMargin: "300px" });
function list(view: string): void {
  const el = document.getElementById("listing")!;
  nearing.disconnect();
  el.innerHTML = listing(view);
  for (const banner of el.querySelectorAll(".banner")) nearing.observe(banner);
}
await slideEnd();
main.innerHTML = `<div class="regions">
  <div class="region regionbar"><div class="rtabs" role="tablist">
    ${tabButtons("view", VIEWS.map((v) => [v, iconed(v)] as const), first)}</div></div>
  <div id="listing"></div></div>`;
list(first);
document.addEventListener("click", (e) => {
  const tab = (e.target as Element).closest<HTMLElement>("[data-view]");
  if (!tab || tab.classList.contains("on")) return;
  selectTab(tab);
  sessionStorage.setItem(VIEW_KEY, tab.dataset.view!);
  list(tab.dataset.view!);
});
wireSiteMenu();
