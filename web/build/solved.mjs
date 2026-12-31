import { execFileSync, spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { DISABLED } from "./pages.mjs";

process.chdir(fileURLToPath(new URL("../", import.meta.url)));
const CRATE = "../engine", SITE = "dist", HASHES = `${SITE}/hashes.json`, SOLVES = `${SITE}/solves`, KEPT = "kept";
const UNBUILT = ["target", "tests", "rustfmt.toml"];
const ENTRIES = ["index", "team", "tierlist", "resonators", "account", "insights", "state/rustworker"]
  .filter((name) => !DISABLED.includes(name));
const listed = (dir, not = []) => readdirSync(dir).filter((name) => !not.includes(name)).map((name) => `${dir}/${name}`);
const PARTS = {
  engine: {
    sources: () => [...listed(CRATE, UNBUILT), "../data"],
    built: () => [SOLVES, `${SITE}/wasm`],
    from: "engine/ or data/", remake: "npm run precompute",
  },
  pages: {
    sources: () => ["src", "build/pages.mjs", "build/stamp.mjs", "build/solved.mjs", "package-lock.json", "tsconfig.json"],
    built: () => listed(SITE, ["solves", "wasm", "hashes.json", "tools", "logs"]),
    from: "web/src/", remake: "npm run build",
  },
};

const filesOf = (path) => statSync(path).isFile() ? [path]
  : readdirSync(path).flatMap((name) => filesOf(`${path}/${name}`));
// Line endings differ between Windows and the runner, so text counts the same with either.
const content = (file) => file.endsWith(".wasm") ? readFileSync(file) : readFileSync(file, "utf8").replaceAll("\r\n", "\n");
function hashOf(paths) {
  const files = paths.flatMap(filesOf).sort(), hash = createHash("sha256");
  for (const file of files) hash.update(`${file}\0`).update(content(file)).update("\0");
  return hash.digest("hex").slice(0, 16);
}
const running = new Set();
function fail(why) {
  for (const child of running) child.kill();
  console.error(why);
  process.exit(1);
}
function run(program, args, stdio, env = {}, cwd = ".") {
  const command = [program, ...args].join(" "), start = Date.now(), said = [];
  console.log(`> ${command}`);
  return new Promise((done) => {
    const child = spawn(program, args, { stdio, cwd, env: { ...process.env, ...env } });
    running.add(child);
    for (const stream of [child.stdout, child.stderr]) stream?.on("data", (text) => said.push(text));
    child.on("error", (why) => fail(`${command}: ${why.message}`));
    child.on("close", (code) => {
      running.delete(child);
      if (code !== 0) fail(`${Buffer.concat(said)}\nthe site is not ready to publish: ${command} failed`);
      console.log(`${Math.round((Date.now() - start) / 1000)}s: ${command}`);
      done();
    });
  });
}
// Prints only where it fails, as two run at once. Run in the crate: cargo looks for `.cargo/config.toml` from there.
const cargo = (args, env) => run("cargo", args, "pipe", env, CRATE);
const featuresOf = (cpu) => execFileSync("rustc", ["--print", "cfg", "-C", `target-cpu=${cpu}`], { encoding: "utf8" })
  .split(/\r?\n/).filter((line) => line.startsWith("target_feature"));
// AVX2 and the like, where the processor has all of it: no GitHub runner is promised to.
function flags() {
  const wide = "x86-64-v3", own = process.arch === "x64" ? featuresOf("native") : [];
  const fits = own.length > 0 && featuresOf(wide).every((feature) => own.includes(feature));
  console.log(fits ? `solving with ${wide}` : "solving without AVX2: this processor lacks some of it");
  return fits ? { RUSTFLAGS: `${process.env.RUSTFLAGS ?? ""} -C target-cpu=${wide}`.trim() } : {};
}

async function wasm() {
  await cargo(["rustc", "--release", "--target", "wasm32-unknown-unknown", "--lib", "--crate-type", "cdylib"]);
  const built = `${CRATE}/target/wasm32-unknown-unknown/release/phrololab.wasm`;
  await catalog(built);
  cpSync(built, `${SITE}/wasm/phrololab.wasm`);
}
// The engine's own list of loadouts and teams, so that a page draws without the engine.
async function catalog(built) {
  const code = readFileSync(built), stamp = createHash("sha256").update(code).digest("hex").slice(0, 16);
  let rust = null;
  const text = (at, length) => new TextDecoder().decode(new Uint8Array(rust.memory.buffer, at, length));
  const page = { progress() {}, panicked(at, length) { console.error(text(at, length)); } };
  rust = (await WebAssembly.instantiate(code, { page })).instance.exports;
  const request = new TextEncoder().encode(JSON.stringify({ catalog: true })), at = rust.room(request.length);
  new Uint8Array(rust.memory.buffer, at, request.length).set(request);
  const length = rust.solve(), answer = JSON.parse(text(rust.answer(), length));
  if (!answer.loadouts?.length || !answer.teams?.length) fail(`the engine has no catalog: ${JSON.stringify(answer)}`);
  mkdirSync(`${SITE}/wasm`, { recursive: true });
  writeFileSync(`${SITE}/wasm/catalog.json`, JSON.stringify({ stamp, ...answer }));
}
// Solves only the teams that what changed since the last run can reach, and takes the others from `KEPT`.
async function solves(stamp) {
  if (process.argv.includes("fresh")) rmSync(KEPT, { recursive: true, force: true });
  await cargo(["test", "--profile", "solve"], flags());
  await run(`${CRATE}/target/solve/phrololab`, ["precompute", SOLVES, stamp, KEPT], "inherit");
}
async function pages() {
  await run(process.execPath, ["node_modules/typescript/bin/tsc"], "inherit");
  const { build } = await import("esbuild");
  for (const path of PARTS.pages.built()) rmSync(path, { recursive: true });
  await build({
    entryPoints: ENTRIES.map((name) => `src/${name}.ts`), entryNames: "[name]", outdir: `${SITE}/bundle`,
    bundle: true, splitting: true, format: "esm", minify: true,
  });
  await run(process.execPath, ["build/stamp.mjs", SITE], "inherit");
}

const made = () => existsSync(HASHES) ? JSON.parse(readFileSync(HASHES, "utf8")) : {};
// Each part's hashes are gone while it is remade, so one stopped halfway is never published.
async function remake(names, work) {
  const hashes = made(), sources = names.map((name) => hashOf(PARTS[name].sources()));
  const write = () => writeFileSync(HASHES, `${JSON.stringify(hashes, null, 2)}\n`);
  for (const name of names) delete hashes[name];
  mkdirSync(SITE, { recursive: true });
  write();
  await work(sources);
  names.forEach((name, i) => {
    const { sources: from, built, from: folder } = PARTS[name];
    if (hashOf(from()) !== sources[i]) fail(`${folder} changed while the site was made from it: run it again`);
    hashes[name] = { sources: sources[i], built: hashOf(built()) };
  });
  write();
}
const make = () => remake(["engine", "pages"], ([stamp]) => Promise.all([wasm(), solves(stamp), pages()]));
const build = () => remake(["pages"], pages);
function check() {
  const hashes = made();
  for (const [name, { sources, built, from, remake: command }] of Object.entries(PARTS)) {
    if (hashes[name]?.sources !== hashOf(sources()))
      fail(`${from} is not what the site was made from: run ${command} to the end`);
    if (hashes[name].built !== hashOf(built())) fail(`the site is not what ${command} wrote: run it again`);
  }
  console.log("the site matches its sources");
}

await { make, build, check, wasm, catalog }[process.argv[2]](process.argv[3]);
