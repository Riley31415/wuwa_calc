import { WeaponType, Stat, Attribute, Type, Subtype, Cast, BuffTarget } from "../engine/def/stats.js";
import { Buff } from "../engine/def/gear.js";
import { Weapon, refinements } from "../engine/def/resonator.js";
import { casting, isType, isActive, onCast, onType, onInflict, both, revokeCurrent, applyCurrent, applyTeam, stacksOfEnemy, revokeTeam, isHeld, stacksOf, addStat, frozenStacks } from "../engine/hooks/context.js";
import { consumedConcerto, gainedUnison } from "../engine/def/unison.js";
import { TUNE_RUPTURE_SHIFTING, TUNE_STRAIN_SHIFTING } from "../engine/def/tunebreak.js";
import { AERO_EROSION, FUSION_BURST, GLACIO_CHAFE, HAVOC_BANE } from "../engine/def/status.js";
import { stackEvery, stackPerEcho } from "./shared.js";

export const BLAZING_BRILLIANCE = refinements((r, rank) => {
  // no duration below 14 stacks; reaching 14 starts the 12s, and no stack lands while it runs
  const SEARING_FEATHER: Buff = new Buff({
    name: `Blazing Brilliance: Crimson Phoenix${rank}`, maxStacks: 14,
    duration: (stacks) => (stacks >= 14 ? 60 * 12 : 0),
    stats: [[Stat.DmgBonus, [4, 5, 6, 7, 8][r]!, Type.Skill]], perStack: true,
  });
  const SEARING_GAP = new Buff({ duration: 30 });
  const gain = (n: number): void => {
    if (stacksOf(SEARING_FEATHER) >= 14) return;
    applyCurrent(SEARING_FEATHER, n);
  };
  return new Weapon({
    id: 21020016,
    weaponType: WeaponType.Sword, name: `Blazing Brilliance${rank}`,
    stats: [[Stat.BaseAtk, 587.5], [Stat.CritDmg, 48.6], [Stat.BonusAtk, [12, 15, 18, 21, 24][r]!]],
    updateBuffs: () => { if (casting(Cast.Skill)) gain(5); },
    afterHit: () => {
      if (isHeld(SEARING_GAP)) return;
      gain(1);
      applyCurrent(SEARING_GAP, 1);
    },
  });
});

export const RED_SPRING = refinements((r, rank) => {
  const RED_SPRING_BASIC = new Buff({
    name: `Red Spring: Beyond the Cycle${rank}`, maxStacks: 3, duration: 60 * 14,
    stats: [[Stat.DmgBonus, [10, 12.5, 15, 17.5, 20][r]!, Type.Basic]], perStack: true,
  });
  const RED_SPRING_CONSUME = new Buff({
    name: `Red Spring: Beyond the Cycle${rank} (concerto)`, duration: 60 * 10, lostOnSwap: true,
    stats: [[Stat.DmgBonus, [40, 50, 60, 70, 80][r]!, Type.Basic]],
  });
  return new Weapon({
    id: 21020026,
    weaponType: WeaponType.Sword, name: `Red Spring${rank}`,
    stats: [[Stat.BaseAtk, 587.5], [Stat.CritRate, 24.3], [Stat.BonusAtk, [12, 15, 18, 21, 24][r]!]],
    afterHit: stackEvery(60, onType(Type.Basic), RED_SPRING_BASIC),
    grants: [{ on: consumedConcerto, buff: RED_SPRING_CONSUME }],
  });
});

export const UNFLICKERING_VALOR = refinements((r, rank) => {
  const LAUGHTER_PREVAILS_LIB = new Buff({
    name: `Unflickering Valor: Laughter Prevails${rank} (liberation)`,
    duration: 60 * 10,
    stats: [[Stat.DmgBonus, [24, 30, 36, 42, 48][r]!, Type.Basic]],
  });
  const LAUGHTER_PREVAILS_BASIC = new Buff({
    name: `Unflickering Valor: Laughter Prevails${rank} (basic)`,
    duration: 60 * 4,
    stats: [[Stat.DmgBonus, [24, 30, 36, 42, 48][r]!, Type.Basic]],
  });
  return new Weapon({
    id: 21020036,
    weaponType: WeaponType.Sword, name: `Unflickering Valor${rank}`,
    stats: [[Stat.BaseAtk, 412.5], [Stat.ER, 77.04], [Stat.CritRate, [8, 10, 12, 14, 16][r]!]],
    grants: [
      { on: onCast(Cast.Liberation), buff: LAUGHTER_PREVAILS_LIB },
      { on: onType(Type.Basic), buff: LAUGHTER_PREVAILS_BASIC, onHit: true },
    ],
  });
});

