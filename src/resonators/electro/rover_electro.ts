import { Rarity, Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { casting, onAction, runningAction, runningAnyOf, queue, queueQTE, applyCurrent, applyTeam, revokeTeam, isHeld, revokeCurrent, forte2, addForte2, setForte1, setForte2, addStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { ActionGroup, Action, Cooldown, SWAP, JUMP, SUCCESSFUL_DODGE, DASH } from "../../engine/def/action.js";
import { tuneBreak, SWORD_BREAK } from "../../engine/def/tunebreak.js";
import { inflictElectroFlare, inflictedNegativeStatus, HEALS } from "../../engine/def/status.js";
import { EMERALD_OF_GENESIS } from "../../weapons/standard.js";
import { HERON_MAINSLOT, MOONLIT_CLOUDS_5PC, HERON } from "../../echoes/jinzhou.js";
import { SOULFRAYER_MAINSLOT, SWORN_VIGIL_5PC, ELECTRIC_REFLECTION_5PC, SUHSIN_MAINSLOT, SOULFRAYER, SUHSIN } from "../../echoes/mengzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { BLAZING_BRILLIANCE, RED_SPRING, UNSPOKEN_RUE } from "../../weapons/sword.js";
import { FEATHER_EDGE } from "../../weapons/battlepass.js";
import { HSIN_RESONATOR } from "./hsin.js";
import { START } from "../../engine/def/markers.js";

function roverAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Electro, scaling: Scaling.Atk, ...def });
}

const BA1 = roverAction("Basic - Deterrence 1", { input: Input.Basic, castPosition: Position.Grounded, animFrames: 22,
  castPriority: 2, bullets: [{ hitFrame: 14, mv: 5108, energy: 92, concerto: 331, offtune: 2936, forte1: 612 }],
  node: Node.Normal, cast: Cast.Basic, type: Type.Basic});
const ParryStance = roverAction("Heavy - Parry Stance", { castStamina: -2000, input: Input.BasicHold, animFrames: 10,
  castPriority: 2,
  node: Node.Normal, cast: Cast.Heavy, type: Type.Heavy });
const Riposte = roverAction("Basic - Riposte Strike", { input: Input.Basic, inputPriority: 1, after: [ParryStance],
  animFrames: 25, castPriority: 4, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 12, mv: 5595, energy: 101, concerto: 362, offtune: 3216, forte1: 670 }]});
const BA2 = roverAction("Basic - Deterrence 2", { input: Input.Basic, inputPriority: 1, after: [BA1, Riposte],
  animFrames: 29, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 12, mv: 2600, energy: 47, concerto: 169, offtune: 1495, forte1: 312 },
    { hitFrame: 24, mv: 3900, energy: 71, concerto: 253, offtune: 2242, forte1: 468 },
  ]});
const DC = roverAction("Dodge Counter - Deterrence", { inputPriority: 10, input: Input.Basic, after: [SUCCESSFUL_DODGE],
  castPosition: Position.Grounded, animFrames: 29, castPriority: 8, node: Node.Normal, cast: Cast.DodgeCounter,
  type: Type.Basic, bullets: [
    { hitFrame: 12, mv: 7425, energy: 59, concerto: 211, offtune: 1868, forte1: 890 },
    { hitFrame: 24, mv: 7425, energy: 59, concerto: 211, offtune: 1868, forte1: 890 },
  ]});
const BA3 = roverAction("Basic - Deterrence 3", { input: Input.Basic, inputPriority: 1, after: [BA2, DC],
  animFrames: 48, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 30, mv: 1327, energy: 24, concerto: 86, offtune: 763, forte1: 159 },
    { hitFrame: 36, commitFrame: 30, mv: 1327, energy: 24, concerto: 86, offtune: 763, forte1: 159 },
    { hitFrame: 42, commitFrame: 30, mv: 1327, energy: 24, concerto: 86, offtune: 763, forte1: 159 },
    { hitFrame: 48, commitFrame: 30, mv: 1327, energy: 24, concerto: 86, offtune: 763, forte1: 159 },
    { hitFrame: 54, commitFrame: 30, mv: 1327, energy: 24, concerto: 86, offtune: 763, forte1: 159 },
    { hitFrame: 60, commitFrame: 30, mv: 1327, energy: 24, concerto: 86, offtune: 763, forte1: 159 },
    { hitFrame: 66, commitFrame: 30, mv: 1327, energy: 24, concerto: 86, offtune: 763, forte1: 159 },
  ]});

