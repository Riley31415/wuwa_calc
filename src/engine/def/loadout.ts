import type { Echoes } from "../../echoes/echoes.js";
import type { MainstatBuild } from "../../echoes/mainstats.js";
import type { ErSpread, Spread } from "../../echoes/substats.js";
import { Sonata } from "./gear.js";
import type { Sonata3pc, Sonata1pc, Sonata2pc, Gear, SequenceLevel, Sequence, ResonanceMode } from "./gear.js";
import type { Mainslot, Resonator, Weapon } from "./resonator.js";
import type { Rotation } from "./rotation.js";

export class EchoLoadout {
  mainslot: Mainslot;
  sonata: Sonata | Sonata3pc | Sonata1pc;
  sets: (Sonata | Sonata3pc | Sonata2pc | Sonata1pc)[];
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
  get fours(): number {
    return (this.foursMade ??= new Set(this.sets.flatMap((s) => s.echoes).filter((e) => e.cost === 4)).size);
  }
  private foursMade?: number;
  pieces(): Gear[] {
    return [this.mainslot, ...this.sets, ...(this.sonata instanceof Sonata ? [this.sonata.sonata2pc] : [])];
  }
  requires(...resonators: Resonator[]): this {
    this.prerequisite = resonators;
    return this;
  }
  fits(team: Resonator[]): boolean {
    return !this.prerequisite.length || this.prerequisite.some((r) => team.includes(r));
  }
}
const LOADOUT_OWNERS = new Map<number, Resonator>();
export interface LoadoutDef {
  // Resonator id x10 plus its place in the kit's loadouts. Never reuse one: team codes name it.
  id: number;
  resonator: Resonator;
  weapons: (Weapon | Weapon[])[];
  echoes: Echoes;
  rotation: Rotation | Partial<Record<SequenceLevel, Rotation>>;
  sequences?: Sequence[];
  mode?: ResonanceMode;
  minEr?: number;
  minCritRate?: number;
  useAltIcon?: boolean;
}
export class Loadout {
  id: number;
  resonator: Resonator;
  weapons: Weapon[];
  refinements: Weapon[][];
  echoes: Echoes;
  rotations: Rotation[];
  minSequence: number;
  private readonly rotationByLevel: (Rotation | null)[];
  sequences: Sequence[];
  mode?: ResonanceMode;
  minEr: number;
  minCritRate: number;
  useAltIcon: boolean;

  constructor(def: LoadoutDef) {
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

  get echoLoadouts(): EchoLoadout[] { return this.echoes.sets; }
  get mainstats(): MainstatBuild[] { return this.echoes.mainstats; }
  get substat(): ErSpread { return this.echoes.substat; }
  get highSubstat(): ErSpread { return this.echoes.highSubstat; }
  fits(echo: number, mainstat: number): boolean {
    return this.echoes.fits(this.echoLoadouts[echo]!, this.mainstats[mainstat]!);
  }

  rotationAt(sequenceLevel: number): Rotation {
    return this.rotationByLevel[Math.min(6, Math.max(this.minSequence, sequenceLevel))]!;
  }

  spread(highSubs: boolean, erRolls: number): Spread {
    if (!highSubs) return this.substat.at(erRolls);
    return this.resonator.maxEnergy ? this.highSubstat.at(erRolls) : (this.highSubstat.noEr ?? this.highSubstat.at(0));
  }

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
