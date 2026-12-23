import { Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { casting, runningAction, currentHit, applyCurrent, applyTeam, revokeTeam, revokeCurrent, isHeld, forte2, addStatAs, addStat, frozenStacks, runningAnyOf, addStamina } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { DODGE, ActionGroup, Action, Cooldown } from "../../engine/def/action.js";
import { DODGE_GRANTS, DODGE_LACKS } from "../../engine/def/dodge.js";
import { LUX_UMBRA } from "../../weapons/pistol.js";
import { NEW_STD_PISTOL, STATIC_MIST } from "../../weapons/standard.js";
import { CLAWPRINT_2PC, CORROSAURUS_MAINSLOT, FLAMEWING_SHADOW_3PC, CORROSAURUS } from "../../echoes/septimont.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { EchoRecord } from "../../echoes/record.js";
import { timedAs } from "../timed.js";
import FRAMES from "../../../import/1208.json" with { type: "json" };

const timed = timedAs({ forte3: "forte2" });

function galbrenaAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Fusion, scaling: Scaling.Atk, ...def });
}

const DEMON_HYPOSTASIS: Buff = new Buff({
  name: "Galbrena: Demon Hypostasis",
  duration: 60 * 50,
  afterHit: () => {
    if (forte2() > 0 || !(currentHit().forte2 < 0 || runningAction(Ravage))) return;
    revokeTeam(AFTERFLAME);
    revokeCurrent(DEMON_HYPOSTASIS);
  },
});

const BA1 = galbrenaAction("Slayer's Trigger 1", timed(FRAMES["1208001 AM_Attack01_N_S"],
  { cast: Cast.Basic, castPosition: Position.Grounded, lacks: DEMON_HYPOSTASIS, type: Type.Heavy }));

const DC = galbrenaAction("Blood for Blood", timed(FRAMES["1208005 AM_Attack03_N_Child"], { cast: Cast.DodgeCounter,
  type: Type.Heavy }));
