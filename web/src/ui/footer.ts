declare const kofiwidget2: { init(text: string, color: string, id: string): void; getHTML(): string };

const footer = document.createElement("footer");
footer.innerHTML = `<p class="disclaimer">Phrololab is a fan-made website.\n`
  + `All game-related images and assets are copyrighted and trademarked by Kuro Games.</p>`
  + `<div class="kofi"></div>`;
const kofi = footer.querySelector(".kofi")!;

// Ko-fi's own `draw()` is a document.write, which does nothing once the page has loaded
const script = document.createElement("script");
script.src = "https://storage.ko-fi.com/cdn/widget/Widget_2.js";
script.onload = () => {
  kofiwidget2.init("Support Me", "#72a4f2", "H0R72DHK2A");
  kofi.innerHTML = kofiwidget2.getHTML();
};
document.head.append(script);

// at the foot of the README's column while that is beside the table, else in the footer
export function placeKofi(app: HTMLElement): void {
  const home = app.querySelector(".tclayout:not(.stack) > .tcside") ?? footer;
  if (kofi.parentElement !== home) home.append(kofi);
}

export function addFooter(app: HTMLElement): void {
  app.querySelector("main")?.append(footer);
  placeKofi(app);
}
