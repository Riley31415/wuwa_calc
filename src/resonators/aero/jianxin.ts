import { Rarity, Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { casting, currentHit, onAction, runningAction, queueQTE, applyCurrent, isHeld, revokeCurrent, addGain, addStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { ActionGroup, Action, Cooldown } from "../../engine/def/action.js";
import { HEALS, gainShield } from "../../engine/def/status.js";
import { MARCATO } from "../../weapons/standard.js";
import { HERON_MAINSLOT, MOONLIT_CLOUDS_5PC, HERON } from "../../echoes/jinzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { timed } from "../timed.js";
import FRAMES from "../../../import/1405.json" with { type: "json" };

function jianxinAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Aero, scaling: Scaling.Atk, ...def });
}

const ZHOUTIAN_PROGRESS = new Buff({ name: "Jianxin: Zhoutian Progress" });
const MINOR_ZHOUTIAN = new Buff({ name: "Jianxin: Minor Zhoutian", lostWith: ZHOUTIAN_PROGRESS });
const MAJOR_INNER_ZHOUTIAN = new Buff({ name: "Jianxin: Major Zhoutian (Inner)", lostWith: ZHOUTIAN_PROGRESS });
const SPECIAL_CHI_COUNTER_READY = new Buff({ name: "Jianxin S6: Special Chi Counter Ready", duration: 60 * 5 });

