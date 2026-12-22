import { Stat, Attribute, WeaponType, Type, Subtype, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Debuff, Talent, Inherent, ResonanceMode, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { typeOverride, appliedByMember, appliedByMe, onApplied, currentTeam, isType, currentCast, currentHit, runningAction, runningBullet, applied, lastHit, hitting, queue, cancelHits, queueQTE, asSource, addBuff, removeStack, stacksOfEnemy, applyCurrent, applyTeam, isHeld, maxStackIncrease, revokeCurrent, revokeTeam, stacksOf, stacksOfTeam, applyEnemy, forte1, setForte1, addGain, addStat, frozenStacks, getStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { Action, Cooldown, ActionGroup, SUCCESSFUL_DODGE } from "../../engine/def/action.js";
import { SWAPIN } from "../../engine/def/markers.js";
import type { BulletDef } from "../../engine/def/actiondef.js";
import { FUSION_BURST, FUSION_BURST_ACTIONS } from "../../engine/def/status.js";
import { ENEMY_MAX_OFFTUNE, TUNE_STRAIN_SHIFTING, applyStrain, TUNE_STRAIN_INTERFERED, TUNE_SHIFTABLE, strainPayout } from "../../engine/def/tunebreak.js";
import { FORGED_DWARF_STAR, STRINGMASTER } from "../../weapons/rectifier.js";
import { COSMIC_RIPPLES, NEW_STD_RECTIFIER } from "../../weapons/standard.js";
import { AUGMENT } from "../../weapons/battlepass.js";
import { TRICKSTER_MAINSLOT, CHROMATIC_FOAM_5PC, VOIDWING_MOTH_MAINSLOT, REEL_5PC, HYVATIA_MAINSLOT, NEONLIGHT_LEAP_5PC, TRAILBLAZING_STAR_5PC, SIGILLUM_MAINSLOT, TRICKSTER, SIGILLUM, VOIDWING_MOTH, HYVATIA } from "../../echoes/lahairoi.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { CLAWPRINT_5PC, LIONESS_OF_GLORY_MAINSLOT, LIONESS_OF_GLORY } from "../../echoes/septimont.js";
import { AEMEATH_RESONATOR } from "./aemeath.js";
import { LUUK_RESONATOR } from "../spectro/luuk.js";
import { QINGXIAO_RESONATOR } from "../aero/qingxiao.js";

const STAGECRAFT_FORM = new Buff({ name: "Denia: Stagecraft Form" });

const BREAKDOWN_FORM = new Buff({
  name: "Denia: Breakdown Form",
  // Retagged in the first phase, before anything reads the type
  updateDebuffs: () => {
    if (!currentHit().mv || !spendsVoid()) return;
    typeOverride(Type.Liberation);
    addGain({ forte2: currentHit().forte2 });
  },
  applyStats: () => { if (spendsVoid()) addStat(Stat.MulMv, 50); },
});
const STAGE = {};
const BREAK = {};

const DARK_CORE = new Buff({
  name: "Denia: Dark Core", maxStacks: 5,
  // maxStacks is S3's cap, trimmed to 3 without it: only an enemy debuff's cap can be raised
  updateBuffs: () => {
    const over = stacksOf(DARK_CORE) - (isHeld(DN_S3) ? 5 : 3);
    if (over > 0) removeStack(DARK_CORE, over);
  },
  applyStats: () => { if (runningAction(Banish2)) addStat(Stat.MulMv, 150 * frozenStacks()); },
  afterHit: () => { if (runningAction(Banish2) && lastHit()) revokeCurrent(DARK_CORE); },
});

function deniaAction(id: string, def: { lays?: () => void; bullets?: BulletDef[]; [key: string]: unknown }): Action {
  const { lays, ...rest } = def;
  if (lays && rest.bullets) rest.bullets = laidBehind(rest.bullets, lays);
  return new Action(id, { element: Attribute.Fusion, scaling: Scaling.Atk, ...rest });
}
const laidBehind = (bullets: BulletDef[], lay: () => void): BulletDef[] => bullets.flatMap((b): BulletDef[] => [b, {
  hitFrame: b.hitFrame + 5, commitFrame: b.commitFrame ?? b.hitFrame, element: null, type: null, subtype: null,
    updateDebuffs: lay,
}]).sort((a, b) => a.hitFrame - b.hitFrame);
function laysEvery2s(skill: string, n: number): { lays: () => void } {
  const icd = new Buff({ name: `Denia: ${skill} (lay cooldown)`, duration: 60 * 2 });
  return {
    lays: () => {
      if (isHeld(icd)) return;
      applyCurrent(icd, 1);
      deniaLays(n);
    },
  };
}
const LAYS_BREAKDOWN_3 = laysEvery2s("Breakdown Form Stage 3", 1);
const LAYS_MIDAIR_3 = laysEvery2s("Mid-air Breakdown Form Stage 3", 1);

const BA1 = deniaAction("Basic - Stagecraft Form 1", { input: Input.Basic, castPosition: Position.Grounded,
  holds: STAGECRAFT_FORM, lacks: BREAKDOWN_FORM, ...STAGE, animFrames: 16, castPriority: 2, node: Node.Normal,
  cast: Cast.Basic, type: Type.Basic, bullets: [{ hitFrame: 9, commitFrame: 3, mv: 3269, energy: 69, concerto: 137,
  offtune: 2192, forte1: 4 }]});
const BA2 = deniaAction("Basic - Stagecraft Form 2", { input: Input.Basic, inputPriority: 1, after: [BA1],
  holds: STAGECRAFT_FORM, ...STAGE, animFrames: 33, castPriority: 2, node: Node.Normal, cast: Cast.Basic,
  type: Type.Basic, bullets: [
    { hitFrame: 16, commitFrame: 4, mv: 3018, energy: 64, concerto: 127, offtune: 2024, forte1: 4 },
    { hitFrame: 24, commitFrame: 4, mv: 3018, energy: 64, concerto: 127, offtune: 2024, forte1: 4 },
  ]});
const BA3 = deniaAction("Basic - Stagecraft Form 3", { ...laysEvery2s("Stagecraft Form Stage 3", 1), input: Input.Basic,
  inputPriority: 1, after: [BA2], holds: STAGECRAFT_FORM, ...STAGE, animFrames: 38, castPriority: 2, node: Node.Normal,
  cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 20, commitFrame: 4, mv: 2549, energy: 54, concerto: 107, offtune: 1710, forte1: 3 },
    { hitFrame: 29, commitFrame: 4, mv: 2549, energy: 54, concerto: 107, offtune: 1710, forte1: 3 },
    { hitFrame: 38, commitFrame: 4, mv: 2549, energy: 54, concerto: 107, offtune: 1710, forte1: 3 },
  ]});
