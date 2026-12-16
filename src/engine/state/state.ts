/** `State`: the team's fight — its members, the team and enemy pools, both timers and the clock's queue. */
import type { Action } from "../def/action.js";
import type { ActionField } from "../def/field.js";
import type { Result } from "../score/result.js";
import { ctx, undoDry, noteMutation, recordApplied, MEMBERS } from "./runtime.js";
import type { Gear, Buff } from "../def/gear.js";
import type { Resonator } from "../def/resonator.js";
import type { Timed } from "./timed.js";
import { Pool } from "./pool.js";
import type { PoolSnapshot } from "./pool.js";
import { TeamMember } from "./member.js";
import type { MemberSnapshot } from "./member.js";

/** One buff held on a member, as the report's own resonator popover shows it: its name (with a
 *  stack count where it stacks) and whose kit put it there (see `State.sourceOf`). */
export interface HeldBuff {
  name: string;
  source: string;
  /** Frames this buff has left as the action resolved — 0 where it has no duration. The popover
   *  prints it as a dimmed "(Xs)" after the name. */
  left: number;
}

/** Shared stand-ins for the report-only fields of an untraced snapshot (see `ctx.tracing`) — one
 *  shared value each rather than a fresh allocation per action. Nothing on the untraced path reads
 *  either: the held-buff rosters and the forte gauges are both detail-page-only (display.ts). */
export const EMPTY_HELD: HeldBuff[] = [];
export const EMPTY_FORTE: [number, number, number, number, number] = [0, 0, 0, 0, 0];
export const EMPTY_FIELDS: ActionField[] = [];

/** One evaluation's damage, where it landed: `slot` is the report bucket (a Tune Break's is the
 *  enemy's), `variantAvg` the acting member's main-stat variants' (see `Result`).
 *  `res`: the press row that dealt it (a hit's own, the row it lands into), until its rotation is
 *  known — teamrun.ts drops it once binned. */
export interface HitRecord { at: number; slot: string; member: string; avg: number; variantAvg: number[] | null;
  res: Result | null }

/** A team: several Slots, one active at a time, plus team-wide (global) Gear held once rather
 *  than per-slot — the "ticks for whoever's acting" mechanism the old engine's GlobalBuff was. */
