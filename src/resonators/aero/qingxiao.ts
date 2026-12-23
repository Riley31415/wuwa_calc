import { Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Debuff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { applied, currentCast, currentHit, onAction, runningAction, isType, currentTeam, appliedByMember, runningAnyOf, queue, applyCurrent, applyTeam, applyEnemy, maxStackIncrease, revokeCurrent, revokeTeam, stacksOfEnemy, stacksOf, isHeld, addBuff, forte1, addGain, addStat, frozenStacks, getStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { SWAP, ActionGroup, Action, JUMP } from "../../engine/def/action.js";
import { START, START_LAST } from "../../engine/def/markers.js";
import { applyStrain, TUNE_BREAK, TUNE_STRAIN_SHIFTING, TUNE_STRAIN_INTERFERED, TUNE_SHIFTABLE, strainPayout, tuneBreak } from "../../engine/def/tunebreak.js";
import { GLINT_OF_CLOUDS, RED_SPRING } from "../../weapons/sword.js";
import { EMERALD_OF_GENESIS, NEW_STD_SWORD } from "../../weapons/standard.js";
import { LUMINGLOSS, FEATHER_EDGE } from "../../weapons/battlepass.js";
import { CALAMITY_EFFIGY_MAINSLOT, HEART_OF_EVILS_PURGE_5PC, CALAMITY_EFFIGY } from "../../echoes/mengzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { NM_KELPIE_MAINSLOT, WINDWARD_5PC } from "../../echoes/rinascita.js";
import { CARTETHYIA_RESONATOR } from "./cartethyia.js";
import { CIACCONA_RESONATOR } from "./ciaccona.js";
import { ROVER_AERO_RESONATOR } from "./rover_aero.js";
import { timed } from "../timed.js";
import FRAMES from "../../../import/1413.json" with { type: "json" };

function qxAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Aero, scaling: Scaling.Atk, ...def });
}

const EPHEMERAL = new Buff({ name: "Qingxiao: Ephemeral Transcendence" });

const ASCENDANT_WINDOW = new Buff({
  name: "Qingxiao: Severing Note: Ascendant Ready",
  updateBuffs: () => {
    if (!(runningAction(BA2) || runningAction(BA3) || runningAction(DC))) revokeCurrent(ASCENDANT_WINDOW);
  },
});

