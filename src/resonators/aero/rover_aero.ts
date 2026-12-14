import { Rarity, Stat, Attribute, WeaponType, Type, Genre, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { PROTAGONIST } from "../../engine/def/gamebuff.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { coordinatedBuff } from "../../engine/hooks/buffs.js";
import { onAction, runningAction, applyCurrent, applyTeam, revokeTeam, applyEnemy, revokeEnemy, revokeCurrent, stacksOfEnemy, maxStackIncrease, isHeld, asSource, addStat, currentCast, forte1, queue } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { Action, SUCCESSFUL_DODGE } from "../../engine/def/action.js";
import { SWAPIN } from "../../engine/def/markers.js";
import { AERO_EROSION, SPECTRO_FRAZZLE, HAVOC_BANE, FUSION_BURST, GLACIO_CHAFE, ELECTRO_FLARE, HEALS, heal } from "../../engine/def/status.js";
import { BLOODPACTS_PLEDGE, BLOODPACT_AERO_AMP } from "../../weapons/standard.js";
import { FEATHER_EDGE } from "../../weapons/battlepass.js";
import { REJUV_5PC, HERON_MAINSLOT, MOONLIT_CLOUDS_5PC, BELL_BORNE_GEOCHELONE_MAINSLOT, FALLACY, BELL_BORNE_GEOCHELONE, HERON, FALLACY_MAINSLOT } from "../../echoes/jinzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { FLEURDELYS_MAINSLOT, WINDWARD_5PC, FLEURDELYS } from "../../echoes/rinascita.js";
import { tuneBreak, SWORD_BREAK } from "../../engine/def/tunebreak.js";

/* ----------------------------------------------------------------------------------- actions */

function roverAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Aero, scaling: Scaling.Atk, ...def });
}

/** Cloudburst Dance's opening: "press Normal Attack right after" Awakening Gale, the Intro or Razor
 *  Wind. Spent by Cloudburst Dance 1; no duration is stated. */
const CLOUDBURST_READY = new Buff({ name: "Aero Rover: Cloudburst Dance Ready" });

// --- basics, heavies, mid-air, dodge counter. Basic 3/4 and Dodge Counter are the small
//     Windstring (forte1) sources; the mid-air rows are the plain plunge, not Cloudburst Dance.
const BA1 = roverAction("Basic - Wind Cutter 1", { input: Input.Basic, castPosition: Position.Grounded, animFrames: 19,
  castPriority: 2, bullets: [{ hitFrame: 7, mv: 3531, energy: 76, concerto: 241, offtune: 2408 }], node: Node.Normal,
  genre: Genre.Basic, type: Type.Basic});
const BA2 = roverAction("Basic - Wind Cutter 2", { input: Input.Basic, inputPriority: 1, after: [BA1], animFrames: 44,
  castPriority: 2, node: Node.Normal, genre: Genre.Basic, type: Type.Basic, bullets: [
    { hitFrame: 15, mv: 4305, energy: 92, concerto: 294, offtune: 2936 },
    { hitFrame: 31, mv: 4305, energy: 92, concerto: 294, offtune: 2936 },
  ]});
const HA = roverAction("Heavy - Wind Cutter", { input: Input.BasicHold, animFrames: 31, animPriority: { 30: 2 },
  castPriority: 2, node: Node.Normal, genre: Genre.Heavy, type: Type.Heavy, bullets: [
    { hitFrame: 2, mv: 1791, energy: 39, concerto: 123, offtune: 1222 },
    { hitFrame: 11, commitFrame: 2, mv: 1791, energy: 39, concerto: 123, offtune: 1222 },
    { hitFrame: 21, commitFrame: 2, mv: 1791, energy: 39, concerto: 123, offtune: 1222 },
  ]});
