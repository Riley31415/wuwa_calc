import { Rarity, Stat, Attribute, WeaponType, Type, Genre, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { casting, currentHit, onAction, runningAction, queueQTE, applyCurrent, isHeld, revokeCurrent, addGain, addStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { ActionGroup, Action, Cooldown, SUCCESSFUL_DODGE } from "../../engine/def/action.js";
import { HEALS, gainShield } from "../../engine/def/status.js";
import { MARCATO } from "../../weapons/standard.js";
import { HERON_MAINSLOT, MOONLIT_CLOUDS_5PC, HERON } from "../../echoes/jinzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";

/* ----------------------------------------------------------------------------------- actions */

function jianxinAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Aero, scaling: Scaling.Atk, ...def });
}

/** Zhoutian Progress, from the Spiral's hold until a release (Pushing Punch, Yielding Pull) or
 *  the last Chi (Major Outer's Shock) ends it; the two stage markers say how far it has reached. */
const ZHOUTIAN_PROGRESS = new Buff({ name: "Jianxin: Zhoutian Progress" });
// the stage markers only stand inside Zhoutian Progress, and end with it
const MINOR_ZHOUTIAN = new Buff({ name: "Jianxin: Minor Zhoutian", lostWith: ZHOUTIAN_PROGRESS });
const MAJOR_INNER_ZHOUTIAN = new Buff({ name: "Jianxin: Major Zhoutian (Inner)", lostWith: ZHOUTIAN_PROGRESS });
/** S6: "if Jianxin performs Pushing Punch, Special Chi Counter can be used 1 time(s) in 5s". */
const SPECIAL_CHI_COUNTER_READY = new Buff({ name: "Jianxin S6: Special Chi Counter Ready", duration: 60 * 5 });

// --- Fengyiquan. forte1 is the Chi each cast's hits bank. The dodge counter carries the hidden
//     +10 Concerto every dodge counter gets (CLAUDE.md).
const BA1 = jianxinAction("Basic - Fengyiquan 1", { input: Input.Basic, castPosition: Position.Grounded, animFrames: 24,
  castPriority: 2, node: Node.Normal, genre: Genre.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 11, mv: 6946, energy: 102, concerto: 328, offtune: 3280, forte1: 6 }] });
const BA2 = jianxinAction("Basic - Fengyiquan 2", { input: Input.Basic, inputPriority: 1, after: [BA1], animFrames: 57,
  castPriority: 2, node: Node.Normal, genre: Genre.Basic, type: Type.Basic, bullets: [
    { hitFrame: 15, mv: 2664, energy: 40, concerto: 126, offtune: 1264 },
    { hitFrame: 22, mv: 2664, energy: 40, concerto: 126, offtune: 1264 },
    { hitFrame: 35, mv: 7990, energy: 117, concerto: 378, offtune: 3792, forte1: 10 },
  ]});
// the Stage 2 a grounded swap-in opens on: the same hits, a shorter animation (iriscalcs' own entry)
const BA2_SWAPIN = BA2.variant(BA2.name, { input: Input.SwapIn, inputPriority: 0, castPosition: Position.Grounded,
  animFrames: 41, bullets: [
    { hitFrame: 11, mv: 2664, energy: 40, concerto: 126, offtune: 1264 },
    { hitFrame: 18, mv: 2664, energy: 40, concerto: 126, offtune: 1264 },
    { hitFrame: 35, mv: 7990, energy: 117, concerto: 378, offtune: 3792, forte1: 10 },
  ]});
BA2_SWAPIN.formOf = BA2;
// "consumes STA to plunge and unleash a powerful kick": it lands
const MA = jianxinAction("Mid-air - Fengyiquan Plunge", { input: Input.Basic, castPosition: Position.Midair,
  endPosition: Position.Grounded, animFrames: 47, castPriority: 6, node: Node.Normal, genre: Genre.Basic,
  type: Type.Basic, bullets: [{ hitFrame: 35, mv: 12327, energy: 52, concerto: 100, offtune: 4960, forte1: 6 }] });
