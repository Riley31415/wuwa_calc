import { Worker } from "node:worker_threads";
import { writeFileSync, mkdirSync } from "node:fs";
import { Cut, CUTS, P, toWire, readingFromWire } from "./skbench.js";
import type { Job, Press, Reading, Step } from "./skbench.js";

const KEEP = Number(process.env.KEEP ?? 10), WORKERS = Number(process.env.WORKERS ?? 12),
  BATCH = Number(process.env.BATCH ?? 8);

const GROWS: Press[] = [P.Skill, P.Illation, P.Transmutation, P.Liberation, P.EchoesLiberation, P.MA, P.BA4, P.BA3,
  P.BA2, P.BA1];
const LIBERATIONS = new Set<Press>([P.Liberation, P.EchoesLiberation]);

interface Node { steps: Step[]; at: number; forte: number; cores: number; skill: boolean; lib: boolean; echo: boolean;
  conc: number }

const workers = await Promise.all(Array.from({ length: WORKERS }, () => new Promise<Worker>((ok) => {
  const w = new Worker(new URL("./skworker.js", import.meta.url));
  w.once("message", () => ok(w));
})));
const waiting = new Map<number, (r: Reading) => void>();
for (const w of workers) w.on("message", ({ id, out }) => {
  waiting.get(id)!(readingFromWire(out));
  waiting.delete(id);
});
let nextId = 0, runs = 0;
const evaluate = (job: Job): Promise<Reading> => new Promise((ok) => {
  const id = nextId++;
  waiting.set(id, ok);
  runs++;
  workers[id % WORKERS]!.postMessage({ id, job: toWire(job) });
});

interface Seen { at: number; conc: number; now: number; pend: number }
interface Found { steps: Step[]; echoAtEnd: boolean; frames: number; libAt: number | null; forteLeft: number;
  carried: number }

async function search(start: Node, opener: Step[] | null, wantForte: (left: number) => boolean, keep = KEEP,
    libBy = Infinity): Promise<Found[]> {
  const loop = opener !== null;
  const job = (steps: Step[], close: Step[]): Job => ({ loop, opener: opener ?? [], steps, close });
  const heap: Node[] = [start];
  const pop = (): Node => {
    let best = 0;
    for (let i = 1; i < heap.length; i++) if (heap[i]!.at < heap[best]!.at) best = i;
    return heap.splice(best, 1)[0]!;
  };
  const seen = new Map<string, Seen[]>();
  const results: Found[] = [];
  for (;;) {
    const kth = results.length >= keep ? results.map((r) => r.frames).sort((a, b) => a - b)[keep - 1]! : Infinity;
    const batch: Node[] = [];
    while (heap.length && batch.length < BATCH) {
      const n = pop();
      if (n.at > kth) {
        heap.length = 0;
        break;
      }
      batch.push(n);
    }
    if (!batch.length) break;
    const tasks: Promise<unknown>[] = [];
    const children: { next: Press; skill: boolean; lib: boolean; echo: boolean; r: Reading }[] = [];
    for (const n of batch) {
      const last = n.steps[n.steps.length - 1]![0];
      if (n.lib && n.conc >= 75) {
        const echoAtEnd = !n.echo;
        const steps = [...n.steps.slice(0, -1), [last, Cut.Last] as const];
        tasks.push(evaluate({ ...job(steps, echoAtEnd ? [[P.EchoSwap, Cut.Last], [P.Outro, Cut.Last]]
            : [[P.Outro, Cut.Last]]), repeat: loop }).then((r) => {
          if (r.error || !r.concOk || r.outroAt === null || !wantForte(r.forteLeft) || (r.libAt ?? Infinity) > libBy)
            return;
          results.push({ steps: r.steps, echoAtEnd, frames: r.outroAt, libAt: r.libAt, forteLeft: r.forteLeft,
            carried: r.carried });
        }));
      }
      if (n.steps.length >= 15 || (n.lib && n.conc >= 170) || (!n.lib && n.at > libBy)) continue;
      for (const next of GROWS) {
        if (next === P.Skill && n.skill) continue;
        if (LIBERATIONS.has(next) && n.lib) continue;
        for (const cut of CUTS) {
          const steps = [...n.steps.slice(0, -1), [last, cut] as const, [next, Cut.Last] as const];
          tasks.push(evaluate(job(steps, [[P.Probe, Cut.Last], [P.Outro, Cut.Last]])).then((r) => {
            if (!r.error && !Number.isNaN(r.concerto)) children.push({ next, skill: n.skill || next === P.Skill,
              lib: n.lib || LIBERATIONS.has(next), echo: n.echo || next === P.EchoesLiberation, r });
          }));
        }
      }
    }
    await Promise.all(tasks);
    for (const ch of children) {
      if ((ch.r.libAt ?? (ch.lib ? -Infinity : ch.r.lastStart)) > libBy) continue;
      const forte = ch.r.forte, cores = ch.r.cores;
      const key = `${GROWS.indexOf(ch.next)}|${forte}|${cores}|${ch.skill}|${ch.lib}|${ch.echo}`;
      const kept = seen.get(key) ?? [];
      // A string is dropped only if a kept one is no later and no worse on all three: Concerto landed,
      // in hand at the last press (an Outro waits on it), and still to land (it carries past a swap).
      const at = ch.r.lastStart, conc = ch.r.concerto, now = ch.r.concertoNow, pend = conc - now;
      const beats = (k: Seen): boolean => k.at <= at && k.conc >= conc && k.now >= now && k.pend >= pend;
      if (kept.some(beats)) continue;
      seen.set(key, [...kept.filter((k) => !(at <= k.at && conc >= k.conc && now >= k.now && pend >= k.pend)),
        { at, conc, now, pend }]);
      heap.push({ steps: ch.r.steps, at, forte, cores, skill: ch.skill, lib: ch.lib, echo: ch.echo, conc });
    }
  }
  return results.sort((a, b) => a.frames - b.frames).slice(0, keep);
}

