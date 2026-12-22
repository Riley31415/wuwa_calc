import { Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence, Debuff, matrix } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { runningAction, reduceCooldown, runningBullet, queue, applyCurrent, applyTeam, applyEnemy, stacksOfEnemy, isHeld, lostOnSwap, revokeCurrent, forte1, forte2, addGain, addStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { SWAP, ActionGroup, Action, SUCCESSFUL_DODGE, withForward } from "../../engine/def/action.js";
import { plainDodge } from "../../engine/def/body.js";
import { START } from "../../engine/def/markers.js";
import { THE_LAST_DANCE } from "../../weapons/pistol.js";
import { NEW_STD_PISTOL, STATIC_MIST } from "../../weapons/standard.js";
import { THUNDERBOLT } from "../../weapons/battlepass.js";
import { FROSTY_RESOLVE_5PC, SENTRY_CONSTRUCT_MAINSLOT, SENTRY_CONSTRUCT } from "../../echoes/rinascita.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";

function carlottaAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Glacio, scaling: Scaling.Atk, ...def });
}

const CHROMATIC_SPLENDOR_READY = new Buff({ name: "Carlotta: Chromatic Splendor Ready", duration: 60 * 7,
  lostOnSwap: true });

const CUSTOMARY_GREETINGS_READY: Buff = new Buff({
  name: "Carlotta: Customary Greetings Ready",
  updateBuffs: () => {
    if (!runningAction(MA1)) revokeCurrent(CUSTOMARY_GREETINGS_READY);
  },
});

const TWILIGHT_TANGO = new Buff({
  name: "Carlotta: Twilight Tango", duration: 60 * 10,
  afterAction: () => {
    if (runningAction(FatalFinale) || runningAction(FatalFinaleS2)) revokeCurrent(TWILIGHT_TANGO);
  },
});

const MOLDABLE_CRYSTALS = new Buff({ name: "Carlotta: Moldable Crystals" });

const DECONSTRUCT = { updateDebuffs: () => applyEnemy(DECONSTRUCTION, 1) };
const DISPERSE = { updateDebuffs: () => applyEnemy(DISPERSION, 1) };

const BA1 = carlottaAction("Basic - Silent Execution 1", { input: Input.Basic,
  castPosition: Position.Grounded, maxForte1: 0, lacks: [TWILIGHT_TANGO], animFrames: 16, castPriority: 2,
  node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 14, mv: 5408, energy: 80, concerto: 160, offtune: 2560 }]});
const BA2 = carlottaAction("Basic - Silent Execution 2", { input: Input.Basic, inputPriority: 1,
  after: [BA1], lacks: [TWILIGHT_TANGO], animFrames: 44, castPriority: 2, node: Node.Normal, cast: Cast.Basic,
  type: Type.Basic, bullets: [
    { hitFrame: 17, mv: 3955, energy: 59, concerto: 117, offtune: 1872, forte1: 3 },
    { hitFrame: 31, mv: 3955, energy: 59, concerto: 117, offtune: 1872 },
    { hitFrame: 39, mv: 5273, energy: 78, concerto: 156, offtune: 2496 },
  ]});
const MA1 = carlottaAction("Mid-air - Silent Execution Plunge", { castStamina: -3000, input: Input.Basic,
  castPosition: Position.Midair, endPosition: Position.Grounded, animFrames: 47, animPriority: { 41: 2 },
  castPriority: 6, bullets: [
    { hitFrame: 36, mv: 10478, energy: 300, concerto: 600, offtune: 9600,
      updateDebuffs: () => applyCurrent(CUSTOMARY_GREETINGS_READY, 1) },
  ], node: Node.Normal, cast: Cast.Basic, type: Type.Basic});
