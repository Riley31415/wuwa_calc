import { Rarity, Stat, Attribute, WeaponType, Type, Subtype, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { coordinatedBuff } from "../../engine/hooks/buffs.js";
import { casting, runningAction, currentTeam, queue, applyCurrent, applyTeam, isHeld, stacksOfTeam, addBuff, revokeTeam, addGain, forte1, addStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { Action, ActionGroup, SUCCESSFUL_DODGE, withForward } from "../../engine/def/action.js";
import { plainDodge } from "../../engine/def/body.js";
import { SWAPIN } from "../../engine/def/markers.js";
import { ActionField } from "../../engine/def/field.js";
import type { BulletDef } from "../../engine/def/actiondef.js";
import { HEALS, heal } from "../../engine/def/status.js";
import { VARIATION } from "../../weapons/standard.js";
import { REJUV_5PC, FALLACY_MAINSLOT, FALLACY } from "../../echoes/jinzhou.js";
import { mainstats, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { SPACETREK_EXPLORER, SPACETREK_EXPLORER_MAINSLOT, STARRY_RADIANCE_5PC } from "../../echoes/lahairoi.js";
import { FORMRENDER, FORMRENDER_MAINSLOT, TINGED_YEARNING_5PC } from "../../echoes/mengzhou.js";
import { JINGRAN_RESONATOR } from "../fusion/jingran.js";
import { JINHSI_RESONATOR } from "../spectro/jinhsi.js";
import { SUOMING_RESONATOR } from "../electro/suoming.js";
import { HSIN_RESONATOR } from "../electro/hsin.js";
import { STELLAR_SYMPHONY } from "../../weapons/rectifier.js";

function baizhiAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Glacio, scaling: Scaling.Atk, ...def });
}
const healAt = (frame: number, also?: () => void): BulletDef =>
  ({ hitFrame: frame, element: null, type: null, subtype: null, updateDebuffs: () => {
    applyCurrent(HEALS, 1);
    also?.();
  } });

const BA1 = baizhiAction("Destined Promise 1", { cast: Cast.Basic, castPosition: Position.Grounded, animFrames: 30,
  animPriority: { 0: 2 }, bullets: [
    { hitFrame: 12, mv: 6548, energy: 102, concerto: 385, offtune: 10200, forte1: 1 },
  ]});
const BA2 = baizhiAction("Destined Promise 2", { cast: Cast.Basic, inputPriority: 1, after: [BA1], animFrames: 43,
  animPriority: { 0: 2 }, bullets: [
    { hitFrame: 16, mv: 7857, energy: 123, concerto: 463, offtune: 12400, forte1: 1 },
  ]});
const BA3 = baizhiAction("Destined Promise 3", { cast: Cast.Basic, inputPriority: 1, after: [BA2], animFrames: 42,
  animPriority: { 0: 2 }, bullets: [
    { hitFrame: 4, mv: 1310, energy: 20, concerto: 77, offtune: 2058 },
    { hitFrame: 6, mv: 1310, energy: 20, concerto: 77, offtune: 2058 },
    { hitFrame: 9, mv: 1310, energy: 20, concerto: 77, offtune: 2058 },
    { hitFrame: 12, mv: 1310, energy: 20, concerto: 77, offtune: 2058 },
    { hitFrame: 14, mv: 1310, energy: 20, concerto: 77, offtune: 2058 },
    { hitFrame: 17, mv: 1310, energy: 20, concerto: 77, offtune: 2058 },
    { hitFrame: 18, mv: 1310, energy: 20, concerto: 77, offtune: 2058, forte1: 1 },
  ]});
const BA4 = baizhiAction("Destined Promise 4", { cast: Cast.Basic, inputPriority: 1, after: [BA3], animFrames: 45,
  animPriority: { 0: 2 }, bullets: [
    { hitFrame: 16, mv: 7857, energy: 123, concerto: 463, offtune: 12400, forte1: 1 },
  ]});
