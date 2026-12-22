import { WeaponType, Stat, Attribute, Type, Subtype, Cast, BuffTarget } from "../engine/def/stats.js";
import { Buff, Debuff } from "../engine/def/gear.js";
import { Weapon, refinements } from "../engine/def/resonator.js";
import { casting, isType, isActive, applied, onCast, onType, onInflict, onApplied, either, both, inflicting, isHeld, applyCurrent, applyTeam, revokeCurrent, stacksOfEnemy, addGain, addStat, frozenStacks } from "../engine/hooks/context.js";
import { GLACIO_CHAFE, FUSION_BURST, HEALS, ELECTRO_FLARE, SPECTRO_FRAZZLE } from "../engine/def/status.js";
import { TUNE_CONCORD_SHIFTING, TUNE_RUPTURE_SHIFTING, TUNE_STRAIN_SHIFTING } from "../engine/def/tunebreak.js";
import { unisonResponse } from "../engine/def/unison.js";

export const RIME_DRAPED_SPROUTS = refinements((r, rank) => {
  const PANORAMA_OFFIELD = new Buff({
    name: `Rime-Draped Sprouts: Panorama${rank} (outro)`,
    duration: 60 * 27,
    stats: [[Stat.DmgBonus, [52, 65, 78, 91, 104][r]!, Type.Basic]], when: () => !isActive(),
  });
  const PANORAMA_STACKS: Buff = new Buff({
    name: `Rime-Draped Sprouts: Panorama${rank} (skill)`, maxStacks: 3, duration: 60 * 6,
    stats: [[Stat.DmgBonus, [12, 15, 18, 21, 24][r]!, Type.Basic]], perStack: true,
    updateBuffs: () => {
      if (casting(Cast.Outro) && frozenStacks() >= 3) {
        applyCurrent(PANORAMA_OFFIELD, 1);
        revokeCurrent(PANORAMA_STACKS);
      }
    },
  });
  return new Weapon({
    id: 21050026,
    weaponType: WeaponType.Rectifier, name: `Rime-Draped Sprouts${rank}`,
    stats: [[Stat.BaseAtk, 500], [Stat.CritDmg, 72], [Stat.BonusAtk, [12, 15, 18, 21, 24][r]!]],
    grants: [{ on: onCast(Cast.Skill), buff: PANORAMA_STACKS }],
  });
});

export const STRINGMASTER = refinements((r, rank) => {
  const STRINGMASTER_STACKS = new Buff({
    name: `Stringmaster: Electric Amplification${rank}`, maxStacks: 2, duration: 60 * 5,
    applyStats: () => {
      if (!isActive()) addStat(Stat.BonusAtk, [12, 15, 18, 21, 24][r]!);
      addStat(Stat.BonusAtk, [12, 15, 18, 21, 24][r]! * frozenStacks());
    },
  });
  return new Weapon({
    id: 21050016,
    weaponType: WeaponType.Rectifier, name: `Stringmaster${rank}`,
    stats: [[Stat.BaseAtk, 500], [Stat.CritRate, 36], [Stat.DmgBonus, [12, 15, 18, 21, 24][r]!]],
    grants: [{ on: onType(Type.Skill), buff: STRINGMASTER_STACKS, onHit: true }],
  });
});

export const WHISPERS_OF_SIRENS = refinements((r, rank) => {
  const GENTLE_DREAM: Buff = new Buff({
    name: `Whispers of Sirens: Gentle Dream${rank}`, maxStacks: 2, duration: 60 * 10, lostOnSwap: true,
    applyStats: () => {
      addStat(Stat.DmgBonus, [40, 50, 60, 70, 80][r]!, Type.Basic);
      if (frozenStacks() >= 2) addStat(Stat.ResIgnore, [12, 15, 18, 21, 24][r]!, Attribute.Havoc);
    },
  });
  return new Weapon({
    id: 21050056,
    weaponType: WeaponType.Rectifier, name: `Whispers of Sirens${rank}`,
    stats: [[Stat.BaseAtk, 500], [Stat.CritDmg, 72], [Stat.BonusAtk, [12, 15, 18, 21, 24][r]!]],
    grants: [{ on: onCast(Cast.Echo), buff: GENTLE_DREAM }],
  });
});

