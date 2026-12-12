/**
 * A picture of laid-out cells, drawn onto a canvas from their computed styles the way the page
 * paints them: backgrounds (linear gradients included), inset box-shadows, borders, images, text and its
 * underline. Enough for the table's cells; SVG and drop shadows are left out.
 */
import { zoom } from "./dom.js";

/** Split a computed list ("a, b") on the commas outside parentheses. */
function splitTop(list: string): string[] {
  const out: string[] = [];
  let depth = 0, from = 0;
  for (let i = 0; i < list.length; i++) {
    const ch = list[i];
    if (ch === "(") depth++;
    else if (ch === ")") depth--;
    else if (ch === "," && depth === 0) {
      out.push(list.slice(from, i).trim());
      from = i + 1;
    }
  }
  out.push(list.slice(from).trim());
  return out;
}

// ...a computed color-mix() reads as `color(srgb r g b / a)`
const clear = (color: string): boolean => color === "transparent" || /^rgba\(.*,\s*0\)$/.test(color) ||
  /\/\s*0\)$/.test(color);

/** A computed length (`12px`, `50%`, `calc(100% - 2px)`, `auto`) against `whole`. */
function lengthOf(v: string, whole: number): number {
  if (v === "auto") return whole;
  if (v.startsWith("calc(")) {
    const pct = parseFloat(/(-?[\d.]+)%/.exec(v)?.[1] ?? "0"), px = /([+-])\s*([\d.]+)px/.exec(v);
    return whole * pct / 100 + (px ? (px[1] === "-" ? -1 : 1) * parseFloat(px[2]!) : 0);
  }
  return v.endsWith("%") ? whole * parseFloat(v) / 100 : parseFloat(v) || 0;
}

/** A gradient's stops, `[color, position or null]` in order. */
function stopsOf(args: string[]): [string, string | null][] {
  return args.map((a) => {
    const close = a.lastIndexOf(")");
    const color = close >= 0 ? a.slice(0, close + 1) : a.split(/\s+/)[0]!;
    const at = a.slice(color.length).trim().split(/\s+/)[0] || null;
    return [color, at];
  });
}

/** Split a computed pair ("calc(100% - 2px) 100%") on the spaces outside parentheses. */
const pairOf = (v: string): string[] => v.split(/\s+(?![^(]*\))/);

/** The padding box inside `r`, its borders taken off. */
function paddingBox(st: CSSStyleDeclaration, r: DOMRect): DOMRect {
  const l = parseFloat(st.borderLeftWidth) || 0, t = parseFloat(st.borderTopWidth) || 0;
  const w = l + (parseFloat(st.borderRightWidth) || 0), h = t + (parseFloat(st.borderBottomWidth) || 0);
  return new DOMRect(r.left + l, r.top + t, r.width - w, r.height - h);
}

/** The `background-image` layers that are linear gradients, each placed as the page places it (origin, position,
 *  size, no repeat), its stops hard where two share a position. */
function paintGradients(ctx: CanvasRenderingContext2D, st: CSSStyleDeclaration, r: DOMRect): void {
  const layers = splitTop(st.backgroundImage), pos = splitTop(st.backgroundPosition);
  const size = splitTop(st.backgroundSize), origin = splitTop(st.backgroundOrigin);
  layers.forEach((layer, i) => {
    const m = /^linear-gradient\((.*)\)$/.exec(layer);
    if (!m) return;
    const o = origin[i % origin.length] === "border-box" ? r : paddingBox(st, r);
    const [sw = "auto", sh = sw] = pairOf(size[i % size.length] ?? "auto");
    const w = lengthOf(sw, o.width), h = lengthOf(sh, o.height);
    const [px = "0px", py = "0px"] = pairOf(pos[i % pos.length] ?? "0px 0px");
    const x = o.left + (px.endsWith("%") ? (o.width - w) * parseFloat(px) / 100 : lengthOf(px, o.width));
    const y = o.top + (py.endsWith("%") ? (o.height - h) * parseFloat(py) / 100 : lengthOf(py, o.height));
    const args = splitTop(m[1]!);
    const side: Record<string, number> = { "to top": 0, "to right": 90, "to bottom": 180, "to left": 270 };
    let deg = 180;
    if (args[0]! in side) deg = side[args.shift()!]!;
    else if (/^-?[\d.]+deg$/.test(args[0]!)) deg = parseFloat(args.shift()!);
    // the gradient line through the layer's centre, long enough that its ends meet the corners
    const a = deg * Math.PI / 180, dx = Math.sin(a), dy = -Math.cos(a);
    const len = Math.abs(w * dx) + Math.abs(h * dy), cx = x + w / 2, cy = y + h / 2;
    const g = ctx.createLinearGradient(cx - dx * len / 2, cy - dy * len / 2, cx + dx * len / 2, cy + dy * len / 2);
    const stops = stopsOf(args);
    const at = stops.map(([, p]) => (p === null ? null : lengthOf(p, len) / (len || 1)));
    at[0] ??= 0;
    at[at.length - 1] ??= 1;
    // an unplaced stop sits evenly between its placed neighbours; none goes back past the one before
    for (let k = 1; k < at.length; k++) {
      if (at[k] !== null) continue;
      let n = k;
      while (at[n] === null) n++;
      for (let j = k; j < n; j++) at[j] = at[k - 1]! + (at[n]! - at[k - 1]!) * (j - k + 1) / (n - k + 1);
    }
    let last = 0;
    stops.forEach(([color], k) => {
      last = Math.min(1, Math.max(last, at[k]!));
      g.addColorStop(last, color);
    });
    ctx.save();
    ctx.beginPath();
    ctx.rect(r.left, r.top, r.width, r.height);
    ctx.clip();
    ctx.fillStyle = g;
    ctx.fillRect(x, y, w, h);
    ctx.restore();
  });
}

