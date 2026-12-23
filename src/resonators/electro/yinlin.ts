import { Stat, Attribute, WeaponType, Type, Subtype, Cast, Input, Node, Scaling, BuffTarget, Position, Body } from "../../engine/def/stats.js";
import { Buff, Debuff, Talent, Inherent, Sequence, matrix } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { coordinatedBuff } from "../../engine/hooks/buffs.js";
import { currentCast, onAction, runningAction, casting, queue, queueQTE, applyCurrent, setStacksSelf, removeStack, applyEnemy, revokeEnemy, revokeCurrent, stacksOfEnemy, isHeld, applyTeam, addGain, addStat, frozenStacks } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { ActionGroup, Action } from "../../engine/def/action.js";
import { ActionField } from "../../engine/def/field.js";
import { LETHEAN_ELEGY, STRINGMASTER } from "../../weapons/rectifier.js";
import { NEW_STD_RECTIFIER, COSMIC_RIPPLES } from "../../weapons/standard.js";
import { AUGMENT } from "../../weapons/battlepass.js";
import { EMPYREAN_ANTHEM_5PC } from "../../echoes/rinascita.js";
import { NM_TEMPEST_MEPHIS_MAINSLOT, HERON_MAINSLOT, MOONLIT_CLOUDS_5PC, NM_TEMPEST_MEPHIS, HERON } from "../../echoes/jinzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { timed } from "../timed.js";
import FRAMES from "../../../import/1302.json" with { type: "json" };

function yinlinAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Electro, scaling: Scaling.Atk, ...def });
}

