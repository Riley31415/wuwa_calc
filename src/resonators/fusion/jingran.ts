import { Stat, Attribute, WeaponType, Type, Cast, Input, Node, Scaling, BuffTarget, Position, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { onAction, runningAction, currentCast, isActive, currentTeam, inflicting, runningBullet, applied, queue, applyCurrent, removeStack, stacksOfTeam, revokeTeam, isHeld, revokeCurrent, applyTeam, addGain, addForte1, forte2, addStatAs, addStat, finalStat, frozenStacks } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { SWAP, ActionGroup, Action } from "../../engine/def/action.js";
import { START } from "../../engine/def/markers.js";
import { DODGE_GRANTS, DODGE_LACKS } from "../../engine/def/dodge.js";
import { ActionField } from "../../engine/def/field.js";
import { SHIELD, gainShield } from "../../engine/def/status.js";
import { JINGRAN_SIG, THUNDERFLARE_DOMINION, VERDANT_SUMMIT } from "../../weapons/broadblade.js";
import { NEW_STD_BRAUDBLADE, LUSTROUS_RAZOR } from "../../weapons/standard.js";
import { AUTUMNTRACE, AUREATE_ZENITH } from "../../weapons/battlepass.js";
import { MYRIAD_SNARE_MAINSLOT, LAMP_5PC, LAMP_2PC, MYRIAD_SNARE } from "../../echoes/mengzhou.js";
import { TUNE_BREAK, tuneBreak } from "../../engine/def/tunebreak.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { COV_3PC } from "../../echoes/septimont.js";
import { timed } from "../timed.js";
import FRAMES from "../../../import/1212.json" with { type: "json" };

function jingranAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Fusion, scaling: Scaling.Atk, ...def });
}

const YANG_FONT = new Buff({ name: "Jingran: Yang Font" });
const YIN_VESSEL = new Buff({ name: "Jingran: Yin Vessel" });

const YANG_CLEANSE = new Buff({ name: "Jingran: Cleanse of Impurity (Yang)", duration: 60 * 4, lostOnSwap: true,
  lostWith: YANG_FONT });
const YIN_CLEANSE = new Buff({ name: "Jingran: Cleanse of Impurity (Yin)", duration: 60 * 4, lostOnSwap: true,
  lostWith: YIN_VESSEL });

const forteHeavy = (from: Buff, to: Buff) => ({
  updateBuffs: () => {
    revokeCurrent(from);
    applyCurrent(to, 1);
    if (forte2() <= 0) return;
    applyCurrent(JINGRAN_FIRE_OF_LIFE, 1);
    queue(ACTION_LIB_FUA);
    addGain({ forte2: -2500, forte1: forte2() > 2500 ? 200 : 0 });
  },
});

function hp(): number {
  return finalStat(Stat.BaseHp);
}

function def(): number {
  return finalStat(Stat.BaseDef);
}

const BA1 = jingranAction("Devil's Bane 1", timed(FRAMES["12120101 AM_Attack_G_01"],
  { cast: Cast.Basic, castPosition: Position.Grounded, holds: YANG_FONT }));
