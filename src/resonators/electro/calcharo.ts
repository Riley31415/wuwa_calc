/**
 * Calcharo, a free standard 5-star Electro Broadblade main DPS (`Rarity.FreeS0`: costed from S0, S1-S6
 * in their own block below).
 *
 * Cruelty (forte1, max 3): each Extermination Order stage banks 1 on its first hit, never inside
 * Deathblade Gear. At 3, Heavy Attack is Mercy, which spends all 3 (Bloodshed Awaken: +10% Liberation
 * DMG Bonus for 15s).
 *
 * Deathblade Gear (11s, off Phantom Etching): Basic Attack is Hounds Roar (5 stages), Heavy Attack and
 * Dodge Counter deal Liberation DMG. Killing Intent (forte2, max 5): Phantom Etching fills it (iris), each
 * Hounds Roar stage banks 1; at 5 Basic Attack is Death Messenger, which spends all 5. Once the gear has
 * ended, the next Intro is "Necessary Means" (`NECESSARY_MEANS` held, `DEATHBLADE` gone).
 *
 * Shadowy Raid (Outro): a Phantom's slash, 195.98% + 391.96% Electro DMG.
 *
 * MVs, energy, concerto and off-tune off nanoka.cc (character 1301, 4.0.0 data), its damage ids checked
 * against encore.moe's. Frames, hits, priorities, Cruelty/Killing Intent per stage and "Necessary
 * Means"' 10 Concerto off iriscalcs.moe (Nov 29 2026, its simulator's timelines). iris lists a fifth
 * Dodge Counter hit (a second 85.47% at 40) the kit row doesn't: the row's four stay. Its second
 * "Extermination Order Stage 3" (1301640, 5 hits, 5s cooldown) has no text behind it and is left out.
 *
 * PREDICTED, no source gives it: Extermination Order's stage window ("not activated again in a while")
 * has no duration, so it stands until used or swapped out.
 */
import { Rarity, Stat, Attribute, WeaponType, Type, Subtype, Cast, Node, Scaling, Position, Input, BuffTarget } from "../../engine/stats.js";
import { Buff, Talent, Inherent, Sequence, Resonator, Loadout, EchoLoadout } from "../../engine/gear.js";
import { applyCurrent, isHeld, revokeCurrent, addGain, addStat, runningAnyOf, onAction, queue } from "../../engine/context.js";
import { Action, ActionGroup, Rotation, START, SUCCESSFUL_DODGE, SWAP } from "../../engine/rotation.js";
import { OLD_FANG, LUSTROUS_RAZOR, NEW_STD_BRAUDBLADE, DISCORD } from "../../weapons/standard.js";
import { AUTUMNTRACE } from "../../weapons/battlepass.js";
import { NM_MEPHIS_MAINSLOT, VOID_THUNDER_5PC, NM_MEPHIS } from "../../echoes/jinzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { AGES_OF_HARVEST, KUMOKIRI, WILDFIRE_MARK } from "../../weapons/broadblade.js";

/* ----------------------------------------------------------------------------------- actions */

function calcharoAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Electro, scaling: Scaling.Atk, ...def });
}

/** Deathblade Gear: 11s off Phantom Etching. */
const DEATHBLADE = new Buff({ name: "Calcharo: Deathblade Gear", duration: 60 * 11 });
/** "After Deathblade Gear state ends, Calcharo's next Intro Skill is replaced with 'Necessary Means'". */
const NECESSARY_MEANS = new Buff({ name: "Calcharo: Necessary Means (ready)" });
/** Extermination Order's next stage, open until pressed or switched out. */
const EO_STAGE2 = new Buff({ lostOnSwap: true });
const EO_STAGE3 = new Buff({ lostOnSwap: true });

