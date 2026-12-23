import { Stat, Attribute, WeaponType, Type, Subtype, Cast, Node, Scaling, Position, Body, Input } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence, matrix } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { onAction, runningAction, casting, triggeredAction, isActive, onCast, queueOn, queueQTE, applyCurrent, revokeCurrent, isHeld, removeStack, applyTeam, forte1, addGain, addStat, frozenStacks } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { DODGE, SWAP, Action, Cooldown } from "../../engine/def/action.js";
import { START_LAST } from "../../engine/def/markers.js";
import { ActionField } from "../../engine/def/field.js";
import { VERDANT_SUMMIT } from "../../weapons/broadblade.js";
import { NEW_STD_BRAUDBLADE, LUSTROUS_RAZOR } from "../../weapons/standard.js";
import { AUTUMNTRACE, AUREATE_ZENITH } from "../../weapons/battlepass.js";
import { NM_FEILIAN_BERINGAL_MAINSLOT, SIERRA_GALE_5PC, NM_FEILIAN_BERINGAL } from "../../echoes/jinzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { NM_KELPIE_MAINSLOT, WINDWARD_5PC } from "../../echoes/rinascita.js";
import { CARTETHYIA_RESONATOR } from "./cartethyia.js";
import { CIACCONA_RESONATOR } from "./ciaccona.js";
import { ROVER_AERO_RESONATOR } from "./rover_aero.js";
import { timedAs } from "../timed.js";
import FRAMES from "../../../import/1404.json" with { type: "json" };

const timed = timedAs({ forte1: null, forte2: "forte1" });

function jiyanAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Aero, scaling: Scaling.Atk, ...def });
}

const HA = jiyanAction("Lone Lance", timed(FRAMES["1404100 AM_attack6"],
  { cast: Cast.Heavy, bullets: [{ hit: 1, forte1: 2 }, { hit: 2, forte1: 2 }, { hit: 3, forte1: 2 },
  { hit: 4, forte1: 2 }, { hit: 5, forte1: 2 }, { hit: 6, forte1: 2 }] }));
const HA3 = jiyanAction("Abyssal Slash", { cast: Cast.Heavy, after: [HA], totalFrames: 37, castPriority: 2,
  bullets: [{ hitFrame: 22, mv: 8171, energy: 102, concerto: 205, offtune: 3288, forte1: 2 }] });

const MA = jiyanAction("Lone Lance Plunge", timed(FRAMES["1404007 AM_AirAttack02_End01 midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, endPosition: Position.Grounded }));
const MA2 = jiyanAction("Lone Lance Plunge (Follow-Up)", timed(FRAMES["1404008 AM_AirAttack02_End02"],
  { cast: Cast.Basic, after: [MA] }));
const DC = jiyanAction("Lone Lance", timed(FRAMES["1404407 AM_attack4_LimitDodge"], { cast: Cast.DodgeCounter }));

const QINGLOONG_MODE = new Buff({ duration: 60 * 10 });

const BA1 = jiyanAction("Lone Lance 1", timed(FRAMES["1404001 AM_attack1"],
  { cast: Cast.Basic, castPosition: Position.Grounded, lacks: QINGLOONG_MODE }));
const BA2 = jiyanAction("Lone Lance 2", timed(FRAMES["1404002 AM_attack2"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA1] }));
const BA2_SWAPIN = BA2.variant(BA2.label, timed(FRAMES["1404901 AM_SwitchSkill"], { input: Input.SwapIn,
  inputPriority: 0, castPosition: Position.Grounded }));
BA2_SWAPIN.formOf = BA2;
const BA3 = jiyanAction("Lone Lance 3", timed(FRAMES["1404003 AM_attack3"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA2] }));
const BA4 = jiyanAction("Lone Lance 4", timed(FRAMES["1404004 AM_attack4"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA3] }));
const BA5 = jiyanAction("Lone Lance 5", timed(FRAMES["1404005 AM_attack5"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA4, DC] }));
const WINDQUELLER_BOUGHT = new Buff({});

const SKILL_CD = new Cooldown({ frames: 60 * 7, charges: () => (isHeld(JY_S1) ? 2 : 1) });
const Skill = jiyanAction("Windqueller", timed(FRAMES["1404200 AM_Skill01"], { cast: Cast.Skill, cooldown: SKILL_CD,
    updateBuffs: () => {
    if (isHeld(QINGLOONG_MODE)) return;
    const cost = isHeld(JY_S1) ? 15 : 30;
    if (forte1() < cost) return;
    addGain({ forte1: -cost });
    applyCurrent(WINDQUELLER_BOUGHT, 1);
  }, applyStats: () => {
    if (isHeld(QINGLOONG_MODE) || isHeld(WINDQUELLER_BOUGHT)) addStat(Stat.DmgBonus, 20);
  }, afterAction: () => revokeCurrent(WINDQUELLER_BOUGHT) }));