const HA = deniaAction("Heavy - Stagecraft Form", { castStamina: -2000, input: Input.BasicHold, holds: STAGECRAFT_FORM,
  ...STAGE,
  animFrames: 94, castPriority: 2, node: Node.Normal, cast: Cast.Heavy, type: Type.Heavy, bullets: [
    { hitFrame: 42, mv: 8076, energy: 170, concerto: 339, offtune: 5416, forte1: 10 },
    { hitFrame: 54, commitFrame: 42, mv: 8076, energy: 170, concerto: 339, offtune: 5416, forte1: 10 },
  ]});
const MA = deniaAction("Mid-air - Stagecraft Form Plunge", { castStamina: -3000, input: Input.Basic,
  castPosition: Position.Midair,
  holds: STAGECRAFT_FORM, lacks: BREAKDOWN_FORM, endPosition: Position.Grounded, ...STAGE, animFrames: 41,
  animPriority: { 32: 2 }, castPriority: 4, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 22, mv: 2959, energy: 62, concerto: 124, offtune: 1984, forte1: 4 },
    { hitFrame: 37, mv: 4438, energy: 93, concerto: 186, offtune: 2976, forte1: 6 },
  ]});
const DC = deniaAction("Dodge Counter - Stagecraft Form 3", { inputPriority: 10, input: Input.Basic,
  after: [SUCCESSFUL_DODGE],
  holds: STAGECRAFT_FORM, ...STAGE, animFrames: 38, animPriority: { 33: 2 }, castPriority: 4, node: Node.Normal,
  cast: Cast.DodgeCounter, type: Type.Basic, bullets: [
    { hitFrame: 20, commitFrame: 4, mv: 4935, energy: 104, concerto: 207, offtune: 1710, forte1: 6 },
    { hitFrame: 29, commitFrame: 4, mv: 4935, energy: 104, concerto: 207, offtune: 1710, forte1: 6 },
    { hitFrame: 38, commitFrame: 4, mv: 4935, energy: 104, concerto: 207, offtune: 1710, forte1: 6 },
  ]});
const UHA = deniaAction("Heavy - Breakdown Form", { castStamina: -2000, input: Input.BasicHold,
  castPosition: Position.Grounded,
  holds: BREAKDOWN_FORM, ...BREAK, animFrames: 74, castPriority: 2, node: Node.Normal, cast: Cast.Heavy,
  type: Type.Heavy, bullets: [{ hitFrame: 63, mv: 13706, energy: 288, concerto: 575, offtune: 9192, forte2: 13 }],
  castForte1: -66});
const UMHA = deniaAction("Heavy - Breakdown Form (Mid-Air)", { castStamina: -3000, input: Input.BasicHold,
  castPosition: Position.Midair,
  holds: BREAKDOWN_FORM, endPosition: Position.Grounded, ...BREAK, animFrames: 48, animPriority: { 32: 2 },
  castPriority: 4, node: Node.Normal, cast: Cast.Basic, type: Type.Heavy, bullets: [
    { hitFrame: 22, mv: 2959, energy: 62, concerto: 124, offtune: 1984, forte2: 3 },
    { hitFrame: 34, mv: 4438, energy: 93, concerto: 186, offtune: 2976, forte2: 4 },
  ], castForte1: -37});
const UDC = deniaAction("Dodge Counter - Breakdown Form 3", { inputPriority: 10, ...LAYS_BREAKDOWN_3,
  input: Input.Basic,
  after: [SUCCESSFUL_DODGE], holds: BREAKDOWN_FORM, ...BREAK, animFrames: 36, animPriority: { 32: 2 }, castPriority: 2,
  node: Node.Normal, cast: Cast.DodgeCounter, type: Type.Basic, bullets: [{ hitFrame: 23, mv: 6239, energy: 131,
  concerto: 262, offtune: 4184, forte2: 6 }], castForte1: -30});
const UMDC = deniaAction("Dodge Counter - Breakdown Form 3 (Mid-Air)", { castStamina: -500, inputPriority: 10,
  ...LAYS_MIDAIR_3,
  input: Input.Basic,
  after: [SUCCESSFUL_DODGE], castPosition: Position.Midair, holds: BREAKDOWN_FORM, ...BREAK, animFrames: 36,
  animPriority: { 0: 4, 32: 2 }, castPriority: 4, node: Node.Normal, cast: Cast.DodgeCounter, type: Type.Basic,
  bullets: [{ hitFrame: 23, mv: 6239, energy: 131, concerto: 262, offtune: 4184, forte2: 6 }], castForte1: -30});

