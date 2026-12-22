import { build, context } from "esbuild";
import { createHash } from "node:crypto";
import { readFile, writeFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { clones, cloneSource } from "./hooks.mjs";

const root = fileURLToPath(new URL("../../", import.meta.url));
const ROSTER = resolve(root, "dist/src/resonators/teams.js"), OURS = resolve(root, "dist/tools/clones/teams.js");
const same = (a, b) => a.toLowerCase() === b.toLowerCase();

const plugin = {
  name: "clones",
  setup(b) {
    b.onResolve({ filter: /teams\.js$/, namespace: "file" }, (a) =>
      (same(resolve(a.resolveDir, a.path), ROSTER) ? { path: OURS } : undefined));
    b.onResolve({ filter: /\?clone=\d+$/ }, (a) => ({
      path: resolve(a.resolveDir, a.path.replace(/\?clone=\d+$/, "")), namespace: `clone${/\d+$/.exec(a.path)[0]}`,
    }));
    for (const n of [1, 2, 3]) {
      const namespace = `clone${n}`;
      b.onResolve({ filter: /^\.{1,2}\//, namespace }, (a) => {
        const path = resolve(a.resolveDir, a.path);
        return clones(pathToFileURL(path).href) ? { path, namespace } : { path };
      });
      b.onLoad({ filter: /.*/, namespace }, async (a) => ({
        contents: cloneSource(await readFile(a.path, "utf8"), n), loader: "js", resolveDir: dirname(a.path),
        watchFiles: [a.path],
      }));
    }
  },
};

const shared = { absWorkingDir: root, bundle: true, minify: true, outdir: "tools/clones/out", logLevel: "warning",
  plugins: [plugin] };
// IIFE, so the HTML also opens straight off disk; it has no import.meta.url, which pool.ts finds
// the worker by, so the script's own address stands in.
const pages = { ...shared, format: "iife", define: { "import.meta.url": "__clonesOut" },
  banner: { js: "var __clonesOut=document.currentScript.src;" },
  entryPoints: [{ in: "dist/tools/clones/clones.js", out: "clones" }, { in: "dist/src/page/team.js", out: "team" }] };
const worker = { ...shared, format: "esm", entryPoints: [{ in: "dist/src/solve/solver.js", out: "solver" }] };

const stamp = (id) => writeFile(resolve(root, "tools/clones/out/stamp.js"), `window.__clonesStamp="${id}";\n`);

if (process.argv.includes("--watch")) {
  const restamp = { name: "stamp", setup: (b) => b.onEnd(() => stamp(Date.now())) };
  for (const o of [pages, worker]) await (await context({ ...o, plugins: [plugin, restamp] })).watch();
} else {
  await Promise.all([build(pages), build(worker)]);
  const hash = createHash("sha1");
  for (const f of ["clones", "team", "solver"]) hash.update(await readFile(resolve(root, `tools/clones/out/${f}.js`)));
  await stamp(hash.digest("hex").slice(0, 12));
}
