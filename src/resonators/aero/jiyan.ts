import { Stat, Attribute, WeaponType, Type, Subtype, Genre, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence, matrix } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { onAction, runningAction, casting, triggeredAction, isActive, onGenre, queueOn, queueQTE, applyCurrent, revokeCurrent, isHeld, removeStack, applyTeam, forte1, addGain, addStat, frozenStacks } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { SWAP, Action, Cooldown, SUCCESSFUL_DODGE } from "../../engine/def/action.js";
import { START_LAST } from "../../engine/def/markers.js";
import { ActionField } from "../../engine/def/field.js";
import { VERDANT_SUMMIT } from "../../weapons/broadblade.js";
import { NEW_STD_BRAUDBLADE, LUSTROUS_RAZOR } from "../../weapons/standard.js";
import { AUTUMNTRACE, AUREATE_ZENITH } from "../../weapons/battlepass.js";
import { NM_FEILIAN_BERINGAL_MAINSLOT, SIERRA_GALE_5PC, NM_FEILIAN_BERINGAL } from "../../echoes/jinzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { NM_KELPIE_MAINSLOT, WINDWARD_5PC } from "../../echoes/rinascita.js";
import { CARTETHYIA_RESONATOR } from "./cartethyia.js";
import { CIACCONA_RESONATOR } from "./ciaccona.js";
import { ROVER_AERO_RESONATOR } from "./rover_aero.js";

/* ----------------------------------------------------------------------------------- actions */

function jiyanAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Aero, scaling: Scaling.Atk, ...def });
}

// iris lists the Heavy and its Abyssal Slash as one 81f press (7 hits, 14 Resolve): split at the 6th hit
const HA = jiyanAction("Heavy - Lone Lance", { input: Input.BasicHold, animFrames: 44, castPriority: 2,
  node: Node.Normal, genre: Genre.Heavy, type: Type.Heavy, bullets: [
    { hitFrame: 14, mv: 2220, energy: 27, concerto: 55, offtune: 894, forte1: 2 },
    { hitFrame: 17, mv: 2220, energy: 27, concerto: 55, offtune: 894, forte1: 2 },
    { hitFrame: 24, mv: 2220, energy: 27, concerto: 55, offtune: 894, forte1: 2 },
    { hitFrame: 29, mv: 2220, energy: 27, concerto: 55, offtune: 894, forte1: 2 },
    { hitFrame: 40, mv: 2220, energy: 27, concerto: 55, offtune: 894, forte1: 2 },
    { hitFrame: 43, mv: 2220, energy: 27, concerto: 55, offtune: 894, forte1: 2 },
  ]});
/** Abyssal Slash, releasing Basic during the Heavy Attack. */
const HA3 = jiyanAction("Heavy - Abyssal Slash", { input: Input.BasicHold, after: [HA], animFrames: 37,
  castPriority: 2, node: Node.Normal, genre: Genre.Heavy, type: Type.Heavy,
  bullets: [{ hitFrame: 22, mv: 8171, energy: 102, concerto: 205, offtune: 3288, forte1: 2 }] });

const MA = jiyanAction("Mid-air - Lone Lance Plunge", { input: Input.Basic, castPosition: Position.Midair,
  endPosition: Position.Grounded, animFrames: 50, castPriority: 6, node: Node.Normal, genre: Genre.Basic,
  type: Type.Basic, bullets: [{ hitFrame: 41, mv: 12326, energy: 51, concerto: 100, offtune: 4960, forte1: 7 }] });
const MA2 = jiyanAction("Mid-air - Lone Lance Plunge (Follow-Up)", { input: Input.Basic, after: [MA], animFrames: 53,
  castPriority: 2, node: Node.Normal, genre: Genre.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 29, mv: 15566, energy: 195, concerto: 391, offtune: 6264, forte1: 5 }] });
