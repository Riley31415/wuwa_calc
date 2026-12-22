import { Rarity, Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, BuffTarget, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { isType, onAction, runningAction, queueQTE, applyCurrent, isHeld, addGain, addStat, addStamina } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { Action, ActionGroup, SUCCESSFUL_DODGE } from "../../engine/def/action.js";
import { SWAPIN } from "../../engine/def/markers.js";
import { tuneBreak, SWORD_BREAK } from "../../engine/def/tunebreak.js";
import { EMERALD_OF_GENESIS, OVERTURE } from "../../weapons/standard.js";
import { HERON_MAINSLOT, MOONLIT_CLOUDS_5PC, HERON } from "../../echoes/jinzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { FEATHER_EDGE, LUMINGLOSS } from "../../weapons/battlepass.js";

function yangyangAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Aero, scaling: Scaling.Atk, ...def });
}

const Intro = yangyangAction("Intro - Cerulean Song", {
  input: Input.Intro, endPosition: Position.Midair, qteFrames: 34, animFrames: 54, blocks: { swap: 48 },
    animPriority: { 0: 11, 54: 1 }, castPriority: 11, motionStop: [0, 36],
  node: Node.Intro, cast: Cast.Intro, type: Type.Intro, bullets: [
    { hitFrame: 38, mv: 7952, energy: 500, offtune: 3600 },
    { hitFrame: 44, commitFrame: 38, mv: 7952, energy: 500, offtune: 3600 },
  ], castForte1: 1,
});
const Outro = yangyangAction("Outro - Whispering Breeze", {
  animFrames: 0,
  cast: Cast.Outro, input: Input.SwapOut, minConcerto: 10000, castConcerto: -10000,
  updateBuffs: () => queueQTE(WHISPERING_BREEZE),
});

const BA1 = yangyangAction("Basic - Feather as Blade 1", { input: Input.Basic, castPosition: Position.Grounded,
  animFrames: 21, animPriority: { 0: 2 }, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 10, mv: 4473, energy: 75, concerto: 240, offtune: 2400 }]});
const BA2 = yangyangAction("Basic - Feather as Blade 2", { input: Input.Basic, inputPriority: 1, after: [BA1],
  animFrames: 27, animPriority: { 0: 2 }, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 13, mv: 5964, energy: 100, concerto: 320, offtune: 3200 }]});
const BA3 = yangyangAction("Basic - Feather as Blade 3", { input: Input.Basic, inputPriority: 1, after: [BA2],
  animFrames: 43, animPriority: { 0: 2 }, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [
    { hitFrame: 13, mv: 4681, energy: 78, concerto: 251, offtune: 2520 },
    { hitFrame: 28, mv: 4681, energy: 78, concerto: 251, offtune: 2520 },
  ]});
const BA4 = yangyangAction("Basic - Feather as Blade 4", { input: Input.Basic, inputPriority: 1, after: [BA3],
  animFrames: 69, animPriority: { 0: 2 }, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [
    { hitFrame: 5, mv: 5936, energy: 100, concerto: 318, offtune: 3192 },
    { hitFrame: 16, mv: 5936, energy: 100, concerto: 318, offtune: 3192 },
    { hitFrame: 48, mv: 7914, energy: 132, concerto: 424, offtune: 4256, forte1: 1 },
  ]});

const HA = yangyangAction("Heavy - Feather as Blade", { castStamina: -2500, input: Input.BasicHold, animFrames: 34,
  animPriority: { 0: 2 },
  castPriority: 2, node: Node.Normal, cast: Cast.Heavy, type: Type.Heavy, bullets: [
    { hitFrame: 15, mv: 1988, energy: 33, concerto: 106, offtune: 1067 },
    { hitFrame: 19, commitFrame: 15, mv: 1988, energy: 33, concerto: 106, offtune: 1067 },
    { hitFrame: 23, commitFrame: 15, mv: 1988, energy: 33, concerto: 106, offtune: 1067 },
  ]});
const DC = yangyangAction("Dodge Counter - Feather as Blade", { inputPriority: 10, input: Input.Basic,
  after: [SUCCESSFUL_DODGE],
  animFrames: 35, animPriority: { 0: 8, 7: 2 }, castPriority: 8, node: Node.Normal, cast: Cast.DodgeCounter,
  type: Type.Heavy, bullets: [
    { hitFrame: 21, mv: 8707, energy: 136, concerto: 198, offtune: 2000 },
    { hitFrame: 27, commitFrame: 21, mv: 8707, energy: 136, concerto: 198, offtune: 2000 },
  ]});
const ZephyrSong = yangyangAction("Basic - Zephyr Song", { input: Input.Basic, inputPriority: 1, after: [HA, DC],
  animFrames: 43, animPriority: { 0: 2 }, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Heavy,
  bullets: [
    { hitFrame: 11, commitFrame: 2, mv: 10661, energy: 178, concerto: 572, offtune: 5760, forte1: 1 },
  ]});
