import { Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, BuffTarget, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence, matrix } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { onAction, runningAction, forte1, addStat, either, toQTE } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { SWAP, ActionGroup, Action, Cooldown } from "../../engine/def/action.js";
import { START_LAST } from "../../engine/def/markers.js";
import { BLAZING_BRILLIANCE } from "../../weapons/sword.js";
import { EMERALD_OF_GENESIS } from "../../weapons/standard.js";
import { NM_INFERNO_RIDER_MAINSLOT, MOLTEN_RIFT_5PC } from "../../echoes/jinzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { timed } from "../timed.js";
import FRAMES from "../../../import/1205.json" with { type: "json" };

function changliAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Fusion, scaling: Scaling.Atk, ...def });
}

const TRUE_SIGHT = new Buff({
  name: "Changli: True Sight",
  duration: 60 * 12,
});

const BA1 = changliAction("Blazing Enlightenment 1", timed(FRAMES["1205001 AM_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded, lacks: TRUE_SIGHT }));
const BA2 = changliAction("Blazing Enlightenment 2", timed(FRAMES["1205002 AM_Attack02"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA1] }));
const DC = changliAction("Blazing Enlightenment 3", timed(FRAMES["1205013 AM_Attack03_LimitDodge"],
  { cast: Cast.DodgeCounter }));
const HA = changliAction("Blazing Enlightenment", timed(FRAMES["1205006 AM_AttackL"],
  { cast: Cast.Heavy, castPosition: Position.Grounded, endPosition: Position.Midair }));

const MA1 = changliAction("Blazing Enlightenment 1", timed(FRAMES["1205101 AM_AirAttack01"],
  { cast: Cast.Basic, castPosition: Position.Midair, lacks: TRUE_SIGHT }));
const MA2 = changliAction("Blazing Enlightenment 2", timed(FRAMES["1205102 AM_AirAttack02"],
  { cast: Cast.Basic, inputPriority: 1, after: [MA1], castPosition: Position.Midair }));
const MA3 = changliAction("Blazing Enlightenment 3", timed(FRAMES["1205103 AM_AirAttack03"],
  { cast: Cast.Basic, inputPriority: 1, after: [MA2, HA], castPosition: Position.Midair }));
const MA4 = changliAction("Blazing Enlightenment 4", timed(FRAMES["1205104 AM_AirAttack04"],
  { cast: Cast.Basic, inputPriority: 1, after: [MA3], castPosition: Position.Midair,
  bullets: [{ hit: 1, atHit: { gives: [TRUE_SIGHT] } }] }));
const MHA = changliAction("Blazing Enlightenment (Mid-Air)", timed(FRAMES["1205105 AM_AirAttack_End midair"],
  { cast: Cast.Heavy, castPosition: Position.Midair, endPosition: Position.Grounded }));
const BA3 = changliAction("Blazing Enlightenment 3", timed(FRAMES["1205003 AM_Attack03"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA2, MHA] }));
const BA4 = changliAction("Blazing Enlightenment 4", timed(FRAMES["1205004 AM_Attack04"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA3], bullets: [{ hitFrame: 23, element: null, type: null,
  subtype: null, atHit: { gives: [TRUE_SIGHT] } }] }));

const SBA = changliAction("True Sight: Conquest", timed(FRAMES["1205005 AM_Attack04_1"],
  { cast: Cast.Basic, inputPriority: 2, castPosition: Position.Grounded, holds: TRUE_SIGHT, node: Node.Skill,
  type: Type.Skill, bullets: [{ at: "forte1" }] }));
const SMA = changliAction("True Sight: Charge", timed(FRAMES["1205106 AM_AirAttack05"],
  { cast: Cast.Basic, input: Input.Jump, endPosition: Position.Midair, holds: TRUE_SIGHT, node: Node.Skill,
  type: Type.Skill, bullets: [{ at: "forte1" }] }));
const SMA_AIR = SMA.variant(SMA.label, timed(FRAMES["1205106 AM_AirAttack05"], { input: Input.Basic, inputPriority: 2,
  castPosition: Position.Midair, holds: TRUE_SIGHT, endPosition: undefined, bullets: [{ at: "forte1" }] }));

const Skill = changliAction("Tripartite Flames", timed([FRAMES["1205201 AM_Skill01_Start"],
  FRAMES["1205201 AM_Skill01_End"]], { cast: Cast.Skill, cooldown: new Cooldown({ frames: 60 * 12, charges: 2 }),
  bullets: [{ hitFrame: 47, element: null, type: null, subtype: null, atHit: { gives: [TRUE_SIGHT] } }] }));

const FlamingSacrifice = changliAction("Flaming Sacrifice", timed(FRAMES["1205402 AM_Burst02"],
  { cast: Cast.Heavy, inputPriority: 1, castPosition: Position.Grounded, minForte1: 4, node: Node.Forte,
  type: Type.Skill, castForte1: -4 }));

const Liberation = changliAction("Radiance of Fealty", timed(FRAMES["1205401 AM_Burst01"], { cast: Cast.Liberation,
  atCast: { gives: [() => FIERY_FEATHER] }, bullets: [{ at: "forte1" }] }));

const Intro = changliAction("Obedience of Rules", timed(FRAMES["1205301 AM_QTE"],
  { cast: Cast.Intro, endPosition: Position.Midair, bullets: [{ hit: 1, atHit: { gives: [TRUE_SIGHT] } }] }));
const Outro = changliAction("Strategy of Duality", { cast: Cast.Outro, endSkill: 0,
  atCast: { gives: [toQTE(() => CHANGLI_OUTRO)] }
});

