import { Stat, Attribute, WeaponType, Type, Subtype, Cast, Node, Scaling, BuffTarget, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Debuff, Talent, Inherent, Sequence, matrix } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { coordinatedBuff } from "../../engine/hooks/buffs.js";
import { currentCast, onAction, runningAction, casting, queue, queueQTE, applyCurrent, setStacksSelf, removeStack, applyEnemy, revokeEnemy, revokeCurrent, stacksOfEnemy, isHeld, applyTeam, addGain, addStat, frozenStacks } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { ActionGroup, Action, SUCCESSFUL_DODGE } from "../../engine/def/action.js";
import { ActionField } from "../../engine/def/field.js";
import { LETHEAN_ELEGY, STRINGMASTER } from "../../weapons/rectifier.js";
import { NEW_STD_RECTIFIER, COSMIC_RIPPLES } from "../../weapons/standard.js";
import { AUGMENT } from "../../weapons/battlepass.js";
import { EMPYREAN_ANTHEM_5PC } from "../../echoes/rinascita.js";
import { NM_TEMPEST_MEPHIS_MAINSLOT, HERON_MAINSLOT, MOONLIT_CLOUDS_5PC, NM_TEMPEST_MEPHIS, HERON } from "../../echoes/jinzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";

function yinlinAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Electro, scaling: Scaling.Atk, ...def });
}

const BA1 = yinlinAction("Basic - Zapstring's Dance 1", { input: Input.Basic, castPosition: Position.Grounded,
  animFrames: 24, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 12, mv: 2881, energy: 60, concerto: 200, offtune: 3144, forte1: 200 }] });
const BA2 = yinlinAction("Basic - Zapstring's Dance 2", { input: Input.Basic, inputPriority: 1, after: [BA1],
  animFrames: 51, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 21, mv: 3382, energy: 75, concerto: 250, offtune: 3076 },
    { hitFrame: 34, mv: 3382, energy: 75, concerto: 250, offtune: 3076, forte1: 400 },
  ]});
const BA3 = yinlinAction("Basic - Zapstring's Dance 3", { input: Input.Basic, inputPriority: 1, after: [BA2],
  animFrames: 54, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 18, mv: 1399, energy: 35, concerto: 100, offtune: 1021 },
    { hitFrame: 21, mv: 1399, energy: 35, concerto: 100, offtune: 1021 },
    { hitFrame: 25, mv: 1399, energy: 35, concerto: 100, offtune: 1021 },
    { hitFrame: 29, mv: 1399, energy: 35, concerto: 100, offtune: 1021 },
    { hitFrame: 33, mv: 1399, energy: 35, concerto: 100, offtune: 1021 },
    { hitFrame: 37, mv: 1399, energy: 35, concerto: 100, offtune: 1021 },
    { hitFrame: 41, mv: 1399, energy: 35, concerto: 100, offtune: 1021, forte1: 700 },
  ]});
const BA4 = yinlinAction("Basic - Zapstring's Dance 4", { input: Input.Basic, inputPriority: 1, animFrames: 83,
  animPriority: { 0: 2, 22: 4, 40: 2 }, castPriority: 2,
  bullets: [{ hitFrame: 40, mv: 7516, energy: 150, concerto: 600, offtune: 4976, forte1: 800 }], node: Node.Normal,
  cast: Cast.Basic, type: Type.Basic});

const HA = yinlinAction("Heavy - Zapstring's Dance", { castStamina: -2500, input: Input.BasicHold, animFrames: 71,
  castPriority: 3,
  node: Node.Normal, cast: Cast.Heavy, type: Type.Heavy, bullets: [
    { hitFrame: 9, mv: 2983, energy: 90, concerto: 225, offtune: 4696 },
    { hitFrame: 34, mv: 2983, energy: 90, concerto: 225, offtune: 4696, forte1: 2000 },
  ]});
const MA = yinlinAction("Mid-air - Zapstring's Dance Plunge", { castStamina: -3000, input: Input.Basic,
  castPosition: Position.Midair,
  endPosition: Position.Grounded, animFrames: 59, animPriority: { 0: 8 }, castPriority: 6, node: Node.Normal,
  cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 35, mv: 12327, energy: 51, concerto: 500, offtune: 4960, forte1: 500 }] });
