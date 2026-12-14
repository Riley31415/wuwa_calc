/** The game's tags that refuse a press, as the frames from its cast a press puts each on its owner. */
import { Genre, Input } from "./stats.js";

export interface Blocks {
  /** 不能切人: no swap out, an Outro included (wuwalab's `no_swap`); at least to a `timestop`'s end. */
  swap?: number;
  /** A transform echo's morph tag: every input but the swap, dodge and echo ones and none; no swap-in or Intro. */
  morph?: number;
  /** 输入硬直, refused by the common input check (a jump's take-off): Basic, Skill, Liberation, Echo, Tune Break. */
  input?: number;
  /** 不可闪避 / 禁止闪避: the dodge inputs. */
  dodge?: number;
}
export type Block = keyof Blocks;

const COMMON = new Set([Input.Basic, Input.BasicHold, Input.Skill, Input.SkillHold, Input.Liberation,
  Input.LiberationHold, Input.Echo, Input.TuneBreak]);
const PASSES_MORPH = new Set([Input.Background, Input.SwapOut, Input.Dash, Input.SuccessfulDodge, Input.Echo]);
/** Which presses each tag refuses. */
const REFUSES: Record<Block, (input: Input, genre: Genre | null) => boolean> = {
  swap: (_, genre) => genre === Genre.Outro,
  morph: (input) => !PASSES_MORPH.has(input),
  input: (input) => COMMON.has(input),
  dodge: (input) => input === Input.Dash || input === Input.SuccessfulDodge,
};
const BLOCKS = Object.keys(REFUSES) as Block[];

/** The frame from which none of `blocks` refuses a press on `input` of `genre`. */
export function blockedUntil(blocks: Readonly<Required<Blocks>>, input: Input, genre: Genre | null): number {
  let out = 0;
  for (const b of BLOCKS) if (blocks[b] > out && REFUSES[b](input, genre)) out = blocks[b];
  return out;
}
