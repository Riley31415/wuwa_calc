import { Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { casting, currentCast, currentHit, runningAction, currentMember, previousPress, runningAnyOf, chainAs, applied, queue, applyCurrent, maxStackIncrease, revokeCurrent, stacksOfEnemy, applyEnemy, applyTeam, isHeld, stacksOf, lostOnSwap, forte1, addGain, addStat, getStat, frozenStacks, addStamina, STAMINA_MAX } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { ActionGroup, Action, Cooldown, SUCCESSFUL_DODGE, SWAP } from "../../engine/def/action.js";
import { TUNE_STRAIN_SHIFTING, tuneBreak, midairBreak, applyStrain, TUNE_BREAK, TUNE_STRAIN_INTERFERED, TUNE_SHIFTABLE, strainPayout } from "../../engine/def/tunebreak.js";
import { DAYBREAKERS_SPINE } from "../../weapons/gauntlet.js";
import { NEW_STD_GAUNTLET, ABYSS_SURGES } from "../../weapons/standard.js";
import { NEBULOUS_CANNON_MAINSLOT, GILDED_REVELATION_5PC } from "../../echoes/lahairoi.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { START } from "../../engine/def/markers.js";

const BREACH_NEXT = new Buff({ name: "Luuk: Aureole Breach Next", lostOnSwap: true });
const GLARE_NEXT = new Buff({ name: "Luuk: Aureole Glare Next", lostOnSwap: true });
const RING_READY = new Buff({ name: "Luuk: Aureole Ring Ready", lostOnSwap: true });
const BREACH_READY = new Buff({ name: "Luuk: Aureole Breach Ready", lostOnSwap: true });
const GLARE_READY = new Buff({ name: "Luuk: Aureole Glare Ready", lostOnSwap: true });
const ARM_AUREOLE = {
  updateBuffs: () => {
    if (isHeld(GLARE_NEXT)) applyCurrent(GLARE_READY, 1);
    else applyCurrent(isHeld(BREACH_NEXT) ? BREACH_READY : RING_READY, 1);
  },
};
const IMPALE_READY = new Buff({ name: "Luuk: Golden Impale Ready", lostOnSwap: true });
const GAVEL_READY = new Buff({ name: "Luuk: Gavel of Earthshaker Ready", lostOnSwap: true });

function luukAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Spectro, scaling: Scaling.Atk, ...def });
}
const HA = luukAction("Heavy - Such is Light", { castStamina: -2500, input: Input.BasicHold,
  castPosition: Position.Grounded,
  endPosition: Position.Midair, animFrames: 60, animPriority: { 34: 0 }, castPriority: 2, node: Node.Normal,
  cast: Cast.Heavy, type: Type.Heavy, bullets: [{ hitFrame: 24, mv: 9126, energy: 135, concerto: 270, offtune: 4320,
  forte1: 1350 }]});
const DC = luukAction("Dodge Counter - Such is Light", { inputPriority: 10, input: Input.Basic,
  after: [SUCCESSFUL_DODGE],
  castPosition: Position.Grounded, animFrames: 56, animPriority: { 0: 5 }, castPriority: 8, node: Node.Normal,
  cast: Cast.DodgeCounter, type: Type.Basic, bullets: [{ hitFrame: 50, mv: 25180, energy: 224, concerto: 746,
  offtune: 7120, forte1: 1113 }]});
const STRAIN = { updateDebuffs: () => applyStrain() };
const aureole = (next: Buff | null, impale: boolean) => ({
  ...STRAIN,
  updateBuffs: () => {
    applyCurrent(ENDNOTES, 1);
    revokeCurrent(RING_READY);
    revokeCurrent(BREACH_READY);
    revokeCurrent(GLARE_READY);
    revokeCurrent(BREACH_NEXT);
    revokeCurrent(GLARE_NEXT);
    if (next) applyCurrent(next, 1);
    if (impale) applyCurrent(IMPALE_READY, 1);
  },
});
const MDC = luukAction("Dodge Counter - Such is Light (Mid-Air)", { inputPriority: 10, animFrames: 69,
  input: Input.Basic,
  after: [SUCCESSFUL_DODGE], castPosition: Position.Midair, animPriority: { 0: 5 }, castPriority: 8, node: Node.Normal,
  cast: Cast.DodgeCounter, type: Type.Basic, bullets: [{ hitFrame: 37, mv: 25687, energy: 230, concerto: 760,
  offtune: 7360, forte1: 2300 }], updateBuffs: () => revokeCurrent(IMPALE_READY),
});

