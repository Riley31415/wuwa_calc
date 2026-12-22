import type { Gear, GearDef } from "./gear.js";
import type { Mainslot } from "./resonator.js";
import type { Action, Cooldown } from "./action.js";
import type { ActionField } from "./field.js";
import type { Blocks } from "./blocks.js";
import type { Attribute, Type, Subtype, Cast, Scaling, Input, Position, Node } from "./stats.js";

// Implied is unwritten and plays as the last commit. Summon, Background and Resolver are set by
// the constructor or an echo's def, never written in a rotation.
export enum Timing { 
  Implied = "implied",
  // At its nth commit: 0 the last, -1 the one before.
  Commit = "commit",
  Instant = "instant",
  // Instant into a swap or an unanimated Outro, with no Tune Break ahead of it.
  InstaSwap = "instaswap",
  // At its nth hit: 1 the first, 0 the last, -1 the one before.
  Hit = "hit",
  Timed = "timed",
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
  // Per second, in place of the bar's own regen until their next press.
  staminaRate?: number;
  castForte1?: number;
  castForte2?: number;
  castForte3?: number;
  castForte4?: number;
  castForte5?: number;
  slot?: string;
  resetForte1?: boolean;
  resetForte2?: boolean;
  resetForte3?: boolean;
  resetForte4?: boolean;
  resetForte5?: boolean;
  input?: Input;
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
  minForte4?: number;
  maxForte4?: number;
  minForte5?: number;
  maxForte5?: number;
  minOfftune?: number;
  minStamina?: number;
  inputPriority?: number;
  keepsChain?: boolean;
  timing?: Timing.Summon;
  endPosition?: Position;
  resolve?: () => Action | null;
  mainslot?: Mainslot;
  animFrames?: number;
  animPriority?: Readonly<Record<number, number>>;
  castPriority?: number;
  blocks?: Blocks;
  qteFrames?: number;
  bullets?: BulletDef[];
  timestop?: readonly [number, number];
  motionStop?: readonly [number, number];
  field?: ActionField | null;
  cooldown?: number | Cooldown;
  cooldownFrames?: number;
  gameWait?: boolean;
}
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
  forte4?: number;
  forte5?: number;
  element?: Attribute | null;
  type?: Type | null;
  subtype?: Subtype | null;
  updateDebuffs?: () => void;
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
  readonly forte4: number;
  readonly forte5: number;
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
