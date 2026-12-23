import { Rarity, Stat, Attribute, WeaponType, Type, Subtype, Cast, Node, Scaling, Position, Input, BuffTarget, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { after, runningAnyOf, onAction, queue, applyCurrent, isHeld, revokeCurrent, addGain, addStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { DODGE, SKIP, Action, ActionGroup, SUCCESSFUL_DODGE, withForward } from "../../engine/def/action.js";
import { plainDodge } from "../../engine/def/body.js";
import { OLD_FANG, LUSTROUS_RAZOR, NEW_STD_BRAUDBLADE } from "../../weapons/standard.js";
import { NM_MEPHIS_MAINSLOT, VOID_THUNDER_5PC, NM_MEPHIS } from "../../echoes/jinzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { AGES_OF_HARVEST, KUMOKIRI, WILDFIRE_MARK } from "../../weapons/broadblade.js";
import { apart, timedAs } from "../timed.js";
import FRAMES from "../../../import/1301.json" with { type: "json" };

const timed = timedAs({ forte1: null });

function calcharoAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Electro, scaling: Scaling.Atk, ...def });
}

const DEATHBLADE = new Buff({ name: "Calcharo: Deathblade Gear", duration: 60 * 11 });
const NECESSARY_MEANS = new Buff({ name: "Calcharo: Necessary Means (ready)" });
const EO_STAGE2 = new Buff({ lostOnSwap: true });
const EO_STAGE3 = new Buff({ lostOnSwap: true });

const BA1 = calcharoAction("Gnawing Fangs 1", timed(FRAMES["1301001 AM_Attack01_New"],
  { cast: Cast.Basic, castPosition: Position.Grounded }));
