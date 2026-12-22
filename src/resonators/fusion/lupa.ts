import { Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, BuffTarget, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Debuff, Talent, Inherent, Sequence, matrix } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { isType, casting, currentHit, onAction, runningAction, currentTeam, onCast, previousPress, chainAs, queueOn, queueQTE, isHeld, applyCurrent, applyTeam, applyEnemy, revokeCurrent, revokeTeam, revokeEnemy, stacksOfTeam, addGain, addStatAs, addStat, frozenStacks } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { ActionGroup, Action, SUCCESSFUL_DODGE } from "../../engine/def/action.js";
import { SWAPIN } from "../../engine/def/markers.js";
import { WILDFIRE_MARK } from "../../weapons/broadblade.js";
import { NEW_STD_BRAUDBLADE, LUSTROUS_RAZOR } from "../../weapons/standard.js";
import { AUTUMNTRACE } from "../../weapons/battlepass.js";
import { LIONESS_OF_GLORY_MAINSLOT, CLAWPRINT_5PC, LIONESS_OF_GLORY } from "../../echoes/septimont.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { HERON_MAINSLOT, MOONLIT_CLOUDS_5PC, HERON, STONEWALL_BRACER_MAINSLOT, STONEWALL_BRACER_1 } from "../../echoes/jinzhou.js";
import { JINGRAN_RESONATOR } from "./jingran.js";

function lupaAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Fusion, scaling: Scaling.Atk, ...def });
}

const FERAL_FANG_READY = new Buff({ name: "Lupa: Feral Fang Ready", lostOnSwap: true });

const FOEBREAKER_READY = new Buff({ name: "Lupa: Foebreaker Ready" });

const WILD_HUNT = new Buff({ name: "Lupa: Wild Hunt" });

const BURNING_MATCHPOINT: Buff = new Buff({
  name: "Lupa: Burning Matchpoint", duration: 60 * 12,
  updateDebuffs: () => { if (isType(Type.Basic)) addGain({ forte1: 5 * currentHit().forte1 }); },
  updateBuffs: () => { if (runningAction(FSkill) || runningAction(UFSkill)) revokeCurrent(BURNING_MATCHPOINT); },
});
const DC = lupaAction("Dodge Counter - Flaming Star", { inputPriority: 10, input: Input.Basic,
  after: [SUCCESSFUL_DODGE], animFrames: 73,
  animPriority: { 63: 2 }, castPriority: 8, node: Node.Normal, cast: Cast.DodgeCounter, type: Type.Basic, bullets: [
    { hitFrame: 15, mv: 3418, energy: 51, concerto: 102, offtune: 1618, forte1: 25300 },
    { hitFrame: 23, commitFrame: 15, mv: 3418, energy: 51, concerto: 102, offtune: 1618, forte1: 25300 },
    { hitFrame: 30, commitFrame: 15, mv: 3418, energy: 51, concerto: 102, offtune: 1618, forte1: 25300 },
    { hitFrame: 37, commitFrame: 15, mv: 3418, energy: 51, concerto: 102, offtune: 1618, forte1: 25300 },
    { hitFrame: 49, mv: 13672, energy: 203, concerto: 405, offtune: 6472, forte1: 101200 },
  ]});

const MA1 = lupaAction("Mid-air - Flaming Star 1", { castStamina: -500, input: Input.Basic,
  castPosition: Position.Midair, animFrames: 30,
  castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 14, mv: 7673, energy: 114, concerto: 227, offtune: 3632, forte1: 56800 }]});
const MA2 = lupaAction("Mid-air - Flaming Star 2", { castStamina: -500, input: Input.Basic, inputPriority: 1,
  after: [MA1],
  castPosition: Position.Midair, animFrames: 56, castPriority: 2, node: Node.Normal, cast: Cast.Basic,
    type: Type.Basic,
  bullets: [
    { hitFrame: 10, mv: 7723, energy: 115, concerto: 229, offtune: 3656, forte1: 57200 },
    { hitFrame: 23, mv: 1931, energy: 29, concerto: 58, offtune: 914, forte1: 14300 },
    { hitFrame: 27, commitFrame: 23, mv: 1931, energy: 29, concerto: 58, offtune: 914, forte1: 14300 },
    { hitFrame: 32, commitFrame: 23, mv: 1931, energy: 29, concerto: 58, offtune: 914, forte1: 14300 },
    { hitFrame: 36, commitFrame: 23, mv: 1931, energy: 29, concerto: 58, offtune: 914, forte1: 14300 },
  ]});

