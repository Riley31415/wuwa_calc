const formatted = new Map<string, string>();
const formatters = new Map<string, Intl.NumberFormat>();
export const fmt = (v: number | string | null | undefined, digits = 0, pad = false, group = true): string => {
  if (typeof v !== "number") return String(v ?? "");
  const scale = 10 ** digits;
  const key = `${digits}${pad ? "p" : ""}${group ? "g" : ""}`;
  let f = formatters.get(key);
  if (!f) formatters.set(key, f = new Intl.NumberFormat("en-US", { maximumFractionDigits: digits,
    minimumFractionDigits: pad ? digits : 0, useGrouping: group }));
  const cut = Math.trunc(Number((v * scale).toFixed(6))) / scale;
  // Turns -0 into 0: Intl prints the sign of -0
  const memo = `${key}|${cut === 0 ? 0 : cut}`;
  let out = formatted.get(memo);
  if (out === undefined) {
    if (formatted.size > 50_000) formatted.clear();
    formatted.set(memo, (out = f.format(cut === 0 ? 0 : cut)));
  }
  return out;
};