/** One element's own box: background, inset shadows (as solid bars) and borders; returns its corner radii. */
function paintBox(ctx: CanvasRenderingContext2D, st: CSSStyleDeclaration, r: DOMRect): number[] {
  const radius = [st.borderTopLeftRadius, st.borderTopRightRadius, st.borderBottomRightRadius,
    st.borderBottomLeftRadius].map((v) => parseFloat(v) || 0);
  if (!clear(st.backgroundColor)) {
    ctx.fillStyle = st.backgroundColor;
    ctx.beginPath();
    ctx.roundRect(r.left, r.top, r.width, r.height, radius);
    ctx.fill();
  }
  if (st.backgroundImage.includes("linear-gradient(")) paintGradients(ctx, st, r);
  if (st.boxShadow !== "none") {
    for (const s of splitTop(st.boxShadow)) {
      if (!/\binset\b/.test(s)) continue;
      const [x = 0, y = 0, blur = 0, spread = 0] = (s.match(/-?[\d.]+px/g) ?? []).map(parseFloat);
      const color = s.replace(/-?[\d.]+px/g, "").replace(/\binset\b/, "").trim();
      if (blur || clear(color)) continue;
      ctx.fillStyle = color;
      const left = Math.max(0, x + spread), right = Math.max(0, -x + spread), top = Math.max(0, y + spread),
        bottom = Math.max(0, -y + spread);
      if (left) ctx.fillRect(r.left, r.top, left, r.height);
      if (right) ctx.fillRect(r.right - right, r.top, right, r.height);
      if (top) ctx.fillRect(r.left, r.top, r.width, top);
      if (bottom) ctx.fillRect(r.left, r.bottom - bottom, r.width, bottom);
    }
  }
  const side = (w: string, style: string, color: string, draw: (n: number) => void): void => {
    const n = parseFloat(w) || 0;
    if (!n || style === "none" || style === "hidden" || clear(color)) return;
    ctx.fillStyle = color;
    draw(n);
  };
  side(st.borderTopWidth, st.borderTopStyle, st.borderTopColor, (n) => ctx.fillRect(r.left, r.top, r.width, n));
  side(st.borderBottomWidth, st.borderBottomStyle, st.borderBottomColor, (n) => ctx.fillRect(r.left, r.bottom - n,
    r.width, n));
  side(st.borderLeftWidth, st.borderLeftStyle, st.borderLeftColor, (n) => ctx.fillRect(r.left, r.top, n, r.height));
  side(st.borderRightWidth, st.borderRightStyle, st.borderRightColor, (n) => ctx.fillRect(r.right - n, r.top, n,
    r.height));
  return radius;
}

const cased = (text: string, transform: string): string =>
  transform === "uppercase" ? text.toUpperCase() : transform === "lowercase" ? text.toLowerCase()
  : transform === "capitalize" ? text.replace(/\b\p{L}/gu, (c) => c.toUpperCase()) : text;

/** The underline reaching `el`'s text: its own, else the nearest ancestor's up to `cell` — none past a box that
 *  stops one (a float, an absolute box, an inline-block). */
