import { Rarity, Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sonata, Sonata2pc } from "../../engine/def/gear.js";
import { Mainslot, Resonator, Weapon } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { currentCast, casting, runningAction, queue, queueQTE, applyCurrent, applyTeam, revokeCurrent, revokeTeam, isHeld, stacksOf, ticksOf, forte1, addStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { Action, ActionGroup, DEFAULT_DODGE, SUCCESSFUL_DODGE } from "../../engine/def/action.js";
import { plainDodge } from "../../engine/def/body.js";
import { tuneBreak } from "../../engine/def/tunebreak.js";
import { Echoes } from "../../echoes/echoes.js";
import type { Echo } from "../../echoes/echoes.js";
import { MainstatBuild, Mainstat } from "../../echoes/mainstats.js";
import { ErSpread, Spread } from "../../echoes/substats.js";

function waybreakerAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Electro, scaling: Scaling.Atk, ...def });
}

const ARCFLASH_FULL = 10000;
const ROUND_FLIGHT = 2, SMITE_MISSILE_FLIGHT = 15, MISSILE_FLIGHT = 14;

function shot(commitFrame: number, flight: number, hit: object) {
  return { hitFrame: commitFrame + flight, commitFrame, ...hit };
}

const ANNIHILATION = new Buff({ name: "Waybreaker: Annihilation Mode" });
const IMPETUS_SURGE = new Buff({ name: "Waybreaker: Impetus Surge", duration: 60 * 8, lostOnSwap: true });
const HELIX_COUNT = new Buff({ name: "Waybreaker: Helix Turbine", maxStacks: 4, lostWith: IMPETUS_SURGE });
const HEAVY_BOOM_READY = new Buff({ name: "Waybreaker: Heavy Boom (ready)", lostWith: IMPETUS_SURGE });

const Dodge = DEFAULT_DODGE.variant(DEFAULT_DODGE.label, { inputPriority: 0, totalFrames: 10 });
Dodge.formOf = DEFAULT_DODGE;
const SuccessfulDodge = plainDodge(Body.MaleXL).variant("", { inputPriority: 0, chainFrames: undefined, totalFrames: 6,
  animPriority: { 0: 8 } });
SuccessfulDodge.formOf = SUCCESSFUL_DODGE;

const EBA1 = waybreakerAction("Kinetic Fusion 1", { cast: Cast.Basic, chainFrames: 20, totalFrames: 47,
  bullets: [shot(18, ROUND_FLIGHT, { mv: 2717, energy: 100, concerto: 200, offtune: 3992 })]});
const EBA2 = waybreakerAction("Kinetic Fusion 2", { cast: Cast.Basic, inputPriority: 1, after: [EBA1], chainFrames: 30,
  totalFrames: 55,
  bullets: [shot(14, ROUND_FLIGHT, { mv: 3571, energy: 132, concerto: 263, offtune: 5248 })]});
const EBA3 = waybreakerAction("Kinetic Fusion 3", { cast: Cast.Basic, inputPriority: 1, after: [EBA2], totalFrames: 35,
  bullets: [shot(33, ROUND_FLIGHT, { mv: 4502, energy: 166, concerto: 331, offtune: 6616 })]});
const EHA = waybreakerAction("Kinetic Fusion", { cast: Cast.Heavy, lacks: ANNIHILATION, castStamina: -1500,
  totalFrames: 101, animPriority: { 100: 2 }, castPriority: 3, bullets: [
    shot(50, ROUND_FLIGHT, { mv: 654, energy: 24, concerto: 48, offtune: 960 }),
    shot(70, ROUND_FLIGHT, { mv: 654, energy: 24, concerto: 48, offtune: 960 }),
    shot(90, ROUND_FLIGHT, { mv: 654, energy: 24, concerto: 48, offtune: 960 }),
    shot(92, ROUND_FLIGHT, { mv: 2700, energy: 100, concerto: 199, offtune: 3968 }),
  ]});
const EDC = waybreakerAction("Kinetic Fusion", { cast: Cast.DodgeCounter,
  chainFrames: 50, totalFrames: 59, animPriority: { 0: 2 }, castPriority: 8,
  bullets: [shot(33, ROUND_FLIGHT, { mv: 5983, energy: 220, concerto: 440, offtune: 8792 })]});
