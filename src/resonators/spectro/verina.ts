import { Rarity, Stat, Attribute, WeaponType, Type, Subtype, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { coordinatedBuff } from "../../engine/hooks/buffs.js";
import { casting, runningAction, queue, applyTeam, revokeTeam, applyEnemy, isHeld, applyCurrent, addGain, addStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { Action, ActionGroup, SUCCESSFUL_DODGE } from "../../engine/def/action.js";
import { SWAPIN } from "../../engine/def/markers.js";
import { ActionField } from "../../engine/def/field.js";
import { HEALS, heal } from "../../engine/def/status.js";
import { VARIATION } from "../../weapons/standard.js";
import { REJUV_5PC, FALLACY, FALLACY_MAINSLOT } from "../../echoes/jinzhou.js";
import { mainstats, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { SPACETREK_EXPLORER_MAINSLOT, STARRY_RADIANCE_5PC, SPACETREK_EXPLORER } from "../../echoes/lahairoi.js";
import { FORMRENDER_MAINSLOT, TINGED_YEARNING_5PC, FORMRENDER } from "../../echoes/mengzhou.js";
import { JINGRAN_RESONATOR } from "../fusion/jingran.js";
import { JINHSI_RESONATOR } from "./jinhsi.js";
import { SUOMING_RESONATOR } from "../electro/suoming.js";
import { HSIN_RESONATOR } from "../electro/hsin.js";

function verinaAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Spectro, scaling: Scaling.Atk, ...def });
}

const BA1 = verinaAction("Basic - Cultivation 1", { input: Input.Basic, castPosition: Position.Grounded, animFrames: 29,
  castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 14, mv: 3786, energy: 95, concerto: 304, offtune: 7600 }]});
const BA2 = verinaAction("Basic - Cultivation 2", { input: Input.Basic, inputPriority: 1, after: [BA1], animFrames: 35,
  castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 20, mv: 5116, energy: 128, concerto: 411, offtune: 10200 }]});
const BA3 = verinaAction("Basic - Cultivation 3", { input: Input.Basic, inputPriority: 1, after: [BA2],
  castPosition: Position.Grounded, animFrames: 43, castPriority: 2, node: Node.Normal, cast: Cast.Basic,
  type: Type.Basic, bullets: [
    { hitFrame: 20, mv: 2558, energy: 64, concerto: 205, offtune: 5100 },
    { hitFrame: 24, commitFrame: 20, mv: 2558, energy: 64, concerto: 205, offtune: 5100 },
  ]});
const BA4 = verinaAction("Basic - Cultivation 4", { input: Input.Basic, inputPriority: 1, after: [BA3], animFrames: 43,
  castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 10, mv: 6732, energy: 169, concerto: 541, offtune: 13600 }]});
const BA5 = verinaAction("Basic - Cultivation 5", { input: Input.Basic, inputPriority: 1, after: [BA4], animFrames: 58,
  castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 10, mv: 7162, energy: 180, concerto: 576, offtune: 14400, forte1: 1 }]});
const HA = verinaAction("Heavy - Cultivation", { castStamina: -3000, input: Input.BasicHold, maxForte1: 0,
  castPosition: Position.Grounded,
  animFrames: 54, animPriority: { 24: 1 }, castPriority: 5, node: Node.Normal, cast: Cast.Heavy, type: Type.Heavy,
  bullets: [{ hitFrame: 38, mv: 9941, energy: 250, concerto: 800, offtune: 20000 }]});
const MA1 = verinaAction("Mid-air - Cultivation 1", { castStamina: -500, input: Input.Basic,
  castPosition: Position.Midair, maxForte1: 0,
  animFrames: 21, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 15, mv: 5637, energy: 141, concerto: 453, offtune: 11340 }]});
const MHA = verinaAction("Heavy - Cultivation (Mid-air)", { castStamina: -3000, input: Input.BasicHold,
  castPosition: Position.Midair,
  endPosition: Position.Grounded, animFrames: 39, animPriority: { 29: 3 }, castPriority: 6, node: Node.Normal,
  cast: Cast.Heavy, type: Type.Heavy, bullets: [{ hitFrame: 31, mv: 6164, energy: 51, concerto: 100,
  offtune: 12400 }]});
const DC = verinaAction("Dodge Counter - Cultivation", { inputPriority: 10, input: Input.Basic,
  after: [SUCCESSFUL_DODGE], animFrames: 20,
  animPriority: { 18: 2 }, castPriority: 8, node: Node.Normal, cast: Cast.DodgeCounter, type: Type.Basic,
  bullets: [{ hitFrame: 14, mv: 12923, energy: 325, concerto: 560, offtune: 14000 }]});

