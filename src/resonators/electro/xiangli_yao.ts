import { Stat, Attribute, WeaponType, Type, Genre, Node, Scaling, BuffTarget, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence, matrix } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { onAction, runningAction, casting, onGenre, runningAnyOf, queueOn, queueQTE, queue, applyCurrent, removeStack, setStacksSelf, addStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { ActionGroup, Action, SUCCESSFUL_DODGE } from "../../engine/def/action.js";
import { ActionField } from "../../engine/def/field.js";
import { IUNO_SIG, VERITYS_HANDLE } from "../../weapons/gauntlet.js";
import { ABYSS_SURGES, NEW_STD_GAUNTLET } from "../../weapons/standard.js";
import { STONARD, AETHER_STRIKE } from "../../weapons/battlepass.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { NM_MEPHIS_MAINSLOT, VOID_THUNDER_5PC, NM_MEPHIS } from "../../echoes/jinzhou.js";

/* ----------------------------------------------------------------------------------- states */

/** Intuition: Cogitation Model's 24s mode, one stack a Hypercube — each Law of Reigns consumes
 *  one, and Intuition ends once all three are gone. */
const INTUITION = new Buff({ name: "Xiangli Yao: Intuition", maxStacks: 3, duration: 60 * 24 });

/* ----------------------------------------------------------------------------------- actions */

function xlyAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Electro, scaling: Scaling.Atk, ...def });
}

// --- basics, heavy, mid-air, dodge counter (Probe) — every press feeds Capacity, banked on its last hit
const BA1 = xlyAction("Basic - Probe 1", { input: Input.Basic, castPosition: Position.Grounded, lacks: INTUITION,
  animFrames: 21, castPriority: 2, node: Node.Normal, genre: Genre.Basic, type: Type.Basic, bullets: [
    { hitFrame: 7, mv: 3311, energy: 42, concerto: 84, offtune: 1332 },
    { hitFrame: 17, mv: 3311, energy: 42, concerto: 84, offtune: 1332, forte1: 8 },
  ]});
const BA2 = xlyAction("Basic - Probe 2", { input: Input.Basic, inputPriority: 1, after: [BA1], animFrames: 33,
  castPriority: 2, bullets: [{ hitFrame: 13, mv: 9961, energy: 126, concerto: 251, offtune: 4008, forte1: 14 }],
  node: Node.Normal, genre: Genre.Basic, type: Type.Basic});
const BA3 = xlyAction("Basic - Probe 3", { input: Input.Basic, inputPriority: 1, after: [BA2], animFrames: 48,
  animPriority: { 0: 2, 20: 3 }, castPriority: 2, node: Node.Normal, genre: Genre.Basic, type: Type.Basic, bullets: [
    { hitFrame: 7, mv: 3976, energy: 50, concerto: 100, offtune: 1600 },
    { hitFrame: 23, mv: 3976, energy: 50, concerto: 100, offtune: 1600 },
    { hitFrame: 31, mv: 3976, energy: 50, concerto: 100, offtune: 1600, forte1: 15 },
  ]});
const BA4 = xlyAction("Basic - Probe 4", { input: Input.Basic, inputPriority: 1, after: [BA3], animFrames: 44,
  animPriority: { 0: 3, 24: 2 }, castPriority: 3, node: Node.Normal, genre: Genre.Basic, type: Type.Basic, bullets: [
    { hitFrame: 15, mv: 5305, energy: 67, concerto: 134, offtune: 2135 },
    { hitFrame: 26, mv: 5305, energy: 67, concerto: 134, offtune: 2135 },
    { hitFrame: 36, mv: 2653, energy: 34, concerto: 67, offtune: 1068, forte1: 18 },
  ]});
const BA5 = xlyAction("Basic - Probe 5", { input: Input.Basic, inputPriority: 1, after: [BA4], animFrames: 65,
  animPriority: { 0: 2, 36: 2 }, castPriority: 2,
  bullets: [{ hitFrame: 36, mv: 19881, energy: 250, concerto: 500, offtune: 8000, forte1: 20 }],
  node: Node.Normal, genre: Genre.Basic, type: Type.Basic});

const HA = xlyAction("Heavy - Probe", { input: Input.BasicHold, animFrames: 56, castPriority: 2, node: Node.Normal,
  genre: Genre.Heavy, type: Type.Heavy, bullets: [
    { hitFrame: 12, mv: 8281, energy: 105, concerto: 209, offtune: 3332 },
    { hitFrame: 39, mv: 8281, energy: 105, concerto: 209, offtune: 3332, forte1: 18 },
  ]});
