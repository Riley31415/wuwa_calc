import { WeaponType, Stat, EnemyStat, Attribute, Type, Cast, BuffTarget } from "../engine/def/stats.js";
import { Buff, Debuff } from "../engine/def/gear.js";
import { Weapon, refinements } from "../engine/def/resonator.js";
import { isActive, onCast, onType, onInflict, onApplied, both, either, isHeld, stacksOf, revokeCurrent, applyTeam, addStat, stacksOfEnemy, stacksOfTeam } from "../engine/hooks/context.js";
import { AERO_EROSION, HEALS, HP_LOSS } from "../engine/def/status.js";
import { gainedUnison, unisonResponse } from "../engine/def/unison.js";
import { TUNE_HACK_SHIFTING, TUNE_RUPTURE_SHIFTING, TUNE_STRAIN_SHIFTING } from "../engine/def/tunebreak.js";
import { concertoOn } from "./shared.js";

export const THE_LAST_DANCE = refinements((r, rank) => {
  const SILENT_EULOGY = new Buff({
    name: `The Last Dance: Silent Eulogy${rank}`,
    duration: 60 * 5,
    stats: [[Stat.DmgBonus, [48, 60, 72, 84, 96][r]!, Type.Skill]],
  });
  return new Weapon({
    id: 21030016,
    weaponType: WeaponType.Pistols, name: `The Last Dance${rank}`,
    stats: [[Stat.BaseAtk, 500], [Stat.CritDmg, 72], [Stat.BonusAtk, [12, 15, 18, 21, 24][r]!]],
    grants: [{ on: onCast(Cast.Intro, Cast.Liberation), buff: SILENT_EULOGY }],
  });
});

export const LUX_UMBRA = refinements((r, rank) => {
  const TO_FIRE_SHE_RETURNS_ECHO = new Buff({
    name: `Lux & Umbra: To Fire She Returns${rank} (echo)`,
    duration: 60 * 6,
    stats: [[Stat.Amp, [24, 30, 36, 42, 48][r]!, Type.Heavy]],
  });
  const TO_FIRE_SHE_RETURNS_HEAVY = new Buff({
    name: `Lux & Umbra: To Fire She Returns${rank} (heavy)`,
    duration: 60 * 6,
    stats: [[Stat.Amp, [24, 30, 36, 42, 48][r]!, Type.Echo]],
  });
  return new Weapon({
    id: 21030036,
    weaponType: WeaponType.Pistols, name: `Lux & Umbra${rank}`,
    stats: [[Stat.BaseAtk, 587.5], [Stat.CritDmg, 48.6], [Stat.BonusAtk, [12, 15, 18, 21, 24][r]!]],
    applyStats: () => {
      if (isHeld(TO_FIRE_SHE_RETURNS_ECHO) && isHeld(TO_FIRE_SHE_RETURNS_HEAVY)) addStat(Stat.DefIgnore,
        [8, 10, 12, 14, 16][r]!);
    },
    grants: [
      { on: onType(Type.Echo), buff: TO_FIRE_SHE_RETURNS_ECHO, onHit: true },
      { on: onType(Type.Heavy), buff: TO_FIRE_SHE_RETURNS_HEAVY, onHit: true },
    ],
  });
});

export const WOODLAND_ARIA = refinements((r, rank) => {
  const LINGERING_SUMMER_TUNE = new Buff({
    name: `Woodland Aria: Lingering Summer Tune${rank}`,
    duration: 60 * 10,
    stats: [[Stat.DmgBonus, [24, 30, 36, 42, 48][r]!, Attribute.Aero]],
  });
  const LINGERING_SUMMER_SHRED = new Debuff({
    name: `Woodland Aria: Lingering Summer Tune${rank} (enemy)`,
    duration: 60 * 20,
    stats: [[EnemyStat.ResReduce, [10, 11.5, 13, 14.5, 16][r]!, Attribute.Aero]],
  });
  return new Weapon({
    id: 21030026,
    weaponType: WeaponType.Pistols, name: `Woodland Aria${rank}`,
    stats: [[Stat.BaseAtk, 500], [Stat.CritRate, 36], [Stat.BonusAtk, [12, 15, 18, 21, 24][r]!]],
    grants: [
      { on: onInflict(AERO_EROSION), buff: LINGERING_SUMMER_TUNE },
      { on: () => stacksOfEnemy(AERO_EROSION) > 0, buff: LINGERING_SUMMER_SHRED, to: BuffTarget.Enemy, onHit: true },
    ],
  });
});