// --- Normal Attack: Gnawing Fangs; a swap-in opens on Stage 2 (`BA2.swapIn()`). iris's swap-in entry
//     (1301500) banks 100 Energy/200 Concerto/3200 off-tune, but the engine casts the written BA2
const BA1 = calcharoAction("Basic - Gnawing Fangs 1", { input: Input.Basic, castPosition: Position.Grounded, animFrames: 28, animPriority: { 0: 2 }, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 11, mv: 4573, energy: 57, concerto: 115, offtune: 1840 },
    { hitFrame: 20, mv: 4573, energy: 57, concerto: 115, offtune: 1840 },
  ]});
const BA2 = calcharoAction("Basic - Gnawing Fangs 2", { input: Input.Basic, inputPriority: 1, after: [BA1], animFrames: 31, animPriority: { 0: 2 }, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 26, mv: 9941, energy: 125, concerto: 250, offtune: 4000 },
  ]});
const BA3 = calcharoAction("Basic - Gnawing Fangs 3", { input: Input.Basic, inputPriority: 1, after: [BA2], animFrames: 70, animPriority: { 0: 2 }, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 33, mv: 8518, energy: 107, concerto: 214, offtune: 3424 },
    { hitFrame: 49, mv: 4259, energy: 53, concerto: 107, offtune: 1712 },
    { hitFrame: 55, commitFrame: 49, mv: 4259, energy: 53, concerto: 107, offtune: 1712 },
    { hitFrame: 60, commitFrame: 49, mv: 4259, energy: 53, concerto: 107, offtune: 1712 },
  ]});
const BA4 = calcharoAction("Basic - Gnawing Fangs 4", { input: Input.Basic, inputPriority: 1, after: [BA3], animFrames: 87, animPriority: { 0: 2 }, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 24, mv: 7951, energy: 99, concerto: 199, offtune: 3192 },
    { hitFrame: 36, mv: 10601, energy: 133, concerto: 266, offtune: 4256 },
    { hitFrame: 64, mv: 7951, energy: 99, concerto: 199, offtune: 3192 },
  ]});
const HA = calcharoAction("Heavy - Gnawing Fangs", { input: Input.BasicHold, animFrames: 66, animPriority: { 0: 2 }, castPriority: 2, node: Node.Normal, cast: Cast.Heavy, type: Type.Heavy, bullets: [
    { hitFrame: 35, mv: 4136, energy: 52, concerto: 104, offtune: 1664 },
    { hitFrame: 39, mv: 4136, energy: 52, concerto: 104, offtune: 1664 },
    { hitFrame: 45, mv: 4136, energy: 52, concerto: 104, offtune: 1664 },
    { hitFrame: 51, mv: 4136, energy: 52, concerto: 104, offtune: 1664 },
    { hitFrame: 56, mv: 4136, energy: 52, concerto: 104, offtune: 1664 },
  ]});
// a Plunging Attack
const MA = calcharoAction("Mid-air - Gnawing Fangs", { input: Input.Basic, castPosition: Position.Midair, endPosition: Position.Grounded, animFrames: 68, animPriority: { 0: 6 }, castPriority: 6, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 32, mv: 12327, energy: 51, concerto: 100, offtune: 4960 },
  ]});
// the hidden +10 Concerto every dodge counter carries
const DC = calcharoAction("Dodge Counter - Gnawing Fangs", { input: Input.Basic, inputPriority: 10, after: [SUCCESSFUL_DODGE], animFrames: 60, animPriority: { 0: 2, 53: 1 }, castPriority: 2, node: Node.Normal, cast: Cast.DodgeCounter, type: Type.Basic, bullets: [
    { hitFrame: 5, mv: 6648, energy: 83, concerto: 186, offtune: 1555 },
    { hitFrame: 13, commitFrame: 5, mv: 6648, energy: 83, concerto: 186, offtune: 1555 },
    { hitFrame: 20, commitFrame: 5, mv: 6648, energy: 83, concerto: 186, offtune: 1555 },
    { hitFrame: 39, mv: 8547, energy: 107, concerto: 240, offtune: 2000 },
  ], castConcerto: 1000});

