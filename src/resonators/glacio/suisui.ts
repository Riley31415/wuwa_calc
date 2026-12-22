import { Stat, Attribute, WeaponType, Type, Subtype, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Debuff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { coordinatedBuff } from "../../engine/hooks/buffs.js";
import { applied, appliedByMember, consumedAny, consumedByMember, onAction, runningAction, currentTeam, isType, isActive, casting, currentMember, ticksOfTeam, runningAnyOf, chainAs, previousPress, queueOn, queueOutro, addBuff, applyCurrent, applyEnemy, applyTeam, maxStackIncrease, dropMaxStackIncrease, removeStackTeam, revokeCurrent, revokeTeam, stacksOfTeam, stacksOfEnemy, isHeld, addGain, addStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { ActionGroup, Action, Cooldown, SUCCESSFUL_DODGE } from "../../engine/def/action.js";
import { SWAPIN } from "../../engine/def/markers.js";
import { AERO_EROSION, ELECTRO_FLARE, ELECTRO_RAGE, FUSION_BURST, GLACIO_CHAFE, HAVOC_BANE, HEALS, SPECTRO_FRAZZLE, inflictedNegativeStatusBy, heal } from "../../engine/def/status.js";
import { FIRSTLIGHTS_HERALD } from "../../weapons/rectifier.js";
import { VARIATION } from "../../weapons/standard.js";
import { FORBIDDEN_BASTION_MAINSLOT, FEATHERED_TRACE_5PC, FORBIDDEN_BASTION } from "../../echoes/mengzhou.js";
import { mainstats, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { SPACETREK_EXPLORER_MAINSLOT, STARRY_RADIANCE_5PC } from "../../echoes/lahairoi.js";
import { JINGRAN_RESONATOR } from "../fusion/jingran.js";

function suisuiAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Glacio, scaling: Scaling.Atk, ...def });
}

const DRIZZLE_STANCE = new Buff({ name: "Suisui: Drizzle Stance", duration: 60 * 15 });

const BA1 = suisuiAction("Basic - Zephyr Stance 1", { input: Input.Basic, castPosition: Position.Grounded,
  lacks: DRIZZLE_STANCE, animFrames: 24, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 8, commitFrame: 2, mv: 6315, energy: 100, concerto: 318, offtune: 3176, forte1: 24 }]});
const BA2 = suisuiAction("Basic - Zephyr Stance 2", { input: Input.Basic, inputPriority: 1, after: [BA1],
  animFrames: 46, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 12, commitFrame: 9, mv: 6100, energy: 96, concerto: 307, offtune: 3068, forte1: 23 },
    { hitFrame: 30, commitFrame: 27, mv: 6100, energy: 96, concerto: 307, offtune: 3068, forte1: 23 },
  ]});
const BA3 = suisuiAction("Basic - Zephyr Stance 3", { input: Input.Basic, inputPriority: 1, after: [BA2],
  animFrames: 51, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 22, commitFrame: 16, mv: 4180, energy: 66, concerto: 211, offtune: 2103, forte1: 16 },
    { hitFrame: 29, commitFrame: 23, mv: 4180, energy: 66, concerto: 211, offtune: 2103, forte1: 16 },
    { hitFrame: 41, commitFrame: 35, mv: 5574, energy: 88, concerto: 281, offtune: 2804, forte1: 21 },
  ]});
const MA = suisuiAction("Mid-air - Zephyr Stance Plunge", { castStamina: -3000, animFrames: 45, animPriority: { 0: 5,
  45: 2 },
  input: Input.Basic, castPosition: Position.Midair, lacks: DRIZZLE_STANCE, endPosition: Position.Grounded,
  castPriority: 5, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 37, mv: 7072, energy: 186, concerto: 761, offtune: 5928 }] });
