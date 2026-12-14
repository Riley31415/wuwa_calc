import { Rarity, Stat, EnemyStat, Attribute, WeaponType, Type, Genre, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Debuff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { PROTAGONIST } from "../../engine/def/gamebuff.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { casting, onAction, runningAction, queue, currentMember, applyCurrent, applyEnemy, revokeCurrent, revokeEnemy, isHeld, addStat, addEnemyStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { Action, ActionGroup, Cooldown, SUCCESSFUL_DODGE, SWAP } from "../../engine/def/action.js";
import { START, SWAPIN } from "../../engine/def/markers.js";
import { pickInput } from "../../engine/play/inputs.js";
import { tuneBreak, SWORD_BREAK } from "../../engine/def/tunebreak.js";
import { SPECTRO_FRAZZLE, SHIMMER, HEALS } from "../../engine/def/status.js";
import { EMERALD_OF_GENESIS } from "../../weapons/standard.js";
import { BLAZING_BRILLIANCE, RED_SPRING } from "../../weapons/sword.js";
import { LUMINGLOSS, FEATHER_EDGE } from "../../weapons/battlepass.js";
import { REJUV_5PC, HERON_MAINSLOT, MOONLIT_CLOUDS_5PC, FALLACY, HERON, FALLACY_MAINSLOT } from "../../echoes/jinzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";

/* ----------------------------------------------------------------------------------- actions */

/** "After Basic Attack 3 or Heavy Attack, press the Basic Attack button at the right time to perform
 *  Heavy Attack Resonance": armed by those casts, spent by Resonance. */
const RESONANCE_READY = new Buff({ name: "Spectro Rover: Heavy Attack Resonance Ready" });
/** "After Heavy Attack Resonance or Dodge Counter hits a target, press the Basic Attack button to
 *  perform Heavy Attack Aftertune": armed by those hits, spent by Aftertune. */
const AFTERTUNE_READY = new Buff({ name: "Spectro Rover: Heavy Attack Aftertune Ready" });
/** "After Resonance Skill Resonating Spin ends, follow up with Basic Attack to cast Resonating
 *  Echoes": armed by the Spin, spent by Echoes. */
const ECHOES_READY = new Buff({ name: "Spectro Rover: Resonating Echoes Ready" });

function roverAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Spectro, scaling: Scaling.Atk, ...def });
}

// --- basics, heavies, mid-air, dodge counter. Every Normal Attack banks a little Diminutive
//     Sound (forte1); Heavy Attack Aftertune is the big one at 45.
// Resonance and Aftertune are Basic-button presses, so they (and Resonating Echoes) bar Stage 1
const BA1 = roverAction("Basic - Vibration Manifestation 1", { input: Input.Basic, castPosition: Position.Grounded,
  animFrames: 21, castPriority: 2, node: Node.Normal, genre: Genre.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 10, mv: 5915, energy: 50, concerto: 200, offtune: 2800, forte1: 3 }]});
const BA2 = roverAction("Basic - Vibration Manifestation 2", { input: Input.Basic, inputPriority: 1, after: [BA1],
  animFrames: 25, castPriority: 2, node: Node.Normal, genre: Genre.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 12, mv: 7605, energy: 100, concerto: 400, offtune: 3600, forte1: 5 }]});
const BA3 = roverAction("Basic - Vibration Manifestation 3", { input: Input.Basic, inputPriority: 1, after: [BA2],
  animFrames: 24, castPriority: 2, node: Node.Normal, genre: Genre.Basic, type: Type.Basic, bullets: [
    { hitFrame: 14, mv: 1521, energy: 30, concerto: 80, offtune: 720, forte1: 1 },
    { hitFrame: 20, commitFrame: 14, mv: 1521, energy: 30, concerto: 80, offtune: 720, forte1: 1 },
    { hitFrame: 26, commitFrame: 14, mv: 1521, energy: 30, concerto: 80, offtune: 720, forte1: 1 },
    { hitFrame: 32, commitFrame: 14, mv: 1521, energy: 30, concerto: 80, offtune: 720, forte1: 1 },
    { hitFrame: 38, commitFrame: 14, mv: 1521, energy: 30, concerto: 80, offtune: 720, forte1: 1 },
  ], updateBuffs: () => applyCurrent(RESONANCE_READY, 1)});
