/**
 * The Action family: a press, a group of presses, and the rotation markers that are subclasses or
 * instances of it (timings, DASH/JUMP, Intro entries, SWAP). One module: the base class builds its own subclasses.
 */
import { ctx, resolving } from "../state/runtime.js";
import type { TeamMember } from "../state/member.js";
import { inputActions, tiesAllowed, pickInput } from "../play/inputs.js";
import { Gear } from "./gear.js";
import type { Mainslot } from "./resonator.js";
import { currentMember, GENRE_MARKERS } from "../hooks/reads.js";
import { GONE_CONDITIONS, buildValid, buildTerms, CONDITIONS } from "./conditions.js";
import { names, cancelCost, timingProblem } from "./actionhelpers.js";
import type { CooldownDef, Bullet, ActionDef, Delays } from "./actiondef.js";
import { Genre, Input, Position, isHeldInput, INPUT_NAME } from "./stats.js";
import { BreakIntent, DELAYS, Timing, splitStop } from "./actiondef.js";
import type { Scaling, Node } from "./stats.js";
import { DODGE_LACKS, DODGE_GRANTS } from "./dodge.js";
import { withGiver } from "./genre.js";
import { blockedUntil, type Blocks } from "./blocks.js";

/** Each button's held input (`Action.held()`). */
export const HELD_OF: Partial<Record<Input, Input>> = { [Input.Basic]: Input.BasicHold, [Input.Skill]: Input.SkillHold,
  [Input.Liberation]: Input.LiberationHold };
/** A row of nothing but `frames` of waiting, named for what it waits on. */
export const waitFor = (frames: number, what: string,
  gameWait = false): Action => new Action(`Wait ${(frames / 60).toFixed(2)}s for ${what}`, { animFrames: frames,
  gameWait });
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
    // named for the press without its cast prefix: "Wait 1.28s for Where Trust Leads Me!'s cooldown"
    const dash = forPress.indexOf(" - ");
    const name = dash < 0 ? forPress : forPress.slice(dash + 3);
    if (!out) this.waits.set(key, (out = waitFor(frames, `${name}'s cooldown`, true)));
    return out;
  }
  /** One wait row per length and press, so its parts are made once. */
  private readonly waits = new Map<string, Action>();
}
/** A cast. Mostly data — element/type/cast tags, its motion value, and the energy/concerto/
 *  off-tune/forte it banks — but a Gear like any other, so anything an action *does* can live
 *  directly on it: `evaluate()` runs the acting action's own hooks first in every phase, with the
 *  "current" pointers aimed at it, so what it grants is attributed to it and every stat it
 *  contributes is sourced to its own name. Prefer that to a held Gear branching on
 *  `runningAction(X)`; a `casting(Y)`/`isType(Y)` check that spans a whole *category* of
 *  actions still belongs on the Gear. */
export class Action extends Gear {
  genre: Genre;
  subgenre: Genre;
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
  /** A held input (`Input.BasicHold`, `SkillHold`, `LiberationHold`): one held into, pressed `HOLD_BUFFER` before it is
   *  out. */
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
  /** `ActionDef.blocks`, every tag's frames (0 for none). */
  blocks: Required<Blocks>;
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
   *  that ranks casts the two are one press, told apart only by how it ended. A form that keeps its cast's own name
   *  (`paired()`, a kit's
   *  same-named `variant()`) needs none, being already indistinguishable by name. Engine-owned:
   *  never set by a kit. */
  formOf: Action | null = null;
  /** How it hands over: a written timing (`TimedStep`), else set here alone — `Resolver` on a resolver, `Summon`
   *  where the definition sets it (a summon echo, its mainslot resolver too), `Background` on `Input.Background` (a
   *  cast or a bullet: no wait or marker), an Outro or a swap, `Implied` for the rest, an `Input.Auto` press included.
   *  A part of a press (`castPart()` and the rest) reads its press's. */
  timing: Timing = Timing.Implied;
  /** The frame `.timed(n)` was written at (`TimedStep`), 0 otherwise. */
  timedFrame = 0;
  /** Whether a Tune Break may come out of this press: `.noBreak()` written (`TimedStep`), `Default` otherwise. */
  breakIntent = BreakIntent.Default;
  /** Lazily-filled cache for runtime.ts's `tagWordOf()` — this action's own element/type/subtype, as the
   *  one word every scoped stat contribution tests against. Engine-owned; never set by a kit. */
  _tagWord?: number;

