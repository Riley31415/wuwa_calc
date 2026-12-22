import { Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, BuffTarget, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence, matrix } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { currentCast, onAction, runningAction, applyCurrent, revokeCurrent, isHeld, stacksOf, lostOnSwap, forte1, addGain, addStatAs, addStat, frozenStacks } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { SWAP, ActionGroup, Action, SUCCESSFUL_DODGE, DEFAULT_DASH } from "../../engine/def/action.js";
import { RED_SPRING } from "../../weapons/sword.js";
import { EMERALD_OF_GENESIS } from "../../weapons/standard.js";
import { LUMINGLOSS } from "../../weapons/battlepass.js";
import { NM_CROWNLESS_MAINSLOT, HAVOC_ECLIPSE_5PC, NM_CROWNLESS } from "../../echoes/jinzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { tuneBreak, SWORD_BREAK } from "../../engine/def/tunebreak.js";

function camellyaAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Havoc, scaling: Scaling.Atk, ...def });
}

const BLOSSOM_MODE: Buff = new Buff({
  name: "Camellya: Blossom Mode",
  afterAction: () => {
    if (runningAction(FloralRavage) || runningAction(ViningRonde)) revokeCurrent(BLOSSOM_MODE);
  },
});
const TWINING = new Buff({ name: "Camellya: Twining" });
const PERENNIAL_WINDOW = new Buff({ name: "Camellya S6: Perennial Window", duration: 60 * 15 });

const MA = camellyaAction("Mid-air - Plunging Attack", { castStamina: -3000, input: Input.Basic,
  castPosition: Position.Midair,
  lacks: BLOSSOM_MODE, endPosition: Position.Grounded, animFrames: 63, animPriority: { 47: 5, 62: 2 }, castPriority: 6,
  node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 29, mv: 6561, energy: 83, concerto: 165, offtune: 2640 },
    { hitFrame: 38, mv: 6561, energy: 83, concerto: 165, offtune: 2640 },
  ], castForte1: -1096 });
// no DODGE_GRANTS or DODGE_LACKS: in the game this dodge is outside the dodge lockout
const BlossomDash = new Action("Dash - Blossom Mode", { castStamina: -2000, input: Input.Dash, holds: BLOSSOM_MODE,
  cast: Cast.Dash,
  animFrames: 21, animPriority: { 0: 6, 20: 5 }, castPriority: 6, blocks: { swap: 12 } });
BlossomDash.formOf = DEFAULT_DASH;
const DC = camellyaAction("Dodge Counter - Burgeoning", { inputPriority: 10, input: Input.Basic,
  after: [SUCCESSFUL_DODGE], animFrames: 62,
  castPriority: 2, node: Node.Normal, cast: Cast.DodgeCounter, type: Type.Basic, bullets: [
    { hitFrame: 6, mv: 9940, energy: 75, concerto: 150, offtune: 2400, forte1: -830 },
    { hitFrame: 33, mv: 9940, energy: 75, concerto: 150, offtune: 2400, forte1: -830 },
    { hitFrame: 45, mv: 9940, energy: 75, concerto: 150, offtune: 2400, forte1: -830 },
  ] });
const HA = camellyaAction("Heavy - Pruning", { castStamina: -2500, input: Input.BasicHold, animFrames: 87,
  castPriority: 2,
  node: Node.Normal, cast: Cast.Heavy, type: Type.Basic, bullets: [
    { hitFrame: 32, mv: 8814, energy: 111, concerto: 222, offtune: 3547, forte1: -736 },
    { hitFrame: 43, mv: 8814, energy: 111, concerto: 222, offtune: 3547, forte1: -736 },
    { hitFrame: 72, mv: 8814, energy: 111, concerto: 222, offtune: 3547, forte1: -736 },
  ], });

const CrimsonBlossom = camellyaAction("Skill - Crimson Blossom", {
  input: Input.Skill, animFrames: 85, animPriority: { 84: 2 }, castPriority: 4, cooldown: 60 * 4,
  node: Node.Skill, cast: Cast.Skill, type: Type.Basic, bullets: [
    { hitFrame: 10, mv: 11362, energy: 159, offtune: 5080, forte1: -1055 },
    { hitFrame: 35, mv: 11362, energy: 159, offtune: 5080, forte1: -1055 },
  ], castConcerto: 700,
  updateBuffs: () => applyCurrent(BLOSSOM_MODE, 1),
});