// the Heavy: "Press Normal Attack right after casting the skill to perform Basic Attack Stage 3 directly"
const BA3 = roverAction("Basic - Wind Cutter 3", { input: Input.Basic, inputPriority: 1, after: [BA2, HA],
  animFrames: 56, castPriority: 2, node: Node.Normal, genre: Genre.Basic, type: Type.Basic, bullets: [
    { hitFrame: 12, mv: 5505, energy: 224, concerto: 715, offtune: 7144, forte1: 10 },
    { hitFrame: 36, mv: 199 },
    { hitFrame: 40, mv: 199 },
    { hitFrame: 44, mv: 199 },
    { hitFrame: 48, mv: 199 },
    { hitFrame: 52, mv: 199 },
    { hitFrame: 56, mv: 199 },
    { hitFrame: 60, mv: 199 },
    { hitFrame: 64, mv: 199 },
    { hitFrame: 68, mv: 199 },
    { hitFrame: 72, mv: 199 },
    { hitFrame: 76, mv: 199 },
    { hitFrame: 80, mv: 199 },
    { hitFrame: 84, mv: 199 },
    { hitFrame: 88, mv: 199 },
    { hitFrame: 92, mv: 199 },
    { hitFrame: 96, mv: 199 },
    { hitFrame: 100, mv: 199 },
    { hitFrame: 104, mv: 199 },
    { hitFrame: 108, mv: 199 },
    { hitFrame: 112, mv: 199 },
    { hitFrame: 116, mv: 199 },
    { hitFrame: 120, mv: 199 },
    { hitFrame: 124, mv: 199 },
    { hitFrame: 128, mv: 199 },
    { hitFrame: 132, mv: 199 },
  ]});
const MA = roverAction("Mid-air - Wind Cutter Plunge", { input: Input.Basic, castPosition: Position.Midair,
  endPosition: Position.Grounded, animFrames: 50, animPriority: { 50: 2 }, castPriority: 6,
  bullets: [{ hitFrame: 38, mv: 14076, energy: 52, concerto: 960, offtune: 9600 }], node: Node.Normal,
    genre: Genre.Basic,
  type: Type.Basic});
// the plunge: "Press Normal Attack shortly after landing to cast Basic Attack Stage 4"
const BA4 = roverAction("Basic - Wind Cutter 4", { input: Input.Basic, inputPriority: 1, after: [BA3, MA],
  animFrames: 44, castPriority: 2, bullets: [{ hitFrame: 23, mv: 7672, energy: 164, concerto: 524, offtune: 5232,
  forte1: 10 }], node: Node.Normal, genre: Genre.Basic, type: Type.Basic});
const DC = roverAction("Dodge Counter - Wind Cutter", { inputPriority: 10, animFrames: 56, animPriority: { 0: 8,
  36: 2 },
  input: Input.Basic, after: [SUCCESSFUL_DODGE], castPriority: 8, node: Node.Normal, genre: Genre.DodgeCounter,
  type: Type.Basic, bullets: [
    { hitFrame: 12, mv: 12543, energy: 374, concerto: 1195, offtune: 11944 },
    { hitFrame: 36, mv: 199 },
    { hitFrame: 40, mv: 199 },
    { hitFrame: 44, mv: 199 },
    { hitFrame: 48, mv: 199 },
    { hitFrame: 52, mv: 199 },
    { hitFrame: 56, mv: 199 },
    { hitFrame: 60, mv: 199 },
    { hitFrame: 64, mv: 199 },
    { hitFrame: 68, mv: 199 },
    { hitFrame: 72, mv: 199 },
    { hitFrame: 76, mv: 199 },
    { hitFrame: 80, mv: 199 },
    { hitFrame: 84, mv: 199 },
    { hitFrame: 88, mv: 199 },
    { hitFrame: 92, mv: 199 },
    { hitFrame: 96, mv: 199 },
    { hitFrame: 100, mv: 199 },
    { hitFrame: 104, mv: 199 },
    { hitFrame: 108, mv: 199 },
    { hitFrame: 112, mv: 199 },
    { hitFrame: 116, mv: 199 },
    { hitFrame: 120, mv: 199 },
    { hitFrame: 124, mv: 199 },
    { hitFrame: 128, mv: 199 },
    { hitFrame: 132, mv: 199, forte1: 10 },
  ]});
// "Hold Normal Attack after casting Basic Attack Stage 3, Dodge Counter, or Heavy Attack"; Cloudburst
// Dance (a Mid-air Attack) follows it "right after", so it leaves him airborne
const RazorWind = roverAction("Heavy - Razor Wind", { input: Input.BasicHold, after: [BA3, DC, HA],
  endPosition: Position.Midair, animFrames: 38, castPriority: 4, node: Node.Normal, genre: Genre.Heavy,
    type: Type.Heavy,
  updateBuffs: () => applyCurrent(CLOUDBURST_READY, 1), bullets: [
    { hitFrame: 8, mv: 3637, energy: 78, concerto: 249, offtune: 2481 },
    { hitFrame: 20, mv: 4446, energy: 95, concerto: 304, offtune: 3032 },
  ]});

