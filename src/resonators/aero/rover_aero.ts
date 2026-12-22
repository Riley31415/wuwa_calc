import { Rarity, Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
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

function roverAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Aero, scaling: Scaling.Atk, ...def });
}

const CLOUDBURST_READY = new Buff({ name: "Aero Rover: Cloudburst Dance Ready" });

const BA1 = roverAction("Basic - Wind Cutter 1", { input: Input.Basic, castPosition: Position.Grounded, animFrames: 19,
  castPriority: 2, bullets: [{ hitFrame: 7, mv: 3531, energy: 76, concerto: 241, offtune: 2408 }], node: Node.Normal,
  cast: Cast.Basic, type: Type.Basic});
const BA2 = roverAction("Basic - Wind Cutter 2", { input: Input.Basic, inputPriority: 1, after: [BA1], animFrames: 44,
  castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 15, mv: 4305, energy: 92, concerto: 294, offtune: 2936 },
    { hitFrame: 31, mv: 4305, energy: 92, concerto: 294, offtune: 2936 },
  ]});
const HA = roverAction("Heavy - Wind Cutter", { castStamina: -2500, input: Input.BasicHold, animFrames: 31,
  animPriority: { 30: 2 },
  castPriority: 2, node: Node.Normal, cast: Cast.Heavy, type: Type.Heavy, bullets: [
    { hitFrame: 2, mv: 1791, energy: 39, concerto: 123, offtune: 1222 },
    { hitFrame: 11, commitFrame: 2, mv: 1791, energy: 39, concerto: 123, offtune: 1222 },
    { hitFrame: 21, commitFrame: 2, mv: 1791, energy: 39, concerto: 123, offtune: 1222 },
  ]});