export const SPECTRUM_BLASTER = refinements((r, rank) => {
  const ATTENDANCE_EXEMPTION = new Buff({
    name: `Spectrum Blaster: Attendance Exemption Protocol${rank}`,
    duration: 60 * 4,
    stats: [[Stat.DmgBonus, [36, 45, 54, 63, 72][r]!, Type.Basic]],
  });
  const SPECTRUM_CHORUS = new Buff({
    name: `Spectrum Blaster: Attendance Exemption Protocol${rank} (team)`, maxStacks: 3, duration: 60 * 30,
    stats: [[Stat.DmgBonus, [8, 10, 12, 14, 16][r]!]], perStack: true,
  });
  return new Weapon({
    id: 21030046,
    weaponType: WeaponType.Pistols, name: `Spectrum Blaster${rank}`,
    stats: [[Stat.BaseAtk, 587.5], [Stat.CritRate, 24.3], [Stat.BonusAtk, [12, 15, 18, 21, 24][r]!]],
    grants: [
      { on: onCast(Cast.Intro), buff: ATTENDANCE_EXEMPTION },
      { on: onType(Type.Basic), buff: ATTENDANCE_EXEMPTION, onHit: true },
      { on: both(onCast(Cast.Basic), onInflict(TUNE_RUPTURE_SHIFTING, TUNE_STRAIN_SHIFTING)), buff: SPECTRUM_CHORUS,
        to: BuffTarget.Team },
    ],
  });
});

export const SKULL_THRASHER = refinements((r, rank) => {
  const WAKEFUL_LONER_INTRO = new Buff({
    name: `Skull Thrasher: Wakeful Loner${rank} (intro)`,
    duration: 60 * 14,
    stats: [[Stat.DmgBonus, [24, 30, 36, 42, 48][r]!, Type.Basic]],
  });
  const WAKEFUL_LONER_HACK = new Buff({
    name: `Skull Thrasher: Wakeful Loner${rank} (hack)`,
    duration: 60 * 14,
    stats: [[Stat.DmgBonus, [12, 15, 18, 21, 24][r]!, Type.Basic]],
  });
  const WAKEFUL_LONER_TEAM = new Buff({
    name: `Skull Thrasher: Wakeful Loner${rank} (team)`,
    duration: 60 * 30,
    stats: [[Stat.BonusAtk, [24, 30, 36, 42, 48][r]!]],
  });
  return new Weapon({
    id: 21030066,
    weaponType: WeaponType.Pistols, name: `Skull Thrasher${rank}`,
    stats: [[Stat.BaseAtk, 500], [Stat.CritDmg, 72], [Stat.BonusAtk, [12, 15, 18, 21, 24][r]!]],
    grants: [
      { on: onCast(Cast.Intro), buff: WAKEFUL_LONER_INTRO },
      { on: onInflict(TUNE_HACK_SHIFTING), buff: WAKEFUL_LONER_HACK },
      { on: onInflict(TUNE_HACK_SHIFTING), buff: WAKEFUL_LONER_TEAM, to: BuffTarget.Team },
    ],
  });
});