const VW1 = camellyaAction("Basic - Vining Waltz 1", { input: Input.Basic, inputPriority: 2, holds: BLOSSOM_MODE,
  animFrames: 37, castPriority: 2, node: Node.Skill, cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 20, mv: 9633, energy: 143, concerto: 285, offtune: 4560, forte1: -947 }], });
const VW2 = camellyaAction("Basic - Vining Waltz 2", { input: Input.Basic, inputPriority: 3, after: [VW1],
  holds: BLOSSOM_MODE, animFrames: 36, castPriority: 2, node: Node.Skill, cast: Cast.Basic, type: Type.Basic,
    bullets: [
    { hitFrame: 19, mv: 4563, energy: 68, concerto: 135, offtune: 2160, forte1: -449 },
    { hitFrame: 30, mv: 4563, energy: 68, concerto: 135, offtune: 2160, forte1: -449 },
  ], });
const VW3 = camellyaAction("Basic - Vining Waltz 3", { input: Input.Basic, inputPriority: 3, after: [VW2],
  holds: BLOSSOM_MODE, animFrames: 71, castPriority: 2, node: Node.Skill, cast: Cast.Basic, type: Type.Basic,
    bullets: [
    { hitFrame: 28, mv: 2195, energy: 24, concerto: 48, offtune: 768, forte1: -160 },
    { hitFrame: 34, mv: 2195, energy: 24, concerto: 48, offtune: 768, forte1: -160 },
    { hitFrame: 40, mv: 2195, energy: 24, concerto: 48, offtune: 768, forte1: -160 },
    { hitFrame: 46, mv: 2195, energy: 24, concerto: 48, offtune: 768, forte1: -160 },
    { hitFrame: 52, mv: 2195, energy: 24, concerto: 48, offtune: 768, forte1: -160 },
    { hitFrame: 58, mv: 2195, energy: 24, concerto: 48, offtune: 768, forte1: -160 },
  ], });
const BlazingWaltz = camellyaAction("Basic - Blazing Waltz", { input: Input.BasicHold, inputPriority: 2, after: [VW3],
  holds: BLOSSOM_MODE, animFrames: 117, animPriority: { 0: 1 }, castPriority: 2, node: Node.Skill, cast: Cast.Basic,
  type: Type.Basic, bullets: [
    { hitFrame: 0, mv: 2195, energy: 24, concerto: 48, offtune: 768, forte1: -160 },
    { hitFrame: 6, mv: 2195, energy: 24, concerto: 48, offtune: 768, forte1: -160 },
    { hitFrame: 12, mv: 2195, energy: 24, concerto: 48, offtune: 768, forte1: -160 },
    { hitFrame: 18, mv: 2195, energy: 24, concerto: 48, offtune: 768, forte1: -160 },
    { hitFrame: 24, mv: 2195, energy: 24, concerto: 48, offtune: 768, forte1: -160 },
    { hitFrame: 30, mv: 2195, energy: 24, concerto: 48, offtune: 768, forte1: -160 },
    { hitFrame: 36, mv: 2195, energy: 24, concerto: 48, offtune: 768, forte1: -160 },
    { hitFrame: 42, mv: 2195, energy: 24, concerto: 48, offtune: 768, forte1: -160 },
    { hitFrame: 48, mv: 2195, energy: 24, concerto: 48, offtune: 768, forte1: -160 },
    { hitFrame: 54, mv: 2195, energy: 24, concerto: 48, offtune: 768, forte1: -160 },
    { hitFrame: 60, mv: 2195, energy: 24, concerto: 48, offtune: 768, forte1: -160 },
    { hitFrame: 66, mv: 2195, energy: 24, concerto: 48, offtune: 768, forte1: -160 },
    { hitFrame: 72, mv: 2195, energy: 24, concerto: 48, offtune: 768, forte1: -160 },
    { hitFrame: 78, mv: 2195, energy: 24, concerto: 48, offtune: 768, forte1: -160 },
    { hitFrame: 84, mv: 2195, energy: 24, concerto: 48, offtune: 768, forte1: -160 },
    { hitFrame: 90, mv: 2195, energy: 24, concerto: 48, offtune: 768, forte1: -160 },
    { hitFrame: 96, mv: 2195, energy: 24, concerto: 48, offtune: 768, forte1: -160 },
    { hitFrame: 102, mv: 2195, energy: 24, concerto: 48, offtune: 768, forte1: -160 },
    { hitFrame: 108, mv: 2195, energy: 24, concerto: 48, offtune: 768, forte1: -160 },
  ], });
