import { Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, ResonanceMode, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { onAction, runningAction, currentTeam, notAfter, queueQTE, applyCurrent, applyEnemy, applyTeam, maxStackIncrease, revokeCurrent, isHeld, addGain, addStatAs, addStat, frozenStacks } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { ActionGroup, Action, Cooldown, SUCCESSFUL_DODGE } from "../../engine/def/action.js";
import { applyRupture, applyStrain, TUNE_STRAIN_INTERFERED, TUNE_SHIFTABLE, strainPayout, tuneRuptureResponse } from "../../engine/def/tunebreak.js";
import { SPECTRUM_BLASTER } from "../../weapons/pistol.js";
import { NEW_STD_PISTOL, STATIC_MIST } from "../../weapons/standard.js";
import { HYVATIA_MAINSLOT, NEONLIGHT_LEAP_5PC, REEL_5PC, VOIDWING_MOTH_MAINSLOT, VOIDWING_MOTH, HYVATIA } from "../../echoes/lahairoi.js";
import { AEMEATH_RESONATOR } from "../fusion/aemeath.js";
import { LUUK_RESONATOR } from "./luuk.js";
import { QINGXIAO_RESONATOR } from "../aero/qingxiao.js";
import { HERON_MAINSLOT, MOONLIT_CLOUDS_5PC, HERON, STONEWALL_BRACER_1, STONEWALL_BRACER_MAINSLOT } from "../../echoes/jinzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { JINGRAN_RESONATOR } from "../fusion/jingran.js";

const KALEIDOSCOPIC_PARADE = new Buff({ name: "Lynae: Kaleidoscopic Parade" });
const VIVID_TOMORROW_READY = new Buff({ name: "Lynae: To a Vivid Tomorrow! Ready" });

function lynaeAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Spectro, scaling: Scaling.Atk, ...def });
}

const BA1 = lynaeAction("Basic - Chroma Drift 1", { input: Input.Basic, castPosition: Position.Grounded,
  lacks: KALEIDOSCOPIC_PARADE, animFrames: 31, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [
    { hitFrame: 16, mv: 8619, energy: 128, concerto: 459, offtune: 4080 },
    { hitFrame: 19, element: null, type: null, subtype: null, forte1: 12 },
  ]});
const DC = lynaeAction("Dodge Counter - Chroma Drift", { inputPriority: 10, input: Input.Basic,
  after: [SUCCESSFUL_DODGE], animFrames: 49,
  animPriority: { 0: 2 }, castPriority: 8, node: Node.Normal, cast: Cast.DodgeCounter, type: Type.Basic, bullets: [
    { hitFrame: 30, element: null, type: null, subtype: null, forte1: 19 },
    { hitFrame: 31, mv: 23997, energy: 205, concerto: 738, offtune: 6560 },
  ]});
const MA = lynaeAction("Mid-air - Chroma Drift Plunge", { castStamina: -3000, input: Input.Basic,
  castPosition: Position.Midair,
  endPosition: Position.Grounded, animFrames: 54, animPriority: { 48: 2 }, castPriority: 6, node: Node.Normal,
  cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 26, mv: 1437, energy: 22, concerto: 77, offtune: 680 },
    { hitFrame: 41, mv: 12928, energy: 192, concerto: 689, offtune: 6120 },
    { hitFrame: 45, element: null, type: null, subtype: null, forte1: 20 },
  ]});
const SparkCollision = lynaeAction("Basic - Spark Collision Lv. 3", { input: Input.BasicHold,
  lacks: KALEIDOSCOPIC_PARADE, minForte1: 120, animFrames: 157, animPriority: { 154: 1 }, castPriority: 4,
  blocks: { swap: 84 }, node: Node.Normal, cast: Cast.Heavy, type: Type.Basic, bullets: [
    { hitFrame: 100, mv: 27778, energy: 411, concerto: 1480, offtune: 13150 },
    { hitFrame: 111, mv: 27778, energy: 411, concerto: 1480, offtune: 13150 },
  ], castForte1: -120, castForte2: 12000,
  updateBuffs: () => applyCurrent(KALEIDOSCOPIC_PARADE, 1),
});

