import { Stat, Attribute, WeaponType, Type, Subtype, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Debuff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { applied, appliedByMe, appliedByMember, onAction, runningAction, currentTeam, isActive, currentMember, runningAnyOf, runningBullet, chainAs, previousPress, queue, queueOn, queueQTE, applyCurrent, applyEnemy, applyTeam, removeStack, consume, revokeEnemy, revokeCurrent, revokeTeam, stacksOf, stacksOfEnemy, isHeld, addGain, forte2, addStatAs, addStat, frozenStacks } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { ActionGroup, Action, Cooldown, SUCCESSFUL_DODGE } from "../../engine/def/action.js";
import { SWAPIN_OPENER, SWAPIN } from "../../engine/def/markers.js";
import { DODGE_GRANTS, DODGE_LACKS } from "../../engine/def/dodge.js";
import { ActionField } from "../../engine/def/field.js";
import { TUNE_BREAK } from "../../engine/def/tunebreak.js";
import { GLACIO_CHAFE, GLACIO_CHAFE_ACTIONS, HAVOC_BANE, HEALS, OWN_CHAFE_RUNGS, inflictedBy } from "../../engine/def/status.js";
import { FROSTBURN } from "../../weapons/sword.js";
import { EMERALD_OF_GENESIS } from "../../weapons/standard.js";
import { FEATHER_EDGE } from "../../weapons/battlepass.js";
import { QUIET_SNOWFALL_5PC, VOIDBORNE_CONSTRUCT_MAINSLOT, VOIDBORNE_CONSTRUCT } from "../../echoes/lahairoi.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";

const GLACIO_BITE_FIELD = new ActionField("Hiyuki: Glacio Bite");
const FINE_SNOW = new ActionField("Hiyuki: Fine Snow");
const BITE_RUNGS: (Action | null)[] = GLACIO_CHAFE_ACTIONS.map((a) => a?.variant(a.name,
  { field: GLACIO_BITE_FIELD }) ?? null);
const GLACIO_BITE_WINDOW = new Buff({ field: GLACIO_BITE_FIELD });
const FINE_SNOW_WINDOW = new Buff({ field: FINE_SNOW });

const GLACIO_BITE = new Debuff({ name: "Glacio Bite", maxStacks: 10 });

function hiyukiAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Glacio, scaling: Scaling.Atk, ...def });
}

const CHAFE = { updateDebuffs: () => applyEnemy(GLACIO_CHAFE, 1) };
const FROSTBIND = {
  updateDebuffs: () => { if (stacksOfEnemy(GLACIO_BITE) >= 10) consume(GLACIO_BITE, 10); },
};

const PRESENT_SELF = new Buff({ name: "Hiyuki: Present Self" });
const FORECLAIMED_SELF = new Buff({ name: "Hiyuki: Foreclaimed Self" });
const INWARD_VISION_READY = new Buff({ name: "Hiyuki: Inward Vision Ready", lostWith: PRESENT_SELF });
const IAI_STANCE: Buff = new Buff({
  name: "Hiyuki: Iai Stance",
  lostOnSwap: true, lostWith: FORECLAIMED_SELF,
  afterAction: () => {
    if (runningAction(Iai) && forte2() < 100) revokeCurrent(IAI_STANCE);
  },
});

const IAI_PLAYING: Buff = new Buff({
  afterAction: () => {
    if (runningAction(Iai)) revokeCurrent(IAI_PLAYING);
  },
});

const BA1 = hiyukiAction("Basic - Present Self 1", { input: Input.Basic, castPosition: Position.Grounded,
  holds: PRESENT_SELF, lacks: FORECLAIMED_SELF, animFrames: 32, castPriority: 2, node: Node.Normal, cast: Cast.Basic,
  type: Type.Basic, bullets: [
    { hitFrame: 10, mv: 3772, energy: 64, concerto: 122, offtune: 2168 },
    { hitFrame: 25, mv: 3772, energy: 64, concerto: 122, offtune: 2168 },
  ]});
const BA2 = hiyukiAction("Basic - Present Self 2", { input: Input.Basic, inputPriority: 1, after: [BA1],
  holds: PRESENT_SELF, animFrames: 38, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 20, mv: 9025, energy: 153, concerto: 292, offtune: 5188 }]});
const MA = hiyukiAction("Mid-air - Present Self Plunge", { castStamina: -3000, input: Input.Basic,
  castPosition: Position.Midair,
  holds: PRESENT_SELF, lacks: FORECLAIMED_SELF, endPosition: Position.Grounded, animFrames: 52, animPriority: { 33: 5,
  52: 2 }, castPriority: 6, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 37, mv: 12818, energy: 217, concerto: 415, offtune: 7368 }]});
const DC = hiyukiAction("Dodge Counter - Present Self 2", { inputPriority: 10, input: Input.Basic,
  after: [SUCCESSFUL_DODGE],
  holds: PRESENT_SELF, animFrames: 38, castPriority: 2, node: Node.Normal, cast: Cast.DodgeCounter, type: Type.Basic,
  bullets: [{ hitFrame: 20, mv: 17375, energy: 294, concerto: 562, offtune: 9988 }]});
