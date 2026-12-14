/** Standard/f2p weapons — no signature character, usable by anyone of the matching weapon type.
 *  Three generations, 5 weapons each: Ceaseless Aria (4-star), Stormy Resolution (5-star), and
 *  the "new standard" 5-star set. Each export is the weapon's five refinements, R1 first
 *  (resonator.ts's own `refinements()`); a number that grows with rank is written as its five values. */
import { WeaponType, Stat, Type, Genre, Attribute, Rarity, BuffTarget } from "../engine/def/stats.js";
import { Buff } from "../engine/def/gear.js";
import { Weapon, refinements } from "../engine/def/resonator.js";
import { casting, isActive, onGenre, onType, onApplied, isType, applyCurrent, stacksOfEnemy, revokeCurrent, isHeld, addGain } from "../engine/hooks/context.js";
import { HEALS, SPECTRO_FRAZZLE } from "../engine/def/status.js";
import { TUNE_STRAIN_INTERFERED } from "../engine/def/tunebreak.js";

/* ---------------------------------------------------------------- Ceaseless Aria (4-star, 5) */

/** The five 4-star standard weapons — identical stats and behavior, only the name differs. Four
 *  are the craftable (`Tier.Free`, so a loadout runs them at R5); Variation is a standard weapon,
 *  so a loadout runs it at R1; neither shows a rank by the name (page/model.ts's `rankToken()`).
 *  Ceaseless Aria pays on the wielder's Resonance Skill cast (restoring `concerto` — 8 at R1, 16
 *  at R5), once every 20s; the wielder's own Outro makes it ready again. */
function concertoWeapon(id: number, name: string, weaponType: WeaponType, tier: Rarity = Rarity.FreeS0): Weapon[] {
  return refinements((r, rank) => {
    /** The charge the Skill spends: held from the moment the weapon is equipped, gone the cast it
     *  pays for, and back on the wielder's own Outro. A charge the wielder is holding, so it reads
     *  in the held-buffs list by name — a repeat Skill while it is spent finds nothing to spend. */
    const CEASELESS_ARIA: Buff = new Buff({
      name: `${name}: Ceaseless Aria${rank} (ready)`,
      updateBuffs: () => {
        if (!casting(Genre.Skill)) return;
        addGain({ concerto: [800, 1000, 1200, 1400, 1600][r]! });
        revokeCurrent(CEASELESS_ARIA);
      },
    });
    return new Weapon({
      id,
      weaponType, tier, name: `${name}${rank}`,
      stats: [[Stat.BaseAtk, 337.5], [Stat.ER, 51.84]],
      combatStart: () => applyCurrent(CEASELESS_ARIA, 1),
      grants: [{ on: onGenre(Genre.Outro), buff: CEASELESS_ARIA }],
    });
  });
}

export const VARIATION = concertoWeapon(21050024, "Variation", WeaponType.Rectifier);
export const MARCATO = concertoWeapon(21040024, "Marcato", WeaponType.Gauntlets);
export const CADENZA = concertoWeapon(21030024, "Cadenza", WeaponType.Pistols);
export const OVERTURE = concertoWeapon(21020024, "Overture", WeaponType.Sword);
export const DISCORD = concertoWeapon(21010024, "Discord", WeaponType.Broadblade);

/* --------------------------------------------------------------- Stormy Resolution (5-star, 5) */

/** Static Mist. +12.8% ER flat. On the wielder's own Outro, hands the incoming resonator +10% ATK. */
export const STATIC_MIST = refinements((r, rank) => {
  const STATIC_MIST_HANDOFF = new Buff({
    name: `Static Mist: Stormy Resolution${rank}`,
    duration: 60 * 14,
    stats: [[Stat.BonusAtk, [10, 12.5, 15, 17.5, 20][r]!]],
  });
  return new Weapon({
    id: 21030015,
    weaponType: WeaponType.Pistols, tier: Rarity.FreeS0, name: `Static Mist${rank}`,
    stats: [[Stat.BaseAtk, 587.5], [Stat.CritRate, 24.3], [Stat.ER, [12.8, 16, 19.2, 22.4, 25.6][r]!]],
    grants: [{ on: onGenre(Genre.Outro), buff: STATIC_MIST_HANDOFF, to: BuffTarget.Next }],
  });
});

