/** What a kit writes to declare a press: `ActionDef`, its bullets and its cooldown. */
import type { Gear, GearDef } from "./gear.js";
import type { Mainslot } from "./resonator.js";
import type { Action, Cooldown } from "./action.js";
import type { ActionField } from "./field.js";
import type { Attribute, Type, Subtype, Cast, Scaling, Input, Position, Node } from "./stats.js";

/** How a press hands over to the next (`Action.timing`): written (`.commit(n)`, `.instant()`, `.hit(n)`,
 *  `.timed(n)`; `Implied` unwritten, played at its last commit, into a swap too), the
 *  engine solving the cut from it and the next press. The last three are set by the constructor alone and never
 *  written: `Summon` on a
 *  summon echo (it plays its animation out, cut into from the press before it), `Background` on an `Input.Background`
 *  press, an Outro or a swap (none of the clock: the only kind a kit may queue, dimmed on the page), `Resolver` on a
 *  resolver (never cast: it stands for the press it gives). */
export enum Timing { 
  Implied = "implied",
  /** At its nth commit to land (`commit(n)`, the step's `timedFrame`): 0 the last (the default), -1 the one before. */
  Commit = "commit",
  Instant = "instant",
  /** `Instant` into a swap or an Outro with no animation, and no Tune Break ahead of it (`instaSwap()`). */
  InstaSwap = "instaswap",
  /** At its nth hit to land (`hit(n)`, the step's `timedFrame`): 1 the first, 0 the last, -1 the one before. */
  Hit = "hit",
  Timed = "timed",
  Summon = "summon", 
  Background = "background",
  Resolver = "resolver",
}

/** Whether the engine may put its auto Tune Break behind a press (`Action.breakIntent`): `Default` wherever a full bar
 *  lets it, `NoBreak` never out of this press (`.noBreak()`), the break waiting for a later one. */
export enum BreakIntent {
  Default = "default",
  NoBreak = "nobreak",
}

/** Input timings, in frames: how late a precise input lands past its aim, and how long a press is held before it
 *  becomes a held input. */
export interface Delays { precision: number; holdBuffer: number }
let BASE_DELAYS: Delays = { precision: 10, holdBuffer: 12 };
/** The set in effect — the defaults, or a rotation's own while its member presses (`useDelays()`) — one
 *  object per set, so a cache made under one can tell it no longer stands; and each of it by name. */
export let DELAYS: Delays = BASE_DELAYS;
export let INPUT_PRECISION = BASE_DELAYS.precision, HOLD_BUFFER = BASE_DELAYS.holdBuffer;

/** The defaults with `d` laid over them, a key left undefined keeping its default: a rotation's own set
 *  (`Rotation.withDelays()`). */
export const delaysWith = (d: Partial<Delays>): Delays =>
  ({ ...BASE_DELAYS, ...Object.fromEntries(Object.entries(d).filter(([, v]) => v !== undefined)) });
/** A member's delays: their rotation's own, else the defaults. */
export const delaysOf = (d: Delays | null): Delays => d ?? BASE_DELAYS;
/** Replace the defaults for a test run (`setDelays({ precision: 1 })`). Call it before the kits load:
 *  an instant or on-hit cut keeps the bullets committed by its delay when its rotation is built. */
export function setDelays(d: Partial<Delays>): void {
  BASE_DELAYS = delaysWith(d);
  useDelays(null);
}
/** Put `d` in effect, or the defaults for null: the engine does as each member presses, by their rotation's. */
export function useDelays(d: Delays | null): void {
  const at = delaysOf(d);
  if (at === DELAYS) return;
  DELAYS = at;
  ({ precision: INPUT_PRECISION, holdBuffer: HOLD_BUFFER } = at);
}
/** `f` with `d` in effect, the set before it put back after: what reads a press's cut after its run (the
 *  page's frames) or ahead of it (a visit planned at a handoff). */
export function atDelays<T>(d: Delays | null, f: () => T): T {
  const was = DELAYS;
  useDelays(d);
  try {
    return f();
  } finally {
    useDelays(was);
  }
}

/** Of a stop running `len` frames from animation frame `from`, the frames inside the press's own
 *  `frames` and those it banks past them — none of either where the press is let go (`played`
 *  frames in all, its cut's delay included) before the stop begins. */
export function splitStop(from: number, len: number, frames: number, played: number): { own: number; banked: number } {
  if (!len || (from > 0 && from >= played)) return { own: 0, banked: 0 };
  const own = Math.max(0, Math.min(from + len, frames) - from);
  return { own, banked: len - own };
}

/* ------------------------------------------------------------------------------- the action */

