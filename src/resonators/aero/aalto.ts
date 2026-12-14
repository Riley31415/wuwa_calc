import { Rarity, Stat, Attribute, WeaponType, Type, Genre, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { isType, onAction, runningAction, queue, queueQTE, applyCurrent, revokeCurrent, isHeld, forte1, addGain, addStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { Action, ActionGroup, Cooldown, DEFAULT_DASH, SUCCESSFUL_DODGE, SWAP } from "../../engine/def/action.js";
import { DODGE_LACKS } from "../../engine/def/dodge.js";
import { STATIC_MIST } from "../../weapons/standard.js";
import { HERON_MAINSLOT, MOONLIT_CLOUDS_5PC, HERON } from "../../echoes/jinzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { START } from "../../engine/def/markers.js";

/* ----------------------------------------------------------------------------------- actions */

function aaltoAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Aero, scaling: Scaling.Atk, ...def });
}

// a Basic or Mid-air hit passing through Mist banks 1 Mist Drop; S3 adds two shots at 25% of it each
function throughMist(name: string, mv: number): () => void {
  const extra = aaltoAction(`${name} (S3 Hazey Transition)`, { node: Node.Normal, type: Type.Basic,
    bullets: [{ hitFrame: 0, mv }] });
  return () => {
    if (!isHeld(MIST) && !isHeld(MIST_SPREAD)) return;
    addGain({ forte1: 1 });
    if (!isHeld(AA_S3)) return;
    queue(extra);
    queue(extra);
  };
}

const BA1_MIST = throughMist("Basic - Half Truths 1", 796);
const BA1 = aaltoAction("Basic - Half Truths 1", { input: Input.Basic, castPosition: Position.Grounded,
  animFrames: 20, castPriority: 2, node: Node.Normal, genre: Genre.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 12, mv: 3181, energy: 50, concerto: 160, offtune: 1840, updateDebuffs: BA1_MIST }]});
const BA2_MIST = throughMist("Basic - Half Truths 2", 1326);
const BA2 = aaltoAction("Basic - Half Truths 2", { input: Input.Basic, inputPriority: 1, after: [BA1],
  animFrames: 22, castPriority: 2, node: Node.Normal, genre: Genre.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 11, mv: 5302, energy: 83, concerto: 266, offtune: 3067, updateDebuffs: BA2_MIST }]});
const BA3_MIST = throughMist("Basic - Half Truths 3", 1193);
const BA3 = aaltoAction("Basic - Half Truths 3", { input: Input.Basic, inputPriority: 1, after: [BA2],
  animFrames: 38, castPriority: 2, node: Node.Normal, genre: Genre.Basic, type: Type.Basic, bullets: [
    { hitFrame: 15, mv: 4772, energy: 75, concerto: 240, offtune: 2760, updateDebuffs: BA3_MIST },
    { hitFrame: 26, mv: 4772, energy: 75, concerto: 240, offtune: 2760, updateDebuffs: BA3_MIST },
  ]});
// its last shot spreads Mist forward for 1.5s, after its own hits have read what stood
const BA4_MIST = throughMist("Basic - Half Truths 4", 1260);
const BA4 = aaltoAction("Basic - Half Truths 4", { input: Input.Basic, inputPriority: 1, after: [BA3],
  animFrames: 48, castPriority: 2, node: Node.Normal, genre: Genre.Basic, type: Type.Basic, bullets: [
    { hitFrame: 17, mv: 5037, energy: 79, concerto: 253, offtune: 2914, updateDebuffs: BA4_MIST },
    { hitFrame: 26, mv: 5037, energy: 79, concerto: 253, offtune: 2914, updateDebuffs: () => {
      BA4_MIST();
      applyCurrent(MIST_SPREAD, 1);
    } },
  ]});
const BA5_MIST = throughMist("Basic - Half Truths 5", 4494);
const BA5 = aaltoAction("Basic - Half Truths 5", { input: Input.Basic, inputPriority: 1, after: [BA4],
  animFrames: 47, castPriority: 2, node: Node.Normal, genre: Genre.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 12, mv: 17973, energy: 282, concerto: 904, offtune: 10396, updateDebuffs: BA5_MIST }]});

