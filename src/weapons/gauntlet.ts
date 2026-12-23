import { WeaponType, Stat, Attribute, Type, Subtype, Cast } from "../engine/def/stats.js";
import { Buff } from "../engine/def/gear.js";
import { Weapon, refinements } from "../engine/def/resonator.js";
import { casting, applied, onCast, onType, onInflict, onApplied, isHeld, applyCurrent, extendCurrent, removeStack, setStacksSelf } from "../engine/hooks/context.js";
import { SHIELD } from "../engine/def/status.js";
import { TUNE_STRAIN_SHIFTING } from "../engine/def/tunebreak.js";

export const VERITYS_HANDLE = refinements((r, rank) => {
  const AD_VERITATEM = new Buff({
    name: `Verity's Handle: Ad Veritatem${rank}`,
    duration: 60 * 8,
    stats: [[Stat.DmgBonus, [48, 60, 72, 84, 96][r]!, Type.Liberation]],
  });
  const EXTENSIONS = new Buff({ maxStacks: 3, lostWith: AD_VERITATEM });
  return new Weapon({
    id: 21040016,
    weaponType: WeaponType.Gauntlets, name: `Verity's Handle${rank}`,
    stats: [[Stat.BaseAtk, 587.5], [Stat.CritRate, 24.3], [Stat.DmgBonus, [12, 15, 18, 21, 24][r]!]],
    updateBuffs: () => {
      if (casting(Cast.Skill) && isHeld(EXTENSIONS)) {
        extendCurrent(AD_VERITATEM, 60 * 5);
        removeStack(EXTENSIONS, 1);
      }
      if (!casting(Cast.Liberation)) return;
      applyCurrent(AD_VERITATEM, 1);
      setStacksSelf(EXTENSIONS, 3);
    },
  });
});

export const TRAGICOMEDY = refinements((r, rank) => {
  const FOOLS_WARBLE = new Buff({
    name: `Tragicomedy: Fool's Warble${rank}`,
    duration: 60 * 3,
    stats: [[Stat.DmgBonus, [48, 60, 72, 84, 96][r]!, Type.Heavy]],
  });
  return new Weapon({
    id: 21040026,
    weaponType: WeaponType.Gauntlets, name: `Tragicomedy${rank}`,
    stats: [[Stat.BaseAtk, 587.5], [Stat.CritRate, 24.3], [Stat.BonusAtk, [12, 15, 18, 21, 24][r]!]],
    grants: [{ on: onCast(Cast.Basic, Cast.Intro), buff: FOOLS_WARBLE }],
  });
});

export const BLAZING_JUSTICE = refinements((r, rank) => {
  const DARKNESS_BREAKER = new Buff({
    name: `Blazing Justice: Darkness Breaker${rank}`, duration: 60 * 6,
    stats: [
      [Stat.DefPen, [8, 10, 12, 14, 16][r]!],
      [Stat.Amp, [50, 62.5, 75, 87.5, 100][r]!, Subtype.SpectroFrazzle],
    ],
  });
  return new Weapon({
    id: 21040036,
    weaponType: WeaponType.Gauntlets, name: `Blazing Justice${rank}`,
    stats: [[Stat.BaseAtk, 587.5], [Stat.CritDmg, 48.6], [Stat.BonusAtk, [12, 15, 18, 21, 24][r]!]],
    grants: [{ on: onCast(Cast.Basic), buff: DARKNESS_BREAKER }],
  });
});

