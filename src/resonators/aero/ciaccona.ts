import { Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, Subtype, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence, matrix } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { runningAction, currentTeam, onCast, casting, previousPress, chainAs, cancelHits, queue, applyTeam, applyEnemy, revokeTeam, isHeld, addGain, addStatAs, addStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { ActionGroup, Action, Cooldown, SUCCESSFUL_DODGE } from "../../engine/def/action.js";
import { SWAPIN } from "../../engine/def/markers.js";
import { tuneBreak } from "../../engine/def/tunebreak.js";
import { AERO_EROSION, SPECTRO_FRAZZLE, gainShield } from "../../engine/def/status.js";
import { WOODLAND_ARIA } from "../../weapons/pistol.js";
import { NM_KELPIE_MAINSLOT, NM_KELPIE, GUSTS_OF_WELKIN_5PC, FLEURDELYS_MAINSLOT, FLEURDELYS } from "../../echoes/rinascita.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { NEW_STD_PISTOL, STATIC_MIST } from "../../weapons/standard.js";
import { SOLAR_FLAME } from "../../weapons/battlepass.js";
import { HERON_MAINSLOT, MOONLIT_CLOUDS_5PC, HERON } from "../../echoes/jinzhou.js";

function ciacconaAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Aero, scaling: Scaling.Atk, ...def });
}

const BA1 = ciacconaAction("Basic - Quadruple Time Steps 1", { input: Input.Basic, castPosition: Position.Grounded,
  animFrames: 18, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 10, mv: 5706, energy: 88, concerto: 280, offtune: 2800 }]});
const EROSION = { updateDebuffs: () => applyEnemy(AERO_EROSION, 1) };

const SoloConcertS6 = ciacconaAction("Basic - Solo Concert (S6)", { node: Node.Normal, type: Type.Liberation,
  bullets: [{ hitFrame: 0, mv: 22000 }] });

const HA = ciacconaAction("Heavy - Attack", { castStamina: -2500, input: Input.BasicHold, endPosition: Position.Midair,
  castPriority: 2,
  node: Node.Normal, cast: Cast.Heavy, type: Type.Heavy, bullets: [{ hitFrame: 0, mv: 10760, energy: 165,
    concerto: 528,
  offtune: 5280 }] });
// the aimed shots are the hold's length, not a state: disabled
// const AimedShot = ciacconaAction("Heavy - Aimed Shot", { input: Input.BasicHold, valid: () => false, castPriority: 2,
// node: Node.Normal, cast: Cast.Heavy, type: Type.Heavy, bullets: [{ hitFrame: 0, mv: 3261, energy: 50, concerto:
// 160,
// offtune: 1600 }] });
// const ChargedShot = ciacconaAction("Heavy - Fully Charged Aimed Shot", { input: Input.BasicHold, valid: () => false,
// castPriority: 2, node: Node.Normal, cast: Cast.Heavy, type: Type.Heavy, bullets: [{ hitFrame: 0, mv: 7337, energy:
// 113, concerto: 360, offtune: 3600 }] });
const MA1 = ciacconaAction("Mid-air - Attack 1", { castStamina: -1500, input: Input.Basic,
  castPosition: Position.Midair, animFrames: 33,
  castPriority: 6, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 10, mv: 5543, energy: 85, concerto: 272, offtune: 2720 },
    { hitFrame: 26, mv: 5543, energy: 85, concerto: 272, offtune: 2720 },
  ] });
const MA2 = ciacconaAction("Mid-air - Attack 2", { castStamina: -1500, input: Input.Basic, inputPriority: 1,
  after: [MA1],
  castPosition: Position.Midair, endPosition: Position.Grounded, animFrames: 43, animPriority: { 3: 2 },
  castPriority: 6, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 36, mv: 2446, energy: 38, concerto: 120, offtune: 1200 },
    { hitFrame: 41, commitFrame: 36, mv: 2446, energy: 38, concerto: 120, offtune: 1200 },
    { hitFrame: 48, commitFrame: 36, mv: 2446, energy: 38, concerto: 120, offtune: 1200 },
    { hitFrame: 53, commitFrame: 36, mv: 2446, energy: 38, concerto: 120, offtune: 1200 },
  ] });
