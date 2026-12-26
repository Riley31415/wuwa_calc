export const UNKNOWN = "./assets/webp/icon_unknown.webp";

const peebs = (): boolean => document.body.classList.contains("peebs");
export function resonatorSrc(id: number, portrait: boolean, alt: boolean): string {
  if (peebs()) return `src="./assets/webp/peebs/${id}${alt ? "_alt" : ""}.webp"`;
  if (!portrait) return `src="./assets/webp/resonators/${id}.webp"`;
  return `src="./assets/webp/resonators/80/${id}.webp" `
    + `srcset="./assets/webp/resonators/80/${id}.webp 1x, ./assets/webp/resonators/160/${id}.webp 2x"`;
}
export function wirePeebToggle(redraw: () => void): void {
  const toggle = document.getElementById("peebToggle");
  if (!toggle) return;
  toggle.setAttribute("aria-checked", String(peebs()));
  toggle.addEventListener("click", () => {
    const on = !peebs();
    document.body.classList.toggle("peebs", on);
    toggle.setAttribute("aria-checked", String(on));
    try {
      localStorage.setItem("wuwa.peebs", on ? "on" : "off");
    } catch {}
    for (const img of document.querySelectorAll<HTMLImageElement>("img[data-res]")) {
      const tpl = document.createElement("template");
      tpl.innerHTML = `<img ${resonatorSrc(+img.dataset.res!, img.hasAttribute("data-portrait"),
        img.hasAttribute("data-alt"))}>`;
      const fresh = tpl.content.firstElementChild as HTMLImageElement;
      img.onerror = () => {
        img.onerror = null;
        img.srcset = "";
        img.src = UNKNOWN;
      };
      img.srcset = fresh.getAttribute("srcset") ?? "";
      img.src = fresh.getAttribute("src")!;
    }
    redraw();
  });
  toggle.parentElement?.querySelector(".peebcredit")?.addEventListener("click", e => {
    if (!(e.target as Element).closest("a")) toggle.click();
  });
}
export function portrait(id: number, cls: string, alt = false): string {
  return `<img class="${cls}" data-res="${id}"${alt ? " data-alt" : ""} data-portrait ${resonatorSrc(id, true, alt)}`
    + ` width="80" height="80" alt="" loading="lazy" decoding="async" `
      + `onerror="this.onerror=null;this.srcset='';this.src='${UNKNOWN}'">`;
}
