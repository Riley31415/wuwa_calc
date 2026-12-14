import { Rarity, Stat, EnemyStat, Attribute, WeaponType, Type, Genre, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence, Debuff } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { PROTAGONIST } from "../../engine/def/gamebuff.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { casting, runningAction, resetCooldown, currentMember, applyCurrent, applyEnemy, isHeld, addGain, addStat, addEnemyStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { SWAP, ActionGroup, Action, Cooldown, SUCCESSFUL_DODGE, JUMP } from "../../engine/def/action.js";
import { START, SWAPIN } from "../../engine/def/markers.js";
import { pickInput } from "../../engine/play/inputs.js";
import { HEALS } from "../../engine/def/status.js";
import { EMERALD_OF_GENESIS } from "../../weapons/standard.js";
import { BLAZING_BRILLIANCE, RED_SPRING } from "../../weapons/sword.js";
import { LUMINGLOSS } from "../../weapons/battlepass.js";
import { NM_CROWNLESS_MAINSLOT, HAVOC_ECLIPSE_5PC, NM_CROWNLESS } from "../../echoes/jinzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";

/* ----------------------------------------------------------------------------------- actions */

function roverAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Havoc, scaling: Scaling.Atk, ...def });
}

/** Dark Surge (base kit): opened by Devastation. Metamorph pays its own +20% Havoc DMG Bonus
 *  directly, below. */
const DARK_SURGE = new Buff({
  name: "Havoc Rover: Dark Surge",
  // UNKNOWN: the kit states no duration; 12s is a stand-in
  duration: 60 * 12,
});
// --- basics, mid-air, dodge counter (Tuneslayer), outside Dark Surge. frames, priorities and forte1 (Umbra)
//     gains are iriscalcs' (Dec 3 2026); per-hit energy/concerto/off-tune agree with encore
const BA1 = roverAction("Basic - Tuneslayer 1", { input: Input.Basic, castPosition: Position.Grounded,
  lacks: DARK_SURGE, animFrames: 23, castPriority: 2, node: Node.Normal, genre: Genre.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 10, mv: 5667, energy: 60, concerto: 74, offtune: 2400, forte1: 3 }] });
const BA2 = roverAction("Basic - Tuneslayer 2", { input: Input.Basic, inputPriority: 1, after: [BA1], animFrames: 42,
  castPriority: 2, node: Node.Normal, genre: Genre.Basic, type: Type.Basic, bullets: [
    { hitFrame: 15, mv: 5667, energy: 60, concerto: 74, offtune: 2400 },
    { hitFrame: 26, mv: 5667, energy: 60, concerto: 74, offtune: 2400, forte1: 6 },
  ]});
const BA3 = roverAction("Basic - Tuneslayer 3", { input: Input.Basic, inputPriority: 1, after: [BA2], animFrames: 32,
  animPriority: { 0: 2, 9: 3 }, castPriority: 2,
  bullets: [{ hitFrame: 12, mv: 8500, energy: 90, concerto: 111, offtune: 2800, forte1: 4 }],
  node: Node.Normal, genre: Genre.Basic, type: Type.Basic});

const MA = roverAction("Mid-air - Plunging Attack", { input: Input.Basic, castPosition: Position.Midair,
  lacks: DARK_SURGE, endPosition: Position.Grounded, animFrames: 48, castPriority: 6, node: Node.Normal,
  genre: Genre.Basic, type: Type.Basic, bullets: [{ hitFrame: 33, mv: 11710, energy: 41, concerto: 100, offtune: 9600,
  forte1: 9 }] });
// the plunge a mid-air swap-in opens on: the same hit, a longer, lower-priority animation (iriscalcs' own entry)
const MA_SWAPIN = MA.variant(MA.name, { input: Input.SwapIn, animFrames: 84, castPriority: 2 });
MA_SWAPIN.formOf = MA;
const DC =roverAction("Dodge Counter - Tuneslayer", { inputPriority: 10, input: Input.Basic, after: [SUCCESSFUL_DODGE],
  animFrames: 26,
  animPriority: { 0: 8, 13: 2 }, castPriority: 8, node: Node.Normal, genre: Genre.DodgeCounter, type: Type.Basic,
  bullets: [{ hitFrame: 12, mv: 17943, energy: 190, concerto: 86, offtune: 4640, forte1: 8 }] });
const HA = roverAction("Heavy - Attack", { input: Input.BasicHold, animFrames: 47, castPriority: 3, node: Node.Normal,
  genre: Genre.Heavy, type: Type.Heavy,
  bullets: [{ hitFrame: 26, mv: 9543, energy: 96, concerto: 119, offtune: 5360, forte1: 5 }] });