const CH_INHERENT_1 = new Inherent({
  name: "Inherent: Secret Strategist",
  applyStats: () => {
    if (runningAction(SBA) || runningAction(SMA) || runningAction(SMA_AIR)) addStat(Stat.DmgBonus, 5 * forte1(),
      Attribute.Fusion);
  },
});

const CH_INHERENT_2 = new Inherent({
  name: "Inherent: Sweeping Force",
  stats: [[Stat.DmgBonus, 20, Attribute.Fusion], [Stat.DefPen, 15]], when: onAction(FlamingSacrifice, Liberation),
});

const FIERY_FEATHER = new Buff({
  name: "Changli: Fiery Feather",
  duration: 60 * 10,
  stats: [[Stat.BonusAtk, 25]], when: onAction(FlamingSacrifice),
  lostAfter: onAction(FlamingSacrifice),
});

const CHANGLI_OUTRO: Buff = new Buff({
  name: "Changli: Outro",
  duration: 60 * 10,
  stats: [[Stat.Amp, 20, Attribute.Fusion], [Stat.Amp, 25, Type.Liberation]],
  lostOnSwap: true,
});

const tripartite = (): boolean => runningAction(Skill) || runningAction(SBA) || runningAction(SMA) ||
  runningAction(SMA_AIR);

const CH_S1 = new Sequence({
  name: "Changli S1: Hidden Thoughts",
  stats: [[Stat.DmgBonus, 10]], when: either(tripartite, onAction(FlamingSacrifice)),
});

const PURSUIT_OF_DESIRES = new Buff({
  name: "Changli S2: Pursuit of Desires",
  duration: 60 * 8,
  stats: [[Stat.CritRate, 25]],
});
const CH_S2 = new Sequence({
  name: "Changli S2: Pursuit of Desires",
  atCast: { when: onAction(SBA, SMA, SMA_AIR, Liberation), gives: [PURSUIT_OF_DESIRES] },
});

const CH_S3 = new Sequence({
  name: "Changli S3: Learned Secrets",
  stats: [[Stat.DmgBonus, 80]], when: onAction(Liberation),
});

const POLISHED_WORDS = new Buff({
  name: "Changli S4: Polished Words",
  duration: 60 * 30,
  stats: [[Stat.BonusAtk, 20]],
});
const CH_S4 = new Sequence({
  name: "Changli S4: Polished Words",
  grants: [{ on: onAction(Intro), buff: POLISHED_WORDS, to: BuffTarget.Team }],
});

const CH_S5 = new Sequence({
  name: "Changli S5: Sacrificed Gains",
  stats: [[Stat.MulMv, 50], [Stat.DmgBonus, 50]], when: onAction(FlamingSacrifice),
});

const CH_S6 = new Sequence({
  name: "Changli S6: Realized Plans",
  stats: [[Stat.DefPen, 40]], when: either(tripartite, onAction(FlamingSacrifice), onAction(Liberation)),
});

const CHANGLI_TALENTS = new Talent({
  name: "Changli: Talents",
  stats: [[Stat.CritRate, 8], [Stat.BonusAtk, 11.9999997]],
});

const CHANGLI_RESONATOR = new Resonator({
  id: 1205,
  body: Body.FemaleXL,
  release: 1.15,
  name: "Changli",
  stats: [[Stat.BaseHp, 10387.5], [Stat.BaseAtk, 462.5], [Stat.BaseDef, 1099.998]],
  matrix: matrix("Changli", 25),
  talent: CHANGLI_TALENTS,
  inherent1: CH_INHERENT_1,
  inherent2: CH_INHERENT_2,
  element: Attribute.Fusion,
  weapon: WeaponType.Sword,
  color: "#f38b68",
  actions: [BA1, BA2, BA2.onInput(Input.SwapIn, timed(FRAMES["1205002 AM_Attack02"],
    { castPosition: Position.Grounded })), BA3, BA4, DC, HA, MA1,
    MA1.swapIn(), MA2, MA3, MA4, MHA, SBA, SBA.swapIn(), SMA,
    SMA_AIR, SMA_AIR.swapIn(), Skill, FlamingSacrifice, Liberation, Intro, Outro],
  maxEnergy: 12500,
  maxForte1: 4,

  atCast: { when: onAction(SBA, SMA, SMA_AIR), takes: [TRUE_SIGHT] },

});

const BA1234 = new ActionGroup([BA1, BA2, BA3, BA4]);
const BA34 = new ActionGroup([BA3, BA4]);

const CH_ROTATION = new Rotation([
  START_LAST, BA1.insta(), Skill.hit(1), Liberation, FlamingSacrifice.hit(1), SWAP,

  Intro, SMA,
  MHA, BA34, SBA,
  Skill, SBA,
  Skill, SBA, // cance?
  FlamingSacrifice,
  Liberation, FlamingSacrifice,
  Outro,
]);

export const CHANGLI = new Loadout({
  id: 12051,
  resonator: CHANGLI_RESONATOR,
  sequences: [CH_S1, CH_S2, CH_S3, CH_S4, CH_S5, CH_S6],
  weapons: [BLAZING_BRILLIANCE, EMERALD_OF_GENESIS],
  echoes: new Echoes({
    sets: [new EchoLoadout(NM_INFERNO_RIDER_MAINSLOT, MOLTEN_RIFT_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Fusion3, Mainstat.ATK1),
    substats: substats(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Skill, Substat.FlatAtk,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Skill, Substat.FlatAtk,
      Substat.Liberation, Substat.Basic),
  }),
    rotation: CH_ROTATION,
});