const VW4 = camellyaAction("Basic - Vining Waltz 4", { input: Input.Basic, inputPriority: 3, after: [VW3, BlazingWaltz],
  holds: BLOSSOM_MODE, animFrames: 82, castPriority: 2, node: Node.Skill, cast: Cast.Basic, type: Type.Basic,
    bullets: [
    { hitFrame: 25, mv: 6759, energy: 100, concerto: 200, offtune: 3200, forte1: -664 },
    { hitFrame: 30, mv: 6759, energy: 100, concerto: 200, offtune: 3200, forte1: -664 },
    { hitFrame: 63, commitFrame: 30, mv: 6759, energy: 100, concerto: 200, offtune: 3200, forte1: -664 },
  ], });

const ViningRonde = camellyaAction("Basic - Vining Ronde", { castStamina: -500, input: Input.Jump, holds: BLOSSOM_MODE,
  animFrames: 68,
  animPriority: { 2: 5, 67: 2 }, castPriority: 7, node: Node.Skill, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 14, mv: 5295, energy: 79, concerto: 157, offtune: 2507, forte1: -521 },
    { hitFrame: 22, mv: 5295, energy: 79, concerto: 157, offtune: 2507, forte1: -521 },
    { hitFrame: 54, mv: 5295, energy: 79, concerto: 157, offtune: 2507, forte1: -521 },
  ], });
const Atonement = camellyaAction("Dodge Counter - Atonement", { input: Input.Basic, inputPriority: 11,
  after: [SUCCESSFUL_DODGE], holds: BLOSSOM_MODE, animFrames: 39, animPriority: { 40: 1 }, castPriority: 2,
  node: Node.Skill, cast: Cast.DodgeCounter, type: Type.Basic, bullets: [
    { hitFrame: 19, mv: 11333, energy: 68, concerto: 135, offtune: 2160 },
    { hitFrame: 31, mv: 11333, energy: 68, concerto: 135, offtune: 2160 },
  ], castForte1: -1894 });

const FloralRavage = camellyaAction("Skill - Floral Ravage", { input: Input.Skill, inputPriority: 1,
  holds: BLOSSOM_MODE, cooldown: 60 * 4, animFrames: 96, animPriority: { 95: 2 }, castPriority: 4, node: Node.Skill,
  cast: Cast.Skill, type: Type.Basic, bullets: [
    { hitFrame: 14, mv: 5261, energy: 74, offtune: 2352, forte1: -489 },
    { hitFrame: 24, mv: 5261, energy: 74, offtune: 2352, forte1: -489 },
    { hitFrame: 32, mv: 5261, energy: 74, offtune: 2352, forte1: -489 },
    { hitFrame: 63, mv: 5261, energy: 74, offtune: 2352, forte1: -489 },
    { hitFrame: 71, mv: 5261, energy: 74, offtune: 2352, forte1: -489 },
  ], castConcerto: 700 });

const Ephemeral = camellyaAction("Forte Skill - Ephemeral", {
  animFrames: 85, animPriority: { 2: 5, 84: 2 }, castPriority: 8, cooldown: 60 * 25,
  node: Node.Forte, cast: Cast.Skill, type: Type.Basic, bullets: [{ hitFrame: 60, mv: 126245, energy: 1200,
    offtune: 60800 }], resetForte1: true, input: Input.Skill, inputPriority: 2, minConcerto: 10000, castConcerto: -7000,
  castForte1: 10000, updateBuffs: () => {
    const buds = stacksOf(CRIMSON_BUD);
    revokeCurrent(BUDDING_MODE);
    applyCurrent(BUDDING_MODE, 1 + buds);
    revokeCurrent(CRIMSON_BUD);
    applyCurrent(TWINING, 1);
    if (isHeld(CM_S6)) applyCurrent(PERENNIAL_WINDOW, 1);
  },
});