const BA4 = roverAction("Basic - Vibration Manifestation 4", { input: Input.Basic, inputPriority: 1, after: [BA3],
  animFrames: 49, castPriority: 2, node: Node.Normal, genre: Genre.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 20, mv: 13013, energy: 200, concerto: 600, offtune: 6160, forte1: 7 }]});
const MA = roverAction("Mid-air - Vibration Manifestation Plunge", { input: Input.Basic, castPosition: Position.Midair,
  endPosition: Position.Grounded, animFrames: 54, animPriority: { 43: 2 }, castPriority: 6, node: Node.Normal,
  genre: Genre.Basic, type: Type.Basic, bullets: [{ hitFrame: 39, mv: 10478, energy: 51, concerto: 100, offtune: 4960,
  forte1: 5 }]});
const DC = roverAction("Dodge Counter - Vibration Manifestation", { inputPriority: 10, input: Input.Basic,
  after: [SUCCESSFUL_DODGE],
  animFrames: 27, animPriority: { 17: 2 }, castPriority: 8, node: Node.Normal, genre: Genre.DodgeCounter,
  type: Type.Basic, bullets: [
    { hitFrame: 17, mv: 19534, energy: 262, concerto: 360, offtune: 3600,
      updateDebuffs: () => applyCurrent(AFTERTUNE_READY, 1) },
  ]});

const HA1 = roverAction("Heavy - Vibration Manifestation", { input: Input.BasicHold, animFrames: 33, castPriority: 2,
  node: Node.Normal, genre: Genre.Heavy, type: Type.Heavy, bullets: [
    { hitFrame: 12, mv: 1927, energy: 28, concerto: 91, offtune: 4560, forte1: 1 },
    { hitFrame: 18, commitFrame: 12, mv: 1927, energy: 28, concerto: 91, offtune: 4560, forte1: 1 },
    { hitFrame: 24, commitFrame: 12, mv: 1927, energy: 28, concerto: 91, offtune: 4560, forte1: 1 },
    { hitFrame: 30, commitFrame: 12, mv: 1927, energy: 28, concerto: 91, offtune: 4560, forte1: 1 },
    { hitFrame: 36, commitFrame: 12, mv: 1927, energy: 28, concerto: 91, offtune: 4560, forte1: 1 },
  ], updateBuffs: () => applyCurrent(RESONANCE_READY, 1)});
const HA2 = roverAction("Heavy - Resonance", {
  input: Input.Basic, inputPriority: 1, after: [BA3, HA1], holds: RESONANCE_READY,
  updateBuffs: () => revokeCurrent(RESONANCE_READY),
  animFrames: 27, castPriority: 2, node: Node.Normal, genre: Genre.Basic, type: Type.Heavy, bullets: [
    { hitFrame: 17, mv: 7605, energy: 112, concerto: 360, offtune: 3600,
      updateDebuffs: () => applyCurrent(AFTERTUNE_READY, 1) },
  ],
});
const HA3 = roverAction("Heavy - Aftertune", { input: Input.Basic, inputPriority: 1, after: [HA2, DC],
  holds: AFTERTUNE_READY, updateBuffs: () => revokeCurrent(AFTERTUNE_READY), animFrames: 41, castPriority: 2,
  node: Node.Normal, genre: Genre.Basic, type: Type.Heavy, bullets: [{ hitFrame: 12, commitFrame: 0, mv: 12675,
  energy: 187, concerto: 600, offtune: 6000, forte1: 45 }]});
const HA123 = new ActionGroup("Heavy - Attack + Resonance + Aftertune", [HA1, HA2, HA3]);

