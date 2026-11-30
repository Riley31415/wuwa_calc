/** Small DOM helpers every page module shares: escaping, parked popovers, zoom-aware rects, the copy mode. */
export const esc = (s: unknown): string => String(s)
  .replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
/** A touch screen has no click, so nothing the page asks for is spelt as one there. The two
 *  wordings every such line is built from, settled once: the pointer cannot change mid-session. */
const coarse = matchMedia("(pointer: coarse)").matches;
export const CLICK = coarse ? "Tap" : "Click";
export const CLICKING = coarse ? "tapping" : "clicking";
/** A panel parked as its cell's `data-pop` attribute — a string the parser scans but never builds;
 *  `wireSourcePanels` parses it on first hover. Single-quoted so the markup's own `"` stay raw. */
export const lazyPop = (html: string): string => (html
  ? ` data-pop='${html.replace(/&/g, "&amp;").replace(/'/g, "&#39;")}'` : "");
/** A panel not even *built* until first hover — `buildPop()` gets the kind and key then. */
export const deferredPop = (kind: string, key: string): string => ` data-pop-kind="${kind}" data-pop-key="${esc(key)}"`;
/** How many viewport px one page px is: under a `zoom` on `html`, rects are viewport px while
 *  clientWidth/scrollTop/style px are page px. Measured, so a zoom put back needs no change here. */
export const zoom = (): number => {
  const w = document.body.clientWidth;
  return w ? document.body.getBoundingClientRect().width / w : 1;
};
/** `getBoundingClientRect()` in page px. */
export const rect = (el: Element): DOMRect => {
  const r = el.getBoundingClientRect(), z = zoom();
  return z === 1 ? r : new DOMRect(r.x / z, r.y / z, r.width / z, r.height / z);
};
/** Where a copied block is headed: a picture of it, Discord's plain text, or a spreadsheet's cells. */
export type CopyMode = "image" | "discord" | "sheets";
/** What Ctrl+C copies a block as on every page: the copy button pressed last, kept across reloads —
 *  an image until one is. */
const COPY_MODE_KEY = "wuwa.copyMode";
export function copyModeNow(): CopyMode {
  try {
    const kept = localStorage.getItem(COPY_MODE_KEY);
    if (kept === "sheets" || kept === "discord") return kept;
  } catch { /* no storage */ }
  return "image";
}
export function keepCopyMode(mode: CopyMode): void {
  try {
    localStorage.setItem(COPY_MODE_KEY, mode);
  } catch { /* no storage */ }
}
/** The copy buttons under a finished block, each `data-copy` its mode. */
export const COPY_ITEMS = ([["image", "Copy as Image"], ["sheets", "Copy to Sheets"],
  ["discord", "Copy to Discord"]] as const)
  .map(([mode, label]) => `<button type="button" class="ctxitem" data-copy="${mode}">${label}</button>`).join("");
/** Copy a block of cells, with an HTML table for spreadsheets and rich editors, which split it into
 *  cells. Its plain text is, for Discord, padded to each column's longest in a ``` block, which lines
 *  up in a fixed-width font; for Sheets, tab-separated, which a paste splits into cells too. */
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
/** Open panels are parked in <body> and outlive the page they belong to. */
export const clearPops = (): void => { document.body.querySelectorAll(":scope > .pop").forEach((el) => el.remove()); };