const BA1 = qxAction("Stringblade 1", timed(FRAMES["1413010 AM_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded, lacks: EPHEMERAL }));
const BA2 = qxAction("Stringblade 2", timed(FRAMES["1413020 AM_Attack02"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA1], updateBuffs: () => applyCurrent(ASCENDANT_WINDOW, 1) }));
const MA1 = qxAction("Stringblade 1", timed(FRAMES["14130111 AM_AirAttack01"],
  { cast: Cast.Basic, castPosition: Position.Midair }));
const MA2 = qxAction("Stringblade 2", timed(FRAMES["14130112 AM_AttackEX01"], { cast: Cast.Basic, inputPriority: 1,
  after: [MA1], castPosition: Position.Midair }));
const MA3 = qxAction("Stringblade 3", timed([FRAMES["14130113 AM_AirAttack02_2"],
  FRAMES["14130113 AM_AirAttack02_End midair"]], { cast: Cast.Basic, inputPriority: 1, after: [MA2],
  castPosition: Position.Midair, endPosition: Position.Grounded }));
const MA3Skill = MA3.variant("Stringblade 3 (Skill)", timed([FRAMES["14130114 AM_AirAttack02_2"],
  FRAMES["14130114 AM_AirAttack02_End midair"]], { input: Input.Skill, inputPriority: 0,
  castPosition: Position.Midair }));
const Plunge = qxAction("Plunging Attack", timed(FRAMES["14130110 AM_AirAttack_End midair"],
  { cast: Cast.Basic, input: Input.Jump, castPosition: Position.Midair, endPosition: Position.Grounded }));
const BA3 = qxAction("Stringblade 3", timed(FRAMES["1413030 AM_Attack03"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA2, MA3, MA3Skill,
  Plunge,
  TUNE_BREAK], updateBuffs: () => applyCurrent(ASCENDANT_WINDOW, 1) }));
const DC = qxAction("Stringblade", timed(FRAMES["1413030 AM_Attack03 极限闪避反击"], { cast: Cast.DodgeCounter,
  updateBuffs: () => applyCurrent(ASCENDANT_WINDOW, 1) }));

const HA = qxAction("Stringblade", timed(FRAMES["1413070 AM_Skill01"], { cast: Cast.Heavy, endPosition: Position.Midair,
  minForte1: 10000, minForte2: 10000, castForte1: -10000, castForte2: -10000, updateBuffs: () => applyCurrent(EPHEMERAL,
  1), bullets: [{ hit: 10, updateDebuffs: () => stringbladeMindlock(), hitGlobal: () => stringbladeBanks() }] }));

const Skill = qxAction("Severing Note: Judgement", timed(FRAMES["1413060 AM_AttackSpecial02"],
  { cast: Cast.Skill, castPosition: Position.Grounded, cooldown: 60 * 20, castForte1: 0,
  bullets: [{ hitFrame: 80, element: null, type: null, subtype: null, forte1: 4500 }] }));
const BA4 = qxAction("Stringblade 4", timed(FRAMES["1413040 AM_Attack04"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA3, DC, Skill] }));
const Ascendant = qxAction("Severing Note: Ascendant", timed(FRAMES["1413050 AM_AttackSpecial01"],
  { cast: Cast.Skill, inputPriority: 1, after: [BA2, BA3, DC], castPosition: Position.Grounded, holds: ASCENDANT_WINDOW,
  endPosition: Position.Midair }));

