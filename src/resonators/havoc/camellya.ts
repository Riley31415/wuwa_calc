import { Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, BuffTarget, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence, matrix } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { currentCast, onAction, runningAction, applyCurrent, revokeCurrent, isHeld, stacksOf, lostOnSwap, forte1, addGain, addStatAs, addStat, frozenStacks } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { DODGE, SWAP, ActionGroup, Action, DEFAULT_DODGE, DEFAULT_AIR_DODGE } from "../../engine/def/action.js";
import { RED_SPRING } from "../../weapons/sword.js";
import { EMERALD_OF_GENESIS } from "../../weapons/standard.js";
import { LUMINGLOSS } from "../../weapons/battlepass.js";
import { NM_CROWNLESS_MAINSLOT, HAVOC_ECLIPSE_5PC, NM_CROWNLESS } from "../../echoes/jinzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { tuneBreak, SWORD_BREAK } from "../../engine/def/tunebreak.js";
import { timedAs } from "../timed.js";
import FRAMES from "../../../import/1603.json" with { type: "json" };

const timed = timedAs({ forte2: null, forte3: null });

function camellyaAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Havoc, scaling: Scaling.Atk, ...def });
}

const BLOSSOM_MODE: Buff = new Buff({
  name: "Camellya: Blossom Mode",
  afterAction: () => {
    if (runningAction(FloralRavage) || runningAction(ViningRonde)) revokeCurrent(BLOSSOM_MODE);
  },
});
const TWINING = new Buff({ name: "Camellya: Twining" });
const PERENNIAL_WINDOW = new Buff({ name: "Camellya S6: Perennial Window", duration: 60 * 15 });

const MA = camellyaAction("Plunging Attack", timed([FRAMES["1603100 AM_AirAttack_Start"],
  FRAMES["1603100 AM_AirAttack_End midair"]], { cast: Cast.Basic, castPosition: Position.Midair, lacks: BLOSSOM_MODE,
  endPosition: Position.Grounded }));
// no DODGE_GRANTS or DODGE_LACKS: in the game this dodge is outside the dodge lockout
const blossomDodge = (cast: Cast, castPosition: Position, formOf: Action): Action => {
  const dodge = new Action("Blossom Mode", { cast, castPosition, castStamina: -2000, holds: BLOSSOM_MODE,
    totalFrames: 21, animPriority: { 0: 6, 20: 5 }, castPriority: 6, blocks: { swap: 12 } });
  dodge.formOf = formOf;
  return dodge;
};
const BlossomDodge = blossomDodge(Cast.GroundDodge, Position.Grounded, DEFAULT_DODGE);
const BlossomAirDodge = blossomDodge(Cast.AirDodge, Position.Midair, DEFAULT_AIR_DODGE);
const DC = camellyaAction("Burgeoning", timed(FRAMES["1603500 AM_Attack03_LimitDodge"], { cast: Cast.DodgeCounter }));
const HA = camellyaAction("Pruning", timed(FRAMES["1603200 AM_Attack06"], { cast: Cast.Heavy, type: Type.Basic }));

const CrimsonBlossom = camellyaAction("Crimson Blossom", timed(FRAMES["1603010 AM_Skill01"],
  { cast: Cast.Skill, cooldown: 60 * 4, type: Type.Basic, updateBuffs: () => applyCurrent(BLOSSOM_MODE, 1) }));

const VW1 = camellyaAction("Vining Waltz 1", timed(FRAMES["1603111 AM_Attack01_Ex"],
  { cast: Cast.Basic, inputPriority: 2, holds: BLOSSOM_MODE, node: Node.Skill }));
const VW2 = camellyaAction("Vining Waltz 2", timed(FRAMES["1603112 AM_Attack02_Ex"],
  { cast: Cast.Basic, inputPriority: 3, after: [VW1], holds: BLOSSOM_MODE, node: Node.Skill }));
const VW3 = camellyaAction("Vining Waltz 3", timed(FRAMES["1603113 AM_Attack03_Ex"],
  { cast: Cast.Basic, inputPriority: 3, after: [VW2], holds: BLOSSOM_MODE, node: Node.Skill }));
const BlazingWaltz = camellyaAction("Blazing Waltz", timed(FRAMES["1603114 AM_Attack03_Ex_Loop"],
  { cast: Cast.Basic, input: Input.BasicHold, inputPriority: 2, after: [VW3], holds: BLOSSOM_MODE, node: Node.Skill }));
const VW4 = camellyaAction("Vining Waltz 4", timed(FRAMES["1603115 AM_Attack04_Ex"],
  { cast: Cast.Basic, inputPriority: 3, after: [VW3, BlazingWaltz], holds: BLOSSOM_MODE, node: Node.Skill }));

