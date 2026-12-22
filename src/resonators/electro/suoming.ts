import { Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, BuffTarget, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { coordinatedBuff } from "../../engine/hooks/buffs.js";
import { casting, runningAction, resetCooldown, onCast, runningAnyOf, chainAs, queueQTE, applyCurrent, applyTeam, isHeld, revokeCurrent, stacksOf, setForte1, addGain, addStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { SWAP, Action, ActionGroup, SUCCESSFUL_DODGE } from "../../engine/def/action.js";
import { SWAPIN } from "../../engine/def/markers.js";
import { ActionField } from "../../engine/def/field.js";
import { tuneBreak, SWORD_BREAK } from "../../engine/def/tunebreak.js";
import { UNISON, UNISON_BOON, BOON_REACTOR, grantBoon, takeBoon, respondToUnison, unisonOutro, unisonResponse, UNISON_INTRO } from "../../engine/def/unison.js";
import { RED_SPRING, UNSPOKEN_RUE } from "../../weapons/sword.js";
import { EMERALD_OF_GENESIS } from "../../weapons/standard.js";
import { LUMINGLOSS, FEATHER_EDGE } from "../../weapons/battlepass.js";
import { SUHSIN_MAINSLOT, SOULFRAYER_MAINSLOT, SWORN_VIGIL_5PC, SUHSIN, SOULFRAYER } from "../../echoes/mengzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { HERON_MAINSLOT, MOONLIT_CLOUDS_5PC, HERON } from "../../echoes/jinzhou.js";

const DEEP_MIND = new Buff({ name: "Suoming: Deep Mind" });
const AWAKENED_MIND = new Buff({ name: "Suoming: Awakened Mind" });
const ENGRAVED_HEART_READY = new Buff({ name: "Suoming: Engraved Heart Ready" });

function suomingAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Electro, scaling: Scaling.Atk, ...def });
}

const BA1 = suomingAction("Basic - Furled Canopy 1", { input: Input.Basic, castPosition: Position.Grounded,
  holds: AWAKENED_MIND, lacks: DEEP_MIND, animFrames: 24, castPriority: 2,
  bullets: [{ hitFrame: 10, mv: 3155, energy: 191, concerto: 159, offtune: 3174, forte1: 120 }], node: Node.Normal,
  cast: Cast.Basic, type: Type.Basic});
const MA = suomingAction("Mid-air - Furled Canopy Plunge", { castStamina: -3000, input: Input.Basic,
  castPosition: Position.Midair,
  endPosition: Position.Grounded, animFrames: 41, animPriority: { 40: 2 }, castPriority: 4,
  bullets: [{ hitFrame: 29, mv: 8420, energy: 509, concerto: 424, offtune: 8470 }], node: Node.Normal,
    cast: Cast.Basic,
  type: Type.Basic});
const DC = suomingAction("Dodge Counter - Furled Canopy", { inputPriority: 10, input: Input.Basic,
  after: [SUCCESSFUL_DODGE],
  holds: AWAKENED_MIND, animFrames: 47, animPriority: { 0: 2 }, castPriority: 7, node: Node.Normal,
  cast: Cast.DodgeCounter, type: Type.Basic, bullets: [
    { hitFrame: 14, mv: 2766, energy: 167, concerto: 140, offtune: 2783, forte1: 40 },
    { hitFrame: 19, commitFrame: 14, mv: 2766, energy: 167, concerto: 140, offtune: 2783, forte1: 40 },
    { hitFrame: 31, mv: 5532, energy: 334, concerto: 279, offtune: 5565, forte1: 80 },
  ]});
const UDC = suomingAction("Dodge Counter - Unfurled Canopy", { inputPriority: 10, input: Input.Basic,
  after: [SUCCESSFUL_DODGE],
  holds: DEEP_MIND, animFrames: 68, animPriority: { 0: 2 }, castPriority: 7, node: Node.Normal,
    cast: Cast.DodgeCounter,
  type: Type.Basic, bullets: [
    { hitFrame: 12, mv: 17404, energy: 421, concerto: 351, offtune: 7004, forte1: 80 },
    { hitFrame: 37, mv: 5802, energy: 141, concerto: 117, offtune: 2335, forte1: 27 },
    { hitFrame: 43, commitFrame: 37, mv: 5802, energy: 141, concerto: 117, offtune: 2335, forte1: 27 },
    { hitFrame: 49, commitFrame: 37, mv: 5802, energy: 141, concerto: 117, offtune: 2335, forte1: 27 },
  ]});