const DC = suisuiAction("Dodge Counter - Zephyr Stance 3", { inputPriority: 10, input: Input.Basic,
  after: [SUCCESSFUL_DODGE],
  animFrames: 35, animPriority: { 34: 2 }, castPriority: 5, node: Node.Normal, cast: Cast.DodgeCounter,
  type: Type.Basic, bullets: [
    { hitFrame: 13, mv: 5120, energy: 81, concerto: 258, offtune: 2576, forte1: 9 },
    { hitFrame: 17, mv: 5120, energy: 81, concerto: 258, offtune: 2576, forte1: 9 },
    { hitFrame: 26, mv: 6827, energy: 108, concerto: 344, offtune: 3434, forte1: 12 },
  ]});
const BA4 = suisuiAction("Basic - Zephyr Stance 4", { input: Input.Basic, inputPriority: 1, after: [BA3, DC],
  animFrames: 60, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 2, commitFrame: 0, mv: 1591, energy: 25, concerto: 80, offtune: 800, forte1: 6 },
    { hitFrame: 8, commitFrame: 0, mv: 1591, energy: 25, concerto: 80, offtune: 800, forte1: 6 },
    { hitFrame: 14, commitFrame: 0, mv: 1591, energy: 25, concerto: 80, offtune: 800, forte1: 6 },
    { hitFrame: 20, commitFrame: 0, mv: 1591, energy: 25, concerto: 80, offtune: 800, forte1: 6 },
    { hitFrame: 26, commitFrame: 0, mv: 1591, energy: 25, concerto: 80, offtune: 800, forte1: 6 },
    { hitFrame: 41, commitFrame: 0, mv: 7953, energy: 125, concerto: 400, offtune: 4000, forte1: 30 },
  ]});
const SKILL_CD = new Cooldown({ frames: 60 * 6 });
const Skill = suisuiAction("Skill - Vernal Screen: Zephyr Stance", { input: Input.Skill, animFrames: 55,
  animPriority: { 54: 2 }, castPriority: 5, cooldown: SKILL_CD, node: Node.Skill, cast: Cast.Skill, type: Type.Skill,
  bullets: [
    { hitFrame: 25, mv: 2386, energy: 38, concerto: 120, offtune: 1200, forte1: 40 },
    { hitFrame: 31, mv: 2386, energy: 38, concerto: 120, offtune: 1200 },
    { hitFrame: 37, mv: 2386, energy: 38, concerto: 120, offtune: 1200 },
    { hitFrame: 43, mv: 2386, energy: 38, concerto: 120, offtune: 1200 },
    { hitFrame: 49, mv: 2386, energy: 38, concerto: 120, offtune: 1200 },
    { hitFrame: 55, mv: 2386, energy: 38, concerto: 120, offtune: 1200 },
  ] });

const SKY_CD = new Cooldown({ frames: 60 * 25 });

const SPRING = { 
  animFrames: 78, animPriority: { 78: 2 }, castPriority: 7,endPosition: Position.Midair,
  node: Node.Skill, cast: Cast.Skill, type: Type.Skill, scaling: Scaling.Hp,
  castForte1: -120, resetForte2: true,
  updateBuffs: () => applyCurrent(DRIZZLE_STANCE, 1),
  updateDebuffs: () => {
    applyEnemy(GLACIO_CHAFE, 1);
    applyTeam(ENRICHMENT, 2);
  },
};
const ESkill = suisuiAction("Skill - Awakening Spring", { input: Input.Skill, inputPriority: 1, minForte1: 120,
  ...SPRING, cooldown: 60 * 15,
  bullets: [{ hitFrame: 60, mv: 2863, energy: 500, concerto: 960, offtune: 9600 }] });
const ESkillSky = suisuiAction("Skill - Awakening Spring (Sky Over Water)", { input: Input.Skill, inputPriority: 2,
  minForte1: 120, ...SPRING, cooldown: SKY_CD,
  bullets: [{ hitFrame: 60, mv: 2863, energy: 1800, concerto: 2760, offtune: 81600 }] });