const APEX_RESONANCE = new Buff({
  name: "Electro Rover: Apex Resonance",
  updateBuffs: () => {
    if (casting(Cast.Outro)) leaveApex();
  },
});

const Skill1 = roverAction("Skill - Thunderclap", { input: Input.Skill, animFrames: 30, animPriority: { 32: 2 },
  castPriority: 4, cooldown: 60 * 10, node: Node.Skill, cast: Cast.Skill, type: Type.Skill, bullets: [
    { hitFrame: 24, mv: 10020, energy: 567, concerto: 490, offtune: 2134, forte1: 445 },
    { hitFrame: 30, mv: 10020, energy: 567, concerto: 490, offtune: 2134, forte1: 445 },
  ]});
const Skill2 = roverAction("Basic - Repel", { input: Input.Basic, inputPriority: 1, after: [Skill1], animFrames: 64,
  castPriority: 2, node: Node.Skill, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 36, mv: 5612, energy: 101, concerto: 363, offtune: 3226, forte1: 672 },
    { hitFrame: 49, mv: 8417, energy: 152, concerto: 545, offtune: 4839, forte1: 1008 },
  ]});
const MA = roverAction("Mid-air - Deterrence Plunge", { castStamina: -3000, input: Input.Basic,
  castPosition: Position.Midair,
  endPosition: Position.Grounded, animFrames: 45, animPriority: { 45: 2 }, castPriority: 6,
  bullets: [{ hitFrame: 38, mv: 10494, energy: 189, concerto: 679, offtune: 6032, forte1: 1257 }], node: Node.Normal,
  cast: Cast.Basic, type: Type.Basic});

const OVERSHOCK = {
  cooldown: new Cooldown({ frames: 60 * 25 }),
  node: Node.Forte, cast: Cast.Skill, type: Type.Skill,
};
const Overshock = roverAction("Forte Skill - Overshock",{
  input: Input.Skill, inputPriority: 1, minForte1: 12000, animFrames: 122, blocks: { swap: 122 }, motionStop: [0, 122],
    animPriority: { 122: 1 }, castPriority: 11,
  ...OVERSHOCK, bullets: [
    { hitFrame: 22, mv: 8072, energy: 87, concerto: 105, offtune: 3123 },
    { hitFrame: 28, commitFrame: 22, mv: 8072, energy: 87, concerto: 105, offtune: 3123 },
    { hitFrame: 34, commitFrame: 22, mv: 8072, energy: 87, concerto: 105, offtune: 3123 },
    { hitFrame: 40, commitFrame: 22, mv: 8072, energy: 87, concerto: 105, offtune: 3123 },
    { hitFrame: 46, commitFrame: 22, mv: 8072, energy: 87, concerto: 105, offtune: 3123 },
    { hitFrame: 52, commitFrame: 22, mv: 8072, energy: 87, concerto: 105, offtune: 3123 },
    { hitFrame: 58, commitFrame: 22, mv: 8072, energy: 87, concerto: 105, offtune: 3123 },
    { hitFrame: 104, mv: 42377, energy: 453, concerto: 549, offtune: 16392 },
    { hitFrame: 114, mv: 42377, energy: 453, concerto: 549, offtune: 16392, forte1: -12000,
      updateDebuffs: () => inflictElectroFlare(10) },
  ],
  updateBuffs: () => applyTeam(OVERSHOCK_ATK, 1),
});
const OvershockHold = roverAction("Forte Skill - Overshock (Hold)", { input: Input.SkillHold, minConcerto: 6000,
  minForte1: 12000,
  animFrames: 122, blocks: { swap: 122 }, motionStop: [2, 122], animPriority: { 122: 1 }, castPriority: 11,
  ...OVERSHOCK, bullets: [
    { hitFrame: 22, mv: 8072, energy: 87, concerto: 105, offtune: 3123 },
    { hitFrame: 28, commitFrame: 22, mv: 8072, energy: 87, concerto: 105, offtune: 3123 },
    { hitFrame: 34, commitFrame: 22, mv: 8072, energy: 87, concerto: 105, offtune: 3123 },
    { hitFrame: 40, commitFrame: 22, mv: 8072, energy: 87, concerto: 105, offtune: 3123 },
    { hitFrame: 46, commitFrame: 22, mv: 8072, energy: 87, concerto: 105, offtune: 3123 },
    { hitFrame: 52, commitFrame: 22, mv: 8072, energy: 87, concerto: 105, offtune: 3123 },
    { hitFrame: 58, commitFrame: 22, mv: 8072, energy: 87, concerto: 105, offtune: 3123 },
    { hitFrame: 104, mv: 42377, energy: 453, concerto: 549, offtune: 16392 },
    { hitFrame: 107, element: null, type: null, subtype: null, updateDebuffs: () => applyCurrent(RAGE_DRAIN, 1) },
    { hitFrame: 114, mv: 42377, energy: 453, concerto: 549, offtune: 16392, forte1: -12000,
      updateDebuffs: () => inflictElectroFlare(10) },
  ], castConcerto: -6000, resetForte2: true,
  castForte2: 10000,
  updateBuffs: () => applyCurrent(APEX_RESONANCE, 1),
});
const BA4 = roverAction("Basic - Deterrence 4", { input: Input.Basic, inputPriority: 1, after: [BA3, Overshock,
  OvershockHold], animFrames: 78, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 54, mv: 7282, energy: 131, concerto: 471, offtune: 4186, forte1: 873 },
    { hitFrame: 67, mv: 10922, energy: 197, concerto: 707, offtune: 6279, forte1: 1309 },
  ]});