const SKILL_CD = new Cooldown({ frames: () => (isHeld(LK_S5) ? 60 * 6 : 60 * 8), charges: () => (isHeld(LK_S5) ? 3
  : 2) });
const Skill = luukAction("Skill - Golden Reflux", { input: Input.Skill, endPosition: Position.Midair, animFrames: 68,
  animPriority: { 68: 0 }, castPriority: 5, cooldown: SKILL_CD, node: Node.Skill, cast: Cast.Skill, type: Type.Skill,
  bullets: [{ hitFrame: 46, mv: 20120, energy: 230, concerto: 460, offtune: 7360, forte1: 2300 }], ...STRAIN });
const Ring = luukAction("Skill - Aureole of Execution: Ring", { animFrames: 81, castPriority: 5, node: Node.Skill,
  cast: Cast.Skill, type: Type.Basic, bullets: [
    { hitFrame: 15, mv: 2656, energy: 96, concerto: 120, offtune: 1248, forte1: 390 },
    { hitFrame: 21, mv: 2656, energy: 96, concerto: 120, offtune: 1248, forte1: 390 },
    { hitFrame: 27, mv: 2656, energy: 96, concerto: 120, offtune: 1248, forte1: 390 },
    { hitFrame: 33, mv: 2656, energy: 96, concerto: 120, offtune: 1248, forte1: 390 },
    { hitFrame: 39, mv: 2656, energy: 96, concerto: 120, offtune: 1248, forte1: 390 },
    { hitFrame: 46, mv: 8853, energy: 320, concerto: 400, offtune: 4160, forte1: 1300 },
  ], input: Input.Skill, inputPriority: 1, holds: RING_READY, ...aureole(BREACH_NEXT, true) });
const Breach = luukAction("Skill - Aureole of Execution: Breach", { animFrames: 81, castPriority: 5, node: Node.Skill,
  cast: Cast.Skill, type: Type.Basic, bullets: [
    { hitFrame: 33, mv: 9591, energy: 267, concerto: 334, offtune: 3440, forte1: 1075 },
    { hitFrame: 39, mv: 9591, energy: 267, concerto: 334, offtune: 3440, forte1: 1075 },
    { hitFrame: 45, mv: 9591, energy: 267, concerto: 334, offtune: 3440, forte1: 1075 },
  ], input: Input.Skill, inputPriority: 1, holds: BREACH_READY, ...aureole(GLARE_NEXT, true) });

const BA1 = luukAction("Basic - Such is Light 1", { input: Input.Basic, castPosition: Position.Grounded, animFrames: 31,
  castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 10, mv: 4056, energy: 60, concerto: 120, offtune: 1920, forte1: 600 },
    { hitFrame: 21, mv: 4056, energy: 60, concerto: 120, offtune: 1920, forte1: 600 },
  ]});
const BA2 = luukAction("Basic - Such is Light 2", { input: Input.Basic, inputPriority: 1, after: [BA1], animFrames: 56,
  castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 8, mv: 6016, energy: 89, concerto: 178, offtune: 2848, forte1: 890 },
    { hitFrame: 51, mv: 9024, energy: 134, concerto: 267, offtune: 4272, forte1: 1335 },
  ]});