// "Use Basic Attack after casting Heavy Attack to cast Basic Attack 4"
const BA4 = roverAction("Basic - Tuneslayer 4", { input: Input.Basic, inputPriority: 1, after: [BA3, HA],
  animFrames: 49, castPriority: 3, node: Node.Normal, genre: Genre.Basic, type: Type.Basic, bullets: [
    { hitFrame: 9, mv: 4030, energy: 42, concerto: 52, offtune: 1707 },
    { hitFrame: 19, mv: 4030, energy: 42, concerto: 52, offtune: 1707 },
    { hitFrame: 34, mv: 4030, energy: 42, concerto: 52, offtune: 1707, forte1: 9 },
  ]});
const BA5 = roverAction("Basic - Tuneslayer 5", { input: Input.Basic, inputPriority: 1, after: [BA4], animFrames: 69,
  castPriority: 3, node: Node.Normal, genre: Genre.Basic, type: Type.Basic, bullets: [
    { hitFrame: 7, mv: 9444, energy: 100, concerto: 124, offtune: 4000 },
    { hitFrame: 47, mv: 9444, energy: 100, concerto: 124, offtune: 4000, forte1: 10 },
  ]});

// --- forte circuit: Devastation, at full Umbra — enters Dark Surge, considered Heavy Attack DMG,
//     and (S4) shreds the target's own Havoc RES
const FHA = roverAction("Forte Heavy - Devastation", { input: Input.BasicHold, inputPriority: 1, minForte1: 100,
  animFrames: 59, castPriority: 4, bullets: [{ hitFrame: 23, mv: 22814, energy: 170, offtune: 56320 }],
  node: Node.Forte, genre: Genre.Heavy, type: Type.Heavy, castForte1: -100, castConcerto: 2000,
  updateBuffs: () => {
    applyCurrent(DARK_SURGE, 1);
    // S2: entering Dark Surge through Devastation resets Wingblade's cooldown
    if (isHeld(ROVER_S2)) resetCooldown(Skill);
  },
});

const EMA = roverAction("Mid-air - Umbra Plunge", { input: Input.Basic, castPosition: Position.Midair,
  holds: DARK_SURGE, endPosition: Position.Grounded, animFrames: 47, castPriority: 6, node: Node.Forte,
  genre: Genre.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 33, mv: 12327, energy: 41, concerto: 100, offtune: 9600 }] });
const EDC = roverAction("Dodge Counter - Umbra", { inputPriority: 10, input: Input.Basic, after: [SUCCESSFUL_DODGE],
  holds: DARK_SURGE,
  animFrames: 41, animPriority: { 0: 8, 23: 2 }, castPriority: 8, node: Node.Forte, genre: Genre.DodgeCounter,
  type: Type.Basic, bullets: [{ hitFrame: 22, mv: 31671, energy: 236, concerto: 198, offtune: 4640 }] });

const EHA = roverAction("Heavy - Umbra", { input: Input.BasicHold, inputPriority: 2, holds: DARK_SURGE, animFrames: 43,
  castPriority: 3, node: Node.Forte, genre: Genre.Heavy, type: Type.Heavy,
  bullets: [{ hitFrame: 26, mv: 12883, energy: 96, concerto: 164, offtune: 6400 }] });

// --- Dark Surge: Enhanced Basic 1-5, Enhanced Heavy -> Thwackblade -> re-entry into Enhanced
//     Basic 3, Enhanced Mid-air/Dodge Counter — all their own base damage types (only the
//     Heavy/Thwackblade pair counts as Heavy Attack DMG; basics stay Basic Attack DMG).
const EBA1 = roverAction("Basic - Umbra 1", { input: Input.Basic, castPosition: Position.Grounded, holds: DARK_SURGE,
  animFrames: 18, castPriority: 2, node: Node.Forte, genre: Genre.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 8, mv: 5637, energy: 42, concerto: 72, offtune: 1440 }] });
const EBA2 = roverAction("Basic - Umbra 2", { input: Input.Basic, inputPriority: 1, after: [EBA1], holds: DARK_SURGE,
  animFrames: 27, castPriority: 2, node: Node.Forte, genre: Genre.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 11, mv: 9394, energy: 70, concerto: 120, offtune: 2560 }] });
