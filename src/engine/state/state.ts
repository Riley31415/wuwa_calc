import type { Action } from "../def/action.js";
import type { ActionField } from "../def/field.js";
import type { Result } from "../score/result.js";
import { ctx, undoDry, noteMutation, recordApplied, MEMBERS } from "./runtime.js";
import type { Gear, Buff } from "../def/gear.js";
import type { Resonator } from "../def/resonator.js";
import type { Timed } from "./timed.js";
import { Pool } from "./pool.js";
import { Stamina } from "./stamina.js";
import type { PoolSnapshot } from "./pool.js";
import { TeamMember } from "./member.js";
import type { MemberSnapshot } from "./member.js";

export interface HeldBuff {
  name: string;
  source: string;
  left: number;
}

export const EMPTY_HELD: HeldBuff[] = [];
export const EMPTY_FORTE: [number, number, number, number, number] = [0, 0, 0, 0, 0];
export const EMPTY_FIELDS: ActionField[] = [];

export interface HitRecord { at: number; slot: string; member: string; avg: number; variantAvg: number[] | null;
  res: Result | null }

export class State {
  slots: TeamMember[];
  active = 0;
  onField = 0;
  presser = -1;
  lastOwn: Result | null = null;
  swapPaid = false;
  breakCut = false;
  dashCut: { action: Action; at: number; out: number; delay: number } | null = null;
  waitCut: { frames: number; forPress: string; at: number } | null = null;
  lastActor = -1;
  inStart = false;
  toOpener = false;
  neutral = false;
  fightEnd = Infinity;
  successor: Map<object, { slot: number; visit: object }> | null = null;
  successorMissed = false;
  successorOf(visit: object): { slot: number; visit: object } | null {
    const next = this.successor?.get(visit);
    if (next) return next;
    this.successorMissed = true;
    return null;
  }
  lastHandoff: { from: object | null; at: number } | null = null;
  playsTo = 0;
  outroDir: 1 | -1 = 1;
  real = 0;
  frame = 0;
  // Flat [start, end) pairs on the real timer, in order and merged; the last may lie ahead of it.
  private freezes: number[] = [];
  private frozen = 0;
  motionUntil = 0;
  noSwapUntil = -Infinity;
  swapTo = -1;
  motionFrom = 0;
  holdOffField(from: number, own: number, banked: number): number {
    if (this.motionUntil < from) this.motionFrom = from;
    const was = Math.max(this.motionUntil, from), end = from + own + banked;
    this.motionUntil = end;
    return end - was;
  }
  waitUntil = 0;
  setReal(real: number): void {
    this.real = real;
    this.frame = this.gameOf(real);
  }
  gameOf(real: number): number {
    let frozen = this.frozen;
    for (let i = this.freezes.length - 2; i >= 0; i -= 2) {
      const start = this.freezes[i]!, end = this.freezes[i + 1]!;
      if (end <= real) break;
      frozen -= end - Math.max(start, real);
    }
    return real - frozen;
  }
  realOf(game: number): number {
    if (game <= this.frame) return this.real;
    let real = this.real, at = this.frame;
    const list = this.freezes;
    for (let i = 0; i < list.length; i += 2) {
      const start = list[i]!, end = list[i + 1]!;
      if (end <= real) continue;
      const run = Math.max(start, real) - real;
      if (at + run >= game) break;
      at += run;
      real = end;
    }
    return real + game - at;
  }
  frozenAhead(from = this.real): number {
    return this.frozenWithin(from, Infinity);
  }
  frozenWithin(from: number, to: number): number {
    let n = 0;
    const list = this.freezes;
    for (let i = list.length - 2; i >= 0; i -= 2) {
      const start = list[i]!, end = list[i + 1]!;
      if (end <= from) break;
      n += Math.max(0, Math.min(end, to) - Math.max(start, from));
    }
    return n;
  }
  frozenFrom(from: number): number {
    const list = this.freezes;
    for (let i = list.length - 2; i >= 0; i -= 2) {
      if (list[i + 1]! <= from) break;
      if (list[i]! <= from) return list[i + 1]! - from;
    }
    return 0;
  }
  nextFreezeAfter(from: number): number {
    let next = Infinity;
    const list = this.freezes;
    for (let i = list.length - 2; i >= 0; i -= 2) {
      if (list[i + 1]! <= from) break;
      if (list[i]! > from) next = list[i]!;
    }
    return next;
  }
  freeze(from: number, own: number, banked: number): void {
    const list = this.freezes, end = from + own + banked;
    if (end <= from) return;
    this.frozen -= this.frozenWithin(from, Infinity);
    while (list.length && list[list.length - 2]! >= from) list.length -= 2;
    if (list.length && list[list.length - 1]! > from) list[list.length - 1] = from;
    if (list.length && list[list.length - 1] === from) list[list.length - 1] = end;
    else list.push(from, end);
    this.frozen += end - from;
    this.frame = this.gameOf(this.real);
    if (this.waitUntil > this.frame && this.real < this.playsTo) this.playsTo = Math.max(this.playsTo,
      this.realOf(this.waitUntil));
  }
  globalStacks = new Pool(); // use Buff here? how are maxstacks even handled?
  nextExpiry = Infinity;
  enemy = new TeamMember("");
  enemyStacks = this.enemy.stacks;
  enemyMaxIncrease = new Map<Gear, number>();
  enemyMaxSources = new Map<Gear, Map<string, number>>();
  outroQueue: Buff[] = [];
  qteQueue: Buff[] = [];
  qteTeamQueue: Buff[] = [];
  timed: Timed[] = [];
  hits: HitRecord[] = [];
  introQueue: { action: Action; slot: number; by: HeldBuff | null; event: boolean }[] = [];
  behindNext: { action: Action; slot: number; by: HeldBuff | null; at: number; stamp: number }[] = [];
  drainUntil = Infinity;
  offtune = 0;
  stamina = new Stamina();
  sourceOf = new Map<Gear, string>();