const MA = xlyAction("Mid-air - Probe Plunge", { input: Input.Basic, castPosition: Position.Midair,
  endPosition: Position.Grounded, animFrames: 56, animPriority: { 0: 6 }, castPriority: 4, node: Node.Normal,
  genre: Genre.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 32, mv: 12327, energy: 52, concerto: 100, offtune: 4960, forte1: 13 }] });
const DC = xlyAction("Dodge Counter - Probe", { inputPriority: 10, input: Input.Basic, after: [SUCCESSFUL_DODGE],
  animFrames: 39,
  animPriority: { 0: 8, 14: 2 }, castPriority: 8, node: Node.Normal, genre: Genre.DodgeCounter, type: Type.Basic,
  bullets: [{ hitFrame: 13, mv: 23858, energy: 275, concerto: 250, offtune: 4000, forte1: 26 }] });

const Skill = xlyAction("Skill - Deduction", { input: Input.Skill, animFrames: 39, animPriority: { 0: 4, 14: 2 },
  castPriority: 4, cooldown: 60 * 5, node: Node.Skill, genre: Genre.Skill, type: Type.Skill,
  bullets: [{ hitFrame: 14, mv: 19881, energy: 625, offtune: 4000, forte1: 40 }], castConcerto: 700});
/** Decipher: spends the full 100 Capacity, considered Resonance Liberation DMG. Leaves him in mid-air
 *  ("shortly after casting Decipher or Divergence, use Basic Attack to perform Mid-air Attack Revamp"). */
// clears Performance Capacity (iriscalcs' own gauge data; not in the kit text)
const FSkill = xlyAction("Forte Skill - Decipher", { endPosition: Position.Midair, input: Input.Skill, minForte1: 100,
  animFrames: 58, castPriority: 4, node: Node.Forte, genre: Genre.Skill, type: Type.Liberation,
  bullets: [{ hitFrame: 35, mv: 39782, energy: 167, offtune: 5336 }], castConcerto: 700, castForte1: -100,
  resetForte2: true});

// iris's motion stop is two windows, [0, 80] and [90, 152], both inside the time stop: written as one span.
// clears Performance Capacity, as Decipher does
const Liberation = xlyAction("Liberation - Cogitation Model", { input: Input.Liberation, resetForte2: true,
  animFrames: 180,
  animPriority: { 0: 10, 170: 2 }, timestop: [0, 260], motionStop: [0, 152], castPriority: 10, cooldown: 60 * 25,
  node: Node.Liberation, genre: Genre.Liberation, type: Type.Liberation,
  bullets: [{ hitFrame: 120, mv: 146606, offtune: 67200 }],
  castEnergy: -12500,
  updateBuffs: () => setStacksSelf(INTUITION, 3),
});

// Intuition's own moveset — Pivot - Impale basics and Divergence (Unfathomed is not modelled: iris has no
// frames for it); Performance Capacity (forte2) deltas are the kit text's own numbers
const UBA1 = xlyAction("Basic - Pivot: Impale 1", { input: Input.Basic, castPosition: Position.Grounded,
  holds: INTUITION, animFrames: 31, castPriority: 2, node: Node.Liberation, genre: Genre.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 15, mv: 11967, energy: 131, concerto: 262, offtune: 4192, forte2: 1 }] });
const UBA2 = xlyAction("Basic - Pivot: Impale 2", { input: Input.Basic, inputPriority: 1, after: [UBA1],
  holds: INTUITION, animFrames: 76, castPriority: 2, node: Node.Liberation, genre: Genre.Basic, type: Type.Basic,
  bullets: [
    { hitFrame: 12, mv: 6092, energy: 67, concerto: 134, offtune: 2134 },
    { hitFrame: 17, mv: 6092, energy: 67, concerto: 134, offtune: 2134 },
    { hitFrame: 42, mv: 6092, energy: 67, concerto: 134, offtune: 2134 },
    { hitFrame: 61, mv: 6092, energy: 67, concerto: 134, offtune: 2134, forte2: 2 },
  ]});
const UBA3 = xlyAction("Basic - Pivot: Impale 3", { input: Input.Basic, inputPriority: 1, after: [UBA2],
  holds: INTUITION, animFrames: 73, castPriority: 2, node: Node.Liberation, genre: Genre.Basic, type: Type.Basic,
  bullets: [
    { hitFrame: 39, mv: 13325, energy: 146, concerto: 292, offtune: 4668 },
    { hitFrame: 60, commitFrame: 39, mv: 13325, energy: 146, concerto: 292, offtune: 4668, forte2: 2 },
  ]});
