import { Rarity, Stat, Attribute, WeaponType, Type, Subtype, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence, matrix } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { appliedByMember, casting, currentCast, runningAction, runningAnyOf, currentMember, currentTeam, isActive, reduceCooldown, queue, applyCurrent, applyEnemy, applyOthers, applyTeam, isHeld, maxStackIncrease, consume, revokeCurrent, revokeEnemy, revokeTeam, setStacksSelf, stacksOf, stacksOfEnemy, forte2, addGain, addStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { Action, ActionGroup } from "../../engine/def/action.js";
import { tuneBreak, SWORD_BREAK, BROADBLADE_BREAK, breakWhen } from "../../engine/def/tunebreak.js";
import { AERO_EROSION, AERO_EROSION_ACTIONS, hasNegativeStatus, inflictedNegativeStatusBy, negativeStatusRung, EROSION_HASTE, HEALS } from "../../engine/def/status.js";
import { DEFIERS_THORN, RED_SPRING } from "../../weapons/sword.js";
import { EMERALD_OF_GENESIS } from "../../weapons/standard.js";
import { LUMINGLOSS, FEATHER_EDGE } from "../../weapons/battlepass.js";
import { FLEURDELYS_MAINSLOT, WINDWARD_5PC, FLEURDELYS } from "../../echoes/rinascita.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";

function cartethyiaAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Aero, scaling: Scaling.Hp, ...def });
}

const SWORD_OF_DIVINITY = new Buff({ name: "Cartethyia: Sword of Divinity's Shadow", duration: 60 * 20 });
const SWORD_OF_DISCORD = new Buff({ name: "Cartethyia: Sword of Discord's Shadow", duration: 60 * 20 });
const SWORD_OF_VIRTUE = new Buff({ name: "Cartethyia: Sword of Virtue's Shadow", duration: 60 * 20 });
const SHADOWS = [new Buff({ /* name: "Cartethyia: 1 Sword Shadow" */ }),
  new Buff({ /* name: "Cartethyia: 2 Sword Shadows" */ }), new Buff({ /* name: "Cartethyia: 3 Sword Shadows" */ })];
function syncSwords(): void {
  const n = [SWORD_OF_VIRTUE, SWORD_OF_DIVINITY, SWORD_OF_DISCORD].filter((g) => isHeld(g)).length;
  SHADOWS.forEach((b, i) => {
    if (isHeld(b) !== (n === i + 1)) { if (n === i + 1) applyCurrent(b, 1); else revokeCurrent(b); }
  });
}

const MANIFEST = new Buff({ name: "Cartethyia: Manifest", duration: 60 * 12 });

const MAY_TEMPEST_READY = new Buff({ name: "Fleurdelys: May Tempest Break the Tides Ready", lostOnSwap: true,
  lostWith: MANIFEST });

const EROSION_BURST = {
  updateDebuffs: () => {
    const rung = negativeStatusRung(AERO_EROSION_ACTIONS, stacksOfEnemy(AERO_EROSION));
    if (!rung) return;
    queue(rung);
    consume(AERO_EROSION, 1);
  },
};

const BA1 = cartethyiaAction("Sword to Carve My Forms 1", { cast: Cast.Basic, castPosition: Position.Grounded,
  lacks: MANIFEST, animFrames: 20, bullets: [{ hitFrame: 13, mv: 478, energy: 70, concerto: 98, offtune: 2240 }]});
const DC = cartethyiaAction("Sword to Carve My Forms", { cast: Cast.DodgeCounter,
  animFrames: 60, animPriority: { 3: 2 }, castPriority: 8, bullets: [
    { hitFrame: 8, mv: 685, energy: 63, concerto: 141, offtune: 2004 },
    { hitFrame: 20, mv: 685, energy: 63, concerto: 141, offtune: 2004 },
    { hitFrame: 32, mv: 685, energy: 63, concerto: 141, offtune: 2004 },
    { hitFrame: 44, mv: 685, energy: 63, concerto: 141, offtune: 2004 },
  ]});