const HA = lupaAction("Heavy - Flaming Star", { castStamina: -2500, input: Input.BasicHold, animFrames: 51,
  castPriority: 2,
  node: Node.Normal, cast: Cast.Heavy, type: Type.Heavy, bullets: [
    { hitFrame: 18, mv: 5636, energy: 84, concerto: 167, offtune: 2668, forte1: 41700 },
    { hitFrame: 28, mv: 5636, energy: 84, concerto: 167, offtune: 2668, forte1: 41700 },
  ]});
const EHA3 = lupaAction("Heavy - Wolf's Gnawing", { castStamina: -2500, input: Input.BasicHold, inputPriority: 1,
  minForte1: 500000,
  animFrames: 50, castPriority: 2, node: Node.Normal, cast: Cast.Heavy, type: Type.Heavy, bullets: [
    { hitFrame: 26, mv: 5611, energy: 83, concerto: 500, offtune: 2656 },
    { hitFrame: 40, mv: 5611, energy: 83, concerto: 500, offtune: 2656 },
  ], castForte1: -500000, castForte2: 1});
const EHA4 = lupaAction("Heavy - Wolf's Claw", { castStamina: -2500, input: Input.BasicHold, inputPriority: 2,
  castPosition: Position.Grounded, minForte1: 500000, minForte2: 1, animFrames: 96, animPriority: { 2: 4, 82: 2 },
  castPriority: 2, node: Node.Normal, cast: Cast.Heavy, type: Type.Heavy, bullets: [
    { hitFrame: 24, mv: 7215, energy: 107, concerto: 300, offtune: 3415 },
    { hitFrame: 41, mv: 1804, energy: 27, concerto: 75, offtune: 854 },
    { hitFrame: 46, commitFrame: 41, mv: 1804, energy: 27, concerto: 75, offtune: 854 },
    { hitFrame: 50, commitFrame: 41, mv: 1804, energy: 27, concerto: 75, offtune: 854 },
    { hitFrame: 54, commitFrame: 41, mv: 1804, energy: 27, concerto: 75, offtune: 854 },
    { hitFrame: 75, mv: 9619, energy: 143, concerto: 400, offtune: 4554 },
  ], castForte1: -500000, castForte2: 1});

const Skill1 = lupaAction("Skill - Shewolf's Hunt", { input: Input.Skill,
  animFrames: 56, animPriority: { 0: 4, 38: 2 }, castPriority: 4, cooldown: 60 * 12,
  node: Node.Skill, cast: Cast.Skill, type: Type.Skill, bullets: [{ hitFrame: 28, mv: 14077, energy: 209,
    concerto: 417,
    offtune: 6664, forte1: 150000 }],
  updateBuffs: () => applyCurrent(FERAL_FANG_READY, 1),
  updateDebuffs: () => applyEnemy(LUPA_MARK, 1),
});
const Skill2 = lupaAction("Skill - Feral Fang", { input: Input.Skill, inputPriority: 1, holds: FERAL_FANG_READY,
  updateBuffs: () => revokeCurrent(FERAL_FANG_READY), animFrames: 63, animPriority: { 57: 0 }, castPriority: 4,
  node: Node.Skill, cast: Cast.Skill, type: Type.Skill, bullets: [{ hitFrame: 44, mv: 31361, energy: 1367,
  offtune: 5328, forte1: 150000 }]});

const Liberation = lupaAction("Liberation - Fire-Kissed Glory", {
  input: Input.Liberation, endPosition: Position.Grounded, animFrames: 220, animPriority: { 200: 4, 210: 2 },
    castPriority: 10, timestop: [0, 220], motionStop: [13, 220], cooldown: 60 * 20,
  node: Node.Liberation, cast: Cast.Liberation, type: Type.Liberation,
    bullets: [{ hitFrame: 168, mv: 82044, offtune: 48000 }], castForte1: 1500000,
    castEnergy: -12500,
  resetForte1: true, resetForte2: true,
  updateBuffs: () => {
    revokeTeam(PACK_HUNT);
    applyTeam(PACK_HUNT, 1);
    applyCurrent(FOEBREAKER_READY, 1);
  },
});

