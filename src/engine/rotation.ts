/**
 * Rotations, and the scheduler that decides whose turn it is.
 *
 * A resonator's rotation is not a flat list of casts — it's up to three *action chains*, one per
 * way of arriving on field, and a kit writes all three as a single array that `Rotation`'s
 * constructor splits apart:
 *
 *   new Rotation([
 *     START_LAST, Skill, SWAP,                              // the fight's own first seconds
 *     SWAPIN, BA1, BA2, GeopotentialShift,                  // leading the team, with no Intro to cast
 *     Intro, Liberation, WBA1, WBA2, HERON.instant(), Outro, // every visit after
 *   ])
 *
 * An Intro chain opens on the kit's own Intro, or on every Intro it may open on written back to
 * back (`Intro, EIntro, ...`), and any Intro written further in is another place it starts: the
 * arrival starts on the Intro their `intro` picks, passing every other one it reaches by, and one
 * with no chain listing it throws. A rotation can give each Intro a chain of its own or share one.
 * `.firstIntro()`, `.inFirstSlot()`, `.inLastSlot()` and `.previsit()` on an Intro open the
 * first arrival's chain, a team position's, or a double-Intro pre-visit instead (`IntroEntry`).
 *
 * The SWAPIN chain runs *through* the Intro without casting it and carries on into the same
 * tail, so the body a resonator repeats is written once — the opener is that body plus whatever
 * prefix it declares, minus the Intro nobody could have handed them at the start of a fight. Give
 * the opener its own Outro before the Intro instead and the two stop sharing, for a kit whose
 * opener genuinely isn't its loop. A SWAPIN chain that runs into a `.previsit()` pre-visit
 * shares *that* instead: leading, the opener is the prefix and then the pre-visit's casts and outro.
 *
 * Markers are `Action`s so a kit can keep writing one plain array, but none of them is a cast:
 * an Intro entry and every mainslot echo's cast (echoes/echo.ts) stand for one and resolve through
 * `Action.resolve` at run time, and the rest are read by the compiler here and never reach `evaluate()`. A resonator
 * leaves the field on its Outro or on a SWAP written after its last press.
 */
import { Gear, Buff, NO_CAPS, DEFAULT_PRESSES } from "./gear.js";
import { run, PLAYING } from "./evaluate.js";
import { currentMember, currentTeam, isCast, grounded, midair, concerto, forte1, forte2, forte3, forte4, forte5, after, notAfter, holds, lacks, revokeCurrent } from "./context.js";
import { ctx, resolving } from "./runtime.js";
import type { GearDef, Mainslot, Grant } from "./gear.js";
import type { State, TeamMember, VisitGate } from "./state.js";
import type { Result } from "./evaluate.js";
import { Cast, Input, INPUTS, isHeldInput, Timing, INPUT_PRECISION, HOLD_BUFFER, DESPAWN_TIME, Position, splitStop, DELAYS, delaysWith, useDelays, atDelays } from "./stats.js";
import { INPUT_NAME } from "./stats.js";
import type { Delays } from "./stats.js";
import type { Attribute, Type, Subtype, Node, Scaling } from "./stats.js";

