import { Stat, EnemyStat, Attribute, WeaponType, Type, Cast, Node, Scaling, Position, Body } from "../../engine/def/stats.js";
import { Buff, Debuff, Talent, Inherent, Sequence, matrix } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { onAction, runningAction, resetCooldown, casting, isActive, applied, queue, queueQTE, applyEnemy, applyCurrent, applyTeam, isHeld, revokeCurrent, revokeTeam, stacksOfEnemy, addGain, addForte1, forte1, addStat, addEnemyStat, frozenStacks } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { SWAP, ActionGroup, Action, Cooldown } from "../../engine/def/action.js";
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
import { timedAs } from "../timed.js";
import FRAMES from "../../../import/1511.json" with { type: "json" };

const timed = timedAs({ forte2: null }), rootAccess = timedAs({ forte1: "forte2", forte2: null });

const ALGORITHM_COMPACTION = new Buff({
  name: "Lucy: Algorithm Compaction",
  duration: 60 * 8,
  stats: [[Stat.DmgBonus, 65, Attribute.Spectro]],
  afterAction: () => {
    if (runningAction(CrippleMovement)) revokeCurrent(ALGORITHM_COMPACTION);
  },
});

const PULSE_READY = new Buff({ name: "Lucy: Pulse Interference Ready" });

const MULTI_THREADING_READY = new Buff({ name: "Lucy: Multi-threading Ready" });

const OLD_NET_READY = new Buff({ name: "Lucy: Old Net Deep Dive Ready", lostWith: ALGORITHM_COMPACTION });

function lucyAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Spectro, scaling: Scaling.Atk, ...def });
}

const BA1 = lucyAction("Locked Thread 1", { cast: Cast.Basic, castPosition: Position.Grounded,
  lacks: ALGORITHM_COMPACTION, totalFrames: 31, bullets: [
    { hitFrame: 14, mv: 2430, energy: 38, concerto: 124, offtune: 1504, forte1: 320 },
    { hitFrame: 19, mv: 9719, energy: 152, concerto: 493, offtune: 6016, forte1: 1280 },
  ]});
