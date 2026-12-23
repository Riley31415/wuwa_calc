import { Rarity, Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sonata, Sonata2pc } from "../../engine/def/gear.js";
import { Mainslot, Resonator, Weapon } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { currentCast, casting, runningAction, queue, applyCurrent, applyTeam, revokeCurrent, revokeTeam, isHeld, stacksOf, ticksOf, forte1, toQTE } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { Action, ActionGroup, DEFAULT_DODGE, SUCCESSFUL_DODGE } from "../../engine/def/action.js";
import { plainDodge } from "../../engine/def/body.js";
import { tuneBreak } from "../../engine/def/tunebreak.js";
import { Echoes } from "../../echoes/echoes.js";
import type { Echo } from "../../echoes/echoes.js";
import { during, later, timed, timedAs } from "../timed.js";
import FRAMES from "../../../import/7101.json" with { type: "json" };
import { MainstatBuild, Mainstat } from "../../echoes/mainstats.js";
import { ErSpread, Spread } from "../../echoes/substats.js";

function waybreakerAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Electro, scaling: Scaling.Atk, ...def });
}

const ARCFLASH_FULL = 10000;
const DODGE_HOLD = 12, FULL_CHARGE = 72, CHARGED_ROUND_LAST_SHOT = 81;

const ANNIHILATION = new Buff({ name: "Waybreaker: Annihilation Mode" });
const IMPETUS_SURGE = new Buff({ name: "Waybreaker: Impetus Surge", maxStacks: 2, lostOnSwap: true,
  duration: (stacks) => 60 * (stacks > 1 ? 15 : 10) });
const HELIX_COUNT = new Buff({ name: "Waybreaker: Helix Turbine", maxStacks: 4, lostWith: IMPETUS_SURGE });
const HEAVY_BOOM_READY = new Buff({ name: "Waybreaker: Heavy Boom (ready)", lostWith: IMPETUS_SURGE });

const DODGE = FRAMES["71011102 AM_FloatingMode_Dodge_B"];
const Dodge = DEFAULT_DODGE.variant(DEFAULT_DODGE.label, timed(DODGE, { inputPriority: 0 }));
Dodge.formOf = DEFAULT_DODGE;
const SuccessfulDodge = plainDodge(Body.MaleXL).variant("", timed(FRAMES["71011110 AM_FloatingMode_LimiteDodge_B"],
  { inputPriority: 0 }));
SuccessfulDodge.formOf = SUCCESSFUL_DODGE;

const EBA1 = waybreakerAction("Kinetic Fusion 1", timed(FRAMES["71013101 AM_ExploreMode_Attack01"],
  { cast: Cast.Basic }));
const EBA2 = waybreakerAction("Kinetic Fusion 2", timed(FRAMES["71013102 AM_ExploreMode_Attack02"],
  { cast: Cast.Basic, inputPriority: 1, after: [EBA1] }));
const EBA3 = waybreakerAction("Kinetic Fusion 3", timed(FRAMES["71013103 AM_ExploreMode_Attack03"],
  { cast: Cast.Basic, inputPriority: 1, after: [EBA2] }));
const HELD_FIRE = FRAMES["71013301 AM_ExploreMode_Attack04_Start"],
  RELEASE = FRAMES["71013303 AM_ExploreMode_Attack04_SuperShoot"];
const EHA = waybreakerAction("Kinetic Fusion", timed([HELD_FIRE, later(HELD_FIRE.endSkill, RELEASE)],
  { cast: Cast.Heavy, lacks: ANNIHILATION, stamina: [[HELD_FIRE.endSkill, RELEASE.onCast.stamina]],
    bullets: [29, 37, 45].map((frame) => (
      { hitFrame: frame + 1, commitFrame: frame, mv: 654, energy: 24, concerto: 48, offtune: 960 })) }));
const EDC = waybreakerAction("Kinetic Fusion", timed(FRAMES["71013501 AM_ExploreMode_Attack03_LimitDodge"],
  { cast: Cast.DodgeCounter }));
const TracerFlare = waybreakerAction("Tracer Flare", timed([FRAMES["71013401 AM_ExploreMode_Attack05_Fire_Start"],
  FRAMES["71013401 AM_ExploreMode_Attack05_Fire_Loop"], FRAMES["71013401 AM_ExploreMode_Attack05_Fire_End"]],
  { cast: Cast.Skill, lacks: ANNIHILATION }));
