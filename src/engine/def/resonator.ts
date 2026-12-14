/** The equipped pieces with data of their own: `Resonator`, `Mainslot`, `Weapon`. */
import { bodyPresses } from "./body.js";
import type { Action } from "./action.js";
import { addStat } from "../hooks/statwrite.js";
import { Gear } from "./gear.js";
import type { GearDef, Matrix, Talent, Inherent } from "./gear.js";
import { ctx } from "../state/runtime.js";
import { Rarity, FULL_CONCERTO, Stat, Input, Body } from "./stats.js";
import type { Attribute, WeaponType } from "./stats.js";
import type { GameTag } from "./gamebuff.js";

export interface ResonatorDef extends GearDef {
  /** The game's own id (nanoka's links, encore's `Id`): 1205 Changli. 0 only on the Tune Break dummy. */
  id: number;
  /** The patch this resonator first released in, +0.05 for a second-half banner (Roccia 2.05). Every real resonator
   *  names one; only the enemy dummy has none. */
  release?: number;
  /** Another name the page's search finds them by ("Yangyang: Xuanling"), never shown anywhere. */
  altName?: string;
  matrix?: Matrix;
  element: Attribute;
  /** The body type their animations are built on, which sets their dash and successful dodge (body.ts). Every real
   *  resonator names one; only the enemy dummy has none. */
  body?: Body;
  /** Another body a buff puts them in, whose dashes and dodges they have while it is held, theirs only without. */
  forms?: readonly { buff: Gear; body: Body }[];
  /** The gameplay tags they hold of themselves, which game rows read (gamebuff.ts): a Rover's PROTAGONIST. */
  tags?: readonly GameTag[];
  /** This kit's own stat-tree Talents bonus and both Inherent Skills — part of the resonator
   *  rather than of any one build, since every build runs the same three. Each stays its own piece
   *  of Gear so the report can trace a stat back to which of them granted it. Optional only for
   *  the enemy dummy (`enemy` below), which is no kit; every real resonator names all three, and
   *  the constructor throws if one is missing. */
  talent?: Talent;
  inherent1?: Inherent;
  inherent2?: Inherent;
  /** Which of the five weapon categories this resonator wields — decides which weapon files
   *  (src/weapons/) their loadout can actually equip. */
  weapon: WeaponType;
  /** The Energy bar's ceiling, which the Liberation that pays for it spends as its own
   *  `castEnergy` (-12500 for 125). 0, the default, is for a kit whose Liberation genuinely costs
   *  no Resonance Energy at all (Phrolova, Lucilla), not "not yet filled in". The bar banks past it
   *  freely, like every gauge (gauges.ts's `bank`). */
  maxEnergy?: number;
  /** What one unit each forte gauge is held in reads as (`forteN` and every figure around it are
   *  whole numbers in those units): 1 by default, 0.01 for a gauge kept in hundredths. One number
   *  for every gauge, or one per gauge. */
  forteScale?: number | [number, number, number, number, number];
  /** The cap on each forte gauge — Suoming's 800 Delusion, Hsin's 100 Answering Heart — declared
   *  once here, like `maxEnergy`. A gauge banks past it freely; the cap only bites when a cast
   *  spends from it, which starts from the cap rather than the overrun (evaluate.ts). Below 0
   *  after a spend is flagged red in the report. Every gauge a kit uses declares one. */
  maxForte1?: number;
  maxForte2?: number;
  maxForte3?: number;
  maxForte4?: number;
  maxForte5?: number;
  /** This resonator's own colour — the comparison table's member column, row wash, and gear/
   *  damage popovers all key off it, read straight off the Resonator rather than re-declared per
   *  team in index.ts. */
  color: string;
  /** Every press of the kit, each on its `input`: what a search walks and a marker picks from (the valid
   *  Intro, dodge, jump, Tune Break, Outro). Its own on an input replace `defaultActions` there. */
  actions?: Action[];
  /** A wait the resonator handing this one the field must play before `next` (the arrival's first
   *  cast; an Outro asks with the Intro) — Phrolova's Hecate. Asked again after it; null goes ahead. */
  holdBefore?: (next: Action) => Action | null;
  /** Made to leave the field by a teammate (Augusta's Everbright Protector, `sendOthersOff()`):
   *  whatever this resonator still has going beside the fight ends, hits already out landing. */
  sentOff?: () => void;
  /** The enemy's own: the break that could come out behind `behind` on this frame (every gate but
   *  the press's priority, which the watch reads), null for none. Only reads. */
  breakFor?: (behind: Action) => Action | null;
  /** The enemy's own: the break the watch cut for, queued to play ahead of the rotation's next step. */
  takeBreak?: () => void;
  /** How hard this resonator is to own, which is what sets the resonance-chain level their build
   *  is costed at — see stats.ts's own `Tier` and `baseSequence()`. Unset means `Tier.Limited`. */
  tier?: Rarity;
  /** The one Resonator that is the enemy rather than a member (tunebreak.ts's Tune Break): it is
   *  `equipEnemy()`-ped onto `State.enemy`, and carries none of the four starting stats every real
   *  resonator gets — those would land in the enemy pool and pay into every action. */
  enemy?: boolean;
  /** The enemy's own off-tune ceiling (tunebreak.ts), held the way a member holds `maxEnergy`. */
  maxOfftune?: number;
}
/** Each weapon class's Tune Break, set by tunebreak.ts (kit-side): listed only where a kit has none of its own. */
export const DEFAULT_PRESSES: { tuneBreak: ((weapon: WeaponType) => Action) | null } = { tuneBreak: null };
/** A resonator: a Gear like any other, plus its own
 *  name/element/weapon type/colour/intro-choice, and the three pieces every build of it runs
 *  regardless — the stat-tree Talents (e.g. `"Phrolova: Talents"`) and both Inherent Skills. Each
 *  of those stays a separate piece of Gear rather than being folded into this one's own
 *  `constantStats`, so the report still names which of them a stat came from. */