const MA3 = jiyanAction("Banner of Triumph", timed(FRAMES["1404006 AM_AirAttack01_Start"],
  { cast: Cast.Basic, after: [Skill], castPosition: Position.Midair }));
const MA3_SWAPIN = MA3.onInput(Input.SwapIn, timed(FRAMES["1404902 AM_AirAttack01_Start"],
  { castPosition: Position.Midair }));

const LIBERATION_CD = new Cooldown({ frames: 60 * 16 });
const Liberation = jiyanAction("Emerald Storm: Prelude", timed(FRAMES["1404300 AM_BurstStart"], { cast: Cast.Liberation,
  cooldown: LIBERATION_CD, updateBuffs: () => applyCurrent(QINGLOONG_MODE, 1) }));
const Finale = jiyanAction("Emerald Storm: Finale", timed(FRAMES["1404304 AM_Burst_Attack04"], { cast: Cast.Liberation,
  inputPriority: 1, minForte1: 30, cooldown: LIBERATION_CD, type: Type.Heavy,
  updateBuffs: () => applyCurrent(QINGLOONG_MODE, 1), bullets: [{ at: "forte2" }] }));

const Lance1 = jiyanAction("Lance of Qingloong 1", timed(FRAMES["1404301 AM_Burst_NewAttack03"],
  { cast: Cast.Heavy, inputPriority: 1, castPosition: Position.Grounded, holds: QINGLOONG_MODE,
  node: Node.Liberation }));
const Lance2 = jiyanAction("Lance of Qingloong 2", timed(FRAMES["1404302 AM_Burst_NewAttack01"],
  { cast: Cast.Heavy, inputPriority: 2, after: [Lance1], holds: QINGLOONG_MODE, node: Node.Liberation }));
const Lance3 = jiyanAction("Lance of Qingloong 3", timed(FRAMES["1404303 AM_Burst_NewAttack02"],
  { cast: Cast.Heavy, inputPriority: 2, after: [Lance2], holds: QINGLOONG_MODE, node: Node.Liberation }));

const Intro = jiyanAction("Tactical Strike", timed(FRAMES["1404601 AM_SkillQTE"], { cast: Cast.Intro }));
const Outro = jiyanAction("Discipline", {
  cast: Cast.Outro,
  // Queued once per charge
  updateBuffs: () => { queueQTE(JIYAN_OUTRO); queueQTE(JIYAN_OUTRO); },
});
const DISCIPLINE_FIELD = new ActionField("Jiyan: Discipline");
const ACTION_OUTRO_COORD = jiyanAction("Outro - Discipline (Coordinated Lance)",
  { type: Type.Outro, subtype: Subtype.Coordinated, bullets: [{ hitFrame: 0, mv: 31340 }], field: DISCIPLINE_FIELD });

const HEAVENLY_BALANCE = new Buff({
  name: "Inherent: Heavenly Balance",
  duration: 60 * 15,
  stats: [[Stat.BonusAtk, 10]],
});
const JY_INHERENT_1 = new Inherent({
  name: "Inherent: Heavenly Balance",
  grants: [{ on: onCast(Cast.Intro), buff: HEAVENLY_BALANCE }],
});

const TEMPEST_TAMING = new Buff({
  name: "Inherent: Tempest Taming",
  duration: 60 * 8,
  stats: [[Stat.CritDmg, 12]],
});
const JY_INHERENT_2 = new Inherent({
  name: "Inherent: Tempest Taming",
  afterAction: () => { if (!triggeredAction() && isActive()) applyCurrent(TEMPEST_TAMING, 1); },
});

const JIYAN_OUTRO: Buff = new Buff({
  field: DISCIPLINE_FIELD,
  name: "Jiyan: Outro", maxStacks: 2, duration: 60 * 8,
  updateBuffs: () => {
    if (casting(Cast.Heavy)) { queueOn(JIYAN_RESONATOR, ACTION_OUTRO_COORD); removeStack(JIYAN_OUTRO, 1); }
  },
});

const JIYAN_TALENTS = new Talent({
  name: "Jiyan: Talents",
  stats: [[Stat.CritRate, 8], [Stat.BonusAtk, 11.9999997]],
});

const JIYAN_RESONATOR = new Resonator({
  id: 1404,
  body: Body.MaleXL,
  release: 1.0,
  name: "Jiyan",
  matrix: matrix("Jiyan", 25),
  talent: JIYAN_TALENTS,
  inherent1: JY_INHERENT_1,
  inherent2: JY_INHERENT_2,
  element: Attribute.Aero,
  weapon: WeaponType.Broadblade,
  color: "#4fc98f",
  actions: [BA1, BA2, BA2_SWAPIN, BA3, BA4, BA5, HA, HA3, MA, MA2, MA3, MA3_SWAPIN, DC, Skill, Liberation,
    Finale, Lance1, Lance2, Lance3, Intro, Outro],
  maxEnergy: 12500,
  maxForte1: 60,

  stats: [[Stat.BaseHp, 10487.5], [Stat.BaseAtk, 437.5], [Stat.BaseDef, 1185.5534]],
});