export const EMERALD_SENTENCE = refinements((r, rank) => {
  const HEART_SETTLES_TEAM = new Buff({
    name: `Emerald Sentence: When A Heart Settles${rank}`,
    duration: 60 * 30,
    stats: [[Stat.DmgBonus, [20, 25, 30, 35, 40][r]!, Type.Echo]],
  });
  const BAMBOO_CLEAVER: Buff = new Buff({
    name: `Emerald Sentence: Bamboo Cleaver${rank}`, maxStacks: 2, duration: 60 * 12, lostOnSwap: true,
    stats: [[Stat.DmgBonus, [30, 37.5, 45, 52.5, 60][r]!, Type.Heavy]], perStack: true,
  });
  return new Weapon({
    id: 21020066,
    weaponType: WeaponType.Sword, name: `Emerald Sentence${rank}`,
    stats: [[Stat.BaseAtk, 587.5], [Stat.CritRate, 24.3], [Stat.BonusAtk, [12, 15, 18, 21, 24][r]!]],
    updateBuffs: stackPerEcho(BAMBOO_CLEAVER),
    grants: [{ on: onCast(Cast.Intro), buff: HEART_SETTLES_TEAM, to: BuffTarget.Team }],
  });
});

export const GLINT_OF_CLOUDS = refinements((r, rank) => {
  const EVILS_GAP = new Buff({ duration: 30 });
  const EVILS_SCOURGE: Buff = new Buff({
    name: `Glint of Clouds: Evil's Scourge${rank}`, maxStacks: 5,
    duration: () => (stacksOf(EVILS_SCOURGE) >= 5 ? 60 * 30 : 60 * 2),
    stats: [[Stat.DmgBonus, [11.2, 14, 16.8, 19.6, 22.4][r]!, Attribute.Aero]], perStack: true,
    applyStats: () => {
      if (frozenStacks() >= 5) addStat(Stat.DefIgnore, [10, 12.5, 15, 17.5, 20][r]!, Attribute.Aero);
    },
  });
  return new Weapon({
    id: 21020106,
    weaponType: WeaponType.Sword, name: `Glint of Clouds${rank}`,
    stats: [[Stat.BaseAtk, 500], [Stat.CritRate, 36], [Stat.BonusAtk, [12, 15, 18, 21, 24][r]!]],
    grants: [
      { on: both(onInflict(TUNE_STRAIN_SHIFTING), () => !isHeld(EVILS_GAP)), buff: EVILS_SCOURGE },
      { on: both(onInflict(TUNE_STRAIN_SHIFTING), () => !isHeld(EVILS_GAP)), buff: EVILS_GAP },
    ],
  });
});

export const FROSTBURN = refinements((r, rank) => {
  const SELF_NO_MORE = new Buff({
    name: `Frostburn: Self No More${rank}`, duration: 60 * 6,
    stats: [[Stat.Amp, [28, 35, 42, 49, 56][r]!, Attribute.Glacio], [Stat.DefIgnore, [10, 12.5, 15, 17.5, 20][r]!,
      Type.Liberation]],
  });
  const SELF_NO_MORE_CHAFE = new Buff({
    name: `Frostburn: Self No More${rank} (chafe)`, duration: 60 * 6,
    stats: [[Stat.Amp, [20, 25, 30, 35, 40][r]!, Subtype.GlacioChafe]], when: isActive,
  });
  return new Weapon({
    id: 21020086,
    weaponType: WeaponType.Sword, name: `Frostburn${rank}`,
    stats: [[Stat.BaseAtk, 587.5], [Stat.CritRate, 24.3], [Stat.BonusAtk, [12, 15, 18, 21, 24][r]!]],
    grants: [
      { on: onInflict(GLACIO_CHAFE), buff: SELF_NO_MORE },
      { on: onInflict(GLACIO_CHAFE), buff: SELF_NO_MORE_CHAFE },
    ],
  });
});