const FBA1 = suisuiAction("Basic - Drizzle Stance 1", { input: Input.Basic, inputPriority: 1,
  castPosition: Position.Grounded, holds: DRIZZLE_STANCE, animFrames: 31, castPriority: 2, node: Node.Forte,
  cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 20, commitFrame: 17, mv: 1957, energy: 31, concerto: 99, offtune: 984, forte2: 21 },
    { hitFrame: 24, commitFrame: 17, mv: 1957, energy: 31, concerto: 99, offtune: 984, forte2: 21 },
    { hitFrame: 31, commitFrame: 28, mv: 1957, energy: 31, concerto: 99, offtune: 984, forte2: 21 },
    { hitFrame: 34, commitFrame: 28, mv: 1957, energy: 31, concerto: 99, offtune: 984, forte2: 21 },
  ]});
const FBA2 = suisuiAction("Basic - Drizzle Stance 2", { input: Input.Basic, inputPriority: 2, after: [FBA1],
  holds: DRIZZLE_STANCE, animFrames: 70, castPriority: 2, node: Node.Forte, cast: Cast.Basic, type: Type.Basic,
  bullets: [
    { hitFrame: 23, mv: 3181, energy: 50, concerto: 160, offtune: 1600, forte2: 34 },
    { hitFrame: 32, mv: 3181, energy: 50, concerto: 160, offtune: 1600, forte2: 34 },
    { hitFrame: 36, mv: 1591, energy: 25, concerto: 80, offtune: 800, forte2: 17 },
    { hitFrame: 40, commitFrame: 36, mv: 1591, energy: 25, concerto: 80, offtune: 800, forte2: 17 },
    { hitFrame: 43, commitFrame: 36, mv: 1591, energy: 25, concerto: 80, offtune: 800, forte2: 17 },
    { hitFrame: 47, commitFrame: 36, mv: 1591, energy: 25, concerto: 80, offtune: 800, forte2: 17 },
    { hitFrame: 51, commitFrame: 36, mv: 3181, energy: 50, concerto: 160, offtune: 1600, forte2: 34 },
  ]});
const FBA3 = suisuiAction("Basic - Drizzle Stance 3", { input: Input.Basic, inputPriority: 2, after: [FBA2],
  holds: DRIZZLE_STANCE, animFrames: 66, castPriority: 2, node: Node.Forte, cast: Cast.Basic, type: Type.Basic,
  bullets: [
    { hitFrame: 11, mv: 1376, energy: 22, concerto: 70, offtune: 692, forte2: 15 },
    { hitFrame: 16, commitFrame: 11, mv: 1376, energy: 22, concerto: 70, offtune: 692, forte2: 15 },
    { hitFrame: 20, mv: 1376, energy: 22, concerto: 70, offtune: 692, forte2: 15 },
    { hitFrame: 25, commitFrame: 20, mv: 1376, energy: 22, concerto: 70, offtune: 692, forte2: 15 },
    { hitFrame: 29, mv: 1376, energy: 22, concerto: 70, offtune: 692, forte2: 15 },
    { hitFrame: 34, commitFrame: 29, mv: 1376, energy: 22, concerto: 70, offtune: 692, forte2: 15 },
    { hitFrame: 38, mv: 1376, energy: 22, concerto: 70, offtune: 692, forte2: 15 },
    { hitFrame: 43, commitFrame: 38, mv: 1376, energy: 22, concerto: 70, offtune: 692, forte2: 15 },
    { hitFrame: 47, mv: 1376, energy: 22, concerto: 70, offtune: 692, forte2: 15 },
    { hitFrame: 52, commitFrame: 47, mv: 1376, energy: 22, concerto: 70, offtune: 692, forte2: 15 },
    { hitFrame: 56, mv: 1376, energy: 22, concerto: 70, offtune: 692, forte2: 15 },
    { hitFrame: 61, commitFrame: 56, mv: 1376, energy: 22, concerto: 70, offtune: 692, forte2: 15 },
  ]});