const HA = cartethyiaAction("Sword to Carve My Forms", { cast: Cast.Heavy, castStamina: -2000,
  castPosition: Position.Grounded, animFrames: 65, animPriority: { 0: 4 }, castPriority: 4, type: Type.Basic,
  bullets: [
    { hitFrame: 29, mv: 208, energy: 42, concerto: 59, offtune: 1334, updateDebuffs: () => {
      revokeCurrent(SWORD_OF_DISCORD);
      syncSwords();
    } },
    { hitFrame: 36, commitFrame: 29, mv: 208, energy: 42, concerto: 59, offtune: 1334 },
    { hitFrame: 43, commitFrame: 29, mv: 208, energy: 42, concerto: 59, offtune: 1334 },
    { hitFrame: 56, commitFrame: 29, mv: 624, energy: 125, concerto: 175, offtune: 4000, updateDebuffs: () => {
      applyCurrent(SWORD_OF_DISCORD, 1);
      syncSwords();
    } },
  ]
});

const RECALL = {
  updateBuffs: () => {
    const recalled = [SWORD_OF_VIRTUE, SWORD_OF_DIVINITY, SWORD_OF_DISCORD].filter((s) => isHeld(s)).length;
    if (isHeld(CT_S2) && recalled) reduceCooldown(Skill, 60 * recalled);
    if (isHeld(SWORD_OF_VIRTUE)) { revokeCurrent(SWORD_OF_VIRTUE); applyCurrent(HEART_OF_VIRTUE, 1); }
    if (isHeld(SWORD_OF_DIVINITY)) { revokeCurrent(SWORD_OF_DIVINITY); applyCurrent(MANDATE_OF_DIVINITY, 1); }
    if (isHeld(SWORD_OF_DISCORD)) { revokeCurrent(SWORD_OF_DISCORD); applyCurrent(POWER_OF_DISCORD, 1); }
    syncSwords();
  },
};
const PLUNGE = { endPosition: Position.Grounded, cast: Cast.Basic, subtype: Subtype.AeroErosion, ...RECALL };
const Plunge = cartethyiaAction("Plunging Attack", { castStamina: -3000, castPosition: Position.Midair,
  lacks: MANIFEST, animFrames: 45, castPriority: 5, ...PLUNGE, bullets: [{ hitFrame: 32, mv: 565, energy: 133,
  concerto: 186, offtune: 4248 }]});
const Plunge1 = cartethyiaAction("Plunging Attack (1 Sword Shadow)", { castStamina: -3000,
  castPosition: Position.Midair, inputPriority: 1, holds: SHADOWS[0]!, lacks: MANIFEST, animFrames: 45, castPriority: 5,
  ...PLUNGE, bullets: [{ hitFrame: 32, mv: 565, energy: 133, concerto: 186, offtune: 4248 }]});
const Plunge2 = cartethyiaAction("Plunging Attack (2 Sword Shadows)", { castStamina: -3000,
  castPosition: Position.Midair, inputPriority: 1, holds: SHADOWS[1]!, lacks: MANIFEST, animFrames: 51, castPriority: 5,
  ...PLUNGE, bullets: [
    { hitFrame: 33, mv: 330, energy: 45, concerto: 62, offtune: 1416 },
    { hitFrame: 41, commitFrame: 33, mv: 330, energy: 45, concerto: 62, offtune: 1416 },
    { hitFrame: 48, commitFrame: 33, mv: 330, energy: 45, concerto: 62, offtune: 1416 },
  ]});
const Plunge3 = cartethyiaAction("Plunging Attack (3 Sword Shadows)", { castStamina: -3000,
  castPosition: Position.Midair, inputPriority: 1, holds: SHADOWS[2]!, lacks: MANIFEST, animFrames: 51, castPriority: 5,
  ...PLUNGE, bullets: [
    { hitFrame: 32, mv: 1129, energy: 45, concerto: 62, offtune: 1416 },
    { hitFrame: 42, commitFrame: 32, mv: 1129, energy: 45, concerto: 62, offtune: 1416 },
    { hitFrame: 52, commitFrame: 32, mv: 1129, energy: 45, concerto: 62, offtune: 1416 },
  ]});

