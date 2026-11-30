/** `Pool`: one roster of held Gear with stack counts, timers and per-phase hook lists, copy-on-write. */
import { PHASE_COUNT } from "../def/gear.js";
import type { Gear, GlobalHook } from "../def/gear.js";
import type { State } from "./state.js";
import type { TeamMember } from "./member.js";
import { ctx, dryLog } from "./runtime.js";


export interface PoolSnapshot { list: Gear[]; counts: number[]; hooks: number[][]; phases: number;
  fns: (() => void)[][]; globalHooks: GlobalHook[]; at: Int32Array; dead: number; expires: number[]; nextExpiry: number;
  progress: number[]; ticks: number[]; ticking: number; }
/** `Pool.own`'s bits: which roster arrays the pool may write in place. */
const OWN_LIST = 1, OWN_COUNTS = 2, OWN_HOOKS = 4, OWN_GLOBAL = 8;
/** The next free `Gear.poolIdx`. */
let nextPoolIdx = 0;
/**
 * One pool of held Gear — a member's own, the team-wide pool, or the enemy's — with the stack
 * count of each, as copy-on-write arrays.
 *
 * `list`, `counts` and the per-phase `hooks` lists are never written in place: a grant or spend
 * replaces the ones it touches with fresh copies (~20 entries). That is what lets `evaluate()`
 * "freeze" a phase's roster for free — `capture()` just keeps the references it read, and a gear
 * that revokes itself (or grants another) mid-phase swaps new arrays in under the pool without
 * moving the ground under whatever the phase still has to visit. The alternative — rebuilding one
 * merged roster out of three Maps every time any of them changed, which a buff granted-and-dropped
 * on its own action makes about once per action — was the single most expensive thing left in
 * the engine.
 */
export class Pool {
  /** Every Gear granted here, in the order it was first granted — a Map's own order, so hooks run
   *  in the same sequence they always did. A dropped Gear *stays in place*: the phase lists stop
   *  naming its position and `at` forgets it, so nothing reaches it, and its slot is reclaimed by
   *  `compact()` once the dead outnumber the live. Positions therefore never shift on a drop,
   *  which is what keeps a drop down to filtering the one or two phase lists the Gear was in. A
   *  Gear dropped and re-granted goes to the end, as it would in a Map. */
  list: Gear[] = [];
  /** The stack count of `list[i]`. */
  counts: number[] = [];
  /** For each phase (`PHASE_*`, in bit order), the positions in `list` of the live Gear that has
   *  that hook — so a phase visits the two or three it will actually call rather than probing all
   *  ~20 for a hook they mostly haven't got. */
  hooks: number[][] = Array.from({ length: PHASE_COUNT }, () => []);
  /** The phases whose `hooks` list is not empty, a bit each in the same order. */
  phases = 0;
  /** Beside each phase's positions, the hook each Gear there runs for it (`Gear.hookFns`, fixed once
   *  built) — so a phase calls them without reading every kind of Gear for its own. */
  fns: (() => void)[][] = Array.from({ length: PHASE_COUNT }, () => []);
  /** The live Gear here with an `updateGlobalFn`, in order — what `evaluate()`'s updateGlobal
   *  phase walks for the team-wide and enemy pools. */
  globalHooks: GlobalHook[] = [];
  /** Where each live Gear sits in `list`, plus one, by its `poolIdx` (0: not held here). Written in
   *  place — nothing iterates it — except while a `snapshot()` is live (`ctx.guarded`), where the
   *  first write swaps in a copy (`write()`) so `restore()` can put the original back untouched. */
  private at = new Int32Array(Math.max(256, nextPoolIdx * 2));
  private atCloned = false;
  /** `gear`'s position in `list`, -1 where it is not held here. */
  private pos(gear: Gear): number {
    const k = gear.poolIdx;
    return k >= 0 && k < this.at.length ? this.at[k]! - 1 : -1;
  }
  /** Room in `at` for `gear`'s index, handing it one first if it has none — a grown array is a new
   *  one, which a dry run journals so `undoDry()` puts the old one back. */
  private reach(gear: Gear): number {
    const k = gear.poolIdx >= 0 ? gear.poolIdx : (gear.poolIdx = nextPoolIdx++);
    if (k >= this.at.length) {
      const grown = new Int32Array(Math.max(k + 1, this.at.length * 2));
      grown.set(this.at);
      if (ctx.dryRun) dryLog.push(this, 0 as unknown as Gear, this.at as unknown as number);
      this.at = grown;
      // under a live snapshot the new array is already this pool's own
      if (ctx.guarded) this.atCloned = true;
    }
    return k;
  }
  undoGrow(prev: Int32Array): void { this.at = prev; }
  /** How many entries of `list` are dropped Gear. */
  private dead = 0;
  /** The fight frame `list[i]` runs out at (`State.frame` at its last grant plus its `duration`),
   *  0 for a Gear with no duration. Written in place like `at` — journaled under a dry run,
   *  cloned once while a snapshot is live (`writeExpiry()`). */
  private expires: number[] = [];
  private expiresCloned = false;
  /** The earliest of `expires` that may still be live, so the per-action expiry pass can skip a
   *  pool with nothing due. Only ever lowered eagerly; a scan recomputes it. */
  nextExpiry = Infinity;
  /** For a Gear with a `tick` (gear.ts): the frames `list[i]` has accrued toward its next tick,
   *  and how many it has fired since it was first granted. Both start at 0 on a fresh grant and
   *  ride through a refresh untouched — a re-grant extends the stand, it does not restart the
   *  cadence. Written like `expires` (`writeTick()`). */
  private progress: number[] = [];
  private ticks: number[] = [];
  private ticksCloned = false;

