import { Action, DODGE_STAMINA, DEFAULT_DODGE, DEFAULT_AIR_DODGE, DEFAULT_JUMP, GLIDE, SUCCESSFUL_DODGE, SWAP, withForward } from "./action.js";
import type { ActionDef } from "./actiondef.js";
import type { Gear } from "./gear.js";
import { Body, Cast } from "./stats.js";
import { DODGE_LACKS, DODGE_GRANTS } from "./dodge.js";

interface Moves {
  ground: number; groundF: number; air: number; airF: number; perfect: number; perfectF: number;
  priority?: number;
  airLockout?: boolean;
  airWindow?: number;
  airEnd?: number;
  perfectEnd: readonly [number, number];
  perfectDrop?: readonly [number, number];
  noDodge?: readonly [number, number];
}
const AIR = { air: 18, airF: 19, airWindow: 20, airEnd: 54 };
const FRAMES: Record<Body, Moves> = {
  [Body.FemaleS]: { ground: 20, groundF: 21, ...AIR, perfect: 32, perfectF: 31, perfectEnd: [47, 42],
    perfectDrop: [31, 30],
    noDodge: [33, 30] },
  [Body.FemaleM]: { ground: 20, groundF: 21, ...AIR, perfect: 32, perfectF: 31, perfectEnd: [47, 52],
    noDodge: [23, 22] },
  [Body.FemaleMS]: { ground: 20, groundF: 21, ...AIR, perfect: 32, perfectF: 31, perfectEnd: [47, 52],
    noDodge: [23, 22] },
  [Body.FemaleXL]: { ground: 20, groundF: 21, ...AIR, perfect: 31, perfectF: 31, perfectEnd: [48, 48],
    noDodge: [39, 39] },
  [Body.FemaleZ]: { ground: 19, groundF: 20, air: 19, airF: 20, perfect: 21, perfectF: 26, perfectEnd: [46, 48],
    priority: 7,
    airLockout: true,
    perfectDrop: [29, 35] },
  [Body.FemaleZ2]: { ground: 13, groundF: 12, air: 13, airF: 12, perfect: 29, perfectF: 28, perfectEnd: [50, 49],
    airLockout: true },
  [Body.MaleS]: { ground: 20, groundF: 21, ...AIR, perfect: 31, perfectF: 34, perfectEnd: [51, 50], noDodge: [38, 38] },
  [Body.MaleM]: { ground: 20, groundF: 21, ...AIR, perfect: 31, perfectF: 35, perfectEnd: [47, 47], noDodge: [38, 38] },
  [Body.MaleXL]: { ground: 18, groundF: 21, ...AIR, perfect: 31, perfectF: 35, perfectEnd: [48, 49],
    noDodge: [39, 36] },
};
export interface BodyGate { holds?: Gear; lacks?: readonly Gear[] }
const made = new Map<Body, readonly Action[]>();
export function bodyPresses(body: Body, gate?: BodyGate): readonly Action[] {
  let out = gate ? undefined : made.get(body);
  if (out) return out;
  const f = FRAMES[body], holds = gate?.holds, formLacks = gate?.lacks?.length ? gate.lacks : undefined;
  const lacks = [...DODGE_LACKS, ...(formLacks ?? [])];
  const pair = (root: Action, def: ActionDef, back: ActionDef, forward: ActionDef): Action[] => {
    const a = new Action("", { castPosition: root.def.castPosition, holds,
      castStamina: DODGE_STAMINA, ...def, ...back, inputPriority: -1 });
    a.formOf = root;
    return [a, withForward(a, new Action("Forward", { ...a.def, ...forward, inputPriority: -2 }))];
  };
  const dp = f.priority ?? 6, ap = f.priority ?? 7, [drop, dropF] = f.perfectDrop ?? [f.perfect, f.perfectF];
  const [noDodge, noDodgeF] = f.noDodge ?? [0, 0];
  const drops = (from: number, to: number, at: number) => ({ 0: from, [at]: to });
  const inAir = (free: number): ActionDef => ({ chainFrames: f.airWindow, totalFrames: f.airEnd ?? free,
    animPriority: drops(ap, 0, free) });
  const perfect = (window: number, at: number, end: number, dodge: number): ActionDef => ({ chainFrames: window,
    totalFrames: end, animPriority: drops(8, 2, at), blocks: { dodge } });
  out = [
    ...pair(DEFAULT_DODGE, { cast: Cast.GroundDodge, animPriority: { 0: dp },
      castPriority: dp, lacks, grants: DODGE_GRANTS }, { totalFrames: f.ground }, { totalFrames: f.groundF }),
    ...pair(DEFAULT_AIR_DODGE, { cast: Cast.AirDodge, castPriority: ap, blocks: { swap: 12 },
      ...(f.airLockout ? { lacks, grants: DODGE_GRANTS } : { lacks: formLacks }) }, inAir(f.air), inAir(f.airF)),
    ...pair(SUCCESSFUL_DODGE, { cast: Cast.PerfectDodge, castPriority: 8, lacks, grants: DODGE_GRANTS },
      perfect(f.perfect, drop, f.perfectEnd[0], noDodge), perfect(f.perfectF, dropF, f.perfectEnd[1], noDodgeF)),
    ...(holds ? [] : [DEFAULT_JUMP, GLIDE, SWAP]),
  ];
  if (!gate) made.set(body, out);
  return out;
}
export const plainDodge = (body: Body, forward = false): Action => bodyPresses(body).find((a) =>
  a.cast === Cast.PerfectDodge && (a.inputPriority === -2) === forward)!;