const Skill = deniaAction("Skill - Phantom Bubble", { input: Input.Skill, inputPriority: 2, holds: STAGECRAFT_FORM,
  ...STAGE, animFrames: 64, animPriority: { 60: 2 }, castPriority: 4, cooldown: 60 * 20, node: Node.Skill,
  cast: Cast.Skill, type: Type.Skill, bullets: [
    { hitFrame: 5, mv: 1742, energy: 4, concerto: 407, offtune: 1168 },
    { hitFrame: 14, commitFrame: 5, mv: 1742, energy: 4, concerto: 407, offtune: 1168 },
    { hitFrame: 23, commitFrame: 5, mv: 1742, energy: 4, concerto: 407, offtune: 1168 },
    { hitFrame: 32, commitFrame: 5, mv: 5225, energy: 10, concerto: 1219, offtune: 3504 },
  ], castForte1: 25});
const BECKON_CD = new Cooldown({ frames: 60 * 4 });
const Beckon = deniaAction("Skill - Beckon", { input: Input.Skill, holds: BREAKDOWN_FORM, ...BREAK, animFrames: 60,
  animPriority: { 45: 2 }, castPriority: 5, cooldown: BECKON_CD, node: Node.Skill, cast: Cast.Skill, type: Type.Skill,
  bullets: [
    { hitFrame: 0, mv: 3110, energy: 66, concerto: 131, offtune: 2086, forte2: 3 },
    { hitFrame: 9, commitFrame: 0, mv: 1452, energy: 31, concerto: 61, offtune: 974, forte2: 2 },
    { hitFrame: 24, commitFrame: 0, mv: 1452, energy: 31, concerto: 61, offtune: 974, forte2: 2 },
    { hitFrame: 39, commitFrame: 0, mv: 1452, energy: 31, concerto: 61, offtune: 974, forte2: 2 },
    { hitFrame: 54, commitFrame: 0, mv: 1452, energy: 31, concerto: 61, offtune: 974, forte2: 2 },
    { hitFrame: 69, commitFrame: 0, mv: 1452, energy: 31, concerto: 61, offtune: 974, forte2: 2 },
  ]});
const Banish1 = deniaAction("Skill - Banish 1", { input: Input.Skill, inputPriority: 1, holds: DARK_CORE,
  animFrames: 57, castPriority: 5, cooldown: BECKON_CD, node: Node.Skill, cast: Cast.Skill, type: Type.Skill,
    bullets: [
    { hitFrame: 28, commitFrame: 10, mv: 3468, energy: 73, concerto: 146, offtune: 2326 },
    { hitFrame: 35, commitFrame: 10, mv: 3468, energy: 73, concerto: 146, offtune: 2326 },
    { hitFrame: 42, commitFrame: 10, mv: 3468, energy: 73, concerto: 146, offtune: 2326 },
  ]});

const UBA1 = deniaAction("Basic - Breakdown Form 1", { input: Input.Basic, castPosition: Position.Grounded,
  holds: BREAKDOWN_FORM, ...BREAK, animFrames: 21, castPriority: 2, node: Node.Normal, cast: Cast.Basic,
  type: Type.Basic, bullets: [{ hitFrame: 13, mv: 3651, energy: 77, concerto: 153, offtune: 2448, forte2: 3 }],
  castForte1: -18});
const UBA2 = deniaAction("Basic - Breakdown Form 2", { input: Input.Basic, inputPriority: 1, after: [UBA1],
  holds: BREAKDOWN_FORM, ...BREAK, animFrames: 52, castPriority: 2, node: Node.Normal, cast: Cast.Basic,
  type: Type.Basic, bullets: [
    { hitFrame: 14, mv: 3751, energy: 79, concerto: 158, offtune: 2516, forte2: 4 },
    { hitFrame: 26, commitFrame: 14, mv: 1407, energy: 30, concerto: 59, offtune: 944, forte2: 2 },
    { hitFrame: 32, commitFrame: 14, mv: 1407, energy: 30, concerto: 59, offtune: 944, forte2: 2 },
    { hitFrame: 38, commitFrame: 14, mv: 1407, energy: 30, concerto: 59, offtune: 944, forte2: 2 },
    { hitFrame: 44, commitFrame: 14, mv: 1407, energy: 30, concerto: 59, offtune: 944, forte2: 2 },
  ], castForte1: -46});
const UBA3 = deniaAction("Basic - Breakdown Form 3", { ...LAYS_BREAKDOWN_3, input: Input.Basic, inputPriority: 1,
  after: [UBA2], holds: BREAKDOWN_FORM, ...BREAK, animFrames: 36, animPriority: { 32: 2 }, castPriority: 2,
  node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [{ hitFrame: 23, mv: 6239, energy: 131,
    concerto: 262,
  offtune: 4184, forte2: 6 }], castForte1: -30});
const UBA4 = deniaAction("Basic - Breakdown Form 4", { ...laysEvery2s("Breakdown Form Stage 4", 1), input: Input.Basic,
  inputPriority: 1, after: [UBA3, UDC, UMDC], holds: BREAKDOWN_FORM, ...BREAK, animFrames: 63, castPriority: 2,
  node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 14, mv: 3554, energy: 75, concerto: 149, offtune: 2384, forte2: 3 },
    { hitFrame: 36, commitFrame: 30, mv: 8292, energy: 174, concerto: 348, offtune: 5561, forte2: 8 },
  ], castForte1: -58});
