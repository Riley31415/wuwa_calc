import { Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, Position, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Debuff, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { coordinatedBuff } from "../../engine/hooks/buffs.js";
import { runningAction, currentTeam, reduceCooldown, cancelHits, queue, applyCurrent, applyTeam, revokeCurrent, stacksOfTeam, maxStackIncrease, applyEnemy, revokeEnemy, stacksOfEnemy, revokeTeam, addGain, addStatAs, addStat, getStat, NO_REGEN } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { SWAP, ActionGroup, Action, DEFAULT_DODGE, withForward } from "../../engine/def/action.js";
import { SWAPIN, START_LAST } from "../../engine/def/markers.js";
import { HEALS, heal } from "../../engine/def/status.js";
import { TUNE_BREAK, TUNE_RUPTURE_INTERFERED, TUNE_STRAIN_INTERFERED, tuneRuptureResponse, strainPayout, BROADBLADE_BREAK, tuneBreak, midairBreak } from "../../engine/def/tunebreak.js";
import { STARFIELD_CALIBRATOR } from "../../weapons/broadblade.js";
import { DISCORD } from "../../weapons/standard.js";
import { REACTOR_HUSK_MAINSLOT, SPACETREK_EXPLORER_MAINSLOT, STARRY_RADIANCE_5PC, REACTOR_HUSK, SPACETREK_EXPLORER } from "../../echoes/lahairoi.js";
import { JINGRAN_RESONATOR } from "./jingran.js";
import { mainstats, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { firstHits, timed } from "../timed.js";
import FRAMES from "../../../import/1209.json" with { type: "json" };

function mornyeAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Fusion, scaling: Scaling.Atk, ...def });
}

const WIDE_FIELD = new Buff({ name: "Mornye: Wide Field Observation Mode", duration: 60 * 30, lostOnSwap: true });

const PARRY = new Buff({ name: "Mornye: Parry", lostOnSwap: true });