const RiftCleaver = suomingAction("Skill - Furled Canopy: Rift Cleaver", { input: Input.Skill,
  lacks: ENGRAVED_HEART_READY, animFrames: 42, animPriority: { 40: 2 }, castPriority: 4,
  bullets: [{ hitFrame: 21, commitFrame: 0, mv: 10661, energy: 368, concerto: 307, offtune: 6128 }], cooldown: 60 * 8,
  node: Node.Skill, cast: Cast.Skill, type: Type.Skill,
  updateBuffs: () => {
    if (!isHeld(UNISON)) return;
    addGain({ concerto: -2000 });
    setForte1(0);
    revokeCurrent(UNISON);
    if (isHeld(BOON_RESPONSE)) takeBoon();
    revokeCurrent(BOON_RESPONSE);
    if (!isHeld(ALIGNED_SEALS)) applyCurrent(SEAL_MASTER, 1);
  },
});
const BA2 = suomingAction("Basic - Furled Canopy 2", { input: Input.Basic, inputPriority: 1, after: [BA1, RiftCleaver],
  holds: AWAKENED_MIND, animFrames: 47, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [
    { hitFrame: 14, mv: 1573, energy: 95, concerto: 80, offtune: 1583, forte1: 40 },
    { hitFrame: 19, commitFrame: 14, mv: 1573, energy: 95, concerto: 80, offtune: 1583, forte1: 40 },
    { hitFrame: 31, mv: 3146, energy: 190, concerto: 159, offtune: 3165, forte1: 80 },
  ]});
const CrimsonGleamParry = suomingAction("Skill - Unfurled Canopy: Crimson Gleam", { input: Input.Skill,
  after: [RiftCleaver], animFrames: 67, animPriority: { 67: 0 }, castPriority: 5, node: Node.Skill, cast: Cast.Skill,
  type: Type.Skill, bullets: [
    { hitFrame: 2, mv: 4725, energy: 163, concerto: 136, offtune: 2717, forte1: 48 },
    { hitFrame: 10, mv: 2363, energy: 82, concerto: 68, offtune: 1359, forte1: 24 },
    { hitFrame: 19, commitFrame: 10, mv: 2363, energy: 82, concerto: 68, offtune: 1359, forte1: 24 },
    { hitFrame: 31, mv: 6300, energy: 218, concerto: 182, offtune: 3622, forte1: 64 },
  ]});
const BA3 = suomingAction("Basic - Furled Canopy 3", { input: Input.Basic, inputPriority: 1,
  after: [BA2, DC, CrimsonGleamParry], holds: AWAKENED_MIND, animFrames: 82, castPriority: 2, node: Node.Normal,
  cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 16, mv: 2201, energy: 133, concerto: 111, offtune: 2214, forte1: 36 },
    { hitFrame: 21, commitFrame: 16, mv: 2201, energy: 133, concerto: 111, offtune: 2214, forte1: 36 },
    { hitFrame: 27, commitFrame: 16, mv: 2201, energy: 133, concerto: 111, offtune: 2214, forte1: 36 },
    { hitFrame: 63, mv: 4402, energy: 266, concerto: 222, offtune: 4428, forte1: 72 },
  ]});

const Liberation = suomingAction("Liberation - Umbral Canopy: Miasma Lock", { input: Input.Liberation, holds: DEEP_MIND,
  animFrames: 335, blocks: { swap: 332 }, animPriority: { 332: 0 }, castPriority: 10, timestop: [0, 332],
    motionStop: [0, 332],
  cooldown: 60 * 25,
  node: Node.Liberation, cast: Cast.Liberation, type: Type.Liberation, bullets: [
    { hitFrame: 193, mv: 6089, offtune: 7350 },
    { hitFrame: 199, commitFrame: 193, mv: 6089, offtune: 7350 },
    { hitFrame: 205, commitFrame: 193, mv: 6089, offtune: 7350 },
    { hitFrame: 211, commitFrame: 193, mv: 6089, offtune: 7350 },
    { hitFrame: 217, commitFrame: 193, mv: 6089, offtune: 7350 },
    { hitFrame: 223, commitFrame: 193, mv: 6089, offtune: 7350 },
    { hitFrame: 229, commitFrame: 193, mv: 6089, offtune: 7350 },
    { hitFrame: 235, commitFrame: 193, mv: 6089, offtune: 7350 },
    { hitFrame: 254, mv: 20876, offtune: 25200 },
  ], castForte1: 200, castEnergy: -12500,
  updateBuffs: () => { applyCurrent(UNISON, 1); },
});
const BLIGHT_RAIN_FIELD = new ActionField("Suoming: Blight Rain, Miasmic Thunder");
const ThunderCrest = suomingAction("Liberation - Blight Rain, Miasmic Thunder", {
  type: Type.Liberation, // No Subtype.Coordinated: the game data does not mark it as coordinated damage
  bullets: [{ hitFrame: 3, commitFrame: 0, mv: 5965 }], field: BLIGHT_RAIN_FIELD,
});

