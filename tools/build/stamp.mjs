// node tools/build/stamp.mjs — minify src/page/index.css into dist/bundle/index.min.css, then write the build id (a hash of
// that and dist/bundle/*.js) into every page: the sheet and entry script are fetched as ?v=<id>, cached until it changes.
import { createHash } from "node:crypto";
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { transformSync } from "esbuild";

const root = new URL("../../", import.meta.url);
const bundle = new URL("dist/bundle/", root);
const write = (url, text) => {
  let was = null;
  try {
    was = readFileSync(url, "utf8");
  } catch { /* not written yet */ }
  if (text !== was) writeFileSync(url, text);
};
// the pages load the minified sheet, tools/ pages the source; both sit two folders down, so its url()s hold for either
const css = transformSync(readFileSync(new URL("src/page/index.css", root), "utf8"), { loader: "css", minify: true }).code;
write(new URL("index.min.css", bundle), css);

const hash = createHash("sha1").update(css);
for (const f of readdirSync(bundle).sort()) if (f.endsWith(".js")) hash.update(f).update(readFileSync(new URL(f, bundle)));
const id = hash.digest("hex").slice(0, 10);

for (const f of readdirSync(root)) {
  if (!f.endsWith(".html")) continue;
  write(new URL(f, root), readFileSync(new URL(f, root), "utf8")
    .replace(/<html lang="en"(?: data-build="[0-9a-f]*")?>/, `<html lang="en" data-build="${id}">`)
    .replace(/<link rel="stylesheet" href="\.\/(?:dist\/bundle\/)?index(?:\.min)?\.css\?v=[0-9a-f]*">/,
      `<link rel="stylesheet" href="./dist/bundle/index.min.css?v=${id}">`)
    .replace(/import\("\.\/dist\/bundle\/(\w+)\.js\?v=[0-9a-f]*"\)/, `import("./dist/bundle/$1.js?v=${id}")`)
    .replace(/(<link rel="modulepreload" href="\.\/dist\/bundle\/\w+\.js\?v=)[0-9a-f]*">/, `$1${id}">`));
}
console.log(`build ${id}`);
