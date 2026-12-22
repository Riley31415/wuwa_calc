import { Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Debuff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { applied, currentCast, currentHit, onAction, runningAction, isType, currentTeam, appliedByMember, runningAnyOf, queue, applyCurrent, applyTeam, applyEnemy, maxStackIncrease, revokeCurrent, revokeTeam, stacksOfEnemy, stacksOf, isHeld, addBuff, forte1, addGain, addStat, frozenStacks, getStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { SWAP, ActionGroup, Action, SUCCESSFUL_DODGE, JUMP } from "../../engine/def/action.js";
import { START, START_LAST } from "../../engine/def/markers.js";
import { applyStrain, TUNE_BREAK, TUNE_STRAIN_SHIFTING, TUNE_STRAIN_INTERFERED, TUNE_SHIFTABLE, strainPayout, tuneBreak } from "../../engine/def/tunebreak.js";
import { GLINT_OF_CLOUDS, RED_SPRING } from "../../weapons/sword.js";
import { EMERALD_OF_GENESIS, NEW_STD_SWORD } from "../../weapons/standard.js";
import { LUMINGLOSS, FEATHER_EDGE } from "../../weapons/battlepass.js";
import { CALAMITY_EFFIGY_MAINSLOT, HEART_OF_EVILS_PURGE_5PC, CALAMITY_EFFIGY } from "../../echoes/mengzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { NM_KELPIE_MAINSLOT, WINDWARD_5PC } from "../../echoes/rinascita.js";
import { CARTETHYIA_RESONATOR } from "./cartethyia.js";
import { CIACCONA_RESONATOR } from "./ciaccona.js";
import { ROVER_AERO_RESONATOR } from "./rover_aero.js";

function qxAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Aero, scaling: Scaling.Atk, ...def });
}

const EPHEMERAL = new Buff({ name: "Qingxiao: Ephemeral Transcendence" });

const ASCENDANT_WINDOW = new Buff({
  name: "Qingxiao: Severing Note: Ascendant Ready",
  updateBuffs: () => {
    if (!(runningAction(BA2) || runningAction(BA3) || runningAction(DC))) revokeCurrent(ASCENDANT_WINDOW);
  },
});

const BA1 = qxAction("Basic - Stringblade 1", { input: Input.Basic, castPosition: Position.Grounded, lacks: EPHEMERAL,
  animFrames: 29, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 15, mv: 3013, energy: 55, concerto: 109, offtune: 1732, forte1: 487 },
    { hitFrame: 22, mv: 3013, energy: 55, concerto: 109, offtune: 1732, forte1: 487 },
  ]});
const BA2 = qxAction("Basic - Stringblade 2", { input: Input.Basic, inputPriority: 1, after: [BA1], animFrames: 37,
  castPriority: 2, updateBuffs: () => applyCurrent(ASCENDANT_WINDOW, 1), node: Node.Normal, cast: Cast.Basic,
  type: Type.Basic, bullets: [
    { hitFrame: 12, mv: 3709, energy: 67, concerto: 134, offtune: 2132, forte2: 356 },
    { hitFrame: 28, mv: 3709, energy: 67, concerto: 134, offtune: 2132, forte2: 356 },
  ]});
const MA1 = qxAction("Mid-air - Stringblade 1", { input: Input.Basic, castPosition: Position.Midair, animFrames: 42,
  castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 0, mv: 724, energy: 13, concerto: 26, offtune: 416, forte2: 70 },
    { hitFrame: 6, commitFrame: 0, mv: 724, energy: 13, concerto: 26, offtune: 416, forte2: 70 },
    { hitFrame: 12, commitFrame: 0, mv: 724, energy: 13, concerto: 26, offtune: 416, forte2: 70 },
    { hitFrame: 18, commitFrame: 0, mv: 724, energy: 13, concerto: 26, offtune: 416, forte2: 70 },
    { hitFrame: 24, commitFrame: 0, mv: 724, energy: 13, concerto: 26, offtune: 416, forte2: 70 },
    { hitFrame: 30, commitFrame: 0, mv: 5428, energy: 98, concerto: 195, offtune: 3120, forte2: 521 },
  ]});