const MA = galbrenaAction("Ashfall Barrage (Plunge)", timed(FRAMES["1208008 AM_AirAttack_End midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, endPosition: Position.Grounded, type: Type.Heavy }));
const MASustained = galbrenaAction("Ashfall Barrage (Sustained Fire)", { cast: Cast.Basic, staminaRate: -2000,
  input: Input.BasicHold, castPosition: Position.Midair, castPriority: 2, type: Type.Heavy,
  bullets: [{ hitFrame: 0, mv: 2684, energy: 38, concerto: 53, offtune: 1200 }] });

const DRIVE = { updateBuffs: () => applyCurrent(BURNING_DRIVE, 1) };
const ENCROACH_CD = new Cooldown({ frames: 60 * 5 });
const Encroach = galbrenaAction("Encroach", { endPosition: Position.Midair, totalFrames: 66,
  animPriority: { 0: 4, 14: 2 }, castPriority: 4, cooldown: ENCROACH_CD, cast: Cast.Skill, type: Type.Heavy, bullets: [
    { hitFrame: 12, mv: 1074, energy: 198, concerto: 67, offtune: 1512, forte1: 5 },
    { hitFrame: 32, commitFrame: 17, mv: 2504, energy: 461, concerto: 155, offtune: 3527, forte1: 5 },
  ], ...DRIVE });
const AscentOfMalice = galbrenaAction("Ascent of Malice", timed(FRAMES["1208101 AM_Skill01"],
    { cast: Cast.Skill, inputPriority: 1, minForte1: 100, cooldown: 60 * 13, type: Type.Heavy, castForte2: 100,
    resetForte2: true, updateBuffs: () => {
    applyCurrent(BURNING_DRIVE, 1);
    applyCurrent(DEMON_HYPOSTASIS, 1);
  } }));

const SeraphicExecution1 = galbrenaAction("Seraphic Execution 1", timed(FRAMES["1208011 AM_Attack01_EX"],
  { cast: Cast.Basic, inputPriority: 2, castPosition: Position.Grounded, holds: DEMON_HYPOSTASIS, node: Node.Forte,
  type: Type.Heavy }));

const FlamewingVerdict1 = galbrenaAction("Flamewing Verdict 1", timed(FRAMES["1208020 AM_HeavyAttack_evil01"],
  { cast: Cast.Heavy, inputPriority: 1, holds: DEMON_HYPOSTASIS, node: Node.Forte }));

const Ravage = galbrenaAction("Ravage", { cast: Cast.Skill, endPosition: Position.Midair, totalFrames: 60,
  animPriority: { 0: 6, 32: 2 }, castPriority: 4, cooldown: ENCROACH_CD, inputPriority: 1, holds: DEMON_HYPOSTASIS,
  node: Node.Forte, type: Type.Heavy, bullets: [
    { hitFrame: 12, mv: 1074, energy: 198, concerto: 67, offtune: 1512, forte2: -5 },
    { hitFrame: 32, commitFrame: 17, mv: 2504, energy: 461, concerto: 155, offtune: 3527, forte2: -5 },
  ], updateBuffs: () => applyCurrent(BURNING_DRIVE, 1)
});

const PurgatoryScourge = galbrenaAction("Purgatory Scourge", timed(FRAMES["1208019 AM_Attack03_EX_Lim"],
  { cast: Cast.DodgeCounter, inputPriority: 11, holds: DEMON_HYPOSTASIS, node: Node.Forte, type: Type.Heavy }));
const HellsentBarrage = galbrenaAction("Hellsent Barrage (Plunge)", timed(FRAMES["1208008 AM_AirAttack_End 0c77b016"],
  { cast: Cast.Basic, inputPriority: 2, castPosition: Position.Midair, holds: DEMON_HYPOSTASIS,
  endPosition: Position.Grounded, node: Node.Forte, type: Type.Heavy }));

const demonForm = (): boolean => runningAction(SeraphicExecution1) || runningAction(SeraphicExecution2)
  || runningAction(SeraphicExecution3) || runningAction(SeraphicExecution4) || runningAction(SeraphicExecution5)
  || runningAction(FlamewingVerdict1) || runningAction(FlamewingVerdict2) || runningAction(FlamewingVerdict3)
  || runningAction(HellsentBarrage) || runningAction(PurgatoryScourge);

const Liberation = galbrenaAction("Hellfire Absolution", timed(FRAMES["1208301 AM_Burst"], { cast: Cast.Liberation,
  cooldown: 60 * 25, type: Type.Echo, updateBuffs: () => applyCurrent(HELLFIRE_WINDOW, 1) }));

const Intro = galbrenaAction("Hellflare Overload", timed(FRAMES["1208401 AM_QTE"], { lacks: DEMON_HYPOSTASIS,
  cast: Cast.Intro, ...DRIVE }));
const DemonIntro = Intro.variant("Hellflare Overload (Demon Hypostasis)", timed(FRAMES["1208401 AM_QTE"],
  { holds: DEMON_HYPOSTASIS, bullets: [{ hit: 1, forte1: 0 }] }));
const SeraphicExecution2 = galbrenaAction("Seraphic Execution 2", timed(FRAMES["1208012 AM_Attack02_EX"],
  { cast: Cast.Basic, inputPriority: 3, after: [SeraphicExecution1, AscentOfMalice, FlamewingVerdict1, Liberation,
  DemonIntro], holds: DEMON_HYPOSTASIS, node: Node.Forte, type: Type.Heavy }));
const FlamewingVerdict2 = galbrenaAction("Flamewing Verdict 2", timed(FRAMES["1208021 AM_HeavyAttack_evil02"],
  { cast: Cast.Heavy, inputPriority: 1, after: [FlamewingVerdict1, DemonIntro], holds: DEMON_HYPOSTASIS,
  node: Node.Forte }));
const FlamewingVerdict3 = galbrenaAction("Flamewing Verdict 3", timed(FRAMES["1208022 AM_HeavyAttack_evil03"],
  { cast: Cast.Heavy, inputPriority: 1, after: [FlamewingVerdict2], holds: DEMON_HYPOSTASIS, node: Node.Forte,
  type: Type.Echo }));
// Lowered from 11: above 10 an Outro would cut into a Liberation holding 10
const Outro = galbrenaAction("Ashen Pursuit", { cast: Cast.Outro, castPriority: 10, type: Type.Outro, bullets: [
    { hitFrame: 0, mv: 7950 },
    { hitFrame: 9, commitFrame: 0, mv: 7950 },
    { hitFrame: 19, commitFrame: 0, mv: 7950 },
    { hitFrame: 34, commitFrame: 0, mv: 55650 },
  ]});

const BURNING_DRIVE = new Buff({
  name: "Galbrena: Burning Drive",
  duration: 60 * 4,
  stats: [[Stat.BonusAtk, 20]],
  applyStats: () => {
    if (isHeld(GB_S2)) addStatAs(GB_S2, Stat.BonusAtk, 70);
  },
});

const OATHBOUND_HUNT = new Buff({
  name: "Galbrena: Fated End", maxStacks: 4, duration: 60 * 5.5,
  stats: [[Stat.Amp, 5]], perStack: true,
});
const GB_INHERENT_1 = new Inherent({
  name: "Inherent: Oathbound Hunt",
  grants: [{ on: () => !casting(Cast.Echo), buff: OATHBOUND_HUNT, onHit: true }],
});
const GB_INHERENT_2 = new Inherent({
  name: "Inherent: Sin Feaster",
  updateBuffs: () => { if (runningAnyOf(LAST_STAGES)) addStamina(1000); },
});

const AFTERFLAME_ECHOES = new EchoRecord({ lostWith: DEMON_HYPOSTASIS });

const AFTERFLAME = new Buff({
  name: "Galbrena: Afterflame", maxStacks: 40,
  applyStats: () => {
    if (demonForm() || runningAction(Ravage)) {
      addStat(Stat.DamageReduce, -Math.min(60, 1.5 * frozenStacks()));
      // Read here: inside `addStatAs` the current gear is the sequence, not this buff
      const flame = frozenStacks();
      if (isHeld(GB_S1)) addStatAs(GB_S1, Stat.CritDmg, Math.min(80, 2 * flame));
      if (isHeld(GB_S6)) addStatAs(GB_S6, Stat.Amp, Math.min(35, 0.875 * flame), Attribute.Fusion);
    }
  },
});

const HELLFIRE_WINDOW = new Buff({
  name: "Galbrena: Hellfire Absolution",
  duration: 60 * 14, lostWith: DEMON_HYPOSTASIS,
  applyStats: () => {
    if (!demonForm()) return;
    addStat(Stat.MulMv, 85);
    addStat(Stat.OfftuneMult, 145.2);
  },
});

const GB_S1 = new Sequence({ name: "Galbrena S1: Heart of Defiance Ever Ablaze" });

const GB_S2 = new Sequence({ name: "Galbrena S2: Hellbound Dive of Fire and Abyss" });

const GB_S3 = new Sequence({
  name: "Galbrena S3: Hunter's Blood Oath Rekindled",
  applyStats: () => { if (runningAction(Liberation)) addStat(Stat.MulMv, 130); },
});

const CARRY_FORTH = new Buff({
  name: "Galbrena S4: Carry Forth This Fading Spark",
  duration: 60 * 20,
  stats: [[Stat.DmgBonus, 20]],
});
const GB_S4 = new Sequence({
  name: "Galbrena S4: Carry Forth This Fading Spark",
  updateGlobal: () => { if (casting(Cast.Echo)) applyTeam(CARRY_FORTH, 1); },
});

const GB_S5 = new Sequence({
  name: "Galbrena S5: Though Light Fades, Torment Consumes",
  applyStats: () => {
    if (runningAction(Encroach) || runningAction(AscentOfMalice) || runningAction(Ravage)) addStat(Stat.MulMv, 150);
  },
});

// S6 multiplies over Hellfire's x1.85, but MulMv adds up, hence 60 * 1.85
const GB_S6 = new Sequence({
  name: "Galbrena S6: I Remain Who I am, Eternal My Flame",
  applyStats: () => {
    if (demonForm()) addStat(Stat.MulMv, isHeld(HELLFIRE_WINDOW) ? 60 * 1.85 : 60);
  },
});

const GB_SEQUENCES = [GB_S1, GB_S2, GB_S3, GB_S4, GB_S5, GB_S6];

const GALBRENA_TALENTS = new Talent({
  name: "Galbrena: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.CritDmg, 16]],
});

const Hellstride = galbrenaAction("Hellstride", { castStamina: -2000, castPosition: Position.Grounded,
  lacks: DODGE_LACKS, grants: DODGE_GRANTS, keepsChain: true, cast: Cast.GroundDodge, totalFrames: 20,
  animPriority: { 0: 7, 19: 6 }, castPriority: 7, type: Type.Basic, scaling: Scaling.Fixed,
  bullets: [{ hitFrame: 4, mv: 66600 }], ...DRIVE });

const GB_WEAPONS = [LUX_UMBRA, NEW_STD_PISTOL, STATIC_MIST];
const GB_ECHOES = [new EchoLoadout(CORROSAURUS_MAINSLOT, FLAMEWING_SHADOW_3PC, CLAWPRINT_2PC)];
const BA2 = galbrenaAction("Slayer's Trigger 2", timed(FRAMES["1208002 AM_Attack02_N"],
  { cast: Cast.Basic, inputPriority: 1, type: Type.Heavy }));
const BA12 = new ActionGroup([BA1, BA2]);
const BA3 = galbrenaAction("Slayer's Trigger 3", timed(FRAMES["1208003 AM_Attack03_N"],
  { cast: Cast.Basic, inputPriority: 1, type: Type.Heavy }));
const BA4 = galbrenaAction("Slayer's Trigger 4", timed(FRAMES["1208004 AM_Attack04_N"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA3, DC], type: Type.Echo }));
const BA234 = new ActionGroup([BA2, BA3, BA4]);
const BA34 = new ActionGroup([BA3, BA4]);
const BA23 = new ActionGroup([BA2, BA3]);

const HA1 = galbrenaAction("Volley of Death 1", timed(FRAMES["1208016 AM_HeavyAttack_Human01"],
  { cast: Cast.Heavy, castPosition: Position.Grounded }));
BA2.setAfter([BA1, BA4, HA1, Liberation, Intro]);
const HA2 = galbrenaAction("Volley of Death 2", timed(FRAMES["1208017 AM_HeavyAttack_Human02"],
  { cast: Cast.Heavy, after: [HA1, Intro] }));
const HA3 = galbrenaAction("Volley of Death 3", timed(FRAMES["1208018 AM_HeavyAttack_Human03"],
  { cast: Cast.Heavy, after: [HA2], type: Type.Echo }));
BA3.setAfter([BA2, HA2, HA3, MA]);

const HA23 = new ActionGroup([HA2, HA3]);
const HA123 = new ActionGroup([HA1, HA2, HA3]);
const SeraphicExecution3 = galbrenaAction("Seraphic Execution 3", timed(FRAMES["1208013 AM_Attack03_EX"],
  { cast: Cast.Basic, inputPriority: 3, holds: DEMON_HYPOSTASIS, node: Node.Forte, type: Type.Heavy }));
const SeraphicExecution4 = galbrenaAction("Seraphic Execution 4", timed(FRAMES["1208009 AM_Attack04_EXH"],
  { inputPriority: 3, after: [SeraphicExecution3, PurgatoryScourge], holds: DEMON_HYPOSTASIS, node: Node.Forte,
  cast: Cast.Basic, type: Type.Echo, ...DRIVE }));
const SeraphicExecution5 = galbrenaAction("Seraphic Execution 5", timed(FRAMES["1208006 AM_Attack05_1_N"],
  { cast: Cast.Basic, inputPriority: 3, after: [SeraphicExecution4], holds: DEMON_HYPOSTASIS, node: Node.Forte,
  type: Type.Echo }));
const LAST_STAGES = new Set<Action>([BA4, SeraphicExecution5, HA3, FlamewingVerdict3]);
HA1.setAfter([BA1, BA2, BA3, BA4, DC, MA, MASustained, HA3, Encroach, AscentOfMalice, Liberation, Ravage,
  PurgatoryScourge, HellsentBarrage, SeraphicExecution1, SeraphicExecution2, SeraphicExecution3, SeraphicExecution4,
  SeraphicExecution5, FlamewingVerdict1, FlamewingVerdict2, FlamewingVerdict3, DemonIntro]);
SeraphicExecution3.setAfter([SeraphicExecution2, SeraphicExecution5, FlamewingVerdict2, FlamewingVerdict3,
  HellsentBarrage]);

const GALBRENA_RESONATOR = new Resonator({
  id: 1208,
  body: Body.FemaleXL,
  release: 2.7,
  name: "Galbrena",
  stats: [[Stat.BaseHp, 10300], [Stat.BaseAtk, 462.5], [Stat.BaseDef, 1112.2202]],
  talent: GALBRENA_TALENTS,
  inherent1: GB_INHERENT_1,
  inherent2: GB_INHERENT_2,
  element: Attribute.Fusion,
  weapon: WeaponType.Pistols,
  color: "#3454ac",
  actions: [BA1, BA2, BA2.onInput(Input.SwapIn, timed(FRAMES["1208002 AM_Attack02_N"],
    { castPosition: Position.Grounded })), BA3, BA4, DC, MA, MA.swapIn(),
    MASustained, HA1, HA2, HA3, Encroach, AscentOfMalice,
    SeraphicExecution1, SeraphicExecution2, SeraphicExecution2.onInput(Input.SwapIn,
      timed(FRAMES["1208012 AM_Attack02_EX"], { castPosition: Position.Grounded, holds: DEMON_HYPOSTASIS })),
      SeraphicExecution3, SeraphicExecution4,
    SeraphicExecution5, FlamewingVerdict1, FlamewingVerdict2, FlamewingVerdict3, Ravage, PurgatoryScourge,
    HellsentBarrage, HellsentBarrage.swapIn(), Liberation, Intro, Outro, Hellstride, DemonIntro],
  maxEnergy: 12500,
  maxForte1: 100,
  maxForte2: 100,

  updateGlobal: () => {
    if (casting(Cast.Echo) && !isHeld(DEMON_HYPOSTASIS) && AFTERFLAME_ECHOES.claim()) applyTeam(AFTERFLAME, 8);
  },
});

const SeraphicExecution2345 = new ActionGroup([SeraphicExecution2,
  SeraphicExecution3, SeraphicExecution4, SeraphicExecution5]);
const SeraphicExecution345 = new ActionGroup([SeraphicExecution3, SeraphicExecution4, SeraphicExecution5]);
const SeraphicExecution45 = new ActionGroup([SeraphicExecution4, SeraphicExecution5]);

const GB_ROTATION = new Rotation([
  Intro, HA23.commit(0, DODGE), BA3, Encroach, MA, BA3,
  AscentOfMalice, CORROSAURUS, Liberation,
  SeraphicExecution2345.commit(0, DODGE),
  SeraphicExecution345,
  Outro,
]);

const GB_ROTATION_ECHO = new Rotation([
  Intro, HA23.commit(0, DODGE), BA3, Encroach, MA, BA3,
  AscentOfMalice, CORROSAURUS, Liberation,
  SeraphicExecution2.hit(1, DODGE),SeraphicExecution3.insta(DODGE),
  SeraphicExecution45.commit(0, DODGE),
  SeraphicExecution3.hit(1, DODGE),
  SeraphicExecution45.commit(0, DODGE),
  SeraphicExecution3.insta(DODGE),
  SeraphicExecution45,
  Outro,
]);
export const GALBRENA = new Loadout({
  id: 12081,
  retired: [12082],
  resonator: GALBRENA_RESONATOR,
  weapons: GB_WEAPONS,
  echoes: new Echoes({
    sets: GB_ECHOES,
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Fusion3, Mainstat.ATK1),
    substats: substats(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Heavy, Substat.FlatAtk,
      Substat.Skill),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Heavy, Substat.FlatAtk,
      Substat.Skill, Substat.Basic),
  }),
  rotation: [GB_ROTATION, GB_ROTATION_ECHO],
  sequences: GB_SEQUENCES,
});