// --- Resonance Skill: Extermination Order, 3 stages that leave the Basic chain standing, their hits
//     kept from frame 1; each banks 1 Cruelty on its first hit outside Deathblade Gear, and 4 Concerto
const EOS = calcharoAction("Skill - Extermination Order 1", { input: Input.Skill, keepsChain: true, animFrames: 25, animPriority: { 0: 4, 24: 2 }, castPriority: 4, cooldown: 60 * 10, node: Node.Skill, cast: Cast.Skill, type: Type.Skill, bullets: [
    { hitFrame: 16, commitFrame: 1, mv: 5157, energy: 94, offtune: 984, updateDebuffs: () => { if (!isHeld(DEATHBLADE)) addGain({ forte1: 1 }); } },
    { hitFrame: 22, commitFrame: 1, mv: 5157, energy: 94, offtune: 984 },
    { hitFrame: 23, commitFrame: 1, mv: 6876, energy: 126, offtune: 1312 },
  ], castConcerto: 400,
  updateBuffs: () => { applyCurrent(EO_STAGE2, 1); },
});
const EOS2 = calcharoAction("Skill - Extermination Order 2", { input: Input.Skill, inputPriority: 1, holds: EO_STAGE2, keepsChain: true, animFrames: 55, animPriority: { 0: 5, 54: 2 }, castPriority: 5, node: Node.Skill, cast: Cast.Skill, type: Type.Skill, bullets: [
    { hitFrame: 28, commitFrame: 1, mv: 7736, energy: 142, offtune: 2352, updateDebuffs: () => { if (!isHeld(DEATHBLADE)) addGain({ forte1: 1 }); } },
    { hitFrame: 49, commitFrame: 1, mv: 7736, energy: 142, offtune: 2352 },
    { hitFrame: 70, commitFrame: 1, mv: 10314, energy: 189, offtune: 3136 },
  ], castConcerto: 400,
  updateBuffs: () => {
    revokeCurrent(EO_STAGE2);
    applyCurrent(EO_STAGE3, 1);
  },
});
const EOS3 = calcharoAction("Skill - Extermination Order 3", { input: Input.Skill, inputPriority: 1, holds: EO_STAGE3, keepsChain: true, animFrames: 69, animPriority: { 0: 6, 56: 2 }, castPriority: 6, node: Node.Skill, cast: Cast.Skill, type: Type.Skill, bullets: [
    { hitFrame: 26, mv: 21487, energy: 395, offtune: 3732, updateDebuffs: () => { if (!isHeld(DEATHBLADE)) addGain({ forte1: 1 }); } },
    { hitFrame: 47, mv: 21487, energy: 395, offtune: 3732 },
  ], castConcerto: 400,
  updateBuffs: () => { revokeCurrent(EO_STAGE3); },
});
const EXTERMINATION_ORDER = new Set<Action>([EOS, EOS2, EOS3]);

// --- Forte Circuit: Mercy, Heavy Attack at 3 Cruelty; spends all 3
const Mercy = calcharoAction("Forte Heavy - Mercy", { input: Input.BasicHold, inputPriority: 2, minForte1: 3, animFrames: 125, animPriority: { 0: 2 }, castPriority: 2, node: Node.Forte, cast: Cast.Heavy, type: Type.Heavy, bullets: [
    { hitFrame: 35, mv: 3911, offtune: 1576 },
    { hitFrame: 39, mv: 3911, offtune: 1576 },
    { hitFrame: 45, mv: 3911, offtune: 1576 },
    { hitFrame: 51, mv: 3911, offtune: 1576 },
    { hitFrame: 56, mv: 3911, offtune: 1576 },
    { hitFrame: 92, mv: 3911, offtune: 1576 },
    { hitFrame: 101, mv: 3911, offtune: 1576 },
    { hitFrame: 110, mv: 3911, offtune: 1576 },
    { hitFrame: 120, commitFrame: 110, mv: 7822, offtune: 3152 },
  ], castForte1: -3, castEnergy: 600, castConcerto: 600});