const DC = jiyanAction("Dodge Counter - Lone Lance", { inputPriority: 10, input: Input.Basic, after: [SUCCESSFUL_DODGE],
  animFrames: 44,
  animPriority: { 0: 2, 40: 2 }, castPriority: 2, node: Node.Normal, genre: Genre.DodgeCounter, type: Type.Basic,
  bullets: [
    { hitFrame: 14, mv: 12584, energy: 158, concerto: 166, offtune: 2664, forte1: 4 },
    { hitFrame: 31, mv: 12584, energy: 158, concerto: 166, offtune: 2664, forte1: 4 },
  ]});

/** Qingloong Mode itself, opened by Prelude for 10s — what Windqueller reads to know its +20% is
 *  free, and what every Lance of Qingloong requires. Hidden: the mode is the lances on screen. */
const QINGLOONG_MODE = new Buff({ duration: 60 * 10 });

// --- basics, heavies, mid-air, dodge counter (Lone Lance): iris gives each press's Resolve, shared out evenly per hit
const BA1 = jiyanAction("Basic - Lone Lance 1", { input: Input.Basic, castPosition: Position.Grounded,
  lacks: QINGLOONG_MODE, animFrames: 24, castPriority: 2, node: Node.Normal, genre: Genre.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 12, mv: 7316, energy: 92, concerto: 184, offtune: 2944, forte1: 1 }] });
const BA2 = jiyanAction("Basic - Lone Lance 2", { input: Input.Basic, inputPriority: 1, after: [BA1], animFrames: 17,
  castPriority: 2, bullets: [{ hitFrame: 5, mv: 4373, energy: 55, concerto: 110, offtune: 1760, forte1: 1 }],
  node: Node.Normal, genre: Genre.Basic, type: Type.Basic});
// the Stage 2 a grounded swap-in opens on: the same hit, a longer animation (iriscalcs' own entry)
const BA2_SWAPIN = BA2.variant(BA2.name, { input: Input.SwapIn, inputPriority: 0, castPosition: Position.Grounded,
  lacks: QINGLOONG_MODE, animFrames: 26,
  bullets: [{ hitFrame: 12, mv: 4373, energy: 55, concerto: 110, offtune: 1760, forte1: 1 }] });
BA2_SWAPIN.formOf = BA2;
const BA3 = jiyanAction("Basic - Lone Lance 3", { input: Input.Basic, inputPriority: 1, after: [BA2], animFrames: 55,
  castPriority: 2, node: Node.Normal, genre: Genre.Basic, type: Type.Basic, bullets: [
    { hitFrame: 14, mv: 3638, energy: 45, concerto: 91, offtune: 1464, forte1: 1 },
    { hitFrame: 23, commitFrame: 14, mv: 3638, energy: 45, concerto: 91, offtune: 1464, forte1: 1 },
    { hitFrame: 32, mv: 3638, energy: 45, concerto: 91, offtune: 1464, forte1: 1 },
    { hitFrame: 39, commitFrame: 32, mv: 3638, energy: 45, concerto: 91, offtune: 1464, forte1: 1 },
    { hitFrame: 44, commitFrame: 32, mv: 3638, energy: 45, concerto: 91, offtune: 1464, forte1: 1 },
  ]});
const BA4 = jiyanAction("Basic - Lone Lance 4", { input: Input.Basic, inputPriority: 1, after: [BA3], animFrames: 44,
  castPriority: 2, node: Node.Normal, genre: Genre.Basic, type: Type.Basic, bullets: [
    { hitFrame: 14, mv: 6620, energy: 83, concerto: 166, offtune: 2664, forte1: 2 },
    { hitFrame: 31, mv: 6620, energy: 83, concerto: 166, offtune: 2664, forte1: 2 },
  ]});