const Skill = verinaAction("Skill - Botany Experiment", { input: Input.Skill, animFrames: 65, animPriority: { 64: 2 },
  castPriority: 4, cooldown: 60 * 12, node: Node.Skill, cast: Cast.Skill, type: Type.Skill, bullets: [
    { hitFrame: 24, mv: 3579, energy: 300, offtune: 5320 },
    { hitFrame: 27, commitFrame: 24, mv: 3579, energy: 300, offtune: 5320 },
    { hitFrame: 30, commitFrame: 24, mv: 3579, energy: 300, offtune: 5320 },
    { hitFrame: 45, commitFrame: 24, mv: 7158, energy: 600, offtune: 10640 },
  ], castConcerto: 3000, castForte1: 1});

const STARFLOWER_CONCERTO = { updateDebuffs: () => addGain({ concerto: 1200 }) };

const StarflowerHeavy = verinaAction("Forte Heavy - Starflower Blooms", { endPosition: Position.Midair,
  input: Input.BasicHold, castPosition: Position.Grounded, minForte1: 1, animFrames: 60, animPriority: { 30: 1 },
  castPriority: 5, node: Node.Forte, cast: Cast.Heavy, type: Type.Heavy, bullets: [
    { hitFrame: 38, mv: 6495, energy: 116, concerto: 186, offtune: 5840,
      ...STARFLOWER_CONCERTO },
    { hitFrame: 49, mv: 9742, energy: 175, concerto: 280, offtune: 8760 },
  ], castForte1: -1});
const ForteMidair1 = verinaAction("Forte Mid-air - Starflower Blooms 1",
    { castStamina: -500, input: Input.Basic, castPosition: Position.Midair, minForte1: 1, animFrames: 21,
      castPriority: 2,
      node: Node.Forte, cast: Cast.Basic, type: Type.Basic, bullets: [{ hitFrame: 15, mv: 6764, energy: 141,
      concerto: 453, offtune: 11340 }], castForte1: -1, ...STARFLOWER_CONCERTO });
const MA2 = verinaAction("Mid-air - Cultivation 2", { castStamina: -500, input: Input.Basic, inputPriority: 1,
  maxForte1: 0,
  after: [MA1, ForteMidair1], castPosition: Position.Midair, animFrames: 18, castPriority: 2, node: Node.Normal,
  cast: Cast.Basic, type: Type.Basic, bullets: [{ hitFrame: 12, mv: 5319, energy: 133, concerto: 428,
  offtune: 10700 }]});
const ForteMidair2 = verinaAction("Forte Mid-air - Starflower Blooms 2",
    { castStamina: -500, input: Input.Basic, inputPriority: 1, after: [ForteMidair1, MA1],
      castPosition: Position.Midair, minForte1: 1,
      animFrames: 18, castPriority: 2, node: Node.Forte, cast: Cast.Basic, type: Type.Basic,
      bullets: [{ hitFrame: 12, mv: 6382, energy: 133, concerto: 428, offtune: 10700 }], castForte1: -1,
      ...STARFLOWER_CONCERTO });
const MA3 = verinaAction("Mid-air - Cultivation 3", { castStamina: -500, input: Input.Basic, inputPriority: 1,
  maxForte1: 0,
  after: [MA2, ForteMidair2], castPosition: Position.Midair, animFrames: 33, castPriority: 2, node: Node.Normal,
  cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 24, mv: 2542, energy: 63, concerto: 204, offtune: 5114 },
    { hitFrame: 28, commitFrame: 24, mv: 2542, energy: 63, concerto: 204, offtune: 5114 },
    { hitFrame: 32, commitFrame: 24, mv: 2542, energy: 63, concerto: 204, offtune: 5114 },
  ]});
const ForteMidair3 = verinaAction("Forte Mid-air - Starflower Blooms 3",
    { castStamina: -500, input: Input.Basic, inputPriority: 1, after: [ForteMidair2, MA2],
      castPosition: Position.Midair, minForte1: 1,
      animFrames: 33, castPriority: 2, node: Node.Forte, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 24, mv: 3050, energy: 63, concerto: 204, offtune: 5114,
      ...STARFLOWER_CONCERTO },
    { hitFrame: 28, commitFrame: 24, mv: 3050, energy: 63, concerto: 204, offtune: 5114 },
    { hitFrame: 32, commitFrame: 24, mv: 3050, energy: 63, concerto: 204, offtune: 5114 },
  ], castForte1: -1});