const KBA1 = lynaeAction("Basic - Kaleidoscopic Parade 1", { input: Input.Basic, inputPriority: 2,
  castPosition: Position.Grounded, holds: KALEIDOSCOPIC_PARADE, animFrames: 35, castPriority: 2, node: Node.Normal,
  cast: Cast.Basic, type: Type.Basic, bullets: [{ hitFrame: 13, mv: 8281, energy: 123, concerto: 441,
  offtune: 3920 }]});
const KHeavy = lynaeAction("Heavy - Kaleidoscopic Parade (Ground)", { castStamina: -2500, input: Input.BasicHold,
  inputPriority: 1,
  castPosition: Position.Grounded, holds: KALEIDOSCOPIC_PARADE, animFrames: 82, animPriority: { 42: 2, 50: 2 },
  castPriority: 3, node: Node.Normal, cast: Cast.Heavy, type: Type.Basic, bullets: [
    { hitFrame: 10, mv: 1763, energy: 42, concerto: 94, offtune: 835 },
    { hitFrame: 14, mv: 1763, energy: 42, concerto: 94, offtune: 835 },
    { hitFrame: 18, mv: 1763, energy: 42, concerto: 94, offtune: 835 },
    { hitFrame: 22, mv: 1763, energy: 42, concerto: 94, offtune: 835 },
    { hitFrame: 26, mv: 1763, energy: 42, concerto: 94, offtune: 835 },
    { hitFrame: 30, mv: 1763, energy: 42, concerto: 94, offtune: 835 },
    { hitFrame: 34, mv: 1763, energy: 42, concerto: 94, offtune: 835 },
    { hitFrame: 56, mv: 10478, energy: 155, concerto: 558, offtune: 4960 },
  ]});
const afterLeap = (): boolean => !notAfter(PolychromeLeap1, PolychromeLeap2);

const SKILL_CD = new Cooldown({ frames: 60 * 6 });
const Skill = lynaeAction("Skill - Lynae-Style Palettes", { input: Input.Skill, animFrames: 76, animPriority: { 65: 2 },
  castPriority: 4, cooldown: SKILL_CD, node: Node.Skill, cast: Cast.Skill, type: Type.Skill, bullets: [
    { hitFrame: 30, mv: 13931, energy: 437, concerto: 491, offtune: 4360 },
    { hitFrame: 44, element: null, type: null, subtype: null, forte1: 25 },
    { hitFrame: 51, commitFrame: 30, mv: 4644, energy: 146, concerto: 164, offtune: 1454 },
    { hitFrame: 58, commitFrame: 30, mv: 4644, energy: 146, concerto: 164, offtune: 1454 },
    { hitFrame: 62, commitFrame: 30, mv: 4644, energy: 146, concerto: 164, offtune: 1454 },
  ]});
const BA2 = lynaeAction("Basic - Chroma Drift 2", { input: Input.Basic, inputPriority: 1, after: [BA1, Skill],
  animFrames: 66, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 15, mv: 5239, energy: 78, concerto: 279, offtune: 2480, forte1: 21 },
    { hitFrame: 29, mv: 5239, energy: 78, concerto: 279, offtune: 2480 },
    { hitFrame: 39, mv: 5239, energy: 78, concerto: 279, offtune: 2480 },
  ]});
const BA3 = lynaeAction("Basic - Chroma Drift 3", { input: Input.Basic, inputPriority: 1, after: [BA2], animFrames: 44,
  castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 28, mv: 12337, energy: 183, concerto: 657, offtune: 5840 },
    { hitFrame: 33, element: null, type: null, subtype: null, forte1: 17 },
  ]});
const SkillHold = Skill.variant("Skill - Lynae-Style Palettes (Hold)", { input: Input.SkillHold,
  holds: KALEIDOSCOPIC_PARADE, updateBuffs: () => revokeCurrent(KALEIDOSCOPIC_PARADE) });