// 20 Resolve over 9 hits: 2 a light hit and 3 a heavy one, the only whole split (iris has no per-hit forte)
const BA5 = jiyanAction("Basic - Lone Lance 5", { input: Input.Basic, inputPriority: 1, after: [BA4, DC],
  animFrames: 105, castPriority: 2, node: Node.Normal, genre: Genre.Basic, type: Type.Basic, bullets: [
    { hitFrame: 20, mv: 2360, energy: 29, concerto: 59, offtune: 950, forte1: 2 },
    { hitFrame: 32, commitFrame: 23, mv: 2360, energy: 29, concerto: 59, offtune: 950, forte1: 2 },
    { hitFrame: 34, commitFrame: 23, mv: 2360, energy: 29, concerto: 59, offtune: 950, forte1: 2 },
    { hitFrame: 36, commitFrame: 23, mv: 2360, energy: 29, concerto: 59, offtune: 950, forte1: 2 },
    { hitFrame: 42, commitFrame: 23, mv: 2360, energy: 29, concerto: 59, offtune: 950, forte1: 2 },
    { hitFrame: 47, commitFrame: 23, mv: 2360, energy: 29, concerto: 59, offtune: 950, forte1: 2 },
    { hitFrame: 62, mv: 2360, energy: 29, concerto: 59, offtune: 950, forte1: 2 },
    { hitFrame: 77, mv: 15345, energy: 192, concerto: 385, offtune: 6175, forte1: 3 },
    { hitFrame: 88, mv: 15345, energy: 192, concerto: 385, offtune: 6175, forte1: 3 },
  ]});
/** Held through a Windqueller that bought its +20% with Resolve. */
const WINDQUELLER_BOUGHT = new Buff({});

/** Windqueller, one action for its three faces. Qingloong at War (Forte Circuit): +20% DMG free
 *  inside the mode; outside it, bought with 30 Resolve when he holds that many (15 at S1, which
 *  cuts the cost), and neither below that — the plain cast. The gauge is read here before the
 *  spend lands, so it is the bar he cast on that decides. */
// S1 "can be used 1 more time": a second charge on the 7s cooldown
const SKILL_CD = new Cooldown({ frames: 60 * 7, charges: () => (isHeld(JY_S1) ? 2 : 1) });
const Skill = jiyanAction("Skill - Windqueller", {
  input: Input.Skill, animFrames: 49, animPriority: { 0: 4, 38: 2 }, castPriority: 4, cooldown: SKILL_CD,
  node: Node.Skill, genre: Genre.Skill, type: Type.Skill, bullets: [
    { hitFrame: 18, mv: 10636, energy: 225, offtune: 1620 },
    { hitFrame: 26, commitFrame: 18, mv: 10636, energy: 225, offtune: 1620 },
    { hitFrame: 33, commitFrame: 18, mv: 10636, energy: 225, offtune: 1620 },
    { hitFrame: 40, commitFrame: 18, mv: 10636, energy: 225, offtune: 1620 },
  ], castConcerto: 1600,
  updateBuffs: () => {
    if (isHeld(QINGLOONG_MODE)) return;
    const cost = isHeld(JY_S1) ? 15 : 30;
    if (forte1() < cost) return;
    addGain({ forte1: -cost });
    applyCurrent(WINDQUELLER_BOUGHT, 1);
  },
  applyStats: () => { if (isHeld(QINGLOONG_MODE) || isHeld(WINDQUELLER_BOUGHT)) addStat(Stat.DmgBonus, 20); },
  afterAction: () => revokeCurrent(WINDQUELLER_BOUGHT),
});
/** Banner of Triumph, the mid-air attack after a mid-air Windqueller (Windborne Strike, the other way in, is
 *  not modelled: iris has no frames for it). */
const MA3 = jiyanAction("Basic - Banner of Triumph", { input: Input.Basic, after: [Skill],
  castPosition: Position.Midair, animFrames: 30, castPriority: 6, node: Node.Normal, genre: Genre.Basic,
    type: Type.Basic,
  bullets: [{ hitFrame: 20, mv: 7952, energy: 100, concerto: 200, offtune: 3200, forte1: 3 }] });

