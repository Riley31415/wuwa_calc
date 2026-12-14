/**
 * The `Gear` class tree a kit declares its pieces with (`Buff`/`Debuff`/`Talent`/`Inherent`/`Sequence`/
 * `ResonanceMode`/the sonata sets/`Matrix`). Definitions only: what a piece does is the hooks it declares.
 */
import { Stat, Rarity, BuffTarget } from "./stats.js";
import type { EnemyStat, Tag } from "./stats.js";
import type { ActionField } from "./field.js";
import { ctx } from "../state/runtime.js";
import { queueOutro } from "../hooks/queue.js";
import { applyCurrent, applyTeam, applyEnemy, revokeCurrent } from "../hooks/stacks.js";
import { addStat, compileLines, payLines, frozenStacks } from "../hooks/statwrite.js";
import type { Resonator, Mainslot } from "./resonator.js";
// the one edge back up the stack: a Resonator's own combatStart banks its base stats through
// the ordinary API. Both names are function declarations, so the import cycle is inert at load.

/** One stat line as a kit writes it: `[stat, value]`, or `[stat, value, tag]` scoped to an
 *  element or damage type. On a piece of gear these are its constant stats; on a `Buff` they are
 *  what it contributes while held (see `BuffDef.stats`). */
export type StatLine = readonly [Stat | EnemyStat, number] | readonly [Stat | EnemyStat, number, Tag];
/** A condition read off the action being evaluated — `onGenre(Genre.Skill)`, `onType(Type.Basic)`,
 *  `onInflict(STATUS)` (context.ts), or any predicate over the kit API.
 *  `inflicts`: the trigger reads what the action put on the target (`onInflict`/`onApplied`), so
 *  its grant fires in whichever half of the press did the inflicting, cast or hit. */
export type Trigger = (() => boolean) & { inflicts?: boolean };
/** "On `on`, grant `stacks` of `buff`": to the wielder (`self`, the default), the team, the enemy
 *  (a `Debuff`), or `next` — published for whoever intros next (`queueOutro`). `stacks` may read
 *  the action (`() => applied(SHIELD)`). `buff` left out means the declaring Buff itself — a buff
 *  that stacks itself up on a trigger; a thunk (`() => LATER_BUFF`) reaches one declared further
 *  down the file. `onHit` grants after every hit lands, once its damage is dealt — a "when X hits /
 *  upon dealing Y DMG" clause; the default is the cast phase (updateBuffs). */
export interface Grant { on: Trigger; buff?: Buff | (() => Buff); stacks?: number | (() => number); to?: BuffTarget;
  onHit?: boolean }

