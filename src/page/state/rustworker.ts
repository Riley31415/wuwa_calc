export interface Asked { id: number; request: unknown; compiled: WebAssembly.Module }
export type Answered = { kind: "answer"; id: number; text: string } | { kind: "failed"; id: number; why: string }
  | { kind: "share"; id: number; share: number };

interface Rust extends WebAssembly.Exports {
  memory: WebAssembly.Memory;
  room(length: number): number;
  solve(): number;
  answer(): number;
}
const isRust = (e: WebAssembly.Exports): e is Rust => ["memory", "room", "solve", "answer"].every((name) => name in e);

const SHARE_EVERY = 100;

let running: Rust | null = null;
let panic = "", answering = 0, shared = 0;

const read = ({ memory }: Rust, at: number, length: number): string =>
  new TextDecoder().decode(new Uint8Array(memory.buffer, at, length));

function share(done: number): void {
  if (performance.now() - shared < SHARE_EVERY) return;
  shared = performance.now();
  postMessage({ kind: "share", id: answering, share: done } satisfies Answered);
}
async function start(compiled: WebAssembly.Module): Promise<Rust> {
  const page = {
    progress: share,
    panicked: (at: number, length: number) => { if (running) panic = read(running, at, length); },
  };
  const { exports: rust } = await WebAssembly.instantiate(compiled, { page });
  if (!isRust(rust)) throw new Error("phrololab.wasm lacks what the page calls");
  return rust;
}
async function answer({ id, request, compiled }: Asked): Promise<string> {
  const rust = running ??= await start(compiled), bytes = new TextEncoder().encode(JSON.stringify(request));
  const at = rust.room(bytes.length);
  new Uint8Array(rust.memory.buffer, at, bytes.length).set(bytes);
  answering = id;
  const length = rust.solve();
  return read(rust, rust.answer(), length);
}

addEventListener("message", ({ data }: MessageEvent<Asked>) => {
  const { id } = data;
  answer(data).then((text): Answered => ({ kind: "answer", id, text }), (error: unknown): Answered => {
    running = null;
    return { kind: "failed", id, why: panic || String(error) };
  }).then((answered) => { postMessage(answered); }, reportError);
});