const DC = yinlinAction("Dodge Counter - Zapstring's Dance", { inputPriority: 10, input: Input.Basic,
  after: [SUCCESSFUL_DODGE],
  animFrames: 53, animPriority: { 0: 3, 52: 2 }, castPriority: 3, node: Node.Normal, cast: Cast.DodgeCounter,
  type: Type.Basic, bullets: [
    { hitFrame: 18, mv: 2422, energy: 57, concerto: 100, offtune: 1678 },
    { hitFrame: 21, mv: 2422, energy: 57, concerto: 100, offtune: 1678 },
    { hitFrame: 25, mv: 2422, energy: 57, concerto: 100, offtune: 1678 },
    { hitFrame: 29, mv: 2422, energy: 57, concerto: 100, offtune: 1678 },
    { hitFrame: 33, mv: 2422, energy: 57, concerto: 100, offtune: 1678 },
    { hitFrame: 37, mv: 2422, energy: 57, concerto: 100, offtune: 1678 },
    { hitFrame: 41, mv: 2422, energy: 57, concerto: 100, offtune: 1678, forte1: 700 },
  ]});

const LIGHTNING_EXECUTION_READY = new Buff({ name: "Yinlin: Lightning Execution Ready", duration: 60 * 10,
  lostOnSwap: true });

const Skill1 = yinlinAction("Skill - Magnetic Roar", {
  input: Input.Skill, animFrames: 59, animPriority: { 0: 4, 48: 2 }, castPriority: 4, cooldown: 60 * 12,
  node: Node.Skill, cast: Cast.Skill, type: Type.Skill, bullets: [
    { hitFrame: 31, mv: 5965, energy: 500, offtune: 2222 },
    { hitFrame: 38, commitFrame: 31, mv: 5965, energy: 500, offtune: 2222 },
    { hitFrame: 45, commitFrame: 31, mv: 5965, energy: 500, offtune: 2222, forte1: 3000 },
  ], castConcerto: 1000,
  updateBuffs: () => {
    setStacksSelf(EXECUTION_MODE, 4);
    applyCurrent(LIGHTNING_EXECUTION_READY, 1);
  },
});
const Skill2 = yinlinAction("Skill - Lightning Execution", { input: Input.Skill, inputPriority: 1,
  holds: LIGHTNING_EXECUTION_READY, animFrames: 94, castPriority: 4, node: Node.Skill, cast: Cast.Skill,
  type: Type.Skill,
  updateBuffs: () => revokeCurrent(LIGHTNING_EXECUTION_READY), bullets: [
    { hitFrame: 39, mv: 8947, energy: 375, offtune: 1332 },
    { hitFrame: 81, commitFrame: 39, mv: 8947, energy: 375, offtune: 1332 },
    { hitFrame: 89, commitFrame: 39, mv: 8947, energy: 375, offtune: 1332 },
    { hitFrame: 97, commitFrame: 39, mv: 8947, energy: 375, offtune: 1332, forte1: 1000 },
  ], castConcerto: 1500});
const ACTION_BLAST = yinlinAction("Skill - Electromagnetic Blast", { node: Node.Skill, type: Type.Skill,
  bullets: [{ hitFrame: 0, mv: 1989, concerto: 500, forte1: 500 }] });

const Liberation = yinlinAction("Liberation - Thundering Wrath", { input: Input.Liberation, animFrames: 192,
  timestop: [0, 192], motionStop: [0, 136], blocks: { swap: 193 }, castPriority: 10, cooldown: 60 * 16,
  node: Node.Liberation, cast: Cast.Liberation, type: Type.Liberation, bullets: [
    { hitFrame: 106, mv: 11656, offtune: 5143 },
    { hitFrame: 116, commitFrame: 106, mv: 11656, offtune: 5143 },
    { hitFrame: 126, commitFrame: 106, mv: 11656, offtune: 5143 },
    { hitFrame: 135, commitFrame: 106, mv: 11656, offtune: 5143 },
    { hitFrame: 145, commitFrame: 106, mv: 11656, offtune: 5143 },
    { hitFrame: 154, commitFrame: 106, mv: 11656, offtune: 5143 },
    { hitFrame: 164, commitFrame: 106, mv: 11656, offtune: 5143 },
  ], castEnergy: -12500 });

const FHA = yinlinAction("Forte Heavy - Chameleon Cipher", { input: Input.BasicHold, inputPriority: 1, minForte1: 10000,
  animFrames: 101, animPriority: { 0: 3, 1: 10, 39: 8, 70: 2 }, castPriority: 3,
  node: Node.Forte, cast: Cast.Heavy, type: Type.Heavy, bullets: [
    { hitFrame: 29, mv: 17893, energy: 500, concerto: 1000, offtune: 26000,
      updateDebuffs: () => {
        if (stacksOfEnemy(SINNERS_MARK)) {
          revokeEnemy(SINNERS_MARK);
          applyEnemy(PUNISHMENT_MARK, 18);
        }
      } },
    { hitFrame: 68, commitFrame: 29, mv: 17893, energy: 500, concerto: 1000, offtune: 26000 },
  ], castForte1: -10000,
});
const PUNISHMENT_FIELD = new ActionField("Yinlin: Punishment Mark");
const ACTION_JUDGMENT_STRIKE = yinlinAction("Forte - Judgment Strike", { node: Node.Forte, type: Type.Skill,
  subtype: Subtype.Coordinated, bullets: [{ hitFrame: 0, mv: 7864 }], field: PUNISHMENT_FIELD });