export interface GearDef {
  /** Its own id: the game's, where the piece is one (a resonator, mainslot or weapon, which must
   *  name it), else one of ours, 0 where it has none. */
  id?: number;
  /** Unset on a hidden buff: a nameless one stays out of the held-buff popovers (engine
   *  machinery, a cooldown marker). A Gear whose display name is computed sets `toString` instead. */
  name?: string;
  /** Runs once, the moment this Gear is `equip()`-ped during team setup — never mid-fight.
   *  For anything that happens on entering combat, not on a specific cast (Phrolova's Octet:
   *  10 Aftersound the instant she's on the team, regardless of when she first acts). */
  combatStart?: () => void;
  /** The hit phase's first hook: what the hit *inflicts* — the enemy debuffs (Tune Shifting, the
   *  elemental Negative Statuses) and the shield marker (see status.ts) it puts up. Runs on every
   *  hit, ahead of `hitGlobal` and the stat phases — an action's own too; an infliction a press makes
   *  once goes on the hit that makes it (`BulletDef.updateDebuffs`). Never a stat. */
  updateDebuffs?: () => void;
  /** The cast's watcher over the whole team: same shape as `updateBuffs`, but run for this Gear
   *  whoever casts — every slot's own held gear, not just the caster's. What a self-held buff needs
   *  to react to a *teammate's* cast without being made team-wide (an Echo Skill cast anywhere on
   *  the team). Runs ahead of `updateBuffs`. Its hit-side twin is `hitGlobal`. */
  updateGlobal?: () => void;
  /** `updateGlobal` on the hit: run for this Gear whoever's hit lands, after every `updateDebuffs`,
   *  so what that hit inflicted (a teammate's Shifting, status or shield) is visible. */
  hitGlobal?: () => void;
  /** The cast phase: grant/revoke/queue/spend — never a stat contribution. Runs across every held
   *  Gear as the press is cast, after `updateGlobal`, the clock on the frame the press started. */
  updateBuffs?: () => void;
  /** A stat contribution that depends on nothing but what the action *is* — `addStat()` calls,
   *  plain or scoped to an element/type, and nothing else: no stacks, no gauges, no `casting()`
   *  or `applied()`, no reading another stat. The engine calls this once per distinct action
   *  tag-set a slot ever sees and caches the sum of every held Gear's own, so a weapon's base ATK
   *  or a substat spread costs nothing per action after the first. Anything conditional belongs
   *  in `applyStats` below, which runs every action. Contributes in the applyStats phase, ahead of
   *  every `applyStats`. */
  constantStats?: () => void;
  /** A flat stat contribution, on every hit. A cast runs no stat: what it banks is flat. */
  applyStats?: () => void;
  /** Reads a total applyStats() already built this action (an ER threshold, an HP fold). */
  convertStats?: () => void;
  /** Runs last of all, after this action's own energy/concerto/off-tune/forte have banked — the
   *  only phase that sees the gauges as the action actually leaves them. For machinery reacting to
   *  a gauge crossing a threshold rather than to the action itself: tunebreak.ts's own watcher
   *  fires the break from here, which is why the engine needs no idea the mechanic exists. Grant/
   *  revoke/queue only, never a stat — stats are long since resolved by now. Runs once the press
   *  ends — its animation, or its cut's commit frame plus the cut — after every hit it landed. */
  afterAction?: () => void;
  /** After each hit's damage and banking, beside the `onHit` grants: a reaction to the hit that
   *  pays from the next one on (Snowfall's crit off Liberation DMG). Never a stat. */
  afterHit?: () => void;
  /** Same shape as `convertStats`, one phase later — for a conversion that reads a stat *another*
   *  gear's convertStats() grants, which it would otherwise race (the roster runs the acting slot's
   *  own gear before team buffs, so a team buff's grant would land too late). Tune Strain's own
   *  payout is the case: it scales off Tune Break Boost, which Denia's Etched Colors hands the team
   *  from its own convertStats(). Runs last of all. */
  lateConvertStats?: () => void;
  /** How this Gear names itself wherever the report shows it — the source on every stat entry it
   *  contributes, and its row in the resonator popover. Defaults to its `name`, plus " xN" once
   *  it stacks; override for a Gear whose useful name isn't fixed (Shorekeeper's Stellarealm
   *  naming its own stage: "Inner Stellarealm" rather than "Stellarealm x2"; Jingran's HP folds
   *  naming how many 1000-HP steps they converted). Called with this Gear current, so `frozenStacks()`
   *  and the stat readers all work inside it.
   *  Named `display`, not `toString`: every plain object already inherits a `toString` from
   *  `Object.prototype`, so `def.toString` is never actually `undefined` when a kit leaves it
   *  unset — it silently reads as `Object.prototype.toString`, and Gear's own toString() below
   *  would call that instead of falling back to its default name, printing "[object Object]"
   *  everywhere. A same-named field can't tell "not provided" apart from "inherited". */
  display?: () => string;
  /** The field this Gear opens, for a Buff that *is* a field standing (rotation.ts's own
   *  `ActionField`): granting it is what puts the summon out, so the row that grants it is the row
   *  the report files the field's whole run of hits under. The hits name the same field on their
   *  own action. Nothing else in the engine reads it — a field is a report grouping, not a rule. */
  field?: ActionField | null;
  /** Flat, unconditional stat lines — the data form of `constantStats` (on a `Buff`, of
   *  `applyStats`, since a buff comes and goes). Both may be given; the lines land first. */
  stats?: StatLine[];
  /** What this Gear grants, and when: on the cast (after any closure `updateBuffs`), on the hit
   *  ahead of its damage (`onHit`), or — a trigger reading inflictions — wherever the inflicting was. */
  grants?: Grant[];
}