const Perennial = camellyaAction("Forte Skill - Perennial (S6)", {
  input: Input.Skill, inputPriority: 3, minConcerto: 10000, holds: PERENNIAL_WINDOW, animFrames: 85,
    animPriority: { 2: 5, 84: 2 }, castPriority: 8, cooldown: 60 * 25,
  node: Node.Forte, cast: Cast.Skill, type: Type.Basic, bullets: [{ hitFrame: 60, mv: 126245, energy: 1200,
    offtune: 60800 }], castConcerto: -5000,
  castForte1: 5000, updateBuffs: () => {
    revokeCurrent(BUDDING_MODE);
    applyCurrent(BUDDING_MODE, 11);
    revokeCurrent(CRIMSON_BUD);
    revokeCurrent(PERENNIAL_WINDOW);
  },
});

const Liberation = camellyaAction("Liberation - Fervor Efflorescent", { input: Input.Liberation, animFrames: 264,
  animPriority: { 239: 0 }, castPriority: 10, timestop: [0, 240], motionStop: [0, 240], cooldown: 60 * 25,
  node: Node.Liberation, cast: Cast.Liberation, type: Type.Liberation,
  bullets: [{ hitFrame: 176, mv: 120281, offtune: 84000 }], castEnergy: -12500 });

const Intro = camellyaAction("Intro - Everblooming", { input: Input.Intro, endPosition: Position.Grounded,
  qteFrames: 36,
  animPriority: { 77: 1 }, castPriority: 11, motionStop: [6, 34],
  animFrames: 77, blocks: { swap: 85 },
  node: Node.Intro, cast: Cast.Intro, type: Type.Intro, bullets: [{ hitFrame: 41, mv: 19881, energy: 1000,
    offtune: 9600 }], resetForte1: true, castForte1: 10000
});
const Outro = camellyaAction("Outro - Twining", { cast: Cast.Outro, type: Type.Outro,
  bullets: [{ hitFrame: 0, mv: 32924 }], input: Input.SwapOut, minConcerto: 10000, castConcerto: -10000 });
const OutroEphemeral = Outro.variant("Outro - Twining (Ephemeral)", {
  inputPriority: 1, bullets: [{ hitFrame: 0, mv: 32924 }, { hitFrame: 37, commitFrame: 0, mv: 45902 }],
    minConcerto: 10000, holds: TWINING,
  updateBuffs: () => revokeCurrent(TWINING),
});

function inSweetDream(): boolean {
  return runningAction(BA1) || runningAction(BA2) || runningAction(BA3) || runningAction(BA4) || runningAction(BA5)
    || runningAction(VW1) || runningAction(VW2) || runningAction(VW3) || runningAction(VW4) ||
      runningAction(BlazingWaltz)
    || runningAction(ViningRonde) || runningAction(Atonement) || runningAction(CrimsonBlossom) ||
      runningAction(FloralRavage);
}
const BUDDING_MODE = new Buff({
  name: "Camellya: Sweet Dream", maxStacks: 11, duration: 60 * 15,
  applyStats: () => {
    if (isHeld(CM_S3)) addStatAs(CM_S3, Stat.BonusAtk, 58);
    if (!inSweetDream()) return;
    addStat(Stat.MulMv, 45 + 5 * frozenStacks());
    if (isHeld(CM_S6)) addStatAs(CM_S6, Stat.MulMv, 150);
  },
  updateBuffs: () => lostOnSwap(),
  afterAction: () => {
    if (!runningAction(Ephemeral) && !runningAction(Perennial) && forte1() <= 0) revokeCurrent(BUDDING_MODE);
  },
  display: () => `Camellya: Sweet Dream +${frozenStacks()-1} Buds`,
});

const CRIMSON_BUD = new Buff({
  name: "Camellya: Crimson Bud", maxStacks: 10, duration: 60 * 15,
});

const SEEDBED = new Inherent({
  name: "Inherent: Seedbed",
  stats: [[Stat.DmgBonus, 15, Attribute.Havoc]],
});

const EPIPHYTE = new Inherent({
  name: "Inherent: Epiphyte",
  stats: [[Stat.DmgBonus, 15, Type.Basic]],
});

const CONSUME_CRIMSON_PISTIL = new Buff({
  name: "Camellya: Consume Crimson Pistil", maxStacks: 11,
  applyStats: () => {
    addStat(Stat.HitEnergyMult, isHeld(BUDDING_MODE) ? -100 : 150);
  },
  afterAction: () => revokeCurrent(CONSUME_CRIMSON_PISTIL),
});