const ThrumSpectro1 = roverAction("Skill - Thrum of All Sounds: Spectro 1", { input: Input.Skill, inputPriority: 1,
  castPosition: Position.Grounded, minForte2: 1, holds: APEX_RESONANCE, animFrames: 21, animPriority: { 21: 2 },
  castPriority: 2, bullets: [{ hitFrame: 14, mv: 9912, energy: 90, concerto: 323, offtune: 7160, forte2: 394 }],
  node: Node.Forte, cast: Cast.Skill, type: Type.Skill, element: Attribute.Spectro,
  hitGlobal: () => queue(ThunderBane) });
const ThrumSpectro2 = roverAction("Skill - Thrum of All Sounds: Spectro 2", { input: Input.Skill, inputPriority: 2,
  after: [ThrumSpectro1], castPosition: Position.Grounded, minForte2: 1, holds: APEX_RESONANCE, animFrames: 50,
  animPriority: { 43: 2 }, castPriority: 3, node: Node.Forte, cast: Cast.Skill, type: Type.Skill,
  element: Attribute.Spectro, hitGlobal: () => queue(ThunderBane), bullets: [
    { hitFrame: 14, mv: 4906, energy: 55, concerto: 197, offtune: 4374, forte2: 241 },
    { hitFrame: 35, mv: 4906, energy: 55, concerto: 197, offtune: 4374, forte2: 241 },
    { hitFrame: 64, commitFrame: 23, mv: 6541, energy: 73, concerto: 263, offtune: 5832, forte2: 321 },
  ]});
const ThrumSpectro3 = roverAction("Skill - Thrum of All Sounds: Spectro 3", { input: Input.Skill, inputPriority: 2,
  after: [ThrumSpectro2], castPosition: Position.Grounded, minForte2: 1, holds: APEX_RESONANCE, animFrames: 42,
  animPriority: { 50: 0 }, castPriority: 2, node: Node.Forte, cast: Cast.Skill, type: Type.Skill,
  element: Attribute.Spectro, hitGlobal: () => queue(ThunderBane), bullets: [
    { hitFrame: 7, mv: 10206, energy: 87, concerto: 311, offtune: 6902, forte2: 380 },
    { hitFrame: 35, mv: 15308, energy: 130, concerto: 466, offtune: 10352, forte2: 570 },
  ]});
