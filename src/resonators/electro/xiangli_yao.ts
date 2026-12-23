import { Stat, Attribute, WeaponType, Type, Cast, Input, Node, Scaling, BuffTarget, Position, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence, matrix } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { onAction, runningAction, casting, onCast, runningAnyOf, queueOn, queueQTE, queue, applyCurrent, removeStack, setStacksSelf, addStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { ActionGroup, Action } from "../../engine/def/action.js";
import { ActionField } from "../../engine/def/field.js";
import { IUNO_SIG, VERITYS_HANDLE } from "../../weapons/gauntlet.js";
import { ABYSS_SURGES, NEW_STD_GAUNTLET } from "../../weapons/standard.js";
import { STONARD, AETHER_STRIKE } from "../../weapons/battlepass.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { NM_MEPHIS_MAINSLOT, VOID_THUNDER_5PC, NM_MEPHIS } from "../../echoes/jinzhou.js";
import { timed } from "../timed.js";
import FRAMES from "../../../import/1305.json" with { type: "json" };

const INTUITION = new Buff({ name: "Xiangli Yao: Intuition", maxStacks: 3, duration: 60 * 24 });

function xlyAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Electro, scaling: Scaling.Atk, ...def });
}

const BA1 = xlyAction("Probe 1", timed(FRAMES["1305001 AM_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded, lacks: INTUITION }));
const BA2 = xlyAction("Probe 2", timed(FRAMES["1305002 AM_Attack02"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA1] }));
const BA3 = xlyAction("Probe 3", timed(FRAMES["1305003 AM_Attack03"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA2] }));
const BA4 = xlyAction("Probe 4", timed(FRAMES["1305004 AM_Attack04"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA3] }));
const BA5 = xlyAction("Probe 5", timed(FRAMES["1305005 AM_Attack05"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA4] }));

