// node tools/build/check.mjs — the source rules: no .ts line over 120 columns (imports aside), no .ts file over 1000 lines,
// and no cycle of value imports (an `import type` never counts). Exits 1 with each offender listed.
import { readdirSync, readFileSync } from "node:fs";

const LINE = 120, FILE = 1000;
// an import or re-export stays on one line, however long
const IMPORT = /^(?:import|export)\b[^=(]*\bfrom\s+"[^"]+";?\s*$/;
const root = new URL("../../", import.meta.url);
const files = [];
const walk = (dir) => {
  for (const e of readdirSync(new URL(dir, root), { withFileTypes: true })) {
    if (e.isDirectory()) {
      if (e.name !== "out" && e.name !== "build") walk(`${dir}${e.name}/`);
    } else if (e.name.endsWith(".ts")) files.push(dir + e.name);
  }
};
walk("src/");
walk("tools/");

const problems = [];
const imports = new Map();
for (const f of files) {
  const lines = readFileSync(new URL(f, root), "utf8").split("\n");
  if (lines.at(-1) === "") lines.pop();
  if (lines.length > FILE) problems.push(`${f}: ${lines.length} lines (over ${FILE})`);
  lines.forEach((l, i) => {
    if (l.length > LINE && !IMPORT.test(l)) problems.push(`${f}:${i + 1}: ${l.length} columns (over ${LINE})`);
  });
  // value imports and re-exports, each to the file it names
  const out = new Set();
  for (const m of lines.join("\n").matchAll(/^(?:import|export)\s+(?!type\b)[^;]*?from\s+"(\.[^"]+)"/gm)) {
    out.add(new URL(m[1].replace(/\.js$/, ".ts"), new URL(f, root)).href.slice(root.href.length));
  }
  imports.set(f, out);
}

// strongly connected components of the import graph: any with two files or more is a cycle
let next = 0;
const index = new Map(), low = new Map(), stack = [], on = new Set();
const visit = (v) => {
  index.set(v, next);
  low.set(v, next++);
  stack.push(v);
  on.add(v);
  for (const w of imports.get(v) ?? []) {
    if (!imports.has(w)) continue;
    if (!index.has(w)) {
      visit(w);
      low.set(v, Math.min(low.get(v), low.get(w)));
    } else if (on.has(w)) low.set(v, Math.min(low.get(v), index.get(w)));
  }
  if (low.get(v) !== index.get(v)) return;
  const group = [];
  let w;
  do {
    w = stack.pop();
    on.delete(w);
    group.push(w);
  } while (w !== v);
  if (group.length > 1) problems.push(`import cycle: ${group.join(" -> ")}`);
};
for (const f of files) if (!index.has(f)) visit(f);

console.log(problems.length ? problems.join("\n")
  : `${files.length} files: no line over ${LINE}, no file over ${FILE}, `
  + "no import cycle");
process.exit(problems.length ? 1 : 0);