const BA3 = luukAction("Basic - Such is Light 3", { input: Input.Basic, inputPriority: 1, after: [BA2, DC],
  animFrames: 56, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 33, commitFrame: 21, mv: 502, energy: 8, concerto: 15, offtune: 237, forte1: 75 },
    { hitFrame: 35, commitFrame: 21, mv: 502, energy: 8, concerto: 15, offtune: 237, forte1: 75 },
    { hitFrame: 40, commitFrame: 21, mv: 502, energy: 8, concerto: 15, offtune: 237, forte1: 75 },
    { hitFrame: 46, commitFrame: 21, mv: 502, energy: 8, concerto: 15, offtune: 237, forte1: 75 },
    { hitFrame: 52, commitFrame: 21, mv: 502, energy: 8, concerto: 15, offtune: 237, forte1: 75 },
    { hitFrame: 59, commitFrame: 21, mv: 502, energy: 8, concerto: 15, offtune: 237, forte1: 75 },
    { hitFrame: 64, commitFrame: 21, mv: 502, energy: 8, concerto: 15, offtune: 237, forte1: 75 },
    { hitFrame: 70, commitFrame: 21, mv: 502, energy: 8, concerto: 15, offtune: 237, forte1: 75 },
    { hitFrame: 76, commitFrame: 21, mv: 502, energy: 8, concerto: 15, offtune: 237, forte1: 75 },
    { hitFrame: 82, commitFrame: 21, mv: 502, energy: 8, concerto: 15, offtune: 237, forte1: 75 },
    { hitFrame: 89, commitFrame: 21, mv: 502, energy: 8, concerto: 15, offtune: 237, forte1: 75 },
    { hitFrame: 94, commitFrame: 21, mv: 502, energy: 8, concerto: 15, offtune: 237, forte1: 75 },
    { hitFrame: 100, commitFrame: 21, mv: 502, energy: 8, concerto: 15, offtune: 237, forte1: 75 },
    { hitFrame: 106, commitFrame: 21, mv: 502, energy: 8, concerto: 15, offtune: 237, forte1: 75 },
    { hitFrame: 112, commitFrame: 21, mv: 502, energy: 8, concerto: 15, offtune: 237, forte1: 75 },
    { hitFrame: 119, commitFrame: 21, mv: 502, energy: 8, concerto: 15, offtune: 237, forte1: 75 },
    { hitFrame: 124, commitFrame: 21, mv: 502, energy: 8, concerto: 15, offtune: 237, forte1: 75 },
    { hitFrame: 130, commitFrame: 21, mv: 502, energy: 8, concerto: 15, offtune: 237, forte1: 75 },
    { hitFrame: 136, commitFrame: 21, mv: 502, energy: 8, concerto: 15, offtune: 237, forte1: 75 },
    { hitFrame: 142, commitFrame: 21, mv: 502, energy: 8, concerto: 15, offtune: 237, forte1: 75 },
    { hitFrame: 149, commitFrame: 21, mv: 502, energy: 8, concerto: 15, offtune: 237, forte1: 75 },
    { hitFrame: 154, commitFrame: 21, mv: 502, energy: 8, concerto: 15, offtune: 237, forte1: 75 },
    { hitFrame: 160, commitFrame: 21, mv: 502, energy: 8, concerto: 15, offtune: 237, forte1: 75 },
    { hitFrame: 166, commitFrame: 21, mv: 502, energy: 8, concerto: 15, offtune: 237, forte1: 75 },
    { hitFrame: 172, commitFrame: 21, mv: 502, energy: 8, concerto: 15, offtune: 237, forte1: 75 },
    { hitFrame: 179, commitFrame: 21, mv: 502, energy: 8, concerto: 15, offtune: 237, forte1: 75 },
    { hitFrame: 184, commitFrame: 21, mv: 502, energy: 8, concerto: 15, offtune: 237, forte1: 75 },
    { hitFrame: 190, commitFrame: 21, mv: 502, energy: 8, concerto: 15, offtune: 237, forte1: 75 },
    { hitFrame: 196, commitFrame: 21, mv: 502, energy: 8, concerto: 15, offtune: 237, forte1: 75 },
    { hitFrame: 202, commitFrame: 21, mv: 502, energy: 8, concerto: 15, offtune: 237, forte1: 75 },
  ]});
const BA4 = luukAction("Basic - Such is Light 4", { input: Input.Basic, inputPriority: 1, after: [BA3], ...ARM_AUREOLE,
  animFrames: 39, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 21, mv: 9633, energy: 143, concerto: 285, offtune: 4560, forte1: 1425 }]});