// the Fully Charged Aimed Shot; the uncharged Aimed Shot (35.79%) differs only by how long it is held.
// PLACEHOLDER FRAMES: iriscalcs has no Heavy (docs/resonators.md # beta kits)
const HA = aaltoAction("Heavy - Half Truths (Charged)", { input: Input.BasicHold, animFrames: 60, castPriority: 2,
  node: Node.Normal, genre: Genre.Heavy, type: Type.Heavy,
  bullets: [{ hitFrame: 60, mv: 8052, energy: 300, concerto: 324 }]});
const MA_MIST = throughMist("Mid-air - Half Truths", 1492);
// a volley of four pairs, its shots the game's Resonance Skill DMG entries (iriscalcs' "Mid-air Attack + Mist Bullet")
const MA_SHOT = { mv: 5965, energy: 200, offtune: 3450, updateDebuffs: MA_MIST };
const MA = aaltoAction("Mid-air - Half Truths", { input: Input.Basic, castPosition: Position.Midair,
  animFrames: 65, castPriority: 4, node: Node.Normal, genre: Genre.Basic, type: Type.Skill, bullets: [
    { hitFrame: 12, ...MA_SHOT }, { hitFrame: 12, ...MA_SHOT },
    { hitFrame: 32, ...MA_SHOT }, { hitFrame: 32, ...MA_SHOT },
    { hitFrame: 44, ...MA_SHOT }, { hitFrame: 44, ...MA_SHOT },
    { hitFrame: 58, ...MA_SHOT }, { hitFrame: 58, ...MA_SHOT },
  ]});
// deals Basic Attack DMG, and the game has it pass through Mist like one (its own S3 rows)
const DC_MIST = throughMist("Dodge Counter - Half Truths", 5353);
const DC = aaltoAction("Dodge Counter - Half Truths", { inputPriority: 10, input: Input.Basic,
  after: [SUCCESSFUL_DODGE],
  animFrames: 45, castPriority: 5, node: Node.Normal, genre: Genre.DodgeCounter, type: Type.Basic,
  bullets: [{ hitFrame: 12, mv: 21412, energy: 245, concerto: 381, offtune: 12386, updateDebuffs: DC_MIST }]});

// the Mist Avatar's 6 Mist Bullets, the avatar's own shots, landing after his animation ends
const AVATAR_BULLET = { hitFrame: 63, commitFrame: 1, mv: 5965, energy: 200, concerto: 150, offtune: 3450 };
const Skill = aaltoAction("Skill - Shift Trick", {
  input: Input.Skill, animFrames: 30, castPriority: 5,
    cooldown: new Cooldown({ frames: () => (isHeld(AA_S1) ? 60 * 6 : 60 * 10) }),
  node: Node.Skill, genre: Genre.Skill, type: Type.Skill, bullets: [
    AVATAR_BULLET, AVATAR_BULLET, AVATAR_BULLET, AVATAR_BULLET, AVATAR_BULLET, AVATAR_BULLET,
  ], castConcerto: 1500,
  updateBuffs: () => {
    applyCurrent(MIST, 1);
    applyCurrent(MIST_AVATAR, 1);
  },
});

const Liberation = aaltoAction("Liberation - Flower in the Mist", {
  input: Input.Liberation, animFrames: 91, castPriority: 10, timestop: [0, 79], motionStop: [0, 79],
    cooldown: 60 * 20,
  node: Node.Liberation, genre: Genre.Liberation, type: Type.Liberation,
    bullets: [{ hitFrame: 74, mv: 39762, offtune: 23000 }], castEnergy: -15000,
  updateBuffs: () => applyCurrent(GATE, 1),
});

// the Skill's Mist has no duration row: it is assumed to stand as long as the Mist Avatar does
const MIST = new Buff({ name: "Aalto: Mist", duration: 60 * 8 });
const MIST_SPREAD = new Buff({ name: "Aalto: Mist (Basic Attack 4)", duration: 90 });
/** The Mist Avatar, taunting the target while it stands. */
const MIST_AVATAR = new Buff({ name: "Aalto: Mist Avatar", duration: 60 * 8 });