const ThrumHavoc1 = roverAction("Skill - Thrum of All Sounds: Havoc 1", { input: Input.Skill, inputPriority: 2,
  after: [ThrumSpectro3], castPosition: Position.Grounded, minForte2: 1, holds: APEX_RESONANCE, animFrames: 47,
  animPriority: { 47: 0 }, castPriority: 2, node: Node.Forte, cast: Cast.Skill, type: Type.Skill,
  element: Attribute.Havoc, hitGlobal: () => queue(ThunderBane), bullets: [
    { hitFrame: 15, mv: 1498, energy: 20, concerto: 72, offtune: 1592, forte2: 88 },
    { hitFrame: 21, commitFrame: 15, mv: 1498, energy: 20, concerto: 72, offtune: 1592, forte2: 88 },
    { hitFrame: 27, commitFrame: 15, mv: 1498, energy: 20, concerto: 72, offtune: 1592, forte2: 88 },
    { hitFrame: 40, mv: 10482, energy: 140, concerto: 502, offtune: 11144, forte2: 614 },
  ]});
const ThrumHavoc2 = roverAction("Skill - Thrum of All Sounds: Havoc 2", { input: Input.Skill, inputPriority: 2,
  after: [ThrumHavoc1], castPosition: Position.Grounded, minForte2: 1, holds: APEX_RESONANCE, animFrames: 49,
  animPriority: { 50: 0 }, castPriority: 2, node: Node.Forte, cast: Cast.Skill, type: Type.Skill,
  element: Attribute.Havoc, hitGlobal: () => queue(ThunderBane), bullets: [
    { hitFrame: 6, mv: 1383, energy: 22, concerto: 79, offtune: 1738, forte2: 96 },
    { hitFrame: 10, commitFrame: 6, mv: 1383, energy: 22, concerto: 79, offtune: 1738, forte2: 96 },
    { hitFrame: 13, commitFrame: 6, mv: 1383, energy: 22, concerto: 79, offtune: 1738, forte2: 96 },
    { hitFrame: 17, commitFrame: 6, mv: 1383, energy: 22, concerto: 79, offtune: 1738, forte2: 96 },
    { hitFrame: 21, mv: 8298, energy: 131, concerto: 470, offtune: 10428, forte2: 574 },
  ]});
const ThrumHavoc3 = roverAction("Skill - Thrum of All Sounds: Havoc 3", { input: Input.Skill, inputPriority: 2,
  after: [ThrumHavoc2], castPosition: Position.Grounded, minForte2: 1, holds: APEX_RESONANCE, animFrames: 68,
  animPriority: { 68: 1 }, castPriority: 2, node: Node.Forte, cast: Cast.Skill, type: Type.Skill,
  element: Attribute.Havoc, hitGlobal: () => queue(ThunderBane), bullets: [
    { hitFrame: 8, mv: 6251, energy: 87, concerto: 312, offtune: 6913, forte2: 381 },
    { hitFrame: 49, mv: 6251, energy: 87, concerto: 312, offtune: 6913, forte2: 381 },
    { hitFrame: 67, commitFrame: 49, mv: 2084, energy: 29, concerto: 104, offtune: 2305, forte2: 127 },
    { hitFrame: 70, commitFrame: 49, mv: 2084, energy: 29, concerto: 104, offtune: 2305, forte2: 127 },
    { hitFrame: 73, commitFrame: 49, mv: 2084, energy: 29, concerto: 104, offtune: 2305, forte2: 127 },
    { hitFrame: 76, commitFrame: 49, mv: 2084, energy: 29, concerto: 104, offtune: 2305, forte2: 127 },
  ]});
const ThrumAeroLeap = roverAction("Skill - Thrum of All Sounds: Aero (Hold)", { input: Input.SkillHold,
  castPosition: Position.Grounded, minForte2: 1, holds: APEX_RESONANCE, endPosition: Position.Midair, animFrames: 28,
  animPriority: { 47: 2 }, castPriority: 2,
  bullets: [{ hitFrame: 20, mv: 15809, energy: 128, concerto: 459, offtune: 10200, forte2: 561 }],
  node: Node.Forte, cast: Cast.Skill, type: Type.Skill, element: Attribute.Aero,
    hitGlobal: () => queue(ThunderBane) });