const TracerFlare = waybreakerAction("Tracer Flare", { cast: Cast.Skill, lacks: ANNIHILATION, cooldown: 60 * 5,
  chainFrames: 50, totalFrames: 61, animPriority: { 0: 4, 14: 3, 50: 1 }, castPriority: 4, bullets: [26, 26, 38,
    38].map((frame) => (
    shot(frame, MISSILE_FLIGHT, { mv: 545, energy: 20, concerto: 40, offtune: 800 })))});
const ChargedRound = waybreakerAction("Charged Round", { cast: Cast.Skill, input: Input.SkillHold, lacks: ANNIHILATION,
  cooldown: 60 * 5, totalFrames: 88, animPriority: { 0: 4, 64: 3, 88: 1 }, castPriority: 4,
  bullets: [64, 67, 70, 73, 76, 79, 82, 85].map((frame) => (
    shot(frame, MISSILE_FLIGHT, { mv: 817, energy: 30, concerto: 60, offtune: 1200 })))});
const ResonanceDeploy = waybreakerAction("Resonance Deploy", { cast: Cast.Basic, input: Input.Liberation,
  totalFrames: 60, animPriority: { 0: 5, 60: 2 }, castPriority: 5, node: Node.Liberation,
  bullets: [{ hitFrame: 44, mv: 13201, energy: 415, concerto: 1162, offtune: 13280, forte1: 1000 }],
  updateBuffs: () => { applyCurrent(ANNIHILATION, 1); }});

const BA1 = waybreakerAction("Resonance Smite 1", { cast: Cast.Basic, inputPriority: 1, holds: ANNIHILATION,
  chainFrames: 42, totalFrames: 68, bullets: [{ hitFrame: 24, mv: 5392, energy: 168, concerto: 469, offtune: 5360,
    forte1: 1068 }]});
const DC = waybreakerAction("Resonance Smite", { cast: Cast.DodgeCounter, inputPriority: 11,
  holds: ANNIHILATION, chainFrames: 42, totalFrames: 68, animPriority: { 0: 2 }, castPriority: 8,
  bullets: [{ hitFrame: 24, mv: 10164, energy: 320, concerto: 895, offtune: 10224, forte1: 1068 }]});
const BA2 = waybreakerAction("Resonance Smite 2", { cast: Cast.Basic, inputPriority: 2, after: [BA1, DC],
  chainFrames: 82, totalFrames: 122, bullets: [
    { hitFrame: 11, mv: 2018, energy: 64, concerto: 178, offtune: 2030, forte1: 522 },
    { hitFrame: 51, mv: 1009, energy: 32, concerto: 89, offtune: 1015, forte1: 131 },
    { hitFrame: 55, commitFrame: 51, mv: 1009, energy: 32, concerto: 89, offtune: 1015, forte1: 131 },
    { hitFrame: 60, commitFrame: 51, mv: 1009, energy: 32, concerto: 89, offtune: 1015, forte1: 131 },
    { hitFrame: 64, mv: 2018, energy: 64, concerto: 178, offtune: 2030, forte1: 263 },
    { hitFrame: 70, commitFrame: 51, mv: 1009, energy: 32, concerto: 89, offtune: 1015, forte1: 131 },
  ]});
const BA3 = waybreakerAction("Resonance Smite 3", { cast: Cast.Basic, inputPriority: 2, after: [BA2], chainFrames: 78,
  totalFrames: 104,
  bullets: [
    { hitFrame: 33, mv: 3824, energy: 121, concerto: 337, offtune: 3847, forte1: 645 },
    ...[45, 50, 54, 59].map((frame) => (
      shot(frame, SMITE_MISSILE_FLIGHT, { mv: 359, energy: 46, concerto: 127, offtune: 1443, forte1: 149 }))),
  ]});
const BA4 = waybreakerAction("Resonance Smite 4", { cast: Cast.Basic, inputPriority: 2, after: [BA3], chainFrames: 75,
  totalFrames: 89,
  bullets: [
    { hitFrame: 9, mv: 2384, energy: 75, concerto: 210, offtune: 2398, forte1: 500 },
    { hitFrame: 40, mv: 5562, energy: 175, concerto: 490, offtune: 5595, forte1: 700,
      updateDebuffs: () => { applyCurrent(IMPETUS_SURGE, 1); } },
  ]});