// --- resonance skill, and the forte circuit that replaces it at 50 Diminutive Sound: Resonating
//     Spin (two hits, plus the 39.77% Resonating Whirl tick the page lists without describing —
//     the sheet's own FSkill row is all three together, so Whirl is queued off the Spin) into the
//     Resonating Echoes follow-up, whose two stages the sheet keeps as one row.
/** Resonating Spin is the same Skill button, enhanced: one 6s cooldown between them. */
const SKILL_CD = new Cooldown({ frames: 60 * 6 });
const Skill = roverAction("Skill - Resonating Slashes", { input: Input.Skill, animFrames: 41, animPriority: { 33: 1 },
  castPriority: 4, cooldown: SKILL_CD, node: Node.Skill, genre: Genre.Skill, type: Type.Skill,
  bullets: [{ hitFrame: 16, mv: 23619, energy: 1000, offtune: 4800 }], castConcerto: 1000});
const FSkill1 = roverAction("Forte Skill - Resonating Spin", {
  cooldown: SKILL_CD,
  // "If Diminutive Sound exceeds 50 when Resonance Skill is used"
  input: Input.Skill, inputPriority: 1, minForte1: 50,
  updateBuffs: () => applyCurrent(ECHOES_READY, 1),
  animFrames: 58, animPriority: { 43: 0 }, castPriority: 4,
  node: Node.Forte, genre: Genre.Skill, type: Type.Skill, bullets: [
    {
      hitFrame: 19, mv: 12908, energy: 500, offtune: 10920,
      // Shimmer rides along with the two stacks, and holds every Frazzle stack on the target for its
      // own 9s rather than letting the ticks eat them (engine/def/status.ts)
      updateDebuffs: () => {
        applyEnemy(SPECTRO_FRAZZLE, 2);
        applyEnemy(SHIMMER, 1);
        queue(ResonatingWhirl);
      },
    },
    { hitFrame: 31, mv: 12908, energy: 500, offtune: 10920 },
  ], castConcerto: 2000, castForte1: -50,
});
const ResonatingWhirl = roverAction("Forte Skill - Resonating Whirl", { node: Node.Forte, type: Type.Skill,
  bullets: [{ hitFrame: 0, mv: 3977, energy: 200 }] });
// "After Resonance Skill Resonating Spin ends, follow up with Basic Attack"
const FBA = roverAction("Basic - Resonating Echoes", { input: Input.Basic, inputPriority: 1, after: [FSkill1],
  holds: ECHOES_READY, updateBuffs: () => revokeCurrent(ECHOES_READY), animFrames: 60, animPriority: { 60: 2 },
  castPriority: 3, node: Node.Forte, genre: Genre.Basic, type: Type.Skill, bullets: [
    { hitFrame: 9, mv: 7953, energy: 50, concerto: 300, offtune: 2400 },
    { hitFrame: 36, mv: 15905, energy: 200, concerto: 500, offtune: 4800 },
  ]});

// --- liberation / intro / outro. Instant is a stasis field only — no damage, no stat.
// HEALS is her own healing marker, read by every healing sonata and weapon (status.ts) —
// applied to the healer alone, never the team
const Liberation = roverAction("Liberation - Echoing Orchestra", {
  input: Input.Liberation, animFrames: 129, castPriority: 10, timestop: [0, 129], motionStop: [0, 79],
    cooldown: 60 * 20,
  node: Node.Liberation, genre: Genre.Liberation, type: Type.Liberation, bullets: [
    {
      hitFrame: 78, mv: 19881, offtune: 13964,
      updateDebuffs: () => {
        applyCurrent(HEALS, 1);
        applyEnemy(SPECTRO_FRAZZLE, 6);
      },
    },
    { hitFrame: 123, commitFrame: 78, mv: 67596, offtune: 47477 },
  ], castEnergy: -12500,
});
const Intro = roverAction("Intro - Waveshock", { input: Input.Intro, endPosition: Position.Grounded, qteFrames: 56,
  animFrames: 72, blocks: { swap: 71 }, animPriority: { 72: 1 }, castPriority: 11, motionStop: [4, 51],
    node: Node.Intro,
  genre: Genre.Intro, type: Type.Intro, bullets: [{ hitFrame: 56, mv: 16899, energy: 1000, offtune: 4880 }],
  castForte1: 50});