const LIBERATION_CD = new Cooldown({ frames: 60 * 16 });
/** Emerald Storm - Prelude: no damage of its own, just opens Qingloong Mode. */
const Liberation = jiyanAction("Liberation - Emerald Storm: Prelude", {
  input: Input.Liberation, animFrames: 132, animPriority: { 0: 10, 131: 2 }, timestop: [0, 110], motionStop: [0, 115],
  castPriority: 10, cooldown: LIBERATION_CD,
  node: Node.Liberation, genre: Genre.Liberation, castEnergy: -12500,
  updateBuffs: () => applyCurrent(QINGLOONG_MODE, 1),
});
/** Emerald Storm - Finale: the Liberation press at 30+ Resolve, spending 30 — considered Heavy Attack DMG. */
// the same Liberation as Prelude otherwise: its cost, cooldown and Qingloong Mode
const Finale = jiyanAction("Liberation - Emerald Storm: Finale", { input: Input.Liberation, inputPriority: 1,
  minForte1: 30, animFrames: 175, animPriority: { 0: 10, 175: 2 }, timestop: [0, 176], motionStop: [0, 150],
  castPriority: 10, cooldown: LIBERATION_CD, node: Node.Liberation, genre: Genre.Liberation, type: Type.Heavy,
    bullets: [
    { hitFrame: 119, mv: 14291, offtune: 21504 },
    { hitFrame: 134, mv: 14291, offtune: 21504 },
    { hitFrame: 147, mv: 42873, offtune: 64512 },
  ], castForte1: -30, castEnergy: -12500,
  updateBuffs: () => applyCurrent(QINGLOONG_MODE, 1),
});

// Lance of Qingloong, the mode's own three-stage Heavy Attack — 8 hits a stage
const Lance1 = jiyanAction("Heavy - Lance of Qingloong 1", { input: Input.BasicHold, inputPriority: 1,
  castPosition: Position.Grounded, holds: QINGLOONG_MODE, animFrames: 93, castPriority: 2, node: Node.Liberation,
  genre: Genre.Heavy, type: Type.Heavy, bullets: [
    { hitFrame: 2, mv: 6552, energy: 47, concerto: 95, offtune: 1534 },
    { hitFrame: 11, commitFrame: 2, mv: 6552, energy: 47, concerto: 95, offtune: 1534 },
    { hitFrame: 28, mv: 6552, energy: 47, concerto: 95, offtune: 1534 },
    { hitFrame: 37, commitFrame: 28, mv: 6552, energy: 47, concerto: 95, offtune: 1534 },
    { hitFrame: 58, mv: 6552, energy: 47, concerto: 95, offtune: 1534 },
    { hitFrame: 66, commitFrame: 58, mv: 6552, energy: 47, concerto: 95, offtune: 1534 },
    { hitFrame: 73, commitFrame: 58, mv: 6552, energy: 47, concerto: 95, offtune: 1534 },
    { hitFrame: 80, commitFrame: 58, mv: 6552, energy: 47, concerto: 95, offtune: 1534 },
  ]});
const Lance2 = jiyanAction("Heavy - Lance of Qingloong 2", { input: Input.BasicHold, inputPriority: 2, after: [Lance1],
  holds: QINGLOONG_MODE, animFrames: 87, castPriority: 2, node: Node.Liberation, genre: Genre.Heavy, type: Type.Heavy,
  bullets: [
    { hitFrame: 7, mv: 6155, energy: 45, concerto: 90, offtune: 1441 },
    { hitFrame: 16, commitFrame: 7, mv: 6155, energy: 45, concerto: 90, offtune: 1441 },
    { hitFrame: 29, mv: 6155, energy: 45, concerto: 90, offtune: 1441 },
    { hitFrame: 38, commitFrame: 29, mv: 6155, energy: 45, concerto: 90, offtune: 1441 },
    { hitFrame: 67, mv: 6155, energy: 45, concerto: 90, offtune: 1441 },
    { hitFrame: 74, commitFrame: 67, mv: 6155, energy: 45, concerto: 90, offtune: 1441 },
    { hitFrame: 79, commitFrame: 67, mv: 6155, energy: 45, concerto: 90, offtune: 1441 },
    { hitFrame: 85, commitFrame: 67, mv: 6155, energy: 45, concerto: 90, offtune: 1441 },
  ]});