/** Gate of Quandary: his bullets through it gain 10% ATK — every hit of his but the Liberation's own. */
const GATE = new Buff({
  name: "Aalto: Gate of Quandary",
  duration: 60 * 10,
  applyStats: () => { if (!runningAction(Liberation)) addStat(Stat.BonusAtk, 10); },
});

/** One Mist Bullet of the Mistcloak Dash: Resonance Skill DMG, one per Mist Drop it consumes. PLACEHOLDER FRAMES */
const MIST_BULLET = aaltoAction("Forte - Mist Bullet", { node: Node.Forte, type: Type.Skill,
  bullets: [{ hitFrame: 20, mv: 5965, energy: 100, concerto: 150, offtune: 3450 }]});
// any dodge made in Mist or through the Gate of Quandary: every Mist Drop held becomes a Mist Bullet
const MistcloakDash = DEFAULT_DASH.variant("Forte Dash - Mistcloak Dash", { inputPriority: 0, holds: MIST,
  lacks: DODGE_LACKS, node: Node.Forte, resetForte1: true,
  updateBuffs: () => {
    for (let n = Math.min(6, forte1()); n > 0; n--) queue(MIST_BULLET);
  },
});
const MistcloakSpread = MistcloakDash.variant(MistcloakDash.name, { inputPriority: 1, holds: MIST_SPREAD,
  lacks: DODGE_LACKS });
MistcloakSpread.formOf = MistcloakDash;
const MistcloakGate = MistcloakDash.variant(MistcloakDash.name, { inputPriority: 2, holds: GATE, lacks: DODGE_LACKS });
MistcloakGate.formOf = MistcloakDash;

const Intro = aaltoAction("Intro - Feint Shot", { input: Input.Intro, endPosition: Position.Grounded,
  animFrames: 65, blocks: { swap: 61 }, castPriority: 11, motionStop: [0, 35], node: Node.Intro, genre: Genre.Intro,
  type: Type.Intro, bullets: [
    { hitFrame: 43, mv: 6627, offtune: 3834 },
    { hitFrame: 52, mv: 6627, energy: 1000, offtune: 3834 },
    { hitFrame: 63, mv: 6627, offtune: 3834 },
  ]});
const Outro = aaltoAction("Outro - Dissolving Mist", {
  animFrames: 0,
  genre: Genre.Outro, input: Input.SwapOut, minConcerto: 10000, castConcerto: -10000,
  updateBuffs: () => queueQTE(DISSOLVING_MIST),
});

/* ------------------------------------------------------------------------------------ buffs */

/** Dissolving Mist (Outro): the incoming Resonator's Aero DMG Amplified by 23% for 14s or until swapped out. */
const DISSOLVING_MIST = new Buff({
  name: "Aalto: Outro",
  duration: 60 * 14,
  stats: [[Stat.Amp, 23, Attribute.Aero]],
  lostOnSwap: true,
});

const PERFECT_PERFORMANCE_CD = new Buff({ name: "Inherent: Perfect Performance (cooldown)", duration: 60 * 30 });
const PERFECT_SHOT = new Buff({ name: "Inherent: Perfect Performance", stats: [[Stat.CritRate, 100]] });
/** Perfect Performance (Inherent Skill): his Heavy Attack always crits, once every 30s. */
const AA_INHERENT_1 = new Inherent({
  name: "Inherent: Perfect Performance",
  updateDebuffs: () => {
    if (!isType(Type.Heavy) || isHeld(PERFECT_PERFORMANCE_CD)) return;
    applyCurrent(PERFECT_PERFORMANCE_CD, 1);
    applyCurrent(PERFECT_SHOT, 1);
  },
  afterHit: () => revokeCurrent(PERFECT_SHOT),
});
/** Mid-game Break (Inherent Skill): STA recovery in Mistcloak Dash — no stat. */
const AA_INHERENT_2 = new Inherent({ name: "Inherent: Mid-game Break" });