export class Resonator extends Gear {
  element: Attribute;
  weapon: WeaponType;
  /** `ResonatorDef.body`: the enemy dummy's is FemaleM, never read. */
  body: Body;
  /** `ResonatorDef.forms`, none where it names none. */
  forms: readonly { buff: Gear; body: Body }[];
  /** `ResonatorDef.tags`, none where it names none. */
  tags: readonly GameTag[];
  /** `ResonatorDef.release`; 0 on the enemy dummy. */
  release: number;
  /** `ResonatorDef.altName`: searched, never shown. */
  altName?: string;
  /** Undefined only on the enemy dummy — see `ResonatorDef`. */
  talent?: Talent;
  inherent1?: Inherent;
  inherent2?: Inherent;
  /** This kit's Matrix, if it has one — worn only when the table's Matrix Mode box is on
   *  (`Loadout.pieces()`), and the resonator's own the way their Talents are. */
  matrix?: Matrix;
  maxEnergy: number;
  /** Every resonator's Concerto ceiling, the full bar. */
  maxConcerto = FULL_CONCERTO;
  /** `maxForte1`-`maxForte5` as one array, indexed the way `TeamMember.forte` is. */
  maxForte: [number, number, number, number, number];
  /** Every cap of a member's own bars in one array — energy, concerto, forte 1-5 — the way a
   *  cast's condition and `bankBar` index them. */
  caps: readonly number[];
  maxOfftune: number;
  forteScale: [number, number, number, number, number];
  color: string;
  /** `ResonatorDef.actions`: every press of the kit's own. */
  actions: readonly Action[];
  holdFn?: (next: Action) => Action | null;
  sentOff?: () => void;
  breakFor?: (behind: Action) => Action | null;
  takeBreak?: () => void;
  tier: Rarity;
  constructor(def: ResonatorDef) {
    super({
      ...def,
      // The four every resonator in the game starts with, applied here so no kit has to restate
      // them: 5% Crit. Rate, 150% Crit. DMG, 100% Energy Regen and a 100% Off-Tune Buildup Rate.
      // Off-tune is the one worth spelling out — the rate is a plain multiplier on what a cast
      // banks (see `evaluate()`), so 100 is the neutral baseline the way 100% ER is, and a kit
      // granting "+50% Buildup Rate" (Mornye's Syntony Field) adds 50 on top of it for x1.5.
      // A kit's own constantStats runs after, so its Base HP/ATK/DEF and anything else land on top.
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
        // the enemy member is nameless until its resonator lands: the bucket the break's damage
        // reports under, and the hue it wears, are read off it from then on
        if (def.enemy) ctx.slot!.name = this.name;
        // the Energy bar starts a fight already filled: the opening Liberation is free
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
    this.tags = def.tags ?? [];
    this.altName = def.altName;
    if (!def.enemy && (!def.talent || !def.inherent1 || !def.inherent2)) {
      throw new Error(`${def.name}: a resonator names its Talents and both Inherent Skills`);
    }
    this.talent = def.talent;
    this.matrix = def.matrix;
    this.inherent1 = def.inherent1;
    this.inherent2 = def.inherent2;
    this.maxEnergy = def.maxEnergy ?? 0;
    this.maxForte = [def.maxForte1 ?? 0, def.maxForte2 ?? 0, def.maxForte3 ?? 0, def.maxForte4 ?? 0, def.maxForte5 ??
      0];
    this.caps = [this.maxEnergy, this.maxConcerto, ...this.maxForte];
    this.maxOfftune = def.maxOfftune ?? 0;
    const scale = def.forteScale ?? 1;
    this.forteScale = Array.isArray(scale) ? scale : [scale, scale, scale, scale, scale];
    this.color = def.color;
    // a def typed loosely would drop an old resolver unread
    for (const k of ["intro", "dodge", "airDodge", "jump", "tuneBreak", "swapIn", "swapInAir"]) {
      if (k in def) throw new Error(
        `${def.name}: \`${k}\` is gone — list the presses in \`actions\`, each picked by its \`valid\``);
    }
    if (!def.enemy && !def.actions?.length)
      throw new Error(`${def.name}: a resonator lists its presses in \`actions\``);
    this.actions = def.actions ?? [];
    for (const a of this.actions) {
      if (a.input === Input.Background)
        throw new Error(`${def.name}: ${a.name} is listed in actions but declares no input`);
    }
    this.holdFn = def.holdBefore;
    this.sentOff = def.sentOff;
    this.breakFor = def.breakFor;
    this.takeBreak = def.takeBreak;
    this.tier = def.tier ?? Rarity.Limited;
  }
  /** The presses every resonator makes without listing them: their weapon class's Tune Break and their body's
   *  plain presses (`bodyPresses()`), with each form's behind its buff. */
  get defaultActions(): readonly Action[] {
    if (this.defaults) return this.defaults;
    const lacks = this.forms.map((f) => f.buff);
    return (this.defaults = [...(DEFAULT_PRESSES.tuneBreak ? [DEFAULT_PRESSES.tuneBreak(this.weapon)] : []),
      ...bodyPresses(this.body, lacks.length ? { lacks } : undefined),
      ...this.forms.flatMap((f) => bodyPresses(f.body, { holds: f.buff }))]);
  }
  private defaults?: readonly Action[];
  /** Their presses on `input`, the kit's own and the defaults in one list, highest `inputPriority` first (stable);
   *  the weapon's Tune Break only where the kit lists none of its own. */
  inputActions(input: Input): readonly Action[] {
    let out = this.byInput.get(input);
    if (!out) {
      const own = this.actions.filter((a) => a.input === input);
      const ownBreak = input === Input.TuneBreak && own.length > 0;
      const all = [...own, ...(ownBreak ? [] : this.defaultActions.filter((a) => a.input === input))];
      this.byInput.set(input, (out = all.sort((a, b) => b.inputPriority - a.inputPriority)));
    }
    return out;
  }
  private readonly byInput = new Map<Input, readonly Action[]>();
}

export interface MainslotDef extends GearDef {
  /** The game's own echo id (nanoka's links, encore's `Id`), the base 6000xxx one. */
  id: number;
  /** The echo's cost: which of the build's echoes it is, and so which main stat it wears. */
  cost: 4 | 3;
}
/** A mainslot echo: the piece held by whoever equips it. Every build equips exactly one. Its cast is
 *  an Action of its own that names it (`ActionDef.mainslot`, echoes/echo.ts), playing only while
 *  it is worn. */
export class Mainslot extends Gear {
  cost: 4 | 3;
  /** Its presses, as its wearer makes them (echoes/echo.ts's `EchoAction` lists each): `Input.Echo`. */
  readonly actions: Action[] = [];
  /** Its constant stats, run by the build's echo it is (echoes/echoes.ts); the mainslot itself
   *  carries none. */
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
  /** The game's own weapon id (nanoka's links, encore's `Id`): 21010016 Verdant Summit. */
  id: number;
  /** Which of the five weapon categories this is — must match the wielder's own `Resonator.weapon`. */
  weaponType: WeaponType;
  /** How the weapon is come by, the same three tiers a resonator has (stats.ts's own `Tier`):
   *  `Limited` a signature, `Standard` one of the permanent 5-stars (Stormy Resolution and the
   *  new standard set), `Free` a 4-star anyone can craft — Ceaseless Aria, Bloodpact's Pledge.
   *  Every tier runs at R1 unless a loadout names a higher rank outright (`LoadoutDef.weapons`).
   *  Unset means `Tier.Limited`.
   *  The comparison table's own Allow R1 MDPS/Supports checkboxes key off it: unchecked restricts
   *  that role to the non-limited tiers, on the assumption a signature is only ever owned at R1. */
  tier?: Rarity;
}
/** All five refinements of one weapon, R1 first. `build` is called once per rank with `r` 0-4 and
 *  reads its own numbers off five-entry lists (`[12, 15, 18, 21, 24][r]`); every buff the weapon
 *  grants is built inside the same call, so each rank carries its own instances and a team buff
 *  pays the applier's rank. `rank` is the " R3" every name in that call ends with, weapon and
 *  buffs alike, so the table and the buff lists say which rank is being run. */
export function refinements(build: (r: number, rank: string) => Weapon): Weapon[] {
  return [0, 1, 2, 3, 4].map((r) => { const w = build(r, ` R${r + 1}`); w.refinement = r + 1; return w; });
}
/** A weapon: gear that also carries which of the five categories it belongs to. Every top-level
 *  weapon export in src/weapons/ is one of these, not a plain Gear — the secondary proc buffs a
 *  weapon grants (Ad Veritatem, Panorama, etc.) stay plain Buff. */
export class Weapon extends Gear {
  weaponType: WeaponType;
  tier: Rarity;
  /** Which rank this instance is, 1-5 — stamped by `refinements()`. */
  refinement = 1;
  constructor(def: WeaponDef) {
    super(def);
    this.weaponType = def.weaponType;
    this.tier = def.tier ?? Rarity.Limited;
  }
}