const AdditiveColor = lynaeAction("Skill - Additive Color", { input: Input.Skill, inputPriority: 1,
  castPosition: Position.Grounded, holds: KALEIDOSCOPIC_PARADE, animFrames: 75, animPriority: { 72: 2 },
  castPriority: 4, cooldown: SKILL_CD, node: Node.Skill, cast: Cast.Skill, type: Type.Skill, bullets: [
    { hitFrame: 16, mv: 11631, energy: 346, concerto: 410, offtune: 3640 },
    { hitFrame: 30, mv: 11631, energy: 346, concerto: 410, offtune: 3640 },
  ]});

const Liberation = lynaeAction("Liberation - Prismatic Overblast", {
  input: Input.Liberation, animFrames: 240, animPriority: { 238: 2 }, castPriority: 10, timestop: [0, 240],
    motionStop: [0, 223], cooldown: 60 * 25,
  node: Node.Liberation, cast: Cast.Liberation, type: Type.Liberation, bullets: [
    { hitFrame: 189, mv: 8748, offtune: 4800 },
    { hitFrame: 195, commitFrame: 189, mv: 8748, offtune: 4800 },
    { hitFrame: 201, commitFrame: 189, mv: 8748, offtune: 4800 },
    { hitFrame: 207, commitFrame: 189, mv: 8748, offtune: 4800 },
    { hitFrame: 213, commitFrame: 189, mv: 8748, offtune: 4800 },
    { hitFrame: 219, commitFrame: 189, mv: 8748, offtune: 4800 },
    { hitFrame: 225, commitFrame: 189, mv: 8748, offtune: 4800 },
    { hitFrame: 231, commitFrame: 189, mv: 8748, offtune: 4800 },
    { hitFrame: 237, commitFrame: 189, mv: 8748, offtune: 4800 },
    { hitFrame: 243, commitFrame: 189, mv: 8748, offtune: 4800 },
  ],
  castEnergy: -12500,
  updateBuffs: () => {
    applyTeam(PRISMATIC_OVERBLAST, 1);
    applyCurrent(VIVID_TOMORROW_READY, 1);
  },
});
const VividTomorrow = lynaeAction("Basic - To a Vivid Tomorrow!", { input: Input.Basic, inputPriority: 3,
  after: [Liberation], holds: VIVID_TOMORROW_READY, updateBuffs: () => revokeCurrent(VIVID_TOMORROW_READY),
  animFrames: 159, animPriority: { 157: 2 }, castPriority: 9, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [
    { hitFrame: 52, mv: 838, energy: 23, concerto: 81, offtune: 714 },
    { hitFrame: 56, mv: 838, energy: 23, concerto: 81, offtune: 714 },
    { hitFrame: 60, mv: 838, energy: 23, concerto: 81, offtune: 714 },
    { hitFrame: 65, mv: 838, energy: 23, concerto: 81, offtune: 714 },
    { hitFrame: 69, mv: 838, energy: 23, concerto: 81, offtune: 714 },
    { hitFrame: 73, mv: 838, energy: 23, concerto: 81, offtune: 714 },
    { hitFrame: 77, mv: 838, energy: 23, concerto: 81, offtune: 714 },
    { hitFrame: 81, mv: 838, energy: 23, concerto: 81, offtune: 714 },
    { hitFrame: 86, mv: 838, energy: 23, concerto: 81, offtune: 714 },
    { hitFrame: 90, mv: 838, energy: 23, concerto: 81, offtune: 714 },
    { hitFrame: 94, mv: 838, energy: 23, concerto: 81, offtune: 714 },
    { hitFrame: 98, mv: 838, energy: 23, concerto: 81, offtune: 714 },
    { hitFrame: 118, mv: 1005, energy: 27, concerto: 97, offtune: 856 },
    { hitFrame: 124, commitFrame: 118, mv: 1005, energy: 27, concerto: 97, offtune: 856 },
    { hitFrame: 130, commitFrame: 118, mv: 1005, energy: 27, concerto: 97, offtune: 856 },
    { hitFrame: 136, commitFrame: 118, mv: 1005, energy: 27, concerto: 97, offtune: 856 },
    { hitFrame: 142, commitFrame: 118, mv: 1005, energy: 27, concerto: 97, offtune: 856 },
    { hitFrame: 148, commitFrame: 118, mv: 1005, energy: 27, concerto: 97, offtune: 856 },
    { hitFrame: 154, commitFrame: 118, mv: 1005, energy: 27, concerto: 97, offtune: 856 },
    { hitFrame: 160, commitFrame: 118, mv: 1005, energy: 27, concerto: 97, offtune: 856 },
    { hitFrame: 166, commitFrame: 118, mv: 1005, energy: 27, concerto: 97, offtune: 856 },
    { hitFrame: 172, commitFrame: 118, mv: 1005, energy: 27, concerto: 97, offtune: 856 },
  ]});