const FBA1 = qxAction("Ephemeral Transcendence 1", timed(FRAMES["1413080 AM_AttackEX01"],
    { cast: Cast.Basic, inputPriority: 2, holds: EPHEMERAL, endPosition: Position.Midair, node: Node.Forte,
    bullets: [ { hitFrame: 12, mv: 4489, energy: 81, concerto: 162, offtune: 2580, forte1: 1022 },
    { hitFrame: 16, mv: 2245, energy: 41, concerto: 81, offtune: 1290, forte1: 511 }, { hitFrame: 19, mv: 2245,
    energy: 41, concerto: 81, offtune: 1290, forte1: 511 }, ], applyStats: () => {
  if (forte1() < 10000) addStat(Stat.MulMv, 100);
} }));
const FBA2 = qxAction("Ephemeral Transcendence 2", timed(FRAMES["1413081 AM_AttackEX02"],
    { cast: Cast.Basic, inputPriority: 3, after: [FBA1], holds: EPHEMERAL, endPosition: Position.Midair,
    node: Node.Forte, bullets: [ { hitFrame: 14, mv: 2311, energy: 42, concerto: 83, offtune: 1328, forte1: 527 },
    { hitFrame: 17, mv: 2311, energy: 42, concerto: 83, offtune: 1328, forte1: 527 }, { hitFrame: 20, mv: 2311,
    energy: 42, concerto: 83, offtune: 1328, forte1: 527 }, { hitFrame: 26, mv: 2311, energy: 42, concerto: 83,
    offtune: 1328, forte1: 527 }, { hitFrame: 29, mv: 2311, energy: 42, concerto: 83, offtune: 1328, forte1: 527 }, ],
    applyStats: () => {
  if (forte1() < 10000) addStat(Stat.MulMv, 100);
} }));
const FBA3 = qxAction("Ephemeral Transcendence 3", timed(FRAMES["1413082 AM_AttackEX03"],
    { cast: Cast.Basic, inputPriority: 3, after: [FBA2], holds: EPHEMERAL, endPosition: Position.Midair,
    node: Node.Forte, bullets: [ { hitFrame: 10, mv: 2088, energy: 38, concerto: 75, offtune: 1200, forte1: 476 },
    { hitFrame: 20, mv: 3132, energy: 57, concerto: 113, offtune: 1800, forte1: 714 }, { hitFrame: 30, mv: 2088,
    energy: 38, concerto: 75, offtune: 1200, forte1: 476 }, { hitFrame: 40, mv: 3132, energy: 57, concerto: 113,
    offtune: 1800, forte1: 714 }, { hitFrame: 50, mv: 2088, energy: 38, concerto: 75, offtune: 1200, forte1: 476 }, ],
    applyStats: () => {
  if (forte1() < 10000) addStat(Stat.MulMv, 100);
} }));
const FBA4 = qxAction("Ephemeral Transcendence 4", timed(FRAMES["1413083 AM_AttackEX04"],
    { cast: Cast.Basic, inputPriority: 3, after: [FBA3], holds: EPHEMERAL, endPosition: Position.Midair,
    node: Node.Forte, bullets: [ { hitFrame: 10, mv: 1810, energy: 33, concerto: 65, offtune: 1040, forte1: 412 },
    { hitFrame: 23, mv: 1810, energy: 33, concerto: 65, offtune: 1040, forte1: 412 }, { hitFrame: 32, mv: 1810,
    energy: 33, concerto: 65, offtune: 1040, forte1: 412 }, { hitFrame: 43, mv: 1810, energy: 33, concerto: 65,
    offtune: 1040, forte1: 412 }, { hitFrame: 61, mv: 10856, energy: 195, concerto: 390, offtune: 6240, forte1: 2472 },
    ], applyStats: () => {
  if (forte1() < 10000) addStat(Stat.MulMv, 100);
} }));
const FDC = qxAction("Ephemeral Transcendence", timed(FRAMES["1413083 AM_AttackEX04"], { cast: Cast.DodgeCounter,
    inputPriority: 11, holds: EPHEMERAL, endPosition: Position.Midair, node: Node.Forte,
    bullets: [ { hitFrame: 10, mv: 2645, energy: 48, concerto: 95, offtune: 1520, forte1: 603 },
    { hitFrame: 23, mv: 2645, energy: 48, concerto: 95, offtune: 1520, forte1: 603 }, { hitFrame: 32, mv: 2645,
    energy: 48, concerto: 95, offtune: 1520, forte1: 603 }, { hitFrame: 43, mv: 2645, energy: 48, concerto: 95,
    offtune: 1520, forte1: 603 }, { hitFrame: 61, mv: 15866, energy: 285, concerto: 570, offtune: 9120, forte1: 3614 },
    ], applyStats: () => {
  if (forte1() < 10000) addStat(Stat.MulMv, 100);
} }));
const FHA = qxAction("Heaven's Reckoning", timed(FRAMES["14130100 AM_Skill02"],
    { cast: Cast.Heavy, endPosition: Position.Midair, minForte1: 10000, holds: EPHEMERAL, node: Node.Forte,
    castForte1: -10000, updateBuffs: () => {
    revokeCurrent(HEAVENS_CLARITY);
    revokeCurrent(EPHEMERAL);
  }, resetForte2: true }));

const Liberation = qxAction("Billows Beneath Heaven", timed(FRAMES["14130140 AM_Burst01"], { cast: Cast.Liberation,
  endPosition: Position.Grounded, cooldown: 60 * 25, updateBuffs: () => applyCurrent(HEAVENS_CLARITY, 1) }));

const Intro = qxAction("Tonality Shift", timed(FRAMES["14130150 AM_QTE"],
  { cast: Cast.Intro, endPosition: Position.Midair, updateBuffs: () => applyCurrent(RESONANT_CHIME, 1) }));
const JuquePerdition = qxAction("Basic - Juque Perdition (S1)", {
  node: Node.Normal, type: Type.Basic, bullets: [{ hitFrame: 0, mv: 40000 }],
  applyStats: () => addStat(Stat.DamageReduce, -4 * stacksOf(EXORCISING_SEAL)),
  afterAction: () => revokeCurrent(EXORCISING_SEAL),
});

