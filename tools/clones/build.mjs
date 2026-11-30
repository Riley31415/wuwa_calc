// node tools/clones/build.mjs [--watch] — the clones tool's bundle, into tools/clones/out, off tsc's dist/. The site's
// own team page and solver are bundled over teams.ts in place of the roster, the clones copied in by hooks.mjs's rule.
import { build, context } from "esbuild";
import { createHash } from "node:crypto";
import { readFile, writeFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { clones, cloneSource } from "./hooks.mjs";

const root = fileURLToPath(new URL("../../", import.meta.url));
const ROSTER = resolve(root, "dist/src/resonators/teams.js"), OURS = resolve(root, "dist/tools/clones/teams.js");
// a drive letter reads in either case, depending on who launched node
const same = (a, b) => a.toLowerCase() === b.toLowerCase();

const plugin = {
  name: "clones",
  setup(b) {
    // every import of the roster is the clones' own
    b.onResolve({ filter: /teams\.js$/, namespace: "file" }, (a) =>
      (same(resolve(a.resolveDir, a.path), ROSTER) ? { path: OURS } : undefined));
    // `x.js?clone=N` and what it imports live in namespace `cloneN`: the same files, bundled once more per clone
    b.onResolve({ filter: /\?clone=\d+$/ }, (a) => ({
      path: resolve(a.resolveDir, a.path.replace(/\?clone=\d+$/, "")), namespace: `clone${/\d+$/.exec(a.path)[0]}`,
    }));
    for (const n of [1, 2, 3]) {
      const namespace = `clone${n}`;
      // the kit-side imports are this clone's too, everything else the page's one copy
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
// The pages as plain scripts, so the HTML opens straight off disk as well as off a server; `import.meta.url`, which
// pool.ts finds the worker beside, is the script's own address.
const pages = { ...shared, format: "iife", define: { "import.meta.url": "__clonesOut" },
  banner: { js: "var __clonesOut=document.currentScript.src;" },
  entryPoints: [{ in: "dist/tools/clones/clones.js", out: "clones" }, { in: "dist/src/page/team.js", out: "team" }] };
// the worker the pool starts where the page is served; off disk a browser refuses it and the page solves alone
const worker = { ...shared, format: "esm", entryPoints: [{ in: "dist/src/solve/solver.js", out: "solver" }] };

/** out/stamp.js: the id the pages keep their solves under off disk, where no dev.py stamps them (clones.html). */
const stamp = (id) => writeFile(resolve(root, "tools/clones/out/stamp.js"), `window.__clonesStamp="${id}";\n`);

if (process.argv.includes("--watch")) {
  // every rebuild is a new id: its files may not be on disk yet for a hash of them
  const restamp = { name: "stamp", setup: (b) => b.onEnd(() => stamp(Date.now())) };
  for (const o of [pages, worker]) await (await context({ ...o, plugins: [plugin, restamp] })).watch();
} else {
  await Promise.all([build(pages), build(worker)]);
  const hash = createHash("sha1");
  for (const f of ["clones", "team", "solver"]) hash.update(await readFile(resolve(root, `tools/clones/out/${f}.js`)));
  await stamp(hash.digest("hex").slice(0, 12));
}
