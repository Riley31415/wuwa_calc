import { Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, BuffTarget, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence, matrix } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { onAction, runningAction, queueQTE, applyCurrent, revokeCurrent, forte1, addStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { SWAP, ActionGroup, Action, Cooldown, SUCCESSFUL_DODGE } from "../../engine/def/action.js";
import { START_LAST } from "../../engine/def/markers.js";
import { BLAZING_BRILLIANCE } from "../../weapons/sword.js";
import { EMERALD_OF_GENESIS } from "../../weapons/standard.js";
import { NM_INFERNO_RIDER_MAINSLOT, MOLTEN_RIFT_5PC } from "../../echoes/jinzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";

function changliAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Fusion, scaling: Scaling.Atk, ...def });
}

const TRUE_SIGHT = new Buff({
  name: "Changli: True Sight",
  duration: 60 * 12,
});

const BA1 = changliAction("Basic - Blazing Enlightenment 1", { input: Input.Basic, castPosition: Position.Grounded,
  lacks: TRUE_SIGHT, animFrames: 27, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
    bullets: [
    { hitFrame: 12, mv: 2949, energy: 44, concerto: 88, offtune: 1396 },
    { hitFrame: 21, mv: 2949, energy: 44, concerto: 88, offtune: 1396 },
  ]});
const BA2 = changliAction("Basic - Blazing Enlightenment 2", { input: Input.Basic, inputPriority: 1, after: [BA1],
  animFrames: 32, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 14, mv: 3549, energy: 53, concerto: 105, offtune: 1680 },
    { hitFrame: 21, mv: 3549, energy: 53, concerto: 105, offtune: 1680 },
  ]});
const DC = changliAction("Dodge Counter - Blazing Enlightenment 3", { inputPriority: 10, input: Input.Basic,
  after: [SUCCESSFUL_DODGE],
  animFrames: 39, animPriority: { 39: 2 }, castPriority: 8, node: Node.Normal, cast: Cast.DodgeCounter,
  type: Type.Basic, bullets: [
    { hitFrame: 11, mv: 8264, energy: 104, concerto: 208, offtune: 3326 },
    { hitFrame: 21, mv: 8264, energy: 104, concerto: 208, offtune: 3326 },
    { hitFrame: 29, mv: 8264, energy: 104, concerto: 208, offtune: 3326 },
  ]});
const HA = changliAction("Heavy - Blazing Enlightenment", { castStamina: -2500, input: Input.BasicHold,
  castPosition: Position.Grounded,
  endPosition: Position.Midair, animFrames: 47, animPriority: { 47: 2 }, castPriority: 3, node: Node.Normal,
  cast: Cast.Heavy, type: Type.Heavy, bullets: [
    { hitFrame: 14, mv: 2899, energy: 43, concerto: 86, offtune: 1372 },
    { hitFrame: 20, commitFrame: 14, mv: 2899, energy: 43, concerto: 86, offtune: 1372 },
    { hitFrame: 26, commitFrame: 14, mv: 2899, energy: 43, concerto: 86, offtune: 1372 },
    { hitFrame: 35, mv: 3727, energy: 56, concerto: 111, offtune: 1764 },
  ]});

const MA1 = changliAction("Mid-air - Blazing Enlightenment 1", { castStamina: -500, input: Input.Basic,
  castPosition: Position.Midair,
  lacks: TRUE_SIGHT, animFrames: 24, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 13, mv: 6135, energy: 91, concerto: 182, offtune: 2904 }]});
const MA2 = changliAction("Mid-air - Blazing Enlightenment 2", { castStamina: -500, input: Input.Basic,
  inputPriority: 1, after: [MA1],
  castPosition: Position.Midair, animFrames: 39, castPriority: 2, node: Node.Normal, cast: Cast.Basic,
    type: Type.Basic,
  bullets: [
    { hitFrame: 17, mv: 5087, energy: 76, concerto: 151, offtune: 2408 },
    { hitFrame: 27, mv: 5087, energy: 76, concerto: 151, offtune: 2408 },
  ]});
const MA3 = changliAction("Mid-air - Blazing Enlightenment 3", { castStamina: -500, input: Input.Basic,
  inputPriority: 1, after: [MA2, HA],
  castPosition: Position.Midair, animFrames: 47, castPriority: 2, node: Node.Normal, cast: Cast.Basic,
    type: Type.Basic,
  bullets: [
    { hitFrame: 16, mv: 4400, energy: 66, concerto: 131, offtune: 2083 },
    { hitFrame: 25, mv: 4400, energy: 66, concerto: 131, offtune: 2083 },
    { hitFrame: 35, mv: 4400, energy: 66, concerto: 131, offtune: 2083 },
  ]});
