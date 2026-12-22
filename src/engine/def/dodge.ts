import { Buff } from "./gear.js";
import type { Grant, Gear } from "./gear.js";
import { ctx } from "../state/runtime.js";

const FIRST_DASH = new Buff({ duration: 30 });
export const NO_DASH = new Buff({ name: "No Dash/Dodge", duration: 60 });
// Order matters: granting FIRST_DASH first would make the NO_DASH line fire on the same dodge.
export const DODGE_GRANTS: Grant[] = [
  { on: () => ctx.slot!.isHeld(FIRST_DASH), buff: NO_DASH },
  { on: () => !ctx.slot!.isHeld(FIRST_DASH), buff: FIRST_DASH },
];
export const DODGE_LACKS: readonly Gear[] = [NO_DASH];
