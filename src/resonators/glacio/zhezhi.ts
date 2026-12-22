import { Stat, Attribute, WeaponType, Type, Subtype, Cast, Input, Node, Scaling, BuffTarget, Position, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence, matrix } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { coordinatedBuff } from "../../engine/hooks/buffs.js";
import { onAction, runningAction, casting, currentTeam, chainAs, previousPress, queueOutro, queueQTE, queue, queueOn, applyCurrent, revokeCurrent, applyTeam, isHeld, removeStack, addGain, forte1 } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { ActionGroup, Action, DODGE, JUMP } from "../../engine/def/action.js";
import { SWAPIN } from "../../engine/def/markers.js";
import { ActionField } from "../../engine/def/field.js";
import { RIME_DRAPED_SPROUTS, STRINGMASTER, LETHEAN_ELEGY, WHISPERS_OF_SIRENS } from "../../weapons/rectifier.js";
import { VARIATION, NEW_STD_RECTIFIER, COSMIC_RIPPLES } from "../../weapons/standard.js";
import { AUGMENT, RADIANT_DAWN } from "../../weapons/battlepass.js";
import { EMPYREAN_ANTHEM_5PC, NM_LAMPY_MAINSLOT, NM_LAMPY } from "../../echoes/rinascita.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { HERON_MAINSLOT, MOONLIT_CLOUDS_5PC, HERON } from "../../echoes/jinzhou.js";

const PHANTASMIC_IMPRINT = new Buff({ name: "Zhezhi: Phantasmic Imprint", maxStacks: 3, duration: 60 * 15 });

function zhezhiAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Glacio, scaling: Scaling.Atk, ...def });
}

const BA1 = zhezhiAction("Dimming Brush 1", { cast: Cast.Basic, castPosition: Position.Grounded, animFrames: 36,
  bullets: [
    { hitFrame: 18, commitFrame: 12, mv: 4176, energy: 75, concerto: 240, offtune: 2400, forte1: 500 },
    { hitFrame: 34, commitFrame: 28, mv: 4176, energy: 75, concerto: 240, offtune: 2400, forte1: 500 },
  ]});
const BA1_SWAPIN = BA1.onInput(Input.SwapIn, { castPosition: Position.Grounded, animFrames: 51, bullets: [
    { hitFrame: 28, commitFrame: 22, mv: 4176, energy: 75, concerto: 240, offtune: 2400, forte1: 500 },
    { hitFrame: 49, commitFrame: 43, mv: 4176, energy: 75, concerto: 240, offtune: 2400, forte1: 500 },
  ]});
const BA2 = zhezhiAction("Dimming Brush 2", { cast: Cast.Basic, inputPriority: 1, after: [BA1], animFrames: 44,
  bullets: [
    { hitFrame: 30, commitFrame: 24, mv: 2055, energy: 37, concerto: 119, offtune: 1181, forte1: 300 },
    { hitFrame: 34, commitFrame: 24, mv: 2055, energy: 37, concerto: 119, offtune: 1181, forte1: 300 },
    { hitFrame: 38, commitFrame: 24, mv: 2055, energy: 37, concerto: 119, offtune: 1181, forte1: 300 },
    { hitFrame: 42, commitFrame: 24, mv: 2055, energy: 37, concerto: 119, offtune: 1181, forte1: 300 },
    { hitFrame: 46, commitFrame: 24, mv: 2055, energy: 37, concerto: 119, offtune: 1181, forte1: 300 },
  ]});
const BA3 = zhezhiAction("Dimming Brush 3", { cast: Cast.Basic, inputPriority: 1, after: [BA2], animFrames: 60,
  animPriority: { 1: 3 },
  bullets: [{ hitFrame: 44, commitFrame: 40, mv: 13361, energy: 240, concerto: 768, offtune: 7680, forte1: 2500 }]});

const MA1 = zhezhiAction("Dimming Brush 1", { cast: Cast.Basic, castStamina: -500, castPosition: Position.Midair,
  animFrames: 34, animPriority: { 32: 4 }, castPriority: 5, bullets: [22, 26, 30, 34, 38].map((hitFrame) => (
    { hitFrame, commitFrame: 16, mv: 2495, energy: 37, concerto: 119, offtune: 1181, forte1: 200 })) });
const MA2 = zhezhiAction("Dimming Brush 2", { cast: Cast.Basic, castStamina: -2500, inputPriority: 1, after: [MA1],
  castPosition: Position.Midair, endPosition: Position.Grounded, animFrames: 68, castPriority: 5,
  bullets: [{ hitFrame: 42, commitFrame: 38, mv: 10478, energy: 155, concerto: 496, offtune: 4960, forte1: 1500 }]});
