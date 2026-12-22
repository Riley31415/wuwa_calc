import { WeaponType, Stat, Attribute, Type, Cast, BuffTarget } from "../engine/def/stats.js";
import { Buff } from "../engine/def/gear.js";
import { Weapon, refinements } from "../engine/def/resonator.js";
import { casting, currentTeam, currentMember, applied, onCast, onApplied, isActive, isType, addBuff, applyCurrent, removeStack, revokeCurrent, setStacksSelf, applyTeam, extendCurrent, isHeld, addGain, addStat, frozenStacks } from "../engine/hooks/context.js";
import { SHIELD, HEALS, inflictedNegativeStatusBy } from "../engine/def/status.js";

export const VERDANT_SUMMIT = refinements((r, rank) => {
  const SWORDSWORN_STACKS = new Buff({
    name: `Verdant Summit: Swordsworn${rank}`, maxStacks: 2, duration: 60 * 14,
    stats: [[Stat.DmgBonus, [24, 30, 36, 42, 48][r]!, Type.Heavy]], perStack: true,
  });
  return new Weapon({
    id: 21010016,
    weaponType: WeaponType.Broadblade, name: `Verdant Summit${rank}`,
    stats: [[Stat.BaseAtk, 587.5], [Stat.CritDmg, 48.6], [Stat.DmgBonus, [12, 15, 18, 21, 24][r]!]],
    grants: [{ on: onCast(Cast.Intro, Cast.Liberation), buff: SWORDSWORN_STACKS }],
  });
});

export const AGES_OF_HARVEST = refinements((r, rank) => {
  const AGELESS_MARKING = new Buff({
    name: `Ages of Harvest: Ageless Marking${rank}`,
    duration: 60 * 12,
    stats: [[Stat.DmgBonus, [24, 30, 36, 42, 48][r]!, Type.Skill]],
  });
  const ETHEREAL_ENDOWMENT = new Buff({
    name: `Ages of Harvest: Ethereal Endowment${rank}`,
    duration: 60 * 12,
    stats: [[Stat.DmgBonus, [24, 30, 36, 42, 48][r]!, Type.Skill]],
  });
  return new Weapon({
    id: 21010026,
    weaponType: WeaponType.Broadblade, name: `Ages of Harvest${rank}`,
    stats: [[Stat.BaseAtk, 587.5], [Stat.CritRate, 24.3], [Stat.DmgBonus, [12, 15, 18, 21, 24][r]!]],
    grants: [
      { on: onCast(Cast.Intro), buff: AGELESS_MARKING },
      { on: onCast(Cast.Skill), buff: ETHEREAL_ENDOWMENT },
    ],
  });
});

export const THUNDERFLARE_DOMINION = refinements((r, rank) => {
  const THUNDERBLAZE_DMG = new Buff({
    name: `Thunderflare Dominion: Thunderblaze Eminence${rank} (intro/skill)`,
    duration: 60 * 15,
    stats: [[Stat.DmgBonus, [20, 25, 30, 35, 40][r]!, Type.Heavy]],
  });
  const THUNDERBLAZE_DEF = new Buff({
    name: `Thunderflare Dominion: Thunderblaze Eminence${rank} (shield)`, maxStacks: 5, duration: 60 * 7,
    stats: [[Stat.DefIgnore, [7.2, 8.4, 9.6, 10.8, 12][r]!, Type.Heavy]], perStack: true,
  });
  return new Weapon({
    id: 21010046,
    weaponType: WeaponType.Broadblade, name: `Thunderflare Dominion${rank}`,
    stats: [[Stat.BaseAtk, 675], [Stat.CritRate, 12.15], [Stat.BonusAtk, [12, 15, 18, 21, 24][r]!]],
    grants: [
      { on: onCast(Cast.Intro, Cast.Skill), buff: THUNDERBLAZE_DMG },
      { on: onApplied(SHIELD), buff: THUNDERBLAZE_DEF, stacks: () => applied(SHIELD) },
    ],
  });
});

export const WILDFIRE_MARK = refinements((r, rank) => {
  const WILDFIRE_TEAM = new Buff({
    name: `Wildfire Mark: Blazing Starfire${rank} (team)`,
    duration: 60 * 30,
    stats: [[Stat.DmgBonus, [24, 30, 36, 42, 48][r]!, Attribute.Fusion]],
  });
  const WILDFIRE_EXTENDED = new Buff({});
  const WILDFIRE_LIB_DMG: Buff = new Buff({
    name: `Wildfire Mark: Blazing Starfire${rank}`,
    duration: 60 * 6,
    stats: [[Stat.DmgBonus, [24, 30, 36, 42, 48][r]!, Type.Liberation]],
    updateDebuffs: () => {
      if (!isType(Type.Heavy) || isHeld(WILDFIRE_EXTENDED)) return;
      extendCurrent(WILDFIRE_LIB_DMG, 60 * 4);
      applyCurrent(WILDFIRE_EXTENDED, 1);
      applyTeam(WILDFIRE_TEAM, 1);
    },
  });
  return new Weapon({
    id: 21010036,
    weaponType: WeaponType.Broadblade, name: `Wildfire Mark${rank}`,
    stats: [[Stat.BaseAtk, 587.5], [Stat.CritDmg, 48.6], [Stat.BonusAtk, [12, 15, 18, 21, 24][r]!]],
    grants: [{ on: onCast(Cast.Intro, Cast.Liberation), buff: WILDFIRE_LIB_DMG }],
    updateBuffs: () => { if (casting(Cast.Intro) || casting(Cast.Liberation)) revokeCurrent(WILDFIRE_EXTENDED); },
  });
});

