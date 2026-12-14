/** Each body type's plain presses: its dashes and successful dodges come off its own animations, the rest shared. */
import { Action, DEFAULT_DASH, DEFAULT_AIR_DASH, DEFAULT_JUMP, SUCCESSFUL_DODGE, SWAP, withForward } from "./action.js";
import type { ActionDef } from "./actiondef.js";
import type { Gear } from "./gear.js";
import { Body, Genre, Input } from "./stats.js";
import { DODGE_LACKS, DODGE_GRANTS } from "./dodge.js";

/** A body's moves, back (no direction held) and forward, on the tick the game fires each (a mid-frame one rounds up,
 *  a slowed one played tick by tick): each dash's cancel (skills 100002 and 100001, mid-air 100004 and 100003) and the
 *  successful dodge's next-attack window (100007, 100006). */
interface Moves {
  dash: number; dashF: number; air: number; airF: number; dodge: number; dodgeF: number;
  /** What its dashes cast and hold at, where not the plain 6 grounded and 7 mid-air. */
  dashPriority?: number;
  /** Its mid-air dash has the grounded one's start buff (1101003012), so the dodge lockout counts it too. */
  airLockout?: boolean;
  /** Its successful dodges' drops to 2 (back, forward), where not on their next-attack windows. */
  dodgeDrop?: readonly [number, number];
  /** Its successful dodges' 不可闪避 (back, forward): no dodge until then, played out or not. */
  noDodge?: readonly [number, number];
}
/** The successful dodges slow to 0.6 from 9 (buff 3099; a male body's forward one from 11.4, MaleS 10.2). FemaleS's
 *  drop to 2 before their windows. FemaleZ is Fleurdelys (Cartethyia's Manifest form: back slowed from 9.38, forward
 *  from 0), FemaleZ2 Aemeath's Mech (its dashes drop to 0 at 13 back, 12 forward cut out of a skill, 17 and 16 out
 *  of none; its dodges, any of four ways, slowed from 7.76). */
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
/** Which buff a body's presses wait on: a form's (`holds`), or none of the forms' (`lacks`, the resonator's own). */
export interface BodyGate { holds?: Gear; lacks?: readonly Gear[] }
const made = new Map<Body, readonly Action[]>();
/** What every resonator of `body` has below its own presses (`inputPriority` -1, a forward form -2): dashes and
 *  dodges, the jump and Swap. Behind a `gate`'s `holds`, a body a buff puts them in, dashes and dodges only. */
export function bodyPresses(body: Body, gate?: BodyGate): readonly Action[] {
  let out = gate ? undefined : made.get(body);
  if (out) return out;
  const f = FRAMES[body], holds = gate?.holds, formLacks = gate?.lacks?.length ? gate.lacks : undefined;
  const lacks = [...DODGE_LACKS, ...(formLacks ?? [])];
  // a form of the plain press on this body's frames, back then forward: a Tune Break stands in for it as for that one
  const pair = (root: Action, def: ActionDef, back: number, forward: number, ahead: ActionDef = {}): Action[] => {
    const a = new Action(root.name, { castPosition: root.def.castPosition, holds, ...def, inputPriority: -1,
      animFrames: back });
    a.formOf = root;
    const fwd = new Action(`${root.name} Forward`, { ...a.def, ...ahead, inputPriority: -2, animFrames: forward });
    return [a, withForward(a, fwd)];
  };
  const dp = f.dashPriority ?? 6, ap = f.dashPriority ?? 7, [drop, dropF] = f.dodgeDrop ?? [f.dodge, f.dodgeF];
  const [noDodge, noDodgeF] = f.noDodge ?? [0, 0];
  // the window lets an equal press out (8 held as 7), the drop a higher one (2): the later frees the rest
  const hold = (next: number, at: number) => ({ 0: 8, ...(next < at ? { [next]: 7 } : at < next ? { [at]: 2 } : {}) });
  out = [
    ...pair(DEFAULT_DASH, { input: Input.Dash, genre: Genre.Dash, animPriority: { 0: dp }, castPriority: dp, lacks,
      grants: DODGE_GRANTS }, f.dash, f.dashF),
    ...pair(DEFAULT_AIR_DASH, { input: Input.Dash, genre: Genre.Dash, animPriority: { 0: ap }, castPriority: ap,
      blocks: { swap: 12 }, ...(f.airLockout ? { lacks, grants: DODGE_GRANTS } : { lacks: formLacks }) },
    f.air, f.airF),
    ...pair(SUCCESSFUL_DODGE, { input: Input.SuccessfulDodge, genre: Genre.Dash, animPriority: hold(f.dodge, drop),
      castPriority: 8, lacks, grants: DODGE_GRANTS, blocks: { dodge: noDodge } }, Math.max(f.dodge, drop),
    Math.max(f.dodgeF, dropF), { animPriority: hold(f.dodgeF, dropF), blocks: { dodge: noDodgeF } }),
    ...(holds ? [] : [DEFAULT_JUMP, SWAP]),
  ];
  if (!gate) made.set(body, out);
  return out;
}
/** `body`'s plain successful dodge, back or forward: what a kit's own adds to where it moves the same. */
export const plainDodge = (body: Body, forward = false): Action => bodyPresses(body).find((a) =>
  a.input === Input.SuccessfulDodge && (a.inputPriority === -2) === forward)!;