const HA = xlyAction("Probe", timed(FRAMES["1305021 AM_Attack11"], { cast: Cast.Heavy }));
const MA = xlyAction("Probe Plunge", timed(FRAMES["1305043 AM_AirAttack_End midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, endPosition: Position.Grounded }));
const DC = xlyAction("Probe", timed(FRAMES["1305020 AM_Attack05_LimitDodge"], { cast: Cast.DodgeCounter }));

const Skill = xlyAction("Deduction", timed(FRAMES["1305051 AM_Skill01_Ground"],
  { cast: Cast.Skill, cooldown: 60 * 5 }));
const FSkill = xlyAction("Decipher", timed(FRAMES["1305052 AM_Skill02_Air"],
  { cast: Cast.Skill, endPosition: Position.Midair, minForte1: 100, node: Node.Forte, type: Type.Liberation }));

const Liberation = xlyAction("Cogitation Model", timed(FRAMES["1305061 AM_Burst01"], { cast: Cast.Liberation,
  cooldown: 60 * 25, updateBuffs: () => setStacksSelf(INTUITION, 3) }));

const UBA1 = xlyAction("Pivot: Impale 1", timed(FRAMES["1305011 AM_Attack03_Pro"],
  { cast: Cast.Basic, castPosition: Position.Grounded, holds: INTUITION, node: Node.Liberation,
  bullets: [{ hit: 1, forte2: 1 }] }));
const UBA2 = xlyAction("Pivot: Impale 2", timed(FRAMES["1305012 AM_Attack04_Pro"], { cast: Cast.Basic, inputPriority: 1,
  after: [UBA1], holds: INTUITION, node: Node.Liberation }));
const UBA3 = xlyAction("Pivot: Impale 3", timed(FRAMES["1305013 AM_Attack05_Pro"], { cast: Cast.Basic, inputPriority: 1,
  after: [UBA2], holds: INTUITION, node: Node.Liberation, bullets: [{ hit: 2, forte2: 2 }] }));
const USkill = xlyAction("Divergence", timed(FRAMES["1305031 AM_Attack12"],
  { cast: Cast.Skill, endPosition: Position.Midair, inputPriority: 1, holds: INTUITION, cooldown: 60 * 7,
  node: Node.Liberation }));

const UForte = xlyAction("Law of Reigns", timed(FRAMES["1305053 AM_Skill02_Ground_Spec"],
  { cast: Cast.Skill, inputPriority: 2, minForte2: 5, holds: INTUITION, node: Node.Forte, type: Type.Liberation,
  updateBuffs: () => removeStack(INTUITION, 1) }));
const FBA = xlyAction("Revamp", timed([FRAMES["1305044 AM_AirAttack_Start_Pro"],
  FRAMES["1305044 AM_AirAttack_End_Pro midair"]], { cast: Cast.Basic, inputPriority: 1, after: [FSkill, USkill],
  castPosition: Position.Midair, endPosition: Position.Grounded, node: Node.Forte, type: Type.Liberation,
  bullets: [{ hit: 6, forte2: 3 }] }));

const ConvolutionMatrices = xlyAction("Forte Skill - Convolution Matrices (S1)",
  { node: Node.Forte, type: Type.Liberation, bullets: [{ hitFrame: 0, mv: 5106 * 6 }] });

const Intro = xlyAction("Principle", timed(FRAMES["1305081 AM_SkillQTE"], { cast: Cast.Intro }));
const Outro = xlyAction("Chain Rule", {
  cast: Cast.Outro,
  // Queued once per charge
  updateBuffs: () => { queueQTE(XLY_OUTRO); queueQTE(XLY_OUTRO); queueQTE(XLY_OUTRO); },
});
const CHAIN_RULE_FIELD = new ActionField("Xiangli Yao: Chain Rule");
const ACTION_OUTRO_COORD = xlyAction("Outro - Chain Rule (Laser)",
  { type: Type.Outro, bullets: [{ hitFrame: 0, mv: 23763 }], field: CHAIN_RULE_FIELD });

const KNOWING = new Buff({
  name: "Inherent: Knowing", maxStacks: 4, duration: 60 * 8,
  stats: [[Stat.DmgBonus, 5, Attribute.Electro]], perStack: true,
});
const XLY_INHERENT_1 = new Inherent({
  name: "Inherent: Knowing",
  grants: [{ on: onCast(Cast.Skill), buff: KNOWING }],
});

const XLY_INHERENT_2 = new Inherent({ name: "Inherent: Focus" });

const XLY_OUTRO: Buff = new Buff({
  field: CHAIN_RULE_FIELD,
  name: "Xiangli Yao: Outro", maxStacks: 3, duration: 60 * 8,
  updateBuffs: () => {
    if (casting(Cast.Basic)) { queueOn(XIANGLI_YAO_RESONATOR, ACTION_OUTRO_COORD); removeStack(XLY_OUTRO, 1); }
  },
});

const XLY_TALENTS = new Talent({
  name: "Xiangli Yao: Talents",
  stats: [[Stat.CritDmg, 16], [Stat.BonusAtk, 11.9999997]],
});

const XIANGLI_YAO_RESONATOR = new Resonator({
  id: 1305,
  body: Body.MaleM,
  release: 1.25,
  name: "Xiangli Yao",
  matrix: matrix("Xiangli Yao", 25),
  talent: XLY_TALENTS,
  inherent1: XLY_INHERENT_1,
  inherent2: XLY_INHERENT_2,
  element: Attribute.Electro,
  weapon: WeaponType.Gauntlets,
  color: "#6b74e8",
  actions: [BA1, BA2, BA2.onInput(Input.SwapIn, timed(FRAMES["1305002 AM_Attack02"], { castPosition: Position.Grounded,
    lacks: INTUITION })), BA3, BA4, BA5,
    HA, MA, MA.swapIn(), DC, Skill, FSkill, Liberation, UBA1,
    UBA1.swapIn(), UBA2, UBA3, USkill, UForte, FBA, Intro, Outro],
  maxEnergy: 12500,
  maxForte1: 100,
  maxForte2: 5,

  stats: [[Stat.BaseHp, 10625], [Stat.BaseAtk, 425], [Stat.BaseDef, 1222.22]],
});

const XLY_S1 = new Sequence({
  name: "Xiangli Yao S1: Prodigy of Protégés",
  updateBuffs: () => { if (runningAction(UForte)) queue(ConvolutionMatrices); },
});

const TRACES_OF_PREDECESSORS = new Buff({
  name: "Xiangli Yao S2: Traces of Predecessors",
  duration: 60 * 8,
  stats: [[Stat.CritDmg, 30]],
});
const XLY_S2 = new Sequence({
  name: "Xiangli Yao S2: Traces of Predecessors",
  updateBuffs: () => {
    if (casting(Cast.Skill) || runningAction(Liberation)) applyCurrent(TRACES_OF_PREDECESSORS, 1);
  },
});

const RUINS_OF_ANCIENT = new Buff({
  name: "Xiangli Yao S3: Ruins of Ancient", maxStacks: 5, duration: 60 * 24,
  applyStats: () => { if (runningAnyOf(RUINS_PAYS)) addStat(Stat.DmgBonus, 63); },
  afterAction: () => { if (runningAnyOf(RUINS_PAYS)) removeStack(RUINS_OF_ANCIENT, 1); },
});
const RUINS_PAYS = new Set<Action>([FSkill, Skill, USkill, UForte]);
const XLY_S3 = new Sequence({
  name: "Xiangli Yao S3: Ruins of Ancient",
  grants: [{ on: onAction(Liberation), buff: RUINS_OF_ANCIENT, stacks: 5 }],
});

const VESSEL_OF_REBIRTH = new Buff({
  name: "Xiangli Yao S4: Vessel of Rebirth",
  duration: 60 * 30,
  stats: [[Stat.DmgBonus, 25, Type.Liberation]],
});
const XLY_S4 = new Sequence({
  name: "Xiangli Yao S4: Vessel of Rebirth",
  grants: [{ on: onAction(Liberation), buff: VESSEL_OF_REBIRTH, to: BuffTarget.Team }],
});

const XLY_S5 = new Sequence({
  name: "Xiangli Yao S5: End of Stars",
  applyStats: () => {
    if (runningAction(ACTION_OUTRO_COORD)) addStat(Stat.MulMv, 222);
    if (runningAction(Liberation)) addStat(Stat.MulMv, 100);
  },
});

const XLY_S6 = new Sequence({
  name: "Xiangli Yao S6: Solace of the Ordinary",
  applyStats: () => {
    if (runningAction(UForte) || runningAction(ConvolutionMatrices)) addStat(Stat.MulMv, 76);
  },
});

const XLY_SEQUENCES = [XLY_S1, XLY_S2, XLY_S3, XLY_S4, XLY_S5, XLY_S6];

const UBA123 = new ActionGroup([UBA1, UBA2, UBA3]);

const XLY_ROTATION = new Rotation([
  Intro,
  Liberation,
  USkill, FBA, UForte,
  UBA123, UForte,
  USkill, FBA, UForte,
  NM_MEPHIS.insta(), Outro,
]);

export const XIANGLI_YAO = new Loadout({
  id: 13051,
  resonator: XIANGLI_YAO_RESONATOR,
  weapons: [IUNO_SIG, NEW_STD_GAUNTLET, VERITYS_HANDLE, ABYSS_SURGES, STONARD, AETHER_STRIKE],
  echoes: new Echoes({
    sets: [new EchoLoadout(NM_MEPHIS_MAINSLOT, VOID_THUNDER_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Electro3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Liberation, Substat.FlatAtk,
      Substat.Skill),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Liberation, Substat.FlatAtk,
      Substat.Skill, Substat.Basic),
  }),
  rotation: XLY_ROTATION,
  sequences: XLY_SEQUENCES,
});