const DC = jianxinAction("Dodge Counter - Fengyiquan", { inputPriority: 10, input: Input.Basic,
  after: [SUCCESSFUL_DODGE], animFrames: 47,
  animPriority: { 0: 8, 41: 2 }, castPriority: 8, node: Node.Normal, genre: Genre.DodgeCounter, type: Type.Basic,
  bullets: [
    { hitFrame: 15, mv: 4083, energy: 52, concerto: 162, offtune: 3286 },
    { hitFrame: 22, mv: 4083, energy: 52, concerto: 162, offtune: 3286 },
    { hitFrame: 36, mv: 16328, energy: 206, concerto: 344, offtune: 6571, forte1: 17 },
  ]});
// Stage 3 also follows the dodge counter (iriscalcs' own chain; the kit text doesn't say)
const BA3 = jianxinAction("Basic - Fengyiquan 3", { input: Input.Basic, inputPriority: 1, after: [BA2, DC],
  animFrames: 56, castPriority: 2, node: Node.Normal, genre: Genre.Basic, type: Type.Basic, bullets: [
    { hitFrame: 19, mv: 4175, energy: 62, concerto: 198, offtune: 1980 },
    { hitFrame: 27, mv: 4175, energy: 62, concerto: 198, offtune: 1980 },
    { hitFrame: 34, mv: 4175, energy: 62, concerto: 198, offtune: 1980 },
    { hitFrame: 41, mv: 4175, energy: 62, concerto: 198, offtune: 1980, forte1: 12 },
  ]});
const BA4 = jianxinAction("Basic - Fengyiquan 4", { input: Input.Basic, inputPriority: 1, after: [BA3], animFrames: 39,
  castPriority: 2, node: Node.Normal, genre: Genre.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 5, mv: 11340, energy: 168, concerto: 537, offtune: 5360, forte1: 12 }] });
const HA = jianxinAction("Heavy - Fengyiquan", { input: Input.BasicHold, animFrames: 49, castPriority: 2,
  node: Node.Normal, genre: Genre.Heavy, type: Type.Heavy,
  bullets: [{ hitFrame: 28, mv: 12607, energy: 187, concerto: 596, offtune: 6000, forte1: 9 }] });
const BA1234 = new ActionGroup("Basic - Fengyiquan 1234", [BA1, BA2, BA3, BA4]);
const BA12 = new ActionGroup("Basic - Fengyiquan 12", [BA1, BA2]);
// --- Calming Air: the Parry Stance (8 Concerto on the cast) ends either as Chi Parry (released)
//     or Chi Counter (attacked — S3 makes it available after 2.5s regardless); each cast is one
//     press of the skill, so each carries the stance's own 8 plus its own 14.
// both endings are one press of Calming Air: one 12s cooldown, a second charge at S2
const CALMING_AIR_CD = new Cooldown({ frames: 60 * 12, charges: () => (isHeld(S2) ? 2 : 1) });
// the press's 40 Chi is iriscalcs' total, banked on its hit
const ChiParry = jianxinAction("Skill - Calming Air: Chi Parry", { input: Input.Skill, animFrames: 67, castPriority: 4,
  cooldown: CALMING_AIR_CD, node: Node.Skill, genre: Genre.Skill, type: Type.Skill,
  bullets: [{ hitFrame: 32, mv: 25873, energy: 400, offtune: 12240, forte1: 40 }], castConcerto: 2200 });
// Chi Parry or Chi Counter is whether she is attacked: only the Parry her rotation casts is valid
// const ChiCounter = jianxinAction("Skill - Calming Air: Chi Counter", { input: Input.Skill, valid: () => false,
// castPriority: 4, cooldown: CALMING_AIR_CD, node: Node.Skill, genre: Genre.Skill, type: Type.Skill, bullets: [{
// hitFrame: 0, mv: 33460, energy: 400, offtune: 5200, forte1: 40 }], castConcerto: 2200 });

