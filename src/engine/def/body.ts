import { Action, DASH_STAMINA, DEFAULT_DASH, DEFAULT_AIR_DASH, DEFAULT_JUMP, GLIDE, SUCCESSFUL_DODGE, SWAP, withForward } from "./action.js";
import type { ActionDef } from "./actiondef.js";
import type { Gear } from "./gear.js";
import { Body, Cast, Input } from "./stats.js";
import { DODGE_LACKS, DODGE_GRANTS } from "./dodge.js";

interface Moves {
  dash: number; dashF: number; air: number; airF: number; dodge: number; dodgeF: number;
  dashPriority?: number;
  airLockout?: boolean;
  dodgeDrop?: readonly [number, number];
  noDodge?: readonly [number, number];
}
const FRAMES: Record<Body, Moves> = {
  [Body.FemaleS]: { dash: 20, dashF: 21, air: 18, airF: 19, dodge: 32, dodgeF: 31, dodgeDrop: [31, 30],
    noDodge: [33, 30] },
  [Body.FemaleM]: { dash: 20, dashF: 21, air: 18, airF: 19, dodge: 32, dodgeF: 31, noDodge: [23, 22] },
  [Body.FemaleMS]: { dash: 20, dashF: 21, air: 18, airF: 19, dodge: 32, dodgeF: 31, noDodge: [23, 22] },
  [Body.FemaleXL]: { dash: 20, dashF: 21, air: 18, airF: 19, dodge: 31, dodgeF: 31, noDodge: [39, 39] },
  [Body.FemaleZ]: { dash: 19, dashF: 20, air: 19, airF: 20, dodge: 21, dodgeF: 26, dashPriority: 7, airLockout: true,
    dodgeDrop: [29, 35] },
  [Body.FemaleZ2]: { dash: 13, dashF: 12, air: 13, airF: 12, dodge: 29, dodgeF: 28, airLockout: true },
  [Body.MaleS]: { dash: 20, dashF: 21, air: 18, airF: 19, dodge: 31, dodgeF: 34, noDodge: [38, 38] },
  [Body.MaleM]: { dash: 20, dashF: 21, air: 18, airF: 19, dodge: 31, dodgeF: 35, noDodge: [38, 38] },
  [Body.MaleXL]: { dash: 18, dashF: 21, air: 18, airF: 19, dodge: 31, dodgeF: 35, noDodge: [39, 36] },
};
export interface BodyGate { holds?: Gear; lacks?: readonly Gear[] }
const made = new Map<Body, readonly Action[]>();
export function bodyPresses(body: Body, gate?: BodyGate): readonly Action[] {
  let out = gate ? undefined : made.get(body);
  if (out) return out;
  const f = FRAMES[body], holds = gate?.holds, formLacks = gate?.lacks?.length ? gate.lacks : undefined;
  const lacks = [...DODGE_LACKS, ...(formLacks ?? [])];
  const pair = (root: Action, def: ActionDef, back: number, forward: number, ahead: ActionDef = {}): Action[] => {
    const a = new Action(root.name, { castPosition: root.def.castPosition, holds,
      castStamina: DASH_STAMINA, ...def, inputPriority: -1, animFrames: back });
    a.formOf = root;
    const fwd = new Action(`${root.name} Forward`, { ...a.def, ...ahead, inputPriority: -2, animFrames: forward });
    return [a, withForward(a, fwd)];
  };
  const dp = f.dashPriority ?? 6, ap = f.dashPriority ?? 7, [drop, dropF] = f.dodgeDrop ?? [f.dodge, f.dodgeF];
  const [noDodge, noDodgeF] = f.noDodge ?? [0, 0];
  // `next` lets an equal priority in (8 held as 7), `at` any above 2.
  const hold = (next: number, at: number) => ({ 0: 8, ...(next < at ? { [next]: 7 } : at < next ? { [at]: 2 } : {}) });
  out = [
    ...pair(DEFAULT_DASH, { input: Input.Dash, cast: Cast.Dash, animPriority: { 0: dp }, castPriority: dp, lacks,
      grants: DODGE_GRANTS }, f.dash, f.dashF),
    ...pair(DEFAULT_AIR_DASH, { input: Input.Dash, cast: Cast.Dash, animPriority: { 0: ap }, castPriority: ap,
      blocks: { swap: 12 }, ...(f.airLockout ? { lacks, grants: DODGE_GRANTS } : { lacks: formLacks }) },
    f.air, f.airF),
    ...pair(SUCCESSFUL_DODGE, { input: Input.SuccessfulDodge, cast: Cast.Dash, animPriority: hold(f.dodge, drop),
      castPriority: 8, lacks, grants: DODGE_GRANTS, blocks: { dodge: noDodge } }, Math.max(f.dodge, drop),
    Math.max(f.dodgeF, dropF), { animPriority: hold(f.dodgeF, dropF), blocks: { dodge: noDodgeF } }),
    ...(holds ? [] : [DEFAULT_JUMP, GLIDE, SWAP]),
  ];
  if (!gate) made.set(body, out);
  return out;
}
export const plainDodge = (body: Body, forward = false): Action => bodyPresses(body).find((a) =>
  a.input === Input.SuccessfulDodge && (a.inputPriority === -2) === forward)!;
