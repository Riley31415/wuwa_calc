import { createHash } from "node:crypto";
import { mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { transformSync } from "esbuild";

const root = new URL("../", import.meta.url);
const pages = new URL("src/", root), site = new URL(`${process.argv[2]}/`, root), bundle = new URL("bundle/", site);
const write = (url, text) => {
  let was = null;
  try {
    was = readFileSync(url, "utf8");
  } catch {}
  if (text !== was) writeFileSync(url, text);
};
mkdirSync(bundle, { recursive: true });
const css = transformSync(readFileSync(new URL("index.css", pages), "utf8"), { loader: "css", minify: true })
  .code.replaceAll("../../assets/", "../assets/");
write(new URL("index.min.css", bundle), css);

const hash = createHash("sha1").update(css);
for (const f of readdirSync(bundle).sort()) if (f.endsWith(".js")) hash.update(f).update(readFileSync(new URL(f, bundle)));
const id = hash.digest("hex").slice(0, 10);

for (const f of readdirSync(pages).filter((name) => name.endsWith(".html")))
  write(new URL(f, site), readFileSync(new URL(f, pages), "utf8").replaceAll("__BUILD__", id));
console.log(`build ${id}`);