// --- Purification Force Field: the field's 15 29.83% ticks and the 636.20% explosion as it collapses.
//     Spends the Energy bar (150).
const Liberation = jianxinAction("Liberation - Purification Force Field", {
  input: Input.Liberation, animFrames: 188, timestop: [0, 162], motionStop: [0, 125], castPriority: 10,
  cooldown: 60 * 20, node: Node.Liberation, genre: Genre.Liberation, type: Type.Liberation, bullets: [
    { hitFrame: 122, mv: 2983, offtune: 3200 },
    { hitFrame: 134, commitFrame: 122, mv: 2983, offtune: 3200 },
    { hitFrame: 147, commitFrame: 122, mv: 2983, offtune: 3200 },
    { hitFrame: 158, commitFrame: 122, mv: 2983, offtune: 3200 },
    { hitFrame: 170, commitFrame: 122, mv: 2983, offtune: 3200 },
    { hitFrame: 182, commitFrame: 122, mv: 2983, offtune: 3200 },
    { hitFrame: 194, commitFrame: 122, mv: 2983, offtune: 3200 },
    { hitFrame: 207, commitFrame: 122, mv: 2983, offtune: 3200 },
    { hitFrame: 219, commitFrame: 122, mv: 2983, offtune: 3200 },
    { hitFrame: 231, commitFrame: 122, mv: 2983, offtune: 3200 },
    { hitFrame: 243, commitFrame: 122, mv: 2983, offtune: 3200 },
    { hitFrame: 255, commitFrame: 122, mv: 2983, offtune: 3200 },
    { hitFrame: 267, commitFrame: 122, mv: 2983, offtune: 3200 },
    { hitFrame: 278, commitFrame: 122, mv: 2983, offtune: 3200 },
    { hitFrame: 290, commitFrame: 122, mv: 2983, offtune: 3200 },
    { hitFrame: 311, commitFrame: 122, mv: 63620, offtune: 48000 },
  ], castEnergy: -15000,
});

// --- Primordial Chi Spiral: one hold at 120 Chi (iriscalcs' 302f press), spending every point. It runs 8 Chi
//     Strikes, Minor Zhoutian's Shock, 8 more, Major Inner's Shock, 3 more and Major Outer's Shock; each Shock is
//     its own press here, carrying the strikes ahead of it, so a release can follow any of them. The last leaves
//     the Zhoutian 4 shield, the marker every shield-reading gear watches, and its 6s heal the healing one.
const FHA = jianxinAction("Forte Heavy - Primordial Chi Spiral", { input: Input.BasicHold, inputPriority: 1,
  minForte1: 120, animFrames: 99, animPriority: { 0: 3 }, castPriority: 2, node: Node.Forte, genre: Genre.Heavy,
  type: Type.Heavy, bullets: [
    { hitFrame: 13, mv: 2486, energy: 30, offtune: 2000 },
    { hitFrame: 25, mv: 2486, energy: 30, offtune: 2000 },
    { hitFrame: 38, mv: 2486, energy: 30, offtune: 2000 },
    { hitFrame: 49, mv: 2486, energy: 30, offtune: 2000 },
    { hitFrame: 61, mv: 2486, energy: 30, offtune: 2000 },
    { hitFrame: 73, mv: 2486, energy: 30, offtune: 2000 },
    { hitFrame: 85, mv: 2486, energy: 30, offtune: 2000 },
    { hitFrame: 98, mv: 2486, energy: 30, offtune: 2000 },
  ], castForte1: -120,
  updateBuffs: () => {
    // a fresh Progress: the old one's stage markers go with it
    revokeCurrent(ZHOUTIAN_PROGRESS);
    applyCurrent(ZHOUTIAN_PROGRESS, 1);
  },
});
const MinorShock = jianxinAction("Forte Heavy - Minor Zhoutian: Shock", { input: Input.BasicHold, inputPriority: 2,
  after: [FHA], holds: ZHOUTIAN_PROGRESS, animFrames: 12, animPriority: { 0: 3 }, castPriority: 2,
  node: Node.Forte, genre: Genre.Heavy, type: Type.Heavy,
  bullets: [{ hitFrame: 12, mv: 13917, energy: 200, offtune: 3920 }], castConcerto: 500,
  updateBuffs: () => applyCurrent(MINOR_ZHOUTIAN, 1),
});

