import { Rarity, Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { runningAction, runningAnyOf, queueQTE, applyCurrent, isHeld, stacksOf, revokeCurrent, addGain, addStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { Action, ActionGroup } from "../../engine/def/action.js";
import { SWAPIN } from "../../engine/def/markers.js";
import { HEALS, gainShield } from "../../engine/def/status.js";
import { DISCORD, LUSTROUS_RAZOR } from "../../weapons/standard.js";
import { HERON_MAINSLOT, MOONLIT_CLOUDS_5PC, HERON } from "../../echoes/jinzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { timed } from "../timed.js";
import FRAMES from "../../../import/1601.json" with { type: "json" };

function taoqiAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Havoc, scaling: Scaling.Atk, ...def });
}

const BA1 = taoqiAction("Concealed Edge 1", timed(FRAMES["1601001 AM_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded }));
const BA2 = taoqiAction("Concealed Edge 2", timed(FRAMES["1601002 AM_Attack02"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA1] }));
const BA2_SWAPIN = BA2.onInput(Input.SwapIn, timed(FRAMES["1601002 AM_Attack02"], { castPosition: Position.Grounded }));
const BA3 = taoqiAction("Concealed Edge 3", timed(FRAMES["1601003 AM_Attack03"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA2] }));
const BA4 = taoqiAction("Concealed Edge 4", timed(FRAMES["1601004 AM_Attack04"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA3], bullets: [{ hit: 1, updateDebuffs: () => convertShields() }] }));
const MA = taoqiAction("Concealed Edge", timed(FRAMES["1601005 AM_AirAttack_End midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, endPosition: Position.Grounded }));
const DC = taoqiAction("Concealed Edge", timed(FRAMES["1601022 AM_LimitAttack"], { cast: Cast.DodgeCounter }));

const HA = taoqiAction("Concealed Edge", timed(FRAMES["1601011 AM_Skill01_End"],
  { cast: Cast.Heavy, castStamina: -3000 }));
// never valid: it answers an enemy attack, and none is modelled
// const Parry = taoqiAction("Heavy - Strategic Parry", { input: Input.BasicHold, valid: () => false, totalFrames: 61,
// animPriority: { 0: 5, 30: 2 }, castPriority: 5, node: Node.Normal, cast: Cast.Heavy, type: Type.Basic, bullets: [
//     { hitFrame: 4, mv: 7870, energy: 346, concerto: 500, updateDebuffs: () => heavylifting() },
//   ]});

const counterHit = (): void => {
  gainShield();
  if (isHeld(TQ_S5)) addGain({ energy: 2000 });
};

const Skill = taoqiAction("Fortified Defense", timed(FRAMES["1601030 AM_Skill02"],
    { cast: Cast.Skill, cooldown: 60 * 15, updateBuffs: () => {
  applyCurrent(ROCKSTEADY, 3);
}, bullets: [{ hit: 1, updateDebuffs: () => applyCurrent(HEALS, 1) }] }));

const Liberation = taoqiAction("Unmovable", timed(FRAMES["1601040 AM_Burst01"], {
  // the drop to 2 at 124 is left out: it let a dodge cut this inside its time stop (untested)
  animPriority: { 0: 10 }, cooldown: 60 * 16, cast: Cast.Liberation, scaling: Scaling.Def }));

const Intro = taoqiAction("Defense Formation", timed(FRAMES["1601061 AM_SkillQte"], { cast: Cast.Intro }));

const Outro = taoqiAction("Iron Will", { cast: Cast.Outro, totalFrames: 0,
  updateBuffs: () => queueQTE(IRON_WILL)
});

const shieldLife = (): number => (isHeld(TQ_S3) ? 60 * 30 : 60 * 12);
const ROCKSTEADY = new Buff({
  name: "Taoqi: Rocksteady Shield", maxStacks: 3, duration: () => shieldLife(),
  // a frame early: once the duration runs out there are no shields left to convert
  tick: { every: () => shieldLife() - 1, fire: (n) => { if (n === 1) convertShields(); } },
});
function convertShields(): void {
  const n = stacksOf(ROCKSTEADY);
  if (!n) return;
  addGain({ forte1: n });
  revokeCurrent(ROCKSTEADY);
}

const IRON_WILL = new Buff({
  name: "Taoqi: Outro",
  duration: 60 * 14,
  stats: [[Stat.Amp, 38, Type.Skill]],
  lostOnSwap: true,
});

const TQ_INHERENT_1 = new Inherent({
  name: "Inherent: Steadfast Protection",
  applyStats: () => { if (isHeld(ROCKSTEADY)) addStat(Stat.BonusDef, 15); },
});
const TQ_INHERENT_2 = new Inherent({ name: "Inherent: Unyielding" });

const TQ_S1 = new Sequence({ name: "Taoqi S1: Essense of Tranquility" });
const TQ_S2 = new Sequence({
  name: "Taoqi S2: Silent Strength",
  applyStats: () => {
    if (!runningAction(Liberation)) return;
    addStat(Stat.CritRate, 20);
    addStat(Stat.CritDmg, 20);
  },
});
const TQ_S3 = new Sequence({ name: "Taoqi S3: Keen-eyed Observer" });
const TQ_S4 = new Sequence({ name: "Taoqi S4: Heavylifting Duty" });
const HEAVYLIFTING = new Buff({ name: "Taoqi S4: Heavylifting Duty", duration: 60 * 5, stats: [[Stat.BonusDef, 50]] });
const HEAVYLIFTING_CD = new Buff({ duration: 60 * 15 });
function heavylifting(): void {
  if (!isHeld(TQ_S4) || isHeld(HEAVYLIFTING_CD)) return;
  applyCurrent(HEAVYLIFTING, 1);
  applyCurrent(HEAVYLIFTING_CD, 1);
}
const TQ_S5 = new Sequence({
  name: "Taoqi S5: Benevolent Guardian",
  applyStats: () => { if (runningAnyOf(COUNTERS)) addStat(Stat.DmgBonus, 50); },
});
const TC1 = taoqiAction("Timed Counters 1", timed(FRAMES["1601025 AM_Skill04_1"], { cast: Cast.Basic, inputPriority: 1,
  after: [Intro], minForte1: 1, node: Node.Forte, bullets: [{ hit: 1, updateDebuffs: counterHit }] }));
const TC2 = taoqiAction("Timed Counters 2", timed(FRAMES["1601026 AM_Skill04_2"], { cast: Cast.Basic, inputPriority: 1,
  after: [TC1], minForte1: 1, node: Node.Forte, bullets: [{ hit: 1, updateDebuffs: counterHit }] }));
const TC3 = taoqiAction("Timed Counters 3", timed(FRAMES["1601027 AM_Skill04_3"], { cast: Cast.Basic, inputPriority: 1,
  after: [TC2], minForte1: 1, node: Node.Forte, bullets: [{ hit: 1, updateDebuffs: counterHit }] }));
const COUNTERS = new Set<Action>([TC1, TC2, TC3]);
const TQ_S6 = new Sequence({
  name: "Taoqi S6: Defender of Peace",
  applyStats: () => {
    if (!isHeld(ROCKSTEADY)) return;
    addStat(Stat.DmgBonus, 40, Type.Basic);
    addStat(Stat.DmgBonus, 40, Type.Heavy);
  },
});

const TAOQI_TALENTS = new Talent({
  name: "Taoqi: Talents",
  stats: [[Stat.DmgBonus, 12, Attribute.Havoc], [Stat.BonusDef, 15.2]],
});

export const TAOQI_RESONATOR = new Resonator({
  id: 1601,
  body: Body.FemaleM,
  release: 1.0,
  name: "Taoqi",
  stats: [[Stat.BaseHp, 8950], [Stat.BaseAtk, 225], [Stat.BaseDef, 1564.4416]],
  talent: TAOQI_TALENTS,
  inherent1: TQ_INHERENT_1,
  inherent2: TQ_INHERENT_2,
  element: Attribute.Havoc,
  weapon: WeaponType.Broadblade,
  color: "#c97d90",
  actions: [BA1, BA2, BA2_SWAPIN, BA3, BA4, MA, MA.swapIn(), DC, HA, TC1, TC2, TC3, Skill, Liberation, Intro, Outro],
  maxEnergy: 12500,
  maxForte1: 3,
  tier: Rarity.FreeS6,
});

const BA1234 = new ActionGroup([BA1, BA2, BA3, BA4]);
const TC123 = new ActionGroup([TC1, TC2, TC3]);

const BA123 = new ActionGroup([BA1, BA2, BA3]);

const TQ_ROTATION = new Rotation([
  SWAPIN, Skill, BA1234, BA123, Liberation, BA1234, HERON.insta(), Outro,

  Intro, TC123, Skill, BA1234, Liberation, BA1, HERON.insta(), Outro,
]);

export const TAOQI = new Loadout({
  id: 16011,
  resonator: TAOQI_RESONATOR,
  weapons: [DISCORD, LUSTROUS_RAZOR],
  echoes: new Echoes({
    sets: [new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Havoc3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Liberation, Substat.Basic,
      Substat.FlatAtk),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Liberation, Substat.Basic,
      Substat.FlatAtk, Substat.Skill),
  }),
  rotation: TQ_ROTATION,
  sequences: [TQ_S1, TQ_S2, TQ_S3, TQ_S4, TQ_S5, TQ_S6],
});

void [HA, DC];
