import { wireBannerToggle } from "./banners.js";
import { wirePeebToggle } from "./portraits.js";

const svg = (cls: string, paths: string): string =>
  `<svg class="${cls}" viewBox="0 0 24 24" aria-hidden="true">`
  + `${paths.split("|").map((d) => `<path d="${d}"/>`).join("")}</svg>`;
const STILL = svg("still", "M2 2l20 20|M10.41 10.41a2 2 0 1 1-2.83-2.83|M13.5 13.5L6 21|M18 12l3 3"
  + "|M3.59 3.59A2 2 0 0 0 3 5v14a2 2 0 0 0 2 2h14c.55 0 1.052-.22 1.41-.59|M21 15V5a2 2 0 0 0-2-2H9");
const MOVING = svg("moving", "M15 15.003a1 1 0 0 1 1.517-.859l4.997 2.997a1 1 0 0 1 0 1.718"
  + "l-4.997 2.997a1 1 0 0 1-1.517-.86z"
  + "|M21 12.17V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h6|M6 21l5-5|M7 9a2 2 0 1 0 4 0a2 2 0 1 0-4 0");
const face = (cls: string, dir: string): string =>
  `<img class="${cls}" src="./assets/webp/${dir}/1608.webp" alt="" width="24" height="24">`;

const link = (text: string, href: string): string => `<a href="${href}" target="_blank" rel="noopener">${text}</a>`;
const setting = (id: string, label: string, icons: string): string =>
  `<div class="setting"><span id="${id}Name">${label}</span>`
  + `<button id="${id}" class="${id.toLowerCase()}" type="button" role="switch" aria-labelledby="${id}Name">`
  + `<span class="knob"></span>${icons}`
  + `</button></div>`;
const section = (title: string, lines: string[]): string =>
  `<h3>${title}</h3>${lines.map((l) => (l.startsWith("<div") ? l : `<p>${l}</p>`)).join("")}`;

const ART_BY: [artist: string, of: string, post: string][] = [
  ["若干爪", "Youhu", "https://www.xiaohongshu.com/explore/671a14510000000024014d20"],
  ["Helsura", "Chixia", "https://www.weibo.com/3133912783/OfAXm8FuR"],
  ["荒火燎原", "Mortefi", "https://www.weibo.com/5099044171/NorPZBnaJ"],
  ["huan_shi_tian_tong", "Yuanwu", "https://x.com/VVVVsook/status/1732353672787706137"],
  ["Likeer", "Buling", "https://weibo.com/7703220250/QhSNWz26L"],
  ["Rafa", "Yangyang", "https://www.bilibili.com/opus/1203583841530281984"],
  ["setora_q", "Aalto", "https://www.pixiv.net/artworks/122817621"],
  ["ttk", "Taoqi", "https://x.com/kirinottk/status/1793548029603336639"],
  ["mento", "Danjin", "https://x.com/ment502/status/1773675644536213908"],
];

const BODY = section("SETTINGS", [`<div class="settings">${
  setting("peebToggle", "Resonator Icons", face("peeb", "peebs") + face("real", "resonators/80"))
  + setting("bannerToggle", "Animated Background", STILL + MOVING)
}</div>`]) + section("DEVELOPMENT", [
  "Found a bug or have a suggestion?",
  `${link("Open an issue on GitHub", "https://github.com/Riley31415/wuwa_calc/issues/new")} or ping `
    + `<b>@rileyy._.</b> on ` + link("Discord", "https://discord.gg/fracturedshores"),
  `Enjoy the site? <span class="kofi"></span>`,
]) + section("CREDITS", [
  `Phrololab is a fan-made website. All game-related images and assets are copyrighted and trademarked by Kuro Games.`,
  `<div class="credits">${[
    `Most peeb icons by ${link("@yumetheyumyum", "https://carrotbang.carrd.co/")}`,
    ...ART_BY.map(([artist, of, post]) => `${of} art by ${link(artist, post)}`),
    `Frame data via ${link("wuwalab.com", "https://wuwalab.com/")} and `
      + link("iriscalcs.moe", "https://iriscalcs.moe/"),
    `${link("Lagu Sans", "https://alessiolaiso.com/lagu-sans")} font by Alessio Laiso`,
  ].map((l) => `<p>${l}</p>`).join("")}</div>`,
]);

declare const kofiwidget2: { init(text: string, color: string, id: string): void; getHTML(): string };
// Ko-fi's own `draw()` is a document.write, which does nothing once the page has loaded
function loadKofi(into: Element): void {
  const script = document.createElement("script");
  script.src = "https://storage.ko-fi.com/cdn/widget/Widget_2.js";
  script.onload = () => {
    kofiwidget2.init("Support Me", "#72a4f2", "H0R72DHK2A");
    into.innerHTML = kofiwidget2.getHTML();
  };
  document.head.append(script);
}

export function wireSiteMenu(redrawIcons = (): void => {}, redrawBackground = (): void => {}): void {
  const menu = document.createElement("dialog");
  menu.className = "sitemenu";
  menu.setAttribute("aria-label", "Settings and credits");
  menu.innerHTML = `<div class="sitemenu-head">`
    + `<button class="sitemenu-close" type="button" aria-label="Close">×</button></div>`
    + `<div class="sitemenu-body">${BODY}</div>`;
  document.body.append(menu);
  menu.querySelector(".sitemenu-close")!.addEventListener("click", () => menu.close());
  // the dialog itself is only hit outside its box, on the dimmed page
  menu.addEventListener("click", (e) => {
    if (e.target === menu) menu.close();
  });
  document.getElementById("siteMenu")!.addEventListener("click", () => {
    menu.showModal();
    const kofi = menu.querySelector(".kofi:empty:not(.asked)");
    if (!kofi) return;
    kofi.classList.add("asked");
    loadKofi(kofi);
  });
  wirePeebToggle(redrawIcons);
  wireBannerToggle(redrawBackground);
}
