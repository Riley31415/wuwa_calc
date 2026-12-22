import { Buff } from "./gear.js";
import { addGain } from "../state/gauges.js";
import { applyCurrent } from "../hooks/stacks.js";
import { ctx } from "../state/runtime.js";
import { Cast } from "./stats.js";
import type { ActionDef } from "./actiondef.js";
import type { Resonator } from "./resonator.js";

interface Giver { cast: Cast; concerto: number; cooldown: Buff; yields: boolean; owns: WeakMap<Resonator, boolean> }
const giver = (cast: Cast, concerto: number, seconds: number, yields = false): Giver =>
  ({ cast, concerto, cooldown: new Buff({ duration: Math.round(60 * seconds) }), yields, owns: new WeakMap() });
const GIVERS = new Map([giver(Cast.Intro, 1000, 1.5), giver(Cast.Liberation, 2000, 5, true),
  giver(Cast.PerfectDodge, 1000, 0.3)].map((g) => [g.cast, g]));

const ownsCast = (r: Resonator, g: Giver): boolean => {
  let out = g.owns.get(r);
  if (out === undefined) g.owns.set(r, (out = r.actions.some((a) => a.cast === g.cast && a.castConcerto > 0)));
  return out;
};

export function withGiver(def: ActionDef): (() => void) | undefined {
  const g = GIVERS.get(def.cast ?? Cast.None), own = def.updateBuffs;
  if (!g) return own;
  return () => {
    const slot = ctx.slot!;
    if (!slot.isHeld(g.cooldown) && !(g.yields && slot.resonator && ownsCast(slot.resonator, g))) {
      addGain({ concerto: g.concerto });
      applyCurrent(g.cooldown);
    }
    own?.();
  };
}
