import type { Gear, GlobalHook } from "../def/gear.js";
import type { Resonator, Mainslot } from "../def/resonator.js";
import { Pool } from "./pool.js";
import type { PoolSnapshot } from "./pool.js";
import type { Cooldown, Action } from "../def/action.js";
import type { Result } from "../score/result.js";
import { statRow } from "./row.js";
import type { StatRow, StatEntry } from "./row.js";
import { noteMutation, ctx, recordApplied, dryLog } from "./runtime.js";
import type { GainAdd } from "./runtime.js";
import { DESPAWN_TIME } from "../def/stats.js";
import type { Position, StatKey } from "../def/stats.js";
import type { Delays } from "../def/actiondef.js";

export type PieceSwap = readonly [from: Gear, to: Gear];
export interface VariantBases {
  bases: StatRow[]; diffs: number[][];
  union: number[]; addMv: boolean[];
}
export interface VariantAt extends VariantBases {
  memo: VariantMemo | null;
  memo2: VariantMemo | null;
}
export interface VariantMemo {
  scaling: number | null; eff: StatRow; pre: StatRow; index: number[]; value: number[]; length: number;
    factors: Float64Array; dealt: boolean[];
  mv: number; out: number[] | null;
  base: StatRow | null; zeroPre: boolean;
  unsafe: number[];
  primary: number;
}
export interface MemberSnapshot { pool: PoolSnapshot; castHooks: Set<GlobalHook>; hitHooks: Set<GlobalHook>;
  forte: number[]; concerto: number; }
export class TeamMember {
  name: string;
  delays: Delays | null = null;
  intros: readonly Action[] = [];
  index = 0;
  resonator: Resonator | null = null;
  mainslot: Mainslot | null = null;
  background: GainAdd[] = [];
  forte: [number, number, number] = [0, 0, 0];
  energy = 0;
  concerto = 0;
  cooldowns = new Map<Cooldown, { charges: number; next: number; }>();
  visitChain: object | null = null;
  lastPress: Action | null = null;
  chainKept: Action | null = null;
  position: Position | null = null;
  playing: Result | null = null;
  endsAt = -Infinity;
  fades = false;
  handoffAt = -1;
  transformUntil = -Infinity;
  swapReadyAt = -Infinity;
  // `erA`: gains the constant ER scales, at 100%; `erB`: the rest. `erWindows` is flat, four
  // numbers a closed window: its erA and erB, then the same split of the step that closed it.
  erA = 0;
  erB = 0;
  erWindows: number[] = [];
  erHit = 0;
  erFlat = 0;
  erGot: number[] = [];
  erParts: { hit: number; flat: number; got: number[]; spend: number; }[] = [];
  constEr = 0;
  shownEr = -1;
  shownEnergy = 0;
  erWorst = 0;
  erWants: number[] = [];
  erGuard = false;

  everyOther = 0;
  stacks = new Pool();
  castHooks = new Set<GlobalHook>();
  hitHooks = new Set<GlobalHook>();
  equipped = new Set<Gear>();
  entries: StatEntry[] = [];
  totals = new Map<StatKey, number>();
  effective: StatRow = statRow();
  constBase = new Map<number, StatRow>();
  constBaseVersion = -1;
  lastBaseTag = -1;
  lastBase: StatRow | null = null;
  lastAtTag = -1;
  lastAt: VariantAt | null = null;
  variants: PieceSwap[][] = [];
  variantRolls: number[] = [];
  variantAt = new Map<number, VariantAt>();
  variantKey: string | null = null;
  variantRoster: object | null = null;
  variantTable: Map<number, VariantAt> | null = null;
  variantUnsafe: boolean[] = [];
  pre: StatRow = statRow();
  post2: StatRow = statRow();
  post4: StatRow = statRow();
  variantEff: StatRow[] = [];
  variantDry: boolean[] = [];

  constructor(name: string) { this.name = name; }

  stacksOf(gear: Gear): number { return this.stacks.get(gear) ?? 0; }
  isHeld(gear: Gear): boolean { return this.stacks.has(gear); }

