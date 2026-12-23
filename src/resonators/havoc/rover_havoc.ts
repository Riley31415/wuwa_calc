import { Rarity, Stat, EnemyStat, Attribute, WeaponType, Type, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence, Debuff } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { casting, runningAction, resetCooldown, currentMember, applyCurrent, applyEnemy, isHeld, addGain, addStat, addEnemyStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { DODGE, SWAP, ActionGroup, Action, Cooldown, JUMP } from "../../engine/def/action.js";
import { START, SWAPIN } from "../../engine/def/markers.js";
import { pickInput } from "../../engine/play/inputs.js";
import { HEALS } from "../../engine/def/status.js";
import { EMERALD_OF_GENESIS } from "../../weapons/standard.js";
import { BLAZING_BRILLIANCE, RED_SPRING } from "../../weapons/sword.js";
import { LUMINGLOSS } from "../../weapons/battlepass.js";
import { NM_CROWNLESS_MAINSLOT, HAVOC_ECLIPSE_5PC, NM_CROWNLESS } from "../../echoes/jinzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { timed } from "../timed.js";
import FRAMES from "../../../import/1604.json" with { type: "json" };

function roverAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Havoc, scaling: Scaling.Atk, ...def });
}

const DARK_SURGE = new Buff({
  name: "Havoc Rover: Dark Surge",
  // a stand-in: the kit states no duration
  duration: 60 * 12,
});
const BA1 = roverAction("Tuneslayer 1", timed(FRAMES["1604001 AM_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded, lacks: DARK_SURGE }));
const BA2 = roverAction("Tuneslayer 2", timed(FRAMES["1604002 AM_Attack02"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA1] }));
const BA3 = roverAction("Tuneslayer 3", timed(FRAMES["1604003 AM_Attack03"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA2] }));

const MA = roverAction("Plunging Attack", timed(FRAMES["1604103 AM_AirAttack_End midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, lacks: DARK_SURGE, endPosition: Position.Grounded }));
const MA_SWAPIN = MA.variant(MA.label, timed(FRAMES["1604103 AM_AirAttack_End midair"], { input: Input.SwapIn }));
MA_SWAPIN.formOf = MA;
const DC =roverAction("Tuneslayer", timed(FRAMES["1604501 AM_LimitAttack01"], { cast: Cast.DodgeCounter }));
const HA = roverAction("Attack", timed(FRAMES["1604114 AM_Skill01"], { cast: Cast.Heavy }));
const BA4 = roverAction("Tuneslayer 4", timed(FRAMES["1604021 AM_Attack05"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA3, HA] }));
const BA5 = roverAction("Tuneslayer 5", timed(FRAMES["1604022 AM_Attack04"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA4] }));

const FHA = roverAction("Devastation", timed(FRAMES["1604106 AM_Ex_Skill01_01"], { cast: Cast.Heavy, inputPriority: 1,
    minForte1: 100, node: Node.Forte, updateBuffs: () => {
    applyCurrent(DARK_SURGE, 1);
    if (isHeld(ROVER_S2)) resetCooldown(Skill);
  }, castForte1: -100 }));

const EMA = roverAction("Umbra Plunge", timed(FRAMES["1604107 AM_Ex_AirAttack_End midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, holds: DARK_SURGE, endPosition: Position.Grounded,
  node: Node.Forte }));
const EDC = roverAction("Umbra", timed(FRAMES["1604502 AM_LimitAttack02"], { cast: Cast.DodgeCounter, holds: DARK_SURGE,
  node: Node.Forte }));

const EHA = roverAction("Umbra", timed(FRAMES["1604123 AM_Skill01"], { cast: Cast.Heavy, inputPriority: 2,
  holds: DARK_SURGE, node: Node.Forte }));

const EBA1 = roverAction("Umbra 1", timed(FRAMES["1604006 AM_Ex_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded, holds: DARK_SURGE, node: Node.Forte }));
const EBA2 = roverAction("Umbra 2", timed(FRAMES["1604007 AM_Ex_Attack02"], { cast: Cast.Basic, inputPriority: 1,
  after: [EBA1], holds: DARK_SURGE, node: Node.Forte }));
const EHA2 = roverAction("Umbra: Thwackblade", timed(FRAMES["1604124 AM_Ex_Skill01_02 命中"],
  { cast: Cast.Heavy, input: [Input.BasicHold, Input.Basic], inputPriority: 10, after: [EHA], holds: DARK_SURGE,
  node: Node.Forte }));
const EBA3 = roverAction("Umbra 3", timed(FRAMES["1604008 AM_Ex_Attack03"], { cast: Cast.Basic, inputPriority: 1,
  after: [EBA2, EHA2], holds: DARK_SURGE, node: Node.Forte }));
const EBA4 = roverAction("Umbra 4", timed(FRAMES["1604009 AM_Ex_Attack04"], { cast: Cast.Basic, inputPriority: 1,
  after: [EBA3], holds: DARK_SURGE, node: Node.Forte }));
const EBA5 = roverAction("Umbra 5", timed(FRAMES["1604011 AM_Ex_Attack05"], { cast: Cast.Basic, inputPriority: 1,
  after: [EBA4], holds: DARK_SURGE, node: Node.Forte, bullets: [{ hit: 1, updateDebuffs: () => applyCurrent(HEALS,
  1) }] }));

const SKILL_CD = new Cooldown({ frames: 60 * 12 });
const Skill = roverAction("Wingblade", timed(FRAMES["1604101 AM_Skill02"], { cast: Cast.Skill, cooldown: SKILL_CD }));
const ESkill = roverAction("Umbra: Lifetaker", timed(FRAMES["1604122 AM_Ex_Skill02 命中"],
  { cast: Cast.Skill, inputPriority: 1, holds: DARK_SURGE, cooldown: SKILL_CD, node: Node.Forte }));

const Liberation = roverAction("Deadening Abyss", timed(FRAMES["1604301 AM_Burst01"], { cast: Cast.Liberation,
  cooldown: 60 * 16 }));

const Intro = roverAction("Instant of Annihilation", timed(FRAMES["1604302 AM_SkillQte"],
  { cast: Cast.Intro, endPosition: Position.Midair }));
const Outro = roverAction("Soundweaver", { cast: Cast.Outro, type: Type.Outro, bullets: [{ hitFrame: 0, mv: 42990 }]});

const RH_INHERENT_1 = new Inherent({
  name: "Inherent: Metamorph",
  applyStats: () => { if (isHeld(DARK_SURGE)) addStat(Stat.DmgBonus, 20, Attribute.Havoc); },
});
const RH_INHERENT_2 = new Inherent({
  name: "Inherent: Bleak Crescendo",
  updateDebuffs: () => {
    if (isHeld(DARK_SURGE) && casting(Cast.Basic)) addGain({ energy: 100 });
  }
});

const S4_RES_SHRED = new Debuff({
  name: "Havoc Rover S4: Annihilated Silence",
  duration: 60 * 20,
  applyStats: () => addEnemyStat(EnemyStat.ResReduce, 10, Attribute.Havoc),
});

const ROVER_TALENTS = new Talent({
  name: "Havoc Rover: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.DmgBonus, 12, Attribute.Havoc]],
});

const ROVER_HAVOC_RESONATOR = new Resonator({
  id: 1604,
  body: Body.FemaleM,
  release: 1.0,
  name: "Havoc Rover",
  altName: "Rover: Havoc",
  talent: ROVER_TALENTS,
  inherent1: RH_INHERENT_1,
  inherent2: RH_INHERENT_2,
  element: Attribute.Havoc,
  weapon: WeaponType.Sword,
  color: "#c63a9c",
  actions: [BA1, BA2, BA2.onInput(Input.SwapIn, timed(FRAMES["1604002 AM_Attack02"], { castPosition: Position.Grounded,
    lacks: DARK_SURGE })), BA3, BA4, BA5,
    MA, MA_SWAPIN, DC, HA, FHA, EBA1, EBA2, EBA2.onInput(Input.SwapIn, timed(FRAMES["1604007 AM_Ex_Attack02"],
      { castPosition: Position.Grounded, holds: DARK_SURGE })), EBA3, EBA4,
    EBA5, EMA, EMA.swapIn(), EDC, EHA, EHA2, Skill, ESkill, Liberation, Intro, Outro],
  maxEnergy: 12500,
  maxForte1: 100,
  tier: Rarity.FreeS6,

  stats: [[Stat.BaseHp, 10825], [Stat.BaseAtk, 412.5], [Stat.BaseDef, 1258.8866]],
});

const ROVER_S1 = new Sequence({
  name: "Havoc Rover S1: Cryptic Insight", stats: [[Stat.DmgBonus, 30, Type.Skill]],
});

const ROVER_S2 = new Sequence({ name: "Havoc Rover S2: Waning Crescent" });

const ROVER_S3 = new Sequence({ name: "Havoc Rover S3: Surging Resonance" });

const ROVER_S4 = new Sequence({
  name: "Havoc Rover S4: Annihilated Silence",
  afterAction: () => {
    if (runningAction(FHA) || runningAction(Liberation)) applyEnemy(S4_RES_SHRED, 1);
  },
});

const ROVER_S5 = new Sequence({
  name: "Havoc Rover S5: Aeon Symphony",
  applyStats: () => { if (runningAction(EBA5)) addStat(Stat.MulMv, 50); },
});

const ROVER_S6 = new Sequence({
  name: "Havoc Rover S6: Ebbing Undercurrent",
  applyStats: () => { if (isHeld(DARK_SURGE)) addStat(Stat.CritRate, 25); },
});

const BA23 = new ActionGroup([BA2, BA3]);
const BA123 = new ActionGroup([BA1, BA2, BA3]);
const EBA12345 = new ActionGroup([EBA1, EBA2, EBA3, EBA4, EBA5]);

const OutroOrSwap = new Action("Outro Or Swap Resolver", { cast: Cast.Outro, resolve: () => pickInput(currentMember(),
  Input.SwapOut)! });

const RH_ROTATION = new Rotation([
  START, BA2.insta(), Liberation, Skill.insta(), SWAP,
  
  SWAPIN, BA23, JUMP,
  Intro, MA, Skill, NM_CROWNLESS.commit(0, DODGE),
  BA123, FHA, NM_CROWNLESS.commit(0, DODGE),
  EBA12345, ESkill, Liberation,
  EBA12345, OutroOrSwap,
]);

export const ROVER_HAVOC = new Loadout({
  id: 16041,
  resonator: ROVER_HAVOC_RESONATOR,
  weapons: [RED_SPRING, EMERALD_OF_GENESIS, BLAZING_BRILLIANCE, LUMINGLOSS],
  echoes: new Echoes({
    sets: [new EchoLoadout(NM_CROWNLESS_MAINSLOT, HAVOC_ECLIPSE_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Havoc3, Mainstat.ATK1),
    substats: substats(Substat.CritRate, Substat.CritDmg, Substat.Basic, Substat.AtkPct, Substat.FlatAtk,
      Substat.Skill),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.Basic, Substat.AtkPct, Substat.FlatAtk,
      Substat.Skill, Substat.Heavy),
  }),
  rotation: { 6: RH_ROTATION },
  sequences: [ROVER_S1, ROVER_S2, ROVER_S3, ROVER_S4, ROVER_S5, ROVER_S6],
});

export const ROVER_HAVOC_SUB = new Loadout({
  id: 16042,
  resonator: ROVER_HAVOC_RESONATOR,
  weapons: [EMERALD_OF_GENESIS, RED_SPRING, BLAZING_BRILLIANCE, LUMINGLOSS],
  echoes: new Echoes({
    sets: [new EchoLoadout(NM_CROWNLESS_MAINSLOT, HAVOC_ECLIPSE_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Havoc3, Mainstat.ATK1),
    substats: substats(Substat.CritRate, Substat.CritDmg, Substat.Basic, Substat.AtkPct, Substat.FlatAtk,
      Substat.Skill),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.Basic, Substat.AtkPct, Substat.FlatAtk,
      Substat.Skill, Substat.Heavy),
  }),
  rotation: { 6: RH_ROTATION },
  sequences: [ROVER_S1, ROVER_S2, ROVER_S3, ROVER_S4, ROVER_S5, ROVER_S6],
});