const Outro = qxAction("Lingering Song", { cast: Cast.Outro, totalFrames: 0, type: Type.Outro,
  bullets: [{ hitFrame: 0, mv: 80000 }]});

const MINDLOCK = new Debuff({ name: "Qingxiao: Mindlock",
  maxStacks: 15,
  applyStats: () => {
    if (!mindlockPays()) return;
    const n = stacksOfEnemy(MINDLOCK);
    addStat(Stat.Amp, 2 * n + 5 * Math.min(n, 7));
  },
});

const MINDLOCK_PAYS = new Set<Action>([HA, FBA1, FBA2, FBA3, FBA4, FDC, FHA, Liberation]);
const mindlockPays = (): boolean => runningAnyOf(MINDLOCK_PAYS) || (runningAction(JuquePerdition) && isHeld(QX_S6));

const GATHERED_MIND = new Buff({
  name: "Qingxiao: Gathered Mind", maxStacks: 15, duration: 60 * 30,
  updateDebuffs: () => {
    if (!runningAction(TUNE_BREAK) || stacksOfEnemy(TUNE_STRAIN_SHIFTING) <= 0) return;
    applyEnemy(TUNE_STRAIN_INTERFERED, currentTeam().slots.find((m) => m.resonator === QINGXIAO_RESONATOR)
      ?.isHeld(QX_S3) ? 2 : 1);
    revokeTeam(GATHERED_MIND);
  },
});

const RESONANT_CHIME = new Buff({
  name: "Qingxiao: Resonant Chime",
  updateBuffs: () => {
    if (!runningAction(Skill)) return;
    addGain({ forte1: 3000 });
    revokeCurrent(RESONANT_CHIME);
  },
});

const CLARITY_FORTE = new Set<Action>([BA1, BA2, BA3, BA4, MA1, MA2, MA3, MA3Skill, DC, Ascendant]);
const HEAVENS_CLARITY = new Buff({
  name: "Qingxiao: Heaven's Clarity",
  grants: [{ on: onAction(HA), buff: () => RECKONING_ENHANCED }],
  updateDebuffs: () => {
    if (!runningAnyOf(CLARITY_FORTE)) return;
    const hit = currentHit();
    if (hit.forte1 > 0) addGain({ forte1: hit.forte1 });
    if (hit.forte2 > 0) addGain({ forte2: hit.forte2 });
  },
});

const RECKONING_ENHANCED = new Buff({
  name: "Qingxiao: Heaven's Reckoning Enhancement",
  lostOnSwap: true,
  applyStats: () => { if (runningAction(FHA)) addStat(Stat.MulMv, 100); },
  updateDebuffs: () => { if (runningAction(FHA)) addGain({ offtune: 19 * currentHit().offtune }); },
  afterAction: () => { if (runningAction(FHA)) revokeCurrent(RECKONING_ENHANCED); },
});

const QX_INHERENT_1 = new Inherent({
  name: "Inherent: Sea of Thought, World of Dust",
  combatStart: () => { applyTeam(GATHERED_MIND, 1); applyEnemy(MINDLOCK, 1); },
});

const QX_INHERENT_2 = new Inherent({
  name: "Inherent: To Know, To Banish",
  hitGlobal: () => {
    const interfered = applied(TUNE_STRAIN_INTERFERED);
    if (interfered) applyEnemy(MINDLOCK, interfered);
  },
  applyStats: () => {
    if (!mindlockPays()) return;
    const n = stacksOfEnemy(MINDLOCK);
    addStat(Stat.DmgBonus, 2 * n + 5 * Math.min(n, 7));
  },
});

const QINGXIAO_TALENTS = new Talent({
  name: "Qingxiao: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.CritDmg, 16]],
});

const QX_STRAIN_PAYOUT = strainPayout();