const Intro = lynaeAction("Intro - Time to Show Some Colors!", { input: Input.Intro, endPosition: Position.Grounded,
  animFrames: 76, blocks: { swap: 62 }, animPriority: { 44: 3 }, castPriority: 11, motionStop: [4, 66],
    node: Node.Intro,
  cast: Cast.Intro, type: Type.Intro, bullets: [
    { hitFrame: 44, mv: 2248, energy: 134, concerto: 120, offtune: 1064 },
    { hitFrame: 50, commitFrame: 44, mv: 2248, energy: 134, concerto: 120, offtune: 1064 },
    { hitFrame: 56, commitFrame: 44, mv: 2248, energy: 134, concerto: 120, offtune: 1064 },
    { hitFrame: 62, commitFrame: 44, mv: 2248, energy: 134, concerto: 120, offtune: 1064 },
    { hitFrame: 68, commitFrame: 44, mv: 2248, energy: 134, concerto: 120, offtune: 1064 },
    { hitFrame: 74, commitFrame: 44, mv: 2248, energy: 134, concerto: 120, offtune: 1064 },
    { hitFrame: 80, commitFrame: 44, mv: 2248, energy: 134, concerto: 120, offtune: 1064 },
    { hitFrame: 86, commitFrame: 44, mv: 2248, energy: 134, concerto: 120, offtune: 1064 },
    { hitFrame: 92, commitFrame: 44, mv: 2248, energy: 134, concerto: 120, offtune: 1064 },
    { hitFrame: 98, commitFrame: 44, mv: 2248, energy: 134, concerto: 120, offtune: 1064 },
  ], castForte1: 100});
const Outro = lynaeAction("Outro - Let's Hit the Road!", {
  animFrames: 159, animPriority: { 0: 9, 157: 2 }, castPriority: 9,
  cast: Cast.Outro, type: Type.Outro, bullets: [
    { hitFrame: 52, mv: 455 },
    { hitFrame: 58, mv: 455 },
    { hitFrame: 64, mv: 455 },
    { hitFrame: 70, mv: 455 },
    { hitFrame: 76, mv: 455 },
    { hitFrame: 82, mv: 455 },
    { hitFrame: 88, mv: 455 },
    { hitFrame: 94, mv: 455 },
    { hitFrame: 100, mv: 455 },
    { hitFrame: 106, mv: 455 },
    { hitFrame: 110, mv: 455 },
    { hitFrame: 112, mv: 455 },
    { hitFrame: 116, commitFrame: 110, mv: 455 },
    { hitFrame: 118, mv: 455 },
    { hitFrame: 122, commitFrame: 110, mv: 455 },
    { hitFrame: 128, commitFrame: 110, mv: 455 },
    { hitFrame: 134, commitFrame: 110, mv: 455 },
    { hitFrame: 140, commitFrame: 110, mv: 455 },
    { hitFrame: 146, commitFrame: 110, mv: 455 },
    { hitFrame: 152, commitFrame: 110, mv: 455 },
    { hitFrame: 158, commitFrame: 110, mv: 455 },
    { hitFrame: 164, commitFrame: 110, mv: 445 },
  ], input: Input.SwapOut, minConcerto: 10000, castConcerto: -10000,
  updateBuffs: () => {
    queueQTE(LYNAE_OUTRO);
    if (!isHeld(LY_S6)) revokeCurrent(KALEIDOSCOPIC_PARADE);
  },
});

