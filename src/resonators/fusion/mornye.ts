import { Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Debuff, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { coordinatedBuff } from "../../engine/hooks/buffs.js";
import { runningAction, currentTeam, reduceCooldown, cancelHits, queue, applyCurrent, applyTeam, revokeCurrent, stacksOfTeam, maxStackIncrease, applyEnemy, revokeEnemy, stacksOfEnemy, revokeTeam, addGain, addStatAs, addStat, getStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { SWAP, ActionGroup, Action, SUCCESSFUL_DODGE, DEFAULT_DASH, withForward } from "../../engine/def/action.js";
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

function mornyeAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Fusion, scaling: Scaling.Atk, ...def });
}

const WIDE_FIELD = new Buff({ name: "Mornye: Wide Field Observation Mode", duration: 60 * 30, lostOnSwap: true });

const PARRY = new Buff({ name: "Mornye: Parry", lostOnSwap: true });

const BA1 = mornyeAction("Basic - Ground State Calibration 1", { input: Input.Basic, castPosition: Position.Grounded,
  animFrames: 25, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 10, mv: 1671, energy: 27, concerto: 84, offtune: 840 },
    { hitFrame: 13, mv: 2227, energy: 35, concerto: 112, offtune: 1120 },
    { hitFrame: 25, mv: 1671, energy: 27, concerto: 84, offtune: 840 },
  ], castForte1: 2000});
const HA = mornyeAction("Heavy - Ground State Calibration", { castStamina: -2500, input: Input.BasicHold,
  animFrames: 95, castPriority: 2,
  node: Node.Normal, cast: Cast.Heavy, type: Type.Heavy, bullets: [
    { hitFrame: 19, mv: 1110, energy: 24, concerto: 75, offtune: 744 },
    { hitFrame: 40, mv: 1110, energy: 24, concerto: 75, offtune: 744 },
    { hitFrame: 70, mv: 1480, energy: 31, concerto: 100, offtune: 992 },
  ], castForte1: 2000});
const MA = mornyeAction("Mid-air - Ground State Calibration Plunge", { castStamina: -3000, input: Input.Basic,
  castPosition: Position.Midair, lacks: WIDE_FIELD, endPosition: Position.Grounded, animFrames: 42,
  animPriority: { 42: 2 }, castPriority: 5, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 36, mv: 9861, energy: 155, concerto: 496, offtune: 4960 }]});
const Dash = DEFAULT_DASH.variant(DEFAULT_DASH.name, { inputPriority: 0 });
Dash.formOf = DEFAULT_DASH;
const DashF = withForward(Dash, Dash.variant(`${DEFAULT_DASH.name} Forward`, { animFrames: 9 }));
const DC = mornyeAction("Dodge Counter - Ground State Calibration", { inputPriority: 10, input: Input.Basic,
  after: [SUCCESSFUL_DODGE],
  animFrames: 26, animPriority: { 0: 2 }, castPriority: 8, node: Node.Normal, cast: Cast.DodgeCounter,
    type: Type.Basic,
  bullets: [{ hitFrame: 9, mv: 16223, energy: 255, concerto: 816, offtune: 8160 }], castForte1: 2000});

const WBA1 = mornyeAction("Basic - Wide Field Observation 1", { input: Input.Basic, castPosition: Position.Midair,
  maxForte2: 9999, holds: WIDE_FIELD, animFrames: 21, castPriority: 2, node: Node.Normal, cast: Cast.Basic,
  type: Type.Basic, bullets: [
    { hitFrame: 26, commitFrame: 14, mv: 1392, energy: 22, concerto: 35, offtune: 700, forte2: 250 },
    { hitFrame: 34, commitFrame: 14, mv: 1392, energy: 22, concerto: 35, offtune: 700, forte2: 250 },
    { hitFrame: 42, commitFrame: 14, mv: 1392, energy: 22, concerto: 35, offtune: 700, forte2: 250 },
    { hitFrame: 49, commitFrame: 14, mv: 1392, energy: 22, concerto: 35, offtune: 700, forte2: 250 },
  ]});
