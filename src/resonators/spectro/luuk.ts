import { Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { casting, currentCast, currentHit, runningAction, currentMember, previousPress, runningAnyOf, chainAs, applied, queue, applyCurrent, maxStackIncrease, revokeCurrent, stacksOfEnemy, applyEnemy, applyTeam, isHeld, stacksOf, lostOnSwap, forte1, addGain, addStat, getStat, frozenStacks, addStamina, STAMINA_MAX } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { DODGE, ActionGroup, Action, Cooldown, SWAP } from "../../engine/def/action.js";
import { TUNE_STRAIN_SHIFTING, tuneBreak, midairBreak, applyStrain, TUNE_BREAK, TUNE_STRAIN_INTERFERED, TUNE_SHIFTABLE, strainPayout } from "../../engine/def/tunebreak.js";
import { DAYBREAKERS_SPINE } from "../../weapons/gauntlet.js";
import { NEW_STD_GAUNTLET, ABYSS_SURGES } from "../../weapons/standard.js";
import { NEBULOUS_CANNON_MAINSLOT, GILDED_REVELATION_5PC } from "../../echoes/lahairoi.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { START } from "../../engine/def/markers.js";
import { timed } from "../timed.js";
import FRAMES from "../../../import/1510.json" with { type: "json" };

const BREACH_NEXT = new Buff({ name: "Luuk: Aureole Breach Next", lostOnSwap: true });
const GLARE_NEXT = new Buff({ name: "Luuk: Aureole Glare Next", lostOnSwap: true });
const RING_READY = new Buff({ name: "Luuk: Aureole Ring Ready", lostOnSwap: true });
const BREACH_READY = new Buff({ name: "Luuk: Aureole Breach Ready", lostOnSwap: true });
const GLARE_READY = new Buff({ name: "Luuk: Aureole Glare Ready", lostOnSwap: true });
const ARM_AUREOLE = {
  updateBuffs: () => {
    if (isHeld(GLARE_NEXT)) applyCurrent(GLARE_READY, 1);
    else applyCurrent(isHeld(BREACH_NEXT) ? BREACH_READY : RING_READY, 1);
  },
};
const IMPALE_READY = new Buff({ name: "Luuk: Golden Impale Ready", lostOnSwap: true });
const GAVEL_READY = new Buff({ name: "Luuk: Gavel of Earthshaker Ready", lostOnSwap: true });

function luukAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Spectro, scaling: Scaling.Atk, ...def });
}
const HA = luukAction("Such is Light", timed(FRAMES["1510010 AM_AttackL"],
  { cast: Cast.Heavy, castPosition: Position.Grounded, endPosition: Position.Midair }));
const DC = luukAction("Such is Light", { cast: Cast.DodgeCounter,
  castPosition: Position.Grounded, totalFrames: 56, animPriority: { 0: 5 }, castPriority: 8,
  bullets: [{ hitFrame: 50, mv: 25180, energy: 224, concerto: 746,
  offtune: 7120, forte1: 1113 }]});
const STRAIN = { updateDebuffs: () => applyStrain() };
const aureole = (next: Buff | null, impale: boolean) => ({
  ...STRAIN,
  updateBuffs: () => {
    applyCurrent(ENDNOTES, 1);
    revokeCurrent(RING_READY);
    revokeCurrent(BREACH_READY);
    revokeCurrent(GLARE_READY);
    revokeCurrent(BREACH_NEXT);
    revokeCurrent(GLARE_NEXT);
    if (next) applyCurrent(next, 1);
    if (impale) applyCurrent(IMPALE_READY, 1);
  },
});
const MDC = luukAction("Such is Light (Mid-Air)", { cast: Cast.DodgeCounter, totalFrames: 69,
  castPosition: Position.Midair, animPriority: { 0: 5 }, castPriority: 8,
  bullets: [{ hitFrame: 37, mv: 25687, energy: 230, concerto: 760,
  offtune: 7360, forte1: 2300 }], updateBuffs: () => revokeCurrent(IMPALE_READY)
});

const SKILL_CD = new Cooldown({ frames: () => (isHeld(LK_S5) ? 60 * 6 : 60 * 8), charges: () => (isHeld(LK_S5) ? 3
  : 2) });
const Skill = luukAction("Golden Reflux", timed(FRAMES["1510601 AM_Skill01_Normal"], { endPosition: Position.Midair,
  cooldown: SKILL_CD, cast: Cast.Skill, ...STRAIN }));
