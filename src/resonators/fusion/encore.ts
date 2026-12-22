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

function encoreAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Fusion, scaling: Scaling.Atk, ...def });
}
const HA = encoreAction("Wooly Attack", { cast: Cast.Heavy, castStamina: -2500, animFrames: 56, castPriority: 3,
  bullets: [{ hitFrame: 24, mv: 18708, energy: 235,
  concerto: 470, offtune: 11292, forte1: 5 }]});
const MA = encoreAction("Wooly Attack Plunge", { cast: Cast.Basic, castStamina: -3000, castPosition: Position.Midair,
  endPosition: Position.Grounded, castPriority: 6,
  bullets: [{ hitFrame: 0, mv: 12326, energy: 51, concerto: 100, offtune: 14400, forte1: 11 }] });
const MA_SWAPIN = MA.onInput(Input.SwapIn, { castPosition: Position.Midair, animFrames: 66, castPriority: 2,
  bullets: [{ hitFrame: 29, mv: 12326, energy: 51, concerto: 100, offtune: 14400, forte1: 11 }] });
const DC = encoreAction("Wooly Attack", { cast: Cast.DodgeCounter,
  castPriority: 8, bullets: [{ hitFrame: 0, mv: 25188, energy: 316, concerto: 332, offtune: 8004, forte1: 6 }] });

const Skill1 = encoreAction("Flaming Woolies", { cast: Cast.Skill, animFrames: 110, castPriority: 5, cooldown: 60 * 10,
  bullets: [
    { hitFrame: 30, mv: 7661, energy: 191, offtune: 3200, forte1: 4 },
    { hitFrame: 42, mv: 7661, energy: 191, offtune: 3200, forte1: 4 },
    { hitFrame: 52, mv: 7661, energy: 191, offtune: 3200, forte1: 4 },
    { hitFrame: 63, mv: 7661, energy: 191, offtune: 3200, forte1: 4 },
    { hitFrame: 72, mv: 7661, energy: 191, offtune: 3200, forte1: 4 },
    { hitFrame: 83, mv: 7661, energy: 191, offtune: 3200, forte1: 4 },
    { hitFrame: 95, mv: 7661, energy: 191, offtune: 3200, forte1: 4 },
    { hitFrame: 105, mv: 7661, energy: 191, offtune: 3200, forte1: 4 },
  ], castConcerto: 1500});
const Skill2 = encoreAction("Energetic Welcome", { cast: Cast.Skill, inputPriority: 1, after: [Skill1], animFrames: 48,
  animPriority: { 47: 2 }, castPriority: 6,
  bullets: [{ hitFrame: 14, mv: 33916, energy: 75, concerto: 151, offtune: 9072, forte1: 30 }], castConcerto: 500});

const SPEND_MAYHEM = { castForte1: -100 };
const CloudyFrenzy = encoreAction("Cloudy Frenzy", { inputPriority: 1, minForte1: 100, animFrames: 202, castPriority: 8,
  node: Node.Forte, cast: Cast.Heavy, type: Type.Liberation,
  bullets: [{ hitFrame: 171, commitFrame: 138, mv: 33400, energy: 1000, offtune: 40320 }], castConcerto: 1000,
  ...SPEND_MAYHEM });

const COSMOS_RAVE = new Buff({
  name: "Encore: Cosmos Rave", duration: 60 * 10,
  afterAction: () => { if (runningAction(FHA)) revokeCurrent(COSMOS_RAVE); },
});

const BA1 = encoreAction("Wooly Attack 1", { cast: Cast.Basic, castPosition: Position.Grounded, lacks: COSMOS_RAVE,
  animFrames: 18, bullets: [{ hitFrame: 10, mv: 5566, energy: 70, concerto: 140, offtune: 3360, forte1: 3 }]});
const BA2 = encoreAction("Wooly Attack 2", { cast: Cast.Basic, inputPriority: 1, after: [BA1], animFrames: 22,
  bullets: [{ hitFrame: 11, mv: 6620, energy: 83, concerto: 166, offtune: 3996, forte1: 5 }]});