function underlineOf(el: Element, cell: Element): CSSStyleDeclaration | null {
  for (let at: Element | null = el; at; at = at.parentElement) {
    const st = getComputedStyle(at);
    if (st.textDecorationLine.includes("underline")) return st;
    if (at === cell || st.float !== "none" || st.position === "absolute" || st.position === "fixed"
      || st.display.startsWith("inline-")) return null;
  }
  return null;
}

/** An underline under `width` of text set from `x` on `baseline`, as `deco` draws it: solid, dotted or dashed. */
function paintUnderline(ctx: CanvasRenderingContext2D, deco: CSSStyleDeclaration, size: number, x: number,
    baseline: number, width: number): void {
  const t = deco.textDecorationThickness.endsWith("px") ? parseFloat(deco.textDecorationThickness)
    : Math.max(1, Math.round(size / 14));
  const off = deco.textUnderlineOffset.endsWith("px") ? parseFloat(deco.textUnderlineOffset) : Math.max(1, size / 10);
  ctx.fillStyle = deco.textDecorationColor;
  const y = baseline + off, style = deco.textDecorationStyle;
  if (style !== "dotted" && style !== "dashed") {
    ctx.fillRect(x, y, width, t);
    return;
  }
  const dash = style === "dotted" ? t : 3 * t;
  for (let at = x; at < x + width; at += 2 * dash) ctx.fillRect(at, y, Math.min(dash, x + width - at), t);
}

/** A text node, a line at a time where it wraps, at the places the page set it. */
function paintText(ctx: CanvasRenderingContext2D, node: Text, box: (r: DOMRect) => DOMRect, cell: Element): void {
  const data = node.data;
  const first = data.search(/\S/);
  if (first < 0) return;
  const last = data.length - (data.length - data.trimEnd().length);
  const st = getComputedStyle(node.parentElement!);
  if (st.visibility !== "visible") return;
  ctx.font = `${st.fontStyle} ${st.fontWeight} ${st.fontSize} ${st.fontFamily}`;
  // a dimmed row fades its text by its fill, not its colour (index.css `.r.short .c`)
  ctx.fillStyle = st.getPropertyValue("-webkit-text-fill-color") || st.color;
  ctx.letterSpacing = st.letterSpacing === "normal" ? "0px" : st.letterSpacing;
  ctx.textBaseline = "alphabetic";
  const range = document.createRange();
  const deco = underlineOf(node.parentElement!, cell), fill = ctx.fillStyle;
  const draw = (from: number, to: number, r: DOMRect): void => {
    const text = cased(data.slice(from, to).replace(/\s+/g, " "), st.textTransform);
    const m = ctx.measureText(text);
    const pad = (r.height - m.fontBoundingBoxAscent - m.fontBoundingBoxDescent) / 2;
    const baseline = r.top + pad + m.fontBoundingBoxAscent;
    ctx.fillStyle = fill;
    ctx.fillText(text, r.left, baseline);
    if (deco) paintUnderline(ctx, deco, parseFloat(st.fontSize) || 12, r.left, baseline, m.width);
  };
  // a turned marker (a heading's arrow) is drawn turned about its own centre
  if (st.transform !== "none") {
    const [a = 1, b = 0, c = 0, d = 1] = (st.transform.match(/-?[\d.e]+/g) ?? []).map(Number);
    const r = box(node.parentElement!.getBoundingClientRect());
    ctx.save();
    ctx.translate(r.left + r.width / 2, r.top + r.height / 2);
    ctx.transform(a, b, c, d, 0, 0);
    ctx.textAlign = "center";
    ctx.textBaseline = "middle";
    ctx.fillText(cased(data.slice(first, last), st.textTransform), 0, 0);
    ctx.restore();
    return;
  }
  range.setStart(node, first);
  range.setEnd(node, last);
  const rects = range.getClientRects();
  if (rects.length <= 1) {
    if (rects[0]) draw(first, last, box(rects[0]));
    return;
  }
  // wrapped: each line is the run of characters sharing a top
  let from = first, top = NaN, lead: DOMRect | null = null;
  for (let i = first; i <= last; i++) {
    let r: DOMRect | undefined;
    if (i < last) {
      range.setStart(node, i);
      range.setEnd(node, i + 1);
      r = range.getClientRects()[0];
    }
    if (i === last || (r && Math.abs(r.top - top) > 1)) {
      if (lead) draw(from, i, box(lead));
      if (r) {
        from = i;
        top = r.top;
        lead = r;
      }
    }
  }
}