const MA = jingranAction("Edge of Life and Death Plunge", timed(FRAMES["12120501 AM_AirAttack_End midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, endPosition: Position.Grounded }));

const EBA1 = jingranAction("Drink Soul 1", timed(FRAMES["12120201 AM_Attack_N_01"],
  { cast: Cast.Basic, inputPriority: 1, castPosition: Position.Grounded, holds: YIN_VESSEL }));

const DC = jingranAction("Light Watch", timed(FRAMES["12120105 AM_Attack_G_03_Child"], { cast: Cast.DodgeCounter,
  holds: YANG_FONT, type: Type.Heavy }));
const EDC = jingranAction("Nether Dive", timed(FRAMES["12120205 AM_Attack_N_03_Child"], { cast: Cast.DodgeCounter,
  inputPriority: 11, holds: YIN_VESSEL, type: Type.Heavy }));

const Skill1 = jingranAction("Scorching Yang", timed(FRAMES["12120301 AM_Skill_G_01"],
  { cast: Cast.Skill, endPosition: Position.Midair, holds: YANG_FONT, castPosition: Position.Grounded,
    updateBuffs: () => applyCurrent(YANG_CLEANSE, 1) }));
const Skill2 = jingranAction("Afterlife's Guide", timed([FRAMES["12120401 AM_Skill_G_02"],
  FRAMES["12120401 AM_Skill_G_02_End"]], { cast: Cast.Skill, inputPriority: 1, castPosition: Position.Midair,
  endPosition: Position.Grounded, holds: YANG_CLEANSE, type: Type.Heavy,
  updateBuffs: () => revokeCurrent(YANG_CLEANSE) }));
const ESkill1 = jingranAction("Encroaching Yin", timed(FRAMES["12120301 AM_Skill_G_01"],
  { cast: Cast.Skill, endPosition: Position.Midair, holds: YIN_VESSEL, castPosition: Position.Grounded,
    updateBuffs: () => applyCurrent(YIN_CLEANSE, 1) }));
const ESkill2 = jingranAction("Netherworld Traverse", timed([FRAMES["12120402 AM_Skill_N_02"],
  FRAMES["12120402 AM_Skill_N_02_End midair"]], { cast: Cast.Skill, inputPriority: 1, castPosition: Position.Midair,
  endPosition: Position.Grounded, holds: YIN_CLEANSE, type: Type.Heavy,
  updateBuffs: () => revokeCurrent(YIN_CLEANSE) }));

const Lib = jingranAction("Burial of Thousand Souls", timed(FRAMES["12120801 AM_Burst01"], { cast: Cast.Liberation,
  type: Type.Heavy, castForte1: 200 }));
const ACTION_LIB_FUA = jingranAction("Liberation - Chimei Wangliang", { endSkill: 54, node: Node.Liberation,
  type: Type.Heavy, bullets: [{ hitFrame: 54, commitFrame: 0, mv: 8351 }]});

const Intro = jingranAction("Question the Tombs", timed(FRAMES["12121001 AM_Skill_Qte_G"],
    { cast: Cast.Intro, updateBuffs: () => {
    const shroud = stacksOfTeam(JINGRAN_GHOST_SHROUD);
    if (shroud) { revokeTeam(JINGRAN_GHOST_SHROUD); applyCurrent(JINGRAN_FORTUNE, shroud); }
  } }));
// Lowered from 11: above 10 an Outro would cut into a Liberation holding 10
const Outro = jingranAction("Rising Fortune and Ebbing Evil", { cast: Cast.Outro, endSkill: 0, castPriority: 10,
  type: Type.Outro, bullets: [{ hitFrame: 0, mv: 79500 }], resetForte2: true,
  updateBuffs: () => revokeCurrent(JINGRAN_FORTUNE)
});
const FHA = jingranAction("Stardome Meander", timed(FRAMES["12120601 AM_Skill_G_SP"],
  { minForte1: 300, holds: YANG_FONT, node: Node.Forte, cast: Cast.Heavy, ...forteHeavy(YANG_FONT, YIN_VESSEL),
  castForte2: 0, castEnergy: 0 }));
const EFHA = jingranAction("Soul Raid", timed(FRAMES["12120701 AM_Skill_N_SP"], { minForte1: 300, holds: YIN_VESSEL,
  node: Node.Forte, cast: Cast.Heavy, ...forteHeavy(YIN_VESSEL, YANG_FONT), castForte2: 0, castEnergy: 0 }));

function hpSteps(): number { return Math.floor(Math.min(hp(), 50000) / 1000); }

const JINGRAN_GHOST_SHROUD = new Buff({ name: "Jingran: Ghost Shroud", maxStacks: 50 });

const JINGRAN_EARTH_CHARM = new Buff({ name: "Jingran: Earth Charm", duration: 60 * 15 });
const JR_INHERENT_1 = new Inherent({
  name: "Inherent: Hark the Dust",
  updateBuffs: () => {
    if (runningAction(Intro) || runningAction(Skill1) || runningAction(ESkill1)) applyCurrent(JINGRAN_EARTH_CHARM, 1);
  },
});

const JINGRAN_FORTUNE = new Buff({
  name: "Jingran: Fortune in Disguise", maxStacks: 50, duration: 60 * 15,
  readsStats: [Stat.BaseHp],
  convertStats: () => {
    const steps = hpSteps();
    addStat(Stat.DmgBonus, Math.min(2.5, 0.05 * steps) * frozenStacks(), Attribute.Fusion);
  },
});

const JINGRAN_FIXATION = new Buff({ name: "Jingran: Fixation" });
const VESTIGE_COOLDOWN = new Buff({ duration: 30 });
const vestige = (): void => {
  if (currentTeam().slot.resonator === JINGRAN_RESONATOR || !applied(SHIELD) || stacksOfTeam(VESTIGE_COOLDOWN)) return;
  applyTeam(VESTIGE_COOLDOWN, 1);
  applyTeam(JINGRAN_GHOST_SHROUD, 2);
  if (!stacksOfTeam(JINGRAN_FIXATION)) return;
  revokeTeam(JINGRAN_FIXATION);
  applyTeam(JINGRAN_GHOST_SHROUD, 15);
};
const JR_INHERENT_2 = new Inherent({
  name: "Inherent: Trace the Vestige",
  combatStart: () => {
    applyTeam(VESTIGE, 1);
    applyTeam(JINGRAN_FIXATION, 1);
    applyTeam(JINGRAN_GHOST_SHROUD, 25);
  },
  grants: [{ on: onAction(Outro), buff: JINGRAN_FIXATION, to: BuffTarget.Team }],
});

const JINGRAN_HP_TO_FUSION = new Buff({
  name: "Jingran: Nether to Light",
  readsStats: [Stat.BaseHp, Stat.BaseDef],
  convertStats: () => {
    addStat(Stat.FlatDef, -def());
    const steps = hpSteps();
    addStat(Stat.HealingReceived, 6.2 * steps);
    addStat(Stat.DmgBonus, 1.5 * steps, Attribute.Fusion);
  },
});
const JINGRAN_HP_TO_ATK = new Buff({
  name: "Jingran: Yang Changes, Yin Unites",
  readsStats: [Stat.BaseHp],
  convertStats: () => {
    const steps = hpSteps();
    addStat(Stat.FlatAtk, 36 * steps);
    if (isHeld(JR_EVERFLOW)) addStatAs(JR_S3, Stat.FlatAtk, 14 * steps);
  },
});

function fireSteps(): number { return Math.max(0, Math.floor((Math.min(hp(), 50000) - 25000) / 1000)); }

const JINGRAN_FIRE_OF_LIFE = new Buff({
  name: "Jingran: Fire of Life",
  readsStats: [Stat.BaseHp],
  convertStats: () => {
    if (runningBullet(FHA, -1)) addStat(Stat.AddMv, 2165 * fireSteps());
    if (runningBullet(EFHA, -1)) addStat(Stat.AddMv, 2110 * fireSteps());
  },
  afterAction: () => {
    if (!runningAction(FHA) && !runningAction(EFHA)) return;
    revokeCurrent(JINGRAN_FIRE_OF_LIFE);
  },
});

const JR_S1 = new Sequence({
  name: "Jingran S1: Yin and Yang in Harmony, the Ultimate Law of Being",
  applyStats: () => {
    if (runningAction(Skill1) || runningAction(Skill2) || runningAction(ESkill1) || runningAction(ESkill2))
      addStat(Stat.MulMv, 80);
  },
});

const NETHERWORLDS_BOON = new Buff({
  name: "Jingran S2: Netherworld's Boon",
  updateBuffs: () => {
    if (runningAction(FHA) || runningAction(EFHA)) addGain({ energy: 3125 });
  },
  applyStats: () => {
    if (runningAction(FHA) || runningAction(EFHA)) addStat(Stat.Amp, 180);
  },
  afterAction: () => {
    if (runningAction(FHA) || runningAction(EFHA)) revokeCurrent(NETHERWORLDS_BOON);
  },
});
const JR_S2 = new Sequence({
  name: "Jingran S2: A Solitary Lantern, Across Lands Shade-Trodden",
  combatStart: () => { addForte1(300); applyCurrent(NETHERWORLDS_BOON, 1); },
  applyStats: () => {
    if (runningAction(FHA) || runningAction(EFHA)) addStat(Stat.MulMv, 46);
  },
});

const JR_EVERFLOW = new Buff({
  name: "Jingran S3: Yin-Yang Everflow",
  duration: 60 * 15,
});
const JR_S3 = new Sequence({
  name: "Jingran S3: World's Course Shifts, Each to Their Rightful Paths",
  updateBuffs: () => {
    if (runningAction(FHA) || runningAction(EFHA)) applyTeam(JINGRAN_GHOST_SHROUD, 5);
  },
  grants: [{ on: onAction(Lib), buff: JR_EVERFLOW }],
});

const WHERE_REALITY_MEETS = new Buff({
  name: "Jingran S4: Where Reality Meets Illusion, Where Living Meet Dead",
  duration: 60 * 30,
  stats: [[Stat.DmgBonus, 20]],
});
const JR_S4 = new Sequence({
  name: "Jingran S4: Where Reality Meets Illusion, Where Living Meet Dead",
  hitGlobal: () => { if (applied(SHIELD)) applyTeam(WHERE_REALITY_MEETS, 1); },
});

const JR_S5 = new Sequence({ name: "Jingran S5: Ends Return to Beginnings, Truth of Life Laid Bare" });

const PARADE_FIELD = new ActionField("Jingran: Parade of Thousand Souls");
const ACTION_PARADE_FUA = ACTION_LIB_FUA.variant(ACTION_LIB_FUA.label, { field: PARADE_FIELD });

const JR_PARADE = new Buff({
  name: "Jingran S6: Parade of Thousand Souls", maxStacks: 8, duration: 60 * 15,
  field: PARADE_FIELD,
  updateBuffs: () => {
    if (runningAction(Lib) || runningAction(ACTION_LIB_FUA) || runningAction(ACTION_PARADE_FUA) || !currentCast()
      .bullets.length) return;
    removeStack(JR_PARADE, 1);
    queue(ACTION_PARADE_FUA);
  },
});
const JR_S6 = new Sequence({
  name: "Jingran S6: As Favors and Feuds Fade, New Stories Await",
  grants: [{ on: onAction(Lib), buff: JR_PARADE, stacks: 8 }],
  applyStats: () => {
    addStat(Stat.DamageReduce, -40, Type.Heavy);
    if (runningAction(ACTION_LIB_FUA) || runningAction(ACTION_PARADE_FUA)) addStat(Stat.MulMv, 80);
  },
});

const JR_SEQUENCES = [JR_S1, JR_S2, JR_S3, JR_S4, JR_S5, JR_S6];

const JINGRAN_TALENTS = new Talent({
  name: "Jingran: Talents",
  stats: [[Stat.CritRate, 8], [Stat.BonusHp, 11.9999997]],
});

const ShadowStep = jingranAction("Shadow Step", { cast: Cast.GroundDodge, castStamina: -2000,
  castPosition: Position.Grounded,
  lacks: DODGE_LACKS, grants: DODGE_GRANTS, chainFrame: 20, endSkill: 26, animPriority: { 20: 0 }, castPriority: 6,
    type: Type.Basic,
  scaling: Scaling.Fixed, bullets: [{ hitFrame: 4, mv: 3000 },
  { hitFrame: 16, mv: 2500 }]});
const BA2 = jingranAction("Devil's Bane 2", timed(FRAMES["12120102 AM_Attack_G_02"],
  { cast: Cast.Basic, inputPriority: 2, after: [BA1, MA, ShadowStep,
  Skill2, EFHA, Intro, TUNE_BREAK], holds: YANG_FONT }));
const BA3 = jingranAction("Devil's Bane 3", timed(FRAMES["12120103 AM_Attack_G_03"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA2], holds: YANG_FONT, type: Type.Heavy }));
const BA4 = jingranAction("Devil's Bane 4", timed(FRAMES["12120104 AM_Attack_G_04"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA3, DC], holds: YANG_FONT, type: Type.Heavy }));
const EBA2 = jingranAction("Drink Soul 2", timed(FRAMES["12120202 AM_Attack_N_02"],
  { cast: Cast.Basic, inputPriority: 2, after: [EBA1, MA, ShadowStep,
  ESkill2, FHA, Intro, TUNE_BREAK], holds: YIN_VESSEL }));
const EBA3 = jingranAction("Drink Soul 3", timed(FRAMES["12120203 AM_Attack_N_03"],
  { cast: Cast.Basic, inputPriority: 2, after: [EBA2], holds: YIN_VESSEL, type: Type.Heavy }));
const EBA4 = jingranAction("Drink Soul 4", timed(FRAMES["12120204 AM_Attack_N_04"],
  { cast: Cast.Basic, inputPriority: 2, after: [EBA3, EDC], holds: YIN_VESSEL, type: Type.Heavy }));

export const JINGRAN_RESONATOR = new Resonator({
  id: 1212,
  body: Body.MaleM,
  release: 3.65,
  name: "Jingran",
  stats: [[Stat.BaseHp, 15375], [Stat.BaseAtk, 312.5]],
  talent: JINGRAN_TALENTS,
  inherent1: JR_INHERENT_1,
  inherent2: JR_INHERENT_2,
  element: Attribute.Fusion,
  weapon: WeaponType.Broadblade,
  color: "#f2c13c",
  actions: [BA1, BA2, BA2.onInput(Input.SwapIn, timed(FRAMES["12120102 AM_Attack_G_02"],
    { castPosition: Position.Grounded, holds: YANG_FONT })), BA3, BA4, MA,
    MA.swapIn(), EBA1, EBA2, EBA2.onInput(Input.SwapIn, timed(FRAMES["12120202 AM_Attack_N_02"],
      { castPosition: Position.Grounded, holds: YIN_VESSEL })), EBA3,
    EBA4, DC, EDC, Skill1,
    Skill2, ESkill1, ESkill2, Lib, Intro, Outro, FHA, EFHA, ShadowStep, tuneBreak(94, 94, [0, 94], [0, 64],
    [[4, 17334], [26, 22666], [80, 120000]])],
  maxEnergy: 12500,
  forteScale: [1, 0.01, 1],
  maxForte1: 300,
  maxForte2: 10000,

  combatStart: () => {
    applyCurrent(JINGRAN_HP_TO_FUSION, 1);
    applyCurrent(JINGRAN_HP_TO_ATK, 1);
    applyCurrent(YANG_FONT, 1);
  },

  updateDebuffs: () => {
    if (isActive() && isHeld(JINGRAN_EARTH_CHARM)) gainShield();
  },

  grants: [{ on: inflicting(() => applied(SHIELD) > 0), buff: JINGRAN_GHOST_SHROUD, stacks: () => applied(SHIELD),
    to: BuffTarget.Team }],

});
const VESTIGE = new Buff({ updateBuffs: vestige, hitGlobal: vestige });

const Skill12 = new ActionGroup([Skill1, Skill2], "Scorching Yang + Afterlife's Guide");
const ESkill12 = new ActionGroup([ESkill1, ESkill2], "Encroaching Yin + Netherworld Traverse");
const EBA234 = new ActionGroup([EBA2, EBA3, EBA4]);
const BA234 = new ActionGroup([BA2, BA3, BA4]);

const JR_ROTATION = new Rotation([
  Intro,
  Lib, FHA,
  EBA234, EFHA,
  Skill12, FHA,
  ESkill12, EFHA,
  MYRIAD_SNARE, Outro,
]);

const JR_ROTATION_S2 = new Rotation([
  START, BA1.insta(), FHA.insta(), SWAP,

  Intro,
  Lib, EFHA,
  BA234, FHA,
  ESkill12, EFHA,
  Skill12, FHA,
  MYRIAD_SNARE, Outro,
]);

export const JINGRAN = new Loadout({
  id: 12121,
  resonator: JINGRAN_RESONATOR,
  weapons: [JINGRAN_SIG, NEW_STD_BRAUDBLADE, THUNDERFLARE_DOMINION, LUSTROUS_RAZOR, VERDANT_SUMMIT, AUTUMNTRACE,
    AUREATE_ZENITH],
  echoes: new Echoes({
    sets: [new EchoLoadout(MYRIAD_SNARE_MAINSLOT, LAMP_5PC),
  new EchoLoadout(MYRIAD_SNARE_MAINSLOT, COV_3PC, LAMP_2PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.HP4, Mainstat.Fusion3, Mainstat.ATK1, Mainstat.HP1),
    substats: substats(Substat.CritRate, Substat.CritDmg, Substat.HpPct, Substat.Heavy, Substat.AtkPct,
      Substat.FlatAtk),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.HpPct, Substat.Heavy, Substat.AtkPct,
      Substat.FlatHp, Substat.FlatAtk),
  }),
  rotation: { 0: JR_ROTATION, 2: JR_ROTATION_S2 },
  sequences: JR_SEQUENCES,
});