const MA2 = carlottaAction("Basic - Silent Execution: Customary Greetings", { input: Input.Basic,
  inputPriority: 1, after: [MA1], holds: CUSTOMARY_GREETINGS_READY, animFrames: 56, castPriority: 2, bullets: [
    { hitFrame: 8, mv: 10799, energy: 95, concerto: 189, offtune: 3024 },
    { hitFrame: 47, mv: 13199, energy: 116, concerto: 231, offtune: 3696 },
  ], node: Node.Normal, cast: Cast.Basic, type: Type.Basic, castForte1: 3,
  updateBuffs: () => revokeCurrent(CUSTOMARY_GREETINGS_READY),
});
const DC = carlottaAction("Dodge Counter - Silent Execution", { inputPriority: 10, input: Input.Basic,
  after: [SUCCESSFUL_DODGE], minForte1: 1, node: Node.Normal, cast: Cast.DodgeCounter, type: Type.Basic, bullets: [
    { hitFrame: 12, mv: 10377, energy: 154, concerto: 308, offtune: 4913, forte1: -1 },
    { hitFrame: 43, mv: 13755, energy: 204, concerto: 407, offtune: 6512, forte2: 10 },
  ], animFrames: 54, animPriority: { 0: 2 }, castPriority: 8});

const NM1 = carlottaAction("Basic - Silent Execution: Necessary Measures 1", { input: Input.Basic,
  inputPriority: 2, castPosition: Position.Grounded, minForte1: 1, holds: MOLDABLE_CRYSTALS, lacks: TWILIGHT_TANGO,
  animFrames: 27, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 13, mv: 6591, energy: 98, concerto: 195, offtune: 3120, forte1: -1, forte2: 10 },
  ]});
const NM2 = carlottaAction("Basic - Silent Execution: Necessary Measures 2", { input: Input.Basic,
  inputPriority: 3, after: [NM1], holds: MOLDABLE_CRYSTALS, lacks: TWILIGHT_TANGO, animFrames: 52, castPriority: 2,
  node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 17, mv: 6008, energy: 89, concerto: 178, offtune: 2844, forte1: -1 },
    { hitFrame: 40, mv: 7343, energy: 109, concerto: 218, offtune: 3476, forte2: 10 },
  ]});
const NM3 = carlottaAction("Basic - Silent Execution: Necessary Measures 3", { input: Input.Basic,
  inputPriority: 3, after: [NM2], holds: MOLDABLE_CRYSTALS, lacks: TWILIGHT_TANGO, animFrames: 83, castPriority: 2,
  node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 15, commitFrame: 6, mv: 2333, energy: 35, concerto: 69, offtune: 1104 },
    { hitFrame: 17, commitFrame: 8, mv: 2333, energy: 35, concerto: 69, offtune: 1104 },
    { hitFrame: 21, commitFrame: 12, mv: 2333, energy: 35, concerto: 69, offtune: 1104 },
    { hitFrame: 23, commitFrame: 14, mv: 2333, energy: 35, concerto: 69, offtune: 1104 },
    { hitFrame: 46, element: null, type: null, subtype: null, forte1: -1 },
    { hitFrame: 59, mv: 13993, energy: 207, concerto: 414, offtune: 6624, forte2: 10 },
  ]});

const HA = carlottaAction("Heavy - Silent Execution", { castStamina: -2500, input: Input.BasicHold, animFrames: 54,
  castPriority: 2, node: Node.Normal, cast: Cast.Heavy, type: Type.Heavy, bullets: [
    { hitFrame: 15, mv: 2282, energy: 34, concerto: 68, offtune: 1080 },
    { hitFrame: 16, mv: 2282, energy: 34, concerto: 68, offtune: 1080 },
    { hitFrame: 18, mv: 2282, energy: 34, concerto: 68, offtune: 1080 },
    { hitFrame: 19, mv: 2282, energy: 34, concerto: 68, offtune: 1080 },
    { hitFrame: 39, mv: 6084, energy: 90, concerto: 180, offtune: 2880 },
  ], castForte1: 3});