const Lance3 = jiyanAction("Heavy - Lance of Qingloong 3", { input: Input.BasicHold, inputPriority: 2, after: [Lance2],
  holds: QINGLOONG_MODE, animFrames: 94, castPriority: 2, node: Node.Liberation, genre: Genre.Heavy, type: Type.Heavy,
  bullets: [
    { hitFrame: 4, mv: 6676, energy: 48, concerto: 97, offtune: 1563 },
    { hitFrame: 13, commitFrame: 4, mv: 6676, energy: 48, concerto: 97, offtune: 1563 },
    { hitFrame: 30, mv: 6676, energy: 48, concerto: 97, offtune: 1563 },
    { hitFrame: 39, commitFrame: 30, mv: 6676, energy: 48, concerto: 97, offtune: 1563 },
    { hitFrame: 62, mv: 6676, energy: 48, concerto: 97, offtune: 1563 },
    { hitFrame: 69, commitFrame: 62, mv: 6676, energy: 48, concerto: 97, offtune: 1563 },
    { hitFrame: 74, commitFrame: 62, mv: 6676, energy: 48, concerto: 97, offtune: 1563 },
    { hitFrame: 80, commitFrame: 62, mv: 6676, energy: 48, concerto: 97, offtune: 1563 },
  ]});

const Intro = jiyanAction("Intro - Tactical Strike", { input: Input.Intro, endPosition: Position.Grounded,
  animFrames: 52, animPriority: { 0: 11, 52: 2 }, castPriority: 11, blocks: { swap: 41 }, motionStop: [0, 42],
  bullets: [{ hitFrame: 43, mv: 19881, energy: 1000, offtune: 7416, forte1: 30 }], node: Node.Intro,
  genre: Genre.Intro, type: Type.Intro});
/** Discipline: no damage of its own, just the handoff — its lances are ACTION_OUTRO_COORD. */
const Outro = jiyanAction("Outro - Discipline", {
  genre: Genre.Outro, input: Input.SwapOut, minConcerto: 10000, castConcerto: -10000,
  // queued twice so the adopter picks the buff up at both charges
  updateBuffs: () => { queueQTE(JIYAN_OUTRO); queueQTE(JIYAN_OUTRO); },
});
/** One coordinated lance strike — queued onto his own slot by JIYAN_OUTRO below, once per stack
 *  the incoming resonator's Heavy casts consume. */
const DISCIPLINE_FIELD = new ActionField("Jiyan: Discipline");
const ACTION_OUTRO_COORD = jiyanAction("Outro - Discipline (Coordinated Lance)",
  { type: Type.Outro, subtype: Subtype.Coordinated, bullets: [{ hitFrame: 0, mv: 31340 }], field: DISCIPLINE_FIELD });

/* ------------------------------------------------------------------------------------ buffs */

/** Heavenly Balance (Inherent Skill): +10% ATK for 15s after his Intro. */
const HEAVENLY_BALANCE = new Buff({
  name: "Inherent: Heavenly Balance",
  duration: 60 * 15,
  stats: [[Stat.BonusAtk, 10]],
});
const JY_INHERENT_1 = new Inherent({
  name: "Inherent: Heavenly Balance",
  grants: [{ on: onGenre(Genre.Intro), buff: HEAVENLY_BALANCE }],
});

/** Tempest Taming (Inherent Skill): +12% Crit DMG for 8s on hit — held for his whole field
 *  window. */
const TEMPEST_TAMING = new Buff({
  name: "Inherent: Tempest Taming",
  duration: 60 * 8,
  stats: [[Stat.CritDmg, 12]],
});
const JY_INHERENT_2 = new Inherent({
  name: "Inherent: Tempest Taming",
  // a real on-field press: not a queued follow-up, a status rung or the shared Tune Break, all of
  // which are active casts on his slot but not him swinging again
  afterAction: () => { if (!triggeredAction() && isActive()) applyCurrent(TEMPEST_TAMING, 1); },
});

/** Discipline — the outro handoff: 2 charges on the incoming resonator, each Heavy cast of theirs
 *  consuming one to fire a coordinated lance on Jiyan's own slot. Whatever's left is lost when
 *  they leave the field. */