const SwapInBasic = baizhiAction("Destined Promise (Swap-In)", { cast: Cast.Basic, input: Input.SwapIn,
  castPosition: Position.Grounded, animFrames: 84, animPriority: { 0: 4, 14: 6, 62: 4 }, castPriority: 4, bullets: [
    { hitFrame: 25, mv: 11032, energy: 173, concerto: 650, offtune: 17400 },
  ]});
const MA = baizhiAction("Destined Promise", { cast: Cast.Basic, castStamina: -3000, castPosition: Position.Midair,
  endPosition: Position.Grounded, animFrames: 60, animPriority: { 0: 4 }, castPriority: 4, bullets: [
    { hitFrame: 13, mv: 7889, energy: 41, concerto: 100, offtune: 12400 },
  ]});
const MA_SWAPIN = MA.onInput(Input.SwapIn, { castPosition: Position.Midair, animFrames: 92, animPriority: { 0: 4,
  1: 6 },
  bullets: [{ hitFrame: 38, mv: 7889, energy: 41, concerto: 100, offtune: 12400 }] });
const SuccessfulDodge = plainDodge(Body.FemaleXL).variant("", { inputPriority: 0,
  animFrames: 15, animPriority: { 0: 9 }, castPriority: 9 });
SuccessfulDodge.formOf = SUCCESSFUL_DODGE;
const SuccessfulDodgeF = withForward(SuccessfulDodge, plainDodge(Body.FemaleXL, true).variant(
  "Forward", { inputPriority: 0, animFrames: 13, animPriority: { 0: 9 }, castPriority: 9 }));
const DC = baizhiAction("Destined Promise", { cast: Cast.DodgeCounter,
  animFrames: 55, animPriority: { 0: 8, 46: 4 }, castPriority: 8, bullets: [
    { hitFrame: 16, mv: 17865, energy: 280, concerto: 603, offtune: 16080 },
  ]});

const CONCENTRATION_HEALS = coordinatedBuff("Baizhi: Concentration (heals)", 8, () => BAIZHI_RESONATOR, heal,
  { every: 2 });

const stimulus = (): void => {
  applyCurrent(HEALS, 1);
};
const HA = baizhiAction("Destined Promise", { cast: Cast.Heavy, staminaRate: -1250, animFrames: 66,
  animPriority: { 0: 3 }, castPriority: 3, bullets: [
    { hitFrame: 66, mv: 4886, energy: 60, concerto: 240, offtune: 5808, updateDebuffs: stimulus },
  ], updateBuffs: () => {
    const n = Math.min(forte1(), 4);
    if (n <= 0) return;
    addGain({ forte1: -n, concerto: 400 * n, energy: 250 * n });
    applyTeam(CONCENTRATION_HEALS, n);
  }
});
// the hold's Loop and End are its length, not a state: disabled
// const HALoop = baizhiAction("Heavy - Destined Promise (Loop)", { input: Input.BasicHold, valid: () => false,
// animFrames: 18, animPriority: { 0: 3 }, castPriority: 3, node: Node.Normal, cast: Cast.Heavy, type: Type.Heavy,
// bullets: [
//     { hitFrame: 18, mv: 4886, energy: 60, concerto: 249, offtune: 5808, updateDebuffs: stimulus },
//   ]});
// const HAEnd = baizhiAction("Heavy - Destined Promise (End)", { input: Input.BasicHold, valid: () => false,
// animFrames: 50, animPriority: { 0: 3 }, castPriority: 3, node: Node.Normal, cast: Cast.Heavy });

const Skill = baizhiAction("Emergency Plan", { cast: Cast.Skill, animFrames: 57, animPriority: { 0: 4,
  49: 1 }, castPriority: 4, cooldown: 60 * 16, scaling: Scaling.Hp, bullets: [
    healAt(18),
    { hitFrame: 26, mv: 1594, energy: 700, offtune: 18000,
      updateDebuffs: () => {
        const n = Math.min(forte1(), 4);
        if (n <= 0) return;
        addGain({ forte1: -n, concerto: 800 * n, energy: isHeld(BZ_S1) ? 250 * n : 0 });
        applyTeam(CONCENTRATION_HEALS, n);
      } },
  ], castConcerto: 1000, updateBuffs: () => {
    //applyTeam(EUPHONIA_FIELD, isHeld(BZ_S6) ? 2 : 1); // in practice, its difficult to pick up the field buffs
    if (isHeld(BZ_S2) && forte1() >= 4) applyCurrent(S2_TUNDRA, 1);
  }
});

