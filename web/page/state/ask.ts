import type { Answered, Asked } from "./rustworker.js";

interface Waiting extends Asked {
  onShare?: (share: number) => void;
  onDrop?: () => void;
  done: (text: string | null) => void;
  failed: (error: Error) => void;
}

const WORKERS = Math.max(1, Math.min(8, navigator.hardwareConcurrency - 1));
const fetched = fetch(new URL("../wasm/phrololab.wasm", import.meta.url), { cache: "no-cache" });
const compiling = WebAssembly.compileStreaming(fetched);
export const engineStamp = fetched.then(({ headers }) => headers.get("etag") ?? headers.get("last-modified"));
const queue: Waiting[] = [], idle: Worker[] = [];
let asked = 0, workers = 0;

function startWorker(): Worker {
  workers++;
  const build = document.documentElement.dataset.build ?? "";
  return new Worker(new URL(`./rustworker.js?v=${build}`, import.meta.url), { type: "module" });
}
function handOut(): void {
  while (queue.length && (idle.length || workers < WORKERS)) {
    const worker = idle.pop() ?? startWorker(), { done, failed, onShare, onDrop: _, ...message } = queue.shift()!;
    worker.onmessage = ({ data }: MessageEvent<Answered>) => {
      if (data.kind === "share") {
        onShare?.(data.share);
        return;
      }
      idle.push(worker);
      if (data.kind === "answer") done(data.text);
      else failed(new Error(data.why));
      handOut();
    };
    worker.onerror = (e) => { failed(new Error(e.message)); };
    worker.postMessage(message satisfies Asked);
  }
}

// Null where it was dropped before its turn came.
export async function ask(request: unknown, { onShare, onDrop }: Pick<Waiting, "onShare" | "onDrop"> = {}):
    Promise<string | null> {
  const compiled = await compiling;
  return new Promise((done, failed) => {
    queue.push({ id: asked++, request, compiled, onShare, onDrop, done, failed });
    handOut();
  });
}
// Goes ahead of everything queued.
export async function askNow<T>(request: unknown): Promise<T> {
  const compiled = await compiling;
  const text = await new Promise<string | null>((done, failed) => {
    queue.unshift({ id: asked++, request, compiled, done, failed });
    handOut();
  });
  const answer = JSON.parse(text!) as T | { error: string };
  if (typeof answer === "object" && answer && "error" in answer && Object.keys(answer).length === 1) {
    throw new Error(answer.error);
  }
  return answer as T;
}
export function dropQueued(): void {
  for (const { done, onDrop } of queue.splice(0)) {
    onDrop?.();
    done(null);
  }
}