const FrostSplinter = hiyukiAction("Heavy - Frost Splinter: Present Self", { castStamina: -2000, input: Input.BasicHold,
  minForte1: 300,
  holds: PRESENT_SELF,
  animFrames: 132, animPriority: { 0: 9, 132: 2 }, castPriority: 2, blocks: { swap: 120 },
  node: Node.Normal, cast: Cast.Heavy, type: Type.Liberation, bullets: [
    { hitFrame: 28, mv: 7931, energy: 131, concerto: 250, offtune: 4432 },
    { hitFrame: 44, mv: 7931, energy: 131, concerto: 250, offtune: 4432 },
    { hitFrame: 105, mv: 15861, energy: 261, concerto: 499, offtune: 8864,
      updateDebuffs: () => {
        CHAFE.updateDebuffs();
        applyCurrent(INWARD_VISION_READY, 1);
      } },
  ],
  castForte1: -300,
});

const UBA1 = hiyukiAction("Basic - Foreclaimed Self 1", { input: Input.Basic, castPosition: Position.Grounded,
    holds: FORECLAIMED_SELF, lacks: IAI_STANCE, animFrames: 22, castPriority: 2, node: Node.Normal, cast: Cast.Basic,
    type: Type.Liberation, bullets: [{ hitFrame: 10, mv: 4927, energy: 84, concerto: 160, offtune: 2832, forte2: 10,
    updateDebuffs: () => {
  if (isHeld(SPRINGLESS_1)) applyEnemy(GLACIO_CHAFE, 1);
} }]});
const FDC = hiyukiAction("Dodge Counter - Foreclaimed Self 2", { inputPriority: 10, input: Input.Basic,
  after: [SUCCESSFUL_DODGE],
  holds: FORECLAIMED_SELF, animFrames: 34, castPriority: 2, node: Node.Normal, cast: Cast.DodgeCounter,
  type: Type.Liberation, bullets: [
    { hitFrame: 10, mv: 8177, energy: 139, concerto: 265, offtune: 4700, forte2: 16 },
    { hitFrame: 25, commitFrame: 15, mv: 8177, energy: 139, concerto: 265, offtune: 4700, forte2: 16 },
  ]});
const UMA1 = hiyukiAction("Mid-air - Foreclaimed Self 1", { castStamina: -500, input: Input.Basic,
  castPosition: Position.Midair,
  holds: FORECLAIMED_SELF, lacks: IAI_STANCE, animFrames: 46, castPriority: 2, node: Node.Normal, cast: Cast.Basic,
  type: Type.Liberation, bullets: [
    { hitFrame: 20, mv: 2883, energy: 49, concerto: 94, offtune: 1657, forte2: 6 },
    { hitFrame: 30, mv: 2883, energy: 49, concerto: 94, offtune: 1657, forte2: 6 },
    { hitFrame: 38, mv: 3843, energy: 65, concerto: 125, offtune: 2209, forte2: 7 },
  ]});
const UMA2 = hiyukiAction("Mid-air - Foreclaimed Self 2", { castStamina: -500, input: Input.Basic, inputPriority: 1,
  after: [UMA1],
  castPosition: Position.Midair, holds: FORECLAIMED_SELF, animFrames: 50, castPriority: 2, node: Node.Normal,
  cast: Cast.Basic, type: Type.Liberation, bullets: [
    { hitFrame: 4, mv: 2609, energy: 45, concerto: 85, offtune: 1500, forte2: 5 },
    { hitFrame: 17, mv: 2609, energy: 45, concerto: 85, offtune: 1500, forte2: 5 },
    { hitFrame: 32, mv: 2609, energy: 45, concerto: 85, offtune: 1500, forte2: 5 },
    { hitFrame: 42, mv: 2609, energy: 45, concerto: 85, offtune: 1500, forte2: 5,
      ...CHAFE },
  ]});
const UMA3 = hiyukiAction("Mid-air - Foreclaimed Self 3", { castStamina: -3000, input: Input.Basic, inputPriority: 1,
  after: [UMA2],
  castPosition: Position.Midair, holds: FORECLAIMED_SELF, endPosition: Position.Grounded, animFrames: 50,
  animPriority: { 0: 3 }, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Liberation,
  bullets: [{ hitFrame: 35, mv: 11160, energy: 189, concerto: 361, offtune: 6416, forte2: 22, ...CHAFE }]});
const UMA3Hold = UMA3.variant(UMA3.name, { input: Input.BasicHold, inputPriority: 2, castPosition: Position.Midair,
  holds: FORECLAIMED_SELF });
UMA3Hold.formOf = UMA3;
const UHA = hiyukiAction("Heavy - Foreclaimed Self", { castStamina: -2000, input: Input.BasicHold,
  holds: FORECLAIMED_SELF, animFrames: 47,
  animPriority: { 47: 2 }, castPriority: 3, node: Node.Normal, cast: Cast.Heavy, type: Type.Liberation,
  bullets: [{ hitFrame: 34, mv: 10716, energy: 181, concerto: 347, offtune: 6160, forte2: 21 }]});
