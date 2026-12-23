import { Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, BuffTarget, Position, Body, Input } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { coordinatedBuff } from "../../engine/hooks/buffs.js";
import { casting, currentHit, onAction, runningAction, currentTeam, isActive, applied, inflicting, queue, queueQTE, addBuff, applyCurrent, applyEnemy, applyTeam, isHeld, revokeCurrent, stacksOf, forte2, setForte2, addGain, addStat, basicDmgBonus } from "../../engine/hooks/context.js";
import { BASIC_DMG_BONUS_INDEX } from "../../engine/state/row.js";
import { Rotation } from "../../engine/def/rotation.js";
import { DODGE, JUMP, ActionGroup, Action, Cooldown, withForward } from "../../engine/def/action.js";
import { DODGE_GRANTS, DODGE_LACKS } from "../../engine/def/dodge.js";
import { ActionField } from "../../engine/def/field.js";
import { applyHack, tuneHackResponse, TUNE_HACK_SHIFTING, TUNE_SHIFTABLE } from "../../engine/def/tunebreak.js";
import { SKULL_THRASHER } from "../../weapons/pistol.js";
import { NEW_STD_PISTOL, STATIC_MIST } from "../../weapons/standard.js";
import { HERON_MAINSLOT, STONEWALL_BRACER_MAINSLOT, MOONLIT_CLOUDS_5PC, LINGERING_TUNES_2PC, VOID_THUNDER_2PC, MOONLIT_CLOUDS_2PC, HERON, STONEWALL_BRACER_1 } from "../../echoes/jinzhou.js";
import { ADAM_SMASHER_MAINSLOT, SHATTERED_DREAMS_1PC, HYVATIA_MAINSLOT, NEONLIGHT_LEAP_5PC, REEL_2PC, HYVATIA } from "../../echoes/lahairoi.js";
import { InstaSummonEcho } from "../../echoes/echo.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { LUCY_RESONATOR } from "../spectro/lucy.js";
import { JINGRAN_RESONATOR } from "../fusion/jingran.js";
import { SWORN_VIGIL_2PC } from "../../echoes/mengzhou.js";
import { timedAs } from "../timed.js";
import FRAMES from "../../../import/1308.json" with { type: "json" };

const timed = timedAs({ forte2: null, forte3: null });

function rebeccaAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Electro, scaling: Scaling.Atk, ...def });
}

const HUNTRESS = new Buff({ name: "Rebecca: Huntress", stats: [[Stat.CritDmg, 30]] });
const GUTS = new Buff({ name: "Rebecca: Guts", stats: [[Stat.DefIgnore, 15]] });

const MK31_HMG = new Buff({ name: "Rebecca: Mk. 31 HMG", duration: 60 * 9.5 });

const HBA1 = rebeccaAction("Huntress 1", timed(FRAMES["1308101 AM_Attack01_S"],
  { cast: Cast.Basic, castPosition: Position.Grounded, holds: HUNTRESS, lacks: GUTS }));
const HBA2 = rebeccaAction("Huntress 2", timed(FRAMES["1308102 AM_Attack02_S"], { cast: Cast.Basic, inputPriority: 1,
  after: [HBA1], holds: HUNTRESS }));
const HBA3 = rebeccaAction("Huntress 3", timed(FRAMES["1308103 AM_Attack03_S_02"], { cast: Cast.Basic, inputPriority: 1,
  after: [HBA2], holds: HUNTRESS }));
const HHA = rebeccaAction("Huntress", timed(FRAMES["1308111 AM_Attack_Hold01_S"], { cast: Cast.Heavy, holds: HUNTRESS,
  type: Type.Basic }));
const EatLead = rebeccaAction("Eat Lead!: Huntress", timed(FRAMES["1308114 AM_Attack_Hold01_S_End"],
  { cast: Cast.Heavy, after: [HHA], holds: HUNTRESS }));