const NAMES = new Map<Press, string>([[P.BA1, "BA1"], [P.BA2, "BA2"], [P.BA3, "BA3"], [P.BA4, "BA4"], [P.MA, "MA"],
  [P.Skill, "Skill"],
  [P.Illation, "Illation"], [P.Transmutation, "Transmutation"], [P.Liberation, "Liberation"], [P.EchoesLiberation,
    "echoes → Liberation"], [P.Intro, "Intro"]]);
const CUT_NAMES: Record<Cut, string> = { [Cut.Last]: "", [Cut.Insta]: ".insta()", [Cut.Hit]: ".hit(1)",
  [Cut.Dodge]: ".commit(0, DODGE)",
  [Cut.Jump]: ".commit(0, JUMP)", [Cut.InstaJump]: ".insta(JUMP)", [Cut.HitJump]: ".hit(1, JUMP)" };
const label = (f: Found): string => f.steps.map(([p, c]) => `${NAMES.get(p)}${CUT_NAMES[c]}`).join(" → ") + (f.echoAtEnd
  ? " → echoes → Outro" : " → Outro");

const written = (f: Found): Step[] => [...f.steps, ...(f.echoAtEnd ? [[P.EchoSwap, Cut.Last] as const] : []),
  [P.Outro, Cut.Last]];

const libText = (f: Found): string => (f.libAt === null ? "-" : `${(f.libAt / 60).toFixed(2)}s`);
function show(title: string, found: Found[]): void {
  console.log(`${title}: ${found.length} kept, ${runs} runs`);
  for (const f of found) console.log(
    `  ${(f.frames / 60).toFixed(2)}s lib ${libText(f)} forte ${f.forteLeft}  ${label(f)}`);
}

