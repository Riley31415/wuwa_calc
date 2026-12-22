import { Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, BuffTarget, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { onAction, runningAction, currentCast, isActive, currentTeam, inflicting, runningBullet, applied, queue, applyCurrent, removeStack, stacksOfTeam, revokeTeam, isHeld, revokeCurrent, applyTeam, addGain, addForte1, forte2, addStatAs, addStat, finalStat, frozenStacks } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { SWAP, ActionGroup, Action, SUCCESSFUL_DODGE } from "../../engine/def/action.js";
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

const BA1 = jingranAction("Basic - Devil's Bane 1", { input: Input.Basic, castPosition: Position.Grounded,
  holds: YANG_FONT, animFrames: 20, animPriority: { 20: 0 }, castPriority: 2, node: Node.Normal, cast: Cast.Basic,
  type: Type.Basic, bullets: [{ hitFrame: 14, mv: 3982, energy: 67, concerto: 134, offtune: 2136 }]});
const MA = jingranAction("Mid-air - Edge of Life and Death Plunge", { castStamina: -3000, input: Input.Basic,
  castPosition: Position.Midair,
  endPosition: Position.Grounded, castPriority: 6, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 0, mv: 9245, energy: 155, concerto: 310, offtune: 4960 }] });

const EBA1 = jingranAction("Basic - Drink Soul 1", { input: Input.Basic, inputPriority: 1,
  castPosition: Position.Grounded, holds: YIN_VESSEL, animFrames: 20, animPriority: { 20: 0 }, castPriority: 2,
  node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [{ hitFrame: 12, mv: 4474, energy: 75,
    concerto: 150,
  offtune: 2400 }]});

const DC = jingranAction("Dodge Counter - Light Watch", { inputPriority: 10, input: Input.Basic,
  after: [SUCCESSFUL_DODGE],
  holds: YANG_FONT, animFrames: 67, animPriority: { 67: 0 }, castPriority: 2, node: Node.Normal,
  cast: Cast.DodgeCounter, type: Type.Heavy, bullets: [
    { hitFrame: 6, mv: 7457, energy: 126, concerto: 251, offtune: 4001 },
    { hitFrame: 18, mv: 7457, energy: 126, concerto: 251, offtune: 4001 },
    { hitFrame: 43, mv: 9943, energy: 167, concerto: 334, offtune: 5335 },
  ], castForte1: 100 });
const EDC = jingranAction("Dodge Counter - Nether Dive", { input: Input.Basic, inputPriority: 11,
  after: [SUCCESSFUL_DODGE], holds: YIN_VESSEL, animFrames: 46, animPriority: { 46: 0 }, castPriority: 2,
  node: Node.Normal, cast: Cast.DodgeCounter, type: Type.Heavy, bullets: [
    { hitFrame: 12, mv: 4970, energy: 84, concerto: 167, offtune: 2666 },
    { hitFrame: 20, mv: 4970, energy: 84, concerto: 167, offtune: 2666 },
    { hitFrame: 28, mv: 4970, energy: 84, concerto: 167, offtune: 2666 },
    { hitFrame: 36, mv: 4970, energy: 84, concerto: 167, offtune: 2666 },
  ], castForte1: 100 });

const Skill1 = jingranAction("Skill - Scorching Yang", { endPosition: Position.Midair, input: Input.Skill,
  holds: YANG_FONT, castPosition: Position.Grounded, animFrames: 47, animPriority: { 47: 0 }, castPriority: 4,
  cooldown: 60 * 15, node: Node.Skill, cast: Cast.Skill, type: Type.Skill, bullets: [
    { hitFrame: 14, mv: 6561, energy: 70, concerto: 140, offtune: 2240 },
    { hitFrame: 24, mv: 3281, energy: 35, concerto: 70, offtune: 1120 },
    { hitFrame: 37, mv: 3281, energy: 35, concerto: 70, offtune: 1120 },
    { hitFrame: 47, mv: 3281, energy: 35, concerto: 70, offtune: 1120 },
  ], updateBuffs: () => applyCurrent(YANG_CLEANSE, 1) });
const Skill2 = jingranAction("Skill - Afterlife's Guide", { input: Input.Skill, inputPriority: 1,
  castPosition: Position.Midair, endPosition: Position.Grounded, holds: YANG_CLEANSE, animFrames: 79,
  animPriority: { 79: 0 }, castPriority: 4, node: Node.Skill, cast: Cast.Skill, type: Type.Heavy, bullets: [
    { hitFrame: 12, mv: 6587, energy: 86, concerto: 125, offtune: 2734 },
    { hitFrame: 30, mv: 6587, energy: 86, concerto: 125, offtune: 2734 },
    { hitFrame: 71, mv: 13174, energy: 171, concerto: 250, offtune: 5468 },
  ], castForte1: 100, updateBuffs: () => revokeCurrent(YANG_CLEANSE) });
