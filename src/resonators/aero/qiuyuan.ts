import { Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { casting, dropCast, currentCast, onAction, runningAction, isActive, currentTeam, runningBullet, chainAs, queueQTE, queue, applyCurrent, applyTeam, revokeCurrent, isHeld, forte1, addGain, addStatAs, addStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { DODGE, ActionGroup, Action, Cooldown } from "../../engine/def/action.js";
import { SWAPIN } from "../../engine/def/markers.js";
import { EMERALD_SENTENCE } from "../../weapons/sword.js";
import { EMERALD_OF_GENESIS } from "../../weapons/standard.js";
import { LUMINGLOSS } from "../../weapons/battlepass.js";
import { REJUV_2PC, HERON_MAINSLOT, MOONLIT_CLOUDS_5PC, MOONLIT_CLOUDS_2PC, SIERRA_GALE_2PC, BELL_BORNE_GEOCHELONE_MAINSLOT, HERON, BELL_BORNE_GEOCHELONE, FALLACY, FALLACY_MAINSLOT } from "../../echoes/jinzhou.js";
import { LAW_OF_HARMONY_3PC, FENRICO_MAINSLOT, FENRICO } from "../../echoes/septimont.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { timed } from "../timed.js";
import FRAMES from "../../../import/1411.json" with { type: "json" };

function qiuyuanAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Aero, scaling: Scaling.Atk, ...def });
}

const INKSPLASH = new Buff({ name: "Qiuyuan: Inksplash of Mind", duration: 60 * 8 });

const STRAW_CAPE = new Buff({
  name: "Qiuyuan S3: Straw Cape in Drizzly Rain",
  updateBuffs: () => {
    if (runningAction(FHA1) || runningAction(FHA2) || runningAction(FHA3)) addGain({ concerto: 3000 });
  },
  applyStats: () => {
    if (runningBullet(FHA1, -1) || runningBullet(FHA2, -1) || runningBullet(FHA3, -1)) addStat(Stat.AddMv, 60000);
  },
});

const QY_S3 = new Sequence({
  name: "Qiuyuan S3: O Blade, I, Who Save No More",
  applyStats: () => { if (runningAction(Liberation)) addStat(Stat.AddMv, 50000); },
});