// leaves him in mid-air for Revamp, as Decipher does
// above Deduction: it needs the Intuition window
const USkill = xlyAction("Skill - Divergence", { endPosition: Position.Midair, input: Input.Skill, inputPriority: 1,
  holds: INTUITION, animFrames: 85, castPriority: 4, cooldown: 60 * 7, node: Node.Liberation, genre: Genre.Skill,
  type: Type.Skill, bullets: [
    { hitFrame: 15, mv: 4959, energy: 100, concerto: 50, offtune: 932 },
    { hitFrame: 22, mv: 4959, energy: 100, concerto: 50, offtune: 932 },
    { hitFrame: 29, mv: 4959, energy: 100, concerto: 50, offtune: 932 },
    { hitFrame: 58, mv: 17355, energy: 347, concerto: 175, offtune: 3260 },
    { hitFrame: 76, mv: 17355, energy: 347, concerto: 175, offtune: 3260, forte2: 2 },
  ], castConcerto: 1000});

/** Law of Reigns: 5 Performance Capacity and a Hypercube a cast, considered Liberation DMG. */
const UForte = xlyAction("Forte Skill - Law of Reigns", { input: Input.Skill, inputPriority: 2, minForte2: 5,
  holds: INTUITION, animFrames: 91, animPriority: { 0: 4, 70: 2 }, castPriority: 4, node: Node.Forte,
    genre: Genre.Skill,
  type: Type.Liberation, bullets: [
    { hitFrame: 19, mv: 9573, energy: 72, offtune: 6840 },
    { hitFrame: 31, commitFrame: 19, mv: 9573, energy: 72, offtune: 6840 },
    { hitFrame: 44, commitFrame: 19, mv: 9573, energy: 72, offtune: 6840 },
    { hitFrame: 55, commitFrame: 19, mv: 9573, energy: 72, offtune: 6840 },
    { hitFrame: 78, commitFrame: 71, mv: 25528, energy: 190, offtune: 18240 },
  ], castConcerto: 1000, castForte2: -5,
  updateBuffs: () => removeStack(INTUITION, 1),
});
/** Revamp, the mid-air follow-up to Decipher/Divergence — considered Liberation DMG. */
// its 3 Performance Capacity is the kit text's: iris lists no gauge gain for it
const FBA = xlyAction("Mid-air - Revamp", { input: Input.Basic, inputPriority: 1, after: [FSkill, USkill],
  castPosition: Position.Midair, endPosition: Position.Grounded, animFrames: 94, animPriority: { 0: 6 },
  castPriority: 4, node: Node.Forte, genre: Genre.Basic, type: Type.Liberation, bullets: [
    { hitFrame: 16, mv: 2187, energy: 28, offtune: 880 },
    { hitFrame: 23, mv: 2187, energy: 28, offtune: 880 },
    { hitFrame: 30, mv: 2187, energy: 28, offtune: 880 },
    { hitFrame: 39, mv: 2187, energy: 28, offtune: 880 },
    { hitFrame: 65, mv: 6561, energy: 83, offtune: 2640 },
    { hitFrame: 96, commitFrame: 65, mv: 6561, energy: 83, offtune: 2640, forte2: 3 },
  ], castConcerto: 500});

/** S1's Convolution Matrices: six more instances off every Law of Reigns, each worth 8% of that
 *  skill's own multiplier — 51.06% apiece, and 89.86% once S6 raises the skill (nanoka's own rows,
 *  which carry no energy, concerto or off-tune of their own). */
const ConvolutionMatrices = xlyAction("Forte Skill - Convolution Matrices (S1)",
  { node: Node.Forte, type: Type.Liberation, bullets: [{ hitFrame: 0, mv: 5106 * 6 }] });

const Intro = xlyAction("Intro - Principle", { input: Input.Intro, endPosition: Position.Grounded, animFrames: 85,
  animPriority: { 0: 11, 64: 2 }, castPriority: 11, blocks: { swap: 50 }, motionStop: [0, 50], node: Node.Intro,
  genre: Genre.Intro, type: Type.Intro, bullets: [
    { hitFrame: 64, mv: 9941, energy: 500, offtune: 5600 },
    { hitFrame: 95, commitFrame: 64, mv: 9941, energy: 500, offtune: 5600 },
  ]});