const UMBA1 = deniaAction("Mid-air - Breakdown Form 1", { castStamina: -500, input: Input.Basic,
  castPosition: Position.Midair,
  holds: BREAKDOWN_FORM, ...BREAK, animFrames: 21, castPriority: 4, node: Node.Normal, cast: Cast.Basic,
  type: Type.Basic, bullets: [{ hitFrame: 13, mv: 3651, energy: 77, concerto: 153, offtune: 2448, forte2: 3 }],
  castForte1: -18});
const UMBA2 = deniaAction("Mid-air - Breakdown Form 2", { castStamina: -500, input: Input.Basic, inputPriority: 1,
  after: [UMBA1],
  castPosition: Position.Midair, holds: BREAKDOWN_FORM, ...BREAK, animFrames: 52, castPriority: 4, node: Node.Normal,
  cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 14, mv: 3751, energy: 79, concerto: 158, offtune: 2516, forte2: 4 },
    { hitFrame: 26, commitFrame: 14, mv: 1407, energy: 30, concerto: 59, offtune: 944, forte2: 2 },
    { hitFrame: 32, commitFrame: 14, mv: 1407, energy: 30, concerto: 59, offtune: 944, forte2: 2 },
    { hitFrame: 38, commitFrame: 14, mv: 1407, energy: 30, concerto: 59, offtune: 944, forte2: 2 },
    { hitFrame: 44, commitFrame: 14, mv: 1407, energy: 30, concerto: 59, offtune: 944, forte2: 2 },
  ], castForte1: -46});
const UMBA3 = deniaAction("Mid-air - Breakdown Form 3", { castStamina: -500, ...LAYS_MIDAIR_3, input: Input.Basic,
  inputPriority: 1,
  after: [UMBA2], castPosition: Position.Midair, holds: BREAKDOWN_FORM, ...BREAK, animFrames: 36, animPriority: { 0: 4,
  32: 4 }, castPriority: 4, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 23, mv: 6239, energy: 131, concerto: 262, offtune: 4184, forte2: 6 }], castForte1: -30});
const UMBA4 = deniaAction("Mid-air - Breakdown Form 4", { castStamina: -500,
  ...laysEvery2s("Mid-air Breakdown Form Stage 4", 1),
  input: Input.Basic, inputPriority: 1, after: [UMBA3, UDC, UMDC], castPosition: Position.Midair, holds: BREAKDOWN_FORM,
  ...BREAK, animFrames: 57, animPriority: { 44: 2 }, castPriority: 4, node: Node.Normal, cast: Cast.Basic,
  type: Type.Basic, bullets: [
    { hitFrame: 14, mv: 3554, energy: 75, concerto: 149, offtune: 2384, forte2: 3 },
    { hitFrame: 36, commitFrame: 30, mv: 8292, energy: 174, concerto: 348, offtune: 5561, forte2: 8 },
  ], castForte1: -58});
const Banish2 = deniaAction("Skill - Banish 2", { input: Input.Skill, inputPriority: 2, after: [Banish1],
  holds: BREAKDOWN_FORM, ...BREAK, animFrames: 71, animPriority: { 53: 2 }, castPriority: 5, cooldown: 30,
  node: Node.Skill, cast: Cast.Skill, type: Type.Liberation, bullets: [{ hitFrame: 23, commitFrame: 0, mv: 11201,
  energy: 235, concerto: 1470, offtune: 7512 }], castForte2: 40});

const Lib1 = deniaAction("Liberation - Final Act (Stagecraft)", { input: Input.Liberation, holds: STAGECRAFT_FORM,
  ...laysEvery2s("Final Act - Stagecraft Form", 2), ...STAGE,
  animFrames: 259, animPriority: { 255: 2 }, castPriority: 10, timestop: [0, 251], motionStop: [0, 251],
    cooldown: 60 * 25,
  node: Node.Liberation, cast: Cast.Liberation, type: Type.Liberation, bullets: [{ hitFrame: 257, commitFrame: 251,
    mv: 39762, offtune: 48000 }],
  castConcerto: 2000, castEnergy: -12500,
  updateBuffs: () => {
    revokeCurrent(ENTROPY_STAGECRAFT);
    applyCurrent(ENTROPY_BREAKDOWN);
    revokeCurrent(STAGECRAFT_FORM);
    applyCurrent(BREAKDOWN_FORM, 1);
  },
});
const Lib2 = deniaAction("Liberation - Final Act (Breakdown)", { ...laysEvery2s("Final Act - Breakdown Form", 2),
  ...BREAK, input: Input.Liberation, minForte2: 100, holds: BREAKDOWN_FORM,
  animFrames: 171, blocks: { swap: 160 }, timestop: [0, 131], motionStop: [0, 131], cooldown: 60 * 25,
    animPriority: { 163: 2 }, castPriority: 10,
  node: Node.Liberation, cast: Cast.Liberation, type: Type.Liberation, bullets: [
    {
      hitFrame: 104, commitFrame: 98, mv: 19881, energy: 750, offtune: 13132,
    },
    { hitFrame: 111, commitFrame: 98, mv: 19881, energy: 750, offtune: 13132 },
    { hitFrame: 118, commitFrame: 98, mv: 19881, energy: 750, offtune: 13132 },
    { hitFrame: 125, commitFrame: 98, mv: 19881, energy: 750, offtune: 13132 },
  ],
  castConcerto: 2000, resetForte1: true,
  updateBuffs: () => {
    applyCurrent(ENTROPY_STAGECRAFT);
    revokeCurrent(BREAKDOWN_FORM);
    applyCurrent(STAGECRAFT_FORM, 1);
    cancelHits(FIELDS);
    applyTeam(EROSION_SET, 1);
    queue(isHeld(DN_S4) ? ErosionFieldS4 : ErosionField);
  }, resetForte2: true
});
function erosionPulls(every: number, count: number): BulletDef[] {
  const out: BulletDef[] = [];
  for (let k = 0; k < count - 1; k++) out.push({ hitFrame: 158 + every * k, mv: 13633 });
  out.push({ hitFrame: 158 + every * (count - 1), mv: 13633, updateDebuffs: () => revokeTeam(EROSION_SET) });
  return laidBehind(out, FIELD_LAYS.lays);
}
const FIELD_LAYS = laysEvery2s("Erosion Field", 2);
const ErosionField = deniaAction("Forte - Erosion Field", {
  node: Node.Forte, type: Type.Liberation, bullets: erosionPulls(240, 8),
});
const ErosionFieldS4 = ErosionField.variant("Forte - Erosion Field", { bullets: erosionPulls(180, 11) });
ErosionFieldS4.formOf = ErosionField;
const FIELDS = new Set<Action>([ErosionField]);
const EROSION_SET = new Buff({ name: "Denia: Erosion Field" });