const SpectralAnalysis = lynaeAction("Tune Rupture Response - Spectral Analysis", {
  animFrames: 0,
  node: Node.Forte, cast: Cast.RuptureResponse, type: Type.Rupture, bullets: [{ hitFrame: 0, mv: 188075 }],
    scaling: Scaling.Tune
});

const inflictsFlux = (): boolean =>
  runningAction(PolychromeLeap1) || runningAction(PolychromeLeap2) || runningAction(PolychromeLeap3)
  || runningAction(IridescentSplash) || runningAction(VisualImpact) || runningAction(Intro);

const MODE_RUPTURE = new ResonanceMode({
  name: "Resonance Mode - Tune Rupture",
  combatStart: () => applyEnemy(TUNE_SHIFTABLE, 1),
  updateDebuffs: () => { if (inflictsFlux()) applyRupture(); },
  hitGlobal: () => tuneRuptureResponse(SpectralAnalysis),
});
const LY_STRAIN_PAYOUT = strainPayout();
const MODE_STRAIN = new ResonanceMode({
  name: "Resonance Mode - Tune Strain",
  updateDebuffs: () => { if (inflictsFlux()) applyStrain(); },
  combatStart: () => {
    maxStackIncrease(TUNE_STRAIN_INTERFERED, 1);
    applyCurrent(LY_STRAIN_PAYOUT, 1);
    applyEnemy(TUNE_SHIFTABLE, 1);
  },
});

const PRISMATIC_OVERBLAST = new Buff({
  name: "Lynae: Prismatic Overblast",
  duration: 60 * 30,
  stats: [[Stat.DmgBonus, 24]],
});

const ADAPTIVE_OPTICS = new Buff({
  name: "Inherent: Adaptive Optics",
  duration: 60 * 9,
  stats: [[Stat.DmgBonus, 25, Attribute.Spectro]],
});

const LYNAE_OUTRO = new Buff({
  name: "Lynae: Let's Hit the Road!",
  duration: 60 * 14,
  stats: [[Stat.Amp, 15], [Stat.Amp, 25, Type.Liberation]],
  applyStats: () => {
    if (currentTeam().slots.find((m) => m.resonator === LYNAE_RESONATOR)?.isHeld(LY_S2)) {
      addStatAs(LY_S2, Stat.Amp, 25);
    }
  },
  lostOnSwap: true,
});

const SPECTRAL_ANALYSIS_TBB = new Buff({
  name: "Lynae: Visual Impact",
  duration: 60 * 30,
  stats: [[Stat.TBB, 40]],
});

const LY_INHERENT_1 = new Inherent({ name: "Inherent: Colors Never Fade!" });
const LY_INHERENT_2 = new Inherent({
  name: "Inherent: \"Adaptive Optics: Everyday Applications\"",
  grants: [{ on: onAction(Intro), buff: ADAPTIVE_OPTICS }],
});

const LYNAE_TALENTS = new Talent({
  name: "Lynae: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.CritRate, 8]],
});

const LY_S1 = new Sequence({
  name: "Lynae S1: Days to be Painted Like a Canvas",
  applyStats: () => {
    if (runningAction(PolychromeLeap1) || runningAction(PolychromeLeap2) || runningAction(PolychromeLeap3))
      addStat(Stat.MulMv, 120);
  },
});

const LY_S2 = new Sequence({
  name: "Lynae S2: Into Lights' Vanishing Point",
  stats: [[Stat.Amp, 25]],
});

const LY_S3 = new Sequence({
  name: "Lynae S3: For One Brilliant Moment",
  applyStats: () => {
    if (runningAction(VisualImpact) || runningAction(IridescentSplash)) addStat(Stat.MulMv, 90);
  },
});