const EHA = carlottaAction("Heavy - Silent Execution: Containment Tactics", { input: Input.BasicHold,
  inputPriority: 1, minForte2: 120, animFrames: 54, animPriority: { 0: 2 }, castPriority: 6, bullets: [
    { hitFrame: 15, mv: 3423, energy: 34, offtune: 1080 },
    { hitFrame: 16, mv: 3423, energy: 34, offtune: 1080 },
    { hitFrame: 18, mv: 3423, energy: 34, offtune: 1080 },
    { hitFrame: 19, mv: 3423, energy: 34, offtune: 1080 },
    { hitFrame: 39, mv: 9126, energy: 90, offtune: 2880 },
  ], castConcerto: 1500,
  node: Node.Normal, cast: Cast.Heavy, type: Type.Heavy, castForte2: -120,
  updateBuffs: () => reduceCooldown(Skill1, 60 * 6),
});

const Skill1 = carlottaAction("Skill - Art of Violence", { input: Input.Skill,
  animFrames: 46, animPriority: { 46: 2 }, castPriority: 4, cooldown: 60 * 14,
  node: Node.Skill, cast: Cast.Skill, type: Type.Skill, bullets: [
    { hitFrame: 9, mv: 14411, energy: 100, offtune: 3068, ...DISPERSE },
    { hitFrame: 36, mv: 14411, energy: 100, offtune: 3068, ...DISPERSE },
  ], castConcerto: 500, castForte1: 3,
  updateBuffs: () => applyCurrent(CHROMATIC_SPLENDOR_READY, 1),
});
const Skill2 = carlottaAction("Skill - Chromatic Splendor", {
  input: Input.Skill, inputPriority: 1, holds: CHROMATIC_SPLENDOR_READY, endPosition: Position.Midair,
  animFrames: 104, animPriority: { 0: 6 }, castPriority: 4,
  node: Node.Skill, cast: Cast.Skill, type: Type.Skill, bullets: [
    { hitFrame: 45, mv: 11273, energy: 60, offtune: 2400 },
    { hitFrame: 58, mv: 11273, energy: 60, offtune: 2400 },
    { hitFrame: 70, element: null, type: null, subtype: null, updateDebuffs: () => {
      const crystals = Math.min(6, forte1());
      addGain({ forte1: -crystals, forte2: 10 * crystals });
    } },
    { hitFrame: 87, mv: 33818, energy: 180, offtune: 7200, ...DECONSTRUCT },
  ], castConcerto: 500,
  updateBuffs: () => revokeCurrent(CHROMATIC_SPLENDOR_READY),
});

const FHA = carlottaAction("Forte Heavy - Imminent Oblivion", { input: Input.BasicHold, inputPriority: 2,
  minForte2: 120, animFrames: 124, animPriority: { 0: 10, 104: 4, 122: 2 }, castPriority: 6, cooldown: 60 * 22,
  node: Node.Forte, cast: Cast.Heavy, type: Type.Skill, bullets: [
    { hitFrame: 18, mv: 6683, energy: 136, offtune: 7789 },
    { hitFrame: 25, mv: 6683, energy: 136, offtune: 7789 },
    { hitFrame: 31, mv: 6683, energy: 136, offtune: 7789 },
    { hitFrame: 38, mv: 6683, energy: 136, offtune: 7789 },
    { hitFrame: 42, mv: 6683, energy: 136, offtune: 7789 },
    { hitFrame: 92, mv: 50121, energy: 1020, offtune: 58416, ...DECONSTRUCT },
  ], castConcerto: 1500, castForte2: -120,
  updateBuffs: () => reduceCooldown(Skill1, 60 * 6),
});

const Lib1 = carlottaAction("Liberation - Era of New Wave", {
  input: Input.Liberation, animFrames: 182, animPriority: { 181: 2 }, castPriority: 10, timestop: [0, 182],
    motionStop: [0, 138],
  cooldown: 60 * 25,
  node: Node.Liberation, cast: Cast.Liberation, type: Type.Skill,
    bullets: [{ hitFrame: 130, mv: 40271, offtune: 33600,
    ...DECONSTRUCT }], castConcerto: 2000, castEnergy: -12500,
  resetForte2: true,
  updateBuffs: () => applyCurrent(TWILIGHT_TANGO, 1),
  resetForte3: true,
});
const DeathKnellResolver = new Action("Death Knell Resolver", { resolve: () => (isHeld(CL_S6) ? DeathKnellS6
  : DeathKnell) });