const Glare = luukAction("Skill - Aureole of Execution: Glare", { animFrames: 106, animPriority: { 49: 0 },
  castPriority: 5, node: Node.Skill, cast: Cast.Skill, type: Type.Basic, bullets: [
    { hitFrame: 50, mv: 35411, energy: 600, concerto: 1000, offtune: 7840, forte1: 2450,
      updateDebuffs: () => applyCurrent(GAVEL_READY, 1) },
  ], input: Input.Skill, inputPriority: 1, holds: GLARE_READY, ...aureole(null, false) });

const MA1 = luukAction("Mid-air - Such is Light 1", { input: Input.Basic, castPosition: Position.Midair,
  lacks: IMPALE_READY, animFrames: 37, animPriority: { 25: 0 }, castPriority: 2, node: Node.Normal, cast: Cast.Basic,
  type: Type.Basic, bullets: [{ hitFrame: 10, mv: 5746, energy: 85, concerto: 170, offtune: 2720, forte1: 850 }]});
const GoldenImpale = luukAction("Basic - Golden Impale", { input: Input.Basic, inputPriority: 11, holds: IMPALE_READY,
  updateBuffs: () => revokeCurrent(IMPALE_READY), animFrames: 68, animPriority: { 68: 0 }, castPriority: 5,
  node: Node.Skill, cast: Cast.Skill, type: Type.Basic, bullets: [{ hitFrame: 46, mv: 15547, energy: 230,
    concerto: 460,
  offtune: 7360, forte1: 2300 }]});
const IchorDeposit = luukAction("Skill - Ichor Deposit", { animFrames: 0, node: Node.Skill, type: Type.Basic,
  bullets: [{ hitFrame: 0, mv: 15345 }]});

const Gavel = luukAction("Mid-air - Gavel of Earthshaker", {
  input: Input.Basic, inputPriority: 11, castPosition: Position.Midair, holds: GAVEL_READY,
    endPosition: Position.Grounded, animFrames: 41, animPriority: { 18: 6, 28: 3 }, castPriority: 2,
  node: Node.Forte, cast: Cast.Basic, type: Type.Basic, bullets: [{ hitFrame: 26, mv: 30690, energy: 600,
    offtune: 8080,
    forte1: 2525 }], castConcerto: 1000,
  updateBuffs: () => {
    revokeCurrent(GAVEL_READY);
    addStamina(STAMINA_MAX);
  },
  updateDebuffs: () => queue(IchorDeposit),
});

const IchorBlade = luukAction("Forte - Ichor Blade", { animFrames: 357, node: Node.Forte, type: Type.Basic,
  scaling: Scaling.Fixed, bullets: [
    { hitFrame: 60, mv: 971 },
    { hitFrame: 69, mv: 971 },
    { hitFrame: 78, mv: 971 },
    { hitFrame: 87, mv: 971 },
    { hitFrame: 96, mv: 971 },
    { hitFrame: 105, mv: 971 },
    { hitFrame: 114, mv: 971 },
    { hitFrame: 123, mv: 971 },
    { hitFrame: 132, mv: 971 },
    { hitFrame: 141, mv: 971 },
    { hitFrame: 150, mv: 971 },
    { hitFrame: 159, mv: 971 },
    { hitFrame: 168, mv: 971 },
    { hitFrame: 177, mv: 971 },
    { hitFrame: 186, mv: 971 },
    { hitFrame: 195, mv: 971 },
    { hitFrame: 204, mv: 971 },
    { hitFrame: 213, mv: 971 },
    { hitFrame: 222, mv: 971 },
    { hitFrame: 231, mv: 971 },
    { hitFrame: 240, mv: 970 },
    { hitFrame: 249, mv: 970 },
    { hitFrame: 258, mv: 970 },
    { hitFrame: 267, mv: 970 },
    { hitFrame: 276, mv: 970 },
    { hitFrame: 285, mv: 970 },
    { hitFrame: 294, mv: 970 },
    { hitFrame: 303, mv: 970 },
    { hitFrame: 312, mv: 970 },
    { hitFrame: 321, mv: 970 },
    { hitFrame: 330, mv: 970 },
    { hitFrame: 339, mv: 970 },
    { hitFrame: 348, mv: 970 },
    { hitFrame: 357, mv: 970 },
  ]});