const MA2 = qxAction("Mid-air - Stringblade 2", { input: Input.Basic, inputPriority: 1, after: [MA1],
  castPosition: Position.Midair, animFrames: 45, castPriority: 2, node: Node.Normal, cast: Cast.Basic,
    type: Type.Basic,
  bullets: [
    { hitFrame: 12, mv: 4489, energy: 81, concerto: 162, offtune: 2580, forte2: 431 },
    { hitFrame: 18, mv: 2245, energy: 41, concerto: 81, offtune: 1290, forte2: 216 },
    { hitFrame: 23, mv: 2245, energy: 41, concerto: 81, offtune: 1290, forte2: 216 },
  ]});
const MA3 = qxAction("Mid-air - Stringblade 3", { input: Input.Basic, inputPriority: 1, after: [MA2],
  castPosition: Position.Midair,
  endPosition: Position.Grounded, animFrames: 86, animPriority: { 68: 2 }, castPriority: 2, node: Node.Normal,
  cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 18, mv: 1114, energy: 20, concerto: 40, offtune: 640, forte2: 107 },
    { hitFrame: 24, commitFrame: 18, mv: 1114, energy: 20, concerto: 40, offtune: 640, forte2: 107 },
    { hitFrame: 30, commitFrame: 18, mv: 1114, energy: 20, concerto: 40, offtune: 640, forte2: 107 },
    { hitFrame: 36, commitFrame: 18, mv: 1114, energy: 20, concerto: 40, offtune: 640, forte2: 107 },
    { hitFrame: 42, commitFrame: 18, mv: 1114, energy: 20, concerto: 40, offtune: 640, forte2: 107 },
    { hitFrame: 70, mv: 8351, energy: 150, concerto: 300, offtune: 4800, forte2: 802 },
  ]});
const MA3Skill = MA3.variant("Mid-air - Stringblade 3 (Skill)", { input: Input.Skill, inputPriority: 0, castPriority: 4,
  castPosition: Position.Midair });
const Plunge = qxAction("Mid-air - Plunging Attack", { castStamina: -3000, input: Input.Jump,
  castPosition: Position.Midair,
  endPosition: Position.Grounded, animFrames: 63, castPriority: 2, node: Node.Normal, cast: Cast.Basic,
  type: Type.Basic, bullets: [{ hitFrame: 39, mv: 8629, energy: 155, concerto: 310, offtune: 4960 }]});
const BA3 = qxAction("Basic - Stringblade 3", { input: Input.Basic, inputPriority: 1, after: [BA2, MA3, MA3Skill,
  Plunge,
  TUNE_BREAK], animFrames: 48, castPriority: 2, updateBuffs: () => applyCurrent(ASCENDANT_WINDOW, 1), node: Node.Normal,
  cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 6, mv: 2436, energy: 44, concerto: 88, offtune: 1400, forte2: 234 },
    { hitFrame: 12, mv: 2436, energy: 44, concerto: 88, offtune: 1400, forte2: 234 },
    { hitFrame: 18, mv: 2436, energy: 44, concerto: 88, offtune: 1400, forte2: 234 },
    { hitFrame: 20, mv: 2436, energy: 44, concerto: 88, offtune: 1400, forte2: 234 },
  ]});
const DC = qxAction("Dodge Counter - Stringblade", { inputPriority: 10, input: Input.Basic, after: [SUCCESSFUL_DODGE],
  animFrames: 48,
  castPriority: 2, updateBuffs: () => applyCurrent(ASCENDANT_WINDOW, 1), node: Node.Normal, cast: Cast.DodgeCounter,
  type: Type.Basic, bullets: [
    { hitFrame: 6, mv: 4523, energy: 82, concerto: 163, offtune: 2600, forte2: 434 },
    { hitFrame: 12, mv: 4523, energy: 82, concerto: 163, offtune: 2600, forte2: 434 },
    { hitFrame: 18, mv: 4523, energy: 82, concerto: 163, offtune: 2600, forte2: 434 },
    { hitFrame: 20, mv: 4523, energy: 82, concerto: 163, offtune: 2600, forte2: 434 },
  ]});