const preload = process.env.PRELOAD === "1";
const LIB_BY = Number(process.env.LIB_BY ?? Infinity);
const t0 = performance.now();
async function seed(steps: Step[], lib: boolean, what: string): Promise<Node> {
  const r = await evaluate({ loop: false, opener: [], steps, close: [[P.Probe, Cut.Last], [P.Outro, Cut.Last]] });
  if (r.error) throw new Error(`${what}: ${r.error}`);
  return { steps: r.steps, at: r.lastStart, forte: r.forte, cores: r.cores, skill: false, lib, echo: false,
    conc: r.concerto };
}
const FIXED: Partial<Record<string, Step[]>> = {
  ba123: [[P.BA1, Cut.Last], [P.BA2, Cut.Last], [P.BA3, Cut.Last], [P.Liberation, Cut.Last]],
  ba1: [[P.BA1, Cut.Last], [P.Liberation, Cut.Last]],
};
const fixed = FIXED[process.env.START ?? ""];
const first = fixed ? await seed(fixed, true, `START=${process.env.START}`) : await seed([[P.BA1, Cut.Last]], false,
  "Basic 1");
async function intro(o: Found): Promise<Node> {
  const r = await evaluate({ loop: true, opener: written(o), steps: [[P.Intro, Cut.Last]], close: [[P.Probe, Cut.Last],
    [P.Outro, Cut.Last]] });
  if (r.error) throw new Error(`Intro behind ${label(o)}: ${r.error}`);
  return { steps: r.steps, at: 0, forte: r.forte, cores: r.cores, skill: false, lib: false, echo: false,
    conc: r.concerto };
}
const loopsBehind = async (o: Found): Promise<Found[]> => search(await intro(o), written(o), (l) => l === o.forteLeft);
const pairing = (o: Found, l: Found): string => `  loop ${(l.frames / 60).toFixed(2)}s  opener `
  + `${(o.frames / 60).toFixed(2)}s lib ${libText(o)} forte ${o.forteLeft} carried ${o.carried.toFixed(1)}
    ${label(o)}
    ${label(l)}`;

const openers = await search(first, null, (left) => !preload || left >= 1, KEEP, LIB_BY);
show(`opener${preload ? ", leaving forte" : ""}`, openers);
if (!openers.length) throw new Error("no opener found");
const fastest = openers[0]!;
const behindFastest = await loopsBehind(fastest);
console.log("fastest opener:");
for (const l of behindFastest) console.log(pairing(fastest, l));

const LEFT = Number(process.env.LEFT ?? 1);
const carriers = await search(first, null, (left) => left === LEFT, Number(process.env.OPENERS ?? 200), LIB_BY);
const richest = carriers.reduce((a, b) => (b.carried > a.carried || (b.carried === a.carried && b.frames < a.frames) ? b
  : a));
console.log(
  `${carriers.length} openers leaving ${LEFT} forte; the most Concerto carried: ${richest.carried.toFixed(1)}`);
const loops = await loopsBehind(richest);
const fits: { opener: Found; loop: Found }[] = [];
if (loops.length) {
  const loop = loops[0]!;
  await Promise.all(carriers.map(async (o) => {
    const r = await evaluate({ loop: true, opener: written(o), steps: loop.steps, close: loop.echoAtEnd
      ? [[P.EchoSwap, Cut.Last], [P.Outro, Cut.Last]] : [[P.Outro, Cut.Last]], repeat: true });
    if (!r.error && r.concOk && r.outroAt !== null && r.outroAt <= loop.frames && r.forteLeft === LEFT)
      fits.push({ opener: o, loop });
  }));
  fits.sort((a, b) => a.opener.frames - b.opener.frames);
}
console.log(`fastest loop: ${runs} runs`);
for (const l of loops) console.log(pairing(richest, l));
console.log("  the fastest openers it plays behind as fast:");
for (const f of fits.slice(0, KEEP)) console.log(pairing(f.opener, f.loop));
mkdirSync(new URL("./out/", import.meta.url), { recursive: true });
writeFileSync(new URL(`./out/sksearch${preload ? "-preload" : ""}.json`, import.meta.url), JSON.stringify({
  fastestOpener: behindFastest.map((l) => [label(fastest), label(l)]),
  fastestLoop: fits.slice(0, KEEP).map((f) => [label(f.opener), label(f.loop)]),
}, null, 1));
console.log(`${Math.round(performance.now() - t0)}ms`);
for (const w of workers) await w.terminate();
