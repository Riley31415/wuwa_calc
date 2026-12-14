/** Signature Pistols weapons. Each export is the weapon's five refinements, R1 first (gear.ts's
 *  own `refinements()`); a number that grows with rank is written as its five values. */
import { WeaponType, Stat, EnemyStat, Attribute, Type, Genre, BuffTarget } from "../engine/def/stats.js";
import { Buff, Debuff } from "../engine/def/gear.js";
import { Weapon, refinements } from "../engine/def/resonator.js";
import { casting, isActive, onGenre, onType, onInflict, onApplied, both, either, isHeld, stacksOf, revokeCurrent, applyTeam, addGain, addStat } from "../engine/hooks/context.js";
import { AERO_EROSION, HEALS, HP_LOSS } from "../engine/def/status.js";
import { gainedUnison, unisonResponse } from "../engine/def/unison.js";
import { TUNE_HACK_SHIFTING, TUNE_RUPTURE_SHIFTING, TUNE_STRAIN_SHIFTING } from "../engine/def/tunebreak.js";

/** The Last Dance, Carlotta's sig: Silent Eulogy. +12% ATK flat. Intro/Liberation grants
 *  +48% Resonance Skill DMG Bonus for 5s. */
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
    grants: [{ on: onGenre(Genre.Intro, Genre.Liberation), buff: SILENT_EULOGY }],
  });
});

/** Lux & Umbra, Galbrena's sig: To Fire She Returns. +12% ATK flat. Echo Skill DMG grants
 *  +24% Heavy Attack DMG Amp for 6s; Heavy Attack DMG grants +24% Echo Skill DMG Amp for 6s.
 *  While both are up, dealing DMG ignores 8% DEF. */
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
      if (isHeld(TO_FIRE_SHE_RETURNS_ECHO) && isHeld(TO_FIRE_SHE_RETURNS_HEAVY)) addStat(Stat.DefIgnoreNew,
        [8, 10, 12, 14, 16][r]!);
    },
    grants: [
      { on: onType(Type.Echo), buff: TO_FIRE_SHE_RETURNS_ECHO, onHit: true },
      { on: onType(Type.Heavy), buff: TO_FIRE_SHE_RETURNS_HEAVY, onHit: true },
    ],
  });
});

/** Woodland Aria, Ciaccona's sig: Lingering Summer Tune. +12% ATK flat. Inflicting Aero
 *  Erosion pays +24% Aero DMG Bonus for 10s, and hitting a target that has Aero Erosion shreds
 *  10% of its own Aero RES for 20s. No target-side status tracking here, so the shred rides the
 *  same trigger as the bonus — the cast that inflicts the Erosion is also the one hitting it. */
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
      { on: onInflict(AERO_EROSION), buff: LINGERING_SUMMER_SHRED, to: BuffTarget.Enemy },
    ],
  });
});

/** Spectrum Blaster, Lynae's sig: Attendance Exemption Protocol. +12% ATK flat. An Intro or
 *  any Basic Attack DMG puts up +36% Basic Attack DMG Bonus for 4s — short and re-applied by most
 *  of her own combo, so it reads as uptime. The second half stacks team-wide off her own Shifting:
 *  each Tune Rupture/Strain - Shifting she inflicts during a Basic Attack is +8% all DMG for the
 *  whole team, 3 stacks, 30s (permanent uptime at that duration, see CLAUDE.md). */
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
      { on: onGenre(Genre.Intro), buff: ATTENDANCE_EXEMPTION },
      { on: onType(Type.Basic), buff: ATTENDANCE_EXEMPTION, onHit: true },
      { on: both(onGenre(Genre.Basic), onInflict(TUNE_RUPTURE_SHIFTING, TUNE_STRAIN_SHIFTING)), buff: SPECTRUM_CHORUS,
        to: BuffTarget.Team },
    ],
  });
});

/** Skull Thrasher, Rebecca's sig: Wakeful Loner. +12% ATK flat. Her Intro grants +24% Basic
 *  Attack DMG Bonus for 14s; inflicting Hack - Shifting grants another +12% for 14s (a separate
 *  effect, so the two stack) and hands the whole team +24% ATK for 30s — permanent uptime at that
 *  duration, so it is never taken back off. */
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
      { on: onGenre(Genre.Intro), buff: WAKEFUL_LONER_INTRO },
      { on: onInflict(TUNE_HACK_SHIFTING), buff: WAKEFUL_LONER_HACK },
      { on: onInflict(TUNE_HACK_SHIFTING), buff: WAKEFUL_LONER_TEAM, to: BuffTarget.Team },
    ],
  });
});