export class State {
  slots: TeamMember[];
  active = 0;
  /** The one resonator on field — the engine's, not any action's: whoever makes a press off the
   *  rotation list takes it, and an Outro hands it on as it is cast; SWAP leaves it to nobody until
   *  the next press. What `isActive()` reads, whoever is acting. */
  onField = 0;
  /** Who made the last press off the rotation list — the next resonator's first press pays the swap
   *  where nothing before it has (`run()`). */
  presser = -1;
  /** The last press the on-field member made of their own — what an Outro's swap delay is charged
   *  to, the Outro itself never carrying it — and whether that delay is already on the clock (a
   *  watched swap's own, or the one charged ahead of the Outro). */
  lastOwn: Result | null = null;
  swapPaid = false;
  /** The watch cut `lastOwn` for the enemy's break (`applyCut()`): it plays as the rotation's next step comes up. */
  breakCut = false;
  /** The watch cut `lastOwn` for a free dash (`AUTO_DASH`): cast at real frame `at` as the next step comes up, the next
   *  press `out` frames after it, that cut's input delay `delay`. */
  dashCut: { action: Action; at: number; out: number; delay: number } | null = null;
  /** The watch cut `lastOwn` later than its animation's end and the input it took (`applyCut()`): the rest, `frames`
   *  real frames waiting on `forPress` from real frame `at`, plays as a row of its own as the next step comes up. */
  waitCut: { frames: number; forPress: string; at: number } | null = null;
  /** The member whose press the chain and position checks last read (`run()`), -1 before any:
   *  another's press after it is an arrival. */
  lastActor = -1;
  /** Inside the fight's start-of-combat sections (`runRotations()`): an arrival there opens on its ground
   *  swap-in, and a despawned one comes in on the ground. */
  inStart = false;
  /** The last of those sections is playing: its swap hands to the leader's first chain, past them. */
  toOpener = false;
  /** The fight opened neutral, its first `.insta()` press skipped (`runRotations()`): the first arrival opens on
   *  any press, no swap-in. */
  neutral = false;
  /** The game frame the fight is cut at (`runRotations()`'s limit): nothing is pressed from then on. */
  fightEnd = Infinity;
  /** With a double Intro in the team, the visit each visit's handoff really opens — its slot and
   *  its chain, learned as the scheduler plays it, since the next slot along is often not it, nor
   *  its usual chain; null where the next slot's is. */
  successor: Map<object, { slot: number; visit: object }> | null = null;
  /** A handoff found no successor learned yet — the run made it blind, and is played again. */
  successorMissed = false;
  /** The visit `visit`'s handoff opens, null where none is learned yet (noted as a miss). */
  successorOf(visit: object): { slot: number; visit: object } | null {
    const next = this.successor?.get(visit);
    if (next) return next;
    this.successorMissed = true;
    return null;
  }
  /** The last handoff an Outro made — the visit it left and its frame — for the visit it opens. */
  lastHandoff: { from: object | null; at: number } | null = null;
  /** Where the last press (or the handoff's swap frames) ends, on the real timer: `run()` walks
   *  there, landing every queued hit due on the way. */
  playsTo = 0;
  /** Which way the next Outro hands the field over: +1 for the ordinary handoff to the next
   *  resonator in team order, -1 for the outro closing a DOUBLE_INTRO section (rotation.ts). The scheduler
   *  sets it right before the outro is evaluated and puts it back to +1 straight after, so a
   *  kit-queued outro — or any other path into `evaluate()` — always advances forward. */
  outroDir: 1 | -1 = 1;
  /** The real timer, in frames at 60 a second: animations and bullets run on it, time stop or
   *  not. Advanced by `run()` past each press's own `animFrames` (or its cut); every queued hit
   *  (`timed`) is due on it. Moved only through `setReal()`, which keeps `frame` beside it. */
  real = 0;
  /** The game timer: the real timer less every frame a time stop froze — what the output table
   *  shows, every buff duration is stamped against (`Pool.expires`), cooldowns recharge on and
   *  every tick clock runs on. */
  frame = 0;
  /** Every time stop on the real timer, as [start, end) pairs in order and merged, each one cutting
   *  off whatever of the earlier ones was still to run (`freeze()`); `frozen` their total length. A
   *  stop starting mid-press can lie ahead of the timer. */
  private freezes: number[] = [];
  private frozen = 0;
  /** Where off-field time stops being held by motion stop, on the real timer, and where that hold began. */
  motionUntil = 0;
  /** Real frame nobody on the field swaps out before: a press's no-swap frames from its cast, banked like a time stop —
   *  the next press with no-swap frames of its own replaces it, one with none (a dash) leaves it standing. */
  noSwapUntil = -Infinity;
  /** The slot a plain SWAP being played hands the field to, -1 for none known: the SWAP waits out their swap
   *  cooldown first (`run()`). Set by the scheduler around each run that swaps; an Outro's Intro needs none. */
  swapTo = -1;
  motionFrom = 0;
  /** Hold off-field time from real frame `from` for a press's motion stop, the way `freeze()` stops
   *  the game timer: it cuts off whatever of the hold standing was still to run. The real frames it
   *  moves the hold's end by — less than 0 where it cut more off than it adds — which every
   *  inactive queued hit moves by. */
  holdOffField(from: number, own: number, banked: number): number {
    if (this.motionUntil < from) this.motionFrom = from;
    const was = Math.max(this.motionUntil, from), end = from + own + banked;
    this.motionUntil = end;
    return end - was;
  }
  /** The game frame a wait on the game timer playing now runs to (`ActionDef.gameWait`); 0 for none. */
  waitUntil = 0;
  /** Move the real timer to `real`, the game timer with it. */
  setReal(real: number): void {
    this.real = real;
    this.frame = this.gameOf(real);
  }
  /** The game timer at real frame `real`, past or ahead (as far as the time stops so far reach). */
  gameOf(real: number): number {
    let frozen = this.frozen;
    for (let i = this.freezes.length - 2; i >= 0; i -= 2) {
      const start = this.freezes[i]!, end = this.freezes[i + 1]!;
      if (end <= real) break;
      frozen -= end - Math.max(start, real);
    }
    return real - frozen;
  }
  /** The real frame the game timer reaches `game` on, from now on: past the time stop standing. */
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
  /** Real frames of time stop from real frame `from` on, a stop still to start included. */
  frozenAhead(from = this.real): number {
    return this.frozenWithin(from, Infinity);
  }
  /** Real frames of time stop inside real frames `[from, to)`. */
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
  /** The time stop standing at real frame `from`, as the frames until it thaws (0 where none is). */
  frozenFrom(from: number): number {
    const list = this.freezes;
    for (let i = list.length - 2; i >= 0; i -= 2) {
      if (list[i + 1]! <= from) break;
      if (list[i]! <= from) return list[i + 1]! - from;
    }
    return 0;
  }
  /** The first real frame past `from` a time stop starts on, or Infinity. */
  nextFreezeAfter(from: number): number {
    let next = Infinity;
    const list = this.freezes;
    for (let i = list.length - 2; i >= 0; i -= 2) {
      if (list[i + 1]! <= from) break;
      if (list[i]! > from) next = list[i]!;
    }
    return next;
  }
  /** Stop the game timer from real frame `from` for a press's time stop: `own` frames over its own
   *  animation and `banked` more that outlast it. It cuts off whatever of the earlier stops was
   *  still to run from `from`, and runs its whole length from there. */
  freeze(from: number, own: number, banked: number): void {
    const list = this.freezes, end = from + own + banked;
    if (end <= from) return;
    // what stood past `from` goes: a window still running is cut there, one still to come dropped
    this.frozen -= this.frozenWithin(from, Infinity);
    while (list.length && list[list.length - 2]! >= from) list.length -= 2;
    if (list.length && list[list.length - 1]! > from) list[list.length - 1] = from;
    if (list.length && list[list.length - 1] === from) list[list.length - 1] = end;
    else list.push(from, end);
    this.frozen += end - from;
    this.frame = this.gameOf(this.real);
    // a wait on the game timer runs on through it
    if (this.waitUntil > this.frame && this.real < this.playsTo) this.playsTo = Math.max(this.playsTo,
      this.realOf(this.waitUntil));
  }
  globalStacks = new Pool(); // use Buff here? how are maxstacks even handled?
  /** The earliest frame any pool here may have a Gear run out (each pool's own `nextExpiry`, and no
   *  later) — `expireBuffs()` has nothing to do before it. */
  nextExpiry = Infinity;
  /** The enemy itself, as a member of nobody's team: the dummy Tune Break resonator, its Base
   *  Resistance and the break's own machinery are `equipEnemy()`-ped onto it at setup, the way a
   *  real member's kit and gear are `equip()`-ped. Its pool *is* `enemyStacks` below, so what is
   *  equipped here runs in the enemy phase beside every debuff a kit inflicts. */
  enemy = new TeamMember(""); // named by the enemy Resonator as it is equipped
  /** Debuffs placed on the enemy rather than held by any resonator — mechanically identical to
   *  `globalStacks` (ticks on every slot's own turn regardless of who's acting), kept as its own
   *  map purely so the resonator popover can bucket it into its own "Enemy debuffs" section
   *  instead of mixing it into "Global buffs" — a real distinction to the report, not just
   *  formatting (see `buffsPopover` in index.ts). */
  enemyStacks = this.enemy.stacks; // TODO change Gear to Debuff
  /** Raised caps for enemy debuffs, kept beside the stack counts: the effective max of any enemy
   *  debuff is its own declared maxStacks plus this entry. Independent of `enemyStacks`, so a cap
   *  can be raised before the debuff is ever applied (kits do it at combatStart). */
  enemyMaxIncrease = new Map<Gear, number>(); // TODO change Gear to Debuff
  /** Which Gear has already paid an increase into `enemyMaxIncrease` and how much, by name and per debuff.
   *  Every kit that raises a cap says the effect isn't stackable, but the trigger is usually
   *  "on hit" rather than once — so a source that has already raised this debuff's cap is
   *  ignored the second time, while a second kit raising the same cap still counts. */
  enemyMaxSources = new Map<Gear, Map<string, number>>(); // TODO change Gear to Debuff
  outroQueue: Buff[] = [];
  /** An Outro's own buffs for whoever intros next, landing on that Intro's QTE frame (`queueQTE`). */
  qteQueue: Buff[] = [];
  /** The same, landing on the whole team (`queueQTE(buff, true)`). */
  qteTeamQueue: Buff[] = [];
  /** Hits waiting on the clock, each landing on its owner at `due` — earliest first; `run()` plays
   *  them before any cast the clock has passed them for. A press's own queued hit fills in `into`,
   *  the cast's row; one a
   *  tick queued (`ctx.tickAt`) is a row of its own, credited to `by`; one with `apply` and no
   *  action is run there instead (`applyOn()`, a heal tick's), no row at all. */
  timed: Timed[] = [];
  /** Every hit's damage at the frame it landed (`run()`) — what each rotation sums, over the frames
   *  between its swaps, whichever row the hit is shown in. */
  hits: HitRecord[] = [];
  /** Casts waiting for the next Intro — queued behind it, on the slot that queued them, the
   *  moment an Intro-cast action is evaluated (see `queueOnIntro()`). */
  introQueue: { action: Action; slot: number; by: HeldBuff | null; event: boolean }[] = [];
  /** Casts waiting behind the next rotation press anyone makes (`queueOnBehindNext()`): on the
   *  real frame they were queued at, `stamp` the evaluation that queued them. */
  behindNext: { action: Action; slot: number; by: HeldBuff | null; at: number; stamp: number }[] = [];
  /** Where the fight's closing drain ended up stopping, on the real timer: its `until`, pushed back
   *  by a cast nobody can swap out of that it played (the auto Tune Break). */
  drainUntil = Infinity;
  /** Off-tune buildup — the enemy's own bar, not any one member's, banked automatically by
   *  evaluate() off each hit and whatever a hook added to it (`addGain()`), same as
   *  TeamMember's own energy/concerto. */
  offtune = 0;
  /** Whose kit each piece of Gear ultimately came from, by member name.
   *
   *  Gear equipped at setup is sourced to whoever equipped it. Everything else inherits: a buff
   *  granted while another Gear's own updateBuffs() is running is that Gear's doing, so it carries
   *  that Gear's source rather than the name of whichever member happened to be on field when it
   *  landed. Shorekeeper's echo granting "Fallacy of No Return" onto Iuno stays sourced to
   *  Shorekeeper; Iuno's domain stacking Blessing onto Jingran stays sourced to Iuno.
   *
   *  Lives on the State, not the Gear: a Gear is a module-level singleton shared by every team,
   *  so writing to it would leak one team's attribution into another's. */
  sourceOf = new Map<Gear, string>();

