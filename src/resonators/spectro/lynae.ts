import { Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, ResonanceMode, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { onAction, runningAction, currentTeam, notAfter, queueQTE, applyCurrent, applyEnemy, applyTeam, maxStackIncrease, revokeCurrent, isHeld, addGain, addStatAs, addStat, frozenStacks } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { ActionGroup, Action, Cooldown } from "../../engine/def/action.js";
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
import { timedAs } from "../timed.js";
import FRAMES from "../../../import/1509.json" with { type: "json" };

const timed = timedAs({ forte1: "forte2", forte2: "forte1", forte3: null });

const KALEIDOSCOPIC_PARADE = new Buff({ name: "Lynae: Kaleidoscopic Parade" });
const VIVID_TOMORROW_READY = new Buff({ name: "Lynae: To a Vivid Tomorrow! Ready" });

function lynaeAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Spectro, scaling: Scaling.Atk, ...def });
}

const BA1 = lynaeAction("Chroma Drift 1", timed(FRAMES["1509001 AM_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded, lacks: KALEIDOSCOPIC_PARADE, bullets: [{ at: "forte2" }] }));
const DC = lynaeAction("Chroma Drift", timed(FRAMES["1509006 AM_Attack03_SF"], { cast: Cast.DodgeCounter,
  bullets: [{ at: "forte2" }] }));
const MA = lynaeAction("Chroma Drift Plunge", timed([FRAMES["1509007 AM_AirAttack_Start"],
  FRAMES["1509007 AM_AirAttack_End midair"]], { cast: Cast.Basic, castPosition: Position.Midair,
    endPosition: Position.Grounded, bullets: [{ at: "forte2" }] }));
const SPARK_LV3 = { mv: 27778, energy: 411, concerto: 1480, offtune: 13150 };
const SparkCollision = lynaeAction("Spark Collision Lv. 3", timed(FRAMES["1509023 AM_Skill02_End"],
  { cast: Cast.Heavy, lacks: KALEIDOSCOPIC_PARADE, minForte1: 120, type: Type.Basic, castForte1: -120,
  castForte2: 12000, castPriority: 4, animPriority: { 0: 4, 84: 5, 156: 1 }, blocks: { swap: 84 },
  bullets: [{ hit: 1, ...SPARK_LV3 }, { hit: 2, ...SPARK_LV3 }],
  updateBuffs: () => applyCurrent(KALEIDOSCOPIC_PARADE, 1) }));

const KBA1 = lynaeAction("Kaleidoscopic Parade 1", timed(FRAMES["1509031 AM_Attack06"],
  { cast: Cast.Basic, inputPriority: 2, castPosition: Position.Grounded, holds: KALEIDOSCOPIC_PARADE }));
const KHeavy = lynaeAction("Kaleidoscopic Parade (Ground)", timed([FRAMES["1509040 AM_AttackL02_F"],
  FRAMES["1509040 AM_AttackL02_End"]], { cast: Cast.Heavy, inputPriority: 1, castPosition: Position.Grounded,
    holds: KALEIDOSCOPIC_PARADE, type: Type.Basic }));
const afterLeap = (): boolean => !notAfter(PolychromeLeap1, PolychromeLeap2);

const SKILL_CD = new Cooldown({ frames: 60 * 6 });
const Skill = lynaeAction("Lynae-Style Palettes", timed(FRAMES["1509008 AM_Skill01"],
  { cast: Cast.Skill, cooldown: SKILL_CD, bullets: [{ at: "forte2" }] }));
const BA2 = lynaeAction("Chroma Drift 2", timed(FRAMES["1509002 AM_Attack02"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA1, Skill] }));
const BA3 = lynaeAction("Chroma Drift 3", timed(FRAMES["1509003 AM_Attack03"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA2], bullets: [{ at: "forte2" }] }));
const SkillHold = Skill.variant("Lynae-Style Palettes (Hold)", { input: Input.SkillHold,
  holds: KALEIDOSCOPIC_PARADE, updateBuffs: () => revokeCurrent(KALEIDOSCOPIC_PARADE) });
const AdditiveColor = lynaeAction("Additive Color", timed(FRAMES["1509008 AM_Skill02_EndE"],
  { cast: Cast.Skill, inputPriority: 1, castPosition: Position.Grounded, holds: KALEIDOSCOPIC_PARADE,
    cooldown: SKILL_CD }));

const Liberation = lynaeAction("Prismatic Overblast", timed(FRAMES["1509005 AM_Burst01"], { cast: Cast.Liberation,
    updateBuffs: () => {
    applyTeam(PRISMATIC_OVERBLAST, 1);
    applyCurrent(VIVID_TOMORROW_READY, 1);
  } }));
const VividTomorrow = lynaeAction("To a Vivid Tomorrow!", timed(FRAMES["1509063 AM_SkillQte02"],
  { cast: Cast.Basic, inputPriority: 3, after: [Liberation], holds: VIVID_TOMORROW_READY,
    updateBuffs: () => revokeCurrent(VIVID_TOMORROW_READY) }));

const Intro = lynaeAction("Time to Show Some Colors!", timed(FRAMES["1509044 AM_SkillQte01"], { cast: Cast.Intro }));
const Outro = lynaeAction("Let's Hit the Road!", timed(FRAMES["1509038 AM_SkillQte02"], {
  cast: Cast.Outro, type: Type.Outro,
  updateBuffs: () => {
    queueQTE(LYNAE_OUTRO);
    if (!isHeld(LY_S6)) revokeCurrent(KALEIDOSCOPIC_PARADE);
  }
}));

const SpectralAnalysis = lynaeAction("Spectral Analysis", {
  endSkill: 0,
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

const PolychromeLeap1 = lynaeAction("Polychrome Leap 1", timed(FRAMES["1509025 AM_Skill08"],
  { cast: Cast.Basic, input: Input.Jump, minForte2: 4000, holds: KALEIDOSCOPIC_PARADE, endPosition: Position.Midair,
    node: Node.Forte }));
const PolychromeLeap2 = lynaeAction("Polychrome Leap 2", timed(FRAMES["1509026 AM_Skill09"],
  { cast: Cast.Basic, inputPriority: 1, after: [PolychromeLeap1], castPosition: Position.Midair, minForte2: 4000,
    holds: KALEIDOSCOPIC_PARADE, node: Node.Forte }));
const PolychromeLeap3 = lynaeAction("Polychrome Leap 3", timed(FRAMES["1509027 AM_Skill10"],
  { cast: Cast.Basic, inputPriority: 1, after: [PolychromeLeap2], castPosition: Position.Midair, minForte2: 4000,
    holds: KALEIDOSCOPIC_PARADE, node: Node.Forte }));
// Both need 3 True Color, which isn't modelled: following Leap 3 stands in for it.
const IridescentSplash = lynaeAction("Iridescent Splash", timed(FRAMES["1509055 AM_AirAttack_EndE midair"],
  { cast: Cast.Basic, inputPriority: 1, castPosition: Position.Midair, after: [PolychromeLeap3],
    holds: KALEIDOSCOPIC_PARADE, endPosition: Position.Grounded, node: Node.Forte }));
const VisualImpact = lynaeAction("Visual Impact", timed(FRAMES["1509037 AM_Skill06_End midair"],
  { cast: Cast.Basic, inputPriority: 2, castPosition: Position.Midair, after: [PolychromeLeap3],
    holds: KALEIDOSCOPIC_PARADE, endPosition: Position.Grounded, node: Node.Forte,
    updateBuffs: () => applyTeam(SPECTRAL_ANALYSIS_TBB, 1) }));
const KBA2 = lynaeAction("Kaleidoscopic Parade 2", timed(FRAMES["1509032 AM_Attack07"],
  { cast: Cast.Basic, inputPriority: 3, after: [KBA1, AdditiveColor, VividTomorrow, PolychromeLeap1, IridescentSplash,
    VisualImpact], castPosition: Position.Grounded, holds: KALEIDOSCOPIC_PARADE }));
const KBA3 = lynaeAction("Kaleidoscopic Parade 3", timed(FRAMES["1509033 AM_Attack08"],
  { cast: Cast.Basic, inputPriority: 3, after: [KBA2], holds: KALEIDOSCOPIC_PARADE }));
const KBA4 = lynaeAction("Kaleidoscopic Parade 4", timed(FRAMES["1509034 AM_Attack09"],
  { cast: Cast.Basic, inputPriority: 3, after: [KBA3], holds: KALEIDOSCOPIC_PARADE }));
const KBA5 = lynaeAction("Kaleidoscopic Parade 5", timed(FRAMES["1509035 AM_Attack10"],
  { cast: Cast.Basic, inputPriority: 3, after: [KBA4], holds: KALEIDOSCOPIC_PARADE }));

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
  forteScale: [1, 0.01, 1],
  maxForte1: 120,
  maxForte2: 12000,

  stats: [
    [Stat.BaseHp, 12237.5], [Stat.BaseAtk, 375], [Stat.BaseDef, 1197.7756],
    [Stat.TBB, 10],
  ],
});

const PolychromeLeap123 = new ActionGroup([PolychromeLeap1, PolychromeLeap2, PolychromeLeap3]);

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