const DC = ciacconaAction("Dodge Counter - Quadruple Time Steps", { inputPriority: 10, input: Input.Basic,
  after: [SUCCESSFUL_DODGE],
  animFrames: 42, animPriority: { 66: 2 }, castPriority: 8, node: Node.Normal, cast: Cast.DodgeCounter,
  type: Type.Basic, bullets: [
    { hitFrame: 14, mv: 5717, energy: 51, concerto: 162, offtune: 1620 },
    { hitFrame: 28, mv: 5717, energy: 51, concerto: 162, offtune: 1620 },
    { hitFrame: 28, mv: 5717, energy: 51, concerto: 162, offtune: 1620 },
    { hitFrame: 30, mv: 5717, energy: 51, concerto: 162, offtune: 1620 },
  ]});

const SKILL_CD = new Cooldown({ frames: 60 * 10, charges: () => (isHeld(CI_S3) ? 2 : 1) });
const Skill = ciacconaAction("Skill - Harmonic Allegro", { input: Input.Skill, animFrames: 39, animPriority: { 39: 2 },
  castPriority: 4, cooldown: SKILL_CD, node: Node.Skill, cast: Cast.Skill, type: Type.Skill, bullets: [
    { hitFrame: 12, mv: 4039, energy: 240, offtune: 1250,
      ...EROSION },
    { hitFrame: 12, mv: 4039, energy: 240, offtune: 1250 },
    { hitFrame: 24, mv: 4039, energy: 240, offtune: 1250 },
    { hitFrame: 36, mv: 4039, energy: 240, offtune: 1250 },
  ], castConcerto: 1500});
const BA2 = ciacconaAction("Basic - Quadruple Time Steps 2", { input: Input.Basic, inputPriority: 1,
  after: [BA1, Skill], animFrames: 63, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [
    { hitFrame: 19, mv: 4891, energy: 75, concerto: 240, offtune: 2400 },
    { hitFrame: 41, mv: 2446, energy: 38, concerto: 120, offtune: 1200 },
    { hitFrame: 47, mv: 2446, energy: 38, concerto: 120, offtune: 1200 },
    { hitFrame: 56, mv: 6521, energy: 100, concerto: 320, offtune: 3200 },
  ]});

const Downbeat = ciacconaAction("Forte Heavy - Quadruple Downbeat", { input: Input.BasicHold, inputPriority: 1,
  minForte1: 3, animFrames: 75, animPriority: { 1: 4, 66: 2 }, castPriority: 7, node: Node.Forte, cast: Cast.Heavy,
  type: Type.Heavy, bullets: [
    { hitFrame: 45, mv: 3141, energy: 75, offtune: 468 },
    { hitFrame: 57, commitFrame: 45, mv: 3141, energy: 75, offtune: 468 },
    { hitFrame: 69, commitFrame: 45, mv: 3141, energy: 75, offtune: 468 },
    { hitFrame: 81, commitFrame: 45, mv: 3141, energy: 75, offtune: 468 },
    { hitFrame: 93, commitFrame: 45, mv: 3141, energy: 75, offtune: 468 },
    { hitFrame: 105, commitFrame: 45, mv: 3141, energy: 75, offtune: 468 },
    { hitFrame: 117, commitFrame: 45, mv: 3141, energy: 75, offtune: 468 },
    { hitFrame: 129, commitFrame: 45, mv: 3141, energy: 75, offtune: 468 },
    { hitFrame: 141, commitFrame: 45, mv: 3141, energy: 75, offtune: 468 },
    { hitFrame: 153, commitFrame: 45, mv: 3141, energy: 75, offtune: 468 },
    { hitFrame: 165, commitFrame: 45, mv: 31403, energy: 747, offtune: 4680, ...EROSION },
  ], castConcerto: 2500, castForte1: -3});