export const LETHEAN_ELEGY = refinements((r, rank) => {
  const UNDERWORLD_REQUIEM = new Buff({
    name: `Lethean Elegy: Underworld Requiem${rank}`,
    duration: 60 * 12,
    stats: [
      [Stat.DmgBonus, [32, 40, 48, 56, 64][r]!, Type.Skill],
      [Stat.Amp, [32, 40, 48, 56, 64][r]!, Type.Echo],
      [Stat.DefPen, [8, 10, 12, 14, 16][r]!],
    ],
  });
  return new Weapon({
    id: 21050066,
    weaponType: WeaponType.Rectifier, name: `Lethean Elegy${rank}`,
    stats: [[Stat.BaseAtk, 587.5], [Stat.CritRate, 24.3], [Stat.BonusAtk, [12, 15, 18, 21, 24][r]!]],
    grants: [{ on: onType(Type.Echo), buff: UNDERWORLD_REQUIEM, onHit: true }],
  });
});

export const FREEZE_FRAME = refinements((r, rank) => {
  const FREEZE_FRAME_SELF = new Buff({
    name: `Freeze Frame: Light's Offering${rank}`,
    duration: 60 * 12,
    stats: [[Stat.DmgBonus, [30, 37.5, 45, 52.5, 60][r]!, Attribute.Glacio]],
  });
  const FREEZE_FRAME_TEAM = new Buff({
    name: `Freeze Frame: Light's Offering${rank} (team)`,
    duration: 60 * 30,
    stats: [[Stat.BonusAtk, [24, 30, 36, 42, 48][r]!]],
  });
  return new Weapon({
    id: 21050086,
    weaponType: WeaponType.Rectifier, name: `Freeze Frame${rank}`,
    stats: [[Stat.BaseAtk, 587.5], [Stat.CritRate, 24.3], [Stat.BonusAtk, [12, 15, 18, 21, 24][r]!]],
    grants: [
      { on: onInflict(GLACIO_CHAFE), buff: FREEZE_FRAME_SELF },
      { on: onInflict(GLACIO_CHAFE), buff: FREEZE_FRAME_TEAM, to: BuffTarget.Team },
    ],
  });
});

export const STELLAR_SYMPHONY = refinements((r, rank) => {
  const SK_SIG_TEAM = new Buff({
    name: `Stellar Symphony: Astral Evolvement${rank} (team)`,
    duration: 60 * 30,
    stats: [[Stat.BonusAtk, [14, 17.5, 21, 24.5, 28][r]!]],
  });
  const SK_SIG_CHARGE: Buff = new Buff({
    name: `Stellar Symphony: Astral Evolvement${rank} (ready)`,
    updateBuffs: () => {
      if (!casting(Cast.Liberation)) return;
      addGain({ concerto: [800, 1000, 1200, 1400, 1600][r]! });
      revokeCurrent(SK_SIG_CHARGE);
    },
  });
  return new Weapon({
    id: 21050036,
    weaponType: WeaponType.Rectifier, name: `Stellar Symphony${rank}`,
    stats: [[Stat.BaseAtk, 412.5], [Stat.ER, 77.04], [Stat.BonusHp, [12, 15, 18, 21, 24][r]!]],
    combatStart: () => applyCurrent(SK_SIG_CHARGE, 1),
    grants: [
      { on: both(onCast(Cast.Skill), onApplied(HEALS)), buff: SK_SIG_TEAM, to: BuffTarget.Team },
      { on: onCast(Cast.Outro), buff: SK_SIG_CHARGE },
    ],
  });
});