const ESkill1 = jingranAction("Skill - Encroaching Yin", { endPosition: Position.Midair, input: Input.Skill,
  holds: YIN_VESSEL, castPosition: Position.Grounded, animFrames: 48, animPriority: { 48: 0 }, castPriority: 4,
  cooldown: 60 * 15, node: Node.Skill, cast: Cast.Skill, type: Type.Skill, bullets: [
    { hitFrame: 14, mv: 6561, energy: 70, concerto: 140, offtune: 2240 },
    { hitFrame: 24, mv: 3281, energy: 35, concerto: 70, offtune: 1120 },
    { hitFrame: 37, mv: 3281, energy: 35, concerto: 70, offtune: 1120 },
    { hitFrame: 47, mv: 3281, energy: 35, concerto: 70, offtune: 1120 },
  ], updateBuffs: () => applyCurrent(YIN_CLEANSE, 1) });
const ESkill2 = jingranAction("Skill - Netherworld Traverse", { input: Input.Skill, inputPriority: 1,
  castPosition: Position.Midair, endPosition: Position.Grounded, holds: YIN_CLEANSE, animFrames: 80,
  animPriority: { 74: 0 }, castPriority: 4, node: Node.Skill, cast: Cast.Skill, type: Type.Heavy, bullets: [
    { hitFrame: 8, mv: 5169, energy: 67, concerto: 100, offtune: 2133 },
    { hitFrame: 24, mv: 2585, energy: 34, concerto: 50, offtune: 1067 },
    { hitFrame: 32, mv: 2585, energy: 34, concerto: 50, offtune: 1067 },
    { hitFrame: 64, mv: 3877, energy: 50, concerto: 75, offtune: 1600 },
    { hitFrame: 72, commitFrame: 64, mv: 3877, energy: 50, concerto: 75, offtune: 1600 },
    { hitFrame: 80, commitFrame: 64, mv: 3877, energy: 50, concerto: 75, offtune: 1600 },
    { hitFrame: 88, commitFrame: 64, mv: 3877, energy: 50, concerto: 75, offtune: 1600 },
  ], castForte1: 100, updateBuffs: () => revokeCurrent(YIN_CLEANSE) });

const Lib = jingranAction("Liberation - Burial of Thousand Souls", {
  input: Input.Liberation, animFrames: 280, castPriority: 10, timestop: [0, 280], motionStop: [0, 280],
    cooldown: 60 * 25,
  node: Node.Liberation, cast: Cast.Liberation, type: Type.Heavy, bullets: [
    { hitFrame: 184, mv: 9315, offtune: 21000 },
    { hitFrame: 196, mv: 9315, offtune: 21000 },
    { hitFrame: 208, mv: 9315, offtune: 21000 },
    { hitFrame: 262, mv: 9315, offtune: 21000 },
    { hitFrame: 270, commitFrame: 262, mv: 9315, offtune: 21000 },
    { hitFrame: 280, commitFrame: 262, mv: 9315, offtune: 21000 },
    { hitFrame: 290, commitFrame: 262, mv: 9315, offtune: 21000 },
    { hitFrame: 300, commitFrame: 262, mv: 9315, offtune: 21000 },
  ], castForte1: 200, castForte2: 10000, castEnergy: -12500,
});
const ACTION_LIB_FUA = jingranAction("Liberation - Chimei Wangliang", { animFrames: 54, node: Node.Liberation,
  type: Type.Heavy, bullets: [{ hitFrame: 54, commitFrame: 0, mv: 8351 }]});