const Skill = cartethyiaAction("Sword to Bear Their Names", { cast: Cast.Skill, endPosition: Position.Midair,
  animFrames: 61, castPriority: 4, cooldown: 60 * 14, type: Type.Basic, bullets: [
    { hitFrame: 4, mv: 689, energy: 380, offtune: 1680 },
    { hitFrame: 13, commitFrame: 4, mv: 689, energy: 380, offtune: 1680 },
    { hitFrame: 22, commitFrame: 4, mv: 689, energy: 380, offtune: 1680 },
    { hitFrame: 40, commitFrame: 4, mv: 886, energy: 488, offtune: 2160, updateDebuffs: () => {
      applyEnemy(AERO_EROSION, 2);
      revokeCurrent(SWORD_OF_VIRTUE);
      syncSwords();
    } },
    { hitFrame: 45, commitFrame: 4, element: null, type: null, subtype: null, updateDebuffs: () => {
      applyCurrent(SWORD_OF_VIRTUE, 1);
      syncSwords();
    } },
  ], castConcerto: 1000
});
const Intro = cartethyiaAction("Sword to Mark Tide's Trace", { cast: Cast.Intro, lacks: MANIFEST,
  qteFrames: 32, animFrames: 56, blocks: { swap: 40 }, animPriority: { 0: 11 },
  motionStop: [6, 34], bullets: [
    { hitFrame: 6, element: null, type: null, subtype: null, updateDebuffs: () => {
      applyCurrent(SWORD_OF_DISCORD, 1);
      syncSwords();
    } },
    { hitFrame: 35, mv: 208, energy: 167, offtune: 1168 },
    { hitFrame: 47, commitFrame: 35, mv: 208, energy: 167, offtune: 1168 },
    { hitFrame: 59, commitFrame: 35, mv: 208, energy: 167, offtune: 1168 },
    { hitFrame: 60, commitFrame: 35, element: null, type: null, subtype: null, updateDebuffs: () => {
      revokeCurrent(SWORD_OF_DISCORD);
      syncSwords();
    } },
    { hitFrame: 65, commitFrame: 35, mv: 624, energy: 500, offtune: 3504, updateDebuffs: () => applyEnemy(AERO_EROSION,
      2) },
    { hitFrame: 67, commitFrame: 35, element: null, type: null, subtype: null, updateDebuffs: () => {
      applyCurrent(SWORD_OF_DISCORD, 1);
      syncSwords();
    } },
  ], updateBuffs: () => revokeTeam(WINDS_DIVINE_BLESSING)
});
const BA2 = cartethyiaAction("Sword to Carve My Forms 2", { cast: Cast.Basic, inputPriority: 1,
  after: [BA1, Plunge, Plunge1, Plunge2, Plunge3, Intro], animFrames: 49, bullets: [
    { hitFrame: 20, mv: 394, energy: 58, concerto: 81, offtune: 1844 },
    { hitFrame: 30, mv: 394, energy: 58, concerto: 81, offtune: 1844 },
    { hitFrame: 39, mv: 525, energy: 77, concerto: 108, offtune: 2458 },
  ]});
const BA3 = cartethyiaAction("Sword to Carve My Forms 3", { cast: Cast.Basic, inputPriority: 1, after: [BA2],
  animFrames: 60, bullets: [
    { hitFrame: 8, mv: 428, energy: 63, concerto: 88, offtune: 2004 },
    { hitFrame: 20, mv: 428, energy: 63, concerto: 88, offtune: 2004 },
    { hitFrame: 32, mv: 428, energy: 63, concerto: 88, offtune: 2004 },
    { hitFrame: 44, mv: 428, energy: 63, concerto: 88, offtune: 2004 },
  ]});
const BA4 = cartethyiaAction("Sword to Carve My Forms 4", { cast: Cast.Basic, inputPriority: 1, after: [BA3],
  animFrames: 62, bullets: [
    { hitFrame: 17, commitFrame: 11, mv: 252, energy: 37, concerto: 52, offtune: 1179 },
    { hitFrame: 24, commitFrame: 11, mv: 252, energy: 37, concerto: 52, offtune: 1179 },
    { hitFrame: 31, commitFrame: 11, mv: 252, energy: 37, concerto: 52, offtune: 1179 },
    { hitFrame: 41, commitFrame: 11, mv: 754, energy: 111, concerto: 155, offtune: 3536, updateDebuffs: () => {
      applyEnemy(AERO_EROSION, 1);
      revokeCurrent(SWORD_OF_DIVINITY);
      syncSwords();
    } },
    { hitFrame: 47, commitFrame: 11, element: null, type: null, subtype: null, updateDebuffs: () => {
      applyCurrent(SWORD_OF_DIVINITY, 1);
      syncSwords();
    } },
  ]
});
const BA234 = new ActionGroup([BA2, BA3, BA4]);

const FBA1 = cartethyiaAction("Tempest 1", { cast: Cast.Basic, castPosition: Position.Grounded, holds: MANIFEST,
  animFrames: 21, node: Node.Forte,
  bullets: [{ hitFrame: 16, mv: 649, energy: 75, concerto: 105, offtune: 2400, forte2: 4 }]});