const Intro = deniaAction("Intro - It's Been A While!", { input: Input.Intro, lacks: BREAKDOWN_FORM,
  ...laysEvery2s("It's Been A While!", 2), endPosition: Position.Grounded, qteFrames: 25, ...STAGE,
  animFrames: 53, blocks: { swap: 47 }, animPriority: { 50: 2 }, castPriority: 11, motionStop: [5, 46],
  node: Node.Intro, cast: Cast.Intro, type: Type.Intro, bullets: [{ hitFrame: 28, mv: 10462, energy: 1000,
    offtune: 7016 }], castForte1: 25,
  updateBuffs: () => applyCurrent(DARK_CORE),
});
const BA4 = deniaAction("Basic - Stagecraft Form 4", { ...laysEvery2s("Stagecraft Form Stage 4", 1), input: Input.Basic,
  inputPriority: 1, after: [BA3, DC, Intro], holds: STAGECRAFT_FORM, ...STAGE, animFrames: 57, castPriority: 2,
  node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [{ hitFrame: 18, commitFrame: 0, mv: 12800,
  energy: 69, concerto: 537, offtune: 8584, forte1: 30 }]});
const EIntro = deniaAction("Intro - Knock Knock", { input: Input.Intro, holds: BREAKDOWN_FORM,
  ...laysEvery2s("Knock Knock", 2), endPosition: Position.Grounded, qteFrames: 38, ...BREAK,
  animFrames: 81, blocks: { swap: 75 }, animPriority: { 77: 2 }, castPriority: 11, motionStop: [5, 43],
  node: Node.Intro, cast: Cast.Intro, type: Type.Intro, bullets: [
    { hitFrame: 73, commitFrame: 49, mv: 5174, energy: 334, offtune: 3470 },
    { hitFrame: 80, commitFrame: 49, mv: 5174, energy: 334, offtune: 3470 },
    { hitFrame: 87, commitFrame: 49, mv: 5174, energy: 334, offtune: 3470 },
  ], castForte1: 25,
  updateBuffs: () => {
    revokeCurrent(ENTROPY_STAGECRAFT);
    applyCurrent(ENTROPY_BREAKDOWN);
    applyCurrent(DARK_CORE); 
  },
});
const Outro = deniaAction("Outro - Unfinished Lies", {
  animFrames: 0,
  cast: Cast.Outro, input: Input.SwapOut, minConcerto: 10000, castConcerto: -10000,
  updateBuffs: () => {
    if (isHeld(MODE_BURST)) applyTeam(UNFINISHED_LIES_BURST, 1);
    else queueQTE(UNFINISHED_LIES_STRAIN);
  }
});

function deniaLays(n: number): void {
  if (isHeld(MODE_BURST)) applyEnemy(FUSION_BURST, n);
  else if (isHeld(MODE_STRAIN)) applyStrain();
}

const DE_STRAIN_PAYOUT = strainPayout();

const MODE_BURST = new ResonanceMode({
  name: "Resonance Mode - Fusion Burst",
});
const MODE_STRAIN = new ResonanceMode({
  name: "Resonance Mode - Tune Strain",

  combatStart: () => {
    maxStackIncrease(TUNE_STRAIN_INTERFERED, 1); applyCurrent(DE_STRAIN_PAYOUT, 1);
    applyTeam(OFFTUNE_SURGE, 1);
    applyEnemy(TUNE_SHIFTABLE, 1);
  },
});

const OFFTUNE_SURGE = new Buff({
  name: "Resonance Mode - Tune Strain",
  hitGlobal: () => {
    if (!applied(TUNE_STRAIN_SHIFTING)) return;
    addGain({ directOfftune: ENEMY_MAX_OFFTUNE / 2 });
    if (isHeld(DN_S2)) asSource(DN_S2, () => addGain({ directOfftune: ENEMY_MAX_OFFTUNE / 2 }));
    // Not in afterHit: a Shifting laid by a hit that deals nothing never runs it
    revokeTeam(OFFTUNE_SURGE);
  },
});