export const LUMINOUS_HYMN = refinements((r, rank) => {
  const HOMEBUILDERS_STACKS = new Buff({
    name: `Luminous Hymn: Homebuilder's Anthem${rank}`, maxStacks: 3, duration: 60 * 6,
    stats: [
      [Stat.DmgBonus, [14, 17.5, 21, 24.5, 28][r]!, Type.Basic],
      [Stat.DmgBonus, [14, 17.5, 21, 24.5, 28][r]!, Type.Heavy],
    ], perStack: true,
  });
  const HOMEBUILDERS_FRAZZLE = new Debuff({
    name: `Luminous Hymn: Homebuilder's Anthem${rank} (frazzle)`,
    duration: 60 * 30,
    stats: [[Stat.Amp, [30, 37.5, 45, 52.5, 60][r]!, Subtype.SpectroFrazzle]],
  });
  return new Weapon({
    id: 21050046,
    weaponType: WeaponType.Rectifier, name: `Luminous Hymn${rank}`,
    stats: [[Stat.BaseAtk, 500], [Stat.CritRate, 36], [Stat.BonusAtk, [12, 15, 18, 21, 24][r]!]],
    grants: [
      { on: () => stacksOfEnemy(SPECTRO_FRAZZLE) > 0, buff: HOMEBUILDERS_STACKS, onHit: true },
      { on: onCast(Cast.Outro), buff: HOMEBUILDERS_FRAZZLE, to: BuffTarget.Enemy },
    ],
  });
});

export const FORGED_DWARF_STAR = refinements((r, rank) => {
  const DISSOLUTION_TEAM = new Buff({
    name: `Forged Dwarf Star: Dissolution${rank} (team)`,
    duration: 60 * 15,
    stats: [[Stat.BonusAtk, [24, 30, 36, 42, 48][r]!]],
  });
  const DISSOLUTION_LIB = new Buff({
    name: `Forged Dwarf Star: Dissolution${rank}`,
    duration: 60 * 5,
    stats: [[Stat.DmgBonus, [36, 45, 54, 63, 72][r]!, Type.Liberation]],
    hitGlobal: () => { if (applied(FUSION_BURST) || applied(TUNE_STRAIN_SHIFTING)) applyTeam(DISSOLUTION_TEAM, 1); },
  });
  return new Weapon({
    id: 21050076,
    weaponType: WeaponType.Rectifier, name: `Forged Dwarf Star${rank}`,
    stats: [[Stat.BaseAtk, 500], [Stat.CritRate, 36], [Stat.BonusAtk, [12, 15, 18, 21, 24][r]!]],
    grants: [{ on: onInflict(FUSION_BURST, TUNE_STRAIN_SHIFTING), buff: DISSOLUTION_LIB }],
  });
});

export const FIRSTLIGHTS_HERALD = refinements((r, rank) => {
  const SPRING_WREATH: Buff = new Buff({
    name: `Firstlight's Herald: Spring Wreath${rank} (ready)`,
    updateBuffs: () => {
      if (!casting(Cast.Liberation)) return;
      addGain({ concerto: [800, 1000, 1200, 1400, 1600][r]! });
      revokeCurrent(SPRING_WREATH);
    },
  });
  const SNOW_TAINT = new Buff({ name: `Firstlight's Herald: Snow Taint${rank}`, duration: 60 * 6 });
  const RIPPLES = new Buff({ name: `Firstlight's Herald: Ripples${rank}`, duration: 60 * 6 });
  const SPRING_WREATH_TEAM = new Buff({
    name: `Firstlight's Herald: Spring Wreath${rank} (team)`, duration: 60 * 6,
    stats: [[Stat.BonusAtk, [20, 25, 30, 35, 40][r]!]],
  });
  const bothMarks = (): boolean => isHeld(SNOW_TAINT) && isHeld(RIPPLES);
  return new Weapon({
    id: 21050096,
    weaponType: WeaponType.Rectifier, name: `Firstlight's Herald${rank}`,
    stats: [[Stat.BaseAtk, 412.5], [Stat.ER, 77.04], [Stat.BonusHp, [12, 15, 18, 21, 24][r]!]],
    combatStart: () => applyCurrent(SPRING_WREATH, 1),
    grants: [
      { on: onInflict(GLACIO_CHAFE), buff: SNOW_TAINT },
      { on: onApplied(HEALS), buff: RIPPLES },
      { on: inflicting(bothMarks), buff: SPRING_WREATH_TEAM, to: BuffTarget.Team },
      { on: () => casting(Cast.Outro) && bothMarks(), buff: SNOW_TAINT },
      { on: () => casting(Cast.Outro) && bothMarks(), buff: RIPPLES },
      { on: onCast(Cast.Outro), buff: SPRING_WREATH },
    ],
  });
});