const FBA4 = suisuiAction("Basic - Drizzle Stance 4", {
  input: Input.Basic, inputPriority: 2, after: [FBA3], holds: DRIZZLE_STANCE, animFrames: 64, castPriority: 2,
  node: Node.Forte, cast: Cast.Basic, type: Type.Basic, bullets: [{ hitFrame: 48, mv: 15905, energy: 250,
    concerto: 800,
    offtune: 8000, forte2: 170 }],
  updateDebuffs: () => applyEnemy(GLACIO_CHAFE, 1),
});
const FHA = suisuiAction("Heavy - Drizzle Stance", { castStamina: -2000, animFrames: 97, castPriority: 4,
  endPosition: Position.Midair,
  input: Input.BasicHold, holds: DRIZZLE_STANCE, node: Node.Forte, cast: Cast.Heavy, type: Type.Heavy, bullets: [
    { hitFrame: 14, mv: 1193, energy: 19, concerto: 60, offtune: 600, forte2: 13 },
    { hitFrame: 17, commitFrame: 14, mv: 1193, energy: 19, concerto: 60, offtune: 600, forte2: 13 },
    { hitFrame: 20, commitFrame: 14, mv: 1193, energy: 19, concerto: 60, offtune: 600, forte2: 13 },
    { hitFrame: 23, commitFrame: 14, mv: 1193, energy: 19, concerto: 60, offtune: 600, forte2: 13 },
    { hitFrame: 26, commitFrame: 14, mv: 1193, energy: 19, concerto: 60, offtune: 600, forte2: 13 },
    { hitFrame: 29, commitFrame: 14, mv: 1193, energy: 19, concerto: 60, offtune: 600, forte2: 13 },
    { hitFrame: 32, commitFrame: 14, mv: 1193, energy: 19, concerto: 60, offtune: 600, forte2: 13 },
    { hitFrame: 35, commitFrame: 14, mv: 1193, energy: 19, concerto: 60, offtune: 600, forte2: 13 },
    { hitFrame: 38, commitFrame: 14, mv: 1193, energy: 19, concerto: 60, offtune: 600, forte2: 13 },
    { hitFrame: 41, commitFrame: 14, mv: 1193, energy: 19, concerto: 60, offtune: 600, forte2: 13 },
    { hitFrame: 82, mv: 11929, energy: 188, concerto: 600, offtune: 6000, forte2: 128 },
  ]});
const FHA2 = suisuiAction("Basic - Illuminating Dew", { castStamina: -3000, input: Input.BasicHold, inputPriority: 1,
  after: [FHA],
  holds: DRIZZLE_STANCE, endPosition: Position.Grounded, animFrames: 64, animPriority: { 64: 2 }, castPriority: 5,
  node: Node.Forte, cast: Cast.Basic, type: Type.Basic, bullets: [{ hitFrame: 30, mv: 10498, energy: 275,
    concerto: 880,
  offtune: 8800 }]});
const FMA = suisuiAction("Basic - Swallow's Cut", { castStamina: -3000, 
  input: Input.Basic, inputPriority: 1, castPosition: Position.Midair, holds: DRIZZLE_STANCE,
  endPosition: Position.Grounded, animFrames: 60, animPriority: { 58: 2 }, castPriority: 5,
  node: Node.Forte, cast: Cast.Basic, type: Type.Basic, bullets: [{ hitFrame: 33, mv: 10765, energy: 282,
    concerto: 903,
    offtune: 9024 }]});
const FSkill = suisuiAction("Skill - Vernal Screen: Drizzle Stance", {
  endPosition: Position.Grounded,  animFrames: 54, animPriority: { 54: 2 }, castPriority: 5,
  input: Input.Skill, inputPriority: 3, holds: DRIZZLE_STANCE, cooldown: SKILL_CD, node: Node.Skill, cast: Cast.Skill,
    type: Type.Skill, bullets: [
    { hitFrame: 26, mv: 1193, energy: 19, concerto: 60, offtune: 600, forte2: 100 },
    { hitFrame: 30, commitFrame: 26, mv: 1193, energy: 19, concerto: 60, offtune: 600 },
    { hitFrame: 35, commitFrame: 26, mv: 1193, energy: 19, concerto: 60, offtune: 600 },
    { hitFrame: 40, commitFrame: 26, mv: 1193, energy: 19, concerto: 60, offtune: 600 },
    { hitFrame: 45, commitFrame: 26, mv: 1193, energy: 19, concerto: 60, offtune: 600 },
    { hitFrame: 50, commitFrame: 26, mv: 1193, energy: 19, concerto: 60, offtune: 600 },
    { hitFrame: 57, commitFrame: 26, mv: 7158, energy: 113, concerto: 360, offtune: 3600 },
  ]});