function cadenza(name: string, input: Input, inflict: () => void): Action {
  const TONIC = { updateDebuffs: inflict };
  // Priority 10 for the time stop only: held longer it would bar a swap for all 2240 frames
  return ciacconaAction(name, {
    input, animFrames: 2240, animPriority: { 0: 10, 220: 2 }, castPriority: 10, timestop: [0, 220],
      motionStop: [0, 215], cooldown: 60 * 20,
    node: Node.Liberation, cast: Cast.Liberation, type: Type.Liberation, bullets: [
      { hitFrame: 200, mv: 110042, offtune: 48000, updateDebuffs: () => gainShield() },
      { hitFrame: 246, commitFrame: 220, mv: 612, offtune: 2182, ...TONIC },
      { hitFrame: 326, commitFrame: 220, mv: 612, offtune: 2182, ...TONIC },
      { hitFrame: 424, commitFrame: 220, mv: 612, offtune: 2182, ...TONIC },
      { hitFrame: 522, commitFrame: 220, mv: 612, offtune: 2182, ...TONIC },
      { hitFrame: 620, commitFrame: 220, mv: 612, offtune: 2182, ...TONIC },
      { hitFrame: 718, commitFrame: 220, mv: 612, offtune: 2182, ...TONIC },
      { hitFrame: 816, commitFrame: 220, mv: 612, offtune: 2182, ...TONIC },
      { hitFrame: 914, commitFrame: 220, mv: 612, offtune: 2182, ...TONIC },
      { hitFrame: 1012, commitFrame: 220, mv: 612, offtune: 2182, ...TONIC },
      { hitFrame: 1110, commitFrame: 220, mv: 612, offtune: 2182, ...TONIC },
      { hitFrame: 1208, commitFrame: 220, mv: 612, offtune: 2182, ...TONIC },
      { hitFrame: 1306, commitFrame: 220, mv: 612, offtune: 2182, ...TONIC },
      { hitFrame: 1404, commitFrame: 220, mv: 612, offtune: 2182, ...TONIC },
      { hitFrame: 1502, commitFrame: 220, mv: 612, offtune: 2182, ...TONIC },
      { hitFrame: 1600, commitFrame: 220, mv: 612, offtune: 2182, ...TONIC },
      { hitFrame: 1698, commitFrame: 220, mv: 612, offtune: 2182, ...TONIC },
      { hitFrame: 1796, commitFrame: 220, mv: 612, offtune: 2182, ...TONIC },
      { hitFrame: 1894, commitFrame: 220, mv: 612, offtune: 2182, ...TONIC },
      { hitFrame: 1992, commitFrame: 220, mv: 612, offtune: 2182, ...TONIC },
      {
        hitFrame: 2090, commitFrame: 220, mv: 612, offtune: 2182,
        updateDebuffs: () => {
          inflict();
          revokeTeam(RECITAL);
        },
      },
    ], castConcerto: 2000, castEnergy: -12500,
    updateBuffs: () => applyTeam(RECITAL, 1),
  });
}
const Liberation = cadenza("Liberation - Singer's Triple Cadenza", Input.Liberation, () => applyEnemy(AERO_EROSION, 1));
// The yellow Tonic is an on-screen button in the game: the hold input stands in for it
const LiberationYellow = cadenza("Liberation - Singer's Triple Cadenza (Yellow Tonic)", Input.LiberationHold,
  () => applyEnemy(SPECTRO_FRAZZLE, 1));
const CADENZAS = new Set<Action>([Liberation, LiberationYellow]);
const Intro = ciacconaAction("Intro - Roaming with the Wind", {
  input: Input.Intro, endPosition: Position.Grounded, qteFrames: 40, animFrames: 54, blocks: { swap: 61 },
    animPriority: { 54: 2 }, castPriority: 11, motionStop: [6, 44],
  node: Node.Intro, cast: Cast.Intro, type: Type.Intro, bullets: [{ hitFrame: 40, mv: 18911, energy: 1000,
    offtune: 9280, ...EROSION }], castForte1: 1,
  updateBuffs: () => {
    cancelHits(CADENZAS);
    revokeTeam(RECITAL);
  },
});
const BA3 = ciacconaAction("Basic - Quadruple Time Steps 3", { input: Input.Basic, inputPriority: 1,
  after: [BA2, Intro, DC], animFrames: 42, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [
    { hitFrame: 14, mv: 3302, energy: 51, concerto: 162, offtune: 1620 },
    { hitFrame: 28, mv: 3302, energy: 51, concerto: 162, offtune: 1620 },
    { hitFrame: 34, commitFrame: 28, mv: 3302, energy: 51, concerto: 162, offtune: 1620 },
    { hitFrame: 36, commitFrame: 30, mv: 3302, energy: 51, concerto: 162, offtune: 1620 },
  ]});