const ViningRonde = camellyaAction("Vining Ronde", timed(FRAMES["1603012 AM_Attack05_Ex_Long"],
  { cast: Cast.Basic, input: Input.Jump, holds: BLOSSOM_MODE, node: Node.Skill }));
const Atonement = camellyaAction("Atonement", timed(FRAMES["1603500 AM_Attack02_Ex_LimitDodge"],
  { cast: Cast.DodgeCounter, inputPriority: 11, holds: BLOSSOM_MODE, node: Node.Skill }));

const FloralRavage = camellyaAction("Floral Ravage",
  timed([FRAMES["1603011 AM_Skill02"], FRAMES["1603011 AM_Skill02_End"]], { cast: Cast.Skill, inputPriority: 1,
  holds: BLOSSOM_MODE, cooldown: 60 * 4, type: Type.Basic }));

const Ephemeral = camellyaAction("Ephemeral", timed(FRAMES["1603014 AM_Skill03"], { cast: Cast.Skill, cooldown: 60 * 25,
    node: Node.Forte, type: Type.Basic, resetForte1: true, inputPriority: 2, minConcerto: 10000, castForte1: 10000,
    updateBuffs: () => {
    const buds = stacksOf(CRIMSON_BUD);
    revokeCurrent(BUDDING_MODE);
    applyCurrent(BUDDING_MODE, 1 + buds);
    revokeCurrent(CRIMSON_BUD);
    applyCurrent(TWINING, 1);
    if (isHeld(CM_S6)) applyCurrent(PERENNIAL_WINDOW, 1);
  } }));

const Perennial = camellyaAction("Perennial (S6)", timed(FRAMES["1603014 AM_Skill03"],
    { cast: Cast.Skill, inputPriority: 3, minConcerto: 10000, holds: PERENNIAL_WINDOW, cooldown: 60 * 25,
    node: Node.Forte, type: Type.Basic, castConcerto: -5000, castForte1: 5000, updateBuffs: () => {
    revokeCurrent(BUDDING_MODE);
    applyCurrent(BUDDING_MODE, 11);
    revokeCurrent(CRIMSON_BUD);
    revokeCurrent(PERENNIAL_WINDOW);
  } }));

const Liberation = camellyaAction("Fervor Efflorescent", timed(FRAMES["1603300 AM_Burst01"], { cast: Cast.Liberation,
  cooldown: 60 * 25 }));

const Intro = camellyaAction("Everblooming", timed(FRAMES["1603600 AM_SkillQte"], { cast: Cast.Intro, resetForte1: true,
  castForte1: 10000 }));
const Outro = camellyaAction("Twining", { cast: Cast.Outro, type: Type.Outro, bullets: [{ hitFrame: 0, mv: 32924 }] });
const OutroEphemeral = Outro.variant("Twining (Ephemeral)", {
  inputPriority: 1, bullets: [{ hitFrame: 0, mv: 32924 }, { hitFrame: 37, commitFrame: 0, mv: 45902 }],
    minConcerto: 10000, holds: TWINING,
  updateBuffs: () => revokeCurrent(TWINING),
});

function inSweetDream(): boolean {
  return runningAction(BA1) || runningAction(BA2) || runningAction(BA3) || runningAction(BA4) || runningAction(BA5)
    || runningAction(VW1) || runningAction(VW2) || runningAction(VW3) || runningAction(VW4) ||
      runningAction(BlazingWaltz)
    || runningAction(ViningRonde) || runningAction(Atonement) || runningAction(CrimsonBlossom) ||
      runningAction(FloralRavage);
}
const BUDDING_MODE = new Buff({
  name: "Camellya: Sweet Dream", maxStacks: 11, duration: 60 * 15,
  applyStats: () => {
    if (isHeld(CM_S3)) addStatAs(CM_S3, Stat.BonusAtk, 58);
    if (!inSweetDream()) return;
    addStat(Stat.MulMv, 45 + 5 * frozenStacks());
    if (isHeld(CM_S6)) addStatAs(CM_S6, Stat.MulMv, 150);
  },
  updateBuffs: () => lostOnSwap(),
  afterAction: () => {
    if (!runningAction(Ephemeral) && !runningAction(Perennial) && forte1() <= 0) revokeCurrent(BUDDING_MODE);
  },
  display: () => `Camellya: Sweet Dream +${frozenStacks()-1} Buds`,
});

const CRIMSON_BUD = new Buff({
  name: "Camellya: Crimson Bud", maxStacks: 10, duration: 60 * 15,
});

const SEEDBED = new Inherent({
  name: "Inherent: Seedbed",
  stats: [[Stat.DmgBonus, 15, Attribute.Havoc]],
});

const EPIPHYTE = new Inherent({
  name: "Inherent: Epiphyte",
  stats: [[Stat.DmgBonus, 15, Type.Basic]],
});