const BA3 = encoreAction("Wooly Attack 3", { cast: Cast.Basic, inputPriority: 1, after: [BA2], animFrames: 45,
  bullets: [
    { hitFrame: 29, commitFrame: 5, mv: 6630, energy: 83, concerto: 166, offtune: 4002, forte1: 3 },
    { hitFrame: 34, commitFrame: 5, mv: 6630, energy: 83, concerto: 166, offtune: 4002, forte1: 3 },
  ]});
const BA3_SWAPIN = BA3.onInput(Input.SwapIn, { castPosition: Position.Grounded, lacks: COSMOS_RAVE, animFrames: 52,
  bullets: [
    { hitFrame: 25, commitFrame: 1, mv: 6630, energy: 83, concerto: 166, offtune: 4002, forte1: 3 },
    { hitFrame: 30, commitFrame: 1, mv: 6630, energy: 83, concerto: 166, offtune: 4002, forte1: 3 },
  ]});
const BA4 = encoreAction("Wooly Attack 4", { cast: Cast.Basic, inputPriority: 1, after: [BA3], animFrames: 46,
  bullets: [
    { hitFrame: 13, mv: 3827, energy: 48, concerto: 96, offtune: 2310, forte1: 1 },
    { hitFrame: 25, mv: 3827, energy: 48, concerto: 96, offtune: 2310, forte1: 1 },
    { hitFrame: 37, mv: 3827, energy: 48, concerto: 96, offtune: 2310, forte1: 1 },
    { hitFrame: 49, mv: 3827, energy: 48, concerto: 96, offtune: 2310, forte1: 1 },
  ]});
const WoolyStrike = encoreAction("Wooly Strike", { cast: Cast.Basic, inputPriority: 1, after: [BA4], animFrames: 76,
  castPriority: 4,
  bullets: [{ hitFrame: 34, commitFrame: 0, mv: 23857, energy: 300, concerto: 600, offtune: 14400, forte1: 25 }]});
const RAVE = {};

const Liberation = encoreAction("Cosmos Rave", { cast: Cast.Liberation, animFrames: 140, timestop: [0, 140],
  motionStop: [0, 137], cooldown: 60 * 16, castEnergy: -12500, updateBuffs: () => applyCurrent(COSMOS_RAVE, 1)
});

const UBA1 = encoreAction("Cosmos: Frolicking 1", { castPosition: Position.Grounded, holds: COSMOS_RAVE, ...RAVE,
  animFrames: 29, castPriority: 2, node: Node.Liberation, cast: Cast.Basic, bullets: [
    { hitFrame: 5, mv: 9018, energy: 66, concerto: 133, offtune: 3198, forte1: 4 },
    { hitFrame: 22, mv: 9018, energy: 66, concerto: 133, offtune: 3198, forte1: 4 },
  ]});
const UBA2 = encoreAction("Cosmos: Frolicking 2", { inputPriority: 1, after: [UBA1], holds: COSMOS_RAVE, ...RAVE,
  animFrames: 43, castPriority: 2, node: Node.Liberation, cast: Cast.Basic, bullets: [
    { hitFrame: 11, mv: 5640, energy: 41, concerto: 83, offtune: 2000, forte1: 4 },
    { hitFrame: 23, mv: 5640, energy: 41, concerto: 83, offtune: 2000, forte1: 4 },
    { hitFrame: 37, mv: 5640, energy: 41, concerto: 83, offtune: 2000, forte1: 4 },
  ]});
const UBA3 = encoreAction("Cosmos: Frolicking 3", { inputPriority: 1, after: [UBA2], holds: COSMOS_RAVE, ...RAVE,
  animFrames: 47, castPriority: 2, node: Node.Liberation, cast: Cast.Basic, bullets: [
    { hitFrame: 14, mv: 6599, energy: 48, concerto: 97, offtune: 2340, forte1: 4 },
    { hitFrame: 24, mv: 6599, energy: 48, concerto: 97, offtune: 2340, forte1: 4 },
    { hitFrame: 34, mv: 6599, energy: 48, concerto: 97, offtune: 2340, forte1: 4 },
    { hitFrame: 43, mv: 6599, energy: 48, concerto: 97, offtune: 2340, forte1: 4 },
  ]});
