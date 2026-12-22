import { Cast, Input } from "./stats.js";

export interface Blocks {
  swap?: number;
  morph?: number;
  input?: number;
  dodge?: number;
}
export type Block = keyof Blocks;

const COMMON = new Set([Input.Basic, Input.BasicHold, Input.Skill, Input.SkillHold, Input.Liberation,
  Input.LiberationHold, Input.Echo, Input.TuneBreak]);
const PASSES_MORPH = new Set([Input.Background, Input.SwapOut, Input.Dash, Input.SuccessfulDodge, Input.Echo]);
const REFUSES: Record<Block, (input: Input, cast: Cast | null) => boolean> = {
  swap: (_, cast) => cast === Cast.Outro,
  morph: (input) => !PASSES_MORPH.has(input),
  input: (input) => COMMON.has(input),
  dodge: (input) => input === Input.Dash || input === Input.SuccessfulDodge,
};
const BLOCKS = Object.keys(REFUSES) as Block[];

export function blockedUntil(blocks: Readonly<Required<Blocks>>, input: Input, cast: Cast | null): number {
  let out = 0;
  for (const b of BLOCKS) if (blocks[b] > out && REFUSES[b](input, cast)) out = blocks[b];
  return out;
}