const FatalFinaleResolver = new Action("Fatal Finale Resolver", { resolve: () => (isHeld(CL_S2) ? FatalFinaleS2
  : FatalFinale) });

const Intro = carlottaAction("Intro - Wintertime Aria", {
  input: Input.Intro, endPosition: Position.Grounded, qteFrames: 58, animFrames: 84, blocks: { swap: 70 },
    animPriority: { 70: 2 }, castPriority: 11, motionStop: [0, 84],
  node: Node.Intro, cast: Cast.Intro, type: Type.Intro, bullets: [
    { hitFrame: 0, element: null, type: null, subtype: null, forte1: 3 },
    { hitFrame: 64, commitFrame: 56, mv: 17893, energy: 600, offtune: 5601, ...DECONSTRUCT },
    { hitFrame: 73, commitFrame: 56, mv: 5965, energy: 200, offtune: 1867, ...DECONSTRUCT },
    { hitFrame: 88, commitFrame: 56, mv: 5965, energy: 200, offtune: 1867, ...DECONSTRUCT },
  ], castForte2: 30
});
const SuccessfulDodge = plainDodge(Body.FemaleMS).variant("Dodge - Successful Dodge", { inputPriority: 0,
  castForte1: 3 });
SuccessfulDodge.formOf = SUCCESSFUL_DODGE;
const SuccessfulDodgeF = withForward(SuccessfulDodge, plainDodge(Body.FemaleMS, true).variant(
  "Dodge - Successful Dodge Forward", { inputPriority: 0, castForte1: 3 }));
const Outro = carlottaAction("Outro - Closing Remark", { animFrames: 0, castPriority: 10,
  cast: Cast.Outro, type: Type.Outro, bullets: [
    { hitFrame: 0, mv: 79420 },
    { hitFrame: 9, commitFrame: 0, element: null, type: null, subtype: null, updateDebuffs: () => {
      if (isHeld(CL_S3)) queue(Sparks);
    } },
  ], input: Input.SwapOut, minConcerto: 10000, castConcerto: -10000});

const DECONSTRUCTION = new Debuff({
  name: "Carlotta: Deconstruction", duration: 60 * 4,
  applyStats: () => { if (isHeld(CARLOTTA_RESONATOR)) addStat(Stat.DefPen, 18); },
});

const DISPERSION = new Debuff({ name: "Carlotta: Dispersion", duration: 90 });

const CL_INHERENT_1 = new Inherent({
  name: "Inherent: Flawless Purity",
});

const CL_INHERENT_2 = new Inherent({
  name: "Inherent: Ars Gratia Artis",
});

const FINAL_BOW = new Buff({
  name: "Carlotta: Final Bow",
  applyStats: () => {
    if (runningAction(Lib1) || runningAction(DeathKnell) || runningAction(DeathKnellS6) || runningAction(FatalFinale) ||
        runningAction(FatalFinaleS2)) {
      addStat(Stat.MulMv, 80);
    }
  },
  updateBuffs: () => {
    if (isHeld(TWILIGHT_TANGO)) lostOnSwap();
  },
});

const CL_S1 = new Sequence({
  name: "Carlotta S1: Beauty Blazes Brightest Before It Fades",
  applyStats: () => {
    if (stacksOfEnemy(DECONSTRUCTION) > 0) addStat(Stat.CritRate, 12.5);
  },
  updateDebuffs: () => {
    if (runningBullet(Skill2, 0) && stacksOfEnemy(DISPERSION) > 0) addGain({ forte2: 30 });
  },
});

const CL_S2 = new Sequence({ name: "Carlotta S2: Fallen Petals Give Life to New Blooms" });
const FatalFinale = carlottaAction("Liberation - Fatal Finale", { input: Input.Liberation,
  inputPriority: 2, minForte3: 4, holds: TWILIGHT_TANGO, lacks: CL_S2,
  animFrames: 170, animPriority: { 0:10, // 0: 10 is from in-game testing, not the frame data
     160: 2 }, castPriority: 2, timestop: [0, 170], motionStop: [0, 140],
  node: Node.Liberation, cast: Cast.Liberation, type: Type.Skill,
    bullets: [{ hitFrame: 138, mv: 64433, offtune: 50400 }], castConcerto: 1000, castForte3: -4, resetForte2: true
});
const FatalFinaleS2 = FatalFinale.variant("Liberation - Fatal Finale (S2)", { inputPriority: 2, minForte3: 4,
  holds: [TWILIGHT_TANGO, CL_S2], bullets: [{ hitFrame: 138, mv: 145617, offtune: 50400 }] });

