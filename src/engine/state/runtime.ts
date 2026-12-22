import { Stat } from "../def/stats.js";
import type { Cast, Attribute, Type, Subtype, Position } from "../def/stats.js";
import type { Action } from "../def/action.js";
import type { Bullet } from "../def/actiondef.js";
import type { Gear } from "../def/gear.js";
import type { State, HeldBuff } from "./state.js";
import type { TeamMember } from "./member.js";

export interface GainAdd { source: string; owner: string | null; gains: number[]; onCast: boolean; background?: boolean;
  label?: string; at?: number }

export const ctx: {
  state: State | null;
  slot: TeamMember | null;
  buff: Gear | null;
  act: Action | null;
  actFrames: number;
  triggered: boolean;
  tickAt: number | null;
  stacks: number;
  tagWord: number;
  // Set while a variant's hooks re-run: grants and spends go ahead, then the snapshot undoes them.
  dryRun: boolean;
  // Set while a fight snapshot is live: copy what is written in place before its first write.
  guarded: boolean;
  // Hash of every change attempted: a variant whose hash differs from the real build's is unsafe.
  mutHash: number;
  inStats: boolean;
  inConst: boolean;
  inResolve: boolean;
  inCast: boolean;
  inHit: boolean;
  inEnd: boolean;
  hit: Bullet | null;
  hitsLeft: number;
  gain: number[];
  adds: GainAdd[];
  wrote: number;
  recording: boolean;
  readPhase: number;
  readStamp: number;
  constVersion: number;
  overrideType: Type | null;
  overrideSubtype: Subtype | null;
  droppedCast: Cast | null;
  pressFrames: number;
  offFieldShift: number;
  offFieldFrom: number;
  pressStart: number;
  actReal: number;
  pressCut: boolean;
  driveCut: (() => number) | null;
  nextPresses: () => Iterable<Action>;
  rowSlot: TeamMember | null;
  holdCut: number;
  actionStamp: number;
  tracing: boolean;
  insideGroup: boolean;
  trackWrites: boolean;
  poolVersion: number;
  // undefined: read the member's own last press; anything else, null included, stands in for it.
  validPrev: Action | null | undefined;
  validPosition: Position | null | undefined;
  validChainFree: boolean;
  validMiss: boolean;
  validAnyStand: boolean;
  validAnyBuff: boolean;
  validMemo: { owner: TeamMember; prev: Action | null; met: Map<Action, boolean> } | null;
} = {
  state: null,
  slot: null,
  buff: null,
  act: null,
  actFrames: 0,
  triggered: false,
  tickAt: null,
  stacks: -1,
  tagWord: 0,
  dryRun: false,
  guarded: false,
  mutHash: 0,
  inStats: false,
  inConst: false,
  inResolve: false,
  inCast: false,
  inHit: false,
  inEnd: false,
  hit: null,
  hitsLeft: 1,
  gain: [0, 0, 0, 0, 0, 0, 0, 0, 0],
  adds: [],
  wrote: 0,
  recording: false,
  readPhase: 0,
  readStamp: 0,
  constVersion: 0,
  overrideType: null,
  overrideSubtype: null,
  droppedCast: null,
  pressFrames: 0,
  actReal: 0,
  pressCut: false,
  driveCut: null,
  nextPresses: () => [],
  rowSlot: null,
  holdCut: -1,
  offFieldShift: 0,
  offFieldFrom: 0,
  pressStart: 0,
  actionStamp: 0,
  tracing: false,
  insideGroup: false,
  trackWrites: false,
  poolVersion: 0,
  validPrev: undefined,
  validPosition: undefined,
  validChainFree: false,
  validMiss: false,
  validAnyStand: false,
  validAnyBuff: false,
  validMemo: null,
};

export const tagWord = (element: Attribute | null, type: Type | null, subtype: Subtype | null): number =>
  (element ?? 0) | (type ?? 0) | (subtype ?? 0);
export const tagWordOf = (action: Action): number => {
  let word = action._tagWord;
  if (word === undefined) {
    const h = action.lastBullet;
    action._tagWord = word = h ? tagWord(h.element, h.type, h.subtype) : 0;
  }
  return word;
};

// Flat triples (container, key, value before), undone last to first by `undoDry()`.
export const dryLog: (Map<Gear, number> | Set<Gear> | number[] | Int32Array | Undoable | Gear | number | boolean
  | undefined)[] = [];
export interface Undoable { undoGrow(prev: Int32Array): void }
export function undoDry(): void {
  if (dryLog.length === 0) return;
  for (let i = dryLog.length - 3; i >= 0; i -= 3) {
    const target = dryLog[i], gear = dryLog[i + 1] as Gear, prev = dryLog[i + 2];
    if (target instanceof Map) { if (prev === undefined) target.delete(gear); else target.set(gear, prev as number); }
    // For a Pool's arrays, `gear` is really the index written.
    else if (Array.isArray(target) || target instanceof Int32Array) target[gear as unknown as number] = prev as number;
    else if (typeof (target as Undoable).undoGrow === "function")
      (target as Undoable).undoGrow(prev as unknown as Int32Array);
    else if (prev) (target as Set<Gear>).add(gear); else (target as Set<Gear>).delete(gear);
  }
  dryLog.length = 0;
}

// Flat (index, value) pairs. `length` is the live count: the arrays only ever grow.
export const replay = { index: [] as number[], value: [] as number[], length: 0 };
export const recordWrite = (index: number, value: number): void => {
  const n = replay.length++;
  replay.index[n] = index; replay.value[n] = value;
};