const BA1 = lupaAction("Basic - Flaming Star 1", { input: Input.Basic, castPosition: Position.Grounded, animFrames: 42,
  castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 10, mv: 2252, energy: 34, concerto: 67, offtune: 1066, forte1: 16700 },
    { hitFrame: 23, mv: 2252, energy: 34, concerto: 67, offtune: 1066, forte1: 16700 },
    { hitFrame: 34, mv: 4504, energy: 67, concerto: 134, offtune: 2132, forte1: 33400 },
  ]});

const USkill = lupaAction("Skill - Foebreaker", {
  endPosition: Position.Midair, input: Input.Skill, inputPriority: 10, after: [Liberation], holds: FOEBREAKER_READY,
    animFrames: 58, animPriority: { 10: 6, 54: 2 }, castPriority: 4,
  node: Node.Liberation, cast: Cast.Skill, type: Type.Skill, bullets: [{ hitFrame: 48, mv: 30446, concerto: 2000,
    offtune: 6448 }], castForte1: -1000000,
  updateBuffs: () => {
    revokeCurrent(FOEBREAKER_READY);
    applyCurrent(BURNING_MATCHPOINT, 1);
  },
});

const BACKUP = { updateBuffs: () => applyTeam(LUPA_BACKUP_READY, 1) };
const FSkill = lupaAction("Forte Skill - Dance With the Wolf", { input: Input.Skill, inputPriority: 1, minForte2: 2,
  animFrames: 151, animPriority: { 0: 8, 20: 4, 32: 4, 141: 2 }, castPriority: 4, node: Node.Forte, cast: Cast.Skill,
  type: Type.Liberation, bullets: [
    { hitFrame: 54, mv: 5602, energy: 300, concerto: 150, offtune: 1602 },
    { hitFrame: 67, mv: 4202, energy: 225, concerto: 113, offtune: 1201 },
    { hitFrame: 73, mv: 4202, energy: 225, concerto: 113, offtune: 1201 },
    { hitFrame: 78, mv: 4202, energy: 225, concerto: 113, offtune: 1201 },
    { hitFrame: 84, mv: 4202, energy: 225, concerto: 113, offtune: 1201 },
    { hitFrame: 102, mv: 33611, energy: 1800, concerto: 900, offtune: 9610 },
  ], castForte2: -2, ...BACKUP });
const UFSkill = lupaAction("Forte Skill - Dance With the Wolf: Climax", { input: Input.Skill, inputPriority: 11,
  minForte2: 2, holds: BURNING_MATCHPOINT, animFrames: 151, animPriority: { 0: 8, 20: 4, 32: 4, 141: 2 },
  castPriority: 4, blocks: { swap: 12 }, node: Node.Forte, cast: Cast.Skill, type: Type.Liberation, bullets: [
    { hitFrame: 54, mv: 7563, energy: 300, concerto: 300, offtune: 5442 },
    { hitFrame: 67, mv: 5672, energy: 225, concerto: 225, offtune: 4081 },
    { hitFrame: 73, mv: 5672, energy: 225, concerto: 225, offtune: 4081 },
    { hitFrame: 78, mv: 5672, energy: 225, concerto: 225, offtune: 4081 },
    { hitFrame: 84, mv: 5672, energy: 225, concerto: 225, offtune: 4081 },
    { hitFrame: 102, mv: 45375, energy: 1800, concerto: 1800, offtune: 32650 },
  ], castForte2: -2, ...BACKUP });
const fskillFUA = lupaAction("Forte Skill - Set the Arena Ablaze", { input: Input.Auto, animFrames: 96,
  node: Node.Forte, type: Type.Skill, bullets: [{ hitFrame: 57, mv: 4235, offtune: 1920 }, { hitFrame: 70, mv: 16940,
  offtune: 7680 }]});