const FHA = hiyukiAction("Forte Heavy - Bitterfrost: Foreclaimed Self", { castStamina: -2000,
  endPosition: Position.Grounded,
  input: Input.BasicHold, inputPriority: 1, minForte3: 3, holds: FORECLAIMED_SELF, animFrames: 150,
  animPriority: { 0: 10 }, castPriority: 2, timestop: [0, 150], motionStop: [0, 150],
  node: Node.Normal, cast: Cast.Heavy, type: Type.Liberation, bullets: [
    { hitFrame: 10, mv: 1541, energy: 20, offtune: 2100 },
    { hitFrame: 17, commitFrame: 10, mv: 1541, energy: 20, offtune: 2100 },
    { hitFrame: 24, commitFrame: 10, mv: 1541, energy: 20, offtune: 2100 },
    { hitFrame: 32, commitFrame: 10, mv: 1541, energy: 20, offtune: 2100 },
    { hitFrame: 39, commitFrame: 10, mv: 1541, energy: 20, offtune: 2100 },
    { hitFrame: 46, commitFrame: 10, mv: 1541, energy: 20, offtune: 2100 },
    { hitFrame: 53, commitFrame: 10, mv: 1541, energy: 20, offtune: 2100 },
    { hitFrame: 60, commitFrame: 10, mv: 1541, energy: 20, offtune: 2100 },
    { hitFrame: 132, mv: 49305, energy: 640, offtune: 67200,
      ...CHAFE },
  ], castConcerto: 1000,
  castForte3: -3,
  updateBuffs: () => applyCurrent(SNOWFORGED_BLADE, 1),
});

const Skill = hiyukiAction("Skill - Frostblight: Present Self", {
  input: Input.Skill, holds: PRESENT_SELF, animFrames: 85, animPriority: { 85: 2 }, castPriority: 4, cooldown: 60 * 20,
  node: Node.Skill, cast: Cast.Skill, type: Type.Skill, bullets: [
    { hitFrame: 12, mv: 2450, energy: 42, concerto: 80, offtune: 1408 },
    { hitFrame: 16, mv: 2450, energy: 42, concerto: 80, offtune: 1408 },
    { hitFrame: 20, mv: 2450, energy: 42, concerto: 80, offtune: 1408 },
    { hitFrame: 25, mv: 2450, energy: 42, concerto: 80, offtune: 1408 },
    { hitFrame: 61, mv: 9798, energy: 166, concerto: 317, offtune: 5632 },
  ],
  updateBuffs: () => applyCurrent(FROSTBLIGHT_ENHANCED, 1),
});
const USKILL_CD = new Cooldown({ frames: 60 * 12, charges: 2 });
const USkill1 = hiyukiAction("Skill - Frostblight: Jade Cleave", { input: Input.Skill, castPosition: Position.Grounded,
  holds: FORECLAIMED_SELF, animFrames: 39, animPriority: { 39: 2 }, castPriority: 4, cooldown: USKILL_CD,
  node: Node.Skill, cast: Cast.Skill, type: Type.Skill, bullets: [
    { hitFrame: 18, mv: 6601, energy: 250, concerto: 75, offtune: 1328, forte2: 75 },
    { hitFrame: 23, mv: 6601, energy: 250, concerto: 75, offtune: 1328 },
    { hitFrame: 29, mv: 6601, energy: 250, concerto: 75, offtune: 1328 },
    { hitFrame: 34, mv: 6601, energy: 250, concerto: 75, offtune: 1328 },
  ]});
const USkill2 = hiyukiAction("Skill - Frostblight: Petalfall", { input: Input.Skill, castPosition: Position.Midair,
  endPosition: Position.Grounded, holds: FORECLAIMED_SELF, animFrames: 55, animPriority: { 57: 2 }, castPriority: 4,
  cooldown: USKILL_CD, node: Node.Skill, cast: Cast.Skill, type: Type.Skill, bullets: [
    { hitFrame: 16, mv: 6402, energy: 206, concerto: 73, offtune: 1288, forte2: 75 },
    { hitFrame: 20, mv: 6402, energy: 206, concerto: 73, offtune: 1288 },
    { hitFrame: 26, mv: 6402, energy: 206, concerto: 73, offtune: 1288 },
    { hitFrame: 29, mv: 6402, energy: 206, concerto: 73, offtune: 1288 },
    { hitFrame: 34, mv: 6402, energy: 206, concerto: 73, offtune: 1288 },
  ]});