export const QINGXIAO_RESONATOR = new Resonator({
  id: 1413,
  body: Body.FemaleXL,
  release: 3.6,
  name: "Qingxiao",
  stats: [[Stat.BaseHp, 10300], [Stat.BaseAtk, 462.5], [Stat.BaseDef, 1112.2202], [Stat.TBB, 10]],
  talent: QINGXIAO_TALENTS,
  inherent1: QX_INHERENT_1,
  inherent2: QX_INHERENT_2,
  element: Attribute.Aero,
  weapon: WeaponType.Sword,
  color: "#6cc5b0",
  actions: [BA1, BA1.swapIn(), BA2, BA3, BA4, MA1, MA2, MA3, MA3Skill, Plunge, Plunge.swapIn(), DC, HA, Skill,
    Ascendant,
    FBA1,
    FBA1.swapIn(), FBA2, FBA3, FBA4, FDC, FHA, Liberation, Intro, Outro, tuneBreak(120, 120, [0, 120], [0, 100],
    [[64, 10000], [70, 10000, 64], [76, 10000, 64], [82, 10000, 64], [101, 120000]])],
  maxEnergy: 12500,
  forteScale: [0.01, 0.01, 1],
  maxForte1: 10000,
  maxForte2: 10000,

  combatStart: () => {
    maxStackIncrease(TUNE_STRAIN_INTERFERED, 1); applyCurrent(QX_STRAIN_PAYOUT, 1);
    applyCurrent(HEAVENS_CLARITY, 1);
    applyEnemy(TUNE_SHIFTABLE, 1);
  },

  updateDebuffs: () => {
    const cast = currentCast().cast;
    if (cast !== Cast.None && cast !== Cast.Echo) applyStrain();
  },

  hitGlobal: () => {
    const interfered = applied(TUNE_STRAIN_INTERFERED);
    if (interfered) applyEnemy(MINDLOCK, interfered);
  },

});

const EXORCISING_SEAL = new Buff({ name: "Qingxiao S1: Exorcising Seal", maxStacks: 25 });
const SEAL_SPENDERS = new Set<Action>([BA1, BA2, BA3, BA4, MA1, MA2, MA3, MA3Skill, FBA1, FBA2, FBA3, FBA4]);
const QX_S1 = new Sequence({
  name: "Qingxiao S1: Like Clouds That Meet and Drift Apart",
  stats: [[Stat.CritRate, 16]],
  combatStart: () => applyCurrent(EXORCISING_SEAL, 25),
  updateDebuffs: () => { if (runningAnyOf(SEAL_SPENDERS) && stacksOf(EXORCISING_SEAL) > 0) queue(JuquePerdition); },
});

const QX_S2 = new Sequence({
  name: "Qingxiao S2: Like Petals That Fall Without a Sound",
  combatStart: () => maxStackIncrease(MINDLOCK, 10),
  applyStats: () => { if (runningAction(HA)) addStat(Stat.MulMv, 40); },
});

const WORLD_IN_CHORUS = new Buff({
  name: "Qingxiao S3: World in Chorus", maxStacks: 25,
  applyStats: () => { if (runningAction(FHA)) addStat(Stat.MulMv, 3 * frozenStacks()); },
  afterAction: () => { if (runningAction(FHA)) revokeCurrent(WORLD_IN_CHORUS); },
});
const QX_S3 = new Sequence({
  name: "Qingxiao S3: Dreams Fade, Sword Abides",
  applyStats: () => { if (runningAction(Liberation)) addStat(Stat.CritDmg, 100); },
});

const SIDE_BY_SIDE = new Buff({
  name: "Qingxiao S4: Wherever the Road Leads, Side by Side",
  duration: 60 * 8,
  stats: [[Stat.BonusAtk, 20]],
});
const QX_S4 = new Sequence({
  name: "Qingxiao S4: Wherever the Road Leads, Side by Side",
  hitGlobal: () => {
    const acting = currentTeam().slot;
    if (acting.resonator && appliedByMember(TUNE_STRAIN_SHIFTING, acting)) addBuff(acting.resonator, SIDE_BY_SIDE, 1);
  },
});

const QX_S5 = new Sequence({
  name: "Qingxiao S5: Cold Steel That Longs to Warm the Snow",
  applyStats: () => { if (runningAction(Skill)) addStat(Stat.MulMv, 100); },
});