const BladeQuake = waybreakerAction("Blade Quake", { cast: Cast.Skill, input: Input.SkillHold, holds: ANNIHILATION,
  cooldown: 60 * 5, chainFrames: 39, totalFrames: 79, animPriority: { 0: 5, 39: 2 }, castPriority: 5, castConcerto: 500,
  bullets: [{ hitFrame: 22, mv: 4987, energy: 105, concerto: 293, offtune: 3344, forte1: 1168 }]});
const KineticReset = waybreakerAction("Kinetic Reset", { input: Input.Liberation, inputPriority: 1,
  holds: ANNIHILATION, chainFrames: 60, totalFrames: 91, animPriority: { 0: 5, 60: 2 }, castPriority: 5,
    node: Node.Liberation,
  cast: Cast.Basic, type: Type.Skill, bullets: [24, 24, 24, 24].map((frame) => (
    shot(frame, MISSILE_FLIGHT, { mv: 796, energy: 20, concerto: 40, offtune: 800 }))),
  updateBuffs: () => { revokeCurrent(ANNIHILATION); }});

const HelixTurbine = waybreakerAction("Helix Turbine", { cast: Cast.Heavy, input: Input.Dodge, inputPriority: 1,
  holds: IMPETUS_SURGE, castStamina: -2000, totalFrames: 32, animPriority: { 0: 8, 32: 2 }, castPriority: 8,
  node: Node.Forte, castConcerto: 500, bullets: [
    { hitFrame: 0, mv: 764, energy: 24, concerto: 68, offtune: 768, forte1: 272 },
    { hitFrame: 9, mv: 509, energy: 16, concerto: 45, offtune: 512, forte1: 272 },
  ], updateBuffs: () => {
    applyCurrent(HELIX_COUNT, 1);
    if (stacksOf(HELIX_COUNT) >= 4) applyCurrent(HEAVY_BOOM_READY, 1);
  }});
const HeavyBoom = waybreakerAction("Heavy Boom", { cast: Cast.Heavy, holds: HEAVY_BOOM_READY, chainFrames: 68,
  totalFrames: 131,
  animPriority: { 0: 8, 68: 2 }, castPriority: 8, node: Node.Forte, castForte1: 3000, bullets: [
    { hitFrame: 44, mv: 9257, energy: 117, concerto: 326, offtune: 3725, forte1: 716 },
    ...[56, 64, 71].map((hitFrame) => (
      { hitFrame, commitFrame: 56, mv: 4629, energy: 59, concerto: 163, offtune: 1863, forte1: 716 })),
  ], updateBuffs: () => { revokeCurrent(IMPETUS_SURGE); }});
const ThresholdExecution = waybreakerAction("Threshold Execution", { cast: Cast.Skill, inputPriority: 1,
  holds: ANNIHILATION, minForte1: ARCFLASH_FULL, resetForte1: true, cooldown: 60 * 25, totalFrames: 51,
  animPriority: { 0: 8, 50: 2 }, castPriority: 8, node: Node.Forte, castConcerto: 1000,
  bullets: [{ hitFrame: 38, mv: 56272, energy: 244, concerto: 684, offtune: 7808 }]});
const ThresholdFollowUp = ThresholdExecution.onInput(Input.Basic, { inputPriority: 10, after: [HeavyBoom],
  minForte1: ARCFLASH_FULL });

const RESONANCE_OVERRUN = new Buff({ name: "Waybreaker: Resonance Overrun", duration: 60 * 25, lostOnSwap: true,
  stats: [[Stat.Amp, 80]] });
const Barrage = waybreakerAction("Resonance Barrage", { cast: Cast.Liberation, input: Input.LiberationHold,
  castEnergy: -12500, cooldown: 60 * 25, chainFrames: 240, totalFrames: 323, animPriority: { 0: 10, 240: 2 },
    timestop: [0, 190],
  motionStop: [0, 190], bullets: [
    { hitFrame: 133, mv: 20876 },
    { hitFrame: 181, mv: 48709 },
  ], updateBuffs: () => { applyCurrent(RESONANCE_OVERRUN, 1); }});

