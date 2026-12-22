import { ctx, resolving } from "../state/runtime.js";
import type { TeamMember } from "../state/member.js";
import { inputActions, tiesAllowed, pickInput } from "../play/inputs.js";
import { Buff, Gear } from "./gear.js";
import type { Mainslot } from "./resonator.js";
import { currentMember, CAST_MARKERS } from "../hooks/reads.js";
import { GONE_CONDITIONS, buildValid, buildTerms, CONDITIONS } from "./conditions.js";
import { names, cancelCost, timingProblem } from "./actionhelpers.js";
import type { CooldownDef, Bullet, ActionDef, Delays } from "./actiondef.js";
import { Cast, Input, Position, isHeldInput, INPUT_NAME } from "./stats.js";
import { BreakIntent, DELAYS, Timing, splitStop } from "./actiondef.js";
import type { Scaling, Node } from "./stats.js";
import { DODGE_LACKS, DODGE_GRANTS } from "./dodge.js";
import { withGiver } from "./cast.js";
import { STAMINA_TO_GLIDE } from "../state/stamina.js";
import { blockedUntil, type Blocks } from "./blocks.js";

export const HELD_OF: Partial<Record<Input, Input>> = { [Input.Basic]: Input.BasicHold, [Input.Skill]: Input.SkillHold,
  [Input.Liberation]: Input.LiberationHold };
export const waitFor = (frames: number, what: string,
  gameWait = false): Action => new Action(`Wait ${(frames / 60).toFixed(2)}s for ${what}`, { animFrames: frames,
  gameWait });
export class Cooldown {
  readonly frames: () => number;
  readonly charges: () => number;
  constructor(def: CooldownDef) {
    const { frames, charges = 1 } = def;
    this.frames = typeof frames === "function" ? frames : () => frames;
    this.charges = typeof charges === "function" ? charges : () => charges;
  }
  wait(frames: number, forPress: string): Action {
    const key = `${frames}|${forPress}`;
    let out = this.waits.get(key);
    const dash = forPress.indexOf(" - ");
    const name = dash < 0 ? forPress : forPress.slice(dash + 3);
    if (!out) this.waits.set(key, (out = waitFor(frames, `${name}'s cooldown`, true)));
    return out;
  }
  private readonly waits = new Map<string, Action>();
}
export class Action extends Gear {
  cast: Cast;
  subcast: Cast;
  node: Node | null;
  scaling: Scaling | null;
  mv: number;
  half: "cast" | "hit" | "end" | null = null;
  hitIndex = -1;
  bullets: readonly Bullet[];
  get lastBullet(): Bullet | null { return this.bullets[this.bullets.length - 1] ?? null; }
  get lastDamage(): Bullet | null {
    for (let k = this.bullets.length - 1; k >= 0; k--) if (this.bullets[k]!.mv > 0) return this.bullets[k]!;
    return this.lastBullet;
  }
  readonly banks: readonly number[];
  castEnergy: number;
  castConcerto: number;
  castOfftune: number;
  castStamina: number;
  staminaRate: number | null;
  castForte: readonly number[];
  slot: string | null;
  input: Input;
  validFn: (() => boolean) | null;
  inputPriority: number;
  chainBound: boolean;
  endPosition: Position | null;
  keepsChain: boolean;
  heldInput: boolean;
  resetForte: [boolean, boolean, boolean, boolean, boolean];
  readonly castGains: readonly number[];
  readonly resetBars: readonly boolean[];
  readonly bulletGains: readonly number[];
  // Per bar, which part moves it: -1 the cast, else a bullet's index.
  readonly gainFrom: readonly (readonly number[])[];
  readonly gainBy: readonly (readonly number[])[];
  resolveFn?: () => Action | null;
  mainslot: Mainslot | null;
  animFrames: number;
  animPriority: readonly (readonly [number, number])[];
  castPriority: number | null;
  blocks: Required<Blocks>;
  qteFrames: number;
  timestop: number;
  timestopFrom: number;
  motionStop: number;
  motionStopFrom: number;
  cooldown: Cooldown | null;
  cooldownFrames: number;
  gameWait: boolean;
  readonly def: ActionDef;
  formOf: Action | null = null;
  timing: Timing = Timing.Implied;
  timedFrame = 0;
  breakIntent = BreakIntent.Default;
  _tagWord?: number;