const FDC = cartethyiaAction("Tempest", { cast: Cast.DodgeCounter,
  holds: MANIFEST, animFrames: 61, animPriority: { 0: 8 }, castPriority: 8, node: Node.Forte, bullets: [
    { hitFrame: 20, mv: 320, energy: 45, concerto: 63, offtune: 1440, forte2: 2 },
    { hitFrame: 28, mv: 320, energy: 45, concerto: 63, offtune: 1440, forte2: 2 },
    { hitFrame: 33, mv: 320, energy: 45, concerto: 63, offtune: 1440, forte2: 2 },
    { hitFrame: 51, mv: 639, energy: 90, concerto: 126, offtune: 2880, forte2: 8 },
  ]});
const UpwardCut = cartethyiaAction("Tempest Upward Cut", { cast: Cast.Basic, input: Input.Jump,
  castPosition: Position.Grounded, holds: MANIFEST, endPosition: Position.Midair, animFrames: 39,
  animPriority: { 0: 6 }, castPriority: 6, node: Node.Forte, bullets: [
    { hitFrame: 24, mv: 454, energy: 76, concerto: 106, offtune: 2420, forte2: 4 },
    { hitFrame: 32, commitFrame: 24, mv: 454, energy: 76, concerto: 106, offtune: 2420, forte2: 4 },
  ]});
const FMA1 = cartethyiaAction("Tempest 1", { cast: Cast.Basic, castStamina: -500, castPosition: Position.Midair,
  holds: MANIFEST, animFrames: 48, castPriority: 4, node: Node.Forte, bullets: [
    { hitFrame: 11, mv: 299, energy: 66, concerto: 93, offtune: 2107, forte2: 3 },
    { hitFrame: 23, mv: 299, energy: 66, concerto: 93, offtune: 2107, forte2: 3 },
    { hitFrame: 37, mv: 308, energy: 68, concerto: 95, offtune: 2171, forte2: 2 },
  ]});
const FMA2 = cartethyiaAction("Tempest 2", { cast: Cast.Basic, castStamina: -500, inputPriority: 1, after: [FMA1],
  castPosition: Position.Midair, holds: MANIFEST, animFrames: 71, animPriority: { 0: 4 }, castPriority: 4,
  node: Node.Forte, bullets: [
    { hitFrame: 16, mv: 739, energy: 52, concerto: 72, offtune: 1644, updateDebuffs: () => fleurdelysErosion(),
      forte2: 5 },
    { hitFrame: 25, commitFrame: 16, mv: 739, energy: 52, concerto: 72, offtune: 1644, forte2: 5 },
    { hitFrame: 53, mv: 1477, energy: 103, concerto: 144, offtune: 3288, forte2: 5, ...EROSION_BURST },
  ]});
const FMA3 = cartethyiaAction("Tempest 3", { cast: Cast.Basic, castStamina: -3000, input: Input.BasicHold,
  castPosition: Position.Midair, holds: MANIFEST, endPosition: Position.Grounded, animFrames: 48,
  animPriority: { 0: 4 }, castPriority: 4, node: Node.Forte,
  bullets: [{ hitFrame: 38, mv: 220, energy: 48, concerto: 67,
  offtune: 1528, forte2: 10 }]});
const FHA = cartethyiaAction("Tempest", { cast: Cast.Heavy, castStamina: -2000, inputPriority: 1, holds: MANIFEST,
  castPosition: Position.Grounded, animFrames: 51, animPriority: { 1: 2 }, castPriority: 6, node: Node.Forte,
  type: Type.Basic, bullets: [
    { hitFrame: 34, mv: 428, energy: 53, concerto: 74, offtune: 1685, forte2: 4 },
    { hitFrame: 45, mv: 997, energy: 123, concerto: 172, offtune: 3932, forte2: 4 },
  ]});
const FEHA = cartethyiaAction("Tempest (Enhanced)", { cast: Cast.Heavy, input: Input.Basic, castStamina: -2000,
  inputPriority: 1,
  after: [FHA], holds: MANIFEST, animFrames: 67, animPriority: { 5: 2 }, castPriority: 6, node: Node.Forte,
  type: Type.Basic, bullets: [
    { hitFrame: 37, mv: 778, energy: 96, concerto: 135, offtune: 3066, updateDebuffs: () => fleurdelysErosion(),
      forte2: 8 },
    { hitFrame: 44, commitFrame: 37, mv: 778, energy: 96, concerto: 135, offtune: 3066, forte2: 8 },
    { hitFrame: 51, commitFrame: 37, mv: 389, energy: 48, concerto: 68, offtune: 1533, forte2: 8 },
  ]});