// --- resonance skill: Awakening Gale on the ground, Skyfall Severance from mid-air, which trades
//     every other element's own Negative Status on the target for a stack of Aero Erosion each
//     (the swap itself is on its bullets, CONVERT_TO_EROSION below)
// "at max Windstrings, Awakening Gale becomes Unbound Flow"
// "Jump up into the mid-air and slash"; in mid-air the Skill is Skyfall Severance instead
const Skill = roverAction("Skill - Awakening Gale", { input: Input.Skill, castPosition: Position.Grounded,
  endPosition: Position.Midair, animFrames: 64, animPriority: { 62: 2 }, castPriority: 4, cooldown: 60 * 3,
  updateBuffs: () => applyCurrent(CLOUDBURST_READY, 1), node: Node.Skill, genre: Genre.Skill, type: Type.Skill,
    bullets: [{ hitFrame: 20, mv: 6644, energy: 200, offtune: 3021 }, { hitFrame: 41, mv: 9966, energy: 300,
    offtune: 4532 }], castConcerto: 1000});
/** Strips every other element's Negative Status off the target and pays back a stack of Aero
 *  Erosion per stack removed — capped, as always, by the buff system, so Aeolian Realm's own +3 to
 *  that cap is what decides how much of a big strip actually lands. Every hit converts (wuwalab);
 *  past the first there is only what landed in between. */
const CONVERT_TO_EROSION = {
  updateDebuffs: () => {
    let removed = 0;
    for (const status of [SPECTRO_FRAZZLE, HAVOC_BANE, FUSION_BURST, GLACIO_CHAFE, ELECTRO_FLARE]) {
      removed += stacksOfEnemy(status);
      revokeEnemy(status);
    }
    if (removed > 0) applyEnemy(AERO_EROSION, removed);
  },
};
const SkyfallSeverance = roverAction("Skill - Skyfall Severance", {
  input: Input.Skill, castPosition: Position.Midair, animFrames: 56, animPriority: { 3: 6, 56: 2 }, castPriority: 4,
    cooldown: 60 * 12,
  node: Node.Skill, genre: Genre.Skill, type: Type.Skill, bullets: [
    { hitFrame: 9, mv: 2337, energy: 34, offtune: 1067, ...CONVERT_TO_EROSION },
    { hitFrame: 19, commitFrame: 9, mv: 2337, energy: 34, offtune: 1067, ...CONVERT_TO_EROSION },
    { hitFrame: 28, commitFrame: 9, mv: 2337, energy: 34, offtune: 1067, ...CONVERT_TO_EROSION },
    { hitFrame: 45, mv: 10515, energy: 150, offtune: 4800, ...CONVERT_TO_EROSION },
  ], castConcerto: 500,
});
/** Stage 1's swap window, frames 3-28 (wuwalab): leaving the field inside it with 60 Windstrings left queues Stage 2
 *  to play off field as Stage 1 ends. */
const UNBOUND_SWAP_WINDOW: Buff = new Buff({
  name: "Aero Rover: Unbound Flow Swap Window",
  duration: 25,
  updateBuffs: () => {
    if (!currentCast().swapOut || forte1() < 60) return;
    revokeCurrent(UNBOUND_SWAP_WINDOW);
    applyCurrent(UNBOUND_SWAP_QUEUED, 1);
  },
});
const UNBOUND_SWAP_QUEUED = new Buff({ name: "Aero Rover: Unbound Flow 2 Queued" });

// Unbound Flow itself heals nothing: wuwalab's "Unbound Flow (Healing)" (20% ATK, on-field) is S2's
// heal over time, its first at 0f of the cast that opens it
const UnboundFlow1 = roverAction("Forte Skill - Unbound Flow 1", { input: Input.Skill, inputPriority: 1, minForte1: 120,
  animFrames: 63, castPriority: 4, node: Node.Forte, genre: Genre.Skill, type: Type.Skill,
  afterAction: () => {
    revokeCurrent(UNBOUND_SWAP_WINDOW);
    if (!isHeld(UNBOUND_SWAP_QUEUED)) return;
    revokeCurrent(UNBOUND_SWAP_QUEUED);
    queue(UnboundFlow2Swap);
  },
  bullets: [
    { hitFrame: 0, element: null, type: null, subtype: null, updateDebuffs: () => {
      if (!isHeld(AR_S2)) return;
      applyCurrent(HEALS, 1);
      // a recast restarts the 3s clock rather than carrying the old window's
      revokeTeam(S2_HEALS);
      applyTeam(S2_HEALS, S2_HEALS.maxStacks);
    } },
    { hitFrame: 3, element: null, type: null, subtype: null,
      updateDebuffs: () => applyCurrent(UNBOUND_SWAP_WINDOW, 1) },
    { hitFrame: 6, mv: 3430, energy: 200, offtune: 5970 },
    { hitFrame: 11, commitFrame: 6, mv: 3430, energy: 200, offtune: 5970 },
    { hitFrame: 17, commitFrame: 6, mv: 3430, energy: 200, offtune: 5970 },
    { hitFrame: 22, commitFrame: 6, mv: 3430, energy: 200, offtune: 5970 },
    { hitFrame: 27, commitFrame: 6, mv: 3430, energy: 200, offtune: 5970 },
  ], castConcerto: 2000, castForte1: -60});