const Liberation = suisuiAction("Liberation - Song of Thoroughfare", {
  input: Input.Liberation, animFrames: 264, castPriority: 10, timestop: [0, 264], motionStop: [0, 264],
    cooldown: 60 * 25,endPosition: Position.Midair,
  node: Node.Liberation, cast: Cast.Liberation, castEnergy: -17500,
  updateBuffs: () => applyTeam(CEASELESS_LANDSCAPE, 1)
});

const JADE = {
  endPosition: Position.Midair, animFrames: 78, animPriority: { 78: 2 }, castPriority: 11, blocks: { swap: 60 },
    motionStop: [4, 58],
  node: Node.Intro, cast: Cast.Intro, type: Type.Intro, scaling: Scaling.Hp,
  castConcerto: 1000, resetForte1: true, resetForte2: true,
  updateBuffs: () => applyCurrent(DRIZZLE_STANCE, 1),
  updateDebuffs: () => {
    applyEnemy(GLACIO_CHAFE, 1);
    applyTeam(ENRICHMENT, 2);
  },
};
const Intro = suisuiAction("Intro - Tinkling Jade", { input: Input.Intro, ...JADE,
  bullets: [{ hitFrame: 60, mv: 2863, energy: 1000, concerto: 960, offtune: 9600 }] });
const IntroSky = suisuiAction("Intro - Tinkling Jade (Sky Over Water)", { input: Input.Intro, inputPriority: 1, ...JADE,
  cooldown: SKY_CD, bullets: [{ hitFrame: 60, mv: 2863, energy: 2300, concerto: 2760, offtune: 81600 }] });

const ENRICHMENT = new Buff({
  name: "Suisui: Enrichment", maxStacks: 2,
  updateGlobal: () => {
    if (!casting(Cast.Intro) || currentMember().resonator === SUISUI_RESONATOR) return;
    removeStackTeam(ENRICHMENT, 1);
    applyTeam(SPRINGS_BIRTH, SPRINGS_BIRTH.maxStacks);
  },
});
const SKY_FORMS = new Set([ESkillSky, IntroSky]);
const SPRINGS_BIRTH = coordinatedBuff("Suisui: Spring's Birth", 20, () => SUISUI_RESONATOR, heal, { every: 2 });

const Outro = suisuiAction("Outro - Rippling Waters", {
  animFrames: 0,
  cast: Cast.Outro, input: Input.SwapOut, minConcerto: 10000, castConcerto: -10000, resetForte2: true,
  updateBuffs: () => {
    revokeCurrent(DRIZZLE_STANCE);
    applyTeam(RIPPLING_WATERS, 1);
    applyTeam(ROAMING_TRANSCENDENT, 1);
    revokeTeam(TRANSCENDENT_DANCE);
    applyTeam(TRANSCENDENT_DANCE, 1);
  },
});

const LANDSCAPE_CAPS: [Debuff, Subtype, Debuff[], Debuff][] = [
  [SPECTRO_FRAZZLE, Subtype.SpectroFrazzle, [SPECTRO_FRAZZLE],
    new Debuff({ name: "Suisui: Ceaseless Landscape (Spectro Frazzle cap)", duration: 60 * 15 })],
  [FUSION_BURST, Subtype.FusionBurst, [FUSION_BURST],
    new Debuff({ name: "Suisui: Ceaseless Landscape (Fusion Burst cap)", duration: 60 * 15 })],
  [GLACIO_CHAFE, Subtype.GlacioChafe, [GLACIO_CHAFE],
    new Debuff({ name: "Suisui: Ceaseless Landscape (Glacio Chafe cap)", duration: 60 * 15 })],
  [AERO_EROSION, Subtype.AeroErosion, [AERO_EROSION],
    new Debuff({ name: "Suisui: Ceaseless Landscape (Aero Erosion cap)", duration: 60 * 15 })],
  [ELECTRO_FLARE, Subtype.ElectroFlare, [ELECTRO_FLARE, ELECTRO_RAGE],
    new Debuff({ name: "Suisui: Ceaseless Landscape (Electro Flare cap)", duration: 60 * 15 })],
];