const HA = qxAction("Heavy - Stringblade", { castStamina: -3000, endPosition: Position.Midair, input: Input.BasicHold,
  minForte1: 10000,
  minForte2: 10000,
  animFrames: 137, animPriority: { 137: 0 }, castPriority: 4, blocks: { swap: 126 },
  node: Node.Normal, cast: Cast.Heavy, type: Type.Heavy, bullets: [
    { hitFrame: 26, mv: 1462, energy: 18, concerto: 35, offtune: 560 },
    { hitFrame: 35, mv: 1462, energy: 18, concerto: 35, offtune: 560 },
    { hitFrame: 43, mv: 2192, energy: 27, concerto: 53, offtune: 840 },
    { hitFrame: 44, mv: 1462, energy: 18, concerto: 35, offtune: 560 },
    { hitFrame: 52, mv: 2192, energy: 27, concerto: 53, offtune: 840 },
    { hitFrame: 54, mv: 2192, energy: 27, concerto: 53, offtune: 840 },
    { hitFrame: 61, mv: 2192, energy: 27, concerto: 53, offtune: 840 },
    { hitFrame: 63, mv: 2192, energy: 27, concerto: 53, offtune: 840 },
    { hitFrame: 72, mv: 2192, energy: 27, concerto: 53, offtune: 840 },
    { hitFrame: 109, mv: 26303, energy: 315, concerto: 630, offtune: 10080, updateDebuffs: () => stringbladeMindlock(),
      hitGlobal: () => stringbladeBanks() },
  ], castForte1: -10000, castForte2: -10000,
  updateBuffs: () => applyCurrent(EPHEMERAL, 1),
});

const Skill = qxAction("Skill - Severing Note: Judgement", { input: Input.Skill, castPosition: Position.Grounded,
  animFrames: 81, castPriority: 5, cooldown: 60 * 20, node: Node.Skill, cast: Cast.Skill, type: Type.Skill, bullets: [
    { hitFrame: 4, mv: 2088, energy: 38, concerto: 75, offtune: 1200 },
    { hitFrame: 13, mv: 2088, energy: 38, concerto: 75, offtune: 1200 },
    { hitFrame: 72, mv: 9742, energy: 175, concerto: 350, offtune: 5600 },
    { hitFrame: 80, element: null, type: null, subtype: null, forte1: 4500 },
  ]});
const BA4 = qxAction("Basic - Stringblade 4", { input: Input.Basic, inputPriority: 1, after: [BA3, DC, Skill],
  animFrames: 52, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 17, mv: 8673, energy: 156, concerto: 312, offtune: 4986, forte1: 1402 },
    { hitFrame: 32, mv: 543, energy: 10, concerto: 20, offtune: 312, forte1: 88 },
    { hitFrame: 36, mv: 543, energy: 10, concerto: 20, offtune: 312, forte1: 88 },
    { hitFrame: 39, mv: 543, energy: 10, concerto: 20, offtune: 312, forte1: 88 },
    { hitFrame: 42, mv: 543, energy: 10, concerto: 20, offtune: 312, forte1: 88 },
  ]});
const Ascendant = qxAction("Skill - Severing Note: Ascendant", { input: Input.Skill, inputPriority: 1,
  after: [BA2, BA3, DC], castPosition: Position.Grounded, holds: ASCENDANT_WINDOW, endPosition: Position.Midair,
  animFrames: 64, animPriority: { 49: 0 }, castPriority: 5, node: Node.Skill, cast: Cast.Skill, type: Type.Skill,
  bullets: [
    { hitFrame: 16, mv: 3313, energy: 60, concerto: 119, offtune: 1904, forte2: 318 },
    { hitFrame: 16, mv: 2840, energy: 51, concerto: 102, offtune: 1632, forte2: 273 },
    { hitFrame: 25, commitFrame: 16, mv: 3313, energy: 60, concerto: 119, offtune: 1904, forte2: 318 },
  ]});