// The cast has already paid its Void Particle when its hits land, so it is added back
const spendsVoid = (): boolean => {
  const press = currentCast();
  const paid = press.castForte[0]!;
  return paid < 0 && press.bullets.some((b) => b.forte2 > 0) && forte1() - paid > 0;
};

const ENTROPY_BREAKDOWN = new Buff({
  name: "Entropy Shift: Breakdown Form",
  duration: 60 * 12,
  stats: [[Stat.BonusAtk, 30]],

  updateBuffs: () => {
    if (isHeld(ENTROPY_STAGECRAFT) && !runningAction(Lib2)) revokeCurrent(ENTROPY_BREAKDOWN);
    if (isHeld(DN_S3) && runningAction(Lib2)) asSource(DN_S3, () => addGain({ concerto: 3000 }));
  },
});

const ENTROPY_STAGECRAFT = new Buff({
  name: "Entropy Shift: Stagecraft Form",
  duration: 60 * 30,
  tick: {
    every: 60,
    fire: () => {
      addGain({ forte1: 1 });
      if (isHeld(DN_S3)) asSource(DN_S3, () => addGain({ forte1: 3 }));
    },
  },
});

const DARK_CORE_REGEN = new Buff({
  name: "Denia: Dark Core (regen)",
  tick: {
    every: () => (isHeld(ENTROPY_BREAKDOWN) || isHeld(ENTROPY_STAGECRAFT) ? (isHeld(DN_S3) ? 60 * 6 : 60 * 12) : 0),
    fire: () => { if (stacksOf(DARK_CORE) < (isHeld(DN_S3) ? 5 : 3)) applyCurrent(DARK_CORE, 1); },
  },
});

const ETCHED_COLORS_BURST = new Buff({
  name: "Inherent: Etched Colors (burst)",
  stats: [[Stat.DmgBonus, 30, Attribute.Fusion]],
});

const ETCHED_COLORS_STRAIN = new Buff({
  name: "Inherent: Etched Colors (strain)",
  convertStats: () => {
    addStat(Stat.TBB, 10 + Math.min(40, Math.max(0, 8 * (getStat(Stat.OfftuneBuildup) - 100) / 10)));
  },
});

const DN_INHERENT_2 = new Inherent({
  name: "Inherent: Etched Colors",
  updateBuffs: () => {
    if (runningAction(Lib1) || runningAction(EIntro)) applyTeam(isHeld(MODE_BURST) ? ETCHED_COLORS_BURST
      : ETCHED_COLORS_STRAIN, 1);
  },
});

const UNFINISHED_LIES_BURST = new Buff({
  name: "Denia: Outro (burst)",
  duration: 60 * 30,
  stats: [[Stat.Amp, 60, Subtype.FusionBurst]],
});

const UNFINISHED_LIES_STRAIN: Buff = new Buff({
  name: "Denia: Outro (strain)", duration: 60 * 16,
  stats: [[Stat.Amp, 15]],
  updateBuffs: () => {
    if (!isHeld(UNFINISHED_LIES_SHIFTING)) return;
    revokeCurrent(UNFINISHED_LIES_STRAIN);
    applyCurrent(UNFINISHED_LIES_SHIFTING, 1);
  },
  hitGlobal: () => {
    if (!appliedByMe(TUNE_STRAIN_SHIFTING)) return;
    revokeCurrent(UNFINISHED_LIES_STRAIN);
    applyCurrent(UNFINISHED_LIES_SHIFTING, 1);
  },
  lostOnSwap: true,
});
const UNFINISHED_LIES_SHIFTING: Buff = new Buff({
  name: "Denia: Outro (shifting)", duration: 60 * 16,
  stats: [[Stat.Amp, 40]],
  grants: [{ on: onApplied(TUNE_STRAIN_SHIFTING) }],
  lostOnSwap: true,
});

const DN_S1 = new Sequence({
  name: "Denia S1: Silent Glows in a Dimlit Dream",
  stats: [[Stat.CritDmg, 30]],
  combatStart: () => applyCurrent(ENTROPY_STAGECRAFT, 1),
});

const TIDES_BURST = new Buff({
  name: "Denia S2: Tossed in the Tides of Reality (burst)",
  duration: 60 * 15,
  stats: [[Stat.DmgBonus, 50, Attribute.Fusion]],
});
const DEGENERATE_VOIDMATTER = new Buff({
  name: "Denia S2: Degenerate Voidmatter", maxStacks: 10, duration: 60 * 15,
  stats: [[Stat.ResIgnore, 1, Attribute.Fusion]], perStack: true,
});
const TIDES_STRAIN = new Buff({
  name: "Denia S2: Tossed in the Tides of Reality (strain)",
  duration: 60 * 15,
  stats: [[Stat.TBB, 20]],
});
const DN_S2 = new Sequence({
  name: "Denia S2: Tossed in the Tides of Reality",
  hitGlobal: () => {
    const acting = currentTeam().slot;
    if (!isHeld(MODE_BURST)) {
      if (acting.resonator && appliedByMember(TUNE_STRAIN_SHIFTING, acting)) addBuff(acting.resonator, TIDES_STRAIN, 1);
      return;
    }
    if (acting.resonator && appliedByMember(FUSION_BURST, acting)) addBuff(acting.resonator, TIDES_BURST, 1);
    if (isType(Subtype.FusionBurst)) applyCurrent(DEGENERATE_VOIDMATTER, 1);
  },
  applyStats: () => { if (runningAction(Banish1) || runningAction(Banish2)) addStat(Stat.MulMv, 40); },
});