// --- Resonance Liberation: Phantom Etching, into Deathblade Gear with a full Killing Intent (iris's 5)
const Liberation = calcharoAction("Liberation - Phantom Etching", {
  input: Input.Liberation, animFrames: 101, animPriority: { 0: 10 }, castPriority: 10, timestop: [0, 101], motionStop: [0, 100], noSwapFrames: 104, cooldown: 60 * 20,
  node: Node.Liberation, cast: Cast.Liberation, type: Type.Liberation, bullets: [
    { hitFrame: 85, mv: 59643, offtune: 168000 },
  ], castConcerto: 2000, castEnergy: -12500,
  // Killing Intent stands only inside the gear: each one starts on the 5 this cast banks
  resetForte2: true, castForte2: 5,
  updateBuffs: () => {
    applyCurrent(DEATHBLADE, 1);
    applyCurrent(NECESSARY_MEANS, 1);
  },
});

// --- Deathblade Gear: Hounds Roar over the Basic chain, each stage banking 1 Killing Intent
const HR1 = calcharoAction("Basic - Hounds Roar 1", { input: Input.Basic, inputPriority: 1, holds: DEATHBLADE, animFrames: 17, animPriority: { 0: 2 }, castPriority: 2, node: Node.Liberation, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 8, mv: 8807, energy: 62, concerto: 250, offtune: 2000, forte2: 1 },
  ]});
const HR2 = calcharoAction("Basic - Hounds Roar 2", { input: Input.Basic, inputPriority: 2, after: [HR1], holds: DEATHBLADE, animFrames: 31, animPriority: { 0: 2 }, castPriority: 2, node: Node.Liberation, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 12, mv: 3523, energy: 25, concerto: 100, offtune: 800, forte2: 1 },
    { hitFrame: 12, mv: 5284, energy: 37, concerto: 150, offtune: 1200 },
    { hitFrame: 24, mv: 3523, energy: 25, concerto: 100, offtune: 800 },
    { hitFrame: 24, mv: 5284, energy: 37, concerto: 150, offtune: 1200 },
  ]});
const HR3 = calcharoAction("Basic - Hounds Roar 3", { input: Input.Basic, inputPriority: 2, after: [HR2], holds: DEATHBLADE, animFrames: 40, animPriority: { 0: 2 }, castPriority: 2, node: Node.Liberation, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 9, mv: 16384, energy: 150, concerto: 600, offtune: 4800, forte2: 1 },
  ]});
const HR4 = calcharoAction("Basic - Hounds Roar 4", { input: Input.Basic, inputPriority: 2, after: [HR3], holds: DEATHBLADE, animFrames: 54, animPriority: { 0: 2 }, castPriority: 2, node: Node.Liberation, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 3, mv: 3482, energy: 33, concerto: 133, offtune: 1067, forte2: 1 },
    { hitFrame: 12, mv: 3482, energy: 33, concerto: 133 },
    { hitFrame: 20, mv: 3482, energy: 33, concerto: 133 },
    { hitFrame: 26, mv: 3482, energy: 33, concerto: 133 },
    { hitFrame: 35, mv: 3482, energy: 33, concerto: 133 },
    { hitFrame: 41, mv: 3482, energy: 33, concerto: 133 },
  ]});
const HR5 = calcharoAction("Basic - Hounds Roar 5", { input: Input.Basic, inputPriority: 2, after: [HR4], holds: DEATHBLADE, animFrames: 55, animPriority: { 0: 2 }, castPriority: 2, node: Node.Liberation, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 25, mv: 15019, energy: 106, concerto: 424, offtune: 3400, forte2: 1 },
    { hitFrame: 25, mv: 15019, energy: 106, concerto: 424, offtune: 3400 },
  ]});