const BA1 = yinlinAction("Zapstring's Dance 1", timed(FRAMES["1302001 AM_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded }));
const BA2 = yinlinAction("Zapstring's Dance 2", timed(FRAMES["1302002 AM_Attack02"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA1] }));
const BA3 = yinlinAction("Zapstring's Dance 3", timed(FRAMES["1302003 AM_Attack03"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA2] }));
const BA4 = yinlinAction("Zapstring's Dance 4", timed(FRAMES["1302004 AM_Attack04"],
  { cast: Cast.Basic, inputPriority: 1 }));

const HA = yinlinAction("Zapstring's Dance", timed(FRAMES["1302010 AM_XuliAttack01"], { cast: Cast.Heavy }));
const MA = yinlinAction("Zapstring's Dance Plunge", timed(FRAMES["1302060 AM_Airattack_End midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, endPosition: Position.Grounded }));
const DC = yinlinAction("Zapstring's Dance", timed(FRAMES["1302070 AM_LimitAttack"], { cast: Cast.DodgeCounter }));

const LIGHTNING_EXECUTION_READY = new Buff({ name: "Yinlin: Lightning Execution Ready", duration: 60 * 10,
  lostOnSwap: true });

const Skill1 = yinlinAction("Magnetic Roar", timed(FRAMES["1302020 AM_Skill01"], { cast: Cast.Skill, cooldown: 60 * 12,
    updateBuffs: () => {
    setStacksSelf(EXECUTION_MODE, 4);
    applyCurrent(LIGHTNING_EXECUTION_READY, 1);
  } }));
const Skill2 = yinlinAction("Lightning Execution", timed(FRAMES["1302021 AM_Skill02"],
  { cast: Cast.Skill, inputPriority: 1, holds: LIGHTNING_EXECUTION_READY,
  updateBuffs: () => revokeCurrent(LIGHTNING_EXECUTION_READY), cooldown: undefined }));
const ACTION_BLAST = yinlinAction("Skill - Electromagnetic Blast", { node: Node.Skill, type: Type.Skill,
  bullets: [{ hitFrame: 0, mv: 1989, concerto: 500, forte1: 500 }] });

const Liberation = yinlinAction("Thundering Wrath", timed(FRAMES["1302040 AM_Burst01"], { cast: Cast.Liberation,
  cooldown: 60 * 16 }));

const FHA = yinlinAction("Chameleon Cipher", timed(FRAMES["1302013 AM_Attack06"], { cast: Cast.Heavy, inputPriority: 1,
    minForte1: 10000, node: Node.Forte, bullets: [{ hit: 1, updateDebuffs: () => {
        if (stacksOfEnemy(SINNERS_MARK)) {
          revokeEnemy(SINNERS_MARK);
          applyEnemy(PUNISHMENT_MARK, 18);
        }
      } }] }));
const PUNISHMENT_FIELD = new ActionField("Yinlin: Punishment Mark");
const ACTION_JUDGMENT_STRIKE = yinlinAction("Forte - Judgment Strike", { node: Node.Forte, type: Type.Skill,
  subtype: Subtype.Coordinated, bullets: [{ hitFrame: 0, mv: 7864 }], field: PUNISHMENT_FIELD });

const FuriousThunder = yinlinAction("Skill - Furious Thunder (S6)", { node: Node.Skill, type: Type.Skill,
  bullets: [{ hitFrame: 0, mv: 41959 }] });

const Intro = yinlinAction("Raging Storm", timed(FRAMES["1302050 AM_SkillQte"], { cast: Cast.Intro, castEnergy: 800 }));
BA4.setAfter([BA3, Intro]);
const Outro = yinlinAction("Strategist", { cast: Cast.Outro,
  updateBuffs: () => queueQTE(YINLIN_OUTRO)
});

const SINNERS_MARK: Debuff = new Debuff({
  name: "Yinlin: Sinner's Mark",
  updateBuffs: () => { if (currentCast().swapOut && isHeld(YINLIN_RESONATOR)) revokeEnemy(SINNERS_MARK); },
});

const PUNISHMENT_MARK = coordinatedBuff("Yinlin: Punishment Mark", 18, () => YINLIN_RESONATOR, ACTION_JUDGMENT_STRIKE);

const EXECUTION_MODE: Buff = new Buff({
  name: "Yinlin: Execution Mode", maxStacks: 4, duration: 60 * 10,
  updateBuffs: () => {
    if ((casting(Cast.Basic) || casting(Cast.DodgeCounter)) && stacksOfEnemy(SINNERS_MARK)) {
      queue(ACTION_BLAST);
      removeStack(EXECUTION_MODE, 1);
    }
  },
});

const PAIN_IMMERSION = new Buff({
  name: "Inherent: Pain Immersion",
  duration: 60 * 5,
  stats: [[Stat.CritRate, 15]],
});
const YL_INHERENT_1 = new Inherent({
  name: "Inherent: Pain Immersion",
  grants: [{ on: onAction(Skill1), buff: PAIN_IMMERSION }],
});

const DEADLY_FOCUS = new Buff({
  name: "Inherent: Deadly Focus",
  duration: 60 * 4,
  stats: [[Stat.BonusAtk, 10]],
});
const YL_INHERENT_2 = new Inherent({
  name: "Inherent: Deadly Focus",
  applyStats: () => { if (runningAction(Skill2) && stacksOfEnemy(SINNERS_MARK)) addStat(Stat.DmgBonus, 10); },
  afterAction: () => { if (runningAction(Skill2) && stacksOfEnemy(SINNERS_MARK)) applyCurrent(DEADLY_FOCUS, 1); },
});

const YINLIN_OUTRO = new Buff({
  name: "Yinlin: Outro",
  duration: 60 * 14,
  stats: [[Stat.Amp, 20, Attribute.Electro], [Stat.Amp, 25, Type.Liberation]],
  lostOnSwap: true,
});

const YINLIN_TALENTS = new Talent({
  name: "Yinlin: Talents",
  stats: [[Stat.CritRate, 8], [Stat.BonusAtk, 11.9999997]],
});

const YINLIN_MATRIX = matrix("Yinlin", 20, {
  updateBuffs: () => { if (casting(Cast.Liberation)) applyTeam(YINLIN_MATRIX_TEAM); },
});

const YINLIN_RESONATOR = new Resonator({
  id: 1302,
  body: Body.FemaleM,
  release: 1.05,
  name: "Yinlin",
  stats: [[Stat.BaseHp, 11000], [Stat.BaseAtk, 400], [Stat.BaseDef, 1283.331]],
  matrix: YINLIN_MATRIX,
  talent: YINLIN_TALENTS,
  inherent1: YL_INHERENT_1,
  inherent2: YL_INHERENT_2,
  element: Attribute.Electro,
  weapon: WeaponType.Rectifier,
  color: "#a45ee8",
  actions: [BA1, BA2, BA2.onInput(Input.SwapIn, timed(FRAMES["1302002 AM_Attack02"],
    { castPosition: Position.Grounded })), BA3, BA4, HA, MA, MA.swapIn(), DC,
    Skill1, Skill2, Liberation, FHA, Intro, Outro],
  maxEnergy: 12500,
  forteScale: [0.01, 1, 1],
  maxForte1: 10000,

  updateDebuffs: () => {
    if (casting(Cast.Basic) || casting(Cast.DodgeCounter) || casting(Cast.Intro) || runningAction(Liberation)) {
      applyEnemy(SINNERS_MARK, 1);
    }
  },

});

const YL_S1 = new Sequence({
  name: "Yinlin S1: Morality's Crossroads",
  applyStats: () => {
    if (runningAction(Skill1) || runningAction(Skill2)) addStat(Stat.DmgBonus, 70);
  },
});

const YL_S2 = new Sequence({
  name: "Yinlin S2: Ensnarled by Rapport",
  updateDebuffs: () => { if (runningAction(ACTION_BLAST)) addGain({ energy: 500, forte1: 500 }); },
});

const YL_S3 = new Sequence({
  name: "Yinlin S3: Unyielding Verdict",
  applyStats: () => { if (runningAction(ACTION_JUDGMENT_STRIKE)) addStat(Stat.MulMv, 55); },
});

const STEADFAST_CONVICTION = new Buff({ name: "Yinlin S4: Steadfast Conviction", duration: 60 * 12,
  stats: [[Stat.BonusAtk, 20]] });
const YL_S4 = new Sequence({
  name: "Yinlin S4: Steadfast Conviction",
  grants: [{ on: onAction(ACTION_JUDGMENT_STRIKE), buff: STEADFAST_CONVICTION, to: BuffTarget.Team, onHit: true }],
});

const YL_S5 = new Sequence({
  name: "Yinlin S5: Resounding Will",
  applyStats: () => {
    if (!runningAction(Liberation)) return;
    if (stacksOfEnemy(SINNERS_MARK) || stacksOfEnemy(PUNISHMENT_MARK)) addStat(Stat.DmgBonus, 100);
  },
});

const PURSUIT_OF_JUSTICE = new Buff({
  name: "Yinlin S6: Pursuit of Justice", maxStacks: 4, duration: 60 * 30,
  updateDebuffs: () => {
    if (!casting(Cast.Basic) || frozenStacks() <= 0) return;
    removeStack(PURSUIT_OF_JUSTICE, 1);
    queue(FuriousThunder);
  },
});
const YL_S6 = new Sequence({
  name: "Yinlin S6: Pursuit of Justice",
  grants: [{ on: onAction(Liberation), buff: PURSUIT_OF_JUSTICE, stacks: 4 }],
});

const YL_SEQUENCES = [YL_S1, YL_S2, YL_S3, YL_S4, YL_S5, YL_S6];

const BA1234 = new ActionGroup([BA1, BA2, BA3, BA4]);

const YL_ROTATION = new Rotation([
  Intro, Skill1, Liberation, BA1234, Skill2, FHA, NM_TEMPEST_MEPHIS.insta(), HERON.insta(),
  Outro,
]);

const YINLIN_MATRIX_TEAM = new Buff({
  name: "Yinlin: Matrix Buff", duration: 60 * 30,
  stats: [[Stat.DmgBonus, 30, Type.Liberation]],
});

export const YINLIN = new Loadout({
  id: 13021,
  resonator: YINLIN_RESONATOR,
  weapons: [STRINGMASTER, COSMIC_RIPPLES, LETHEAN_ELEGY, NEW_STD_RECTIFIER, AUGMENT],
  echoes: new Echoes({
    sets: [
    new EchoLoadout(NM_TEMPEST_MEPHIS_MAINSLOT, EMPYREAN_ANTHEM_5PC),
    new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC),
  ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Electro3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Skill, Substat.FlatAtk,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Skill, Substat.FlatAtk,
      Substat.Liberation, Substat.Heavy),
  }),
  rotation: YL_ROTATION,
  sequences: YL_SEQUENCES,
});
