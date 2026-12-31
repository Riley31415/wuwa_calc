declare const kofiwidget2: { init(text: string, color: string, id: string): void; getHTML(): string };

const footer = document.createElement("footer");
footer.innerHTML = `<p class="disclaimer">Phrololab is a fan-made website.\n`
  + `All game-related images and assets are copyrighted and trademarked by Kuro Games.</p>`
  + `<div class="kofi"></div>`;

// Ko-fi's own `draw()` is a document.write, which does nothing once the page has loaded
const script = document.createElement("script");
script.src = "https://storage.ko-fi.com/cdn/widget/Widget_2.js";
script.onload = () => {
  kofiwidget2.init("Support Me", "#72a4f2", "H0R72DHK2A");
  footer.querySelector(".kofi")!.innerHTML = kofiwidget2.getHTML();
};
document.head.append(script);

export function addFooter(app: HTMLElement): void {
  app.querySelector("main")?.append(footer);
}