const BA1 = jianxinAction("Fengyiquan 1", timed(FRAMES["1405001 AM_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded }));
const BA2 = jianxinAction("Fengyiquan 2", timed(FRAMES["1405002 AM_Attack02"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA1] }));
const BA2_SWAPIN = BA2.variant(BA2.label, timed(FRAMES["1405021 AM_Switch_Skill"], { input: Input.SwapIn,
  inputPriority: 0, castPosition: Position.Grounded }));
BA2_SWAPIN.formOf = BA2;
const MA = jianxinAction("Fengyiquan Plunge", timed(FRAMES["1405014 AM_AirAttack_End midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, endPosition: Position.Grounded }));
const DC = jianxinAction("Fengyiquan", timed(FRAMES["1405017 AM_Limit_Attack"], { cast: Cast.DodgeCounter }));
const BA3 = jianxinAction("Fengyiquan 3", timed(FRAMES["1405003 AM_Attack03"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA2, DC] }));
const BA4 = jianxinAction("Fengyiquan 4", timed(FRAMES["1405004 AM_Attack04"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA3] }));
const HA = jianxinAction("Fengyiquan", timed(FRAMES["1405005 AM_Attack06"], { cast: Cast.Heavy }));
const BA1234 = new ActionGroup([BA1, BA2, BA3, BA4]);
const BA12 = new ActionGroup([BA1, BA2]);
const CALMING_AIR_CD = new Cooldown({ frames: 60 * 12, charges: () => (isHeld(S2) ? 2 : 1) });
const ChiParry = jianxinAction("Calming Air: Chi Parry", { cast: Cast.Skill, totalFrames: 67, castPriority: 4,
  cooldown: CALMING_AIR_CD, bullets: [{ hitFrame: 32, mv: 25873, energy: 400, offtune: 12240, forte1: 40 }],
  castConcerto: 2200 });
// Chi Parry or Chi Counter is whether she is attacked: only the Parry her rotation casts is valid
// const ChiCounter = jianxinAction("Skill - Calming Air: Chi Counter", { input: Input.Skill, valid: () => false,
// castPriority: 4, cooldown: CALMING_AIR_CD, node: Node.Skill, cast: Cast.Skill, type: Type.Skill, bullets: [{
// hitFrame: 0, mv: 33460, energy: 400, offtune: 5200, forte1: 40 }], castConcerto: 2200 });

const Liberation = jianxinAction("Purification Force Field", timed(FRAMES["1405015 AM_Burst01"],
  { cast: Cast.Liberation, cooldown: 60 * 20 }));

const FHA = jianxinAction("Primordial Chi Spiral", { cast: Cast.Heavy, castStamina: -2000, inputPriority: 1,
  minForte1: 120, totalFrames: 99, animPriority: { 0: 3 }, castPriority: 2, node: Node.Forte, bullets: [
    { hitFrame: 13, mv: 2486, energy: 30, offtune: 2000 },
    { hitFrame: 25, mv: 2486, energy: 30, offtune: 2000 },
    { hitFrame: 38, mv: 2486, energy: 30, offtune: 2000 },
    { hitFrame: 49, mv: 2486, energy: 30, offtune: 2000 },
    { hitFrame: 61, mv: 2486, energy: 30, offtune: 2000 },
    { hitFrame: 73, mv: 2486, energy: 30, offtune: 2000 },
    { hitFrame: 85, mv: 2486, energy: 30, offtune: 2000 },
    { hitFrame: 98, mv: 2486, energy: 30, offtune: 2000 },
  ], castForte1: -120, updateBuffs: () => {
    revokeCurrent(ZHOUTIAN_PROGRESS);
    applyCurrent(ZHOUTIAN_PROGRESS, 1);
  }
});
const MinorShock = jianxinAction("Minor Zhoutian: Shock", { cast: Cast.Heavy, inputPriority: 2, after: [FHA],
  holds: ZHOUTIAN_PROGRESS, totalFrames: 12, animPriority: { 0: 3 }, castPriority: 2, node: Node.Forte,
  bullets: [{ hitFrame: 12, mv: 13917, energy: 200, offtune: 3920 }], castConcerto: 500,
  updateBuffs: () => applyCurrent(MINOR_ZHOUTIAN, 1)
});

// the release before Minor Zhoutian, on its own as Yielding Pull is; disabled, no rotation plays it
// const PushingPunch = jianxinAction("Forte Heavy - Pushing Punch", {
//   input: Input.Auto, after: [FHA], holds: ZHOUTIAN_PROGRESS, totalFrames: 40, castPriority: 3,
//   updateBuffs: () => {
//     revokeCurrent(ZHOUTIAN_PROGRESS);
//     if (isHeld(S6)) applyCurrent(SPECIAL_CHI_COUNTER_READY, 1);
//   },
//   node: Node.Forte, cast: Cast.Heavy, type: Type.Heavy, bullets: [{ hitFrame: 17, mv: 24852, energy: 800, offtune:
//   5280 }], castConcerto: 1000,
//   updateDebuffs: () => {
//     gainShield();
//     applyCurrent(HEALS, 1);
//   },
// });

const ZHOUTIAN_1 = new ActionGroup([FHA], "Primordial Chi Spiral (Zhoutian 1)");

const Intro = jianxinAction("Essence of Tao", timed(FRAMES["1405018 AM_SkillQTE"], { cast: Cast.Intro }));
const Outro = jianxinAction("Transcendence", { cast: Cast.Outro,
  updateBuffs: () => queueQTE(TRANSCENDENCE)
});

const TRANSCENDENCE = new Buff({
  name: "Jianxin: Outro",
  duration: 60 * 14,
  lostOnSwap: true,
  stats: [[Stat.Amp, 38, Type.Liberation]],
});

const S1_BRANCHLET = new Buff({
  name: "Jianxin S1: Verdant Branchlet",
  duration: 60 * 10,
  updateDebuffs: () => { if (casting(Cast.Basic)) addGain({ forte1: currentHit().forte1 }); },
});
const S1 = new Sequence({
  name: "Jianxin S1: Verdant Branchlet",
  grants: [{ on: onAction(Intro), buff: S1_BRANCHLET }],
});
const S2 = new Sequence({ name: "Jianxin S2: Tao Seeker's Journey" });
const S3 = new Sequence({ name: "Jianxin S3: Principles of Wuwei" });

const S4_REFLECTION = new Buff({
  name: "Jianxin S4: Multitide Reflection",
  duration: 60 * 14,
  applyStats: () => { if (runningAction(Liberation)) addStat(Stat.DmgBonus, 80); },
});
const S4 = new Sequence({
  name: "Jianxin S4",
  grants: [{ on: onAction(FHA), buff: S4_REFLECTION }],
});
const S5 = new Sequence({ name: "Jianxin S5" });

const SpecialChiCounter = jianxinAction("Special Chi Counter", timed(FRAMES["1405020 AM_Skill01_3"],
  { cast: Cast.Skill, holds: SPECIAL_CHI_COUNTER_READY, updateBuffs: () => revokeCurrent(SPECIAL_CHI_COUNTER_READY),
  type: Type.Heavy, updateDebuffs: () => gainShield() }));
const S6 = new Sequence({ name: "Jianxin S6" });

const JX_INHERENT_1 = new Inherent({
  name: "Inherent: Formless Release",
  applyStats: () => { if (runningAction(Liberation)) addStat(Stat.DmgBonus, 20); },
});

const JX_INHERENT_2 = new Inherent({ name: "Inherent: Reflection" });

const JIANXIN_TALENTS = new Talent({
  name: "Jianxin: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.CritRate, 8]],
});
const InnerShock = jianxinAction("Major Zhoutian (Inner): Shock", { cast: Cast.Heavy, inputPriority: 4,
  after: [MinorShock], holds: MINOR_ZHOUTIAN, totalFrames: 129, animPriority: { 0: 3 }, castPriority: 2,
  node: Node.Forte, bullets: [
    { hitFrame: 22, mv: 2486, energy: 30, offtune: 2000 },
    { hitFrame: 34, mv: 2486, energy: 30, offtune: 2000 },
    { hitFrame: 47, mv: 2486, energy: 30, offtune: 2000 },
    { hitFrame: 58, mv: 2486, energy: 30, offtune: 2000 },
    { hitFrame: 70, mv: 2486, energy: 30, offtune: 2000 },
    { hitFrame: 82, mv: 2486, energy: 30, offtune: 2000 },
    { hitFrame: 94, mv: 2486, energy: 30, offtune: 2000 },
    { hitFrame: 107, mv: 2486, energy: 30, offtune: 2000 },
    { hitFrame: 129, mv: 37774, energy: 800, offtune: 5120 },
  ], castConcerto: 1800, updateBuffs: () => applyCurrent(MAJOR_INNER_ZHOUTIAN, 1)
});
const YieldingPull = jianxinAction("Yielding Pull", timed(FRAMES["1405009 AM_Attack08_2"],
    { cast: Cast.Heavy, input: Input.Auto, after: [MinorShock, InnerShock], holds: MINOR_ZHOUTIAN,
    updateBuffs: () => revokeCurrent(ZHOUTIAN_PROGRESS), node: Node.Forte, updateDebuffs: () => {
  gainShield();
  applyCurrent(HEALS, 1);
} }));
const OuterShock = jianxinAction("Major Zhoutian (Outer): Shock", { cast: Cast.Heavy, inputPriority: 5,
  after: [InnerShock], holds: MAJOR_INNER_ZHOUTIAN, totalFrames: 62, animPriority: { 0: 3 }, castPriority: 2,
  updateBuffs: () => revokeCurrent(ZHOUTIAN_PROGRESS), node: Node.Forte, bullets: [
    { hitFrame: 21, mv: 2486, energy: 30, offtune: 2000 },
    { hitFrame: 30, mv: 2486, energy: 30, offtune: 2000 },
    { hitFrame: 39, mv: 2486, energy: 30, offtune: 2000 },
    { hitFrame: 62, mv: 51691, energy: 1561, offtune: 7360 },
  ], castConcerto: 2300, updateDebuffs: () => {
    gainShield();
    applyCurrent(HEALS, 1);
  }
});
const ZHOUTIAN_2 = new ActionGroup([FHA, MinorShock, YieldingPull], "Primordial Chi Spiral (Zhoutian 2)");
const ZHOUTIAN_3 = new ActionGroup([FHA, MinorShock, InnerShock, YieldingPull], "Primordial Chi Spiral (Zhoutian 3)");
const ZHOUTIAN_4 = new ActionGroup([FHA, MinorShock, InnerShock, OuterShock], "Primordial Chi Spiral (Zhoutian 4)");

const JIANXIN_RESONATOR = new Resonator({
  id: 1405,
  body: Body.FemaleM,
  release: 1.0,
  name: "Jianxin",
  talent: JIANXIN_TALENTS,
  inherent1: JX_INHERENT_1,
  inherent2: JX_INHERENT_2,
  tier: Rarity.FreeS2,
  element: Attribute.Aero,
  weapon: WeaponType.Gauntlets,
  color: "#9fe0c8",
  actions: [BA1, BA2, BA2_SWAPIN, BA3, BA4, HA, MA, MA.swapIn(), DC, ChiParry, Liberation, FHA, MinorShock,
    InnerShock, OuterShock, YieldingPull, Intro, Outro, SpecialChiCounter],
  maxEnergy: 15000,
  maxForte1: 120,

  stats: [
    [Stat.BaseHp, 14112.5], [Stat.BaseAtk, 337.5], [Stat.BaseDef, 1124.4424],
  ],
});

const JX_ROTATION_S2 = new Rotation([
  Intro, ChiParry, ChiParry, Liberation, ZHOUTIAN_3, HERON.insta(), Outro,
]);

export const JIANXIN = new Loadout({
  id: 14051,
  resonator: JIANXIN_RESONATOR,
  weapons: [MARCATO[4]!],
  echoes: new Echoes({
    sets: [new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.Aero3, Mainstat.ATK3, Mainstat.ATK1),
    substats: substats(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Liberation, Substat.FlatAtk,
      Substat.Skill),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Liberation, Substat.FlatAtk,
      Substat.Skill, Substat.Heavy),
  }),
  rotation: { 2: JX_ROTATION_S2 

},
  sequences: [S1, S2, S3, S4, S5, S6],
});
