/**
 * Anything that goes wrong, in full: in the page's own spot once it is drawn (`.errorspot`: above a page's table,
 * under a team's tables), else on the error screen (each page's `#errors`) over the page, which loads on behind it.
 */
const screen = document.getElementById("errors");
/** The screen's box (each page's html: the error gif at its top, the help line), copied empty into a drawn page's
 *  spot. */
const emptyBox = ((): string => {
  const box = screen?.querySelector(".error-box")?.cloneNode(true) as HTMLElement | undefined;
  if (!box) return `<pre class="error-box"><span class="error-text"></span></pre>`;
  box.querySelector(".error-text")!.textContent = "";
  return box.outerHTML;
})();
let errorText = "";

// one nothing caught, over a drawn page, goes in its spot too: each page's own handler leaves it be
addEventListener("error", (e) => {
  if (document.querySelector(".errorspot")) showError(e.error ?? e.message);
});
addEventListener("unhandledrejection", (e) => {
  if (document.querySelector(".errorspot")) showError(e.reason);
});

/** The errors so far in the page's spot, as wide as what it stands with, and off the screen: put back after every
 *  redraw (table.ts, roster.ts, detail.ts). */
export function syncPageError(): void {
  const spot = document.querySelector<HTMLElement>(".errorspot");
  if (!spot || !errorText) return;
  if (screen) screen.hidden = true;
  let box = spot.querySelector<HTMLElement>(".pageerror");
  if (!box) {
    spot.innerHTML = emptyBox;
    box = spot.querySelector<HTMLElement>(".error-box")!;
    box.classList.add("pageerror");
  }
  box.querySelector(".error-text")!.textContent = errorText;
}

/** Anything that goes wrong: in the page's spot, or where the page has none drawn yet, on the screen the boot handlers
 *  in each page's html write to. */
export function showError(err: unknown): void {
  console.error(err);
  errorText += `${errorText ? "\n\n" : ""}${err instanceof Error ? err.stack ?? err.message : String(err)}`;
  if (document.querySelector(".errorspot")) {
    syncPageError();
    return;
  }
  if (!screen) return;
  screen.querySelector(".error-text")!.textContent = errorText;
  screen.hidden = false;
}