const Intro = waybreakerAction("Assault Vent", { cast: Cast.Intro, qteFrames: 2,
  totalFrames: 60, animPriority: { 38: 5, 60: 2 }, motionStop: [0, 33], blocks: { swap: 68 },
  bullets: [{ hitFrame: 44, mv: 13201, energy: 1000, concerto: 1162, offtune: 13280, forte1: 1000 }]});
const SwapIn = BA2.swapIn();

const ASSAULT_SURGE = new Buff({ name: "Waybreaker: Outro - Assault Surge", duration: 60 * 14, lostOnSwap: true,
  stats: [[Stat.Amp, 38, Type.Echo]] });
const Outro = waybreakerAction("Assault Surge", { cast: Cast.Outro, totalFrames: 0,
  updateBuffs: () => queueQTE(ASSAULT_SURGE) });

const FrequencyShock = tuneBreak(120, 91, [0, 91], [0, 74],
  [[41, 10000], [41, 10000], [48, 10000], [52, 10000], [77, 120000]]);

function supportCast(press: Action): Action {
  return waybreakerAction(`Fire Support - ${press.label}`, { node: press.node, type: press.bullets[0]!.type,
    resetForte1: press.def.resetForte1,
    bullets: press.bullets.map(({ hitFrame, commitFrame, mv, forte1 }) => ({ hitFrame, commitFrame, mv, forte1 })),
    castForte1: press.castForte[0], applyStats: () => addStat(Stat.DamageReduce, 50) });
}
const SupportBA4 = supportCast(BA4), SupportBladeQuake = supportCast(BladeQuake);
const SupportHelix = supportCast(HelixTurbine), SupportThreshold = supportCast(ThresholdExecution);
const SUPPORT_CASTS: readonly { wait: number; cast: Action }[] = [
  { wait: 60, cast: supportCast(BA1) }, { wait: 47, cast: supportCast(BA2) }, { wait: 182, cast: supportCast(EBA3) },
  { wait: 195, cast: supportCast(ResonanceDeploy) }, { wait: 170, cast: supportCast(TracerFlare) },
  { wait: 212, cast: supportCast(BA3) }, { wait: 78, cast: SupportBA4 },
  { wait: 115, cast: SupportHelix }, { wait: 72, cast: SupportHelix }, { wait: 72, cast: SupportHelix },
  { wait: 72, cast: SupportHelix }, { wait: 32, cast: supportCast(HeavyBoom) }, { wait: 68, cast: SupportThreshold },
  { wait: 133, cast: supportCast(EBA1) }, { wait: 50, cast: supportCast(EBA2) },
];

const INTRO_LINK_CD = new Buff({ duration: 60 * 8 });
const COUNTER_LINK_CD = new Buff({ duration: 60 * 3 });
const HARMONIC_RESPONSE: Buff = new Buff({
  name: "Waybreaker: Harmonic Response", duration: 60 * 30,
  tick: {
    every: () => SUPPORT_CASTS[ticksOf(HARMONIC_RESPONSE)]?.wait ?? 0,
    fire: (n) => {
      const { cast } = SUPPORT_CASTS[n - 1]!;
      if (cast !== SupportThreshold || forte1() >= ARCFLASH_FULL) queue(cast);
    },
  },
  updateGlobal: () => {
    if (casting(Cast.Intro) && !runningAction(Intro) && !isHeld(INTRO_LINK_CD)) {
      queue(SupportBA4);
      applyCurrent(INTRO_LINK_CD, 1);
    } else if (casting(Cast.DodgeCounter) && !isHeld(COUNTER_LINK_CD)) {
      queue(SupportBladeQuake);
      applyCurrent(COUNTER_LINK_CD, 1);
    }
  },
});
const FIRE_SUPPORT = new Buff({ name: "Waybreaker: Fire Support", duration: 60 * 30, stats: [[Stat.DmgBonus, 20]] });
// Stack 2 stands from its start to 25s past its full 30s; a return cuts it to the 25s of stack 1.
const HARMONIC_CD = new Buff({ maxStacks: 2, duration: (stacks) => 60 * (stacks > 1 ? 55 : 25) });