  constructor(name: string, def: ActionDef = {}) {
    // a press of an Intro, Liberation or successful dodge banks its genre's shared Concerto (genre.ts)
    super({ ...def, name, updateBuffs: withGiver(def) });
    this.genre = def.genre ?? Genre.None;
    this.subgenre = def.subgenre ?? Genre.None;
    this.node = def.node ?? null;
    this.scaling = def.scaling ?? null;
    this.animFrames = def.animFrames ?? 0;
    // a kit's def is often typed loosely, so a stale key would be dropped without a word
    if ("prioFrames" in def) throw new Error(`${name}: prioFrames is gone — declare animPriority and castPriority`);
    this.animPriority = Object.entries(def.animPriority ?? {}).map(([f, t]) => [Number(f), t] as const)
      .sort((a, b) => a[0] - b[0]);
    this.castPriority = def.castPriority ?? null;
    if ("noSwapFrames" in def || "transformFrames" in def) throw new Error(`${name}: declare blocks.swap or .morph`);
    this.blocks = { swap: 0, morph: 0, input: 0, dodge: 0, ...def.blocks };
    this.qteFrames = def.qteFrames ?? 0;
    if (def.qteFrames !== undefined && def.genre !== Genre.Intro)
      throw new Error(`${name}: qteFrames is an Intro's alone`);
    if (def.genre === Genre.Intro && !def.resolve && def.endPosition === undefined)
      throw new Error(`${name}: every Intro declares its endPosition`);
    // a hit's gains are its bullet's and a cast's its `castX`: the old action-level totals are gone
    for (const k of ["energy", "concerto", "offtune", "forte1", "forte2", "forte3", "forte4", "forte5"]) {
      if (k in def) throw new Error(
        `${name}: an action has no \`${k}\` of its own — declare it on a bullet, or as `
          + `\`cast${k[0]!.toUpperCase()}${k.slice(1)}\``);
    }
    const tag = <T>(own: T | null | undefined, shared: T | null | undefined): T | null => (own !== undefined ? own
      : shared ?? null);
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
    if (this.mv !== 0 && this.scaling === null)
      throw new Error(`${name}: an action with a motion value must declare its scaling`);
    this.castEnergy = def.castEnergy ?? 0;
    this.castConcerto = def.castConcerto ?? 0;
    this.castOfftune = def.castOfftune ?? 0;
    this.slot = def.slot ?? null;
    // a def typed loosely would drop a gone condition field unread
    for (const k of GONE_CONDITIONS) if (k in def) throw new Error(`${name}: \`${k}\` is gone — `
      + `${k === "yieldsTo" ? "give the press that takes the input a higher `inputPriority`" : k === "valid"
        ? "write it as condition fields, a state kept in a hidden marker buff" : "write it as condition fields"}`);
    // a def typed loosely may still carry the old list
    if (Array.isArray(def.input)) throw new Error(
      `${name}: an action has one input — copy it onto another with .swapIn(), .held() or .onInput()`);
    this.input = def.input ?? (def.mainslot ? Input.Echo : Input.Background);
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
    const background = this.genre === Genre.Outro || (this.input === Input.Background && (this.genre !== Genre.None ||
      this.bullets.length > 0));
    this.timing = def.timing ?? (def.resolve ? Timing.Resolver : background ? Timing.Background : Timing.Implied);
    this.castForte = [def.castForte1 ?? 0, def.castForte2 ?? 0, def.castForte3 ?? 0, def.castForte4 ?? 0,
      def.castForte5 ?? 0];
    const banks = [this.castEnergy, this.castConcerto, ...this.castForte, this.castOfftune];
    for (const h of this.bullets) {
      const own = [h.energy, h.concerto, h.forte1, h.forte2, h.forte3, h.forte4, h.forte5, h.offtune];
      for (let k = 0; k < banks.length; k++) banks[k] = banks[k]! + own[k]!;
    }
    this.banks = banks;
    this.resetForte = [!!def.resetForte1, !!def.resetForte2, !!def.resetForte3, !!def.resetForte4, !!def.resetForte5];
    this.castGains = [this.castEnergy, this.castConcerto, ...this.castForte];
    this.resetBars = [false, false, ...this.resetForte];
    this.bulletGains = this.bullets.flatMap((h) => [h.energy, h.concerto, h.forte1, h.forte2, h.forte3, h.forte4,
      h.forte5]);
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
    if (typeof def.timestop === "number" || typeof def.motionStop === "number")
      throw new Error(`${name}: timestop/motionStop are [start, end) ranges`);
    const [ts0, ts1] = def.timestop ?? [0, 0], [ms0, ms1] = def.motionStop ?? [0, 0];
    if (ts1 < ts0 || ms1 < ms0) throw new Error(`${name}: a stop's range ends before it starts`);
    this.timestopFrom = ts0;
    this.timestop = ts1 - ts0;
    // no swap out of a time stop: the no-swap frames run at least to its end, capped at the animation's
    if (ts1 > ts0) this.blocks.swap = Math.max(this.blocks.swap, Math.min(ts1, this.animFrames));
    this.motionStopFrom = ms0;
    this.motionStop = ms1 - ms0;
    // a bare frame count becomes this cast's own Cooldown, written back so every variant and
    if ("tag" in def || "cut" in def)
      throw new Error(`${name}: \`tag\`/\`cut\` are gone — a press with no input plays beside the fight`);

    // cancelled form of it draws on the same one
    this.cooldown = typeof def.cooldown === "number" ? new Cooldown({ frames: def.cooldown }) : def.cooldown ?? null;
    this.def = typeof def.cooldown === "number" ? { ...def, cooldown: this.cooldown! } : def;
    this.cooldownFrames = def.cooldownFrames ?? 0;
    this.gameWait = def.gameWait ?? false;
  }