const Liberation = luukAction("Liberation - Rewritten in Winter's Margins", {
  input: Input.Liberation, endPosition: Position.Midair, animFrames: 247, animPriority: { 250: 0 }, castPriority: 10,
    timestop: [0, 247], motionStop: [0, 247], cooldown: 60 * 25,
  node: Node.Liberation, cast: Cast.Liberation, type: Type.Basic, bullets: [
    { hitFrame: 230, mv: 74554, offtune: 50400 },
    { hitFrame: 232, mv: 4971, offtune: 3360 },
    { hitFrame: 234, commitFrame: 232, mv: 4971, offtune: 3360 },
    { hitFrame: 237, commitFrame: 232, mv: 4971, offtune: 3360 },
    { hitFrame: 239, commitFrame: 232, mv: 4971, offtune: 3360 },
    { hitFrame: 242, commitFrame: 232, mv: 4971, offtune: 3360 },
  ], castEnergy: -12500,
  updateBuffs: () => revokeCurrent(GAVEL_READY),
});

const Intro = luukAction("Intro - Before Injection of Dawn", {
  input: Input.Intro, endPosition: Position.Midair, qteFrames: 23, animFrames: 75, blocks: { swap: 57 },
    animPriority: { 73: 0 }, castPriority: 11, motionStop: [5, 25],
  node: Node.Intro, cast: Cast.Intro, type: Type.Intro, bullets: [
    { hitFrame: 27, mv: 7267, energy: 334, offtune: 3440 },
    { hitFrame: 33, mv: 7267, energy: 334, offtune: 3440 },
    { hitFrame: 39, mv: 7267, energy: 334, offtune: 3440, forte1: 10000 },
  ], ...STRAIN,
  // updateBuffs: () => applyCurrent(DAWNLIT_KEEP, 1),  // DAWNLIT_KEEP grants no stat and nothing reads it
});
const MA2 = luukAction("Mid-air - Scythe: Dissection 2", { input: Input.Basic, inputPriority: 1, after: [MA1, Intro],
  castPosition: Position.Midair, animFrames: 27, animPriority: { 32: 0 }, castPriority: 2, node: Node.Normal,
  cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 11, mv: 2823, energy: 42, concerto: 75, offtune: 1200, forte1: 375 },
    { hitFrame: 17, mv: 2823, energy: 42, concerto: 75, offtune: 1200, forte1: 375 },
    { hitFrame: 27, mv: 3763, energy: 56, concerto: 100, offtune: 1600, forte1: 500 },
  ]});
const MA2R = luukAction("Mid-air - Scythe: Resection 2", { input: Input.Jump, after: [MA1, Intro],
  castPosition: Position.Midair, animFrames: 30, animPriority: { 34: 0 }, castPriority: 2, node: Node.Normal,
  cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 13, mv: 5042, energy: 75, concerto: 135, offtune: 2160, forte1: 675 },
    { hitFrame: 30, mv: 5042, energy: 75, concerto: 135, offtune: 2160, forte1: 675 },
  ], ...STRAIN });
const MA3 = luukAction("Mid-air - Scythe: Dissection 3", { input: Input.Basic, inputPriority: 1, after: [MA2, MA2R],
  castPosition: Position.Midair, animFrames: 72, animPriority: { 0: 5, 52: 0 }, castPriority: 2, node: Node.Normal,
  cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 8, mv: 4293, energy: 82, concerto: 119, offtune: 1896, forte1: 593 },
    { hitFrame: 18, mv: 4293, energy: 82, concerto: 119, offtune: 1896, forte1: 593 },
    { hitFrame: 64, mv: 5724, energy: 109, concerto: 158, offtune: 2528, forte1: 790 },
  ], ...ARM_AUREOLE });