const JY_S1 = new Sequence({ name: "Jiyan S1: Benevolence" });

const VERSATILITY = new Buff({
  name: "Jiyan S2: Versatility",
  duration: 60 * 15,
  stats: [[Stat.BonusAtk, 28]],
});
const JY_S2 = new Sequence({
  name: "Jiyan S2: Versatility",
  updateBuffs: () => { if (runningAction(Intro)) addGain({ forte1: 30 }); },
  grants: [{ on: onAction(Intro), buff: VERSATILITY }],
});

const SPECTATION = new Buff({
  name: "Jiyan S3: Spectation",
  duration: 60 * 8,
  stats: [[Stat.CritRate, 16], [Stat.CritDmg, 32]],
});
const JY_S3 = new Sequence({
  name: "Jiyan S3: Spectation",
  updateBuffs: () => {
    if (runningAction(Skill) || runningAction(Liberation) || runningAction(Finale) || runningAction(Intro))
      applyCurrent(SPECTATION, 1);
  },
});

const PRUDENCE = new Buff({
  name: "Jiyan S4: Prudence",
  duration: 60 * 30,
  stats: [[Stat.DmgBonus, 25, Type.Heavy]],
});
const JY_S4 = new Sequence({
  name: "Jiyan S4: Prudence",
  updateBuffs: () => { if (runningAction(Liberation) || runningAction(Finale)) applyTeam(PRUDENCE, 1); },
});

const RESOLUTION = new Buff({
  name: "Jiyan S5: Resolution", maxStacks: 15, duration: 60 * 8,
  stats: [[Stat.BonusAtk, 3]], perStack: true,
});
const JY_S5 = new Sequence({
  name: "Jiyan S5: Resolution",
  applyStats: () => { if (runningAction(ACTION_OUTRO_COORD)) addStat(Stat.MulMv, 120); },
  updateBuffs: () => { if (runningAction(Intro)) applyCurrent(RESOLUTION, 15); },
  afterAction: () => {
    if (!runningAction(Intro) && !triggeredAction() && isActive()) applyCurrent(RESOLUTION, 1);
  },
});

const MOMENTUM = new Buff({
  name: "Jiyan S6: Momentum", maxStacks: 2,
  applyStats: () => { if (runningAction(Finale)) addStat(Stat.MulMv, 120 * frozenStacks()); },
  afterAction: () => { if (runningAction(Finale)) revokeCurrent(MOMENTUM); },
});
const JY_S6 = new Sequence({
  name: "Jiyan S6: Fortitude",
  updateBuffs: () => {
    if (casting(Cast.Heavy) || runningAction(Intro) || runningAction(Skill)) applyCurrent(MOMENTUM, 1);
  },
});

const JY_SEQUENCES = [JY_S1, JY_S2, JY_S3, JY_S4, JY_S5, JY_S6];

const JY_ROTATION = new Rotation([
  START_LAST, BA1.insta(), Skill.insta(), SWAP,

  Intro, NM_FEILIAN_BERINGAL,
  Finale,
  Lance1, Skill,
  Lance1.commit(0, DODGE),
  Lance1.commit(0, DODGE),
  Lance1.commit(0, DODGE),
  Lance1.commit(0, DODGE),
  Lance1.commit(0, DODGE),
  Lance1,
  Skill.insta(), Outro,
]);

const JY_ROTATION_S6 = new Rotation([
  START_LAST, BA1.insta(), Skill.insta(), SWAP,

  Intro, NM_FEILIAN_BERINGAL,
  Finale,
  Lance1, Skill,
  Lance1.commit(0, DODGE),
  Lance1.commit(0, DODGE),
  Lance1.commit(0, DODGE),
  Lance1.commit(0, DODGE),
  Lance1.commit(0, DODGE),
  Lance1,
  Skill.insta(), Outro,
]);

export const JIYAN = new Loadout({
  id: 14041,
  resonator: JIYAN_RESONATOR,
  weapons: [VERDANT_SUMMIT, NEW_STD_BRAUDBLADE, LUSTROUS_RAZOR, AUTUMNTRACE, AUREATE_ZENITH],
  echoes: new Echoes({
    sets: [new EchoLoadout(NM_FEILIAN_BERINGAL_MAINSLOT, SIERRA_GALE_5PC),
      new EchoLoadout(NM_KELPIE_MAINSLOT, WINDWARD_5PC).requires(CARTETHYIA_RESONATOR, CIACCONA_RESONATOR,
        ROVER_AERO_RESONATOR),],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Aero3, Mainstat.ATK1),
    substats: substats(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Heavy, Substat.FlatAtk,
      Substat.Skill),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Heavy, Substat.FlatAtk,
      Substat.Skill, Substat.Basic),
  }),
  rotation: { 0: JY_ROTATION, 6: JY_ROTATION_S6 },
  sequences: JY_SEQUENCES,
});