const INTRO_FURLED = {
  node: Node.Intro, cast: Cast.Intro, resetForte1: true, type: Type.Basic,
  bullets: [
    { hitFrame: 61, mv: 11089, energy: 300, offtune: 5578 },
    { hitFrame: 67, commitFrame: 61, mv: 11089, energy: 300, offtune: 5578 },
    { hitFrame: 85, mv: 3697, energy: 100, offtune: 1860 },
    { hitFrame: 91, commitFrame: 85, mv: 3697, energy: 100, offtune: 1860 },
    { hitFrame: 97, commitFrame: 85, mv: 3697, energy: 100, offtune: 1860 },
    { hitFrame: 103, commitFrame: 85, mv: 3697, energy: 100, offtune: 1860 },
  ], castConcerto: 1000,
};
const IntroFlashRift = suomingAction("Intro - Furled Canopy: Flash Rift", {
  input: Input.Intro, lacks: DEEP_MIND, endPosition: Position.Grounded, animFrames: 103, blocks: { swap: 90 },
    motionStop: [0, 90], animPriority: { 88: 2 }, castPriority: 11,
  ...INTRO_FURLED,
  updateBuffs: () => {
    applyCurrent(DEEP_MIND, 1);
    revokeCurrent(AWAKENED_MIND);
    resetCooldown(RiftCleaver);
  },
});
const IntroSealedDelusion = suomingAction("Intro - Furled Canopy: Sealed Delusion (Unison)", {
  input: Input.Intro, inputPriority: 1, holds: UNISON_INTRO, lacks: DEEP_MIND, endPosition: Position.Grounded,
    animFrames: 103, blocks: { swap: 90 }, motionStop: [0, 90], animPriority: { 88: 2 }, castPriority: 11,
  ...INTRO_FURLED,
  updateBuffs: () => {
    respondToUnison();
    applyCurrent(DEEP_MIND, 1);
    revokeCurrent(AWAKENED_MIND);
    resetCooldown(RiftCleaver);
  },
});

const INTRO_UNFURLED = {
  endPosition: Position.Grounded, animFrames: 83, motionStop: [0, 68], animPriority: { 66: 2 }, castPriority: 11,
    blocks: { swap: 68 }, node: Node.Intro, cast: Cast.Intro, type: Type.Basic, bullets: [
    { hitFrame: 11, mv: 13143, energy: 250, offtune: 4407 },
    { hitFrame: 26, mv: 6572, energy: 125, offtune: 2204 },
    { hitFrame: 29, commitFrame: 26, mv: 6572, energy: 125, offtune: 2204 },
    { hitFrame: 36, mv: 13143, energy: 250, offtune: 4407 },
    { hitFrame: 59, mv: 13143, energy: 250, offtune: 4407 },
  ], castConcerto: 1000, castForte1: 200,
};
const IntroThunderRending = suomingAction("Intro - Unfurled Canopy: Thunder Rending", { input: Input.Intro,
  holds: DEEP_MIND, ...INTRO_UNFURLED });
const IntroWhirlingThunder = suomingAction("Intro - Unfurled Canopy: Whirling Thunder (Unison)", { input: Input.Intro,
  inputPriority: 1, holds: [DEEP_MIND, UNISON_INTRO], ...INTRO_UNFURLED, updateBuffs: respondToUnison });

const INTROS = new Set<Action>([IntroFlashRift, IntroThunderRending, IntroSealedDelusion, IntroWhirlingThunder]);

