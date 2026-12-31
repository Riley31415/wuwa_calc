const COLORS = [
  ["var(--brand)", "Site theme"], ["#72a4f2", "Blue"], ["#ff6433", "Orange"], ["#c19bff", "Purple"],
  ["#202020", "Dark"],
] as const;
const SHOWN = COLORS[0][0];
const CHOICE_KEY = "wuwa.kofi";

declare const kofiwidget2: { init(text: string, color: string, id: string): void; getHTML(): string };

const footer = document.createElement("footer");
footer.innerHTML = `<p class="disclaimer">Phrololab is a fan-made website.\n`
  + `All game-related images and assets are copyrighted and trademarked by Kuro Games.</p>`
  + `<div class="kofi"><span class="kofislot"></span></div>`;
const slot = footer.querySelector<HTMLElement>(".kofislot")!;
let color: string = SHOWN;

function draw(): void {
  kofiwidget2.init("Support me on Ko-fi", color, "H0R72DHK2A");
  slot.innerHTML = kofiwidget2.getHTML();
}

// Ko-fi's own `draw()` is a document.write, which does nothing once the page has loaded
const script = document.createElement("script");
script.src = "https://storage.ko-fi.com/cdn/widget/Widget_2.js";
script.onload = draw;
document.head.append(script);

// the picker is for choosing SHOWN: only the dev server has it
if (["127.0.0.1", "localhost"].includes(location.hostname)) {
  const pick = document.createElement("select");
  pick.setAttribute("aria-label", "Ko-fi button color");
  pick.innerHTML = COLORS.map(([value, name]) => `<option value="${value}">${name}</option>`).join("");
  pick.value = localStorage.getItem(CHOICE_KEY) ?? SHOWN;
  if (!pick.value) pick.value = SHOWN;
  color = pick.value;
  pick.addEventListener("change", () => {
    color = pick.value;
    localStorage.setItem(CHOICE_KEY, color);
    draw();
  });
  slot.before(pick);
}

export function addFooter(app: HTMLElement): void {
  app.querySelector("main")?.append(footer);
}