const JIYAN_OUTRO: Buff = new Buff({
  field: DISCIPLINE_FIELD,
  name: "Jiyan: Outro", maxStacks: 2, duration: 60 * 8,
  updateBuffs: () => {
    if (casting(Genre.Heavy)) { queueOn(JIYAN_RESONATOR, ACTION_OUTRO_COORD); removeStack(JIYAN_OUTRO, 1); }
  },
});

// stat-tree bonus alone, its own piece of gear so it's independently identifiable from his kit
const JIYAN_TALENTS = new Talent({
  name: "Jiyan: Talents",
  stats: [[Stat.CritRate, 8], [Stat.BonusAtk, 11.9999997]],
});

// Discipline's 1s trigger ICD is not modelled
const JIYAN_RESONATOR = new Resonator({
  id: 1404,
  body: Body.MaleXL,
  release: 1.0,
  name: "Jiyan",
  matrix: matrix("Jiyan", 25),
  talent: JIYAN_TALENTS,
  inherent1: JY_INHERENT_1,
  inherent2: JY_INHERENT_2,
  element: Attribute.Aero,
  weapon: WeaponType.Broadblade,
  color: "#4fc98f",
  actions: [BA1, BA2, BA2_SWAPIN, BA3, BA4, BA5, HA, HA3, MA, MA.swapIn(), MA2, MA3, DC, Skill, Liberation,
    Finale, Lance1, Lance1.swapIn(), Lance2, Lance3, Intro, Outro],
  maxEnergy: 12500,
  maxForte1: 60,

  stats: [[Stat.BaseHp, 10487.5], [Stat.BaseAtk, 437.5], [Stat.BaseDef, 1185.5534]],
});

// Intro banks the 30 Resolve the Liberation press spends on Finale; the lances ride the mode with
// the free in-mode Windqueller, and the closing Windqueller falls past the mode, buying its boost
// only off S2's extra Resolve. He's never the team's own lead, so this covers both opener and loop.

/* --------------------------------------------------------------------------------- sequences */

/** S1: Windqueller holds a second charge and its Resolve cost drops to 15, which the Skill itself
 *  reads off this being held. */
const JY_S1 = new Sequence({ name: "Jiyan S1: Benevolence" });

/** S2: Tactical Strike banks 30 more Resolve and +28% ATK for 15s, so until he leaves the field. */
const VERSATILITY = new Buff({
  name: "Jiyan S2: Versatility",
  duration: 60 * 15,
  stats: [[Stat.BonusAtk, 28]],
});
const JY_S2 = new Sequence({
  name: "Jiyan S2: Versatility",
  updateBuffs: () => { if (runningAction(Intro)) addGain({ forte1: 30 }); },
  grants: [{ on: onAction(Intro), buff: VERSATILITY }],
});

/** S3: +16% Crit. Rate and +32% Crit. DMG for 8s off Windqueller, either Emerald Storm or Tactical
 *  Strike — the Intro grants it first and the lances refresh nothing, but Windqueller lands inside
 *  the mode, so it holds for his whole field window and goes with his Outro. */
const SPECTATION = new Buff({
  name: "Jiyan S3: Spectation",
  duration: 60 * 8,
  stats: [[Stat.CritRate, 16], [Stat.CritDmg, 32]],
});
const JY_S3 = new Sequence({
  name: "Jiyan S3: Spectation",
  updateBuffs: () => {
    if (runningAction(Skill) || runningAction(Liberation) || runningAction(Finale) || runningAction(Intro))
      applyCurrent(SPECTATION, 1);
  },
});

/** S4: +25% Heavy Attack DMG Bonus to the team off either Emerald Storm, 30s — permanent. */
const PRUDENCE = new Buff({
  name: "Jiyan S4: Prudence",
  duration: 60 * 30,
  stats: [[Stat.DmgBonus, 25, Type.Heavy]],
});
const JY_S4 = new Sequence({
  name: "Jiyan S4: Prudence",
  updateBuffs: () => { if (runningAction(Liberation) || runningAction(Finale)) applyTeam(PRUDENCE, 1); },
});