const REMNANT_FIELD = new ActionField("Baizhi: Remnant Entities");
const Remnant = baizhiAction("Liberation - Remnant Entities", {
  node: Node.Liberation, type: Type.Liberation, subtype: Subtype.Coordinated, scaling: Scaling.Hp, field: REMNANT_FIELD,
  bullets: [{ hitFrame: 0, mv: 407, updateDebuffs: () => applyCurrent(HEALS, 1) }],
});
const REMNANTS = coordinatedBuff("Baizhi: Remnant Entities", 12.5, () => BAIZHI_RESONATOR, Remnant, { every: 2.5 });
const Liberation = baizhiAction("Momentary Union", { cast: Cast.Liberation, animFrames: 132,
  animPriority: { 0: 10, 133: 0 }, timestop: [0, 132], motionStop: [0, 133], cooldown: 60 * 25, bullets: [
    healAt(101, () => {
      queue(Remnant);
      applyTeam(REMNANTS, isHeld(BZ_S4) ? 5 : 3);
    }),
  ], castEnergy: -17500
});

const Intro = baizhiAction("Overflowing Frost", { cast: Cast.Intro, qteFrames: 46,
  animFrames: 98, blocks: { swap: 99 }, animPriority: { 0: 11, 107: 1 }, motionStop: [4, 45], bullets: [
    { hitFrame: 52, mv: 7953, energy: 800, offtune: 32600 },
  ], updateBuffs: () => {
    applyCurrent(HEALS, 1);
    if (isHeld(BZ_S3)) applyCurrent(S3_VERITAS, 1);
  }
});

const Outro = baizhiAction("Rejuvenating Flow", { cast: Cast.Outro, animFrames: 0,
  updateBuffs: () => {
    revokeTeam(REJUV_HEALS);
    revokeTeam(REJUV_FLOW);
    applyTeam(REJUV_HEALS, REJUV_HEALS.maxStacks);
    applyTeam(REJUV_FLOW, 1);
  }
});

const REJUV_HEALS = coordinatedBuff("Baizhi: Rejuvenating Flow (heals)", 27, () => BAIZHI_RESONATOR, heal,
  { every: 3 });
const REJUV_AMP = new Buff({ name: "Baizhi: Rejuvenating Flow", duration: 60 * 6, stats: [[Stat.Amp, 15]] });
const REJUV_FLOW = new Buff({
  duration: 60 * 30,
  tick: {
    every: 180,
    fire: (n) => {
      const team = currentTeam(), active = team.slots[team.onField]!.resonator;
      if (n <= 9 && active) addBuff(active, REJUV_AMP, 1);
    },
  },
});

const HARMONIC_RANGE = new Buff({ name: "Inherent: Harmonic Range", duration: 60 * 20, stats: [[Stat.BonusAtk, 15]] });
const EUPHONIA_FIELD = new Buff({
  name: "Baizhi: Euphonia", maxStacks: 2, duration: 60 * 15,
  updateBuffs: () => {
    if (!casting(Cast.Intro)) return;
    applyCurrent(HARMONIC_RANGE, 1);
    if (stacksOfTeam(EUPHONIA_FIELD) === 2) applyTeam(S6_DEVOTION, 1);
  },
});
const BZ_INHERENT_1 = new Inherent({ name: "Inherent: Harmonic Range" });
const BZ_INHERENT_2 = new Inherent({ name: "Inherent: Stimulus Feedback" });