export const SOLSWORN_CIPHERS = refinements((r, rank) => {
  const SUNWARD_AMP = new Buff({
    name: `Solsworn Ciphers: Sunward${rank} (intro/echo)`,
    duration: 60 * 15,
    stats: [[Stat.Amp, [32, 40, 48, 56, 64][r]!, Type.Echo]],
  });
  const SUNWARD_IGNORE = new Buff({
    name: `Solsworn Ciphers: Sunward${rank} (echo dmg)`,
    duration: 60 * 6,
    stats: [[Stat.DefIgnore, [10, 12.5, 15, 17.5, 20][r]!, Attribute.Aero]],
  });
  return new Weapon({
    id: 21040066,
    weaponType: WeaponType.Gauntlets, name: `Solsworn Ciphers${rank}`,
    stats: [[Stat.BaseAtk, 587.5], [Stat.CritDmg, 48.6], [Stat.BonusAtk, [12, 15, 18, 21, 24][r]!]],
    grants: [
      { on: onCast(Cast.Intro, Cast.Echo), buff: SUNWARD_AMP },
      { on: onType(Type.Echo), buff: SUNWARD_IGNORE, onHit: true },
    ],
  });
});

export const IUNO_SIG = refinements((r, rank) => {
  const PLENILUNE_DMG = new Buff({
    name: `Moongazer's Sigil: Plenilune Radiance${rank} (intro/lib)`,
    duration: 60 * 15,
    stats: [[Stat.DmgBonus, [20, 25, 30, 35, 40][r]!, Type.Liberation]],
  });
  const MOONGAZER_INTRO = new Buff({
    name: `Moongazer's Sigil: Plenilune Radiance${rank} (intro)`, duration: 60 * 3,
    stats: [[Stat.DefIgnore, 5 * [7.2, 8.4, 9.6, 10.8, 12][r]!, Type.Liberation]],
  });
  const MOONGAZER_STACKS = new Buff({
    name: `Moongazer's Sigil: Plenilune Radiance${rank} (shield)`, maxStacks: 5, duration: 60 * 7,
    stats: [[Stat.DefIgnore, [7.2, 8.4, 9.6, 10.8, 12][r]!, Type.Liberation]], perStack: true,
    when: () => !isHeld(MOONGAZER_INTRO),
  });
  return new Weapon({
    id: 21040046,
    weaponType: WeaponType.Gauntlets, name: `Moongazer's Sigil${rank}`,
    stats: [[Stat.BaseAtk, 500], [Stat.CritRate, 36], [Stat.BonusAtk, [12, 15, 18, 21, 24][r]!]],
    grants: [
      { on: onCast(Cast.Intro, Cast.Liberation), buff: PLENILUNE_DMG },
      { on: onCast(Cast.Intro), buff: MOONGAZER_INTRO },
      { on: onApplied(SHIELD), buff: MOONGAZER_STACKS, stacks: () => applied(SHIELD) },
    ],
  });
});

export const DAYBREAKERS_SPINE = refinements((r, rank) => {
  const SUTURING_DAYLINE_SPECTRO = new Buff({
    name: `Daybreaker's Spine: Suturing Dayline${rank} (basic)`,
    duration: 60 * 4,
    stats: [[Stat.DmgBonus, [20, 25, 30, 35, 40][r]!, Attribute.Spectro]],
  });
  const SUTURING_DAYLINE_STRAIN = new Buff({
    name: `Daybreaker's Spine: Suturing Dayline${rank} (strain)`, duration: 60 * 6,
    stats: [[Stat.Amp, [20, 25, 30, 35, 40][r]!, Type.Basic], [Stat.DefIgnore, [10, 12.5, 15, 17.5, 20][r]!,
      Type.Basic]],
  });
  return new Weapon({
    id: 21040056,
    weaponType: WeaponType.Gauntlets, name: `Daybreaker's Spine${rank}`,
    stats: [[Stat.BaseAtk, 587.5], [Stat.CritRate, 24.3], [Stat.BonusAtk, [12, 15, 18, 21, 24][r]!]],
    grants: [
      { on: onType(Type.Basic), buff: SUTURING_DAYLINE_SPECTRO, onHit: true },
      { on: onInflict(TUNE_STRAIN_SHIFTING), buff: SUTURING_DAYLINE_STRAIN },
    ],
  });
});