export const AZURE_OATH = refinements((r, rank) => {
  const UNBENDING = new Buff({
    name: `Azure Oath: Unbending${rank}`,
    duration: 60 * 8,
    stats: [[Stat.Amp, [36, 45, 54, 63, 72][r]!, Type.Heavy], [Stat.DefIgnore, [12, 15, 18, 21, 24][r]!,
      Type.Heavy]],
  });
  return new Weapon({
    id: 21020096,
    weaponType: WeaponType.Sword, name: `Azure Oath${rank}`,
    stats: [[Stat.BaseAtk, 587.5], [Stat.CritRate, 24.3], [Stat.DmgBonus, [12, 15, 18, 21, 24][r]!]],
    grants: [{ on: onInflict(HAVOC_BANE), buff: UNBENDING }],
  });
});

export const EVERBRIGHT_POLESTAR = refinements((r, rank) => {
  const STARCHASER = new Buff({
    name: `Everbright Polestar: Starchaser${rank}`,
    duration: 60 * 8,
    stats: [[Stat.DefIgnore, [32, 40, 48, 56, 64][r]!, Type.Liberation]],
    applyStats: () => {
      if (isType(Type.Liberation)) addStat(Stat.ResIgnore, [10, 15, 20, 25, 30][r]!, Attribute.Fusion);
    },
  });
  return new Weapon({
    id: 21020076,
    weaponType: WeaponType.Sword, name: `Everbright Polestar${rank}`,
    stats: [[Stat.BaseAtk, 587.5], [Stat.CritRate, 24.3], [Stat.DmgBonus, [12, 15, 18, 21, 24][r]!]],
    grants: [{ on: onInflict(TUNE_RUPTURE_SHIFTING, FUSION_BURST), buff: STARCHASER }],
  });
});

export const DEFIERS_THORN = refinements((r, rank) => {
  const FREE_KNIGHTS_TARANTELLA = new Buff({
    name: `Defier's Thorn: A Free Knight's Tarantella${rank}`,
    duration: 60 * 15,
    stats: [[Stat.DefPen, [8, 10, 12, 14, 16][r]!]],
    applyStats: () => { if (stacksOfEnemy(AERO_EROSION) > 0) addStat(Stat.Amp, [20, 25, 30, 35, 40][r]!); },
  });
  return new Weapon({
    id: 21020056,
    weaponType: WeaponType.Sword, name: `Defier's Thorn${rank}`,
    stats: [[Stat.BaseAtk, 412.5], [Stat.BonusHp, 72.225], [Stat.BonusHp, [12, 15, 18, 21, 24][r]!]],
    grants: [{ on: onCast(Cast.Intro, Cast.Basic), buff: FREE_KNIGHTS_TARANTELLA }],
  });
});

export const UNSPOKEN_RUE = refinements((r, rank) => {
  const LOCKED_THUNDER = new Buff({
    name: `Unspoken Rue: Locked Thunder, Trapped Rain${rank}`,
    duration: 60 * 30,
    stats: [[Stat.DmgBonus, [30, 37.5, 45, 52.5, 60][r]!, Attribute.Electro]],
  });
  const BINDING_MIND = new Buff({
    name: `Unspoken Rue: Binding Mind${rank}`,
    duration: 60 * 30,
    stats: [[Stat.DmgBonus, [24, 30, 36, 42, 48][r]!, Attribute.Electro]],
  });
  const YEARNING_MIND = new Buff({
    name: `Unspoken Rue: Yearning Mind${rank}`, lostOnSwap: true,
    duration: 60 * 14,
    stats: [[Stat.DmgBonus, [40, 50, 60, 70, 80][r]!, Attribute.Electro]],
  });
  return new Weapon({
    id: 21020107,
    weaponType: WeaponType.Sword, name: `Unspoken Rue${rank}`,
    stats: [[Stat.BaseAtk, 587.5], [Stat.CritRate, 24.3], [Stat.BonusAtk, [12, 15, 18, 21, 24][r]!]],
    updateBuffs: () => {
      if (gainedUnison()) { applyCurrent(LOCKED_THUNDER, 1); applyTeam(BINDING_MIND, 1); revokeCurrent(YEARNING_MIND); }
      if (consumedConcerto()) { applyCurrent(YEARNING_MIND, 1); revokeTeam(BINDING_MIND); }
    },
  });
});