const SealedDelusion = suomingAction("Forte Skill - Furled Canopy: Sealed Delusion", { input: Input.Skill,
  inputPriority: 1, minForte1: 800, holds: AWAKENED_MIND,
  animFrames: 107, animPriority: { 104: 2 }, castPriority: 5,
  node: Node.Forte, cast: Cast.Skill, type: Type.Basic, bullets: [
    { hitFrame: 61, mv: 6278, energy: 217, concerto: 181, offtune: 3609 },
    { hitFrame: 67, mv: 6278, energy: 217, concerto: 181, offtune: 3609 },
    { hitFrame: 89, mv: 3139, energy: 109, concerto: 91, offtune: 1805 },
    { hitFrame: 95, mv: 3139, energy: 109, concerto: 91, offtune: 1805 },
    { hitFrame: 101, mv: 3139, energy: 109, concerto: 91, offtune: 1805 },
    { hitFrame: 107, mv: 3139, energy: 109, concerto: 91, offtune: 1805 },
  ],
  castForte1: -800,
  updateBuffs: () => {
    applyCurrent(DEEP_MIND, 1);
    revokeCurrent(AWAKENED_MIND);
    resetCooldown(RiftCleaver);
  },
});
const UnforsakenMind = suomingAction("Skill - Unfurled Canopy: Unforsaken Mind", { input: Input.Skill, inputPriority: 1,
  minForte1: 800, holds: DEEP_MIND, lacks: ENGRAVED_HEART_READY, animFrames: 68, castPriority: 5,
  bullets: [{ hitFrame: 59, mv: 15267, offtune: 8776 }], node: Node.Forte, cast: Cast.Skill, type: Type.Basic,
  afterAction: () => {
    applyCurrent(ENGRAVED_HEART_READY, 1);
  },
});
const EngravedHeart = suomingAction("Forte Basic - Umbral Canopy: Engraved Heart", { input: Input.SkillHold,
  inputPriority: 2, holds: ENGRAVED_HEART_READY,
  animFrames: 308, blocks: { swap: 256 }, timestop: [107, 240], motionStop: [107, 240], animPriority: { 108: 12,
    263: 2 },
    castPriority: 12,
  node: Node.Forte, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 11, mv: 15514, energy: 205, offtune: 2602 },
    { hitFrame: 19, mv: 7757, energy: 103, offtune: 1301 },
    { hitFrame: 25, commitFrame: 19, mv: 7757, energy: 103, offtune: 1301 },
    { hitFrame: 29, mv: 15514, energy: 205, offtune: 2602 },
    { hitFrame: 90, mv: 15514, energy: 205, offtune: 2602 },
    { hitFrame: 98, mv: 7757, energy: 103, offtune: 1301 },
    { hitFrame: 104, commitFrame: 98, mv: 7757, energy: 103, offtune: 1301 },
    { hitFrame: 108, mv: 3879, energy: 52, offtune: 651 },
    { hitFrame: 116, commitFrame: 108, mv: 3879, energy: 52, offtune: 651 },
    { hitFrame: 124, commitFrame: 108, mv: 3879, energy: 52, offtune: 651 },
    { hitFrame: 131, commitFrame: 108, mv: 3879, energy: 52, offtune: 651 },
    { hitFrame: 140, mv: 1940 },
    { hitFrame: 146, commitFrame: 140, mv: 1940 },
    { hitFrame: 152, commitFrame: 140, mv: 1940 },
    { hitFrame: 158, commitFrame: 140, mv: 1940 },
    { hitFrame: 164, commitFrame: 140, mv: 1940 },
    { hitFrame: 172, mv: 1940 },
    { hitFrame: 178, commitFrame: 172, mv: 1940 },
    { hitFrame: 184, commitFrame: 172, mv: 1940 },
    { hitFrame: 190, commitFrame: 172, mv: 1940 },
    { hitFrame: 196, commitFrame: 172, mv: 1940 },
    { hitFrame: 204, mv: 2424 },
    { hitFrame: 209, commitFrame: 204, mv: 2424 },
    { hitFrame: 214, mv: 2424 },
    { hitFrame: 219, commitFrame: 214, mv: 2424 },
    { hitFrame: 224, mv: 2424 },
    { hitFrame: 229, commitFrame: 224, mv: 2424 },
    { hitFrame: 234, mv: 2424 },
    { hitFrame: 239, commitFrame: 234, mv: 2424 },
    { hitFrame: 250, mv: 62055, energy: 818, concerto: 4000, offtune: 10405 },
  ], resetForte1: true,
  updateBuffs: () => {
    revokeCurrent(DEEP_MIND);
    revokeCurrent(ENGRAVED_HEART_READY);
  },
  afterAction: () => applyCurrent(AWAKENED_MIND, 1),
});

