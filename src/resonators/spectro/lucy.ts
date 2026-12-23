import { Stat, EnemyStat, Attribute, WeaponType, Type, Cast, Node, Scaling, Position, Body } from "../../engine/def/stats.js";
import { Buff, Debuff, Talent, Inherent, Sequence, matrix } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { onAction, runningAction, resetCooldown, isActive, applied, applyCurrent, applyTeam, isHeld, stacksOf, revokeCurrent, addForte1, forte1, addStat, frozenStacks, currentMember, currentFrame, enemyHas, not, both, whileHeld, toEnemy, toQTE, toTeam, onCast, fromTeam } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { SWAP, SKIP, ActionGroup, Action, Cooldown } from "../../engine/def/action.js";
import { START_LAST } from "../../engine/def/markers.js";
import { applyHack, tuneHackResponse, TUNE_HACK_SHIFTING, TUNE_HACK_INTERFERED, TUNE_SHIFTABLE } from "../../engine/def/tunebreak.js";
import { SPECTRAL_TRIGGER } from "../../weapons/pistol.js";
import { NEW_STD_PISTOL, STATIC_MIST } from "../../weapons/standard.js";
import { SOLAR_FLAME } from "../../weapons/battlepass.js";
import { CELESTIAL_LIGHT_2PC, LINGERING_TUNES_2PC, MOONLIT_CLOUDS_2PC } from "../../echoes/jinzhou.js";
import { ADAM_SMASHER_MAINSLOT, SHATTERED_DREAMS_1PC, NEONLIGHT_LEAP_2PC, REEL_2PC } from "../../echoes/lahairoi.js";
import { InstaSummonEcho } from "../../echoes/echo.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { alone, during, later, timedAs } from "../timed.js";
import FRAMES from "../../../import/1511.json" with { type: "json" };

const timed = timedAs({ forte2: null }), rootAccess = timedAs({ forte1: "forte2", forte2: null });

const ALGORITHM_COMPACTION = new Buff({
  name: "Lucy: Algorithm Compaction",
  duration: 60 * 8,
  stats: [[Stat.DmgBonus, 65, Attribute.Spectro]],
  lostAfter: () => runningAction(CrippleMovement),
});

const PULSE_READY = new Buff({ name: "Lucy: Pulse Interference Ready" });

const MULTI_THREADING_READY = new Buff({ name: "Lucy: Multi-threading Ready" });

const OLD_NET_READY = new Buff({ name: "Lucy: Old Net Deep Dive Ready", lostWith: ALGORITHM_COMPACTION });

function lucyAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Spectro, scaling: Scaling.Atk, ...def });
}

const BA1 = lucyAction("Locked Thread 1", timed([during(FRAMES["1511001 AM_Attack01_Start"], 0, 12),
  later(12, alone(FRAMES["1511001 AM_Attack01_End"]))],
  { cast: Cast.Basic, castPosition: Position.Grounded, lacks: ALGORITHM_COMPACTION }));
