/** The dodge lockout: what every press on the Dodge input grants and can't be pressed under. */
import { transforms } from "./actionhelpers.js";
import { Buff } from "./gear.js";
import type { Grant, Gear } from "./gear.js";
import { ctx } from "../state/runtime.js";
import { revokeCurrent } from "../hooks/stacks.js";
import { Position } from "./stats.js";

/* ---------------------------------------------------------------------------- dodge lockout */
/** Hidden: 0.5s from a first ground dash/dodge, inside which a second locks every dash out (`NO_DASH`). */
const FIRST_GROUND_DASH = new Buff({ duration: 30 });
/** A second ground dash/dodge inside `FIRST_GROUND_DASH`: no dash or dodge, ground or air, for 1s. */
export const NO_DASH = new Buff({ name: "No Dash/Dodge", duration: 60 });
/** An air dash/dodge: no other until its owner is grounded again, or casts a transform echo. */
export const NO_AIR_DASH: Buff = new Buff({
  name: "No Air Dash/Dodge",
  // grounded as the press is cast (an arrival) or once it ends (a plunge), or into a transform echo
  updateBuffs: () => {
    if (ctx.slot!.position === Position.Grounded || transforms(ctx.act!)) revokeCurrent(NO_AIR_DASH);
  },
  afterAction: () => { if (ctx.slot!.position === Position.Grounded) revokeCurrent(NO_AIR_DASH); },
});
/** Where the dodge was pressed: its owner's stand as the cast finds it, before its `endPosition`. */
const pressedMidair = (): boolean => ctx.slot!.position === Position.Midair;
/** What every press on Dodge grants as it is cast, a kit's own and a successful dodge included: in the air
 *  `NO_AIR_DASH`; on the ground `FIRST_GROUND_DASH`, or `NO_DASH` where that still stands. */
export const DODGE_GRANTS: Grant[] = [
  { on: () => !pressedMidair() && ctx.slot!.isHeld(FIRST_GROUND_DASH), buff: NO_DASH },
  { on: () => !pressedMidair() && !ctx.slot!.isHeld(FIRST_GROUND_DASH), buff: FIRST_GROUND_DASH },
  { on: pressedMidair, buff: NO_AIR_DASH },
];
/** What a ground dodge can't be pressed under (its `lacks`), and an air one. */
export const GROUND_DODGE_LACKS: readonly Gear[] = [NO_DASH];
export const AIR_DODGE_LACKS: readonly Gear[] = [NO_DASH, NO_AIR_DASH];