  /** Which *equipped piece* each granted buff traces back to — the weapon, echo or sonata whose own
   *  hook put it up, inherited down a chain of grants the way `sourceOf` inherits its member name.
   *  A piece equipped at setup has no entry: nothing granted it. Only the loadout hovers read this
   *  (page/panels.ts), to show what a piece is worth once its buffs are standing.
   *
   *  On the State rather than the Gear, for `sourceOf`'s own reason: a Gear is a module-level
   *  singleton shared by every team. */
  grantedBy = new Map<Gear, Gear>();

  /** ...and whose turn it was when it landed. A piece is a module-level singleton, so two members
   *  wearing the same sonata share one `grantedBy` entry for it — but the buffs it puts up are
   *  each their own Gear, and a set with a branch per wearer (Song of Feathered Trace: Xuanling's
   *  Feather off Havoc Bane, Chongming's off Glacio Chafe) grants each branch on exactly one
   *  member's turn. This is what tells those apart. Trace-only, like `grantedBy` above. */
  grantedOn = new Map<Gear, string>();

  /** The two fight snapshots `evaluate()` takes around a varied whole press's afterAction — after
   *  banking, and after the real build's own — made once, the first time this team needs them. */
  snapshots: [FightSnapshot, FightSnapshot] | null = null;