/** Emerald of Genesis. +12.8% ER flat. Skill DMG stacks ATK twice over (6% a stack). */
export const EMERALD_OF_GENESIS = refinements((r, rank) => {
  const EOG_STACKS = new Buff({
    name: `Emerald of Genesis: Stormy Resolution${rank}`, maxStacks: 2, duration: 60 * 10,
    stats: [[Stat.BonusAtk, [6, 7.5, 9, 10.5, 12][r]!]], perStack: true,
  });
  return new Weapon({
    id: 21020015,
    weaponType: WeaponType.Sword, tier: Rarity.FreeS0, name: `Emerald of Genesis${rank}`,
    stats: [[Stat.BaseAtk, 587.5], [Stat.CritRate, 24.3], [Stat.ER, [12.8, 16, 19.2, 22.4, 25.6][r]!]],
    grants: [{ on: onGenre(Genre.Skill), buff: EOG_STACKS }],
  });
});

/** Cosmic Ripples. +12.8% ER flat. Basic Attack DMG stacks Basic DMG Bonus 5x over (3.2% a stack). */
export const COSMIC_RIPPLES = refinements((r, rank) => {
  const COSMIC_RIPPLES_STACKS = new Buff({
    name: `Cosmic Ripples: Stormy Resolution${rank}`, maxStacks: 5, duration: 60 * 8,
    stats: [[Stat.DmgBonus, [3.2, 4, 4.8, 5.6, 6.4][r]!, Type.Basic]], perStack: true,
  });
  return new Weapon({
    id: 21050015,
    weaponType: WeaponType.Rectifier, tier: Rarity.FreeS0, name: `Cosmic Ripples${rank}`,
    stats: [[Stat.BaseAtk, 500], [Stat.BonusAtk, 54], [Stat.ER, [12.8, 16, 19.2, 22.4, 25.6][r]!]],
    grants: [{ on: onType(Type.Basic), buff: COSMIC_RIPPLES_STACKS, onHit: true }],
  });
});

/** Abyss Surges. +12.8% ER flat. A Skill hit grants Basic DMG Bonus; a Basic hit grants
 *  Skill DMG Bonus. */
export const ABYSS_SURGES = refinements((r, rank) => {
  const ABYSS_SKILL_HIT = new Buff({
    name: `Abyss Surges: Stormy Resolution${rank} (skill)`,
    duration: 60 * 8,
    stats: [[Stat.DmgBonus, [10, 12.5, 15, 17.5, 20][r]!, Type.Basic]],
  });
  const ABYSS_BASIC_HIT = new Buff({
    name: `Abyss Surges: Stormy Resolution${rank} (basic)`,
    duration: 60 * 8,
    stats: [[Stat.DmgBonus, [10, 12.5, 15, 17.5, 20][r]!, Type.Skill]],
  });
  return new Weapon({
    id: 21040015,
    weaponType: WeaponType.Gauntlets, tier: Rarity.FreeS0, name: `Abyss Surges${rank}`,
    stats: [[Stat.BaseAtk, 587.5], [Stat.BonusAtk, 36.45], [Stat.ER, [12.8, 16, 19.2, 22.4, 25.6][r]!]],
    grants: [
      { on: onType(Type.Skill), buff: ABYSS_SKILL_HIT, onHit: true },
      { on: onType(Type.Basic), buff: ABYSS_BASIC_HIT, onHit: true },
    ],
  });
});