const MA3R = luukAction("Mid-air - Scythe: Resection 3", { input: Input.Jump, after: [MA2, MA2R],
  castPosition: Position.Midair, animFrames: 66, animPriority: { 0: 5, 55: 2, 66: 0 }, castPriority: 2,
  node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 14, mv: 7492, energy: 141, concerto: 208, offtune: 3320, forte1: 1038 },
    { hitFrame: 47, mv: 7492, energy: 141, concerto: 208, offtune: 3320, forte1: 1038 },
  ], ...STRAIN, ...ARM_AUREOLE });
const MA4 = luukAction("Mid-air - Such is Light 4 Plunge", { castStamina: -3000, input: Input.Basic, inputPriority: 1,
  castPosition: Position.Midair, after: [MA3, MA3R], endPosition: Position.Grounded, animFrames: 60,
  animPriority: { 2: 3, 38: 3 }, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 40, mv: 10478, energy: 155, concerto: 100, offtune: 4960, forte1: 1550 }]});
const MA4Hold = MA4.variant(MA4.name, { input: Input.BasicHold, castPosition: Position.Midair });
MA4Hold.formOf = MA4;
const Outro = luukAction("Outro - Bow to the Last Light", {
  animFrames: 0,
  cast: Cast.Outro, type: Type.Outro, bullets: [{ hitFrame: 0, mv: 50000 }], input: Input.SwapOut, minConcerto: 10000,
    castConcerto: -10000,
  updateBuffs: () => applyCurrent(GOLDEN_RULE),
});

const MIDAIR_CYCLE = new Set<Action>([MA1, MA2, MA3, MA2R, MA3R]);

const isAureole = (): boolean => runningAction(Ring) || runningAction(Breach) || runningAction(Glare);

const AUREATE_JUDGE = new Buff({
  name: "Luuk: Aureate Judge",
  updateBuffs: () => {
    if (forte1() <= 0 && !runningAction(Gavel) && !runningAction(IchorDeposit) && !runningAction(TUNE_BREAK)) {
      revokeCurrent(AUREATE_JUDGE);
      return;
    }
    if (isAureole()) addGain({ forte1: -10000 });
  },
  updateDebuffs: () => {
    const hit = currentHit();
    if (hit.forte1 > 0) addGain({ forte1: -hit.forte1 });
    if ((isAureole() || runningAction(Gavel)) && hit.index === 0) addGain({ offtune: 25200 });
  },
  applyStats: () => {
    if (isAureole() || runningAction(Gavel)) addStat(Stat.MulMv, 110);
    if (runningAction(IchorDeposit)) addStat(Stat.MulMv, 110);
  },
});

const ENDNOTES = new Buff({
  name: "Luuk: Endnotes on the Endgame", maxStacks: 3,
  applyStats: () => { if (runningAction(Liberation)) addStat(Stat.MulMv, 25 * frozenStacks()); },
  updateBuffs: () => lostOnSwap(),
  afterAction: () => { if (runningAction(Liberation)) revokeCurrent(ENDNOTES); },
});

const GOLDEN_RULE = new Buff({
  name: "Luuk: Golden Rule",
  updateBuffs: () => {
    if (!casting(Cast.Intro)) return;
    addGain({ forte1: 20000, concerto: 1200 });
    revokeCurrent(GOLDEN_RULE);
  },
});

const UNCAUSED_DIAGNOSIS_ATK = new Buff({
  name: "Inherent: Uncaused Diagnosis",
  duration: 60 * 20,
  stats: [[Stat.BonusAtk, 25]],
});

const DAWNLIT_KEEP = new Buff({ name: "Luuk: Dawnlit Keep", maxStacks: 1 });

const LK_INHERENT_1 = new Inherent({ name: "Inherent: Pulses Under the Snow" });

const LK_INHERENT_2 = new Inherent({
  name: "Inherent: Uncaused Diagnosis",
  hitGlobal: () => {
    if (applied(TUNE_STRAIN_SHIFTING) || runningAction(TUNE_BREAK)) applyCurrent(UNCAUSED_DIAGNOSIS_ATK, 1);
  },
  // late: a teammate's Tune Break Boost can itself come from a `convertStats` (Denia's)
  lateConvertStats: () => {
    if (stacksOfEnemy(TUNE_STRAIN_INTERFERED) > 0)
      addStat(Stat.Amp, Math.min(30, 5 * Math.floor(getStat(Stat.TBB) / 10)));
  },
});