const EHA2 = roverAction("Heavy - Umbra: Thwackblade", { input: Input.BasicHold, inputPriority: 10, after: [EHA],
  holds: DARK_SURGE, animFrames: 42, animPriority: { 0: 3, 36: 2 }, castPriority: 3, node: Node.Forte,
  genre: Genre.Heavy, type: Type.Heavy, bullets: [
    { hitFrame: 12, mv: 12665, energy: 124, concerto: 212, offtune: 6400 },
    { hitFrame: 22, commitFrame: 12, mv: 995, offtune: 576 },
    { hitFrame: 25, commitFrame: 12, mv: 995, offtune: 576 },
    { hitFrame: 28, commitFrame: 12, mv: 995, offtune: 576 },
    { hitFrame: 31, commitFrame: 12, mv: 995, offtune: 576 },
  ]});
// "Use Basic Attack after casting Heavy Attack Thwackblade to cast Enhanced Basic Attack 3"
const EBA3 = roverAction("Basic - Umbra 3", { input: Input.Basic, inputPriority: 1, after: [EBA2, EHA2],
  holds: DARK_SURGE, animFrames: 41, castPriority: 2, node: Node.Forte, genre: Genre.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 20, mv: 15567, energy: 116, concerto: 198, offtune: 4480 }] });
const EBA4 = roverAction("Basic - Umbra 4", { input: Input.Basic, inputPriority: 1, after: [EBA3], holds: DARK_SURGE,
  animFrames: 56, castPriority: 2, node: Node.Forte, genre: Genre.Basic, type: Type.Basic, bullets: [
    { hitFrame: 15, mv: 3713, energy: 27, concerto: 47, offtune: 3320 },
    { hitFrame: 22, commitFrame: 15, mv: 3713, energy: 27, concerto: 47, offtune: 3320 },
    { hitFrame: 27, commitFrame: 15, mv: 3713, energy: 27, concerto: 47, offtune: 3320 },
    { hitFrame: 38, mv: 11139, energy: 83, concerto: 142, offtune: 3320 },
  ]});
// updateDebuffs is her own healing marker, read by every healing sonata and weapon (status.ts)
// — applied to the healer alone, never the team
const EBA5 = roverAction("Basic - Umbra 5", { input: Input.Basic, inputPriority: 1, after: [EBA4], holds: DARK_SURGE,
  animFrames: 61, castPriority: 4,
  node: Node.Forte, genre: Genre.Basic, type: Type.Basic, bullets: [
    { hitFrame: 5, mv: 2852, energy: 21, concerto: 36, offtune: 3360, updateDebuffs: () => applyCurrent(HEALS, 1) },
    { hitFrame: 10, commitFrame: 5, mv: 2852, energy: 21, concerto: 36, offtune: 3360 },
    { hitFrame: 14, commitFrame: 5, mv: 2852, energy: 21, concerto: 36, offtune: 3360 },
    { hitFrame: 18, commitFrame: 5, mv: 2852, energy: 21, concerto: 36, offtune: 3360 },
    { hitFrame: 21, mv: 11407, energy: 85, concerto: 145, offtune: 3360 },
  ],
});

// --- resonance skill: Wingblade outside Dark Surge, Lifetaker inside it — both share
//     genre: Genre.Skill (S1's own "Resonance Skill DMG" wording covers either).
/** Wingblade and Umbra: Lifetaker share one 12s cooldown. */
const SKILL_CD = new Cooldown({ frames: 60 * 12 });
const Skill = roverAction("Skill - Wingblade", { input: Input.Skill, animFrames: 72, castPriority: 4,
  cooldown: SKILL_CD, node: Node.Skill, genre: Genre.Skill, type: Type.Skill, bullets: [
    { hitFrame: 12, mv: 28629, energy: 600, offtune: 4320 },
    { hitFrame: 44, mv: 28629, energy: 600, offtune: 4320, forte1: 40 },
  ], castConcerto: 1500});
const ESkill = roverAction("Skill - Umbra: Lifetaker", { input: Input.Skill, inputPriority: 1, holds: DARK_SURGE,
  animFrames: 82, castPriority: 5, cooldown: SKILL_CD, node: Node.Forte, genre: Genre.Skill, type: Type.Skill,
    bullets: [
    { hitFrame: 7, mv: 27635, energy: 400, offtune: 4680 },
    { hitFrame: 48, mv: 27635, energy: 400, offtune: 4680 },
    { hitFrame: 67, commitFrame: 48, mv: 995, energy: 100 },
    { hitFrame: 71, commitFrame: 48, mv: 995, energy: 100 },
    { hitFrame: 75, commitFrame: 48, mv: 995, energy: 100 },
    { hitFrame: 79, commitFrame: 48, mv: 995, energy: 100, forte1: 20 },
  ], castConcerto: 1500});