const FuriousThunder = yinlinAction("Skill - Furious Thunder (S6)", { node: Node.Skill, type: Type.Skill,
  bullets: [{ hitFrame: 0, mv: 41959 }] });

const Intro = yinlinAction("Intro - Raging Storm", { input: Input.Intro, endPosition: Position.Grounded, animFrames: 72,
  animPriority: { 0: 11, 71: 1 }, castPriority: 11, blocks: { swap: 66 }, motionStop: [0, 52], node: Node.Intro,
  cast: Cast.Intro, type: Type.Intro, bullets: [
    { hitFrame: 46, commitFrame: 45, mv: 1432, energy: 20, offtune: 952 },
    { hitFrame: 50, commitFrame: 45, mv: 1432, energy: 20, offtune: 952 },
    { hitFrame: 54, commitFrame: 45, mv: 1432, energy: 20, offtune: 952 },
    { hitFrame: 57, commitFrame: 45, mv: 1432, energy: 20, offtune: 952 },
    { hitFrame: 61, commitFrame: 45, mv: 1432, energy: 20, offtune: 952 },
    { hitFrame: 64, commitFrame: 45, mv: 1432, energy: 20, offtune: 952 },
    { hitFrame: 68, commitFrame: 45, mv: 1432, energy: 20, offtune: 952 },
    { hitFrame: 72, commitFrame: 45, mv: 1432, energy: 20, offtune: 952 },
    { hitFrame: 75, commitFrame: 45, mv: 1432, energy: 20, offtune: 952 },
    { hitFrame: 79, commitFrame: 45, mv: 1432, energy: 20, offtune: 952, forte1: 3000 },
  ], castEnergy: 800});
BA4.setAfter([BA3, Intro]);
const Outro = yinlinAction("Outro - Strategist", {
  cast: Cast.Outro, input: Input.SwapOut, minConcerto: 10000, castConcerto: -10000,
  updateBuffs: () => queueQTE(YINLIN_OUTRO),
});

const SINNERS_MARK: Debuff = new Debuff({
  name: "Yinlin: Sinner's Mark",
  updateBuffs: () => { if (currentCast().swapOut && isHeld(YINLIN_RESONATOR)) revokeEnemy(SINNERS_MARK); },
});

const PUNISHMENT_MARK = coordinatedBuff("Yinlin: Punishment Mark", 18, () => YINLIN_RESONATOR, ACTION_JUDGMENT_STRIKE);

const EXECUTION_MODE: Buff = new Buff({
  name: "Yinlin: Execution Mode", maxStacks: 4, duration: 60 * 10,
  updateBuffs: () => {
    if ((casting(Cast.Basic) || casting(Cast.DodgeCounter)) && stacksOfEnemy(SINNERS_MARK)) {
      queue(ACTION_BLAST);
      removeStack(EXECUTION_MODE, 1);
    }
  },
});

const PAIN_IMMERSION = new Buff({
  name: "Inherent: Pain Immersion",
  duration: 60 * 5,
  stats: [[Stat.CritRate, 15]],
});
const YL_INHERENT_1 = new Inherent({
  name: "Inherent: Pain Immersion",
  grants: [{ on: onAction(Skill1), buff: PAIN_IMMERSION }],
});

const DEADLY_FOCUS = new Buff({
  name: "Inherent: Deadly Focus",
  duration: 60 * 4,
  stats: [[Stat.BonusAtk, 10]],
});
const YL_INHERENT_2 = new Inherent({
  name: "Inherent: Deadly Focus",
  applyStats: () => { if (runningAction(Skill2) && stacksOfEnemy(SINNERS_MARK)) addStat(Stat.DmgBonus, 10); },
  afterAction: () => { if (runningAction(Skill2) && stacksOfEnemy(SINNERS_MARK)) applyCurrent(DEADLY_FOCUS, 1); },
});

const YINLIN_OUTRO = new Buff({
  name: "Yinlin: Outro",
  duration: 60 * 14,
  stats: [[Stat.Amp, 20, Attribute.Electro], [Stat.Amp, 25, Type.Liberation]],
  lostOnSwap: true,
});

const YINLIN_TALENTS = new Talent({
  name: "Yinlin: Talents",
  stats: [[Stat.CritRate, 8], [Stat.BonusAtk, 11.9999997]],
});

const YINLIN_MATRIX = matrix("Yinlin", 20, {
  updateBuffs: () => { if (casting(Cast.Liberation)) applyTeam(YINLIN_MATRIX_TEAM); },
});