  constructor(names: string[]) {
    this.slots = names.map((n, i) => { const m = new TeamMember(n); m.index = i; return m; });
    this.enemy.index = names.length;
    if (names.length >= MEMBERS) throw new Error("state.ts: more members than the grant records index");
  }
  /** Whose kit `gear` came from, as a member index (`TeamMember.index`) — -1 when unattributed. */
  sourceIndexOf(gear: Gear): number {
    const name = this.sourceOf.get(gear);
    if (name === undefined) return -1;
    if (name === this.enemy.name) return this.enemy.index;
    for (let i = 0; i < this.slots.length; i++) if (this.slots[i]!.name === name) return i;
    return -1;
  }
  get slot(): TeamMember { return this.slots[this.active]!; }
  /** Whichever TeamMember currently holds this Resonator — what addBuff()/removeBuff() resolve
   *  a resonator reference against. Throws rather than returning undefined: a kit reaching for
   *  another resonator by reference is asserting they're on this team, and a silent no-op on a
   *  typo'd or absent one would be a much worse bug to chase than a thrown error. */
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
  /** Take back `source`'s raise of `gear`'s cap, cutting the stacks above the lowered cap (the game's
   *  `RemoveBuffStackModifier`). */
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

  /** The fewest game frames before any held Gear's clock ticks (`Pool.ticksIn()`), every pool read as `runTicks()`
   *  reads it. */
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
  /** Drop every buff whose duration has run out by the clock — every member's own, the team's and
   *  the enemy's — through the same revoke paths a kit uses, so hook rosters follow. Run by
   *  `evaluate()` ahead of every action, so nothing expired is ever visited by a phase, and by
   *  `runTicks()` ahead of each span and each tick. A duration is a window: granted on frame 0 for
   *  100, it stands for frames 0-99 and is gone on 100 for everything landing there. */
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
  /** The earliest any pool's held Gear may run out — what `nextExpiry` is kept at. */
  earliestExpiry(): number {
    let next = Math.min(this.globalStacks.nextExpiry, this.enemyStacks.nextExpiry);
    for (const s of this.slots) next = Math.min(next, s.stacks.nextExpiry);
    return next;
  }

