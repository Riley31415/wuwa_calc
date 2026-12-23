import { ctx, resolving } from "../state/runtime.js";
import type { TeamMember } from "../state/member.js";
import { inputActions, pickInput } from "../play/inputs.js";
import { Buff, Gear, STAND_INS, withHooks } from "./gear.js";
import { changes } from "./change.js";
import type { Mainslot } from "./resonator.js";
import { currentMember, CAST_MARKERS } from "../hooks/reads.js";
import { GONE_CONDITIONS, buildValid, buildTerms, CONDITIONS } from "./conditions.js";
import { names, cancelCost, timingProblem } from "./actionhelpers.js";
import type { CooldownDef, Bullet, ActionDef, Delays, Wait } from "./actiondef.js";
import { Cast, Input, Position, isDodge, isHeldInput, INPUT_NAME } from "./stats.js";
import { BreakIntent, DELAYS, Timing, splitStop } from "./actiondef.js";
import type { Contest, Scaling, Node } from "./stats.js";
import { DODGE_LACKS, DODGE_GRANTS } from "./dodge.js";
import { withGiver } from "./cast.js";
import { withCastDefaults, castPrefix, DODGE_COUNTER_AFTER } from "./castdefaults.js";
import { STAMINA_TO_GLIDE, type StaminaGain, type StaminaRate } from "../state/stamina.js";
import { blockedUntil, type Blocks } from "./blocks.js";