export const READ_APPLY = 1, READ_CONVERT = 2, READ_AFTER = 4;
export const reads = { stamp: new Int32Array(64), phases: new Int32Array(64) };
export const recordRead = (index: number): void => {
  if (reads.stamp[index] !== ctx.readStamp) { reads.stamp[index] = ctx.readStamp; reads.phases[index] = ctx.readPhase; }
  else reads.phases[index] = reads.phases[index]! | ctx.readPhase;
  if (ctx.readPhase === READ_CONVERT) hookReads.index[hookReads.length++] = index;
};
export const hookReads = { index: [] as number[], length: 0 };
export const moved = { at: new Int32Array(64), key: 0 };
export const readAny = (indices: number[], phases: number): boolean => {
  for (let d = 0; d < indices.length; d++) {
    const i = indices[d]!;
    if (reads.stamp[i] === ctx.readStamp && (reads.phases[i]! & phases) !== 0) return true;
  }
  return false;
};

export const noteMutation = (id: number, n: number): void => {
  if (ctx.inResolve) throw new Error(`${ctx.act?.name ?? "a marker"}: a resolver changed the fight — it only `
    + `picks the `
    + `cast; the cast it picks does the rest`);
  if (ctx.inStats) throw new Error(`${ctx.buff?.name ?? "?"}: a stat hook changed the fight (${ctx.act?.name ?? "?"}) `
    + `— buffs, gauges and queues move outside applyStats/convertStats`);
  ctx.mutHash = (Math.imul(ctx.mutHash ^ id, 0x9e3779b1) + n) | 0;
};
export const RESOURCE_STATS: Stat[] = [Stat.OfftuneBuildup, Stat.HitEnergyMult, Stat.OfftuneMult];

// An entry counts only while its stamp is this action's, so nothing is cleared between actions.
export class GrantRecord {
  private stamp = new Int32Array(2048);
  private now = new Float64Array(2048);
  private byStamp = new Int32Array(2048 * MEMBERS);
  private by = new Float64Array(2048 * MEMBERS);
  private gears: Gear[] = [];
  private gearsLen = 0;
  private gearsStamp = -1;
  private grow(id: number): void {
    let n = this.stamp.length;
    while (id >= n) n *= 2;
    const copy = <T extends Int32Array | Float64Array>(a: T, size: number): T => {
      const b = new (a.constructor as new (n: number) => T)(size);
      b.set(a);
      return b;
    };
    this.stamp = copy(this.stamp, n); this.now = copy(this.now, n);
    this.byStamp = copy(this.byStamp, n * MEMBERS); this.by = copy(this.by, n * MEMBERS);
  }
  add(gear: Gear, n: number, who: number): void {
    const id = gear.engineId, stamp = ctx.actionStamp;
    if (id >= this.stamp.length) this.grow(id);
    if (this.gearsStamp !== stamp) { this.gearsStamp = stamp; this.gearsLen = 0; }
    if (this.stamp[id] !== stamp) { this.stamp[id] = stamp; this.now[id] = n; this.gears[this.gearsLen++] = gear; }
    else this.now[id] = this.now[id]! + n;
    if (who < 0) return;
    const k = id * MEMBERS + who;
    if (this.byStamp[k] !== stamp) { this.byStamp[k] = stamp; this.by[k] = n; }
    else this.by[k] = this.by[k]! + n;
  }
  get(gear: Gear): number {
    const id = gear.engineId;
    return id < this.stamp.length && this.stamp[id] === ctx.actionStamp ? this.now[id]! : 0;
  }
  getBy(gear: Gear, who: number): number {
    const k = gear.engineId * MEMBERS + who;
    return k < this.byStamp.length && this.byStamp[k] === ctx.actionStamp ? this.by[k]! : 0;
  }
  list(): { gears: Gear[]; length: number } {
    return { gears: this.gears, length: this.gearsStamp === ctx.actionStamp ? this.gearsLen : 0 };
  }
}
export const MEMBERS = 4;
export const applied = new GrantRecord();
export const consumed = new GrantRecord();

// Recorded ahead of any cap or already-held early-out: re-inflicting a held debuff still counts.
export const recordApplied = (gear: Gear, n: number): void => {
  if (n <= 0) return;
  applied.add(gear, n, ctx.state!.sourceIndexOf(gear));
};

export const recordConsumed = (gear: Gear, n: number): void => {
  if (n <= 0) return;
  consumed.add(gear, n, ctx.slot!.index);
};

export const pendingQueue: { action: Action; slot: number; by: HeldBuff | null; event: boolean }[] = [];

export function noteBackground(slot: TeamMember, moved: readonly number[], source?: string, owner?: string | null,
    label?: string): void {
  if (!moved.some((v) => v !== 0)) return;
  const by = ctx.buff;
  slot.background.push({
    source: source ?? by?.toString() ?? "", owner: owner !== undefined ? owner : (by && ctx.state!.sourceOf.get(by)) ??
      slot.name,
    gains: [...moved, 0, 0], onCast: false, background: true, label, at: ctx.tickAt ?? ctx.state?.real,
  });
}

export function resolving<T>(f: () => T): T {
  const was = ctx.inResolve;
  ctx.inResolve = true;
  try {
    return f();
  } finally {
    ctx.inResolve = was;
  }
}