/** Each button's held input (`Action.held()`). */
const HELD_OF: Partial<Record<Input, Input>> = { [Input.Basic]: Input.BasicHold, [Input.Skill]: Input.SkillHold, [Input.Liberation]: Input.LiberationHold };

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
   *  bits or a count is a hidden marker buff the kit keeps in sync. False reads red and warns,
   *  and a hold waits for true. A variant setting any of them replaces every one of its base's. A press another
   *  replaces on its input ("Resonance Skill is replaced with...") is outranked by `inputPriority`, not negated. */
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
   *  (`cancelCost()`, context.ts's `elapsed()`), and every buff duration and tick clock is measured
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
   *  the press it cuts. Unset, nothing checks it — nor does anything for an OFF_FIELD hit.
   *  On the swap input (`Input.Outro`) it is 10 unless set, and above 10 throws. */
  castPriority?: number;
  /** The frames the resonator can't swap out for (wuwalab's `no_swap`): a swap or an Outro after it waits them out. */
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

export { Timing };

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

/** A press's frames as the clock charges them, planned at timing `t` (null: played out): `action` the frames to the frame
 *  its cut aims at, `global` the input delay after it; the next press starts at their sum. */
export function cancelCost(a: Action, t: Timing | null): { action: number; timestop: number; global: number; total: number } {
  const full = a.animFrames;
  // the whole press's frames, a cast part holding none of its bullets
  const whole = a.half === "cast" ? a.formOf ?? a : a;
  let aim = full, delay = 0;
  // a background press (an Outro, a swap, a hit beside the fight) takes none of the clock; a summon, or a press on
  // no button, plays its animation out
  if (whole.timing === Timing.Background) aim = 0;
  else if (whole.timing === Timing.Summon || whole.timing === Timing.Full) aim = full;
  else if (t === Timing.Instant) [aim, delay] = [0, INPUT_PRECISION];
  else if (t === Timing.LastCommit) [aim, delay] = [whole.cutFrame, INPUT_PRECISION];
  else if (t === Timing.FirstHit) [aim, delay] = [whole.bullets.length ? Math.min(...whole.bullets.map((h) => h.hitFrame)) : whole.cutFrame, INPUT_PRECISION];
  // never past its end: what the cut runs on past it is delay with nothing playing
  const action = Math.min(aim, full), global = aim - action + delay;
  const timestop = splitStop(a.timestopFrom, a.timestop, action, action + global).own;
  return { action, timestop, global, total: action - timestop + global };
}

/** A bar after `delta` banks on it, the way evaluate() banks every one — energy, concerto, forte,
 *  off-tune alike. It fills past `cap` freely; a spend starts from the cap rather than the overrun
 *  (0 is no cap); a bar left below empty is short, and the next gain starts it from 0. */
export const bank = (bar: number, delta: number, cap: number): number =>
  (delta > 0 && bar < 0 ? 0 : delta < 0 && cap > 0 && bar > cap ? cap : bar) + delta;

/** `bank()` for bar `k` of a press (0 energy, 1 concerto, 2-6 forte), a forte gauge's `resetForteN`
 *  emptying it first. `cap` is the member's own, bar by bar (`Resonator.caps`). */
export const bankBar = (k: number, g: number, delta: number, reset: boolean, cap: readonly number[]): number =>
  bank(reset ? 0 : g, delta, cap[k]!);

export interface CooldownDef {
  /** Frames one charge takes to come back — a function where a sequence shortens it, read when
   *  that charge's recharge starts. */
  frames: number | (() => number);
  /** Charges held at most, and at the start of the fight — a function where a sequence adds one. */
  charges?: number | (() => number);
}

/** A row of nothing but `frames` of waiting, named for what it waits on. */
export const waitFor = (frames: number, what: string, gameWait = false): Action =>
  new Action(`Wait ${(frames / 60).toFixed(2)}s for ${what}`, { animFrames: frames, gameWait });
ctx.waitFor = waitFor;

/** A cooldown one or more casts draw on, tracked per member (`TeamMember.cooldownAt()`): each
 *  press spends a charge, and a spent charge comes back `frames` later, one at a time, while the
 *  count is below `charges`. */
export class Cooldown {
  readonly frames: () => number;
  readonly charges: () => number;
  constructor(def: CooldownDef) {
    const { frames, charges = 1 } = def;
    this.frames = typeof frames === "function" ? frames : () => frames;
    this.charges = typeof charges === "function" ? charges : () => charges;
  }
  /** The row a press on this stands behind while no charge is left: nothing but the frames, named
   *  for the press it waits on. */
  wait(frames: number, forPress: string): Action {
    const key = `${frames}|${forPress}`;
    let out = this.waits.get(key);
    if (!out) this.waits.set(key, (out = waitFor(frames, `${forPress}'s cooldown`, true)));
    return out;
  }
  /** One wait row per length and press, so its parts are made once. */
  private readonly waits = new Map<string, Action>();
}

/** What a hold whose next press needs nothing, or has it on the cast, is paid at. */
const PAID_AT_ONCE: { at: number; ready: boolean } = Object.freeze({ at: 0, ready: true });

/** Condition fields that are gone, refused wherever a def still carries one. */
const GONE_CONDITIONS = ["requireBuff", "forbidBuff", "position", "heldInput", "minEnergy", "maxEnergy", "yieldsTo", "valid"];
/** Every `ActionDef` key that is a condition: what a variant setting any of them drops from its base. */
const CONDITIONS = ["after", "notAfter", "castPosition", "holds", "lacks", "minConcerto", "maxConcerto", "minForte1", "maxForte1",
  "minForte2", "maxForte2", "minForte3", "maxForte3", "minForte4", "maxForte4", "minForte5", "maxForte5", "minOfftune"] as const;
/** Presses a condition names: declared above it, or set late where they loop (`Action.setAfter()`). */
export type ActionList = readonly Action[];
/** Gear a condition names: one or several. */
export type GearList = Gear | readonly Gear[];
const listOf = <T>(l: T | readonly T[]): (() => readonly T[]) =>
  Array.isArray(l) ? () => l as readonly T[] : () => [l as T];
const BARS = [["Concerto", concerto], ["Forte1", forte1], ["Forte2", forte2], ["Forte3", forte3], ["Forte4", forte4], ["Forte5", forte5]] as const;
/** One condition of a def: its test, and what it asks for as it reads now (`Action.unmetOn()`). */
interface Term { test: () => boolean; why: () => string }
const names = (l: readonly { name: string }[]): string => l.map((g) => g.name).join(", ");
/** `def`'s conditions one by one: chain, stand, buffs, bars, off-tune. */
function buildTerms(def: ActionDef): Term[] {
  const terms: Term[] = [];
  const prev = (): string => (ctx.validPrev !== undefined ? ctx.validPrev : ctx.slot!.lastPress)?.name ?? "nothing";
  if (def.after) {
    const l = listOf(def.after);
    terms.push({ test: () => after(...l()), why: () => `after ${names(l())}, not ${prev()}` });
  }
  if (def.notAfter) {
    const l = listOf(def.notAfter);
    terms.push({ test: () => notAfter(...l()), why: () => `not after ${prev()}` });
  }
  if (def.castPosition !== undefined) {
    const ground = def.castPosition === Position.Grounded;
    terms.push({ test: ground ? grounded : midair, why: () => (ground ? "grounded, not mid-air" : "mid-air, not grounded") });
  }
  if (def.holds) {
    const l = listOf(def.holds);
    terms.push({ test: () => holds(...l()), why: () => `holding ${names(l().filter((g) => !holds(g)))}` });
  }
  if (def.lacks) {
    const l = listOf(def.lacks);
    terms.push({ test: () => lacks(...l()), why: () => `not holding ${names(l().filter((g) => !lacks(g)))}` });
  }
  for (const [bar, read] of BARS) {
    const lo = (def as Record<string, unknown>)[`min${bar}`] as number | undefined, hi = (def as Record<string, unknown>)[`max${bar}`] as number | undefined;
    if (lo !== undefined) terms.push({ test: () => read() >= lo, why: () => `${bar} at least ${lo} (at ${read()})` });
    if (hi !== undefined) terms.push({ test: () => read() <= hi, why: () => `${bar} at most ${hi} (at ${read()})` });
  }
  if (def.minOfftune !== undefined) {
    const lo = def.minOfftune;
    terms.push({ test: () => currentTeam().offtune >= lo, why: () => `off-tune at least ${lo} (at ${currentTeam().offtune})` });
  }
  return terms;
}
/** `def`'s conditions as one handler, null where it has none. */
function buildValid(def: ActionDef): (() => boolean) | null {
  const terms = buildTerms(def).map((t) => t.test);
  if (!terms.length) return null;
  if (terms.length === 1) return terms[0]!;
  return () => {
    for (const t of terms) if (!t()) return false;
    return true;
  };
}

/** A cast. Mostly data — element/type/cast tags, its motion value, and the energy/concerto/
 *  off-tune/forte it banks — but a Gear like any other, so anything an action *does* can live
 *  directly on it: `evaluate()` runs the acting action's own hooks first in every phase, with the
 *  "current" pointers aimed at it, so what it grants is attributed to it and every stat it
 *  contributes is sourced to its own name. Prefer that to a held Gear branching on
 *  `runningAction(X)`; a `casting(Y)`/`isType(Y)` check that spans a whole *category* of
 *  actions still belongs on the Gear.
 *
 *  Lives here rather than in gear.ts so its rotation-flavoured forms — the cuts, `swap()` — sit
 *  beside the markers they belong with. gear.ts refers to it strictly through
 *  `import type`, which is what keeps the two modules from being a load-order cycle. */
export class Action extends Gear {
  cast: Cast;
  subcast: Cast;
  node: Node | null;
  scaling: Scaling | null;
  mv: number;
  /** Which part of a split press this plays — its cast, one hit, or its end (`afterAction` alone) —
   *  each running only its own hooks; null on a whole press, which runs all three. */
  half: "cast" | "hit" | "end" | null = null;
  /** Which of its press's bullets a hit part is; -1 on anything else. */
  hitIndex = -1;
  /** The bullets this press lands (see `ActionDef.bullets`). */
  bullets: readonly Bullet[];
  /** The bullet whose tags a part or a whole press deals as — its last (a part holds one) — or
   *  null on a cast with no bullet, which deals as nothing. */
  get lastBullet(): Bullet | null { return this.bullets[this.bullets.length - 1] ?? null; }
  /** The last bullet that deals something — the one a press's row reads its stats under — else
   *  `lastBullet`. */
  get lastDamage(): Bullet | null {
    for (let k = this.bullets.length - 1; k >= 0; k--) if (this.bullets[k]!.mv > 0) return this.bullets[k]!;
    return this.lastBullet;
  }
  /** What evaluate() banks for this part or press of its own, its cast's and its bullets' together:
   *  energy, concerto, forte 1-5, off-tune — `bars`' order, off-tune last. Engine-owned: a hook reads its cast's
   *  `castX` (`currentCast()`) or its hit's own (`currentHit()`), never this. */
  readonly banks: readonly number[];
  /** What the cast banks of its own: energy, concerto, off-tune, forte 1-5. */
  castEnergy: number;
  castConcerto: number;
  castOfftune: number;
  castForte: readonly number[];
  slot: string | null;
  /** `ActionDef.input` (`Input.Background` on a press nobody makes). */
  input: Input;
  /** Its own condition fields joined, null where it has none; `available()` adds
   *  whether a press above it on its input takes the input (`outranked()`). */
  validFn: (() => boolean) | null;
  /** `ActionDef.inputPriority`. */
  inputPriority: number;
  /** It has a chain or stand condition: outranked by it, a press misses on its chain (`missesOn()`). */
  chainBound: boolean;
  /** `ActionDef.endPosition`, null where unset, and `keepsChain`. */
  endPosition: Position | null;
  keepsChain: boolean;
  /** A held input (`Input.BasicHold`, `SkillHold`, `LiberationHold`): one held into, pressed `HOLD_BUFFER` before it is out. */
  heldInput: boolean;
  /** `resetForte1`-`resetForte5` as one array, indexed the way `TeamMember.forte` is. */
  resetForte: [boolean, boolean, boolean, boolean, boolean];
  /** Per bar — energy, concerto, forte 1-5 — what the cast banks of its own and whether it empties
   *  the bar first, and every bullet's gain there, seven a bullet in bullet order. */
  readonly castGains: readonly number[];
  readonly resetBars: readonly boolean[];
  readonly bulletGains: readonly number[];
  /** Per bar, which part moves it (-1 the cast, else a bullet) and by how much, zeroes left out (`bankPress`). */
  readonly gainFrom: readonly (readonly number[])[];
  readonly gainBy: readonly (readonly number[])[];
  resolveFn?: () => Action | null;
  /** `ActionDef.mainslot`, null on every press that is no echo's. */
  mainslot: Mainslot | null;
  animFrames: number;
  /** `ActionDef.animPriority` as [frame, tier] windows, in frame order; empty where it has none. */
  animPriority: readonly (readonly [number, number])[];
  castPriority: number | null;
  noSwapFrames: number;
  transformFrames: number;
  qteFrames: number;
  /** The stops' lengths, and the animation frame each starts on (`ActionDef.timestop`/`motionStop`). */
  timestop: number;
  timestopFrom: number;
  motionStop: number;
  motionStopFrom: number;
  cooldown: Cooldown | null;
  cooldownFrames: number;
  gameWait: boolean;
  /** What this was built from, kept so `variant()` can rebuild it with a change or two. */
  readonly def: ActionDef;
  /** The cast this is a *renamed* form of — a Unison outro, a part of a press. To anything
   *  that ranks casts the two are one press, told apart only by how it ended. A form that keeps its cast's own name (`paired()`, a kit's
   *  same-named `variant()`) needs none, being already indistinguishable by name. Engine-owned:
   *  never set by a kit. */
  formOf: Action | null = null;
  /** How it hands over: a written timing (`TimedStep`), else set here alone — `Resolver` on a resolver, `Full` on
   *  `Input.Auto`, `Summon` where the definition sets it (a summon echo, its mainslot resolver too), `Background` on `Input.Background` (a cast or a bullet: no
   *  wait or marker), an Outro or a swap, `LastCommit` for the rest. A part of a press (`castPart()` and the rest) reads its press's. */
  timing: Timing = Timing.LastCommit;
  /** The frame `.timed(n)` was written at (`TimedStep`), 0 otherwise. */
  timedFrame = 0;
  /** Lazily-filled cache for runtime.ts's `tagWordOf()` — this action's own element/type/subtype, as the
   *  one word every scoped stat contribution tests against. Engine-owned; never set by a kit. */
  _tagWord?: number;

  constructor(name: string, def: ActionDef = {}) {
    super({ ...def, name });
    this.cast = def.cast ?? Cast.None;
    this.subcast = def.subcast ?? Cast.None;
    this.node = def.node ?? null;
    this.scaling = def.scaling ?? null;
    this.animFrames = def.animFrames ?? 0;
    // a kit's def is often typed loosely, so a stale key would be dropped without a word
    if ("prioFrames" in def) throw new Error(`${name}: prioFrames is gone — declare animPriority and castPriority`);
    this.animPriority = Object.entries(def.animPriority ?? {}).map(([f, t]) => [Number(f), t] as const).sort((a, b) => a[0] - b[0]);
    this.castPriority = def.castPriority ?? null;
    this.noSwapFrames = def.noSwapFrames ?? 0;
    this.transformFrames = def.transformFrames ?? 0;
    this.qteFrames = def.qteFrames ?? 0;
    if (def.qteFrames !== undefined && def.cast !== Cast.Intro) throw new Error(`${name}: qteFrames is an Intro's alone`);
    if (def.cast === Cast.Intro && !def.resolve && def.endPosition === undefined) throw new Error(`${name}: every Intro declares its endPosition`);
    // a hit's gains are its bullet's and a cast's its `castX`: the old action-level totals are gone
    for (const k of ["energy", "concerto", "offtune", "forte1", "forte2", "forte3", "forte4", "forte5"]) {
      if (k in def) throw new Error(`${name}: an action has no \`${k}\` of its own — declare it on a bullet, or as \`cast${k[0]!.toUpperCase()}${k.slice(1)}\``);
    }
    const tag = <T>(own: T | null | undefined, shared: T | null | undefined): T | null => (own !== undefined ? own : shared ?? null);
    // a resolved bullet keeps the index it had in its press (a hit part's one);
    // every field written in one order, so every bullet is one shape to the hooks reading them
    this.bullets = (def.bullets ?? []).map((h, i) => Object.freeze({
      hitFrame: h.hitFrame, commitFrame: h.commitFrame ?? h.hitFrame,
      mv: h.mv ?? 0, energy: h.energy ?? 0, concerto: h.concerto ?? 0, offtune: h.offtune ?? 0,
      forte1: h.forte1 ?? 0, forte2: h.forte2 ?? 0, forte3: h.forte3 ?? 0, forte4: h.forte4 ?? 0, forte5: h.forte5 ?? 0,
      element: tag(h.element, def.element), type: tag(h.type, def.type), subtype: tag(h.subtype, def.subtype),
      updateDebuffs: h.updateDebuffs, hitGlobal: h.hitGlobal,
      index: (h as Partial<Bullet>).index ?? i,
    }));
    // an action's motion value is only ever its bullets'
    this.mv = this.bullets.reduce((n, h) => n + h.mv, 0);
    this.cutFrame = this.bullets.reduce((at, h) => Math.max(at, h.commitFrame), 0);
    // No default: an action that deals damage says what it multiplies, so a kit that forgets
    // fails here rather than silently scaling off ATK. Only a rotation marker (INTRO and
    // friends below), which carries no motion value, is allowed to leave it null.
    if (this.mv !== 0 && this.scaling === null) throw new Error(`${name}: an action with a motion value must declare its scaling`);
    this.castEnergy = def.castEnergy ?? 0;
    this.castConcerto = def.castConcerto ?? 0;
    this.castOfftune = def.castOfftune ?? 0;
    this.slot = def.slot ?? null;
    // a def typed loosely would drop a gone condition field unread
    for (const k of GONE_CONDITIONS) if (k in def) throw new Error(`${name}: \`${k}\` is gone — ${k === "yieldsTo" ? "give the press that takes the input a higher `inputPriority`" : k === "valid" ? "write it as condition fields, a state kept in a hidden marker buff" : "write it as condition fields"}`);
    // a def typed loosely may still carry the old list
    if (Array.isArray(def.input)) throw new Error(`${name}: an action has one input — copy it onto another with .swapIn(), .held() or .onInput()`);
    this.input = def.input ?? (def.mainslot ? Input.Echo : Input.Background);
    // the swap input (SWAP, every Outro) cuts in at 10 unless set; above 10 an Outro would cut into a Liberation holding 10
    if (this.input === Input.SwapOut && (this.castPriority ?? 0) > 10) {
      throw new Error(`${name}: castPriority ${this.castPriority} on the swap input — change it to 10 (above it, an Outro cuts into a Liberation)`);
    }
    if (this.input === Input.SwapOut) this.castPriority ??= 10;
    this.validFn = buildValid(def);
    this.inputPriority = def.inputPriority ?? 0;
    this.chainBound = !!def.after || !!def.notAfter || def.castPosition !== undefined;
    this.endPosition = def.endPosition ?? null;
    // a press that ends where it must start leaves its member as it found them: no endPosition to write
    if (def.castPosition !== undefined && def.endPosition === def.castPosition) {
      throw new Error(`${name}: endPosition is its castPosition — leave endPosition unset, it stays where it started`);
    }
    this.keepsChain = def.keepsChain ?? false;
    this.heldInput = isHeldInput(this.input);
    const background = this.cast === Cast.Outro || (this.input === Input.Background && (this.cast !== Cast.None || this.bullets.length > 0));
    this.timing = def.timing ?? (def.resolve ? Timing.Resolver : this.input === Input.Auto ? Timing.Full
      : background ? Timing.Background : Timing.LastCommit);
    this.castForte = [def.castForte1 ?? 0, def.castForte2 ?? 0, def.castForte3 ?? 0, def.castForte4 ?? 0, def.castForte5 ?? 0];
    const banks = [this.castEnergy, this.castConcerto, ...this.castForte, this.castOfftune];
    for (const h of this.bullets) {
      const own = [h.energy, h.concerto, h.forte1, h.forte2, h.forte3, h.forte4, h.forte5, h.offtune];
      for (let k = 0; k < banks.length; k++) banks[k] = banks[k]! + own[k]!;
    }
    this.banks = banks;
    this.resetForte = [!!def.resetForte1, !!def.resetForte2, !!def.resetForte3, !!def.resetForte4, !!def.resetForte5];
    this.castGains = [this.castEnergy, this.castConcerto, ...this.castForte];
    this.resetBars = [false, false, ...this.resetForte];
    this.bulletGains = this.bullets.flatMap((h) => [h.energy, h.concerto, h.forte1, h.forte2, h.forte3, h.forte4, h.forte5]);
    // per bar, the gains that move it — the cast's (-1) then each bullet's — zero ones left out
    const gainFrom: number[][] = [], gainBy: number[][] = [];
    this.gainFrom = gainFrom;
    this.gainBy = gainBy;
    for (let k = 0; k < 7; k++) {
      const from: number[] = [], by: number[] = [];
      if (this.castGains[k]) {
        from.push(-1);
        by.push(this.castGains[k]!);
      }
      for (let j = 0; j < this.bullets.length; j++) {
        const d = this.bulletGains[j * 7 + k]!;
        if (!d) continue;
        from.push(j);
        by.push(d);
      }
      gainFrom.push(from);
      gainBy.push(by);
    }
    this.resolveFn = def.resolve;
    this.mainslot = def.mainslot ?? null;
    // a kit's def is often typed loosely (`def: object`), so a bare number gets this far
    if (typeof def.timestop === "number" || typeof def.motionStop === "number") throw new Error(`${name}: timestop/motionStop are [start, end) ranges`);
    const [ts0, ts1] = def.timestop ?? [0, 0], [ms0, ms1] = def.motionStop ?? [0, 0];
    if (ts1 < ts0 || ms1 < ms0) throw new Error(`${name}: a stop's range ends before it starts`);
    this.timestopFrom = ts0;
    this.timestop = ts1 - ts0;
    this.motionStopFrom = ms0;
    this.motionStop = ms1 - ms0;
    if ("tag" in def || "cut" in def) throw new Error(`${name}: \`tag\`/\`cut\` are gone — a press with no input plays beside the fight`);    // a bare frame count becomes this cast's own Cooldown, written back so every variant and
    // cancelled form of it draws on the same one
    this.cooldown = typeof def.cooldown === "number" ? new Cooldown({ frames: def.cooldown }) : def.cooldown ?? null;
    this.def = typeof def.cooldown === "number" ? { ...def, cooldown: this.cooldown! } : def;
    this.cooldownFrames = def.cooldownFrames ?? 0;
    this.gameWait = def.gameWait ?? false;
  }

  /** Where a cancel cuts this press: its last bullet committed. */
  readonly cutFrame: number;
  /** The priority this press cuts in at, null where nothing checks it: a press on no input or declaring none.
   *  A swap and an Outro cut in at theirs (10 by default) on top of the no-swap frames. */
  get cutIn(): number | null {
    return this.input === Input.Background ? null : this.castPriority;
  }
  /** Is it available now, read through the "current" pointers as they stand: every condition it declares met
   *  (`validFn`), and no press above it on its input (`inputPriority`) with its own met — what its input gives. */
  available(): boolean {
    const fn = this.validFn, owner = ctx.slot!;
    if (fn === null && !this.rivals(owner).length) return true;
    return resolving(() => (fn === null || fn()) && !this.outranked(owner));
  }
  /** Set `after` once every press it names is declared — presses that follow each other in a loop. Call it
   *  before any form of this press is made (`variant()`, the cuts): each copies the def as it stands. */
  setAfter(presses: readonly Action[]): void {
    if (this.def.after) throw new Error(`${this.name}: \`after\` is set already`);
    (this as { def: ActionDef }).def = { ...this.def, after: presses };
    this.validFn = buildValid(this.def);
    this.chainBound = true;
  }
  /** The presses above this one on its input in `owner`'s list (`inputActions()`), and those level with it — a tie
   *  `outranked()` refuses — made once per list. */
  rivals(owner: TeamMember): readonly Action[] {
    const list = inputActions(owner, this.input);
    let out = (this.above ??= new WeakMap()).get(list);
    if (!out) {
      // another form of this same press is no rival
      const root = (a: Action): Action => {
        while (a.formOf) a = a.formOf;
        return a;
      };
      const base = root(this);
      out = list.filter((r) => root(r) !== base && r.inputPriority >= this.inputPriority);
      this.above.set(list, out);
    }
    return out;
  }
  private above?: WeakMap<readonly Action[], readonly Action[]>;
  /** Does a press above this one on its input take the input now: its conditions hold, a charge ready. One level
   *  with it doing so is a tie, which throws: its input would give either. Read as no where chain, stand or buffs
   *  read as met and on a swap-in opener (its pick is `swapInPress()`'s). */
  outranked(owner: TeamMember): boolean {
    if (ctx.validChainFree || ctx.validAnyStand || ctx.validAnyBuff) return false;
    const above = this.rivals(owner);
    if (!above.length) return false;
    const miss = ctx.validMiss;
    let by: Action | null = null, tie: Action | null = null;
    for (const r of above) {
      if (!((r.validFn === null || r.validFn()) && r.ready(owner))) continue;
      if (r.inputPriority > this.inputPriority) {
        by = r;
        break;
      }
      tie ??= r;
    }
    if (!by && tie && !tiesAllowed) {
      throw new Error(`${owner.name}: ${this.name} and ${tie.name} are both available on ${INPUT_NAME[this.input]} at inputPriority ${this.inputPriority} — give one of them a higher inputPriority, or conditions that keep them apart`);
    }
    // a chain-bound press taking the input is one a break or dash ahead takes away
    ctx.validMiss = miss || (by?.chainBound ?? false);
    return by !== null;
  }
  /** Has `owner` a charge of its cooldown now: part of what makes it valid to pick or search (`validFor()`,
   *  `pickInput()`); a written press is waited for instead, its charge spent before `available()` reads it. */
  ready(owner: TeamMember): boolean {
    return !this.cooldown || owner.cooldownAt(this.cooldown, ctx.state?.frame ?? 0).charges > 0;
  }
  /** `available()` as `owner` with bars `bars` (null: theirs), after `prev` and at `position` (undefined:
   *  their own last press / stand). Everything it moves is put back. */
  availableOn(owner: TeamMember, bars: readonly number[] | null, prev?: Action | null, position?: Position | null): boolean {
    const fn = this.validFn;
    if (fn === null && !this.rivals(owner).length) return true;
    const slot = ctx.slot, wasPrev = ctx.validPrev, wasPos = ctx.validPosition;
    const energy = owner.energy, concerto = owner.concerto, f = owner.forte;
    const f0 = f[0], f1 = f[1], f2 = f[2], f3 = f[3], f4 = f[4];
    ctx.slot = owner;
    ctx.validPrev = prev;
    ctx.validPosition = position;
    if (bars) {
      owner.energy = bars[0]!;
      owner.concerto = bars[1]!;
      for (let i = 0; i < 5; i++) f[i] = bars[2 + i]!;
    }
    try {
      return resolving(() => (fn === null || fn()) && !this.outranked(owner));
    } finally {
      ctx.slot = slot;
      ctx.validPrev = wasPrev;
      ctx.validPosition = wasPos;
      if (bars) {
        owner.energy = energy;
        owner.concerto = concerto;
        f[0] = f0; f[1] = f1; f[2] = f2; f[3] = f3; f[4] = f4;
      }
    }
  }
  /** What `availableOn(owner, null, prev)` reads false on, each condition as it stands now ("holding X",
   *  "Concerto at least 100 (at 40)"), and the presses above it on its input that come out instead. */
  unmetOn(owner: TeamMember, prev: Action | null): string[] {
    const slot = ctx.slot, wasPrev = ctx.validPrev;
    ctx.slot = owner;
    ctx.validPrev = prev;
    try {
      const out = buildTerms(this.def).filter((t) => !resolving(t.test)).map((t) => t.why());
      const over = resolving(() => this.rivals(owner).filter((r) => r.inputPriority > this.inputPriority && (r.validFn === null || r.validFn()) && r.ready(owner)));
      if (over.length) out.push(`${INPUT_NAME[this.input]} to give it, not ${names(over)} (inputPriority ${over.map((r) => r.inputPriority).join(", ")} over its ${this.inputPriority})`);
      return out;
    } finally {
      ctx.slot = slot;
      ctx.validPrev = wasPrev;
    }
  }
  /** This press's priority at animation frame `frame` (`animPriority`), its cast priority ahead of
   *  its first window. */
  priorityAt(frame: number): number {
    let tier = this.castPriority ?? 0;
    for (const [f, t] of this.animPriority) {
      if (f > frame) break;
      tier = t;
    }
    return tier;
  }
  /** The first frame from `from` on where a press cutting in at `cast` priority beats this one —
   *  `from` itself where nothing is checked (`cast` null), Infinity where it never does. */
  freeFor(cast: number | null, from = 0): number {
    if (cast === null || this.priorityAt(from) < cast) return from;
    for (const [f, t] of this.animPriority) if (f > from && t < cast) return f;
    return Infinity;
  }
  /** What the clock charges this press planned at timing `t`, played out for none (`cancelCost()`) — a method, so
   *  evaluate.ts reaches it through the type-only import it keeps on this module. */
  cost(t: Timing | null = null): ReturnType<typeof cancelCost> {
    // made at other delays (a rotation of its own's): made again at these
    if (this.costAt !== DELAYS) {
      this.costAt = DELAYS;
      this.costs = undefined;
    }
    const k = t ?? "";
    let out = this.costs?.[k];
    if (!out) (this.costs ??= {})[k] = out = cancelCost(this, t);
    return out;
  }
  private costAt?: Delays;
  /** `cost()` by timing, made once: an action's frames never change once built. */
  private costs?: Record<string, ReturnType<typeof cancelCost>>;
  /** What the clock charges this press let go at frame `frame` by a hold or mash: past its end, delay with nothing playing. */
  holdCost(frame: number): ReturnType<typeof cancelCost> {
    const action = this.animFrames ? Math.min(frame, this.animFrames) : frame, global = frame - action;
    const timestop = splitStop(this.timestopFrom, this.timestop, action, frame).own;
    return { action, timestop, global, total: frame - timestop };
  }
  /** What this cast banks on each bar — energy, concerto, forte 1-5 — its bullets' aside. */
  castBars(): readonly number[] {
    return this.castGains;
  }
  /** Whether this press ever holds `next` off by priority: at some frame of its animation it holds
   *  at least the tier `next` cuts in at. */
  blocks(next: Action): boolean {
    const cut = next.cutIn;
    if (cut === null) return false;
    if (this.transformFor(next) > 0) return true;
    if (this.priorityAt(0) >= cut) return true;
    for (const [f, t] of this.animPriority) if (f < this.animFrames && t >= cut) return true;
    return false;
  }
  /** `availableOn()` on the bars alone, chain, stand and buffs read as met — what a hold or a visit's plan banks
   *  toward, the buffs to come unknown. */
  paysOn(owner: TeamMember, bars: readonly number[] | null): boolean {
    return this.validIn(owner, bars, true);
  }
  /** `availableOn()` with its chain and stand read as met: bars and buffs only — a held press waiting. */
  standsOn(owner: TeamMember, bars: readonly number[] | null): boolean {
    return this.validIn(owner, bars, false);
  }
  private validIn(owner: TeamMember, bars: readonly number[] | null, anyBuff: boolean): boolean {
    if (this.validFn === null) return true;
    const chain = ctx.validChainFree, stand = ctx.validAnyStand, buff = ctx.validAnyBuff;
    ctx.validChainFree = ctx.validAnyStand = true;
    ctx.validAnyBuff = anyBuff;
    try {
      return this.availableOn(owner, bars);
    } finally {
      ctx.validChainFree = chain;
      ctx.validAnyStand = stand;
      ctx.validAnyBuff = buff;
    }
  }
  /** Can it follow `prev` as far as its chain goes (`after()`/`notAfter()`), stand, buffs and bars aside. */
  follows(owner: TeamMember, prev: Action | null): boolean {
    const was = ctx.validAnyStand;
    ctx.validAnyStand = true;
    try {
      return !this.missesOn(owner, prev);
    } finally {
      ctx.validAnyStand = was;
    }
  }
  /** Does `availableOn()` fail on its chain or stand rather than a buff or bar — what a break or dash ahead of
   *  it changes. Handlers read those first, so a missing buff never hides one. */
  missesOn(owner: TeamMember, prev: Action | null, position?: Position | null): boolean {
    if (this.validFn === null && !this.rivals(owner).length) return false;
    const was = ctx.validMiss;
    ctx.validMiss = false;
    try {
      return !this.availableOn(owner, null, prev, position) && ctx.validMiss;
    } finally {
      ctx.validMiss = was;
    }
  }
  /** The frame a hold of this press pays `next`'s bars (`paysOn()`) as its cast, bullets and `pending` hits bank
   *  them (0 on the cast; its last bullet where never); `ready`: `next` stands there on the buffs held now. */
  holdPays(owner: TeamMember, bars: readonly number[], cap: readonly number[], next: Action | null, castGain: readonly number[] | null = null,
    pending: readonly { at: number; bullet: Bullet }[] = []): { at: number; ready: boolean } {
    if (!next || !next.validFn) return PAID_AT_ONCE;
    const cast = this.castGains, reset = this.resetBars;
    const g = bars.map((v, k) => bankBar(k, v, cast[k]! + (castGain?.[k] ?? 0), reset[k]!, cap));
    if (next.paysOn(owner, g)) return { at: 0, ready: next.standsOn(owner, g) };
    let last = this.bullets.length ? 0 : this.animFrames;
    const hits = [...this.bullets.map((bullet) => ({ at: bullet.hitFrame, bullet, own: true })), ...pending.map((p) => ({ ...p, own: false }))];
    for (const { at, bullet: b, own } of hits.sort((x, y) => x.at - y.at)) {
      if (at >= this.animFrames && !own) continue;
      for (let k = 0; k < 7; k++) g[k] = bankBar(k, g[k]!, barGain(b, k), false, cap);
      if (next.paysOn(owner, g)) return { at: Math.min(at, this.animFrames), ready: next.standsOn(owner, g) };
      if (own) last = at;
    }
    return { at: Math.min(last, this.animFrames), ready: next.standsOn(owner, g) };
  }
  /** The first frame from `from` on where `next` can follow this press: where `next`'s priority beats
   *  this one's, past its transform window, and into an Outro past its no-swap frames. */
  freeForNext(next: Action | null, from = 0): number {
    const swaps = next?.cast === Cast.Outro;
    const start = Math.max(from, swaps ? this.noSwapFrames : 0, this.transformFor(next));
    // played out, nothing holds it off
    return this.animFrames && start >= this.animFrames ? start : this.freeFor(next?.cutIn ?? null, start);
  }
  /** The frame its transform window holds `next` off to: none for the swap input (a swap, an Outro), a dodge input or a
   *  press on no input; every other input waits it out, an Intro and a swap-in included. */
  transformFor(next: Action | null): number {
    if (!this.transformFrames || !next || next.input === Input.Background) return 0;
    if (next.input === Input.SwapOut || next.input === Input.Dash || next.input === Input.SuccessfulDodge) return 0;
    return this.transformFrames;
  }
  /** Does this take its owner off the field — what "lost on swap" reads: an Outro or the SWAP
   *  marker. An OFF_FIELD press (a summon, a
   *  coordinated hit) lands beside the fight but moves nobody. */
  get swapOut(): boolean { return this.cast === Cast.Outro || this.input === Input.SwapOut; }

  /** The same cast again under `overrides` — every hook and number shared, but a new Action, so
   *  the two are told apart by identity wherever it matters (a Mainslot's off-field copy of its
   *  own hit, say). */
  variant(name: string, overrides: ActionDef): Action {
    const base: Record<string, unknown> = { ...this.def };
    if (CONDITIONS.some((k) => k in overrides)) for (const k of CONDITIONS) delete base[k];
    return new Action(name, { ...base, ...overrides } as ActionDef);
  }

  /** This press on `input` as well: a copy pointing back at it (`formOf`), so a chain or `runningAction()`
   *  reads the two as one. Made once per input — list it in the resonator's `actions` beside this one. */
  onInput(input: Input): Action {
    if (input === this.input) throw new Error(`${this.name}: already on ${INPUT_NAME[input]}`);
    let out = this.inputCopies?.get(input);
    if (!out) {
      out = this.variant(this.name, { input });
      out.formOf = this;
      (this.inputCopies ??= new Map()).set(input, out);
    }
    return out;
  }
  private inputCopies?: Map<Input, Action>;
  /** This press as the one a swap-in opens on (`Input.SwapIn`). */
  swapIn(): Action { return this.onInput(Input.SwapIn); }
  /** This press on its button held (Basic -> Basic (Hold), and Skill and Liberation alike). */
  held(): Action {
    const to = HELD_OF[this.input];
    if (to === undefined) throw new Error(`${this.name}: ${INPUT_NAME[this.input]} has no held form`);
    return this.onInput(to);
  }

  /** Meant to hand over at its last commit + `INPUT_PRECISION`, the engine solving the cut (`Timing.LastCommit`) — what
   *  an unwritten press means once the solver plays the whole fight. */
  lastCommit(): Action { return withTiming(this, Timing.LastCommit); }
  /** Meant to hand over at exactly `INPUT_PRECISION` — the engine solves the cut (`Timing.Instant`). */
  insta(): Action {
    // a resolver stands for the press it gives, so only a real press's bullets are read
    if (!this.resolveFn && !this.bullets.length) throw new Error(`${this.name}: .insta() on a press with no bullets — it has no commit to cut inside; leave it at last commit`);
    return withTiming(this, Timing.Instant);
  }
  /** Meant to hand over at its first bullet's hit + `INPUT_PRECISION` (`Timing.FirstHit`). */
  firstHit(): Action { return withTiming(this, Timing.FirstHit); }
  /** Meant to hand over at animation frame `frame` exactly (`Timing.Timed`). */
  timed(frame: number): Action { return withTiming(this, Timing.Timed, frame); }
  /** Meant to play to its animation's end (`Timing.Full`) — into a swap or background cast, where it would otherwise go instant. */
  full(): Action { return withTiming(this, Timing.Full); }
  /** The press at a timing, then a DASH or JUMP: a rotation writes `X.instantDash()` for `X.instant(), DASH`. */
  dash(): Action { return new ThenMove(this, DASH); }
  jump(): Action { return new ThenMove(this, JUMP); }
  instaDash(): Action { return new ThenMove(this.insta(), DASH); }
  instantJump(): Action { return new ThenMove(this.insta(), JUMP); }
  hitDash(): Action { return new ThenMove(this.firstHit(), DASH); }
  hitJump(): Action { return new ThenMove(this.firstHit(), JUMP); }
  timedDash(frame: number): Action { return new ThenMove(this.timed(frame), DASH); }
  timedJump(frame: number): Action { return new ThenMove(this.timed(frame), JUMP); }

  /** This press every other time its member reaches one, skipped in between (`EveryOther`). */
  everyOther(): Action {
    if (leavesField(this)) throw new Error(`${this.name}: a SWAP can't be skipped — the visit would no longer leave on it`);
    return new EveryOther(this);
  }

  /** This Intro, cut or not, opening the chain played on the resonator's first arrival instead of
   *  every visit's (`IntroEntry`). */
  firstIntro(): Action { return markIntro(this, "opener"); }
  /** ...opening the chain played while they stand first in the team (`slotPosition()`). */
  inFirstSlot(): Action { return markIntro(this, "first"); }
  /** ...opening the chain played while they stand last. */
  inLastSlot(): Action { return markIntro(this, "last"); }
  /** ...opening the double-Intro pre-visit: a second Intro needed before the real one. */
  previsit(): Action { return markIntro(this, "double"); }
  /** ...opening the double-Intro pre-visit played on the resonator's first arrival instead. */
  firstPrevisit(): Action { return markIntro(this, "firstDouble"); }



  /** Does this press queue its hits and its end: any press that takes time, and always an Outro's or
   *  an insta swap's (its hits land after the swap). One taking no time plays whole. */
  splitsHit(): boolean {
    if (this.half !== null) return false;
    if (!this.bullets.length) return !this.castsInstantly && this.cost().total > 0;
    if (this.cast === Cast.Outro || this.bullets.length > 1) return true;
    return this.hitDelay(0) > 0 || (!this.castsInstantly && this.cost().total > 0);
  }
  /** Do the queued hits land with their owner off the field — an Outro's. A swapped-out press's land
   *  wherever the field stands by then (its SWAP may come first), a summon's the same. */
  hitsAway(): boolean {
    return this.cast === Cast.Outro;
  }
  /** Does the cast take none of the clock — a background press (an Outro, a swap, a coordinated hit) or one that
   *  plays itself (`Input.Auto`): its frames are only the time its hits take. */
  get castsInstantly(): boolean {
    return this.timing === Timing.Background || this.input === Input.Auto;
  }
  /** Real frames from the cast to bullet `k`'s hit — its own frame, time stop or not. A committed
   *  bullet lands whatever cuts the animation after the cast. */
  hitDelay(k: number): number {
    return this.bullets[k]?.hitFrame ?? 0;
  }
  /** Real frames from the cast to its last hit. */
  lastHitDelay(): number {
    if (this.lastHit === undefined) {
      let most = 0;
      for (let k = 0; k < this.bullets.length; k++) most = Math.max(most, this.hitDelay(k));
      this.lastHit = most;
    }
    return this.lastHit;
  }
  /** `lastHitDelay()`, made once: an action's frames never change once built. */
  private lastHit?: number;
  private castCopy?: Action;
  private hitCopies?: Action[];
  private endCopy?: Action;
  /** The cast of a press whose hits are queued: its frames (none where it casts instantly), what
   *  its cast banks, and every hook — evaluate() runs only the cast's (`updateGlobal`, `updateBuffs`). */
  castPart(): Action {
    if (!this.castCopy) {
      const instant = this.castsInstantly ? { animFrames: 0, animPriority: undefined, noSwapFrames: 0, transformFrames: 0, timestop: undefined } : {};
      this.castCopy = this.variant(this.name, { bullets: [], ...instant });
      this.castCopy.formOf = this;
      this.castCopy.half = "cast";
      this.castCopy.timing = this.timing;
    }
    return this.castCopy;
  }
  /** Hit `k`, queued: no frames, what it deals and banks, its own element/type/subtype, and every
   *  hook — evaluate() runs only a hit's (`updateDebuffs`, `hitGlobal`, the stat phases, `onHit`). */
  hitPart(k: number): Action {
    const copies = (this.hitCopies ??= []);
    if (!copies[k]) {
      const h = this.bullets[k]!;
      const copy = this.variant(this.name, {
        bullets: [{ ...h, hitFrame: 0, commitFrame: 0 }],
        animFrames: 0, animPriority: undefined, noSwapFrames: 0, transformFrames: 0, timestop: undefined, motionStop: undefined, cooldown: undefined,
        castEnergy: 0, castConcerto: 0, castOfftune: 0, castForte1: 0, castForte2: 0, castForte3: 0, castForte4: 0, castForte5: 0,
        resetForte1: false, resetForte2: false, resetForte3: false, resetForte4: false, resetForte5: false,
      });
      copy.formOf = this;
      copy.half = "hit";
      copy.hitIndex = k;
      copy.timing = this.timing;
      copies[k] = copy;
    }
    return copies[k]!;
  }
  /** The press's end, queued where its animation (or its cut) runs out: nothing dealt or banked,
   *  and only `afterAction` run. */
  endPart(): Action {
    if (!this.endCopy) {
      this.endCopy = this.variant(this.name, {
        bullets: [],
        animFrames: 0, animPriority: undefined, noSwapFrames: 0, transformFrames: 0, timestop: undefined, motionStop: undefined, cooldown: undefined,
        castEnergy: 0, castConcerto: 0, castOfftune: 0, castForte1: 0, castForte2: 0, castForte3: 0, castForte4: 0, castForte5: 0,
        resetForte1: false, resetForte2: false, resetForte3: false, resetForte4: false, resetForte5: false,
      });
      this.endCopy.formOf = this;
      this.endCopy.half = "end";
      this.endCopy.timing = this.timing;
    }
    return this.endCopy;
  }



  /** The follow-up hit of a multi-hit coordinated attack — the same hit under the same name,
   *  but inside the lead's ICD, so it carries none of the lead's grants (no `updateBuffs`). */
  paired(): Action {
    return this.variant(this.name, { updateBuffs: undefined });
  }


}

/** A run of casts a rotation presses as one beat: `new ActionGroup("Ba123", [BA1, BA2, BA3])`
 *  wherever a single action would go. Nothing evaluates the group itself — `run()` expands it into
 *  its members before the first one is reached, so every kit hook, gauge and buff sees exactly the
 *  casts it always saw, in the same order, with the same follow-ups queued off them. The grouping
 *  is a *reporting* fact: the report folds the members into one row (display.ts), and the fight is
 *  unchanged.
 *
 *  The one place the engine does treat it as a unit is the off-tune bar: a group is one beat, so a
 *  Tune Break can only land on its last cast, never part-way through (see context.ts's
 *  `midActionGroup()` and tunebreak.ts). The break itself is not part of the group — it is queued
 *  behind that last cast like any other follow-up. */
export class ActionGroup extends Action {
  actions: Action[];
  /** How many members after the one the folded row reads — a dash group's own trailing dash, so
   *  its row shows the press that was cut. */
  trailing: number;
  constructor(name: string, actions: Action[], trailing = 0) {
    super(name);
    this.actions = actions;
    this.trailing = trailing;
  }
  override lastCommit(): Action { return this.withLast((a) => a.lastCommit()); }
  override insta(): Action { return this.withLast((a) => a.insta()); }
  override firstHit(): Action { return this.withLast((a) => a.firstHit()); }
  override timed(frame: number): Action { return this.withLast((a) => a.timed(frame)); }
  // a group is skipped where its first press is, the rest going with it (`run()`)
  override everyOther(): Action {
    if (leavesField(this)) throw new Error(`${this.name}: a SWAP can't be skipped — the visit would no longer leave on it`);
    return new ActionGroup(this.name, [this.actions[0]!.everyOther(), ...this.actions.slice(1)], this.trailing);
  }
  private withLast(cut: (a: Action) => Action): ActionGroup {
    return new ActionGroup(this.name, [...this.actions.slice(0, -1), cut(this.actions[this.actions.length - 1]!)]);
  }
}



/* ---------------------------------------------------------------------------- dodge lockout */

/** Hidden: 0.5s from a first ground dash/dodge, inside which a second locks every dash out (`NO_DASH`). */
const FIRST_GROUND_DASH = new Buff({ duration: 30 });
/** A second ground dash/dodge inside `FIRST_GROUND_DASH`: no dash or dodge, ground or air, for 1s. */
export const NO_DASH = new Buff({ name: "No Dash/Dodge", duration: 60 });
/** An air dash/dodge: no other until its owner is grounded again, or casts a transform echo. */
export const NO_AIR_DASH: Buff = new Buff({
  name: "No Air Dash/Dodge",
  // grounded as the press is cast (an arrival) or once it ends (a plunge), or into a transform echo
  updateBuffs: () => { if (ctx.slot!.position === Position.Grounded || transforms(ctx.act!)) revokeCurrent(NO_AIR_DASH); },
  afterAction: () => { if (ctx.slot!.position === Position.Grounded) revokeCurrent(NO_AIR_DASH); },
});
/** Is `a` (or what it is a part or cut of) a transform echo's press (`transformFrames`)? */
const transforms = (a: Action): boolean => {
  while (a.formOf) a = a.formOf;
  return a.transformFrames > 0;
};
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

/** The plain dash and jump — what a resonator makes on Dodge (or Jump) where none of its own presses there is
 *  valid (`Resonator.defaultActions`, `inputPriority` -1). The grounded dash and the mid-air one split by `position`. */
export const DEFAULT_DASH = new Action("Dash - Grounded", { input: Input.Dash, inputPriority: -1, animFrames: 20, cast: Cast.Dash, animPriority: { 0: 9 }, castPriority: 6,
  castPosition: Position.Grounded, lacks: GROUND_DODGE_LACKS, grants: DODGE_GRANTS,
});

/** The plain dash made in mid-air: the grounded one's frames, cast at 7. */
export const DEFAULT_AIR_DASH = DEFAULT_DASH.variant("Dash - Mid-air", { castPriority: 7,
  castPosition: Position.Midair, lacks: AIR_DODGE_LACKS,
});

/** A dash that dodged an attack, the one press every dodge counter follows: a rotation writes it where a
 *  counter comes next, on its own input (`Input.SuccessfulDodge`), always valid — no attack is modelled to read.
 *  Pressed either way up, so only `NO_DASH` locks it out; it still grants by where it was pressed. */
// TODO possibly has time dilation making it slower?
export const SUCCESSFUL_DODGE = DEFAULT_DASH.variant("Dodge - Successful", { input: Input.SuccessfulDodge, castPriority: 8, castPosition: undefined, lacks: GROUND_DODGE_LACKS });


// jump from ground, backflip, or glider (need to verify backflip and glider prio)
export const DEFAULT_JUMP = new Action("Jump", { input: Input.Jump, inputPriority: -1, animFrames: 7, cast: Cast.Jump, animPriority: { 0: 9 }, castPriority: 8,
  endPosition: Position.Midair, });



/** Is `a` one of the plain dashes or the plain jump? */
export const isPlainDash = (a: Action): boolean =>
  a === DEFAULT_DASH || a === DEFAULT_AIR_DASH || a === DEFAULT_JUMP;

/** The presses `member` can make on `input`, highest `inputPriority` first: their kit's own and the defaults
 *  (`Resonator.inputActions()`); an echo's off the mainslot. */
export function inputActions(member: TeamMember, input: Input): readonly Action[] {
  if (input === Input.Echo) return member.mainslot ? byPriority(member.mainslot.actions) : NO_ACTIONS;
  return member.resonator?.inputActions(input) ?? NO_ACTIONS;
}
const NO_ACTIONS: readonly Action[] = [];
const SORTED = new WeakMap<readonly Action[], readonly Action[]>();
/** `list` highest `inputPriority` first (stable), made once per list. */
const byPriority = (list: readonly Action[]): readonly Action[] => {
  let out = SORTED.get(list);
  if (!out) SORTED.set(list, (out = [...list].sort((a, b) => b.inputPriority - a.inputPriority)));
  return out;
};
/** The press `member` makes on `input` following `prev` (undefined: their own last press): the highest valid
 *  one with a charge ready, else the first valid one waiting on its cooldown (which the engine waits out) —
 *  null where none is valid. */
export function pickInput(member: TeamMember, input: Input, prev?: Action | null): Action | null {
  const valid = inputActions(member, input).filter((a) => a.availableOn(member, null, prev));
  return valid.find((a) => a.ready(member)) ?? valid[0] ?? null;
}
/** The press `member` opens on arriving with no Intro, standing `at`: their highest valid `Input.SwapIn`
 *  press, its chain waived — null where none is. */
export function swapInPress(member: TeamMember, at: Position): Action | null {
  return inputActions(member, Input.SwapIn).find((a) => validFor(member, a, Input.SwapIn, at)) ?? null;
}
/** Is `a` valid for `member` on `input` in full, whatever mode the caller reads in — a `SwapIn` read as an
 *  arrival reads it (chain waived, at `at`). */
function validFor(member: TeamMember, a: Action, input: Input, at?: Position | null): boolean {
  const chain = ctx.validChainFree, stand = ctx.validAnyStand, buff = ctx.validAnyBuff;
  ctx.validChainFree = input === Input.SwapIn;
  ctx.validAnyStand = ctx.validAnyBuff = false;
  try {
    return input === Input.SwapIn ? a.availableOn(member, null, null, at) : a.availableOn(member, null);
  } finally {
    ctx.validChainFree = chain;
    ctx.validAnyStand = stand;
    ctx.validAnyBuff = buff;
  }
}
/** Every press `member` could make now, on every input, cooldowns counted: a rotation search's moves. */
export function availableActions(member: TeamMember): Action[] {
  const out: Action[] = [];
  for (const input of INPUTS) {
    for (const a of inputActions(member, input)) if (a.ready(member) && validFor(member, a, input) && !out.includes(a)) out.push(a);
  }
  return out;
}
/** The inputs on which more than one of `member`'s presses is valid now, cooldowns counted — two at one
 *  `inputPriority`; none, in a kit whose priorities are written right. Not checked during a run; a search may. */
export function inputConflicts(member: TeamMember): { input: Input; actions: Action[] }[] {
  const out: { input: Input; actions: Action[] }[] = [];
  // the ties are what it lists: read without refusing them
  tiesAllowed = true;
  try {
    for (const input of INPUTS) {
      const valid = inputActions(member, input).filter((a) => a.ready(member) && validFor(member, a, input));
      if (valid.length > 1) out.push({ input, actions: valid });
    }
  } finally {
    tiesAllowed = false;
  }
  return out;
}
/** Set while `inputConflicts()` reads: a tie on an input is listed rather than thrown. */
let tiesAllowed = false;

export const dashFor = (isJump: boolean, after: Action): Action => {
  const member = currentMember(), input = isJump ? Input.Jump : Input.Dash;
  // a member with none of their own has the plain one; none valid, they can't dash (`NO_VALID_DASH`)
  const plain = isJump ? DEFAULT_JUMP : DEFAULT_DASH;
  const valid = inputActions(member, input).length ? pickInput(member, input, after) : plain.availableOn(member, null, after) ? plain : null;
  return valid ?? (isJump ? NO_VALID_JUMP : NO_VALID_DASH);
};
/** What a DASH or JUMP resolves to where none of its member's is valid: never available (no Concerto is below 0),
 *  read ahead as a press that never comes out, refused where it is reached (`run()`). */
export const NO_VALID_DASH = new Action("No Valid Dash", { input: Input.Dash, maxConcerto: -1 });
export const NO_VALID_JUMP = new Action("No Valid Jump", { input: Input.Jump, maxConcerto: -1 });
/** What a dash written on its own follows: this member's last press of the visit, cut or not, else
 *  the Intro they arrived on. */
const lastPress = (): Action => {
  const last = ctx.state?.lastOwn;
  let a: Action | null = last && last.member === currentMember().name ? last.action : null;
  while (a && a.formOf) a = a.formOf;
  return a ?? (inputActions(currentMember(), Input.Intro).length ? resolvedIntro() : ANY_INTRO);
};
/** A dodge or jump written on its own: the member's press on that input valid after the press it follows
 *  (`pickInput()`) — the echo dash after an Echo cast, a kit's own, the plain dash for where they stand. */
export const DASH = new Action("Dash Marker", { resolve: () => dashFor(false, lastPress()) });
export const JUMP = new Action("Jump Marker", { resolve: () => dashFor(true, lastPress()) });

/** `X.instantDash()` and the like: two rotation entries, the press then its DASH/JUMP, split apart where the rotation compiles. */
export class ThenMove extends Action {
  constructor(readonly first: Action, readonly then: Action) {
    super(`${first.name}, ${then.name}`);
    // an everyOther() count moves on as it is reached, so no move after it can read whether it played
    let a = first;
    while (a instanceof TimedStep) a = a.of;
    if (a instanceof EveryOther) throw new Error(`${first.name}: an everyOther() press takes no .dash()/.jump() — write the move bare after it`);
  }
  private refuse(): never { throw new Error(`${this.first.name}: already followed by its ${this.then === DASH ? "dash" : "jump"} — write any timing or everyOther() on the press itself`); }
  override everyOther(): Action { return this.refuse(); }
  override lastCommit(): Action { return this.refuse(); }
  override insta(): Action { return this.refuse(); }
  override firstHit(): Action { return this.refuse(); }
  override timed(): Action { return this.refuse(); }
  override dash(): Action { return this.refuse(); }
  override jump(): Action { return this.refuse(); }
}

/** The move a `ThenMove` puts after its press: `SKIP` wherever that press is skipped (an echo not worn, a group opening
 *  on one), else the DASH or JUMP it stands for. */
export class MoveAfter extends Action {
  constructor(readonly press: Action, readonly move: Action) {
    super(move.name, { resolve: () => (skippedNow(press) ? SKIP : move.resolveFn!()) });
  }
}
/** Whether `a`, written in a rotation, resolves to `SKIP` here: the press under a timing, a group's first press. */
function skippedNow(a: Action): boolean {
  while (a instanceof TimedStep) a = a.of;
  if (a instanceof ActionGroup) return skippedNow(a.actions[0]!);
  return !!a.resolveFn && a.resolveFn() === SKIP;
}
/** The DASH or JUMP a step stands for: a `MoveAfter`'s move, else the step itself. */
export const moveOf = (a: Action): Action => (a instanceof MoveAfter ? a.move : a);

/** A free dash a watch found (`AUTO_DASH`), or a DASH a rotation wrote (`written`): `press` cut `dashAt` frames in for
 *  `dash`, `next` out `outAt` frames after the dash, no later than without it. `at`: the press's real cast frame. */
export interface DashFinding { member: string; press: string; next: string; at: number; dashAt: number; outAt: number; dash: string; written: boolean; inserted: boolean }
/** Free dashes: `on` watches for a dash that fits between a watched press and the next without the next coming out
 *  later, `insert` plays the ones found, `strip` leaves out every DASH written in a rotation built after it is set (or,
 *  as a test on the entry before it and every one after, those it passes). */
export const AUTO_DASH: { on: boolean; insert: boolean; strip: boolean | ((before: Action, after: readonly Action[]) => boolean); found: DashFinding[] } =
  { on: false, insert: false, strip: false, found: [] };


/** A bullet's gain on bar `k` — energy, concerto, forte 1-5. */
const barGain = (b: Bullet, k: number): number =>
  (k === 0 ? b.energy : k === 1 ? b.concerto : k === 2 ? b.forte1 : k === 3 ? b.forte2 : k === 4 ? b.forte3 : k === 5 ? b.forte4 : b.forte5);


/** A rotation step playing `of` with an intended timing (`instant()`, `firstHit()`, `timed()`): the engine solves
 *  its cut. No old cancel of its own (`Temporary`). */
export class TimedStep extends Action {
  constructor(readonly of: Action, timing: Timing, frame = 0) {
    if (of instanceof TimedStep) throw new Error(`${of.name}: a timing goes on the press itself, not on a timed step of it`);
    super(of.name);
    this.timing = timing;
    this.timedFrame = frame;
  }
  override everyOther(): Action { return new TimedStep(this.of.everyOther(), this.timing, this.timedFrame); }
  /** The same step around `of` instead — an Intro entry standing in for the Intro written. */
  rewrap(of: Action): Action { return new TimedStep(of, this.timing, this.timedFrame); }
}
/** The frame timing `t` (`frame` for timed) aims `a` at: 0, its first hit, its last commit, or the frame written. */
const timingTarget = (a: Action, t: Timing, frame: number): number =>
  t === Timing.Instant ? 0 : t === Timing.Timed ? frame
    : t === Timing.FirstHit && a.bullets.length ? Math.min(...a.bullets.map((h) => h.hitFrame)) : a.cutFrame;

/** The compile-time rules on `a` meaning to hand over at `t`, null where it may: an instant timing past a last
 *  commit inside `INPUT_PRECISION`, a first-hit one no later than instant. */
export function timingProblem(a: Action, t: Timing, frame = 0): string | null {
  const lc = a.cutFrame;
  const first = a.bullets.length ? Math.min(...a.bullets.map((h) => h.hitFrame)) : null;
  // instant comes out INPUT_PRECISION on, a last commit or first hit inside it that much later; at frame 0 the same, so either stands
  if (t === Timing.Instant && lc > 0 && lc <= INPUT_PRECISION) return `its last commit is at frame ${lc}, inside INPUT_PRECISION — leave it at last commit`;
  if (t === Timing.Instant && first !== null && first > 0 && first <= INPUT_PRECISION) return `its first hit is at frame ${first}, inside INPUT_PRECISION — write .firstHit() instead`;
  if (t === Timing.FirstHit && first === null) return "it has no bullet to hit";
  if (t === Timing.Timed && (!Number.isInteger(frame) || frame < 0)) return `a timed cut needs a whole frame, not ${frame}`;
  return null;
}
/** `a` at timing `t` as a rotation step, refused at compile time where `timingProblem()` says (a marker is read when reached). */
function withTiming(a: Action, t: Timing, frame = 0): Action {
  if (a.timing === Timing.Full || a.timing === Timing.Summon || a.timing === Timing.Background) {
    throw new Error(`${a.name}: its timing is set (${a.timing}) — none can be written on it`);
  }
  const why = a.resolveFn ? null : timingProblem(a, t, frame);
  if (why) throw new Error(`${a.name}: ${t} timing — ${why}`);
  return new TimedStep(a, t, frame);
}

/** What a marker resolves to where its press is skipped (`everyOther()`): `run()` drops it, and the
 *  rest of its group. */
export const SKIP = new Action("Skip");

/** `Action.everyOther()`: `gated` every other time this member reaches one, SKIP in between — play,
 *  skip, play, skip. The count is the member's own and runs across every one in their rotation
 *  rather than per row, so a START section's copy takes the first play and the loops alternate on
 *  from there. `run()` moves it on as one is reached, never as one is peeked at. For a cast a
 *  rotation lists every visit that the kit can only pay for on half of them. A cut on it is the
 *  gated press's own, gated (`X.everyOther().instant()` is `X.instant().everyOther()`). */
export class EveryOther extends Action {
  constructor(readonly gated: Action) {
    super(gated.name, {
      resolve: () => (currentMember().everyOther % 2 ? SKIP : gated.resolveFn ? gated.resolveFn() : gated),
    });
  }
  override everyOther(): Action { throw new Error(`${this.name}: already every other`); }
  override lastCommit(): Action { return this.gated.lastCommit().everyOther(); }
  override insta(): Action { return this.gated.insta().everyOther(); }
  override firstHit(): Action { return this.gated.firstHit().everyOther(); }
  override timed(frame: number): Action { return this.gated.timed(frame).everyOther(); }
}

/**
 * A field: a summon that fires on its own beside the fight for as long as it stands — Mortefi's
 * Marcato, Zhezhi's Inklit Spirits, Rebecca's turret, Denia's Erosion Field. Named once and
 * pointed at from both ends: the Buff that opens it (gear.ts's own `GearDef.field`) and every hit
 * it fires (`ActionDef.field` above). That pairing is the whole point — it is what lets the report
 * read a field's whole run of hits as one row placed under the cast that created it (solver.ts's
 * `collapseFields`), with a fresh row each time the field is opened again.
 *
 * A declaration, not a cast: unlike `ActionGroup`, which is an Action naming the casts it folds,
 * a field is never pressed and never evaluated — the summon's own hit action is.
 */
export class ActionField {
  readonly name: string;
  constructor(name: string) { this.name = name; }
}

/* ------------------------------------------------------------------------------- the markers */

/** Opens the fight's own first seconds — the opening scramble, where a support fires their
 *  baseline skill purely to get their heals and buffs up, or somebody spends the bar they walked
 *  in holding, well before anyone has the concerto for an Intro. Every member who declares a
 *  section gets a visit, in team order, each swapping straight out into the next.
 *
 *  One marker per team position, and a section only ever plays for the position it names (see
 *  `slotPosition()`): START_FIRST for the member standing first, START_LAST for the one standing
 *  last *and* playing last — no double Intro bringing anyone's visit round after theirs. What a
 *  resonator does in the fight's first seconds depends on where they stand — the leader opens the
 *  fight, the last member is usually banking something for a visit that is still two swaps away —
 *  and the same loadout sits in different positions in different teams, so one section that fired
 *  wherever they stood could only ever describe one of those. START is the section for wherever
 *  they stand, played where no position's own section is written; a member standing in neither
 *  position with no START plays no section at all.
 *
 *  The three ignore each other: a marker opens a section alongside whatever is already open rather
 *  than closing it, so markers written back to back share one body — `START_FIRST, START_LAST,
 *  Skill, SWAP` is one section that reads the same from either position — and one written
 *  part-way through takes only the casts after it.
 *
 *  A section closes on a written SWAP, and sits on its own ahead of the chains — never inside
 *  one. */
export const START_FIRST = new Action("Start of Combat (First)");
export const START_LAST = new Action("Start of Combat (Last)");
export const START = new Action("Start of Combat");

/** The three above by the position each names (START last, standing for any), and the reverse
 *  lookup — which position a marker opens a section for, or -1 for anything that isn't one. */
const STARTS = [START_FIRST, START_LAST, START];
const startPosition = (action: Action): number => STARTS.indexOf(action);

/** Chain entry: on field with no Intro to cast, because nobody has outro'd yet — the visit that
 *  starts the rotation cycle. Only the team's own leader can ever use one (everyone else always
 *  arrives on somebody's Outro), so slot 1 must declare it and for slots 2 and 3 it is dead. */
export const SWAPIN = new Action("Swap In");

/** The Intro chain's entry, as the scheduler reads it: a rotation opens one with an Intro of its
 *  own, never with this, which only names the chain. */
const INTRO_ENTRY = new Action("Intro");

/** An Intro cast nobody has resolved yet: what an Outro's wait asks a kit's hold about. */
export const ANY_INTRO = new Action("Intro", { cast: Cast.Intro, endPosition: Position.Grounded });

/** The resonator's own Intro as they would cast it now: of their actions on `Input.Intro`, the one that
 *  is valid — the first where none is, read red where it is cast. */
function resolvedIntro(): Action {
  const member = currentMember(), intros = inputActions(member, Input.Intro);
  if (!intros.length) throw new Error(`${member.name} arrives on an Intro but their Resonator's actions list none`);
  return pickInput(member, Input.Intro) ?? intros[0]!;
}

/** Which chain an Intro opens: every visit's, the first arrival's (`firstIntro()`), a team
 *  position's (`inFirstSlot()` / `inLastSlot()`), the double-Intro pre-visit (`previsit()`), or
 *  that pre-visit's first-arrival form (`firstPrevisit()`). */
export type IntroKind = "main" | "opener" | "first" | "last" | "double" | "firstDouble";
const INTRO_HELPER: Record<IntroKind, string> = { main: "", opener: ".firstIntro()", first: ".inFirstSlot()", last: ".inLastSlot()", double: ".previsit()", firstDouble: ".firstPrevisit()" };

/** A chain's opening Intro as a rotation writes it: the kit's own Intros it may open on — one, or
 *  several written back to back (`Intro, EIntro`) — resolved when reached to whichever the
 *  resonator's `intro` picks, which has to be one of them. Timed like any press (`Intro.instant(), EIntro.instant()`). */
export class IntroEntry extends Action {
  constructor(readonly kind: IntroKind, readonly intros: readonly Action[]) {
    super(intros.map((a) => a.name).join(" / "), {
      cast: Cast.Intro,
      resolve: () => {
        const want = resolvedIntro();
        if (!intros.includes(want)) {
          throw new Error(`${currentMember().name} casts ${want.name}, but the chain opens only on ${intros.map((a) => a.name).join(", ")} — list it there`);
        }
        return want;
      },
    });
  }
}

/** A written Intro as its parts: the Intros it opens on, the chain it opens, and how it is written —
 *  `apply` puts that same timing (or dash/jump group) on an entry. Null for anything that isn't an Intro. */
interface IntroForm { kind: IntroKind; intros: readonly Action[]; apply: (entry: Action) => Action }
function introForm(a: Action): IntroForm | null {
  const core = (x: Action | null): { kind: IntroKind; intros: readonly Action[] } | null =>
    !x ? null : x instanceof IntroEntry ? { kind: x.kind, intros: x.intros }
      : x.cast === Cast.Intro && !x.resolveFn ? { kind: "main", intros: [x] } : null;
  const form = (x: Action | null, apply: (e: Action) => Action): IntroForm | null => {
    const c = core(x);
    return c && { ...c, apply };
  };
  if (a instanceof TimedStep) return form(a.of, (e) => a.rewrap(e));
  // an Intro and the DASH or JUMP written after it in one group
  if (a instanceof ActionGroup) {
    const dash = a.actions[1];
    if (a.actions.length !== 2 || (dash !== DASH && dash !== JUMP)) return null;
    const f = introForm(a.actions[0]!);
    return f && { ...f, apply: (e) => new ActionGroup(a.name, [f.apply(e), dash], a.trailing) };
  }
  return form(a, (e) => e);
}
/** `.firstIntro()` and the rest: the same Intro, cut as it was, opening `kind`'s chain. */
function markIntro(a: Action, kind: IntroKind): Action {
  const f = introForm(a);
  if (!f) throw new Error(`${a.name}${INTRO_HELPER[kind]}: only an Intro opens a chain`);
  if (f.kind !== "main") throw new Error(`${a.name}${INTRO_HELPER[kind]}: already ${INTRO_HELPER[f.kind]}`);
  return f.apply(new IntroEntry(kind, f.intros));
}
/** A kit's own Outro, written bare. */
const bareOutro = (a: Action): boolean => a.cast === Cast.Outro && !a.resolveFn && !(a instanceof TimedStep);
/** A rotation's entries with each run of Intros written back to back (`Intro, EIntro`) made one
 *  entry: the Intros its chain may open on, each cut alike and opening the same kind of chain. */
function mergeIntros(written: readonly Action[]): Action[] {
  const out: Action[] = [];
  for (let k = 0; k < written.length;) {
    // a chain leaves on the one Outro it really casts
    if (bareOutro(written[k]!) && written[k + 1] && bareOutro(written[k + 1]!)) {
      throw new Error(`rotation: ${written[k]!.name}, ${written[k + 1]!.name} — write only the Outro this chain leaves on`);
    }
    const f = introForm(written[k]!);
    if (!f) {
      out.push(written[k++]!);
      continue;
    }
    const run: Action[] = [];
    const intros: Action[] = [];
    for (let g: IntroForm | null; k < written.length && (g = introForm(written[k]!)); k++) {
      run.push(written[k]!);
      if (g.kind !== f.kind) throw new Error(`rotation: ${run.map((a) => a.name).join(", ")} — Intros written together open the same chain`);
      for (const a of g.intros) {
        if (intros.includes(a)) throw new Error(`rotation: ${a.name} written twice in one run of Intros`);
        intros.push(a);
      }
    }
    out.push(f.apply(new IntroEntry(f.kind, intros)));
  }
  return out;
}
/** The Intro entry a written press opens on, cut or grouped — null for any other press. */
function entryOf(a: Action): IntroEntry | null {
  const first = unstep(a instanceof ActionGroup ? a.actions[0]! : a)[0];
  const x = first.formOf ?? first;
  return first instanceof IntroEntry ? first : x instanceof IntroEntry ? x : null;
}

/** The named position slot `i` stands in — 0 first, 1 last, -1 neither. The last slot is only
 *  last when nobody plays after it: a double-Intro leader brings their own main visit, and every
 *  other double-Intro member's, round after a last slot without one. */
export function slotPosition(rotations: Rotation[], i: number): number {
  const last = rotations.length - 1;
  if (i === 0) return 0;
  if (i !== last) return -1;
  return !rotations[0]!.doubles.length || rotations[last]!.doubles.length ? 1 : -1;
}

/** The markers `after()`/`notAfter()` read as any press of their cast (`ctx.castMarker`). */
let CAST_MARKERS: Map<Action, Cast> | null = null;
const castMarkers = (): Map<Action, Cast> =>
  (CAST_MARKERS ??= new Map([[DASH, Cast.Dash], [JUMP, Cast.Jump]]));
ctx.castMarker = (a) => castMarkers().get(a) ?? Cast.None;


/** The double-Intro pre-visit's entry, as the scheduler reads it. Opened by an Intro's
 *  `.previsit()`: a second Intro this resonator needs *before* their real one — usually a main DPS
 *  banking Intro effects twice. It takes the outro that would have opened the previous
 *  resonator's visit: the owner's Intro is cast, the section's casts play, and it leaves on its
 *  written SWAP back — the previous resonator's visit is then their SWAPIN chain, whose outro
 *  hands forward for the main Intro chain. Closed by an Outro of its own instead, the handback
 *  is that real outro, the previous resonator plays their whole normal visit in between, and no
 *  SWAPIN chain is needed. */
const DOUBLE_ENTRY = new Action("Double Intro");

/** The no-Intro chain's own first-arrival form: played in place of SWAPIN the one time a
 *  resonator arrives having never played, and only then — a leader's opening visit, or the first
 *  time a swap-out hands them the field. Every arrival after takes the ordinary SWAPIN chain. It
 *  is what `.firstIntro()` is for the other entry: a kit whose opening visit has something the loop
 *  hasn't (Hiyuki's fourth Iai, bought by being out of combat) writes it once here. Closed by an
 *  Outro of its own, or run into a `.firstIntro()` chain to share that chain's tail, exactly as
 *  SWAPIN may run into an Intro. */
export const SWAPIN_OPENER = new Action("Swap In (Opener)");


/** A chain's exit when it leaves on a written SWAP rather than an Outro — never
 *  written or played, only compared: SWAP plays in its place, and the next slot plays their
 *  SWAPIN chain, which they must declare. */
const SWAP_EXIT = new Action("Swap Exit");

/** The swap out, as it plays: named for where the resonator swapped in will stand. */
const SWAP_GROUNDED = new Action("Swap - Grounded", { input: Input.SwapOut });
const SWAP_MIDAIR = new Action("Swap - Mid-air", { input: Input.SwapOut });
/** The swap out, written after a visit's last press. No frames, no delay, no cast — an OFF_FIELD row, dimmed. Its cast and
 *  an Outro's are the only things that take a resonator off the field. It resolves to where the one
 *  swapped in will stand: inside the start sections on the ground, else where the one leaving stands.
 *  On every resonator's Outro input below a full Concerto, picked where none of its own Outros is valid. */
export const SWAP = new Action("Swap", {
  input: Input.SwapOut, inputPriority: -1, maxConcerto: 9999,
  resolve: () => {
    const s = ctx.state!;
    return (!s.inStart || s.toOpener) && currentMember().position === Position.Midair ? SWAP_MIDAIR : SWAP_GROUNDED;
  },
});
// the swap a SWAP gives takes none of the clock
SWAP_GROUNDED.timing = SWAP_MIDAIR.timing = Timing.Background;
// the presses every resonator has on these inputs, below its own (`inputPriority` -1)
DEFAULT_PRESSES.fallbacks = [DEFAULT_DASH, DEFAULT_AIR_DASH, DEFAULT_JUMP, SWAP];

/* ------------------------------------------------------------------------------ the rotation */

/** One visit to the field: what this resonator does, and how they leave. The entry marker is not
 *  in `body` — an Intro is prepended by the scheduler, and neither of the other two is a cast. An
 *  inline start-of-combat section still is, brackets and all: the scheduler strips the markers and,
 *  on a first visit, everything between them (see `runRotations()`). */
export interface Chain {
  entry: Action;
  /** The Intro an entry casts, as the rotation wrote it (`Intro.instant()`) — unused by a SWAPIN
   *  chain. */
  cast?: Action;
  /** The Intros it opens on — the arrival whose `intro` picks one of them plays it. */
  intros?: readonly Action[];
  /** A SWAPIN chain's first press — the arrival whose `swapIn` picks it plays the chain. */
  swapIn?: Action;
  body: Action[];
  /** The outro the rotation wrote, or SWAP_EXIT for a chain that leaves on a written SWAP. */
  exit: Action;
  /** A pre-visit's swap-in entry (`Rotation.preOpeners`): a SWAPIN chain, but a pre-visit all the same. */
  pre?: boolean;
}

/** A visit's cooldown-gated presses and how many frames after its handoff each comes up, off what
 *  its presses charge the clock — for a handoff into a visit not played yet. Every gated press
 *  counts, a cooldown used twice twice. `hasIntro`: the arriving member declares one (none: no timing
 *  past it), and `resolve` reads a marker (the Intro entry cut as written, an echo) the way the
 *  incoming member would reach it, on the bars the presses before it bank; one resolving to no
 *  press takes no time. Leaves out the engine's own follow-ups, so a press can come up later than
 *  this says, never earlier. */
export function chainGates(chain: Chain, owner: TeamMember, hasIntro: boolean, resolve: (marker: Action, bars: readonly number[]) => Action | null, bars: readonly number[], cap: readonly number[], played: ReadonlyMap<object, number> = new Map()): VisitGate[] {
  // every press as it will play: a marker resolved
  const presses: { pressed: Action; a: Action; at?: number; timing?: Timing; frame?: number }[] = [];
  const { members, lastMarker } = chainMembers(chain);
  // the bars each marker resolves on: every press before it banked whole (Sigrika's Skill reads
  // the Full Stop her Schemata banked)
  const seen = [...bars];
  let gated = false;
  for (let n = 0; n < members.length; n++) {
    const m = members[n]!;
    // the Intro as written, cut and all — its entry resolves to the arriving member's own
    if (m === chain.cast && !hasIntro) break;
    const stepped = m instanceof TimedStep, marked = stepped ? m.of : m;
    const pressed = marked.resolveFn ? resolve(marked, seen) : marked;
    // a marker resolving to no press at all (a summon echo's dash), or a dash none of theirs makes there, takes no time
    if (!pressed || pressed === SKIP || pressed === NO_VALID_DASH || pressed === NO_VALID_JUMP) continue;
    if (pressed.resolveFn) break;
    // a watched press (a timing written, else last commit) is planned at its timing
    const watched = pressed.animFrames > 0 && pressed.timing !== Timing.Summon && pressed.cast !== Cast.Outro;
    const timing = m instanceof TimedStep ? m.timing : watched ? Timing.LastCommit : undefined;
    // an instant one banks only the bullets committed inside `INPUT_PRECISION`
    const a = timing === Timing.Instant ? committedBy(pressed, INPUT_PRECISION) : pressed;
    // ...or as it last played this fight, where it has
    presses.push({ pressed, a, ...(timing ? { at: played.get(m), timing, frame: m.timedFrame } : {}) });
    if (a.cooldown) gated = true;
    if (n < lastMarker) bankPress(seen, a, cap, -1);
  }
  if (!gated) return [];
  // the bars run through the visit, each press banking its cast and the bullets it keeps — read
  // only by a timing into a held press, so banked up to the last one and no further
  let lastHold = -1;
  for (let n = 0; n < presses.length; n++) {
    const { timing } = presses[n]!;
    if (timing && presses[n + 1]?.pressed.heldInput) lastHold = n;
  }
  const out: VisitGate[] = [];
  const g = [...bars];
  let t = 0;
  for (let n = 0; n < presses.length; n++) {
    const { pressed, a, at, timing, frame } = presses[n]!;
    if (a.cooldown) out.push({ cd: a.cooldown, offset: t, press: pressed.name });
    const next = presses[n + 1]?.pressed ?? null;
    let hold = at ?? -1;
    // a timing into a held press not played yet: out where that press can follow it, from its target and the hold buffer
    if (hold < 0 && timing && next?.heldInput) {
      const paid = pressed.holdPays(owner, g, cap, next).at;
      hold = Math.min(pressed.freeForNext(next, Math.max(HOLD_BUFFER, paid, timingTarget(pressed, timing, frame ?? 0))), pressed.animFrames);
    } else if (hold < 0 && timing && next && timing !== Timing.Full) {
      // a timing not played yet: where the next press can follow it, its target and this press's priority read
      const target = timingTarget(pressed, timing, frame ?? 0), open = pressed.freeForNext(next, target);
      hold = Math.min(timing === Timing.Timed ? target : open > target ? open : target + INPUT_PRECISION, pressed.animFrames);
    }
    t += (hold >= 0 ? (timing ? pressed : a).holdCost(hold) : a.cost(timing === Timing.Timed ? null : timing ?? null)).total;
    if (n < lastHold) bankPress(g, a, cap, hold);
  }
  return out;
}

/** `a` with only the bullets committed by frame `frames` (the planner's instant press), made once per frame count. */
const COMMITTED = new WeakMap<Action, Map<number, Action>>();
function committedBy(a: Action, frames: number): Action {
  let byFrames = COMMITTED.get(a);
  if (!byFrames) COMMITTED.set(a, (byFrames = new Map()));
  let out = byFrames.get(frames);
  if (!out) byFrames.set(frames, (out = a.variant(a.name, { bullets: a.bullets.filter((h) => h.commitFrame <= frames) })));
  return out;
}
/** A chain's presses as written, its Intro first and every group opened, and the position of the
 *  last one that is a marker — what `chainGates()` walks, made once per chain. */
const CHAIN_MEMBERS = new WeakMap<Chain, { members: Action[]; lastMarker: number }>();
function chainMembers(chain: Chain): { members: Action[]; lastMarker: number } {
  let known = CHAIN_MEMBERS.get(chain);
  if (!known) {
    const members = (chain.cast ? [chain.cast, ...chain.body] : chain.body).flatMap((entry) => (entry as ActionGroup).actions ?? [entry]);
    let lastMarker = -1;
    members.forEach((m, n) => { if ((m instanceof TimedStep ? m.of : m).resolveFn) lastMarker = n; });
    CHAIN_MEMBERS.set(chain, (known = { members, lastMarker }));
  }
  return known;
}

/** `g` (energy, concerto, forte 1-5) as `a`'s cast and bullets bank it — only the bullets committed
 *  by `hold` where a hold cancel lets go there (-1: every one). */
function bankPress(g: number[], a: Action, cap: readonly number[], hold: number): void {
  const reset = a.resetBars, bullets = a.bullets;
  for (let k = 0; k < 7; k++) {
    // a zero gain banks as `+ 0`, which only the closing `+ 0` can still show
    let v = reset[k] ? 0 : g[k]!;
    const from = a.gainFrom[k]!, by = a.gainBy[k]!;
    for (let t = 0; t < from.length; t++) {
      const j = from[t]!;
      if (j >= 0 && hold >= 0 && bullets[j]!.commitFrame > hold) continue;
      v = bank(v, by[t]!, cap[k]!);
    }
    g[k] = v + 0;
  }
}

/** A chain as the compiler builds it: its casts so far and how it leaves — an Intro chain's (or a
 *  pre-visit's) with every Intro entry it holds where it is written, each a place an arrival on one
 *  of its Intros starts — and `into`, for a no-Intro chain, the Intro chain it ran into and shares
 *  its tail with. */
interface Building {
  kind: "intro" | "preVisit" | "noIntro" | "noIntroOpener";
  body: Action[];
  exit: Action | null;
  into: Building | null;
}

/** A resonator's rotation, compiled into the ways they can arrive. Only an every-visit Intro chain
 *  is required: a resonator with no start-of-combat section for the position they stand in sits
 *  out the fight's opening scramble, one with no SWAPIN chain simply can't lead a team, and
 *  `doubles` are the pre-visits a double Intro declares (see `runRotations()`). Each kind of Intro
 *  chain is a list, one chain per set of Intros it opens on: the arrival plays the one listing the
 *  Intro their `intro` picks. */
export class Rotation {
  /** What each start-of-combat section holds, by the team position it is for (START_FIRST/LAST,
   *  then START's for any) — body only, closing cast included. `null` where none is declared. */
  startCombat: (Action[] | null)[] = [null, null, null];
  /** The SWAPIN chains, one per press a swap-in may open on (`swapInPress()`). */
  openers: Chain[] = [];
  /** The every-visit Intro chains. */
  mains: Chain[] = [];
  /** The double-Intro pre-visits: each `exit` SWAP_EXIT for the swap-back form (a written
   *  SWAP, running into the Intro) or its outro for the outro-back form, all alike. */
  doubles: Chain[] = [];
  /** The pre-visits' swap-in entries: a SWAPIN chain run into a `.previsit()` chain, played when the
   *  pre-visit is reached on a swap rather than an outro. */
  preOpeners: Chain[] = [];
  /** The pre-visits' first-arrival forms (`.firstPrevisit()`), played in place of one on this
   *  resonator's first arrival. */
  firstDoubles: Chain[] = [];
  /** The first-arrival chains (`.firstIntro()`), played in place of an every-visit one on this
   *  resonator's first arrival. */
  firstIntros: Chain[] = [];
  /** The SWAPIN_OPENER chains, played in place of `openers` on that same first arrival. */
  firstOpeners: Chain[] = [];
  /** The chains played in place of an every-visit one while this resonator stands first or last
   *  (`.inFirstSlot()` / `.inLastSlot()`, `slotPosition()`). */
  slotIntros: [Chain[], Chain[]] = [[], []];
  /** What compiling the written list threw: the loadout naming this rotation throws it under its
   *  resonator's name (`Loadout`), which the list itself doesn't know. */
  error: Error | null = null;
  /** The delays its member's presses play at (`withDelays()`), null for the defaults. */
  delays: Delays | null = null;

  /** A rotation played at delays of its own (`{ precision: 1 }`): `write` builds its list
   *  under them, so its insta and on-hit cuts keep what they commit by then, and its member's presses play at them. */
  static withDelays(d: Partial<Delays>, write: () => readonly Action[]): Rotation {
    const delays = delaysWith(d);
    useDelays(delays);
    try {
      const out = new Rotation(write());
      out.delays = delays;
      return out;
    } finally {
      useDelays(null);
    }
  }

  constructor(actions: readonly Action[]) {
    try {
      this.compile(actions);
    } catch (e) {
      this.error = e instanceof Error ? e : new Error(String(e));
    }
  }

  private compile(written: readonly Action[]): void {
    // which positions' start-of-combat sections are open — more than one where the markers were
    // written back to back, which is how a section that reads the same from two positions is
    // spelled (`START_FIRST, START_LAST, Skill, SWAP`) — and what each has collected
    let inStart: number[] = [];
    const starts: (Action[] | null)[] = [null, null, null];
    const built: Building[] = [];
    let open: Building | null = null;
    const begin = (kind: Building["kind"]): Building => {
      const b: Building = { kind, body: [], exit: null, into: null };
      built.push(b);
      open = b;
      return b;
    };
    // an Outro entry or SWAP_EXIT ending whichever chain is open
    const close = (exit: Action): void => {
      if (!open) throw new Error(`rotation: ${exit.name} closes a chain that was never opened`);
      open.exit = exit;
      open = null;
    };
    // the chain open, its last entry a group ending on SWAP — what closes it without an outro
    const leftOnSwap = (): boolean => {
      const b = open as Building | null;
      return !!b && !inStart.length && b.body.length > 0 && leavesField(b.body[b.body.length - 1]!);
    };
    const entries = mergeIntros(written.flatMap((a) => (a instanceof ThenMove ? [a.first, new MoveAfter(a.first, a.then)] : [a]))
      .filter((a, i, all) => !AUTO_DASH.strip || moveOf(a) !== DASH || (AUTO_DASH.strip !== true && !AUTO_DASH.strip(all[i - 1]!, all.slice(i + 1)))));
    checkEchoRuns(entries);
    while (entries.length) {
      const action = entries.shift()!;
      const [bare, step] = unstep(action);
      const entry = entryOf(action);
      const now = open as Building | null;
      // a written SWAP closes the chain open on the press before it, played out — the scheduler plays
      // the swap itself, behind any wait for the next visit (a section keeps it as its last entry)
      if (action === SWAP && !inStart.length) {
        if (entries[0] && isOutro(unstep(entries[0])[0])) throw new Error("rotation: SWAP right before an Outro — the Outro is the swap: write one or the other");
        if (!now || !now.body.length) throw new Error("rotation: SWAP with no press before it in its chain");
        close(SWAP_EXIT);
        continue;
      }
      if (step && (isOutro(bare) || bare === SWAPIN || bare === SWAPIN_OPENER || startPosition(bare) >= 0)) {
        throw new Error(`rotation: ${bare.name} can't be cut short`);
      }
      if (startPosition(action) >= 0) {
        const at = startPosition(action);
        if (starts[at]) throw new Error(`rotation: only one ${action.name} section`);
        if (now) throw new Error(`rotation: ${action.name} opens its section inside a chain; it goes ahead of them`);
        // opens alongside whatever is already open rather than closing it: every position whose
        // marker is still open collects what follows, so back-to-back markers share one body and
        // a marker written part-way through takes only the tail after it
        starts[at] = [];
        inStart.push(at);
      } else if (inStart.length) {
        if (isOutro(action) || opensChain(action)) {
          throw new Error(`rotation: the ${inStart.map((at) => STARTS[at]!.name).join(" / ")} section is never closed by a SWAP`);
        }
        for (const at of inStart) starts[at]!.push(action);
        // the cast that leaves the field is the section's last, the other mainslots' beside it included
        if (leavesField(action) && !besideEcho(action, entries[0])) inStart = [];
      } else if (opensChain(action) && leftOnSwap()) {
        // a chain whose last entry left on its SWAP is closed by it: the entry opens the next
        close(SWAP_EXIT);
        entries.unshift(action);
      } else if (action === SWAPIN || action === SWAPIN_OPENER) {
        const kind = action === SWAPIN ? "noIntro" : "noIntroOpener";
        // a no-Intro chain still open runs into the next of its kind, sharing its tail: a grounded
        // swap-in's lead-in into the mid-air one (`SWAPIN, BA1.instaJump(), SWAPIN, MA12, ...`)
        if (now && now.kind !== kind) throw new Error(`rotation: ${action.name} opens a chain while one is still open`);
        const b = begin(kind);
        if (now) now.into = b;
      } else if (entry) {
        const kind = entry.kind, pre = kind === "double" || kind === "firstDouble";
        // an Intro inside an open Intro chain is another place it starts: an arrival on it opens
        // there, and one opening earlier passes it by
        if (now && (now.kind === "intro" || now.kind === "preVisit")) {
          if ((now.kind === "preVisit") !== pre) {
            throw new Error(pre ? `rotation: ${entry.name}${INTRO_HELPER[kind]} opens a pre-visit inside an every-visit chain` : "rotation: a double-Intro pre-visit runs into the Intro without leaving on a SWAP");
          }
          now.body.push(action);
          continue;
        }
        // the walk-through: an Intro reached inside an open no-Intro chain isn't cast there, it just
        // marks where the tail the two share begins — a SWAPIN chain into an every-visit or a
        // pre-visit chain, a SWAPIN_OPENER into a first-arrival one
        const walks = now && ((now.kind === "noIntro" && (kind === "main" || kind === "double")) || (now.kind === "noIntroOpener" && kind === "opener"));
        if (now && !walks) throw new Error(`rotation: ${entry.name}${INTRO_HELPER[kind]} opens a chain while one is still open`);
        const b = begin(pre ? "preVisit" : "intro");
        b.body.push(action);
        if (now) now.into = b;
      } else if (isOutro(action)) {
        close(action);
      } else {
        if (!now) throw new Error(`rotation: ${action.name} sits outside any action chain`);
        now.body.push(action);
      }
    }

    if (inStart.length) throw new Error(`rotation: the ${inStart.map((at) => STARTS[at]!.name).join(" / ")} section is never closed by a SWAP`);
    if (open && leftOnSwap()) close(SWAP_EXIT);
    if (open) throw new Error("rotation: a chain is left open with neither an outro nor a SWAP to close it");
    this.startCombat = starts.map((cast) => (cast && cast.length ? cast : null));

    // what an arrival starting at `k` plays: the casts after it, every other Intro entry passed by
    const tail = (b: Building, k: number): Action[] => b.body.slice(k + 1).filter((a) => !entryOf(a));
    for (const b of built) {
      if (b.kind !== "intro" && b.kind !== "preVisit") continue;
      b.body.forEach((cast, k) => {
        const at = entryOf(cast);
        if (!at) return;
        // a first-arrival chain's entry is an Intro chain's: it is one in every way the scheduler
        // cares about, and only which visit plays it differs
        const chain: Chain = { entry: b.kind === "preVisit" ? DOUBLE_ENTRY : INTRO_ENTRY, cast, intros: at.intros, body: tail(b, k), exit: b.exit! };
        const into = { main: this.mains, opener: this.firstIntros, first: this.slotIntros[0], last: this.slotIntros[1], double: this.doubles, firstDouble: this.firstDoubles }[at.kind];
        into.push(chain);
      });
    }
    // a rotation written only for named positions has no every-visit chain of its own: the first
    // position written stands in wherever no chain is named
    if (!this.mains.length) this.mains = [...(this.slotIntros.find((c) => c.length) ?? [])];
    if (!this.mains.length) throw new Error("rotation: every rotation needs an Intro chain closed by an outro");
    if (this.firstDoubles.length && !this.doubles.length) throw new Error("rotation: a .firstPrevisit() pre-visit stands in for a .previsit() one, and there is none");
    const pre = [...this.doubles, ...this.firstDoubles];
    if (pre.some((c) => (c.exit === SWAP_EXIT) !== (pre[0]!.exit === SWAP_EXIT))) {
      throw new Error("rotation: every double-Intro pre-visit leaves the same way — all on a SWAP, or all on an outro");
    }
    for (const [what, chains] of [["Intro", this.mains], ["first-arrival", this.firstIntros], ["first-slot", this.slotIntros[0]], ["last-slot", this.slotIntros[1]],
      ["double-Intro", this.doubles], ["first double-Intro", this.firstDoubles]] as const) {
      const seen = new Set<Action>();
      for (const c of chains) {
        for (const a of c.intros!) {
          if (seen.has(a)) throw new Error(`rotation: two ${what} chains both open on ${a.name}`);
          seen.add(a);
        }
      }
    }

    // a no-Intro chain: its own casts, then whatever the Intro chain it ran into does, minus the
    // Intro nobody could have handed them — leaving as that chain does, or on an outro of its own
    // a no-Intro chain whole: its own casts, then whatever it ran into — another no-Intro chain's
    // whole body, or an Intro chain's tail minus the Intro nobody could have handed them
    const resolved = (b: Building): { body: Action[]; exit: Action | null } => {
      const into = b.into;
      if (!into) return { body: b.body, exit: b.exit };
      if (into.kind === "noIntro" || into.kind === "noIntroOpener") {
        const r = resolved(into);
        return { body: [...b.body, ...r.body], exit: b.exit ?? r.exit };
      }
      return { body: [...b.body, ...tail(into, 0)], exit: b.exit ?? into.exit };
    };
    // the chain a no-Intro chain finally runs into, past any other no-Intro chains on the way
    const target = (b: Building): Building | null =>
      !b.into ? null : b.into.kind === "noIntro" || b.into.kind === "noIntroOpener" ? target(b.into) : b.into;
    for (const b of built) {
      if (b.kind !== "noIntro" && b.kind !== "noIntroOpener") continue;
      // run into a pre-visit leaving on a swap, it is that pre-visit's swap-in entry rather than a visit
      // of its own; one run into an outro-form pre-visit stays the plain SWAPIN chain it always was
      const into = target(b);
      const pre = into?.kind === "preVisit" && (!into.exit || into.exit === SWAP_EXIT);
      const { body, exit } = resolved(b);
      if (!body.length) throw new Error("rotation: a SWAPIN chain with no press to open on");
      const chain: Chain = { entry: SWAPIN, swapIn: pressOf(body[0]!), body, exit: exit!, ...(pre ? { pre: true } : {}) };
      const list = pre ? this.preOpeners : b.kind === "noIntro" ? this.openers : this.firstOpeners;
      if (list.some((c) => c.swapIn === chain.swapIn)) throw new Error(`rotation: two ${pre ? "pre-visit SWAPIN" : b.kind === "noIntro" ? "SWAPIN" : "SWAPIN_OPENER"} chains both open on ${chain.swapIn!.name}`);
      list.push(chain);
    }
  }
}

/** The press a written entry makes, whatever its cut — a group's first: what a swap-in opens on. */
function pressOf(a: Action): Action {
  let x = unstep(a instanceof ActionGroup ? a.actions[0]! : a)[0];
  while (x.formOf) x = x.formOf;
  return x;
}
/** The Intro-cast press a written entry holds — cut or not, or a group's first. */
function introOf(a: Action): Action {
  const first = a instanceof ActionGroup ? a.actions[0]! : a;
  const bare = unstep(first)[0];
  return bare;
}
/** Is this written entry an Intro cast (`cast` Intro), however it is written? */
const isIntro = (a: Action): boolean => introOf(a).cast === Cast.Intro;
/** Is it an outro — the kit's Outro or its Outro Resolver? What closes a chain. */
const isOutro = (a: Action): boolean => a.cast === Cast.Outro;
/** Does it open a chain — an Intro or an entry marker — what a chain left
 *  open on a SWAP runs into. */
const opensChain = (a: Action): boolean =>
  isIntro(a) || [SWAPIN, SWAPIN_OPENER].includes(a);
const unstep = (a: Action): [Action, TimedStep | null] => (a instanceof TimedStep ? [a.of, a] : [a, null]);

/** Does this entry leave the field — a written SWAP, a cast's `swap()` / `instaSwap()` form, or a
 *  group ending on one? What closes a start-of-combat section. */
function leavesField(a: Action): boolean {
  return (a instanceof ActionGroup ? a.actions[a.actions.length - 1]! : a) === SWAP;
}
/** The mainslot an entry's echo cast plays for, cut or grouped, or null for no echo's. */
function echoOf(a: Action): Mainslot | null {
  const first = a instanceof ActionGroup ? a.actions[0]! : a;
  return unstep(first)[0].mainslot;
}
/** Is `b` another mainslot's echo written beside `a`'s: of the two, at most one ever plays. */
function besideEcho(a: Action, b: Action | undefined): boolean {
  const own = echoOf(a), other = b ? echoOf(b) : null;
  return own !== null && other !== null && own !== other;
}
/** Where the run of mainslot echoes `list` ends on starts — `list.length - 1` where it ends on
 *  anything else. */
function trailingRun(list: Action[]): number {
  let k = list.length - 1;
  while (k > 0 && echoOf(list[k]!) && echoOf(list[k - 1]!)) k--;
  return k;
}
/** A run of echoes written for several mainslots, each its stages in turn, is one entry to whatever
 *  reads where the visit leaves: every mainslot's last press leaves the field, or none does. */
function checkEchoRuns(list: readonly Action[]): void {
  let lead: Action | null = null;
  for (let k = 0; k < list.length; k++) {
    const a = list[k]!, next = list[k + 1], own = echoOf(a);
    if (!own) {
      lead = null;
      continue;
    }
    // a mainslot's earlier stages: only its last press can leave
    if (next && echoOf(next) === own) continue;
    if (lead && leavesField(lead) !== leavesField(a)) {
      throw new Error(`rotation: ${lead.name} and ${a.name} stand in for each other, but only one of them swaps out — write a SWAP after both, or neither`);
    }
    lead ??= a;
  }
}
/** A SWAP goes last in its chain or section — `list` as `who`
 *  plays it. The other mainslots' echoes written beside it never play with it. */
function checkSwapOuts(who: string, list: Action[]): void {
  list.forEach((a, k) => {
    let n = k + 1;
    while (besideEcho(a, list[n])) n++;
    const next = list[n];
    const inner = a instanceof ActionGroup && a.actions.slice(0, -1).some(leavesField);
    if (!inner && !(leavesField(a) && next && !isOutro(next))) return;
    throw new Error(`${who}: ${a.name} swaps out with ${next?.name ?? "its own group"} still to play — a SWAP goes last in its chain`);
  });
}

/* ----------------------------------------------------------------------------- the scheduler */

/**
 * Run every member's rotation across `state`, in the order the fight actually goes.
 *
 * The opening scramble first: every start-of-combat section written for the position its own
 * member actually stands in, in team order, each ending on a
 * plain swap into the next (and the last of them swapping to slot 1). A section written inline in
 * its own rotation is then skipped on that member's first visit — they just spent it — and plays
 * normally on every visit after. Then slot 1's own SWAPIN
 * chain, since nobody has outro'd yet and so nobody has an Intro to cast. From there it is Intro
 * chains all the way — an Outro hands the field on, whoever it lands on runs theirs — until every
 * section is filled.
 *
 * A leader with a DOUBLE_INTRO section of their own changes the trip's shape: every pre-visit in
 * team order, a member without one playing their only visit in its place, then every main visit
 * in team order (Jinhsi > Hsin > Shorekeeper reads Jin1 Hsin1 SK Jin2 Hsin2), the opener standing
 * in for the leader's first pre-visit.
 *
 * A section closes on the *last* slot's own Outro or swap — one full trip round the team — and the
 * next opens on that handoff frame: the incoming Intro, the outro's follow-ups and every hit landing
 * past it are the next section's. Trips go on until `count` sections have closed; the fight ends on
 * the final Outro or swap itself, and nothing landing past it counts. With a `limit` (game frames) they
 * go on until the game timer reaches it instead: the fight is cut there, mid-visit, nothing pressed past
 * it, and `complete` counts the sections that closed by then.
 */
/** Why a team can't be scheduled at all, or `null` if it can — the checks the scheduler makes
 *  up front, per team, so a failure names the composition rather than surfacing mid-fight. Also
 *  what teams.ts asks before listing a team: one that can't play is left out of the roster.
 *
 *  - the leader needs a no-Intro chain to open on;
 *  - a chain closed by a SWAP rather than an outro hands to the next slot's no-Intro chain;
 *  - a swap-form double Intro bounces to the previous slot's no-Intro chain — unless the leader has
 *    one too: then every pre-visit plays in team order and then every main visit, and a swap out of
 *    either hands forward to the next slot's no-Intro chain;
 *  A lone outro-form double Intro right after a leader without one is playable: the leader has
 *  already played, so its outro hands forward to the third slot, whose visit runs between the
 *  owner's two (Lupa > Brant > Denia > Brant). */
export function teamPlayable(rotations: Rotation[], names: string[]): string | null {
  const openerChain = (i: number): Chain | null => rotations[i]!.openers[0] ?? rotations[i]!.firstOpeners[0] ?? null;
  const leaderPre = rotations[0]!.doubles.length > 0;
  if (!openerChain(0) && !(leaderPre && rotations[0]!.preOpeners.length)) return `${names[0]} leads the team but declares no SWAPIN chain`;
  // a leader with a pre-visit: pre-visits in team order, then main visits — every swap hands forward
  if (leaderPre) {
    for (let i = 0; i < rotations.length; i++) {
      const r = rotations[i]!, nxt = (i + 1) % rotations.length;
      const leaves = [...r.mains, ...r.doubles, ...r.firstDoubles, ...r.preOpeners, ...r.openers];
      const into = rotations[nxt]!;
      if (leaves.some((c) => c.exit === SWAP_EXIT) && !openerChain(nxt) && !into.preOpeners.length) {
        return `${names[nxt]} follows ${names[i]}'s swap-out but declares no SWAPIN chain`;
      }
    }
    return null;
  }
  for (let i = 0; i < rotations.length; i++) {
    const r = rotations[i]!, nxt = (i + 1) % rotations.length;
    const at = slotPosition(rotations, i);
    const visits = [...(at >= 0 ? r.slotIntros[at]! : []), ...r.mains, ...r.firstIntros, ...r.firstOpeners, ...r.openers];
    if (visits.some((c) => c?.exit === SWAP_EXIT) && !openerChain(nxt)) {
      return `${names[nxt]} follows ${names[i]}'s swap-out but declares no SWAPIN chain`;
    }
    const d = r.doubles[0];
    if (!d) continue;
    const prev = (i + rotations.length - 1) % rotations.length;
    if (d.exit === SWAP_EXIT && !openerChain(prev)) return `${names[prev]} plays during ${names[i]}'s double Intro but declares no SWAPIN chain`;
    if (d.exit === SWAP_EXIT && rotations[0]!.doubles.length) return `${names[i]}: a swap-form double Intro can't play in a team whose leader has a double Intro`;
    // a lone outro-form double Intro right behind a leader without one hands forward instead of back
    // (`visit()`), so the slot after it plays between its two visits
  }
  return null;
}

/** Each team's learned visit successors (`State.successor`), by its rotations — the order visits
 *  come in depends on the rotations alone, so every run of the team shares one map. */
const SUCCESSORS = new Map<string, Map<object, { slot: number; visit: object }>>();
const ROTATION_ID = new WeakMap<Rotation, number>();
const rotationsKey = (rotations: Rotation[]): string => rotations.map((r) => {
  let id = ROTATION_ID.get(r);
  if (id === undefined) ROTATION_ID.set(r, (id = ROTATION_ID_NEXT.n++));
  return id;
}).join(",");
const ROTATION_ID_NEXT = { n: 0 };

/** A fight's rotations: each section's rows, the game frame each opens on, where the fight ended, how
 *  many sections closed (all of them but a cut one), and `blind`: a handoff found no successor learned
 *  yet (see `State.successorMissed`) — the caller plays the fight again, every successor now known. */
export interface Fight { sections: Result[][]; starts: number[]; end: number; complete: number; blind: boolean }
/** A fight that threw: the sections it had played, the chain it threw in last, and its state there. */
export interface FightError extends Error { fight?: { sections: Result[][]; state: State } }

export function runRotations(state: State, rotations: Rotation[], count: number, limit = Infinity): Fight {
  // each member presses at their own rotation's delays (run() puts them in effect), the defaults after
  rotations.forEach((r, i) => {
    state.slots[i]!.delays = r.delays;
  });
  state.fightEnd = limit;
  const out: Result[][] = [[]], depth = PLAYING.length;
  try {
    return playRotations(state, rotations, count, limit, out);
  } catch (e) {
    // the log as far as it got: the chain it threw in (the outermost run still playing) on the last section
    if (e instanceof Error && !(e as FightError).fight) {
      const sections = out.map((rows) => rows.slice());
      sections[sections.length - 1]!.push(...(PLAYING[depth] ?? []));
      sections.forEach((rows, k) => {
        for (const r of rows) r.section = k;
      });
      (e as FightError).fight = { sections, state };
    }
    throw e;
  } finally {
    PLAYING.length = depth;
    useDelays(null);
    state.fightEnd = Infinity;
  }
}

function playRotations(state: State, rotations: Rotation[], count: number, limit: number, out: Result[][]): Fight {
  const why = teamPlayable(rotations, state.slots.map((s) => s.name));
  if (why) throw new Error(why);
  // Whoever has already played, and so which of the two forms of a chain an arrival takes: the
  // first-arrival ones are the chain a resonator plays the one time they turn up having never
  // acted, whichever entry that arrival uses.
  const visited = new Set<number>();
  // the press member `i` would swap in on now (`swapInPress()` off where they will stand),
  // read as them — the stand evaluate.ts's `checkPress` finds on their press
  const arrivingSwapIn = (i: number): Action | null => {
    const slot = state.slots[i]!, from = state.lastActor;
    let at = from !== i && state.real - slot.endsAt >= DESPAWN_TIME ? null : slot.position;
    if (at === null) at = (from >= 0 && !state.inStart ? state.slots[from]!.position : null) ?? Position.Grounded;
    ctx.state = state;
    const want = swapInPress(slot, at === Position.Midair && !state.inStart ? Position.Midair : Position.Grounded);
    return want && pressOf(want);
  };
  // a slot's own no-Intro chain opening on the press they swap in on: its first-arrival form, else
  // the plain one
  const openerChain = (i: number): Chain | null => {
    const r = rotations[i]!;
    const lists = [!visited.has(i) ? r.firstOpeners : [], r.openers.length ? r.openers : r.firstOpeners];
    if (!lists.some((l) => l.length)) return null;
    const want = arrivingSwapIn(i);
    for (const list of lists) for (const c of list) if (c.swapIn === want) return c;
    // where only one chain could play it stands, and its first press checks what is really cast
    const only = lists.find((l) => l.length)!;
    if (only.length === 1) return only[0]!;
    const listed = [...new Set(lists.flat().map((c) => c.swapIn!.name))];
    throw new Error(`${state.slots[i]!.name} swaps in on ${want?.name ?? "nothing"}, but their rotation has no SWAPIN chain opening on it (only ${listed.join(", ")}) — write one`);
  };
  // the Intro member `i` would arrive on now, read as them — ahead of the Outro that hands it to
  // them where that handoff is still being planned (`handoffPending()`)
  const arrivingIntro = (i: number, pending: boolean): Action => {
    const was = ctx.slot, wasPending = ctx.handoffPending;
    ctx.state = state;
    ctx.slot = state.slots[i]!;
    ctx.handoffPending = pending;
    try {
      return resolving(resolvedIntro);
    } finally {
      ctx.slot = was;
      ctx.handoffPending = wasPending;
    }
  };
  // of the chains a visit may play, the first list holding one that opens on that Intro
  const chainFor = (i: number, pending: boolean, lists: readonly (readonly Chain[])[]): Chain => {
    const intro = arrivingIntro(i, pending);
    for (const list of lists) for (const c of list) if (c.intros!.includes(intro)) return c;
    // read ahead of the swap landing, what they arrive on can still change by the Intro's own row:
    // where only one chain could play it stands, and its row checks what is really cast
    const only = lists.find((l) => l.length);
    if (only?.length === 1) return only[0]!;
    const listed = [...new Set(lists.flat().flatMap((c) => c.intros!.map((a) => a.name)))];
    throw new Error(`${state.slots[i]!.name} arrives on ${intro.name}, but their rotation has no chain opening on it here (only ${listed.join(", ")}) — list it`);
  };
  // a pre-visit's swap-in entry, opening on the press they swap in on
  const preOpenerChain = (i: number): Chain => {
    const list = rotations[i]!.preOpeners;
    if (!list.length) throw new Error(`${state.slots[i]!.name} is swapped into for a pre-visit but declares no SWAPIN chain running into it`);
    const want = arrivingSwapIn(i);
    return list.find((c) => c.swapIn === want) ?? (list.length === 1 ? list[0]! : (() => {
      throw new Error(`${state.slots[i]!.name} swaps in on ${want?.name ?? "nothing"} for a pre-visit, but no pre-visit SWAPIN chain opens on it`);
    })());
  };
  // ...and its double-Intro pre-visit the same way, undefined where it declares none
  const doubleChain = (i: number): Chain | undefined => {
    const r = rotations[i]!;
    if (!r.doubles.length) return undefined;
    return chainFor(i, false, [!visited.has(i) ? r.firstDoubles : [], r.doubles]);
  };
  const last = state.slots.length - 1;
  // the slot whose own visit ends a trip round the team: the last, unless a double-Intro leader
  // moves it (see that branch below)
  let closer = last;
  // the frame each section opens on: its last member's swap out, where the next opens (see `place()`)
  const starts: number[] = [0];
  let opensAt = 0;
  let section = 0;
  // another visit is due until `count` sections have closed, or the game timer reaches the limit
  const going = (): boolean => section + (closing ? 1 : 0) < count && state.gameOf(Math.max(state.real, state.playsTo)) < limit;
  // the fight ends past the last handoff's swap, where the next Intro would have begun; the hits
  // still in flight land then, in the section that cast them
  const finish = (): Fight => {
    state.plannedGates = null;
    state.handoffWaits = false;
    const blind = state.successorMissed;
    state.successor = null;
    state.lastHandoff = null;
    // Transition at the limit: a section opened at or past it never began, every row cast past it is gone,
    // and a section counts as complete only where its closing handoff came by then
    if (section + (closing ? 1 : 0) < count) {
      const ends = [...starts.slice(1), closing ? opensAt : Infinity];
      while (starts.length > 1 && starts[starts.length - 1]! >= limit) {
        starts.pop();
        out.pop();
        ends.pop();
      }
      for (let k = 0; k < out.length; k++) out[k] = out[k]!.filter((r) => r.starts < limit);
      out.forEach((rows, k) => {
        for (const r of rows) r.section = k;
      });
      return { sections: out, starts, end: limit, complete: ends.filter((at) => at <= limit).length, blind };
    }
    // The fight ends on the last trip's Outro or swap: that row stays, and whatever is still in
    // flight past it never lands.
    let end = 0, endReal = 0, cutoff = 0;
    // a break already draining as the fight ends holds its end back
    const drainUntil = state.drainUntil;
    // the Outro the fight closes on — inside a wait (`fightEnd`) or as the final visit's exit
    let outro = fightEnd;
    if (!outro && finalTo >= 0) {
      const rows = out[section]!, name = state.slots[finalFrom]!.name;
      for (let k = rows.length - 1; k >= 0 && !outro; k--) if (rows[k]!.member === name && isCast(rows[k]!.action, Cast.Outro) && !rows[k]!.queued) outro = rows[k]!;
    }
    if (outro) {
      const rows = out[section]!;
      rows.length = rows.indexOf(outro) + 1;
      cutoff = endReal = outro.realStarts;
    } else {
      // the last member's swap out: SWAP played
      cutoff = endReal = Math.max(state.real, state.playsTo);
    }
    end = state.gameOf(endReal);
    state.timed = state.timed.filter((h) => h.due <= cutoff);
    // ...and nothing what lands queues past it plays either (Hecate's next attack, say)
    if (state.timed.length || state.behindNext.length) out[section]!.push(...run(state, [], true, cutoff));
    // a break the drain cast can't be swapped out of: the swap, and the fight's end, come after it
    if (drainUntil > endReal && drainUntil < Infinity) {
      endReal = drainUntil;
      end = state.gameOf(endReal);
    }
    out.forEach((rows, k) => {
      for (const r of rows) r.section = k;
    });
    return { sections: out, starts, end, complete: out.length, blind };
  };

  // The section the last slot has just outro'd or swapped out of ends with that visit: `closing`
  // says the next section opens on the next rows placed, the incoming Intro among them.
  let closing = false;
  // How many frames are waiting for the field to come back for a main visit of their own (see
  // `visit()`), and a section-closing trip that finished while one was. The last slot's own outro
  // is what ends a trip round the team, but its visit can run *inside* another slot's wait — the
  // DPS half of a double-Intro pair, whose partner still owes a main visit — and cutting there
  // would leave that partner's own visit to open the next section. So it is held until the wait
  // it ran inside is over.
  let awaiting = 0, closePending = false;
  // the outro the fight's last trip left on, where it closed inside a wait rather than as the
  // final visit (which leaves on no outro at all): the fight ends at its handoff
  let fightEnd: Result | null = null;
  // the fight's last visit left on its Outro: who it hands to (-1 for none), and whose Outro it is
  let finalTo = -1, finalFrom = -1;
  // where a held close's outro sits in its section, and the frame the incoming member was handed
  // the field there
  let pendingAt = -1, pendingOpens = 0;
  // Which slots have had their own visit this trip round the team, and which slot the trip opened
  // on. A double-Intro pair spends its pre-visits *inside* the trip, so the field can come back to
  // a slot that is already done with — it steps over that slot rather than giving it a second
  // visit, and the trip begins again when it reaches the one that opened it.
  const doubled = new Set<number>(), mained = new Set<number>();
  let cycleStart = 0;
  const place = (snaps: Result[]): void => {
    // nothing past the last section: a visit that runs two chains (a double-Intro pre-visit and
    // then its own) can close the final section on the first and still place the second
    if (closing) {
      section++;
      closing = false;
      out.push([]);
      starts.push(opensAt);
    }
    out[section]!.push(...snaps);
  };

  // A `.firstIntro()` chain stands in for the ordinary one until this slot has played at all — the
  // same `visited` the no-Intro pair reads, so a leader's opening visit spends whichever
  // first-arrival chain it enters on rather than leaving the other standing for the next.
  const introChain = (i: number, pending = false): Chain => {
    const r = rotations[i]!, at = slotPosition(rotations, i);
    // the first arrival's, then the chain written for the position this slot stands in, where one
    // opens on the Intro they arrive on
    return chainFor(i, pending, [!visited.has(i) ? r.firstIntros : [], at >= 0 ? r.slotIntros[at]! : [], r.mains]);
  };
  // whether the field arrived on a plain swap rather than an outro: no Intro to cast, so the
  // slot swapped into plays their SWAPIN chain instead (`teamPlayable()` requires one)
  let swapped = false;
  const arrival = (i: number): Chain => {
    if (!swapped) return introChain(i);
    swapped = false;
    const c = openerChain(i);
    if (!c) throw new Error(`${state.slots[i]!.name} is swapped into but declares no SWAPIN chain`);
    return c;
  };

  // a handoff with nothing learned yet times the visit it opens off that visit's own presses — the
  // one it was seen to open, else the slot's usual one
  const planned = (to: number, swap: boolean, visit: object | null = null): VisitGate[] | null => {
    // a learned Intro successor stands only where it opens on the Intro they would arrive on (see `playIntro`)
    const learned = visit as Chain | null;
    const fits = !!learned && (swap || !learned.cast || !!learned.intros?.includes(arrivingIntro(to, true)));
    const chain = (fits ? learned : null) ?? (swap ? openerChain(to) : introChain(to, true));
    if (!chain) return null;
    // a marker reads the fight through the "current" pointers, here as the member arriving, and
    // an Outro handoff's ahead of that Outro (`handoffPending()`), their bars as the visit has
    // banked them by then — put back once read
    const into = state.slots[to]!;
    const resolve = (marker: Action, bars: readonly number[]): Action | null => {
      const was = ctx.slot, energy = into.energy, concerto = into.concerto, forte = [...into.forte];
      ctx.state = state;
      ctx.slot = into;
      ctx.handoffPending = !swap;
      into.energy = bars[0]!;
      into.concerto = bars[1]!;
      for (let i = 0; i < 5; i++) into.forte[i] = bars[2 + i]!;
      try {
        return resolving(marker.resolveFn!) ?? null;
      } finally {
        into.energy = energy;
        into.concerto = concerto;
        for (let i = 0; i < 5; i++) into.forte[i] = forte[i]!;
        ctx.slot = was;
        ctx.handoffPending = false;
      }
    };
    // timed at the arrival's own delays, not the one handing over's
    return atDelays(into.delays, () => chainGates(chain, into, inputActions(into, Input.Intro).length > 0, resolve, [into.energy, into.concerto, ...into.forte], into.resonator?.caps ?? NO_CAPS, state.playedCuts));
  };
  state.plannedGates = (to, visit) => planned(to, false, visit);
  state.handoffWaits = true;
  if (rotations.some((r) => r.doubles.length)) {
    const key = rotationsKey(rotations);
    let known = SUCCESSORS.get(key);
    if (!known) SUCCESSORS.set(key, (known = new Map()));
    state.successor = known;
  } else state.successor = null;
  state.successorMissed = false;
  const runChain = (i: number, chain: Chain): void => {
    state.active = i;
    // the handoff that brought the field here: which visit really follows that one, and the
    // arrival the gates are learned from, where the Outro's own guess named another slot
    if (state.lastHandoff) {
      if (state.successor && state.lastHandoff.from) state.successor.set(state.lastHandoff.from, { slot: i, visit: chain });
      state.slots[i]!.arrive(state.lastHandoff.from, state.lastHandoff.at);
      state.lastHandoff = null;
    }
    if (!state.slots[i]!.resonator) throw new Error(`${state.slots[i]!.name} outros but has no Resonator equipped`);
    // a DOUBLE_INTRO section's own outro hands the field *backward*, to whoever plays while its
    // owner waits on their main Intro; every other outro advances
    const preVisit = chain.entry === DOUBLE_ENTRY || !!chain.pre;
    state.outroDir = preVisit ? -1 : 1;
    visited.add(i);
    const casts = chain.body;
    // a trip round the team is its members' own visits; a pre-visit is an extra, not one of them
    if (!preVisit) { if (!mained.size) cycleStart = i; mained.add(i); }
    // the outro is the one its chain wrote: a kit's Unison form
    // depends on what the visit granted by then
    // a chain leaving on a written SWAP has no exit row: the SWAP played in the chain
    swapped = chain.exit === SWAP_EXIT;
    // the visit that closes the fight leaves on its Outro too, into the incoming Intro the fight
    // ends on (`finish()`); one leaving on a swap ends there
    const closes = i === closer && !preVisit && !awaiting;
    const final = closes && section + 1 >= count;
    const exit = swapped ? [] : [chain.exit];
    const list = chain.entry === INTRO_ENTRY || chain.entry === DOUBLE_ENTRY ? [chain.cast!, ...casts, ...exit] : [...casts, ...exit];
    state.slots[i]!.visitChain = chain;
    checkSwapOuts(state.slots[i]!.name, list);
    const snaps = run(state, list);
    state.outroDir = 1;
    // an exit resolver that played a plain swap (no Outro, so no Intro) hands over as a written SWAP does
    const name = state.slots[i]!.name;
    const resolvedSwap = !swapped && !!chain.exit?.resolveFn && snaps.some((r) => r.member === name && r.action.input === Input.SwapOut && r.action.cast !== Cast.Outro && !r.queued);
    if (resolvedSwap) swapped = true;
    // an Outro row advances the field itself (evaluate.ts); a swap hands it forward here — held
    // first, on the one swapping out, until the incoming visit's cooldown-gated press would land ready
    // the fight's last swap out holds for the next visit's cooldown like every other, so the last
    // rotation ends where the others do
    const next = final && state.successor ? state.successorOf(chain) : null;
    const after = !final ? -1 : state.successor ? next?.slot ?? -1 : (i + 1) % rotations.length;
    if (final && !swapped) {
      finalTo = after;
      finalFrom = i;
    }
    if (final && !exit.length && after >= 0 && state.handoffWaits) {
      const into = state.slots[after]!;
      const from = Math.max(state.real, state.playsTo);
      const short = into.handoffShortfall(chain, state.gameOf(from), planned(after, false, next?.visit ?? null));
      if (short) snaps.push(...run(state, [short.cd.wait(short.frames, short.press)]));
    }
    if (swapped) {
      // to whoever an outro would bring in: the next slot that hasn't played this trip, or the one
      // that opened it once everyone has (`visit()` passes the rest straight through)
      let to = (i + 1) % rotations.length;
      for (let k = 0; k < rotations.length && mained.has(to) && !(to === cycleStart && mained.size >= rotations.length) && to !== i; k++) {
        to = (to + 1) % rotations.length;
      }
      const seen = state.successor ? state.successorOf(chain) : null;
      const from = Math.max(state.real, state.playsTo);
      const short = !resolvedSwap && (!state.successor || seen?.slot === to) && state.handoffWaits ? state.slots[to]!.handoffShortfall(chain, state.gameOf(from), planned(to, true, seen?.visit ?? null)) : null;
      if (short) snaps.push(...run(state, [short.cd.wait(short.frames, short.press)]));
      // the swap itself, once every wait the one leaving holds for is played (a resolved one already has)
      if (!resolvedSwap) snaps.push(...run(state, [SWAP]));
      const handoff = state.gameOf(Math.max(state.real, state.playsTo));
      state.slots[to]!.swappedInto(Math.max(state.real, state.playsTo));
      state.active = to;
      state.slots[to]!.arrive(chain, handoff);
      state.lastHandoff = { from: chain, at: handoff };
    }
    // A rotation ends as its last member swaps out: the Outro that swap triggers, and everything
    // from it on, opens the next one.
    let at = -1;
    if (closes && !swapped && !final) {
      const name = state.slots[i]!.name;
      for (let k = snaps.length - 1; k >= 0 && at < 0; k--) if (snaps[k]!.member === name && isCast(snaps[k]!.action, Cast.Outro) && !snaps[k]!.queued) at = k;
    }
    if (at >= 0) {
      place(snaps);
      closing = true;
      // the section's time opens where the incoming member was handed the field
      opensAt = state.slots[state.active]!.handoffAt;
      return;
    }
    place(snaps);
    // one full trip round the team is done — the section ends on this outro, and the Intro it
    // hands into opens the next (see `place()`). A double-Intro visit never closes one: its
    // owner's main outro does.
    if (i === closer && !preVisit) {
      if (section + 1 >= count && !final && !swapped) {
        const name = state.slots[i]!.name;
        for (let k = snaps.length - 1; k >= 0 && !fightEnd; k--) if (snaps[k]!.member === name && isCast(snaps[k]!.action, Cast.Outro) && !snaps[k]!.queued) fightEnd = snaps[k]!;
      }
      opensAt = state.gameOf(Math.max(state.real, state.playsTo));
      if (awaiting) {
        closePending = true;
        const rows = out[section]!, name = state.slots[i]!.name;
        pendingAt = -1;
        for (let k = rows.length - 1; k >= rows.length - snaps.length && pendingAt < 0; k--) if (rows[k]!.member === name && isCast(rows[k]!.action, Cast.Outro) && !rows[k]!.queued) pendingAt = k;
        pendingOpens = state.slots[state.active]!.handoffAt;
      } else {
        closing = true;
      }
    }
  };

  // the fight's own first seconds — everyone who declares a section for them, in team order, each
  // swapping into the next; the last hands over to slot 1, whose opener starts the rotation cycle
  const starters: number[] = [];
  // the section for the position a slot stands in, else the one for any
  const startOf = (i: number): Action[] | null => {
    const r = rotations[i]!, at = slotPosition(rotations, i);
    return (at >= 0 ? r.startCombat[at] : null) ?? r.startCombat[2]!;
  };
  rotations.forEach((_, i) => { if (startOf(i)) starters.push(i); });
  state.inStart = true;
  for (let k = 0; k < starters.length; k++) {
    const i = starters[k]!;
    const next = starters[k + 1] ?? 0;
    state.active = i;
    state.toOpener = k === starters.length - 1;
    // the section leaves on its written SWAP; with nobody to swap to, the resonator carries straight on
    const opening = startOf(i)!;
    const last = opening[opening.length - 1]!;
    checkSwapOuts(state.slots[i]!.name, opening);
    const stays = next === i && leavesField(last);
    // ...the SWAP dropped where nobody is swapped to (a run of echoes before it with it)
    const tail = trailingRun(opening);
    const chain = stays ? [...opening.slice(0, tail), ...(last === SWAP ? [] : opening.slice(tail))] : opening;
    out[section]!.push(...run(state, chain));
    if (!stays) state.slots[next]!.swappedInto(Math.max(state.real, state.playsTo));
    state.active = next;
  }
  state.inStart = false;
  state.toOpener = false;

  // a leader whose pre-visit has a swap-in entry opens the fight on it: the opener is that first pre-visit
  const opener = rotations[0]!.doubles.length && rotations[0]!.preOpeners.length ? preOpenerChain(0) : openerChain(0)!;
  runChain(0, opener);

  // Whose double-Intro pre-visit has already run this cycle — set when it plays, cleared by the
  // owner's own main-Intro visit, so the next cycle round runs it again. `mained` is the same for
  // the main visit, and only ever read by the frame that just handed the field away (see below).
  // Which slot a pre-visit just handed the field back to, for the visit it hands into: what that
  // visit owes the field back to in turn, if it has a pre-visit of its own (Suoming behind a
  // double-Intro DPS — his pre-visit hands to her, hers hands straight back to him).
  let handedBack: number | null = null;
  const visit = (i: number): void => {
    const from = handedBack;
    handedBack = null;
    // A double-Intro pre-visit fires on the arrival *before* its owner: the outro that landed
    // here was really theirs. Swap form: their Intro and section casts, a plain swap back, and
    // this slot's SWAPIN chain fills the field until its own outro hands forward for the main
    // Intro. Outro form: their section leaves on a real outro back here, and this slot plays its
    // whole normal visit in between instead.
    const nxt = (i + 1) % rotations.length;
    // Already played this trip: the field passes straight through — its partner in a double-Intro
    // pair is still owed a visit and is who it is really on its way to. Back at the slot the trip
    // opened on with every other slot played, the trip is over and the next one starts here.
    if (mained.has(i)) {
      if (i !== cycleStart || mained.size < rotations.length) { state.active = nxt; return; }
      mained.clear();
    }
    // Who this visit owes the field back to, if it turns out to be a pre-visit of its own: the
    // previous slot, whose forward outro is the ordinary way the field arrives here — or the
    // *next* slot instead, when what arrived was their own pre-visit's backward hand.
    let giver = from ?? (i + rotations.length - 1) % rotations.length;
    // A slot still owing an outro-form pre-visit this trip round.
    const preVisitDue = (at: number): boolean =>
      !mained.has(at) && !doubled.has(at) && !!rotations[at]!.doubles.length && rotations[at]!.doubles[0]!.exit !== SWAP_EXIT;
    // Both halves of a pair owe one: they fire in team order, this slot's first (see the `own`
    // block below, which hands the field *forward* to the partner rather than back the way it
    // came). The look-ahead stands down for it — the partner runs theirs on their own arrival.
    const paired = !!mained.size && preVisitDue(i) && preVisitDue(nxt);
    // Outro-form pre-visits belong behind the trip's own opening visit — a fresh trip plays that
    // first, and only then does the pair fire. A lone one still fires from the slot ahead (a 3rd
    // member's pre-visit hands to the 2nd, whose whole visit runs before the 3rd's main Intro). A
    // swap-form one takes the outro into the slot before its owner wherever that falls, a trip's
    // opening visit included (a slot-2 owner's, off the last slot's outro): no slot is special.
    const ahead = !mained.has(nxt) && !paired ? doubleChain(nxt) : undefined;
    const d = ahead && (mained.size || ahead.exit === SWAP_EXIT) ? ahead : undefined;
    if (d && !doubled.has(nxt)) {
      doubled.add(nxt);
      if (d.exit !== SWAP_EXIT) {
        runChain(nxt, d); // its outro hands straight back here; fall through to the normal visit
        giver = nxt;
      } else {
        state.active = nxt;
        // the section leaves on its SWAP, back to the slot it came from
        state.outroDir = -1;
        const body = [d.cast!, ...d.body];
        checkSwapOuts(state.slots[nxt]!.name, body);
        place(run(state, [...body, SWAP]));
        state.outroDir = 1;
        state.slots[i]!.swappedInto(Math.max(state.real, state.playsTo));
        state.active = i;
        runChain(i, openerChain(i)!); // the SWAPIN fill; its outro hands forward
        return;
      }
    }
    // A swap-form pre-visit nobody's outro could carry ahead of this slot (a slot-2 owner on the
    // fight's first trip, behind the leader's opener): it plays off the outro that brought this
    // slot in, swaps back to the giver, whose SWAPIN fill hands forward for the main Intro below.
    const ownSwap = doubleChain(i);
    if (ownSwap && ownSwap.exit === SWAP_EXIT && !doubled.has(i) && !mained.has(i)) {
      doubled.add(i);
      state.outroDir = -1;
      const body = [ownSwap.cast!, ...ownSwap.body];
      checkSwapOuts(state.slots[i]!.name, body);
      place(run(state, [...body, SWAP]));
      state.outroDir = 1;
      state.slots[giver]!.swappedInto(Math.max(state.real, state.playsTo));
      state.active = giver;
      runChain(giver, openerChain(giver)!);
      // the fill's outro hands forward, back to this slot, for the main Intro
    }
    // A pre-visit of this slot's own, still to play — either arrived at directly (the first cycle,
    // before anyone has arrived *before* them: Jinhsi leading off slot 2 behind a Suoming who
    // answers her Unison outro), or handed the field by the pre-visit just run above, which is
    // Suoming's own shape: the slot behind her opens, she leaves on her Unison outro straight
    // back to them, and their whole visit runs before her main Intro below. Outro form only.
    const own = mained.size ? doubleChain(i) : undefined;
    let waited = false;
    if (own && own.exit !== SWAP_EXIT && !doubled.has(i)) {
      doubled.add(i);
      runChain(i, own);
      // ...and the field goes to whoever plays while this slot waits: the partner ahead when they
      // owe a pre-visit of their own, since the pair fires in team order and theirs is next, else
      // back the way it came. Either way it works its way round to this slot again — which is when
      // the main Intro below is due. The giver's own visit may bring it straight back (the
      // ordinary Jinhsi shape) or hand it on around the rest of the team first; this waits for it
      // rather than assuming.
      handedBack = i;
      // the giver already played this trip (a slot-2 owner behind the leader): the slot ahead plays
      // between instead — the order is the same whether the visits leave on outros or swaps
      state.active = paired || (mained.has(giver) && giver !== nxt) ? nxt : giver;
      mained.delete(i);
      awaiting++;
      waited = true;
      while (state.active !== i && !mained.has(i) && going()) visit(state.active);
      awaiting--;
      // the trip round played this slot's own main visit on the way (a DPS whose pre-visit hands
      // to a sub-DPS: hers hands straight back, and his main visit runs inside her wait) — there
      // is no second one to play
      if (mained.has(i)) { closeIfPending(); return; }
    }
    doubled.delete(i);
    runChain(i, arrival(i));
    if (waited) closeIfPending();
  };

  /** The trip that ended inside this slot's own wait ends here instead, now that its main visit
   *  has run — the next section opens on whoever intros next, as it would have anyway. */
  function closeIfPending(): void {
    if (awaiting || !closePending) return;
    closePending = false;
    closing = true;
    // the next section opens where the field was handed on, as an unheld close's does
    if (pendingAt >= 0) opensAt = pendingOpens;
  }

  // A leader with a double Intro of their own: pre-visits in team order, a slot without one playing
  // its whole visit in its place, then the main visits in team order (see the header). The trip
  // ends on the last of those. Outro-form sections only — a swap-back form leans on the previous
  // slot's SWAPIN fill, which this shape has no place for.
  if (rotations[0]!.doubles.length) {
    closer = rotations.reduce((at, r, i) => (r.doubles.length ? i : at), 0);
    let first = true, trips = 0;
    while (going()) {
      if (++trips > 1000) throw new Error("rotation scheduler never closed its sections");
      // the opener already stood in for the leader's first pre-visit; a pre-visit reached on a swap
      // plays its swap-in entry
      for (let i = first ? 1 : 0; i < rotations.length && going(); i++) {
        runChain(i, !rotations[i]!.doubles.length ? arrival(i) : swapped ? (swapped = false, preOpenerChain(i)) : doubleChain(i)!);
      }
      first = false;
      for (let i = 0; i < rotations.length && going(); i++) {
        if (rotations[i]!.doubles.length) runChain(i, arrival(i));
      }
    }
    return finish();
  }

  let guard = 0;
  while (going()) {
    if (++guard > 1000) throw new Error("rotation scheduler never closed its sections");
    visit(state.active);
  }
  return finish();
}