export class Cooldown {
  readonly frames: () => number;
  readonly charges: () => number;
  constructor(def: CooldownDef) {
    const { frames, charges = 1 } = def;
    this.frames = typeof frames === "function" ? frames : () => frames;
    this.charges = typeof charges === "function" ? charges : () => charges;
  }
}
const ECHO_NUMBERS = new Map<Mainslot | string, number>();
function numberOf(echo: Mainslot | string): number {
  let n = ECHO_NUMBERS.get(echo);
  if (n === undefined) ECHO_NUMBERS.set(echo, (n = ECHO_NUMBERS.size));
  return n;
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
  stamina: readonly StaminaGain[]; staminaRate: readonly StaminaRate[];
  castForte: readonly number[];
  slot: string | null;
  input: Input;
  readonly contest: Contest;
  validFn: (() => boolean) | null;
  inputPriority: number;
  chainBound: boolean;
  endPosition: Position | null;
  keepsChain: boolean;
  endsOnReturn: boolean;
  readonly alsoOn: readonly Input[];
  heldInput: boolean;
  resetForte: [boolean, boolean, boolean];
  readonly castGains: readonly number[];
  readonly resetBars: readonly boolean[];
  readonly bulletGains: readonly number[];
  // Per bar, which part moves it: -1 the cast, else a bullet's index.
  readonly gainFrom: readonly (readonly number[])[];
  readonly gainBy: readonly (readonly number[])[];
  resolveFn?: () => Action | null;
  mainslot: Mainslot | null;
  readonly echoNumber: number;
  chainFrame: number | null;
  breakPoint: number | null;
  endSkill: number;
  fieldFrames: number;
  animPriority: readonly (readonly [number, number])[];
  castPriority: number | null;
  blocks: Required<Blocks>;
  qteFrames: number;
  readonly clearsBreak: number | false;
  timestop: number;
  timestopFrom: number;
  motionStop: number;
  motionStopFrom: number;
  cooldown: Cooldown | null;
  cooldownFrames: number;
  readonly waits: true | (() => Wait) | null;
  readonly def: ActionDef;
  formOf: Action | null = null;
  timing: Timing = Timing.Implied;
  timedFrame = 0;
  breakIntent = BreakIntent.Default;
  _tagWord?: number;

  readonly prefix: string;

  constructor(readonly label: string, written: ActionDef = {}, wrapped?: Action) {
    const def = withHooks(withCastDefaults(written), label), prefix = wrapped?.prefix ?? castPrefix(def);
    const name = prefix && label ? `${prefix} - ${label}` : prefix || label;
    super({ ...def, name, updateBuffs: withGiver(def) });
    this.prefix = prefix;
    this.cast = def.cast ?? Cast.None;
    this.subcast = def.subcast ?? Cast.None;
    this.node = def.node ?? null;
    this.scaling = def.scaling ?? null;
    if ("animFrames" in def) throw new Error(`${name}: animFrames is gone — declare chainFrame and endSkill`);
    this.chainFrame = def.chainFrame ?? null;
    this.breakPoint = def.breakPoint ?? null;
    this.endSkill = def.endSkill ?? 0;
    if (this.chainFrame !== null && this.chainFrame > this.endSkill)
      throw new Error(`${name}: chainFrame ${this.chainFrame} is past its endSkill ${this.endSkill}`);
    if (this.breakPoint !== null && this.breakPoint > this.endSkill)
      throw new Error(`${name}: breakPoint ${this.breakPoint} is past its endSkill ${this.endSkill}`);
    this.fieldFrames = def.fieldFrames ?? this.endSkill;
    if ("prioFrames" in def) throw new Error(`${name}: prioFrames is gone — declare animPriority and castPriority`);
    this.animPriority = Object.entries(def.animPriority ?? {}).map(([f, t]) => [Number(f), t] as const)
      .sort((a, b) => a[0] - b[0]);
    this.castPriority = def.castPriority ?? null;
    if ("noSwapFrames" in def || "transformFrames" in def) throw new Error(`${name}: declare blocks.swap or .morph`);
    const hidesBreak = this.cast === Cast.Liberation || this.cast === Cast.Intro;
    this.blocks = { swap: 0, morph: 0, arrival: def.blocks?.morph ?? 0, input: 0, dodge: 0,
      tuneBreak: hidesBreak ? this.endSkill : 0, ...def.blocks };
    this.qteFrames = def.qteFrames ?? 0;
    if (def.qteFrames !== undefined && def.cast !== Cast.Intro)
      throw new Error(`${name}: qteFrames is an Intro's alone`);
    for (const k of ["energy", "concerto", "offtune", "forte1", "forte2", "forte3"]) {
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
      forte1: h.forte1 ?? 0, forte2: h.forte2 ?? 0, forte3: h.forte3 ?? 0,
      element: tag(h.element, def.element), type: tag(h.type, def.type), subtype: tag(h.subtype, def.subtype),
      updateDebuffs: h.atHit ? changes(h.atHit) : h.updateDebuffs, hitGlobal: h.hitGlobal,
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
    this.stamina = def.stamina ?? [];
    this.staminaRate = def.staminaRate ?? [];
    if ((def.minStamina ?? 0) > STAMINA_TO_GLIDE)
      throw new Error(`${name}: minStamina over ${STAMINA_TO_GLIDE} — raise the floor the watch reads (transition.ts)`);
    this.slot = def.slot ?? null;
    for (const k of GONE_CONDITIONS) if (k in def) throw new Error(`${name}: \`${k}\` is gone — `
      + `${k === "yieldsTo" ? "give the press that takes the input a higher `inputPriority`" : k === "valid"
        ? "write it as condition fields, a state kept in a hidden marker buff" : "write it as condition fields"}`);
    const [input = def.mainslot ? Input.Echo : Input.None, ...alsoOn] = [def.input ?? []].flat() as Input[];
    this.input = input;
    this.alsoOn = alsoOn;
    this.contest = this.input === Input.Dodge && this.cast === Cast.PerfectDodge ? "perfectDodge" : this.input;
    this.validFn = buildValid(def);
    this.inputPriority = def.inputPriority ?? 0;
    this.chainBound = !!def.after || !!def.notAfter || def.castPosition !== undefined;
    this.endPosition = def.endPosition ?? null;
    if (def.castPosition !== undefined && def.endPosition === def.castPosition) {
      throw new Error(`${name}: endPosition is its castPosition — leave endPosition unset, it stays where it started`);
    }
    this.keepsChain = def.keepsChain ?? false;
    this.endsOnReturn = def.endsOnReturn ?? false;
    this.heldInput = isHeldInput(this.input);
    const background = this.cast === Cast.Outro || (this.input === Input.None && (this.cast !== Cast.None ||
      this.bullets.length > 0));
    this.timing = def.timing ?? (def.resolve ? Timing.Resolver : background ? Timing.Background : Timing.Implied);
    this.castForte = [def.castForte1 ?? 0, def.castForte2 ?? 0, def.castForte3 ?? 0];
    const banks = [this.castEnergy, this.castConcerto, ...this.castForte, this.castOfftune];
    for (const h of this.bullets) {
      const own = [h.energy, h.concerto, h.forte1, h.forte2, h.forte3, h.offtune];
      for (let k = 0; k < banks.length; k++) banks[k] = banks[k]! + own[k]!;
    }
    this.banks = banks;
    this.resetForte = [!!def.resetForte1, !!def.resetForte2, !!def.resetForte3];
    this.castGains = [this.castEnergy, this.castConcerto, ...this.castForte];
    this.resetBars = [false, false, ...this.resetForte];
    this.bulletGains = this.bullets.flatMap((h) => [h.energy, h.concerto, h.forte1, h.forte2, h.forte3]);
    const gainFrom: number[][] = [], gainBy: number[][] = [];
    this.gainFrom = gainFrom;
    this.gainBy = gainBy;
    for (let k = 0; k < 5; k++) {
      const from: number[] = [], by: number[] = [];
      if (this.castGains[k]) {
        from.push(-1);
        by.push(this.castGains[k]!);
      }
      for (let j = 0; j < this.bullets.length; j++) {
        const d = this.bulletGains[j * 5 + k]!;
        if (!d) continue;
        from.push(j);
        by.push(d);
      }
      gainFrom.push(from);
      gainBy.push(by);
    }
    this.resolveFn = def.resolve;
    this.mainslot = def.mainslot ?? null;
    this.echoNumber = this.cast === Cast.Echo || this.subcast === Cast.Echo ? numberOf(this.mainslot ?? name) : -1;
    if (typeof def.timestop === "number" || typeof def.motionStop === "number")
      throw new Error(`${name}: timestop/motionStop are [start, end) ranges`);
    const [ts0, ts1] = def.timestop ?? [0, 0], [ms0, ms1] = def.motionStop ?? [0, 0];
    if (ts1 < ts0 || ms1 < ms0) throw new Error(`${name}: a stop's range ends before it starts`);
    this.timestopFrom = ts0;
    this.timestop = ts1 - ts0;
    this.clearsBreak = def.clearsBreak ?? (ts1 > ts0 ? ts0 : this.blocks.morph > 0 ? 0 : false);
    if (ts1 > ts0) this.blocks.swap = Math.max(this.blocks.swap, Math.min(ts1, this.endSkill));
    this.motionStopFrom = ms0;
    this.motionStop = ms1 - ms0;
    if ("tag" in def || "cut" in def)
      throw new Error(`${name}: \`tag\`/\`cut\` are gone — a press with no input plays beside the fight`);

    this.cooldown = typeof def.cooldown === "number" ? new Cooldown({ frames: def.cooldown }) : def.cooldown ?? null;
    this.def = typeof def.cooldown === "number" ? { ...written, cooldown: this.cooldown! } : written;
    this.cooldownFrames = def.cooldownFrames ?? 0;
    this.waits = def.waits ?? null;
  }

  readonly cutFrame: number;
  get cutIn(): number | null {
    return this.input === Input.None || this.swapOut ? null : this.castPriority;
  }
  override statsPerHit(): boolean { return true; }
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
    this.validFn = buildValid(withCastDefaults(this.def));
    this.chainBound = true;
  }
  rivals(owner: TeamMember): readonly Action[] {
    const list = inputActions(owner, this.contest);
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
    if (!by && tie) {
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
    const f0 = f[0], f1 = f[1], f2 = f[2];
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
      for (let i = 0; i < 3; i++) f[i] = bars[2 + i]!;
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
        f[0] = f0; f[1] = f1; f[2] = f2;
      }
    }
  }
  unmetOn(owner: TeamMember, prev: Action | null): string[] {
    const slot = ctx.slot, wasPrev = ctx.validPrev;
    ctx.slot = owner;
    ctx.validPrev = prev;
    try {
      const out = buildTerms(withCastDefaults(this.def)).filter((t) => !resolving(t.test)).map((t) => t.why());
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
    const action = this.endSkill ? Math.min(frame, this.endSkill) : frame, global = frame - action;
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
  opensTo(next: Action, frame: number): boolean {
    if (frame < blockedUntil(this.blocks, next)) return false;
    const cast = next.cutIn;
    if (cast === null || (this.endSkill && frame >= this.endSkill)) return true;
    const level = this.priorityAt(frame);
    return level < cast || (level === cast && this.chainFrame !== null && frame >= this.chainFrame);
  }
  // The first frame a press as strong as this one comes out: the window, a drop to 0, or the end.
  get opensAt(): number {
    const drop = this.animPriority.find(([f, t]) => f > 0 && t === 0)?.[0] ?? Infinity;
    return Math.min(this.chainFrame ?? Infinity, drop, this.endSkill);
  }
  // The game replays a buffered input as the chaining window opens, on a BreakPoint and as the skill ends, nowhere
  // else.
  replayWhere(open: (frame: number) => boolean): number {
    const { chainFrame, breakPoint, endSkill } = this;
    let first = endSkill;
    if (chainFrame !== null && chainFrame < first && open(chainFrame)) first = chainFrame;
    if (breakPoint !== null && breakPoint < first && open(breakPoint)) first = breakPoint;
    return first;
  }
  replayTo(next: Action): number { return this.replayWhere((frame) => this.opensTo(next, frame)); }
  get plainSwap(): boolean { return this.input === Input.SwapOut && this.cast !== Cast.Outro; }
  get swapOut(): boolean { return this.cast === Cast.Outro || this.plainSwap; }

  variant(label: string, overrides: ActionDef): Action {
    const base: Record<string, unknown> = { ...this.def };
    if (CONDITIONS.some((k) => k in overrides)) for (const k of CONDITIONS) delete base[k];
    for (const pair of STAND_INS) if (pair.some((k) => k in overrides)) for (const k of pair) delete base[k];
    return new Action(label, { ...base, ...overrides } as ActionDef);
  }

  onInput(input: Input | readonly Input[], conditions?: ActionDef): Action {
    if (conditions || typeof input !== "number") {
      const out = this.variant(this.label, { ...conditions, input });
      out.formOf = this;
      return out;
    }
    if (input === this.input) throw new Error(`${this.name}: already on ${INPUT_NAME[input]}`);
    let out = this.inputCopies?.get(input);
    if (!out) {
      out = this.variant(this.label, { input });
      out.formOf = this;
      (this.inputCopies ??= new Map()).set(input, out);
    }
    return out;
  }
  private inputCopies?: Map<Input, Action>;
  swapIn(): Action { return this.onInput(Input.SwapIn); }
  continuedFrom(frame: number): Action {
    if (this.continued) return this.formOf!.continuedFrom(this.continued + frame);
    let out = this.continuations?.get(frame);
    if (!out) {
      const { swap, morph, arrival, input, dodge, tuneBreak } = this.blocks;
      const left = (until: number): number => Math.max(0, until - frame);
      out = new Action(`${this.name} (Continued)`, { input: this.input, inputPriority: Infinity, scaling: this.scaling,
        chainFrame: this.chainFrame === null ? undefined : left(this.chainFrame),
        breakPoint: this.breakPoint === null || this.breakPoint < frame ? undefined : left(this.breakPoint),
        endSkill: left(this.endSkill), castPriority: this.castPriority ?? undefined, keepsChain: true,
        animPriority: { 0: this.priorityAt(frame),
          ...Object.fromEntries(this.animPriority.filter(([f]) => f > frame).map(([f, t]) => [f - frame, t])) },
        blocks: { swap: left(swap), morph: left(morph), arrival: left(arrival), input: left(input),
          dodge: left(dodge), tuneBreak: left(tuneBreak) },
        fieldFrames: left(this.fieldFrames),
        stamina: this.stamina.filter(([on]) => on > frame).map(([on, amount]) => [on - frame, amount]),
        staminaRate: this.staminaRate.map(([from, to, ...rate]) => [left(from), left(to), ...rate]),
        bullets: this.bullets.map((h) => ({ ...h, hitFrame: h.hitFrame - frame, commitFrame: h.commitFrame - frame })),
      });
      out.formOf = this;
      out.continued = frame;
      (this.continuations ??= new Map()).set(frame, out);
    }
    return out;
  }
  private continued = 0;
  private continuations?: Map<number, Action>;

  cutAt(timing: Timing, n: number): Action { return withTiming(this, timing, n); }
  private cutInto(timing: Timing, n: number, then?: Action): Action {
    const cut = this.cutAt(timing, n);
    return then ? new ThenMove(cut, then) : cut;
  }
  commit(n = 0, then?: Action): Action { return this.cutInto(Timing.Commit, n, then); }
  hit(n = 0, then?: Action): Action { return this.cutInto(Timing.Hit, n, then); }
  insta(then?: Action): Action { return this.cutInto(Timing.Instant, 0, then); }
  noBreak(): Action {
    if (this.timing === Timing.Summon || this.timing === Timing.Background || this.cast === Cast.Outro)
      throw new Error(`${this.name}: .noBreak() — no Tune Break comes out of a ${this.timing === Timing.Summon
        ? "summon" : this.cast === Cast.Outro ? "Outro" : "background press"}, so there is none to hold back`);
    return new TimedStep(this, this.timing, 0, BreakIntent.NoBreak);
  }
  noskip(): Action { return new TimedStep(this, this.timing, 0, BreakIntent.Default, true); }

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
    if (this.waits) return true;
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
      const instant = this.castsInstantly ? { chainFrame: undefined, breakPoint: undefined, endSkill: 0,
        animPriority: undefined, blocks: {}, timestop: undefined }
        : {};
      this.castCopy = this.variant(this.label, { bullets: [], ...instant });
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
      const copy = this.variant(this.label, {
        bullets: [{ ...h, hitFrame: 0, commitFrame: 0 }],
        chainFrame: undefined, breakPoint: undefined, endSkill: 0, animPriority: undefined, blocks: {},
          timestop: undefined, motionStop: undefined, cooldown: undefined,
        castEnergy: 0, castConcerto: 0, castOfftune: 0, castForte1: 0, castForte2: 0, castForte3: 0,
        castStamina: 0, stamina: undefined, staminaRate: undefined,
        resetForte1: false, resetForte2: false, resetForte3: false,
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
      this.endCopy = this.variant(this.label, {
        bullets: [],
        chainFrame: undefined, breakPoint: undefined, endSkill: 0, animPriority: undefined, blocks: {},
          timestop: undefined, motionStop: undefined, cooldown: undefined,
        castEnergy: 0, castConcerto: 0, castOfftune: 0, castForte1: 0, castForte2: 0, castForte3: 0,
        castStamina: 0, stamina: undefined, staminaRate: undefined,
        resetForte1: false, resetForte2: false, resetForte3: false,
      });
      this.endCopy.formOf = this;
      this.endCopy.half = "end";
      this.endCopy.timing = this.timing;
    }
    return this.endCopy;
  }

  paired(): Action {
    return this.variant(this.label, { updateBuffs: undefined });
  }

}
const stagesLabel = (actions: readonly Action[]): string | null => {
  if (actions.length === 1) return actions[0]!.label;
  const stages = actions.map((a) => /^(.+) (\d)$/.exec(a.label));
  const move = stages[0]?.[1];
  return stages.every((s) => s && s[1] === move) ? `${move} ${stages.map((s) => s![2]).join("")}` : null;
};
export class ActionGroup extends Action {
  actions: Action[];
  trailing: number;
  readonly withoutFirst: ActionGroup | null;
  constructor(actions: Action[], label = stagesLabel(actions), trailing = 0) {
    if (label === null) throw new Error(
      `ActionGroup of ${names(actions)}: not the numbered stages of one move, so it needs a written name`);
    super(label, {}, actions[0]);
    this.actions = actions;
    this.trailing = trailing;
    const rest = actions.slice(1);
    this.withoutFirst = rest.length > trailing ? new ActionGroup(rest, stagesLabel(rest) ?? label, trailing) : null;
  }
  override cutAt(timing: Timing, n: number): Action { return this.withLast((a) => a.cutAt(timing, n)); }
  override noBreak(): Action { return this.withLast((a) => a.noBreak()); }
  override noskip(): Action {
    return new ActionGroup([this.actions[0]!.noskip(), ...this.actions.slice(1)], this.label, this.trailing);
  }
  override everyOther(): Action {
    if (leavesField(this)) throw new Error(
      `${this.name}: a SWAP can't be skipped — the visit would no longer leave on it`);
    return new ActionGroup([this.actions[0]!.everyOther(), ...this.actions.slice(1)], this.label, this.trailing);
  }
  private withLast(cut: (a: Action) => Action): ActionGroup {
    return new ActionGroup([...this.actions.slice(0, -1), cut(this.actions[this.actions.length - 1]!)], this.label);
  }
}
export const DODGE_STAMINA = -2000;
export const DEFAULT_DODGE = new Action("", {
  inputPriority: -1, endSkill: 20, cast: Cast.GroundDodge, animPriority: { 0: 6 }, castPriority: 6,
  castPosition: Position.Grounded, lacks: DODGE_LACKS, grants: DODGE_GRANTS, castStamina: DODGE_STAMINA,
});
export const DEFAULT_AIR_DODGE = new Action("", {
  inputPriority: -1, chainFrame: 20, endSkill: 54, cast: Cast.AirDodge, animPriority: { 0: 7, 18: 0 },
    castPriority: 7,
  castPosition: Position.Midair, blocks: { swap: 12 }, castStamina: DODGE_STAMINA,
});
export const SUCCESSFUL_DODGE: Action = new Action("Perfect Dodge", { input: Input.Dodge,
  resolve: () => pickInput(currentMember(), "perfectDodge") });
DODGE_COUNTER_AFTER.push(SUCCESSFUL_DODGE);
const FORWARD = new WeakMap<Action, Action>(), forwardOf = (a: Action | null) => (a && FORWARD.get(a)) ?? a;
export function withForward(back: Action, fwd: Action): Action {
  fwd.formOf = back;
  FORWARD.set(back, fwd);
  return fwd;
}
export const SUCCESSFUL_DODGE_FORWARD: Action = new Action("Perfect Dodge - Forward", {
  input: Input.Dodge, resolve: () => forwardOf(pickInput(currentMember(), "perfectDodge")) });
export const DEFAULT_JUMP = new Action("", {
  inputPriority: -1, endSkill: 7, cast: Cast.Jump, animPriority: { 0: 0 }, castPriority: 8,
  castPosition: Position.Grounded, endPosition: Position.Midair, blocks: { input: 7 },
});
export const CAN_GLIDE = new Buff({ duration: 60 * 3 });
export const GLIDE = new Action("Glide", {
  inputPriority: -1, endSkill: 18, cast: Cast.Jump, animPriority: { 0: 0 }, castPriority: 5,
  castPosition: Position.Midair, holds: CAN_GLIDE, minStamina: STAMINA_TO_GLIDE, staminaRate: [[0, Infinity, -300]],
});
export const isPlainDodge = (a: Action): boolean => {
  while (a.formOf) a = a.formOf;
  return a === DEFAULT_DODGE || a === DEFAULT_AIR_DODGE || a === DEFAULT_JUMP;
};
export const dodgeFor = (isJump: boolean, after: Action): Action => {
  const member = currentMember(), input = isJump ? Input.Jump : Input.Dodge;
  const plain = isJump ? DEFAULT_JUMP : DEFAULT_DODGE;
  const valid = inputActions(member, input).length ? pickInput(member, input, after) : plain.availableOn(member, null,
    after) ? plain : null;
  return valid ?? (isJump ? NO_VALID_JUMP : NO_VALID_DODGE);
};
// Never available: no Concerto is below 0.
export const NO_VALID_DODGE = new Action("No Valid Dodge", { input: Input.Dodge, maxConcerto: -1 });
export const NO_VALID_JUMP = new Action("No Valid Jump", { input: Input.Jump, maxConcerto: -1 });
const lastPress = (): Action => {
  const last = ctx.state?.lastOwn;
  let a: Action | null = last && last.member === currentMember().name ? last.action : null;
  while (a && a.formOf) a = a.formOf;
  return a ?? (inputActions(currentMember(), Input.Intro).length ? resolvedIntro() : ANY_INTRO);
};
export const DODGE = new Action("Dodge Marker", { resolve: () => dodgeFor(false, lastPress()) });
export const JUMP = new Action("Jump Marker", { resolve: () => dodgeFor(true, lastPress()) });
export const DODGE_FORWARD = new Action("Dodge Marker Forward", {
  resolve: () => forwardOf(dodgeFor(false, lastPress())) });
CAST_MARKERS.set(DODGE, isDodge).set(JUMP, (cast) => cast === Cast.Jump).set(DODGE_FORWARD, isDodge);
export class ThenMove extends Action {
  constructor(readonly first: Action, readonly then: Action) {
    super(`${first.label}, ${then.name}`, {}, first);
    let a = first;
    while (a instanceof TimedStep) a = a.of;
    if (a instanceof EveryOther) throw new Error(
      `${first.name}: an everyOther() press takes no press after it — write ${then.name} on its own`);
    if (then instanceof ThenMove || then instanceof EveryOther || then.cast === Cast.Intro) throw new Error(
      `${first.name}: ${then.name} can't ride on another press — write it on its own after it`);
  }
  private refuse(): never {
    throw new Error(`${this.first.name}: already followed by ${this.then.name} — write any timing or everyOther() on `
      + `the press itself`);
  }
  override cutAt(): Action { return this.refuse(); }
  override everyOther(): Action { return this.refuse(); }
  override noBreak(): Action { return new ThenMove(this.first.noBreak(), this.then); }
  override noskip(): Action { return new ThenMove(this.first.noskip(), this.then); }
}
export class MoveAfter extends Action {
  constructor(readonly press: Action, readonly move: Action) {
    super(move.name, { resolve: () => (skippedNow(press) ? SKIP : move.resolveFn ? move.resolveFn() : move) });
  }
}
export function moveAfter(press: Action, move: Action): Action {
  if (leavesField(move) || move.cast === Cast.Outro) return move;
  if (move instanceof TimedStep) return move.rewrap(moveAfter(press, move.of));
  if (move instanceof ActionGroup) return new ActionGroup([moveAfter(press, move.actions[0]!),
    ...move.actions.slice(1)], move.label, move.trailing);
  return new MoveAfter(press, move);
}
export function pressBefore(a: Action): Action | null {
  if (a instanceof ActionGroup) return pressBefore(a.actions[0]!);
  if (a instanceof TimedStep) return pressBefore(a.of);
  return a instanceof MoveAfter ? a.press : null;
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
    super(of.label, {}, of);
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
  if (t === Timing.Instant && !a.resolveFn && !a.bullets.length) throw new Error(
    `${a.name}: ${t} timing on a press with no bullets — it has no commit to cut inside; leave it at last commit`);
  const why = a.resolveFn ? null : timingProblem(a, t, frame);
  if (why) throw new Error(`${a.name}: ${t} timing — ${why}`);
  return new TimedStep(a, t, frame);
}
export const SKIP = new Action("Skip");
export const WAIT = new Action("Wait", { waits: true });
export class EveryOther extends Action {
  constructor(readonly gated: Action) {
    super(gated.label, {
      resolve: () => (currentMember().everyOther % 2 ? SKIP : gated.resolveFn ? gated.resolveFn() : gated),
    }, gated);
  }
  override everyOther(): Action { throw new Error(`${this.name}: already every other`); }
  override cutAt(timing: Timing, n: number): Action { return this.gated.cutAt(timing, n).everyOther(); }
  override noBreak(): Action { return this.gated.noBreak().everyOther(); }
  override noskip(): Action { return this.gated.noskip().everyOther(); }
}
export const INTRO_ENTRY = new Action("Intro");
export const ANY_INTRO = new Action("", { cast: Cast.Intro });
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
    const dodge = a.actions[1];
    if (a.actions.length !== 2 || (dodge !== DODGE && dodge !== JUMP)) return null;
    const f = introForm(a.actions[0]!);
    return f && { ...f, apply: (e) => new ActionGroup([f.apply(e), dodge], a.label, a.trailing) };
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
export const CONTINUE = new Action("Continue", { resolve: () => currentMember().continued(ctx.state!.real) });
export function leavesField(a: Action): boolean {
  return (a instanceof ActionGroup ? a.actions[a.actions.length - 1]! : a) === SWAP;
}
