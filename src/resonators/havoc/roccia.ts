import { Stat, Attribute, WeaponType, Type, Cast, Input, Node, Scaling, BuffTarget, Position, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence, matrix } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { currentCast, casting, onAction, runningAction, currentTeam, queueQTE, queueOn, applyCurrent, applyTeam, isHeld, revokeCurrent, addGain, forte1, addStat, frozenStacks } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { DODGE, ActionGroup, Action, JUMP } from "../../engine/def/action.js";
import { SWAPIN } from "../../engine/def/markers.js";
import { TRAGICOMEDY } from "../../weapons/gauntlet.js";
import { NEW_STD_GAUNTLET, ABYSS_SURGES } from "../../weapons/standard.js";
import { NM_HERON_MAINSLOT, MIDNIGHT_VEIL_5PC, NM_HERON } from "../../echoes/rinascita.js";
import { MOONLIT_CLOUDS_5PC, HERON_MAINSLOT, BELL_BORNE_GEOCHELONE_MAINSLOT, HAVOC_ECLIPSE_5PC, NM_CROWNLESS_MAINSLOT, HERON, BELL_BORNE_GEOCHELONE, NM_CROWNLESS } from "../../echoes/jinzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { tuneBreak } from "../../engine/def/tunebreak.js";
import { timed } from "../timed.js";
import FRAMES from "../../../import/1606.json" with { type: "json" };

function rocciaAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Havoc, scaling: Scaling.Atk, ...def });
}

const BEYOND_IMAGINATION = new Buff({ name: "Roccia: Beyond Imagination", lostOnSwap: true });