const ThrumAeroPlunge = roverAction("Skill - Thrum of All Sounds: Aero (Plunge)", { input: Input.SkillHold,
  castPosition: Position.Midair, minForte2: 1, holds: APEX_RESONANCE, endPosition: Position.Grounded,
  animFrames: 50, animPriority: { 50: 1 }, castPriority: 2,
  bullets: [{ hitFrame: 38, mv: 28248, energy: 208, concerto: 748, offtune: 16613, forte2: 914 }],
  node: Node.Forte, cast: Cast.Skill, type: Type.Skill, element: Attribute.Aero,
    hitGlobal: () => queue(ThunderBane) });
const ThrumAeroFinal = roverAction("Skill - Thrum of All Sounds: Silencing Blade", { input: Input.Skill,
  inputPriority: 2, after: [ThrumHavoc3, ThrumAeroPlunge], castPosition: Position.Grounded, minForte2: 1,
  holds: APEX_RESONANCE, animFrames: 102, animPriority: { 107: 2 }, castPriority: 2, node: Node.Forte,
  cast: Cast.Skill, type: Type.Skill, element: Attribute.Aero, hitGlobal: () => queue(ThunderBane), bullets: [
    { hitFrame: 6, mv: 4707, energy: 46, concerto: 165, offtune: 3657, forte2: 202 },
    { hitFrame: 11, mv: 4707, energy: 46, concerto: 165, offtune: 3657, forte2: 202 },
    { hitFrame: 17, mv: 4707, energy: 46, concerto: 165, offtune: 3657, forte2: 202 },
    { hitFrame: 22, mv: 4707, energy: 46, concerto: 165, offtune: 3657, forte2: 202 },
    { hitFrame: 27, mv: 4707, energy: 46, concerto: 165, offtune: 3657, forte2: 202 },
    { hitFrame: 77, mv: 23533, energy: 229, concerto: 823, offtune: 18283, forte2: 1006 },
  ]});

const ThunderBane = roverAction("Forte Skill - Thunder Bane", { node: Node.Forte, type: Type.Skill,
  bullets: [{ hitFrame: 2, mv: 3977 }] });

const Liberation = roverAction("Liberation - Ultimate Tactics", { input: Input.Liberation, animFrames: 224,
  castPriority: 10, bullets: [{ hitFrame: 190, mv: 119286, offtune: 57600 }], timestop: [0, 224], motionStop: [0, 224],
  cooldown: 60 * 25, node: Node.Liberation, cast: Cast.Liberation, type: Type.Liberation, castEnergy: -12500 });
const Intro = roverAction("Intro - Thunderous Fury", { input: Input.Intro, endPosition: Position.Grounded,
  qteFrames: 70, animFrames: 72, blocks: { swap: 72 }, motionStop: [5, 37], castPriority: 11,
  node: Node.Intro, cast: Cast.Intro, type: Type.Intro, bullets: [
    { hitFrame: 44, mv: 3341, energy: 60, concerto: 216, offtune: 1920, forte1: 1060 },
    { hitFrame: 50, commitFrame: 44, mv: 3341, energy: 60, concerto: 216, offtune: 1920, forte1: 1060 },
    { hitFrame: 68, mv: 10021, energy: 180, concerto: 648, offtune: 5760, forte1: 3180 },
  ],
  updateBuffs: () => revokeTeam(OVERSHOCK_ATK),
});
const Outro = roverAction("Outro - Rumbling Thunders", { animFrames: 0,
  cast: Cast.Outro, input: Input.SwapOut, minConcerto: 10000, castConcerto: -10000, resetForte2: true,
  updateBuffs: () => queueQTE(ELECTRO_CORE),
});

const RAGE_DRAIN: Buff = new Buff({
  name: "Electro Rover: Thunder Rage Drain",
  tick: {
    every: 30,
    fire: () => {
      if (forte2() > 10000) setForte2(10000);
      if (addForte2(-500) > 0) return;
      setForte2(0);
      leaveApex();
    },
  },
});
function leaveApex(): void {
  revokeCurrent(APEX_RESONANCE);
  revokeCurrent(RAGE_DRAIN);
  setForte1(0);
}