const MA = yangyangAction("Mid-air - Feather as Blade Plunge", { castStamina: -3000, input: Input.Basic,
  castPosition: Position.Midair,
  maxForte1: 2, endPosition: Position.Grounded, animFrames: 57, animPriority: { 0: 6, 45: 2 }, castPriority: 6,
  node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 33, mv: 9244, energy: 51, concerto: 100, offtune: 4960 },
  ]});

const STORMY = [
  { hitFrame: 31, mv: 3802, energy: 63, concerto: 204, offtune: 2040 },
  { hitFrame: 39, mv: 3802, energy: 63, concerto: 204, offtune: 2040 },
];
const StormyStrike = yangyangAction("Heavy - Stormy Strike", { castStamina: -2500, endPosition: Position.Midair,
  input: Input.BasicHold,
  inputPriority: 1, minForte1: 3, animFrames: 48, animPriority: { 0: 2 }, castPriority: 2, node: Node.Forte,
  cast: Cast.Heavy, type: Type.Heavy, bullets: [
    { hitFrame: 15, mv: 1988, energy: 33, concerto: 106, offtune: 1067 },
    { hitFrame: 19, commitFrame: 15, mv: 1988, energy: 33, concerto: 106, offtune: 1067 },
    { hitFrame: 23, commitFrame: 15, mv: 1988, energy: 33, concerto: 106, offtune: 1067 },
    ...STORMY,
  ]});
const StormyDC = yangyangAction("Dodge Counter - Stormy Strike", { input: Input.Basic, inputPriority: 11,
  after: [SUCCESSFUL_DODGE], minForte1: 3, endPosition: Position.Midair, animFrames: 64, animPriority: { 0: 8, 7: 2 },
  castPriority: 8, node: Node.Forte, cast: Cast.DodgeCounter, type: Type.Heavy, bullets: [
    { hitFrame: 21, mv: 8707, energy: 136, concerto: 198, offtune: 2000 },
    { hitFrame: 27, commitFrame: 21, mv: 8707, energy: 136, concerto: 198, offtune: 2000 },
    { hitFrame: 47, mv: 3802, energy: 63, concerto: 204, offtune: 2040 },
    { hitFrame: 54, mv: 3802, energy: 63, concerto: 204, offtune: 2040 },
  ]});
const FeatherRelease = yangyangAction("Forte Mid-air - Feather Release", { input: Input.Basic, inputPriority: 1,
  castPosition: Position.Midair, minForte1: 3, endPosition: Position.Grounded, resetForte1: true,
  animFrames: 119, animPriority: { 0: 6, 62: 2 }, castPriority: 6,
  node: Node.Forte, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 14, mv: 2173, energy: 36, concerto: 100, offtune: 1167 },
    { hitFrame: 21, mv: 2173, energy: 36, concerto: 100, offtune: 1167 },
    { hitFrame: 27, mv: 2173, energy: 36, concerto: 100, offtune: 1167 },
    { hitFrame: 34, mv: 2173, energy: 36, concerto: 100, offtune: 1167 },
    { hitFrame: 57, mv: 2173, energy: 36, concerto: 100, offtune: 1167 },
    { hitFrame: 58, mv: 12681, energy: 212, concerto: 400, offtune: 6804 },
    { hitFrame: 95, mv: 12681, energy: 212, concerto: 400, offtune: 6804 },
  ], castConcerto: 3000,
});

const Skill = yangyangAction("Skill - Zephyr Domain", { input: Input.Skill, animFrames: 44, animPriority: { 0: 4,
  44: 2 }, castPriority: 4, cooldown: 60 * 10, node: Node.Skill, cast: Cast.Skill, type: Type.Skill, bullets: [
    { hitFrame: 17, mv: 3453, energy: 118, offtune: 590 },
    { hitFrame: 29, commitFrame: 17, mv: 3453, energy: 118, offtune: 590 },
    { hitFrame: 41, commitFrame: 17, mv: 3453, energy: 118, offtune: 590 },
    { hitFrame: 53, commitFrame: 17, mv: 3453, energy: 118, offtune: 590 },
    { hitFrame: 71, commitFrame: 17, mv: 20719, energy: 710, offtune: 3538 },
  ], castConcerto: 1500, castForte1: 1});

const SPIRAL = { commitFrame: 63, mv: 4658, offtune: 3072 };
const Liberation = yangyangAction("Liberation - Wind Spirals", { input: Input.Liberation, animFrames: 133,
  animPriority: { 0: 10 }, castPriority: 10, timestop: [0, 133], motionStop: [0, 69], cooldown: 60 * 16,
  node: Node.Liberation, cast: Cast.Liberation, type: Type.Liberation, bullets: [
    { hitFrame: 75, ...SPIRAL },
    { hitFrame: 83, ...SPIRAL },
    { hitFrame: 92, ...SPIRAL },
    { hitFrame: 100, ...SPIRAL },
    { hitFrame: 109, ...SPIRAL },
    { hitFrame: 117, ...SPIRAL },
    { hitFrame: 125, ...SPIRAL },
    { hitFrame: 134, ...SPIRAL },
    { hitFrame: 142, ...SPIRAL },
    { hitFrame: 151, ...SPIRAL },
    { hitFrame: 159, ...SPIRAL },
    { hitFrame: 167, ...SPIRAL },
    { hitFrame: 186, commitFrame: 63, mv: 37270, offtune: 24576 },
  ], castEnergy: -10000,
});