const MA4 = changliAction("Mid-air - Blazing Enlightenment 4", { castStamina: -500, input: Input.Basic,
  inputPriority: 1, after: [MA3],
  castPosition: Position.Midair, animFrames: 53, animPriority: { 53: 2 }, castPriority: 2, node: Node.Normal,
  cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 6, mv: 3803, energy: 57, concerto: 113, offtune: 1800, updateDebuffs: () => applyCurrent(TRUE_SIGHT,
      1) },
    { hitFrame: 18, commitFrame: 6, mv: 2218, energy: 33, concerto: 66, offtune: 1050 },
    { hitFrame: 24, commitFrame: 6, mv: 2218, energy: 33, concerto: 66, offtune: 1050 },
    { hitFrame: 29, commitFrame: 6, mv: 2218, energy: 33, concerto: 66, offtune: 1050 },
    { hitFrame: 35, commitFrame: 6, mv: 2218, energy: 33, concerto: 66, offtune: 1050 },
  ]});
const MHA = changliAction("Heavy - Blazing Enlightenment (Mid-Air)", { castStamina: -2500, input: Input.BasicHold,
  castPosition: Position.Midair, endPosition: Position.Grounded, animFrames: 54, animPriority: { 49: 2 },
  castPriority: 6, node: Node.Normal, cast: Cast.Heavy, type: Type.Heavy,
  bullets: [{ hitFrame: 42, mv: 12327, energy: 155, concerto: 100, offtune: 4960 }]});
const BA3 = changliAction("Basic - Blazing Enlightenment 3", { input: Input.Basic, inputPriority: 1, after: [BA2, MHA],
  animFrames: 39, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 11, mv: 3645, energy: 54, concerto: 108, offtune: 1726 },
    { hitFrame: 21, mv: 3645, energy: 54, concerto: 108, offtune: 1726 },
    { hitFrame: 29, mv: 3645, energy: 54, concerto: 108, offtune: 1726 },
  ]});
const BA4 = changliAction("Basic - Blazing Enlightenment 4", { input: Input.Basic, inputPriority: 1, after: [BA3],
  animFrames: 68, animPriority: { 68: 2 }, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [
    { hitFrame: 14, mv: 5070, energy: 75, concerto: 150, offtune: 2400 },
    { hitFrame: 23, element: null, type: null, subtype: null, updateDebuffs: () => applyCurrent(TRUE_SIGHT, 1) },
    { hitFrame: 32, commitFrame: 14, mv: 2958, energy: 44, concerto: 88, offtune: 1400 },
    { hitFrame: 36, commitFrame: 14, mv: 2958, energy: 44, concerto: 88, offtune: 1400 },
    { hitFrame: 40, commitFrame: 14, mv: 2958, energy: 44, concerto: 88, offtune: 1400 },
    { hitFrame: 44, commitFrame: 14, mv: 2958, energy: 44, concerto: 88, offtune: 1400 },
  ]});

const SBA = changliAction("Basic - True Sight: Conquest", { input: Input.Basic, inputPriority: 2,
  castPosition: Position.Grounded, holds: TRUE_SIGHT, animFrames: 73, animPriority: { 78: 2 }, castPriority: 3,
  node: Node.Skill, cast: Cast.Basic, type: Type.Skill, bullets: [
    { hitFrame: 26, mv: 5895, energy: 81, offtune: 1797, forte1: 1 },
    { hitFrame: 51, mv: 5895, energy: 81, offtune: 1797 },
    { hitFrame: 60, mv: 8252, energy: 113, offtune: 2516 },
    { hitFrame: 68, mv: 9431, energy: 129, offtune: 2875 },
  ], castConcerto: 700});
const SMA = changliAction("Basic - True Sight: Charge", { input: Input.Jump, endPosition: Position.Midair,
  holds: TRUE_SIGHT, animFrames: 40, animPriority: { 40: 2 }, castPriority: 2, node: Node.Skill, cast: Cast.Basic,
  type: Type.Skill, bullets: [
    { hitFrame: 13, mv: 7268, energy: 103, offtune: 1741, forte1: 1 },
    { hitFrame: 26, mv: 10902, energy: 154, offtune: 2612 },
  ], castConcerto: 600});
const SMA_AIR = SMA.variant("Basic - True Sight: Charge", { input: Input.Basic, inputPriority: 2,
  castPosition: Position.Midair, holds: TRUE_SIGHT, endPosition: undefined });