const BA4 = ciacconaAction("Basic - Quadruple Time Steps 4", {
  input: Input.Basic, inputPriority: 1, after: [BA3, MA2], animFrames: 90, animPriority: { 83: 0 }, castPriority: 2,
  node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 18, commitFrame: 0, mv: 6114, energy: 94, concerto: 300, offtune: 3000 },
    { hitFrame: 26, commitFrame: 0, mv: 6114, energy: 94, concerto: 300, offtune: 3000 },
    { hitFrame: 34, commitFrame: 0, mv: 6114, energy: 94, concerto: 300, offtune: 3000 },
    { hitFrame: 67, commitFrame: 0, mv: 6114, energy: 94, concerto: 300, offtune: 3000, ...EROSION },
    { hitFrame: 80, commitFrame: 0, element: null, type: null, subtype: null, updateDebuffs: () => {
      applyTeam(SOLO_CONCERT, 1);
      if (isHeld(CI_S6)) queue(SoloConcertS6);
    } },
  ], castForte1: 1,
});
const Outro = ciacconaAction("Outro - Windcalling Tune", {
  animFrames: 0,
  cast: Cast.Outro, input: Input.SwapOut, minConcerto: 10000, castConcerto: -10000,
  updateBuffs: () => applyTeam(WINDCALLING_TUNE, 1),
});

const SOLO_CONCERT = new Buff({
  name: "Ciaccona: Solo Concert",
  stats: [[Stat.DmgBonus, 24, Attribute.Aero]],
});

const RECITAL = new Buff({
  name: "Ciaccona: Recital",
  applyStats: () => {
    if (currentTeam().slots.find((m) => m.resonator === CIACCONA_RESONATOR)?.isHeld(CI_S2)) {
      addStatAs(CI_S2, Stat.DmgBonus, 40, Attribute.Aero);
    }
  },
});

const CI_INHERENT_1 = new Inherent({ name: "Inherent: Interlude Tune" });

const CI_INHERENT_2 = new Inherent({
  name: "Inherent: Winds of Rinascita",
  applyStats: () => { if (runningAction(Downbeat)) addStat(Stat.DmgBonus, 30); },
});

const WINDCALLING_TUNE = new Buff({ 
  name: "Ciaccona: Outro",
  duration: 60 * 30,
  stats: [[Stat.Amp, 100, Subtype.AeroErosion]],
});

const CIACCONA_TALENTS = new Talent({
  name: "Ciaccona: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.CritDmg, 16]],
});

// const CIACCONA_MATRIX_TEAM = new Buff({
//   name: "Ciaccona: Matrix Buff", duration: 60 * 30,
//   stats: [[Stat.DmgBonus, 20, Attribute.Aero]],
// });
// const CIACCONA_MATRIX = matrix("Ciaccona", 20, {
//   updateBuffs: () => { if (casting(Cast.Liberation)) applyTeam(CIACCONA_MATRIX_TEAM); },
// });

export const CIACCONA_RESONATOR = new Resonator({
  id: 1407,
  body: Body.FemaleM,
  release: 2.35,
  name: "Ciaccona",
  // matrix: CIACCONA_MATRIX,
  talent: CIACCONA_TALENTS,
  inherent1: CI_INHERENT_1,
  inherent2: CI_INHERENT_2,
  element: Attribute.Aero,
  weapon: WeaponType.Pistols,
  color: "#5ac4a3",
  actions: [BA1, BA1.swapIn(), BA2, BA3, BA4, HA, MA1, MA1.swapIn(), MA2, DC, Skill, Downbeat, Liberation,
    LiberationYellow, Intro, Outro, tuneBreak(97, 96, [0, 97], [0, 70], [[72, 160000]], { 0: 11, 97: 3 })],
  maxEnergy: 12500,
  maxForte1: 3,

  updateBuffs: () => {
    if (!casting(Cast.Dash)) return;
    for (let p = previousPress(); p; p = p.formOf) {
      if (p === BA1 || p === BA2 || p === BA3) chainAs(p);
    }
  },

  sentOff: () => {
    cancelHits(CADENZAS);
    revokeTeam(RECITAL);
    revokeTeam(SOLO_CONCERT);
  },

  stats: [[Stat.BaseHp, 12237.5], [Stat.BaseAtk, 375], [Stat.BaseDef, 1197.7756]],
});