const OVERSHOCK_ATK = new Buff({
  name: "Electro Rover: Overshock ATK",
  duration: 60 * 20,
  stats: [[Stat.BonusAtk, 10]],
});

const ER_INHERENT_1 = new Inherent({ name: "Inherent: Decipher" });

const REGRESSION = new Buff({
  name: "Inherent: Regression",
  duration: 60 * 20,
  stats: [[Stat.DmgBonus, 20, Type.Skill]],
  lostOnSwap: true,
});
const ER_INHERENT_2 = new Inherent({
  name: "Inherent: Regression",
  grants: [{ on: onAction(OvershockHold), buff: REGRESSION }],
});

const ELECTRO_CORE = new Buff({
  name: "Electro Rover: Electro Core",
  duration: 60 * 20,
  updateDebuffs: () => {
    if (inflictedNegativeStatus()) {
      applyCurrent(ER_OUTRO, 1);
      revokeCurrent(ELECTRO_CORE);
    }
  },
  lostOnSwap: true,
});
const ER_OUTRO = new Buff({
  name: "Electro Rover: Outro",
  duration: 60 * 14,
  stats: [[Stat.Amp, 25]],
  lostOnSwap: true,
});

const ER_S1 = new Sequence({ name: "Electro Rover S1: Celestial Ingenuity" });

const ER_S2 = new Sequence({
  name: "Electro Rover S2: Thousandfold Artifice",
  updateDebuffs: () => {
    if (runningAction(Liberation)) inflictElectroFlare(5);
  },
});

const ER_S3 = new Sequence({
  name: "Electro Rover S3: Alchemy of Wonders",
  applyStats: () => {
    if (runningAction(Overshock) || runningAction(OvershockHold)) addStat(Stat.MulMv, 20);
  },
});

const ER_S4 = new Sequence({
  name: "Electro Rover S4: Earthquaking Rumble",
  applyStats: () => { if (runningAction(Liberation)) addStat(Stat.MulMv, 20); },
});

const ER_S5 = new Sequence({
  name: "Electro Rover S5: Principle of Change",
  applyStats: () => { if (isHeld(APEX_RESONANCE)) addStat(Stat.CritDmg, 20); },
});

const ER_S6 = new Sequence({
  name: "Electro Rover S6: Mind's Depths in a Casket",
  applyStats: () => { if (runningAction(ThunderBane) || runningAnyOf(THRUMS)) addStat(Stat.MulMv, 20); },
});

const ROVER_ELECTRO_TALENTS = new Talent({
  name: "Electro Rover: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.CritRate, 8]],
});



const ThrumMaHavoc1 = roverAction("Skill - Thrum of All Sounds: Havoc 1 (Mid-Air)", { input: Input.Skill,
  inputPriority: 1, castPosition: Position.Midair, minForte2: 1, holds: APEX_RESONANCE, animFrames: 14,
  animPriority: { 14: 1 }, castPriority: 2, node: Node.Forte,
  bullets: [{ hitFrame: 12, mv: 5063, energy: 59, concerto: 210, offtune: 4660, forte2: 256 }],
  cast: Cast.Skill, type: Type.Skill, element: Attribute.Havoc, hitGlobal: () => queue(ThunderBane) });
const ThrumMaHavoc2 = roverAction("Skill - Thrum of All Sounds: Havoc 2 (Mid-Air)", { input: Input.Skill,
  inputPriority: 2, after: [ThrumMaHavoc1], castPosition: Position.Midair, minForte2: 1, holds: APEX_RESONANCE,
  animFrames: 17, animPriority: { 16: 1 }, castPriority: 2, node: Node.Forte,
  bullets: [{ hitFrame: 12, mv: 6382, energy: 67, concerto: 241, offtune: 5340, forte2: 294 }],
  cast: Cast.Skill, type: Type.Skill, element: Attribute.Havoc, hitGlobal: () => queue(ThunderBane) });