const LAZULINE_MERCY = new Buff({
  name: "Inherent: Lazuline Mercy",
  duration: 60 * 8,
  stats: [[Stat.DmgBonus, 8, Attribute.Aero]],
});
const YY_INHERENT_1 = new Inherent({
  name: "Inherent: Lazuline Mercy",
  grants: [{ on: onAction(Intro), buff: LAZULINE_MERCY }],
});
const YY_INHERENT_2 = new Inherent({
  name: "Inherent: Compassion",
  updateBuffs: () => { if (runningAction(FeatherRelease)) addStamina(3000); },
});

const WHISPERING_BREEZE = new Buff({
  name: "Yangyang: Outro",
  duration: 60 * 5,
  tick: { every: 60, fire: () => addGain({ energy: 400 }) },
});

const S1_AERO = new Buff({
  name: "Yangyang S1: Sapphire Skies, Soaring Sparrows",
  duration: 60 * 8,
  stats: [[Stat.DmgBonus, 15, Attribute.Aero]],
});
const S2_COOLDOWN = new Buff({ name: "Yangyang S2: cooldown", duration: 60 * 20 });
const S6_TEAM_ATK = new Buff({
  name: "Yangyang S6: A Tribute to Life's Sweet Hymn",
  duration: 60 * 20,
  stats: [[Stat.BonusAtk, 20]],
});

const YY_S1 = new Sequence({
  name: "Yangyang S1: Sapphire Skies, Soaring Sparrows",
  grants: [{ on: onAction(Intro), buff: S1_AERO }],
});

const YY_S2 = new Sequence({
  name: "Yangyang S2: Nesting Twigs, in Beaks They Harrow",
  updateDebuffs: () => {
    if (!isType(Type.Heavy) || isHeld(S2_COOLDOWN)) return;
    addGain({ energy: 1000 });
    applyCurrent(S2_COOLDOWN, 1);
  },
});

const YY_S3 = new Sequence({
  name: "Yangyang S3: Nature Sings in Symphony",
  stats: [[Stat.DmgBonus, 40, Type.Skill]],
});

const YY_S4 = new Sequence({
  name: "Yangyang S4: Close Your Eyes and Listen in",
  applyStats: () => { if (runningAction(FeatherRelease)) addStat(Stat.DmgBonus, 95); },
});

const YY_S5 = new Sequence({
  name: "Yangyang S5: Winds Whisper in Harmony",
  applyStats: () => { if (runningAction(Liberation)) addStat(Stat.DmgBonus, 85); },
});

const YY_S6 = new Sequence({
  name: "Yangyang S6: A Tribute to Life's Sweet Hymn",
  grants: [{ on: onAction(FeatherRelease), buff: S6_TEAM_ATK, to: BuffTarget.Team }],
});

const YANGYANG_TALENTS = new Talent({
  name: "Yangyang: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.DmgBonus, 12, Attribute.Aero]],
});

const YANGYANG_RESONATOR = new Resonator({
  id: 1402,
  body: Body.FemaleM,
  release: 1.0,
  name: "Yangyang",
  talent: YANGYANG_TALENTS,
  inherent1: YY_INHERENT_1,
  inherent2: YY_INHERENT_2,
  element: Attribute.Aero,
  weapon: WeaponType.Sword,
  color: "#4e82d9",
  actions: [Intro, Outro, BA1, BA1.swapIn(), BA2, BA3, BA4, HA, DC, ZephyrSong, MA, MA.swapIn(), StormyStrike, StormyDC,
    FeatherRelease, FeatherRelease.swapIn(), Skill, Liberation, tuneBreak(89, 89, [0, 90], [0, 70], SWORD_BREAK)],
  maxEnergy: 10000,
  maxForte1: 3,
  tier: Rarity.FreeS6,

  stats: [[Stat.BaseHp, 10200], [Stat.BaseAtk, 250], [Stat.BaseDef, 1099.998]],
});

const HA12 = new ActionGroup("Heavy - Feather as Blade + Zephyr Song", [HA, ZephyrSong]);

const YY_ROTATION = new Rotation([
  SWAPIN,
  HA12,
  Liberation,
  HA12,
  Skill.jump(), FeatherRelease,
  HERON.insta(), Outro,

  Intro, MA,
  Liberation, BA1,
  HA12,
  Skill.jump(), FeatherRelease,
  HERON.insta(), Outro,
]);

export const YANGYANG = new Loadout({
  id: 14021,
  resonator: YANGYANG_RESONATOR,
  weapons: [EMERALD_OF_GENESIS, OVERTURE, LUMINGLOSS, FEATHER_EDGE],
  echoes: new Echoes({
    sets: [new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Aero3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Liberation, Substat.FlatAtk,
      Substat.Basic),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Liberation, Substat.FlatAtk,
      Substat.Basic, Substat.Skill),
  }),
  rotation: YY_ROTATION,
  sequences: [YY_S1, YY_S2, YY_S3, YY_S4, YY_S5, YY_S6],
});