const Intro = lupaAction("Intro - Try Focusing, Eh?", { input: Input.Intro, lacks: WILD_HUNT,
  endPosition: Position.Midair, qteFrames: 10, animFrames: 70, blocks: { swap: 60 }, animPriority: { 60: 2 },
  castPriority: 11, motionStop: [6, 60], node: Node.Intro, cast: Cast.Intro, type: Type.Intro, bullets: [
    { hitFrame: 24, mv: 2976, energy: 150, offtune: 1409 },
    { hitFrame: 34, mv: 4216, energy: 213, offtune: 1996 },
    { hitFrame: 38, commitFrame: 34, mv: 4216, energy: 213, offtune: 1996 },
    { hitFrame: 43, commitFrame: 34, mv: 4216, energy: 213, offtune: 1996 },
    { hitFrame: 47, commitFrame: 34, mv: 4216, energy: 213, offtune: 1996 },
  ]});
const MA3 = lupaAction("Mid-air - Flaming Star 3", { castStamina: -500, input: Input.Basic, inputPriority: 1,
  after: [MA2, Intro],
  castPosition: Position.Midair, animFrames: 71, animPriority: { 0: 6, 46: 2 }, castPriority: 2, node: Node.Normal,
  cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 19, mv: 2848, energy: 43, concerto: 85, offtune: 1348, forte1: 21100 },
    { hitFrame: 50, mv: 2848, energy: 43, concerto: 85, offtune: 1348, forte1: 21100 },
  ]});

const MA = lupaAction("Mid-air - Flaming Star: Plunge", { castStamina: -3000, input: Input.Basic,
  castPosition: Position.Midair,
  after: [MA3], endPosition: Position.Grounded, animFrames: 69, animPriority: { 0: 6, 40: 2 }, castPriority: 3,
  node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 26, mv: 2620, energy: 39, concerto: 78, offtune: 1240, forte1: 12500 },
    { hitFrame: 40, mv: 5239, energy: 78, concerto: 155, offtune: 2480, forte1: 25000 },
    { hitFrame: 55, mv: 2620, energy: 39, concerto: 78, offtune: 1240, forte1: 12500 },
  ]});
const EBA = lupaAction("Basic - Flaming Star: Starfall", { input: Input.Basic, inputPriority: 1, after: [MA],
  castPosition: Position.Grounded, animFrames: 73, castPriority: 2, node: Node.Normal, cast: Cast.Basic,
  type: Type.Basic, bullets: [
    { hitFrame: 6, mv: 1265, energy: 19, concerto: 38, offtune: 599, forte1: 9400 },
    { hitFrame: 13, commitFrame: 6, mv: 1265, energy: 19, concerto: 38, offtune: 599, forte1: 9400 },
    { hitFrame: 20, commitFrame: 6, mv: 1265, energy: 19, concerto: 38, offtune: 599, forte1: 9400 },
    { hitFrame: 28, commitFrame: 6, mv: 1265, energy: 19, concerto: 38, offtune: 599, forte1: 9400 },
    { hitFrame: 42, mv: 11806, energy: 175, concerto: 350, offtune: 5589, forte1: 87400 },
  ]});
const BA2 = lupaAction("Basic - Flaming Star 2", { input: Input.Basic, inputPriority: 1, after: [BA1, DC, EBA, Skill1,
  Skill2], castPosition: Position.Grounded, animFrames: 32, castPriority: 2, node: Node.Normal, cast: Cast.Basic,
  type: Type.Basic, bullets: [{ hitFrame: 10, mv: 9008, energy: 134, concerto: 267, offtune: 4264, forte1: 66700 }]});
const BA3 = lupaAction("Basic - Flaming Star 3", { input: Input.Basic, inputPriority: 1, after: [BA2],
  castPosition: Position.Grounded, endPosition: Position.Midair, animFrames: 67, castPriority: 2, node: Node.Normal,
  cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 20, mv: 7884, energy: 117, concerto: 234, offtune: 3732, forte1: 58400 },
    { hitFrame: 24, mv: 1314, energy: 20, concerto: 39, offtune: 622, forte1: 9800 },
    { hitFrame: 30, mv: 1314, energy: 20, concerto: 39, offtune: 622, forte1: 9800 },
    { hitFrame: 35, mv: 1314, energy: 20, concerto: 39, offtune: 622, forte1: 9800 },
    { hitFrame: 41, mv: 1314, energy: 20, concerto: 39, offtune: 622, forte1: 9800 },
    { hitFrame: 46, mv: 1314, energy: 20, concerto: 39, offtune: 622, forte1: 9800 },
    { hitFrame: 51, mv: 1314, energy: 20, concerto: 39, offtune: 622, forte1: 9800 },
  ]});