const DBHA = calcharoAction("Heavy - Gnawing Fangs (Deathblade Gear)", { input: Input.BasicHold, inputPriority: 1, holds: DEATHBLADE, animFrames: 66, animPriority: { 0: 2 }, castPriority: 2, node: Node.Liberation, cast: Cast.Heavy, type: Type.Liberation, bullets: [
    { hitFrame: 35, mv: 6203, energy: 64, concerto: 129, offtune: 2064 },
    { hitFrame: 39, mv: 6203, energy: 64, concerto: 129, offtune: 2064 },
    { hitFrame: 45, mv: 6203, energy: 64, concerto: 129, offtune: 2064 },
    { hitFrame: 51, mv: 6203, energy: 64, concerto: 129, offtune: 2064 },
    { hitFrame: 56, mv: 6203, energy: 64, concerto: 129, offtune: 2064 },
  ]});
const DBDC = calcharoAction("Dodge Counter - Gnawing Fangs (Deathblade Gear)", { input: Input.Basic, inputPriority: 11, after: [SUCCESSFUL_DODGE], holds: DEATHBLADE, animFrames: 60, animPriority: { 0: 2 }, castPriority: 2, node: Node.Liberation, cast: Cast.DodgeCounter, type: Type.Liberation, bullets: [
    { hitFrame: 5, mv: 5699, energy: 37, concerto: 133, offtune: 960 },
    { hitFrame: 13, mv: 5699, energy: 37, concerto: 133, offtune: 960 },
    { hitFrame: 21, mv: 5699, energy: 37, concerto: 133, offtune: 960 },
    { hitFrame: 29, mv: 5699, energy: 37, concerto: 133, offtune: 960 },
    { hitFrame: 39, mv: 5699, energy: 37, concerto: 133, offtune: 960 },
    { hitFrame: 46, mv: 5699, energy: 37, concerto: 133, offtune: 960 },
  ], castConcerto: 1000});

/** S6 The Ultimatum: two Phantoms off Death Messenger, 100% each, Liberation DMG. */
// PLACEHOLDER FRAMES: iris has no Phantom hit
const UltimatumPhantom = calcharoAction("Forte Heavy - Death Messenger (S6 Phantom)", { node: Node.Forte, type: Type.Liberation, subtype: Subtype.Coordinated, bullets: [
    { hitFrame: 60, commitFrame: 0, mv: 10000 },
  ]});

// --- Forte Circuit: Death Messenger, Basic Attack at 5 Killing Intent; spends all 5, Liberation DMG
const DeathMessenger = calcharoAction("Forte Heavy - Death Messenger", { input: Input.Basic, inputPriority: 3, holds: DEATHBLADE, minForte2: 5, animFrames: 125, animPriority: { 0: 2 }, castPriority: 2, node: Node.Forte, cast: Cast.Heavy, type: Type.Liberation, bullets: [
    { hitFrame: 35, mv: 9777, offtune: 1576 },
    { hitFrame: 39, mv: 9777, offtune: 1576 },
    { hitFrame: 45, mv: 9777, offtune: 1576 },
    { hitFrame: 51, mv: 9777, offtune: 1576 },
    { hitFrame: 56, mv: 9777, offtune: 1576 },
    { hitFrame: 92, mv: 9777, offtune: 1576 },
    { hitFrame: 101, mv: 9777, offtune: 1576 },
    { hitFrame: 110, mv: 9777, offtune: 1576 },
    { hitFrame: 120, commitFrame: 110, mv: 19553, offtune: 3152 },
  ], castForte2: -5, castEnergy: 500, castConcerto: 1000,
  updateBuffs: () => {
    if (!isHeld(CA_S6)) return;
    queue(UltimatumPhantom);
    queue(UltimatumPhantom);
  },
});

// --- Intro: Wanted Outlaw, or "Necessary Means" once Deathblade Gear has ended
const Intro = calcharoAction("Intro - Wanted Outlaw", { input: Input.Intro, endPosition: Position.Grounded, animFrames: 95, animPriority: { 0: 11 }, castPriority: 11, motionStop: [0, 46], noSwapFrames: 84, node: Node.Intro, cast: Cast.Intro, type: Type.Intro, bullets: [
    { hitFrame: 45, mv: 5965, energy: 300, offtune: 3353 },
    { hitFrame: 49, mv: 3977, energy: 200, offtune: 2236 },
    { hitFrame: 60, mv: 5965, energy: 300, offtune: 3353 },
    { hitFrame: 63, mv: 3977, energy: 200, offtune: 2236 },
  ], castConcerto: 1000});
