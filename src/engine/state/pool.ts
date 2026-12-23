import { PHASE_COUNT } from "../def/gear.js";
import type { Gear, GlobalHook } from "../def/gear.js";
import type { State } from "./state.js";
import type { TeamMember } from "./member.js";
import { ctx } from "./runtime.js";

const OWN_LIST = 1, OWN_COUNTS = 2, OWN_HOOKS = 4, OWN_GLOBAL = 8;
let nextPoolIdx = 0;

const changedInHit: Pool[] = [];
export function openHit(): void {
  for (const pool of changedInHit) pool.beforeHit = null;
  changedInHit.length = 0;
  ctx.inHit = true;
}
export function readBeforeHit(): void {
  ctx.inHit = false;
  for (const pool of changedInHit) pool.swapBeforeHit();
}
export function closeHit(): void {
  for (const pool of changedInHit) pool.closeHit();
  changedInHit.length = 0;
}

// Copy-on-write: a phase walks the arrays it captured while its hooks grant and revoke, so a
// write to an array held elsewhere (`share()`) goes to a fresh copy.
export class Pool {
  // A dropped Gear stays in place until `compact()`, so positions never shift on a drop: `at` and
  // `hooks` just stop naming it.
  list: Gear[] = [];
  counts: number[] = [];
  hooks: number[][] = Array.from({ length: PHASE_COUNT }, () => []);
  phases = 0;
  fns: (() => void)[][] = Array.from({ length: PHASE_COUNT }, () => []);
  globalHooks: GlobalHook[] = [];
  // Position in `list` plus one, by `poolIdx`; 0 where not held.
  private at = new Int32Array(Math.max(256, nextPoolIdx * 2));
  private pos(gear: Gear): number {
    const k = gear.poolIdx;
    return k >= 0 && k < this.at.length ? this.at[k]! - 1 : -1;
  }
  private reach(gear: Gear): number {
    const k = gear.poolIdx >= 0 ? gear.poolIdx : (gear.poolIdx = nextPoolIdx++);
    if (k >= this.at.length) {
      const grown = new Int32Array(Math.max(k + 1, this.at.length * 2));
      grown.set(this.at);
      this.at = grown;
    }
    return k;
  }
  private dead = 0;
  private expires: number[] = [];
  nextExpiry = Infinity;
  private progress: number[] = [];
  private ticks: number[] = [];

  has(gear: Gear): boolean { return this.pos(gear) >= 0; }

  private own = 0;
  private ownPhases = 0;
  share(): void {
    this.own = 0;
    this.ownPhases = 0;
  }
  shareGlobals(): void { this.own &= ~OWN_GLOBAL; }
  private ownCounts(): number[] {
    if (!(this.own & OWN_COUNTS)) {
      this.counts = this.counts.slice();
      this.own |= OWN_COUNTS;
    }
    return this.counts;
  }
  private ownPhase(p: number): void {
    if (!(this.own & OWN_HOOKS)) {
      this.hooks = this.hooks.slice();
      this.fns = this.fns.slice();
      this.own |= OWN_HOOKS;
    }
    if (this.ownPhases & (1 << p)) return;
    this.hooks[p] = this.hooks[p]!.slice();
    this.fns[p] = this.fns[p]!.slice();
    this.ownPhases |= 1 << p;
  }
  private ownGlobals(): GlobalHook[] {
    if (!(this.own & OWN_GLOBAL)) {
      this.globalHooks = this.globalHooks.slice();
      this.own |= OWN_GLOBAL;
    }
    return this.globalHooks;
  }