const WBA2 = mornyeAction("Basic - Wide Field Observation 2", { input: Input.Basic, inputPriority: 1, after: [WBA1],
  castPosition: Position.Midair, maxForte2: 9999, holds: WIDE_FIELD, animFrames: 39, castPriority: 2, node: Node.Normal,
  cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 17, mv: 2585, energy: 41, concerto: 64, offtune: 1300, forte2: 300 },
    { hitFrame: 33, commitFrame: 17, mv: 2585, energy: 41, concerto: 64, offtune: 1300, forte2: 300 },
    { hitFrame: 49, commitFrame: 17, mv: 2585, energy: 41, concerto: 64, offtune: 1300, forte2: 300 },
    { hitFrame: 65, commitFrame: 17, mv: 2585, energy: 41, concerto: 64, offtune: 1300, forte2: 300 },
  ]});
const WDC = mornyeAction("Dodge Counter - Wide Field Observation", { inputPriority: 10, input: Input.Basic,
  after: [SUCCESSFUL_DODGE],
  castPosition: Position.Midair, holds: WIDE_FIELD, animFrames: 41, animPriority: { 0: 5, 38: 2 }, castPriority: 8,
  node: Node.Normal, cast: Cast.DodgeCounter, type: Type.Basic, bullets: [
    { hitFrame: 17, mv: 2585, energy: 41, concerto: 64, offtune: 1300, forte1: 300 },
    { hitFrame: 33, commitFrame: 17, mv: 2585, energy: 41, concerto: 64, offtune: 1300, forte1: 300 },
    { hitFrame: 49, commitFrame: 17, mv: 2585, energy: 41, concerto: 64, offtune: 1300, forte1: 300 },
    { hitFrame: 65, commitFrame: 17, mv: 2585, energy: 41, concerto: 64, offtune: 1300, forte2: 1200, forte1: 300 },
  ]});
const WBA3 = mornyeAction("Basic - Wide Field Observation 3", { input: Input.Basic, inputPriority: 1,
  after: [WBA2, WDC], castPosition: Position.Midair, maxForte2: 9999, holds: WIDE_FIELD, animFrames: 41,
  castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 31, commitFrame: 13, mv: 931, energy: 15, concerto: 23, offtune: 468, forte2: 900 },
    { hitFrame: 34, commitFrame: 13, mv: 931, energy: 15, concerto: 23, offtune: 468, forte2: 450 },
    { hitFrame: 41, commitFrame: 13, mv: 931, energy: 15, concerto: 23, offtune: 468, forte2: 450 },
    { hitFrame: 62, commitFrame: 13, mv: 3309, energy: 52, concerto: 82, offtune: 1664 },
    { hitFrame: 67, commitFrame: 13, mv: 931, energy: 15, concerto: 23, offtune: 468 },
    { hitFrame: 100, commitFrame: 13, mv: 3309, energy: 52, concerto: 82, offtune: 1664 },
  ]});
const Inversion = mornyeAction("Forte Heavy - Inversion", { input: Input.BasicHold, inputPriority: 1,
  castPosition: Position.Midair, minForte2: 10000, holds: WIDE_FIELD,
  animFrames: 76, castPriority: 6, blocks: { swap: 76 }, motionStop: [0, 76],
  node: Node.Forte, cast: Cast.Heavy, type: Type.Heavy, bullets: [{ hitFrame: 76, mv: 25846, energy: 325,
    concerto: 1196, offtune: 10400 }], castForte2: -10000,
  updateDebuffs: () => applyEnemy(OBSERVATION_MARKER, 1),
});