const UnboundFlow2 = roverAction("Forte Skill - Unbound Flow 2", { input: Input.Skill, inputPriority: 2,
  after: [UnboundFlow1], animFrames: 36, animPriority: { 34: 2 }, castPriority: 4,
  bullets: [{ hitFrame: 12, mv: 72303, energy: 2000, offtune: 28288 }], node: Node.Forte, genre: Genre.Skill,
  type: Type.Skill, castConcerto: 2000, castForte1: -60});
// the same Stage 2, played by itself off field off a swap in Stage 1's window
const UnboundFlow2Swap = UnboundFlow2.onInput(Input.Background);

// --- liberation / intro / outro. Storm's Echo hands the whole team Aeolian Realm (see below).
const Liberation = roverAction("Liberation - Omega Storm", { input: Input.Liberation, animFrames: 211, castPriority: 10,
  timestop: [0, 211], motionStop: [0, 211], cooldown: 60 * 24, node: Node.Liberation, genre: Genre.Liberation,
  type: Type.Liberation, bullets: [
    { hitFrame: 147, mv: 53679, offtune: 48000 },
    // the team heal, 4 frames after the hit (wuwalab)
    { hitFrame: 151, element: null, type: null, subtype: null, updateDebuffs: () => applyCurrent(HEALS, 1) },
  ], castEnergy: -15000 });
// Cloudburst Dance (a Mid-air Attack) follows it "right after", so it leaves him airborne
const Intro = roverAction("Intro - Relentless Squall", { input: Input.Intro, endPosition: Position.Midair,
  qteFrames: 34, motionStop: [0, 30], animFrames: 85, animPriority: { 85: 2 }, castPriority: 11, blocks: { swap: 67 },
  node: Node.Intro, genre: Genre.Intro, type: Type.Intro, bullets: [
    { hitFrame: 37, mv: 7953, energy: 400, offtune: 4586 },
    { hitFrame: 56, mv: 11929, energy: 600, offtune: 6879 },
  ], castForte1: 20,
  updateBuffs: () => applyCurrent(CLOUDBURST_READY, 1),
});

// --- forte circuit: Cloudburst Dance (a Mid-air Attack considered Resonance Skill DMG, and the
//     main Windstring source), then Unbound Flow, which replaces Awakening Gale at max gauge and
//     spends 60 Windstrings a stage.
// "Press Normal Attack right after casting Resonance Skill Awakening Gale / Intro Skill / Heavy Attack Razor Wind"
const Cloudburst1 = roverAction("Mid-air - Cloudburst Dance 1", { input: Input.Basic, inputPriority: 1,
  after: [Skill, Intro, RazorWind], castPosition: Position.Midair, holds: CLOUDBURST_READY, animFrames: 25,
  castPriority: 4,
  updateBuffs: () => revokeCurrent(CLOUDBURST_READY), bullets: [
    // the team heal lands as the press starts (wuwalab), ahead of the hit
    { hitFrame: 0, element: null, type: null, subtype: null, updateDebuffs: () => applyCurrent(HEALS, 1) },
    { hitFrame: 11, mv: 12880, energy: 92, concerto: 293, offtune: 2928, forte1: 25 },
  ], node: Node.Forte, genre: Genre.Basic, type: Type.Skill});