const CHARGED_START = FRAMES["71013403 AM_ExploreMode_Attack05_Fire_Start"];
const ChargedRound = waybreakerAction("Charged Round", timed([
  FRAMES["71013402 AM_ExploreMode_Attack05_LockOn_Start"], later(FULL_CHARGE, CHARGED_START),
  later(FULL_CHARGE, FRAMES["71013403 AM_ExploreMode_Attack05_Fire_Loop_02 eaf73d7b"]),
  later(FULL_CHARGE + CHARGED_ROUND_LAST_SHOT, FRAMES["71013403 AM_ExploreMode_Attack05_Fire_End"])],
  { cast: Cast.Skill, input: Input.SkillHold, lacks: ANNIHILATION, cooldown: CHARGED_START.cooldown }));
const ResonanceDeploy = waybreakerAction("Resonance Deploy", timed([
  FRAMES["71013201 AM_ExploreMode_Attack06_Start01"], FRAMES["71013201 AM_ExploreMode_Attack06_Loop"],
  FRAMES["71013201 AM_ExploreMode_Attack06_End"]],
  { cast: Cast.Basic, input: Input.Liberation, node: Node.Liberation,
    atCast: { gives: [ANNIHILATION] } }));

const BA1 = waybreakerAction("Resonance Smite 1", timed(FRAMES["71012101 AM_WipeoutMode_Attack01"],
  { cast: Cast.Basic, inputPriority: 1, holds: ANNIHILATION }));
const DC = waybreakerAction("Resonance Smite", timed(FRAMES["71012901 AM_WipeoutMode_Attack01_LimitDodge"],
  { cast: Cast.DodgeCounter, inputPriority: 11, holds: ANNIHILATION }));
const BA2 = waybreakerAction("Resonance Smite 2", timed(FRAMES["71012102 AM_WipeoutMode_Attack02"],
  { cast: Cast.Basic, inputPriority: 2, after: [BA1, DC] }));
const BA3 = waybreakerAction("Resonance Smite 3", timed(FRAMES["71012103 AM_WipeoutMode_Attack03"],
  { cast: Cast.Basic, inputPriority: 2, after: [BA2] }));
const BA4 = waybreakerAction("Resonance Smite 4", timed(FRAMES["71012104 AM_WipeoutMode_Attack04"],
  { cast: Cast.Basic, inputPriority: 2, after: [BA3],
    bullets: [{ hit: 2, atHit: { when: () => stacksOf(IMPETUS_SURGE) <= 1, takes: [IMPETUS_SURGE],
    gives: [IMPETUS_SURGE] } }] }));
const BladeQuake = waybreakerAction("Blade Quake", timed(FRAMES["71012403 AM_WipeoutMode_Attack05"],
  { cast: Cast.Skill, input: Input.SkillHold, holds: ANNIHILATION, cooldown: 60 * 5 }));
const KineticReset = waybreakerAction("Kinetic Reset", timed(FRAMES["71012701 AM_Switch_ExploreMode"],
  { cast: Cast.Basic, type: Type.Skill, input: Input.Liberation, inputPriority: 1, holds: ANNIHILATION,
    node: Node.Liberation, atCast: { takes: [ANNIHILATION] } }));

const HELIX = FRAMES["71012605 AM_WipeoutMode_Attack07_Loop_01"];
const helix = (def: object): object => ({ cast: Cast.Heavy, input: Input.Dodge, holds: IMPETUS_SURGE, node: Node.Forte,
  atCast: [{ when: () => stacksOf(IMPETUS_SURGE) < 2, gives: [IMPETUS_SURGE] }, { gives: [HELIX_COUNT] },
    { when: () => stacksOf(HELIX_COUNT) >= 4, gives: [HEAVY_BOOM_READY] }], ...def });
// The press dodges first: Dodge counts as held from 12 frames on, and stays held through the Helix Turbines after it.
const HelixStart = waybreakerAction("Helix Turbine (Start)", timed([during(DODGE, 0, DODGE_HOLD),
  later(DODGE_HOLD, HELIX)], helix({ inputPriority: 1, castForte1: HELIX.onCast.forte1,
  stamina: [[DODGE_HOLD, HELIX.onCast.stamina]] })));
const HelixTurbine = waybreakerAction("Helix Turbine", timed(HELIX, helix({ inputPriority: 2 })));
HelixTurbine.setAfter([HelixStart, HelixTurbine]);
const HeavyBoom = waybreakerAction("Heavy Boom", timed(FRAMES["71012603 AM_WipeoutMode_Attack07_SuperAttack"],
  { cast: Cast.Heavy, holds: HEAVY_BOOM_READY, node: Node.Forte,
    atCast: { takes: [IMPETUS_SURGE] } }));