/** The six per-action phases a `Pool` sorts a held Gear's hooks into, in the order
 *  `evaluate()` runs them (updateGlobal is not one: it walks every slot's `globalHooks` instead). */
const PHASE_DEBUFFS = 1, PHASE_BUFFS = 2, PHASE_APPLY = 4, PHASE_CONVERT = 8, PHASE_LATE = 16, PHASE_AFTER = 32;
/** Not a phase of its own: constantStats contributes inside the applyStats phase, but it is
 *  listed like one so a `Pool` can hand `evaluate()` exactly the Gear that declares it. */
const PHASE_CONST = 64;
/** The hit's infliction-triggered grants, once every `updateDebuffs`/`hitGlobal` has landed. */
const PHASE_HIT_GRANTS = 128;
/** The `onHit` grants, after each hit's damage. */
const PHASE_ON_HIT = 256;
export const PHASE_COUNT = 9;
/** A Gear's two watchers over the whole team, as the pools hold it (`globalHooks`): one shape for every
 *  kind of Gear, so the walk over them reads no Gear itself. A side it has none of is undefined. */
export interface GlobalHook { gear: Gear; cast: (() => void) | undefined; hit: (() => void) | undefined }
/** A Gear with only a `hitGlobal` still sits in its pool's `globalHooks` through this stand-in. */
const NO_GLOBAL = (): void => {};

let nextGearId = 1;

/** Base for anything held, stacking or tracked per slot: kit passives, weapons, echoes and the resonator itself. */
export class Gear {
  name: string;
  /** How many stacks of this can be held at once. Only a `Buff` ever declares one (see `BuffDef`)
   *  — every other Gear is a single equipped piece, so 1. The field lives here rather than on
   *  Buff because the engine's own stack machinery (`addStack`/`setStacks`/`enemyMax`) reads it
   *  off a plain Gear: `equip()` puts a Resonator/weapon/echo onto a slot through exactly the
   *  same path a buff goes through. */
  maxStacks = 1;
  /** See `BuffDef.duration` — frames a grant of this stands for, 0 for unlimited. On Gear rather
   *  than Buff because a pool holds every kind of Gear and reads it off each entry it stamps. */
  duration = 0;
  durationFn?: (stacks: number) => number;
  /** The buffs that end with this one on its holder (`BuffDef.lostWith`). */
  lostWithThis: Gear[] = [];
  /** See `BuffDef.tick` — the cadence in frames, and what fires on it. */
  tickEvery?: () => number;
  tickFn?: (n: number) => void;
  /** See `BuffDef.tick.skipMotionStop`. */
  tickSkipsMotionStop = false;
  /** Whose off-field clock the tick runs on, for a window held by the team or the target
   *  (`coordinatedBuff`'s owner); a member's own gear runs on its holder's. */
  tickOwner?: () => Resonator;
  /** See `GearDef.field` — the field this Gear's own presence stands for, or null. */
  field: ActionField | null;
  combatStartFn?: () => void;
  updateDebuffsFn?: () => void;
  updateGlobalFn?: () => void;
  hitGlobalFn?: () => void;
  /** `updateGlobalFn`/`hitGlobalFn` as the pools hold them; null without either. */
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
  /** Which of the six per-action phases this Gear has a hook for, one bit each (see `PHASE_*`),
   *  fixed here since the hooks themselves are — a `Pool` reads this one field to sort a
   *  held Gear into its phase lists, rather than `evaluate()` probing six optional properties on
   *  every held Gear every action. */
  hookMask = 0;
  /** `GearDef.id`, 0 where it has none. */
  id: number;
  /** A small integer unique to this Gear — what a variant dry run hashes a mutation by, to tell
   *  whether it would have changed the fight (see `noteMutation()`). Engine-owned, unlike `id`. */
  engineId: number;
  /** A dense index the pools file this Gear under (`Pool.at`), handed out the first time any pool
   *  holds it; -1 until then. Engine-owned. */
  poolIdx = -1;
  /** The same six hooks by phase index (bit order of `PHASE_*`), for `runPhase()` to call one
   *  phase's hook without naming the field — only the phases set in `hookMask` are ever read. */
  hookFns: ((() => void) | undefined)[] = [];