const Outro = suomingAction("Outro - Canopy Rumble", {
  animFrames: 0,
  cast: Cast.Outro, input: Input.SwapOut, minConcerto: 10000, castConcerto: -10000,
  updateBuffs: () => {
    queueQTE(CANOPY_RUMBLE);
    queueQTE(CANOPY_RUMBLE_SKILL);
    if (isHeld(UNISON)) {
      applyCurrent(ALIGNED_SEALS, 1); revokeCurrent(SEAL_MASTER);
      applyTeam(BLIGHT_RAIN, BLIGHT_RAIN.maxStacks);
    }
    if (isHeld(ALIGNED_SEALS)) queueQTE(ALIGNED_SEALS_HANDOFF);
  },
});
const OutroUnison = unisonOutro(Outro);

const RAIN_SOAKED_COVENANT = new Buff({
  name: "Suoming: Rain-Soaked Covenant",
  duration: 60 * 15,
  lostOnSwap: true,
  stats: [[Stat.DmgBonus, 50, Attribute.Electro]],
});
const RAIN_SOAKED_INHERENT = new Inherent({
  name: "Inherent: Rain-Soaked Covenant",
  grants: [{ on: () => runningAnyOf(INTROS), buff: RAIN_SOAKED_COVENANT }],
  updateBuffs: () => {
    if (runningAction(IntroSealedDelusion) || runningAction(IntroWhirlingThunder)) addGain({ concerto: 1000 });
  },
});
const SEAL_MASTER = new Buff({
  name: "Suoming: Seal Master",
  duration: 60 * 12,
  updateBuffs: () => {
    if (isHeld(UNISON) && casting(Cast.Liberation)) revokeCurrent(SEAL_MASTER);
    else if (runningAnyOf(SEAL_MASTER_STAGES)) addGain({ concerto: 500 });
    if (runningAction(UBA4)) chainAs(UBA1);
  },
  applyStats: () => {
    addStat(Stat.CritDmg, 100);
    if (!runningAnyOf(SEAL_MASTER_STAGES)) return;
    addStat(Stat.MulMv, 100);
    addStat(Stat.OfftuneMult, 40);
  },
  lostOnSwap: true,
});

const ALIGNED_SEALS = new Buff({ name: "Suoming: Aligned Seals", duration: 60 * 30 });
const SUNKEN_SEAL = new Inherent({ name: "Inherent: Sunken Seal, Forged Lock" });

const CANOPY_RUMBLE = new Buff({
  name: "Suoming: Outro",
  duration: 60 * 8,
  lostOnSwap: true,
  stats: [[Stat.Amp, 20, Attribute.Electro]],
});
const CANOPY_RUMBLE_SKILL = new Buff({
  name: "Suoming: Outro (skill)", lostOnSwap: true, duration: 60 * 8,
  stats: [[Stat.Amp, 25, Type.Skill]], when: () => stacksOf(UNISON_BOON) > 0,
});

const ALIGNED_SEALS_HANDOFF = new Buff({
  name: "Suoming: Outro (aligned)",
  duration: 60 * 8,
  lostOnSwap: true,
  applyStats: () => addStat(Stat.DmgBonus, 30 + Math.min(40, 20 * stacksOf(UNISON_BOON)), Attribute.Electro),
});

// Six Thunder Crests over the 8s window, hence one every 4/3s
const BLIGHT_RAIN = coordinatedBuff("Suoming: Blight Rain, Miasmic Thunder", 8, () => SUOMING_RESONATOR, ThunderCrest,
  { every: 4 / 3 });

const BOON_RESPONSE = new Buff({});

const SM_S1 = new Sequence({
  name: "Suoming S1: Into the Blight Rain",
  applyStats: () => { if (runningAnyOf(INTROS)) addStat(Stat.MulMv, 60); },
});

const BREAKING_THUNDER_HANDOFF = new Buff({
  name: "Suoming S2: Outro",
  duration: 60 * 30,
  lostOnSwap: true,
  applyStats: () => addStat(Stat.CritDmg, 10 + Math.min(24, 6 * stacksOf(UNISON_BOON))),
});
const SM_S2 = new Sequence({
  name: "Suoming S2: Breaking Thunder, Slaying Evil",
  stats: [[Stat.CritDmg, 40]],
  grants: [{ on: onCast(Cast.Outro), buff: BREAKING_THUNDER_HANDOFF, to: BuffTarget.Next }],
});