  constructor(name: string, def: ActionDef = {}) {
    super({ ...def, name, updateBuffs: withGiver(def) });
    this.cast = def.cast ?? Cast.None;
    this.subcast = def.subcast ?? Cast.None;
    this.node = def.node ?? null;
    this.scaling = def.scaling ?? null;
    this.animFrames = def.animFrames ?? 0;
    if ("prioFrames" in def) throw new Error(`${name}: prioFrames is gone — declare animPriority and castPriority`);
    this.animPriority = Object.entries(def.animPriority ?? {}).map(([f, t]) => [Number(f), t] as const)
      .sort((a, b) => a[0] - b[0]);
    this.castPriority = def.castPriority ?? null;
    if ("noSwapFrames" in def || "transformFrames" in def) throw new Error(`${name}: declare blocks.swap or .morph`);
    this.blocks = { swap: 0, morph: 0, input: 0, dodge: 0, ...def.blocks };
    this.qteFrames = def.qteFrames ?? 0;
    if (def.qteFrames !== undefined && def.cast !== Cast.Intro)
      throw new Error(`${name}: qteFrames is an Intro's alone`);
    if (def.cast === Cast.Intro && !def.resolve && def.endPosition === undefined)
      throw new Error(`${name}: every Intro declares its endPosition`);
    for (const k of ["energy", "concerto", "offtune", "forte1", "forte2", "forte3", "forte4", "forte5"]) {
      if (k in def) throw new Error(
        `${name}: an action has no \`${k}\` of its own — declare it on a bullet, or as `
          + `\`cast${k[0]!.toUpperCase()}${k.slice(1)}\``);
    }
    const tag = <T>(own: T | null | undefined, shared: T | null | undefined): T | null => (own !== undefined ? own
      : shared ?? null);
    // Every field written in one order, so all bullets share one V8 shape.
    this.bullets = (def.bullets ?? []).map((h, i) => Object.freeze({
      hitFrame: h.hitFrame, commitFrame: h.commitFrame ?? h.hitFrame,
      mv: h.mv ?? 0, energy: h.energy ?? 0, concerto: h.concerto ?? 0, offtune: h.offtune ?? 0,
      forte1: h.forte1 ?? 0, forte2: h.forte2 ?? 0, forte3: h.forte3 ?? 0, forte4: h.forte4 ?? 0, forte5: h.forte5 ?? 0,
      element: tag(h.element, def.element), type: tag(h.type, def.type), subtype: tag(h.subtype, def.subtype),
      updateDebuffs: h.updateDebuffs, hitGlobal: h.hitGlobal,
      index: (h as Partial<Bullet>).index ?? i,
    }));
    this.mv = this.bullets.reduce((n, h) => n + h.mv, 0);
    this.cutFrame = this.bullets.reduce((at, h) => Math.max(at, h.commitFrame), 0);
    if (this.mv !== 0 && this.scaling === null)
      throw new Error(`${name}: an action with a motion value must declare its scaling`);
    this.castEnergy = def.castEnergy ?? 0;
    this.castConcerto = def.castConcerto ?? 0;
    this.castOfftune = def.castOfftune ?? 0;
    this.castStamina = def.castStamina ?? 0;
    this.staminaRate = def.staminaRate ?? null;
    if ((def.minStamina ?? 0) > STAMINA_TO_GLIDE)
      throw new Error(`${name}: minStamina over ${STAMINA_TO_GLIDE} — raise the floor the watch reads (transition.ts)`);
    this.slot = def.slot ?? null;
    for (const k of GONE_CONDITIONS) if (k in def) throw new Error(`${name}: \`${k}\` is gone — `
      + `${k === "yieldsTo" ? "give the press that takes the input a higher `inputPriority`" : k === "valid"
        ? "write it as condition fields, a state kept in a hidden marker buff" : "write it as condition fields"}`);
    if (Array.isArray(def.input)) throw new Error(
      `${name}: an action has one input — copy it onto another with .swapIn(), .held() or .onInput()`);
    this.input = def.input ?? (def.mainslot ? Input.Echo : Input.Background);
    this.validFn = buildValid(def);
    this.inputPriority = def.inputPriority ?? 0;
    this.chainBound = !!def.after || !!def.notAfter || def.castPosition !== undefined;
    this.endPosition = def.endPosition ?? null;
    if (def.castPosition !== undefined && def.endPosition === def.castPosition) {
      throw new Error(`${name}: endPosition is its castPosition — leave endPosition unset, it stays where it started`);
    }
    this.keepsChain = def.keepsChain ?? false;
    this.heldInput = isHeldInput(this.input);
    const background = this.cast === Cast.Outro || (this.input === Input.Background && (this.cast !== Cast.None ||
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
    if (typeof def.timestop === "number" || typeof def.motionStop === "number")
      throw new Error(`${name}: timestop/motionStop are [start, end) ranges`);
    const [ts0, ts1] = def.timestop ?? [0, 0], [ms0, ms1] = def.motionStop ?? [0, 0];
    if (ts1 < ts0 || ms1 < ms0) throw new Error(`${name}: a stop's range ends before it starts`);
    this.timestopFrom = ts0;
    this.timestop = ts1 - ts0;
    if (ts1 > ts0) this.blocks.swap = Math.max(this.blocks.swap, Math.min(ts1, this.animFrames));
    this.motionStopFrom = ms0;
    this.motionStop = ms1 - ms0;
    if ("tag" in def || "cut" in def)
      throw new Error(`${name}: \`tag\`/\`cut\` are gone — a press with no input plays beside the fight`);

    this.cooldown = typeof def.cooldown === "number" ? new Cooldown({ frames: def.cooldown }) : def.cooldown ?? null;
    this.def = typeof def.cooldown === "number" ? { ...def, cooldown: this.cooldown! } : def;
    this.cooldownFrames = def.cooldownFrames ?? 0;
    this.gameWait = def.gameWait ?? false;
  }

  readonly cutFrame: number;
  get cutIn(): number | null {
    return this.input === Input.Background || this.input === Input.SwapOut ? null : this.castPriority;
  }
  private met(): boolean {
    const fn = this.validFn;
    if (fn === null) return true;
    const memo = ctx.validMemo;
    if (memo === null || ctx.validChainFree || ctx.validAnyStand || ctx.validAnyBuff) return fn();
    let v = memo.met.get(this);
    if (v === undefined) memo.met.set(this, (v = fn()));
    return v;
  }
  available(): boolean {
    const fn = this.validFn, owner = ctx.slot!;
    if (fn === null && !this.rivals(owner).length) return true;
    return resolving(() => (fn === null || fn()) && !this.outranked(owner));
  }
  setAfter(presses: readonly Action[]): void {
    if (this.def.after) throw new Error(`${this.name}: \`after\` is set already`);
    (this as { def: ActionDef; }).def = { ...this.def, after: presses };
    this.validFn = buildValid(this.def);
    this.chainBound = true;
  }
  rivals(owner: TeamMember): readonly Action[] {
    const list = inputActions(owner, this.input);
    let out = (this.above ??= new WeakMap()).get(list);
    if (!out) {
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
    ctx.validMiss = miss || (by?.chainBound ?? false);
    return by !== null;
  }
  ready(owner: TeamMember): boolean {
    return !this.cooldown || owner.cooldownAt(this.cooldown, ctx.state?.frame ?? 0).charges > 0;
  }
  availableOn(owner: TeamMember, bars: readonly number[] | null, prev?: Action | null, position?: Position
      | null): boolean {
    const fn = this.validFn;
    if (fn === null && !this.rivals(owner).length) return true;
    const slot = ctx.slot, wasPrev = ctx.validPrev, wasPos = ctx.validPosition;
    const energy = owner.energy, concerto = owner.concerto, f = owner.forte;
    const f0 = f[0], f1 = f[1], f2 = f[2], f3 = f[3], f4 = f[4];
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
  priorityAt(frame: number): number {
    let tier = this.castPriority ?? 0;
    for (const [f, t] of this.animPriority) {
      if (f > frame) break;
      tier = t;
    }
    return tier;
  }
  freeFor(cast: number | null, from = 0): number {
    if (cast === null || this.priorityAt(from) < cast) return from;
    for (const [f, t] of this.animPriority) if (f > from && t < cast) return f;
    return Infinity;
  }
  cost(t: Timing | null = null, n = 0): ReturnType<typeof cancelCost> {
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
  private costs?: Record<string, ReturnType<typeof cancelCost>>;
  holdCost(frame: number): ReturnType<typeof cancelCost> {
    const action = this.animFrames ? Math.min(frame, this.animFrames) : frame, global = frame - action;
    const timestop = splitStop(this.timestopFrom, this.timestop, action, frame).own;
    return { action, timestop, global, total: frame - timestop };
  }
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
  follows(owner: TeamMember, prev: Action | null): boolean {
    const was = ctx.validAnyStand;
    ctx.validAnyStand = true;
    try {
      return !this.missesOn(owner, prev);
    } finally {
      ctx.validAnyStand = was;
    }
  }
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
  freeForNext(next: Action | null, from = 0): number {
    const start = Math.max(from, next ? blockedUntil(this.blocks, next.input, next.cast) : 0);
    return this.animFrames && start >= this.animFrames ? start : this.freeFor(next?.cutIn ?? null, start);
  }
  get swapOut(): boolean { return this.cast === Cast.Outro || this.input === Input.SwapOut; }

  variant(name: string, overrides: ActionDef): Action {
    const base: Record<string, unknown> = { ...this.def };
    if (CONDITIONS.some((k) => k in overrides)) for (const k of CONDITIONS) delete base[k];
    return new Action(name, { ...base, ...overrides } as ActionDef);
  }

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
  swapIn(): Action { return this.onInput(Input.SwapIn); }
  held(): Action {
    const to = HELD_OF[this.input];
    if (to === undefined) throw new Error(`${this.name}: ${INPUT_NAME[this.input]} has no held form`);
    return this.onInput(to);
  }

  commit(n = 0): Action { return withTiming(this, Timing.Commit, n); }
  insta(): Action {
    if (!this.resolveFn && !this.bullets.length) throw new Error(
      `${this.name}: .insta() on a press with no bullets — it has no commit to cut inside; leave it at last commit`);
    return withTiming(this, Timing.Instant);
  }
  instaSwap(): Action {
    if (!this.resolveFn && !this.bullets.length) throw new Error(
      `${this.name}: .instaSwap() on a press with no bullets — it has no commit to cut inside; leave it at last `
        + `commit`);
    return withTiming(this, Timing.InstaSwap);
  }
  hit(n = 1): Action { return withTiming(this, Timing.Hit, n); }
  timed(frame: number): Action { return withTiming(this, Timing.Timed, frame); }
  noBreak(): Action {
    if (this.timing === Timing.Summon || this.timing === Timing.Background || this.cast === Cast.Outro)
      throw new Error(`${this.name}: .noBreak() — no Tune Break comes out of a ${this.timing === Timing.Summon
        ? "summon" : this.cast === Cast.Outro ? "Outro" : "background press"}, so there is none to hold back`);
    return new TimedStep(this, this.timing, 0, BreakIntent.NoBreak);
  }
  noskip(): Action { return new TimedStep(this, this.timing, 0, BreakIntent.Default, true); }
  dash(): Action { return new ThenMove(this, DASH); }
  jump(): Action { return new ThenMove(this, JUMP); }
  instaDash(): Action { return new ThenMove(this.insta(), DASH); }
  instantJump(): Action { return new ThenMove(this.insta(), JUMP); }
  hitDash(n = 1): Action { return new ThenMove(this.hit(n), DASH); }
  hitJump(n = 1): Action { return new ThenMove(this.hit(n), JUMP); }
  timedDash(frame: number): Action { return new ThenMove(this.timed(frame), DASH); }
  timedJump(frame: number): Action { return new ThenMove(this.timed(frame), JUMP); }

  everyOther(): Action {
    if (leavesField(this)) throw new Error(
      `${this.name}: a SWAP can't be skipped — the visit would no longer leave on it`);
    return new EveryOther(this);
  }

  firstIntro(): Action { return markIntro(this, "opener"); }
  inFirstSlot(): Action { return markIntro(this, "first"); }
  inLastSlot(): Action { return markIntro(this, "last"); }
  previsit(): Action { return markIntro(this, "double"); }
  firstPrevisit(): Action { return markIntro(this, "firstDouble"); }

  splitsHit(): boolean {
    if (this.half !== null) return false;
    if (!this.bullets.length) return !this.castsInstantly && this.cost().total > 0;
    if (this.cast === Cast.Outro || this.bullets.length > 1) return true;
    return this.hitDelay(0) > 0 || (!this.castsInstantly && this.cost().total > 0);
  }
  hitsAway(): boolean {
    return this.cast === Cast.Outro;
  }
  get castsInstantly(): boolean {
    return this.timing === Timing.Background || this.input === Input.Auto;
  }
  hitDelay(k: number): number {
    return this.bullets[k]?.hitFrame ?? 0;
  }
  lastHitDelay(): number {
    if (this.lastHit === undefined) {
      let most = 0;
      for (let k = 0; k < this.bullets.length; k++) most = Math.max(most, this.hitDelay(k));
      this.lastHit = most;
    }
    return this.lastHit;
  }
  private lastHit?: number;
  private castCopy?: Action;
  private hitCopies?: Action[];
  private endCopy?: Action;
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
  hitPart(k: number): Action {
    const copies = (this.hitCopies ??= []);
    if (!copies[k]) {
      const h = this.bullets[k]!;
      const copy = this.variant(this.name, {
        bullets: [{ ...h, hitFrame: 0, commitFrame: 0 }],
        animFrames: 0, animPriority: undefined, blocks: {},
          timestop: undefined, motionStop: undefined, cooldown: undefined,
        castEnergy: 0, castConcerto: 0, castOfftune: 0, castForte1: 0, castForte2: 0, castForte3: 0, castForte4: 0,
          castForte5: 0, castStamina: 0, staminaRate: undefined,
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
  endPart(): Action {
    if (!this.endCopy) {
      this.endCopy = this.variant(this.name, {
        bullets: [],
        animFrames: 0, animPriority: undefined, blocks: {},
          timestop: undefined, motionStop: undefined, cooldown: undefined,
        castEnergy: 0, castConcerto: 0, castOfftune: 0, castForte1: 0, castForte2: 0, castForte3: 0, castForte4: 0,
          castForte5: 0, castStamina: 0, staminaRate: undefined,
        resetForte1: false, resetForte2: false, resetForte3: false, resetForte4: false, resetForte5: false,
      });
      this.endCopy.formOf = this;
      this.endCopy.half = "end";
      this.endCopy.timing = this.timing;
    }
    return this.endCopy;
  }

  paired(): Action {
    return this.variant(this.name, { updateBuffs: undefined });
  }

}
export class ActionGroup extends Action {
  actions: Action[];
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
  override noskip(): Action {
    return new ActionGroup(this.name, [this.actions[0]!.noskip(), ...this.actions.slice(1)], this.trailing);
  }
  override everyOther(): Action {
    if (leavesField(this)) throw new Error(
      `${this.name}: a SWAP can't be skipped — the visit would no longer leave on it`);
    return new ActionGroup(this.name, [this.actions[0]!.everyOther(), ...this.actions.slice(1)], this.trailing);
  }
  private withLast(cut: (a: Action) => Action): ActionGroup {
    return new ActionGroup(this.name, [...this.actions.slice(0, -1), cut(this.actions[this.actions.length - 1]!)]);
  }
}
export const DASH_STAMINA = -2000;
export const DEFAULT_DASH = new Action("Dash - Grounded", {
  input: Input.Dash, inputPriority: -1, animFrames: 20, cast: Cast.Dash, animPriority: { 0: 6 }, castPriority: 6,
  castPosition: Position.Grounded, lacks: DODGE_LACKS, grants: DODGE_GRANTS, castStamina: DASH_STAMINA,
});
export const DEFAULT_AIR_DASH = new Action("Dash - Mid-air", {
  input: Input.Dash, inputPriority: -1, animFrames: 18, cast: Cast.Dash, animPriority: { 0: 7 }, castPriority: 7,
  castPosition: Position.Midair, blocks: { swap: 12 }, castStamina: DASH_STAMINA,
});
export const SUCCESSFUL_DODGE: Action = new Action("Dodge - Successful", { input: Input.SuccessfulDodge,
  resolve: () => pickInput(currentMember(), Input.SuccessfulDodge) });
const FORWARD = new WeakMap<Action, Action>(), forwardOf = (a: Action | null) => (a && FORWARD.get(a)) ?? a;
export function withForward(back: Action, fwd: Action): Action {
  fwd.formOf = back;
  FORWARD.set(back, fwd);
  return fwd;
}
export const SUCCESSFUL_DODGE_FORWARD: Action = new Action("Dodge - Successful Forward", {
  input: Input.SuccessfulDodge, resolve: () => forwardOf(pickInput(currentMember(), Input.SuccessfulDodge)) });
export const DEFAULT_JUMP = new Action("Jump", {
  input: Input.Jump, inputPriority: -1, animFrames: 7, cast: Cast.Jump, animPriority: { 0: 0 }, castPriority: 8,
  castPosition: Position.Grounded, endPosition: Position.Midair, blocks: { input: 7 }, staminaRate: 0,
});
export const CAN_GLIDE = new Buff({ duration: 60 * 3 });
export const GLIDE = new Action("Jump - Glide", {
  input: Input.Jump, inputPriority: -1, animFrames: 18, cast: Cast.Jump, animPriority: { 0: 0 }, castPriority: 5,
  castPosition: Position.Midair, holds: CAN_GLIDE, minStamina: STAMINA_TO_GLIDE, staminaRate: -300,
});
export const isPlainDash = (a: Action): boolean => {
  while (a.formOf) a = a.formOf;
  return a === DEFAULT_DASH || a === DEFAULT_AIR_DASH || a === DEFAULT_JUMP;
};
export const dashFor = (isJump: boolean, after: Action): Action => {
  const member = currentMember(), input = isJump ? Input.Jump : Input.Dash;
  const plain = isJump ? DEFAULT_JUMP : DEFAULT_DASH;
  const valid = inputActions(member, input).length ? pickInput(member, input, after) : plain.availableOn(member, null,
    after) ? plain : null;
  return valid ?? (isJump ? NO_VALID_JUMP : NO_VALID_DASH);
};
// Never available: no Concerto is below 0.
export const NO_VALID_DASH = new Action("No Valid Dash", { input: Input.Dash, maxConcerto: -1 });
export const NO_VALID_JUMP = new Action("No Valid Jump", { input: Input.Jump, maxConcerto: -1 });
const lastPress = (): Action => {
  const last = ctx.state?.lastOwn;
  let a: Action | null = last && last.member === currentMember().name ? last.action : null;
  while (a && a.formOf) a = a.formOf;
  return a ?? (inputActions(currentMember(), Input.Intro).length ? resolvedIntro() : ANY_INTRO);
};
export const DASH = new Action("Dash Marker", { resolve: () => dashFor(false, lastPress()) });
export const JUMP = new Action("Jump Marker", { resolve: () => dashFor(true, lastPress()) });
export const DASH_FORWARD = new Action("Dash Marker Forward", {
  resolve: () => forwardOf(dashFor(false, lastPress())) });
CAST_MARKERS.set(DASH, Cast.Dash).set(JUMP, Cast.Jump).set(DASH_FORWARD, Cast.Dash);
export class ThenMove extends Action {
  constructor(readonly first: Action, readonly then: Action) {
    super(`${first.name}, ${then.name}`);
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
export class MoveAfter extends Action {
  constructor(readonly press: Action, readonly move: Action) {
    super(move.name, { resolve: () => (skippedNow(press) ? SKIP : move.resolveFn!()) });
  }
}
function skippedNow(a: Action): boolean {
  while (a instanceof TimedStep) a = a.of;
  if (a instanceof ActionGroup) return skippedNow(a.actions[0]!);
  return !!a.resolveFn && a.resolveFn() === SKIP;
}
export const moveOf = (a: Action): Action => (a instanceof MoveAfter ? a.move : a);
export class TimedStep extends Action {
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
  rewrap(of: Action): Action { return new TimedStep(of, this.timing, this.timedFrame, this.breakIntent, this.noSkip); }
}
function withTiming(a: Action, t: Timing, frame = 0): Action {
  if (a.timing === Timing.Summon || a.timing === Timing.Background) {
    throw new Error(`${a.name}: its timing is set (${a.timing}) — none can be written on it`);
  }
  const why = a.resolveFn ? null : timingProblem(a, t, frame);
  if (why) throw new Error(`${a.name}: ${t} timing — ${why}`);
  return new TimedStep(a, t, frame);
}
export const SKIP = new Action("Skip");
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
export const INTRO_ENTRY = new Action("Intro");
export const ANY_INTRO = new Action("Intro", { cast: Cast.Intro, endPosition: Position.Grounded });
export function resolvedIntro(): Action {
  const member = currentMember(), intros = inputActions(member, Input.Intro);
  if (!intros.length) throw new Error(`${member.name} arrives on an Intro but their Resonator's actions list none`);
  const valid = intros.filter((a) => member.intros.includes(a) && a.availableOn(member, null));
  return valid.find((a) => a.ready(member)) ?? valid[0] ?? pickInput(member, Input.Intro) ?? intros[0]!;
}
export type IntroKind = "main" | "opener" | "first" | "last" | "double" | "firstDouble";
export const INTRO_HELPER: Record<IntroKind, string> = { main: "", opener: ".firstIntro()", first: ".inFirstSlot()",
  last: ".inLastSlot()", double: ".previsit()", firstDouble: ".firstPrevisit()" };
export class IntroEntry extends Action {
  constructor(readonly kind: IntroKind, readonly intros: readonly Action[]) {
    super(intros.map((a) => a.name).join(" / "), {
      cast: Cast.Intro,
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
export interface IntroForm {
  kind: IntroKind; intros: readonly Action[]; apply: (entry: Action) => Action;
}
export function introForm(a: Action): IntroForm | null {
  const core = (x: Action | null): { kind: IntroKind; intros: readonly Action[]; } | null => !x ? null
    : x instanceof IntroEntry ? { kind: x.kind, intros: x.intros }
    : x.cast === Cast.Intro && !x.resolveFn ? { kind: "main", intros: [x] } : null;
  const form = (x: Action | null, apply: (e: Action) => Action): IntroForm | null => {
    const c = core(x);
    return c && { ...c, apply };
  };
  if (a instanceof TimedStep) return form(a.of, (e) => a.rewrap(e));
  if (a instanceof ActionGroup) {
    const dash = a.actions[1];
    if (a.actions.length !== 2 || (dash !== DASH && dash !== JUMP)) return null;
    const f = introForm(a.actions[0]!);
    return f && { ...f, apply: (e) => new ActionGroup(a.name, [f.apply(e), dash], a.trailing) };
  }
  return form(a, (e) => e);
}
function markIntro(a: Action, kind: IntroKind): Action {
  const f = introForm(a);
  if (!f) throw new Error(`${a.name}${INTRO_HELPER[kind]}: only an Intro opens a chain`);
  if (f.kind !== "main") throw new Error(`${a.name}${INTRO_HELPER[kind]}: already ${INTRO_HELPER[f.kind]}`);
  return f.apply(new IntroEntry(kind, f.intros));
}
const SWAP_GROUNDED = new Action("Swap - Grounded", { input: Input.SwapOut });
const SWAP_MIDAIR = new Action("Swap - Mid-air", { input: Input.SwapOut });
export const SWAP = new Action("Swap", {
  input: Input.SwapOut, inputPriority: -1, maxConcerto: 9999,
  resolve: () => {
    const s = ctx.state!;
    return (!s.inStart || s.toOpener) && currentMember().position === Position.Midair ? SWAP_MIDAIR : SWAP_GROUNDED;
  },
});
SWAP_GROUNDED.timing = SWAP_MIDAIR.timing = Timing.Background;
export function leavesField(a: Action): boolean {
  return (a instanceof ActionGroup ? a.actions[a.actions.length - 1]! : a) === SWAP;
}