/** Everything inside one cell, in document order. */
function paintInside(ctx: CanvasRenderingContext2D, el: Element, box: (r: DOMRect) => DOMRect, cell: Element): void {
  for (const n of el.childNodes) {
    if (n instanceof Text) {
      paintText(ctx, n, box, cell);
      continue;
    }
    if (!(n instanceof HTMLElement)) continue;
    const st = getComputedStyle(n);
    if (st.display === "none" || st.visibility !== "visible") continue;
    const r = box(n.getBoundingClientRect());
    const radius = paintBox(ctx, st, r);
    if (n instanceof HTMLImageElement) {
      if (n.complete && n.naturalWidth) {
        ctx.save();
        ctx.beginPath();
        ctx.roundRect(r.left, r.top, r.width, r.height, parseFloat(st.borderTopLeftRadius) || 0);
        ctx.clip();
        ctx.drawImage(n, r.left, r.top, r.width, r.height);
        ctx.restore();
      }
      continue;
    }
    // a box that hides its overflow clips what is inside to its own rounded edge (a bar's fill to its track)
    const clip = st.overflow !== "visible";
    if (clip) {
      ctx.save();
      ctx.beginPath();
      ctx.roundRect(r.left, r.top, r.width, r.height, radius);
      ctx.clip();
    }
    paintInside(ctx, n, box, cell);
    if (clip) ctx.restore();
  }
}

/** The colour painted under `el`: the first ancestor with one of its own (a row's member wash), else `bg`. */
function underOf(el: Element, bg: string): string {
  for (let at = el.parentElement; at; at = at.parentElement) {
    const color = getComputedStyle(at).backgroundColor;
    if (!clear(color)) return color;
  }
  return bg;
}

/** The picture of `cells` (each on screen and laid out), cropped to their bounds, each over its own row's colour;
 *  `heads`, a row of column headings, laid right on top of them wherever it stands on the page. */
export async function snapshotCells(cells: HTMLElement[], bg: string, heads: HTMLElement[] = []): Promise<Blob> {
  await document.fonts.ready;
  const all = [...heads, ...cells];
  const imgs = all.flatMap((c) => [...c.querySelectorAll("img")]);
  await Promise.all(imgs.map((i) => i.decode().catch(() => undefined)));
  const z = zoom();
  // a cell's boxes in page px, `dy` lower: what moves the headings onto the block
  const at = (dy: number) => (r: DOMRect): DOMRect => new DOMRect(r.x / z, r.y / z + dy, r.width / z, r.height / z);
  const own = cells.map((c) => at(0)(c.getBoundingClientRect()));
  const heading = heads.map((c) => at(0)(c.getBoundingClientRect()));
  const dy = own.length && heading.length
    ? Math.min(...own.map((r) => r.top)) - Math.max(...heading.map((r) => r.bottom)) : 0;
  const shift = all.map((_, i) => (i < heads.length ? dy : 0));
  const rs = all.map((c, i) => at(shift[i]!)(c.getBoundingClientRect()));
  const left = Math.min(...rs.map((r) => r.left)), top = Math.min(...rs.map((r) => r.top));
  const width = Math.max(...rs.map((r) => r.right)) - left, height = Math.max(...rs.map((r) => r.bottom)) - top;
  const scale = Math.max(2, devicePixelRatio || 1);
  const canvas = document.createElement("canvas");
  canvas.width = Math.ceil(width * scale);
  canvas.height = Math.ceil(height * scale);
  const ctx = canvas.getContext("2d")!;
  ctx.scale(scale, scale);
  ctx.translate(-left, -top);
  ctx.fillStyle = bg;
  ctx.fillRect(left, top, width, height);
  all.forEach((c, i) => {
    const r = rs[i]!;
    ctx.save();
    ctx.beginPath();
    ctx.rect(r.left, r.top, r.width, r.height);
    ctx.clip();
    ctx.fillStyle = underOf(c, bg);
    ctx.fillRect(r.left, r.top, r.width, r.height);
    paintBox(ctx, getComputedStyle(c), r);
    paintInside(ctx, c, at(shift[i]!), c);
    ctx.restore();
  });
  return new Promise((resolve, reject) => canvas.toBlob((b) => (b ? resolve(b) : reject(new Error("no image"))),
    "image/png"));
}