const CEASELESS_LANDSCAPE = new Buff({
  name: "Suisui: Ceaseless Landscape",
  duration: 60 * 30,
  hitGlobal: () => voidTide(),
  afterAction: () => voidTide(),
});
function landscapeCaps(): void {
  const landscape = stacksOfTeam(CEASELESS_LANDSCAPE) > 0;
  for (const [status, tag, raised, window] of LANDSCAPE_CAPS) {
    if (landscape && (applied(status) || isType(tag))) {
      applyEnemy(window, 1);
      for (const d of raised) maxStackIncrease(d, 3);
    } else if (!stacksOfEnemy(window)) {
      for (const d of raised) dropMaxStackIncrease(d);
    }
  }
}
function voidTide(): void {
  const me = currentTeam().slot;
  if (me.resonator && consumedByMember(HAVOC_BANE, me)) addBuff(me.resonator, VOID_TIDE, 1);
}

const VOID_TIDE = new Buff({
  name: "Suisui: Ceaseless Landscape (bane)",
  duration: 60 * 30,
  stats: [[Stat.DefIgnore, 6, Attribute.Havoc], [Stat.ResIgnore, 12, Attribute.Havoc]],
});

const RIPPLING_WATERS = new Buff({
  name: "Suisui: Outro",
  duration: 60 * 30,
  stats: [[Stat.Amp, 25]],
});

const REFLECTING_SHADOWS = new Buff({ name: "Suisui: Reflecting Shadows", duration: 60 * 6 });

const ROAMING_TRANSCENDENT = new Buff({
  name: "Suisui: Roaming Transcendent",
  duration: 60 * 30,
  applyStats: () => {
    if (isActive()) addStat(Stat.DmgBonus, 12);
  },
});

const PlumeStep = suisuiAction("Outro - Plume Step", {
  animFrames: 0,
  bullets: [{ hitFrame: 0, element: null, type: null, subtype: null, updateDebuffs: () => {
    applyEnemy(GLACIO_CHAFE, 1);
    applyCurrent(HEALS, 1);
  } }],
});

const TRANSCENDENT_DANCE = new Buff({
  name: "Suisui: Transcendent Dance", duration: 60 * 30,
  tick: {
    every: () => (currentTeam().slots[currentTeam().onField]!.resonator === SUISUI_RESONATOR ? 0 : 60 * 6),
    fire: (n) => { if (n <= 3) queueOn(SUISUI_RESONATOR, PlumeStep); },
  },
  updateBuffs: () => {
    if (currentTeam().slot.resonator === SUISUI_RESONATOR) return;
    if (ticksOfTeam(TRANSCENDENT_DANCE) > 0 && casting(Cast.Outro)) queueOutro(UNDULATING_MIST);
  },
});

// Checked from two hooks: `hitGlobal` pays the hit that spends the stack, `afterAction` catches a
// spend made as the press ends.
function mistEarned(): boolean {
  const me = currentTeam().slot;
  return consumedAny() > 0
    || (stacksOfTeam(MOUNTAINS_WASHED) > 0 && (inflictedNegativeStatusBy(me) || NEGATIVE_STATUS_TAGS.some(isType)));
}
const UNDULATING_MIST: Buff = new Buff({
  name: "Suisui: Undulating Mist", duration: 60 * 14,
  updateBuffs: () => { if (isHeld(MIST_CONSUMED)) consumeMist(); },
  hitGlobal: () => { if (currentTeam().slot === currentMember() && mistEarned()) consumeMist(); },
  afterAction: () => { if (mistEarned()) consumeMist(); },
  lostOnSwap: true,
});
const MIST_CONSUMED: Buff = new Buff({
  name: "Suisui: Undulating Mist (consumed)", duration: 60 * 14,
  stats: [[Stat.BonusAtk, 50]],
  hitGlobal: () => { if (currentTeam().slot === currentMember() && mistEarned()) applyCurrent(MIST_CONSUMED, 1); },
  afterAction: () => { if (mistEarned()) applyCurrent(MIST_CONSUMED, 1); },
  lostOnSwap: true,
});
function consumeMist(): void {
  revokeCurrent(UNDULATING_MIST);
  applyCurrent(MIST_CONSUMED, 1);
}