/** Releasing early: Pushing Punch before Minor Zhoutian, Yielding Pull after it — the Chi is
 *  already spent by the hold, so each is just its hit, and it leaves the shield of the stage
 *  reached (the same marker, and the same 6s heal). */
// the release before Minor Zhoutian, on its own as Yielding Pull is; disabled, no rotation plays it
// const PushingPunch = jianxinAction("Forte Heavy - Pushing Punch", {
//   input: Input.Auto, after: [FHA], holds: ZHOUTIAN_PROGRESS, animFrames: 40, castPriority: 3,
//   updateBuffs: () => {
//     revokeCurrent(ZHOUTIAN_PROGRESS);
//     if (isHeld(S6)) applyCurrent(SPECIAL_CHI_COUNTER_READY, 1);
//   },
//   node: Node.Forte, genre: Genre.Heavy, type: Type.Heavy, bullets: [{ hitFrame: 17, mv: 24852, energy: 800, offtune:
//   5280 }], castConcerto: 1000,
//   updateDebuffs: () => {
//     gainShield();
//     applyCurrent(HEALS, 1);
//   },
// });

/** The four ways a Spiral can end, one press each, by the shield level it leaves: released before
 *  Minor Zhoutian (Pushing Punch, level 1), right after Minor (Yielding Pull, 2), right after
 *  Major Inner (Yielding Pull, 3), or run through to Major Outer (4). */
const ZHOUTIAN_1 = new ActionGroup("Forte Heavy - Primordial Chi Spiral (Zhoutian 1)", [
  FHA
]);

const Intro = jianxinAction("Intro - Essence of Tao", { input: Input.Intro, endPosition: Position.Grounded,
  animFrames: 82, animPriority: { 0: 11, 81: 2 }, castPriority: 11, blocks: { swap: 89 }, motionStop: [0, 62],
  node: Node.Intro, genre: Genre.Intro, type: Type.Intro, bullets: [
    { hitFrame: 46, mv: 3380, energy: 200, offtune: 2667 },
    { hitFrame: 55, commitFrame: 46, mv: 3380, energy: 200, offtune: 2667 },
    { hitFrame: 64, commitFrame: 46, mv: 3380, energy: 200, offtune: 2667 },
    { hitFrame: 78, commitFrame: 46, mv: 6760, energy: 400, offtune: 1600, forte1: 40 },
  ]});
const Outro = jianxinAction("Outro - Transcendence", {
  genre: Genre.Outro, input: Input.SwapOut, minConcerto: 10000, castConcerto: -10000,
  updateBuffs: () => queueQTE(TRANSCENDENCE),
});

/* ------------------------------------------------------------------------------------- buffs */

/** Transcendence (Outro): the incoming resonator's Resonance Liberation DMG is amplified 38% for
 *  14s or until they switch out. */
const TRANSCENDENCE = new Buff({
  name: "Jianxin: Outro",
  duration: 60 * 14,
  lostOnSwap: true,
  stats: [[Stat.Amp, 38, Type.Liberation]],
});

/* ------------------------------------------------------------------------------- sequences */

/** S1 Verdant Branchlet: +100% Chi from Basic Attacks for 10s after the Intro — a second copy of
 *  whatever Chi the basic itself banks. */
const S1_BRANCHLET = new Buff({
  name: "Jianxin S1: Verdant Branchlet",
  duration: 60 * 10,
  updateDebuffs: () => { if (casting(Genre.Basic)) addGain({ forte1: currentHit().forte1 }); },
});
const S1 = new Sequence({
  name: "Jianxin S1: Verdant Branchlet",
  grants: [{ on: onAction(Intro), buff: S1_BRANCHLET }],
});
const S2 = new Sequence({ name: "Jianxin S2: Tao Seeker's Journey" });
 // allow 2 skills
const S3 = new Sequence({ name: "Jianxin S3: Principles of Wuwei" });