function raiseSyntonyField(): void {
  cancelHits(SYNTONY_FIELDS);
  queue(SyntonyFieldHit);
}
const SyntonyFieldHit = mornyeAction("Forte - Syntony Field", {
  animFrames: 0,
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

const GeopotentialShift = mornyeAction("Forte Heavy - Geopotential Shift", { endPosition: Position.Midair,
  input: Input.BasicHold, inputPriority: 1, minForte1: 10000, animFrames: 92, castPriority: 5, node: Node.Forte,
  cast: Cast.Heavy, type: Type.Heavy, bullets: [
    { hitFrame: 22, mv: 4414, energy: 93, concerto: 296, offtune: 2960 },
    { hitFrame: 58, element: null, type: null, subtype: null, forte1: -10000, updateDebuffs: raiseSyntonyField },
    { hitFrame: 80, mv: 9902, energy: 208, concerto: 665, offtune: 6640 },
  ],
  updateBuffs: () => applyCurrent(WIDE_FIELD, 1),
});

const SYNTONY_HEALS = coordinatedBuff("Mornye: Syntony Field (heals)", 25, () => MORNYE_RESONATOR, heal, { every: 3 });

const SKILL_HEAL = { updateDebuffs: () => applyCurrent(HEALS, 1) };
const Skill = mornyeAction("Skill - Expectation Error", { input: Input.Skill, animFrames: 21, animPriority: { 17: 2 },
  castPriority: 5, cooldown: 60 * 5, node: Node.Skill, cast: Cast.Skill,
  updateBuffs: () => {
    applyCurrent(PARRY, 1);
    applyCurrent(HEALS, 1);
  },
});
const BA2 = mornyeAction("Basic - Ground State Calibration 2", { input: Input.Basic, inputPriority: 1,
  after: [BA1, DC, Skill], updateBuffs: () => revokeCurrent(PARRY), animFrames: 49, castPriority: 2, node: Node.Normal,
  cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 11, mv: 2386, energy: 38, concerto: 120, offtune: 1200 },
    { hitFrame: 26, mv: 2386, energy: 38, concerto: 120, offtune: 1200 },
    { hitFrame: 40, commitFrame: 34, mv: 1790, energy: 29, concerto: 90, offtune: 900 },
    { hitFrame: 49, commitFrame: 34, mv: 1790, energy: 29, concerto: 90, offtune: 900 },
    { hitFrame: 58, commitFrame: 34, mv: 1790, energy: 29, concerto: 90, offtune: 900 },
    { hitFrame: 67, commitFrame: 34, mv: 1790, energy: 29, concerto: 90, offtune: 900 },
  ], castForte1: 4300});
const BA3 = mornyeAction("Basic - Ground State Calibration 3", { input: Input.Basic, inputPriority: 1, after: [BA2, MA],
  animFrames: 49, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 24, mv: 4136, energy: 65, concerto: 208, offtune: 2080 },
    { hitFrame: 40, mv: 1034, energy: 17, concerto: 52, offtune: 520 },
    { hitFrame: 49, commitFrame: 40, mv: 1034, energy: 17, concerto: 52, offtune: 520 },
    { hitFrame: 58, commitFrame: 40, mv: 1034, energy: 17, concerto: 52, offtune: 520 },
    { hitFrame: 67, commitFrame: 40, mv: 1034, energy: 17, concerto: 52, offtune: 520 },
    { hitFrame: 76, commitFrame: 40, mv: 1034, energy: 17, concerto: 52, offtune: 520 },
    { hitFrame: 85, commitFrame: 40, mv: 1034, energy: 17, concerto: 52, offtune: 520 },
  ], castForte1: 3700});
const BA4 = mornyeAction("Basic - Ground State Calibration 4", { input: Input.Basic, inputPriority: 1, after: [BA3],
  animFrames: 116, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 51, mv: 13520, energy: 213, concerto: 680, offtune: 6800 }], castForte1: 10000});
const OptimalSolution = mornyeAction("Skill - Optimal Solution", {
  animFrames: 110, animPriority: { 0: 5, 47: 1 }, castPriority: 6, node: Node.Skill, cast: Cast.Skill,
    type: Type.Skill,
    bullets: [{ hitFrame: 44, mv: 17973, energy: 396, concerto: 904, offtune: 9040, forte1: 10000 }],
  input: Input.Skill, holds: PARRY,
  updateBuffs: () => {
    revokeCurrent(PARRY);
    reduceCooldown(Skill, 60 * 2);
  },
});
const DistributedArray = mornyeAction("Skill - Distributed Array", { input: Input.Skill, inputPriority: 1,
  castPosition: Position.Midair, holds: WIDE_FIELD, animFrames: 60, castPriority: 4, cooldown: 60 * 16,
  node: Node.Skill, cast: Cast.Skill, type: Type.Skill, bullets: [
    { hitFrame: 0, element: null, type: null, subtype: null, ...SKILL_HEAL },
    { hitFrame: 46, commitFrame: 22, mv: 3977, energy: 463, offtune: 2000, forte2: 1500 },
    { hitFrame: 46, commitFrame: 22, mv: 3977, energy: 463, offtune: 2000, forte2: 1500 },
    { hitFrame: 60, commitFrame: 36, mv: 3977, energy: 463, offtune: 2000, forte2: 1500 },
    { hitFrame: 60, commitFrame: 36, mv: 3977, energy: 463, offtune: 2000, forte2: 1500 },
  ], castConcerto: 1000});

