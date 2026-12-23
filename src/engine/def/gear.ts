import { Stat, Rarity, BuffTarget } from "./stats.js";
import type { EnemyStat, Tag } from "./stats.js";
import type { ActionField } from "./field.js";
import { ctx } from "../state/runtime.js";
import { queueOutro } from "../hooks/queue.js";
import { applyCurrent, applyTeam, applyEnemy, revokeCurrent } from "../hooks/stacks.js";
import { addStat, compileLines, payLines, frozenStacks } from "../hooks/statwrite.js";
import type { Resonator, Mainslot } from "./resonator.js";
import { changes } from "./change.js";
import type { Change } from "./change.js";

export type StatLine = readonly [Stat | EnemyStat, number] | readonly [Stat | EnemyStat, number, Tag];
export type Trigger = (() => boolean) & { inflicts?: boolean };
export interface Grant { on: Trigger; buff?: Buff | (() => Buff); stacks?: number | (() => number); to?: BuffTarget;
  onHit?: boolean }
export interface StatGroup { stats: StatLine[]; when?: Trigger; perStack?: boolean }

export interface GearDef {
  id?: number;
  name?: string;
  combatStart?: () => void;
  updateDebuffs?: () => void;
  updateGlobal?: () => void;
  hitGlobal?: () => void;
  updateBuffs?: () => void;
  // Run once per distinct tag set and cached: nothing conditional here (stacks, gauges, stats).
  constantStats?: () => void;
  applyStats?: () => void;
  convertStats?: () => void;
  // What convertStats and lateConvertStats read, a base stat standing for its bonus and flat too.
  readsStats?: readonly number[];
  afterAction?: () => void;
  afterHit?: () => void;
  // A phase after convertStats, to read what another gear's convertStats() granted.
  lateConvertStats?: () => void;
  // Not named `toString`: every def inherits one from Object.prototype, so an unset one would not
  // read undefined.
  display?: () => string;
  field?: ActionField | null;
  stats?: StatLine[];
  // Read on every hit, where bare `stats` on worn gear are constant.
  when?: Trigger;
  perStack?: boolean;
  // For stats that need more than one condition.
  pays?: StatGroup[];
  grants?: Grant[];
  // Each stands in for one hook: updateBuffs, updateDebuffs, afterAction, combatStart.
  atCast?: Change | Change[];
  atHit?: Change | Change[];
  atEnd?: Change | Change[];
  atStart?: Change | Change[];
}
export const STAND_INS = [["updateBuffs", "atCast"], ["updateDebuffs", "atHit"], ["afterAction", "atEnd"],
  ["combatStart", "atStart"]] as const;
export function withHooks<T extends GearDef>(def: T, name = def.name): T {
  let out = def;
  for (const [hook, at] of STAND_INS) {
    if (!def[at]) continue;
    if (def[hook]) throw new Error(`${name || "a hidden buff"}: ${at} and ${hook} are one hook, write only one`);
    if (out === def) out = { ...def };
    out[hook] = changes(def[at]!);
    delete out[at];
  }
  return out;
}

const PHASE_DEBUFFS = 1, PHASE_BUFFS = 2, PHASE_APPLY = 4, PHASE_CONVERT = 8, PHASE_LATE = 16, PHASE_AFTER = 32;
const PHASE_CONST = 64;
const PHASE_HIT_GRANTS = 128;
const PHASE_ON_HIT = 256;
export const PHASE_COUNT = 9;
export interface GlobalHook { gear: Gear; cast: (() => void) | undefined; hit: (() => void) | undefined }
const NO_GLOBAL = (): void => {};
const payer = ({ stats, when, perStack = false }: StatGroup): (() => void) => {
  const lines = compileLines(stats);
  return () => {
    if (when && !when()) return;
    payLines(lines, perStack, perStack ? frozenStacks() : 1);
  };
};

let nextGearId = 1;

export class Gear {
  name: string;
  maxStacks = 1;
  duration = 0;
  durationFn?: (stacks: number) => number;
  lostWithThis: Gear[] = [];
  barredBy?: Gear;
  tickEvery?: () => number;
  tickFirst?: number;
  tickFn?: (n: number) => void;
  tickSkipsMotionStop = false;
  tickOwner?: () => Resonator;
  field: ActionField | null;
  combatStartFn?: () => void;
  updateDebuffsFn?: () => void;
  updateGlobalFn?: () => void;
  hitGlobalFn?: () => void;
  globalEntry: GlobalHook | null;
  updateBuffsFn?: () => void;
  constantStatsFn?: () => void;
  applyStatsFn?: () => void;
  convertStatsFn?: () => void;
  afterActionFn?: () => void;
  lateConvertStatsFn?: () => void;
  hitGrantsFn?: () => void;
  onHitFn?: () => void;
  displayFn?: () => string;
  hookMask = 0;
  id: number;
  engineId: number;
  poolIdx = -1;
  hookFns: ((() => void) | undefined)[] = [];
  readonly statReads: readonly number[];