const UpwardCutAfterHeavy = UpwardCut.onInput(Input.Basic, { inputPriority: 1, after: [FEHA],
  castPosition: Position.Grounded, holds: MANIFEST });

// Lowered from 69: her mid-air chain and second Skill already outrank it there
const FSkill1 = cartethyiaAction("Sword to Answer Waves' Call", { cast: Cast.Skill, inputPriority: 1, holds: MANIFEST,
  endPosition: Position.Midair, animFrames: 55, animPriority: { 0: 4 }, castPriority: 4, cooldown: 60 * 14,
  node: Node.Forte, bullets: [
    { hitFrame: 5, mv: 186, energy: 18, offtune: 551, forte2: 2 },
    { hitFrame: 11, commitFrame: 5, mv: 186, energy: 18, offtune: 551, forte2: 2 },
    { hitFrame: 17, commitFrame: 5, mv: 186, energy: 18, offtune: 551, forte2: 2 },
    { hitFrame: 23, commitFrame: 5, mv: 186, energy: 18, offtune: 551, forte2: 2 },
    { hitFrame: 54, mv: 1736, energy: 161, offtune: 5136, forte2: 4 },
  ], castConcerto: 1000, updateBuffs: () => applyCurrent(MAY_TEMPEST_READY, 1)
});
const FSkill2 = cartethyiaAction("May Tempest Break the Tides", { cast: Cast.Skill, inputPriority: 2,
  holds: MAY_TEMPEST_READY, animFrames: 101, animPriority: { 0: 4 }, castPriority: 4, node: Node.Forte, bullets: [
    { hitFrame: 50, mv: 186, energy: 66, offtune: 551, updateDebuffs: () => fleurdelysErosion(), forte2: 5 },
    { hitFrame: 56, commitFrame: 50, mv: 186, energy: 66, offtune: 551, forte2: 5 },
    { hitFrame: 80, commitFrame: 50, mv: 703, energy: 250, offtune: 2079, forte2: 6 },
    { hitFrame: 86, commitFrame: 50, mv: 703, energy: 250, offtune: 2079, forte2: 6 },
    { hitFrame: 92, commitFrame: 50, mv: 703, energy: 250, offtune: 2079, forte2: 6, ...EROSION_BURST },
  ], castConcerto: 1000, updateBuffs: () => revokeCurrent(MAY_TEMPEST_READY)
});
const FIntro = cartethyiaAction("Sword to Call for Freedom", { cast: Cast.Intro,
  qteFrames: 47, holds: MANIFEST, animFrames: 71, blocks: { swap: 56 }, animPriority: { 0: 11 }, motionStop: [6, 48],
  bullets: [{ hitFrame: 48, mv: 428, energy: 53,
    offtune: 1685 },
    { hitFrame: 61, mv: 997, energy: 123, offtune: 3932 }], updateBuffs: () => revokeTeam(WINDS_DIVINE_BLESSING),
  castForte2: 10
});
const FBA2 = cartethyiaAction("Tempest 2", { cast: Cast.Basic, inputPriority: 1, after: [FBA1, FIntro], holds: MANIFEST,
  animFrames: 55, node: Node.Forte, bullets: [
    { hitFrame: 16, mv: 363, energy: 77, concerto: 107, offtune: 2439, forte2: 4 },
    { hitFrame: 43, mv: 182, energy: 39, concerto: 54, offtune: 1220, forte2: 4 },
    { hitFrame: 49, commitFrame: 43, mv: 182, energy: 39, concerto: 54, offtune: 1220, forte2: 4 },
    { hitFrame: 55, commitFrame: 43, mv: 182, energy: 39, concerto: 54, offtune: 1220, forte2: 2 },
  ]});
const FBA3 = cartethyiaAction("Tempest 3", { cast: Cast.Basic, inputPriority: 1, after: [FBA2, FMA3, FSkill2],
  holds: MANIFEST, animFrames: 59, node: Node.Forte, bullets: [
    { hitFrame: 20, mv: 213, energy: 45, concerto: 63, offtune: 1440, forte2: 2 },
    { hitFrame: 26, mv: 213, energy: 45, concerto: 63, offtune: 1440, forte2: 2 },
    { hitFrame: 30, mv: 213, energy: 45, concerto: 63, offtune: 1440, forte2: 2 },
    { hitFrame: 46, mv: 426, energy: 90, concerto: 126, offtune: 2880, forte2: 8 },
  ]});
