import type { Gear, GearDef } from "./gear.js";
import type { Mainslot } from "./resonator.js";
import type { Action, Cooldown } from "./action.js";
import type { ActionField } from "./field.js";
import type { Blocks } from "./blocks.js";
import type { Change } from "./change.js";
import type { Attribute, Type, Subtype, Cast, Scaling, Input, Position, Node } from "./stats.js";
import type { StaminaGain, StaminaRate } from "../state/stamina.js";

// Implied is unwritten and plays as the last commit. Summon, Background and Resolver are set by
// the constructor or an echo's def, never written in a rotation.
export enum Timing { 
  Implied = "implied",
  // At its nth commit: 0 the last, -1 the one before.
  Commit = "commit",
  Instant = "instant",
  // At its nth hit: 0 the last, -1 the one before.
  Hit = "hit",
  Summon = "summon", 
  Background = "background",
  Resolver = "resolver",
}

export enum BreakIntent {
  Default = "default",
  NoBreak = "nobreak",
}

export interface Delays { precision: number; holdBuffer: number }
let BASE_DELAYS: Delays = { precision: 10, holdBuffer: 12 };
// Always one object per set: caches compare it by identity to know they are stale.
export let DELAYS: Delays = BASE_DELAYS;
export let INPUT_PRECISION = BASE_DELAYS.precision, HOLD_BUFFER = BASE_DELAYS.holdBuffer;

export const delaysWith = (d: Partial<Delays>): Delays =>
  ({ ...BASE_DELAYS, ...Object.fromEntries(Object.entries(d).filter(([, v]) => v !== undefined)) });
export const delaysOf = (d: Delays | null): Delays => d ?? BASE_DELAYS;
export function setDelays(d: Partial<Delays>): void {
  BASE_DELAYS = delaysWith(d);
  useDelays(null);
}
export function useDelays(d: Delays | null): void {
  const at = delaysOf(d);
  if (at === DELAYS) return;
  DELAYS = at;
  ({ precision: INPUT_PRECISION, holdBuffer: HOLD_BUFFER } = at);
}
export function atDelays<T>(d: Delays | null, f: () => T): T {
  const was = DELAYS;
  useDelays(d);
  try {
    return f();
  } finally {
    useDelays(was);
  }
}

export function splitStop(from: number, len: number, frames: number, played: number): { own: number; banked: number } {
  if (!len || (from > 0 && from >= played)) return { own: 0, banked: 0 };
  const own = Math.max(0, Math.min(from + len, frames) - from);
  return { own, banked: len - own };
}

export interface ActionDef extends GearDef {
  element?: Attribute | null;
  type?: Type | null;
  subtype?: Subtype | null;
  cast?: Cast;
  subcast?: Cast;
  node?: Node | null;
  scaling?: Scaling | null;
  castEnergy?: number;
  castConcerto?: number;
  castOfftune?: number;
  castStamina?: number;
  // What moves the bar after the cast, by frame, and what takes the place of its regen from one frame to another: both
  // end with their next press.
  stamina?: readonly StaminaGain[];
  staminaRate?: readonly StaminaRate[];
  castForte1?: number;
  castForte2?: number;
  castForte3?: number;
  slot?: string;
  resetForte1?: boolean;
  resetForte2?: boolean;
  resetForte3?: boolean;
  // Several where the text names several buttons; the first is the one a rotation presses.
  input?: Input | readonly Input[];
  after?: ActionList;
  notAfter?: ActionList;
  castPosition?: Position;
  holds?: GearList;
  lacks?: GearList;
  minConcerto?: number;
  maxConcerto?: number;
  minForte1?: number;
  maxForte1?: number;
  minForte2?: number;
  maxForte2?: number;
  minForte3?: number;
  maxForte3?: number;
  minOfftune?: number;
  minStamina?: number;
  inputPriority?: number;
  keepsChain?: boolean;
  endsOnReturn?: boolean;
  timing?: Timing.Summon;
  endPosition?: Position;
  resolve?: () => Action | null;
  mainslot?: Mainslot;
  chainFrame?: number;
  breakPoint?: number;
  endSkill?: number;
  fieldFrames?: number;
  animPriority?: Readonly<Record<number, number>>;
  castPriority?: number;
  blocks?: Blocks;
  qteFrames?: number;
  bullets?: BulletDef[];
  // The Tune Break button goes as this is cast, no hit bringing it back before this frame; false: it stays.
  clearsBreak?: number | false;
  timestop?: readonly [number, number];
  motionStop?: readonly [number, number];
  field?: ActionField | null;
  cooldown?: number | Cooldown;
  cooldownFrames?: number;
  waits?: true | (() => Wait);
}
// `game`: counted on the game clock, not the real one. `press`: the kit's own wait press, in place of `WAIT`.
export interface Wait { frames: number; what: string; game?: boolean; press?: Action }
export interface BulletDef {
  hitFrame: number;
  commitFrame?: number;
  mv?: number;
  energy?: number;
  concerto?: number;
  offtune?: number;
  forte1?: number;
  forte2?: number;
  forte3?: number;
  element?: Attribute | null;
  type?: Type | null;
  subtype?: Subtype | null;
  updateDebuffs?: () => void;
  atHit?: Change | Change[];
  hitGlobal?: () => void;
}
export interface Bullet extends Readonly<BulletDef> {
  readonly commitFrame: number;
  readonly mv: number;
  readonly energy: number;
  readonly concerto: number;
  readonly offtune: number;
  readonly forte1: number;
  readonly forte2: number;
  readonly forte3: number;
  readonly element: Attribute | null;
  readonly type: Type | null;
  readonly subtype: Subtype | null;
  readonly index: number;
}
export interface CooldownDef {
  frames: number | (() => number);
  charges?: number | (() => number);
}
export type ActionList = readonly Action[];
export type GearList = Gear | readonly Gear[];