/** Chain Rule: no damage of its own, just the handoff — its lasers are ACTION_OUTRO_COORD. */
// the lasers' 2s trigger ICD is not modelled
const Outro = xlyAction("Outro - Chain Rule", {
  genre: Genre.Outro, input: Input.SwapOut, minConcerto: 10000, castConcerto: -10000,
  // queued three times so the adopter picks the buff up at all three charges
  updateBuffs: () => { queueQTE(XLY_OUTRO); queueQTE(XLY_OUTRO); queueQTE(XLY_OUTRO); },
});
/** One laser beam — queued onto his own slot by XLY_OUTRO below, once per stack the incoming
 *  resonator's Basic casts consume. */
const CHAIN_RULE_FIELD = new ActionField("Xiangli Yao: Chain Rule");
const ACTION_OUTRO_COORD = xlyAction("Outro - Chain Rule (Laser)",
  { type: Type.Outro, bullets: [{ hitFrame: 0, mv: 23763 }], field: CHAIN_RULE_FIELD });

/* ------------------------------------------------------------------------------------ buffs */

/** Knowing (Inherent Skill): +5% Electro DMG Bonus a stack on casting Resonance Skill, up to 4,
 *  8s — held for his whole field window. */
const KNOWING = new Buff({
  name: "Inherent: Knowing", maxStacks: 4, duration: 60 * 8,
  stats: [[Stat.DmgBonus, 5, Attribute.Electro]], perStack: true,
});
const XLY_INHERENT_1 = new Inherent({
  name: "Inherent: Knowing",
  grants: [{ on: onGenre(Genre.Skill), buff: KNOWING }],
});

/** Focus (Inherent Skill): interruption resistance during Intuition — nothing to model. */
const XLY_INHERENT_2 = new Inherent({ name: "Inherent: Focus" });

/** Chain Rule — the outro handoff: 3 charges on the incoming resonator, each Basic cast of theirs
 *  consuming one to fire a laser on Xiangli Yao's own slot. Whatever's left is lost when they
 *  leave the field. */
const XLY_OUTRO: Buff = new Buff({
  field: CHAIN_RULE_FIELD,
  name: "Xiangli Yao: Outro", maxStacks: 3, duration: 60 * 8,
  updateBuffs: () => {
    if (casting(Genre.Basic)) { queueOn(XIANGLI_YAO_RESONATOR, ACTION_OUTRO_COORD); removeStack(XLY_OUTRO, 1); }
  },
});

// stat-tree bonus alone, its own piece of gear so it's independently identifiable from his kit
const XLY_TALENTS = new Talent({
  name: "Xiangli Yao: Talents",
  stats: [[Stat.CritDmg, 16], [Stat.BonusAtk, 11.9999997]],
});

const XIANGLI_YAO_RESONATOR = new Resonator({
  id: 1305,
  body: Body.MaleM,
  release: 1.25,
  name: "Xiangli Yao",
  matrix: matrix("Xiangli Yao", 25),
  talent: XLY_TALENTS,
  inherent1: XLY_INHERENT_1,
  inherent2: XLY_INHERENT_2,
  element: Attribute.Electro,
  weapon: WeaponType.Gauntlets,
  color: "#6b74e8",
  actions: [BA1, BA1.swapIn(), BA2, BA3, BA4, BA5, HA, MA, MA.swapIn(), DC, Skill, FSkill, Liberation, UBA1,
    UBA1.swapIn(), UBA2, UBA3, USkill, UForte, FBA, Intro, Outro],
  maxEnergy: 12500,
  maxForte1: 100,
  maxForte2: 5,

  stats: [[Stat.BaseHp, 10625], [Stat.BaseAtk, 425], [Stat.BaseDef, 1222.22]],
});

/* --------------------------------------------------------------------------------- sequences */

/** S1: six Convolution Matrices off every Law of Reigns. */
const XLY_S1 = new Sequence({
  name: "Xiangli Yao S1: Prodigy of Protégés",
  updateBuffs: () => { if (runningAction(UForte)) queue(ConvolutionMatrices); },
});

/** S2: +30% Crit. DMG for 8s off any Resonance Skill and off Cogitation Model — every visit opens
 *  on one, so it stands for his whole window and goes with his outro. */
const TRACES_OF_PREDECESSORS = new Buff({
  name: "Xiangli Yao S2: Traces of Predecessors",
  duration: 60 * 8,
  stats: [[Stat.CritDmg, 30]],
});
const XLY_S2 = new Sequence({
  name: "Xiangli Yao S2: Traces of Predecessors",
  updateBuffs: () => {
    if (casting(Genre.Skill) || runningAction(Liberation)) applyCurrent(TRACES_OF_PREDECESSORS, 1);
  },
});