const ThresholdExecution = waybreakerAction("Threshold Execution", timed(
  FRAMES["71012404 AM_WipeoutMode_Attack05_SuperAttack"], { cast: Cast.Skill, inputPriority: 1, holds: ANNIHILATION,
    minForte1: ARCFLASH_FULL, cooldown: 60 * 25, node: Node.Forte }));
const ThresholdFollowUp = ThresholdExecution.onInput(Input.Basic, { inputPriority: 10, after: [HeavyBoom],
  minForte1: ARCFLASH_FULL });

const RESONANCE_OVERRUN = new Buff({ name: "Waybreaker: Resonance Overrun", duration: 60 * 25, lostOnSwap: true,
  stats: [[Stat.Amp, 80]] });
const Barrage = waybreakerAction("Resonance Barrage", timedAs({ forte2: null })(FRAMES["71012801 AM_Burst01"],
  { cast: Cast.Liberation, input: Input.LiberationHold,
    atCast: { gives: [RESONANCE_OVERRUN] } }));

const Intro = waybreakerAction("Assault Vent", timed([FRAMES["71011115 AM_ExploreMode_Attack06_Start01_QTE"],
  FRAMES["71011115 AM_ExploreMode_Attack06_Loop_QTE"], FRAMES["71011115 AM_ExploreMode_Attack06_End_QTE_02"]],
  { cast: Cast.Intro }));
const SwapIn = BA2.swapIn();

const ASSAULT_SURGE = new Buff({ name: "Waybreaker: Outro - Assault Surge", duration: 60 * 14, lostOnSwap: true,
  stats: [[Stat.Amp, 38, Type.Echo]] });
const Outro = waybreakerAction("Assault Surge", { cast: Cast.Outro, endSkill: 0,
  atCast: { gives: [toQTE(ASSAULT_SURGE)] } });

const FrequencyShock = tuneBreak(121, 92, [0, 92], [0, 75],
  [[41, 10000], [41, 10000], [48, 10000], [52, 10000], [77, 120000]]);

function supportCast(press: Action, cutAt = Infinity): Action {
  return waybreakerAction(`Fire Support - ${press.label}`, { node: press.node, type: press.bullets[0]!.type,
    resetForte1: press.def.resetForte1,
    bullets: press.bullets.filter(({ hitFrame, commitFrame }) => (commitFrame ?? hitFrame) < cutAt)
      .map(({ hitFrame, commitFrame, mv, forte1 }) => ({ hitFrame, commitFrame, mv, forte1 })),
    castForte1: press.castForte[0], stats: [[Stat.DamageReduce, 50]] });
}
const SupportBA1 = supportCast(BA1), SupportBA2 = supportCast(BA2, 61), SupportBA4 = supportCast(BA4);
const SupportHelix = supportCast(HelixTurbine), SupportThreshold = supportCast(ThresholdExecution);
const SupportBladeQuake = supportCast(BladeQuake);
const SUPPORT_CASTS: readonly { wait: number; cast: Action }[] = [
  { wait: 61, cast: SupportBA1 }, { wait: 42, cast: SupportBA2 }, { wait: 92, cast: supportCast(EBA3) },
  { wait: 206, cast: supportCast(ResonanceDeploy) }, { wait: 102, cast: supportCast(TracerFlare) },
  { wait: 200, cast: supportCast(BA3) }, { wait: 79, cast: SupportBA4 },
  { wait: 226, cast: SupportHelix }, { wait: 72, cast: SupportHelix }, { wait: 72, cast: SupportHelix },
  { wait: 72, cast: SupportHelix }, { wait: 40, cast: supportCast(HeavyBoom) }, { wait: 67, cast: SupportThreshold },
  { wait: 89, cast: supportCast(EBA1) }, { wait: 31, cast: supportCast(EBA2) },
  { wait: 222, cast: SupportBA1 }, { wait: 42, cast: SupportBA2 },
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
const FIRE_SUPPORT = new Buff({ name: "Waybreaker: Fire Support", duration: 60 * 30, stats: [[Stat.DmgBonus, 30]] });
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
    BladeQuake, KineticReset, HelixStart, HelixTurbine, HeavyBoom, ThresholdExecution, ThresholdFollowUp, Barrage,
    Intro, Outro, Dodge, SuccessfulDodge, FrequencyShock],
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
  HelixStart, HelixTurbine, HelixTurbine, HelixTurbine,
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