const Intro = jingranAction("Intro - Question the Tombs", {
  input: Input.Intro, endPosition: Position.Grounded, animFrames: 63, blocks: { swap: 60 }, animPriority: { 60: 0 },
    castPriority: 11, motionStop: [5, 58],
  node: Node.Intro, cast: Cast.Intro, type: Type.Intro, bullets: [{ hitFrame: 46, mv: 19881, energy: 1000,
    offtune: 8000 }], castForte1: 100,
  updateBuffs: () => {
    const shroud = stacksOfTeam(JINGRAN_GHOST_SHROUD);
    if (shroud) { revokeTeam(JINGRAN_GHOST_SHROUD); applyCurrent(JINGRAN_FORTUNE, shroud); }
  },
});
// Lowered from 11: above 10 an Outro would cut into a Liberation holding 10
const Outro = jingranAction("Outro - Rising Fortune and Ebbing Evil", {
  animFrames: 0, castPriority: 10,
  cast: Cast.Outro, type: Type.Outro, bullets: [{ hitFrame: 0, mv: 79500 }], input: Input.SwapOut, minConcerto: 10000,
    castConcerto: -10000,
  resetForte2: true,
  updateBuffs: () => revokeCurrent(JINGRAN_FORTUNE),
});
const FHA = jingranAction("Forte Heavy - Stardome Meander", { input: Input.BasicHold, minForte1: 300, holds: YANG_FONT,
  animFrames: 90, animPriority: { 0: 5, 90: 0 }, castPriority: 7, node: Node.Forte, cast: Cast.Heavy,
    type: Type.Heavy,
  bullets: [
    { hitFrame: 20, mv: 2404, energy: 85, concerto: 130, offtune: 1040 },
    { hitFrame: 38, mv: 2404, energy: 85, concerto: 130, offtune: 1040 },
    { hitFrame: 67, mv: 4808, energy: 170, concerto: 260, offtune: 2080 },
    { hitFrame: 80, mv: 14422, energy: 510, concerto: 780, offtune: 6240 },
  ], castForte1: -300, ...forteHeavy(YANG_FONT, YIN_VESSEL) });
const EFHA = jingranAction("Forte Heavy - Soul Raid", { input: Input.BasicHold, minForte1: 300, holds: YIN_VESSEL,
  animFrames: 81, animPriority: { 0: 5, 81: 0 }, castPriority: 7, node: Node.Forte, cast: Cast.Heavy,
    type: Type.Heavy,
  bullets: [
    { hitFrame: 16, mv: 1640, energy: 60, concerto: 91, offtune: 710 },
    { hitFrame: 24, mv: 1640, energy: 60, concerto: 91, offtune: 710 },
    { hitFrame: 48, mv: 2109, energy: 77, concerto: 117, offtune: 913 },
    { hitFrame: 61, mv: 2109, energy: 77, concerto: 117, offtune: 913 },
    { hitFrame: 69, mv: 2109, energy: 77, concerto: 117, offtune: 913 },
    { hitFrame: 77, mv: 13822, energy: 502, concerto: 767, offtune: 5981 },
  ], castForte1: -300, ...forteHeavy(YIN_VESSEL, YANG_FONT) });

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
  convertStats: () => {
    addStat(Stat.FlatDef, -def());
    const steps = hpSteps();
    addStat(Stat.HealingReceived, 6.2 * steps);
    addStat(Stat.DmgBonus, 1.5 * steps, Attribute.Fusion);
  },
});
const JINGRAN_HP_TO_ATK = new Buff({
  name: "Jingran: Yang Changes, Yin Unites",
  convertStats: () => {
    const steps = hpSteps();
    addStat(Stat.FlatAtk, 36 * steps);
    if (isHeld(JR_EVERFLOW)) addStatAs(JR_S3, Stat.FlatAtk, 14 * steps);
  },
});

function fireSteps(): number { return Math.max(0, Math.floor((Math.min(hp(), 50000) - 25000) / 1000)); }

const JINGRAN_FIRE_OF_LIFE = new Buff({
  name: "Jingran: Fire of Life",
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
const ACTION_PARADE_FUA = ACTION_LIB_FUA.variant("Liberation - Chimei Wangliang", { field: PARADE_FIELD });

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

const ShadowStep = jingranAction("Dash - Shadow Step", { castStamina: -2000, input: Input.Dash,
  castPosition: Position.Grounded,
  lacks: DODGE_LACKS, grants: DODGE_GRANTS, cast: Cast.Dash, animFrames: 20, animPriority: { 20: 0 },
  castPriority: 6, type: Type.Basic, scaling: Scaling.Fixed, bullets: [{ hitFrame: 4, mv: 3000 },
  { hitFrame: 16, mv: 2500 }]});
const BA2 = jingranAction("Basic - Devil's Bane 2", { input: Input.Basic, inputPriority: 2, after: [BA1, MA, ShadowStep,
  Skill2, EFHA, Intro, TUNE_BREAK], holds: YANG_FONT, animFrames: 43, animPriority: { 43: 0 }, castPriority: 2,
  node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 16, mv: 5968, energy: 101, concerto: 201, offtune: 3202 },
    { hitFrame: 30, mv: 3979, energy: 67, concerto: 134, offtune: 2135 },
  ]});