const TAGGED_STATUSES: [Debuff, Subtype][] = LANDSCAPE_CAPS.map(([status, tag]) => [status, tag]);
const NEGATIVE_STATUS_TAGS: Subtype[] = TAGGED_STATUSES.map(([, tag]) => tag);

const MOUNTAINS_WASHED = new Buff({ name: "Suisui S1: Mountains Washed Into Paintings" });
const SS_S1 = new Sequence({
  name: "Suisui S1: Mountains Washed Into Paintings",
  combatStart: () => applyTeam(MOUNTAINS_WASHED, 1),
});

const CLOUDS_POUR = new Buff({
  name: "Suisui S2: Clouds Pour Like Molten Gold",
  duration: 60 * 30,
  stats: [[Stat.CritDmg, 50]],
});
const CLOUDS_POUR_WATCH = new Buff({
  hitGlobal: () => {
    if (!stacksOfTeam(CEASELESS_LANDSCAPE)) return;
    const actor = currentTeam().slot;
    if (!actor.resonator) return;
    // a loop, not `.some()`: its callback would allocate a closure scope on every hit
    let tagged = false;
    for (const [status, tag] of TAGGED_STATUSES) {
      if (!appliedByMember(status, actor) && !isType(tag)) continue;
      tagged = true;
      break;
    }
    if (tagged || consumedByMember(HAVOC_BANE, actor)) addBuff(actor.resonator, CLOUDS_POUR, 1);
  },
  afterAction: () => {
    const actor = currentTeam().slot;
    if (stacksOfTeam(CEASELESS_LANDSCAPE) && actor.resonator && consumedByMember(HAVOC_BANE, actor))
      addBuff(actor.resonator, CLOUDS_POUR, 1);
  },
});
const SS_S2 = new Sequence({
  name: "Suisui S2: Clouds Pour Like Molten Gold",
  combatStart: () => applyTeam(CLOUDS_POUR_WATCH, 1),
});

const KINGFISHER = new Buff({
  name: "Suisui S3: Kingfisher",
  lostOnSwap: true,
  updateDebuffs: () => { if (runningAction(FBA4)) addGain({ concerto: 2000, forte2: 350 }); },
  afterAction: () => { if (runningAction(FBA4)) revokeCurrent(KINGFISHER); },
});
const SS_S3 = new Sequence({
  name: "Suisui S3: Sparse Curtains Invite Evening Glow",
  updateBuffs: () => {
    if (runningAction(FSkill)) chainAs(FBA3);
  },
  grants: [{ on: onAction(FSkill), buff: KINGFISHER }],
});

const SS_S4 = new Sequence({ name: "Suisui S4: Autumn Mountains in Choir Sing" });

const SS_S5 = new Sequence({
  name: "Suisui S5: I Long To Ride The Eastern Wind",
  applyStats: () => {
    if (runningAction(FBA1) || runningAction(FBA2) || runningAction(FBA3) || runningAction(FBA4) || runningAction(FHA))
      addStat(Stat.MulMv, 100);
  },
});

const SS_S6 = new Sequence({
  name: "Suisui S6: Staying True To This Splendid Realm",
  applyStats: () => { if (runningAnyOf(SKY_FORMS) || runningAction(ESkill)) addStat(Stat.CritDmg, 500); },
});

const SS_SEQUENCES = [SS_S1, SS_S2, SS_S3, SS_S4, SS_S5, SS_S6];

const SS_INHERENT_1 = new Inherent({
  name: "Inherent: Sky Over Water",
  applyStats: () => {
    if (!runningAnyOf(SKY_FORMS)) return;
    addStat(Stat.CritRate, 80);
    addStat(Stat.DmgBonus, 240, Attribute.Glacio);
  },
});