const Liberation = verinaAction("Liberation - Arboreal Flourish", {
  input: Input.Liberation, animFrames: 150, blocks: { swap: 138 }, castPriority: 10, timestop: [0, 106],
    motionStop: [0, 59], cooldown: 60 * 25,
  node: Node.Liberation, cast: Cast.Liberation, type: Type.Liberation, bullets: [
    { hitFrame: 58, mv: 19881 },
    { hitFrame: 85, element: null, type: null, subtype: null, updateDebuffs: () => applyCurrent(HEALS, 1) },
  ], castEnergy: -17500,
  updateBuffs: () => applyEnemy(PHOTOSYNTHESIS_MARK, 12),
});
const PHOTOSYNTHESIS_FIELD = new ActionField("Verina: Photosynthesis Mark");
const PhotosynthesisTick = verinaAction("Liberation - Photosynthesis Mark", {
  node: Node.Liberation, type: Type.Basic, subtype: Subtype.Coordinated, field: PHOTOSYNTHESIS_FIELD,
  bullets: [{ hitFrame: 22, mv: 995, updateDebuffs: () => applyCurrent(HEALS, 1) }],
});
const S6Tick = PhotosynthesisTick.variant("Liberation - Photosynthesis Mark (S6)", { field: null,
  bullets: [{ hitFrame: 32, commitFrame: 0, mv: 995, updateDebuffs: () => applyCurrent(HEALS, 1) }],
});

const Intro = verinaAction("Intro - Verdant Growth", { input: Input.Intro, endPosition: Position.Grounded,
  qteFrames: 52, animFrames: 98, blocks: { swap: 83 }, animPriority: { 52: 4, 76: 1 }, castPriority: 11,
  motionStop: [4, 54], node: Node.Intro, cast: Cast.Intro, type: Type.Intro,
  bullets: [{ hitFrame: 62, mv: 9941, energy: 1000, offtune: 11230 }], castForte1: 1});
const Outro = verinaAction("Outro - Blossom", {
  animFrames: 0,
  cast: Cast.Outro, input: Input.SwapOut, minConcerto: 10000, castConcerto: -10000,
  updateBuffs: () => {
    applyTeam(VERINA_OUTRO, 1);
    applyTeam(BLOSSOM_HEALS, BLOSSOM_HEALS.maxStacks);
    if (isHeld(VERINA_S1)) {
      applyCurrent(HEALS, 1);
      applyTeam(S1_HEALS, S1_HEALS.maxStacks);
    }
  },
});
const BLOSSOM_HEALS = coordinatedBuff("Verina: Blossom (heals)", 5, () => VERINA_RESONATOR, heal);

const GIFT_OF_NATURE = new Buff({
  name: "Inherent: Gift of Nature",
  duration: 60 * 20,
  stats: [[Stat.BonusAtk, 20]],
  afterAction: () => { if (casting(Cast.Intro) && isHeld(VERINA_RESONATOR)) revokeTeam(GIFT_OF_NATURE); },
});
const VR_INHERENT_1 = new Inherent({
  name: "Inherent: Gift of Nature",
  updateBuffs: () => {
    if (runningAction(StarflowerHeavy) || runningAction(ForteMidair1) || runningAction(Liberation) ||
      runningAction(Outro)) applyTeam(GIFT_OF_NATURE, 1);
  },
});

const VR_INHERENT_2 = new Inherent({ name: "Inherent: Grace of Life" });

const VERINA_OUTRO = new Buff({
  name: "Verina: Blossom",
  duration: 60 * 30,
  stats: [[Stat.Amp, 15]],
});

const PHOTOSYNTHESIS_MARK = coordinatedBuff("Verina: Photosynthesis Mark", 12, () => VERINA_RESONATOR,
  PhotosynthesisTick);

const VERINA_S2 = new Sequence({
  name: "Verina S2: Sprouting Reflections",
  updateBuffs: () => {
    if (runningAction(Skill)) addGain({ forte1: 1, concerto: 1000 });
  },
});

const VERINA_S4 = new Sequence({
  name: "Verina S4: Blossoming Embrace",
  updateBuffs: () => {
    if (runningAction(StarflowerHeavy) || runningAction(ForteMidair1) || runningAction(Liberation) ||
      runningAction(Outro)) applyTeam(S4_TEAM, 1);
  },
});
const S4_TEAM = new Buff({
  name: "Verina S4: Blossoming Embrace", duration: 60 * 24, stats: [[Stat.DmgBonus, 15, Attribute.Spectro]],
});