const Liberation = mornyeAction("Liberation - Critical Protocol", {
  input: Input.Liberation, animFrames: 300, castPriority: 10, timestop: [0, 300], motionStop: [0, 300],
    cooldown: 60 * 25,
  node: Node.Liberation, cast: Cast.Liberation, type: Type.Liberation, scaling: Scaling.Def,
  bullets: [{ hitFrame: 272, mv: 52233, offtune: 72000 }], castEnergy: -17500,
  updateBuffs: () => {
    applyCurrent(CRITICAL_PROTOCOL, 1);
    if (stacksOfTeam(SYNTONY_FIELD) || stacksOfTeam(HIGH_SYNTONY_FIELD)) {
      revokeTeam(SYNTONY_FIELD);
      applyTeam(HIGH_SYNTONY_FIELD, 1);
      applyTeam(SYNTONY_HEALS, SYNTONY_HEALS.maxStacks);
    }
  },
});

const Intro = mornyeAction("Intro - Convergence", { input: Input.Intro, endPosition: Position.Midair, qteFrames: 35,
  animFrames: 105, animPriority: { 80: 6 }, castPriority: 11, motionStop: [4, 79], node: Node.Intro, cast: Cast.Intro,
  type: Type.Intro, bullets: [
    { hitFrame: 38, mv: 20279, energy: 1000, offtune: 13600 },
    { hitFrame: 70, commitFrame: 38, element: null, type: null, subtype: null, updateDebuffs: raiseSyntonyField },
  ],
  resetForte1: true,
  updateBuffs: () => applyCurrent(WIDE_FIELD, 1),
});
const Outro = mornyeAction("Outro - Recursion", {
  animFrames: 0,
  cast: Cast.Outro, input: Input.SwapOut, minConcerto: 10000, castConcerto: -10000,
  updateBuffs: () => applyTeam(RECURSION)
});

const ParticleJet = mornyeAction("Tune Rupture Response - Particle Jet", {
  animFrames: 0,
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
    Inversion, Skill, OptimalSolution, DistributedArray, Liberation, Intro, Outro, Dash, DashF,
    midairBreak(tuneBreak(94, 94, [0, 94], [0, 64], BROADBLADE_BREAK))],
  maxEnergy: 17500,
  forteScale: [0.01, 0.01, 1, 1, 1],
  maxForte1: 10000,
  maxForte2: 10000,

  hitGlobal: () => tuneRuptureResponse(ParticleJet),
  combatStart: () => { maxStackIncrease(TUNE_STRAIN_INTERFERED, 1); applyCurrent(MO_STRAIN_PAYOUT, 1); },

  stats: [
    [Stat.BaseHp, 15375], [Stat.BaseAtk, 287.5], [Stat.BaseDef, 1356.6642],
    [Stat.TBB, 10],
  ],
});

const BA123 = new ActionGroup("Basic - Ground State Calibration 123", [BA1, BA2, BA3]);
const WBA123 = new ActionGroup("Basic - Wide Field Observation 123", [WBA1, WBA2, WBA3]);

const MO_ROTATION = new Rotation([
  START_LAST, BA1.hit(), Skill, SWAP,
  SWAPIN, BA123, GeopotentialShift,

  Intro,Liberation,DistributedArray, 
  WBA123, Inversion, 
  REACTOR_HUSK.insta(), SPACETREK_EXPLORER, Outro,
]);

const MO_ROTATION_LATE_LIB = new Rotation([
  START_LAST, BA1.hit(), Skill, SWAP,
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
  rotation: {0: MO_ROTATION, 3: MO_ROTATION_LATE_LIB},
  sequences: MO_SEQUENCES,
});