const MA = lucyAction("Locked Thread Plunge", timed(FRAMES["1511005 AM_AirAttack_End midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, lacks: ALGORITHM_COMPACTION, endPosition: Position.Grounded }));
const DC = lucyAction("Locked Thread", timed(FRAMES["1511003 AM_Attack03 极限闪避反击"], { cast: Cast.DodgeCounter }));
const HA1 = lucyAction("Locked Thread 1", timed(FRAMES["1511011 AM_H_Attack01"], { cast: Cast.Heavy }));
const EMA = lucyAction("Algorithm Compaction Plunge", rootAccess(FRAMES["1511316 AM_Sp_AirAttack_End midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, holds: ALGORITHM_COMPACTION, endPosition: Position.Grounded }));
const EDC = lucyAction("Algorithm Compaction", rootAccess(FRAMES["1511302 AM_Sp_Attack02 极限闪避反击"],
  { cast: Cast.DodgeCounter, holds: ALGORITHM_COMPACTION, castPriority: 8 }));
const EHA = lucyAction("Single Threading", rootAccess(FRAMES["1511315 AM_Sp_H_Attack01"],
  { cast: Cast.Heavy, inputPriority: 1, holds: ALGORITHM_COMPACTION }));
const HACKS = { updateDebuffs: () => applyHack() };
const DualThreading = lucyAction("Dual Threading", rootAccess(FRAMES["1511305 AM_Sp_H_Attack01_Ult"],
  { cast: Cast.Heavy, inputPriority: 2, minForte2: 10000, holds: ALGORITHM_COMPACTION,
    updateBuffs: () => applyCurrent(MULTI_THREADING_READY, 1) }));

const EBA1 = lucyAction("Thread Shredding 1", rootAccess(FRAMES["1511301 AM_Sp_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded, holds: ALGORITHM_COMPACTION, type: Type.Heavy }));
const MultiThreading = lucyAction("Multi-threading", { cast: Cast.Heavy, castStamina: -2000, inputPriority: 3,
  after: [DualThreading], holds: MULTI_THREADING_READY, totalFrames: 61, castPriority: 3, bullets: [
    { hitFrame: 38, mv: 5965, energy: 75, offtune: 2520, ...HACKS },
    { hitFrame: 43, mv: 5965, energy: 75, offtune: 2520, ...HACKS },
    { hitFrame: 49, mv: 5965, energy: 75, offtune: 2520, ...HACKS },
    { hitFrame: 55, mv: 5965, energy: 75, offtune: 2520, ...HACKS },
  ], castConcerto: 800, updateBuffs: () => {
    revokeCurrent(MULTI_THREADING_READY);
    if (isHeld(ALGORITHM_COMPACTION)) applyCurrent(OLD_NET_READY, 1);
  }
});
const MultiThreadingResolver = new Action("Multi-threading Resolver", {
  resolve: () => (!isHeld(SQL) ? MultiThreading : isHeld(LC_S2) ? MultiThreadingSQLS2 : MultiThreadingSQL),
});

const Skill1 = lucyAction("Payload", { cast: Cast.Skill, totalFrames: 55, animPriority: { 26: 6, 34: 2, 53: 2 },
  castPriority: 4, cooldown: 60 * 15, bullets: [
    { hitFrame: 16, mv: 2005, energy: 100, concerto: 160, offtune: 1008, forte1: 240, ...HACKS },
    { hitFrame: 20, mv: 1003, energy: 50, concerto: 80, offtune: 504, forte1: 120, ...HACKS },
    { hitFrame: 26, element: null, type: null, subtype: null, updateDebuffs: () => applyCurrent(PULSE_READY, 1) },
    { hitFrame: 30, mv: 4009, energy: 200, concerto: 320, offtune: 2016, forte1: 480 },
    { hitFrame: 42, mv: 1003, energy: 50, concerto: 80, offtune: 504, forte1: 120 },
    { hitFrame: 46, mv: 2005, energy: 100, concerto: 160, offtune: 1008, forte1: 240 },
  ]
});
const Skill3 = lucyAction("Pulse Interference", { cast: Cast.Skill, totalFrames: 156, animPriority: { 0: 5, 156: 2 },
  castPriority: 6, bullets: [
    { hitFrame: 2, mv: 3086, energy: 50, offtune: 1552, forte1: 120 },
    { hitFrame: 12, mv: 3086, energy: 50, offtune: 1552, forte1: 120 },
    { hitFrame: 114, mv: 6172, energy: 100, offtune: 3104, forte1: 240 },
    { hitFrame: 121, commitFrame: 114, mv: 6172, energy: 100, offtune: 3104, forte1: 240 },
    { hitFrame: 128, commitFrame: 114, mv: 6172, energy: 100, offtune: 3104, forte1: 240 },
    { hitFrame: 128, mv: 6172, energy: 100, offtune: 3104, forte1: 240 },
  ], castConcerto: 800, holds: PULSE_READY, updateBuffs: () => {
    revokeCurrent(PULSE_READY);
    applyCurrent(DIGITAL_HANDSHAKE, 1);
  }
});
const Deadlock = lucyAction("Deadlock", timed(FRAMES["1511200 AM_Skill05"], { cast: Cast.Skill, inputPriority: 1,
    minForte1: 10000, type: Type.Heavy, bullets: [{ hit: 1, ...HACKS }, { hit: 2, ...HACKS }], updateBuffs: () => {
    if (!isHeld(ALGORITHM_COMPACTION)) { applyCurrent(ALGORITHM_COMPACTION, 1); applyCurrent(SQL, 1); }
  } }));

const LIB_CD = new Cooldown({ frames: 60 * 25 });
const OVERRIDE = {
  resetForte1: true,
  cooldown: LIB_CD,
  updateBuffs: () => {
    resetCooldown(Deadlock);
    revokeCurrent(OLD_NET_READY);
  },
  updateDebuffs: () => {
    applyEnemy(CYBERWARE_MALFUNCTION, 1);
    applyEnemy(BREACH_PROTOCOL, 1);
    queue(Ping);
    queue(SynapseBurnout);
    queue(CrippleMovement);
  },
};
const Lib = lucyAction("Netrunner: Override", timed([FRAMES["1511400 AM_Burst01"], FRAMES["1511400 AM_Burst01_Ex"]],
  { cast: Cast.Liberation, type: Type.Heavy, ...OVERRIDE, resetForte1: true }));
const ELib = lucyAction("Old Net Deep Dive: Override",
  timed([FRAMES["1511400 AM_Burst01"], FRAMES["1511400 AM_Burst01_Ex 54ed058a"]],
    { inputPriority: 1, holds: OLD_NET_READY, cast: Cast.Liberation, type: Type.Heavy, ...OVERRIDE,
    resetForte1: true }));
const Ping = lucyAction("Liberation - Spoofing Program: Ping", { totalFrames: 0, node: Node.Liberation,
  type: Type.Heavy,
  bullets: [{ hitFrame: 0, mv: 7953 }]});
const SynapseBurnout = lucyAction("Liberation - Spoofing Program: Synapse Burnout",
  { totalFrames: 0, node: Node.Liberation, type: Type.Heavy, bullets: [{ hitFrame: 0, mv: 7953 }]});
const CrippleMovement = lucyAction("Liberation - Spoofing Program: Cripple Movement", {
  node: Node.Liberation, type: Type.Hack, scaling: Scaling.Tune, bullets: [{ hitFrame: 0, mv: 91183 }],
});

const Intro = lucyAction("Outdated Hallucination", timed(FRAMES["1511800 AM_SkillQte"],
  { cast: Cast.Intro, updateBuffs: () => applyCurrent(OUTDATED_HALLUCINATION, 1) }));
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
const Outro = lucyAction("Countermeasure Program", { cast: Cast.Outro, totalFrames: 0,
  updateBuffs: () => { queueQTE(COUNTERMEASURE_HANDOFF); applyTeam(COUNTERMEASURE_MARKER, 1); }
});

const DataCrash = lucyAction("Data Crash", {
  totalFrames: 0,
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
  afterAction: () => {
    if (runningAction(MultiThreadingSQL) || runningAction(MultiThreadingSQLS2)) revokeCurrent(SQL);
  },
});

const OUTDATED_HALLUCINATION = new Buff({
  name: "Lucy: Outdated Hallucination",
  updateBuffs: () => {
    if (!runningAction(Skill3)) return;
    addGain({ forte1: 2000 });
    revokeCurrent(OUTDATED_HALLUCINATION);
  },
});

const DIGITAL_HANDSHAKE: Buff = new Buff({
  name: "Lucy: Digital Handshake",
  tick: {
    every: () => (isActive() && !isHeld(ALGORITHM_COMPACTION) ? 60 : 0),
    fire: () => {
      if (addForte1(60) >= 10000) revokeCurrent(DIGITAL_HANDSHAKE);
    },
  },
  updateBuffs: () => { if (casting(Cast.Liberation)) revokeCurrent(DIGITAL_HANDSHAKE); },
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
  applyStats: () => addEnemyStat(EnemyStat.DefReduce, 5),
});

const COUNTERMEASURE_HANDOFF = new Buff({
  name: "Lucy: Outro",
  duration: 60 * 14,
  lostOnSwap: true,
  stats: [[Stat.Amp, 25, Type.Basic]],
});

const COUNTERMEASURE_MARKER = new Buff({
  name: "Lucy: Countermeasure Program (team)",
  duration: 60 * 25,
  updateDebuffs: () => {
    if (applied(TUNE_HACK_SHIFTING) && !isHeld(LUCY_RESONATOR)) {
      applyCurrent(COUNTERMEASURE_AMP, 1); 
      revokeTeam(COUNTERMEASURE_MARKER);
    }
  },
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
  afterAction: () => {
    applyEnemy(CYBERWARE_MALFUNCTION, 1);
    applyEnemy(BREACH_PROTOCOL, 1);
  },
});

const LC_S2 = new Sequence({
  name: "Lucy S2: The Blackwall, the Past, the Escape",
  updateBuffs: () => { if (runningAction(Skill3)) queue(S2Instance); },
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
  applyStats: () => {
    if (runningAction(Lib) || runningAction(ELib)) { addStat(Stat.MulMv, 50); addStat(Stat.CritDmg, 100); }
    if (runningAction(CrippleMovement) || runningAction(DataCrash)) addStat(Stat.MulMv, 65);
  },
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
  applyStats: () => {
    if (!stacksOfEnemy(TUNE_HACK_SHIFTING) && !stacksOfEnemy(TUNE_HACK_INTERFERED)) return;
    addStat(Stat.DamageReduce, -40, Type.Heavy);
    addStat(Stat.DamageReduce, -60, Type.Hack);
  },
});

const LC_INHERENT_1 = new Inherent({ name: "Inherent: Ghost Cyberware" });

const LC_INHERENT_2 = new Inherent({ name: "Inherent: Function Cracking" });

const LUCY_TALENTS = new Talent({
  name: "Lucy: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.CritRate, 8]],
});

const LUCY_MATRIX = matrix("Lucy", 0, {
  updateBuffs: () => { if (runningAction(Lib)) applyTeam(NETWORK_BACKDOOR, 1); },
});

export const LUCY_RESONATOR = new Resonator({
  id: 1511,
  body: Body.FemaleM,
  release: 3.4,
  name: "Lucy",
  combatStart: () => applyEnemy(TUNE_SHIFTABLE, 1),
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
  Deadlock, EBA234,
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
