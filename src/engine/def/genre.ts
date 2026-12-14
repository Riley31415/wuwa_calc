/** The Concerto every resonator gains on a press of some genres (the game's shared buffs 3127, 1101002010 and 3134),
 *  each on its own cooldown: the Action constructor puts it on every press of that genre, so no kit writes it. */
import { Buff } from "./gear.js";
import { addGain } from "../state/gauges.js";
import { applyCurrent } from "../hooks/stacks.js";
import { ctx } from "../state/runtime.js";
import { Genre, Input } from "./stats.js";
import type { ActionDef } from "./actiondef.js";
import type { Resonator } from "./resonator.js";

/** `cooldown` is hidden, held by the caster. `yields`: a kit whose presses of the genre bank cast Concerto of their own
 *  never gets this one (Carlotta's Liberations carry their own buffs in the game data, Shorekeeper's Intros don't). */
interface Giver { genre: Genre; concerto: number; cooldown: Buff; yields: boolean; owns: WeakMap<Resonator, boolean> }
const giver = (genre: Genre, concerto: number, seconds: number, yields = false): Giver =>
  ({ genre, concerto, cooldown: new Buff({ duration: Math.round(60 * seconds) }), yields, owns: new WeakMap() });
const INTRO = giver(Genre.Intro, 1000, 1.5);
const LIBERATION = giver(Genre.Liberation, 2000, 5, true);
/** The game's perfect dodge: here a dodge on `Input.SuccessfulDodge`, the press every dodge counter follows. */
const DODGE = giver(Genre.Dash, 1000, 0.3);

const giverOf = (def: ActionDef): Giver | null => def.genre === Genre.Intro ? INTRO
  : def.genre === Genre.Liberation ? LIBERATION : def.input === Input.SuccessfulDodge ? DODGE : null;

/** Whether `r`'s own presses of `g`'s genre bank cast Concerto, read once per resonator. */
const ownsGenre = (r: Resonator, g: Giver): boolean => {
  let out = g.owns.get(r);
  if (out === undefined) g.owns.set(r, (out = r.actions.some((a) => a.genre === g.genre && a.castConcerto > 0)));
  return out;
};

/** `def.updateBuffs` behind its genre's giver: the Concerto banks with the cast, under the press's own name, unless the
 *  caster's cooldown on it stands or their kit's own replaces it (`yields`). */
export function withGiver(def: ActionDef): (() => void) | undefined {
  const g = giverOf(def), own = def.updateBuffs;
  if (!g) return own;
  return () => {
    const slot = ctx.slot!;
    if (!slot.isHeld(g.cooldown) && !(g.yields && slot.resonator && ownsGenre(slot.resonator, g))) {
      addGain({ concerto: g.concerto });
      applyCurrent(g.cooldown);
    }
    own?.();
  };
}