  has(gear: Gear): boolean { return this.pos(gear) >= 0; }

  /** Which roster arrays nothing else holds, so a write may go in place: `list`, `counts`, the outer
   *  `hooks`/`fns`, `globalHooks` (`OWN_*`), and per phase its own `hooks[p]`/`fns[p]` (`ownPhases`). */
  private own = 0;
  private ownPhases = 0;
  /** The roster arrays are now held elsewhere (a phase's capture, a snapshot): the next write copies. */
  share(): void {
    this.own = 0;
    this.ownPhases = 0;
  }
  /** `globalHooks` alone is held elsewhere (`runGlobals()` walking it). */
  shareGlobals(): void { this.own &= ~OWN_GLOBAL; }
  private ownCounts(): number[] {
    if (!(this.own & OWN_COUNTS)) {
      this.counts = this.counts.slice();
      this.own |= OWN_COUNTS;
    }
    return this.counts;
  }
  /** Phase `p`'s pair, made this pool's own first where it is held elsewhere. */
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

  /** Everything a dry run can move, by reference — the roster arrays are copied before a write once
   *  shared, and `at`/`expires` cloned before a ctx.guarded write ever touches them — for `restore()`. */
  snapshotInto(s: PoolSnapshot): void {
    this.share();
    s.list = this.list; s.counts = this.counts; s.hooks = this.hooks; s.phases = this.phases; s.fns =
      this.fns; s.globalHooks = this.globalHooks; s.at = this.at; s.dead = this.dead;
    s.expires = this.expires; s.nextExpiry = this.nextExpiry;
    s.progress = this.progress; s.ticks = this.ticks; s.ticking = this.ticking;
  }
  restore(s: PoolSnapshot): void {
    this.list = s.list; this.counts = s.counts; this.hooks = s.hooks; this.phases = s.phases; this.fns =
      s.fns; this.globalHooks = s.globalHooks; this.at = s.at; this.dead = s.dead;
    this.share();
    ctx.poolVersion++;
    this.expires = s.expires; this.nextExpiry = s.nextExpiry;
    this.progress = s.progress; this.ticks = s.ticks; this.ticking = s.ticking;
    this.atCloned = false; this.expiresCloned = false; this.ticksCloned = false;
  }
  /** Ahead of a write to `at` — returns the index to write, and runs before `this.at` is read for
   *  it, since it may swap the array. Under a dry run the write is journaled for `undoDry()` to reverse;
   *  otherwise, while a snapshot is live, the first write swaps in a copy so the snapshot's own
   *  map stays as it was. */
  private write(gear: Gear): number {
    const k = this.reach(gear);
    if (ctx.dryRun) dryLog.push(this.at, k as unknown as Gear, this.at[k]);
    else if (ctx.guarded && !this.atCloned) { this.at = this.at.slice(); this.atCloned = true; }
    return k;
  }
  /** The same ahead of a write to `expires[i]`. */
  private writeExpiry(i: number): void {
    if (ctx.dryRun) dryLog.push(this.expires, i as unknown as Gear, this.expires[i]);
    else if (ctx.guarded && !this.expiresCloned) { this.expires = this.expires.slice(); this.expiresCloned = true; }
  }
  /** The same ahead of a write to `progress[i]`/`ticks[i]`. */
  private writeTick(i: number): void {
    if (ctx.dryRun) {
      dryLog.push(this.progress, i as unknown as Gear, this.progress[i]);
      dryLog.push(this.ticks, i as unknown as Gear, this.ticks[i]);
    } else if (ctx.guarded && !this.ticksCloned) {
      this.progress = this.progress.slice(); this.ticks = this.ticks.slice(); this.ticksCloned = true;
    }
  }
  /** Stamp `list[i]`'s expiry off the fight clock — every grant of a timed Gear refreshes it. */
  private stamp(i: number, gear: Gear): void {
    const duration = gear.durationFn ? gear.durationFn(this.counts[i]!) : gear.duration;
    if (!duration) return;
    const at = ctx.state!.frame + duration;
    this.writeExpiry(i);
    this.expires[i] = at;
    if (at < this.nextExpiry) this.nextExpiry = at;
    if (at < ctx.state!.nextExpiry) ctx.state!.nextExpiry = at;
  }
  /** Refresh a held timed Gear's expiry without changing its count — a re-grant at full stacks. */
  touch(gear: Gear): void {
    const i = this.pos(gear);
    if (i >= 0) this.stamp(i, gear);
  }
  /** Push a held timed Gear's expiry `frames` later, its count untouched — "extends its duration". */
  extend(gear: Gear, frames: number): void {
    const i = this.pos(gear);
    if (i < 0 || !this.expires[i]) return;
    this.writeExpiry(i);
    this.expires[i] += frames;
  }
  /** Frames `gear` has left, or 0 where it is untimed or not held. */
  left(gear: Gear): number {
    const i = this.pos(gear);
    if (i < 0) return 0;
    const at = this.expires[i]!;
    return at === 0 ? 0 : at - ctx.state!.frame;
  }
  /** Every live Gear whose duration has run out by frame `now`, in order — null when none has;
   *  `onIt` false leaves one running out on `now` itself. Recomputes `nextExpiry` over what stays,
   *  so the next pass is a number compare again. */
  expired(now: number, onIt = true): Gear[] | null {
    if (onIt ? this.nextExpiry > now : this.nextExpiry >= now) return null;
    let out: Gear[] | null = null, next = Infinity;
    for (let i = 0; i < this.list.length; i++) {
      const at = this.expires[i]!;
      if (at === 0 || this.pos(this.list[i]!) !== i) continue;
      if (at < now || (onIt && at === now)) (out ??= []).push(this.list[i]!);
      else if (at < next) next = at;
    }
    this.nextExpiry = next;
    return out;
  }
  /** How many ticks `gear` has fired since it was granted, 0 where it is not held. */
  ticksOf(gear: Gear): number {
    const i = this.pos(gear);
    return i < 0 ? 0 : this.ticks[i]!;
  }
  /** Frames until `gear`'s next tick, 0 where it has no tick or is not held. */
  tickIn(gear: Gear): number {
    const i = this.pos(gear);
    if (i < 0 || !gear.tickFn) return 0;
    return gear.tickEvery!() - this.progress[i]!;
  }
  /** The indices in `list` holding a Gear with a clock, rebuilt whenever `list` is replaced. */
  private tickFor: Gear[] | null = null;
  private tickIdx: number[] = [];
  /** How many live Gear here carry a clock. */
  private ticking = 0;
  /** Does a live Gear here carry a clock — `advance()` has nothing to do without. */
  hasTicks(): boolean {
    if (!this.ticking) return false;
    if (this.tickFor !== this.list) {
      this.tickFor = this.list;
      this.tickIdx = [];
      for (let i = 0; i < this.list.length; i++) if (this.list[i]!.tickFn) this.tickIdx.push(i);
    }
    return this.tickIdx.length !== 0;
  }
  /** The fewest frames of its own clock before any Gear here ticks — Infinity where none does. Read with the
   *  "current" slot aimed as `advance()` finds it. */
  ticksIn(): number {
    if (!this.hasTicks()) return Infinity;
    const idx = this.tickIdx;
    let least = Infinity;
    for (let t = 0; t < idx.length; t++) {
      const i = idx[t]!;
      const gear = this.list[i]!;
      if (this.pos(gear) !== i) continue;
      ctx.buff = gear;
      const every = gear.tickEvery!();
      if (every <= 0) continue;
      const left = Math.ceil(every - this.progress[i]!);
      if (left < least) least = left;
    }
    return least;
  }
  /** Run the fight clock from frame `a` to `b` over every live Gear with a tick: each accrues the
   *  span, cut short at its own expiry so the tick that falls on its last frame still fires, and
   *  fires once per `every` it crosses — a press longer than the cadence fires more than once.
   *  An `every` of 0 is the clock standing still for this span. The fires are only collected
   *  (`due`, with each tick's ordinal and the frame it falls on), for the caller to run once the
   *  pass is over: one may grant into or revoke out of this very pool. */
  advance(a: number, b: number, due: { gear: Gear; n: number; at: number; }[], motionStop: number, state: State,
      holder: TeamMember | null, presser: TeamMember | undefined): void {
    if (!this.hasTicks()) return;
    const idx = this.tickIdx;
    for (let t = 0; t < idx.length; t++) {
      const i = idx[t]!;
      const gear = this.list[i]!;
      if (this.pos(gear) !== i) continue;
      const at = this.expires[i]!;
      // an off-field clock loses the press's motion-stopped frames
      const skip = motionStop && offFieldClock(gear, state, holder, presser) ? motionStop : 0;
      const span = (at === 0 || at >= b ? b : at) - a - skip;
      if (span <= 0) continue;
      ctx.buff = gear;
      let every = gear.tickEvery!();
      if (every <= 0) continue;
      this.writeTick(i);
      // the last tick fell `progress` frames before `a` (later by any motion stop the clock skips)
      let tick = a - this.progress[i]! + skip;
      let progress = this.progress[i]! + span;
      while (progress >= every) {
        progress -= every;
        tick += every;
        // one that falls inside time stop lands where the clock stands still
        due.push({ gear, n: ++this.ticks[i]!, at: Math.max(a, Math.round(tick)) });
        every = gear.tickEvery!();
        if (every <= 0) break;
      }
      this.progress[i] = progress;
    }
  }
  get(gear: Gear): number | undefined {
    const i = this.pos(gear);
    return i < 0 ? undefined : this.counts[i];
  }
  /** Every live Gear, in order — for the report's popover; the phases read `hooks` instead. */
  gears(): Gear[] { return this.list.filter((g, i) => this.pos(g) === i); }