const FBA1 = qxAction("Basic - Ephemeral Transcendence 1", { input: Input.Basic, inputPriority: 2, holds: EPHEMERAL,
  endPosition: Position.Midair, animFrames: 40, castPriority: 2, node: Node.Forte, cast: Cast.Basic, type: Type.Basic,
  bullets: [
    { hitFrame: 12, mv: 4489, energy: 81, concerto: 162, offtune: 2580, forte1: 1022 },
    { hitFrame: 16, mv: 2245, energy: 41, concerto: 81, offtune: 1290, forte1: 511 },
    { hitFrame: 19, mv: 2245, energy: 41, concerto: 81, offtune: 1290, forte1: 511 },
  ],
  applyStats: () => { if (forte1() < 10000) addStat(Stat.MulMv, 100); }
});
const FBA2 = qxAction("Basic - Ephemeral Transcendence 2", { input: Input.Basic, inputPriority: 3, after: [FBA1],
  holds: EPHEMERAL, endPosition: Position.Midair, animFrames: 58, castPriority: 2, node: Node.Forte, cast: Cast.Basic,
  type: Type.Basic, bullets: [
    { hitFrame: 14, mv: 2311, energy: 42, concerto: 83, offtune: 1328, forte1: 527 },
    { hitFrame: 17, mv: 2311, energy: 42, concerto: 83, offtune: 1328, forte1: 527 },
    { hitFrame: 20, mv: 2311, energy: 42, concerto: 83, offtune: 1328, forte1: 527 },
    { hitFrame: 26, mv: 2311, energy: 42, concerto: 83, offtune: 1328, forte1: 527 },
    { hitFrame: 29, mv: 2311, energy: 42, concerto: 83, offtune: 1328, forte1: 527 },
  ],
applyStats: () => { if (forte1() < 10000) addStat(Stat.MulMv, 100); }
});
const FBA3 = qxAction("Basic - Ephemeral Transcendence 3", { input: Input.Basic, inputPriority: 3, after: [FBA2],
  holds: EPHEMERAL, endPosition: Position.Midair, animFrames: 57, castPriority: 2, node: Node.Forte, cast: Cast.Basic,
  type: Type.Basic, bullets: [
    { hitFrame: 10, mv: 2088, energy: 38, concerto: 75, offtune: 1200, forte1: 476 },
    { hitFrame: 20, mv: 3132, energy: 57, concerto: 113, offtune: 1800, forte1: 714 },
    { hitFrame: 30, mv: 2088, energy: 38, concerto: 75, offtune: 1200, forte1: 476 },
    { hitFrame: 40, mv: 3132, energy: 57, concerto: 113, offtune: 1800, forte1: 714 },
    { hitFrame: 50, mv: 2088, energy: 38, concerto: 75, offtune: 1200, forte1: 476 },
  ],
applyStats: () => { if (forte1() < 10000) addStat(Stat.MulMv, 100); }
});
const FBA4 = qxAction("Basic - Ephemeral Transcendence 4", { input: Input.Basic, inputPriority: 3, after: [FBA3],
  holds: EPHEMERAL, endPosition: Position.Midair, animFrames: 87, castPriority: 2, node: Node.Forte, cast: Cast.Basic,
  type: Type.Basic, bullets: [
    { hitFrame: 10, mv: 1810, energy: 33, concerto: 65, offtune: 1040, forte1: 412 },
    { hitFrame: 23, mv: 1810, energy: 33, concerto: 65, offtune: 1040, forte1: 412 },
    { hitFrame: 32, mv: 1810, energy: 33, concerto: 65, offtune: 1040, forte1: 412 },
    { hitFrame: 43, mv: 1810, energy: 33, concerto: 65, offtune: 1040, forte1: 412 },
    { hitFrame: 61, mv: 10856, energy: 195, concerto: 390, offtune: 6240, forte1: 2472 },
  ],
applyStats: () => { if (forte1() < 10000) addStat(Stat.MulMv, 100); }
});
const FDC = qxAction("Dodge Counter - Ephemeral Transcendence", { input: Input.Basic, inputPriority: 11,
  after: [SUCCESSFUL_DODGE], holds: EPHEMERAL, endPosition: Position.Midair, animFrames: 87, castPriority: 2,
  node: Node.Forte, cast: Cast.DodgeCounter, type: Type.Basic, bullets: [
    { hitFrame: 10, mv: 2645, energy: 48, concerto: 95, offtune: 1520, forte1: 603 },
    { hitFrame: 23, mv: 2645, energy: 48, concerto: 95, offtune: 1520, forte1: 603 },
    { hitFrame: 32, mv: 2645, energy: 48, concerto: 95, offtune: 1520, forte1: 603 },
    { hitFrame: 43, mv: 2645, energy: 48, concerto: 95, offtune: 1520, forte1: 603 },
    { hitFrame: 61, mv: 15866, energy: 285, concerto: 570, offtune: 9120, forte1: 3614 },
  ],
applyStats: () => { if (forte1() < 10000) addStat(Stat.MulMv, 100); }
});
const FHA = qxAction("Forte Heavy - Heaven's Reckoning", { endPosition: Position.Midair, input: Input.BasicHold,
  minForte1: 10000, holds: EPHEMERAL,
  animFrames: 180, castPriority: 6, blocks: { swap: 180 }, timestop: [0, 180], motionStop: [0, 180],
  node: Node.Forte, cast: Cast.Heavy, type: Type.Heavy, bullets: [
    { hitFrame: 32, mv: 2784, energy: 92, offtune: 320 },
    { hitFrame: 44, mv: 2784, energy: 92, offtune: 320 },
    { hitFrame: 47, mv: 2784, energy: 92, offtune: 320 },
    { hitFrame: 58, mv: 2784, energy: 92, offtune: 320 },
    { hitFrame: 60, mv: 2784, energy: 92, offtune: 320 },
    { hitFrame: 72, mv: 2784, energy: 92, offtune: 320 },
    { hitFrame: 83, mv: 2784, energy: 92, offtune: 320 },
    { hitFrame: 90, mv: 2784, energy: 92, offtune: 320 },
    { hitFrame: 102, mv: 2784, energy: 92, offtune: 320 },
    { hitFrame: 119, mv: 44534, energy: 1472, offtune: 5120 },
  ], castConcerto: 2500, castForte1: -10000,
  updateBuffs: () => {
    revokeCurrent(HEAVENS_CLARITY);
    revokeCurrent(EPHEMERAL);
  },
  resetForte2: true,
});