const LY_S4 = new Sequence({ name: "Lynae S4: Shadows of a Wind Racer", stats: [[Stat.BonusAtk, 20]] });

const LY_S5 = new Sequence({
  name: "Lynae S5: Visions of a Future Unbound",
  applyStats: () => { if (runningAction(Liberation)) addStat(Stat.MulMv, 70); },
});

const COLOR_OF_SOUL = new Buff({
  name: "Lynae S6: Color of Soul", maxStacks: 3,
  applyStats: () => {
    if (runningAction(IridescentSplash) || runningAction(VisualImpact))
      addStat(Stat.DamageReduce, -30 * frozenStacks());
  },
  afterAction: () => {
    if (runningAction(IridescentSplash) || runningAction(VisualImpact)) revokeCurrent(COLOR_OF_SOUL);
  },
});
const LY_S6 = new Sequence({
  name: "Lynae S6: Painted in My True Color",
  updateBuffs: () => {
    if (runningAction(KHeavy)) applyCurrent(COLOR_OF_SOUL, 1);
    if (runningAction(Intro) && isHeld(KALEIDOSCOPIC_PARADE)) addGain({ forte2: 12000 });
  },
});

const LY_SEQUENCES = [LY_S1, LY_S2, LY_S3, LY_S4, LY_S5, LY_S6];

const LY_ECHOES = [
    new EchoLoadout(VOIDWING_MOTH_MAINSLOT, REEL_5PC).requires(AEMEATH_RESONATOR, LUUK_RESONATOR, QINGXIAO_RESONATOR),
    new EchoLoadout(HYVATIA_MAINSLOT, NEONLIGHT_LEAP_5PC),
  new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC),

            new EchoLoadout(STONEWALL_BRACER_MAINSLOT, MOONLIT_CLOUDS_5PC).requires(JINGRAN_RESONATOR),
];

const build = (id: number, mode: ResonanceMode): Loadout => new Loadout({
  id,
  resonator: LYNAE_RESONATOR,
  weapons: [SPECTRUM_BLASTER, NEW_STD_PISTOL, STATIC_MIST],
  echoes: new Echoes({
    sets: LY_ECHOES,
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Spectro3,
      Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Liberation, Substat.Skill),
  }),
  rotation: { 0: LY_ROTATION, 6: LY_ROTATION_S6 },
  sequences: LY_SEQUENCES,
  mode,
});

const PolychromeLeap1 = lynaeAction("Forte Basic - Polychrome Leap 1", { input: Input.Jump, minForte2: 4000,
  holds: KALEIDOSCOPIC_PARADE, endPosition: Position.Midair, animFrames: 46, animPriority: { 45: 2 }, castPriority: 6,
  node: Node.Forte, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 12, mv: 3380, energy: 75, concerto: 180, offtune: 1600 },
    { hitFrame: 21, mv: 3380, energy: 75, concerto: 180, offtune: 1600 },
    { hitFrame: 25, mv: 3380, energy: 75, concerto: 180, offtune: 1600 },
  ], castForte2: -4000,  });
const PolychromeLeap2 = lynaeAction("Forte Basic - Polychrome Leap 2", { input: Input.Basic, inputPriority: 1,
  after: [PolychromeLeap1], castPosition: Position.Midair, minForte2: 4000, holds: KALEIDOSCOPIC_PARADE, animFrames: 42,
  animPriority: { 35: 2 }, castPriority: 6, node: Node.Forte, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 12, mv: 1690, energy: 38, concerto: 90, offtune: 800 },
    { hitFrame: 18, mv: 1690, energy: 38, concerto: 90, offtune: 800 },
    { hitFrame: 24, mv: 1690, energy: 38, concerto: 90, offtune: 800 },
    { hitFrame: 30, mv: 1690, energy: 38, concerto: 90, offtune: 800 },
    { hitFrame: 36, mv: 1690, energy: 38, concerto: 90, offtune: 800 },
    { hitFrame: 42, mv: 1690, energy: 38, concerto: 90, offtune: 800 },
  ], castForte2: -4000,  });