const BA1 = rocciaAction("Pero, Easy 1", timed(FRAMES["1606001 AM_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded }));
const BA2 = rocciaAction("Pero, Easy 2", timed(FRAMES["1606002 AM_Attack02"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA1] }));
const BA3 = rocciaAction("Pero, Easy 3", timed(FRAMES["1606003 AM_Attack03"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA2] }));
const MA = rocciaAction("Pero, Easy Plunge", timed(FRAMES["1606015 AM_AirAttack01_End midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, lacks: BEYOND_IMAGINATION, endPosition: Position.Grounded }));
const DC = rocciaAction("Pero, Easy", timed(FRAMES["1606022 AM_Attack02_LimitDodge"], { cast: Cast.DodgeCounter }));

const HA = rocciaAction("Pero, Easy", { cast: Cast.Heavy, castStamina: -1000, totalFrames: 16,
  castPriority: 2 });
const HALoop = rocciaAction("Pero, Easy (Loop)", { cast: Cast.Heavy, type: null, staminaRate: -1500, totalFrames: 12,
  castPriority: 2, bullets: [{ hitFrame: 1, element: null, type: null, subtype: null,
  forte1: 19 }] });
HALoop.setAfter([HA, HALoop]);
const HAEnd = rocciaAction("Pero, Easy (End)", timed(FRAMES["1606014 AM_Attack05_01_End_02"],
  { cast: Cast.Heavy, after: [HA, HALoop], bullets: [
    // the release's own +100 is banked by now, so 100 at release reads 200 here
    { hitFrame: 30, element: null, type: null, subtype: null, updateDebuffs: () => {
      if (forte1() >= 200) applyCurrent(BEYOND_IMAGINATION, 1);
    } }] }));

const Skill = rocciaAction("Acrobatic Trick", timed(FRAMES["1606009 AM_Skill01"],
  { cast: Cast.Skill, endPosition: Position.Midair, cooldown: 60 * 10, castForte1: 100,
  updateBuffs: () => applyCurrent(BEYOND_IMAGINATION, 1) }));

const landed = (): void => revokeCurrent(BEYOND_IMAGINATION);
const relaunchOnImagination = (): void => {
  if (forte1() >= 100) applyCurrent(BEYOND_IMAGINATION, 1);
};
const relaunchInGoldenWings = (): void => {
  if (isHeld(GOLDEN_WINGS)) applyCurrent(BEYOND_IMAGINATION, 1);
};
const FBA1 = rocciaAction("Real Fantasy 1", timed(FRAMES["1606007 AM_AirAttack01Pro_End_LV1 midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, minForte1: 100, holds: BEYOND_IMAGINATION, node: Node.Forte,
  type: Type.Heavy, bullets: [{ hit: 1, updateDebuffs: landed }, { hitFrame: 54, element: null, type: null,
  subtype: null, updateDebuffs: relaunchOnImagination }] }));
const FBA2 = rocciaAction("Real Fantasy 2", timed(FRAMES["1606020 AM_AirAttack01Pro_End_LV2 midair"],
  { cast: Cast.Basic, inputPriority: 1, after: [FBA1], castPosition: Position.Midair, minForte1: 100,
  holds: BEYOND_IMAGINATION, node: Node.Forte, type: Type.Heavy, bullets: [{ hit: 1, updateDebuffs: landed },
  { hitFrame: 52, element: null, type: null, subtype: null, updateDebuffs: relaunchOnImagination }] }));
const FBA3 = rocciaAction("Real Fantasy 3", timed(FRAMES["1606021 AM_AirAttack01Pro_End_LV3 midair"],
  { cast: Cast.Basic, inputPriority: 1, after: [FBA2], castPosition: Position.Midair, minForte1: 100,
  holds: BEYOND_IMAGINATION, endPosition: Position.Grounded, node: Node.Forte, type: Type.Heavy,
  bullets: [{ hit: 1, updateDebuffs: landed }] }));
// the Fail rows are an outcome, not a state: disabled
// const FBA1Fail = FBA1.variant("Forte Basic - Real Fantasy 1 (Fail)", { valid: () => false, endPosition:
// Position.Grounded, totalFrames: 83, animPriority: { 39: 2 }, castPriority: 6, bullets: FBA1.def.bullets!.slice(0, 1)
// });
// const FBA2Fail = FBA2.variant("Forte Basic - Real Fantasy 2 (Fail)", { valid: () => false, endPosition:
// Position.Grounded, totalFrames: 83, animPriority: { 39: 2 }, castPriority: 6, bullets: FBA2.def.bullets!.slice(0, 1)
// });

const Liberation = rocciaAction("Commedia Improvviso!", timed(FRAMES["1606010 AM_Burst01"], { cast: Cast.Liberation,
  cooldown: 60 * 20, type: Type.Heavy, updateBuffs: () => applyTeam(COMMEDIA_TEAM_ATK) }));

const Intro = rocciaAction("Pero, Help", timed(FRAMES["1606024 AM_SkillQte"], { cast: Cast.Intro }));
const BA4 = rocciaAction("Pero, Easy 4", timed(FRAMES["1606004 AM_Attack04_NoWeapon"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA3, Intro] }));
const Outro = rocciaAction("Applause, Please!", { cast: Cast.Outro,
  updateBuffs: () => queueQTE(APPLAUSE_HANDOFF)
});

const MAGIC_BOX = rocciaAction("Super Attractive Magic Box", { castPriority: 6,
  cast: Cast.Echo, type: Type.Utility, scaling: Scaling.Fixed, bullets: [{ hitFrame: 0, mv: 10000 }],
});

const IMMERSIVE_PERFORMANCE = new Buff({
  name: "Inherent: Immersive Performance",
  duration: 60 * 12,
  stats: [[Stat.BonusAtk, 20]],
});
const RC_INHERENT_1 = new Inherent({
  name: "Inherent: Immersive Performance",
  updateBuffs: () => { if (casting(Cast.Skill) || casting(Cast.Heavy)) applyCurrent(IMMERSIVE_PERFORMANCE, 1); },
});

const COMMEDIA_TEAM_ATK = new Buff({
  name: "Roccia: Commedia Improvviso!",
  duration: 60 * 30,
  stats: [[Stat.FlatAtk, 200]],
});

const APPLAUSE_HANDOFF = new Buff({
  name: "Roccia: Outro",
  duration: 60 * 14,
  stats: [[Stat.Amp, 20, Attribute.Havoc], [Stat.Amp, 25, Type.Basic]],
  lostOnSwap: true,
});

const RC_INHERENT_2 = new Inherent({
  name: "Inherent: Super Attractive Magic Box",
  updateGlobal: () => {
    const acting = currentTeam().slot;
    const handed = acting.isHeld(APPLAUSE_HANDOFF) || currentTeam().qteQueue.includes(APPLAUSE_HANDOFF);
    if (currentCast().input === Input.Intro && handed) queueOn(acting.resonator!, MAGIC_BOX);
  },
});

const ROCCIA_TALENTS = new Talent({
  name: "Roccia: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.CritDmg, 16]],
});

const ROCCIA_MATRIX = matrix("Roccia", 20, {
  updateBuffs: () => { if (casting(Cast.Liberation)) applyTeam(ROCCIA_MATRIX_TEAM); },
});

function realFantasy(): boolean {
  return runningAction(FBA1) || runningAction(FBA2) || runningAction(FBA3) || runningAction(FBA3Success);
}

const RC_S1 = new Sequence({
  name: "Roccia S1: When Shadows Engulf the Hull",
  updateBuffs: () => {
    if (runningAction(Skill)) addGain({ forte1: 100, concerto: 1000 });
  },
});

const LUCEANITE_GLEAMS = new Buff({
  name: "Roccia S2: When the Luceanite Gleams", maxStacks: 3, duration: 60 * 30,
  applyStats: () => { const n = frozenStacks(); addStat(Stat.DmgBonus, 10 * n + (n >= 3 ? 10 : 0), Attribute.Havoc); },
});
const RC_S2 = new Sequence({
  name: "Roccia S2: When the Luceanite Gleams",
  grants: [{ on: () => realFantasy(), buff: LUCEANITE_GLEAMS, to: BuffTarget.Team }],
});

const HEART_SEES = new Buff({
  name: "Roccia S3: When the Heart Sees and Hands Feel",
  duration: 60 * 15,
  stats: [[Stat.CritRate, 10], [Stat.CritDmg, 30]],
});
const RC_S3 = new Sequence({
  name: "Roccia S3: When the Heart Sees and Hands Feel",
  grants: [{ on: onAction(Intro), buff: HEART_SEES }],
});

const WONDERS_GATHER = new Buff({
  name: "Roccia S4: When Wonders Gather in the Box",
  duration: 60 * 12,
  applyStats: () => {
    if (realFantasy() || runningAction(RealityRecreation) || runningAction(RealityRecreationFail)) addStat(Stat.MulMv,
      60);
  },
});
const RC_S4 = new Sequence({
  name: "Roccia S4: When Wonders Gather in the Box",
  grants: [{ on: onAction(Skill), buff: WONDERS_GATHER }],
});

const RC_S5 = new Sequence({
  name: "Roccia S5: When Dreams Are Reborn on Stage",
  applyStats: () => {
    if (runningAction(Liberation)) addStat(Stat.MulMv, 20);
    if (runningAction(HAEnd)) addStat(Stat.MulMv, 80);
  },
});

const GOLDEN_WINGS = new Buff({
  name: "Roccia S6: When the Golden Wings Fly",
  duration: 60 * 12,
  applyStats: () => { if (realFantasy()) addStat(Stat.DefIgnore, 60); },
});
// Golden Wings less 55 frames: held at the cast, the wings still stand on its frame-55 relaunch.
const GOLDEN_WINGS_RELAUNCH = new Buff({ name: "Roccia S6: Golden Wings (relaunch)", duration: 60 * 12 - 55 });
const FBA3Success = FBA3.variant("Real Fantasy 3 (Success)", { inputPriority: 2, after: [FBA2],
  castPosition: Position.Midair, minForte1: 100, holds: [BEYOND_IMAGINATION, GOLDEN_WINGS], endPosition: undefined,
  chainFrames: undefined, totalFrames: 66, animPriority: { 72: 5 }, castPriority: 6, bullets: [
    ...FBA3.def.bullets!,
    { hitFrame: 56, element: null, type: null, subtype: null, updateDebuffs: relaunchInGoldenWings },
  ] });

const RealityRecreation = rocciaAction("Reality Recreation (S6)",
  timed(FRAMES["1606027 AM_AirAttack01Pro_End_GM6 midair"], { cast: Cast.Basic, inputPriority: 1,
  castPosition: Position.Midair, holds: GOLDEN_WINGS_RELAUNCH, node: Node.Forte, type: Type.Heavy,
  bullets: [{ hit: 1, updateDebuffs: landed }, { hitFrame: 55, element: null, type: null, subtype: null,
  updateDebuffs: relaunchInGoldenWings }] }));
RealityRecreation.setAfter([FBA3Success, RealityRecreation]);
// `variant()` drops all the base's conditions once one is overridden, so they are repeated here
const RealityRecreationFail = RealityRecreation.variant("Reality Recreation (S6 Fail)",
  { after: [FBA3Success, RealityRecreation], castPosition: Position.Midair,
  holds: GOLDEN_WINGS, lacks: GOLDEN_WINGS_RELAUNCH, endPosition: Position.Grounded, chainFrames: 86, totalFrames: 94,
    animPriority: { 43: 2 }, castPriority: 6, bullets: RealityRecreation.def.bullets!.slice(0, 1) });

const ROCCIA_RESONATOR = new Resonator({
  id: 1606,
  body: Body.FemaleS,
  release: 2.05,
  name: "Roccia",
  matrix: ROCCIA_MATRIX,
  talent: ROCCIA_TALENTS,
  inherent1: RC_INHERENT_1,
  inherent2: RC_INHERENT_2,
  element: Attribute.Havoc,
  weapon: WeaponType.Gauntlets,
  color: "#9634b2",
  actions: [BA1, BA2, BA2.onInput(Input.SwapIn, timed(FRAMES["1606002 AM_Attack02"],
    { castPosition: Position.Grounded })), BA3, BA4, MA, MA.swapIn(), DC, HA,
    HALoop, HAEnd, Skill, FBA1, FBA2, FBA3,
    RealityRecreation, Liberation, Intro, Outro, FBA3Success, RealityRecreationFail, tuneBreak(94, 94, [0, 94], [0, 70],
    [[72, 160000]])],
  maxEnergy: 12500,
  maxForte1: 300,

  stats: [[Stat.BaseHp, 12250], [Stat.BaseAtk, 375], [Stat.BaseDef, 1197.7756]],
});
const RC_S6 = new Sequence({
  name: "Roccia S6: When the Golden Wings Fly",
  grants: [{ on: onAction(Liberation), buff: GOLDEN_WINGS }, { on: onAction(Liberation), buff: GOLDEN_WINGS_RELAUNCH }],
});

const RC_SEQUENCES = [RC_S1, RC_S2, RC_S3, RC_S4, RC_S5, RC_S6];

const BA23 = new ActionGroup([BA2, BA3]);
const BA234 = new ActionGroup([BA2, BA3, BA4]);
const FBA123 = new ActionGroup([FBA1, FBA2, FBA3]);
const FBA123Success = new ActionGroup([FBA1, FBA2, FBA3Success], "Real Fantasy 123 (Success)");

const RC_ROTATION = new Rotation([
  SWAPIN,
  BA234,
  Liberation,
  Skill.insta(DODGE), JUMP, FBA123,
  NM_HERON.insta(), HERON.insta(), BELL_BORNE_GEOCHELONE, NM_CROWNLESS,
  Outro,

  Intro, BA4,
  Liberation,
  Skill.insta(DODGE), JUMP, FBA123,
  NM_HERON.insta(), HERON.insta(), BELL_BORNE_GEOCHELONE, NM_CROWNLESS,
  Outro,
]);

const RC_ROTATION_S1 = new Rotation([
  SWAPIN,
  BA23,
  Skill.insta(DODGE), JUMP, FBA123,
  Liberation, NM_HERON.insta(), HERON.insta(), BELL_BORNE_GEOCHELONE, NM_CROWNLESS,
  Outro,

  Intro,
  Skill.insta(DODGE), JUMP, FBA123,
  Liberation, NM_HERON.insta(), HERON.insta(), BELL_BORNE_GEOCHELONE, NM_CROWNLESS,
  Outro,
]);

const RC_ROTATION_S6_MDPS = new Rotation([
  Intro, BA4, Liberation,
  Skill.insta(DODGE), JUMP, FBA123Success,
  RealityRecreation, RealityRecreation, RealityRecreation, RealityRecreation,
  RealityRecreation, RealityRecreation, RealityRecreation,
  RealityRecreationFail,
  Outro,
]);

const ROCCIA_MATRIX_TEAM = new Buff({
  name: "Roccia: Matrix Buff", duration: 60 * 30,
  stats: [[Stat.DmgBonus, 20, Attribute.Havoc]],
});

export const ROCCIA = new Loadout({
  id: 16061,
  minCritRate: 70,
  resonator: ROCCIA_RESONATOR,
  weapons: [TRAGICOMEDY, NEW_STD_GAUNTLET, ABYSS_SURGES],
  echoes: new Echoes({
    sets: [
    new EchoLoadout(NM_HERON_MAINSLOT, MIDNIGHT_VEIL_5PC),
    new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC),
    new EchoLoadout(BELL_BORNE_GEOCHELONE_MAINSLOT, MOONLIT_CLOUDS_5PC),
  ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Havoc3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Heavy, Substat.FlatAtk,
      Substat.Skill),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Heavy, Substat.FlatAtk,
      Substat.Skill, Substat.Basic),
  }),
  rotation: { 0: RC_ROTATION, 1: RC_ROTATION_S1 },
  sequences: RC_SEQUENCES,
});

export const ROCCIA_MDPS = new Loadout({
  id: 16062,
  minCritRate: 70,
  resonator: ROCCIA_RESONATOR,
  weapons: [TRAGICOMEDY, NEW_STD_GAUNTLET, ABYSS_SURGES],
  echoes: new Echoes({
    sets: [
    new EchoLoadout(NM_CROWNLESS_MAINSLOT, HAVOC_ECLIPSE_5PC),
  ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Havoc3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Heavy, Substat.FlatAtk,
      Substat.Skill),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Heavy, Substat.FlatAtk,
      Substat.Skill, Substat.Basic),
  }),
  rotation: { 6: RC_ROTATION_S6_MDPS },
  sequences: RC_SEQUENCES,
});