const Liberation = qxAction("Liberation - Billows Beneath Heaven", {
  input: Input.Liberation, endPosition: Position.Grounded, animFrames: 300, castPriority: 10, timestop: [0, 300],
    motionStop: [0, 300],
    cooldown: 60 * 25,
  node: Node.Liberation, cast: Cast.Liberation, type: Type.Liberation, bullets: [
    { hitFrame: 140, mv: 3341, offtune: 160 },
    { hitFrame: 146, commitFrame: 140, mv: 3341, offtune: 160 },
    { hitFrame: 152, commitFrame: 140, mv: 3341, offtune: 160 },
    { hitFrame: 158, commitFrame: 140, mv: 3341, offtune: 160 },
    { hitFrame: 164, commitFrame: 140, mv: 3341, offtune: 160 },
    { hitFrame: 170, commitFrame: 140, mv: 3341, offtune: 160 },
    { hitFrame: 176, commitFrame: 140, mv: 3341, offtune: 160 },
    { hitFrame: 182, commitFrame: 140, mv: 3341, offtune: 160 },
    { hitFrame: 188, commitFrame: 140, mv: 3341, offtune: 160 },
    { hitFrame: 194, commitFrame: 140, mv: 3341, offtune: 160 },
    { hitFrame: 238, mv: 133601, offtune: 6400 },
  ],
  castEnergy: -12500,
  updateBuffs: () => applyCurrent(HEAVENS_CLARITY, 1),
});

const Intro = qxAction("Intro - Tonality Shift", {
  input: Input.Intro, endPosition: Position.Midair, qteFrames: 28, animFrames: 64, blocks: { swap: 57 },
    animPriority: { 64: 0 }, castPriority: 11, motionStop: [3, 31],
  node: Node.Intro, cast: Cast.Intro, type: Type.Intro, bullets: [
    { hitFrame: 35, mv: 3979, energy: 300, offtune: 2288 },
    { hitFrame: 43, mv: 4642, energy: 350, offtune: 2669 },
    { hitFrame: 52, mv: 4642, energy: 350, offtune: 2669 },
  ], castForte2: 3000,
  updateBuffs: () => applyCurrent(RESONANT_CHIME, 1),
});
const JuquePerdition = qxAction("Basic - Juque Perdition (S1)", {
  node: Node.Normal, type: Type.Basic, bullets: [{ hitFrame: 0, mv: 40000 }],
  applyStats: () => addStat(Stat.DamageReduce, -4 * stacksOf(EXORCISING_SEAL)),
  afterAction: () => revokeCurrent(EXORCISING_SEAL),
});

const Outro = qxAction("Outro - Lingering Song", { animFrames: 0, cast: Cast.Outro, type: Type.Outro,
  bullets: [{ hitFrame: 0, mv: 80000 }], input: Input.SwapOut, minConcerto: 10000, castConcerto: -10000});