  /** Run every held tick from game frame `a` to `b` (see `Pool.advance()`) — each member's own gear
   *  with the "current" pointers on its holder, the team's and the enemy's on whoever is acting,
   *  the same convention updateGlobal() keeps. Run by `evaluate()` as the timers advance, ahead
   *  of the expiry pass, so a window's last tick lands before the window goes. A tick's own work
   *  is queued on the real timer: game frame `a` stands at real frame `realA`, and the clock runs
   *  unfrozen from there. */
  runTicks(a: number, b: number, motionStop: number, realA: number): void {
    // what ran out by `a` is gone before any clock reads its cadence for this span
    this.expireBuffs(a);
    const acting = this.slot, frame = this.frame;
    // an off-field resonator's clocks take the press's off-field shift (see `offFieldShift()`)
    const presser = this.slots[this.presser];
    for (const s of this.slots) this.collectTicks(s.stacks, s, s, a, b, motionStop, presser, TICKS_DUE);
    this.collectTicks(this.globalStacks, acting, null, a, b, motionStop, presser, TICKS_DUE);
    this.collectTicks(this.enemyStacks, acting, null, a, b, motionStop, presser, TICKS_DUE);
    if (TICKS_DUE.length) {
      // a fire never collects more, so the list is walked as it stands and emptied after — in
      // time order, each tick finding gone whatever ran out before its frame (one on its own
      // last frame still fires)
      if (TICKS_DUE.length > 1) TICKS_DUE.sort(byTickFrame);
      try {
        for (let i = 0; i < TICKS_DUE.length; i++) {
          const { gear, n, at, slot } = TICKS_DUE[i]!;
          this.expireBuffs(at - 1);
          ctx.slot = slot;
          ctx.buff = gear;
          ctx.stacks = -1;
          ctx.tickAt = realA + at - a;
          // the tick's own frame is the clock's while it fires: what it grants runs from there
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
  /** One pool's share of `runTicks()`: its fires collected into `due`, run as `slot`. */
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

/** The ticks one `State.runTicks()` pass collected, run once the pass is over. */
const TICKS_DUE: { gear: Gear; n: number; at: number; slot: TeamMember }[] = [];
const byTickFrame = (x: { at: number }, y: { at: number }): number => x.at - y.at;

// level-100 enemy. Its flat 20% resistance to every attribute is not a constant here any more —
// it is the Tune Break enemy's own Base Resistance gear (tunebreak.ts), seven scoped -20% RES
// Reduce entries, so the res column's own trace foots to the number the formula uses.
const ENEMY_RES = 0, ENEMY_DEF_LEVEL = 100;
export const enemyDef = () => 792 + 8 * ENEMY_DEF_LEVEL;
export const enemyRes = () => ENEMY_RES;

/** The whole fight as `evaluate()` can put it back — allocated once per State (`State.snapshots`)
 *  and refilled in place, since one is taken on every varied action and an object per member per
 *  take was most of what a variant cost. */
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