const Lib1 = hiyukiAction("Liberation - Foreclaiming: Inward Vision", {
  input: Input.Liberation, holds: INWARD_VISION_READY, animFrames: 240, castPriority: 10, timestop: [0, 240],
    motionStop: [0, 240], cooldown: 60 * 25,
  node: Node.Liberation, cast: Cast.Liberation, type: Type.Liberation, bullets: [
    { hitFrame: 210, mv: 39762, offtune: 84000,
      updateDebuffs: () => {
        applyEnemy(GLACIO_CHAFE, 4);
        FROSTBIND.updateDebuffs();
      } },
  ], castForte2: 50, castConcerto: 2000, resetForte1: true, resetForte2: true,
  updateBuffs: () => {
    applyCurrent(FROSTHARDEN_IAI, 3);
    revokeCurrent(PRESENT_SELF);
    applyCurrent(FORECLAIMED_SELF, 1);
  },
  resetForte3: true
});
const LIB2_CD = new Cooldown({ frames: 60 * 25 });
const Lib2Tap = hiyukiAction("Liberation - Foreclaiming: Blade Liberation", {
  input: Input.Liberation, holds: FORECLAIMED_SELF, animFrames: 360, castPriority: 10, timestop: [0, 360],
    motionStop: [0, 360], cooldown: LIB2_CD,
  node: Node.Liberation, cast: Cast.Liberation, type: Type.Liberation, bullets: [{ hitFrame: 216, mv: 19881 },
    { hitFrame: 270, mv: 79524 }], castEnergy: -12500, castConcerto: 2000,
  resetForte1: true, resetForte2: true, resetForte3: true,
  updateBuffs: () => {
    revokeCurrent(FORECLAIMED_SELF);
    applyCurrent(PRESENT_SELF, 1);
  },
});
const Lib2Hold = hiyukiAction("Liberation - Foreclaiming: Blade Liberation", {
  input: Input.LiberationHold, holds: FORECLAIMED_SELF, animFrames: 360, castPriority: 10, timestop: [0, 360],
    motionStop: [0, 360], cooldown: LIB2_CD,
  node: Node.Liberation, cast: Cast.Liberation, type: Type.Liberation, bullets: [{ hitFrame: 216, mv: 19881 },
    { hitFrame: 270, mv: 79524 }], castEnergy: -12500, castConcerto: 2000,
  resetForte1: true, resetForte2: true, resetForte3: true,
  updateBuffs: () => {
    revokeCurrent(FORECLAIMED_SELF);
    applyCurrent(PRESENT_SELF, 1);
  },
});

const FROSTEDGE = {
  updateBuffs: () => {
    revokeTeam(SNOWLIGHT_BLESSING);
    applyCurrent(GLACIO_BITE_WINDOW, 1);
    applyCurrent(FINE_SNOW_WINDOW, 1);
  },
};
const Intro = hiyukiAction("Intro - Frostedge: Present Self", { endPosition: Position.Grounded, qteFrames: 30,
  input: Input.Intro, lacks: FORECLAIMED_SELF, animFrames: 64, blocks: { swap: 60 }, animPriority: { 64: 1 },
    castPriority: 11, motionStop: [4, 36],
  node: Node.Intro, cast: Cast.Intro, type: Type.Liberation, bullets: [{ hitFrame: 42, mv: 15615, energy: 1000,
    offtune: 8976, ...CHAFE }], castForte1: 200,
  ...FROSTEDGE,
});
const BA3 = hiyukiAction("Basic - Present Self 3", { input: Input.Basic, inputPriority: 1, after: [BA2, DC, Skill,
  Intro, TUNE_BREAK], holds: PRESENT_SELF, animFrames: 53, castPriority: 2, node: Node.Normal, cast: Cast.Basic,
  type: Type.Basic, bullets: [
    { hitFrame: 9, mv: 492, energy: 9, concerto: 16, offtune: 283 },
    { hitFrame: 15, mv: 492, energy: 9, concerto: 16, offtune: 283 },
    { hitFrame: 21, mv: 492, energy: 9, concerto: 16, offtune: 283 },
    { hitFrame: 27, mv: 492, energy: 9, concerto: 16, offtune: 283 },
    { hitFrame: 33, mv: 492, energy: 9, concerto: 16, offtune: 283 },
    { hitFrame: 40, mv: 9837, energy: 167, concerto: 319, offtune: 5655,
      ...CHAFE },
  ], castForte1: 100});
const UIntro = hiyukiAction("Intro - Frostedge: Foreclaimed Self", { endPosition: Position.Grounded, qteFrames: 30,
  input: Input.Intro, holds: FORECLAIMED_SELF, animFrames: 68, blocks: { swap: 60 }, animPriority: { 64: 1 },
    castPriority: 11, motionStop: [5, 36],
  node: Node.Intro, cast: Cast.Intro, type: Type.Liberation, bullets: [{ hitFrame: 42, mv: 15615, energy: 1000,
    offtune: 8976, ...CHAFE }], ...FROSTEDGE,
});
const UBA2 = hiyukiAction("Basic - Foreclaimed Self 2", { input: Input.Basic, inputPriority: 1,
  after: [UBA1, UHA, UIntro], holds: FORECLAIMED_SELF, animFrames: 35, castPriority: 2, node: Node.Normal,
  cast: Cast.Basic, type: Type.Liberation, bullets: [
    { hitFrame: 14, mv: 4002, energy: 68, concerto: 130, offtune: 2300, forte2: 8, updateDebuffs: () => {
      if (isHeld(SPRINGLESS_2)) applyEnemy(GLACIO_CHAFE, 1);
    } },
    { hitFrame: 29, mv: 4002, energy: 68, concerto: 130, offtune: 2300, forte2: 7 },
  ]});