const Outro = roverAction("Outro - Instant", { animFrames: 0, genre: Genre.Outro, input: Input.SwapOut,
  minConcerto: 10000, castConcerto: -10000});

/* ------------------------------------------------------------------------------------ buffs */

/** Reticence (Inherent Skill): Resonating Echoes deals 60% more DMG — always on, so it pays
 *  straight out of the piece rather than through a buff. */
const SPR_INHERENT_1 = new Inherent({
  name: "Inherent: Reticence",
  applyStats: () => { if (runningAction(FBA)) addStat(Stat.DmgBonus, 60); }, // TODO unsure if dmg bonus
});

/** Silent Listener (Inherent Skill): +15% ATK for 5s off Heavy Attack Resonance. */
const SILENT_LISTENER = new Buff({
  name: "Inherent: Silent Listener",
  duration: 60 * 5,
  stats: [[Stat.BonusAtk, 15]],
});
const SPR_INHERENT_2 = new Inherent({
  name: "Inherent: Silent Listener",
  grants: [{ on: onAction(HA2), buff: SILENT_LISTENER }],
});

/** S1 Odyssey of Beginnings: +15% Crit Rate for 7s off either Resonance Skill. Trigger in SPR_S1. */
const S1_CRIT = new Buff({
  name: "Spectro Rover S1: Odyssey of Beginnings",
  duration: 60 * 7,
  stats: [[Stat.CritRate, 15]],
});

/** S6 Echoes of Wanderlust: a real target-side Spectro RES shred, not a personal ignore — lost on
 *  his own next Intro rather than tracked as permanent, same shape as Havoc Rover's own S4. */
const S6_RES_SHRED = new Debuff({
  name: "Spectro Rover S6: Echoes of Wanderlust",
  duration: 60 * 20,
  applyStats: () => addEnemyStat(EnemyStat.ResReduce, 10, Attribute.Spectro),
  afterAction: () => { if (casting(Genre.Intro) && isHeld(ROVER_SPECTRO_RESONATOR)) revokeEnemy(S6_RES_SHRED); },
});

/* -------------------------------------------------------------------------------- sequences */
// All six live here as their own always-equipped gear pieces (Tier.Free), each owning its
// own trigger rather than the central Resonator updateBuffs() below.

const SPR_S1 = new Sequence({
  name: "Spectro Rover S1: Odyssey of Beginnings",
  updateBuffs: () => {
    if (runningAction(Skill) || runningAction(FSkill1)) applyCurrent(S1_CRIT, 1);
  },
});

const SPR_S2 = new Sequence({
  name: "Spectro Rover S2: Microcosmic Murmurs",
  stats: [[Stat.DmgBonus, 20, Attribute.Spectro]],
});

const SPR_S3 = new Sequence({
  name: "Spectro Rover S3: Visages of Dust",
  stats: [[Stat.ER, 20]],
});

// S4 Resonating Lamella: a heal over time off Liberation — out of scope, a no-op held for the name
const SPR_S4 = new Sequence({ name: "Spectro Rover S4: Resonating Lamella" });

const SPR_S5 = new Sequence({
  name: "Spectro Rover S5: Temporal Virtuoso",
  stats: [[Stat.DmgBonus, 40, Type.Liberation]],
});

// S6 Echoes of Wanderlust's own trigger — payout lives in S6_RES_SHRED above
const SPR_S6 = new Sequence({
  name: "Spectro Rover S6: Echoes of Wanderlust",
  afterAction: () => {
    if (runningAction(Skill) || runningAction(FSkill1)) applyEnemy(S6_RES_SHRED, 1);
  },
});

// stat-tree bonus alone, its own piece of gear so it's independently identifiable from their kit
const ROVER_SPECTRO_TALENTS = new Talent({
  name: "Spectro Rover: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.DmgBonus, 12, Attribute.Spectro]],
});