  /** Where a cancel cuts this press: its last bullet committed. */
  readonly cutFrame: number;
  /** The priority this press cuts in at, null where nothing checks it: a press on no input or declaring none, and
   *  the swap input (a swap, an Outro), which only the no-swap frames hold off. */
  get cutIn(): number | null {
    return this.input === Input.Background || this.input === Input.SwapOut ? null : this.castPriority;
  }
  /** Are this press's own conditions met, as the "current" pointers stand — off the watch's memo where one is lent
   *  for this owner and chain. */
  private met(): boolean {
    const fn = this.validFn;
    if (fn === null) return true;
    const memo = ctx.validMemo;
    if (memo === null || ctx.validChainFree || ctx.validAnyStand || ctx.validAnyBuff) return fn();
    let v = memo.met.get(this);
    if (v === undefined) memo.met.set(this, (v = fn()));
    return v;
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
    (this as { def: ActionDef; }).def = { ...this.def, after: presses };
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
      if (!(r.met() && r.ready(owner))) continue;
      if (r.inputPriority > this.inputPriority) {
        by = r;
        break;
      }
      tie ??= r;
    }
    if (!by && tie && !tiesAllowed) {
      throw new Error(
        `${owner.name}: ${this.name} and ${tie.name} are both available on ${INPUT_NAME[this.input]} at inputPriority `
          + `${this.inputPriority} — give one of them a higher inputPriority, or conditions that keep them apart`);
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
  availableOn(owner: TeamMember, bars: readonly number[] | null, prev?: Action | null, position?: Position
      | null): boolean {
    const fn = this.validFn;
    if (fn === null && !this.rivals(owner).length) return true;
    const slot = ctx.slot, wasPrev = ctx.validPrev, wasPos = ctx.validPosition;
    const energy = owner.energy, concerto = owner.concerto, f = owner.forte;
    const f0 = f[0], f1 = f[1], f2 = f[2], f3 = f[3], f4 = f[4];
    // a memo stands only for the owner and chain it was read under, on their own bars and stand
    const memo = ctx.validMemo, resolvingWas = ctx.inResolve;
    if (memo !== null && (bars !== null || position !== undefined || memo.owner !== owner || memo.prev !== prev)) {
      ctx.validMemo = null;
    }
    ctx.slot = owner;
    ctx.validPrev = prev;
    ctx.validPosition = position;
    ctx.inResolve = true;
    if (bars) {
      owner.energy = bars[0]!;
      owner.concerto = bars[1]!;
      for (let i = 0; i < 5; i++) f[i] = bars[2 + i]!;
    }
    try {
      return this.met() && !this.outranked(owner);
    } finally {
      ctx.inResolve = resolvingWas;
      ctx.validMemo = memo;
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
      const over = resolving(() => this.rivals(owner).filter((r) => r.inputPriority > this.inputPriority &&
        (r.validFn === null || r.validFn()) && r.ready(owner)));
      if (over.length) out.push(`${INPUT_NAME[this.input]} press to give it, not ${names(over)} (inputPriority `
        + `${over.map((r) => r.inputPriority).join(", ")} over its ${this.inputPriority})`);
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
  /** What the clock charges this press planned at timing `t` (`n` its hit or commit), played out for none
   *  (`cancelCost()`), made once. */
  cost(t: Timing | null = null, n = 0): ReturnType<typeof cancelCost> {
    // made at other delays (a rotation of its own's): made again at these
    if (this.costAt !== DELAYS) {
      this.costAt = DELAYS;
      this.costs = undefined;
    }
    const k = `${t ?? ""}${n || ""}`;
    let out = this.costs?.[k];
    if (!out) (this.costs ??= {})[k] = out = cancelCost(this, t, n);
    return out;
  }
  private costAt?: Delays;
  /** `cost()` by timing, made once: an action's frames never change once built. */
  private costs?: Record<string, ReturnType<typeof cancelCost>>;
  /** What the clock charges this press let go at frame `frame` by a hold or mash: past its end, delay with nothing
   *  playing. */
  holdCost(frame: number): ReturnType<typeof cancelCost> {
    const action = this.animFrames ? Math.min(frame, this.animFrames) : frame, global = frame - action;
    const timestop = splitStop(this.timestopFrom, this.timestop, action, frame).own;
    return { action, timestop, global, total: frame - timestop };
  }
  /** `availableOn()` on the bars alone, chain, stand and buffs read as met — what a hold or a visit's plan banks
   *  toward, the buffs to come unknown. */
  paysOn(owner: TeamMember, bars: readonly number[] | null): boolean {
    if (this.validFn === null) return true;
    const chain = ctx.validChainFree, stand = ctx.validAnyStand, buff = ctx.validAnyBuff;
    ctx.validChainFree = ctx.validAnyStand = ctx.validAnyBuff = true;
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
  /** The first frame from `from` on where `next` can follow this press: past every tag of its `blocks` that refuses
   *  `next`, where its priority beats this one's. */
  freeForNext(next: Action | null, from = 0): number {
    const start = Math.max(from, next ? blockedUntil(this.blocks, next.input, next.genre) : 0);
    // played out, nothing holds it off
    return this.animFrames && start >= this.animFrames ? start : this.freeFor(next?.cutIn ?? null, start);
  }
  /** Does this take its owner off the field — what "lost on swap" reads: an Outro or the SWAP
   *  marker. An OFF_FIELD press (a summon, a
   *  coordinated hit) lands beside the fight but moves nobody. */
  get swapOut(): boolean { return this.genre === Genre.Outro || this.input === Input.SwapOut; }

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

  /** Meant to hand over at its nth commit (1 to N in frame order, 0 the last, -1 the one before; its last unwritten) +
   *  `INPUT_PRECISION`, the engine solving the cut (`Timing.Commit`) — the last is what an unwritten press plays at
   *  too. */
  commit(n = 0): Action { return withTiming(this, Timing.Commit, n); }
  /** Meant to hand over at exactly `INPUT_PRECISION` — the engine solves the cut (`Timing.Instant`). */
  insta(): Action {
    // a resolver stands for the press it gives, so only a real press's bullets are read
    if (!this.resolveFn && !this.bullets.length) throw new Error(
      `${this.name}: .insta() on a press with no bullets — it has no commit to cut inside; leave it at last commit`);
    return withTiming(this, Timing.Instant);
  }
  /** `insta()` into a swap or an Outro with no animation, never cut by a Tune Break (`Timing.InstaSwap`): its
   *  bullets play on behind the swap. Any other press after it throws where the watch opens. */
  instaSwap(): Action {
    if (!this.resolveFn && !this.bullets.length) throw new Error(
      `${this.name}: .instaSwap() on a press with no bullets — it has no commit to cut inside; leave it at last `
        + `commit`);
    return withTiming(this, Timing.InstaSwap);
  }
  /** Meant to hand over at its nth hit — a bullet dealing damage — (1 to N in frame order, 0 the last, -1 the one
   *  before; the first unwritten) + `INPUT_PRECISION` (`Timing.Hit`). */
  hit(n = 1): Action { return withTiming(this, Timing.Hit, n); }
  /** Meant to hand over at animation frame `frame` exactly (`Timing.Timed`). */
  timed(frame: number): Action { return withTiming(this, Timing.Timed, frame); }
  /** Never a Tune Break out of this press (`BreakIntent.NoBreak`): written after any timing, `X.hit().noBreak()`. */
  noBreak(): Action {
    if (this.timing === Timing.Summon || this.timing === Timing.Background || this.genre === Genre.Outro)
      throw new Error(`${this.name}: .noBreak() — no Tune Break comes out of a ${this.timing === Timing.Summon
        ? "summon" : this.genre === Genre.Outro ? "Outro" : "background press"}, so there is none to hold back`);
    return new TimedStep(this, this.timing, 0, BreakIntent.NoBreak);
  }
  /** Never skipped as the fight's first press out of a neutral start (`runRotations()`): written after any timing. */
  noskip(): Action { return new TimedStep(this, this.timing, 0, BreakIntent.Default, true); }
  /** The press at a timing, then a DASH or JUMP: a rotation writes `X.instantDash()` for `X.instant(), DASH`. */
  dash(): Action { return new ThenMove(this, DASH); }
  jump(): Action { return new ThenMove(this, JUMP); }
  instaDash(): Action { return new ThenMove(this.insta(), DASH); }
  instantJump(): Action { return new ThenMove(this.insta(), JUMP); }
  hitDash(n = 1): Action { return new ThenMove(this.hit(n), DASH); }
  hitJump(n = 1): Action { return new ThenMove(this.hit(n), JUMP); }
  timedDash(frame: number): Action { return new ThenMove(this.timed(frame), DASH); }
  timedJump(frame: number): Action { return new ThenMove(this.timed(frame), JUMP); }

  /** This press every other time its member reaches one, skipped in between (`EveryOther`). */
  everyOther(): Action {
    if (leavesField(this)) throw new Error(
      `${this.name}: a SWAP can't be skipped — the visit would no longer leave on it`);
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
    if (this.genre === Genre.Outro || this.bullets.length > 1) return true;
    return this.hitDelay(0) > 0 || (!this.castsInstantly && this.cost().total > 0);
  }
  /** Do the queued hits land with their owner off the field — an Outro's. A swapped-out press's land
   *  wherever the field stands by then (its SWAP may come first), a summon's the same. */
  hitsAway(): boolean {
    return this.genre === Genre.Outro;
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
      const instant = this.castsInstantly ? { animFrames: 0, animPriority: undefined, blocks: {}, timestop: undefined }
        : {};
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
        animFrames: 0, animPriority: undefined, blocks: {},
          timestop: undefined, motionStop: undefined, cooldown: undefined,
        castEnergy: 0, castConcerto: 0, castOfftune: 0, castForte1: 0, castForte2: 0, castForte3: 0, castForte4: 0,
          castForte5: 0,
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
        animFrames: 0, animPriority: undefined, blocks: {},
          timestop: undefined, motionStop: undefined, cooldown: undefined,
        castEnergy: 0, castConcerto: 0, castOfftune: 0, castForte1: 0, castForte2: 0, castForte3: 0, castForte4: 0,
          castForte5: 0,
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
 *  A Tune Break may come out between its members like between any two presses (the watch's own cut). */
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
  override commit(n = 0): Action { return this.withLast((a) => a.commit(n)); }
  override insta(): Action { return this.withLast((a) => a.insta()); }
  override instaSwap(): Action { return this.withLast((a) => a.instaSwap()); }
  override hit(n = 1): Action { return this.withLast((a) => a.hit(n)); }
  override timed(frame: number): Action { return this.withLast((a) => a.timed(frame)); }
  override noBreak(): Action { return this.withLast((a) => a.noBreak()); }
  // the first press is the one a neutral start skips
  override noskip(): Action {
    return new ActionGroup(this.name, [this.actions[0]!.noskip(), ...this.actions.slice(1)], this.trailing);
  }
  // a group is skipped where its first press is, the rest going with it (`run()`)
  override everyOther(): Action {
    if (leavesField(this)) throw new Error(
      `${this.name}: a SWAP can't be skipped — the visit would no longer leave on it`);
    return new ActionGroup(this.name, [this.actions[0]!.everyOther(), ...this.actions.slice(1)], this.trailing);
  }
  private withLast(cut: (a: Action) => Action): ActionGroup {
    return new ActionGroup(this.name, [...this.actions.slice(0, -1), cut(this.actions[this.actions.length - 1]!)]);
  }
}
/** The plain dash (skill 100002, held at its own 6 to its end): the base each body's own is a form of (body.ts).
 *  What a resonator makes on Dodge where none of its own presses is valid (`inputPriority` -1). */
export const DEFAULT_DASH = new Action("Dash - Grounded", {
  input: Input.Dash, inputPriority: -1, animFrames: 20, genre: Genre.Dash, animPriority: { 0: 6 }, castPriority: 6,
  castPosition: Position.Grounded, lacks: DODGE_LACKS, grants: DODGE_GRANTS,
});
/** Skill 100004, alike on every body: 7 until 0 at 18, no swap to 12. Outside the dodge lockout, which only the
 *  grounded dodge's start buff (1101003012) counts and only its own check reads. */
export const DEFAULT_AIR_DASH = new Action("Dash - Mid-air", {
  input: Input.Dash, inputPriority: -1, animFrames: 18, genre: Genre.Dash, animPriority: { 0: 7 }, castPriority: 7,
  castPosition: Position.Midair, blocks: { swap: 12 },
});
/** A dash that dodged an attack, which every dodge counter follows: written where one comes next, always valid. Gives
 *  the member's body's own press on `Input.SuccessfulDodge` (body.ts), a form of this one for `after`. */
export const SUCCESSFUL_DODGE: Action = new Action("Dodge - Successful", { input: Input.SuccessfulDodge,
  resolve: () => pickInput(currentMember(), Input.SuccessfulDodge) });
/** Each press's forward form: `fwd` from `withForward(back, fwd)`, a form of `back` the forward markers give for it. */
const FORWARD = new WeakMap<Action, Action>(), forwardOf = (a: Action | null) => (a && FORWARD.get(a)) ?? a;
export function withForward(back: Action, fwd: Action): Action {
  fwd.formOf = back;
  FORWARD.set(back, fwd);
  return fwd;
}
/** SUCCESSFUL_DODGE with a direction held: the member's press there, in its forward form where it has one. */
export const SUCCESSFUL_DODGE_FORWARD: Action = new Action("Dodge - Successful Forward", {
  input: Input.SuccessfulDodge, resolve: () => forwardOf(pickInput(currentMember(), Input.SuccessfulDodge)) });
/** Not a skill: it cuts any skill held below the game's `jump_priority` (8) and holds nothing. Its take-off (every
 *  body's Jump_Run/Walk) puts input stiffness on to 6-6.24, and replays what was pressed at its BreakPoint, 7. */
export const DEFAULT_JUMP = new Action("Jump", {
  input: Input.Jump, inputPriority: -1, animFrames: 7, genre: Genre.Jump, animPriority: { 0: 0 }, castPriority: 8,
  endPosition: Position.Midair, blocks: { input: 7 },
});
/** Is `a`, any form of it, one of the plain dashes or the plain jump? */
export const isPlainDash = (a: Action): boolean => {
  while (a.formOf) a = a.formOf;
  return a === DEFAULT_DASH || a === DEFAULT_AIR_DASH || a === DEFAULT_JUMP;
};
export const dashFor = (isJump: boolean, after: Action): Action => {
  const member = currentMember(), input = isJump ? Input.Jump : Input.Dash;
  // a member with none of their own has the plain one; none valid, they can't dash (`NO_VALID_DASH`)
  const plain = isJump ? DEFAULT_JUMP : DEFAULT_DASH;
  const valid = inputActions(member, input).length ? pickInput(member, input, after) : plain.availableOn(member, null,
    after) ? plain : null;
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
/** DASH with a direction held: the same press, in its forward form where it has one. */
export const DASH_FORWARD = new Action("Dash Marker Forward", {
  resolve: () => forwardOf(dashFor(false, lastPress())) });
GENRE_MARKERS.set(DASH, Genre.Dash).set(JUMP, Genre.Jump).set(DASH_FORWARD, Genre.Dash);
/** `X.instantDash()` and the like: two rotation entries, the press then its DASH/JUMP, split apart where the rotation
 *  compiles. */
export class ThenMove extends Action {
  constructor(readonly first: Action, readonly then: Action) {
    super(`${first.name}, ${then.name}`);
    // an everyOther() count moves on as it is reached, so no move after it can read whether it played
    let a = first;
    while (a instanceof TimedStep) a = a.of;
    if (a instanceof EveryOther) throw new Error(
      `${first.name}: an everyOther() press takes no .dash()/.jump() — write the move bare after it`);
  }
  private refuse(): never {
    throw new Error(`${this.first.name}: already followed by its ${this.then === DASH ? "dash" : "jump"} — write any `
      + `timing or everyOther() on the press itself`);
  }
  override everyOther(): Action { return this.refuse(); }
  override commit(): Action { return this.refuse(); }
  override insta(): Action { return this.refuse(); }
  override instaSwap(): Action { return this.refuse(); }
  override hit(): Action { return this.refuse(); }
  override timed(): Action { return this.refuse(); }
  override noBreak(): Action { return this.refuse(); }
  override noskip(): Action { return this.refuse(); }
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
/** A rotation step playing `of` with an intended timing (`instant()`, `hit(n)`, `timed()`): the engine solves
 *  its cut. No old cancel of its own (`Temporary`). */
export class TimedStep extends Action {
  /** `noSkip`: written `.noskip()`, never skipped out of a neutral start (`runRotations()`). */
  constructor(readonly of: Action, timing: Timing, frame = 0, intent = BreakIntent.Default, readonly noSkip = false) {
    if (of instanceof TimedStep) throw new Error(
      `${of.name}: a timing goes on the press itself, not on a timed step of it — .noBreak()/.noskip() after it`);
    super(of.name);
    this.timing = timing;
    this.timedFrame = frame;
    this.breakIntent = intent;
  }
  override everyOther(): Action {
    return new TimedStep(this.of.everyOther(), this.timing, this.timedFrame, this.breakIntent, this.noSkip);
  }
  override noBreak(): Action {
    if (this.breakIntent === BreakIntent.NoBreak) throw new Error(`${this.name}: already .noBreak()`);
    return new TimedStep(this.of, this.timing, this.timedFrame, BreakIntent.NoBreak, this.noSkip);
  }
  override noskip(): Action {
    if (this.noSkip) throw new Error(`${this.name}: already .noskip()`);
    return new TimedStep(this.of, this.timing, this.timedFrame, this.breakIntent, true);
  }
  /** The same step around `of` instead — an Intro entry standing in for the Intro written. */
  rewrap(of: Action): Action { return new TimedStep(of, this.timing, this.timedFrame, this.breakIntent, this.noSkip); }
}
/** `a` at timing `t` as a rotation step, refused at compile time where `timingProblem()` says (a marker is read when
 *  reached). */
function withTiming(a: Action, t: Timing, frame = 0): Action {
  if (a.timing === Timing.Summon || a.timing === Timing.Background) {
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
  override commit(n = 0): Action { return this.gated.commit(n).everyOther(); }
  override insta(): Action { return this.gated.insta().everyOther(); }
  override instaSwap(): Action { return this.gated.instaSwap().everyOther(); }
  override hit(n = 1): Action { return this.gated.hit(n).everyOther(); }
  override timed(frame: number): Action { return this.gated.timed(frame).everyOther(); }
  override noBreak(): Action { return this.gated.noBreak().everyOther(); }
  override noskip(): Action { return this.gated.noskip().everyOther(); }
}
/** The Intro chain's entry, as the scheduler reads it: a rotation opens one with an Intro of its
 *  own, never with this, which only names the chain. */
export const INTRO_ENTRY = new Action("Intro");
/** An Intro cast nobody has resolved yet: what an Outro's wait asks a kit's hold about. */
export const ANY_INTRO = new Action("Intro", { genre: Genre.Intro, endPosition: Position.Grounded });
/** The resonator's own Intro as they would cast it now: of the ones their rotation writes (`TeamMember.intros`), the
 *  valid one with a charge ready, else the valid one on its cooldown, waited for as any written press is — of every
 *  Intro where none is written or valid, and the first where none is valid at all, read red where it is cast. */
export function resolvedIntro(): Action {
  const member = currentMember(), intros = inputActions(member, Input.Intro);
  if (!intros.length) throw new Error(`${member.name} arrives on an Intro but their Resonator's actions list none`);
  const valid = intros.filter((a) => member.intros.includes(a) && a.availableOn(member, null));
  return valid.find((a) => a.ready(member)) ?? valid[0] ?? pickInput(member, Input.Intro) ?? intros[0]!;
}
/** Which chain an Intro opens: every visit's, the first arrival's (`firstIntro()`), a team
 *  position's (`inFirstSlot()` / `inLastSlot()`), the double-Intro pre-visit (`previsit()`), or
 *  that pre-visit's first-arrival form (`firstPrevisit()`). */
export type IntroKind = "main" | "opener" | "first" | "last" | "double" | "firstDouble";
export const INTRO_HELPER: Record<IntroKind, string> = { main: "", opener: ".firstIntro()", first: ".inFirstSlot()",
  last: ".inLastSlot()", double: ".previsit()", firstDouble: ".firstPrevisit()" };
/** A chain's opening Intro as a rotation writes it: the kit's own Intros it may open on — one, or
 *  several written back to back (`Intro, EIntro`) — resolved when reached to whichever the
 *  resonator's `intro` picks, which has to be one of them. Timed like any press (`Intro.instant(), EIntro.instant()`).
 *  */
export class IntroEntry extends Action {
  constructor(readonly kind: IntroKind, readonly intros: readonly Action[]) {
    super(intros.map((a) => a.name).join(" / "), {
      genre: Genre.Intro,
      resolve: () => {
        const want = resolvedIntro();
        if (!intros.includes(want)) {
          throw new Error(`${currentMember().name} casts ${want.name}, but the chain opens `
            + `only on ${intros.map((a) => a.name).join(", ")} — list it there`);
        }
        return want;
      },
    });
  }
}
/** A written Intro as its parts: the Intros it opens on, the chain it opens, and how it is written —
 *  `apply` puts that same timing (or dash/jump group) on an entry. Null for anything that isn't an Intro. */
export interface IntroForm {
  kind: IntroKind; intros: readonly Action[]; apply: (entry: Action) => Action;
}
export function introForm(a: Action): IntroForm | null {
  const core = (x: Action | null): { kind: IntroKind; intros: readonly Action[]; } | null => !x ? null
    : x instanceof IntroEntry ? { kind: x.kind, intros: x.intros }
    : x.genre === Genre.Intro && !x.resolveFn ? { kind: "main", intros: [x] } : null;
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
/** The swap out, as it plays: named for where the resonator swapped in will stand. */
const SWAP_GROUNDED = new Action("Swap - Grounded", { input: Input.SwapOut });
const SWAP_MIDAIR = new Action("Swap - Mid-air", { input: Input.SwapOut });
/** The swap out, written after a visit's last press. No frames, no delay, no cast — an OFF_FIELD row, dimmed. Its cast
 *  and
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
/** Does this entry leave the field — a written SWAP, a cast's `swap()` / `instaSwap()` form, or a
 *  group ending on one? What closes a start-of-combat section. */
export function leavesField(a: Action): boolean {
  return (a instanceof ActionGroup ? a.actions[a.actions.length - 1]! : a) === SWAP;
}