/** Lustrous Razor. +12.8% ER flat. Skill cast stacks Liberation DMG Bonus 3x over (7% a stack). */
export const LUSTROUS_RAZOR = refinements((r, rank) => {
  const LUSTROUS_RAZOR_STACKS = new Buff({
    name: `Lustrous Razor: Stormy Resolution${rank}`, maxStacks: 3, duration: 60 * 12,
    stats: [[Stat.DmgBonus, [7, 8.75, 10.5, 12.25, 14][r]!, Type.Liberation]], perStack: true,
  });
  return new Weapon({
    id: 21010015,
    weaponType: WeaponType.Broadblade, tier: Rarity.FreeS0, name: `Lustrous Razor${rank}`,
    stats: [[Stat.BaseAtk, 587.5], [Stat.BonusAtk, 36.45], [Stat.ER, [12.8, 16, 19.2, 22.4, 25.6][r]!]],
    grants: [{ on: onGenre(Genre.Skill), buff: LUSTROUS_RAZOR_STACKS }],
  });
});

/* ------------------------------------------------------------------- new standard (5-star, 5) */

/** The five new-standard weapons all key off the Tune Break system (see tunebreak.ts). Three pay
 *  off *hitting* a target under Tune Strain - Interfered — 3s windows that every hit retriggers,
 *  so they hold for as long as the wielder keeps swinging at an Interfered target, and go after
 *  the outro like any other short self buff. Two pay off *any team member's* Tune Break cast, so
 *  they watch from updateGlobal() rather than the wielder's own turns. */

/** Whether the target is Tune Strain - Interfered, read on the wielder's own hit (`onHit`) — what
 *  Radiance Cleaver, Laser Shearer and Pulsation Bracer all trigger on. */
const hitInterfered = (): boolean => stacksOfEnemy(TUNE_STRAIN_INTERFERED) > 0;

/** Radiance Cleaver: Edge Breaker, +12% ATK flat. Hitting a Tune Strain - Interfered target
 *  grants +24% Resonance Liberation DMG Bonus for 3s, retriggered by every hit. */
export const NEW_STD_BRAUDBLADE = refinements((r, rank) => {
  const EDGE_BREAKER_BUFF = new Buff({
    name: `Radiance Cleaver: Edge Breaker${rank}`,
    duration: 60 * 3,
    stats: [[Stat.DmgBonus, [24, 27, 30, 33, 36][r]!, Type.Liberation]],
  });
  return new Weapon({
    id: 21010045,
    weaponType: WeaponType.Broadblade, tier: Rarity.FreeS0, name: `Radiance Cleaver${rank}`,
    stats: [[Stat.BaseAtk, 587.5], [Stat.CritDmg, 48.6], [Stat.BonusAtk, [12, 15, 18, 21, 24][r]!]],
    grants: [{ on: hitInterfered, buff: EDGE_BREAKER_BUFF, onHit: true }],
  });
});

/** Pulsation Bracer: Barrier Breacher, +12% ATK flat. Hitting a Tune Strain - Interfered target
 *  grants +6% Basic Attack DMG Bonus a stack, up to 4, 3s, retriggered by every hit — the once-per-
 *  0.5s limit is one stack per action here. */
export const NEW_STD_GAUNTLET = refinements((r, rank) => {
  const BARRIER_BREACHER_STACKS = new Buff({
    name: `Pulsation Bracer: Barrier Breacher${rank}`, maxStacks: 4, duration: 60 * 3,
    stats: [[Stat.DmgBonus, [6, 6.7, 7.5, 8.2, 9][r]!, Type.Basic]], perStack: true,
  });
  return new Weapon({
    id: 21040045,
    weaponType: WeaponType.Gauntlets, tier: Rarity.FreeS0, name: `Pulsation Bracer${rank}`,
    stats: [[Stat.BaseAtk, 587.5], [Stat.CritRate, 24.3], [Stat.BonusAtk, [12, 15, 18, 21, 24][r]!]],
    grants: [{ on: hitInterfered, buff: BARRIER_BREACHER_STACKS, onHit: true }],
  });
});

/** Laser Shearer: Signal Catcher, +12% ATK flat. Hitting a Tune Strain - Interfered target
 *  grants +24% Resonance Skill DMG Bonus for 3s, retriggered by every hit. */