const BA4 = lupaAction("Basic - Flaming Star 4", { input: Input.Basic, inputPriority: 1, after: [BA3],
  castPosition: Position.Grounded, animFrames: 89, castPriority: 2, node: Node.Normal, cast: Cast.Basic,
  type: Type.Basic, bullets: [
    { hitFrame: 10, mv: 7387, energy: 110, concerto: 219, offtune: 3497, forte1: 54700 },
    { hitFrame: 47, mv: 7387, energy: 110, concerto: 219, offtune: 3497, forte1: 54700 },
    { hitFrame: 66, mv: 4925, energy: 73, concerto: 146, offtune: 2331, forte1: 36500 },
    { hitFrame: 73, mv: 4925, energy: 73, concerto: 146, offtune: 2331, forte1: 36500 },
  ]});
const EMA3 = lupaAction("Mid-air - Firestrike", { castStamina: -3000, input: Input.Basic, inputPriority: 2,
  after: [MA2, Intro],
  castPosition: Position.Midair, minForte1: 500000, endPosition: Position.Grounded, animFrames: 71,
  animPriority: { 0: 6, 46: 2 }, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Heavy, bullets: [
    { hitFrame: 32, mv: 2848, energy: 43, concerto: 500, offtune: 1348 },
    { hitFrame: 50, mv: 2848, energy: 43, concerto: 500, offtune: 1348 },
  ], castForte1: -500000, castForte2: 1});
const EIntro = lupaAction("Intro - Nowhere to Run!", {
  endPosition: Position.Grounded, qteFrames: 68, animFrames: 150, animPriority: { 140: 2 }, castPriority: 11,
    timestop: [6, 90], motionStop: [6, 150], node: Node.Intro, cast: Cast.Intro, type: Type.Liberation,
  input: Input.Intro, holds: WILD_HUNT,
  updateGlobal: () => {
    revokeTeam(WILD_HUNT);
    if (isHeld(LP_S6)) return;
    revokeTeam(PACK_HUNT);
    revokeTeam(GLORY);
  },
  bullets: [
    { hitFrame: 114, mv: 79357, energy: 800, offtune: 12800 },
    { hitFrame: 116, mv: 4960, energy: 50, offtune: 800 },
    { hitFrame: 120, commitFrame: 116, mv: 4960, energy: 50, offtune: 800 },
    { hitFrame: 124, commitFrame: 116, mv: 4960, energy: 50, offtune: 800 },
    { hitFrame: 129, commitFrame: 116, mv: 4960, energy: 50, offtune: 800 },
  ]});
const Outro = lupaAction("Outro - Stand by Me, Warrior", {
  animFrames: 0,
  cast: Cast.Outro, input: Input.SwapOut, minConcerto: 10000, castConcerto: -10000,
  updateBuffs: () => queueQTE(LUPA_OUTRO),
});

const PACK_HUNT = new Buff({
  name: "Lupa: Pack Hunt", maxStacks: 3, duration: 60 * 35,
  stats: [[Stat.BonusAtk, 6]], perStack: true,
  grants: [{ on: onCast(Cast.Intro), to: BuffTarget.Team }],
  applyStats: () => {
    addStat(Stat.DmgBonus, 10, Attribute.Fusion);
    const fusionCount = currentTeam().slots.filter((s) => s.resonator?.element === Attribute.Fusion).length;
    if (fusionCount >= 3) addStat(Stat.DmgBonus, 10, Attribute.Fusion);
    else if (lupaHolds(LP_S3)) addStatAs(LP_S3, Stat.DmgBonus, 10, Attribute.Fusion);
  },
});

const lupaHolds = (node: Sequence): boolean =>
  currentTeam().slots.find((m) => m.resonator === LUPA_RESONATOR)?.isHeld(node) ?? false;