  grantedBy = new Map<Gear, Gear>();

  grantedOn = new Map<Gear, string>();

  snapshots: [FightSnapshot, FightSnapshot] | null = null;

  constructor(names: string[]) {
    this.slots = names.map((n, i) => { const m = new TeamMember(n); m.index = i; return m; });
    this.enemy.index = names.length;
    if (names.length >= MEMBERS) throw new Error("state.ts: more members than the grant records index");
  }
  sourceIndexOf(gear: Gear): number {
    const name = this.sourceOf.get(gear);
    if (name === undefined) return -1;
    if (name === this.enemy.name) return this.enemy.index;
    for (let i = 0; i < this.slots.length; i++) if (this.slots[i]!.name === name) return i;
    return -1;
  }
  get slot(): TeamMember { return this.slots[this.active]!; }
  memberOf(resonator: Resonator): TeamMember {
    for (const member of this.slots) if (member.resonator === resonator) return member;
    throw new Error(`${resonator.name} is not on this team`);
  }

  stacksOfGlobal(gear: Gear): number { return this.globalStacks.get(gear) ?? 0; }
  addStackGlobal(gear: Gear, n = 1): number {
    noteMutation(gear.engineId, n);
    const next = Math.min(gear.maxStacks, this.stacksOfGlobal(gear) + n);
    if (!ctx.dryRun) recordApplied(gear, n);
    if (this.globalStacks.get(gear) === next) { this.globalStacks.touch(gear); return next; }
    this.globalStacks.set(gear, next);
    return next;
  }
  removeStackGlobal(gear: Gear, n = 1): number {
    noteMutation(gear.engineId, -n);
    const next = Math.max(0, this.stacksOfGlobal(gear) - n);
    if (next === 0) {
      if (!this.globalStacks.has(gear)) return 0;
      this.globalStacks.delete(gear);
      for (const d of gear.lostWithThis) this.revokeGlobal(d);
      return 0;
    }
    if (this.globalStacks.get(gear) === next) return next;
    this.globalStacks.set(gear, next, false);
    return next;
  }
  revokeGlobal(gear: Gear): void {
    noteMutation(gear.engineId, -1e6);
    if (!this.globalStacks.has(gear)) return;
    this.globalStacks.delete(gear);
    for (const d of gear.lostWithThis) this.revokeGlobal(d);
  }