const WB_SUPPORT_MODULE = new Inherent({
  name: "Support Module: Fire Support",
  updateBuffs: () => {
    if (currentCast().swapOut) {
      if (isHeld(HARMONIC_CD)) return;
      applyCurrent(HARMONIC_RESPONSE, 1);
      applyTeam(FIRE_SUPPORT, 1);
      applyCurrent(HARMONIC_CD, 2);
    } else if (casting(Cast.Intro) || runningAction(SwapIn)) {
      applyCurrent(ANNIHILATION, 1);
      if (!isHeld(HARMONIC_RESPONSE)) return;
      revokeCurrent(HARMONIC_RESPONSE);
      revokeTeam(FIRE_SUPPORT);
      revokeCurrent(HARMONIC_CD);
      applyCurrent(HARMONIC_CD, 1);
    }
  },
});

const WB_OVERCLOCK = new Inherent({ name: "Resonance Circuit: Overclock Charge (unimplemented)" });

const WAYBREAKER_TALENTS = new Talent({
  name: "Waybreaker: Mechsuit Lv. 20",
  stats: [[Stat.FlatHp, 7000], [Stat.BonusAtk, 130], [Stat.CritRate, 65], [Stat.CritDmg, 120], [Stat.ER, 20],
    [Stat.DmgBonus, 120, Attribute.Electro]],
});

export const WAYBREAKER_RESONATOR = new Resonator({
  id: 7101,
  body: Body.MaleXL,
  release: 4.0,
  name: "Waybreaker",
  stats: [[Stat.BaseHp, 10775], [Stat.BaseAtk, 1024], [Stat.BaseDef, 1137]],
  talent: WAYBREAKER_TALENTS,
  inherent1: WB_SUPPORT_MODULE,
  inherent2: WB_OVERCLOCK,
  element: Attribute.Electro,
  weapon: WeaponType.Sword,
  color: "#6f7bd8",
  actions: [EBA1, EBA2, EBA3, EHA, EDC, TracerFlare, ChargedRound, ResonanceDeploy, BA1, BA2, SwapIn, BA3, BA4, DC,
    BladeQuake, KineticReset, HelixTurbine, HeavyBoom, ThresholdExecution, ThresholdFollowUp, Barrage, Intro, Outro,
    Dodge, SuccessfulDodge, FrequencyShock],
  maxEnergy: 12500,
  maxForte1: ARCFLASH_FULL,
  forteScale: 0.01,
  tier: Rarity.FreeS0,
});

const NO_WEAPON = new Weapon({ id: 21020164, weaponType: WeaponType.Sword, tier: Rarity.FreeS0, name: "No Weapon" });
const NO_ECHO = new Mainslot({ id: 6000511, cost: 4, name: "No Echo" });
const NO_SONATA = new Sonata({ id: 64, name: "No Sonata",
  sonata2pc: new Sonata2pc({ id: 64, name: "No Sonata", echoes: [NO_ECHO] }) });
const NO_SUBSTATS = new ErSpread([], [{ rolls: 0, piece: new Spread("No Substats", []) }]);
class NoEchoes extends Echoes {
  override worn(): Echo[] { return []; }
}

const BA1234 = new ActionGroup([BA1, BA2, BA3, BA4]);

const WAYBREAKER_ROTATION = new Rotation([
  Intro.noBreak(), Barrage.everyOther(), BA1234,
  HelixTurbine, HelixTurbine, HelixTurbine, HelixTurbine,
  HeavyBoom, ThresholdExecution.insta(), Outro,
]);

export const WAYBREAKER = new Loadout({
  id: 71011,
  resonator: WAYBREAKER_RESONATOR,
  weapons: [NO_WEAPON],
  echoes: new NoEchoes({
    sets: [new EchoLoadout(NO_ECHO, NO_SONATA)],
    mainstats: [new MainstatBuild("No Echoes",
      [Mainstat.CR4, Mainstat.ATK3, Mainstat.ATK3, Mainstat.ATK1, Mainstat.ATK1])],
    substats: NO_SUBSTATS,
    highSubstats: NO_SUBSTATS,
  }),
  rotation: WAYBREAKER_ROTATION,
});
