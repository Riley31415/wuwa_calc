import { wireBannerToggle } from "./banners.js";
import { wirePeebToggle } from "./portraits.js";
import { wireThemeToggle } from "./theme.js";

const svg = (cls: string, paths: string): string =>
  `<svg class="${cls}" viewBox="0 0 24 24" aria-hidden="true">`
  + `${paths.split("|").map((d) => `<path d="${d}"/>`).join("")}</svg>`;
const SUN = svg("sun", "M8 12a4 4 0 1 0 8 0a4 4 0 1 0-8 0|M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41"
  + "M2 12h2M20 12h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.41 1.41");
const MOON = svg("moon", "M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9z");
const WAVE = svg("wave", [6, 12, 18].map((y) =>
  `M2 ${y}c.6.5 1.2 1 2.5 1 2.5 0 2.5-2 5-2 2.6 0 2.4 2 5 2 2.5 0 2.5-2 5-2 1.3 0 1.9.5 2.5 1`).join("|"));
const BEACH = svg("beach", "M13 8c0-2.76-2.46-5-5.5-5S2 5.24 2 8h2l1-1 1 1h4"
  + "|M13 7.14A5.82 5.82 0 0 1 16.5 6c3.04 0 5.5 2.24 5.5 5h-3l-1-1-1 1h-3"
  + "|M5.89 9.71c-2.15 2.15-2.3 5.47-.35 7.43l4.24-4.25.7-.7.71-.71 2.12-2.12c-1.95-1.96-5.27-1.8-7.42.35"
  + "|M11 15.5c.5 2.5-.17 4.5-1 6.5h4c2-5.5-.5-12-1-14");
const face = (cls: string, dir: string): string =>
  `<img class="${cls}" src="./assets/webp/${dir}/1608.webp" alt="" width="24" height="24">`;

const link = (text: string, href: string): string => `<a href="${href}" target="_blank" rel="noopener">${text}</a>`;
const setting = (id: string, label: string, note: string, icons: string): string =>
  `<div class="setting"><label for="${id}">${label}${note && ` <small>${note}</small>`}</label>`
  + `<button id="${id}" class="${id.toLowerCase()}" type="button" role="switch"><span class="knob"></span>${icons}`
  + `</button></div>`;
const section = (title: string, lines: string[]): string =>
  `<h3>${title}</h3>${lines.map((l) => (l.startsWith("<div") ? l : `<p>${l}</p>`)).join("")}`;

const BODY = section("Settings", [
  setting("peebToggle", "Peeb icons", "", face("peeb", "peebs") + face("real", "resonators/80")),
  setting("bannerToggle", "Animated background", "on team pages", WAVE + BEACH),
  setting("themeToggle", "Light mode", "", SUN + MOON),
]) + section("Development", [
  "Found a bug or have a suggestion?",
  `${link("Open an issue on GitHub", "https://github.com/Riley31415/wuwa_calc/issues/new")} or ping `
    + `<b>@rileyy._.</b> on ` + link("Discord", "https://discord.gg/fracturedshores"),
  `Enjoy the site? <span class="kofi"></span>`,
]) + section("Credits", [
  `Most peeb icons by ${link("@yumetheyumyum", "https://carrotbang.carrd.co/")}`,
  "Christmas Lupa icon by ChemX32",
  `Frame data via ${link("wuwalab.com", "https://wuwalab.com/")} and `
    + link("iriscalcs.moe", "https://iriscalcs.moe/"),
  `${link("Lagu Sans", "https://alessiolaiso.com/lagu-sans")} font by Alessio Laiso`,
]) + `<p class="disclaimer">Phrololab is a fan-made website. All game-related images and assets are copyrighted and `
  + `trademarked by Kuro Games.</p>`;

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
  menu.innerHTML = `<div class="sitemenu-head"><span class="brand">Phrololab</span>`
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
  wireThemeToggle();
  wirePeebToggle(redrawIcons);
  wireBannerToggle(redrawBackground);
}
