import { readFile } from 'node:fs/promises';

const [file, turns] = process.argv.slice(2);
const { instance } = await WebAssembly.instantiate(await readFile(file), {
  env: { now: () => process.hrtime.bigint(), say: (at, length) => process.stdout.write(text(at, length)) },
});
const { memory, bench, __wasm_call_ctors: construct } = instance.exports;
const text = (at, length) => new TextDecoder().decode(new Uint8Array(memory.buffer, at >>> 0, length));
construct?.();
for (let turn = 0; turn < Number(turns); turn++) bench();