const LONE_CANOPY = new Buff({
  name: "Suoming S3: Lone Canopy, Solitary Road",
  duration: 60 * 25,
  stats: [[Stat.Amp, 30, Type.Basic]],
});
const SM_S3 = new Sequence({
  name: "Suoming S3: Lone Canopy, Solitary Road",
  updateBuffs: () => {
    if (runningAction(IntroFlashRift) || runningAction(IntroThunderRending)) grantBoon(BOON_RESPONSE);
    if (casting(Cast.Liberation)) applyCurrent(LONE_CANOPY, 1);
  },
});

const SM_S4 = new Sequence({
  name: "Suoming S4: Covenant Borne Upon the Heart",
  stats: [[Stat.BonusAtk, 20]],
});

const SM_S5 = new Sequence({
  name: "Suoming S5: Seal Deep, Never Forgotten",
  applyStats: () => { if (runningAction(Liberation)) addStat(Stat.MulMv, 40); },
});

const NINE_SHADOWS = new Buff({
  name: "Suoming S6: Nine Shadows at Her Side",
  applyStats: () => addStat(Stat.UniqueAmp2, 1.5 * stacksOf(UNISON_BOON)),
});
const SM_S6 = new Sequence({
  name: "Suoming S6: Nine Shadows at Her Side",
  combatStart: () => applyTeam(NINE_SHADOWS, 1),
  applyStats: () => {
    if (runningAction(EngravedHeart)) addStat(Stat.MulMv, 50);
    if (isHeld(SEAL_MASTER)) addStat(Stat.CritDmg, 200);
  },
});

const SM_SEQUENCES = [SM_S1, SM_S2, SM_S3, SM_S4, SM_S5, SM_S6];

const SUOMING_TALENTS = new Talent({
  name: "Suoming: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.CritRate, 8]],
});

const BA12 = new ActionGroup("Basic - Furled Canopy 12", [BA1, BA2]);

const SM_ECHOES = [
  new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC),
  new EchoLoadout(SUHSIN_MAINSLOT, SWORN_VIGIL_5PC),
  new EchoLoadout(SOULFRAYER_MAINSLOT, SWORN_VIGIL_5PC),
];

const UBA1 = suomingAction("Basic - Unfurled Canopy 1", { input: Input.Basic, castPosition: Position.Grounded,
  holds: DEEP_MIND, lacks: ENGRAVED_HEART_READY, animFrames: 39, castPriority: 2, node: Node.Normal, cast: Cast.Basic,
  type: Type.Basic, bullets: [
    { hitFrame: 23, mv: 6542, energy: 158, concerto: 132, offtune: 3949, forte1: 60 },
    { hitFrame: 31, mv: 3271, energy: 79, concerto: 66, offtune: 1975, forte1: 30 },
    { hitFrame: 35, commitFrame: 31, mv: 3271, energy: 79, concerto: 66, offtune: 1975, forte1: 30 },
  ]});
const UBA2 = suomingAction("Basic - Unfurled Canopy 2", { input: Input.Basic, inputPriority: 1, after: [UBA1],
  holds: DEEP_MIND, animFrames: 68, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 12, mv: 11440, energy: 277, concerto: 231, offtune: 6905, forte1: 80 },
    { hitFrame: 37, mv: 3814, energy: 93, concerto: 77, offtune: 2302, forte1: 27 },
    { hitFrame: 43, commitFrame: 37, mv: 3814, energy: 93, concerto: 77, offtune: 2302, forte1: 27 },
    { hitFrame: 49, commitFrame: 37, mv: 3814, energy: 93, concerto: 77, offtune: 2302, forte1: 27 },
  ]});
const UBA3 = suomingAction("Basic - Unfurled Canopy 3", { input: Input.Basic, inputPriority: 1,
  after: [UBA2, RiftCleaver, UDC], holds: DEEP_MIND, animFrames: 70, castPriority: 2, node: Node.Normal,
  cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 30, mv: 5864, energy: 142, concerto: 118, offtune: 3540, forte1: 45 },
    { hitFrame: 35, commitFrame: 30, mv: 5864, energy: 142, concerto: 118, offtune: 3540, forte1: 45 },
    { hitFrame: 50, mv: 5864, energy: 142, concerto: 118, offtune: 3540, forte1: 45 },
    { hitFrame: 60, commitFrame: 50, mv: 5864, energy: 142, concerto: 118, offtune: 3540, forte1: 45 },
  ]});
