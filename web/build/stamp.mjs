import { createHash } from "node:crypto";
import { mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { transformSync } from "esbuild";
import { DISABLED } from "./pages.mjs";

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

const withoutDisabled = (html) => DISABLED.reduce((text, page) =>
  text.replace(new RegExp(`^.*<a href="\\./${page}".*\r?\n`, "gm"), ""), html);
for (const f of readdirSync(pages).filter((name) => name.endsWith(".html"))) {
  if (DISABLED.includes(f.slice(0, -".html".length))) rmSync(new URL(f, site), { force: true });
  else write(new URL(f, site), withoutDisabled(readFileSync(new URL(f, pages), "utf8")).replaceAll("__BUILD__", id));
}
console.log(`build ${id}`);