  private stamp(i: number, gear: Gear): void {
    const duration = gear.durationFn ? gear.durationFn(this.counts[i]!) : gear.duration;
    if (!duration) return;
    const at = ctx.state!.frame + duration;
    this.expires[i] = at;
    if (at < this.nextExpiry) this.nextExpiry = at;
    if (at < ctx.state!.nextExpiry) ctx.state!.nextExpiry = at;
  }
  touch(gear: Gear): void {
    const i = this.pos(gear);
    if (i >= 0) this.stamp(i, gear);
  }
  extend(gear: Gear, frames: number): void {
    const i = this.pos(gear);
    if (i < 0 || !this.expires[i]) return;
    this.expires[i] += frames;
  }
  left(gear: Gear): number {
    const i = this.pos(gear);
    if (i < 0) return 0;
    const at = this.expires[i]!;
    return at === 0 ? 0 : at - ctx.state!.frame;
  }
  expired(now: number): Gear[] | null {
    if (this.nextExpiry > now) return null;
    let out: Gear[] | null = null, next = Infinity;
    for (let i = 0; i < this.list.length; i++) {
      const at = this.expires[i]!;
      if (at === 0 || this.pos(this.list[i]!) !== i) continue;
      if (at <= now) (out ??= []).push(this.list[i]!);
      else if (at < next) next = at;
    }
    this.nextExpiry = next;
    return out;
  }
  ticksOf(gear: Gear): number {
    const i = this.pos(gear);
    return i < 0 ? 0 : this.ticks[i]!;
  }
  tickIn(gear: Gear): number {
    const i = this.pos(gear);
    if (i < 0 || !gear.tickFn) return 0;
    return this.tickSpan(i, gear) - this.progress[i]!;
  }
  private tickSpan(i: number, gear: Gear): number {
    return gear.tickFirst !== undefined && this.ticks[i] === 0 ? gear.tickFirst : gear.tickEvery!();
  }
  private tickFor: Gear[] | null = null;
  private tickIdx: number[] = [];
  private ticking = 0;
  hasTicks(): boolean {
    if (!this.ticking) return false;
    if (this.tickFor !== this.list) {
      this.tickFor = this.list;
      this.tickIdx = [];
      for (let i = 0; i < this.list.length; i++) if (this.list[i]!.tickFn) this.tickIdx.push(i);
    }
    return this.tickIdx.length !== 0;
  }
  ticksIn(): number {
    if (!this.hasTicks()) return Infinity;
    const idx = this.tickIdx;
    let least = Infinity;
    for (let t = 0; t < idx.length; t++) {
      const i = idx[t]!;
      const gear = this.list[i]!;
      if (this.pos(gear) !== i) continue;
      ctx.buff = gear;
      const every = this.tickSpan(i, gear);
      if (every <= 0) continue;
      const left = Math.ceil(every - this.progress[i]!);
      if (left < least) least = left;
    }
    return least;
  }
  // Fires are only collected in `due`: running one may grant into or revoke from this very pool.
  advance(a: number, b: number, due: { gear: Gear; n: number; at: number; }[], motionStop: number, state: State,
      holder: TeamMember | null, presser: TeamMember | undefined): void {
    if (!this.hasTicks()) return;
    const idx = this.tickIdx;
    for (let t = 0; t < idx.length; t++) {
      const i = idx[t]!;
      const gear = this.list[i]!;
      if (this.pos(gear) !== i) continue;
      const at = this.expires[i]!;
      const skip = motionStop && offFieldClock(gear, state, holder, presser) ? motionStop : 0;
      const span = (at === 0 || at >= b ? b : at) - a - skip;
      if (span <= 0) continue;
      ctx.buff = gear;
      let every = this.tickSpan(i, gear);
      if (every <= 0) continue;
      let tick = a - this.progress[i]! + skip;
      let progress = this.progress[i]! + span;
      while (progress >= every) {
        progress -= every;
        tick += every;
        due.push({ gear, n: ++this.ticks[i]!, at: Math.max(a, Math.round(tick)) });
        every = gear.tickEvery!();
        if (every <= 0) break;
      }
      this.progress[i] = progress;
    }
  }
  beforeHit: { list: Gear[]; counts: number[]; hooks: number[][]; fns: (() => void)[][]; phases: number;
    changed: { gear: Gear; at: number }[] } | null = null;
  private noteChange(gear: Gear): void {
    if (!this.beforeHit) {
      const { list, counts, hooks, fns, phases } = this;
      this.beforeHit = { list, counts, hooks, fns, phases, changed: [] };
      this.share();
      changedInHit.push(this);
    }
    for (const c of this.beforeHit.changed) if (c.gear === gear) return;
    this.beforeHit.changed.push({ gear, at: this.pos(gear) + 1 });
  }
  swapBeforeHit(): void {
    const other = this.beforeHit!;
    const { list, counts, hooks, fns, phases } = this;
    this.list = other.list; this.counts = other.counts; this.hooks = other.hooks; this.fns = other.fns;
    this.phases = other.phases;
    other.list = list; other.counts = counts; other.hooks = hooks; other.fns = fns; other.phases = phases;
    this.share();
    ctx.poolVersion++;
    for (const c of other.changed) {
      const k = c.gear.poolIdx, at = this.at[k]!;
      if (c.gear.constantStatsFn && (at === 0) !== (c.at === 0)) ctx.constVersion++;
      this.at[k] = c.at;
      c.at = at;
    }
  }
  closeHit(): void {
    this.swapBeforeHit();
    this.beforeHit = null;
    if (this.dead > 32) this.compact();
  }
  get(gear: Gear): number | undefined {
    const i = this.pos(gear);
    return i < 0 ? undefined : this.counts[i];
  }
  gears(): Gear[] { return this.list.filter((g, i) => this.pos(g) === i); }