const Cloudburst2 = roverAction("Mid-air - Cloudburst Dance 2", { input: Input.Basic, inputPriority: 2,
  after: [Cloudburst1], castPosition: Position.Midair, animFrames: 27, animPriority: { 25: 2 }, castPriority: 4,
  bullets: [
    { hitFrame: 0, element: null, type: null, subtype: null, updateDebuffs: () => applyCurrent(HEALS, 1) },
    { hitFrame: 16, mv: 14147, energy: 101, concerto: 322, offtune: 3216, forte1: 25 },
  ], node: Node.Forte, genre: Genre.Basic, type: Type.Skill});
const Outro = roverAction("Outro - Storm's Echo", {
  genre: Genre.Outro, input: Input.SwapOut, minConcerto: 10000, castConcerto: -10000,
  updateBuffs: () => applyTeam(AEOLIAN_REALM, 1),
});

/* ------------------------------------------------------------------------------------ buffs */

/** Sand in the Storm (Inherent Skill): +20% ATK for 10s off the Intro. */
const SAND_IN_THE_STORM = new Buff({
  name: "Inherent: Sand in the Storm",
  duration: 60 * 10,
  stats: [[Stat.BonusAtk, 20]],
});
const AR_INHERENT_1 = new Inherent({
  name: "Inherent: Sand in the Storm",
  grants: [{ on: onAction(Intro), buff: SAND_IN_THE_STORM }],
});
/** Boundless Winds (Inherent Skill): +20% healing off Omega Storm — healing is out of scope, so
 *  this piece is held for the name. */
const AR_INHERENT_2 = new Inherent({ 
  name: "Inherent: Boundless Winds" // 20% healing mv
});

/** Aeolian Realm (Outro): the whole team holds it, 30s, so permanent uptime. Whoever holds it
 *  raises the target's Aero Erosion cap by 3 on their next hit — a 10s window every subsequent
 *  hit refreshes, and explicitly not stackable, so calling it on every hit is right: the engine
 *  only lets one gear raise a given cap once (see `State.enemyMaxSources`). */
const AEOLIAN_REALM = new Buff({
  name: "Aero Rover: Aeolian Realm",
  duration: 60 * 30,
  updateDebuffs: () => maxStackIncrease(AERO_EROSION, 3),
});

/** S4 Boundaries Shatter in an Instant: +15% Resonance Skill DMG Bonus for 5s off Cloudburst
 *  Dance. Trigger lives in AR_S4. */
const S4_SKILL_BONUS = new Buff({
  name: "Aero Rover S4: Boundaries Shatter in an Instant",
  duration: 60 * 5,
  stats: [[Stat.DmgBonus, 15, Type.Skill]],
});

/* -------------------------------------------------------------------------------- sequences */
// All six live here as their own always-equipped gear pieces (Tier.Free), each owning its
// own trigger rather than the central Resonator updateBuffs() below.

// S1 Storm Subsides in the Void: interruption resistance only — a genuine no-op, held for the name
const AR_S1 = new Sequence({ name: "Aero Rover S1: Storm Subsides in the Void" });

/** S2: casting Unbound Flow heals the on-field resonator every 3s for 30s — the first on Stage 1's
 *  0f marker bullet, then these ticks. The low-HP top-up never fires in this fight. */
const S2_HEALS = coordinatedBuff("Aero Rover S2: Glimmers Fade into the Dark (heals)", 30, () => ROVER_AERO_RESONATOR,
  heal, { every: 3 });
const AR_S2 = new Sequence({ name: "Aero Rover S2: Glimmers Fade into the Dark" });

const AR_S3 = new Sequence({
  name: "Aero Rover S3: Illusions Collapse in a Grip",
  stats: [[Stat.DmgBonus, 15, Attribute.Aero]],
});

const AR_S4 = new Sequence({
  name: "Aero Rover S4: Boundaries Shatter in an Instant",
  updateBuffs: () => {
    if (runningAction(Cloudburst1) || runningAction(Cloudburst2)) applyCurrent(S4_SKILL_BONUS, 1);
  },
});

const AR_S5 = new Sequence({
  name: "Aero Rover S5: Life and Death Intertwine",
  applyStats: () => { if (runningAction(Liberation)) addStat(Stat.MulMv, 20); },
});

const AR_S6 = new Sequence({
  name: "Aero Rover S6: All Crumble in the Wind",
  applyStats: () => {
    if (runningAction(UnboundFlow1) || runningAction(UnboundFlow2)) addStat(Stat.MulMv, 30);
  },
});

// stat-tree bonus alone, its own piece of gear so it's independently identifiable from his kit
const ROVER_AERO_TALENTS = new Talent({
  name: "Aero Rover: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.HealingBonus, 12]],
});

