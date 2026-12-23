import { Rarity, Stat, Attribute, WeaponType, Type, Cast, Input, Node, Scaling, BuffTarget, Position, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { onAction, runningAction, onCast, applyCurrent, revokeCurrent, isHeld, addGain, addStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { DODGE, ActionGroup, Action } from "../../engine/def/action.js";
import { LETHEAN_ELEGY, RIME_DRAPED_SPROUTS, STRINGMASTER, WHISPERS_OF_SIRENS } from "../../weapons/rectifier.js";
import { NEW_STD_RECTIFIER, COSMIC_RIPPLES } from "../../weapons/standard.js";
import { AUGMENT, RADIANT_DAWN } from "../../weapons/battlepass.js";
import { MOLTEN_RIFT_5PC, NM_INFERNO_RIDER_MAINSLOT } from "../../echoes/jinzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { timed } from "../timed.js";
import FRAMES from "../../../import/1203.json" with { type: "json" };

function encoreAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Fusion, scaling: Scaling.Atk, ...def });
}
const HA = encoreAction("Wooly Attack", timed(FRAMES["1203100 AM_Attack10"], { cast: Cast.Heavy }));
const MA = encoreAction("Wooly Attack Plunge", timed(FRAMES["1203007 AM_AirSkill01_End midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, endPosition: Position.Grounded }));
const MA_SWAPIN = MA.onInput(Input.SwapIn, timed(FRAMES["1203007 AM_AirSkill01_End midair"],
  { castPosition: Position.Midair }));
const DC = encoreAction("Wooly Attack", timed(FRAMES["1203407 AM_Attack03_LimitDodge"], { cast: Cast.DodgeCounter }));

const Skill1 = encoreAction("Flaming Woolies", timed(FRAMES["1203200 AM_Skill03_1"],
  { cast: Cast.Skill, cooldown: 60 * 10 }));
const Skill2 = encoreAction("Energetic Welcome", timed(FRAMES["1203201 AM_Skill04"],
  { cast: Cast.Skill, inputPriority: 1, after: [Skill1] }));

const SPEND_MAYHEM = { castForte1: -100 };
const CloudyFrenzy = encoreAction("Cloudy Frenzy", timed(FRAMES["1203312 AM_Skill02_1"],
  { inputPriority: 1, minForte1: 100, node: Node.Forte, cast: Cast.Heavy, type: Type.Liberation, ...SPEND_MAYHEM }));

const COSMOS_RAVE = new Buff({
  name: "Encore: Cosmos Rave", duration: 60 * 10,
  afterAction: () => { if (runningAction(FHA)) revokeCurrent(COSMOS_RAVE); },
});

const BA1 = encoreAction("Wooly Attack 1", timed(FRAMES["1203001 AM_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded, lacks: COSMOS_RAVE }));
const BA2 = encoreAction("Wooly Attack 2", timed(FRAMES["1203002 AM_Attack02"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA1] }));
const BA3 = encoreAction("Wooly Attack 3", timed(FRAMES["1203003 AM_Attack03"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA2] }));
const BA3_SWAPIN = BA3.onInput(Input.SwapIn, timed(FRAMES["1203800 AM_SwitchSkill"], { castPosition: Position.Grounded,
  lacks: COSMOS_RAVE }));
const BA4 = encoreAction("Wooly Attack 4", timed(FRAMES["1203013 AM_Attack04"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA3] }));
const WoolyStrike = encoreAction("Wooly Strike", timed(FRAMES["1203901 AM_Skill01_New"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA4] }));
const RAVE = {};

const Liberation = encoreAction("Cosmos Rave", timed(FRAMES["1203300 AM_Burst01"], { cast: Cast.Liberation,
  updateBuffs: () => applyCurrent(COSMOS_RAVE, 1) }));

const UBA1 = encoreAction("Cosmos: Frolicking 1", timed(FRAMES["1203301 AM_Burst_Attack01"],
  { castPosition: Position.Grounded, holds: COSMOS_RAVE, ...RAVE, node: Node.Liberation, cast: Cast.Basic }));
const UBA2 = encoreAction("Cosmos: Frolicking 2", timed(FRAMES["1203302 AM_Burst_Attack02"],
  { inputPriority: 1, after: [UBA1], holds: COSMOS_RAVE, ...RAVE, node: Node.Liberation, cast: Cast.Basic }));
const UBA3 = encoreAction("Cosmos: Frolicking 3", timed(FRAMES["1203304 AM_Burst_Attack04"],
  { inputPriority: 1, after: [UBA2], holds: COSMOS_RAVE, ...RAVE, node: Node.Liberation, cast: Cast.Basic }));
const UBA4 = encoreAction("Cosmos: Frolicking 4", timed(FRAMES["1203305 AM_Burst_Attack05"],
  { inputPriority: 1, after: [UBA3], holds: COSMOS_RAVE, ...RAVE, node: Node.Liberation, cast: Cast.Basic }));

const CosmosHeavy = encoreAction("Cosmos: Heavy Attack", timed(FRAMES["1203101 AM_Burst_Attack10"],
  { inputPriority: 1, holds: COSMOS_RAVE, ...RAVE, node: Node.Liberation, cast: Cast.Heavy }));
const USkill = encoreAction("Cosmos: Rampage", timed(FRAMES["1203202 AM_Burst_Attack03"],
  { inputPriority: 1, holds: COSMOS_RAVE, ...RAVE, cooldown: 60 * 4, node: Node.Liberation, cast: Cast.Skill }));
const CosmosDodgeCounter = encoreAction("Cosmos", timed(FRAMES["1203408 AM_Burst_Attack_LimitDodge"],
  { holds: COSMOS_RAVE, ...RAVE, node: Node.Liberation, cast: Cast.DodgeCounter }));
const FHA = encoreAction("Cosmos Rupture", timed(FRAMES["1203311 AM_Skill02"], { inputPriority: 2, minForte1: 100,
  holds: COSMOS_RAVE, ...RAVE, node: Node.Forte, cast: Cast.Heavy, type: Type.Liberation, ...SPEND_MAYHEM }));

const Intro = encoreAction("Woolies Helpers", timed(FRAMES["1203601 AM_SkillQte"], { cast: Cast.Intro }));
const Outro = encoreAction("Thermal Field", { cast: Cast.Outro, totalFrames: 0, type: Type.Outro,
  bullets: [{ hitFrame: 0, mv: 17676 }, { hitFrame: 90, mv: 17676 }, { hitFrame: 180, mv: 17676 },
  { hitFrame: 270, mv: 17676 }]});

const WOOLIES_CHEER_DANCE = new Buff({
  name: "Inherent: Woolies Cheer Dance",
  duration: 60 * 10,
  stats: [[Stat.DmgBonus, 10, Attribute.Fusion]],
});
const EN_INHERENT_2 = new Inherent({
  name: "Inherent: Woolies Cheer Dance",
  updateBuffs: () => { if (runningAction(Skill1) || runningAction(USkill)) applyCurrent(WOOLIES_CHEER_DANCE, 1); },
});

const ANGRY_COSMOS = new Buff({
  name: "Inherent: Angry Cosmos", duration: 60 * 10,
  stats: [[Stat.DmgBonus, 10]],
  afterAction: () => { if (runningAction(FHA)) revokeCurrent(ANGRY_COSMOS); },
});
const EN_INHERENT_1 = new Inherent({
  name: "Inherent: Angry Cosmos",
  grants: [{ on: onAction(Liberation), buff: ANGRY_COSMOS }],
});

const S1_STACKS = new Buff({
  name: "Encore S1: Wooly's Fairy Tale", maxStacks: 4, duration: 60 * 6,
  stats: [[Stat.DmgBonus, 3, Attribute.Fusion]], perStack: true,
});
const S1 = new Sequence({
  name: "Encore S1",
  grants: [{ on: onCast(Cast.Basic), buff: S1_STACKS, onHit: true }],
});

const S2 = new Sequence({
  name: "Encore S2",
  updateDebuffs: () => { if (runningAction(Skill2)) addGain({ energy: 1000 }); },
});

const S3 = new Sequence({
  name: "Encore S3",
  applyStats: () => { if (runningAction(CloudyFrenzy) || runningAction(FHA)) addStat(Stat.MulMv, 40); },
});

const S4_TEAM = new Buff({
  name: "Encore S4: Adventure? Let's go!",
  duration: 60 * 30,
  stats: [[Stat.DmgBonus, 20, Attribute.Fusion]],
});
const S4 = new Sequence({
  name: "Encore S4",
  grants: [{ on: onAction(FHA), buff: S4_TEAM, to: BuffTarget.Team }],
});

const S5 = new Sequence({
  name: "Encore S5",
  stats: [[Stat.DmgBonus, 35, Type.Skill]],
});

const S6_LOST_LAMB = new Buff({
  name: "Encore S6: Lost Lamb", maxStacks: 5, duration: 60 * 10,
  stats: [[Stat.BonusAtk, 5]], perStack: true,
});
const S6 = new Sequence({
  name: "Encore S6",
  grants: [{ on: () => isHeld(WOOLIES_CHEER_DANCE), buff: S6_LOST_LAMB, onHit: true }],
});

const ENCORE_TALENTS = new Talent({
  name: "Encore: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.DmgBonus, 12, Attribute.Fusion]],
});

const ENCORE_RESONATOR = new Resonator({
  id: 1203,
  body: Body.FemaleS,
  release: 1.0,
  name: "Encore",
  talent: ENCORE_TALENTS,
  inherent1: EN_INHERENT_1,
  inherent2: EN_INHERENT_2,
  tier: Rarity.FreeS0,
  element: Attribute.Fusion,
  weapon: WeaponType.Rectifier,
  color: "#e56b9a",
  actions: [BA1, BA2, BA3, BA3_SWAPIN, BA4, WoolyStrike, HA, MA, MA_SWAPIN, DC, Skill1, Skill2, CloudyFrenzy,
    Liberation, UBA1, UBA2, UBA2.onInput(Input.SwapIn, timed(FRAMES["1203302 AM_Burst_Attack02"],
      { castPosition: Position.Grounded, holds: COSMOS_RAVE })), UBA3,
      UBA4, CosmosHeavy, USkill, CosmosDodgeCounter, FHA, Intro, Outro],
  maxEnergy: 12500,
  maxForte1: 100,

  stats: [[Stat.BaseHp, 10512.5], [Stat.BaseAtk, 425], [Stat.BaseDef, 1246.6644]],
});

const UBA1234 = new ActionGroup([UBA1, UBA2, UBA3, UBA4]);

const EN_ROTATION = new Rotation([
  Intro,
  Skill1,
  Liberation,
  UBA1234,
  USkill,
  UBA1234.commit(0, DODGE),
  UBA1234,
  USkill,
  FHA.insta(), Outro,
]);

export const ENCORE = new Loadout({
  id: 12031,
  resonator: ENCORE_RESONATOR,
  weapons: [STRINGMASTER, COSMIC_RIPPLES, NEW_STD_RECTIFIER, LETHEAN_ELEGY, WHISPERS_OF_SIRENS, RIME_DRAPED_SPROUTS,
    AUGMENT, RADIANT_DAWN],
  echoes: new Echoes({
    sets: [
      new EchoLoadout(NM_INFERNO_RIDER_MAINSLOT, MOLTEN_RIFT_5PC),
    ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Fusion3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Skill),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Skill, Substat.Liberation),
  }),
    rotation: EN_ROTATION,
  sequences: [S1, S2, S3, S4, S5, S6],
});
