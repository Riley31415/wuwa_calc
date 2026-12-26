export const esc = (s: unknown): string => String(s)
  .replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
const coarse = matchMedia("(pointer: coarse)").matches;
export const CLICK = coarse ? "Tap" : "Click";
export const lazyPop = (html: string): string => (html
  ? ` data-pop='${html.replace(/&/g, "&amp;").replace(/'/g, "&#39;")}'` : "");
let popBuilders: (() => string)[] = [];
export const dropPopBuilders = (): void => { popBuilders = []; };
export const popOnOpen = (build: () => string): string => ` data-pop-build="${popBuilders.push(build) - 1}"`;
export const builtPop = (at: string): string => popBuilders[Number(at)]?.() ?? "";
export const deferredPop = (kind: string, key: string): string => ` data-pop-kind="${kind}" data-pop-key="${esc(key)}"`;
// Under a CSS `zoom`, rects are in viewport px but clientWidth, scrollTop and style px are not
export const zoom = (): number => {
  const w = document.body.clientWidth;
  return w ? document.body.getBoundingClientRect().width / w : 1;
};
export const rect = (el: Element): DOMRect => {
  const r = el.getBoundingClientRect(), z = zoom();
  return z === 1 ? r : new DOMRect(r.x / z, r.y / z, r.width / z, r.height / z);
};
export interface LogCell { html: string; cls: string; col: string; head: boolean; }
export function cellChars(cells: readonly LogCell[]): number[] {
  const keyOf = (c: LogCell): string => JSON.stringify([c.head, c.col, c.cls, c.html]);
  const unique = [...new Map(cells.map((c) => [keyOf(c), c])).values()];
  const heads = unique.filter((c) => c.head), body = unique.filter((c) => !c.head);
  const markup = (list: LogCell[]): string => list.map((c) => `<div class="c ${c.cls}" data-col="${esc(c.col)}" `
    + `style="display: inline-block; overflow: visible">${c.html}</div>`).join("");
  const probe = document.createElement("div");
  probe.style.cssText = "position: absolute; left: 0; top: 0; visibility: hidden; pointer-events: none";
  probe.innerHTML = `<div class="r head" style="display: block; position: static">${markup(heads)}</div>`
    + `<div class="parts" style="display: block"><div class="r" style="display: block">${markup(body)}</div></div>`;
  document.body.append(probe);
  const style = getComputedStyle(probe);
  const cw = parseFloat(style.getPropertyValue("--cw")) || 1, pad = parseFloat(style.getPropertyValue("--cpad")) || 0;
  const npad = parseFloat(style.getPropertyValue("--npad")) || 0;
  const els = [...probe.querySelectorAll<HTMLElement>(".head > .c"),
    ...probe.querySelectorAll<HTMLElement>(".parts .c")];
  const width = new Map([...heads, ...body].map((c, i) => {
    const el = els[i]!;
    const extra = pad + (el.classList.contains("num") ? npad : 0);
    return [keyOf(c), Math.max(0, Math.ceil(rect(el).width) + 1 - extra) / cw];
  }));
  probe.remove();
  return cells.map((c) => width.get(keyOf(c))!);
}
export type CopyMode = "image" | "discord" | "sheets";
const COPY_MODE_KEY = "wuwa.copyMode";
export function copyModeNow(): CopyMode {
  try {
    const kept = localStorage.getItem(COPY_MODE_KEY);
    if (kept === "sheets" || kept === "discord") return kept;
  } catch {}
  return "image";
}
export function keepCopyMode(mode: CopyMode): void {
  try {
    localStorage.setItem(COPY_MODE_KEY, mode);
  } catch {}
}
export const COPY_ITEMS = ([["image", "Copy as Image"], ["sheets", "Copy to Sheets"],
  ["discord", "Copy to Discord"]] as const)
  .map(([mode, label]) => `<button type="button" class="ctxitem" data-copy="${mode}">${label}</button>`).join("");
export function copyBlock(rows: string[][], mode: CopyMode = "discord"): void {
  const wide = rows[0]?.map((_, c) => Math.max(...rows.map((r) => r[c]!.length))) ?? [];
  const text = rows.map((r) => r.map((t, c) => t.padEnd(wide[c]!)).join("  ").trimEnd()).join("\n");
  const plain = mode === "sheets" ? rows.map((r) => r.join("\t")).join("\n") : "```\n" + text + "\n```";
  const html = `<table>${rows.map((r) => `<tr>${r.map((t) => `<td>${esc(t)}</td>`).join("")}</tr>`).join("")}</table>`;
  const clip = navigator.clipboard;
  if (!clip) return;
  const write = typeof ClipboardItem === "undefined"
    ? clip.writeText(plain)
    : clip.write([new ClipboardItem({
      "text/plain": new Blob([plain], { type: "text/plain" }),
      "text/html": new Blob([html], { type: "text/html" }),
    })]);
  write.catch(() => clip.writeText(plain).catch(() => { }));
}
export const clearPops = (): void => { document.body.querySelectorAll(":scope > .pop").forEach((el) => el.remove()); };
