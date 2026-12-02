/** `Loadout` and `EchoLoadout`: the weapons, echoes and rotation one resonator's builds choose from. */
import type { Echoes } from "../../echoes/echoes.js";
import type { MainstatBuild } from "../../echoes/mainstats.js";
import type { ErSpread, Spread } from "../../echoes/substats.js";
import { Sonata } from "./gear.js";
import type { Sonata3pc, Sonata1pc, Sonata2pc, Gear, SequenceLevel, Sequence, ResonanceMode } from "./gear.js";
import type { Mainslot, Resonator, Weapon } from "./resonator.js";
import type { Rotation } from "./rotation.js";

/** One echo choice — a mainslot plus one of the three shapes five echoes can make: a 5pc (its
 *  2pc implied), a 3pc + 2pc, or a 1pc + 2pc + 2pc. `sets` is the shape as a build reads it, one
 *  entry per set actually named — what the comparison table and gear hover list, a line each —
 *  while `pieces()` is the mainslot and every set equipped, the 5pc's own 2pc included. A loadout's
 *  `Echoes` names a list of these (most kits just the one); the comparison table runs every
 *  weapon×echo combination its loadout allows, not just one hardcoded pick. */
export class EchoLoadout {
  mainslot: Mainslot;
  sonata: Sonata | Sonata3pc | Sonata1pc;
  sets: (Sonata | Sonata3pc | Sonata2pc | Sonata1pc)[];
  /** The resonators a team must field one of for this pick to be tried in it; none = any team. */
  prerequisite: Resonator[] = [];
  constructor(mainslot: Mainslot, sonata: Sonata);
  constructor(mainslot: Mainslot, sonata: Sonata3pc, pc2: Sonata2pc);
  constructor(mainslot: Mainslot, sonata: Sonata1pc, pc2a: Sonata2pc, pc2b: Sonata2pc);
  constructor(mainslot: Mainslot, sonata: Sonata | Sonata3pc | Sonata1pc, ...pc2: Sonata2pc[]) {
    this.mainslot = mainslot;
    this.sonata = sonata;
    this.sets = [sonata, ...pc2];
    if (!this.sets.some((s) => s.echoes.includes(mainslot))) {
      throw new Error(`${mainslot.name} is no echo of ${this.sets.map((s) => s.name).join(" or ")}`);
    }
  }
  /** The distinct 4-cost echoes its sets offer between them: how many 4-cost slots a build can fill.
   *  One listed by two of its sets is still one echo. */
  get fours(): number {
    return (this.foursMade ??= new Set(this.sets.flatMap((s) => s.echoes).filter((e) => e.cost === 4)).size);
  }
  private foursMade?: number;
  pieces(): Gear[] {
    return [this.mainslot, ...this.sets, ...(this.sonata instanceof Sonata ? [this.sonata.sonata2pc] : [])];
  }
  /** Only tried in a team fielding one of `resonators`: a pick whose payoff is a teammate's kit. */
  requires(...resonators: Resonator[]): this {
    this.prerequisite = resonators;
    return this;
  }
  fits(team: Resonator[]): boolean {
    return !this.prerequisite.length || this.prerequisite.some((r) => team.includes(r));
  }
}
/** Whose loadout each id is, as they are built: an id names one loadout (a team code reads it back). */
const LOADOUT_OWNERS = new Map<number, Resonator>();
/** Everything a `Loadout` is built from, labeled — see the class itself for what each field is.
 *  `sequences` is the resonance chain S1 up, as many nodes as the kit actually declares: six for
 *  anything that isn't a limited 5-star (see `Tier`), left unset for most limited kits. `mode` is
 *  for the rare kit built around a Resonance Mode (Lucilla, Lynae). */