const DN_S3 = new Sequence({
  name: "Denia S3: Through Dark and Wind, the Erlking Follows",
  combatStart: () => { applyCurrent(DARK_CORE, 5); setForte1(100); },
  updateDebuffs: () => {
    if ((runningAction(BA4) || runningAction(Skill)) && currentHit().mv && stacksOf(DARK_CORE) >= 5)
      typeOverride(Type.Liberation);
  },
  applyStats: () => {
    if (runningAction(Lib2)) addStat(Stat.MulMv, 80);
    if ((runningBullet(BA4, 0) || runningBullet(Skill, -1)) && stacksOf(DARK_CORE) >= 5) addStat(Stat.AddMv, 120000);
  },
  afterHit: () => {
    if ((runningAction(BA4) || runningAction(Skill)) && lastHit() && stacksOf(DARK_CORE) >= 5) revokeCurrent(DARK_CORE);
  },
});

const DN_S4 = new Sequence({ name: "Denia S4: From the Far Beyond, to the Far Beyond" });

const DN_S5 = new Sequence({
  name: "Denia S5: If Lies Patch Up a Heart",
  applyStats: () => { if (runningAction(Lib1)) addStat(Stat.DmgBonus, 100); },
});

const erosionStanding = (): boolean => stacksOfTeam(EROSION_SET) > 0;

const DN_S6_STRAIN_COOLDOWN = new Debuff({ duration: 60 * 3 });
// In updateDebuffs, ahead of the break converting Shifting: the game checks the target as
// the hit found it
const DN_S6_STRAIN = new Buff({
  updateDebuffs: () => {
    if (!hitting() || !isType(Type.Break) || !currentHit().mv) return;
    if (!stacksOfEnemy(TUNE_STRAIN_SHIFTING) || stacksOfEnemy(DN_S6_STRAIN_COOLDOWN)) return;
    applyEnemy(DN_S6_STRAIN_COOLDOWN, 1);
    applyEnemy(TUNE_STRAIN_INTERFERED, 1);
  },
});
const DN_S6 = new Sequence({
  name: "Denia S6: May You Find Your Sun in the Silence",
  combatStart: () => applyTeam(DN_S6_STRAIN, 1),
  applyStats: () => {
    if (isHeld(MODE_BURST) && isType(Subtype.FusionBurst) && erosionStanding()) addStat(Stat.MulMv, 200);
    if (!isHeld(ENTROPY_BREAKDOWN) && !isHeld(ENTROPY_STAGECRAFT)) return;
    addStat(Stat.BonusAtk, 60);
    addStat(Stat.DmgBonus, 60, Attribute.Fusion);
  },
  updateDebuffs: () => {
    if (!isHeld(MODE_BURST) || !runningAction(ErosionField) || !currentHit().mv) return;
    queue(FUSION_BURST_ACTIONS[currentTeam().enemyMax(FUSION_BURST)]!);
  },
});

const DN_SEQUENCES = [DN_S1, DN_S2, DN_S3, DN_S4, DN_S5, DN_S6];

const DN_INHERENT_1 = new Inherent({
  name: "Inherent: Vestiges of Falsehood",
  combatStart: () => {
    applyCurrent(DARK_CORE, 2);
    setForte1(20);
  },
});

const DENIA_TALENTS = new Talent({
  name: "Denia: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.CritDmg, 16]],
});

const DENIA_RESONATOR = new Resonator({
  id: 1211,
  body: Body.FemaleMS,
  release: 3.35,
  name: "Denia",
  talent: DENIA_TALENTS,
  inherent1: DN_INHERENT_1,
  inherent2: DN_INHERENT_2,
  element: Attribute.Fusion,
  weapon: WeaponType.Rectifier,
  color: "#ecabe3",
  actions: [BA1, BA1.swapIn(), BA2, BA3, BA4, HA, MA, MA.swapIn(), DC, UBA1, UBA1.swapIn(), UBA2, UBA3, UBA4, UMBA1,
    UMBA1.swapIn(), UMBA2, UMBA3, UMBA4, UHA, UMHA, UDC, UMDC, Skill, Beckon, Banish1, Banish2,
    Banish2.onInput(Input.Basic), Lib1, Lib2, Intro, EIntro, Outro],
  maxEnergy: 12500,
  maxForte1: 100,
  maxForte2: 100,
  combatStart: () => {
    applyCurrent(STAGECRAFT_FORM, 1);
    applyCurrent(DARK_CORE_REGEN, 1);
  },

  stats: [
    [Stat.BaseHp, 11025], [Stat.BaseAtk, 425], [Stat.BaseDef, 1148.8868],
    [Stat.TBB, 10],
  ],
});

const UBA1234 = new ActionGroup("Basic - Breakdown Form 1234", [UBA1, UBA2, UBA3, UBA4]);
const UBA12 = new ActionGroup("Basic - Breakdown Form 12", [UBA1, UBA2]);
const UMBA1234 = new ActionGroup("Mid-air - Breakdown Form 1234", [UMBA1, UMBA2, UMBA3, UMBA4]);
const UMBA12 = new ActionGroup("Mid-air - Breakdown Form 12", [UMBA1, UMBA2]);
const USkill12 = new ActionGroup("Skill - Banish 12", [Banish1, Banish2]);