const UBA3 = hiyukiAction("Basic - Foreclaimed Self 3", { input: Input.Basic, inputPriority: 1,
  after: [UBA2, FDC, TUNE_BREAK], holds: FORECLAIMED_SELF, animFrames: 74, castPriority: 2, node: Node.Normal,
  cast: Cast.Basic, type: Type.Liberation, bullets: [
    { hitFrame: 10, mv: 2516, energy: 43, concerto: 82, offtune: 1446, forte2: 5 },
    { hitFrame: 16, commitFrame: 10, mv: 2516, energy: 43, concerto: 82, offtune: 1446, forte2: 5 },
    { hitFrame: 22, commitFrame: 10, mv: 2516, energy: 43, concerto: 82, offtune: 1446, forte2: 5 },
    { hitFrame: 28, commitFrame: 10, mv: 2516, energy: 43, concerto: 82, offtune: 1446, forte2: 5 },
    { hitFrame: 58, commitFrame: 10, mv: 6708, energy: 114, concerto: 217, offtune: 3856, forte2: 12,
      ...CHAFE },
  ]});
const FBA4 = hiyukiAction("Basic - Foreclaimed Self 4", { input: Input.Basic, inputPriority: 1, after: [UBA3],
  holds: FORECLAIMED_SELF, animFrames: 65, castPriority: 2, node: Node.Normal, cast: Cast.Basic,
    type: Type.Liberation,
  bullets: [
    { hitFrame: 8, mv: 2993, energy: 51, concerto: 97, offtune: 1720, forte2: 6 },
    { hitFrame: 16, mv: 2993, energy: 51, concerto: 97, offtune: 1720, forte2: 6 },
    { hitFrame: 28, mv: 2993, energy: 51, concerto: 97, offtune: 1720, forte2: 6 },
    { hitFrame: 36, mv: 2993, energy: 51, concerto: 97, offtune: 1720, forte2: 6 },
    { hitFrame: 44, mv: 2993, energy: 51, concerto: 97, offtune: 1720, forte2: 6,
      ...CHAFE },
  ]});
const FBA5 = hiyukiAction("Basic - Foreclaimed Self 5", { input: Input.Basic, inputPriority: 1, after: [FBA4],
  holds: FORECLAIMED_SELF, animFrames: 82, castPriority: 2, node: Node.Normal, cast: Cast.Basic,
    type: Type.Liberation,
  bullets: [
    { hitFrame: 17, mv: 1217, energy: 21, concerto: 40, offtune: 700, forte2: 24,
      ...CHAFE },
    { hitFrame: 70, commitFrame: 23, mv: 10947, energy: 185, concerto: 354, offtune: 6293 },
  ]});
const Outro = hiyukiAction("Outro - Snowlight Blessing", {
  animFrames: 0,
  cast: Cast.Outro, input: Input.SwapOut, minConcerto: 10000, castConcerto: -10000,
  updateBuffs: () => queueQTE(SNOWLIGHT_BLESSING, true)
});

const FineSnowBite = new Action("Glacio Bite - Fine Snow", {
  element: Attribute.Glacio, type: Type.Status, subtype: Subtype.GlacioChafe, scaling: Scaling.Dot,
  bullets: [{ hitFrame: 0, mv: 10200 }], field: FINE_SNOW,
});

const FROSTHARDEN_IAI = new Buff({ name: "Hiyuki: Frostharden Iai", maxStacks: 3 ,
  updateBuffs: () => {
    if (runningAction(Iai)) addGain({ forte3: 1 });
  },
  afterAction: () => { if (runningAction(Iai)) removeStack(FROSTHARDEN_IAI, 1); },
});

const SNOWFORGED_BLADE = new Buff({ name: "Hiyuki: Snowforged Blade", maxStacks: 3 ,
  applyStats: () => {
    if (runningBullet(Lib2Hold, -1) || (runningBullet(Lib2Tap, -1) && frozenStacks() >= 3))
      addStat(Stat.AddMv, 79524 * frozenStacks());
  },
  afterAction: () => {
    if (runningAction(Lib2Hold) || (runningAction(Lib2Tap) && stacksOf(SNOWFORGED_BLADE) >= 3))
      revokeCurrent(SNOWFORGED_BLADE);
  },
});

const FROSTBLIGHT_ENHANCED = new Buff({
  name: "Hiyuki: Frostblight (Stage 3)",
  lostOnSwap: true,
  updateBuffs: () => {
    if (runningAction(BA3)) addGain({ forte1: 100 });
  },
  afterAction: () => { if (runningAction(BA3)) revokeCurrent(FROSTBLIGHT_ENHANCED); },
});

// The stacks are a bit set, not a count: 1, 2, 4 for each team slot that has paid, 8 for S3's free
// one. The tier is how many bits are set, capped at 3.
const snowRust = (slots = frozenStacks()): number => {
  return Math.min(3, (slots & 1) + ((slots >> 1) & 1) + ((slots >> 2) & 1) + ((slots >> 3) & 1));
};