const ThrumMaHavoc3 = roverAction("Skill - Thrum of All Sounds: Havoc 3 (Mid-Air)", { input: Input.Skill,
  inputPriority: 2, after: [ThrumMaHavoc2], castPosition: Position.Midair, minForte2: 1, holds: APEX_RESONANCE,
  animFrames: 48, animPriority: { 48: 1 }, castPriority: 2, node: Node.Forte, cast: Cast.Skill, type: Type.Skill,
  element: Attribute.Havoc, hitGlobal: () => queue(ThunderBane), bullets: [
    { hitFrame: 9, mv: 9151, energy: 68, concerto: 243, offtune: 5395, forte2: 297 },
    { hitFrame: 19, mv: 9151, energy: 68, concerto: 243, offtune: 5395, forte2: 297 },
    { hitFrame: 34, mv: 9428, energy: 70, concerto: 251, offtune: 5558, forte2: 306 },
  ]});
const ThrumMaAero1 = roverAction("Skill - Thrum of All Sounds: Aero 1 (Mid-Air)", { input: Input.Skill,
  inputPriority: 2, after: [ThrumMaHavoc3], castPosition: Position.Midair, minForte2: 1, holds: APEX_RESONANCE,
  animFrames: 19, animPriority: { 19: 0 }, castPriority: 2,
  bullets: [{ hitFrame: 11, mv: 8461, energy: 81, concerto: 289, offtune: 6412, forte2: 353 }],
  node: Node.Forte, cast: Cast.Skill, type: Type.Skill, element: Attribute.Aero,
    hitGlobal: () => queue(ThunderBane) });
const ThrumMaAero2 = roverAction("Skill - Thrum of All Sounds: Aero 2 (Mid-Air)", { input: Input.Skill,
  inputPriority: 2, after: [ThrumMaAero1], castPosition: Position.Midair, minForte2: 1, holds: APEX_RESONANCE,
  animFrames: 21, animPriority: { 21: 0 }, castPriority: 2,
  bullets: [{ hitFrame: 16, mv: 9741, energy: 89, concerto: 319, offtune: 7072, forte2: 389 }],
  node: Node.Forte, cast: Cast.Skill, type: Type.Skill, element: Attribute.Aero,
    hitGlobal: () => queue(ThunderBane) });
const ThrumAeroPlungeStage = ThrumAeroPlunge.variant(ThrumAeroPlunge.name, { input: Input.Skill, inputPriority: 2,
  after: [ThrumMaAero2], castPosition: Position.Midair, minForte2: 1, holds: APEX_RESONANCE });
ThrumAeroPlungeStage.formOf = ThrumAeroPlunge;

const THRUMS = new Set<Action>([
  ThrumSpectro1, ThrumSpectro2, ThrumSpectro3,
  ThrumHavoc1, ThrumHavoc2, ThrumHavoc3,
  ThrumAeroFinal, ThrumAeroLeap,
  ThrumMaHavoc1, ThrumMaHavoc2, ThrumMaHavoc3,
  ThrumMaAero1, ThrumMaAero2, ThrumAeroPlunge, ThrumAeroPlungeStage,
]);

const ROVER_ELECTRO_RESONATOR = new Resonator({
  id: 1309,
  body: Body.MaleM,
  release: 3.5,
  name: "Electro Rover",
  altName: "Rover: Electro",
  stats: [[Stat.BaseHp, 10775], [Stat.BaseAtk, 437.5], [Stat.BaseDef, 1136.6646]],
  talent: ROVER_ELECTRO_TALENTS,
  inherent1: ER_INHERENT_1,
  inherent2: ER_INHERENT_2,
  element: Attribute.Electro,
  weapon: WeaponType.Sword,
  color: "#b98ce8",
  actions: [BA1, BA1.swapIn(), BA2, BA3, BA4, ParryStance, Riposte, DC, Skill1, Skill2, MA, MA.swapIn(), Overshock,
    OvershockHold, ThrumSpectro1,
    ThrumSpectro2, ThrumSpectro3, ThrumHavoc1, ThrumHavoc2, ThrumHavoc3, ThrumAeroFinal, ThrumAeroLeap, ThrumMaHavoc1,
    ThrumMaHavoc2, ThrumMaHavoc3, ThrumMaAero1, ThrumMaAero2, ThrumAeroPlunge, ThrumAeroPlungeStage, Liberation,
    Intro, Outro,
    tuneBreak(90, 90, [0, 91], [0, 70], SWORD_BREAK)],
  maxEnergy: 12500,
  forteScale: [0.01, 0.01, 1, 1, 1],
  maxForte1: 12000,
  maxForte2: 10000,
  tier: Rarity.FreeS6,

  updateDebuffs: () => {
    if (runningAction(ThrumMaAero1) || runningAction(ThrumMaAero2)) applyCurrent(HEALS, 1);
  },

});