const GLORY = new Buff({
  name: "Lupa: Glory", maxStacks: 3, duration: 60 * 35,
  display: () => `Lupa: Glory (${frozenStacks()} Fusion)`,
  applyStats: () => {
    if (lupaHolds(LP_S3)) { addStatAs(LP_S3, Stat.ResIgnore, 15, Attribute.Fusion); return; }
    addStat(Stat.ResIgnore, 3 * frozenStacks(), Attribute.Fusion);
    if (frozenStacks() >= 3) addStat(Stat.ResIgnore, 6, Attribute.Fusion);
  },
});

const LUPA_OUTRO = new Buff({
  name: "Lupa: Outro",
  duration: 60 * 14,
  stats: [[Stat.Amp, 20, Attribute.Fusion], [Stat.Amp, 25, Type.Basic]],
  lostOnSwap: true,
});

const WILDFIRE_BANNER = new Buff({
  name: "Lupa: Wildfire Banner",
  duration: 60 * 8,
  stats: [[Stat.BonusAtk, 12]],
  afterAction: () => { if (runningAction(fskillFUA)) revokeCurrent(WILDFIRE_BANNER); },
});

const LP_INHERENT_1 = new Inherent({ name: "Inherent: Remember My Name" });
const LP_INHERENT_2 = new Inherent({
  name: "Inherent: Applause of Victory",
  updateBuffs: () => {
    if (runningAction(Liberation)) {
      revokeTeam(GLORY);
      applyTeam(GLORY, currentTeam().slots.filter((s) => s.resonator?.element === Attribute.Fusion).length);
    }
  },
});

const LUPA_MARK = new Debuff({
  name: "Lupa: Mark",
  duration: 60 * 8,
  applyStats: () => { if (runningAction(Skill2)) addStat(Stat.MulMv, 50); },
  afterAction: () => { if (runningAction(Skill2) || runningAction(Liberation)) revokeEnemy(LUPA_MARK); },
});

const LUPA_BACKUP_READY = new Buff({
    name: "Lupa: Set the Arena Ablaze",
    duration: 60 * 8,
    updateBuffs: () => {
        if (casting(Cast.Liberation) && currentTeam().slot.resonator !== LUPA_RESONATOR) {
            queueOn(LUPA_RESONATOR, fskillFUA);
            revokeTeam(LUPA_BACKUP_READY);
        }
    }
});

const NAMELESS_ONE = new Buff({
  name: "Lupa S1: Behold the Nameless One",
  duration: 60 * 10,
  stats: [[Stat.CritRate, 20]],
});
const LP_S1 = new Sequence({
  name: "Lupa S1: Behold the Nameless One",
  grants: [{ on: onAction(Liberation), buff: NAMELESS_ONE }],
  updateDebuffs: () => { if (runningAction(Liberation)) addGain({ concerto: 1000 }); },
});

const HER_HUNTING_FIELD = new Buff({
  name: "Lupa S2: Every Ground, Her Hunting Field", maxStacks: 2, duration: 60 * 30,
  stats: [[Stat.DmgBonus, 20, Attribute.Fusion]], perStack: true,
});
const LP_S2 = new Sequence({
  name: "Lupa S2: Every Ground, Her Hunting Field",
  updateBuffs: () => {
    if (runningAction(Liberation) || runningAction(EHA3) || runningAction(EHA4) || runningAction(EMA3))
      applyTeam(HER_HUNTING_FIELD, 1);
  },
});

const LP_S3 = new Sequence({
  name: "Lupa S3: Wolflame Howls in Her Wake",
  applyStats: () => { if (runningAction(EIntro)) addStat(Stat.MulMv, 100); },
});

const LP_S4 = new Sequence({
  name: "Lupa S4: High and Aflame Is Her Banner",
  applyStats: () => { if (runningAction(UFSkill)) addStat(Stat.MulMv, 125); },
});

const THUNDEROUS_TRIUMPH = new Buff({
  name: "Lupa S5: Embrace the Thunderous Triumph",
  duration: 60 * 10,
  stats: [[Stat.DmgBonus, 15, Type.Liberation]],
});
const LP_S5 = new Sequence({
  name: "Lupa S5: Embrace the Thunderous Triumph",
  updateBuffs: () => { if (runningAction(Intro) || runningAction(EIntro)) applyCurrent(THUNDEROUS_TRIUMPH, 1); },
});