const CONSUME_CRIMSON_PISTIL = new Buff({
  name: "Camellya: Consume Crimson Pistil", maxStacks: 11,
  applyStats: () => {
    addStat(Stat.HitEnergyMult, isHeld(BUDDING_MODE) ? -100 : 150);
  },
  afterAction: () => revokeCurrent(CONSUME_CRIMSON_PISTIL),
});

const CAMELLYA_TALENTS = new Talent({
  name: "Camellya: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.CritDmg, 16]],
});

const SOMEWHERE_NO_ONE_TRAVELLED = new Buff({
  name: "Camellya S1: Somewhere No One Travelled",
  duration: 60 * 18,
  stats: [[Stat.CritDmg, 28]],
});
const CM_S1 = new Sequence({
  name: "Camellya S1: Somewhere No One Travelled",
  grants: [{ on: onAction(Intro), buff: SOMEWHERE_NO_ONE_TRAVELLED }],
});

const CM_S2 = new Sequence({
  name: "Camellya S2: Calling Upon the Silent Rose",
  applyStats: () => { if (runningAction(Ephemeral) || runningAction(Perennial)) addStat(Stat.MulMv, 120); },
});

const CM_S3 = new Sequence({
  name: "Camellya S3: A Bud Adorned by Thorns",
  applyStats: () => { if (runningAction(Liberation)) addStat(Stat.MulMv, 50); },
});

const ROOTS_SET_DEEP = new Buff({
  name: "Camellya S4: Roots Set Deep In Eternity",
  duration: 60 * 30,
  stats: [[Stat.DmgBonus, 25, Type.Basic]],
});
const CM_S4 = new Sequence({
  name: "Camellya S4: Roots Set Deep In Eternity",
  grants: [{ on: onAction(Intro), buff: ROOTS_SET_DEEP, to: BuffTarget.Team }],
});

const CM_S5 = new Sequence({
  name: "Camellya S5: Infinity Held in Your Palm",
  applyStats: () => {
    if (runningAction(Intro)) addStat(Stat.MulMv, 303);
    if (runningAction(Outro) || runningAction(OutroEphemeral)) addStat(Stat.MulMv, 68);
  },
});

const CM_S6 = new Sequence({ name: "Camellya S6: Bloom For You Thousand Times Over" });

const CM_SEQUENCES = [CM_S1, CM_S2, CM_S3, CM_S4, CM_S5, CM_S6];

const VW1234 = new ActionGroup([VW1, VW2, VW3, BlazingWaltz, VW4], "Vining Waltz 123H4");

const CM_ROTATION_16s = new Rotation([
  Intro, CrimsonBlossom, NM_CROWNLESS.commit(0, DODGE), VW1234,
  Liberation, VW1, Ephemeral, VW1234.commit(0, DODGE),
  VW1, FloralRavage.insta(), OutroEphemeral,
]);
const CM_ROTATION_16s_S6 = new Rotation([
  Intro, CrimsonBlossom, NM_CROWNLESS, VW1234,
  Liberation, VW1, Ephemeral, VW1234.commit(0, DODGE),
  VW1, FloralRavage, Perennial.insta(), SWAP,
]);

const BA1 = camellyaAction("Burgeoning 1", timed(FRAMES["1603001 AM_Attack01_1"],
  { cast: Cast.Basic, castPosition: Position.Grounded, lacks: BLOSSOM_MODE }));
const BA2 = camellyaAction("Burgeoning 2", timed(FRAMES["1603002 AM_Attack02"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA1] }));
const BA3 = camellyaAction("Burgeoning 3", timed(FRAMES["1603003 AM_Attack03"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA2] }));
const BA4 = camellyaAction("Burgeoning 4 (Hold)", timed(FRAMES["1603004 AM_Attack04"],
  { cast: Cast.Basic, input: Input.BasicHold, inputPriority: 1, after: [BA3, HA] }));
const BA5 = camellyaAction("Burgeoning 5", timed(FRAMES["1603005 AM_Attack05"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA4] }));