  stacksOfEnemy(gear: Gear): number { return this.enemyStacks.get(gear) ?? 0; }
  enemyMax(gear: Gear): number { return gear.maxStacks + (this.enemyMaxIncrease.get(gear) ?? 0); }
  increaseMaxEnemy(gear: Gear, n: number, source: string): void {
    noteMutation(gear.engineId, 2e6 + n);
    if (ctx.dryRun) return;
    let sources = this.enemyMaxSources.get(gear);
    if (!sources) this.enemyMaxSources.set(gear, (sources = new Map()));
    if (sources.has(source)) return;
    sources.set(source, n);
    this.enemyMaxIncrease.set(gear, (this.enemyMaxIncrease.get(gear) ?? 0) + n);
  }
  dropMaxEnemy(gear: Gear, source: string): void {
    const n = this.enemyMaxSources.get(gear)?.get(source);
    if (n === undefined) return;
    noteMutation(gear.engineId, 2e6 - n);
    if (ctx.dryRun) return;
    this.enemyMaxSources.get(gear)!.delete(source);
    this.enemyMaxIncrease.set(gear, this.enemyMaxIncrease.get(gear)! - n);
    const over = this.stacksOfEnemy(gear) - this.enemyMax(gear);
    if (over > 0) this.removeStackEnemy(gear, over);
  }
  addStackEnemy(gear: Gear, n = 1): number {
    noteMutation(gear.engineId, n);
    const next = Math.min(this.enemyMax(gear), this.stacksOfEnemy(gear) + n);
    if (!ctx.dryRun) recordApplied(gear, n);
    if (this.enemyStacks.get(gear) === next) { this.enemyStacks.touch(gear); return next; }
    this.enemyStacks.set(gear, next);
    return next;
  }
  removeStackEnemy(gear: Gear, n = 1): number {
    noteMutation(gear.engineId, -n);
    const next = Math.max(0, this.stacksOfEnemy(gear) - n);
    if (next === 0) {
      if (!this.enemyStacks.has(gear)) return 0;
      this.enemyStacks.delete(gear);
      for (const d of gear.lostWithThis) this.revokeEnemy(d);
      return 0;
    }
    if (this.enemyStacks.get(gear) === next) return next;
    this.enemyStacks.set(gear, next, false);
    return next;
  }
  revokeEnemy(gear: Gear): void {
    noteMutation(gear.engineId, -1e6);
    if (!this.enemyStacks.has(gear)) return;
    this.enemyStacks.delete(gear);
    for (const d of gear.lostWithThis) this.revokeEnemy(d);
  }

  ticksIn(): number {
    const slot = ctx.slot, buff = ctx.buff;
    let least = Infinity;
    for (const s of this.slots) {
      ctx.slot = s;
      least = Math.min(least, s.stacks.ticksIn());
    }
    ctx.slot = this.slot;
    least = Math.min(least, this.globalStacks.ticksIn(), this.enemyStacks.ticksIn());
    ctx.slot = slot;
    ctx.buff = buff;
    return least;
  }
  expireBuffs(now = this.frame): void {
    if (this.nextExpiry > now) return;
    for (const s of this.slots) {
      const gone = s.stacks.expired(now);
      if (gone) for (const g of gone) s.revoke(g);
    }
    let gone = this.globalStacks.expired(now);
    if (gone) for (const g of gone) this.revokeGlobal(g);
    gone = this.enemyStacks.expired(now);
    if (gone) for (const g of gone) this.revokeEnemy(g);
    this.nextExpiry = this.earliestExpiry();
  }
  earliestExpiry(): number {
    let next = Math.min(this.globalStacks.nextExpiry, this.enemyStacks.nextExpiry);
    for (const s of this.slots) next = Math.min(next, s.stacks.nextExpiry);
    return next;
  }