const SNOW_RUST = new Buff({
  name: "Hiyuki: Snow Rust", maxStacks: 1 + 2 + 4 + 8,
  display: () => `Hiyuki: Snow Rust x${snowRust()}`,
  hitGlobal: () => {
    if (currentTeam().slot !== currentMember() || snowRust() < 2) return;
    for (let i = isHeld(HY_S6) ? applied(GLACIO_CHAFE) : appliedByMe(GLACIO_CHAFE); i > 0; i--) queue(FineSnowBite);
  },
  applyStats: () => {
    addStat(Stat.CritDmg, 40);
    if (isHeld(HY_S6) && snowRust() >= 2) addStatAs(HY_S6, Stat.CritDmg, 40);
    if (isHeld(HY_S3) && runningAction(FineSnowBite)) addStatAs(HY_S3, Stat.MulMv, 488);
    if (!isActive()) return;
    addStat(Stat.Amp, snowRust() >= 3 ? 60 : 30, Subtype.GlacioChafe);
  },
});
const SNOWLIGHT_BLESSING = new Buff({
  name: "Hiyuki: Outro",
  duration: 60 * 20,
  applyStats: () => {
    if (currentTeam().slot.resonator === HIYUKI_RESONATOR || stacksOfEnemy(GLACIO_BITE) === 0) return;
    addStat(Stat.Amp, 20, Attribute.Glacio);
  },
});

const HY_INHERENT_1 = new Inherent({
  name: "Inherent: Fine Snow",
  hitGlobal: () => {
    currentTeam().slots.forEach((m, i) => {
      if (!inflictedBy(GLACIO_CHAFE, m) && !inflictedBy(HAVOC_BANE, m)) return;
      const slot = 1 << i;
      if ((stacksOf(SNOW_RUST) & slot) === 0) applyCurrent(SNOW_RUST, slot);
    });
    if (isHeld(HY_S6) && snowRust(stacksOf(SNOW_RUST)) >= 3) applyEnemy(HY_S6_BITE, 1);
  },
});

const HY_S6_BITE = new Debuff({ name: "Hiyuki S6: Into a Night Without End (Glacio Bite)",
  stats: [[Stat.UniqueAmp1, 25, Subtype.GlacioChafe]] });

const HY_INHERENT_2 = new Inherent({
  name: "Inherent: Ephemeral Realm",
  combatStart: () => applyCurrent(SNOWFORGED_BLADE, 1),
});

const HIYUKI_TALENTS = new Talent({
  name: "Hiyuki: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.CritRate, 8]],
});

const converted = [0, 0, 0];
// Catches Chafe laid in `afterAction` (Suisui's Plume Steps), after the resonator's `hitGlobal`
// has converted. An enemy Debuff so it runs last in that phase.
const LATE_BITE = new Debuff({
  afterAction: () => {
    const late = stacksOfEnemy(GLACIO_CHAFE);
    if (late === 0) return;
    revokeEnemy(GLACIO_CHAFE);
    applyEnemy(GLACIO_BITE, late);
    const team = currentTeam();
    const cap = team.enemyMax(GLACIO_CHAFE);
    const hers = team.slots[team.onField]!.resonator === HIYUKI_RESONATOR;
    if (hers) {
      for (let i = 0; i < late; i++) queueOn(HIYUKI_RESONATOR, BITE_RUNGS[cap]!);
      // read by name: `frozenStacks()` here is this Debuff's own count
      if (snowRust(stacksOf(SNOW_RUST)) >= 2) for (let i = 0; i < late; i++) queueOn(HIYUKI_RESONATOR, FineSnowBite);
      return;
    }
    const rung = GLACIO_CHAFE_ACTIONS[cap]!;
    let rest = late;
    for (const s of team.slots) {
      const n = Math.min(rest, appliedByMember(GLACIO_CHAFE, s) - converted[s.index]!);
      for (let i = 0; i < n; i++) queueOn(s.resonator!, rung);
      rest -= Math.max(0, n);
    }
    for (let i = 0; i < rest; i++) queueOn(team.slot.resonator!, rung);
  },
});

const FORECLAIMED_HITS = new Set<Action>([UBA1, UBA2, UBA3, FBA4, FBA5, UHA, UMA1, UMA2, UMA3, FDC]);
const SPRINGLESS_1 = new Buff({
  name: "Hiyuki S1: Springless (Stage 1)",
  afterAction: () => { if (runningAction(UBA1)) revokeCurrent(SPRINGLESS_1); },
});
const SPRINGLESS_2 = new Buff({
  name: "Hiyuki S1: Springless (Stage 2)",
  afterAction: () => { if (runningAction(UBA2)) revokeCurrent(SPRINGLESS_2); },
});
const HY_S1 = new Sequence({
  name: "Hiyuki S1: Springless",
  applyStats: () => { if (runningAnyOf(FORECLAIMED_HITS)) addStat(Stat.MulMv, 120); },
  grants: [{ on: onAction(Lib1), buff: SPRINGLESS_1 }, { on: onAction(Lib1), buff: SPRINGLESS_2 }],
});

const FROSTHEART_SURGE = new Buff({
  name: "Hiyuki S2: To Burn Cold in Silence", maxStacks: 2,
  updateBuffs: () => {
    if (runningAction(USkill1) || runningAction(USkill2)) addGain({ forte2: 50 });
  },
  afterAction: () => { if (runningAction(USkill1) || runningAction(USkill2)) removeStack(FROSTHEART_SURGE, 1); },
});
const HY_S2 = new Sequence({
  name: "Hiyuki S2: To Burn Cold in Silence",
  combatStart: () => { applyCurrent(SNOWFORGED_BLADE, 3); applyCurrent(FROSTHEART_SURGE, 2); },
  applyStats: () => { if (runningAction(Iai)) addStat(Stat.MulMv, 125); },
});