const BA1 = qiuyuanAction("Inkwash 1", timed(FRAMES["1411001 AM_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded }));
const BA2 = qiuyuanAction("Inkwash 2", timed(FRAMES["1411002 AM_Attack02"], { cast: Cast.Basic, inputPriority: 2,
  after: [BA1] }));
const BA3 = qiuyuanAction("Inkwash 3", timed(FRAMES["1411003 AM_Attack03"], { cast: Cast.Basic, inputPriority: 2,
  after: [BA2], bullets: [{ at: "forte1" }] }));

const HA = qiuyuanAction("Inkwash", timed(FRAMES["1411100 AM_Attack_Hold"], { cast: Cast.Heavy }));

const MA = qiuyuanAction("Inkwash Plunge", timed(FRAMES["1411010 AM_AirAttack_End midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, endPosition: Position.Grounded }));
const EBA1 = qiuyuanAction("Thus Spoke the Blade: Inkwash 1", timed(FRAMES["1411020 AM_EX_Attack01"],
  { cast: Cast.Basic, inputPriority: 1, minForte1: 200, castPosition: Position.Grounded, type: Type.Heavy }));
const EBA2 = qiuyuanAction("Thus Spoke the Blade: Inkwash 2", timed(FRAMES["1411030 AM_EX_Attack02"],
  { cast: Cast.Basic, inputPriority: 2, after: [EBA1], minForte1: 200, type: Type.Heavy }));

const SKILL_CD = new Cooldown({ frames: 60 * 14 });
const Skill = qiuyuanAction("Through the Groves", timed(FRAMES["1411200 AM_Skill04"],
  { cast: Cast.Skill, cooldown: SKILL_CD, type: Type.Echo }));
const SkillHold = qiuyuanAction("Undaunted Wayfarer (Hold)", timed(FRAMES["1411210 AM_EX_Skill01_Hit"],
  { cast: Cast.Skill, input: Input.SkillHold, cooldown: SKILL_CD, type: Type.Echo }));

const Liberation = qiuyuanAction("Sundering Strike", timed(FRAMES["1411300 AM_Burst01"], { cast: Cast.Liberation,
  cooldown: 60 * 25, type: Type.Echo, updateBuffs: () => applyTeam(SUNDERING_STRIKE, 1) }));

const Intro = qiuyuanAction("Attack the Must-Defend", timed(FRAMES["1411400 AM_SkillQte"],
  { cast: Cast.Intro, type: Type.Heavy }));
const EBA3 = qiuyuanAction("Thus Spoke the Blade: Inkwash 3", timed(FRAMES["1411040 AM_EX_Attack03"],
  { cast: Cast.Basic, inputPriority: 2, after: [EBA2, Intro], type: Type.Heavy, bullets: [{ at: "forte1" }] }));
const EBA4 = qiuyuanAction("Thus Spoke the Blade: Inkwash 4", timed(FRAMES["1411050 AM_EX_Attack04"],
  { cast: Cast.Basic, inputPriority: 2, after: [EBA3, HA], type: Type.Heavy }));
const Outro = qiuyuanAction("Strike Before Ready", timed(FRAMES["1411601 AM_EX_SkillQte"],
  { cast: Cast.Outro, type: Type.Echo, updateBuffs: () => queueQTE(QIUYUAN_OUTRO) }));

const StrawCape = qiuyuanAction("Straw Cape in Drizzly Rain (S3)", timed(FRAMES["1411280 AM_EX_Skill01_Qianghua"],
    { cast: Cast.Skill, cooldown: 60 * 20, inputPriority: 1, minConcerto: 10000, holds: QY_S3, lacks: INKSPLASH,
    type: Type.Echo, updateBuffs: () => {
    revokeCurrent(QUIETUDE_WITHIN);
    applyCurrent(STRAW_CAPE, 1);
    chainAs(EBA2);
  } }));
const OutroS3 = qiuyuanAction("Sheath Fallen, New Shoots Revealed (S3)",
    timed(FRAMES["1411601 AM_EX_SkillQte 0502f6de"], { cast: Cast.Outro, inputPriority: 1, holds: STRAW_CAPE,
    type: Type.Echo, updateBuffs: () => {
  queueQTE(QIUYUAN_OUTRO);
  revokeCurrent(STRAW_CAPE);
} }));
const InksplashExit = qiuyuanAction("Forte - Inksplash of Mind (S6)", { node: Node.Forte, type: Type.Echo,
  bullets: [{ hitFrame: 0, mv: 60000 }] });

const BLADE_ECHO = {
  updateGlobal: () => { if (isHeld(BLADE_ECHO_SPENT)) dropCast(Cast.Echo); },
  afterAction: () => { if (runningAction(FHA3)) applyCurrent(BLADE_ECHO_SPENT, 1); },
};

const FHA1 = qiuyuanAction("Thus Spoke the Blade: To Teach", timed(FRAMES["1411110 AM_EX_Attack_Hold_01"],
  { inputPriority: 1, holds: INKSPLASH, node: Node.Forte, cast: Cast.Heavy, subcast: Cast.Echo, ...BLADE_ECHO }));
const FHA2 = qiuyuanAction("Thus Spoke the Blade: To Save", timed(FRAMES["1411120 AM_EX_Attack_Hold_02_2"],
  { inputPriority: 2, after: [FHA1], holds: INKSPLASH, node: Node.Forte, cast: Cast.Heavy, subcast: Cast.Echo,
  ...BLADE_ECHO }));
const FHA3 = qiuyuanAction("Thus Spoke the Blade: To Sacrifice", timed(FRAMES["1411130 AM_EX_Attack_Hold_03"],
  { inputPriority: 2, after: [FHA2], holds: INKSPLASH, updateBuffs: () => revokeCurrent(INKSPLASH), node: Node.Forte,
  cast: Cast.Heavy, subcast: Cast.Echo, ...BLADE_ECHO, bullets: [{ hit: 1, concerto: 701 }] }));

const BLADE_ECHO_SPENT = new Buff({});

const FLOWING_PANACEA = new Buff({
  name: "Qiuyuan: Flowing Panacea",
  duration: 60 * 20,
  stats: [[Stat.BonusAtk, 10]],
});

const BAMBOO_SHADE = new Buff({
  name: "Qiuyuan: Bamboo's Shade",
  duration: 60 * 30,
  applyStats: () => {
    if (!isActive()) return;
    addStat(Stat.DmgBonus, 30, Type.Echo);
    if (currentTeam().slots.find((m) => m.resonator === QIUYUAN_RESONATOR)?.isHeld(QY_S2)) {
      addStatAs(QY_S2, Stat.Amp, 30, Type.Echo);
    }
  },
});

const QUIETUDE_WITHIN = new Buff({
  name: "Inherent: Quietude Within", duration: 60 * 10,
  display: () => "Inherent: Quietude Within",
  lostOnSwap: true,
  updateBuffs: () => {
    if (runningAction(FHA3)) addGain({ concerto: 3000 });
  },
  applyStats: () => {
    if (runningAction(FHA1) || runningAction(FHA2) || runningAction(FHA3)) addStat(Stat.DamageReduce, -50);
  },
});

const SUNDERING_STRIKE = new Buff({
  name: "Qiuyuan: Sundering Strike",
  duration: 60 * 30,
  applyStats: () => { if (isActive()) addStat(Stat.CritDmg, 30); },
});

const QIUYUAN_OUTRO = new Buff({
  name: "Qiuyuan: Outro",
  duration: 60 * 14,
  stats: [[Stat.Amp, 50, Type.Echo]],
  lostOnSwap: true,
});

const QY_INHERENT_2 = new Inherent({
  name: "Inherent: Drink Away Woes Age-Old",
  grants: [{ on: () => currentCast().castForte[0]! > 0, buff: FLOWING_PANACEA }],
});

const QY_INHERENT_1 = new Inherent({
  name: "Inherent: Quietude Within",
  updateBuffs: () => {
    const soliloquy = forte1() + currentCast().castForte[0]!;
    if (forte1() < 600 && soliloquy >= 600 && !isHeld(STRAW_CAPE)) applyCurrent(QUIETUDE_WITHIN, 1);
  },
});

const QIUYUAN_TALENTS = new Talent({
  name: "Qiuyuan: Talents",
  stats: [[Stat.CritRate, 8], [Stat.BonusAtk, 11.9999997]],
});

const QIUYUAN_RESONATOR = new Resonator({
  id: 1411,
  body: Body.MaleXL,
  release: 2.75,
  name: "Qiuyuan",
  stats: [[Stat.BaseHp, 12237.5], [Stat.BaseAtk, 375], [Stat.BaseDef, 1197.7756]],
  talent: QIUYUAN_TALENTS,
  inherent1: QY_INHERENT_1,
  inherent2: QY_INHERENT_2,
  element: Attribute.Aero,
  weapon: WeaponType.Sword,
  color: "#4fae6b",
  actions: [BA1, BA1.swapIn(), BA2, BA3, MA, MA.swapIn(), HA, EBA1, EBA1.swapIn(), EBA2, EBA3, EBA4, Skill, SkillHold,
    Liberation, Intro,
    Outro, StrawCape, OutroS3, FHA1, FHA2, FHA3],
  maxEnergy: 12500,
  maxForte1: 600,
  updateDebuffs: () => {
    if (isHeld(BLADE_ECHO_SPENT) && (runningAction(FHA1) || runningAction(FHA2) || runningAction(FHA3)))
      dropCast(Cast.Echo);
  },
  updateBuffs: () => {
    if (casting(Cast.Intro)) revokeCurrent(BLADE_ECHO_SPENT);
    const soliloquy = forte1() + currentCast().castForte[0]!;
    if (soliloquy >= 400) applyTeam(BAMBOO_SHADE, 1);
    if (forte1() < 600 && soliloquy >= 600) applyCurrent(INKSPLASH, 1);
  },

});

const QY_S1 = new Sequence({ name: "Qiuyuan S1: Sword Sheathed, Mind Unclouded", stats: [[Stat.CritRate, 20]] });

const QY_S2 = new Sequence({ name: "Qiuyuan S2: O Blade, I, Who Teach No More" });

const QY_S4 = new Sequence({ name: "Qiuyuan S4: O Blade, I, Who Sacrifice No More", stats: [[Stat.BonusAtk, 20]] });

const QY_S5 = new Sequence({ name: "Qiuyuan S5: O Blade, I, Who Await to be Wielded",
  stats: [[Stat.DefIgnore, 15]] });

const THUS_I_SPOKE = new Buff({
  name: "Qiuyuan S6: Thus I Heard, Thus I Saw, Thus I Spoke",
  duration: 60 * 6,
  stats: [[Stat.CritDmg, 100]], lostOnSwap: true,
});
const QY_S6 = new Sequence({
  name: "Qiuyuan S6: Thus I Heard, Thus I Saw, Thus I Spoke",
  updateBuffs: () => {
    if (runningAction(FHA3) && isActive()) queue(InksplashExit);
  },
  grants: [{ on: onAction(StrawCape), buff: THUS_I_SPOKE }],
});

const QY_SEQUENCES = [QY_S1, QY_S2, QY_S3, QY_S4, QY_S5, QY_S6];

const FHA123 = new ActionGroup([FHA1, FHA2, FHA3], "Thus Spoke the Blade: Heavy 123");

const EBA12 = new ActionGroup([EBA1, EBA2]);
const EBA34 = new ActionGroup([EBA3, EBA4]);

const QY_ROTATION = new Rotation([

  SWAPIN, BA1,
  HA, EBA4,
  FENRICO, HERON.insta(DODGE), BELL_BORNE_GEOCHELONE, FALLACY,
  Liberation, HA, EBA4.commit(0, DODGE),
  EBA12.insta(DODGE), EBA12.insta(),
  FHA123,
  Outro,

  /* 
  Intro,SkillHold.instant(),
  FENRICO, HERON.instant(), DODGE, BELL_BORNE_GEOCHELONE, FALLACY,
  Liberation,  EBA12.instant(),
  FHA123,
  */

  Intro, EBA34,
  FENRICO, HERON.insta(DODGE), BELL_BORNE_GEOCHELONE, FALLACY,
  Liberation, SkillHold,
  FHA123,
  Outro,
]);

const QY_ROTATION_MDPS = new Rotation([
  Intro, EBA34, FENRICO, HERON, BELL_BORNE_GEOCHELONE, FALLACY, SkillHold,
  FHA123,
  HA, EBA4, Liberation, HA, EBA4.commit(0, DODGE),
  EBA12.insta(DODGE), EBA12.insta(),
  FHA123,
  Outro,
]);

const QY_ROTATION_MDPS_S3 = new Rotation([
  Intro, EBA34, FENRICO, HERON, BELL_BORNE_GEOCHELONE, FALLACY, SkillHold,
  FHA123, Liberation,
  StrawCape, EBA34,
  FHA123,
  OutroS3,
]);

export const QIUYUAN = new Loadout({
  id: 14111,
  minCritRate: 65,
  resonator: QIUYUAN_RESONATOR,
  weapons: [EMERALD_SENTENCE, EMERALD_OF_GENESIS, LUMINGLOSS],
  echoes: new Echoes({
    sets: [
    new EchoLoadout(FENRICO_MAINSLOT, LAW_OF_HARMONY_3PC, SIERRA_GALE_2PC),
    
    new EchoLoadout(HERON_MAINSLOT, LAW_OF_HARMONY_3PC, MOONLIT_CLOUDS_2PC),
    new EchoLoadout(BELL_BORNE_GEOCHELONE_MAINSLOT, LAW_OF_HARMONY_3PC, MOONLIT_CLOUDS_2PC),
    new EchoLoadout(FALLACY_MAINSLOT, LAW_OF_HARMONY_3PC, REJUV_2PC),

    new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC),
    new EchoLoadout(BELL_BORNE_GEOCHELONE_MAINSLOT, MOONLIT_CLOUDS_5PC),
  ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Aero3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Heavy, Substat.FlatAtk,
      Substat.Basic),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Heavy, Substat.FlatAtk,
      Substat.Basic, Substat.Liberation),
  }),
  rotation: QY_ROTATION,
  sequences: QY_SEQUENCES,
});

export const QIUYUAN_MDPS = new Loadout({
  id: 14112,
  minCritRate: 65,
  resonator: QIUYUAN_RESONATOR,
  weapons: [EMERALD_SENTENCE, EMERALD_OF_GENESIS, LUMINGLOSS],
  echoes: new Echoes({
    sets: [
    new EchoLoadout(FENRICO_MAINSLOT, LAW_OF_HARMONY_3PC, SIERRA_GALE_2PC),
  ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Aero3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Heavy, Substat.FlatAtk,
      Substat.Basic),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Heavy, Substat.FlatAtk,
      Substat.Basic, Substat.Liberation),
  }),
  rotation: { //0: QY_ROTATION_MDPS,
     3: QY_ROTATION_MDPS_S3 },
  sequences: QY_SEQUENCES,
});
