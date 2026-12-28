import { spawnSync } from 'node:child_process';
import { cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { basename, join } from 'node:path';

const plan = JSON.parse(readFileSync(new URL('build/plan.json', import.meta.url), 'utf8'));
const repetitions = Number(process.argv[2] ?? 5);
const scratch = mkdtempSync(join(tmpdir(), 'blood_engine-'));
const copy = join(scratch, 'copy');
let changes = 0;

function change() {
  changes += 1;
  for (const file of plan.changed.files) {
    const source = readFileSync(join(plan.from, file), 'utf8');
    if (source.split(plan.changed.line).length !== 2) throw new Error(`${file} has not one ${plan.changed.line}`);
    const line = plan.changed.line.replace('1e-7', `1.${String(changes).padStart(4, '0')}e-7`);
    writeFileSync(join(copy, file), source.replace(plan.changed.line, line));
  }
}

function seconds(side, step, cache) {
  const filled = text => text.replaceAll(plan.cache, cache);
  const own = Object.entries({ ...side.env, ...step.env }).map(([name, value]) => [name, filled(value)]);
  const [program, ...args] = side.command.map(filled);
  const env = { ...process.env, ...Object.fromEntries(own) };
  const start = process.hrtime.bigint();
  const done = spawnSync(program, args, { cwd: join(copy, side.folder), env, encoding: 'utf8', maxBuffer: 1 << 28 });
  const took = Number(process.hrtime.bigint() - start) / 1e9;
  if (done.status !== 0) throw new Error(`${side.command.join(' ')}\n${done.error ?? ''}${done.stdout}${done.stderr}`);
  return { took, said: done.stdout + done.stderr };
}

function spread(times) {
  const sorted = [...times].sort((a, b) => a - b);
  const middle = (sorted[(sorted.length - 1) >> 1] + sorted[sorted.length >> 1]) / 2;
  return `${sorted[0].toFixed(2)} / ${middle.toFixed(2)}`;
}

function measured(side, counted) {
  let cache, said;
  const cells = side.steps.map(step => {
    const times = [];
    for (let turn = 0; turn < repetitions; turn++) {
      if (step.is_clean) mkdirSync((cache = join(scratch, 'caches', `${(changes += 1)}`)), { recursive: true });
      if (step.is_changed) change();
      const ran = seconds(side, step, cache);
      times.push(ran.took);
      said = ran.said;
    }
    return spread(times);
  });
  const count = counted && said.match(new RegExp(counted));
  return { cells, count: count && (count[1] ?? count[2]) };
}

try {
  cpSync(plan.from, copy, { recursive: true, filter: path => !plan.left_out.includes(basename(path)) });
  for (const { title, head, rows, counted } of plan.tables) {
    console.log(`\n${title}, s: least / median of ${repetitions}\n`);
    for (const row of [head, head.map(() => '---')]) console.log(`| ${row.join(' | ')} |`);
    const counts = new Set();
    for (const { cells, sides } of rows) {
      const all = sides.map(side => measured(side, counted));
      const times = all[0].cells.flatMap((_, at) => all.map(({ cells: own }) => own[at]));
      if (counted) counts.add(all[0].count);
      console.log(`| ${[...cells, ...(counted ? [all[0].count] : []), ...times].join(' | ')} |`);
    }
    if (counts.size > 1) throw new Error(`the sides ran different tests: ${[...counts].join(', ')}`);
  }
} finally {
  rmSync(scratch, { recursive: true, force: true, maxRetries: 5 });
}
