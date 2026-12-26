const screen = document.getElementById("errors");
const emptyBox = ((): string => {
  const copy = screen?.cloneNode(true) as HTMLElement | undefined;
  if (!copy?.querySelector(".error-box")) return `<pre class="error-box"><span class="error-text"></span></pre>`;
  copy.querySelector(".error-text")!.textContent = "";
  return copy.innerHTML;
})();
let errorText = "";

addEventListener("error", (e) => {
  if (e.message.startsWith("ResizeObserver loop")) return;
  if (document.querySelector(".errorspot")) showError(e.error ?? e.message);
});
addEventListener("unhandledrejection", (e) => {
  if (document.querySelector(".errorspot")) showError(e.reason);
});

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
