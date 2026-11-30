/**
 * Solve the roster offline into `dist/solves/` (one file per state plus index.json), so the published
 * site opens onto a full table. The stamp (a hash of dist/bundle/) only keys browser-saved solves; the
 * page loads these files whatever its bundle, so only a kit or engine change needs a re-run. Fan-out is
 * worker_threads over this same file. Only one box is open per state on purpose — rows are the
 * cross of every open axis. Row counts: default 486 | sequences 3.5k | echoes 4.8k | weapons 9.7k.
 *
 * Every key is solved once; where two states ask for the same key it is solved and written by
 * whichever reaches it first, and `index.json` sends a state to each file its own keys landed in.
 *
 *     npm run build && npm run precompute
 *     npm run precompute -- repack     (the files already there, written again in the packed format: nothing solved)
 */
import { isMainThread, parentPort, Worker } from "node:worker_threads";
import { mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { cpus } from "node:os";
import { fileURLToPath } from "node:url";
import { ALL_TEAMS, teamKey } from "../resonators/teams.js";
import { teamFromKey, solveTeam, defaultFilters, bestKey, picksKey, filterSignature, hasBuild, TEAM_COSTS } from "./solver.js";
import type { Filters, Pick, Solved } from "./solver.js";
import { pack, unpack } from "./shipped.js";

/** One state's file, packed (`shipped.ts`) — refused where unpacking would not give the same solves back. */
function packed(save: { solves: [string, Solved][]; picks: [string, Pick[]][] }): string {
  const out = JSON.stringify(pack(save));
  if (JSON.stringify(unpack(JSON.parse(out))) !== JSON.stringify(save))
    throw new Error("a packed file did not unpack to its solves");
  return out;
}

/** Every resonator whose kit carries a Matrix: the set the pages turn on all at once (`mx=true`, and
 *  the value page always) — page/model.ts's `MATRIX_RESONATORS`, built the same way. */
const MATRIX = [...new Set(ALL_TEAMS.flatMap((t) => t.loadouts).filter((l) => l.resonator.matrix)
  .map((l) => l.resonator.name))];

/** The states the site ships: every Team Cost, each with no Matrix and with every Matrix on (`_mx`).
 *  Anything else a filter opens — a compare axis, one resonator's Matrix — solves in the browser.
 *  Built off `TEAM_COSTS` rather than written out, so a cost mode added to the type ships without
 *  anyone remembering this list. A team with no Matrix kit keys alike in both and is solved once. */
const STATES: Record<string, Partial<Filters>> = Object.fromEntries(TEAM_COSTS.flatMap((cost) => {
  const name = cost === defaultFilters().cost ? "default" : cost;
  return [[name, { cost }], [`${name}_mx`, { cost, matrix: MATRIX }]];
}));

const filtersFor = (state: string): Filters => ({ ...defaultFilters(), ...STATES[state] });

/** One team's states, solved back to back on one worker so they share its runs (`solveTeam`'s cache). */
interface Task { key: string; states: string[] }
interface Done { key: string; solved: [string, Solved][] }

if (isMainThread && process.argv[2] === "repack") {
  const dir = new URL("../../solves/", import.meta.url);
  let before = 0, after = 0;
  for (const f of readdirSync(dir)) {
    if (!f.endsWith(".json") || f === "index.json") continue;
    const text = readFileSync(new URL(f, dir), "utf8");
    const out = packed(unpack(JSON.parse(text)));
    writeFileSync(new URL(f, dir), out);
    before += text.length;
    after += out.length;
  }
  console.log(
    `repacked ${fileURLToPath(dir)}: ${(before / 1048576).toFixed(1)} MB -> ${(after / 1048576).toFixed(1)} MB`);
} else if (!isMainThread) {
  parentPort!.on("message", ({ key, states }: Task) => {
    const solved = states.map((state): [string, Solved] => [state, solveTeam(key, teamFromKey(key), filtersFor(state),
      null)]);
    parentPort!.postMessage({ key, solved });
  });
} else {
  const bundle = new URL("../../bundle/", import.meta.url);
  const hash = createHash("sha1");
  for (const f of readdirSync(bundle).sort()) if (f.endsWith(".js")) hash.update(readFileSync(new URL(f, bundle)));
  const stamp = hash.digest("hex").slice(0, 16);

  const keys = ALL_TEAMS.map((_, i) => teamKey(i));
  const membersOf = new Map(keys.map((key) => [key, teamFromKey(key)]));
  const solves = new Map(Object.keys(STATES).map((s) => [s, new Map<string, Solved>()]));
  const picks = new Map(Object.keys(STATES).map((s) => [s, new Map<string, Pick[]>()]));
  const rows: Record<string, number> = {};
  // every shipped row that threw, by error message: team and state each
  const errored = new Map<string, string[]>();

  // which state solves each key, and so which files a state has to be sent to
  const owner = new Map<string, string>();
  const needs = new Map<string, Set<string>>();
  const tasks = new Map<string, Task>();
  for (const state of Object.keys(STATES)) {
    const f = filtersFor(state);
    const files = new Set<string>();
    for (const key of keys) {
      const members = membersOf.get(key)!;
      // a team with a member that has no build at this state has no rows to ship (index.ts skips it too)
      if (!members.every((m) => hasBuild(m, f))) continue;
      for (const k of [bestKey(key, members, f), picksKey(key, members, f)]) {
        const at = owner.get(k);
        if (at !== undefined) { files.add(at); continue; }
        owner.set(k, state);
        files.add(state);
      }
      if (owner.get(bestKey(key, members, f)) !== state) continue;
      const task = tasks.get(key);
      if (task) task.states.push(state);
      else tasks.set(key, { key, states: [state] });
    }
    needs.set(state, files);
  }
  const queue = [...tasks.values()];
  const count = queue.reduce((n, t) => n + t.states.length, 0);
  const repeats = keys.length * Object.keys(STATES).length - count;

  const started = Date.now();
  let next = 0, done = 0;
  // past the cores, a few more threads still pay (12 of 16 measured best)
  const threads = Math.max(1, Math.min(12, cpus().length - 1, queue.length));
  const workers = Array.from({ length: threads }, () => new Worker(fileURLToPath(import.meta.url)));

  await new Promise<void>((resolve) => {
    let live = workers.length;
    const pump = (w: Worker): void => {
      if (next >= queue.length) {
        void w.terminate();
        if (--live === 0) resolve();
        return;
      }
      w.postMessage(queue[next++]);
    };
    for (const w of workers) {
      w.on("message", ({ key, solved: all }: Done) => {
        const members = membersOf.get(key)!;
        for (const [state, solved] of all) {
          const f = filtersFor(state);
          solves.get(state)!.set(bestKey(key, members, f), solved);
          const pk = picksKey(key, members, f);
          if (owner.get(pk) === state) picks.get(state)!.set(pk, solved.picks);
          rows[state] = (rows[state] ?? 0) + solved.rows.length;
          const error = [...solved.scores, ...(solved.hiddenScores ?? [])].find((s) => s.error !== undefined)?.error;
          if (error !== undefined) {
            const team = `${members.map((m) => m.name).join(" / ")} (${state})`;
            errored.set(error, [...(errored.get(error) ?? []), team]);
          }
          if (++done % 100 === 0 || done === count) {
            process.stdout.write(`\r${done}/${count} solves  ${((Date.now() - started) / 1000).toFixed(0)}s   `);
          }
        }
        pump(w);
      });
      w.on("error", (err) => { console.error(err); process.exit(1); });
      pump(w);
    }
  });

  // keyed by filter signature, the same string the page looks up; rebuilt from scratch each run
  const dir = new URL("../../solves/", import.meta.url);
  rmSync(dir, { recursive: true, force: true });
  mkdirSync(dir, { recursive: true });
  const index: { stamp: string; states: Record<string, string[]> } = { stamp, states: {} };
  const sizes: [string, number][] = [];
  for (const state of Object.keys(STATES)) {
    const file = `${state}.json`;
    index.states[filterSignature(filtersFor(state))] = [...needs.get(state)!].map((s) => `${s}.json`);
    const path = new URL(file, dir);
    writeFileSync(path, packed({ solves: [...solves.get(state)!], picks: [...picks.get(state)!] }));
    sizes.push([state, readFileSync(path).length]);
  }
  writeFileSync(new URL("index.json", dir), JSON.stringify(index));

  const mb = (n: number): string => `${(n / 1024 / 1024).toFixed(1)} MB`;
  console.log(
    `\n\nwrote ${fileURLToPath(dir)}  —  stamp ${stamp}, ${keys.length} teams per state, ${repeats} repeats skipped`);
  for (const [state, bytes] of sizes) {
    const also = [...needs.get(state)!].filter((s) => s !== state);
    console.log(`  ${state.padEnd(16)} ${String(solves.get(state)!.size).padStart(4)} solves `
      + `${String(rows[state] ?? 0).padStart(6)} rows  `
        + `${mb(bytes).padStart(9)}${also.length ? `   + ${also.join(", ")}` : ""}`);
  }
  const total = sizes.reduce((s, [, b]) => s + b, 0);
  console.log(`  ${"total".padEnd(10)} ${String(Object.values(rows).reduce((a, b) => a + b, 0)).padStart(7)} rows  `
    + `${mb(total).padStart(9)}`);
  if (!errored.size) console.log("\nno errored rows");
  else {
    // written and shipped as error rows all the same, but the run exits 1 and says so last, in red
    const threw = [...errored.values()].reduce((n, t) => n + t.length, 0);
    const bar = "!".repeat(100);
    const lines = [bar, `${threw} SOLVE(S) THREW — shipped as error rows, ${errored.size} distinct error(s):`, ""];
    for (const [error, teams] of errored) {
      lines.push(`${teams.length}x  ${error}`);
      for (const t of teams) lines.push(`      ${t}`);
      lines.push("");
    }
    lines.push(bar);
    console.error(`\n\x1b[31m${lines.join("\n")}\x1b[0m`);
    process.exitCode = 1;
  }
}