  runTicks(a: number, b: number, motionStop: number, realA: number): void {
    this.expireBuffs(a);
    const acting = this.slot, frame = this.frame;
    const presser = this.slots[this.presser];
    for (const s of this.slots) this.collectTicks(s.stacks, s, s, a, b, motionStop, presser, TICKS_DUE);
    this.collectTicks(this.globalStacks, acting, null, a, b, motionStop, presser, TICKS_DUE);
    this.collectTicks(this.enemyStacks, acting, null, a, b, motionStop, presser, TICKS_DUE);
    if (TICKS_DUE.length) {
      // In time order, each tick finding gone what ran out before its frame; `at - 1` because a tick
      // due on its buff's own last frame still fires.
      if (TICKS_DUE.length > 1) TICKS_DUE.sort(byTickFrame);
      try {
        for (let i = 0; i < TICKS_DUE.length; i++) {
          const { gear, n, at, slot } = TICKS_DUE[i]!;
          this.expireBuffs(at - 1);
          ctx.slot = slot;
          ctx.buff = gear;
          ctx.stacks = -1;
          ctx.tickAt = realA + at - a;
          this.frame = at;
          gear.tickFn!(n);
        }
      } finally {
        this.frame = frame;
        TICKS_DUE.length = 0;
      }
    }
    ctx.tickAt = null;
    ctx.slot = acting;
    ctx.buff = null;
  }
  private collectTicks(pool: Pool, slot: TeamMember, holder: TeamMember | null, a: number, b: number,
      motionStop: number, presser: TeamMember | undefined, due: { gear: Gear; n: number; at: number;
      slot: TeamMember }[]): void {
    if (!pool.hasTicks()) return;
    const from = due.length;
    ctx.slot = slot;
    pool.advance(a, b, due, motionStop, this, holder, presser);
    for (let i = from; i < due.length; i++) due[i]!.slot = slot;
  }
}

const TICKS_DUE: { gear: Gear; n: number; at: number; slot: TeamMember }[] = [];
const byTickFrame = (x: { at: number }, y: { at: number }): number => x.at - y.at;

// The enemy's 20% RES is not here: it is gear on the Tune Break enemy, so the trace can list it.
const ENEMY_RES = 0, ENEMY_DEF_LEVEL = 100;
export const enemyDef = () => 792 + 8 * ENEMY_DEF_LEVEL;
export const enemyRes = () => ENEMY_RES;

export class FightSnapshot {
  members: MemberSnapshot[];
  global: PoolSnapshot;
  enemy: PoolSnapshot;
  offtune = 0;
  constructor(state: State) {
    const pool = (): PoolSnapshot => ({ list: [], counts: [], hooks: [], phases: 0, fns: [], globalHooks: [],
      at: new Int32Array(0), dead: 0, expires: [], nextExpiry: Infinity, progress: [], ticks: [], ticking: 0 });
    const member = (): MemberSnapshot => ({ pool: pool(), castHooks: new Set(), hitHooks: new Set(),
      forte: [0, 0, 0, 0, 0], concerto: 0 });
    this.members = state.slots.map(member);
    this.global = pool(); this.enemy = pool();
  }
  take(state: State): void {
    const slots = state.slots;
    for (let i = 0; i < slots.length; i++) slots[i]!.snapshotInto(this.members[i]!);
    state.globalStacks.snapshotInto(this.global); state.enemyStacks.snapshotInto(this.enemy);
    this.offtune = state.offtune;
  }
  restore(state: State): void {
    undoDry();
    const slots = state.slots;
    for (let i = 0; i < slots.length; i++) slots[i]!.restore(this.members[i]!);
    state.globalStacks.restore(this.global); state.enemyStacks.restore(this.enemy);
    state.nextExpiry = state.earliestExpiry();
    state.offtune = this.offtune;
  }
}