const SS_INHERENT_2 = new Inherent({ name: "Inherent: Glimmering Gold" });

const SUISUI_TALENTS = new Talent({
  name: "Suisui: Talents",
  stats: [
    [Stat.BonusHp, 11.9999997],
    [Stat.HealingBonus, 12],
  ],
});

const SUISUI_RESONATOR = new Resonator({
  id: 1110,
  body: Body.FemaleM,
  release: 3.55,
  name: "Suisui",
  talent: SUISUI_TALENTS,
  inherent1: SS_INHERENT_1,
  inherent2: SS_INHERENT_2,
  element: Attribute.Glacio,
  weapon: WeaponType.Rectifier,
  color: "#e8e6a6",
  actions: [BA1, BA1.swapIn(), BA2, BA3, BA4, MA, MA.swapIn(), DC, Skill, ESkill, ESkillSky, FBA1, FBA1.swapIn(), FBA2,
    FBA3, FBA4, FHA, FHA2, FMA, FMA.swapIn(), FSkill, Liberation, Intro, IntroSky, Outro],
  maxEnergy: 17500,
  maxForte1: 120,
  maxForte2: 600,

  stats: [[Stat.BaseHp, 16712.5], [Stat.BaseAtk, 287.5], [Stat.BaseDef, 1099.998]],
  updateBuffs: () => {
    if (runningAction(SUCCESSFUL_DODGE) && isHeld(DRIZZLE_STANCE)) chainAs(previousPress());
  },
  hitGlobal: landscapeCaps,
});

const FBA1234 = new ActionGroup("Basic - Drizzle Stance 1234", [FBA1, FBA2, FBA3, FBA4]);
const BA123 = new ActionGroup("Basic - Zephyr Stance 123", [BA1, BA2, BA3]);
const FBA123 = new ActionGroup("Basic - Drizzle Stance 123", [FBA1, FBA2, FBA3]);
const FBA12 = new ActionGroup("Basic - Drizzle Stance 12", [FBA1, FBA2]);

const SS_ROTATION = new Rotation([
  SWAPIN, BA123, ESkillSky, FHA.hit(),
  FSkill,
  FBA12,
  FHA.hit(),
  Liberation, FORBIDDEN_BASTION, Outro,
  //FHA.hitCancel(), FSkill, FBA12.commit(), FHA.hitCancel(), // needs r3 weapon, 4.33s loop

  IntroSky,
  FHA.hit(), FSkill, FBA12, FHA.hit(), FMA,
  Liberation, FORBIDDEN_BASTION, Outro,
]);

const SS_ROTATION_S3 = new Rotation([
  SWAPIN, BA123, ESkillSky,
  IntroSky,
  //FSkill, FBA4.cancel(),
  FSkill, FBA4, FBA123,
  FORBIDDEN_BASTION, Liberation, Outro,
]);

export const SUISUI = new Loadout({
  id: 11101,
  resonator: SUISUI_RESONATOR,
  weapons: [FIRSTLIGHTS_HERALD, VARIATION],
  echoes: new Echoes({
    sets: [
      new EchoLoadout(FORBIDDEN_BASTION_MAINSLOT, FEATHERED_TRACE_5PC),
      new EchoLoadout(SPACETREK_EXPLORER_MAINSLOT, STARRY_RADIANCE_5PC).requires(JINGRAN_RESONATOR),
  ],
    mainstats: [mainstats(Mainstat.HP4, Mainstat.ER3, Mainstat.ER3, Mainstat.HP1, Mainstat.HP1)],
    substats: substats(Substat.Er, Substat.CritDmg, Substat.CritRate, Substat.Skill, Substat.HpPct, Substat.FlatHp),
    highSubstats: highSubs(Substat.CritDmg, Substat.CritRate, Substat.Er, Substat.Skill, Substat.HpPct, Substat.FlatHp,
      Substat.Basic),
  }),
  rotation: { 0: SS_ROTATION, 3: SS_ROTATION_S3

  },
  sequences: SS_SEQUENCES,
});