const BA1 = mornyeAction("Ground State Calibration 1", timed(FRAMES["1209001 AM_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded }));
const HA = mornyeAction("Ground State Calibration", timed(FRAMES["1209024 AM_H_Attack"], { cast: Cast.Heavy }));
const MA = mornyeAction("Ground State Calibration Plunge", timed(FRAMES["1209025 AM_AirAttack_End midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, lacks: WIDE_FIELD, endPosition: Position.Grounded }));
const Dodge = DEFAULT_DODGE.variant(DEFAULT_DODGE.label, { inputPriority: 0 });
Dodge.formOf = DEFAULT_DODGE;
const DodgeF = withForward(Dodge, Dodge.variant("Forward", { chainFrame: 10, endSkill: 21,
  animPriority: { 0: 6, 9: 0 } }));
const DC = mornyeAction("Ground State Calibration", timed(FRAMES["1209014 AM_Move_Limit_Attack01"],
  { cast: Cast.DodgeCounter }));

const WBA1 = mornyeAction("Wide Field Observation 1", timed(FRAMES["1209007 AM_AirAttack01"],
  { cast: Cast.Basic, castPosition: Position.Midair, maxForte2: 9999, holds: WIDE_FIELD, staminaRate: NO_REGEN,
  bullets: [{ hit: 1, forte1: 0, forte2: 250 }, { hit: 2, forte1: 0, forte2: 250 }, { hit: 3, forte1: 0, forte2: 250 },
  { hit: 4, forte1: 0, forte2: 250 }] }));
const WBA2 = mornyeAction("Wide Field Observation 2", timed(FRAMES["1209008 AM_AirAttack02"],
  { cast: Cast.Basic, inputPriority: 1, after: [WBA1], castPosition: Position.Midair, maxForte2: 9999,
  holds: WIDE_FIELD, staminaRate: NO_REGEN, bullets: [{ hit: 1, forte1: 0, forte2: 300 }, { hit: 2, forte1: 0,
    forte2: 300 },
  { hit: 3, forte1: 0, forte2: 300 }, { hit: 4, forte1: 0, forte2: 300 }] }));
const WDC = mornyeAction("Wide Field Observation", timed(FRAMES["1209015 AM_Move_Limit_AirAttack"],
  { cast: Cast.DodgeCounter, castPosition: Position.Midair, holds: WIDE_FIELD, staminaRate: NO_REGEN,
    bullets: [{ hit: 4, forte2: 1200 }] }));
const WBA3 = mornyeAction("Wide Field Observation 3", timed(FRAMES["1209009 AM_AirAttack03"],
  { cast: Cast.Basic, inputPriority: 1, after: [WBA2, WDC], castPosition: Position.Midair, maxForte2: 9999,
  holds: WIDE_FIELD, staminaRate: NO_REGEN, bullets: [{ hit: 1, forte1: 0, forte2: 900 }, { hit: 2, forte2: 450 },
    { hit: 3, forte1: 0,
  forte2: 450 }] }));
const Inversion = mornyeAction("Inversion", timed(FRAMES["1209006 AM_AttackL_ex"], { cast: Cast.Heavy, inputPriority: 1,
  castPosition: Position.Midair, minForte2: 10000, holds: WIDE_FIELD, staminaRate: NO_REGEN, node: Node.Forte,
    castForte2: -10000,
  updateDebuffs: () => applyEnemy(OBSERVATION_MARKER, 1), resetForte1: false }));

function raiseSyntonyField(): void {
  cancelHits(SYNTONY_FIELDS);
  queue(SyntonyFieldHit);
}
const SyntonyFieldHit = mornyeAction("Forte - Syntony Field", {
  endSkill: 0,
  node: Node.Forte, type: Type.Liberation, bullets: [
    { hitFrame: 0, mv: 3977 },
    { hitFrame: 27, commitFrame: 0, mv: 3977 },
    { hitFrame: 54, commitFrame: 0, mv: 3977 },
    { hitFrame: 81, commitFrame: 0, mv: 3977 },
    { hitFrame: 108, commitFrame: 0, mv: 3977 },
  ],
  updateBuffs: () => {
    if (stacksOfTeam(HIGH_SYNTONY_FIELD)) applyTeam(HIGH_SYNTONY_FIELD, 1);
    else applyTeam(SYNTONY_FIELD, 1);
    applyTeam(SYNTONY_HEALS, SYNTONY_HEALS.maxStacks);
  },
});
const SYNTONY_FIELDS = new Set<Action>([SyntonyFieldHit]);

const GeopotentialShift = mornyeAction("Geopotential Shift", timed({ ...FRAMES["1209005 AM_AttackL"],
  hits: [0, 2].map((i) => FRAMES["1209005 AM_AttackL"].hits[i]!) }, { cast: Cast.Heavy, endPosition: Position.Midair,
  inputPriority: 1, minForte1: 10000, node: Node.Forte, bullets: [{ hitFrame: 58, element: null, type: null,
  subtype: null, forte1: -10000, updateDebuffs: raiseSyntonyField }], updateBuffs: () => applyCurrent(WIDE_FIELD,
  1) }));

const SYNTONY_HEALS = coordinatedBuff("Mornye: Syntony Field (heals)", 25, () => MORNYE_RESONATOR, heal, { every: 3 });

const SKILL_HEAL = { updateDebuffs: () => applyCurrent(HEALS, 1) };
const Skill = mornyeAction("Expectation Error", timed(FRAMES["1209021 AM_Skill01"],
    { cast: Cast.Skill, updateBuffs: () => {
  applyCurrent(PARRY, 1);
  applyCurrent(HEALS, 1);
} }));
const BA2 = mornyeAction("Ground State Calibration 2", timed(FRAMES["1209002 AM_Attack02"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA1, DC, Skill], updateBuffs: () => revokeCurrent(PARRY) }));
const BA3 = mornyeAction("Ground State Calibration 3", timed(FRAMES["1209003 AM_Attack03"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA2, MA] }));
const BA4 = mornyeAction("Ground State Calibration 4", timed(FRAMES["1209004 AM_Attack04"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA3] }));
const OptimalSolution = mornyeAction("Optimal Solution", timed(FRAMES["1209022 AM_Skill01_1"],
    { cast: Cast.Skill, holds: PARRY, updateBuffs: () => {
    revokeCurrent(PARRY);
    reduceCooldown(Skill, 60 * 2);
  } }));
const DistributedArray = mornyeAction("Distributed Array", timed(FRAMES["1209023 AM_Skill02"],
  { cast: Cast.Skill, inputPriority: 1, castPosition: Position.Midair, holds: WIDE_FIELD, staminaRate: NO_REGEN,
  bullets: [{ hit: 1, forte1: 0, forte2: 1500 }, { hit: 2, forte2: 1500 }, { hit: 3, forte1: 0, forte2: 1500 },
  { hit: 4, forte2: 1500 }, { hitFrame: 0, element: null, type: null, subtype: null, ...SKILL_HEAL }] }));

const Liberation = mornyeAction("Critical Protocol", timed(FRAMES["1209200 AM_Burst"], { cast: Cast.Liberation,
    scaling: Scaling.Def, updateBuffs: () => {
    applyCurrent(CRITICAL_PROTOCOL, 1);
    if (stacksOfTeam(SYNTONY_FIELD) || stacksOfTeam(HIGH_SYNTONY_FIELD)) {
      revokeTeam(SYNTONY_FIELD);
      applyTeam(HIGH_SYNTONY_FIELD, 1);
      applyTeam(SYNTONY_HEALS, SYNTONY_HEALS.maxStacks);
    }
  } }));

const Intro = mornyeAction("Convergence", timed(firstHits(1, FRAMES["1209400 AM_SkillQTE"]),
  { cast: Cast.Intro, endPosition: Position.Midair,
  bullets: [{ hitFrame: 70, commitFrame: 38, element: null, type: null, subtype: null,
  updateDebuffs: raiseSyntonyField }], resetForte1: true, updateBuffs: () => applyCurrent(WIDE_FIELD, 1) }));
const Outro = mornyeAction("Recursion", { cast: Cast.Outro, endSkill: 0,
  updateBuffs: () => applyTeam(RECURSION)
});

const ParticleJet = mornyeAction("Particle Jet", {
  endSkill: 0,
  node: Node.Forte, cast: Cast.RuptureResponse, type: Type.Rupture, bullets: [{ hitFrame: 0, mv: 29822 }],
    scaling: Scaling.Tune,
});

const syntonyField = (name: string, high: boolean): Buff => new Buff({
  name, duration: 60 * 25,
  stats: [[Stat.OfftuneBuildup, 50]],
  applyStats: () => {
    if (high) addStat(Stat.BonusDef, 20);
    if (currentTeam().slots.find((m) => m.resonator === MORNYE_RESONATOR)?.isHeld(MO_S2)) {
      addStatAs(MO_S2, Stat.OfftuneBuildup, 20);
    }
  },
});
const SYNTONY_FIELD = syntonyField("Mornye: Syntony Field", false);
const HIGH_SYNTONY_FIELD = syntonyField("Mornye: High Syntony Field", true);

const RECURSION = new Buff({
  name: "Mornye: Outro",
  duration: 60 * 30,
  stats: [[Stat.Amp, 25]],
});

const CRITICAL_PROTOCOL = new Buff({
  name: "Mornye: Critical Protocol",
  readsStats: [Stat.ER],
  convertStats: () => {
    if (!runningAction(Liberation)) return;
    const converted = getStat(Stat.ER) - 100;
    addStat(Stat.CritRate, Math.min(80, 0.5 * converted));
    addStat(Stat.CritDmg, Math.min(160, converted));
  },
  afterAction: () => { if (runningAction(Liberation)) revokeCurrent(CRITICAL_PROTOCOL); },
});

const OBSERVATION_MARKER = new Debuff({
  name: "Mornye: Observation Marker",
  duration: 60 * 30,
  hitGlobal: () => {
    if (!runningAction(TUNE_BREAK)) return;
    revokeEnemy(INTERFERED_MARKER);
    applyEnemy(INTERFERED_MARKER, 1);
  },
});

const INTERFERED_MARKER: Debuff = new Debuff({
  name: "Mornye: Interfered Marker", duration: () => (currentTeam().slots.find((m) => m.resonator === MORNYE_RESONATOR)
    ?.isHeld(MO_S1) ? 60 * 20 : 60 * 8),
  applyStats: () => {
    const her = currentTeam().slots.find((m) => m.resonator === MORNYE_RESONATOR);
    const interfered = stacksOfEnemy(TUNE_RUPTURE_INTERFERED) > 0 || stacksOfEnemy(TUNE_STRAIN_INTERFERED) > 0;
    if (interfered) addStat(Stat.DmgBonus, 40);
    else if (her?.isHeld(MO_S1)) addStatAs(MO_S1, Stat.DmgBonus, 40);
    if (her?.isHeld(MO_S2)) addStatAs(MO_S2, Stat.CritDmg, 32);
  },
});

const MO_S1 = new Sequence({
  name: "Mornye S1: The Silent Observer",
  updateDebuffs: () => {
    if (!runningAction(Inversion)) return;
    revokeEnemy(INTERFERED_MARKER);
    applyEnemy(INTERFERED_MARKER, 1);
  },
});

const MO_S2 = new Sequence({ name: "Mornye S2: Morning Star of Entropy" });

const MO_S3 = new Sequence({
  name: "Mornye S3: Blueprint of Recursion",
  updateBuffs: () => {
    if (runningAction(DistributedArray)) addGain({ concerto: 2500, forte2: 10000 });
  },
});

const MO_S4 = new Sequence({ name: "Mornye S4: Latent Variables of the Cosmos" });

const MO_S5 = new Sequence({
  name: "Mornye S5: Time Dilation Effect",
  applyStats: () => {
    if (runningAction(Liberation)) addStat(Stat.MulMv, 40);
    if (runningAction(ParticleJet)) addStat(Stat.MulMv, 160);
  },
});

const MO_S6 = new Sequence({
  name: "Mornye S6: To the Far Shores of the Stars",
  applyStats: () => { if (runningAction(Liberation)) addStat(Stat.DmgBonus, 400); },
});

const MO_SEQUENCES = [MO_S1, MO_S2, MO_S3, MO_S4, MO_S5, MO_S6];

const MO_INHERENT_1 = new Inherent({
  name: "Inherent: Blueprint",
  stats: [[Stat.ER, 10]],
  updateBuffs: () => {
    if (runningAction(Intro) || runningAction(WBA3)) addGain({ concerto: 2000 });
  },
});

const MO_INHERENT_2 = new Inherent({ name: "Inherent: Boundedness" });

const MORNYE_TALENTS = new Talent({
  name: "Mornye: Talents",
  stats: [[Stat.BonusDef, 15.1999999], [Stat.HealingBonus, 12]],
});

const MO_STRAIN_PAYOUT = strainPayout();

const MORNYE_RESONATOR = new Resonator({
  id: 1209,
  body: Body.FemaleMS,
  release: 3.05,
  name: "Mornye",
  talent: MORNYE_TALENTS,
  inherent1: MO_INHERENT_1,
  inherent2: MO_INHERENT_2,
  element: Attribute.Fusion,
  weapon: WeaponType.Broadblade,
  color: "#d2d4ff",
  actions: [BA1, BA1.swapIn(), BA2, BA3, BA4, HA, MA, MA.swapIn(), DC, WBA1, WBA2, WBA3, WDC, GeopotentialShift,
    Inversion, Skill, OptimalSolution, DistributedArray, Liberation, Intro, Outro, Dodge, DodgeF,
    midairBreak(tuneBreak(94, 94, [0, 94], [0, 64], BROADBLADE_BREAK))],
  maxEnergy: 17500,
  forteScale: [0.01, 0.01, 1],
  maxForte1: 10000,
  maxForte2: 10000,

  hitGlobal: () => tuneRuptureResponse(ParticleJet),
  combatStart: () => { maxStackIncrease(TUNE_STRAIN_INTERFERED, 1); applyCurrent(MO_STRAIN_PAYOUT, 1); },

  stats: [
    [Stat.BaseHp, 15375], [Stat.BaseAtk, 287.5], [Stat.BaseDef, 1356.6642],
    [Stat.TBB, 10],
  ],
});

const BA123 = new ActionGroup([BA1, BA2, BA3]);
const WBA123 = new ActionGroup([WBA1, WBA2, WBA3]);
const WBA12 = new ActionGroup([WBA1, WBA2]);

const MO_ROTATION = new Rotation([
  START_LAST, BA1.hit(1), Skill, SWAP,
  SWAPIN, BA123, GeopotentialShift,

  Intro,Liberation,DistributedArray, 
  WBA123, Inversion, 
  REACTOR_HUSK.insta(), SPACETREK_EXPLORER, Outro,
]);

const MO_ROTATION_S3 = new Rotation([
  START_LAST, BA1.hit(1), Skill, SWAP,
  SWAPIN, BA123, GeopotentialShift,

  Intro, Liberation,
  WBA12, DistributedArray, Inversion,
  REACTOR_HUSK.insta(), SPACETREK_EXPLORER, Outro,
]);

const MO_ROTATION_S3_LATE_LIB = new Rotation([
  START_LAST, BA1.hit(1), Skill, SWAP,
  SWAPIN, BA123, GeopotentialShift,

  Intro,
  DistributedArray, Inversion, WBA12, Liberation,
  REACTOR_HUSK.insta(), SPACETREK_EXPLORER, Outro,
]);

const MO_ROTATION_S3_WBA3 = new Rotation([
  START_LAST, BA1.hit(1), Skill, SWAP,
  SWAPIN, BA123, GeopotentialShift,

  Intro,
  WBA123, DistributedArray, Inversion, Liberation,
  REACTOR_HUSK.insta(), SPACETREK_EXPLORER, Outro,
]);

const MO_ECHOES = [
  new EchoLoadout(REACTOR_HUSK_MAINSLOT, STARRY_RADIANCE_5PC),
  new EchoLoadout(SPACETREK_EXPLORER_MAINSLOT, STARRY_RADIANCE_5PC).requires(JINGRAN_RESONATOR),
];

export const MORNYE = new Loadout({
  id: 12091,
  minEr: 260,
  resonator: MORNYE_RESONATOR,
  weapons: [STARFIELD_CALIBRATOR, DISCORD],
  echoes: new Echoes({
    sets: MO_ECHOES,
    mainstats: [mainstats(Mainstat.DEF4, Mainstat.ER3, Mainstat.ER3, Mainstat.DEF1, Mainstat.DEF1)],
    substats: substats(Substat.Er, Substat.CritDmg, Substat.CritRate, Substat.Liberation, Substat.DefPct,
      Substat.Basic),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.Er, Substat.Liberation, Substat.DefPct,
      Substat.Basic, Substat.Heavy),
  }),
  rotation: { 0: MO_ROTATION, 3: [MO_ROTATION_S3, MO_ROTATION_S3_LATE_LIB, MO_ROTATION_S3_WBA3] },
  sequences: MO_SEQUENCES,
});