const MINDLOCK = new Debuff({ name: "Qingxiao: Mindlock",
  maxStacks: 15,
  applyStats: () => {
    if (!mindlockPays()) return;
    const n = stacksOfEnemy(MINDLOCK);
    addStat(Stat.Amp, 2 * n + 5 * Math.min(n, 7));
  },
});

const MINDLOCK_PAYS = new Set<Action>([HA, FBA1, FBA2, FBA3, FBA4, FDC, FHA, Liberation]);
const mindlockPays = (): boolean => runningAnyOf(MINDLOCK_PAYS) || (runningAction(JuquePerdition) && isHeld(QX_S6));

const GATHERED_MIND = new Buff({
  name: "Qingxiao: Gathered Mind", maxStacks: 15, duration: 60 * 30,
  updateDebuffs: () => {
    if (!runningAction(TUNE_BREAK) || stacksOfEnemy(TUNE_STRAIN_SHIFTING) <= 0) return;
    applyEnemy(TUNE_STRAIN_INTERFERED, currentTeam().slots.find((m) => m.resonator === QINGXIAO_RESONATOR)
      ?.isHeld(QX_S3) ? 2 : 1);
    revokeTeam(GATHERED_MIND);
  },
});

const RESONANT_CHIME = new Buff({
  name: "Qingxiao: Resonant Chime",
  updateBuffs: () => {
    if (!runningAction(Skill)) return;
    addGain({ forte1: 3000 });
    revokeCurrent(RESONANT_CHIME);
  },
});

const CLARITY_FORTE = new Set<Action>([BA1, BA2, BA3, BA4, MA1, MA2, MA3, MA3Skill, DC, Ascendant]);
const HEAVENS_CLARITY = new Buff({
  name: "Qingxiao: Heaven's Clarity",
  grants: [{ on: onAction(HA), buff: () => RECKONING_ENHANCED }],
  updateDebuffs: () => {
    if (!runningAnyOf(CLARITY_FORTE)) return;
    const hit = currentHit();
    if (hit.forte1 > 0) addGain({ forte1: hit.forte1 });
    if (hit.forte2 > 0) addGain({ forte2: hit.forte2 });
  },
});

const RECKONING_ENHANCED = new Buff({
  name: "Qingxiao: Heaven's Reckoning Enhancement",
  lostOnSwap: true,
  applyStats: () => { if (runningAction(FHA)) addStat(Stat.MulMv, 100); },
  updateDebuffs: () => { if (runningAction(FHA)) addGain({ offtune: 19 * currentHit().offtune }); },
  afterAction: () => { if (runningAction(FHA)) revokeCurrent(RECKONING_ENHANCED); },
});

const QX_INHERENT_1 = new Inherent({
  name: "Inherent: Sea of Thought, World of Dust",
  combatStart: () => { applyTeam(GATHERED_MIND, 1); applyEnemy(MINDLOCK, 1); },
});

const QX_INHERENT_2 = new Inherent({
  name: "Inherent: To Know, To Banish",
  hitGlobal: () => {
    const interfered = applied(TUNE_STRAIN_INTERFERED);
    if (interfered) applyEnemy(MINDLOCK, interfered);
  },
  applyStats: () => {
    if (!mindlockPays()) return;
    const n = stacksOfEnemy(MINDLOCK);
    addStat(Stat.DmgBonus, 2 * n + 5 * Math.min(n, 7));
  },
});

const QINGXIAO_TALENTS = new Talent({
  name: "Qingxiao: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.CritDmg, 16]],
});

const QX_STRAIN_PAYOUT = strainPayout();