/** Ruins of Ancient (S3): Cogitation Model leaves five charges, and Decipher, Deduction, Divergence
 *  and Law of Reigns each spend one for 63% more damage — "increases the DMG", not the multiplier,
 *  so a damage bonus. The Intuition window spends all five exactly (two Divergences, three Laws). */
const RUINS_OF_ANCIENT = new Buff({
  name: "Xiangli Yao S3: Ruins of Ancient", maxStacks: 5, duration: 60 * 24,
  applyStats: () => { if (runningAnyOf(RUINS_PAYS)) addStat(Stat.DmgBonus, 63); },
  afterAction: () => { if (runningAnyOf(RUINS_PAYS)) removeStack(RUINS_OF_ANCIENT, 1); },
});
const RUINS_PAYS = new Set<Action>([FSkill, Skill, USkill, UForte]);
const XLY_S3 = new Sequence({
  name: "Xiangli Yao S3: Ruins of Ancient",
  grants: [{ on: onAction(Liberation), buff: RUINS_OF_ANCIENT, stacks: 5 }],
});

/** S4: Cogitation Model hands the whole team +25% Resonance Liberation DMG Bonus for 30s. */
const VESSEL_OF_REBIRTH = new Buff({
  name: "Xiangli Yao S4: Vessel of Rebirth",
  duration: 60 * 30,
  stats: [[Stat.DmgBonus, 25, Type.Liberation]],
});
const XLY_S4 = new Sequence({
  name: "Xiangli Yao S4: Vessel of Rebirth",
  grants: [{ on: onAction(Liberation), buff: VESSEL_OF_REBIRTH, to: BuffTarget.Team }],
});

/** S5: Chain Rule's lasers at x3.22 and Cogitation Model at x2 — multiplicative, nanoka's own row
 *  for the Liberation (2932.11% against 1466.06%). The Outro carries no second row to read, so it
 *  is taken the same way its own sentence is written. */
const XLY_S5 = new Sequence({
  name: "Xiangli Yao S5: End of Stars",
  applyStats: () => {
    if (runningAction(ACTION_OUTRO_COORD)) addStat(Stat.MulMv, 222);
    if (runningAction(Liberation)) addStat(Stat.MulMv, 100);
  },
});

/** S6: Law of Reigns at x1.76 — multiplicative (168.48%/449.28% against 95.73%/255.28%) — and the
 *  Matrices with it, being a share of that same multiplier (89.86% against 51.06%). */
const XLY_S6 = new Sequence({
  name: "Xiangli Yao S6: Solace of the Ordinary",
  applyStats: () => {
    if (runningAction(UForte) || runningAction(ConvolutionMatrices)) addStat(Stat.MulMv, 76);
  },
});

const XLY_SEQUENCES = [XLY_S1, XLY_S2, XLY_S3, XLY_S4, XLY_S5, XLY_S6];

// Cogitation Model opens Intuition, whose three Law of Reigns each spend the 5 Performance Capacity
// the moves before them bank (Divergence 2 + Revamp 3, then the pivot combo 1+2+2, then Divergence
// and Revamp again). He's never the team's own lead, so this covers both opener and loop.

const UBA123 = new ActionGroup("Basic - Pivot: Impale 123", [UBA1, UBA2, UBA3]);

const XLY_ROTATION = new Rotation([
  Intro,
  Liberation,
  USkill, FBA, UForte,
  UBA123, UForte,
  USkill, FBA, UForte,
  NM_MEPHIS.insta(), Outro,
]);

/* ----------------------------------------------------------------------------------- loadout */

// his real 43311 build: resonator + talents + both Inherent Skills, weapon, mainslot echo,
// sonata pieces, mainstat/substat
export const XIANGLI_YAO = new Loadout({
  id: 13051,
  resonator: XIANGLI_YAO_RESONATOR,
  weapons: [IUNO_SIG, NEW_STD_GAUNTLET, VERITYS_HANDLE, ABYSS_SURGES, STONARD, AETHER_STRIKE],
  echoes: new Echoes({
    sets: [new EchoLoadout(NM_MEPHIS_MAINSLOT, VOID_THUNDER_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Electro3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Liberation, Substat.FlatAtk,
      Substat.Skill),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Liberation, Substat.FlatAtk,
      Substat.Skill, Substat.Basic),
  }),
  rotation: XLY_ROTATION,
  sequences: XLY_SEQUENCES,
});