const UBA4 = suomingAction("Basic - Unfurled Canopy 4", { input: Input.Basic, inputPriority: 1,
  after: [UBA3, CrimsonGleamParry], holds: DEEP_MIND, animFrames: 115, animPriority: { 0: 4, 103: 2 }, castPriority: 2,
  node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 15, mv: 10725, energy: 259, concerto: 216, offtune: 6474, forte1: 54 },
    { hitFrame: 53, mv: 10725, energy: 259, concerto: 216, offtune: 6474, forte1: 54 },
    { hitFrame: 95, mv: 4767, energy: 116, concerto: 96, offtune: 2878, forte1: 24 },
    { hitFrame: 102, mv: 4767, energy: 116, concerto: 96, offtune: 2878, forte1: 24 },
    { hitFrame: 109, mv: 4767, energy: 116, concerto: 96, offtune: 2878, forte1: 24 },
  ]});
const UHA1 = suomingAction("Heavy - Unfurled Canopy: Whirling Thunder 1", { input: Input.BasicHold, inputPriority: 1,
  after: [UBA2, UDC], holds: DEEP_MIND, lacks: ENGRAVED_HEART_READY, animFrames: 88, castPriority: 2, node: Node.Normal,
  cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 11, mv: 7332, energy: 177, concerto: 148, offtune: 4425, forte1: 45 },
    { hitFrame: 27, mv: 3666, energy: 89, concerto: 74, offtune: 2213, forte1: 23 },
    { hitFrame: 30, commitFrame: 27, mv: 3666, energy: 89, concerto: 74, offtune: 2213, forte1: 23 },
    { hitFrame: 38, mv: 7332, energy: 177, concerto: 148, offtune: 4425, forte1: 45 },
    { hitFrame: 63, mv: 7332, energy: 177, concerto: 148, offtune: 4425, forte1: 45 },
  ]});
const UHA2 = suomingAction("Heavy - Unfurled Canopy: Whirling Thunder 2", { input: Input.BasicHold, inputPriority: 1,
  after: [UHA1, IntroThunderRending, IntroWhirlingThunder], holds: DEEP_MIND, lacks: ENGRAVED_HEART_READY,
  animFrames: 85, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 33, mv: 5669, energy: 137, concerto: 115, offtune: 3422, forte1: 36 },
    { hitFrame: 38, commitFrame: 33, mv: 5669, energy: 137, concerto: 115, offtune: 3422, forte1: 36 },
    { hitFrame: 43, commitFrame: 33, mv: 5669, energy: 137, concerto: 115, offtune: 3422, forte1: 36 },
    { hitFrame: 48, commitFrame: 33, mv: 5669, energy: 137, concerto: 115, offtune: 3422, forte1: 36 },
    { hitFrame: 52, commitFrame: 33, mv: 5669, energy: 137, concerto: 115, offtune: 3422, forte1: 36 },
  ]});

const SEAL_MASTER_STAGES = new Set<Action>([UBA1, UBA2, UBA3, UBA4, UHA1, UHA2]);

export const SUOMING_RESONATOR = new Resonator({
  id: 1312,
  body: Body.FemaleS,
  release: 3.75,
  name: "Suoming",
  stats: [[Stat.BaseHp, 10300], [Stat.BaseAtk, 462.5], [Stat.BaseDef, 1112.2202]],
  talent: SUOMING_TALENTS,
  inherent1: RAIN_SOAKED_INHERENT,
  inherent2: SUNKEN_SEAL,
  element: Attribute.Electro,
  weapon: WeaponType.Sword,
  color: "#ea5d64",
  actions: [BA1, BA1.swapIn(), BA2, BA3, MA, MA.swapIn(), DC, UBA1, UBA1.swapIn(), UBA2, UBA3, UBA4, UHA1, UHA2, UDC,
    RiftCleaver, CrimsonGleamParry, Liberation, IntroFlashRift, IntroSealedDelusion, IntroThunderRending,
    IntroWhirlingThunder, SealedDelusion, UnforsakenMind, EngravedHeart, Outro, OutroUnison, tuneBreak(90, 92, [0, 91],
    [0, 70], SWORD_BREAK)],
  maxEnergy: 12500,
  maxForte1: 800,
  updateBuffs: () => {
    if (unisonResponse()) grantBoon(BOON_RESPONSE);
  },
  combatStart: () => {
    applyCurrent(BOON_REACTOR, 1);
    applyCurrent(AWAKENED_MIND, 1);
  },
});