const BA3 = jingranAction("Basic - Devil's Bane 3", { input: Input.Basic, inputPriority: 1, after: [BA2],
  holds: YANG_FONT, animFrames: 67, animPriority: { 67: 0 }, castPriority: 2, node: Node.Normal, cast: Cast.Basic,
  type: Type.Heavy, bullets: [
    { hitFrame: 6, mv: 4773, energy: 81, concerto: 161, offtune: 2561 },
    { hitFrame: 18, mv: 4773, energy: 81, concerto: 161, offtune: 2561 },
    { hitFrame: 43, mv: 6364, energy: 107, concerto: 214, offtune: 3415 },
  ], castForte1: 50});
const BA4 = jingranAction("Basic - Devil's Bane 4", { input: Input.Basic, inputPriority: 1, after: [BA3, DC],
  holds: YANG_FONT, animFrames: 52, animPriority: { 52: 0 }, castPriority: 2, node: Node.Normal, cast: Cast.Basic,
  type: Type.Heavy, bullets: [
    { hitFrame: 6, mv: 8695, energy: 146, concerto: 292, offtune: 4665 },
    { hitFrame: 14, mv: 1243, energy: 21, concerto: 42, offtune: 667 },
    { hitFrame: 22, mv: 1243, energy: 21, concerto: 42, offtune: 667 },
    { hitFrame: 30, mv: 1243, energy: 21, concerto: 42, offtune: 667 },
  ], castForte1: 50});
const EBA2 = jingranAction("Basic - Drink Soul 2", { input: Input.Basic, inputPriority: 2, after: [EBA1, MA, ShadowStep,
  ESkill2, FHA, Intro, TUNE_BREAK], holds: YIN_VESSEL, animFrames: 33, animPriority: { 33: 0 }, castPriority: 2,
  node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 10, mv: 3728, energy: 63, concerto: 125, offtune: 2000 },
    { hitFrame: 22, mv: 3728, energy: 63, concerto: 125, offtune: 2000 },
  ]});
const EBA3 = jingranAction("Basic - Drink Soul 3", { input: Input.Basic, inputPriority: 2, after: [EBA2],
  holds: YIN_VESSEL, animFrames: 46, animPriority: { 46: 0 }, castPriority: 2, node: Node.Normal, cast: Cast.Basic,
  type: Type.Heavy, bullets: [
    { hitFrame: 12, mv: 2733, energy: 46, concerto: 92, offtune: 1466 },
    { hitFrame: 20, mv: 2733, energy: 46, concerto: 92, offtune: 1466 },
    { hitFrame: 28, mv: 2733, energy: 46, concerto: 92, offtune: 1466 },
    { hitFrame: 36, mv: 2733, energy: 46, concerto: 92, offtune: 1466 },
  ], castForte1: 50});
const EBA4 = jingranAction("Basic - Drink Soul 4", { input: Input.Basic, inputPriority: 2, after: [EBA3, EDC],
  holds: YIN_VESSEL, animFrames: 81, animPriority: { 81: 0 }, castPriority: 2, node: Node.Normal, cast: Cast.Basic,
  type: Type.Heavy, bullets: [
    { hitFrame: 14, mv: 4595, energy: 78, concerto: 155, offtune: 2465 },
    { hitFrame: 24, mv: 4595, energy: 78, concerto: 155, offtune: 2465 },
    { hitFrame: 51, mv: 3063, energy: 52, concerto: 103, offtune: 1644 },
    { hitFrame: 55, mv: 3063, energy: 52, concerto: 103, offtune: 1644 },
  ], castForte1: 50});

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
  actions: [BA1, BA1.swapIn(), BA2, BA3, BA4, MA, MA.swapIn(), EBA1, EBA1.swapIn(), EBA2, EBA3, EBA4, DC, EDC, Skill1,
    Skill2, ESkill1, ESkill2, Lib, Intro, Outro, FHA, EFHA, ShadowStep, tuneBreak(94, 94, [0, 94], [0, 64],
    [[4, 17334], [26, 22666], [80, 120000]])],
  maxEnergy: 12500,
  forteScale: [1, 0.01, 1, 1, 1],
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

const Skill12 = new ActionGroup("Skill - Scorching Yang + Afterlife's Guide", [Skill1, Skill2]);
const ESkill12 = new ActionGroup("Skill - Encroaching Yin + Netherworld Traverse", [ESkill1, ESkill2]);
const EBA234 = new ActionGroup("Basic - Drink Soul 234", [EBA2, EBA3, EBA4]);
const BA234 = new ActionGroup("Basic - Devil's Bane 234", [BA2, BA3, BA4]);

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