// --- liberation: Deadening Abyss — also shreds the target's own Havoc RES (S4)
const Liberation = roverAction("Liberation - Deadening Abyss", { input: Input.Liberation, animFrames: 137,
  blocks: { swap: 141 }, timestop: [0, 135], motionStop: [0, 127], castPriority: 10, cooldown: 60 * 16,
  node: Node.Liberation, genre: Genre.Liberation, type: Type.Liberation,
  bullets: [{ hitFrame: 126, mv: 152090, offtune: 53760 }], castEnergy: -12500 });

// --- intro / outro
const Intro = roverAction("Intro - Instant of Annihilation", { input: Input.Intro, endPosition: Position.Midair,
  animFrames: 54, blocks: { swap: 38 }, motionStop: [0, 38], animPriority: { 0: 11, 49: 1 }, castPriority: 11,
  node: Node.Intro, genre: Genre.Intro, type: Type.Intro,
  bullets: [{ hitFrame: 42, mv: 19881, energy: 1000, offtune: 1867, forte1: 30 }] });
/** Soundweaver: a Havoc Field, 3 ticks over 6s, lumped into one action. No Skill Attributes/
 *  Damage Data table on the page at all, so energy/concerto/offtune stay 0 — a real absence. */
const Outro = roverAction("Outro - Soundweaver", { genre: Genre.Outro, type: Type.Outro,
  bullets: [{ hitFrame: 0, mv: 42990 }], input: Input.SwapOut, minConcerto: 10000, castConcerto: -10000});

/* ------------------------------------------------------------------------------------ buffs */

/** Metamorph (Inherent Skill): +20% Havoc DMG Bonus while Dark Surge is held. */
const RH_INHERENT_1 = new Inherent({
  name: "Inherent: Metamorph",
  applyStats: () => { if (isHeld(DARK_SURGE)) addStat(Stat.DmgBonus, 20, Attribute.Havoc); },
});
/** Bleak Crescendo (Inherent Skill): +1 Energy per Basic Attack hit while in Dark Surge (its own
 *  1/s ICD not modelled, same as every other ICD-gated passive elsewhere). */
const RH_INHERENT_2 = new Inherent({
  name: "Inherent: Bleak Crescendo",
  updateDebuffs: () => {
    if (isHeld(DARK_SURGE) && casting(Genre.Basic)) addGain({ energy: 100 });
  }
});

/** S4 Annihilated Silence: a genuine enemy debuff (target-side RES shred, not a personal ignore),
 *  its stated 20s. Trigger in `ROVER_S4` below. */
const S4_RES_SHRED = new Debuff({
  name: "Havoc Rover S4: Annihilated Silence",
  duration: 60 * 20,
  applyStats: () => addEnemyStat(EnemyStat.ResReduce, 10, Attribute.Havoc),
});

// stat-tree bonus alone, its own piece of gear so it's independently identifiable from his kit
const ROVER_TALENTS = new Talent({
  name: "Havoc Rover: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.DmgBonus, 12, Attribute.Havoc]],
});

/** Him, as a Resonator: name/element/weapon, every grant/spend/queue rule his kit needs, and his
 *  own base stat line. `Tier.Free` — see the file header. */
const ROVER_HAVOC_RESONATOR = new Resonator({
  id: 1604,
  body: Body.FemaleM,
  tags: [PROTAGONIST],
  release: 1.0,
  name: "Havoc Rover",
  altName: "Rover: Havoc",
  talent: ROVER_TALENTS,
  inherent1: RH_INHERENT_1,
  inherent2: RH_INHERENT_2,
  element: Attribute.Havoc,
  weapon: WeaponType.Sword,
  color: "#c63a9c",
  actions: [BA1, BA1.swapIn(), BA2, BA3, BA4, BA5, MA, MA_SWAPIN, DC, HA, FHA, EBA1, EBA1.swapIn(), EBA2, EBA3, EBA4,
    EBA5, EMA, EMA.swapIn(), EDC, EHA, EHA2, EHA2.onInput(Input.Basic), Skill, ESkill, Liberation, Intro, Outro],
  maxEnergy: 12500,
  maxForte1: 100,
  tier: Rarity.FreeS6,

  stats: [[Stat.BaseHp, 10825], [Stat.BaseAtk, 412.5], [Stat.BaseDef, 1258.8866]],
});

/* -------------------------------------------------------------------------------- sequences */
// All six live here as their own always-equipped gear pieces (Tier.Free), each owning
// its own trigger rather than the central Resonator updateBuffs() above.

const ROVER_S1 = new Sequence({
  name: "Havoc Rover S1: Cryptic Insight", stats: [[Stat.DmgBonus, 30, Type.Skill]],
});