  /** `refresh` is whether this write restarts a timed Gear's clock: a grant does, a spend does not
   *  — a buff that pays a stack off (Brant's S2 blasts) keeps the window it was granted with. */
  set(gear: Gear, n: number, refresh = true): void {
    const i = this.pos(gear);
    if (i >= 0) {
      this.ownCounts()[i] = n;
      ctx.poolVersion++;
      if (refresh) this.stamp(i, gear);
      return;
    }
    const k = this.list.length;
    const w = this.write(gear);
    this.at[w] = k + 1;
    if (!(this.own & OWN_LIST)) {
      this.list = this.list.slice();
      this.own |= OWN_LIST;
    }
    this.list.push(gear);
    this.ownCounts().push(n);
    // the clocks' index is rebuilt off `list`, which may have grown in place
    this.tickFor = null;
    ctx.poolVersion++;
    this.writeExpiry(k);
    this.expires[k] = 0;
    this.writeTick(k);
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
    const w = this.write(gear);
    this.at[w] = 0;
    if (gear.constantStatsFn) ctx.constVersion++;
    if (gear.tickFn) this.ticking--;
    if (gear.hookMask) {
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
    ctx.poolVersion++;
    if (gear.globalEntry) {
      const hooks = this.ownGlobals(), at = hooks.indexOf(gear.globalEntry);
      if (at >= 0) removeAt(hooks, at);
    }
    // rarely: the dead cost nothing but their slot, so this only bounds how far `list` outgrows
    // the ~20 live entries it describes
    if (++this.dead > 32) this.compact();
  }
  /** Squeeze the dropped entries out of `list`/`counts` and renumber everything after them. */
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
      const w = this.write(gear);
      this.at[w] = k + 1;
      list.push(gear); counts.push(this.counts[i]!); expires.push(this.expires[i]!);
      progress.push(this.progress[i]!); ticks.push(this.ticks[i]!);
      for (let mask = gear.hookMask, p = 0; mask; mask >>= 1, p++) {
        if (!(mask & 1)) continue;
        hooks[p]!.push(k);
        fns[p]!.push(gear.hookFns[p]!);
      }
      phases |= gear.hookMask;
    }
    // a fresh array, never the snapshot's: under a guard the old one is what `restore()` hands back
    this.list = list; this.counts = counts; this.hooks = hooks; this.phases = phases; this.fns = fns; this.dead = 0;
    // all fresh, but `globalHooks`, which compacting leaves as it was
    this.own = OWN_LIST | OWN_COUNTS | OWN_HOOKS | (this.own & OWN_GLOBAL);
    this.ownPhases = (1 << PHASE_COUNT) - 1;
    ctx.poolVersion++;
    this.expires = expires; this.expiresCloned = true;
    this.progress = progress; this.ticks = ticks; this.ticksCloned = true;
  }
}

/** Whether `gear`'s clock loses the press's motion stop: only a field's (`Gear.field`) — an animation
 *  playing off field — while its owner (`holder`, or the window's own owner) is not the one pressing.
 *  A buff's own clock (a regen, a drain, a status, a stack timer) never pauses. */
export function offFieldClock(gear: Gear, state: State, holder: TeamMember | null, presser: TeamMember
    | undefined): boolean {
  if (gear.tickSkipsMotionStop) return true;
  if (!gear.field) return false;
  const owner = gear.tickOwner ? state.memberOf(gear.tickOwner()) : holder;
  return !!owner && !!presser && owner !== presser;
}
/** `list` less its entry at `at`, in place — `splice` would allocate the one it drops. */
export function removeAt<T>(list: T[], at: number): void {
  for (let n = at + 1; n < list.length; n++) list[n - 1] = list[n]!;
  list.length--;
}