/** S5: Discipline's lances hit for +120% of their multiplier, and every hit of his is +3% ATK a
 *  stack up to 15 — maxed outright by Tactical Strike, so the full 45% for his whole window. */
const RESOLUTION = new Buff({
  name: "Jiyan S5: Resolution", maxStacks: 15, duration: 60 * 8,
  stats: [[Stat.BonusAtk, 3]], perStack: true,
});
const JY_S5 = new Sequence({
  name: "Jiyan S5: Resolution",
  applyStats: () => { if (runningAction(ACTION_OUTRO_COORD)) addStat(Stat.MulMv, 120); },
  updateBuffs: () => { if (runningAction(Intro)) applyCurrent(RESOLUTION, 15); },
  afterAction: () => {
    if (!runningAction(Intro) && !triggeredAction() && isActive()) applyCurrent(RESOLUTION, 1);
  },
});

/** S6: a Momentum stack off every Heavy, Tactical Strike or Windqueller, two at most; Finale spends
 *  them all for +120% of its multiplier each. Prelude fires Finale straight off the Intro's one
 *  stack here — a Heavy ahead of the Liberation would bank the second. */
const MOMENTUM = new Buff({
  name: "Jiyan S6: Momentum", maxStacks: 2,
  applyStats: () => { if (runningAction(Finale)) addStat(Stat.MulMv, 120 * frozenStacks()); },
  afterAction: () => { if (runningAction(Finale)) revokeCurrent(MOMENTUM); },
});
const JY_S6 = new Sequence({
  name: "Jiyan S6: Fortitude",
  updateBuffs: () => {
    if (casting(Genre.Heavy) || runningAction(Intro) || runningAction(Skill)) applyCurrent(MOMENTUM, 1);
  },
});

const JY_SEQUENCES = [JY_S1, JY_S2, JY_S3, JY_S4, JY_S5, JY_S6];

const JY_ROTATION = new Rotation([
  START_LAST, BA1.insta(), Skill.insta(), SWAP,

  Intro, NM_FEILIAN_BERINGAL,
  Finale,
  Lance1, Skill,
  Lance1.dash(),
  Lance1.dash(),
  Lance1.dash(),
  Lance1.dash(),
  Lance1.dash(),
  Lance1,
  Skill.insta(), Outro,
]);

const JY_ROTATION_S6 = new Rotation([
  START_LAST, BA1.insta(), Skill.insta(), SWAP,

  Intro, NM_FEILIAN_BERINGAL,
  Finale,
  Lance1, Skill,
  Lance1.dash(),
  Lance1.dash(),
  Lance1.dash(),
  Lance1.dash(),
  Lance1.dash(),
  Lance1,
  Skill.insta(), Outro,
]);

/* ----------------------------------------------------------------------------------- loadout */

// his real 43311 build: resonator + talents + both Inherent Skills, weapon, mainslot echo,
// sonata pieces, mainstat/substat
export const JIYAN = new Loadout({
  id: 14041,
  resonator: JIYAN_RESONATOR,
  weapons: [VERDANT_SUMMIT, NEW_STD_BRAUDBLADE, LUSTROUS_RAZOR, AUTUMNTRACE, AUREATE_ZENITH],
  echoes: new Echoes({
    sets: [new EchoLoadout(NM_FEILIAN_BERINGAL_MAINSLOT, SIERRA_GALE_5PC),
      // Windward's 5pc needs Aero Erosion on the target, which only these three inflict
      new EchoLoadout(NM_KELPIE_MAINSLOT, WINDWARD_5PC).requires(CARTETHYIA_RESONATOR, CIACCONA_RESONATOR,
        ROVER_AERO_RESONATOR),],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Aero3, Mainstat.ATK1),
    substats: substats(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Heavy, Substat.FlatAtk,
      Substat.Skill),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Heavy, Substat.FlatAtk,
      Substat.Skill, Substat.Basic),
  }),
  rotation: { 0: JY_ROTATION, 6: JY_ROTATION_S6 },
  sequences: JY_SEQUENCES,
});