const FBA4 = cartethyiaAction("Tempest 4", { cast: Cast.Basic, inputPriority: 1, after: [FBA3, FDC], holds: MANIFEST,
  animFrames: 60, node: Node.Forte, bullets: [
    { hitFrame: 22, commitFrame: 10, mv: 274, energy: 45, concerto: 63, offtune: 1440, forte2: 2 },
    { hitFrame: 31, commitFrame: 10, mv: 274, energy: 45, concerto: 63, offtune: 1440, forte2: 2 },
    { hitFrame: 40, commitFrame: 10, mv: 274, energy: 45, concerto: 63, offtune: 1440, forte2: 2 },
    { hitFrame: 49, commitFrame: 10, mv: 274, energy: 45, concerto: 63, offtune: 1440, forte2: 2 },
    { hitFrame: 58, commitFrame: 10, mv: 274, energy: 45, concerto: 63, offtune: 1440, forte2: 2 },
  ]});
const FBA5 = cartethyiaAction("Tempest 5", { cast: Cast.Basic, inputPriority: 1, after: [FBA4], holds: MANIFEST,
  animFrames: 50, node: Node.Forte, bullets: [
    { hitFrame: 24, commitFrame: 18, mv: 720, energy: 40, concerto: 56, offtune: 1268,
      updateDebuffs: () => fleurdelysErosion(), forte2: 10 },
    { hitFrame: 58, commitFrame: 18, mv: 2880, energy: 159, concerto: 222, offtune: 5069, forte2: 10,
      ...EROSION_BURST },
  ]});

const FBA345 = new ActionGroup([FBA3, FBA4, FBA5]);

const Liberation = cartethyiaAction("A Knight's Heartfelt Prayers", { cast: Cast.Liberation, animFrames: 198,
  timestop: [0, 198], motionStop: [0, 198], cooldown: 60 * 25, bullets: [
    { hitFrame: 154, element: null, type: null, subtype: null, updateDebuffs: () => applyCurrent(MANIFEST, 1) },
    { hitFrame: 198, mv: 0 },
  ], castEnergy: -12500
});
const Lib2 = cartethyiaAction("Blade of Howling Squall", { cast: Cast.Liberation, inputPriority: 1, minForte2: 120,
  holds: MANIFEST, animFrames: 301, timestop: [0, 301], motionStop: [0, 301], cooldown: 60 * 25, bullets: [
    { hitFrame: 0, element: null, type: null, subtype: null, updateDebuffs: () => applyCurrent(HEALS, 1) },
    { hitFrame: 200, element: null, type: null, subtype: null, updateDebuffs: () => {
      revokeCurrent(MANIFEST);
      revokeCurrent(HEART_OF_VIRTUE);
      revokeCurrent(MANDATE_OF_DIVINITY);
      revokeCurrent(POWER_OF_DISCORD);
      revokeEnemy(EROSION_HASTE);
    } },
    { hitFrame: 253, mv: 1312, offtune: 24000 },
    { hitFrame: 263, commitFrame: 253, mv: 1312, offtune: 24000 },
    { hitFrame: 273, commitFrame: 253, mv: 1312, offtune: 24000 },
    { hitFrame: 284, commitFrame: 253, mv: 1312, offtune: 24000 },
    { hitFrame: 294, commitFrame: 253, mv: 1312, offtune: 24000 },
    { hitFrame: 304, commitFrame: 253, mv: 1312, offtune: 24000 },
    { hitFrame: 314, commitFrame: 253, mv: 1312, offtune: 24000 },
    { hitFrame: 316, commitFrame: 253, element: null, type: null, subtype: null, updateDebuffs: () => {
      if (isHeld(CT_S6)) applyEnemy(AERO_EROSION, currentTeam().enemyMax(AERO_EROSION));
      else consume(AERO_EROSION, stacksOfEnemy(AERO_EROSION));
      revokeCurrent(CROWN_OF_FATE);
    } },
  ], castForte2: -120, applyStats: () => addStat(Stat.Amp, 20 * Math.min(5, stacksOfEnemy(AERO_EROSION)))
});
const Outro = cartethyiaAction("Wind's Divine Blessing", { cast: Cast.Outro, animFrames: 0,
  updateBuffs: () => applyTeam(WINDS_DIVINE_BLESSING, 1)
});