const PolychromeLeap3 = lynaeAction("Forte Basic - Polychrome Leap 3", { input: Input.Basic, inputPriority: 1,
  after: [PolychromeLeap2], castPosition: Position.Midair, minForte2: 4000, holds: KALEIDOSCOPIC_PARADE, animFrames: 37,
  animPriority: { 36: 2 }, castPriority: 6, node: Node.Forte, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 14, mv: 1310, energy: 30, concerto: 70, offtune: 620 },
    { hitFrame: 17, commitFrame: 14, mv: 1310, energy: 30, concerto: 70, offtune: 620 },
    { hitFrame: 20, commitFrame: 14, mv: 1310, energy: 30, concerto: 70, offtune: 620 },
    { hitFrame: 23, commitFrame: 14, mv: 1310, energy: 30, concerto: 70, offtune: 620 },
    { hitFrame: 50, commitFrame: 14, mv: 1310, energy: 30, concerto: 70, offtune: 620 },
    { hitFrame: 53, commitFrame: 14, mv: 1310, energy: 30, concerto: 70, offtune: 620 },
    { hitFrame: 56, commitFrame: 14, mv: 1310, energy: 30, concerto: 70, offtune: 620 },
    { hitFrame: 59, commitFrame: 14, mv: 1310, energy: 30, concerto: 70, offtune: 620 },
  ], castForte2: -4000,  });
// Both need 3 True Color, which isn't modelled: following Leap 3 stands in for it.
const IridescentSplash = lynaeAction("Forte Basic - Iridescent Splash", { input: Input.Basic, inputPriority: 1,
  castPosition: Position.Midair, after: [PolychromeLeap3], holds: KALEIDOSCOPIC_PARADE, endPosition: Position.Grounded,
  animFrames: 64, animPriority: { 55: 2 }, castPriority: 6, node: Node.Forte, cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 38, mv: 30418, energy: 813, concerto: 765, offtune: 6800 }],  });
const VisualImpact = lynaeAction("Forte Basic - Visual Impact", {
  input: Input.Basic, inputPriority: 2, castPosition: Position.Midair, after: [PolychromeLeap3],
    holds: KALEIDOSCOPIC_PARADE, endPosition: Position.Grounded,
  animFrames: 105, animPriority: { 75: 2 }, castPriority: 6, cooldown: 60 * 25,
  node: Node.Forte, cast: Cast.Basic, type: Type.Basic, bullets: [{ hitFrame: 42, mv: 121672, energy: 1405,
    concerto: 1458, offtune: 60960 }],
  updateBuffs: () => applyTeam(SPECTRAL_ANALYSIS_TBB, 1),
});
const KBA2 = lynaeAction("Basic - Kaleidoscopic Parade 2", { input: Input.Basic, inputPriority: 3,
  after: [KBA1, AdditiveColor, VividTomorrow, PolychromeLeap1, IridescentSplash, VisualImpact],
  castPosition: Position.Grounded, holds: KALEIDOSCOPIC_PARADE, animFrames: 28, castPriority: 2, node: Node.Normal,
  cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 10, mv: 3887, energy: 58, concerto: 207, offtune: 1840 },
    { hitFrame: 21, mv: 3887, energy: 58, concerto: 207, offtune: 1840 },
  ]});
const KBA3 = lynaeAction("Basic - Kaleidoscopic Parade 3", { input: Input.Basic, inputPriority: 3, after: [KBA2],
  holds: KALEIDOSCOPIC_PARADE, animFrames: 40, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [
    { hitFrame: 12, mv: 3775, energy: 56, concerto: 201, offtune: 1787 },
    { hitFrame: 16, mv: 3775, energy: 56, concerto: 201, offtune: 1787 },
    { hitFrame: 24, mv: 3775, energy: 56, concerto: 201, offtune: 1787 },
  ]});