  constructor(written: GearDef) {
    const def = withHooks(written);
    this.engineId = nextGearId++;
    this.id = def.id ?? 0;
    this.name = def.name ?? "";
    this.field = def.field ?? null;
    this.combatStartFn = def.combatStart;
    this.updateDebuffsFn = def.updateDebuffs;
    this.hitGlobalFn = def.hitGlobal;
    this.updateGlobalFn = def.updateGlobal ?? (def.hitGlobal ? NO_GLOBAL : undefined);
    this.globalEntry = this.updateGlobalFn ? { gear: this, cast: def.updateGlobal, hit: this.hitGlobalFn } : null;
    this.updateBuffsFn = def.updateBuffs;
    this.constantStatsFn = def.constantStats;
    this.applyStatsFn = def.applyStats;
    this.convertStatsFn = def.convertStats;
    this.afterActionFn = def.afterAction;
    this.onHitFn = def.afterHit;
    this.lateConvertStatsFn = def.lateConvertStats;
    this.displayFn = def.display;
    this.statReads = (def.readsStats ?? []).flatMap((s) => (s <= Stat.BaseDef
      ? [s, Stat.BonusAtk + s, Stat.FlatAtk + s] : [s]));
    this.decl = { stats: def.stats ?? [], grants: def.grants ?? [] };
    const perHit = !!def.when || this.statsPerHit(), groups = [...(def.pays ?? [])];
    if (def.stats?.length && perHit) groups.unshift({ stats: def.stats, when: def.when, perStack: def.perStack });
    if (groups.length) {
      const parts = groups.map(payer);
      if (def.applyStats) parts.push(def.applyStats);
      this.applyStatsFn = parts.length === 1 ? parts[0] : () => {
        for (let i = 0; i < parts.length; i++) parts[i]!();
      };
    }
    if (def.stats?.length && !perHit) {
      const lines = def.stats, own = def.constantStats;
      this.constantStatsFn = () => { for (const line of lines) addStat(line[0] as Stat, line[1], line[2]); own?.(); };
    }
    if (def.grants?.length) {
      const fire = (grants: Grant[]): void => {
        for (const g of grants) {
          if (!g.on()) continue;
          const n = typeof g.stacks === "function" ? g.stacks() : g.stacks ?? 1;
          if (n <= 0) continue;
          const buff = typeof g.buff === "function" ? g.buff() : g.buff ?? (this as Buff);
          if (g.to === BuffTarget.Team) applyTeam(buff, n);
          else if (g.to === BuffTarget.Enemy) applyEnemy(buff as Debuff, n);
          else if (g.to === BuffTarget.Next) queueOutro(buff);
          else applyCurrent(buff, n);
        }
      };
      const onHit = def.grants.filter((g) => g.onHit);
      const onInflict = def.grants.filter((g) => !g.onHit && g.on.inflicts);
      const onCast = def.grants.filter((g) => !g.onHit && !g.on.inflicts);
      this.fireGrantsFn = () => {
        fire(onCast);
        fire(onInflict);
      };
      if (onCast.length || onInflict.length) {
        const own = def.updateBuffs;
        this.updateBuffsFn = () => {
          own?.();
          fire(onCast);
          if (ctx.act!.half === "cast" || !ctx.act!.bullets.length) fire(onInflict);
        };
      }
      if (onInflict.length) this.hitGrantsFn = () => fire(onInflict);
      if (onHit.length) this.onHitFn = () => {
        def.afterHit?.();
        fire(onHit);
      };
    }
    this.wire();
  }
  decl: { stats: StatLine[]; grants: Grant[] };
  fireGrantsFn?: () => void;
  statsPerHit(): boolean { return false; }
  protected wire(): void {
    this.hookMask = (this.updateDebuffsFn ? PHASE_DEBUFFS : 0) | (this.updateBuffsFn ? PHASE_BUFFS : 0)
      | (this.applyStatsFn ? PHASE_APPLY : 0) | (this.convertStatsFn ? PHASE_CONVERT : 0)
      | (this.lateConvertStatsFn ? PHASE_LATE : 0) | (this.afterActionFn ? PHASE_AFTER : 0)
      | (this.constantStatsFn ? PHASE_CONST : 0) | (this.hitGrantsFn ? PHASE_HIT_GRANTS : 0)
      | (this.onHitFn ? PHASE_ON_HIT : 0);
    this.hookFns = [this.updateDebuffsFn, this.updateBuffsFn, this.applyStatsFn, this.convertStatsFn,
      this.lateConvertStatsFn, this.afterActionFn,
      this.constantStatsFn, this.hitGrantsFn, this.onHitFn];
  }
  get constantOnly(): boolean {
    return this.hookMask === PHASE_CONST && !this.combatStartFn && !this.globalEntry && !this.tickFn && !this.field;
  }
  toString(): string {
    if (this.displayFn) return this.displayFn();
    if (!this.name) return "";
    const n = frozenStacks();
    return this.maxStacks > 1 || n > 1 ? `${this.name} x${n}` : this.name;
  }
}