const Sparks = carlottaAction("Outro - Kaleidoscope Sparks", { animFrames: 0, type: Type.Outro,
  bullets: [{ hitFrame: 0, mv: 103218 }]});
const CL_S3 = new Sequence({
  name: "Carlotta S3: Adelante, Cortado, Spinning in Grace",
  applyStats: () => { if (runningAction(Skill1) || runningAction(Skill2)) addStat(Stat.MulMv, 93); },
});

const FINEST_WINE = new Buff({
  name: "Carlotta S4: Yesterday's Raindrops Make Finest Wine",
  duration: 60 * 30,
  stats: [[Stat.DmgBonus, 25, Type.Skill]],
});
const CL_S4 = new Sequence({
  name: "Carlotta S4: Yesterday's Raindrops Make Finest Wine",
  updateBuffs: () => { if (runningAction(HA) || runningAction(EHA) || runningAction(FHA)) applyTeam(FINEST_WINE, 1); },
});

const CL_S5 = new Sequence({
  name: "Carlotta S5: Toast to Past, Today, and Every Day to Come",
  applyStats: () => { if (runningAction(FHA)) addStat(Stat.MulMv, 47); },
});

const CL_S6 = new Sequence({ name: "Carlotta S6: As the Curtain Falls, I Remain What I Am" });
const DeathKnell = carlottaAction("Liberation - Death Knell", {
  animFrames: 75, animPriority: { 74: 2 }, castPriority: 2, input: Input.Liberation, inputPriority: 1,
    holds: TWILIGHT_TANGO, lacks: CL_S6,
  node: Node.Liberation, cast: Cast.Liberation, type: Type.Skill, bullets: [
    { hitFrame: 41, mv: 18364, energy: 500, offtune: 9600, ...DECONSTRUCT },
    { hitFrame: 64, commitFrame: 55, mv: 1450 },
    { hitFrame: 64, commitFrame: 55, mv: 1450 },
    { hitFrame: 66, commitFrame: 57, mv: 1450 },
    { hitFrame: 66, commitFrame: 57, mv: 1450 },
  ], castConcerto: 700, castForte3: 1,
});
const DeathKnellS6 = DeathKnell.variant("Liberation - Death Knell (S6)", { inputPriority: 1, holds: [TWILIGHT_TANGO,
  CL_S6], bullets: [
    { hitFrame: 41, mv: 57661, energy: 500, offtune: 9600, ...DECONSTRUCT },
    { hitFrame: 64, commitFrame: 55, mv: 1450 },
    { hitFrame: 64, commitFrame: 55, mv: 1450 },
    { hitFrame: 66, commitFrame: 57, mv: 1450 },
    { hitFrame: 66, commitFrame: 57, mv: 1450 },
    { hitFrame: 89, commitFrame: 54, mv: 1450 },
    { hitFrame: 89, commitFrame: 54, mv: 1450 },
    { hitFrame: 91, commitFrame: 56, mv: 1450 },
    { hitFrame: 91, commitFrame: 56, mv: 1450 },
  ]});

const CARLOTTA_TALENTS = new Talent({
  name: "Carlotta: Talents",
  stats: [[Stat.CritRate, 8], [Stat.BonusAtk, 11.9999997]],
});