const YINLIN_RESONATOR = new Resonator({
  id: 1302,
  body: Body.FemaleM,
  release: 1.05,
  name: "Yinlin",
  stats: [[Stat.BaseHp, 11000], [Stat.BaseAtk, 400], [Stat.BaseDef, 1283.331]],
  matrix: YINLIN_MATRIX,
  talent: YINLIN_TALENTS,
  inherent1: YL_INHERENT_1,
  inherent2: YL_INHERENT_2,
  element: Attribute.Electro,
  weapon: WeaponType.Rectifier,
  color: "#a45ee8",
  actions: [BA1, BA1.swapIn(), BA2, BA3, BA4, HA, MA, MA.swapIn(), DC, Skill1, Skill2, Liberation, FHA, Intro, Outro],
  maxEnergy: 12500,
  forteScale: [0.01, 1, 1, 1, 1],
  maxForte1: 10000,

  updateDebuffs: () => {
    if (casting(Cast.Basic) || casting(Cast.DodgeCounter) || casting(Cast.Intro) || runningAction(Liberation)) {
      applyEnemy(SINNERS_MARK, 1);
    }
  },

});

const YL_S1 = new Sequence({
  name: "Yinlin S1: Morality's Crossroads",
  applyStats: () => {
    if (runningAction(Skill1) || runningAction(Skill2)) addStat(Stat.DmgBonus, 70);
  },
});

const YL_S2 = new Sequence({
  name: "Yinlin S2: Ensnarled by Rapport",
  updateDebuffs: () => { if (runningAction(ACTION_BLAST)) addGain({ energy: 500, forte1: 500 }); },
});

const YL_S3 = new Sequence({
  name: "Yinlin S3: Unyielding Verdict",
  applyStats: () => { if (runningAction(ACTION_JUDGMENT_STRIKE)) addStat(Stat.MulMv, 55); },
});

const STEADFAST_CONVICTION = new Buff({ name: "Yinlin S4: Steadfast Conviction", duration: 60 * 12,
  stats: [[Stat.BonusAtk, 20]] });
const YL_S4 = new Sequence({
  name: "Yinlin S4: Steadfast Conviction",
  grants: [{ on: onAction(ACTION_JUDGMENT_STRIKE), buff: STEADFAST_CONVICTION, to: BuffTarget.Team, onHit: true }],
});

const YL_S5 = new Sequence({
  name: "Yinlin S5: Resounding Will",
  applyStats: () => {
    if (!runningAction(Liberation)) return;
    if (stacksOfEnemy(SINNERS_MARK) || stacksOfEnemy(PUNISHMENT_MARK)) addStat(Stat.DmgBonus, 100);
  },
});

const PURSUIT_OF_JUSTICE = new Buff({
  name: "Yinlin S6: Pursuit of Justice", maxStacks: 4, duration: 60 * 30,
  updateDebuffs: () => {
    if (!casting(Cast.Basic) || frozenStacks() <= 0) return;
    removeStack(PURSUIT_OF_JUSTICE, 1);
    queue(FuriousThunder);
  },
});
const YL_S6 = new Sequence({
  name: "Yinlin S6: Pursuit of Justice",
  grants: [{ on: onAction(Liberation), buff: PURSUIT_OF_JUSTICE, stacks: 4 }],
});

const YL_SEQUENCES = [YL_S1, YL_S2, YL_S3, YL_S4, YL_S5, YL_S6];

const BA1234 = new ActionGroup("Basic - Zapstring's Dance 1234", [BA1, BA2, BA3, BA4]);

const YL_ROTATION = new Rotation([
  Intro, Skill1, Liberation, BA1234, Skill2, FHA, NM_TEMPEST_MEPHIS.insta(), HERON.insta(),
  Outro,
]);

const YINLIN_MATRIX_TEAM = new Buff({
  name: "Yinlin: Matrix Buff", duration: 60 * 30,
  stats: [[Stat.DmgBonus, 30, Type.Liberation]],
});

export const YINLIN = new Loadout({
  id: 13021,
  resonator: YINLIN_RESONATOR,
  weapons: [STRINGMASTER, COSMIC_RIPPLES, LETHEAN_ELEGY, NEW_STD_RECTIFIER, AUGMENT],
  echoes: new Echoes({
    sets: [
    new EchoLoadout(NM_TEMPEST_MEPHIS_MAINSLOT, EMPYREAN_ANTHEM_5PC),
    new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC),
  ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Electro3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Skill, Substat.FlatAtk,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Skill, Substat.FlatAtk,
      Substat.Liberation, Substat.Heavy),
  }),
  rotation: YL_ROTATION,
  sequences: YL_SEQUENCES,
});