/** Spectral Trigger, Lucy's sig: Sunken Dream. +12% ATK flat. Casting a Resonance Skill grants
 *  +20% Spectro DMG Bonus a stack, up to 2, 14s each — short windows.
 *  Inflicting Hack - Shifting grants +30% Heavy Attack DMG Amplification for 14s, during which
 *  Heavy Attack DMG ignores 10% of the target's DEF. */
export const SPECTRAL_TRIGGER = refinements((r, rank) => {
  const SUNKEN_DREAM_STACKS = new Buff({
    name: `Spectral Trigger: Sunken Dream${rank} (skill)`, maxStacks: 2, duration: 60 * 14,
    stats: [[Stat.DmgBonus, [20, 25, 30, 35, 40][r]!, Attribute.Spectro]], perStack: true,
  });
  const SUNKEN_DREAM_HACK = new Buff({
    name: `Spectral Trigger: Sunken Dream${rank} (hack)`, duration: 60 * 14,
    stats: [[Stat.Amp, [30, 37.5, 45, 52.5, 60][r]!, Type.Heavy], [Stat.DefIgnoreNew, [10, 12.5, 15, 17.5, 20][r]!,
      Type.Heavy]],
  });
  return new Weapon({
    id: 21030056,
    weaponType: WeaponType.Pistols, name: `Spectral Trigger${rank}`,
    stats: [[Stat.BaseAtk, 587.5], [Stat.CritDmg, 48.6], [Stat.BonusAtk, [12, 15, 18, 21, 24][r]!]],
    grants: [
      { on: onGenre(Genre.Skill), buff: SUNKEN_DREAM_STACKS },
      { on: onInflict(TUNE_HACK_SHIFTING), buff: SUNKEN_DREAM_HACK },
    ],
  });
});

/** Lullaby, Lily's sig (3.8.1 beta): Dreamland Solace. +12% HP flat, and +8 Concerto on a
 *  Liberation (once every 20s, which her 25s cooldown never meets). Each heal gives the team
 *  Soothed Soul for 30s and the active resonator +24% Echo Skill DMG Bonus for 6s. */
export const LULLABY = refinements((r, rank) => {
  // nanoka's text leaves the ATK's own duration unsubstituted; it ends with Soothed Soul, which
  // her heals refresh every 3s, so permanent as Tinged Yearning's rider is
  const SOOTHED_SOUL_UNISON = new Buff({
    name: `Lullaby: Dreamland Solace${rank} (unison)`,
    stats: [[Stat.BonusAtk, [16, 20, 24, 28, 32][r]!]],
  });
  const SOOTHED_SOUL = new Buff({
    name: `Lullaby: Soothed Soul${rank}`,
    duration: 60 * 30,
    grants: [{ on: either(gainedUnison, unisonResponse), buff: SOOTHED_SOUL_UNISON }],
  });
  // handed to the team and paid to whoever is on field, the "active Resonator" of the text
  const DREAMLAND_ECHO = new Buff({
    name: `Lullaby: Dreamland Solace${rank} (echo)`,
    duration: 60 * 6,
    applyStats: () => { if (isActive()) addStat(Stat.DmgBonus, [24, 30, 36, 42, 48][r]!, Type.Echo); },
  });
  return new Weapon({
    id: 21030076,
    weaponType: WeaponType.Pistols, name: `Lullaby${rank}`,
    stats: [[Stat.BaseAtk, 412.5], [Stat.ER, 77.04], [Stat.BonusHp, [12, 15, 18, 21, 24][r]!]],
    updateBuffs: () => { if (casting(Genre.Liberation)) addGain({ concerto: [800, 1000, 1200, 1400, 1600][r]! }); },
    grants: [
      { on: onApplied(HEALS), buff: SOOTHED_SOUL, to: BuffTarget.Team },
      { on: onApplied(HEALS), buff: DREAMLAND_ECHO, to: BuffTarget.Team },
    ],
  });
});

/** Meow, Lucielle's sig. +12% Max HP flat. A Liberation restores 8 Concerto, once every 20s — under
 *  her 25s cooldown, so on every cast. Losing at least 10% of Max HP to her own skills is a Final
 *  Blaze stack for 10s, three at most; the third spends them all for +20% ATK to the team for 30s. */
export const MEOW = refinements((r, rank) => {
  const TEAM = new Buff({
    name: `Meow: Final Blaze${rank} (team)`,
    duration: 60 * 30,
    stats: [[Stat.BonusAtk, [20, 25, 30, 35, 40][r]!]],
  });
  // every HP loss Lucielle's kit marks is 15% of her Max HP, past the 10% this asks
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
    updateBuffs: () => { if (casting(Genre.Liberation)) addGain({ concerto: [800, 1000, 1200, 1400, 1600][r]! }); },
    grants: [{ on: onApplied(HP_LOSS), buff: FINAL_BLAZE }],
  });
});