const CAMELLYA_TALENTS = new Talent({
  name: "Camellya: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.CritDmg, 16]],
});

const SOMEWHERE_NO_ONE_TRAVELLED = new Buff({
  name: "Camellya S1: Somewhere No One Travelled",
  duration: 60 * 18,
  stats: [[Stat.CritDmg, 28]],
});
const CM_S1 = new Sequence({
  name: "Camellya S1: Somewhere No One Travelled",
  grants: [{ on: onAction(Intro), buff: SOMEWHERE_NO_ONE_TRAVELLED }],
});

const CM_S2 = new Sequence({
  name: "Camellya S2: Calling Upon the Silent Rose",
  applyStats: () => { if (runningAction(Ephemeral) || runningAction(Perennial)) addStat(Stat.MulMv, 120); },
});

const CM_S3 = new Sequence({
  name: "Camellya S3: A Bud Adorned by Thorns",
  applyStats: () => { if (runningAction(Liberation)) addStat(Stat.MulMv, 50); },
});

const ROOTS_SET_DEEP = new Buff({
  name: "Camellya S4: Roots Set Deep In Eternity",
  duration: 60 * 30,
  stats: [[Stat.DmgBonus, 25, Type.Basic]],
});
const CM_S4 = new Sequence({
  name: "Camellya S4: Roots Set Deep In Eternity",
  grants: [{ on: onAction(Intro), buff: ROOTS_SET_DEEP, to: BuffTarget.Team }],
});

const CM_S5 = new Sequence({
  name: "Camellya S5: Infinity Held in Your Palm",
  applyStats: () => {
    if (runningAction(Intro)) addStat(Stat.MulMv, 303);
    if (runningAction(Outro) || runningAction(OutroEphemeral)) addStat(Stat.MulMv, 68);
  },
});

const CM_S6 = new Sequence({ name: "Camellya S6: Bloom For You Thousand Times Over" });

const CM_SEQUENCES = [CM_S1, CM_S2, CM_S3, CM_S4, CM_S5, CM_S6];

const VW1234 = new ActionGroup("Basic - Vining Waltz 123H4", [VW1, VW2, VW3, BlazingWaltz, VW4]);

const CM_ROTATION_16s = new Rotation([
  Intro, CrimsonBlossom, NM_CROWNLESS.dash(), VW1234,
  Liberation, VW1, Ephemeral, VW1234.dash(),
  VW1, FloralRavage.insta(), OutroEphemeral,
]);
const CM_ROTATION_16s_S6 = new Rotation([
  Intro, CrimsonBlossom, NM_CROWNLESS, VW1234,
  Liberation, VW1, Ephemeral, VW1234.dash(),
  VW1, FloralRavage, Perennial.insta(), SWAP,
]);

const BA1 = camellyaAction("Basic - Burgeoning 1", { input: Input.Basic, castPosition: Position.Grounded,
  lacks: BLOSSOM_MODE, animFrames: 19, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 9, mv: 6253, energy: 93, concerto: 185, offtune: 2960, forte1: -615 }], });
const BA2 = camellyaAction("Basic - Burgeoning 2", { input: Input.Basic, inputPriority: 1, after: [BA1], animFrames: 33,
  castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 8, mv: 4648, energy: 69, concerto: 138, offtune: 2200, forte1: -457 },
    { hitFrame: 21, mv: 4648, energy: 69, concerto: 138, offtune: 2200, forte1: -457 },
  ], });
const BA3 = camellyaAction("Basic - Burgeoning 3", { input: Input.Basic, inputPriority: 1, after: [BA2], animFrames: 62,
  castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 6, mv: 5070, energy: 75, concerto: 150, offtune: 2400, forte1: -498 },
    { hitFrame: 33, mv: 5070, energy: 75, concerto: 150, offtune: 2400, forte1: -498 },
    { hitFrame: 45, mv: 5070, energy: 75, concerto: 150, offtune: 2400, forte1: -498 },
  ], });
