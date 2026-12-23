import { Stat, Attribute, WeaponType, Type, Cast, Input, Node, Scaling, Position, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence, Debuff, matrix } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { runningAction, reduceCooldown, runningBullet, queue, applyCurrent, applyTeam, applyEnemy, stacksOfEnemy, isHeld, lostOnSwap, revokeCurrent, forte1, forte2, addGain, addStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { SWAP, ActionGroup, Action, SUCCESSFUL_DODGE, withForward } from "../../engine/def/action.js";
import { plainDodge } from "../../engine/def/body.js";
import { START } from "../../engine/def/markers.js";
import { THE_LAST_DANCE } from "../../weapons/pistol.js";
import { NEW_STD_PISTOL, STATIC_MIST } from "../../weapons/standard.js";
import { THUNDERBOLT } from "../../weapons/battlepass.js";
import { FROSTY_RESOLVE_5PC, SENTRY_CONSTRUCT_MAINSLOT, SENTRY_CONSTRUCT } from "../../echoes/rinascita.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { timedAs } from "../timed.js";
import FRAMES from "../../../import/1107.json" with { type: "json" };

const timed = timedAs({ forte1: "forte2" });

function carlottaAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Glacio, scaling: Scaling.Atk, ...def });
}

const CHROMATIC_SPLENDOR_READY = new Buff({ name: "Carlotta: Chromatic Splendor Ready", duration: 60 * 7,
  lostOnSwap: true });

const CUSTOMARY_GREETINGS_READY: Buff = new Buff({
  name: "Carlotta: Customary Greetings Ready",
  updateBuffs: () => {
    if (!runningAction(MA1)) revokeCurrent(CUSTOMARY_GREETINGS_READY);
  },
});

const TWILIGHT_TANGO = new Buff({
  name: "Carlotta: Twilight Tango", duration: 60 * 10,
  afterAction: () => {
    if (runningAction(FatalFinale) || runningAction(FatalFinaleS2)) revokeCurrent(TWILIGHT_TANGO);
  },
});

const MOLDABLE_CRYSTALS = new Buff({ name: "Carlotta: Moldable Crystals" });

const DECONSTRUCT = { updateDebuffs: () => applyEnemy(DECONSTRUCTION, 1) };
const DISPERSE = { updateDebuffs: () => applyEnemy(DISPERSION, 1) };