const CAMELLYA_RESONATOR = new Resonator({
  id: 1603,
  body: Body.FemaleM,
  release: 1.4,
  name: "Camellya",
  matrix: matrix("Camellya", 25),
  talent: CAMELLYA_TALENTS,
  inherent1: SEEDBED,
  inherent2: EPIPHYTE,
  element: Attribute.Havoc,
  weapon: WeaponType.Sword,
  color: "#891c2b",
  actions: [BA1, BA2, BA2.onInput(Input.SwapIn, timed(FRAMES["1603002 AM_Attack02"],
    { castPosition: Position.Grounded })), BA3, BA4, BA5, MA, MA.swapIn(),
    DC, HA, CrimsonBlossom, VW1, VW1.swapIn(), VW2, VW3,
    BlazingWaltz, VW4, ViningRonde, Atonement, FloralRavage, Ephemeral, Perennial, Liberation, Intro, Outro,
    OutroEphemeral, BlossomDodge, BlossomAirDodge, tuneBreak(89, 91, [0, 91], [0, 70], SWORD_BREAK)],
  maxEnergy: 12500,
  forteScale: [0.01, 1, 1],
  maxForte1: 10000,

  updateBuffs: () => {
    const spent = currentCast().castForte[0]! + currentCast().bullets.reduce((n, h) => n + h.forte1, 0);
    if (spent >= 0) return;
    const before = forte1();
    // counted down from the 100 top, so 100 -> 95 gives none: flooring the gauge itself would give one
    const buds = Math.max(0,
      Math.floor((10000 - Math.max(0, before + spent)) / 1000) - Math.floor((10000 - before) / 1000));
    if (buds > 0 && !isHeld(BUDDING_MODE)) applyCurrent(CRIMSON_BUD, buds);
    applyCurrent(CONSUME_CRIMSON_PISTIL, 1 + buds);
    if (buds > 0) addGain({ concerto: 400 * buds });
  },

  stats: [[Stat.BaseHp, 10325], [Stat.BaseAtk, 450], [Stat.BaseDef, 1161.109]],
});

// disabled: the pre-visit casts Heavy and Burgeoning 4 inside Blossom Mode
/*
const CM_ROTATION_DOUBLE = new Rotation([
  Intro.previsit(), CrimsonBlossom, NM_CROWNLESS,
  HA, BA4, FloralRavage.instant(), SWAP,

  Intro,
  Liberation, Ephemeral, CrimsonBlossom,
  VW1234, FloralRavage, NM_CROWNLESS,
  OutroEphemeral,
]);
const CM_ROTATION_DOUBLE_FAST_SUP = new Rotation([
  Intro.previsit(), CrimsonBlossom, NM_CROWNLESS,
  HA, BA4, FloralRavage.instant(), SWAP,

  Intro,
  Liberation, Ephemeral, CrimsonBlossom,
  VW1234, NM_CROWNLESS, DODGE, VW1234, FloralRavage, NM_CROWNLESS,
  OutroEphemeral,
]);
const CM_ROTATION_DOUBLE_S6 = new Rotation([
  Intro.previsit(), CrimsonBlossom, NM_CROWNLESS,
  HA, BA4, FloralRavage.instant(), SWAP,
  
  Intro,
  Liberation, Ephemeral, CrimsonBlossom,
  VW1234, NM_CROWNLESS, DODGE, VW1, Perennial, VW1234, FloralRavage,
  OutroEphemeral,
]);
*/

// disabled with its Double rotations
/*
// her real 43311 build: resonator + talents + both Inherent Skills, weapon, mainslot echo,
// sonata pieces, mainstat/substat
export const CAMELLYA_DOUBLE_ALWAYS = new Loadout({
  id: 16031,
  resonator: CAMELLYA_RESONATOR,
  weapons: [RED_SPRING, EMERALD_OF_GENESIS, LUMINGLOSS],
  echoes: new Echoes({
    sets: [new EchoLoadout(NM_CROWNLESS_MAINSLOT, HAVOC_ECLIPSE_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Havoc3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Liberation, Substat.Skill),
  }),
  rotation: { 0: CM_ROTATION_DOUBLE_FAST_SUP, 6: CM_ROTATION_DOUBLE_S6 },
  sequences: CM_SEQUENCES,
});
*/

// disabled with its Double rotation
/*
// her real 43311 build: resonator + talents + both Inherent Skills, weapon, mainslot echo,
// sonata pieces, mainstat/substat
export const CAMELLYA_DOUBLE_123S6 = new Loadout({
  id: 16032,
  resonator: CAMELLYA_RESONATOR,
  weapons: [RED_SPRING, EMERALD_OF_GENESIS, LUMINGLOSS],
  echoes: new Echoes({
    sets: [new EchoLoadout(NM_CROWNLESS_MAINSLOT, HAVOC_ECLIPSE_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Havoc3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Liberation, Substat.Skill),
  }),
  rotation: { 0: CM_ROTATION_DOUBLE, 6: CM_ROTATION_16s_S6 },
  sequences: CM_SEQUENCES,
});
*/

export const CAMELLYA_123_ALWAYS_OUTRO = new Loadout({
  id: 16033,
  resonator: CAMELLYA_RESONATOR,
  weapons: [RED_SPRING, EMERALD_OF_GENESIS, LUMINGLOSS],
  echoes: new Echoes({
    sets: [new EchoLoadout(NM_CROWNLESS_MAINSLOT, HAVOC_ECLIPSE_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Havoc3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Liberation, Substat.Skill),
  }),
  rotation: { 0: CM_ROTATION_16s, 6: CM_ROTATION_16s_S6 },
  sequences: CM_SEQUENCES,
});