const LP_S6 = new Sequence({
  name: "Lupa S6: To the Brightest Flaming Star",
  applyStats: () => {
    if (runningAction(UFSkill) || runningAction(Liberation) || runningAction(EIntro)) addStat(Stat.DefPen, 30);
  },
  updateDebuffs: () => { if (runningAction(Skill2)) addGain({ forte1: 1000000 }); },
});

const LP_SEQUENCES = [LP_S1, LP_S2, LP_S3, LP_S4, LP_S5, LP_S6];

const LUPA_TALENTS = new Talent({
  name: "Lupa: Talents",
  stats: [[Stat.CritRate, 8], [Stat.BonusAtk, 11.9999997]],
});

// const LUPA_MATRIX_TEAM = new Buff({
//   name: "Lupa: Matrix Buff", duration: 60 * 30,
//   stats: [[Stat.DmgBonus, 20, Attribute.Fusion]],
// });
// const LUPA_MATRIX = matrix("Lupa", 20, {
//   updateBuffs: () => { if (casting(Cast.Liberation)) applyTeam(LUPA_MATRIX_TEAM); },
// });

const LUPA_RESONATOR = new Resonator({
  id: 1207,
  body: Body.FemaleM,
  release: 2.45,
  name: "Lupa",
  // matrix: LUPA_MATRIX,
  stats: [[Stat.BaseHp, 11912.5], [Stat.BaseAtk, 387.5], [Stat.BaseDef, 1185.5534]],
  talent: LUPA_TALENTS,
  inherent1: LP_INHERENT_1,
  inherent2: LP_INHERENT_2,
  element: Attribute.Fusion,
  weapon: WeaponType.Broadblade,
  color: "#e8483a",
  actions: [BA1, BA1.swapIn(), BA2, BA3, BA4, EBA, MA, DC, MA1, MA1.swapIn(), MA2, MA3, HA, EMA3, EHA3, EHA4, Skill1,
    Skill2, USkill, USkill.onInput(Input.Basic), Liberation, FSkill, UFSkill, Intro, EIntro, Outro],
  maxEnergy: 12500,
  forteScale: [0.0001, 1, 1, 1, 1],
  maxForte1: 1000000,
  maxForte2: 2,

  updateGlobal: () => {
    if (casting(Cast.Intro) && stacksOfTeam(PACK_HUNT) === 2) applyTeam(WILD_HUNT, 1);
  },

  updateBuffs: () => {
    if (runningAction(Skill2) || runningAction(EHA3) || runningAction(EHA4) || runningAction(EMA3) ||
        runningAction(Liberation) || runningAction(FSkill) || runningAction(UFSkill)) {
      applyCurrent(WILDFIRE_BANNER, 1);
    }
    if (runningAction(MA2) || runningAction(MA3) || runningAction(EMA3)) return;
    for (let p = previousPress(); p; p = p.formOf) {
      if (p === MA1 || p === MA2) chainAs(p);
    }
  },

});

const MA12 = new ActionGroup("Mid-air - Flaming Star 12", [MA1, MA2]);

const LP_LOOP = new Rotation([
  SWAPIN, BA1.hit(), Skill1,
  
  EIntro, HERON.instaDash(), STONEWALL_BRACER_1.instaDash(), Intro, LIONESS_OF_GLORY, Liberation,
  USkill, MA12, EMA3, EHA4, UFSkill, Outro,
]);

export const LUPA = new Loadout({
  id: 12071,
  resonator: LUPA_RESONATOR,
  weapons: [WILDFIRE_MARK, NEW_STD_BRAUDBLADE, LUSTROUS_RAZOR, AUTUMNTRACE],
  echoes: new Echoes({
    sets: [
    new EchoLoadout(LIONESS_OF_GLORY_MAINSLOT, CLAWPRINT_5PC),
    new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC),
      new EchoLoadout(STONEWALL_BRACER_MAINSLOT, MOONLIT_CLOUDS_5PC).requires(JINGRAN_RESONATOR),
  ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Fusion3,
      Mainstat.ATK1),
    substats: substats(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Liberation, Substat.FlatAtk,
      Substat.Skill),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Liberation, Substat.FlatAtk,
      Substat.Skill, Substat.Heavy),
  }),
  rotation: { 0: LP_LOOP },
  sequences: LP_SEQUENCES,
});
