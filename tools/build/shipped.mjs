import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { readdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

process.chdir(fileURLToPath(new URL("../../", import.meta.url)));
const CRATE = "src_rust", MANIFEST = `--manifest-path ${CRATE}/Cargo.toml`, HASHES = "shipped/hashes.json";
const UNBUILT = ["target", "tests", "rustfmt.toml"];
const SOURCES = [...readdirSync(CRATE).filter((name) => !UNBUILT.includes(name)).map((name) => `${CRATE}/${name}`), "import"];
const BUILT = ["shipped/solves", "shipped/wasm"];

const filesOf = (path) => statSync(path).isFile() ? [path]
  : readdirSync(path).flatMap((name) => filesOf(`${path}/${name}`));
// Line endings differ between Windows and the runner, so text counts the same with either.
const content = (file) => file.endsWith(".wasm") ? readFileSync(file) : readFileSync(file, "utf8").replaceAll("\r\n", "\n");
function hashOf(paths) {
  const files = paths.flatMap(filesOf).sort(), hash = createHash("sha256");
  for (const file of files) hash.update(`${file}\0`).update(content(file)).update("\0");
  return hash.digest("hex").slice(0, 16);
}
function fail(why) {
  console.error(why);
  process.exit(1);
}
function run(command) {
  console.log(`> ${command}`);
  if (spawnSync(command, { shell: true, stdio: "inherit" }).status !== 0) fail(`shipped/ is not ready to publish: ${command} failed`);
}

function make() {
  const sources = hashOf(SOURCES);
  rmSync(HASHES, { force: true });
  run(`cargo test ${MANIFEST} --profile quick`);
  run("npm run wasm");
  run(`cargo run ${MANIFEST} --release -- precompute shipped/solves ${sources}`);
  if (hashOf(SOURCES) !== sources) fail("src_rust/ or import/ changed during the precompute: run it again");
  writeFileSync(HASHES, `${JSON.stringify({ sources, built: hashOf(BUILT) }, null, 2)}\n`);
}
function check() {
  let made;
  try {
    made = JSON.parse(readFileSync(HASHES, "utf8"));
  } catch {
    fail(`no ${HASHES}: run npm run precompute to the end, then commit shipped/`);
  }
  if (made.sources !== hashOf(SOURCES))
    fail("src_rust/ or import/ is not what shipped/ was made from: run npm run precompute and commit shipped/");
  if (made.built !== hashOf(BUILT)) fail("shipped/ is not what the precompute wrote: commit all of it, or run it again");
  console.log(`shipped/ matches its sources (${made.sources})`);
}

({ make, check })[process.argv[2]]();