const HMA = rebeccaAction("Huntress Plunge", timed(FRAMES["1308131 AM_AirAttack_End_S midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, holds: HUNTRESS, endPosition: Position.Grounded }));

const GBA1 = rebeccaAction("Guts 1", timed(FRAMES["1308001 AM_Attack01_M"],
  { cast: Cast.Basic, castPosition: Position.Grounded, holds: GUTS }));
const GBA2 = rebeccaAction("Guts 2", timed(FRAMES["1308002 AM_Attack02_M"], { cast: Cast.Basic, inputPriority: 1,
  after: [GBA1], holds: GUTS }));
const GBA3 = rebeccaAction("Guts 3", timed(FRAMES["1308003 AM_Attack03_M"], { cast: Cast.Basic, inputPriority: 1,
  after: [GBA2], holds: GUTS }));
const GHA = rebeccaAction("Guts", timed(FRAMES["1308011 AM_Attack_Hold_M"], { cast: Cast.Heavy, holds: GUTS }));
const GMA = rebeccaAction("Guts Plunge", timed(FRAMES["1308031 AM_AirAttack_End_M midair"],
  { cast: Cast.Basic, inputPriority: 1, castPosition: Position.Midair, holds: GUTS, endPosition: Position.Grounded }));

const TO_GUTS = { updateBuffs: () => { revokeCurrent(HUNTRESS); applyCurrent(GUTS, 1); } };
const TO_HUNTRESS = { updateBuffs: () => { revokeCurrent(GUTS); applyCurrent(HUNTRESS, 1); } };
const SKILL_CD = new Cooldown({ frames: 60 });
const Skill = rebeccaAction("It's Big Boomin' Time!", timed(FRAMES["1308121 AM_Skill02"],
  { holds: HUNTRESS, cooldown: SKILL_CD, cast: Cast.Skill, ...TO_GUTS }));
const ESkill = rebeccaAction("Come 'n' Get Me!", timed(FRAMES["1308021 AM_Skill01_Start01"],
  { endPosition: Position.Grounded, holds: GUTS, cooldown: SKILL_CD, cast: Cast.Skill, ...TO_HUNTRESS }));

function hacksEvery3s(skill: string): { updateDebuffs: () => void } {
  const icd = new Buff({ name: `Rebecca: ${skill} (Hack cooldown)`, duration: 60 * 3 });
  return {
    updateDebuffs: () => {
      if (isHeld(icd)) return;
      applyCurrent(icd, 1);
      applyHack();
    },
  };
}
const FHAHunt = rebeccaAction("Rat-tat-tat!: Huntress", timed(FRAMES["1308112 AM_Attack_Hold_S_Ex"],
  { inputPriority: 1, minForte1: 12000, holds: HUNTRESS, node: Node.Forte, cast: Cast.Heavy, type: Type.Basic,
  ...hacksEvery3s("Rat-tat-tat!"), bullets: [{ hit: 5, forte2: 40 }] }));
const FHAGuts = rebeccaAction("Bang-bang-bang!: Guts", timed(FRAMES["1308012 AM_Attack_Hold_M_Ex"],
  { inputPriority: 1, minForte1: 12000, holds: GUTS, node: Node.Forte, cast: Cast.Heavy, type: Type.Basic,
  ...hacksEvery3s("Bang-bang-bang!"), bullets: [{ hit: 1, forte2: 40 }] }));

const Lib1 = rebeccaAction("Party 'til Dawn!", timed(FRAMES["1308301 AM_Burst01"], { cast: Cast.Liberation,
  updateBuffs: () => applyCurrent(MK31_HMG, 1) }));
const Lib2 = rebeccaAction("Mk. 31 HMG x5", { cast: Cast.Liberation, after: [Lib1], holds: MK31_HMG, endSkill: 0,
  type: Type.Basic, bullets: [
    { hitFrame: 0, mv: 2430, concerto: 56, offtune: 1609 },
    { hitFrame: 0, mv: 2430, concerto: 56, offtune: 1609 },
    { hitFrame: 0, mv: 2430, concerto: 56, offtune: 1609 },
    { hitFrame: 0, mv: 2430, concerto: 56, offtune: 1609 },
    { hitFrame: 0, mv: 2430, concerto: 56, offtune: 1609 },
  ]
});
const Lib3 = rebeccaAction("Mk. 31 HMG 1st Enhancement x5", { cast: Cast.Liberation, after: [Lib2], holds: MK31_HMG,
  endSkill: 0, type: Type.Basic, bullets: [
    { hitFrame: 0, mv: 4860, concerto: 112, offtune: 3218 },
    { hitFrame: 0, mv: 4860, concerto: 112, offtune: 3218 },
    { hitFrame: 0, mv: 4860, concerto: 112, offtune: 3218 },
    { hitFrame: 0, mv: 4860, concerto: 112, offtune: 3218 },
    { hitFrame: 0, mv: 4860, concerto: 112, offtune: 3218 },
  ]
});
const Lib4 = rebeccaAction("Mk. 31 HMG 2nd Enhancement x10", { cast: Cast.Liberation, after: [Lib3], holds: MK31_HMG,
  endSkill: 0, type: Type.Basic, bullets: [
    { hitFrame: 0, mv: 7290, concerto: 167, offtune: 4826 },
    { hitFrame: 0, mv: 7290, concerto: 167, offtune: 4826 },
    { hitFrame: 0, mv: 7290, concerto: 167, offtune: 4826 },
    { hitFrame: 0, mv: 7290, concerto: 167, offtune: 4826 },
    { hitFrame: 0, mv: 7290, concerto: 167, offtune: 4826 },
    { hitFrame: 0, mv: 7290, concerto: 167, offtune: 4826 },
    { hitFrame: 0, mv: 7290, concerto: 167, offtune: 4826 },
    { hitFrame: 0, mv: 7290, concerto: 167, offtune: 4826 },
    { hitFrame: 0, mv: 7290, concerto: 167, offtune: 4826 },
    { hitFrame: 0, mv: 7290, concerto: 167, offtune: 4826 },
  ]
});
const Boom = rebeccaAction("BOOM! Fireworks!", timed(FRAMES["1308302 AM_BurstAttack_Ex"], { input: Input.Auto,
  after: [Lib4], holds: MK31_HMG, type: Type.Basic, cast: Cast.Liberation, ...hacksEvery3s("BOOM! Fireworks!"),
  updateBuffs: () => revokeCurrent(MK31_HMG) }));
const BoomEarly = Boom.onInput(Input.LiberationHold, timed(FRAMES["1308302 AM_BurstAttack_Ex"], { holds: MK31_HMG }));

// Artificial, not in the kit: keeps her from arriving before Hot Hand has refilled to 120
const INTRO_CD = new Cooldown({ frames: 60 * 24 });
const Intro = rebeccaAction("Yo, It's Big Boomin' Time!", timed(FRAMES["1308511 AM_QTE_S"],
  { lacks: GUTS, cooldown: INTRO_CD, cast: Cast.Intro, ...hacksEvery3s("Yo, It's Big Boomin' Time!"), ...TO_GUTS }));
const EIntro = rebeccaAction("Hey, Leadhead, Come 'n' Get Me!", timed(FRAMES["1308501 AM_QTE_M_Start01"],
  { holds: GUTS, cooldown: INTRO_CD, cast: Cast.Intro, ...hacksEvery3s("Hey, Leadhead, Come 'n' Get Me!"),
  ...TO_HUNTRESS }));
const CominInHot = rebeccaAction("Comin' in Hot!: Huntress", { cast: Cast.Basic, inputPriority: 1,
  after: [ESkill, EIntro], castPosition: Position.Grounded, holds: HUNTRESS });
const HTD: Action = rebeccaAction("Tactical Dodge: Huntress", timed(FRAMES["1308411 AM_Dash_B_S"],
  { cast: Cast.GroundDodge, castPosition: Position.Grounded, holds: HUNTRESS, lacks: DODGE_LACKS, grants: DODGE_GRANTS,
  node: Node.Normal, type: Type.Basic }));
HTD.setAfter([HBA1, HBA2, HBA3, HHA, EatLead, CominInHot, HTD, Skill, ESkill, Intro, EIntro]);
const GTD: Action = rebeccaAction("Tactical Dodge: Guts", timed(FRAMES["1308401 AM_Dash_B_M"], { cast: Cast.GroundDodge,
  castPosition: Position.Grounded, holds: GUTS, lacks: DODGE_LACKS, grants: DODGE_GRANTS, node: Node.Normal,
  type: Type.Basic, keepsChain: true }));
GTD.setAfter([GBA1, GBA2, GBA3, GTD, Skill, ESkill, Intro, EIntro]);
const HTDF = withForward(HTD, HTD.variant(`${HTD.label} Forward`, timed(FRAMES["1308411 AM_Dash_B_S"], {})));
const GTDF = withForward(GTD, GTD.variant(`${GTD.label} Forward`, timed(FRAMES["1308401 AM_Dash_B_M"],
  { bullets: [{ hit: 1, ...GTD.def.bullets![0]! }] })));

const HUNTRESS_DODGES = new Set<Action>([HBA1, HBA2, HBA3, HHA, EatLead, CominInHot, HTD]);
const GUTS_DODGES = new Set<Action>([GBA1, GBA2, GBA3, GTD]);

const Outro = rebeccaAction("Preem Choom", { cast: Cast.Outro, endSkill: 0, type: Type.Outro,
  updateBuffs: () => {
    const st = currentTeam();
    const next = st.slots[(st.active + st.outroDir + st.slots.length) % st.slots.length]!;
    if (next.resonator?.name === "Lucy") applyTeam(REBECCA_TURRET_LUCY, 4);
    else applyTeam(REBECCA_TURRET, 14);
    queueQTE(EDGERUNNER_BONDS);
  }
});
const TURRET_FIELD = new ActionField("Rebecca: Outro Turret");
const TurretTick = rebeccaAction("Outro - Preem Choom: Turret", { type: Type.Outro, bullets: [{ hitFrame: 0, mv: 250 }],
  field: TURRET_FIELD });
const TurretTickLucy = TurretTick.variant("Outro - Preem Choom: Turret (Enhanced)", {
  applyStats: () => addStat(Stat.MulMv, 250),
});
const REBECCA_TURRET = coordinatedBuff("Rebecca: Outro Turret", 14, () => REBECCA_RESONATOR, TurretTick, { hits: 5 });
const REBECCA_TURRET_LUCY = coordinatedBuff("Rebecca: Outro Turret (Lucy)", 4, () => REBECCA_RESONATOR, TurretTickLucy,
  { hits: 5 });

const Meltdown = rebeccaAction("Meltdown", {
  endSkill: 0,
  node: Node.Forte, cast: Cast.HackResponse, type: Type.Hack, scaling: Scaling.Tune,
    bullets: [{ hitFrame: 0, mv: 235889 }],
});

const A_GIRL = new Buff({
  name: "Rebecca: A Girl Gets What She Wants!",
  duration: 60 * 12,
  tick: { every: 6, fire: () => addGain({ forte2: -1 }) },
  applyStats: () => {
    const k = isHeld(RB_S4) ? 1.6 : 1;
    if (!isHeld(HUNTRESS)) addStat(Stat.CritDmg, 30 * k);
    else if (k > 1) addStat(Stat.CritDmg, 30 * (k - 1));
    if (!isHeld(GUTS)) addStat(Stat.DefIgnore, 15 * k);
    else if (k > 1) addStat(Stat.DefIgnore, 15 * (k - 1));
  },
  updateDebuffs: () => {
    const hotHand = currentHit().forte2;
    if (hotHand > 0) addGain({ forte2: -hotHand });
  },
});

const HOT_HAND_REGEN = new Buff({
  name: "Rebecca: Hot Hand (regen)",
  tick: {
    every: () => (isHeld(A_GIRL) || forte2() >= 120 ? 0 : 6),
    fire: () => { if (!isHeld(A_GIRL) && forte2() < 120) addGain({ forte2: 1 }); },
  },
});

const TAG_YOURE_IT = new Buff({
  name: "Inherent: Tag, You're It!", maxStacks: 2, duration: 60 * 12,
  stats: [[Stat.BonusAtk, 10]], perStack: true,
});

const TAG_TBB = new Buff({
  name: "Inherent: Tag, You're It! (team)",
  duration: 60 * 30,
  stats: [[Stat.TBB, 30]],
});

const LEFT_AN_OPENING = new Buff({
  name: "Inherent: Left an Opening!",
  duration: 60 * 30,
  stats: [[Stat.BonusAtk, 20]],
});

const EDGERUNNER_BONDS = new Buff({
  name: "Rebecca: Outro - Edgerunner Bonds",
  duration: 60 * 14,
  stats: [[Stat.Amp, 15]],
  updateBuffs: () => { if (isHeld(LUCY_RESONATOR)) applyCurrent(OVERLIMIT, 70); },
  tick: { every: () => (stacksOf(OVERLIMIT) >= 70 ? 0 : 12), fire: () => applyCurrent(OVERLIMIT, 1) },
  lostOnSwap: true,
});

const OVERLIMIT = new Buff({
  name: "Rebecca: Outro - Overlimit", maxStacks: 70,
  lostOnSwap: true,
  stats: [[Stat.Amp, 0.5, Type.Heavy]], perStack: true,
});

const RB_S1 = new Sequence({
  name: "Rebecca S1: Try Not to Get in the Way!",
  applyStats: () => {
    if (runningAction(HBA1) || runningAction(HBA2) || runningAction(HBA3) || runningAction(HHA) || runningAction(HTD) ||
      runningAction(GBA1) || runningAction(GBA2) || runningAction(GBA3) || runningAction(GTD)) addStat(Stat.MulMv, 50);
  },
});

const OH_HEY_CHOOM_TEAM = new Buff({
  name: "Rebecca S2: Oh, Hey Choom! (intro/lib)",
  duration: 60 * 30,
  stats: [[Stat.DmgBonus, 20]],
});
const OH_HEY_CHOOM_HACK = new Buff({
  name: "Rebecca S2: Oh, Hey Choom! (hack)",
  duration: 60 * 30,
  stats: [[Stat.Amp, 15]],
});
const RB_S2 = new Sequence({
  name: "Rebecca S2: Oh, Hey Choom!",
  hitGlobal: () => {
    const acting = currentTeam().slot.resonator;
    if (acting && applied(TUNE_HACK_SHIFTING)) addBuff(acting, OH_HEY_CHOOM_HACK, 1);
  },
  updateBuffs: () => {
    if (runningAction(Intro) || runningAction(EIntro) || runningAction(Lib1)) applyTeam(OH_HEY_CHOOM_TEAM, 1);
  },
});

const RB_S3 = new Sequence({
  name: "Rebecca S3: Don't Sweat Your Six!",
  applyStats: () => {
    if (runningAction(Lib2) || runningAction(Lib3) || runningAction(Lib4) || runningAction(Boom)) addStat(Stat.MulMv,
      60);
  },
  updateBuffs: () => {
    if (casting(Cast.Intro) && !isHeld(A_GIRL) && forte2() < 120) addGain({ forte2: 120 });
  },
});

const RB_S4 = new Sequence({ name: "Rebecca S4: Got Ya Covered!" });

const DREAMIN_ON_THE_EDGE = new Buff({
  name: "Rebecca S5: Dreamin' on the Edge",
  duration: 60 * 8,
  stats: [[Stat.DmgBonus, 20, Type.Basic]],
});
const RB_S5 = new Sequence({
  name: "Rebecca S5: Dreamin' on the Edge",
  grants: [{ on: inflicting(() => isActive() && applied(TUNE_HACK_SHIFTING) > 0), buff: DREAMIN_ON_THE_EDGE }],
});

const S6Hunt = rebeccaAction("Forte Heavy - Rat-tat-tat!: Huntress (S6 Strike)", { node: Node.Forte, type: Type.Basic,
  bullets: [{ hitFrame: 0, mv: 90000 }] });
const S6Guts = rebeccaAction("Forte Heavy - Bang-bang-bang!: Guts (S6 Strike)", { node: Node.Forte, type: Type.Basic,
  bullets: [{ hitFrame: 0, mv: 90000 }] });
const RB_S6 = new Sequence({
  name: "Rebecca S6: Maybe, Just Maybe...",
  updateDebuffs: () => {
    if ((runningAction(FHAHunt) || runningAction(FHAGuts)) && !isHeld(A_GIRL)) addGain({ forte2: 20 });
  },
  readsStats: [BASIC_DMG_BONUS_INDEX],
  lateConvertStats: () => { addStat(Stat.DmgBonus, 0.4 * basicDmgBonus(), Type.Basic); },
  updateBuffs: () => {
    if (runningAction(FHAHunt)) queue(S6Hunt);
    if (runningAction(FHAGuts)) queue(S6Guts);
  },
});

const RB_INHERENT_1 = new Inherent({
  name: "Inherent: Tag, You're It!",
  hitGlobal: () => {
    const acting = currentTeam().slot.resonator;
    if (acting && applied(TUNE_HACK_SHIFTING)) addBuff(acting, TAG_TBB, 1);
  },
  updateBuffs: () => {
    if (applied(A_GIRL) || runningAction(FHAHunt) || runningAction(FHAGuts)) applyCurrent(TAG_YOURE_IT, 1);
  },
});

const RB_INHERENT_2 = new Inherent({
  name: "Inherent: Left an Opening!",
  grants: [{ on: onAction(Lib1), buff: LEFT_AN_OPENING, to: BuffTarget.Team }],
});

const REBECCA_TALENTS = new Talent({
  name: "Rebecca: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.CritRate, 8]],
});

const REBECCA_RESONATOR = new Resonator({
  id: 1308,
  body: Body.FemaleMS,
  release: 3.4,
  name: "Rebecca",
  talent: REBECCA_TALENTS,
  inherent1: RB_INHERENT_1,
  inherent2: RB_INHERENT_2,
  element: Attribute.Electro,
  weapon: WeaponType.Pistols,
  color: "#abebda",
  actions: [HBA1, HBA1.swapIn(), HBA2, HBA3, HHA, EatLead, HMA, HMA.swapIn(), HTD, HTDF, CominInHot, GBA1,
    GBA1.swapIn(), GBA2, GBA3, GHA, GMA, GMA.swapIn(), GTD, GTDF, Skill, ESkill, FHAHunt, FHAGuts, Lib1, Lib2, Lib3,
    Lib4, Boom, BoomEarly, Intro, EIntro, Outro],
  maxEnergy: 12500,
  forteScale: [0.01, 1, 1],
  maxForte1: 12000,
  maxForte2: 120,

  combatStart: () => {
    applyCurrent(HUNTRESS, 1);
    setForte2(120);
    applyCurrent(HOT_HAND_REGEN, 1);
    applyEnemy(TUNE_SHIFTABLE, 1);
  },

  hitGlobal: () => tuneHackResponse(Meltdown),

  updateBuffs: () => {
    if (forte2() >= 120 && !isHeld(A_GIRL) && (casting(Cast.Skill) || casting(Cast.Intro))) {
      applyCurrent(A_GIRL, 1);
      if (casting(Cast.Intro)) addGain({ forte1: 5000 });
    }
  },

  stats: [
    [Stat.BaseHp, 11600], [Stat.BaseAtk, 400], [Stat.BaseDef, 1173.3312],
    [Stat.TBB, 10],
  ],
});

const ADAM_SMASHER_REBECCA = new InstaSummonEcho("Adam Smasher", {
  mainslot: ADAM_SMASHER_MAINSLOT, cooldown: 60 * 20, inputPriority: 1, holds: REBECCA_RESONATOR,
  element: Attribute.Electro, scaling: Scaling.Atk, type: Type.Echo,
  bullets: [32, 42, 48, 53, 56, 64, 70, 81, 84, 87, 95, 102, 106, 118, 123,
    130].map((f) => ({ hitFrame: f, commitFrame: 0, mv: 1710, energy: 23 })),
});

const GBA23 = new ActionGroup([GBA2, GBA3]);
const Lib1234 = new ActionGroup([Lib1, Lib2, Lib3, Lib4], "Party 'til Dawn! + Mk. 31 HMG");
const RB_ROTATION = new Rotation([
  Intro.firstIntro(), EIntro.firstIntro(), GBA1.hit(1, DODGE), GBA23,
  GHA,
  FHAGuts,
  GHA,
  ADAM_SMASHER_REBECCA, HYVATIA, HERON.insta(DODGE), STONEWALL_BRACER_1.insta(DODGE),Lib1234, Boom.insta(), Outro,

  Intro, EIntro.commit(0, JUMP), HMA,
  Skill.commit(0, DODGE),
  GBA1,
  FHAGuts,
  GHA,
  ADAM_SMASHER_REBECCA, HYVATIA, HERON.insta(DODGE), STONEWALL_BRACER_1.insta(DODGE),Lib1234, Boom.insta(), Outro,
]);

const RB_ECHOES = [
  new EchoLoadout(ADAM_SMASHER_MAINSLOT, SHATTERED_DREAMS_1PC, LINGERING_TUNES_2PC, VOID_THUNDER_2PC),
  new EchoLoadout(ADAM_SMASHER_MAINSLOT, SHATTERED_DREAMS_1PC, LINGERING_TUNES_2PC, REEL_2PC),
  new EchoLoadout(ADAM_SMASHER_MAINSLOT, SHATTERED_DREAMS_1PC, SWORN_VIGIL_2PC, VOID_THUNDER_2PC),

  new EchoLoadout(ADAM_SMASHER_MAINSLOT, SHATTERED_DREAMS_1PC, LINGERING_TUNES_2PC, MOONLIT_CLOUDS_2PC),
  new EchoLoadout(ADAM_SMASHER_MAINSLOT, SHATTERED_DREAMS_1PC, MOONLIT_CLOUDS_2PC, VOID_THUNDER_2PC),

  new EchoLoadout(HYVATIA_MAINSLOT, NEONLIGHT_LEAP_5PC),
  new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC),
  new EchoLoadout(STONEWALL_BRACER_MAINSLOT, MOONLIT_CLOUDS_5PC).requires(JINGRAN_RESONATOR),
];

export const REBECCA = new Loadout({
  id: 13081,
  resonator: REBECCA_RESONATOR,
  sequences: [RB_S1, RB_S2, RB_S3, RB_S4, RB_S5, RB_S6],
  weapons: [SKULL_THRASHER, NEW_STD_PISTOL, STATIC_MIST],
  echoes: new Echoes({
    sets: RB_ECHOES,
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Electro3,
      Mainstat.ATK1),
    substats: substats(Substat.CritRate, Substat.CritDmg, Substat.Basic, Substat.AtkPct, Substat.FlatAtk,
      Substat.Heavy),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.Basic, Substat.AtkPct, Substat.FlatAtk,
      Substat.Heavy, Substat.Skill),
  }),
    rotation: RB_ROTATION,
});