const HEART_OF_VIRTUE = new Buff({ name: "Cartethyia: Heart of Virtue" });

const MANDATE_OF_DIVINITY = new Buff({
  name: "Cartethyia: Mandate of Divinity",
  stats: [[Stat.Amp, 50, Subtype.AeroErosion]],
  updateBuffs: () => {
    if (currentCast().swapOut) revokeEnemy(EROSION_HASTE);
    else applyEnemy(EROSION_HASTE, 1);
  },
});

const POWER_OF_DISCORD = new Buff({ name: "Cartethyia: Power of Discord" });

const TRUEST_WISHES = new Buff({
  name: "Inherent: A Heart's Truest Wishes",
  stats: [[Stat.HealingReceived, 20]],
  updateBuffs: () => {
    if (casting(Cast.Liberation) && currentMember().resonator?.name === "Aero Rover") addGain({ forte2: 25 });
  },
});
const CT_INHERENT_1 = new Inherent({
  name: "Inherent: A Heart's Truest Wishes",
  updateGlobal: () => applyOthers(TRUEST_WISHES, 1),
});

const CT_INHERENT_2 = new Inherent({
  name: "Inherent: Wind's Indelible Imprint",
  applyStats: () => {
    const held = stacksOfEnemy(AERO_EROSION);
    if (held < 1) return;
    addStat(Stat.DmgBonus, 30 + 10 * Math.min(3, Math.max(0, held - 3)));
  },
});

const WINDS_DIVINE_BLESSING = new Buff({
  name: "Cartethyia: Outro",
  duration: 60 * 20,
  applyStats: () => {
    if (!isActive() || isHeld(CARTETHYIA_RESONATOR) || !hasNegativeStatus()) return;
    addStat(Stat.Amp, 17.5, Attribute.Aero);
  },
});

const CROWN_OF_FATE = new Buff({
  name: "Cartethyia S1: Crown Destined by Fate", maxStacks: 4, duration: 60 * 15,
  applyStats: () => addStat(Stat.CritDmg, 25 * stacksOf(CROWN_OF_FATE)),
});
const CT_S1 = new Sequence({
  name: "Cartethyia S1: Crown Destined by Fate",
  afterAction: () => {
    if (runningAction(Lib2)) return;
    const rungs = Math.min(4, Math.floor(forte2() / 30));
    if (rungs > stacksOf(CROWN_OF_FATE)) setStacksSelf(CROWN_OF_FATE, rungs);
  },
});

const BROKEN_BLADE = new Buff({
  name: "Cartethyia S2: Blade Broken by Tempest",
  updateDebuffs: () => {
    applyEnemy(AERO_EROSION, 3);
    const rung = negativeStatusRung(AERO_EROSION_ACTIONS, stacksOfEnemy(AERO_EROSION));
    if (rung) queue(rung);
    revokeCurrent(BROKEN_BLADE);
  },
});
const CT_S2 = new Sequence({
  name: "Cartethyia S2: Blade Broken by Tempest",
  updateBuffs: () => {
    if (!runningAction(Liberation)) return;
    maxStackIncrease(AERO_EROSION, 3);
    applyCurrent(BROKEN_BLADE, 1);
  },
  applyStats: () => {
    if (currentCast().node === Node.Forte) return;
    if (runningAction(Plunge) || runningAction(Plunge1) || runningAction(Plunge2) || runningAction(Plunge3))
      addStat(Stat.MulMv, 200);
    else if (casting(Cast.Basic) || casting(Cast.Heavy) || casting(Cast.DodgeCounter) || casting(Cast.Intro))
      addStat(Stat.MulMv, 50);
  },
});

const CT_S3 = new Sequence({
  name: "Cartethyia S3: Prisoner Hanged in the Tower",
  applyStats: () => { if (runningAction(Lib2)) addStat(Stat.MulMv, 100); },
});
function fleurdelysErosion(): void {
  if (isHeld(CT_S3)) applyEnemy(AERO_EROSION, 2);
}

const SACRIFICE = new Buff({
  name: "Cartethyia S4: Sacrifice Made for Salvation",
  duration: 60 * 20,
  stats: [[Stat.DmgBonus, 20]],
});
const CT_S4 = new Sequence({
  name: "Cartethyia S4: Sacrifice Made for Salvation",
  hitGlobal: () => { if (inflictedNegativeStatusBy(currentTeam().slot)) applyTeam(SACRIFICE, 1); },
});

