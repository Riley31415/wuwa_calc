import { Cast } from "../engine/def/stats.js";
import { Buff } from "../engine/def/gear.js";
import type { Trigger } from "../engine/def/gear.js";
import { casting, isHeld, stacksOf, applyCurrent, addGain } from "../engine/hooks/context.js";
import { EchoRecord } from "../echoes/record.js";

export function concertoOn(cast: Cast, amount: number): () => void {
  const GAP = new Buff({ duration: 60 * 20 });
  return () => {
    if (!casting(cast) || isHeld(GAP)) return;
    addGain({ concerto: amount });
    applyCurrent(GAP, 1);
  };
}

export function stackEvery(frames: number, on: Trigger, stacks: Buff): () => void {
  const GAP = new Buff({ duration: frames });
  return () => {
    if (isHeld(GAP) || !on()) return;
    applyCurrent(stacks, 1);
    applyCurrent(GAP, 1);
  };
}

export function stackPerEcho(stacks: Buff): () => void {
  const WINDOW = new Buff({ duration: 60 * 10, lostOnSwap: true });
  const GAP = new Buff({ duration: 60 * 10 });
  const COUNTED = new Buff({ maxStacks: 2, lostWith: WINDOW });
  const echoes = new EchoRecord({ lostWith: WINDOW });
  return () => {
    if ((casting(Cast.Intro) || casting(Cast.Basic)) && !isHeld(GAP)) {
      applyCurrent(WINDOW, 1);
      applyCurrent(GAP, 1);
    }
    if (!casting(Cast.Echo) || !isHeld(WINDOW) || stacksOf(COUNTED) >= 2 || !echoes.claim()) return;
    applyCurrent(COUNTED, 1);
    applyCurrent(stacks, 1);
  };
}