export const NEW_STD_SWORD = refinements((r, rank) => {
  const SIGNAL_CATCHER_BUFF = new Buff({
    name: `Laser Shearer: Signal Catcher${rank}`,
    duration: 60 * 3,
    stats: [[Stat.DmgBonus, [24, 27, 30, 33, 36][r]!, Type.Skill]],
  });
  return new Weapon({
    id: 21020045,
    weaponType: WeaponType.Sword, tier: Rarity.FreeS0, name: `Laser Shearer${rank}`,
    stats: [[Stat.BaseAtk, 587.5], [Stat.ER, 38.88], [Stat.BonusAtk, [12, 15, 18, 21, 24][r]!]],
    grants: [{ on: hitInterfered, buff: SIGNAL_CATCHER_BUFF, onHit: true }],
  });
});

/** Bloodpact's Pledge: Harmonious Vibrancy. +38.88% ER flat. Providing healing pays the wielder
 *  +26% Resonance Skill DMG Bonus (at R5) for 6s — that half works for anyone, so it lives here.
 *  The other half names Rover: Aero's own Unbound Flow outright, so its trigger lives in their kit
 *  file instead (rover_aero.ts's own updateBuffs(), gated on holding this weapon): importing those
 *  two actions here would make weapons/standard.ts and resonators/aero/rover_aero.ts a cycle, and
 *  whichever loaded second would read the other's exports before they were initialized. */
export const BLOODPACTS_PLEDGE = refinements((r, rank) => {
  const HARMONIOUS_VIBRANCY = new Buff({
    name: `Bloodpact's Pledge: Harmonious Vibrancy${rank}`,
    duration: 60 * 6,
    stats: [[Stat.DmgBonus, [10, 14, 18, 22, 26][r]!, Type.Skill]],
  });
  return new Weapon({
    id: 21020046,
    weaponType: WeaponType.Sword, tier: Rarity.FreeS6, name: `Bloodpact's Pledge${rank}`,
    stats: [[Stat.BaseAtk, 587.5], [Stat.ER, 38.88]],
    grants: [{ on: onApplied(HEALS), buff: HARMONIOUS_VIBRANCY }],
  });
});

/** The Unbound Flow half, one buff per refinement in step with `BLOODPACTS_PLEDGE`: 26% team Aero
 *  Amplification at R5 for 30s, so permanent uptime, and only on the resonators actually on the
 *  field. Applied by Rover: Aero themselves off whichever rank they hold — see the weapon's own
 *  comment above for why the trigger lives there rather than here. */
export const BLOODPACT_AERO_AMP: Buff[] = [10, 14, 18, 22, 26].map((amp, r) => new Buff({
  name: `Bloodpact's Pledge: Harmonious Vibrancy R${r + 1}`,
  duration: 60 * 30,
  stats: [[Stat.Amp, amp, Attribute.Aero]], when: isActive,
}));

/** Boson Astrolabe: Path Observer, +12% ATK flat. Any team member's Tune Break cast grants the
 *  wielder +12% ATK and +12% Basic Attack DMG Bonus for 14s — watched from updateGlobal() so a
 *  break on a teammate's turn counts, landing on the wielder's own slot; a short self buff, lost
 *  after the wielder's outro. */
export const NEW_STD_RECTIFIER = refinements((r, rank) => {
  const PATH_OBSERVER_BUFF = new Buff({
    name: `Boson Astrolabe: Path Observer${rank}`,
    duration: 60 * 14,
    stats: [[Stat.BonusAtk, [12, 13.5, 15, 16.5, 18][r]!], [Stat.DmgBonus, [12, 13.5, 15, 16.5, 18][r]!, Type.Basic]],
  });
  return new Weapon({
    id: 21050045,
    weaponType: WeaponType.Rectifier, tier: Rarity.FreeS0, name: `Boson Astrolabe${rank}`,
    stats: [[Stat.BaseAtk, 525], [Stat.ER, 38.88], [Stat.BonusAtk, [12, 15, 18, 21, 24][r]!]],
    hitGlobal: () => { if (casting(Genre.TuneBreak)) applyCurrent(PATH_OBSERVER_BUFF, 1); },
  });
});