  addStack(gear: Gear, n = 1): number {
    noteMutation(gear.engineId, n);
    if (!ctx.dryRun) recordApplied(gear, n);
    const next = Math.min(gear.maxStacks, this.stacksOf(gear) + n);
    if (this.stacks.get(gear) === next) { this.stacks.touch(gear); return next; }
    this.stacks.set(gear, next);
    if (gear.globalEntry) this.addHook(gear.globalEntry);
    return next;
  }
  removeStack(gear: Gear, n = 1): number {
    noteMutation(gear.engineId, -n);
    const next = Math.max(0, this.stacksOf(gear) - n);
    if (next === 0) {
      if (!this.stacks.has(gear)) return 0;
      this.stacks.delete(gear);
      for (const d of gear.lostWithThis) this.revoke(d);
      this.dropHook(gear);
      return 0;
    }
    if (this.stacks.get(gear) === next) return next;
    this.stacks.set(gear, next, false);
    return next;
  }
  setStacks(gear: Gear, n: number): number {
    noteMutation(gear.engineId, 1e6 + n);
    if (!ctx.dryRun) recordApplied(gear, n - this.stacksOf(gear));
    const next = Math.max(0, Math.min(gear.maxStacks, n));
    if (next === 0) {
      if (!this.stacks.has(gear)) return 0;
      this.stacks.delete(gear);
      for (const d of gear.lostWithThis) this.revoke(d);
      this.dropHook(gear);
      return 0;
    }
    if (this.stacks.get(gear) === next) { this.stacks.touch(gear); return next; }
    this.stacks.set(gear, next);
    if (gear.globalEntry) this.addHook(gear.globalEntry);
    return next;
  }
  revoke(gear: Gear): void {
    noteMutation(gear.engineId, -1e6);
    if (!this.stacks.has(gear)) return;
    this.stacks.delete(gear);
    for (const d of gear.lostWithThis) this.revoke(d);
    this.dropHook(gear);
  }
  private addHook(entry: GlobalHook): void {
    this.writeHooks(entry);
    if (entry.cast) this.castHooks.add(entry);
    if (entry.hit) this.hitHooks.add(entry);
  }
  private dropHook(gear: Gear): void {
    const entry = gear.globalEntry;
    if (!entry) return;
    this.writeHooks(entry);
    this.castHooks.delete(entry);
    this.hitHooks.delete(entry);
  }

  private hooksCloned = false;
  private writeHooks(entry: GlobalHook): void {
    if (ctx.dryRun) {
      const was = entry as unknown as Gear;
      dryLog.push(this.castHooks as unknown as Set<Gear>, was, this.castHooks.has(entry));
      dryLog.push(this.hitHooks as unknown as Set<Gear>, was, this.hitHooks.has(entry));
    } else if (ctx.guarded && !this.hooksCloned) {
      this.castHooks = new Set(this.castHooks);
      this.hitHooks = new Set(this.hitHooks);
      this.hooksCloned = true;
    }
  }
  cooldownAt(cd: Cooldown, now: number): { charges: number; next: number; } {
    const max = cd.charges();
    let s = this.cooldowns.get(cd);
    if (!s) {
      s = { charges: max, next: Infinity };
      this.cooldowns.set(cd, s);
    }
    if (s.charges < max && s.next === Infinity) s.next = now + cd.frames();
    while (s.charges < max && s.next <= now) {
      s.charges++;
      s.next = s.charges < max ? s.next + cd.frames() : Infinity;
    }
    if (s.charges > max) s.charges = max;
    return s;
  }
  swappedInto(real: number): void {
    if (real < this.swapReadyAt) throw new Error(`${this.name}: swapped back into at frame ${Math.round(real)}, `
        + `${Math.round(this.swapReadyAt - real)}f inside their 60f swap cooldown`);
    this.arrive(real);
  }
  standsAt(real: number): boolean { return real < this.endsAt + (this.fades ? DESPAWN_TIME : 0); }
  canContinue(real: number): boolean { return real < this.endsAt && !this.playing?.action.endsOnReturn; }
  continued(real: number): Action {
    const press = this.playing?.action;
    if (!press || real >= this.endsAt) throw new Error(`${this.name}: CONTINUE at frame ${Math.round(real)} with `
      + `${press ? `their ${press.name} played out by ${Math.round(this.endsAt)}` : "no press of theirs playing"}`);
    if (press.endsOnReturn) throw new Error(`${this.name}: CONTINUE into their ${press.name}, which ends as they come `
      + `back — open the SWAPIN chain on the press that follows it`);
    return press.continuedFrom(press.fieldFrames - (this.endsAt - real));
  }
  arrive(real: number): void {
    if (real < this.transformUntil)
      throw new Error(`${this.name}: swapped or intro'd into at frame ${Math.round(real)}, `
        + `while their transform holds the field until ${Math.round(this.transformUntil)}`);
  }
  spendCooldown(cd: Cooldown, now: number, frames = cd.frames()): void {
    const s = this.cooldownAt(cd, now);
    if (s.next === Infinity) s.next = now + frames;
    if (s.charges > 0) s.charges--;
  }

  snapshotInto(s: MemberSnapshot): void {
    this.stacks.snapshotInto(s.pool);
    s.castHooks = this.castHooks;
    s.hitHooks = this.hitHooks;
    for (let i = 0; i < 3; i++) s.forte[i] = this.forte[i]!;
    s.concerto = this.concerto;
  }
  restore(s: MemberSnapshot): void {
    this.stacks.restore(s.pool);
    this.castHooks = s.castHooks;
    this.hitHooks = s.hitHooks;
    this.hooksCloned = false;
    for (let i = 0; i < 3; i++) this.forte[i] = s.forte[i]!;
    this.concerto = s.concerto;
  }
}