export interface LoadoutDef {
  /** This build's own id: its resonator's game id x10 plus its place among that kit's loadouts,
   *  from 1 (13121 Suoming's first). Never reused — a team code names a loadout by it. */
  id: number;
  resonator: Resonator;
  /** Each entry is either a weapon's whole five-refinement list (see `refinements()`) — run at R1
   *  unless that resonator's Refines are compared, when every rank gets a row — or one rank
   *  picked out of it (`MARCATO[4]`), which is then the only rank the build ever runs. */
  weapons: (Weapon | Weapon[])[];
  /** The set picks, main-stat builds and substat spreads, and the five echoes each combination makes
   *  (echoes/echoes.ts). The run picks a spread's ER tier off the member's own ER requirement. */
  echoes: Echoes;
  /** One rotation for every sequence level, or a map from the level a rotation takes over at to
   *  that rotation — `{ 0: base, 3: withStrawCape }` — S0 always named; a level not named runs the
   *  nearest one declared below it. */
  rotation: Rotation | Partial<Record<SequenceLevel, Rotation>>;
  sequences?: Sequence[];
  mode?: ResonanceMode;
  /** The Energy Regen the character screen must show at least, whatever the rotation's own bar asks
   *  — a kit whose kit text scales off ER (Shorekeeper's 240%). Folded into the ER requirement. */
  minEr?: number;
  /** The Crit Rate the character screen must show at least (Qiuyuan's 65%). A build short of it is
   *  dropped like one whose bar never fills. */
  minCritRate?: number;
  /** Draw this build's peeb as its `_alt` picture (images/peebs/<id>_alt.png). */
  useAltIcon?: boolean;
}
/** A resonator's real build — every resonator file's own `_LOADOUT` export is one of these, not a
 *  loose array, so a loadout has to actually name every viable weapon and echo choice, not just
 *  hand over "some Gear" (see `LoadoutDef`). Forte Circuit logic lives directly on each
 *  resonator's own Resonator definition, not a separate loadout slot — and so do the stat-tree
 *  Talents and both Inherent Skills, which are the kit itself rather than anything a build picks.
 *
 *  `weapons`/`echoLoadouts`/`mainstats` are lists, not a single pick: the comparison table runs every
 *  combination of them (crossed with every other member's own combinations too — see index.ts's
 *  own `runTeam()`), one row per combo, rather than this file committing to just one. The
 *  `rotation` lives here too now, not a separate export — the scheduler reads its chains and
 *  decides whose turn it is (rotation.ts). */
export class Loadout {
  /** `LoadoutDef.id`. */
  id: number;
  resonator: Resonator;
  /** The rank of each listed weapon this build runs by default — the first of its `refinements`
   *  entry: R1 for a whole list, the one rank given for a single weapon. */
  weapons: Weapon[];
  /** Per listed weapon, every rank a Refines compare may run it at (`LoadoutDef.weapons`). */
  refinements: Weapon[][];
  echoes: Echoes;
  /** This build's whole rotation, already compiled into the up-to-three action chains the
   *  scheduler schedules — start of combat, opener, and the Intro chain every visit after
   *  (rotation.ts). One field, not an opener/loop pair: the chains share a body, so splitting
   *  them across two lists only ever duplicated it. Every distinct one this build declares, for
   *  whoever has to check them all (teams.ts's playability pass); `rotationAt()` picks per level. */
  rotations: Rotation[];
  /** The lowest chain level this build declares a rotation for: below it there is none, so a
   *  build at a lower level has no rows (solver.ts's `sequenceLevels()`). */
  minSequence: number;
  private readonly rotationByLevel: (Rotation | null)[];
  /** This loadout's own resonance-chain nodes, S1 first — as many as it actually declares, which
   *  is six for anything a build is costed above S0 at (see `Tier`) and none for most
   *  limited kits. */
  sequences: Sequence[];
  mode?: ResonanceMode;
  /** See `LoadoutDef.minEr` / `minCritRate`; 0 where the kit names none. */
  minEr: number;
  minCritRate: number;
  /** See `LoadoutDef.useAltIcon`. */
  useAltIcon: boolean;

