// node tools/stamp.mjs — write the build id (a hash of index.css and dist/bundle/*.js) into every page: the stylesheet
// and entry script are fetched as ?v=<id>, so they cache until the next build changes them. Run after each bundle.
import { createHash } from "node:crypto";
import { readdirSync, readFileSync, writeFileSync } from "node:fs";

const root = new URL("../", import.meta.url);
const hash = createHash("sha1").update(readFileSync(new URL("index.css", root)));
const bundle = new URL("dist/bundle/", root);
for (const f of readdirSync(bundle).sort()) if (f.endsWith(".js")) hash.update(f).update(readFileSync(new URL(f, bundle)));
const id = hash.digest("hex").slice(0, 10);

for (const f of readdirSync(root)) {
  if (!f.endsWith(".html")) continue;
  const was = readFileSync(new URL(f, root), "utf8");
  const now = was
    .replace(/<html lang="en"(?: data-build="[0-9a-f]*")?>/, `<html lang="en" data-build="${id}">`)
    .replace(/<link rel="stylesheet" href="\.\/index\.css\?v=[0-9a-f]*">/,
      `<link rel="stylesheet" href="./index.css?v=${id}">`)
    .replace(/import\("\.\/dist\/bundle\/(\w+)\.js\?v=[0-9a-f]*"\)/, `import("./dist/bundle/$1.js?v=${id}")`)
    .replace(/(<link rel="modulepreload" href="\.\/dist\/bundle\/\w+\.js\?v=)[0-9a-f]*">/, `$1${id}">`);
  if (now !== was) writeFileSync(new URL(f, root), now);
}
console.log(`build ${id}`);