const Skill = changliAction("Skill - Tripartite Flames", { input: Input.Skill, animFrames: 89, animPriority: { 0: 7,
  88: 2 }, castPriority: 4, cooldown: new Cooldown({ frames: 60 * 12, charges: 2 }), node: Node.Skill,
    cast: Cast.Skill,
  type: Type.Skill, bullets: [
    { hitFrame: 10, mv: 8188, energy: 160, offtune: 2496 },
    { hitFrame: 18, commitFrame: 10, mv: 8188, energy: 160, offtune: 2496 },
    { hitFrame: 27, commitFrame: 10, mv: 8188, energy: 160, offtune: 2496 },
    { hitFrame: 47, element: null, type: null, subtype: null, updateDebuffs: () => applyCurrent(TRUE_SIGHT, 1) },
    { hitFrame: 74, mv: 16376, energy: 320, offtune: 4992 },
  ], castConcerto: 1400});

const FlamingSacrifice = changliAction("Forte Heavy - Flaming Sacrifice", { input: Input.BasicHold, inputPriority: 1,
  castPosition: Position.Grounded, minForte1: 4, animFrames: 76, castPriority: 5, node: Node.Forte, cast: Cast.Heavy,
  type: Type.Skill, bullets: [
    { hitFrame: 9, mv: 3925, energy: 40, offtune: 1869 },
    { hitFrame: 15, mv: 3925, energy: 40, offtune: 1869 },
    { hitFrame: 21, mv: 3925, energy: 40, offtune: 1869 },
    { hitFrame: 27, mv: 3925, energy: 40, offtune: 1869 },
    { hitFrame: 33, mv: 3925, energy: 40, offtune: 1869 },
    { hitFrame: 52, mv: 45785, energy: 461, offtune: 21796 },
  ], castConcerto: 1000, castForte1: -4});

const Liberation = changliAction("Liberation - Radiance of Fealty", {
  input: Input.Liberation, animFrames: 191, animPriority: { 191: 2 }, castPriority: 10, timestop: [0, 189],
    motionStop: [0, 158], cooldown: 60 * 20,
  node: Node.Liberation, cast: Cast.Liberation, type: Type.Liberation,
    bullets: [{ hitFrame: 163, mv: 121275, offtune: 100800 }], castForte1: 4, castEnergy: -12500,
  updateBuffs: () => applyCurrent(FIERY_FEATHER, 1),
});

const Intro = changliAction("Intro - Obedience of Rules", { input: Input.Intro, endPosition: Position.Midair,
  qteFrames: 12, animFrames: 45, blocks: { swap: 46 }, animPriority: { 45: 2 }, castPriority: 11, motionStop: [5, 44],
  node: Node.Intro, cast: Cast.Intro, type: Type.Intro, bullets: [
    { hitFrame: 6, mv: 4450, energy: 300, offtune: 1791, updateDebuffs: () => applyCurrent(TRUE_SIGHT, 1) },
    { hitFrame: 18, commitFrame: 6, mv: 2596, energy: 175, offtune: 1045 },
    { hitFrame: 24, commitFrame: 6, mv: 2596, energy: 175, offtune: 1045 },
    { hitFrame: 29, commitFrame: 6, mv: 2596, energy: 175, offtune: 1045 },
    { hitFrame: 35, commitFrame: 6, mv: 2596, energy: 175, offtune: 1045 },
  ]});
const Outro = changliAction("Outro - Strategy of Duality", {
  animFrames: 0,
  cast: Cast.Outro, input: Input.SwapOut, minConcerto: 10000, castConcerto: -10000,
  updateBuffs: () => queueQTE(CHANGLI_OUTRO),
});

const CH_INHERENT_1 = new Inherent({
  name: "Inherent: Secret Strategist",
  applyStats: () => {
    if (runningAction(SBA) || runningAction(SMA) || runningAction(SMA_AIR)) addStat(Stat.DmgBonus, 5 * forte1(),
      Attribute.Fusion);
  },
});

const CH_INHERENT_2 = new Inherent({
  name: "Inherent: Sweeping Force",
  applyStats: () => {
    if (runningAction(FlamingSacrifice) || runningAction(Liberation)) {
      addStat(Stat.DmgBonus, 20, Attribute.Fusion);
      addStat(Stat.DefPen, 15);
    }
  },
});

const FIERY_FEATHER = new Buff({
  name: "Changli: Fiery Feather",
  duration: 60 * 10,
  applyStats: () => { if (runningAction(FlamingSacrifice)) addStat(Stat.BonusAtk, 25); },
  afterAction: () => { if (runningAction(FlamingSacrifice)) revokeCurrent(FIERY_FEATHER); },
});

const CHANGLI_OUTRO: Buff = new Buff({
  name: "Changli: Outro",
  duration: 60 * 10,
  stats: [[Stat.Amp, 20, Attribute.Fusion], [Stat.Amp, 25, Type.Liberation]],
  lostOnSwap: true,
});

