import { isMainThread, parentPort, Worker } from "node:worker_threads";
import { mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { cpus } from "node:os";
import { fileURLToPath } from "node:url";
import { ALL_TEAMS, teamKey } from "../resonators/teams.js";
import { teamFromKey, solveTeam, defaultFilters, bestKey, picksKey, filterSignature, hasBuild, TEAM_COSTS } from "./solver.js";
import type { Filters, Pick, Solved } from "./solver.js";
import { pack, unpack } from "./shipped.js";

function packed(save: { solves: [string, Solved][]; picks: [string, Pick[]][] }): string {
  const out = JSON.stringify(pack(save));
  const exact = (x: unknown): string => JSON.stringify(x, (k, v: unknown) =>
    (k === "seconds" || k === "total" || k === "bySlot" ? undefined : v));
  if (exact(unpack(JSON.parse(out))) !== exact(save) || JSON.stringify(pack(unpack(JSON.parse(out)))) !== out)
    throw new Error("a packed file did not unpack to its solves");
  return out;
}

const MATRIX = [...new Set(ALL_TEAMS.flatMap((t) => t.loadouts).filter((l) => l.resonator.matrix)
  .map((l) => l.resonator.name))];

const STATES: Record<string, Partial<Filters>> = Object.fromEntries(TEAM_COSTS.flatMap((cost) => {
  const name = cost === defaultFilters().cost ? "default" : cost;
  return [[name, { cost }], [`${name}_mx`, { cost, matrix: MATRIX }]];
}));

const filtersFor = (state: string): Filters => ({ ...defaultFilters(), ...STATES[state] });

interface Task { key: string; states: string[] }
interface Done { key: string; solved: [string, Solved][] }

if (!isMainThread) {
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
  const errored = new Map<string, string[]>();

  const owner = new Map<string, string>();
  const needs = new Map<string, Set<string>>();
  const tasks = new Map<string, Task>();
  for (const state of Object.keys(STATES)) {
    const f = filtersFor(state);
    const files = new Set<string>();
    for (const key of keys) {
      const members = membersOf.get(key)!;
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
  // 12 measured best of 16.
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