  constructor(def: LoadoutDef) {
    // the same kit built again on a Resonator of its own (the clones tool's copies) may reuse the id
    const owner = LOADOUT_OWNERS.get(def.id);
    if (owner && (owner === def.resonator || owner.id !== def.resonator.id)) throw new Error(
      `${def.resonator.name}: loadout id ${def.id} is already ${owner.name}'s — every loadout takes its own`);
    LOADOUT_OWNERS.set(def.id, def.resonator);
    this.id = def.id;
    this.resonator = def.resonator;
    this.refinements = def.weapons.map((w) => (Array.isArray(w) ? w : [w]));
    this.weapons = this.refinements.map((w) => w[0]!);
    this.echoes = def.echoes;
    if (this.echoLoadouts.every((e) => e.prerequisite.length)) throw new Error(
      `${def.resonator.name}: every echo pick has a prerequisite, so some team could try none`);
    for (const e of this.echoLoadouts) {
      if (!this.mainstats.some((m) => this.echoes.fits(e, m)))
        throw new Error(`${def.resonator.name}: no main-stat build fits ${e.sets.map((s) => s.name).join(" + ")} `
          + `on ${e.mainslot.name}`);
    }
    // a bare Rotation carries an Intro chain; a level map never does. A level takes the nearest
    // declared rotation below it, and the levels under the lowest declared one have none
    const declared: Partial<Record<SequenceLevel, Rotation>> = "mains" in def.rotation ? { 0: def.rotation as Rotation }
      : def.rotation as Partial<Record<SequenceLevel, Rotation>>;
    this.rotationByLevel = [];
    for (let n = 0; n <= 6; n++)
      this.rotationByLevel[n] = declared[n as SequenceLevel] ?? this.rotationByLevel[n - 1] ?? null;
    this.minSequence = this.rotationByLevel.findIndex(Boolean);
    if (this.minSequence < 0) throw new Error(`${def.resonator.name}: a loadout's rotation map declares no rotation`);
    this.rotations = [...new Set(this.rotationByLevel.filter((r): r is Rotation => r !== null))];
    for (const r of this.rotations) if (r.error) throw new Error(`${def.resonator.name}: ${r.error.message}`);
    this.sequences = def.sequences ?? [];
    this.mode = def.mode;
    this.minEr = def.minEr ?? 0;
    this.minCritRate = def.minCritRate ?? 0;
    this.useAltIcon = def.useAltIcon ?? false;
  }

  /** The set picks, main-stat builds and substat spreads, as `echoes` holds them. */
  get echoLoadouts(): EchoLoadout[] { return this.echoes.sets; }
  /** Every main-stat build this loadout is willing to run (see mainstats.ts's own
   *  `mainstatOptions()`) — a list for the same reason `weapons`/`echoLoadouts` are, the table
   *  runs one row per combination. A pure support names just the one. */
  get mainstats(): MainstatBuild[] { return this.echoes.mainstats; }
  get substat(): ErSpread { return this.echoes.substat; }
  get highSubstat(): ErSpread { return this.echoes.highSubstat; }
  /** Whether set pick `echo` can be worn over main-stat build `mainstat`, both indices (`Echoes.fits`). */
  fits(echo: number, mainstat: number): boolean {
    return this.echoes.fits(this.echoLoadouts[echo]!, this.mainstats[mainstat]!);
  }

  /** The rotation a build at `sequenceLevel` runs: the one declared for that level, else the
   *  nearest declared below it. */
  rotationAt(sequenceLevel: number): Rotation {
    const r = this.rotationByLevel[Math.min(6, sequenceLevel)];
    if (!r) throw new Error(`${this.resonator.name} declares no rotation below S${this.minSequence}`);
    return r;
  }

  /** The substat piece this build wears: the tier `erRolls` asks for. ChemX32 carries its single
   *  ER roll whatever the bar costs — it is one of the eight the spread does not name. The high
   *  spread spends that slot on the sixth stat instead where the Liberation costs nothing. */
  spread(highSubs: boolean, erRolls: number): Spread {
    if (!highSubs) return this.substat.at(erRolls);
    return this.resonator.maxEnergy ? this.highSubstat.at(erRolls) : (this.highSubstat.noEr ?? this.highSubstat.at(0));
  }

  /** Every piece for one specific weapon/echo/main-stat/sequence-level combo, flattened into the
   *  plain array `equip()` actually walks — the order matches how each resonator file's own loadout
   *  comment already reads (resonator, talent, both inherents, weapon, echoes, mainstat/substat,
   *  sequences, mode). `sequenceLevel` is how many nodes are actually held, S1 up: 0 for a build at
   *  S0, 6 for the full chain — the comparison table runs one row per level so the gain from each
   *  can be read off (see index.ts's own combos). `matrix` is whether Matrix Mode is on — the
   *  piece only goes on when it is *and* this resonator has one. `highSubs` swaps the substat
   *  piece for the high-investment one (that role's own box); `erRolls` is how many ER rolls this
   *  member's rotation turned out to need, which picks the ChemX32 tier. */
  pieces(weapon: Weapon, echo: EchoLoadout, mainstat: MainstatBuild, sequenceLevel: number, matrix = false,
      highSubs = false, erRolls = 1): Gear[] {
    const r = this.resonator;
    return [
      r, r.talent, r.inherent1, r.inherent2,
      weapon, ...this.echoes.pieces(echo, mainstat, this.spread(highSubs, erRolls)),
      ...this.sequences.slice(0, sequenceLevel),
      this.mode,
      matrix ? r.matrix : undefined,
    ].filter((g): g is Gear => g != null);
  }
}