const DC = zhezhiAction("Dimming Brush", { cast: Cast.DodgeCounter,
  animFrames: 34, animPriority: { 32: 2 }, castPriority: 5, bullets: [
    { hitFrame: 18, commitFrame: 13, mv: 2907, energy: 43, offtune: 1376, forte1: 300 },
    { hitFrame: 23, commitFrame: 13, mv: 2907, energy: 43, offtune: 1376, forte1: 300 },
    { hitFrame: 26, commitFrame: 13, mv: 2907, energy: 43, offtune: 1376, forte1: 300 },
    { hitFrame: 30, commitFrame: 13, mv: 2907, energy: 43, offtune: 1376, forte1: 300 },
    { hitFrame: 35, commitFrame: 13, mv: 2907, energy: 43, offtune: 1376, forte1: 300 },
  ], castConcerto: 1000});
const HA = zhezhiAction("Dimming Brush", { cast: Cast.Heavy, castStamina: -2000, animFrames: 40, castPriority: 2,
  bullets: [{ hitFrame: 34, commitFrame: 32, mv: 11272,
  energy: 167, concerto: 534, offtune: 5336, forte1: 1500 }], updateBuffs: () => chainAs(previousPress())
});

const Skill = zhezhiAction("Manifestation", { cast: Cast.Skill, animFrames: 40, animPriority: { 38: 2 },
  castPriority: 4, cooldown: 60 * 6, bullets: [
    { hitFrame: 26, commitFrame: 24, mv: 9842, energy: 264, offtune: 1769 },
    { hitFrame: 32, commitFrame: 24, mv: 9842, energy: 264, offtune: 1769 },
    { hitFrame: 38, commitFrame: 24, mv: 9842, energy: 264, offtune: 1769 },
  ], castConcerto: 800, castForte1: -6000, updateBuffs: () => {
    if (forte1() >= 6000) applyCurrent(PHANTASMIC_IMPRINT, 2);
  }
});
const FSkill = zhezhiAction("Stroke of Genius", { cast: Cast.Skill, holds: PHANTASMIC_IMPRINT,
  endPosition: Position.Grounded, animFrames: 52, animPriority: { 0: 10, 20: 5, 50: 2 }, castPriority: 5,
  motionStop: [0, 12], node: Node.Forte, type: Type.Basic, bullets: [{ hitFrame: 46, commitFrame: 18, mv: 29822,
      energy: 700, offtune: 7464, updateDebuffs: () => {
    if (isHeld(ZZ_S6)) queue(ACTION_HERALD_S6);
  } }], castConcerto: 1300, castForte2: 1, updateBuffs: () => removeStack(PHANTASMIC_IMPRINT, 1)
});
const FSkill3 = zhezhiAction("Creation's Zenith", { cast: Cast.Skill, inputPriority: 1, minForte2: 2,
  holds: PHANTASMIC_IMPRINT, animFrames: 72, animPriority: { 0: 10, 32: 5, 70: 2 }, castPriority: 5,
  motionStop: [0, 52], node: Node.Forte, type: Type.Basic, bullets: [
    { hitFrame: 56, commitFrame: 28, mv: 11929, energy: 234, offtune: 3467, updateDebuffs: () => {
      if (isHeld(ZZ_S6)) queue(ACTION_HERALD_S6);
    } },
    { hitFrame: 68, commitFrame: 28, mv: 11929, energy: 234, offtune: 3467 },
    { hitFrame: 79, commitFrame: 28, mv: 11929, energy: 234, offtune: 3467 },
  ], castConcerto: 1300, castForte2: -2, updateBuffs: () => {
    removeStack(PHANTASMIC_IMPRINT, 1);
    applyCurrent(IVORY_HERALD, 1);
  }
});

const FHA = zhezhiAction("Conjuration", { cast: Cast.Heavy, castStamina: -2000, inputPriority: 1,
  after: [BA3, Skill, FSkill, FSkill3, DODGE, JUMP, MA1, MA2], animFrames: 75, animPriority: { 2: 6, 36: 2 },
    castPriority: 3,
  node: Node.Forte, bullets: [
    { hitFrame: 28, mv: 8301, energy: 70, concerto: 223, offtune: 2227 },
    { hitFrame: 34, commitFrame: 28, mv: 8301, energy: 70, concerto: 223, offtune: 2227 },
    { hitFrame: 40, commitFrame: 28, mv: 8301, energy: 70, concerto: 223, offtune: 2227 },
  ], castForte1: -3000, updateBuffs: () => {
    if (forte1() >= 3000) applyCurrent(PHANTASMIC_IMPRINT, 1);
  }
});