const tripartite = (): boolean => runningAction(Skill) || runningAction(SBA) || runningAction(SMA) ||
  runningAction(SMA_AIR);

const CH_S1 = new Sequence({
  name: "Changli S1: Hidden Thoughts",
  applyStats: () => { if (tripartite() || runningAction(FlamingSacrifice)) addStat(Stat.DmgBonus, 10); },
});

const PURSUIT_OF_DESIRES = new Buff({
  name: "Changli S2: Pursuit of Desires",
  duration: 60 * 8,
  stats: [[Stat.CritRate, 25]],
});
const CH_S2 = new Sequence({
  name: "Changli S2: Pursuit of Desires",
  updateBuffs: () => {
    if (runningAction(SBA) || runningAction(SMA) || runningAction(SMA_AIR) || runningAction(Liberation))
      applyCurrent(PURSUIT_OF_DESIRES, 1);
  },
});

const CH_S3 = new Sequence({
  name: "Changli S3: Learned Secrets",
  applyStats: () => { if (runningAction(Liberation)) addStat(Stat.DmgBonus, 80); },
});

const POLISHED_WORDS = new Buff({
  name: "Changli S4: Polished Words",
  duration: 60 * 30,
  stats: [[Stat.BonusAtk, 20]],
});
const CH_S4 = new Sequence({
  name: "Changli S4: Polished Words",
  grants: [{ on: onAction(Intro), buff: POLISHED_WORDS, to: BuffTarget.Team }],
});

const CH_S5 = new Sequence({
  name: "Changli S5: Sacrificed Gains",
  applyStats: () => { if (runningAction(FlamingSacrifice)) { addStat(Stat.MulMv, 50); addStat(Stat.DmgBonus, 50); } },
});

const CH_S6 = new Sequence({
  name: "Changli S6: Realized Plans",
  applyStats: () => {
    if (tripartite() || runningAction(FlamingSacrifice) || runningAction(Liberation)) addStat(Stat.DefPen, 40);
  },
});

const CHANGLI_TALENTS = new Talent({
  name: "Changli: Talents",
  stats: [[Stat.CritRate, 8], [Stat.BonusAtk, 11.9999997]],
});

const CHANGLI_RESONATOR = new Resonator({
  id: 1205,
  body: Body.FemaleXL,
  release: 1.15,
  name: "Changli",
  stats: [[Stat.BaseHp, 10387.5], [Stat.BaseAtk, 462.5], [Stat.BaseDef, 1099.998]],
  matrix: matrix("Changli", 25),
  talent: CHANGLI_TALENTS,
  inherent1: CH_INHERENT_1,
  inherent2: CH_INHERENT_2,
  element: Attribute.Fusion,
  weapon: WeaponType.Sword,
  color: "#f38b68",
  actions: [BA1, BA1.swapIn(), BA2, BA3, BA4, DC, HA, MA1, MA1.swapIn(), MA2, MA3, MA4, MHA, SBA, SBA.swapIn(), SMA,
    SMA_AIR, SMA_AIR.swapIn(), Skill, FlamingSacrifice, Liberation, Intro, Outro],
  maxEnergy: 12500,
  maxForte1: 4,

  updateBuffs: () => {
    if (runningAction(SBA) || runningAction(SMA) || runningAction(SMA_AIR)) revokeCurrent(TRUE_SIGHT);
  },

});

const BA1234 = new ActionGroup("Basic - Blazing Enlightenment 1234", [BA1, BA2, BA3, BA4]);
const BA34 = new ActionGroup("Basic - Blazing Enlightenment 34", [BA3, BA4]);

const CH_ROTATION = new Rotation([
  START_LAST, BA1.insta(), Skill.hit(), Liberation, FlamingSacrifice.hit(), SWAP,

  Intro, SMA,
  MHA, BA34, SBA,
  Skill, SBA,
  Skill, SBA, // cance?
  FlamingSacrifice,
  Liberation, FlamingSacrifice,
  Outro,
]);

export const CHANGLI = new Loadout({
  id: 12051,
  resonator: CHANGLI_RESONATOR,
  sequences: [CH_S1, CH_S2, CH_S3, CH_S4, CH_S5, CH_S6],
  weapons: [BLAZING_BRILLIANCE, EMERALD_OF_GENESIS],
  echoes: new Echoes({
    sets: [new EchoLoadout(NM_INFERNO_RIDER_MAINSLOT, MOLTEN_RIFT_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Fusion3, Mainstat.ATK1),
    substats: substats(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Skill, Substat.FlatAtk,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Skill, Substat.FlatAtk,
      Substat.Liberation, Substat.Basic),
  }),
    rotation: CH_ROTATION,
});