export const QINGXIAO_RESONATOR = new Resonator({
  id: 1413,
  body: Body.FemaleXL,
  release: 3.6,
  name: "Qingxiao",
  stats: [[Stat.BaseHp, 10300], [Stat.BaseAtk, 462.5], [Stat.BaseDef, 1112.2202], [Stat.TBB, 10]],
  talent: QINGXIAO_TALENTS,
  inherent1: QX_INHERENT_1,
  inherent2: QX_INHERENT_2,
  element: Attribute.Aero,
  weapon: WeaponType.Sword,
  color: "#6cc5b0",
  actions: [BA1, BA1.swapIn(), BA2, BA3, BA4, MA1, MA1.swapIn(), MA2, MA3, MA3Skill, Plunge, DC, HA, Skill, Ascendant,
    FBA1,
    FBA1.swapIn(), FBA2, FBA3, FBA4, FDC, FHA, Liberation, Intro, Outro, tuneBreak(120, 120, [0, 120], [0, 100],
    [[64, 10000], [70, 10000, 64], [76, 10000, 64], [82, 10000, 64], [101, 120000]])],
  maxEnergy: 12500,
  forteScale: [0.01, 0.01, 1, 1, 1],
  maxForte1: 10000,
  maxForte2: 10000,

  combatStart: () => {
    maxStackIncrease(TUNE_STRAIN_INTERFERED, 1); applyCurrent(QX_STRAIN_PAYOUT, 1);
    applyCurrent(HEAVENS_CLARITY, 1);
    applyEnemy(TUNE_SHIFTABLE, 1);
  },

  updateDebuffs: () => {
    const cast = currentCast().cast;
    if (cast !== Cast.None && cast !== Cast.Echo) applyStrain();
  },

  hitGlobal: () => {
    const interfered = applied(TUNE_STRAIN_INTERFERED);
    if (interfered) applyEnemy(MINDLOCK, interfered);
  },

});

const EXORCISING_SEAL = new Buff({ name: "Qingxiao S1: Exorcising Seal", maxStacks: 25 });
const SEAL_SPENDERS = new Set<Action>([BA1, BA2, BA3, BA4, MA1, MA2, MA3, MA3Skill, FBA1, FBA2, FBA3, FBA4]);
const QX_S1 = new Sequence({
  name: "Qingxiao S1: Like Clouds That Meet and Drift Apart",
  stats: [[Stat.CritRate, 16]],
  combatStart: () => applyCurrent(EXORCISING_SEAL, 25),
  updateDebuffs: () => { if (runningAnyOf(SEAL_SPENDERS) && stacksOf(EXORCISING_SEAL) > 0) queue(JuquePerdition); },
});

const QX_S2 = new Sequence({
  name: "Qingxiao S2: Like Petals That Fall Without a Sound",
  combatStart: () => maxStackIncrease(MINDLOCK, 10),
  applyStats: () => { if (runningAction(HA)) addStat(Stat.MulMv, 40); },
});

const WORLD_IN_CHORUS = new Buff({
  name: "Qingxiao S3: World in Chorus", maxStacks: 25,
  applyStats: () => { if (runningAction(FHA)) addStat(Stat.MulMv, 3 * frozenStacks()); },
  afterAction: () => { if (runningAction(FHA)) revokeCurrent(WORLD_IN_CHORUS); },
});
const QX_S3 = new Sequence({
  name: "Qingxiao S3: Dreams Fade, Sword Abides",
  applyStats: () => { if (runningAction(Liberation)) addStat(Stat.CritDmg, 100); },
});

const SIDE_BY_SIDE = new Buff({
  name: "Qingxiao S4: Wherever the Road Leads, Side by Side",
  duration: 60 * 8,
  stats: [[Stat.BonusAtk, 20]],
});
const QX_S4 = new Sequence({
  name: "Qingxiao S4: Wherever the Road Leads, Side by Side",
  hitGlobal: () => {
    const acting = currentTeam().slot;
    if (acting.resonator && appliedByMember(TUNE_STRAIN_SHIFTING, acting)) addBuff(acting.resonator, SIDE_BY_SIDE, 1);
  },
});

const QX_S5 = new Sequence({
  name: "Qingxiao S5: Cold Steel That Longs to Warm the Snow",
  applyStats: () => { if (runningAction(Skill)) addStat(Stat.MulMv, 100); },
});

const QX_S6 = new Sequence({
  name: "Qingxiao S6: Cleanse This Tarnished Age, Till All Runs Clear",
  applyStats: () => {
    if (runningAction(HA) || runningAction(FHA) || runningAction(Liberation) || runningAction(JuquePerdition))
      addStat(Stat.DamageReduce, -40);
  },
  lateConvertStats: () => {
    if (!isType(Type.Break))
      addStat(Stat.UniqueAmp2, 0.2 * 0.12 * getStat(Stat.TBB) * stacksOfEnemy(TUNE_STRAIN_INTERFERED));
  },
});

const QX_SEQUENCES = [QX_S1, QX_S2, QX_S3, QX_S4, QX_S5, QX_S6];