const UBA4 = encoreAction("Cosmos: Frolicking 4", { inputPriority: 1, after: [UBA3], holds: COSMOS_RAVE, ...RAVE,
  animFrames: 110, castPriority: 2, node: Node.Liberation, cast: Cast.Basic, bullets: [
    { hitFrame: 10, mv: 19401, energy: 143, concerto: 286, offtune: 6880, forte1: 9 },
    { hitFrame: 50, commitFrame: 26, mv: 19401, energy: 143, concerto: 286, offtune: 6880, forte1: 9 },
    { hitFrame: 98, commitFrame: 26, mv: 19401, energy: 143, concerto: 286, offtune: 6880, forte1: 9 },
  ]});

const CosmosHeavy = encoreAction("Cosmos: Heavy Attack", { castStamina: -2500, inputPriority: 1, holds: COSMOS_RAVE,
  castPriority: 2, ...RAVE, node: Node.Liberation, cast: Cast.Heavy,
  bullets: [{ hitFrame: 0, mv: 21758, energy: 160, concerto: 321, offtune: 7716, forte1: 9 }] });
const USkill = encoreAction("Cosmos: Rampage", { inputPriority: 1, holds: COSMOS_RAVE, ...RAVE, animFrames: 47,
  castPriority: 4, cooldown: 60 * 4, node: Node.Liberation, cast: Cast.Skill, bullets: [
    { hitFrame: 35, mv: 6332, energy: 164, concerto: 200, offtune: 1542, forte1: 7 },
    { hitFrame: 35, mv: 6332, energy: 164, concerto: 200, offtune: 1542, forte1: 7 },
    { hitFrame: 35, mv: 6332, energy: 164, concerto: 200, offtune: 1542, forte1: 7 },
    { hitFrame: 35, mv: 6332, energy: 164, concerto: 200, offtune: 1542, forte1: 7 },
  ], castConcerto: 1000});
const CosmosDodgeCounter = encoreAction("Cosmos", { holds: COSMOS_RAVE,
  castPriority: 8, ...RAVE, node: Node.Liberation, cast: Cast.DodgeCounter,
  bullets: [{ hitFrame: 0, mv: 26396, energy: 192, concerto: 388, offtune: 9360, forte1: 16 }] });
const FHA = encoreAction("Cosmos Rupture", { inputPriority: 2, minForte1: 100, holds: COSMOS_RAVE, ...RAVE,
  animFrames: 239, castPriority: 10, node: Node.Forte, cast: Cast.Heavy, type: Type.Liberation, bullets: [
    { hitFrame: 42, mv: 4642, offtune: 2803 },
    { hitFrame: 72, commitFrame: 42, mv: 4642, offtune: 2803 },
    { hitFrame: 102, commitFrame: 42, mv: 4642, offtune: 2803 },
    { hitFrame: 132, commitFrame: 42, mv: 4642, offtune: 2803 },
    { hitFrame: 162, commitFrame: 42, mv: 4642, offtune: 2803 },
    { hitFrame: 192, commitFrame: 42, mv: 4642, offtune: 2803 },
    { hitFrame: 203, mv: 49521, offtune: 29891 },
  ], castConcerto: 1000, ...SPEND_MAYHEM, castForte1: -100 });

const Intro = encoreAction("Woolies Helpers", { cast: Cast.Intro, qteFrames: 60,
  animFrames: 80, blocks: { swap: 75 }, animPriority: { 92: 1 }, motionStop: [0, 56],
  bullets: [{ hitFrame: 60, mv: 19881, energy: 1000,
  offtune: 15132, forte1: 40 }]});
const Outro = encoreAction("Thermal Field", { cast: Cast.Outro, animFrames: 0, type: Type.Outro,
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
    Liberation, UBA1, UBA2, UBA2.onInput(Input.SwapIn, { castPosition: Position.Grounded, holds: COSMOS_RAVE }), UBA3,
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