/** S4 Multitide Reflection: +80% Purification Force Field DMG for 14s after Primordial Chi Spiral. */
const S4_REFLECTION = new Buff({
  name: "Jianxin S4: Multitide Reflection",
  duration: 60 * 14,
  applyStats: () => { if (runningAction(Liberation)) addStat(Stat.DmgBonus, 80); },
});
const S4 = new Sequence({
  name: "Jianxin S4",
  grants: [{ on: onAction(FHA), buff: S4_REFLECTION }],
});
const S5 = new Sequence({ name: "Jianxin S5" });

/** S6 Truth from Within: Special Chi Counter, 556.67% Heavy Attack DMG, once within 5s of a
 *  Pushing Punch, with a Zhoutian Progress 4 shield. Energy, Concerto and off-tune are iriscalcs' own. */
const SpecialChiCounter = jianxinAction("Skill - Special Chi Counter", { animFrames: 61, castPriority: 4,
  input: Input.Skill, holds: SPECIAL_CHI_COUNTER_READY, updateBuffs: () => revokeCurrent(SPECIAL_CHI_COUNTER_READY),
  node: Node.Skill, genre: Genre.Skill, type: Type.Heavy,
  bullets: [{ hitFrame: 38, mv: 55667, energy: 2401, offtune: 6320 }], castConcerto: 3300,
  updateDebuffs: () => gainShield(),
});
const S6 = new Sequence({ name: "Jianxin S6" });

/* --------------------------------------------------------------------------- kit and loadout */

/** Formless Release: Purification Force Field DMG +20%. */
const JX_INHERENT_1 = new Inherent({
  name: "Inherent: Formless Release",
  applyStats: () => { if (runningAction(Liberation)) addStat(Stat.DmgBonus, 20); },
});

/** Reflection: the Spiral's shield is 20% larger — no damage of its own. */
const JX_INHERENT_2 = new Inherent({ name: "Inherent: Reflection" });

const JIANXIN_TALENTS = new Talent({
  name: "Jianxin: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.CritRate, 8]],
});
// Zhoutian Progress is the Spiral's hold, each step following one before it in the same hold: any
// other press releases Basic Attack, which "interrupt[s] Zhoutian Progress"
const InnerShock = jianxinAction("Forte Heavy - Major Zhoutian (Inner): Shock", { input: Input.BasicHold,
  inputPriority: 4, after: [MinorShock], holds: MINOR_ZHOUTIAN, animFrames: 129, animPriority: { 0: 3 },
  castPriority: 2, node: Node.Forte, genre: Genre.Heavy, type: Type.Heavy, bullets: [
    { hitFrame: 22, mv: 2486, energy: 30, offtune: 2000 },
    { hitFrame: 34, mv: 2486, energy: 30, offtune: 2000 },
    { hitFrame: 47, mv: 2486, energy: 30, offtune: 2000 },
    { hitFrame: 58, mv: 2486, energy: 30, offtune: 2000 },
    { hitFrame: 70, mv: 2486, energy: 30, offtune: 2000 },
    { hitFrame: 82, mv: 2486, energy: 30, offtune: 2000 },
    { hitFrame: 94, mv: 2486, energy: 30, offtune: 2000 },
    { hitFrame: 107, mv: 2486, energy: 30, offtune: 2000 },
    { hitFrame: 129, mv: 37774, energy: 800, offtune: 5120 },
  ], castConcerto: 1800,
  updateBuffs: () => applyCurrent(MAJOR_INNER_ZHOUTIAN, 1),
});
// "when the Basic Attack button is released, interrupt Zhoutian Progress": letting go right after a Shock once
// Minor Zhoutian stands plays it by itself (holding on instead is the next Shock)
const YieldingPull = jianxinAction("Forte Heavy - Yielding Pull", { input: Input.Auto,
  after: [MinorShock, InnerShock], holds: MINOR_ZHOUTIAN, animFrames: 50, castPriority: 3,
  updateBuffs: () => revokeCurrent(ZHOUTIAN_PROGRESS),
  node: Node.Forte, genre: Genre.Heavy, type: Type.Heavy, bullets: [{ hitFrame: 18, mv: 21870, energy: 300,
    offtune: 7200 }], castConcerto: 700,
  updateDebuffs: () => {
    gainShield();
    applyCurrent(HEALS, 1);
  },
});
// holding on past Major Inner Zhoutian leads into it
const OuterShock = jianxinAction("Forte Heavy - Major Zhoutian (Outer): Shock", { input: Input.BasicHold,
  inputPriority: 5, after: [InnerShock], holds: MAJOR_INNER_ZHOUTIAN, animFrames: 62, animPriority: { 0: 3 },
  castPriority: 2, updateBuffs: () => revokeCurrent(ZHOUTIAN_PROGRESS),
  node: Node.Forte, genre: Genre.Heavy, type: Type.Heavy, bullets: [
    { hitFrame: 21, mv: 2486, energy: 30, offtune: 2000 },
    { hitFrame: 30, mv: 2486, energy: 30, offtune: 2000 },
    { hitFrame: 39, mv: 2486, energy: 30, offtune: 2000 },
    { hitFrame: 62, mv: 51691, energy: 1561, offtune: 7360 },
  ], castConcerto: 2300,
  updateDebuffs: () => {
    gainShield();
    applyCurrent(HEALS, 1);
  },
});
const ZHOUTIAN_2 = new ActionGroup("Forte Heavy - Primordial Chi Spiral (Zhoutian 2)", [
  FHA, MinorShock, YieldingPull,
]);
const ZHOUTIAN_3 = new ActionGroup("Forte Heavy - Primordial Chi Spiral (Zhoutian 3)", [
  FHA, MinorShock, InnerShock, YieldingPull,
]);
const ZHOUTIAN_4 = new ActionGroup("Forte Heavy - Primordial Chi Spiral (Zhoutian 4)", [
  FHA, MinorShock, InnerShock, OuterShock,
]);