const NMIntro = calcharoAction("Intro - Necessary Means", { input: Input.Intro, inputPriority: 1, holds: NECESSARY_MEANS, lacks: DEATHBLADE, endPosition: Position.Grounded, animFrames: 152, animPriority: { 0: 12 }, castPriority: 12, motionStop: [0, 96], noSwapFrames: 138, node: Node.Liberation, cast: Cast.Intro, type: Type.Intro, bullets: [
    { hitFrame: 101, mv: 19881, energy: 500, offtune: 3040 },
    { hitFrame: 109, mv: 19881, energy: 500, offtune: 3040 },
  ], castConcerto: 1000,
  updateBuffs: () => { revokeCurrent(NECESSARY_MEANS); },
});
const INTROS = new Set<Action>([Intro, NMIntro]);

/** Shadowy Raid: the Phantom's slash for the incoming Resonator. */
const Outro = calcharoAction("Outro - Shadowy Raid", {
  animFrames: 0, cast: Cast.Outro, type: Type.Outro, input: Input.SwapOut, minConcerto: 10000, castConcerto: -10000,
  bullets: [{ hitFrame: 0, mv: 19598 }, { hitFrame: 0, mv: 39196 }],
});

/* ------------------------------------------------------------------------------------ buffs */

/** Bloodshed Awaken (Inherent): +10% Liberation DMG Bonus for 15s off Mercy. */
const BLOODSHED_AWAKEN = new Buff({ name: "Inherent: Bloodshed Awaken", duration: 60 * 15, stats: [[Stat.DmgBonus, 10, Type.Liberation]] });
const CA_INHERENT_1 = new Inherent({
  name: "Inherent: Bloodshed Awaken",
  grants: [{ on: onAction(Mercy), buff: BLOODSHED_AWAKEN }],
});
/** Revenant Rush (Inherent): damage taken down after Death Messenger — nothing this calculator reads. */
const CA_INHERENT_2 = new Inherent({ name: "Inherent: Revenant Rush" });

/** S1 Covert Negotiation: an Extermination Order hit restores 10 Energy, once every 20s. */
const COVERT_NEGOTIATION_CD = new Buff({ duration: 60 * 20 });
const CA_S1 = new Sequence({
  name: "Calcharo S1: Covert Negotiation",
  afterHit: () => {
    if (!runningAnyOf(EXTERMINATION_ORDER) || isHeld(COVERT_NEGOTIATION_CD)) return;
    addGain({ energy: 1000 });
    applyCurrent(COVERT_NEGOTIATION_CD, 1);
  },
});
/** S2 Zero-Sum Game: +30% Resonance Skill DMG Bonus for 15s after either Intro. */
const ZERO_SUM_GAME = new Buff({ name: "Calcharo S2: Zero-Sum Game", duration: 60 * 15, stats: [[Stat.DmgBonus, 30, Type.Skill]] });
const CA_S2 = new Sequence({
  name: "Calcharo S2: Zero-Sum Game",
  grants: [{ on: onAction(Intro, NMIntro), buff: ZERO_SUM_GAME }],
});
/** S3 Iron Fist Diplomacy: +25% Electro DMG Bonus in Deathblade Gear. */
const CA_S3 = new Sequence({
  name: "Calcharo S3: Iron Fist Diplomacy",
  applyStats: () => { if (isHeld(DEATHBLADE)) addStat(Stat.DmgBonus, 25, Attribute.Electro); },
});
/** S4 Dark Alliance: +20% Electro DMG Bonus to the whole team for 30s off Shadowy Raid. */
const DARK_ALLIANCE = new Buff({ name: "Calcharo S4: Dark Alliance", duration: 60 * 30, stats: [[Stat.DmgBonus, 20, Attribute.Electro]] });
const CA_S4 = new Sequence({
  name: "Calcharo S4: Dark Alliance",
  grants: [{ on: onAction(Outro), buff: DARK_ALLIANCE, to: BuffTarget.Team }],
});
/** S5 Unconventional Compact: both Intros deal 50% more DMG. */
const CA_S5 = new Sequence({
  name: "Calcharo S5: Unconventional Compact",
  applyStats: () => { if (runningAnyOf(INTROS)) addStat(Stat.TotalDmg, 50); },
});
/** S6 The Ultimatum: Death Messenger summons two Phantoms (`UltimatumPhantom`). */
const CA_S6 = new Sequence({ name: "Calcharo S6: The Ultimatum" });