  set(gear: Gear, n: number, refresh = true): void {
    if (ctx.inHit) this.noteChange(gear);
    const i = this.pos(gear);
    if (i >= 0) {
      this.ownCounts()[i] = n;
      ctx.poolVersion++;
      if (refresh) this.stamp(i, gear);
      return;
    }
    const k = this.list.length;
    const w = this.reach(gear);
    this.at[w] = k + 1;
    if (!(this.own & OWN_LIST)) {
      this.list = this.list.slice();
      this.own |= OWN_LIST;
    }
    this.list.push(gear);
    this.ownCounts().push(n);
    // `list` may have grown in place, which the identity check in `hasTicks()` can't see.
    this.tickFor = null;
    ctx.poolVersion++;
    this.expires[k] = 0;
    this.progress[k] = 0; this.ticks[k] = 0;
    this.stamp(k, gear);
    if (gear.hookMask) {
      for (let mask = gear.hookMask, p = 0; mask; mask >>= 1, p++) {
        if (!(mask & 1)) continue;
        this.ownPhase(p);
        this.hooks[p]!.push(k);
        this.fns[p]!.push(gear.hookFns[p]!);
      }
      this.phases |= gear.hookMask;
    }
    if (gear.globalEntry) this.ownGlobals().push(gear.globalEntry);
    if (gear.constantStatsFn) ctx.constVersion++;
    if (gear.tickFn) this.ticking++;
  }
  delete(gear: Gear): void {
    const i = this.pos(gear);
    if (i < 0) return;
    if (ctx.inHit) this.noteChange(gear);
    this.at[gear.poolIdx] = 0;
    if (gear.constantStatsFn) ctx.constVersion++;
    if (gear.tickFn) this.ticking--;
    this.unhook(gear, i);
    ctx.poolVersion++;
    if (gear.globalEntry) {
      const hooks = this.ownGlobals(), at = hooks.indexOf(gear.globalEntry);
      if (at >= 0) removeAt(hooks, at);
    }
    if (++this.dead > 32 && !ctx.inHit) this.compact();
  }
  private unhook(gear: Gear, i: number): void {
    for (let mask = gear.hookMask, p = 0; mask; mask >>= 1, p++) {
      if (!(mask & 1)) continue;
      this.ownPhase(p);
      const hooks = this.hooks[p]!, at = hooks.indexOf(i);
      if (at >= 0) {
        removeAt(hooks, at);
        removeAt(this.fns[p]!, at);
      }
      if (!hooks.length) this.phases &= ~(1 << p);
    }
  }
  private compact(): void {
    const list: Gear[] = [], counts: number[] = [], expires: number[] = [], progress: number[] = [],
      ticks: number[] = [];
    const hooks: number[][] = Array.from({ length: PHASE_COUNT }, () => []);
    const fns: (() => void)[][] = Array.from({ length: PHASE_COUNT }, () => []);
    let phases = 0;
    for (let i = 0; i < this.list.length; i++) {
      const gear = this.list[i]!;
      if (this.pos(gear) !== i) continue;
      const k = list.length;
      this.at[gear.poolIdx] = k + 1;
      list.push(gear); counts.push(this.counts[i]!); expires.push(this.expires[i]!);
      progress.push(this.progress[i]!); ticks.push(this.ticks[i]!);
      for (let mask = gear.hookMask, p = 0; mask; mask >>= 1, p++) {
        if (!(mask & 1)) continue;
        hooks[p]!.push(k);
        fns[p]!.push(gear.hookFns[p]!);
      }
      phases |= gear.hookMask;
    }
    this.list = list; this.counts = counts; this.hooks = hooks; this.phases = phases; this.fns = fns; this.dead = 0;
    this.own = OWN_LIST | OWN_COUNTS | OWN_HOOKS | (this.own & OWN_GLOBAL);
    this.ownPhases = (1 << PHASE_COUNT) - 1;
    ctx.poolVersion++;
    this.expires = expires;
    this.progress = progress; this.ticks = ticks;
  }
}

export function offFieldClock(gear: Gear, state: State, holder: TeamMember | null, presser: TeamMember
    | undefined): boolean {
  if (gear.tickSkipsMotionStop) return true;
  if (!gear.field) return false;
  const owner = gear.tickOwner ? state.memberOf(gear.tickOwner()) : holder;
  return !!owner && !!presser && owner !== presser;
}
// In place: `splice` would allocate the entry it drops.
export function removeAt<T>(list: T[], at: number): void {
  for (let n = at + 1; n < list.length; n++) list[n - 1] = list[n]!;
  list.length--;
}