export const JINGRAN_SIG = refinements((r, rank) => {
  const NATURES_ORDER = new Buff({
    name: `Thousandfold Deliverance: Nature's Order${rank}`, maxStacks: 6, duration: 60 * 7, lostOnSwap: true,
    stats: [[Stat.CritDmg, [4, 5, 6, 7, 8][r]!]], perStack: true,
    applyStats: () => { if (frozenStacks() >= 6) addStat(Stat.CritRate, [12, 15, 18, 21, 24][r]!, Type.Heavy); },
  });
  // A buff, not a stat on the press: the summons the heavy queues are actions of their own
  // and get the same DEF ignore.
  const CRADLE_SPENT: Buff = new Buff({
    name: `Thousandfold Deliverance: Cradle of Life${rank} (spent)`, maxStacks: 2, duration: 60 * 2,
    stats: [[Stat.DefIgnore, [15, 17.5, 20, 22.5, 25][r]!, Type.Heavy]], perStack: true,
  });
  const CRADLE_OF_LIFE: Buff = new Buff({
    name: `Thousandfold Deliverance: Cradle of Life${rank}`, maxStacks: 6, duration: 60 * 7, lostOnSwap: true,
    updateBuffs: () => {
      if (!casting(Cast.Heavy)) return;
      const spent = Math.min(frozenStacks(), 2);
      if (!spent) return;
      removeStack(CRADLE_OF_LIFE, spent);
      setStacksSelf(CRADLE_SPENT, spent);
    },
  });
  return new Weapon({
    id: 21010076,
    weaponType: WeaponType.Broadblade, name: `Thousandfold Deliverance${rank}`,
    stats: [[Stat.BaseAtk, 412.5], [Stat.BonusHp, 72.225], [Stat.DmgBonus, [12, 15, 18, 21, 24][r]!]],
    grants: [
      { on: onCast(Cast.Intro), buff: NATURES_ORDER },
      { on: onCast(Cast.Intro), buff: CRADLE_OF_LIFE },
      { on: onApplied(SHIELD), buff: NATURES_ORDER, stacks: () => applied(SHIELD) },
      { on: onApplied(SHIELD), buff: CRADLE_OF_LIFE, stacks: () => applied(SHIELD) },
    ],
  });
});

export const STARFIELD_CALIBRATOR = refinements((r, rank) => {
  const DEFINITE_SOLUTION_TEAM = new Buff({
    name: `Starfield Calibrator: Definite Solution${rank} (team)`,
    duration: 60 * 4,
    stats: [[Stat.CritDmg, [20, 25, 30, 35, 40][r]!]], when: isActive,
  });
  const DEFINITE_SOLUTION: Buff = new Buff({
    name: `Starfield Calibrator: Definite Solution${rank} (ready)`,
    updateBuffs: () => {
      if (!casting(Cast.Skill)) return;
      addGain({ concerto: [800, 1000, 1200, 1400, 1600][r]! });
      revokeCurrent(DEFINITE_SOLUTION);
    },
  });
  return new Weapon({
    id: 21010066,
    weaponType: WeaponType.Broadblade, name: `Starfield Calibrator${rank}`,
    stats: [[Stat.BaseAtk, 412.5], [Stat.ER, 77.04], [Stat.BonusDef, [16, 20, 24, 28, 32][r]!]],
    combatStart: () => applyCurrent(DEFINITE_SOLUTION, 1),
    grants: [
      { on: onApplied(HEALS), buff: DEFINITE_SOLUTION_TEAM, to: BuffTarget.Team },
      { on: onCast(Cast.Outro), buff: DEFINITE_SOLUTION },
    ],
  });
});

export const KUMOKIRI = refinements((r, rank) => {
  const THREAD_OF_FATE_BONUS = new Buff({
    name: `Kumokiri: Thread of Fate${rank} (team)`,
    duration: 60 * 15,
    stats: [[Stat.DmgBonus, [24, 30, 36, 42, 48][r]!]],
  });
  const THREAD_OF_FATE_STACKS = new Buff({
    name: `Kumokiri: Thread of Fate${rank}`, maxStacks: 3, duration: 60 * 15,
    stats: [[Stat.DmgBonus, [8, 10, 12, 14, 16][r]!, Type.Liberation]], perStack: true,
    hitGlobal() {
      if (frozenStacks() < 3) return;
      for (const m of currentTeam().slots) if (m.resonator && inflictedNegativeStatusBy(m)) addBuff(m.resonator,
        THREAD_OF_FATE_BONUS, 1);
    },
  });
  return new Weapon({
    id: 21010056,
    weaponType: WeaponType.Broadblade, name: `Kumokiri${rank}`,
    stats: [[Stat.BaseAtk, 500], [Stat.CritRate, 36], [Stat.BonusAtk, [12, 15, 18, 21, 24][r]!]],
    grants: [{ on: onCast(Cast.Intro), buff: THREAD_OF_FATE_STACKS }],
    hitGlobal: () => { if (inflictedNegativeStatusBy(currentMember())) applyCurrent(THREAD_OF_FATE_STACKS, 1); },
  });
});