const CALCHARO_TALENTS = new Talent({
  name: "Calcharo: Talents",
  stats: [[Stat.CritDmg, 16], [Stat.BonusAtk, 12]],
});

export const CALCHARO_RESONATOR = new Resonator({
  id: 1301,
  name: "Calcharo",
  stats: [[Stat.BaseHp, 10500], [Stat.BaseAtk, 437.5], [Stat.BaseDef, 1185.5534]],
  talent: CALCHARO_TALENTS,
  inherent1: CA_INHERENT_1,
  inherent2: CA_INHERENT_2,
  element: Attribute.Electro,
  weapon: WeaponType.Broadblade,
  color: "#795db5",
  actions: [BA1, BA2, BA2.swapIn(), BA3, BA4, HA, MA, DC, EOS, EOS2, EOS3, Mercy, Liberation,
    HR1, HR2, HR3, HR4, HR5, DBHA, DBDC, DeathMessenger, Intro, NMIntro, Outro],
  maxEnergy: 12500,
  maxForte1: 3,
  maxForte2: 5,
  tier: Rarity.FreeS0,
});

/* ---------------------------------------------------------------------------------- rotation */

const HR12 = new ActionGroup("Basic - Hounds Roar 12", [HR1, HR2]);
const EOS123 = new ActionGroup("Skill - Extermination Order 123", [EOS, EOS2, EOS3]);

// three Extermination Orders bank the Cruelty Mercy spends; the Liberation's full Killing Intent goes
// straight into Death Messenger, a Hounds Roar string refills it for the second, and a last string runs
// out the gear. the next Intro is "Necessary Means" once the gear is gone
const CA_ROTATION = new Rotation([

  Intro, NMIntro, 
  EOS123.firstHit(),
  Liberation, DeathMessenger, 
  HR12.hitDash(), HR12.hitDash(), HR1, DeathMessenger, 
  HR12.hitDash(), HR12.hitDash(), HR1, DeathMessenger, Mercy,
  NM_MEPHIS, Outro,
]);

/* ----------------------------------------------------------------------------------- loadout */

export const CALCHARO = new Loadout({
  id: 13011,
  resonator: CALCHARO_RESONATOR,
  weapons: [LUSTROUS_RAZOR, OLD_FANG[4]!, AGES_OF_HARVEST, WILDFIRE_MARK, NEW_STD_BRAUDBLADE, KUMOKIRI],
  echoes: new Echoes({
    sets: [new EchoLoadout(NM_MEPHIS_MAINSLOT, VOID_THUNDER_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Electro3, Mainstat.ER3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Liberation, Substat.FlatAtk, Substat.Basic),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Liberation, Substat.FlatAtk, Substat.Basic, Substat.Heavy),
  }),
  rotation: CA_ROTATION,
  sequences: [CA_S1, CA_S2, CA_S3, CA_S4, CA_S5, CA_S6],
});

// kept for a rotation that reaches them: the Heavies, the plunge, the dodge counters, the plain chain
void [BA2, BA3, BA4, HA, MA, DBHA, DC, DBDC];