const JIANXIN_RESONATOR = new Resonator({
  id: 1405,
  body: Body.FemaleM,
  release: 1.0,
  name: "Jianxin",
  talent: JIANXIN_TALENTS,
  inherent1: JX_INHERENT_1,
  inherent2: JX_INHERENT_2,
  tier: Rarity.FreeS2,
  element: Attribute.Aero,
  weapon: WeaponType.Gauntlets,
  color: "#9fe0c8",
  actions: [BA1, BA2, BA2_SWAPIN, BA3, BA4, HA, MA, MA.swapIn(), DC, ChiParry, Liberation, FHA, MinorShock,
    InnerShock, OuterShock, YieldingPull, Intro, Outro, SpecialChiCounter],
  maxEnergy: 15000,
  maxForte1: 120,

  stats: [
    [Stat.BaseHp, 14112.5], [Stat.BaseAtk, 337.5], [Stat.BaseDef, 1124.4424],
    // the flat 10 every tune-break-era resonator carries (nanoka's own weakness_mastery)
  ],
});

/* ---------------------------------------------------------------------------------- rotation */

/** Intro and two Chi Parries (S2's second charge) bank 40 Chi each, the 120 the Spiral needs; the
 *  Liberation, the full Spiral, the echo and out. Never the team's lead. */
const JX_ROTATION_S2 = new Rotation([
  Intro, ChiParry, ChiParry, Liberation, ZHOUTIAN_3, HERON.insta(), Outro,
]);

export const JIANXIN = new Loadout({
  id: 14051,
  resonator: JIANXIN_RESONATOR,
  weapons: [MARCATO[4]!],
  echoes: new Echoes({
    sets: [new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.Aero3, Mainstat.ATK3, Mainstat.ATK1),
    substats: substats(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Liberation, Substat.FlatAtk,
      Substat.Skill),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Liberation, Substat.FlatAtk,
      Substat.Skill, Substat.Heavy),
  }),
  rotation: { 2: JX_ROTATION_S2 

},
  sequences: [S1, S2, S3, S4, S5, S6],
});