  constructor(def: GearDef) {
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
    this.decl = { stats: def.stats ?? [], grants: def.grants ?? [] };
    // the data half compiles into the same hook slots the closures use, so the engine runs both alike
    if (def.stats?.length && !(this instanceof Buff)) {
      const lines = def.stats, own = def.constantStats;
      this.constantStatsFn = () => { for (const line of lines) addStat(line[0] as Stat, line[1], line[2]); own?.(); };
    }
    if (def.grants?.length) {
      const fire = (grants: Grant[]): void => {
        for (const g of grants) {
          if (!g.on()) continue;
          // no count: the buff's own (`Buff.stacksFor`)
          const n = typeof g.stacks === "function" ? g.stacks() : g.stacks;
          if (n !== undefined && n <= 0) continue;
          const buff = typeof g.buff === "function" ? g.buff() : g.buff ?? (this as unknown as Buff);
          if (g.to === BuffTarget.Team) applyTeam(buff, n);
          else if (g.to === BuffTarget.Enemy) applyEnemy(buff as Debuff, n);
          else if (g.to === BuffTarget.Next) queueOutro(buff);
          else applyCurrent(buff, n);
        }
      };
      // on-cast grants land in the cast phase, on-hit ones after each hit (`PHASE_ON_HIT`), and one
      // on an infliction wherever it was: a split press's cast, else its hit (`PHASE_HIT_GRANTS`)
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
          // with no hit of its own to come, the cast fires them itself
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
  /** What the data half of this Gear's def declared — kept for the engine to introspect. */
  decl: { stats: StatLine[]; grants: Grant[] };
  /** Its declared on-cast grants, fired wherever their triggers hold — for a status landing outside
   *  any press (queue.ts's `fireHeldGrants()`, a heal tick's). Unset without grants. */
  fireGrantsFn?: () => void;
  /** `hookMask`/`hookFns` off whatever hooks stand now — called once every compiled hook is in place. */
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
  /** Whether all this Gear does is its constant stats — no other hook, grant, clock or field: a run
   *  can stand one such piece in for another without its fight changing (teamrun.ts's variants). */
  get constantOnly(): boolean {
    return this.hookMask === PHASE_CONST && !this.combatStartFn && !this.globalEntry && !this.tickFn && !this.field;
  }
  /** "Name xN" for anything that stacks — by its own declared cap, or in fact: a debuff declared at 1
   *  can be standing at 2 or 3 once a kit's `maxStackIncrease()` raised the target's own ceiling
   *  (Tune Strain - Interfered under its responders), and that count is what the reader wants. */
  toString(): string {
    if (this.displayFn) return this.displayFn();
    // nameless gear is engine machinery, kept out of every buff list (evaluate.ts's `heldRosters`)
    if (!this.name) return "";
    const n = frozenStacks();
    return this.maxStacks > 1 || n > 1 ? `${this.name} x${n}` : this.name;
  }
}

/** A Buff is the only Gear that stacks, so it's the only one that can declare a ceiling — every
 *  other piece is either equipped once or cast once. Split out of `GearDef` so a Weapon/Mainslot/
 *  Sequence/Action def can't offer a `maxStacks` that nothing would ever raise past 1. */
export interface BuffDef extends GearDef {
  /** How many stacks this can be held at once; 1 (the default) for a plain on/off buff. Every
   *  grant path clamps to it, so a kit never has to check for overflow itself. For an enemy
   *  `Debuff` this is only the *base* ceiling — a kit can raise it for the fight with
   *  `maxStackIncrease()` (see `State.enemyMax`). */
  maxStacks?: number;
  /** `stats` multiplied by the held stack count. */
  perStack?: boolean;
  /** `stats` pay only while this holds (`() => isActive()`, say). */
  when?: Trigger;
  /** "Lost on switching out": revoked by the action that takes its holder off field — before that
   *  action pays (`lostOnSwap()`). */
  lostOnSwap?: boolean;
  /** How long this stands once granted, in frames at 60 a second (`60 * 30` for thirty seconds).
   *  Every grant refreshes it, and it is dropped ahead of the first action that starts at or past
   *  its end (evaluate.ts's expiry pass). 0, the default, is unlimited. Independent of `lostWith`:
   *  whichever comes first ends the buff. A function is read at each grant, after the stacks have
   *  landed and with the count it landed on, for a length that depends on the moment ("extended
   *  to 30s at max stacks", a window whose stacks are its seconds). */
  duration?: number | ((stacks: number) => number);
  /** A state that only stands inside another (a window inside a stance): it ends whenever that
   *  buff ends on the same holder, so a cast needing both requires this one alone. */
  lostWith?: Gear;
  /** A clock of the buff's own: `fire` runs every `every` frames of fight time it stands, with
   *  the tick's ordinal since the grant, on whichever action's press carries the clock past it —
   *  a field's summons, a status's own damage, a stack gained every 0.2s. Fired as the clock
   *  advances (state.ts's `runTicks()`), with the "current" pointers on the holder for a member's
   *  own buff and on whoever is acting for the team's and the enemy's. `every` as a function is
   *  read each span, and 0 from it holds the clock still for that span (a dance that pauses while
   *  its owner is on field). A refresh does not restart the cadence. */
  tick?: { every: number | (() => number); fire: (n: number) => void; skipMotionStop?: boolean };
  /** See `Gear.tickOwner`. */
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
      this.tickFn = def.tick.fire;
      this.tickSkipsMotionStop = !!def.tick.skipMotionStop;
      this.tickOwner = def.tickOwner;
    }
    if (def.stats?.length) {
      const lines = compileLines(def.stats), when = def.when, perStack = !!def.perStack;
      const pay = (): void => {
        if (when && !when()) return;
        payLines(lines, perStack, perStack ? frozenStacks() : 1);
      };
      const own = def.applyStats;
      this.applyStatsFn = own ? () => {
        pay();
        own();
      } : pay;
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
  /** Held only by the team: a game row whose FormationPolicy hands it to every member (gamebuff.ts). */
  teamOnly = false;
  /** The stacks a grant naming no count adds over the `held` ones: 1, or a game row's own. */
  stacksFor(_held: number): number { return 1; }
  /** Whether a grant may land at all, the granter current: a game row's application requirements. */
  admits(): boolean { return true; }
  /** Runs once a grant has landed, the granter current: a game row's snapshot. */
  granted(): void {}
}
export class Debuff extends Buff {}
/** A resonator's own stat-tree Talents bonus — one per kit, always equipped. */
export class Talent extends Gear {}
/** One of a resonator's two Inherent Skill slots — an always-equipped piece. A flat unconditional
 *  stat it grants lives directly in its own applyStats(); a conditional/stacking payout it triggers
 *  stays a separate Buff, granted from this piece's own updateBuffs(). */
export class Inherent extends Gear {}
/** One resonance-chain sequence node (S1-S6) — a loadout can carry up to six. */
export class Sequence extends Gear {}

/** The resonance-chain level a resonator's build is costed at with that role's Sequences box shut
 *  — the baseline every other level is compared against. See `Tier` for why each is what it is.
 *  Capped by however many nodes the loadout actually declares. */
export const baseSequence = (r: Resonator): number =>
  ({ [Rarity.Limited]: 0, [Rarity.FreeS0]: 0, [Rarity.FreeS6]: 6, [Rarity.FreeS2]: 2 })[r.tier];

/** A resonator's own Resonance Mode — a fixed stance a loadout commits to for the whole fight
 *  (Lucilla's Echo/Glacio Chafe split), not something toggled mid-rotation. Other pieces of that
 *  kit read `isHeld()` on the specific mode equipped, same as checking a Sequence. */
export class ResonanceMode extends Gear {}
/** A resonance-chain level, S0 to S6 — what a loadout's rotation map is keyed by. */
export type SequenceLevel = 0 | 1 | 2 | 3 | 4 | 5 | 6;
export interface SetDef extends GearDef {
  /** Every echo of the set that can be its mainslot: all its 4-costs, and the 3-costs a kit wears.
   *  A thunk reaches one declared further down the file. */
  echoes: Mainslot[] | (() => Mainslot[]);
}
/** A set's `echoes`, read where a thunk names them. */
const echoesOf = (def: SetDef): (() => Mainslot[]) => {
  const echoes = def.echoes;
  return typeof echoes === "function" ? echoes : () => echoes;
};
/** An echo sonata set's 2-piece bonus — worn on its own beside a 3pc/1pc set, or carried along by
 *  its own set's 5pc (see `Sonata`). */
export class Sonata2pc extends Gear {
  private readonly echoesFn: () => Mainslot[];
  constructor(def: SetDef) { super(def); this.echoesFn = echoesOf(def); }
  get echoes(): Mainslot[] { return this.echoesFn(); }
}
export interface SonataDef extends GearDef {
  /** The set's own 2-piece bonus — five of a set is always two of it too, so the 5pc equips this
   *  alongside itself rather than a loadout having to name it separately. */
  sonata2pc: Sonata2pc;
}
/** An echo sonata set's 5-piece bonus, its own 2pc riding along. Its echoes are its 2pc's. */
export class Sonata extends Gear {
  sonata2pc: Sonata2pc;
  constructor(def: SonataDef) { super(def); this.sonata2pc = def.sonata2pc; }
  get echoes(): Mainslot[] { return this.sonata2pc.echoes; }
}
/** A 3-piece set (Septimont's) — worn beside one ordinary 2pc. */
export class Sonata3pc extends Gear {
  private readonly echoesFn: () => Mainslot[];
  constructor(def: SetDef) { super(def); this.echoesFn = echoesOf(def); }
  get echoes(): Mainslot[] { return this.echoesFn(); }
}
/** A 1-piece set (Shadow of Shattered Dreams) — worn beside two ordinary 2pcs. */
export class Sonata1pc extends Gear {
  private readonly echoesFn: () => Mainslot[];
  constructor(def: SetDef) { super(def); this.echoesFn = echoesOf(def); }
  get echoes(): Mainslot[] { return this.echoesFn(); }
}
/** A resonator's own Matrix — equipped only in Matrix Mode. */
export class Matrix extends Gear {}

/**
 * Matrices — one optional piece per kit, worn only in Matrix Mode (the comparison table's own
 * box; see loadout.ts's `Loadout.matrix`). Matrix Mode itself already hands every resonator a flat
 * +20% total DMG, so a Matrix's own "deal 25% more total DMG" is worth (1.20 + 0.25) / 1.20 over
 * that baseline, not a full 1.25x — which is `pct / 1.2` as an additive Total Damage stat: 20.83%
 * for a 25% Matrix, 16.67% for a 20% one. Teams without a single Matrix are left exactly as they
 * were, since the baseline cancels out of every comparison.
 */

/** `<resonator>: Matrix` — `totalDmg` is the listed "deal N% more total DMG", rebased onto Matrix
 *  Mode's own +20%. Anything else the Matrix does (a Liberation-triggered team buff) goes in `def`.
 *  0 is for a Matrix carrying no total-DMG line at all (Lucy's Function Cracking, which is only its
 *  own effect): worth (1.20 + 0) / 1.20 over the baseline, i.e. nothing, and contributed as nothing
 *  rather than as a 0 the report would carry a row for. */
export const matrix = (resonator: string, totalDmg: number, def: Omit<GearDef, "name"
  | "constantStats"> = {}): Matrix =>
  new Matrix({
    name: `${resonator}: Matrix Buff`,
    constantStats: () => { if (totalDmg) addStat(Stat.TotalDmg, totalDmg / 1.2); },
    ...def,
  });

