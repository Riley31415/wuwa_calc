import { Buff } from "./gear.js";
import type { Grant, Gear } from "./gear.js";
import { ctx } from "../state/runtime.js";

const FIRST_DODGE = new Buff({ duration: 30 });
export const NO_DODGE = new Buff({ name: "No Dash/Dodge", duration: 60 });
// Order matters: granting FIRST_DODGE first would make the NO_DODGE line fire on the same dodge.
export const DODGE_GRANTS: Grant[] = [
  { on: () => ctx.slot!.isHeld(FIRST_DODGE), buff: NO_DODGE },
  { on: () => !ctx.slot!.isHeld(FIRST_DODGE), buff: FIRST_DODGE },
];
export const DODGE_LACKS: readonly Gear[] = [NO_DODGE];