/** Him, as a Resonator: name/element/weapon, every grant/spend/queue rule his kit needs, and his
 *  own base stat line. `Tier.Free` — see the file header. */
export const ROVER_AERO_RESONATOR = new Resonator({
  id: 1406,
  body: Body.MaleM,
  tags: [PROTAGONIST],
  release: 2.2,
  name: "Aero Rover",
  altName: "Rover: Aero",
  stats: [[Stat.BaseHp, 10775], [Stat.BaseAtk, 437.5], [Stat.BaseDef, 1136.6646]],
  talent: ROVER_AERO_TALENTS,
  inherent1: AR_INHERENT_1,
  inherent2: AR_INHERENT_2,
  element: Attribute.Aero,
  weapon: WeaponType.Sword,
  color: "#6fd6b0",
  actions: [BA1, BA1.swapIn(), BA2, BA3, BA4, HA, RazorWind, MA, MA.swapIn(), DC, Skill, SkyfallSeverance, Cloudburst1,
    Cloudburst2, UnboundFlow1, UnboundFlow2, Liberation, Intro, Outro, tuneBreak(90, 90, [0, 91], [0, 70],
    SWORD_BREAK)],
  maxEnergy: 15000,
  maxForte1: 120,
  tier: Rarity.FreeS6,

  // Bloodpact's Pledge names Unbound Flow outright, so that clause's team Aero Amplification is
  // triggered from here rather than from the weapon — see the weapon's own comment for why
  updateBuffs: () => {
    // the held rank's own amp — the five refinements and their amp buffs line up by index
    const rank = BLOODPACTS_PLEDGE.findIndex((w) => isHeld(w));
    if (!(runningAction(UnboundFlow1) || runningAction(UnboundFlow2)) || rank < 0) return;
    // the clause is the weapon's, only its trigger lives here, so the amp files under the weapon
    // rather than under this kit — otherwise the sword's own hover never shows what it pays
    asSource(BLOODPACTS_PLEDGE[rank]!, () => applyTeam(BLOODPACT_AERO_AMP[rank]!, 1));
  },

});

// the migrated sheet's own "arover 123": two Awakening Gale into Cloudburst Dance cycles bank the
// 120 Windstrings both Unbound Flow stages spend, with Liberation and the echo in between. He's
// never the team's own lead, so this covers opener and loop both.

const AR_ROTATION = new Rotation([
  SWAPIN, BA1, Skill,
  Intro, Cloudburst1, Cloudburst2, SkyfallSeverance,  MA, BA4,
  FALLACY, BELL_BORNE_GEOCHELONE, HERON.instaDash(), FLEURDELYS,
  Liberation,
  Skill, Cloudburst1, Cloudburst2, MA, BA4,
  // swapped out inside Stage 1's window, Stage 2 plays off field (wuwalab's verified rotations 758/768)
  UnboundFlow1.instaSwap(), Outro,
]);

/* ----------------------------------------------------------------------------------- loadout */

// his real build: resonator + talents + both Inherent Skills + every sequence node
// (Tier.Free — see file header), weapon, mainslot echo, sonata pieces, mainstat/substat.
// Bloodpact's Pledge is the only weapon listed: its own Unbound Flow clause is written for him.
export const ROVER_AERO = new Loadout({
  id: 14061,
  resonator: ROVER_AERO_RESONATOR,
  weapons: [BLOODPACTS_PLEDGE[4]!, FEATHER_EDGE], // the craftable at its real R5, the one rank they are ever run at
  echoes: new Echoes({
    sets: [
    new EchoLoadout(FALLACY_MAINSLOT, REJUV_5PC),
    new EchoLoadout(BELL_BORNE_GEOCHELONE_MAINSLOT, REJUV_5PC),
    new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC),
    new EchoLoadout(BELL_BORNE_GEOCHELONE_MAINSLOT, MOONLIT_CLOUDS_5PC),
    new EchoLoadout(FLEURDELYS_MAINSLOT, WINDWARD_5PC),
  ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Aero3, Mainstat.ATK1),
    substats: substats(Substat.CritRate, Substat.CritDmg, Substat.Skill, Substat.AtkPct, Substat.FlatAtk,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.Skill, Substat.AtkPct, Substat.FlatAtk,
      Substat.Liberation, Substat.Basic),
  }),
    rotation: AR_ROTATION,
  sequences: [AR_S1, AR_S2, AR_S3, AR_S4, AR_S5, AR_S6],
});