const LUUK_TALENTS = new Talent({
  name: "Luuk: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.CritRate, 8]],
});

const LK_STRAIN_PAYOUT = strainPayout();

export const LUUK_RESONATOR = new Resonator({
  id: 1510,
  body: Body.MaleXL,
  release: 3.15,
  name: "Luuk Herssen",
  talent: LUUK_TALENTS,
  inherent1: LK_INHERENT_1,
  inherent2: LK_INHERENT_2,
  element: Attribute.Spectro,
  weapon: WeaponType.Gauntlets,
  color: "#ddb246",
  actions: [BA1, BA1.swapIn(), BA2, BA3, BA4, HA, DC, MA1, MA1.swapIn(), MA2, MA3, MA2R, MA3R, MA4, MA4Hold, MDC, Skill,
    Ring, Breach, Glare, GoldenImpale, Gavel, Liberation, Intro, Outro, midairBreak(tuneBreak(94, 94, [0, 94], [0, 70],
    [[72, 160000]], { 0: 11, 90: 0 }))],
  maxEnergy: 12500,
  forteScale: [0.01, 1, 1, 1, 1],
  maxForte1: 30000,

  combatStart: () => {
    maxStackIncrease(TUNE_STRAIN_INTERFERED, 1);
    applyCurrent(GOLDEN_RULE, 1);
    applyCurrent(LK_STRAIN_PAYOUT, 1);
    applyEnemy(TUNE_SHIFTABLE, 1);
  },

  updateBuffs: () => {
    if (forte1() >= 30000) applyCurrent(AUREATE_JUDGE, 1);
    if (currentMember().position !== Position.Midair || runningAnyOf(MIDAIR_CYCLE) || runningAction(Ring) ||
      runningAction(Breach)) return;
    for (let p = previousPress(); p; p = p.formOf) {
      if (MIDAIR_CYCLE.has(p)) chainAs(p);
    }
  },

  stats: [
    [Stat.BaseHp, 10300], [Stat.BaseAtk, 462.5], [Stat.BaseDef, 1112.2202],
    [Stat.TBB, 10],
  ],
});

const midAir = (): boolean => runningAction(MA1) || runningAction(MA2) || runningAction(MA3)
  || runningAction(MA2R) || runningAction(MA3R) || runningAction(MA4) || runningAction(Gavel);

const LK_S1 = new Sequence({
  name: "Luuk S1: Gold Kindled in Ash",
  applyStats: () => { if (midAir()) addStat(Stat.DmgBonus, 150); },
});

const LK_S2 = new Sequence({
  name: "Luuk S2: Avalanche Roaring in Eyes",
  applyStats: () => { if (runningAction(Liberation)) addStat(Stat.MulMv, 60); },
  lateConvertStats: () => {
    if (stacksOfEnemy(TUNE_STRAIN_INTERFERED) > 0)
      addStat(Stat.Amp, Math.min(30, 5 * Math.floor(getStat(Stat.TBB) / 10)));
  },
});

const LK_S3 = new Sequence({
  name: "Luuk S3: Spine Tempered by Golden Rain",
  applyStats: () => {
    if (!isHeld(AUREATE_JUDGE)) return;
    if (isAureole() || runningAction(Gavel) || runningAction(IchorDeposit)) addStat(Stat.MulMv, 136);
  },
});

const PULSE_UNDER_RIME = new Buff({ name: "Luuk S4: Pulse Thrumming Under Rime", duration: 60 * 20,
  stats: [[Stat.DmgBonus, 20]] });
const LK_S4 = new Sequence({
  name: "Luuk S4: Pulse Thrumming Under Rime",
  hitGlobal: () => { if (runningAction(TUNE_BREAK)) applyTeam(PULSE_UNDER_RIME, 1); },
});