// S2 Waning Crescent: resets Resonance Skill's cooldown on entering Dark Surge — read off this
// node by Devastation itself
const ROVER_S2 = new Sequence({ name: "Havoc Rover S2: Waning Crescent" });

// S3 Surging Resonance: a heal — out of scope, a genuine no-op, held for the name only
const ROVER_S3 = new Sequence({ name: "Havoc Rover S3: Surging Resonance" });

// S4 Annihilated Silence's own trigger — payout lives in S4_RES_SHRED above
const ROVER_S4 = new Sequence({
  name: "Havoc Rover S4: Annihilated Silence",
  afterAction: () => {
    if (runningAction(FHA) || runningAction(Liberation)) applyEnemy(S4_RES_SHRED, 1);
  },
});

// S5 Aeon Symphony: +50% DMG Multiplier on Enhanced Basic Attack Stage 5 specifically
const ROVER_S5 = new Sequence({
  name: "Havoc Rover S5: Aeon Symphony",
  applyStats: () => { if (runningAction(EBA5)) addStat(Stat.MulMv, 50); },
});

// S6 Ebbing Undercurrent: +25% Crit Rate while Dark Surge is held
const ROVER_S6 = new Sequence({
  name: "Havoc Rover S6: Ebbing Undercurrent",
  applyStats: () => { if (isHeld(DARK_SURGE)) addStat(Stat.CritRate, 25); },
});

const BA123 = new ActionGroup("Basic - Tuneslayer 123", [BA1, BA2, BA3]);
const EBA12345 = new ActionGroup("Forte Basic - Umbra 12345", [EBA1, EBA2, EBA3, EBA4, EBA5]);

// whichever Outro-input press is valid: the Outro with a full bar, else the Swap, keeping the bar for the next visit
const OutroOrSwap = new Action("Outro Or Swap Resolver", { genre: Genre.Outro, resolve: () => pickInput(currentMember(),
  Input.SwapOut)! });

const RH_ROTATION = new Rotation([
  START, BA1.insta(), Liberation, Skill.insta(), SWAP,
  
  SWAPIN, BA123, JUMP,
  Intro, MA, Skill, NM_CROWNLESS.dash(),
  BA123, FHA, NM_CROWNLESS.dash(),
  EBA12345, ESkill, Liberation,
  EBA12345, OutroOrSwap,
]);
// TODO double intro rot when possible

/* ----------------------------------------------------------------------------------- loadout */

// his real 43311 build: resonator + talents + both Inherent Skills + Forte Circuit + all six
// sequence nodes (Tier.Free), weapon, mainslot echo, sonata pieces, mainstat/substat
export const ROVER_HAVOC = new Loadout({
  id: 16041,
  resonator: ROVER_HAVOC_RESONATOR,
  weapons: [RED_SPRING, EMERALD_OF_GENESIS, BLAZING_BRILLIANCE, LUMINGLOSS],
  echoes: new Echoes({
    sets: [new EchoLoadout(NM_CROWNLESS_MAINSLOT, HAVOC_ECLIPSE_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Havoc3, Mainstat.ATK1),
    substats: substats(Substat.CritRate, Substat.CritDmg, Substat.Basic, Substat.AtkPct, Substat.FlatAtk,
      Substat.Skill),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.Basic, Substat.AtkPct, Substat.FlatAtk,
      Substat.Skill, Substat.Heavy),
  }),
  rotation: { 6: RH_ROTATION },
  sequences: [ROVER_S1, ROVER_S2, ROVER_S3, ROVER_S4, ROVER_S5, ROVER_S6],
});

export const ROVER_HAVOC_SUB = new Loadout({
  id: 16042,
  resonator: ROVER_HAVOC_RESONATOR,
  weapons: [EMERALD_OF_GENESIS, RED_SPRING, BLAZING_BRILLIANCE, LUMINGLOSS],
  echoes: new Echoes({
    sets: [new EchoLoadout(NM_CROWNLESS_MAINSLOT, HAVOC_ECLIPSE_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Havoc3, Mainstat.ATK1),
    substats: substats(Substat.CritRate, Substat.CritDmg, Substat.Basic, Substat.AtkPct, Substat.FlatAtk,
      Substat.Skill),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.Basic, Substat.AtkPct, Substat.FlatAtk,
      Substat.Skill, Substat.Heavy),
  }),
  rotation: { 6: RH_ROTATION },
  sequences: [ROVER_S1, ROVER_S2, ROVER_S3, ROVER_S4, ROVER_S5, ROVER_S6],
});