const BA2 = calcharoAction("Gnawing Fangs 2", timed(FRAMES["1301002 AM_Attack02_New"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA1] }));
const BA3 = calcharoAction("Gnawing Fangs 3", timed(FRAMES["1301003 AM_Attack03_New"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA2] }));
const BA4 = calcharoAction("Gnawing Fangs 4", timed(FRAMES["1301004 AM_Attack04_New"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA3] }));
const HA = calcharoAction("Gnawing Fangs", timed(FRAMES["1301649 AM_Attack10_1"], { cast: Cast.Heavy }));
const MA = calcharoAction("Gnawing Fangs", timed(FRAMES["1301300 AM_AirAttack_End midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, endPosition: Position.Grounded }));
const SuccessfulDodge = plainDodge(Body.MaleXL).variant("", { inputPriority: 0,
  chainFrames: undefined, totalFrames: 18 });
SuccessfulDodge.formOf = SUCCESSFUL_DODGE;
const SuccessfulDodgeF = withForward(SuccessfulDodge, plainDodge(Body.MaleXL, true).variant(
  "Forward", { inputPriority: 0 }));
const DC = calcharoAction("Gnawing Fangs", timed(FRAMES["1301700 AM_Attack04_LimitDodge"],
  { cast: Cast.DodgeCounter }));

const EOS = calcharoAction("Extermination Order 1", timed([FRAMES["1301610 AM_Skill01_New"],
    apart(FRAMES["1301911 AM_Skill01_Shadow_New"])], { cast: Cast.Skill, keepsChain: true, cooldown: 60 * 10,
    updateBuffs: () => {
  applyCurrent(EO_STAGE2, 1);
}, bullets: [{ hit: 1, updateDebuffs: () => {
      if (!isHeld(DEATHBLADE)) addGain({ forte1: 1 });
    } }] }));
const EOS2 = calcharoAction("Extermination Order 2", timed([FRAMES["1301620 AM_Skill02_New"],
    apart(FRAMES["1301912 AM_Skill02_Shadow_New"])], { cast: Cast.Skill, inputPriority: 1, holds: EO_STAGE2,
    keepsChain: true, updateBuffs: () => {
    revokeCurrent(EO_STAGE2);
    applyCurrent(EO_STAGE3, 1);
  }, bullets: [{ hit: 1, updateDebuffs: () => {
      if (!isHeld(DEATHBLADE)) addGain({ forte1: 1 });
    } }] }));
const EOS3 = calcharoAction("Extermination Order 3", timed(FRAMES["1301630 AM_Skill03_New"],
    { cast: Cast.Skill, inputPriority: 1, holds: EO_STAGE3, keepsChain: true, updateBuffs: () => {
  revokeCurrent(EO_STAGE3);
}, bullets: [{ hit: 1, updateDebuffs: () => {
      if (!isHeld(DEATHBLADE)) addGain({ forte1: 1 });
    } }] }));
const EXTERMINATION_ORDER = new Set<Action>([EOS, EOS2, EOS3]);

const Mercy = calcharoAction("Mercy", timed(FRAMES["1301650 AM_Attack10_2"], { cast: Cast.Heavy, inputPriority: 2,
  minForte1: 3, node: Node.Forte, castForte1: -3, castEnergy: 600 }));

const Liberation = calcharoAction("Phantom Etching", timed(FRAMES["1301400 AM_Burst01"], { cast: Cast.Liberation,
    cooldown: 60 * 20, resetForte2: true, castForte2: 5, updateBuffs: () => {
    applyCurrent(DEATHBLADE, 1);
    applyCurrent(NECESSARY_MEANS, 1);
  } }));

const HR1 = calcharoAction("Hounds Roar 1", timed(FRAMES["1301401 AM_Attack01_Burst"],
  { cast: Cast.Basic, inputPriority: 1, holds: DEATHBLADE, node: Node.Liberation, bullets: [{ hit: 1, forte2: 1 }] }));
const HR2 = calcharoAction("Hounds Roar 2", { cast: Cast.Basic, inputPriority: 2, after: [HR1], holds: DEATHBLADE,
  totalFrames: 31, animPriority: { 0: 2 }, node: Node.Liberation, bullets: [
    { hitFrame: 11, mv: 3523, energy: 25, concerto: 100, offtune: 800, forte2: 1 },
    { hitFrame: 11, mv: 5284, energy: 37, concerto: 150, offtune: 1200 },
    { hitFrame: 23, mv: 3523, energy: 25, concerto: 100, offtune: 800 },
    { hitFrame: 23, mv: 5284, energy: 37, concerto: 150, offtune: 1200 },
  ]});
const HR3 = calcharoAction("Hounds Roar 3", timed(FRAMES["1301403 AM_Attack03_Burst"],
  { cast: Cast.Basic, inputPriority: 2, after: [HR2], holds: DEATHBLADE, node: Node.Liberation,
  bullets: [{ hit: 1, forte2: 1 }] }));
const HR4 = calcharoAction("Hounds Roar 4", timed(FRAMES["1301404 AM_Attack04_Burst"],
  { cast: Cast.Basic, inputPriority: 2, after: [HR3], holds: DEATHBLADE, node: Node.Liberation,
  bullets: [{ hit: 1, forte2: 1 }] }));
const HR5 = calcharoAction("Hounds Roar 5", { cast: Cast.Basic, inputPriority: 2, after: [HR4], holds: DEATHBLADE,
  totalFrames: 55, animPriority: { 0: 2 }, node: Node.Liberation, bullets: [
    { hitFrame: 24, mv: 15019, energy: 106, concerto: 424, offtune: 3400, forte2: 1 },
    { hitFrame: 24, mv: 15019, energy: 106, concerto: 424, offtune: 3400 },
  ]});
const DBHA = calcharoAction("Gnawing Fangs (Deathblade Gear)", timed(FRAMES["1301648 AM_BurstAttack10_1"],
  { cast: Cast.Heavy, inputPriority: 1, holds: DEATHBLADE, node: Node.Liberation, type: Type.Liberation }));
const DBDC = calcharoAction("Gnawing Fangs (Deathblade Gear)", timed(FRAMES["1301800 AM_Attack04_Burst_LimitDodge"],
  { cast: Cast.DodgeCounter, inputPriority: 11, holds: DEATHBLADE, node: Node.Liberation, type: Type.Liberation }));

const UltimatumPhantom = calcharoAction("Forte Heavy - Death Messenger (S6 Phantom)",
  { node: Node.Forte, type: Type.Liberation, subtype: Subtype.Coordinated, bullets: [
    { hitFrame: 60, commitFrame: 0, mv: 10000 },
  ]});

const DeathMessenger = calcharoAction("Death Messenger", timed(FRAMES["1301651 AM_BurstAttack10_2"],
    { input: Input.Basic, inputPriority: 3, holds: DEATHBLADE, minForte2: 5, node: Node.Forte, cast: Cast.Heavy,
    type: Type.Liberation, castEnergy: 500, updateBuffs: () => {
    if (!isHeld(CA_S6)) return;
    queue(UltimatumPhantom);
    queue(UltimatumPhantom);
  } }));

const Intro = calcharoAction("Wanted Outlaw", { cast: Cast.Intro, totalFrames: 95,
  animPriority: { 0: 11 }, motionStop: [0, 46], blocks: { swap: 84 }, bullets: [
    { hitFrame: 44, mv: 5965, energy: 300, offtune: 3353 },
    { hitFrame: 48, mv: 3977, energy: 200, offtune: 2236 },
    { hitFrame: 59, mv: 5965, energy: 300, offtune: 3353 },
    { hitFrame: 62, mv: 3977, energy: 200, offtune: 2236 },
  ]});
const InterruptedIntro = calcharoAction("Wanted Outlaw (Interrupted)", { cast: Cast.Intro, inputPriority: 1,
  holds: NECESSARY_MEANS, lacks: DEATHBLADE, totalFrames: 0 });
const NecessaryMeans = calcharoAction("Necessary Means", timed(FRAMES["1301410 AM_Burst02"],
    { cast: Cast.Intro, input: Input.Auto, after: [InterruptedIntro], node: Node.Liberation, updateBuffs: () => {
  revokeCurrent(NECESSARY_MEANS);
} }));
const NecessaryMeansIfReady = new Action("Necessary Means Resolver", {
  resolve: () => (after(InterruptedIntro) ? NecessaryMeans : SKIP) });

const Outro = calcharoAction("Shadowy Raid", { cast: Cast.Outro, totalFrames: 0, type: Type.Outro,
  bullets: [{ hitFrame: 0, mv: 19598 }, { hitFrame: 0, mv: 39196 }]
});

const BLOODSHED_AWAKEN = new Buff({ name: "Inherent: Bloodshed Awaken", duration: 60 * 15,
  stats: [[Stat.DmgBonus, 10, Type.Liberation]] });
const CA_INHERENT_1 = new Inherent({
  name: "Inherent: Bloodshed Awaken",
  grants: [{ on: onAction(Mercy), buff: BLOODSHED_AWAKEN }],
});
const CA_INHERENT_2 = new Inherent({ name: "Inherent: Revenant Rush" });

const COVERT_NEGOTIATION_CD = new Buff({ duration: 60 * 20 });
const CA_S1 = new Sequence({
  name: "Calcharo S1: Covert Negotiation",
  afterHit: () => {
    if (!runningAnyOf(EXTERMINATION_ORDER) || isHeld(COVERT_NEGOTIATION_CD)) return;
    addGain({ energy: 1000 });
    applyCurrent(COVERT_NEGOTIATION_CD, 1);
  },
});
const ZERO_SUM_GAME = new Buff({ name: "Calcharo S2: Zero-Sum Game", duration: 60 * 15,
  stats: [[Stat.DmgBonus, 30, Type.Skill]] });
const CA_S2 = new Sequence({
  name: "Calcharo S2: Zero-Sum Game",
  grants: [{ on: onAction(Intro, NecessaryMeans), buff: ZERO_SUM_GAME }],
});
const CA_S3 = new Sequence({
  name: "Calcharo S3: Iron Fist Diplomacy",
  applyStats: () => { if (isHeld(DEATHBLADE)) addStat(Stat.DmgBonus, 25, Attribute.Electro); },
});
const DARK_ALLIANCE = new Buff({ name: "Calcharo S4: Dark Alliance", duration: 60 * 30,
  stats: [[Stat.DmgBonus, 20, Attribute.Electro]] });
const CA_S4 = new Sequence({
  name: "Calcharo S4: Dark Alliance",
  grants: [{ on: onAction(Outro), buff: DARK_ALLIANCE, to: BuffTarget.Team }],
});
const CA_S5 = new Sequence({
  name: "Calcharo S5: Unconventional Compact",
  stats: [[Stat.DmgBonus, 50, Type.Intro]],
});
const CA_S6 = new Sequence({ name: "Calcharo S6: The Ultimatum" });

const CALCHARO_TALENTS = new Talent({
  name: "Calcharo: Talents",
  stats: [[Stat.CritDmg, 16], [Stat.BonusAtk, 12]],
});

export const CALCHARO_RESONATOR = new Resonator({
  id: 1301,
  body: Body.MaleXL,
  release: 1.0,
  name: "Calcharo",
  stats: [[Stat.BaseHp, 10500], [Stat.BaseAtk, 437.5], [Stat.BaseDef, 1185.5534]],
  talent: CALCHARO_TALENTS,
  inherent1: CA_INHERENT_1,
  inherent2: CA_INHERENT_2,
  element: Attribute.Electro,
  weapon: WeaponType.Broadblade,
  color: "#795db5",
  actions: [BA1, BA2, BA2.onInput(Input.SwapIn, timed(FRAMES["1301002 AM_Attack02_New"],
    { castPosition: Position.Grounded })), BA3, BA4, HA, MA, MA.swapIn(), DC,
    EOS, EOS2, EOS3, Mercy, Liberation,
    HR1, HR2, HR3, HR4, HR5, DBHA, DBDC, DeathMessenger, Intro, InterruptedIntro, NecessaryMeans,
    Outro, SuccessfulDodge, SuccessfulDodgeF],
  maxEnergy: 12500,
  maxForte1: 3,
  maxForte2: 5,
  tier: Rarity.FreeS0,
});

const HR12 = new ActionGroup([HR1, HR2]);
const EOS123 = new ActionGroup([EOS, EOS2, EOS3]);

const CA_ROTATION = new Rotation([

  Intro, InterruptedIntro, NecessaryMeansIfReady,
  EOS123.hit(1),
  Liberation, DeathMessenger, 
  HR12.hit(1, DODGE), HR12.hit(1, DODGE), HR1, DeathMessenger, 
  HR12.hit(1, DODGE), HR12.hit(1, DODGE), HR1, DeathMessenger, Mercy,
  NM_MEPHIS.insta(), Outro,
]);

export const CALCHARO = new Loadout({
  id: 13011,
  resonator: CALCHARO_RESONATOR,
  weapons: [LUSTROUS_RAZOR, OLD_FANG[4]!, AGES_OF_HARVEST, WILDFIRE_MARK, NEW_STD_BRAUDBLADE, KUMOKIRI],
  echoes: new Echoes({
    sets: [new EchoLoadout(NM_MEPHIS_MAINSLOT, VOID_THUNDER_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Electro3, 
      Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Liberation, Substat.FlatAtk,
      Substat.Basic),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Liberation, Substat.FlatAtk,
      Substat.Basic, Substat.Heavy),
  }),
  rotation: CA_ROTATION,
  sequences: [CA_S1, CA_S2, CA_S3, CA_S4, CA_S5, CA_S6],
});

void [BA2, BA3, BA4, HA, MA, DBHA, DC, DBDC];