export interface BuffDef extends GearDef {
  maxStacks?: number;
  lostOnSwap?: boolean;
  // Its holder loses it on a cast that meets `lostOn`, or as one that meets `lostAfter` ends.
  lostOn?: Trigger;
  lostAfter?: Trigger;
  duration?: number | ((stacks: number) => number);
  lostWith?: Gear;
  tick?: { every: number | (() => number); first?: number; fire: (n: number) => void; skipMotionStop?: boolean };
  tickOwner?: () => Resonator;
}

export class Buff extends Gear {
  constructor(def: BuffDef) {
    super(def);
    this.maxStacks = def.maxStacks ?? 1;
    if (typeof def.duration === "function") this.durationFn = def.duration;
    else this.duration = def.duration ?? 0;
    if (def.lostWith) def.lostWith.lostWithThis.push(this);
    if (def.tick) {
      const every = def.tick.every;
      this.tickEvery = typeof every === "function" ? every : () => every;
      this.tickFirst = def.tick.first;
      this.tickFn = def.tick.fire;
      this.tickSkipsMotionStop = !!def.tick.skipMotionStop;
      this.tickOwner = def.tickOwner;
    }
    const { lostOn, lostAfter } = def;
    if (lostOn) {
      const own = this.updateBuffsFn;
      this.updateBuffsFn = () => {
        if (lostOn()) revokeCurrent(this);
        own?.();
      };
    }
    if (lostAfter) {
      const own = this.afterActionFn;
      this.afterActionFn = () => {
        own?.();
        if (lostAfter()) revokeCurrent(this);
      };
    }
    if (def.lostOnSwap) {
      const own = this.updateBuffsFn;
      this.updateBuffsFn = () => {
        if (ctx.act!.swapOut) revokeCurrent(this);
        own?.();
      };
    }
    this.wire();
  }
  override statsPerHit(): boolean { return true; }
}
export interface DebuffDef extends BuffDef {
  barredBy?: Debuff;
}
export class Debuff extends Buff {
  constructor(def: DebuffDef) {
    super(def);
    this.barredBy = def.barredBy;
  }
}
export class Talent extends Gear {}
export class Inherent extends Gear {}
export class Sequence extends Gear {}

export const baseSequence = (r: Resonator): number =>
  ({ [Rarity.Limited]: 0, [Rarity.FreeS0]: 0, [Rarity.FreeS6]: 6, [Rarity.FreeS2]: 2 })[r.tier];

export class ResonanceMode extends Gear {}
export type SequenceLevel = 0 | 1 | 2 | 3 | 4 | 5 | 6;
export interface SetDef extends GearDef {
  echoes: Mainslot[] | (() => Mainslot[]);
}
const echoesOf = (def: SetDef): (() => Mainslot[]) => {
  const echoes = def.echoes;
  return typeof echoes === "function" ? echoes : () => echoes;
};
export class Sonata2pc extends Gear {
  private readonly echoesFn: () => Mainslot[];
  constructor(def: SetDef) { super(def); this.echoesFn = echoesOf(def); }
  get echoes(): Mainslot[] { return this.echoesFn(); }
}
export interface SonataDef extends GearDef {
  sonata2pc: Sonata2pc;
}
export class Sonata extends Gear {
  sonata2pc: Sonata2pc;
  constructor(def: SonataDef) { super(def); this.sonata2pc = def.sonata2pc; }
  get echoes(): Mainslot[] { return this.sonata2pc.echoes; }
}
export class Sonata3pc extends Gear {
  private readonly echoesFn: () => Mainslot[];
  constructor(def: SetDef) { super(def); this.echoesFn = echoesOf(def); }
  get echoes(): Mainslot[] { return this.echoesFn(); }
}
export class Sonata1pc extends Gear {
  private readonly echoesFn: () => Mainslot[];
  constructor(def: SetDef) { super(def); this.echoesFn = echoesOf(def); }
  get echoes(): Mainslot[] { return this.echoesFn(); }
}
export class Matrix extends Gear {}

export const matrix = (resonator: string, totalDmg: number, def: Omit<GearDef, "name"
  | "constantStats"> = {}): Matrix =>
  new Matrix({
    name: `${resonator}: Matrix Buff`,
    constantStats: () => {
      if (!totalDmg) return;
      addStat(Stat.DamageReduce, -20 - totalDmg);
      addStat(Stat.MatrixEqualizer, 20);
    },
    ...def,
  });