const WHERE_WIND_SINGS = new Buff({
  name: "Ciaccona S1: Where Wind Sings",
  duration: 60 * 10,
  stats: [[Stat.BonusAtk, 35]],
});
const CI_S1 = new Sequence({
  name: "Ciaccona S1: Where Wind Sings",
  grants: [{ on: onCast(Cast.Basic), buff: WHERE_WIND_SINGS }],
});

const CI_S2 = new Sequence({ name: "Ciaccona S2: Song of the Four Seasons" });

const CI_S3 = new Sequence({
  name: "Ciaccona S3: Starlit Improv",
  updateBuffs: () => {
    if (runningAction(BA4)) addGain({ forte1: 1 });
  },
});

const CI_S4 = new Sequence({
  name: "Ciaccona S4: Toccata and Fugue",
  applyStats: () => {
    if (runningAction(Downbeat)) addStat(Stat.DefIgnore, 45);
    addStat(Stat.DefIgnore, 45, Type.Liberation);
  },
});

const CI_S5 = new Sequence({
  name: "Ciaccona S5: Eternal Idyll to Lasting Summer",
  stats: [[Stat.DmgBonus, 40, Type.Liberation]],
});

const CI_S6 = new Sequence({ name: "Ciaccona S6: Unending Cadence" });

const CI_SEQUENCES = [CI_S1, CI_S2, CI_S3, CI_S4, CI_S5, CI_S6];

const MA12 = new ActionGroup("Mid-air - Attack 12", [MA1, MA2]);
const BA34 = new ActionGroup("Basic - Quadruple Time Steps 34", [BA3, BA4]);
const BA234 = new ActionGroup("Basic - Quadruple Time Steps 234", [BA2, BA3, BA4]);

const CI_ROTATION = new Rotation([
  SWAPIN, BA1,
  Skill, BA234.jump(), MA12, BA4.jump(), MA12, BA4,
  Downbeat, HERON.instaDash(), FLEURDELYS, Liberation, Outro,

  Intro, BA34.jump(),
  MA12, BA4,
  Skill, Downbeat, HERON.instaDash(), FLEURDELYS, Liberation, Outro,
]);

const CI_ROTATION_YELLOW = new Rotation([
  SWAPIN, BA1,
  Skill, BA234.jump(), MA12, BA4.jump(), MA12, BA4,
  Downbeat,HERON.instaDash(), FLEURDELYS, LiberationYellow, Outro,

  Intro, BA34.jump(),
  MA12, BA4,
  Skill, Downbeat, HERON.instaDash(), FLEURDELYS, LiberationYellow, Outro,
]);

const CI_ROTATION_S3 = new Rotation([
  SWAPIN, BA1,
  Skill, BA234.jump(), MA12, BA4,
  Skill, Downbeat, HERON.instaDash(), FLEURDELYS, Liberation, Outro,

  Intro, BA34,
  Skill, Downbeat, Skill, HERON.instaDash(), FLEURDELYS, Liberation, Outro,
]);

const CIACCONA_BUILD = {
  resonator: CIACCONA_RESONATOR,
  weapons: [WOODLAND_ARIA, NEW_STD_PISTOL, STATIC_MIST, SOLAR_FLAME],
  echoes: new Echoes({
    sets: [new EchoLoadout(NM_KELPIE_MAINSLOT, GUSTS_OF_WELKIN_5PC), new EchoLoadout(FLEURDELYS_MAINSLOT,
      GUSTS_OF_WELKIN_5PC), new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Aero3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Liberation, Substat.FlatAtk,
      Substat.Heavy),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Liberation, Substat.FlatAtk,
      Substat.Basic, Substat.Heavy),
  }),
  sequences: CI_SEQUENCES,
};
export const CIACCONA = new Loadout({
  id: 14071,
  ...CIACCONA_BUILD,
  rotation: { 0: CI_ROTATION, // 3: CI_ROTATION_S3 disabled for er and extension issue
   },
});
export const CIACCONA_YELLOW = new Loadout({ id: 14072, ...CIACCONA_BUILD, rotation: { 0: CI_ROTATION_YELLOW } });