const HY_S3 = new Sequence({
  name: "Hiyuki S3: No Self, No Bound",
  combatStart: () => applyCurrent(SNOW_RUST, 8),
  applyStats: () => { if (runningAction(FrostSplinter) || runningAction(FHA)) addStat(Stat.MulMv, 160); },
});

const LIKE_REEDS_ON_TIDES = new Buff({ name: "Hiyuki S4: Like Reeds on Tides", duration: 60 * 30,
  stats: [[Stat.DmgBonus, 20]] });
const HY_S4 = new Sequence({
  name: "Hiyuki S4: Like Reeds on Tides",
  updateBuffs: () => {
    if (runningAction(Skill) || runningAction(USkill1) || runningAction(USkill2)) {
      applyTeam(LIKE_REEDS_ON_TIDES, 1);
      applyCurrent(HEALS, 1);
    }
  },
});

const HY_S5 = new Sequence({
  name: "Hiyuki S5: Vessel of Thousand Wishes",
  applyStats: () => {
    if (runningAction(Skill) || runningAction(USkill1) || runningAction(USkill2)) addStat(Stat.MulMv, 80);
  },
});

const HY_S6 = new Sequence({
  name: "Hiyuki S6: Into a Night Without End",
  applyStats: () => {
    if (runningAction(Lib1) || runningAction(Lib2Tap) || runningAction(Lib2Hold)) addStat(Stat.CritDmg, 500);
  },
});

const HY_SEQUENCES = [HY_S1, HY_S2, HY_S3, HY_S4, HY_S5, HY_S6];

const Iai = hiyukiAction("Forte Basic - Iai", {
  input: Input.Basic, inputPriority: 1, minForte2: 100, holds: IAI_STANCE, lacks: IAI_PLAYING, animFrames: 41,
    animPriority: { 8: 3, 41: 2 }, castPriority: 7,
  node: Node.Forte, cast: Cast.Basic, type: Type.Liberation, bullets: [
    { hitFrame: 2, commitFrame: 0, mv: 28382, energy: 112, concerto: 215, offtune: 3807,
      updateDebuffs: () => {
        if (isHeld(FROSTHARDEN_IAI)) applyEnemy(GLACIO_CHAFE, 3);
        FROSTBIND.updateDebuffs();
      } },
    { hitFrame: 15, commitFrame: 0, mv: 4731, energy: 19, concerto: 36, offtune: 635 },
    { hitFrame: 20, commitFrame: 0, mv: 4731, energy: 19, concerto: 36, offtune: 635 },
    { hitFrame: 26, commitFrame: 0, mv: 4731, energy: 19, concerto: 36, offtune: 635 },
    { hitFrame: 31, commitFrame: 0, mv: 4731, energy: 19, concerto: 36, offtune: 635 },
  ],
  castForte2: -100,
  updateBuffs: () => applyCurrent(IAI_PLAYING, 1),
});

const IaiFlash = hiyukiAction("Dash - Iai Stance", { castStamina: -2000, input: Input.Dash, lacks: DODGE_LACKS,
  grants: DODGE_GRANTS,
  after: [UBA1, UBA2, UBA3, FBA4, FBA5, UHA, UMA1, UMA2, UMA3, FDC, USkill1, USkill2, Iai, Intro, UIntro],
  minForte2: 100, cast: Cast.Dash, animFrames: 30, castPriority: 6, animPriority: { 0: 9 },
  updateBuffs: () => applyCurrent(IAI_STANCE, 1) });
Iai.setAfter([IaiFlash, Iai]);

export const HIYUKI_RESONATOR = new Resonator({
  id: 1108,
  body: Body.FemaleXL,
  release: 3.3,
  name: "Hiyuki",
  stats: [[Stat.BaseHp, 10300], [Stat.BaseAtk, 462.5], [Stat.BaseDef, 1112.2202]],
  talent: HIYUKI_TALENTS,
  inherent1: HY_INHERENT_1,
  inherent2: HY_INHERENT_2,
  element: Attribute.Glacio,
  weapon: WeaponType.Sword,
  color: "#a2d0ff",
  actions: [BA1, BA1.swapIn(), BA2, BA3, MA, MA.swapIn(), DC, FrostSplinter, UBA1, UBA1.swapIn(), UBA2, UBA3, FBA4,
    FBA5, FDC, UMA1, UMA1.swapIn(), UMA2, UMA3, UMA3Hold, UHA, FHA, Skill, USkill1, USkill2, Lib1, Lib2Tap, Lib2Hold,
    Iai, Intro, UIntro, Outro, IaiFlash],
  maxEnergy: 12500,
  maxForte1: 300,
  maxForte2: 300,
  maxForte3: 3,
  combatStart: () => {
    applyEnemy(LATE_BITE, 1);
    applyCurrent(PRESENT_SELF, 1);
  },
  updateBuffs: () => {
    const prev = previousPress();
    if (!prev || runningAction(Iai) || runningAction(UMA1) || runningAction(UMA2) || runningAction(UMA3)) return;
    if (UMA2.follows(currentMember(), prev) || UMA3.follows(currentMember(), prev)) chainAs(prev);
  },

  // `hitGlobal` runs after every infliction and before the stats, so Chafe's own damage never fires.
  // `queueOn` the applier: a plain `queue` would credit every teammate's stack to her.
  hitGlobal: () => {
    for (const s of currentTeam().slots) converted[s.index] = appliedByMember(GLACIO_CHAFE, s);
    const inflicted = applied(GLACIO_CHAFE);
    if (inflicted === 0) return;
    revokeEnemy(GLACIO_CHAFE);
    applyEnemy(GLACIO_BITE, inflicted);
    const cap = currentTeam().enemyMax(GLACIO_CHAFE);
    const hers = currentTeam().slots[currentTeam().onField] === currentMember();
    const applier = currentTeam().slot.resonator!;
    const theirs = currentTeam().slots[currentTeam().onField]?.resonator === applier ? OWN_CHAFE_RUNGS.get(applier)
      : undefined;
    const rung = (hers ? BITE_RUNGS[cap] : (theirs ?? GLACIO_CHAFE_ACTIONS)[cap])!;
    for (let i = 0; i < inflicted; i++) queueOn(applier, rung);
  },

});