export const BLOOMING_JADEHAVEN = refinements((r, rank) => {
  const HUNDREDFOLD_ARTIFICE = new Buff({
    name: `Blooming Jadehaven: Hundredfold Artifice${rank}`,
    stats: [[Stat.Amp, [36, 45, 54, 63, 72][r]!, Type.Skill]],
    applyStats: () => {
      if (isType(Type.Skill)) addStat(Stat.ResIgnore, [10, 13.5, 17, 20.5, 24][r]!, Attribute.Electro);
      if (isActive()) addStat(Stat.Amp, [30, 37.5, 45, 52.5, 60][r]!, Subtype.ElectroFlare);
    },
  });
  const HUNDREDFOLD_ARTIFICE_FLARE = new Buff({
    name: `Blooming Jadehaven: Hundredfold Artifice${rank} (flare)`, duration: 60 * 30,
    stats: [[Stat.Amp, [30, 37.5, 45, 52.5, 60][r]!, Subtype.ElectroFlare]], when: isActive,
  });
  return new Weapon({
    id: 21050116,
    weaponType: WeaponType.Rectifier, name: `Blooming Jadehaven${rank}`,
    stats: [[Stat.BaseAtk, 587.5], [Stat.CritRate, 24.3], [Stat.DmgBonus, [12, 15, 18, 21, 24][r]!]],
    grants: [
      { on: either(onInflict(ELECTRO_FLARE), unisonResponse), buff: HUNDREDFOLD_ARTIFICE },
      { on: either(onInflict(ELECTRO_FLARE), unisonResponse), buff: HUNDREDFOLD_ARTIFICE_FLARE },
    ],
  });
});

export const NIGHTMARES_DESIRE = refinements((r, rank) => {
  const BASIC = new Buff({
    name: `Nightmare's Desire: Basic${rank}`,
    duration: 60 * 8,
    stats: [[Stat.DmgBonus, [12, 15, 18, 21, 24][r]!, Type.Basic]],
  });
  const FUSION = new Buff({
    name: `Nightmare's Desire: Fusion${rank}`,
    duration: 60 * 30,
    stats: [[Stat.DmgBonus, [24, 30, 36, 42, 48][r]!, Attribute.Fusion]],
  });
  const TEAM = new Buff({
    name: `Nightmare's Desire: Team${rank}`,
    duration: 60 * 30,
    stats: [[Stat.DmgBonus, [24, 30, 36, 42, 48][r]!]],
  });
  return new Weapon({
    id: 21050126,
    weaponType: WeaponType.Rectifier, name: `Nightmare's Desire${rank}`,
    stats: [[Stat.BaseAtk, 587.5], [Stat.CritRate, 24.3], [Stat.BonusAtk, [12, 15, 18, 21, 24][r]!]],
    grants: [
      { on: onCast(Cast.Skill), buff: BASIC },
      { on: onInflict(TUNE_CONCORD_SHIFTING, TUNE_RUPTURE_SHIFTING), buff: FUSION },
      { on: onInflict(TUNE_CONCORD_SHIFTING, TUNE_RUPTURE_SHIFTING), buff: TEAM, to: BuffTarget.Team },
    ],
  });
});