const CT_S5 = new Sequence({ name: "Cartethyia S5: Hope Reshaped in Storms" });

const FLEURDELYS_ATTACKS = new Set<Action>([FIntro, FBA1, FBA2, FBA3, FBA4, FBA5, FDC, FMA1, FMA2, FMA3, FHA, FEHA,
  FSkill1, FSkill2, Lib2]);
const CT_S6 = new Sequence({
  name: "Cartethyia S6: Freedom Found in Storm's Wake",
  hitGlobal: () => {
    if (!appliedByMember(AERO_EROSION, currentTeam().slot)) return;
    if (stacksOfEnemy(AERO_EROSION) < currentTeam().enemyMax(AERO_EROSION)) return;
    const rung = negativeStatusRung(AERO_EROSION_ACTIONS, stacksOfEnemy(AERO_EROSION));
    if (rung) queue(rung);
  },
  applyStats: () => { if (runningAnyOf(FLEURDELYS_ATTACKS)) addStat(Stat.DamageReduce, -40); },
});

const CARTETHYIA_TALENTS = new Talent({
  name: "Cartethyia: Talents",
  stats: [[Stat.CritRate, 8], [Stat.BonusHp, 11.9999997]],
});

const TB_BASE = breakWhen(tuneBreak(91, 91, [0, 91], [0, 70], SWORD_BREAK), { lacks: MANIFEST });
const TB_FORM = breakWhen(tuneBreak(94, 94, [0, 94], [0, 64], BROADBLADE_BREAK), { holds: MANIFEST });

export const CARTETHYIA_RESONATOR = new Resonator({
  id: 1409,
  body: Body.FemaleMS,
  forms: [{ buff: MANIFEST, body: Body.FemaleZ }],
  release: 2.4,
  name: "Cartethyia",
  // matrix: matrix("Cartethyia", 25),
  talent: CARTETHYIA_TALENTS,
  inherent1: CT_INHERENT_1,
  inherent2: CT_INHERENT_2,
  tier: Rarity.Limited,
  element: Attribute.Aero,
  weapon: WeaponType.Sword,
  color: "#5770fc",
  actions: [BA1, BA2, BA2.onInput(Input.SwapIn, { castPosition: Position.Grounded, lacks: MANIFEST }), BA3, BA4, DC, HA,
    Plunge, Plunge.swapIn(), Plunge1, Plunge1.swapIn(), Plunge2,
    Plunge2.swapIn(), Plunge3, Plunge3.swapIn(), Skill, Intro, FBA1, FBA2, FBA3, FBA3.onInput(Input.SwapIn,
      { castPosition: Position.Grounded, holds: MANIFEST }), FBA4, FBA5, FDC,
    UpwardCut, UpwardCutAfterHeavy, FMA1, FMA1.swapIn(), FMA2, FMA3, FHA, FEHA, FSkill1, FSkill2, FIntro, Liberation,
      Lib2, Outro, TB_BASE,
    TB_FORM],
  maxEnergy: 12500,
  maxForte2: 120,
  updateBuffs: () => syncSwords(),

  stats: [[Stat.BaseHp, 14800], [Stat.BaseAtk, 312.5], [Stat.BaseDef, 611.11]],
});

const CT_ROTATION = new Rotation([
  Intro, BA234,
  Skill, Plunge3, FLEURDELYS,
  Liberation, FSkill1, FMA3, FBA345,
  FSkill2, FBA345,
  Lib2, Outro,
]);

export const CARTETHYIA = new Loadout({
  id: 14091,
  resonator: CARTETHYIA_RESONATOR,
  sequences: [CT_S1, CT_S2, CT_S3, CT_S4, CT_S5, CT_S6],
  weapons: [DEFIERS_THORN, EMERALD_OF_GENESIS, RED_SPRING, LUMINGLOSS, FEATHER_EDGE],
  echoes: new Echoes({
    sets: [new EchoLoadout(FLEURDELYS_MAINSLOT, WINDWARD_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.HP4, Mainstat.Aero3, Mainstat.HP1),
    substats: substats(Substat.CritRate, Substat.CritDmg, Substat.HpPct, Substat.Basic, Substat.FlatHp,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.HpPct, Substat.Basic, Substat.FlatHp,
      Substat.Liberation, Substat.Skill),
  }),
  rotation: CT_ROTATION,
});