const UBA12UHA12 = new ActionGroup("Basic - Unfurled Canopy 12 + Whirling Thunder 12", [UBA1, UBA2, UHA1, UHA2]);
const UBA12UHA1 = new ActionGroup("Basic - Unfurled Canopy 12 + Whirling Thunder 1", [UBA1, UBA2, UHA1]);
const UBA234 = new ActionGroup("Basic - Unfurled Canopy 234", [UBA2, UBA3, UBA4]);
const UBA34 = new ActionGroup("Basic - Unfurled Canopy 34", [UBA3, UBA4]);
const UBA12 = new ActionGroup("Basic - Unfurled Canopy 12", [UBA1, UBA2]);
const UBA1234 = new ActionGroup("Basic - Unfurled Canopy 1234", [UBA1, UBA2, UBA3, UBA4]);
const UBA123 = new ActionGroup("Basic - Unfurled Canopy 123", [UBA1, UBA2, UBA3]);

const SM_ROTATION = new Rotation([
 
  SWAPIN, BA12.dash(), BA12.dash(), BA1.dash(), BA1, SealedDelusion,

  IntroFlashRift.previsit(), IntroSealedDelusion.previsit(), 
  IntroThunderRending.previsit(),IntroWhirlingThunder.previsit(),
  Liberation, OutroUnison,

  IntroFlashRift, IntroSealedDelusion, IntroThunderRending, IntroWhirlingThunder,
  UHA2.dash(), UBA12,
  UnforsakenMind, EngravedHeart, HERON.insta(), SUHSIN, SOULFRAYER, Outro,
]);

const SM_ROTATION_MDPS = new Rotation([
  //IntroThunderRending.insta(), IntroWhirlingThunder.insta(),

  IntroFlashRift, IntroSealedDelusion,
  Liberation,
  RiftCleaver.dash(),
  UBA12UHA12.dash(),
  //UBA12UHA12,
  UBA12UHA1.hitDash(4), UBA1,
  UnforsakenMind, EngravedHeart, SUHSIN,
  Outro,
]);

const SM_ROTATION_MDPS_DOUBLE = new Rotation([
  IntroFlashRift.previsit(), IntroSealedDelusion.previsit(), 
  UBA12.insta(), SWAP,

  IntroThunderRending.previsit(), IntroWhirlingThunder.previsit(), 
  UHA2.insta(), SWAP,

  IntroThunderRending, IntroWhirlingThunder,
  Liberation,
  RiftCleaver.dash(),
  UBA12UHA12.dash(),
  UBA12UHA12,
  UnforsakenMind, EngravedHeart, BA1, 
  Outro,
]);

export const SUOMING = new Loadout({
  id: 13121,
  resonator: SUOMING_RESONATOR,
  weapons: [UNSPOKEN_RUE, EMERALD_OF_GENESIS, RED_SPRING, FEATHER_EDGE],
  echoes: new Echoes({
    sets: SM_ECHOES,
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Electro3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Liberation, Substat.Skill),
  }),
  sequences: SM_SEQUENCES,
  rotation: SM_ROTATION,
});

export const SUOMING_MDPS = new Loadout({
  id: 13122,
  resonator: SUOMING_RESONATOR,
  weapons: [UNSPOKEN_RUE, EMERALD_OF_GENESIS, RED_SPRING, LUMINGLOSS],
  echoes: new Echoes({
    sets: [new EchoLoadout(SUHSIN_MAINSLOT, SWORN_VIGIL_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Electro3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Liberation, Substat.Skill),
  }),
  sequences: SM_SEQUENCES,
  rotation: SM_ROTATION_MDPS,
});
export const SUOMING_MDPS_DOUBLE = new Loadout({
  id: 13124,
  resonator: SUOMING_RESONATOR,
  weapons: [UNSPOKEN_RUE, EMERALD_OF_GENESIS, RED_SPRING, LUMINGLOSS],
  echoes: new Echoes({
    sets: [new EchoLoadout(SUHSIN_MAINSLOT, SWORN_VIGIL_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Electro3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Liberation, Substat.Skill),
  }),
  sequences: SM_SEQUENCES,
  rotation: SM_ROTATION_MDPS_DOUBLE,
});