const LK_S5 = new Sequence({
  name: "Luuk S5: Through the Stillness of Snowstorm",
  applyStats: () => {
    if (runningAction(Intro) || runningAction(Outro)) addStat(Stat.DmgBonus, 80);
    if (runningAction(Skill)) addStat(Stat.MulMv, 50);
  },
});

const DAWN_UNFURLING = new Buff({
  name: "Luuk S6: Dawn Unfurling over Frostlands",
  duration: 60 * 25,
  applyStats: () => {
    // unknown if it stacks with strain?
    if (isAureole() || runningAction(IchorDeposit) || runningAction(Gavel)) addStat(Stat.DamageReduce, -30);
  },
});
const LK_S6 = new Sequence({
  name: "Luuk S6: Dawn Unfurling over Frostlands",
  combatStart: () => maxStackIncrease(TUNE_STRAIN_INTERFERED, 2),
  hitGlobal: () => { if (runningAction(TUNE_BREAK)) applyCurrent(DAWN_UNFURLING, 1); },
  afterAction: () => {
    if (currentCast().bullets.length > 0 && stacksOfEnemy(TUNE_STRAIN_INTERFERED) > 0)
      applyEnemy(TUNE_STRAIN_INTERFERED, 2);
  },
  applyStats: () => {
    if (runningAction(Liberation)) addStat(Stat.DmgBonus, Math.min(120, 40 * stacksOf(ENDNOTES)));
  },
});

const LK_SEQUENCES = [LK_S1, LK_S2, LK_S3, LK_S4, LK_S5, LK_S6];

const MA123 = new ActionGroup("Mid-air - Scythe: Dissection 123", [MA1, MA2, MA3]);
const Jump123 = new ActionGroup("Mid-air - Scythe: Resection 123", [MA1, MA2R, MA3R]);

const MA23 = new ActionGroup("Mid-air - Scythe: Dissection 23", [MA2, MA3]);
const Jump23 = new ActionGroup("Mid-air - Scythe: Resection 23", [MA2R, MA3R]);

const LK_ROTATION = new Rotation([
  Intro, MA23.hitDash(2), Ring.dash(), GoldenImpale,
  MA123.hitDash(2), Breach.dash(), GoldenImpale,
  MA123.hitDash(2), Glare, Gavel,
  Liberation, Skill.instaSwap(),
   Outro,
]);

const LK_ROTATION_5LIB = new Rotation([
  START, BA1.insta(), Liberation, Skill, Skill, MA4Hold, SWAP,
  
  Intro, MA23.hitDash(2), Ring.dash(), GoldenImpale,
  MA123.hitDash(2), Breach.dash(), GoldenImpale,
  MA123.hitDash(2), Glare, Gavel,
  Liberation, MA123.hitDash(2), Ring.instaSwap(),
  Outro,
]);

export const LUUK = new Loadout({
  id: 15101,
  resonator: LUUK_RESONATOR,
  weapons: [DAYBREAKERS_SPINE, NEW_STD_GAUNTLET, ABYSS_SURGES],
  echoes: new Echoes({
    sets: [
  new EchoLoadout(NEBULOUS_CANNON_MAINSLOT, GILDED_REVELATION_5PC),
],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Spectro3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.Basic, Substat.AtkPct, Substat.FlatAtk,
      Substat.Skill),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.Basic, Substat.AtkPct, Substat.FlatAtk,
      Substat.Skill, Substat.Heavy),
  }),
  rotation: LK_ROTATION,
  sequences: LK_SEQUENCES,
});
export const LUUK_5LIB = new Loadout({
  id: 15102,
  resonator: LUUK_RESONATOR,
  weapons: [DAYBREAKERS_SPINE, NEW_STD_GAUNTLET, ABYSS_SURGES],
  echoes: new Echoes({
    sets: [
  new EchoLoadout(NEBULOUS_CANNON_MAINSLOT, GILDED_REVELATION_5PC),
],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Spectro3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.Basic, Substat.AtkPct, Substat.FlatAtk,
      Substat.Skill),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.Basic, Substat.AtkPct, Substat.FlatAtk,
      Substat.Skill, Substat.Heavy),
  }),
  rotation: LK_ROTATION_5LIB,
  sequences: LK_SEQUENCES,
});