export const SPECTRAL_TRIGGER = refinements((r, rank) => {
  const SUNKEN_DREAM_STACKS = new Buff({
    name: `Spectral Trigger: Sunken Dream${rank} (skill)`, maxStacks: 2, duration: 60 * 14,
    stats: [[Stat.DmgBonus, [20, 25, 30, 35, 40][r]!, Attribute.Spectro]], perStack: true,
  });
  const SUNKEN_DREAM_HACK = new Buff({
    name: `Spectral Trigger: Sunken Dream${rank} (hack)`, duration: 60 * 14,
    stats: [[Stat.Amp, [30, 37.5, 45, 52.5, 60][r]!, Type.Heavy], [Stat.DefIgnore, [10, 12.5, 15, 17.5, 20][r]!,
      Type.Heavy]],
  });
  return new Weapon({
    id: 21030056,
    weaponType: WeaponType.Pistols, name: `Spectral Trigger${rank}`,
    stats: [[Stat.BaseAtk, 587.5], [Stat.CritDmg, 48.6], [Stat.BonusAtk, [12, 15, 18, 21, 24][r]!]],
    grants: [
      { on: onCast(Cast.Skill), buff: SUNKEN_DREAM_STACKS },
      { on: onInflict(TUNE_HACK_SHIFTING), buff: SUNKEN_DREAM_HACK },
    ],
  });
});

export const LULLABY = refinements((r, rank) => {
  const SOOTHED_SOUL_UNISON: Buff = new Buff({
    name: `Lullaby: Dreamland Solace${rank} (unison)`, duration: 60 * 30,
    stats: [[Stat.BonusAtk, [16, 20, 24, 28, 32][r]!]], when: () => stacksOfTeam(SOOTHED_SOUL) > 0,
    updateBuffs: () => { if (!stacksOfTeam(SOOTHED_SOUL)) revokeCurrent(SOOTHED_SOUL_UNISON); },
  });
  const SOOTHED_SOUL: Buff = new Buff({
    name: `Lullaby: Soothed Soul${rank}`,
    duration: 60 * 30,
    grants: [{ on: either(gainedUnison, unisonResponse), buff: SOOTHED_SOUL_UNISON }],
  });
  const DREAMLAND_ECHO = new Buff({
    name: `Lullaby: Dreamland Solace${rank} (echo)`,
    duration: 60 * 30,
    stats: [[Stat.DmgBonus, [24, 30, 36, 42, 48][r]!, Type.Echo]], when: isActive,
  });
  return new Weapon({
    id: 21030076,
    weaponType: WeaponType.Pistols, name: `Lullaby${rank}`,
    stats: [[Stat.BaseAtk, 412.5], [Stat.ER, 77.04], [Stat.BonusHp, [12, 15, 18, 21, 24][r]!]],
    updateBuffs: concertoOn(Cast.Liberation, [800, 1000, 1200, 1400, 1600][r]!),
    grants: [
      { on: both(onCast(Cast.Heavy), onApplied(HEALS)), buff: SOOTHED_SOUL, to: BuffTarget.Team },
      { on: both(onCast(Cast.Heavy), onApplied(HEALS)), buff: DREAMLAND_ECHO, to: BuffTarget.Team },
    ],
  });
});

export const MEOW = refinements((r, rank) => {
  const TEAM = new Buff({
    name: `Meow: Final Blaze${rank} (team)`,
    duration: 60 * 30,
    stats: [[Stat.BonusAtk, [20, 25, 30, 35, 40][r]!]],
  });
  const FINAL_BLAZE: Buff = new Buff({
    name: `Meow: Final Blaze${rank}`, maxStacks: 3,
    duration: 60 * 10,
    afterHit: () => {
      if (stacksOf(FINAL_BLAZE) < 3) return;
      revokeCurrent(FINAL_BLAZE);
      applyTeam(TEAM, 1);
    },
  });
  return new Weapon({
    id: 21030086,
    weaponType: WeaponType.Pistols, name: `Meow${rank}`,
    stats: [[Stat.BaseAtk, 412.5], [Stat.ER, 77.04], [Stat.BonusHp, [12, 15, 18, 21, 24][r]!]],
    updateBuffs: concertoOn(Cast.Liberation, [800, 1000, 1200, 1400, 1600][r]!),
    grants: [{ on: onApplied(HP_LOSS), buff: FINAL_BLAZE }],
  });
});