const BZ_S1 = new Sequence({ name: "Baizhi S1: Complex Simplicity" });
const BZ_S2 = new Sequence({ name: "Baizhi S2: Silent Tundra" });
const S2_TUNDRA = new Buff({
  name: "Baizhi S2: Silent Tundra", duration: 60 * 12,
  stats: [[Stat.DmgBonus, 15, Attribute.Glacio], [Stat.HealingBonus, 15]],
});
const BZ_S3 = new Sequence({ name: "Baizhi S3: Veritas Lux Mea" });
const S3_VERITAS = new Buff({ name: "Baizhi S3: Veritas Lux Mea", duration: 60 * 10, stats: [[Stat.BonusHp, 12]] });
const BZ_S4 = new Sequence({
  name: "Baizhi S4: Eternal Verity",
  applyStats: () => { if (runningAction(Remnant)) addStat(Stat.AddMv, 120); },
});
const BZ_S5 = new Sequence({ name: "Baizhi S5: A Wish Answered" });
const BZ_S6 = new Sequence({ name: "Baizhi S6: Seeker's Devotion" });
const S6_DEVOTION = new Buff({ name: "Baizhi S6: Seeker's Devotion", duration: 60 * 20,
  stats: [[Stat.DmgBonus, 12, Attribute.Glacio]] });

const BAIZHI_TALENTS = new Talent({
  name: "Baizhi: Talents",
  stats: [[Stat.BonusHp, 12], [Stat.HealingBonus, 12]],
});

export const BAIZHI_RESONATOR = new Resonator({
  id: 1103,
  body: Body.FemaleXL,
  release: 1.0,
  name: "Baizhi",
  stats: [[Stat.BaseHp, 12812.5], [Stat.BaseAtk, 212.5], [Stat.BaseDef, 1002.2204]],
  talent: BAIZHI_TALENTS,
  inherent1: BZ_INHERENT_1,
  inherent2: BZ_INHERENT_2,
  element: Attribute.Glacio,
  weapon: WeaponType.Rectifier,
  color: "#9fdcd2",
  actions: [BA1, SwapInBasic, BA2, BA3, BA4, MA, MA_SWAPIN, DC, HA, Skill, Liberation, Intro, Outro, SuccessfulDodge,
    SuccessfulDodgeF],
  maxEnergy: 17500,
  maxForte1: 4,
  tier: Rarity.FreeS6,
});

const BA123 = new ActionGroup([BA1, BA2, BA3]);
const BA12 = new ActionGroup([BA1, BA2]);

const BZ_ROTATION = new Rotation([
  SWAPIN, SwapInBasic, BA12, Liberation,
  BA12, Skill,
  BA12, HA.insta(), FALLACY, SPACETREK_EXPLORER, FORMRENDER, Outro,

  Intro, BA12, Liberation,
  BA123, Skill, Outro,
]);

export const BAIZHI = new Loadout({
  id: 11031,
  resonator: BAIZHI_RESONATOR,
  weapons: [VARIATION, STELLAR_SYMPHONY],
  echoes: new Echoes({
    sets: [
      new EchoLoadout(FALLACY_MAINSLOT, REJUV_5PC),
      new EchoLoadout(SPACETREK_EXPLORER_MAINSLOT, STARRY_RADIANCE_5PC).requires(JINGRAN_RESONATOR),
      new EchoLoadout(FORMRENDER_MAINSLOT, TINGED_YEARNING_5PC).requires(JINHSI_RESONATOR, SUOMING_RESONATOR,
        HSIN_RESONATOR),
    ],
    mainstats: [mainstats(Mainstat.ATK4, Mainstat.ER3, Mainstat.ER3, Mainstat.ATK1, Mainstat.ATK1)],
    substats: substats(Substat.Er, Substat.CritRate, Substat.CritDmg, Substat.Liberation, Substat.AtkPct,
      Substat.Basic),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.Er, Substat.Liberation, Substat.AtkPct,
      Substat.Basic, Substat.Heavy),
  }),
  rotation: BZ_ROTATION,
  sequences: [BZ_S1, BZ_S2, BZ_S3, BZ_S4, BZ_S5, BZ_S6],
});

void [BA4, DC];