const Liberation = zhezhiAction("Living Canvas", { cast: Cast.Liberation, animFrames: 166,
  timestop: [0, 166], motionStop: [0, 166], cooldown: 60 * 25, castEnergy: -12500,
  updateBuffs: () => applyTeam(INKLIT_SPIRITS, isHeld(ZZ_S2) ? 27 : 21)
});
const INKLIT_FIELD = new ActionField("Zhezhi: Inklit Spirits");
const ACTION_INKLIT = zhezhiAction("Liberation - Inklit Spirit", {
  node: Node.Liberation, type: Type.Basic, subtype: Subtype.Coordinated,
    bullets: [{ hitFrame: 37, mv: 6521, offtune: 4572 }], field: INKLIT_FIELD,
});

const ACTION_INKLIT_S5 = zhezhiAction("Liberation - Inklit Spirit (S5)", {
  node: Node.Liberation, type: Type.Basic, subtype: Subtype.Coordinated, bullets: [{ hitFrame: 37, mv: 9130 }],
    field: INKLIT_FIELD,
});
const ACTION_HERALD_S6 = zhezhiAction("Skill - Ivory Herald (S6)", {
  node: Node.Forte, type: Type.Basic, bullets: [{ hitFrame: 0, mv: 35786 }],
});

const Intro = zhezhiAction("Radiant Ruin", { cast: Cast.Intro, qteFrames: 60,
  animFrames: 80, blocks: { swap: 80 }, motionStop: [5, 59], bullets: [
    { hitFrame: 66, commitFrame: 36, mv: 8616, energy: 334, offtune: 3467 },
    { hitFrame: 72, commitFrame: 36, mv: 8616, energy: 334, offtune: 3467 },
    { hitFrame: 78, commitFrame: 36, mv: 8616, energy: 334, offtune: 3467 },
  ], castForte1: 4500
});
const Outro = zhezhiAction("Carve and Draw", { cast: Cast.Outro, animFrames: 0,
  updateBuffs: () => queueQTE(ZHEZHI_OUTRO)
});

const INKLIT_SPIRITS = coordinatedBuff("Zhezhi: Inklit Spirits", 27, () => ZHEZHI_RESONATOR, ACTION_INKLIT, {
  onTick: (n) => {
    if (n % 3 === 0 && currentTeam().memberOf(ZHEZHI_RESONATOR).isHeld(ZZ_S5)) queueOn(ZHEZHI_RESONATOR,
      ACTION_INKLIT_S5);
  },
});

const CALLIGRAPHERS_TOUCH = new Buff({
  name: "Inherent: Calligrapher's Touch", maxStacks: 3, duration: 60 * 27,
  stats: [[Stat.BonusAtk, 6]], perStack: true,
});
const ZZ_INHERENT_1 = new Inherent({
  name: "Inherent: Calligrapher's Touch",
  updateBuffs: () => { if (runningAction(FSkill) || runningAction(FSkill3)) applyCurrent(CALLIGRAPHERS_TOUCH, 1); },
});

const IVORY_HERALD = new Buff({
  name: "Zhezhi: Ivory Herald",
  duration: 60 * 27,
  stats: [[Stat.DmgBonus, 18, Type.Basic]],
});

const ZHEZHI_OUTRO = new Buff({
  name: "Zhezhi: Outro",
  duration: 60 * 14,
  stats: [[Stat.Amp, 20, Attribute.Glacio], [Stat.Amp, 25, Type.Skill]],
  lostOnSwap: true,
});

const ZZ_FLOURISH = new Buff({
  name: "Inherent: Flourish",
  updateBuffs: () => {
    if (casting(Cast.Intro)) addGain({ energy: 1500 });
  },
  afterAction: () => { if (casting(Cast.Intro)) revokeCurrent(ZZ_FLOURISH); },
});

const ZZ_INHERENT_2 = new Inherent({
  name: "Inherent: Flourish",
  updateBuffs: () => {
    if (runningAction(Outro)) {
      queueOutro(ZZ_FLOURISH);
    }
  }
});

const ZHEZHI_TALENTS = new Talent({
  name: "Zhezhi: Talents",
  stats: [[Stat.CritRate, 8], [Stat.BonusAtk, 11.9999997]],
});

const ZHEZHI_MATRIX = matrix("Zhezhi", 20, {
  updateBuffs: () => { if (casting(Cast.Liberation)) applyTeam(ZHEZHI_MATRIX_TEAM); },
});