const UBA123 = new ActionGroup("Basic - Foreclaimed Self 123", [UBA1, UBA2, UBA3]);
const UHAUBA23 = new ActionGroup("Heavy - Foreclaimed Self + Basic 23", [UHA, UBA2, UBA3]);
const BA123 = new ActionGroup("Basic - Present Self 123", [BA1, BA2, BA3]);

const HY_ECHOES = [
  new EchoLoadout(VOIDBORNE_CONSTRUCT_MAINSLOT, QUIET_SNOWFALL_5PC),
]

const HY_ROTATION = new Rotation([
  SWAPIN_OPENER, BA123.hit(), Skill, BA3, FrostSplinter, Lib1,
  UHAUBA23, UHAUBA23.dash(), Iai.jump(), USkill2.dash(), Iai.jump(), USkill2.dash(), Iai.jump(), UMA3Hold,
  FHA, VOIDBORNE_CONSTRUCT, Lib2Tap, Outro,

  Intro.firstIntro(), BA3, FrostSplinter, Lib1,
  //UHAUBA23, UHAUBA23, UHAUBA23.dash(), Iai.jump(), USkill2.dash(), Iai, Iai.jump(), USkill2.dash(), Iai, // 4 iai
  UHAUBA23, UHAUBA23.dash(), Iai.jump(), USkill2.dash(), Iai.jump(), USkill2.dash(), Iai.jump(), UMA3Hold,
  FHA, VOIDBORNE_CONSTRUCT, Lib2Tap, Skill.instaSwap(), Outro,

  SWAPIN, BA123.hit(), Skill,
  Intro, BA3, FrostSplinter, Lib1,
  //UHAUBA23, UHAUBA23, UHAUBA23.dash(), Iai.jump(), USkill2.dash(), Iai, Iai.jump(), USkill2.dash(), Iai, // 4 iai
  UHAUBA23, UHAUBA23.dash(), Iai.jump(), USkill2.dash(), Iai.jump(), USkill2.dash(), Iai.jump(), UMA3Hold,
  FHA, VOIDBORNE_CONSTRUCT, Lib2Hold, Skill.instaSwap(), Outro,
]);

const HY_ROTATION_S2 = new Rotation([
  SWAPIN_OPENER, BA123.hit(), Skill, BA3, FrostSplinter, Lib1,
  UHAUBA23,UHAUBA23.dash(), Iai.jump(), USkill2.dash(), Iai.jump(), USkill2.dash(), Iai,Iai.jump(), UMA3Hold,
  FHA, VOIDBORNE_CONSTRUCT, Lib2Tap, Outro,

  Intro.firstIntro(), BA3, FrostSplinter, Lib1,
  UHAUBA23,UHAUBA23.dash(), Iai.jump(), USkill2.dash(), Iai.jump(), USkill2.dash(), Iai,Iai.jump(), UMA3Hold,
  FHA, VOIDBORNE_CONSTRUCT, Lib2Tap, Skill.instaSwap(), Outro,

  SWAPIN, BA123.hit(), Skill,
  Intro, BA3, FrostSplinter, Lib1,
  UHAUBA23,UHAUBA23.dash(), Iai.jump(), USkill2.dash(), Iai.jump(), USkill2.dash(), Iai,
  FHA, VOIDBORNE_CONSTRUCT, Lib2Hold, Skill.instaSwap(), Outro,
]);

export const HIYUKI = new Loadout({
  id: 11081,
  resonator: HIYUKI_RESONATOR,
  weapons: [FROSTBURN, EMERALD_OF_GENESIS, FEATHER_EDGE],
  echoes: new Echoes({
    sets: HY_ECHOES,
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.ATK4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Glacio3,
      Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.Liberation, Substat.AtkPct, Substat.FlatAtk,
      Substat.Skill),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.Liberation, Substat.AtkPct, Substat.FlatAtk,
      Substat.Skill, Substat.Basic),
  }),
  rotation: { 0: HY_ROTATION, 2: HY_ROTATION_S2 },
  sequences: HY_SEQUENCES,
});