const VERINA_S6 = new Sequence({
  name: "Verina S6: Joyous Harvest",
  updateBuffs: () => {
    if (runningAction(StarflowerHeavy) || runningAction(ForteMidair1) || runningAction(ForteMidair2) ||
      runningAction(ForteMidair3)) queue(S6Tick);
  },
  applyStats: () => {
    if (runningAction(StarflowerHeavy) || runningAction(ForteMidair1) || runningAction(ForteMidair2) ||
      runningAction(ForteMidair3)) addStat(Stat.DmgBonus, 20);
  },
});

const VERINA_S1 = new Sequence({ name: "Verina S1: Moment of Emergence" });
const S1_HEALS = coordinatedBuff("Verina S1: Moment of Emergence (heals)", 25, () => VERINA_RESONATOR, heal,
  { every: 5 });

const VERINA_S3 = new Sequence({ name: "Verina S3: The Choice to Flourish" });
const VERINA_S5 = new Sequence({ name: "Verina S5: Miraculous Blooms" });

const VERINA_TALENTS = new Talent({
  name: "Verina: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.HealingBonus, 12]],
});

const VERINA_RESONATOR = new Resonator({
  id: 1503,
  body: Body.FemaleS,
  release: 1.0,
  name: "Verina",
  stats: [[Stat.BaseHp, 14237.5], [Stat.BaseAtk, 337.5], [Stat.BaseDef, 1099.998]],
  talent: VERINA_TALENTS,
  inherent1: VR_INHERENT_1,
  inherent2: VR_INHERENT_2,
  element: Attribute.Spectro,
  weapon: WeaponType.Rectifier,
  color: "#cfee7a",
  actions: [BA1, BA2, BA3, BA3.swapIn(), BA4, BA5, HA, MA1, MA1.swapIn(), MA2, MA3, MHA, DC, Skill, StarflowerHeavy,
    ForteMidair1, ForteMidair2, ForteMidair3, Liberation, Intro, Outro],
  maxEnergy: 17500,
  maxForte1: 4,

  tier: Rarity.FreeS0,

  updateBuffs: () => {
    if (runningAction(StarflowerHeavy) || runningAction(ForteMidair1) || runningAction(ForteMidair2) ||
      runningAction(ForteMidair3) || runningAction(Outro)) applyCurrent(HEALS, 1);
  },

});

const BA345 = new ActionGroup("Basic - Cultivation 345", [BA3, BA4, BA5]);

const VR_LOOP = new Rotation([
  SWAPIN, BA345, Liberation,
  Skill.jump(), ForteMidair1, ForteMidair2,
  FALLACY, SPACETREK_EXPLORER, FORMRENDER, Outro,

  Intro, Liberation,
  Skill.jump(), ForteMidair1, ForteMidair2,
  FALLACY, SPACETREK_EXPLORER, FORMRENDER, Outro,
]);

export const VERINA = new Loadout({
  id: 15031,
  resonator: VERINA_RESONATOR,
  weapons: [VARIATION],
  echoes: new Echoes({
    sets: [
    new EchoLoadout(FALLACY_MAINSLOT, REJUV_5PC),
    new EchoLoadout(SPACETREK_EXPLORER_MAINSLOT, STARRY_RADIANCE_5PC).requires(JINGRAN_RESONATOR),
    new EchoLoadout(FORMRENDER_MAINSLOT, TINGED_YEARNING_5PC).requires(JINHSI_RESONATOR, SUOMING_RESONATOR,
      HSIN_RESONATOR),
    //new EchoLoadout(BELL_BORNE_GEOCHELONE_MAINSLOT, MOONLIT_CLOUDS_5PC),
    //new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC),
    ],
    mainstats: [mainstats(Mainstat.ATK4, Mainstat.ER3, Mainstat.ER3, Mainstat.ATK1, Mainstat.ATK1)],
    substats: substats(Substat.Er, Substat.CritRate, Substat.CritDmg, Substat.Liberation, Substat.AtkPct,
      Substat.Basic),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.Er, Substat.Liberation, Substat.AtkPct,
      Substat.Basic, Substat.Heavy),
  }),
    rotation: VR_LOOP,
  sequences: [VERINA_S1, VERINA_S2, VERINA_S3, VERINA_S4, VERINA_S5, VERINA_S6],
});