const S5_AERO = new Buff({
  name: "Aalto S5: Applause of the Lost",
  duration: 60 * 6,
  stats: [[Stat.DmgBonus, 25, Attribute.Aero]],
});

/* -------------------------------------------------------------------------------- sequences */

/** S1: Shift Trick's cooldown 4s shorter (read by its Cooldown). */
const AA_S1 = new Sequence({ name: "Aalto S1: Trickster's Opening Show" });

/** S2: +15% ATK on targets the Mist Avatar taunts; the avatar's HP is no stat. */
const AA_S2 = new Sequence({
  name: "Aalto S2: Mistweaver's Debut",
  applyStats: () => { if (isHeld(MIST_AVATAR)) addStat(Stat.BonusAtk, 15); },
});

/** S3: Basic and Mid-air shots through Mist fire two more at 25% each (`throughMist()`). */
const AA_S3 = new Sequence({ name: "Aalto S3: Hazey Transition" });

/** S4: every Mist Bullet (all his Resonance Skill DMG) deals 30% more; the damage taken cut is no stat. */
const AA_S4 = new Sequence({
  name: "Aalto S4: Blake Bloom for Finale",
  stats: [[Stat.DmgBonus, 30, Type.Skill]],
});

/** S5: +25% Aero DMG Bonus for 6s on entering Mistcloak Dash. */
const AA_S5 = new Sequence({
  name: "Aalto S5: Applause of the Lost",
  grants: [{ on: onAction(MistcloakDash), buff: S5_AERO }],
});

/** S6: the Gate of Quandary also gives +8% Crit. Rate, and his Heavy Attack through it +50% DMG. */
const AA_S6 = new Sequence({
  name: "Aalto S6: Broker's Secrets",
  applyStats: () => {
    if (!isHeld(GATE) || runningAction(Liberation)) return;
    addStat(Stat.CritRate, 8);
    if (isType(Type.Heavy)) addStat(Stat.DmgBonus, 50);
  },
});

const AALTO_TALENTS = new Talent({
  name: "Aalto: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.DmgBonus, 12, Attribute.Aero]],
});

const AALTO_RESONATOR = new Resonator({
  id: 1403,
  body: Body.MaleXL,
  release: 1.0,
  name: "Aalto",
  talent: AALTO_TALENTS,
  inherent1: AA_INHERENT_1,
  inherent2: AA_INHERENT_2,
  element: Attribute.Aero,
  weapon: WeaponType.Pistols,
  color: "#a7cdc1",
  actions: [BA1, BA1.swapIn(), BA2, BA3, BA4, BA5, HA, MA, MA.swapIn(), DC, Skill, Liberation, MistcloakDash,
    MistcloakSpread, MistcloakGate, Intro, Outro],
  maxEnergy: 15000,
  maxForte1: 6,
  tier: Rarity.FreeS6,

  stats: [[Stat.BaseHp, 9850], [Stat.BaseAtk, 262.5], [Stat.BaseDef, 1075.5536]],
});

/* ---------------------------------------------------------------------------------- rotation */

const BA1234 = new ActionGroup("Basic - Half Truths 1234", [BA1, BA2, BA3, BA4]);
const BA12345 = new ActionGroup("Basic - Half Truths 12345", [BA1, BA2, BA3, BA4, BA5]);

// Skill's Mist and the Gate up, each string through them for Mist Drops, a Mistcloak Dash to spend them
const AA_ROTATION = new Rotation([
  Intro, 
  BA12345, Skill, Liberation,
  BA12345, 
  HERON.instaSwap(), Outro,
]);

/* ----------------------------------------------------------------------------------- loadout */

export const AALTO = new Loadout({
  id: 14031,
  resonator: AALTO_RESONATOR,
  weapons: [STATIC_MIST],
  echoes: new Echoes({
    sets: [new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Aero3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Liberation, Substat.Skill),
  }),
  rotation: {1:AA_ROTATION},
  sequences: [AA_S1, AA_S2, AA_S3, AA_S4, AA_S5, AA_S6],
});
