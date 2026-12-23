import { bodyPresses } from "./body.js";
import type { Action } from "./action.js";
import type { Wait } from "./actiondef.js";
import { addStat } from "../hooks/statwrite.js";
import { Gear, withHooks } from "./gear.js";
import type { GearDef, Matrix, Talent, Inherent } from "./gear.js";
import { ctx } from "../state/runtime.js";
import { Rarity, FULL_CONCERTO, Stat, Input, Body } from "./stats.js";
import type { Attribute, WeaponType, Contest } from "./stats.js";

export interface ResonatorDef extends GearDef {
  id: number;
  // The patch of first release, +0.05 for a second-half banner (2.05).
  release?: number;
  altName?: string;
  matrix?: Matrix;
  element: Attribute;
  body?: Body;
  forms?: readonly { buff: Gear; body: Body }[];
  talent?: Talent;
  inherent1?: Inherent;
  inherent2?: Inherent;
  weapon: WeaponType;
  maxEnergy?: number;
  forteScale?: number | [number, number, number];
  maxForte1?: number;
  maxForte2?: number;
  maxForte3?: number;
  color: string;
  actions?: Action[];
  holdBefore?: (next: Action) => Wait | null;
  sentOff?: () => void;
  breakFor?: (behind: Action) => Action | null;
  takeBreak?: () => void;
  tier?: Rarity;
  enemy?: boolean;
  maxOfftune?: number;
}
export const DEFAULT_PRESSES: { tuneBreak: ((weapon: WeaponType) => Action) | null } = { tuneBreak: null };
export class Resonator extends Gear {
  element: Attribute;
  weapon: WeaponType;
  body: Body;
  forms: readonly { buff: Gear; body: Body }[];
  release: number;
  altName?: string;
  talent?: Talent;
  inherent1?: Inherent;
  inherent2?: Inherent;
  matrix?: Matrix;
  maxEnergy: number;
  maxConcerto = FULL_CONCERTO;
  maxForte: [number, number, number];
  caps: readonly number[];
  maxOfftune: number;
  forteScale: [number, number, number];
  color: string;
  actions: readonly Action[];
  holdFn?: (next: Action) => Wait | null;
  sentOff?: () => void;
  breakFor?: (behind: Action) => Action | null;
  takeBreak?: () => void;
  tier: Rarity;
  constructor(written: ResonatorDef) {
    const def = withHooks(written);
    super({
      ...def,
      constantStats: () => {
        if (!def.enemy) {
          addStat(Stat.CritRate, 5);
          addStat(Stat.CritDmg, 150);
          addStat(Stat.ER, 100);
          addStat(Stat.OfftuneBuildup, 100);
        }
        def.constantStats?.();
      },
      combatStart: () => {
        ctx.slot!.resonator = this;
        if (def.enemy) ctx.slot!.name = this.name;
        ctx.slot!.energy = this.maxEnergy;
        ctx.slot!.shownEnergy = this.maxEnergy;
        def.combatStart?.();
      },
    });
    this.element = def.element;
    this.weapon = def.weapon;
    if (!def.enemy && def.release === undefined) throw new Error(`${def.name}: a resonator names its release patch`);
    this.release = def.release ?? 0;
    if (!def.enemy && def.body === undefined) throw new Error(`${def.name}: a resonator names its body type`);
    this.body = def.body ?? Body.FemaleM;
    this.forms = def.forms ?? [];
    this.altName = def.altName;
    if (!def.enemy && (!def.talent || !def.inherent1 || !def.inherent2)) {
      throw new Error(`${def.name}: a resonator names its Talents and both Inherent Skills`);
    }
    this.talent = def.talent;
    this.matrix = def.matrix;
    this.inherent1 = def.inherent1;
    this.inherent2 = def.inherent2;
    this.maxEnergy = def.maxEnergy ?? 0;
    this.maxForte = [def.maxForte1 ?? 0, def.maxForte2 ?? 0, def.maxForte3 ?? 0];
    this.caps = [this.maxEnergy, this.maxConcerto, ...this.maxForte];
    this.maxOfftune = def.maxOfftune ?? 0;
    const scale = def.forteScale ?? 1;
    this.forteScale = Array.isArray(scale) ? scale : [scale, scale, scale];
    this.color = def.color;
    for (const k of ["intro", "dodge", "airDodge", "jump", "tuneBreak", "swapIn", "swapInAir"]) {
      if (k in def) throw new Error(
        `${def.name}: \`${k}\` is gone — list the presses in \`actions\`, each picked by its \`valid\``);
    }
    if (!def.enemy && !def.actions?.length)
      throw new Error(`${def.name}: a resonator lists its presses in \`actions\``);
    this.actions = (def.actions ?? []).flatMap((a) => [a, ...a.alsoOn.map((i) => a.onInput(i))]);
    for (const a of this.actions) {
      if (a.input === Input.None)
        throw new Error(`${def.name}: ${a.name} is listed in actions but declares no input`);
    }
    this.holdFn = def.holdBefore;
    this.sentOff = def.sentOff;
    this.breakFor = def.breakFor;
    this.takeBreak = def.takeBreak;
    this.tier = def.tier ?? Rarity.Limited;
  }
  get defaultActions(): readonly Action[] {
    if (this.defaults) return this.defaults;
    const lacks = this.forms.map((f) => f.buff);
    return (this.defaults = [...(DEFAULT_PRESSES.tuneBreak ? [DEFAULT_PRESSES.tuneBreak(this.weapon)] : []),
      ...bodyPresses(this.body, lacks.length ? { lacks } : undefined),
      ...this.forms.flatMap((f) => bodyPresses(f.body, { holds: f.buff }))]);
  }
  private defaults?: readonly Action[];
  inputActions(contest: Contest): readonly Action[] {
    let out = this.byContest.get(contest);
    if (!out) {
      const own = this.actions.filter((a) => a.contest === contest);
      const ownBreak = contest === Input.TuneBreak && own.length > 0;
      const all = [...own, ...(ownBreak ? [] : this.defaultActions.filter((a) => a.contest === contest))];
      this.byContest.set(contest, (out = all.sort((a, b) => b.inputPriority - a.inputPriority)));
    }
    return out;
  }
  private readonly byContest = new Map<Contest, readonly Action[]>();
}

export interface MainslotDef extends GearDef {
  id: number;
  cost: 4 | 3;
}
export class Mainslot extends Gear {
  cost: 4 | 3;
  readonly actions: Action[] = [];
  echoStatsFn?: () => void;
  constructor(def: MainslotDef) {
    super(def);
    this.cost = def.cost;
    this.echoStatsFn = this.constantStatsFn;
    this.constantStatsFn = undefined;
    this.wire();
  }
}

export interface WeaponDef extends GearDef {
  id: number;
  weaponType: WeaponType;
  tier?: Rarity;
}
export function refinements(build: (r: number, rank: string) => Weapon): Weapon[] {
  return [0, 1, 2, 3, 4].map((r) => { const w = build(r, ` R${r + 1}`); w.refinement = r + 1; return w; });
}
export class Weapon extends Gear {
  weaponType: WeaponType;
  tier: Rarity;
  refinement = 1;
  constructor(def: WeaponDef) {
    super(def);
    this.weaponType = def.weaponType;
    this.tier = def.tier ?? Rarity.Limited;
  }
}