const ZHEZHI_RESONATOR = new Resonator({
  id: 1105,
  body: Body.FemaleM,
  release: 1.2,
  name: "Zhezhi",
  matrix: ZHEZHI_MATRIX,
  talent: ZHEZHI_TALENTS,
  inherent1: ZZ_INHERENT_1,
  inherent2: ZZ_INHERENT_2,
  element: Attribute.Glacio,
  weapon: WeaponType.Rectifier,
  color: "#8fd3e8",
  actions: [BA1, BA1_SWAPIN, BA2, BA3, MA1, MA1.swapIn(), MA2, DC, HA, Skill, FHA, FSkill, FSkill3, Liberation, Intro,
    Outro],
  maxEnergy: 12500,
  forteScale: [0.01, 1, 1],
  maxForte1: 9000,
  maxForte2: 2,

  stats: [[Stat.BaseHp, 12250], [Stat.BaseAtk, 375], [Stat.BaseDef, 1197.7756]],
});

const BA123 = new ActionGroup([BA1, BA2, BA3]);

const ZZ_ROTATION = new Rotation([
  SWAPIN, BA123,

  Intro,
  BA123, NM_LAMPY, HERON.insta(DODGE), Liberation,
  Skill, FHA, FSkill.commit(0, JUMP), FSkill.commit(0, JUMP), FSkill3.insta(),
  Outro,
]);

const BRUSHWORKS_FINISH = new Buff({
  name: "Zhezhi S1: Brushwork's Finish",
  duration: 60 * 27,
  stats: [[Stat.CritRate, 10]],
});
const ZZ_S1 = new Sequence({
  name: "Zhezhi S1: Brushwork's Finish",
  updateBuffs: () => {
    if (runningAction(FSkill3)) addGain({ energy: 1500 });
  },
  grants: [{ on: onAction(FSkill3), buff: BRUSHWORKS_FINISH }],
});

const ZZ_S2 = new Sequence({ name: "Zhezhi S2: Vivid Strokes" });

const REFLECTIONS_GRACE = new Buff({
  name: "Zhezhi S3: Reflection's Grace", maxStacks: 3, duration: 60 * 27,
  stats: [[Stat.BonusAtk, 15]], perStack: true,
});
const ZZ_S3 = new Sequence({
  name: "Zhezhi S3: Reflection's Grace",
  updateBuffs: () => {
    if (runningAction(Skill) || runningAction(FSkill) || runningAction(FSkill3)) applyCurrent(REFLECTIONS_GRACE, 1);
  },
});

const HUES_SPECTRUM = new Buff({
  name: "Zhezhi S4: Hue's Spectrum",
  duration: 60 * 30,
  stats: [[Stat.BonusAtk, 20]],
});
const ZZ_S4 = new Sequence({
  name: "Zhezhi S4: Hue's Spectrum",
  grants: [{ on: onAction(Liberation), buff: HUES_SPECTRUM, to: BuffTarget.Team }],
});

const ZZ_S5 = new Sequence({ name: "Zhezhi S5: Composition's Clue" });

const ZZ_S6 = new Sequence({ name: "Zhezhi S6: Infinite Legacy" });

const ZZ_SEQUENCES = [ZZ_S1, ZZ_S2, ZZ_S3, ZZ_S4, ZZ_S5, ZZ_S6];

const ZHEZHI_MATRIX_TEAM = new Buff({
  name: "Zhezhi: Matrix Buff", duration: 60 * 30,
  stats: [[Stat.DmgBonus, 30, Type.Skill]],
});

export const ZHEZHI = new Loadout({
  id: 11051,
  resonator: ZHEZHI_RESONATOR,
  weapons: [RIME_DRAPED_SPROUTS, COSMIC_RIPPLES, VARIATION, NEW_STD_RECTIFIER, STRINGMASTER, LETHEAN_ELEGY,
    WHISPERS_OF_SIRENS, AUGMENT, RADIANT_DAWN],
  echoes: new Echoes({
    sets: [
    new EchoLoadout(NM_LAMPY_MAINSLOT, EMPYREAN_ANTHEM_5PC),
    new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC),
  ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Glacio3, Mainstat.ATK1),
    substats: substats(Substat.CritRate, Substat.CritDmg, Substat.Basic, Substat.AtkPct, Substat.FlatAtk,
      Substat.Skill),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.Basic, Substat.AtkPct, Substat.FlatAtk,
      Substat.Skill, Substat.Heavy),
  }),
  rotation: ZZ_ROTATION,
  sequences: ZZ_SEQUENCES,
});