const CARLOTTA_RESONATOR = new Resonator({
  id: 1107,
  body: Body.FemaleMS,
  release: 2.0,
  name: "Carlotta",
  stats: [[Stat.BaseHp, 12450], [Stat.BaseAtk, 462.5], [Stat.BaseDef, 1197.7756]],
  matrix: matrix("Carlotta", 25),
  talent: CARLOTTA_TALENTS,
  inherent1: CL_INHERENT_1,
  inherent2: CL_INHERENT_2,
  element: Attribute.Glacio,
  weapon: WeaponType.Pistols,
  color: "#8fb3d9",
  actions: [BA1, BA1.swapIn(), BA2, MA1, MA1.swapIn(), MA2, DC, NM1, NM1.swapIn(), NM2, NM3, HA, EHA, Skill1, Skill2,
    FHA, Lib1, DeathKnell, FatalFinale, Intro, SuccessfulDodge, SuccessfulDodgeF, Outro, DeathKnellS6, FatalFinaleS2],
  maxEnergy: 12500,
  maxForte1: 6,
  maxForte2: 120,
  maxForte3: 4,

  afterAction: () => {
    if (forte2() >= 120) applyCurrent(FINAL_BOW, 1);
    if (forte1() > 0) applyCurrent(MOLDABLE_CRYSTALS, 1);
    else revokeCurrent(MOLDABLE_CRYSTALS);
  },
  afterHit: () => {
    if (forte1() > 0) applyCurrent(MOLDABLE_CRYSTALS, 1);
    else revokeCurrent(MOLDABLE_CRYSTALS);
  },

});

const Skill12 = new ActionGroup("Skill - Art of Violence + Chromatic Splendor", [Skill1, Skill2]);
const NM123 = new ActionGroup("Silent Execution: Necessary Measures 123", [NM1, NM2, NM3]);

const CL_ROTATION = new Rotation([
  START, BA1.insta(), Skill12.insta(), SWAP,
  Intro, Skill12, MA1, FHA,
  Lib1,
  DeathKnellResolver,
  DeathKnellResolver,
  DeathKnellResolver,
  Skill1,
  DeathKnellResolver,
  FatalFinaleResolver,
  Skill2, SENTRY_CONSTRUCT.insta(), Outro,
]);
const CL_ROTATION_FAST = new Rotation([
  START, BA1.insta(), Skill12.insta(), SWAP,
  Intro, Skill12, MA1, FHA,
  Lib1,
  DeathKnellResolver,
  DeathKnellResolver,
  DeathKnellResolver,
  Skill1,
  DeathKnellResolver,
  FatalFinaleResolver,
  Skill2.insta(), Outro,
]);

export const CARLOTTA = new Loadout({
  id: 11071,
  resonator: CARLOTTA_RESONATOR,
  sequences: [CL_S1, CL_S2, CL_S3, CL_S4, CL_S5, CL_S6],
  weapons: [THE_LAST_DANCE, NEW_STD_PISTOL, STATIC_MIST, THUNDERBOLT],
  echoes: new Echoes({
    sets: [new EchoLoadout(SENTRY_CONSTRUCT_MAINSLOT, FROSTY_RESOLVE_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Glacio3, Mainstat.ATK1),
    substats: substats(Substat.CritRate, Substat.CritDmg, Substat.Skill, Substat.AtkPct, Substat.FlatAtk,
      Substat.Basic),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Skill, Substat.FlatAtk,
      Substat.Basic, Substat.Heavy),
  }),
    rotation: CL_ROTATION,
});
export const CARLOTTA_FAST = new Loadout({
  id: 11072,
  resonator: CARLOTTA_RESONATOR,
  sequences: [CL_S1, CL_S2, CL_S3, CL_S4, CL_S5, CL_S6],
  weapons: [THE_LAST_DANCE, NEW_STD_PISTOL, STATIC_MIST, THUNDERBOLT],
  echoes: new Echoes({
    sets: [new EchoLoadout(SENTRY_CONSTRUCT_MAINSLOT, FROSTY_RESOLVE_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Glacio3, Mainstat.ATK1),
    substats: substats(Substat.CritRate, Substat.CritDmg, Substat.Skill, Substat.AtkPct, Substat.FlatAtk,
      Substat.Basic),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Skill, Substat.FlatAtk,
      Substat.Basic, Substat.Heavy),
  }),
    rotation: CL_ROTATION_FAST,
});
