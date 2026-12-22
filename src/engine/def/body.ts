import { Action, DODGE_STAMINA, DEFAULT_DODGE, DEFAULT_AIR_DODGE, DEFAULT_JUMP, GLIDE, SUCCESSFUL_DODGE, SWAP, withForward } from "./action.js";
import type { ActionDef } from "./actiondef.js";
import type { Gear } from "./gear.js";
import { Body, Cast } from "./stats.js";
import { DODGE_LACKS, DODGE_GRANTS } from "./dodge.js";

interface Moves {
  ground: number; groundF: number; air: number; airF: number; perfect: number; perfectF: number;
  priority?: number;
  airLockout?: boolean;
  perfectDrop?: readonly [number, number];
  noDodge?: readonly [number, number];
}
const FRAMES: Record<Body, Moves> = {
  [Body.FemaleS]: { ground: 20, groundF: 21, air: 18, airF: 19, perfect: 32, perfectF: 31, perfectDrop: [31, 30],
    noDodge: [33, 30] },
  [Body.FemaleM]: { ground: 20, groundF: 21, air: 18, airF: 19, perfect: 32, perfectF: 31, noDodge: [23, 22] },
  [Body.FemaleMS]: { ground: 20, groundF: 21, air: 18, airF: 19, perfect: 32, perfectF: 31, noDodge: [23, 22] },
  [Body.FemaleXL]: { ground: 20, groundF: 21, air: 18, airF: 19, perfect: 31, perfectF: 31, noDodge: [39, 39] },
  [Body.FemaleZ]: { ground: 19, groundF: 20, air: 19, airF: 20, perfect: 21, perfectF: 26, priority: 7,
    airLockout: true,
    perfectDrop: [29, 35] },
  [Body.FemaleZ2]: { ground: 13, groundF: 12, air: 13, airF: 12, perfect: 29, perfectF: 28, airLockout: true },
  [Body.MaleS]: { ground: 20, groundF: 21, air: 18, airF: 19, perfect: 31, perfectF: 34, noDodge: [38, 38] },
  [Body.MaleM]: { ground: 20, groundF: 21, air: 18, airF: 19, perfect: 31, perfectF: 35, noDodge: [38, 38] },
  [Body.MaleXL]: { ground: 18, groundF: 21, air: 18, airF: 19, perfect: 31, perfectF: 35, noDodge: [39, 36] },
};
export interface BodyGate { holds?: Gear; lacks?: readonly Gear[] }
const made = new Map<Body, readonly Action[]>();
export function bodyPresses(body: Body, gate?: BodyGate): readonly Action[] {
  let out = gate ? undefined : made.get(body);
  if (out) return out;
  const f = FRAMES[body], holds = gate?.holds, formLacks = gate?.lacks?.length ? gate.lacks : undefined;
  const lacks = [...DODGE_LACKS, ...(formLacks ?? [])];
  const pair = (root: Action, def: ActionDef, back: number, forward: number, ahead: ActionDef = {}): Action[] => {
    const a = new Action("", { castPosition: root.def.castPosition, holds,
      castStamina: DODGE_STAMINA, ...def, inputPriority: -1, animFrames: back });
    a.formOf = root;
    const fwd = new Action("Forward", { ...a.def, ...ahead, inputPriority: -2, animFrames: forward });
    return [a, withForward(a, fwd)];
  };
  const dp = f.priority ?? 6, ap = f.priority ?? 7, [drop, dropF] = f.perfectDrop ?? [f.perfect, f.perfectF];
  const [noDodge, noDodgeF] = f.noDodge ?? [0, 0];
  // `next` lets an equal priority in (8 held as 7), `at` any above 2.
  const hold = (next: number, at: number) => ({ 0: 8, ...(next < at ? { [next]: 7 } : at < next ? { [at]: 2 } : {}) });
  out = [
    ...pair(DEFAULT_DODGE, { cast: Cast.GroundDodge, animPriority: { 0: dp },
      castPriority: dp, lacks, grants: DODGE_GRANTS }, f.ground, f.groundF),
    ...pair(DEFAULT_AIR_DODGE, { cast: Cast.AirDodge, animPriority: { 0: ap },
      castPriority: ap, blocks: { swap: 12 },
      ...(f.airLockout ? { lacks, grants: DODGE_GRANTS } : { lacks: formLacks }) }, f.air, f.airF),
    ...pair(SUCCESSFUL_DODGE, { cast: Cast.PerfectDodge, animPriority: hold(f.perfect, drop), castPriority: 8, lacks,
      grants: DODGE_GRANTS, blocks: { dodge: noDodge } },
    Math.max(f.perfect, drop), Math.max(f.perfectF, dropF),
    { animPriority: hold(f.perfectF, dropF), blocks: { dodge: noDodgeF } }),
    ...(holds ? [] : [DEFAULT_JUMP, GLIDE, SWAP]),
  ];
  if (!gate) made.set(body, out);
  return out;
}
export const plainDodge = (body: Body, forward = false): Action => bodyPresses(body).find((a) =>
  a.cast === Cast.PerfectDodge && (a.inputPriority === -2) === forward)!;