const BA1234 = new ActionGroup("Basic - Deterrence 1234", [BA1, BA2, BA3, BA4]);
const BA123 = new ActionGroup("Basic - Deterrence 123", [BA1, BA2, BA3]);

const ER_ROTATION = new Rotation([
  Intro, BA1234, Skill1, Skill2, Liberation, Overshock, HERON.instaSwap(), SOULFRAYER, SUHSIN, Outro,
]);

const THRUM_SPECTRO = new ActionGroup("Skill - Thrum of All Sounds: Spectro 123", [
  ThrumSpectro1, ThrumSpectro2, ThrumSpectro3,
]);
const THRUM_HAVOC = new ActionGroup("Skill - Thrum of All Sounds: Havoc 123", [
  ThrumHavoc1, ThrumHavoc2, ThrumHavoc3,
]);
const THRUM_AERO = new ActionGroup("Skill - Thrum of All Sounds: Aero Plunge + Silencing Blade", [
  ThrumAeroPlunge, ThrumAeroFinal,
]);

const ER_ROTATION_MDPS = new Rotation([
  Intro, BA1234, Skill1, Skill2, OvershockHold, Liberation,
  JUMP,THRUM_AERO.hit(-1),
  JUMP,THRUM_AERO.hit(-1),
  JUMP,THRUM_AERO.hit(-1),
  JUMP,THRUM_AERO.instaSwap(),
  SUHSIN, Outro,
]);

export const ROVER_ELECTRO = new Loadout({
  id: 13091,
  resonator: ROVER_ELECTRO_RESONATOR,
  weapons: [EMERALD_OF_GENESIS, BLAZING_BRILLIANCE, RED_SPRING, UNSPOKEN_RUE, FEATHER_EDGE],
  echoes: new Echoes({
    sets: [
    new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC),
    //new EchoLoadout(SUHSIN_MAINSLOT, ELECTRIC_REFLECTION_5PC),
    new EchoLoadout(SOULFRAYER_MAINSLOT, ELECTRIC_REFLECTION_5PC).requires(HSIN_RESONATOR),
    new EchoLoadout(SUHSIN_MAINSLOT, SWORN_VIGIL_5PC),
    //new EchoLoadout(SOUL_OF_DESPAIR, SWORN_VIGIL_5PC),
  ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Electro3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.Skill, Substat.AtkPct, Substat.FlatAtk,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Skill, Substat.FlatAtk,
      Substat.Liberation, Substat.Basic),
  }),
    rotation: ER_ROTATION,
  sequences: [
    ER_S1, ER_S2,
    ER_S3, ER_S4, ER_S5, ER_S6
  ],
});

export const ROVER_ELECTRO_MDPS = new Loadout({
  id: 13092,
  resonator: ROVER_ELECTRO_RESONATOR,
  weapons: [BLAZING_BRILLIANCE, EMERALD_OF_GENESIS, RED_SPRING, UNSPOKEN_RUE, FEATHER_EDGE],
  echoes: new Echoes({
    sets: [
    new EchoLoadout(SUHSIN_MAINSLOT, SWORN_VIGIL_5PC),
  ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Electro3,
      Mainstat.ATK1),
    substats: substats(Substat.CritRate, Substat.CritDmg, Substat.Skill, Substat.AtkPct, Substat.FlatAtk,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Skill, Substat.FlatAtk,
      Substat.Liberation, Substat.Basic),
  }),
  rotation: ER_ROTATION_MDPS,
  sequences: [ER_S1, ER_S2, ER_S3, ER_S4, ER_S5, ER_S6],
});