const KBA4 = lynaeAction("Basic - Kaleidoscopic Parade 4", { input: Input.Basic, inputPriority: 3, after: [KBA3],
  holds: KALEIDOSCOPIC_PARADE, animFrames: 70, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [
    { hitFrame: 14, mv: 2975, energy: 44, concerto: 159, offtune: 1408 },
    { hitFrame: 25, mv: 2975, energy: 44, concerto: 159, offtune: 1408 },
    { hitFrame: 38, mv: 4462, energy: 66, concerto: 238, offtune: 2112 },
    { hitFrame: 50, mv: 4462, energy: 66, concerto: 238, offtune: 2112 },
  ]});
const KBA5 = lynaeAction("Basic - Kaleidoscopic Parade 5", { input: Input.Basic, inputPriority: 3, after: [KBA4],
  holds: KALEIDOSCOPIC_PARADE, animFrames: 99, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [
    { hitFrame: 8, mv: 7554, energy: 112, concerto: 403, offtune: 3576 },
    { hitFrame: 29, mv: 1511, energy: 23, concerto: 81, offtune: 716 },
    { hitFrame: 35, commitFrame: 29, mv: 1511, energy: 23, concerto: 81, offtune: 716 },
    { hitFrame: 41, commitFrame: 29, mv: 1511, energy: 23, concerto: 81, offtune: 716 },
    { hitFrame: 47, commitFrame: 29, mv: 1511, energy: 23, concerto: 81, offtune: 716 },
    { hitFrame: 53, commitFrame: 29, mv: 1511, energy: 23, concerto: 81, offtune: 716 },
    { hitFrame: 59, commitFrame: 29, mv: 10072, energy: 149, concerto: 537, offtune: 4768 },
  ]});

const LYNAE_RESONATOR = new Resonator({
  id: 1509,
  body: Body.FemaleM,
  release: 3.0,
  name: "Lynae",
  talent: LYNAE_TALENTS,
  inherent1: LY_INHERENT_1,
  inherent2: LY_INHERENT_2,
  element: Attribute.Spectro,
  weapon: WeaponType.Pistols,
  color: "#eae477",
  actions: [BA1, BA1.swapIn(), BA2, BA3, DC, MA, MA.swapIn(), SparkCollision, KBA1, KBA1.swapIn(), KBA2, KBA3, KBA4,
    KBA5, KHeavy, PolychromeLeap1, PolychromeLeap2, PolychromeLeap3, IridescentSplash, VisualImpact, Skill, SkillHold,
    AdditiveColor, Liberation, VividTomorrow, Intro, Outro],
  maxEnergy: 12500,
  forteScale: [1, 0.01, 1, 1, 1],
  maxForte1: 120,
  maxForte2: 12000,

  stats: [
    [Stat.BaseHp, 12237.5], [Stat.BaseAtk, 375], [Stat.BaseDef, 1197.7756],
    [Stat.TBB, 10],
  ],
});

const PolychromeLeap123 = new ActionGroup("Forte - Polychrome Leap 123", [PolychromeLeap1, PolychromeLeap2,
  PolychromeLeap3]);

const LY_ROTATION = new Rotation([
  Intro, Skill,
  SparkCollision,
  PolychromeLeap123,
  VisualImpact, 
  Liberation, VOIDWING_MOTH.insta(), HYVATIA, HERON.insta(), STONEWALL_BRACER_1.insta(), Outro,
]);
const LY_ROTATION_S6 = new Rotation([
  Intro.firstIntro(), Skill,
  SparkCollision,
  PolychromeLeap123,
  VisualImpact, 
  Liberation, VOIDWING_MOTH.insta(), HYVATIA, HERON.insta(), STONEWALL_BRACER_1.insta(), Outro,

  Intro, 
  KBA1, KBA2, KHeavy, AdditiveColor,
  PolychromeLeap123,
  VisualImpact, 
  Liberation, VOIDWING_MOTH.insta(), HYVATIA, HERON.insta(), STONEWALL_BRACER_1.insta(), Outro,
]);

export const LYNAE_RUPTURE = build(15091, MODE_RUPTURE);
export const LYNAE_STRAIN = build(15092, MODE_STRAIN);