export interface ActionDef extends GearDef {
  /** What every hit that names none of its own deals as — the action itself has no tags. */
  element?: Attribute | null;
  type?: Type | null;
  subtype?: Subtype | null;
  /** Unset, `Cast.None`: nobody's cast (a coordinated hit, a queued follow-up, a wait). */
  cast?: Cast;
  subcast?: Cast;
  node?: Node | null;
  scaling?: Scaling | null;
  /** What the *cast* banks, the moment it is pressed: a spend (an outro's -100 Concerto, a forte
   *  drain), and the flat regen a kit grants on the press rather than on a landed hit. A hit's own
   *  gains are its bullet's, so a press whose hit lands later (an outro, a summon) or never (cut
   *  before it commits) still pays its cast share then. evaluate() banks both. A cast runs no
   *  stat, so its energy is flat: neither ER nor the Hit Energy Multiplier scales it, and none of it
   *  is shared. */
  castEnergy?: number;
  castConcerto?: number;
  /** Off-tune the cast moves the bar by, unscaled by Off-Tune Buildup Rate like direct off-tune.
   *  Only the Tune Break's drain uses it (evaluate.ts). */
  castOfftune?: number;
  castForte1?: number;
  castForte2?: number;
  castForte3?: number;
  castForte4?: number;
  castForte5?: number;
  /** The report bucket this action's damage groups under, when it isn't the acting resonator's
   *  own — the shared Tune Break, which is nobody's turn (`State.enemy`'s name). Defaults to whoever
   *  cast it. */
  slot?: string;
  /** This cast empties the gauge — a Liberation that spends the whole bar, a form switch that
   *  clears it — whatever it held, without the kit having to declare the cap as a negative delta
   *  and clamp to it first. The gauge is set to 0 *ahead of* this cast's own `castForteN` (and any
   *  `addGain()` its hooks make), so a bare reset lands on 0 and a reset declaring `castForte1: 200`
   *  lands on 200 (Suoming's Flash Rift: clear all Delusion, then the 200 it grants). */
  resetForte1?: boolean;
  resetForte2?: boolean;
  resetForte3?: boolean;
  resetForte4?: boolean;
  resetForte5?: boolean;
  /** What leads to it, one input: what a search walks and a marker picks by. Unset, `Input.Background` (nobody's
   *  press); an echo's press is `Input.Echo`. On a second input it is a copy (`swapIn()`, `held()`, `onInput()`). */
  input?: Input;
  /** Its conditions, all of which must hold to press it (`Action.validFn` joins them with AND): it follows one
   *  of `after` and none of `notAfter` (`after()`/`notAfter()`), stands at `position`, every one of `holds` and
   *  none of `lacks` is up (`holds()`/`lacks()`; a sequence or a resonator is held gear too), its bars and the
   *  target's off-tune are inside their `min`/`max` (inclusive). Never energy, never a function: a state kept in
   *  bits or a count is a hidden marker buff the kit keeps in sync. Cast where false, the fight throws; a hold
   *  waits for true. A variant setting any of them replaces every one of its base's. A press another replaces on its
   *  input ("Resonance Skill is replaced with...") is outranked by `inputPriority`, not negated. */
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
  /** The target's off-tune bar at least this (inclusive): a Tune Break's full bar. */
  minOfftune?: number;
  /** Which press its input makes when several are valid: the highest whose conditions hold with a charge
   *  ready, so a lower one outranked there is invalid. Default 0; the plain dashes, jump, Swap and the
   *  weapon's Tune Break are -1. Not read where chain, stand or buffs read as met, nor on a swap-in opener. */
  inputPriority?: number;
  /** It doesn't break its owner's chain: the next press follows the one before it (`chainAs()`) — a summon echo. */
  keepsChain?: boolean;
  /** `Timing.Summon` on a summon echo, the one timing a definition sets: cast where the press before it is cut into
   *  the press after it (the cut is watched into that press, past the summon), its own animation played out, the press
   *  after it cast as it ends. Every other timing is written on a rotation step or set by the constructor. */
  timing?: Timing.Summon;
  /** Where it leaves its owner; unset, where they stood. */
  endPosition?: Position;
  /** A rotation marker rather than a real cast: `run()` calls this to get whichever action to
   *  actually evaluate in its place, with the "current" pointers already aimed at the acting slot
   *  (so it can read `currentMember()` etc. the same as any other kit logic). Every marker below
   *  that stands for a real cast — INTRO, a mainslot echo's cast — is built on this, which
   *  is why the engine knows nothing about any of them by name. `null` means the marker resolved
   *  to no cast at all this step (it deferred itself onto a later one, say — see `queueOnIntro()`),
   *  and `run()` simply moves on. */
  resolve?: () => Action | null;
  /** The mainslot echo this cast belongs to: it plays only while its wearer has that equipped, and
   *  is skipped otherwise (echoes/echo.ts), so a rotation writes one per mainslot its loadouts allow. */
  mainslot?: Mainslot;
  /** How long this press's animation runs, in frames at 60 per second — `total_frames`, its
   *  `timestop` included. The fight clock (`State.frame`) advances by this less the time stop
   *  (`cancelCost()`, reads.ts's `elapsed()`), and every buff duration and tick clock is measured
   *  against that. 0, the default, is a press that takes no time of the fight's own: a follow-up,
   *  a summon echo. One nothing has measured declares 60, the engine's one-second stand-in. */
  animFrames?: number;
  /** The press's priority over its animation past its `castPriority`, frame -> tier (wuwalab's
   *  `priority_timeline` less its opening `[0, castPriority]`): it holds its cast priority until
   *  its first window, so `{ 10: 2 }` on a cast-5 press holds 5 until frame 10, then 2. Another
   *  press cuts it only where that press's `castPriority` is higher; a swap is gated by
   *  `noSwapFrames` instead. */
  animPriority?: Readonly<Record<number, number>>;
  /** The tier this press cuts in at (wuwalab's `skill_priority`), against the `animPriority` of
   *  the press it cuts. Unset, nothing checks it — nor does anything for an OFF_FIELD hit or the swap input
   *  (`Input.SwapOut`), which `noSwapFrames` alone gates; an animated Outro's own is what it holds. */
  castPriority?: number;
  /** The frames the resonator can't swap out for (wuwalab's `no_swap`): a swap or an Outro after it waits them out.
   *  At least to the `timestop`'s end, capped at `animFrames`. */
  noSwapFrames?: number;
  /** The frames only a Dodge-input press can cut it (a transform echo's whole animation): any other waits them out;
   *  a swap or an Outro is free. */
  transformFrames?: number;
  /** An Intro's frame the Outro buffs queued for it land on, their durations starting there. */
  qteFrames?: number;
  /** The press's bullets, each landing on its own frame (wuwalab's `hits`), each with what it deals
   *  and banks. Unset, a press with a motion value is one bullet at `animFrames`; empty, a cast alone. */
  bullets?: BulletDef[];
  /** The animation frames the world stands still for, `[start, end)` (wuwalab's `time_stop_start`
   *  and `time_stop`) — part of the animation, but none of the fight's time: `cancelCost()` takes it back off. */
  timestop?: readonly [number, number];
  /** The animation frames the hit freezes for, `[start, end)` (wuwalab's `motion_stop`): every
   *  inactive resonator's queued hits and clocks pause through it (`shiftOffField()`). */
  motionStop?: readonly [number, number];
  /** The field this hit belongs to — a summon firing on its own beside the fight (a coordinated
   *  attack, Denia's Erosion Field, Jué's follow-up, Xiangli Yao's outro laser, Rebecca's turret).
   *  The same `ActionField` the Buff that opens the field names, which is what pairs a run of hits
   *  with the cast that created them (see `ActionField` below). A one-off reuse of a field's own
   *  hit outside it (Mortefi's S5 burst, Verina's S6 proc) leaves it off, or clears it with `null`
   *  on a variant of a hit that has one. */
  field?: ActionField | null;
  /** What pressing this draws on: a count of frames for a cooldown of its own, or a `Cooldown`
   *  shared with the casts that share it (Jinhsi's two skills, Buling's two Liberations). A
   *  rotation entry with no charge left waits it out first (`Cooldown.wait()`); an Intro's holds
   *  the handoff into it instead, like any gated press of the visit it opens. */
  cooldown?: number | Cooldown;
  /** The length this cast puts a shared `cooldown` on, where the casts sharing it differ (Jinhsi's
   *  Trailing Lights 3s, Crescent Divinity 10s). The Cooldown's own `frames` otherwise. */
  cooldownFrames?: number;
  /** A wait on the game timer (`Cooldown.wait()`): `animFrames` are game frames, and it plays
   *  however many real ones that takes, time stop landing inside it included. */
  gameWait?: boolean;
}
/** One bullet of a press: the frame it hits from the press's start (time stop included), the frame
 *  it commits by (a cut after that can't stop it), what it deals and banks, what it deals as (the
 *  def's own element/type/subtype where it names none), and its hooks. */
export interface BulletDef {
  hitFrame: number;
  /** Defaults to `hitFrame`. */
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
  /** What this bullet alone inflicts as it lands, beside the action's own `updateDebuffs` (which
   *  runs on every bullet): an infliction the press makes once goes on the bullet that makes it. */
  updateDebuffs?: () => void;
  /** This bullet's own `hitGlobal`, beside the action's (every bullet). */
  hitGlobal?: () => void;
}
/** A bullet as the action holds it — what `currentHit()` hands a hit hook: its commit, every tag
 *  and gain resolved, and which of its press's bullets it is. Frozen: a hook reads it, never writes. */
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
  /** Frames one charge takes to come back — a function where a sequence shortens it, read when
   *  that charge's recharge starts. */
  frames: number | (() => number);
  /** Charges held at most, and at the start of the fight — a function where a sequence adds one. */
  charges?: number | (() => number);
}
/** Presses a condition names: declared above it, or set late where they loop (`Action.setAfter()`). */
export type ActionList = readonly Action[];
/** Gear a condition names: one or several. */
export type GearList = Gear | readonly Gear[];