const BA3 = roverAction("Basic - Wind Cutter 3", { input: Input.Basic, inputPriority: 1, after: [BA2, HA],
  animFrames: 56, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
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
const MA = roverAction("Mid-air - Wind Cutter Plunge", { castStamina: -3000, input: Input.Basic,
  castPosition: Position.Midair,
  endPosition: Position.Grounded, animFrames: 50, animPriority: { 50: 2 }, castPriority: 6,
  bullets: [{ hitFrame: 38, mv: 14076, energy: 52, concerto: 960, offtune: 9600 }], node: Node.Normal,
    cast: Cast.Basic,
  type: Type.Basic});
const BA4 = roverAction("Basic - Wind Cutter 4", { input: Input.Basic, inputPriority: 1, after: [BA3, MA],
  animFrames: 44, castPriority: 2, bullets: [{ hitFrame: 23, mv: 7672, energy: 164, concerto: 524, offtune: 5232,
  forte1: 10 }], node: Node.Normal, cast: Cast.Basic, type: Type.Basic});
const DC = roverAction("Dodge Counter - Wind Cutter", { inputPriority: 10, animFrames: 56, animPriority: { 0: 8,
  36: 2 },
  input: Input.Basic, after: [SUCCESSFUL_DODGE], castPriority: 8, node: Node.Normal, cast: Cast.DodgeCounter,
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
const RazorWind = roverAction("Heavy - Razor Wind", { castStamina: -2500, input: Input.BasicHold, after: [BA3, DC, HA],
  endPosition: Position.Midair, animFrames: 38, castPriority: 4, node: Node.Normal, cast: Cast.Heavy,
    type: Type.Heavy,
  updateBuffs: () => applyCurrent(CLOUDBURST_READY, 1), bullets: [
    { hitFrame: 8, mv: 3637, energy: 78, concerto: 249, offtune: 2481 },
    { hitFrame: 20, mv: 4446, energy: 95, concerto: 304, offtune: 3032 },
  ]});

const Skill = roverAction("Skill - Awakening Gale", { input: Input.Skill, castPosition: Position.Grounded,
  endPosition: Position.Midair, animFrames: 64, animPriority: { 62: 2 }, castPriority: 4, cooldown: 60 * 3,
  updateBuffs: () => applyCurrent(CLOUDBURST_READY, 1), node: Node.Skill, cast: Cast.Skill, type: Type.Skill,
    bullets: [{ hitFrame: 20, mv: 6644, energy: 200, offtune: 3021 }, { hitFrame: 41, mv: 9966, energy: 300,
    offtune: 4532 }], castConcerto: 1000});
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
  node: Node.Skill, cast: Cast.Skill, type: Type.Skill, bullets: [
    { hitFrame: 9, mv: 2337, energy: 34, offtune: 1067, ...CONVERT_TO_EROSION },
    { hitFrame: 19, commitFrame: 9, mv: 2337, energy: 34, offtune: 1067, ...CONVERT_TO_EROSION },
    { hitFrame: 28, commitFrame: 9, mv: 2337, energy: 34, offtune: 1067, ...CONVERT_TO_EROSION },
    { hitFrame: 45, mv: 10515, energy: 150, offtune: 4800, ...CONVERT_TO_EROSION },
  ], castConcerto: 500,
});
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

const UnboundFlow1 = roverAction("Forte Skill - Unbound Flow 1", { input: Input.Skill, inputPriority: 1, minForte1: 120,
  animFrames: 63, castPriority: 4, node: Node.Forte, cast: Cast.Skill, type: Type.Skill,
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
  bullets: [{ hitFrame: 12, mv: 72303, energy: 2000, offtune: 28288 }], node: Node.Forte, cast: Cast.Skill,
  type: Type.Skill, castConcerto: 2000, castForte1: -60});
const UnboundFlow2Swap = UnboundFlow2.onInput(Input.Background);

const Liberation = roverAction("Liberation - Omega Storm", { input: Input.Liberation, animFrames: 211, castPriority: 10,
  timestop: [0, 211], motionStop: [0, 211], cooldown: 60 * 24, node: Node.Liberation, cast: Cast.Liberation,
  type: Type.Liberation, bullets: [
    { hitFrame: 147, mv: 53679, offtune: 48000 },
    { hitFrame: 151, element: null, type: null, subtype: null, updateDebuffs: () => applyCurrent(HEALS, 1) },
  ], castEnergy: -15000 });
const Intro = roverAction("Intro - Relentless Squall", { input: Input.Intro, endPosition: Position.Midair,
  qteFrames: 34, motionStop: [0, 30], animFrames: 85, animPriority: { 85: 2 }, castPriority: 11, blocks: { swap: 67 },
  node: Node.Intro, cast: Cast.Intro, type: Type.Intro, bullets: [
    { hitFrame: 37, mv: 7953, energy: 400, offtune: 4586 },
    { hitFrame: 56, mv: 11929, energy: 600, offtune: 6879 },
  ], castForte1: 20,
  updateBuffs: () => applyCurrent(CLOUDBURST_READY, 1),
});

const Cloudburst1 = roverAction("Mid-air - Cloudburst Dance 1", { input: Input.Basic, inputPriority: 1,
  after: [Skill, Intro, RazorWind], castPosition: Position.Midair, holds: CLOUDBURST_READY, animFrames: 25,
  castPriority: 4,
  updateBuffs: () => revokeCurrent(CLOUDBURST_READY), bullets: [
    { hitFrame: 0, element: null, type: null, subtype: null, updateDebuffs: () => applyCurrent(HEALS, 1) },
    { hitFrame: 11, mv: 12880, energy: 92, concerto: 293, offtune: 2928, forte1: 25 },
  ], node: Node.Forte, cast: Cast.Basic, type: Type.Skill});
const Cloudburst2 = roverAction("Mid-air - Cloudburst Dance 2", { input: Input.Basic, inputPriority: 2,
  after: [Cloudburst1], castPosition: Position.Midair, animFrames: 27, animPriority: { 25: 2 }, castPriority: 4,
  bullets: [
    { hitFrame: 0, element: null, type: null, subtype: null, updateDebuffs: () => applyCurrent(HEALS, 1) },
    { hitFrame: 16, mv: 14147, energy: 101, concerto: 322, offtune: 3216, forte1: 25 },
  ], node: Node.Forte, cast: Cast.Basic, type: Type.Skill});
const Outro = roverAction("Outro - Storm's Echo", {
  cast: Cast.Outro, input: Input.SwapOut, minConcerto: 10000, castConcerto: -10000,
  updateBuffs: () => applyTeam(AEOLIAN_REALM, 1),
});

const SAND_IN_THE_STORM = new Buff({
  name: "Inherent: Sand in the Storm",
  duration: 60 * 10,
  stats: [[Stat.BonusAtk, 20]],
});
const AR_INHERENT_1 = new Inherent({
  name: "Inherent: Sand in the Storm",
  grants: [{ on: onAction(Intro), buff: SAND_IN_THE_STORM }],
});
const AR_INHERENT_2 = new Inherent({ 
  name: "Inherent: Boundless Winds"
});

const AEOLIAN_REALM = new Buff({
  name: "Aero Rover: Aeolian Realm",
  duration: 60 * 30,
  updateDebuffs: () => maxStackIncrease(AERO_EROSION, 3),
});

const S4_SKILL_BONUS = new Buff({
  name: "Aero Rover S4: Boundaries Shatter in an Instant",
  duration: 60 * 5,
  stats: [[Stat.DmgBonus, 15, Type.Skill]],
});

const AR_S1 = new Sequence({ name: "Aero Rover S1: Storm Subsides in the Void" });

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

const ROVER_AERO_TALENTS = new Talent({
  name: "Aero Rover: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.HealingBonus, 12]],
});

export const ROVER_AERO_RESONATOR = new Resonator({
  id: 1406,
  body: Body.MaleM,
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

  updateBuffs: () => {
    const rank = BLOODPACTS_PLEDGE.findIndex((w) => isHeld(w));
    if (!(runningAction(UnboundFlow1) || runningAction(UnboundFlow2)) || rank < 0) return;
    asSource(BLOODPACTS_PLEDGE[rank]!, () => applyTeam(BLOODPACT_AERO_AMP[rank]!, 1));
  },

});

const AR_ROTATION = new Rotation([
  SWAPIN, BA1, Skill,
  Intro, Cloudburst1, Cloudburst2, SkyfallSeverance,  MA, BA4,
  FALLACY, BELL_BORNE_GEOCHELONE, HERON.instaDash(), FLEURDELYS,
  Liberation,
  Skill, Cloudburst1, Cloudburst2, MA, BA4,
  UnboundFlow1.instaSwap(), Outro,
]);

export const ROVER_AERO = new Loadout({
  id: 14061,
  resonator: ROVER_AERO_RESONATOR,
  weapons: [BLOODPACTS_PLEDGE[4]!, FEATHER_EDGE],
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