const BA4 = camellyaAction("Basic - Burgeoning 4 (Hold)", { input: Input.BasicHold, inputPriority: 1, after: [BA3, HA],
  animFrames: 148, animPriority: { 51: 1 }, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [
    { hitFrame: 14, mv: 2470, energy: 27, concerto: 54, offtune: 864, forte1: -180 },
    { hitFrame: 22, mv: 2470, energy: 27, concerto: 54, offtune: 864, forte1: -180 },
    { hitFrame: 30, mv: 2470, energy: 27, concerto: 54, offtune: 864, forte1: -180 },
    { hitFrame: 38, mv: 2470, energy: 27, concerto: 54, offtune: 864, forte1: -180 },
    { hitFrame: 46, mv: 2470, energy: 27, concerto: 54, offtune: 864, forte1: -180 },
    { hitFrame: 54, mv: 2470, energy: 27, concerto: 54, offtune: 864, forte1: -180 },
    { hitFrame: 61, mv: 2470, energy: 27, concerto: 54, offtune: 864, forte1: -180 },
    { hitFrame: 69, mv: 2470, energy: 27, concerto: 54, offtune: 864, forte1: -180 },
    { hitFrame: 76, mv: 2470, energy: 27, concerto: 54, offtune: 864, forte1: -180 },
    { hitFrame: 82, mv: 2470, energy: 27, concerto: 54, offtune: 864, forte1: -180 },
    { hitFrame: 88, mv: 2470, energy: 27, concerto: 54, offtune: 864, forte1: -180 },
    { hitFrame: 95, mv: 2470, energy: 27, concerto: 54, offtune: 864, forte1: -180 },
    { hitFrame: 101, mv: 2470, energy: 27, concerto: 54, offtune: 864, forte1: -180 },
    { hitFrame: 107, mv: 2470, energy: 27, concerto: 54, offtune: 864, forte1: -180 },
    { hitFrame: 113, mv: 2470, energy: 27, concerto: 54, offtune: 864, forte1: -180 },
    { hitFrame: 119, mv: 2470, energy: 27, concerto: 54, offtune: 864, forte1: -180 },
    { hitFrame: 126, mv: 2470, energy: 27, concerto: 54, offtune: 864, forte1: -180 },
    { hitFrame: 132, mv: 2470, energy: 27, concerto: 54, offtune: 864, forte1: -180 },
    { hitFrame: 138, mv: 2470, energy: 27, concerto: 54, offtune: 864, forte1: -180 },
    { hitFrame: 144, mv: 2470, energy: 27, concerto: 54, offtune: 864, forte1: -180 },
  ], });
const BA5 = camellyaAction("Basic - Burgeoning 5", { input: Input.Basic, inputPriority: 1, after: [BA4], animFrames: 94,
  castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 3, mv: 4817, energy: 72, concerto: 143, offtune: 2280, forte1: -474 },
    { hitFrame: 42, mv: 4817, energy: 72, concerto: 143, offtune: 2280, forte1: -474 },
    { hitFrame: 50, mv: 4817, energy: 72, concerto: 143, offtune: 2280, forte1: -474 },
    { hitFrame: 83, commitFrame: 50, mv: 4817, energy: 72, concerto: 143, offtune: 2280, forte1: -474 },
  ], });

const CAMELLYA_RESONATOR = new Resonator({
  id: 1603,
  body: Body.FemaleM,
  release: 1.4,
  name: "Camellya",
  matrix: matrix("Camellya", 25),
  talent: CAMELLYA_TALENTS,
  inherent1: SEEDBED,
  inherent2: EPIPHYTE,
  element: Attribute.Havoc,
  weapon: WeaponType.Sword,
  color: "#891c2b",
  actions: [BA1, BA1.swapIn(), BA2, BA3, BA4, BA5, MA, MA.swapIn(), DC, HA, CrimsonBlossom, VW1, VW1.swapIn(), VW2, VW3,
    BlazingWaltz, VW4, ViningRonde, Atonement, FloralRavage, Ephemeral, Perennial, Liberation, Intro, Outro,
    OutroEphemeral, BlossomDash, tuneBreak(89, 91, [0, 91], [0, 70], SWORD_BREAK)],
  maxEnergy: 12500,
  forteScale: [0.01, 1, 1, 1, 1],
  maxForte1: 10000,

  updateBuffs: () => {
    const spent = currentCast().castForte[0]! + currentCast().bullets.reduce((n, h) => n + h.forte1, 0);
    if (spent >= 0) return;
    const before = forte1();
    // counted down from the 100 top, so 100 -> 95 gives none: flooring the gauge itself would give one
    const buds = Math.max(0,
      Math.floor((10000 - Math.max(0, before + spent)) / 1000) - Math.floor((10000 - before) / 1000));
    if (buds > 0 && !isHeld(BUDDING_MODE)) applyCurrent(CRIMSON_BUD, buds);
    applyCurrent(CONSUME_CRIMSON_PISTIL, 1 + buds);
    if (buds > 0) addGain({ concerto: 400 * buds });
  },

  stats: [[Stat.BaseHp, 10325], [Stat.BaseAtk, 450], [Stat.BaseDef, 1161.109]],
});