const MA = lucyAction("Locked Thread Plunge", timed(FRAMES["1511005 AM_AirAttack_End midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, lacks: ALGORITHM_COMPACTION, endPosition: Position.Grounded }));
const DC = lucyAction("Locked Thread", timed(FRAMES["1511003 AM_Attack03 极限闪避反击"], { cast: Cast.DodgeCounter }));
const HA1 = lucyAction("Locked Thread 1", timed(FRAMES["1511011 AM_H_Attack01"], { cast: Cast.Heavy }));
const EMA = lucyAction("Algorithm Compaction Plunge", rootAccess(FRAMES["1511316 AM_Sp_AirAttack_End midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, holds: ALGORITHM_COMPACTION, endPosition: Position.Grounded }));
const EDC = lucyAction("Algorithm Compaction", rootAccess(FRAMES["1511302 AM_Sp_Attack02 极限闪避反击"],
  { cast: Cast.DodgeCounter, holds: ALGORITHM_COMPACTION }));
const EHA = lucyAction("Single Threading", rootAccess(FRAMES["1511315 AM_Sp_H_Attack01"],
  { cast: Cast.Heavy, inputPriority: 1, holds: ALGORITHM_COMPACTION }));
const HACKS = { updateDebuffs: () => applyHack() };
const DualThreading = lucyAction("Dual Threading", rootAccess(FRAMES["1511305 AM_Sp_H_Attack01_Ult"],
  { cast: Cast.Heavy, inputPriority: 2, minForte2: 10000, holds: ALGORITHM_COMPACTION,
    atCast: { gives: [MULTI_THREADING_READY] } }));

const EBA1 = lucyAction("Thread Shredding 1", rootAccess(FRAMES["1511301 AM_Sp_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded, holds: ALGORITHM_COMPACTION, type: Type.Heavy }));
const MultiThreading = lucyAction("Multi-threading", timed(FRAMES["1511306 AM_Sp_H_Attack02_End_2"], { cast: Cast.Heavy,
  inputPriority: 3, after: [DualThreading], holds: MULTI_THREADING_READY,
  bullets: [1, 2, 3, 4].map((hit) => ({ hit, ...HACKS })), atCast: [{ takes: [MULTI_THREADING_READY] },
    { when: whileHeld(ALGORITHM_COMPACTION), gives: [OLD_NET_READY] }] }));
const MultiThreadingResolver = new Action("Multi-threading Resolver", {
  resolve: () => (!isHeld(SQL) ? MultiThreading : isHeld(LC_S2) ? MultiThreadingSQLS2 : MultiThreadingSQL),
});

const Skill1 = lucyAction("Payload", timed([FRAMES["1511100 AM_Skill01"], FRAMES["1511100 AM_Skill01_Ex"]],
  { cast: Cast.Skill, bullets: [{ hit: 1, ...HACKS }, { hit: 2, ...HACKS }, { hitFrame: 26, element: null, type: null,
  subtype: null, atHit: { gives: [PULSE_READY] } }] }));
const LIB_CD = new Cooldown({ frames: 60 * 25 });
// Lib's cooldown is waited out before Deadlock, not inside the Algorithm Compaction it starts
const ELIB_HOLD = new Buff({ name: "Lucy: Old Net Deep Dive (hold)", maxStacks: 60 * 25 });
const SKILL3_TO_ELIB = 429, SKILL3_TAIL = 8;
const sizeELibHold = (): void => {
  const { charges, next } = currentMember().cooldownAt(LIB_CD, currentFrame());
  const left = charges > 0 ? 0 : Math.ceil(next - currentFrame()) - SKILL3_TO_ELIB;
  revokeCurrent(ELIB_HOLD);
  if (left > 0) applyCurrent(ELIB_HOLD, left + SKILL3_TAIL);
};
const ELibWait = new Action("Old Net Deep Dive Hold", {
  waits: () => ({ frames: stacksOf(ELIB_HOLD), what: "Old Net Deep Dive" }) });
const ELibHold = new Action("Old Net Deep Dive Hold Resolver", { resolve: () => (isHeld(ELIB_HOLD) ? ELibWait
  : SKIP) });
const Skill3 = lucyAction("Pulse Interference", timed([FRAMES["1511101 AM_Skill02"], FRAMES["1511101 AM_Skill03_End"]],
  { cast: Cast.Skill, castForte1: 0, holds: PULSE_READY, updateBuffs: () => {
    revokeCurrent(PULSE_READY);
    sizeELibHold();
    applyCurrent(DIGITAL_HANDSHAKE, 1);
  } }));
const Deadlock = lucyAction("Deadlock", timed(FRAMES["1511200 AM_Skill05"], { cast: Cast.Skill, inputPriority: 1,
    minForte1: 10000, type: Type.Heavy, bullets: [{ hit: 1, ...HACKS }, { hit: 2, ...HACKS }],
      atCast: { when: not(whileHeld(ALGORITHM_COMPACTION)), gives: [ALGORITHM_COMPACTION, () => SQL] } }));

const OVERRIDE = {
  resetForte1: true,
  cooldown: LIB_CD,
  updateBuffs: () => {
    resetCooldown(Deadlock);
    revokeCurrent(OLD_NET_READY);
  },
  atHit: { gives: [toEnemy(() => CYBERWARE_MALFUNCTION), toEnemy(() => BREACH_PROTOCOL)],
    plays: [() => Ping, () => SynapseBurnout, () => CrippleMovement] },
};
const Lib = lucyAction("Netrunner: Override", timed([FRAMES["1511400 AM_Burst01"], FRAMES["1511400 AM_Burst01_Ex"]],
  { cast: Cast.Liberation, type: Type.Heavy, ...OVERRIDE, resetForte1: true }));
const ELib = lucyAction("Old Net Deep Dive: Override",
  timed([FRAMES["1511400 AM_Burst01"], FRAMES["1511400 AM_Burst01_Ex 54ed058a"]],
    { inputPriority: 1, holds: OLD_NET_READY, cast: Cast.Liberation, type: Type.Heavy, ...OVERRIDE,
    resetForte1: true }));
const Ping = lucyAction("Liberation - Spoofing Program: Ping", { endSkill: 0, node: Node.Liberation,
  type: Type.Heavy,
  bullets: [{ hitFrame: 0, mv: 7953 }]});
const SynapseBurnout = lucyAction("Liberation - Spoofing Program: Synapse Burnout",
  { endSkill: 0, node: Node.Liberation, type: Type.Heavy, bullets: [{ hitFrame: 0, mv: 7953 }]});
const CrippleMovement = lucyAction("Liberation - Spoofing Program: Cripple Movement", {
  node: Node.Liberation, type: Type.Hack, scaling: Scaling.Tune, bullets: [{ hitFrame: 0, mv: 91183 }],
});

const Intro = lucyAction("Outdated Hallucination", timed(FRAMES["1511800 AM_SkillQte"],
  { cast: Cast.Intro, atCast: { gives: [() => OUTDATED_HALLUCINATION] } }));
const BA2 = lucyAction("Locked Thread 2", timed(FRAMES["1511002 AM_Attack02"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA1, MA, Skill1,
  Skill3, Intro] }));
const BA3 = lucyAction("Locked Thread 3", timed(FRAMES["1511003 AM_Attack03"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA2, HA1] }));
const BA4 = lucyAction("Locked Thread 4", timed(FRAMES["1511004 AM_Attack04"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA3, DC] }));
const HA2 = lucyAction("Locked Thread 2", timed(FRAMES["1511012 AM_H_Attack02"], { cast: Cast.Heavy, inputPriority: 1,
  after: [HA1, BA3, DC,
  Skill1] }));
const Outro = lucyAction("Countermeasure Program", { cast: Cast.Outro, endSkill: 0,
  atCast: { gives: [toQTE(() => COUNTERMEASURE_HANDOFF), toTeam(() => COUNTERMEASURE_MARKER)] }
});

const DataCrash = lucyAction("Data Crash", {
  endSkill: 0,
  node: Node.Forte, cast: Cast.HackResponse, type: Type.Hack, scaling: Scaling.Tune, bullets: [
    { hitFrame: 0, mv: 109419 },
    { hitFrame: 0, mv: 6839 },
    { hitFrame: 0, mv: 6839 },
    { hitFrame: 0, mv: 6839 },
    { hitFrame: 0, mv: 6839 },
  ],
});

const SQL = new Buff({
  name: "Lucy: SQL",
  lostAfter: () => runningAction(MultiThreadingSQL) || runningAction(MultiThreadingSQLS2),
});

const OUTDATED_HALLUCINATION: Buff = new Buff({
  name: "Lucy: Outdated Hallucination",
  atCast: { when: onAction(Skill3), takes: [() => OUTDATED_HALLUCINATION], gains: { forte1: 2000 } },
});

const DIGITAL_HANDSHAKE: Buff = new Buff({
  name: "Lucy: Digital Handshake",
  tick: {
    every: () => (isActive() && !isHeld(ALGORITHM_COMPACTION) ? 60 : 0),
    fire: () => {
      if (addForte1(60) >= 10000) revokeCurrent(DIGITAL_HANDSHAKE);
    },
  },
  lostOn: onCast(Cast.Liberation),
  afterHit: () => { if (forte1() >= 10000) revokeCurrent(DIGITAL_HANDSHAKE); },
});

const CYBERWARE_MALFUNCTION = new Debuff({
  name: "Spoofing Program: Cyberware Malfunction",
  duration: 60 * 30,
  stats: [[Stat.DamageReduce, -5]],
});

const BREACH_PROTOCOL = new Debuff({
  name: "Spoofing Program: Breach Protocol",
  duration: 60 * 30,
  stats: [[EnemyStat.DefReduce, 5]],
});

const COUNTERMEASURE_HANDOFF = new Buff({
  name: "Lucy: Outro",
  duration: 60 * 14,
  lostOnSwap: true,
  stats: [[Stat.Amp, 25, Type.Basic]],
});

const COUNTERMEASURE_MARKER: Buff = new Buff({
  name: "Lucy: Countermeasure Program (team)",
  duration: 60 * 25,
  atHit: { when: () => applied(TUNE_HACK_SHIFTING) > 0 && !isHeld(LUCY_RESONATOR),
    takes: [fromTeam(() => COUNTERMEASURE_MARKER)], gives: [() => COUNTERMEASURE_AMP] },
});
const COUNTERMEASURE_AMP = new Buff({
  name: "Lucy: Countermeasure Program",
  lostOnSwap: true,
  stats: [[Stat.Amp, 20]],
});

const LC_S1_ATK = new Buff({
  name: "Lucy S1: The Moon, a Ticket, and a Dream",
  duration: 60 * 14,
  stats: [[Stat.BonusAtk, 20]],
});

const LC_S1 = new Sequence({
  name: "Lucy S1: The Moon, a Ticket, and a Dream",
  grants: [{ on: onAction(Intro), buff: LC_S1_ATK }],
});

const S2Instance = lucyAction("Skill - Pulse Interference (S2 Additional)", {
  node: Node.Skill, type: Type.Heavy, bullets: [{ hitFrame: 0, mv: 45000 }],
  atEnd: { gives: [toEnemy(CYBERWARE_MALFUNCTION), toEnemy(BREACH_PROTOCOL)] },
});

const LC_S2 = new Sequence({
  name: "Lucy S2: The Blackwall, the Past, the Escape",
  atCast: { when: onAction(Skill3), plays: [S2Instance] },
});
const MultiThreadingSQL = MultiThreading.variant("Multi-threading (SQL)",
  { castStamina: -2000, inputPriority: 4, after: [DualThreading], holds: [MULTI_THREADING_READY, SQL], lacks: LC_S2,
    bullets: [
    { hitFrame: 38, mv: 22068, energy: 250, offtune: 16920, ...HACKS },
    { hitFrame: 43, mv: 22068, energy: 250, offtune: 16920, ...HACKS },
    { hitFrame: 49, mv: 22068, energy: 250, offtune: 16920, ...HACKS },
    { hitFrame: 55, mv: 22068, energy: 250, offtune: 16920, ...HACKS },
  ]});
const MultiThreadingSQLS2 = MultiThreading.variant("Multi-threading (SQL S2)",
  { castStamina: -2000, inputPriority: 4, after: [DualThreading], holds: [MULTI_THREADING_READY, SQL, LC_S2], bullets: [
    { hitFrame: 38, mv: 39365, energy: 250, offtune: 16920, ...HACKS },
    { hitFrame: 43, mv: 39365, energy: 250, offtune: 16920, ...HACKS },
    { hitFrame: 49, mv: 39365, energy: 250, offtune: 16920, ...HACKS },
    { hitFrame: 55, mv: 39365, energy: 250, offtune: 16920, ...HACKS },
  ]});
const EBA2 = lucyAction("Thread Shredding 2", rootAccess(FRAMES["1511302 AM_Sp_Attack02"],
  { cast: Cast.Basic, inputPriority: 10, after: [EBA1, EHA, MultiThreading, MultiThreadingSQL, MultiThreadingSQLS2,
    Deadlock, EMA, Intro, DualThreading], holds: ALGORITHM_COMPACTION, type: Type.Heavy }));
const EBA3 = lucyAction("Thread Shredding 3", rootAccess(FRAMES["1511303 AM_Sp_Attack03"],
  { cast: Cast.Basic, inputPriority: 1, after: [EBA2, EDC], holds: ALGORITHM_COMPACTION, type: Type.Heavy }));
const EBA4 = lucyAction("Thread Shredding 4", rootAccess(FRAMES["1511304 AM_Sp_Attack04"],
  { cast: Cast.Basic, inputPriority: 1, after: [EBA3], holds: ALGORITHM_COMPACTION, type: Type.Heavy }));

const LC_S3 = new Sequence({
  name: "Lucy S3: Cyberpunk",
  pays: [{ when: onAction(Lib, ELib), stats: [[Stat.MulMv, 50], [Stat.CritDmg, 100]] },
    { when: onAction(CrippleMovement, DataCrash), stats: [[Stat.MulMv, 65]] }],
});

const LC_S4_TEAM = new Buff({
  name: "Lucy S4: No Living Legends in Night City",
  duration: 60 * 20,
  stats: [[Stat.DmgBonus, 20]],
});

const LC_S4 = new Sequence({
  name: "Lucy S4: No Living Legends in Night City",
  hitGlobal: () => { if (applied(TUNE_HACK_SHIFTING)) applyTeam(LC_S4_TEAM, 1); },
});

const LC_S5 = new Sequence({ name: "Lucy S5: A Broken Path to Hell" });

const LC_S6 = new Sequence({
  name: "Lucy S6: I Really Want to Stay At Your House",
  stats: [[Stat.DamageReduce, -40, Type.Heavy], [Stat.DamageReduce, -60, Type.Hack]],
    when: not(both(not(enemyHas(TUNE_HACK_SHIFTING)), not(enemyHas(TUNE_HACK_INTERFERED)))),
});

const LC_INHERENT_1 = new Inherent({ name: "Inherent: Ghost Cyberware" });

const LC_INHERENT_2 = new Inherent({ name: "Inherent: Function Cracking" });

const LUCY_TALENTS = new Talent({
  name: "Lucy: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.CritRate, 8]],
});

const LUCY_MATRIX = matrix("Lucy", 0, {
  atCast: { when: onAction(Lib), gives: [toTeam(() => NETWORK_BACKDOOR)] },
});

export const LUCY_RESONATOR = new Resonator({
  id: 1511,
  body: Body.FemaleM,
  release: 3.4,
  name: "Lucy",
  atStart: { gives: [toEnemy(TUNE_SHIFTABLE)] },
  matrix: LUCY_MATRIX,
  talent: LUCY_TALENTS,
  inherent1: LC_INHERENT_1,
  inherent2: LC_INHERENT_2,
  element: Attribute.Spectro,
  weapon: WeaponType.Pistols,
  color: "#efe8de",
  actions: [BA1, BA1.swapIn(), BA2, BA3, BA4, MA, MA.swapIn(), DC, HA1, HA2, EBA1, EBA1.swapIn(), EBA2, EBA3, EBA4, EMA,
    EMA.swapIn(), EDC, EHA, DualThreading, MultiThreading, Skill1, Skill3, Deadlock, Lib, ELib, Intro, Outro,
    MultiThreadingSQL, MultiThreadingSQLS2],
  maxEnergy: 12500,
  forteScale: [0.01, 0.01, 1],
  maxForte1: 10000,
  maxForte2: 10000,

  hitGlobal: () => tuneHackResponse(DataCrash),

  stats: [
    [Stat.BaseHp, 11025], [Stat.BaseAtk, 425], [Stat.BaseDef, 1148.8868],
    [Stat.TBB, 10],
  ],
});

const ADAM_SMASHER_LUCY = new InstaSummonEcho("Adam Smasher", {
  mainslot: ADAM_SMASHER_MAINSLOT, cooldown: 60 * 20, inputPriority: 1, holds: LUCY_RESONATOR,
  element: Attribute.Spectro, scaling: Scaling.Atk, type: Type.Echo, bullets: [{ hitFrame: 0, mv: 27360, energy: 380 }],
});

const BA234 = new ActionGroup([BA2, BA3, BA4]);
const EBA234 = new ActionGroup([EBA2, EBA3, EBA4]);

const LC_ROTATION = new Rotation([
  START_LAST, BA1.insta(), Lib, ADAM_SMASHER_LUCY, HA1.insta(), SWAP,

  Intro.inLastSlot(), BA234, Skill1, Skill3,
  ELibHold, Deadlock, EBA234,
  DualThreading, MultiThreadingResolver, ADAM_SMASHER_LUCY,
  ELib, HA1, HA2.hit(1), Outro,
]);

const LC_ECHOES = [
  new EchoLoadout(ADAM_SMASHER_MAINSLOT, SHATTERED_DREAMS_1PC, CELESTIAL_LIGHT_2PC, NEONLIGHT_LEAP_2PC),
  new EchoLoadout(ADAM_SMASHER_MAINSLOT, SHATTERED_DREAMS_1PC, CELESTIAL_LIGHT_2PC, LINGERING_TUNES_2PC),
  new EchoLoadout(ADAM_SMASHER_MAINSLOT, SHATTERED_DREAMS_1PC, LINGERING_TUNES_2PC, REEL_2PC),
  new EchoLoadout(ADAM_SMASHER_MAINSLOT, SHATTERED_DREAMS_1PC, CELESTIAL_LIGHT_2PC, MOONLIT_CLOUDS_2PC),
  new EchoLoadout(ADAM_SMASHER_MAINSLOT, SHATTERED_DREAMS_1PC, LINGERING_TUNES_2PC, MOONLIT_CLOUDS_2PC),
];

const NETWORK_BACKDOOR = new Buff({
  name: "Lucy: Network Backdoor", maxStacks: 2, duration: 60 * 120,
  applyStats: () => {
    const bonus = 10 * frozenStacks() + (frozenStacks() >= 2 ? 5 : 0);
    addStat(Stat.Amp, bonus);
    addStat(Stat.MulMv, bonus, Type.Hack);
  },
});

export const LUCY = new Loadout({
  id: 15111,
  resonator: LUCY_RESONATOR,
  weapons: [SPECTRAL_TRIGGER, NEW_STD_PISTOL, STATIC_MIST, SOLAR_FLAME],
  echoes: new Echoes({
    sets: LC_ECHOES,
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Spectro3, Mainstat.ATK1),
    substats: substats(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Heavy, Substat.FlatAtk,
      Substat.Skill),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Heavy, Substat.FlatAtk,
      Substat.Skill, Substat.Basic),
  }),
  sequences: [LC_S1, LC_S2, LC_S3, LC_S4, LC_S5, LC_S6],
    rotation: LC_ROTATION,
});