const Ring = luukAction("Aureole of Execution: Ring", timed(FRAMES["1510104 AM_Weapon02_Skill01_Start"],
  { cast: Cast.Skill, type: Type.Basic, inputPriority: 1, holds: RING_READY, ...aureole(BREACH_NEXT, true) }));
const Breach = luukAction("Aureole of Execution: Breach", timed(FRAMES["1510204 AM_Weapon01_Skill01"],
  { cast: Cast.Skill, type: Type.Basic, inputPriority: 1, holds: BREACH_READY, ...aureole(GLARE_NEXT, true) }));

const BA1 = luukAction("Such is Light 1", timed(FRAMES["1510001 AM_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded }));
const BA2 = luukAction("Such is Light 2", timed(FRAMES["1510002 AM_Attack02"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA1] }));
const BA3 = luukAction("Such is Light 3", timed(FRAMES["1510003 AM_Attack03"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA2, DC] }));
const BA4 = luukAction("Such is Light 4", timed(FRAMES["1510004 AM_Attack04"], { inputPriority: 1, after: [BA3],
  ...ARM_AUREOLE, cast: Cast.Basic }));
const Glare = luukAction("Aureole of Execution: Glare", { totalFrames: 106, animPriority: { 49: 0 }, castPriority: 5,
  cast: Cast.Skill, type: Type.Basic, bullets: [
    { hitFrame: 50, mv: 35411, energy: 600, concerto: 1000, offtune: 7840, forte1: 2450,
      updateDebuffs: () => applyCurrent(GAVEL_READY, 1) },
  ], inputPriority: 1, holds: GLARE_READY, ...aureole(null, false) });

const MA1 = luukAction("Such is Light 1", timed(FRAMES["1510101 AM_Weapon01_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Midair, lacks: IMPALE_READY }));
const GoldenImpale = luukAction("Golden Impale", timed(FRAMES["1510601 AM_Skill01_Normal 5f7e078f"],
  { cast: Cast.Skill, input: Input.Basic, inputPriority: 11, holds: IMPALE_READY, cooldown: undefined,
    updateBuffs: () => revokeCurrent(IMPALE_READY), type: Type.Basic }));
const IchorDeposit = luukAction("Skill - Ichor Deposit", { totalFrames: 0, node: Node.Skill, type: Type.Basic,
  bullets: [{ hitFrame: 0, mv: 15345 }]});

const Gavel = luukAction("Gavel of Earthshaker", timed(FRAMES["1510305 AM_Weapon01_Attack04_End"],
  { cast: Cast.Basic, inputPriority: 11, castPosition: Position.Midair, holds: GAVEL_READY,
      endPosition: Position.Grounded, node: Node.Forte, updateBuffs: () => {
    revokeCurrent(GAVEL_READY);
    addStamina(STAMINA_MAX);
  }, updateDebuffs: () => queue(IchorDeposit) }));

const IchorBlade = luukAction("Forte - Ichor Blade", { totalFrames: 357, node: Node.Forte, type: Type.Basic,
  scaling: Scaling.Fixed, bullets: [
    { hitFrame: 60, mv: 971 },
    { hitFrame: 69, mv: 971 },
    { hitFrame: 78, mv: 971 },
    { hitFrame: 87, mv: 971 },
    { hitFrame: 96, mv: 971 },
    { hitFrame: 105, mv: 971 },
    { hitFrame: 114, mv: 971 },
    { hitFrame: 123, mv: 971 },
    { hitFrame: 132, mv: 971 },
    { hitFrame: 141, mv: 971 },
    { hitFrame: 150, mv: 971 },
    { hitFrame: 159, mv: 971 },
    { hitFrame: 168, mv: 971 },
    { hitFrame: 177, mv: 971 },
    { hitFrame: 186, mv: 971 },
    { hitFrame: 195, mv: 971 },
    { hitFrame: 204, mv: 971 },
    { hitFrame: 213, mv: 971 },
    { hitFrame: 222, mv: 971 },
    { hitFrame: 231, mv: 971 },
    { hitFrame: 240, mv: 970 },
    { hitFrame: 249, mv: 970 },
    { hitFrame: 258, mv: 970 },
    { hitFrame: 267, mv: 970 },
    { hitFrame: 276, mv: 970 },
    { hitFrame: 285, mv: 970 },
    { hitFrame: 294, mv: 970 },
    { hitFrame: 303, mv: 970 },
    { hitFrame: 312, mv: 970 },
    { hitFrame: 321, mv: 970 },
    { hitFrame: 330, mv: 970 },
    { hitFrame: 339, mv: 970 },
    { hitFrame: 348, mv: 970 },
    { hitFrame: 357, mv: 970 },
  ]});

const Liberation = luukAction("Rewritten in Winter's Margins", timed(FRAMES["1510801 AM_Burst01"],
  { cast: Cast.Liberation, endPosition: Position.Midair, type: Type.Basic,
    updateBuffs: () => revokeCurrent(GAVEL_READY) }));

const Intro = luukAction("Before Injection of Dawn", timed(FRAMES["1510701 AM_QTE"], {
  endPosition: Position.Midair, cast: Cast.Intro, ...STRAIN,
  // updateBuffs: () => applyCurrent(DAWNLIT_KEEP, 1), // DAWNLIT_KEEP grants no stat and nothing reads it
}));
const MA2 = luukAction("Scythe: Dissection 2", timed(FRAMES["1510102 AM_Weapon01_Attack02_Start"],
  { cast: Cast.Basic, inputPriority: 1, after: [MA1, Intro], castPosition: Position.Midair }));
const MA2R = luukAction("Scythe: Resection 2", timed(FRAMES["1510111 AM_Weapon02_Attack01"], { input: Input.Jump,
  after: [MA1, Intro], castPosition: Position.Midair, cast: Cast.Basic, ...STRAIN }));
const MA3 = luukAction("Scythe: Dissection 3", timed(FRAMES["1510103 AM_Weapon01_Attack03 ca655b52"],
  { inputPriority: 1, after: [MA2, MA2R], castPosition: Position.Midair, cast: Cast.Basic, ...ARM_AUREOLE }));
const MA3R = luukAction("Scythe: Resection 3", timed(FRAMES["1510112 AM_Weapon02_Attack02"], { input: Input.Jump,
  after: [MA2, MA2R], castPosition: Position.Midair, cast: Cast.Basic, ...STRAIN, ...ARM_AUREOLE }));
const MA4 = luukAction("Such is Light 4 Plunge", timed(FRAMES["1510401 AM_AirAttack_End"],
  { cast: Cast.Basic, inputPriority: 1, castPosition: Position.Midair, after: [MA3, MA3R],
    endPosition: Position.Grounded }));
const MA4Hold = MA4.onInput(Input.BasicHold, { castPosition: Position.Midair });
const Outro = luukAction("Bow to the Last Light", { cast: Cast.Outro, totalFrames: 0, type: Type.Outro,
  bullets: [{ hitFrame: 0, mv: 50000 }],
  updateBuffs: () => applyCurrent(GOLDEN_RULE)
});

const MIDAIR_CYCLE = new Set<Action>([MA1, MA2, MA3, MA2R, MA3R]);

const isAureole = (): boolean => runningAction(Ring) || runningAction(Breach) || runningAction(Glare);

const AUREATE_JUDGE = new Buff({
  name: "Luuk: Aureate Judge",
  updateBuffs: () => {
    if (forte1() <= 0 && !runningAction(Gavel) && !runningAction(IchorDeposit) && !runningAction(TUNE_BREAK)) {
      revokeCurrent(AUREATE_JUDGE);
      return;
    }
    if (isAureole()) addGain({ forte1: -10000 });
  },
  updateDebuffs: () => {
    const hit = currentHit();
    if (hit.forte1 > 0) addGain({ forte1: -hit.forte1 });
    if ((isAureole() || runningAction(Gavel)) && hit.index === 0) addGain({ offtune: 25200 });
  },
  applyStats: () => {
    if (isAureole() || runningAction(Gavel)) addStat(Stat.MulMv, 110);
    if (runningAction(IchorDeposit)) addStat(Stat.MulMv, 110);
  },
});

const ENDNOTES = new Buff({
  name: "Luuk: Endnotes on the Endgame", maxStacks: 3,
  applyStats: () => { if (runningAction(Liberation)) addStat(Stat.MulMv, 25 * frozenStacks()); },
  updateBuffs: () => lostOnSwap(),
  afterAction: () => { if (runningAction(Liberation)) revokeCurrent(ENDNOTES); },
});

const GOLDEN_RULE = new Buff({
  name: "Luuk: Golden Rule",
  updateBuffs: () => {
    if (!casting(Cast.Intro)) return;
    addGain({ forte1: 20000, concerto: 1200 });
    revokeCurrent(GOLDEN_RULE);
  },
});

const UNCAUSED_DIAGNOSIS_ATK = new Buff({
  name: "Inherent: Uncaused Diagnosis",
  duration: 60 * 20,
  stats: [[Stat.BonusAtk, 25]],
});

const DAWNLIT_KEEP = new Buff({ name: "Luuk: Dawnlit Keep", maxStacks: 1 });

const LK_INHERENT_1 = new Inherent({ name: "Inherent: Pulses Under the Snow" });

const LK_INHERENT_2 = new Inherent({
  name: "Inherent: Uncaused Diagnosis",
  hitGlobal: () => {
    if (applied(TUNE_STRAIN_SHIFTING) || runningAction(TUNE_BREAK)) applyCurrent(UNCAUSED_DIAGNOSIS_ATK, 1);
  },
  // late: a teammate's Tune Break Boost can itself come from a `convertStats` (Denia's)
  lateConvertStats: () => {
    if (stacksOfEnemy(TUNE_STRAIN_INTERFERED) > 0)
      addStat(Stat.Amp, Math.min(30, 5 * Math.floor(getStat(Stat.TBB) / 10)));
  },
});

const LUUK_TALENTS = new Talent({
  name: "Luuk: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.CritRate, 8]],
});

const LK_STRAIN_PAYOUT = strainPayout();

export const LUUK_RESONATOR = new Resonator({
  id: 1510,
  body: Body.MaleXL,
  release: 3.15,
  name: "Luuk Herssen",
  talent: LUUK_TALENTS,
  inherent1: LK_INHERENT_1,
  inherent2: LK_INHERENT_2,
  element: Attribute.Spectro,
  weapon: WeaponType.Gauntlets,
  color: "#ddb246",
  actions: [BA1, BA2, BA2.onInput(Input.SwapIn, { castPosition: Position.Grounded }), BA3, BA4, HA, DC, MA1, MA2,
    MA2.onInput(Input.SwapIn, { castPosition: Position.Midair }), MA3, MA2R, MA3R, MA4, MA4Hold, MDC, Skill,
    Ring, Breach, Glare, GoldenImpale, Gavel, Liberation, Intro, Outro, midairBreak(tuneBreak(94, 94, [0, 94], [0, 70],
    [[72, 160000]], { 0: 11, 90: 0 }))],
  maxEnergy: 12500,
  forteScale: [0.01, 1, 1],
  maxForte1: 30000,

  combatStart: () => {
    maxStackIncrease(TUNE_STRAIN_INTERFERED, 1);
    applyCurrent(GOLDEN_RULE, 1);
    applyCurrent(LK_STRAIN_PAYOUT, 1);
    applyEnemy(TUNE_SHIFTABLE, 1);
  },

  updateBuffs: () => {
    if (forte1() >= 30000) applyCurrent(AUREATE_JUDGE, 1);
    if (currentMember().position !== Position.Midair || runningAnyOf(MIDAIR_CYCLE) || runningAction(Ring) ||
      runningAction(Breach)) return;
    for (let p = previousPress(); p; p = p.formOf) {
      if (MIDAIR_CYCLE.has(p)) chainAs(p);
    }
  },

  stats: [
    [Stat.BaseHp, 10300], [Stat.BaseAtk, 462.5], [Stat.BaseDef, 1112.2202],
    [Stat.TBB, 10],
  ],
});

const midAir = (): boolean => runningAction(MA1) || runningAction(MA2) || runningAction(MA3)
  || runningAction(MA2R) || runningAction(MA3R) || runningAction(MA4) || runningAction(Gavel);

const LK_S1 = new Sequence({
  name: "Luuk S1: Gold Kindled in Ash",
  applyStats: () => { if (midAir()) addStat(Stat.DmgBonus, 150); },
});

const LK_S2 = new Sequence({
  name: "Luuk S2: Avalanche Roaring in Eyes",
  applyStats: () => { if (runningAction(Liberation)) addStat(Stat.MulMv, 60); },
  lateConvertStats: () => {
    if (stacksOfEnemy(TUNE_STRAIN_INTERFERED) > 0)
      addStat(Stat.Amp, Math.min(30, 5 * Math.floor(getStat(Stat.TBB) / 10)));
  },
});

const LK_S3 = new Sequence({
  name: "Luuk S3: Spine Tempered by Golden Rain",
  applyStats: () => {
    if (!isHeld(AUREATE_JUDGE)) return;
    if (isAureole() || runningAction(Gavel) || runningAction(IchorDeposit)) addStat(Stat.MulMv, 136);
  },
});

const PULSE_UNDER_RIME = new Buff({ name: "Luuk S4: Pulse Thrumming Under Rime", duration: 60 * 20,
  stats: [[Stat.DmgBonus, 20]] });
const LK_S4 = new Sequence({
  name: "Luuk S4: Pulse Thrumming Under Rime",
  hitGlobal: () => { if (runningAction(TUNE_BREAK)) applyTeam(PULSE_UNDER_RIME, 1); },
});

const LK_S5 = new Sequence({
  name: "Luuk S5: Through the Stillness of Snowstorm",
  applyStats: () => {
    if (runningAction(Intro) || runningAction(Outro)) addStat(Stat.DmgBonus, 80);
    if (runningAction(Skill)) addStat(Stat.MulMv, 50);
  },
});

const DAWN_UNFURLING = new Buff({
  name: "Luuk S6: Dawn Unfurling over Frostlands",
  duration: 60 * 25,
  applyStats: () => {
    // unknown if it stacks with strain?
    if (isAureole() || runningAction(IchorDeposit) || runningAction(Gavel)) addStat(Stat.DamageReduce, -30);
  },
});
const LK_S6 = new Sequence({
  name: "Luuk S6: Dawn Unfurling over Frostlands",
  combatStart: () => maxStackIncrease(TUNE_STRAIN_INTERFERED, 2),
  hitGlobal: () => { if (runningAction(TUNE_BREAK)) applyCurrent(DAWN_UNFURLING, 1); },
  afterAction: () => {
    if (currentCast().bullets.length > 0 && stacksOfEnemy(TUNE_STRAIN_INTERFERED) > 0)
      applyEnemy(TUNE_STRAIN_INTERFERED, 2);
  },
  applyStats: () => {
    if (runningAction(Liberation)) addStat(Stat.DmgBonus, Math.min(120, 40 * stacksOf(ENDNOTES)));
  },
});

const LK_SEQUENCES = [LK_S1, LK_S2, LK_S3, LK_S4, LK_S5, LK_S6];

const MA123 = new ActionGroup([MA1, MA2, MA3], "Scythe: Dissection 123");
const Jump123 = new ActionGroup([MA1, MA2R, MA3R], "Scythe: Resection 123");

const MA23 = new ActionGroup([MA2, MA3]);
const Jump23 = new ActionGroup([MA2R, MA3R]);

const LK_ROTATION = new Rotation([
  Intro, MA23.hit(2, DODGE), Ring, GoldenImpale,
  MA123.hit(2, DODGE), Breach.commit(0, DODGE), GoldenImpale,
  MA123.hit(2, DODGE), Glare, Gavel,
  Liberation, Skill.insta(),
   Outro,
]);

const LK_ROTATION_5LIB = new Rotation([
  START, BA1.insta(), Liberation, Skill, Skill, MA4Hold, SWAP,
  
  Intro, MA23.hit(2, DODGE), Ring, GoldenImpale,
  MA123.hit(2, DODGE), Breach.commit(0, DODGE), GoldenImpale,
  MA123.hit(2, DODGE), Glare, Gavel,
  Liberation, MA123.hit(2, DODGE), Ring.insta(),
  Outro,
]);

export const LUUK = new Loadout({
  id: 15101,
  retired: [15102],
  resonator: LUUK_RESONATOR,
  weapons: [DAYBREAKERS_SPINE, NEW_STD_GAUNTLET, ABYSS_SURGES],
  echoes: new Echoes({
    sets: [
  new EchoLoadout(NEBULOUS_CANNON_MAINSLOT, GILDED_REVELATION_5PC),
],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Spectro3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.Basic, Substat.AtkPct, Substat.FlatAtk,
      Substat.Skill),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.Basic, Substat.AtkPct, Substat.FlatAtk,
      Substat.Skill, Substat.Heavy),
  }),
  rotation: [LK_ROTATION, LK_ROTATION_5LIB],
  sequences: LK_SEQUENCES,
});