// disabled: the pre-visit casts Heavy and Burgeoning 4 inside Blossom Mode
/*
const CM_ROTATION_DOUBLE = new Rotation([
  Intro.previsit(), CrimsonBlossom, NM_CROWNLESS,
  HA, BA4, FloralRavage.instant(), SWAP,

  Intro,
  Liberation, Ephemeral, CrimsonBlossom,
  VW1234, FloralRavage, NM_CROWNLESS,
  OutroEphemeral,
]);
const CM_ROTATION_DOUBLE_FAST_SUP = new Rotation([
  Intro.previsit(), CrimsonBlossom, NM_CROWNLESS,
  HA, BA4, FloralRavage.instant(), SWAP,

  Intro,
  Liberation, Ephemeral, CrimsonBlossom,
  VW1234, NM_CROWNLESS, DASH, VW1234, FloralRavage, NM_CROWNLESS,
  OutroEphemeral,
]);
const CM_ROTATION_DOUBLE_S6 = new Rotation([
  Intro.previsit(), CrimsonBlossom, NM_CROWNLESS,
  HA, BA4, FloralRavage.instant(), SWAP,
  
  Intro,
  Liberation, Ephemeral, CrimsonBlossom,
  VW1234, NM_CROWNLESS, DASH, VW1, Perennial, VW1234, FloralRavage,
  OutroEphemeral,
]);
*/

// disabled with its Double rotations
/*
// her real 43311 build: resonator + talents + both Inherent Skills, weapon, mainslot echo,
// sonata pieces, mainstat/substat
export const CAMELLYA_DOUBLE_ALWAYS = new Loadout({
  id: 16031,
  resonator: CAMELLYA_RESONATOR,
  weapons: [RED_SPRING, EMERALD_OF_GENESIS, LUMINGLOSS],
  echoes: new Echoes({
    sets: [new EchoLoadout(NM_CROWNLESS_MAINSLOT, HAVOC_ECLIPSE_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Havoc3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Liberation, Substat.Skill),
  }),
  rotation: { 0: CM_ROTATION_DOUBLE_FAST_SUP, 6: CM_ROTATION_DOUBLE_S6 },
  sequences: CM_SEQUENCES,
});
*/

// disabled with its Double rotation
/*
// her real 43311 build: resonator + talents + both Inherent Skills, weapon, mainslot echo,
// sonata pieces, mainstat/substat
export const CAMELLYA_DOUBLE_123S6 = new Loadout({
  id: 16032,
  resonator: CAMELLYA_RESONATOR,
  weapons: [RED_SPRING, EMERALD_OF_GENESIS, LUMINGLOSS],
  echoes: new Echoes({
    sets: [new EchoLoadout(NM_CROWNLESS_MAINSLOT, HAVOC_ECLIPSE_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Havoc3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Liberation, Substat.Skill),
  }),
  rotation: { 0: CM_ROTATION_DOUBLE, 6: CM_ROTATION_16s_S6 },
  sequences: CM_SEQUENCES,
});
*/

export const CAMELLYA_123_ALWAYS_OUTRO = new Loadout({
  id: 16033,
  resonator: CAMELLYA_RESONATOR,
  weapons: [RED_SPRING, EMERALD_OF_GENESIS, LUMINGLOSS],
  echoes: new Echoes({
    sets: [new EchoLoadout(NM_CROWNLESS_MAINSLOT, HAVOC_ECLIPSE_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Havoc3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Liberation, Substat.Skill),
  }),
  rotation: { 0: CM_ROTATION_16s, 6: CM_ROTATION_16s_S6 },
  sequences: CM_SEQUENCES,
});