const BA1 = carlottaAction("Silent Execution 1", timed(FRAMES["1107001 AM_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded, maxForte1: 0, lacks: [TWILIGHT_TANGO] }));
const BA2 = carlottaAction("Silent Execution 2", timed(FRAMES["1107002 AM_Attack02"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA1], lacks: [TWILIGHT_TANGO], bullets: [{ hit: 1, forte1: 3 }] }));
const SwapInBasic = carlottaAction("Silent Execution (Swap-In)", timed(FRAMES["1107000 AM_Attack03_Sp"],
  { cast: Cast.Basic, input: Input.SwapIn, castPosition: Position.Grounded }));
const MA1 = carlottaAction("Silent Execution Plunge", timed(FRAMES["1107021 AM_AirAttack_End midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, endPosition: Position.Grounded,
  bullets: [{ hit: 1, updateDebuffs: () => applyCurrent(CUSTOMARY_GREETINGS_READY, 1) }] }));
const MA2 = carlottaAction("Silent Execution: Customary Greetings", timed(FRAMES["1107003 AM_Attack03"],
  { cast: Cast.Basic, inputPriority: 1, after: [MA1], holds: CUSTOMARY_GREETINGS_READY, castForte1: 3,
  updateBuffs: () => revokeCurrent(CUSTOMARY_GREETINGS_READY) }));
const DC = carlottaAction("Silent Execution", timed(FRAMES["1107004 AM_LimitAttack"], { cast: Cast.DodgeCounter,
  minForte1: 1, bullets: [{ hit: 1, forte1: -1 }] }));

const NM1 = carlottaAction("Silent Execution: Necessary Measures 1", timed(FRAMES["1107011 AM_Attack01_Pro"],
  { cast: Cast.Basic, inputPriority: 2, castPosition: Position.Grounded, minForte1: 1, holds: MOLDABLE_CRYSTALS,
  lacks: TWILIGHT_TANGO, bullets: [{ hit: 1, forte1: -1 }] }));
const NM2 = carlottaAction("Silent Execution: Necessary Measures 2", timed(FRAMES["1107012 AM_Attack02_Pro"],
  { cast: Cast.Basic, inputPriority: 3, after: [NM1], holds: MOLDABLE_CRYSTALS, lacks: TWILIGHT_TANGO,
  bullets: [{ hit: 1, forte1: -1 }] }));
const NM3 = carlottaAction("Silent Execution: Necessary Measures 3", timed(FRAMES["1107013 AM_Attack03_Pro"],
  { cast: Cast.Basic, inputPriority: 3, after: [NM2], holds: MOLDABLE_CRYSTALS, lacks: TWILIGHT_TANGO,
  bullets: [{ hitFrame: 46, element: null, type: null, subtype: null, forte1: -1 }, { at: "forte1" }] }));

const HA = carlottaAction("Silent Execution", timed(FRAMES["1107060 AM_Attack09_B"],
  { cast: Cast.Heavy, castForte1: 3 }));
const EHA = carlottaAction("Silent Execution: Containment Tactics", timed(FRAMES["1107061 AM_Attack09_SP"],
  { cast: Cast.Heavy, inputPriority: 1, minForte2: 120, updateBuffs: () => reduceCooldown(Skill1, 60 * 6) }));

const Skill1 = carlottaAction("Art of Violence", timed(FRAMES["1107051 AM_Skill01"],
  { cast: Cast.Skill, cooldown: 60 * 14, castForte1: 3, updateBuffs: () => applyCurrent(CHROMATIC_SPLENDOR_READY, 1),
  bullets: [{ hit: 1, ...DISPERSE }, { hit: 2, ...DISPERSE }] }));
const Skill2 = carlottaAction("Chromatic Splendor", timed(FRAMES["1107052 AM_Attack07"],
    { cast: Cast.Skill, inputPriority: 1, holds: CHROMATIC_SPLENDOR_READY, endPosition: Position.Midair,
    updateBuffs: () => revokeCurrent(CHROMATIC_SPLENDOR_READY), cooldown: undefined,
    bullets: [{ hit: 3, ...DECONSTRUCT }, { hitFrame: 70, element: null, type: null, subtype: null,
    updateDebuffs: () => {
      const crystals = Math.min(6, forte1());
      addGain({ forte1: -crystals, forte2: 10 * crystals });
    } }] }));

const FHA = carlottaAction("Imminent Oblivion", timed(FRAMES["1107061 AM_Attack10"],
  { cast: Cast.Heavy, inputPriority: 2, minForte2: 120, cooldown: 60 * 22, node: Node.Forte, type: Type.Skill,
  updateBuffs: () => reduceCooldown(Skill1, 60 * 6), bullets: [{ hit: 6, ...DECONSTRUCT }] }));

const Lib1 = carlottaAction("Era of New Wave", timed(FRAMES["1107091 AM_Burst01"], { cast: Cast.Liberation,
  cooldown: 60 * 25, type: Type.Skill, updateBuffs: () => applyCurrent(TWILIGHT_TANGO, 1), resetForte3: true,
  bullets: [{ hit: 1, ...DECONSTRUCT }] }));
const DeathKnellResolver = new Action("Death Knell Resolver", { resolve: () => (isHeld(CL_S6) ? DeathKnellS6
  : DeathKnell) });
const FatalFinaleResolver = new Action("Fatal Finale Resolver", { resolve: () => (isHeld(CL_S2) ? FatalFinaleS2
  : FatalFinale) });

const Intro = carlottaAction("Wintertime Aria", timed(FRAMES["1107081 AM_SkillQTE"],
  { cast: Cast.Intro, bullets: [{ hit: 1, ...DECONSTRUCT }, { hit: 2, ...DECONSTRUCT }, { hit: 3, ...DECONSTRUCT },
  { hitFrame: 0, element: null, type: null, subtype: null, forte1: 3 }] }));
const SuccessfulDodge = plainDodge(Body.FemaleMS).variant("", { inputPriority: 0,
  castForte1: 3 });
SuccessfulDodge.formOf = SUCCESSFUL_DODGE;
const SuccessfulDodgeF = withForward(SuccessfulDodge, plainDodge(Body.FemaleMS, true).variant(
  "Forward", { inputPriority: 0, castForte1: 3 }));
const Outro = carlottaAction("Closing Remark", { cast: Cast.Outro, totalFrames: 0, castPriority: 10, type: Type.Outro,
  bullets: [
    { hitFrame: 0, mv: 79420 },
    { hitFrame: 9, commitFrame: 0, element: null, type: null, subtype: null, updateDebuffs: () => {
      if (isHeld(CL_S3)) queue(Sparks);
    } },
  ]});

const DECONSTRUCTION = new Debuff({
  name: "Carlotta: Deconstruction", duration: 60 * 4,
  applyStats: () => { if (isHeld(CARLOTTA_RESONATOR)) addStat(Stat.DefPen, 18); },
});

const DISPERSION = new Debuff({ name: "Carlotta: Dispersion", duration: 90 });

const CL_INHERENT_1 = new Inherent({
  name: "Inherent: Flawless Purity",
});

const CL_INHERENT_2 = new Inherent({
  name: "Inherent: Ars Gratia Artis",
});

const FINAL_BOW = new Buff({
  name: "Carlotta: Final Bow",
  applyStats: () => {
    if (runningAction(Lib1) || runningAction(DeathKnell) || runningAction(DeathKnellS6) || runningAction(FatalFinale) ||
        runningAction(FatalFinaleS2)) {
      addStat(Stat.MulMv, 80);
    }
  },
  updateBuffs: () => {
    if (isHeld(TWILIGHT_TANGO)) lostOnSwap();
  },
});

const CL_S1 = new Sequence({
  name: "Carlotta S1: Beauty Blazes Brightest Before It Fades",
  applyStats: () => {
    if (stacksOfEnemy(DECONSTRUCTION) > 0) addStat(Stat.CritRate, 12.5);
  },
  updateDebuffs: () => {
    if (runningBullet(Skill2, 0) && stacksOfEnemy(DISPERSION) > 0) addGain({ forte2: 30 });
  },
});

const CL_S2 = new Sequence({ name: "Carlotta S2: Fallen Petals Give Life to New Blooms" });
const FatalFinale = carlottaAction("Fatal Finale", timed(FRAMES["1107092 AM_Burst02"], { cast: Cast.Liberation,
  inputPriority: 2, minForte3: 4, holds: TWILIGHT_TANGO, lacks: CL_S2, type: Type.Skill, castForte3: -4,
  resetForte2: true }));
const FatalFinaleS2 = FatalFinale.variant("Fatal Finale (S2)", timed(FRAMES["1107092 AM_Burst02 共鸣2"],
  { inputPriority: 2, minForte3: 4, holds: [TWILIGHT_TANGO, CL_S2] }));

const Sparks = carlottaAction("Outro - Kaleidoscope Sparks", { totalFrames: 0, type: Type.Outro,
  bullets: [{ hitFrame: 0, mv: 103218 }]});
const CL_S3 = new Sequence({
  name: "Carlotta S3: Adelante, Cortado, Spinning in Grace",
  applyStats: () => { if (runningAction(Skill1) || runningAction(Skill2)) addStat(Stat.MulMv, 93); },
});

const FINEST_WINE = new Buff({
  name: "Carlotta S4: Yesterday's Raindrops Make Finest Wine",
  duration: 60 * 30,
  stats: [[Stat.DmgBonus, 25, Type.Skill]],
});
const CL_S4 = new Sequence({
  name: "Carlotta S4: Yesterday's Raindrops Make Finest Wine",
  updateBuffs: () => { if (runningAction(HA) || runningAction(EHA) || runningAction(FHA)) applyTeam(FINEST_WINE, 1); },
});

const CL_S5 = new Sequence({
  name: "Carlotta S5: Toast to Past, Today, and Every Day to Come",
  applyStats: () => { if (runningAction(FHA)) addStat(Stat.MulMv, 47); },
});

const CL_S6 = new Sequence({ name: "Carlotta S6: As the Curtain Falls, I Remain What I Am" });
const DeathKnell = carlottaAction("Death Knell", timed(FRAMES["1107031 AM_AttackBurst_01_B 大招普攻记层"],
  { cast: Cast.Liberation, inputPriority: 1, holds: TWILIGHT_TANGO, lacks: CL_S6, type: Type.Skill, castForte3: 1,
  bullets: [{ hit: 1, ...DECONSTRUCT }] }));
const DeathKnellS6 = DeathKnell.variant("Death Knell (S6)", timed(FRAMES["1107031 AM_AttackBurst_01_B 共鸣6"],
  { inputPriority: 1, holds: [TWILIGHT_TANGO,
  CL_S6], bullets: [{ hit: 1, ...DECONSTRUCT }] }));

const CARLOTTA_TALENTS = new Talent({
  name: "Carlotta: Talents",
  stats: [[Stat.CritRate, 8], [Stat.BonusAtk, 11.9999997]],
});

const CARLOTTA_RESONATOR = new Resonator({
  id: 1107,
  body: Body.FemaleMS,
  release: 2.0,
  name: "Carlotta",
  stats: [[Stat.BaseHp, 12450], [Stat.BaseAtk, 462.5], [Stat.BaseDef, 1197.7756]],
  matrix: matrix("Carlotta", 25),
  talent: CARLOTTA_TALENTS,
  inherent1: CL_INHERENT_1,
  inherent2: CL_INHERENT_2,
  element: Attribute.Glacio,
  weapon: WeaponType.Pistols,
  color: "#8fb3d9",
  actions: [BA1, SwapInBasic, BA2, MA1, MA1.swapIn(), MA2, DC, NM1, NM2, NM3, HA, EHA, Skill1, Skill2,
    FHA, Lib1, DeathKnell, FatalFinale, Intro, SuccessfulDodge, SuccessfulDodgeF, Outro, DeathKnellS6, FatalFinaleS2],
  maxEnergy: 12500,
  maxForte1: 6,
  maxForte2: 120,
  maxForte3: 4,

  afterAction: () => {
    if (forte2() >= 120) applyCurrent(FINAL_BOW, 1);
    if (forte1() > 0) applyCurrent(MOLDABLE_CRYSTALS, 1);
    else revokeCurrent(MOLDABLE_CRYSTALS);
  },
  afterHit: () => {
    if (forte1() > 0) applyCurrent(MOLDABLE_CRYSTALS, 1);
    else revokeCurrent(MOLDABLE_CRYSTALS);
  },

});

const Skill12 = new ActionGroup([Skill1, Skill2], "Art of Violence + Chromatic Splendor");
const NM123 = new ActionGroup([NM1, NM2, NM3]);

const CL_ROTATION = new Rotation([
  START, BA1.insta(), Skill12.insta(), SWAP,
  Intro, Skill12, MA1, FHA,
  Lib1,
  DeathKnellResolver,
  DeathKnellResolver,
  DeathKnellResolver,
  Skill1,
  DeathKnellResolver,
  FatalFinaleResolver,
  Skill2, SENTRY_CONSTRUCT.insta(), Outro,
]);
const CL_ROTATION_FAST = new Rotation([
  START, BA1.insta(), Skill12.insta(), SWAP,
  Intro, Skill12, MA1, FHA,
  Lib1,
  DeathKnellResolver,
  DeathKnellResolver,
  DeathKnellResolver,
  Skill1,
  DeathKnellResolver,
  FatalFinaleResolver,
  Skill2.insta(), Outro,
]);

export const CARLOTTA = new Loadout({
  id: 11071,
  retired: [11072],
  resonator: CARLOTTA_RESONATOR,
  sequences: [CL_S1, CL_S2, CL_S3, CL_S4, CL_S5, CL_S6],
  weapons: [THE_LAST_DANCE, NEW_STD_PISTOL, STATIC_MIST, THUNDERBOLT],
  echoes: new Echoes({
    sets: [new EchoLoadout(SENTRY_CONSTRUCT_MAINSLOT, FROSTY_RESOLVE_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Glacio3, Mainstat.ATK1),
    substats: substats(Substat.CritRate, Substat.CritDmg, Substat.Skill, Substat.AtkPct, Substat.FlatAtk,
      Substat.Basic),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Skill, Substat.FlatAtk,
      Substat.Basic, Substat.Heavy),
  }),
    rotation: [CL_ROTATION, CL_ROTATION_FAST],
});