const DN_ROTATION_BURST = new Rotation([
  SWAPIN, BA1, Skill, Lib1,
  UBA12.jump(), UMBA1234,
  USkill12, Lib2,
  TRICKSTER, LIONESS_OF_GLORY, SIGILLUM, VOIDWING_MOTH.insta(), HYVATIA, Outro,

  Intro, BA4, Skill, Lib1,
  UBA1234,
  USkill12, Lib2,
  TRICKSTER, LIONESS_OF_GLORY, SIGILLUM, VOIDWING_MOTH.insta(), HYVATIA, Outro,
]);

const DN_ROTATION_BURST_S3 = new Rotation([
  SWAPIN, BA1, BA2,
  Intro, Lib1,
  UBA1234,
  USkill12, Lib2,
  TRICKSTER, LIONESS_OF_GLORY, SIGILLUM, VOIDWING_MOTH.insta(), HYVATIA, Outro,
]);

const DN_ROTATION_BURST_6s = new Rotation([
  SWAPIN, BA1, Skill, Lib1,
  UBA1234, UBA1234,
  USkill12, Lib2,
  TRICKSTER, LIONESS_OF_GLORY, SIGILLUM,Outro,

  Intro, BA4, Skill, Lib1,
  UBA1234, UBA1234,
  USkill12, Lib2,
  TRICKSTER, LIONESS_OF_GLORY, SIGILLUM,  Outro,
]);

const DN_ROTATION_BURST_6s_S3 = new Rotation([
  SWAPIN, BA1, BA2,
  Intro, Lib1,
  UBA1234, UBA1234,
  USkill12, Lib2,
  TRICKSTER, LIONESS_OF_GLORY, SIGILLUM, Outro,
]);

const DN_BURST_ECHOES = new Echoes({
  sets: [
    new EchoLoadout(TRICKSTER_MAINSLOT, CHROMATIC_FOAM_5PC),
    new EchoLoadout(LIONESS_OF_GLORY_MAINSLOT, CLAWPRINT_5PC),
    new EchoLoadout(SIGILLUM_MAINSLOT, TRAILBLAZING_STAR_5PC),
  ],
  mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Fusion3,
    Mainstat.ATK1),
  substats: substats(Substat.CritDmg, Substat.CritRate, Substat.Liberation, Substat.AtkPct, Substat.FlatAtk,
    Substat.Basic),
  highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Liberation, Substat.FlatAtk,
    Substat.Skill, Substat.Basic),
});
export const DENIA_BURST = new Loadout({
  id: 12111,
  resonator: DENIA_RESONATOR,
  weapons: [FORGED_DWARF_STAR, COSMIC_RIPPLES, NEW_STD_RECTIFIER, STRINGMASTER, AUGMENT],
  echoes: DN_BURST_ECHOES,
  rotation: { 0: DN_ROTATION_BURST, 3: DN_ROTATION_BURST_S3 },
  sequences: DN_SEQUENCES,
  mode: MODE_BURST,
});

export const DENIA_6s = new Loadout({
  id: 12113,
  resonator: DENIA_RESONATOR,
  weapons: [FORGED_DWARF_STAR, COSMIC_RIPPLES, NEW_STD_RECTIFIER, STRINGMASTER, AUGMENT],
  echoes: DN_BURST_ECHOES,
  rotation: { 0: DN_ROTATION_BURST_6s, 3: DN_ROTATION_BURST_6s_S3 },
  sequences: DN_SEQUENCES,
  mode: MODE_BURST,
});

const DN_ROTATION_STRAIN = new Rotation([
  SWAPIN, BA1, Skill, Lib1,
  UBA12.dash(), UBA12.jump(), UMBA12,
  USkill12, Lib2,
  TRICKSTER, LIONESS_OF_GLORY, SIGILLUM, VOIDWING_MOTH.insta(), HYVATIA, Outro,

  Intro, BA4, Skill, Lib1,
  UBA12.jump(), UMBA12,
  USkill12, Lib2,
  TRICKSTER, LIONESS_OF_GLORY, SIGILLUM, VOIDWING_MOTH.insta(), HYVATIA, Outro,
]);

const DN_ROTATION_STRAIN_S3 = new Rotation([
  SWAPIN, BA1,
  Intro, Lib1,
  UBA12.jump(), UMBA12,
  USkill12, Lib2,
  TRICKSTER, LIONESS_OF_GLORY, SIGILLUM, VOIDWING_MOTH.insta(), HYVATIA, Outro,
]);

export const DENIA_STRAIN = new Loadout({
  id: 12112,
  resonator: DENIA_RESONATOR,
  weapons: [FORGED_DWARF_STAR, COSMIC_RIPPLES, NEW_STD_RECTIFIER, STRINGMASTER, AUGMENT],
  echoes: new Echoes({
    sets: [
    new EchoLoadout(VOIDWING_MOTH_MAINSLOT, REEL_5PC).requires(AEMEATH_RESONATOR, LUUK_RESONATOR, QINGXIAO_RESONATOR),
    new EchoLoadout(HYVATIA_MAINSLOT, NEONLIGHT_LEAP_5PC),
  ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Fusion3,
      Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.Liberation, Substat.AtkPct, Substat.FlatAtk,
      Substat.Basic),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.Liberation, Substat.AtkPct, Substat.FlatAtk,
      Substat.Skill, Substat.Basic),
  }),
  rotation: { 0: DN_ROTATION_STRAIN, 3: DN_ROTATION_STRAIN_S3 },
  sequences: DN_SEQUENCES,
  mode: MODE_STRAIN,
  useAltIcon: true,
});