/** Them, as a Resonator: name/element/weapon, every grant/spend/queue rule their kit needs, and
 *  their own base stat line. `Tier.Free` — see the file header. */
const ROVER_SPECTRO_RESONATOR = new Resonator({
  id: 1501,
  body: Body.FemaleM,
  tags: [PROTAGONIST],
  release: 1.0,
  name: "Spectro Rover",
  altName: "Rover: Spectro",
  talent: ROVER_SPECTRO_TALENTS,
  inherent1: SPR_INHERENT_1,
  inherent2: SPR_INHERENT_2,
  element: Attribute.Spectro,
  weapon: WeaponType.Sword,
  color: "#e8d98f",
  actions: [BA1, BA1.swapIn(), BA2, BA3, BA4, MA, MA.swapIn(), DC, HA1, HA2, HA3, Skill, FSkill1, FBA, Liberation,
    Intro, Outro, tuneBreak(91, 91, [0, 91], [0, 70], SWORD_BREAK)],
  maxEnergy: 12500,
  maxForte1: 100,
  tier: Rarity.FreeS6,

  stats: [[Stat.BaseHp, 11400], [Stat.BaseAtk, 375], [Stat.BaseDef, 1368.8864]],
});

const SPR_ROTATION = new Rotation([
  SWAPIN, BA1, HA123, FSkill1, Liberation,
  HA123.dash(), HA123, FSkill1,
  FALLACY, HERON.insta(), Outro,

  Intro, FSkill1, FBA, Liberation,
  HA123.dash(), HA123, FSkill1,
  FALLACY, HERON.insta(), Outro,
]);

// whichever Outro-input press is valid: the Outro with a full bar, else the Swap, keeping the bar for the next visit
const OutroOrSwap = new Action("Outro Or Swap Resolver", { genre: Genre.Outro, resolve: () => pickInput(currentMember(),
  Input.SwapOut)! });

const SPR_ROTATION_FAST = new Rotation([
  START, BA1.insta(), Liberation, Skill.instaSwap(), SWAP,

  Intro, Liberation, FSkill1.instaSwap(),
  FALLACY, OutroOrSwap,
]);


/* ----------------------------------------------------------------------------------- loadout */

// their real build: resonator + talents + both Inherent Skills + every sequence node
// (Tier.Free — see file header), weapon, mainslot echo, sonata pieces, mainstat/substat
export const ROVER_SPECTRO = new Loadout({
  id: 15011,
  resonator: ROVER_SPECTRO_RESONATOR,
  weapons: [EMERALD_OF_GENESIS, BLAZING_BRILLIANCE, RED_SPRING, LUMINGLOSS, FEATHER_EDGE],
  echoes: new Echoes({
    sets: [
    new EchoLoadout(FALLACY_MAINSLOT, REJUV_5PC),
    new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC),
  ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Spectro3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Liberation, Substat.FlatAtk,
      Substat.Skill),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Liberation, Substat.FlatAtk,
      Substat.Skill, Substat.Heavy),
  }),
    rotation: SPR_ROTATION,
  sequences: [SPR_S1, SPR_S2, SPR_S3, SPR_S4, SPR_S5, SPR_S6],
});
export const ROVER_SPECTRO_FAST = new Loadout({
  id: 15012,
  resonator: ROVER_SPECTRO_RESONATOR,
  weapons: [EMERALD_OF_GENESIS, BLAZING_BRILLIANCE, RED_SPRING, LUMINGLOSS, FEATHER_EDGE],
  echoes: new Echoes({
    sets: [
    new EchoLoadout(FALLACY_MAINSLOT, REJUV_5PC),
  ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Spectro3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Liberation, Substat.FlatAtk,
      Substat.Skill),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Liberation, Substat.FlatAtk,
      Substat.Skill, Substat.Heavy),
  }),
    rotation: SPR_ROTATION_FAST,
  sequences: [SPR_S1, SPR_S2, SPR_S3, SPR_S4, SPR_S5, SPR_S6],
});