function stringbladeMindlock(): void {
  if (isHeld(HEAVENS_CLARITY)) applyEnemy(MINDLOCK, isHeld(QX_S2) ? 6 : 3);
}
function stringbladeBanks(): void {
  if (isHeld(QX_S3)) applyCurrent(WORLD_IN_CHORUS, stacksOfEnemy(MINDLOCK));
  if (isHeld(QX_S6)) applyCurrent(EXORCISING_SEAL, stacksOfEnemy(MINDLOCK));
}

const FBA1234 = new ActionGroup("Forte - Ephemeral Transcendence 1234", [FBA1, FBA2, FBA3, FBA4]);
const FBA123 = new ActionGroup("Forte - Ephemeral Transcendence 123", [FBA1, FBA2, FBA3]);
const FBA12 = new ActionGroup("Forte - Ephemeral Transcendence 12", [FBA1, FBA2]);
const MA123 = new ActionGroup("Mid-air - Stringblade 123", [MA1, MA2, MA3]);

const BA34 = new ActionGroup("Basic - Stringblade 34", [BA3, BA4]);
const BA12 = new ActionGroup("Basic - Stringblade 12", [BA1, BA2]);
const BA123 = new ActionGroup("Basic - Stringblade 123", [BA1, BA2, BA3]);
const BA1234 = new ActionGroup("Basic - Stringblade 1234", [BA1, BA2, BA3, BA4]);

const QX_ROTATION = new Rotation([
  START_LAST, BA1.noskip(), Liberation, BA123,
  CALAMITY_EFFIGY.insta(), SWAP,

  Intro, MA1, MA3Skill, Skill,
  HA, FBA1234,
  FHA, Liberation, 
  BA1234.hit(),
  CALAMITY_EFFIGY.insta(), Outro,
]);
const QX_ROTATION_16s = new Rotation([
  START_LAST, BA1.noskip(), Liberation, BA123,
  CALAMITY_EFFIGY.insta(), SWAP,

  Intro, MA1, MA3Skill, Skill,
  HA, FBA1234, FBA12,
  FHA, Liberation, 
  BA1234.hit(),
  CALAMITY_EFFIGY.insta(), Outro,

  /*
  START_LAST, BA1, Liberation,
  CALAMITY_EFFIGY.insta(), SWAP,

  Intro, MA123, BA34, Skill,
  HA, FBA1234, FBA12,
  FHA, Liberation, 
  BA123.hit(),
  CALAMITY_EFFIGY.insta(), Outro,
  */
]);

export const QINGXIAO = new Loadout({
  id: 14131,
  resonator: QINGXIAO_RESONATOR,
  weapons: [GLINT_OF_CLOUDS, EMERALD_OF_GENESIS, NEW_STD_SWORD, RED_SPRING, LUMINGLOSS, FEATHER_EDGE],
  echoes: new Echoes({
    sets: [new EchoLoadout(CALAMITY_EFFIGY_MAINSLOT, HEART_OF_EVILS_PURGE_5PC),
      new EchoLoadout(NM_KELPIE_MAINSLOT, WINDWARD_5PC).requires(CARTETHYIA_RESONATOR, CIACCONA_RESONATOR,
        ROVER_AERO_RESONATOR),],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Aero3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.FlatAtk, Substat.Heavy,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.FlatAtk, Substat.Heavy,
      Substat.Liberation, Substat.Basic),
  }),
  rotation: QX_ROTATION,
  sequences: QX_SEQUENCES,
});
export const QINGXIAO_16s = new Loadout({
  id: 14132,
  resonator: QINGXIAO_RESONATOR,
  weapons: [GLINT_OF_CLOUDS, EMERALD_OF_GENESIS, NEW_STD_SWORD, RED_SPRING, LUMINGLOSS, FEATHER_EDGE],
  echoes: new Echoes({
    sets: [new EchoLoadout(CALAMITY_EFFIGY_MAINSLOT, HEART_OF_EVILS_PURGE_5PC),
      new EchoLoadout(NM_KELPIE_MAINSLOT, WINDWARD_5PC).requires(CARTETHYIA_RESONATOR, CIACCONA_RESONATOR,
        ROVER_AERO_RESONATOR),],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Aero3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.FlatAtk, Substat.Heavy,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.FlatAtk, Substat.Heavy,
      Substat.Liberation, Substat.Basic),
  }),
  rotation: QX_ROTATION_16s,
  sequences: QX_SEQUENCES,
});
