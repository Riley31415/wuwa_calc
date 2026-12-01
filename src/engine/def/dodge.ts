/** The dodge lockout: what every press on the Dodge input grants and can't be pressed under. */
import { Buff } from "./gear.js";
import type { Grant, Gear } from "./gear.js";
import { ctx } from "../state/runtime.js";

/* ---------------------------------------------------------------------------- dodge lockout */
/** Hidden: 0.5s from a first dash/dodge, inside which a second locks every dash out (`NO_DASH`). */
const FIRST_DASH = new Buff({ duration: 30 });
/** A second dash/dodge inside `FIRST_DASH`: no dash or dodge for 1s. */
export const NO_DASH = new Buff({ name: "No Dash/Dodge", duration: 60 });
/** What every press on Dodge grants as it is cast, ground or air, a kit's own and a successful dodge included:
 *  `FIRST_DASH`, or `NO_DASH` where that still stands. */
export const DODGE_GRANTS: Grant[] = [
  { on: () => ctx.slot!.isHeld(FIRST_DASH), buff: NO_DASH },
  { on: () => !ctx.slot!.isHeld(FIRST_DASH), buff: FIRST_DASH },
];
/** What a dodge can't be pressed under (its `lacks`). */
export const DODGE_LACKS: readonly Gear[] = [NO_DASH];
