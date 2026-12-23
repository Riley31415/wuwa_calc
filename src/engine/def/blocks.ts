import type { Action } from "./action.js";
import { Cast, Input } from "./stats.js";

export interface Blocks {
  swap?: number;
  morph?: number;
  arrival?: number;
  input?: number;
  dodge?: number;
  tuneBreak?: number;
}
type PressBlock = Exclude<keyof Blocks, "arrival">;

const COMMON = new Set([Input.Basic, Input.BasicHold, Input.Skill, Input.SkillHold, Input.Liberation,
  Input.LiberationHold, Input.Echo, Input.TuneBreak]);
const REFUSES: Record<PressBlock, (next: Action) => boolean> = {
  swap: (next) => next.cast === Cast.Outro,
  morph: (next) => next.input !== Input.None && !next.swapOut && next.input !== Input.Dodge &&
    next.input !== Input.Echo,
  input: (next) => COMMON.has(next.input),
  dodge: (next) => next.input === Input.Dodge,
  tuneBreak: (next) => next.input === Input.TuneBreak,
};
const BLOCKS = Object.keys(REFUSES) as PressBlock[];

export function blockedUntil(blocks: Readonly<Required<Blocks>>, next: Action): number {
  let out = 0;
  for (const b of BLOCKS) if (blocks[b] > out && REFUSES[b](next)) out = blocks[b];
  return out;
}