const QX_S6 = new Sequence({
  name: "Qingxiao S6: Cleanse This Tarnished Age, Till All Runs Clear",
  applyStats: () => {
    if (runningAction(HA) || runningAction(FHA) || runningAction(Liberation) || runningAction(JuquePerdition))
      addStat(Stat.DamageReduce, -40);
  },
  lateConvertStats: () => {
    if (!isType(Type.Break))
      addStat(Stat.UniqueAmp2, 0.2 * 0.12 * getStat(Stat.TBB) * stacksOfEnemy(TUNE_STRAIN_INTERFERED));
  },
});

const QX_SEQUENCES = [QX_S1, QX_S2, QX_S3, QX_S4, QX_S5, QX_S6];

function stringbladeMindlock(): void {
  if (isHeld(HEAVENS_CLARITY)) applyEnemy(MINDLOCK, isHeld(QX_S2) ? 6 : 3);
}
function stringbladeBanks(): void {
  if (isHeld(QX_S3)) applyCurrent(WORLD_IN_CHORUS, stacksOfEnemy(MINDLOCK));
  if (isHeld(QX_S6)) applyCurrent(EXORCISING_SEAL, stacksOfEnemy(MINDLOCK));
}

const FBA1234 = new ActionGroup([FBA1, FBA2, FBA3, FBA4]);
const FBA123 = new ActionGroup([FBA1, FBA2, FBA3]);
const FBA12 = new ActionGroup([FBA1, FBA2]);
const MA123 = new ActionGroup([MA1, MA2, MA3]);

const BA34 = new ActionGroup([BA3, BA4]);
const BA12 = new ActionGroup([BA1, BA2]);
const BA123 = new ActionGroup([BA1, BA2, BA3]);
const BA1234 = new ActionGroup([BA1, BA2, BA3, BA4]);

const QX_ROTATION = new Rotation([
  START_LAST, BA1.noskip(), Liberation, BA123,
  CALAMITY_EFFIGY.insta(), SWAP,

  Intro, MA1, MA3Skill, Skill,
  HA, FBA1234,
  FHA, Liberation, 
  BA1234.hit(1),
  CALAMITY_EFFIGY.insta(), Outro,
]);
const QX_ROTATION_16s = new Rotation([
  START_LAST, BA1.noskip(), Liberation, BA123,
  CALAMITY_EFFIGY.insta(), SWAP,

  Intro, MA1, MA3Skill, Skill,
  HA, FBA1234, FBA12,
  FHA, Liberation, 
  BA1234.hit(1),
  CALAMITY_EFFIGY.insta(), Outro,

  /*
  START_LAST, BA1, Liberation,
  CALAMITY_EFFIGY.insta(), SWAP,

  Intro, MA123, BA34, Skill,
  HA, FBA1234, FBA12,
  FHA, Liberation, 
  BA123.hit(1),
  CALAMITY_EFFIGY.insta(), Outro,
  */
]);

export const QINGXIAO = new Loadout({
  id: 14131,
  retired: [14132],
  resonator: QINGXIAO_RESONATOR,
  weapons: [GLINT_OF_CLOUDS, EMERALD_OF_GENESIS, NEW_STD_SWORD, RED_SPRING, LUMINGLOSS, FEATHER_EDGE],
  echoes: new Echoes({
    sets: [new EchoLoadout(CALAMITY_EFFIGY_MAINSLOT, HEART_OF_EVILS_PURGE_5PC),
      new EchoLoadout(NM_KELPIE_MAINSLOT, WINDWARD_5PC).requires(CARTETHYIA_RESONATOR, CIACCONA_RESONATOR,
        ROVER_AERO_RESONATOR),],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Aero3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.FlatAtk, Substat.Heavy,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.FlatAtk, Substat.Heavy,
      Substat.Liberation, Substat.Basic),
  }),
  rotation: [QX_ROTATION, QX_ROTATION_16s],
  sequences: QX_SEQUENCES,
});