/** Phasic Homogenizer: Insight Bearer, +12% ATK flat. Any team member's Tune Break landing grants
 *  the wielder +20% All-Attribute DMG Bonus for 14s — same shape as Boson Astrolabe above. */
export const NEW_STD_PISTOL = refinements((r, rank) => {
  const INSIGHT_BEARER_BUFF = new Buff({
    name: `Phasic Homogenizer: Insight Bearer${rank}`,
    duration: 60 * 14,
    stats: [[Stat.DmgBonus, [20, 22.5, 25, 27.5, 30][r]!]],
  });
  return new Weapon({
    id: 21030045,
    weaponType: WeaponType.Pistols, tier: Rarity.FreeS0, name: `Phasic Homogenizer${rank}`,
    stats: [[Stat.BaseAtk, 587.5], [Stat.CritDmg, 48.6], [Stat.BonusAtk, [12, 15, 18, 21, 24][r]!]],
    hitGlobal: () => { if (casting(Genre.TuneBreak)) applyCurrent(INSIGHT_BEARER_BUFF, 1); },
  });
});

/* ------------------------------------------------------------------- free event 4-stars */

/** Old Fang: Bone Grip, +12% Liberation DMG Bonus flat. Calcharo's own (the text names him as the
 *  wielder; only his loadout lists it): a Liberation DMG hit stacks +12% Crit. DMG on his Liberation
 *  DMG, up to 3, 30s, once every 0.5s. */
export const OLD_FANG = refinements((r, rank) => {
  const BONE_GRIP_STACKS = new Buff({
    name: `Old Fang: Bone Grip${rank}`, maxStacks: 3, duration: 60 * 30,
    stats: [[Stat.CritDmg, [12, 15, 18, 21, 24][r]!, Type.Liberation]], perStack: true,
  });
  const BONE_GRIP_CD = new Buff({ duration: 30 });
  // region-locked: "While in the Lawless Zone, Calcharo's Crit. DMG is increased by 100%" (CN: Crit. Rate)
  // const LAWLESS_ZONE = new Buff({ name: `Old Fang: Lawless Zone${rank}`, stats: [[Stat.CritRate, 100]] });
  return new Weapon({
    id: 21010114,
    weaponType: WeaponType.Broadblade, tier: Rarity.FreeS6, name: `Old Fang${rank}`,
    stats: [[Stat.BaseAtk, 462.5], [Stat.CritRate, 12.15], [Stat.DmgBonus, [12, 15, 18, 21, 24][r]!, Type.Liberation]],
    afterHit: () => {
      if (!isType(Type.Liberation) || isHeld(BONE_GRIP_CD)) return;
      applyCurrent(BONE_GRIP_STACKS, 1);
      applyCurrent(BONE_GRIP_CD, 1);
    },
  });
});

/** Ocean's Gift: Fish Catch. Hitting a Spectro Frazzle target gains +6% Spectro DMG Bonus a stack,
 *  one a second, up to 4, each run lasting 6s. */
export const OCEANS_GIFT = refinements((r, rank) => {
  const FISH_CATCH_STACKS = new Buff({
    name: `Ocean's Gift: Fish Catch${rank}`, maxStacks: 4, duration: 60 * 6,
    stats: [[Stat.DmgBonus, [6, 7, 8, 9, 10][r]!, Attribute.Spectro]], perStack: true,
  });
  const FISH_CATCH_CD = new Buff({ duration: 60 });
  return new Weapon({
    id: 21050027,
    weaponType: WeaponType.Rectifier, tier: Rarity.FreeS6, name: `Ocean's Gift${rank}`,
    stats: [[Stat.BaseAtk, 462.5], [Stat.BonusAtk, 18.225]],
    afterHit: () => {
      if (stacksOfEnemy(SPECTRO_FRAZZLE) === 0 || isHeld(FISH_CATCH_CD)) return;
      applyCurrent(FISH_CATCH_STACKS, 1);
      applyCurrent(FISH_CATCH_CD, 1);
    },
  });
});
