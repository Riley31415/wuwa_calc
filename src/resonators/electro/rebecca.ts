import { Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, BuffTarget, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { coordinatedBuff } from "../../engine/hooks/buffs.js";
import { casting, currentHit, onAction, runningAction, currentTeam, isActive, applied, inflicting, queue, queueQTE, addBuff, applyCurrent, applyEnemy, applyTeam, isHeld, revokeCurrent, stacksOf, forte2, setForte2, addGain, addStat, basicDmgBonus } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { ActionGroup, Action, Cooldown, withForward } from "../../engine/def/action.js";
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

function rebeccaAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Electro, scaling: Scaling.Atk, ...def });
}

const HUNTRESS = new Buff({ name: "Rebecca: Huntress", stats: [[Stat.CritDmg, 30]] });
const GUTS = new Buff({ name: "Rebecca: Guts", stats: [[Stat.DefIgnore, 15]] });

const MK31_HMG = new Buff({ name: "Rebecca: Mk. 31 HMG", duration: 60 * 9.5 });

const HBA1 = rebeccaAction("Basic - Huntress 1", { input: Input.Basic, castPosition: Position.Grounded, holds: HUNTRESS,
  lacks: GUTS, animFrames: 26, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 8, mv: 3676, energy: 55, concerto: 109, offtune: 1740, forte1: 353 },
    { hitFrame: 22, mv: 3676, energy: 55, concerto: 109, offtune: 1740, forte1: 353 },
  ]});
const HBA2 = rebeccaAction("Basic - Huntress 2", { input: Input.Basic, inputPriority: 1, after: [HBA1], holds: HUNTRESS,
  animFrames: 40, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 12, mv: 1913, energy: 29, concerto: 57, offtune: 906, forte1: 184 },
    { hitFrame: 13, commitFrame: 12, mv: 1913, energy: 29, concerto: 57, offtune: 906, forte1: 184 },
    { hitFrame: 14, commitFrame: 12, mv: 1913, energy: 29, concerto: 57, offtune: 906, forte1: 184 },
    { hitFrame: 16, commitFrame: 12, mv: 1913, energy: 29, concerto: 57, offtune: 906, forte1: 184 },
    { hitFrame: 30, mv: 1913, energy: 29, concerto: 57, offtune: 906, forte1: 184 },
  ]});
const HBA3 = rebeccaAction("Basic - Huntress 3", { input: Input.Basic, inputPriority: 1, after: [HBA2], holds: HUNTRESS,
  animFrames: 42, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 18, mv: 10985, energy: 163, concerto: 325, offtune: 5200, forte1: 1054 }]});
const HHA = rebeccaAction("Heavy - Huntress", { castStamina: -2000, input: Input.BasicHold, holds: HUNTRESS,
  animFrames: 32,
  castPriority: 4, node: Node.Normal, cast: Cast.Heavy, type: Type.Basic, bullets: [
    { hitFrame: 26, mv: 1690, energy: 25, concerto: 50, offtune: 800, forte1: 179 },
    { hitFrame: 32, mv: 1690, energy: 25, concerto: 50, offtune: 800, forte1: 179 },
  ]});
const EatLead = rebeccaAction("Heavy - Eat Lead!: Huntress", { input: Input.BasicHold, after: [HHA], holds: HUNTRESS,
  animFrames: 36, animPriority: { 36: 1 }, castPriority: 4, node: Node.Normal, cast: Cast.Heavy, type: Type.Heavy,
  bullets: [
    { hitFrame: 0, mv: 6084, energy: 90, concerto: 180, offtune: 2880, forte1: 584 },
    { hitFrame: 13, mv: 6084, energy: 90, concerto: 180, offtune: 2880, forte1: 584 },
  ]});
const HMA = rebeccaAction("Mid-air - Huntress Plunge", { castStamina: -3000, input: Input.Basic,
  castPosition: Position.Midair,
  holds: HUNTRESS, endPosition: Position.Grounded, animFrames: 43, animPriority: { 0: 6, 32: 2 }, castPriority: 3,
  node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [{ hitFrame: 34, mv: 13604, energy: 202,
  concerto: 403, offtune: 6440, forte1: 1305 }]});

const GBA1 = rebeccaAction("Basic - Guts 1", { input: Input.Basic, castPosition: Position.Grounded, holds: GUTS,
  animFrames: 56, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 14, mv: 6169, energy: 92, concerto: 183, offtune: 2920, forte1: 681 },
    { hitFrame: 31, mv: 6169, energy: 92, concerto: 183, offtune: 2920, forte1: 681 },
  ]});
const GBA2 = rebeccaAction("Basic - Guts 2", { input: Input.Basic, inputPriority: 1, after: [GBA1], holds: GUTS,
  animFrames: 33, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 11, mv: 8450, energy: 125, concerto: 250, offtune: 4000, forte1: 932 }]});
const GBA3 = rebeccaAction("Basic - Guts 3", { input: Input.Basic, inputPriority: 1, after: [GBA2], holds: GUTS,
  animFrames: 85, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 13, mv: 3377, energy: 50, concerto: 100, offtune: 1599, forte1: 373 },
    { hitFrame: 23, mv: 3377, energy: 50, concerto: 100, offtune: 1599, forte1: 373 },
    { hitFrame: 58, mv: 15757, energy: 234, concerto: 467, offtune: 7460, forte1: 1738 },
  ]});
const GHA = rebeccaAction("Heavy - Guts", { castStamina: -2000, input: Input.BasicHold, holds: GUTS, animFrames: 68,
  animPriority: { 69: 2 }, castPriority: 4, node: Node.Normal, cast: Cast.Heavy, type: Type.Heavy,
  bullets: [{ hitFrame: 50, mv: 20279, energy: 300, concerto: 600, offtune: 9600, forte1: 1945 }]});
const GMA = rebeccaAction("Mid-air - Guts Plunge", { castStamina: -3000, input: Input.Basic, inputPriority: 1,
  castPosition: Position.Midair, holds: GUTS, endPosition: Position.Grounded, animFrames: 57, animPriority: { 0: 6,
  32: 2 }, castPriority: 3, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 34, mv: 10478, energy: 155, concerto: 310, offtune: 4960, forte1: 1005 }]});

const TO_GUTS = { updateBuffs: () => { revokeCurrent(HUNTRESS); applyCurrent(GUTS, 1); } };
const TO_HUNTRESS = { updateBuffs: () => { revokeCurrent(GUTS); applyCurrent(HUNTRESS, 1); } };
const SKILL_CD = new Cooldown({ frames: 60 });
const Skill = rebeccaAction("Skill - It's Big Boomin' Time!", { input: Input.Skill, holds: HUNTRESS, animFrames: 87,
  animPriority: { 87: 2 }, castPriority: 4, cooldown: SKILL_CD, node: Node.Skill, cast: Cast.Skill, type: Type.Skill,
  bullets: [
    { hitFrame: 30, mv: 2366, energy: 35, concerto: 70, offtune: 1120, forte1: 227 },
    { hitFrame: 32, mv: 2366, energy: 35, concerto: 70, offtune: 1120, forte1: 227 },
    { hitFrame: 34, mv: 2366, energy: 35, concerto: 70, offtune: 1120, forte1: 227 },
    { hitFrame: 36, mv: 2366, energy: 35, concerto: 70, offtune: 1120, forte1: 227 },
    { hitFrame: 38, mv: 3549, energy: 53, concerto: 105, offtune: 1680, forte1: 341 },
    { hitFrame: 40, mv: 3549, energy: 53, concerto: 105, offtune: 1680, forte1: 341 },
    { hitFrame: 42, mv: 3549, energy: 53, concerto: 105, offtune: 1680, forte1: 341 },
    { hitFrame: 60, mv: 3549, energy: 53, concerto: 105, offtune: 1680, forte1: 341 },
  ], ...TO_GUTS });
const ESkill = rebeccaAction("Skill - Come 'n' Get Me!", { endPosition: Position.Grounded, input: Input.Skill,
  holds: GUTS, animFrames: 110, animPriority: { 90: 2 }, castPriority: 4, cooldown: SKILL_CD, node: Node.Skill,
  cast: Cast.Skill, type: Type.Skill, bullets: [
    { hitFrame: 12, mv: 2366, energy: 35, concerto: 70, offtune: 1120, forte1: 227 },
    { hitFrame: 36, mv: 474, energy: 7, concerto: 14, offtune: 224, forte1: 46 },
    { hitFrame: 62, mv: 2366, energy: 35, concerto: 70, offtune: 1120, forte1: 227 },
    { hitFrame: 64, mv: 2366, energy: 35, concerto: 70, offtune: 1120, forte1: 227 },
    { hitFrame: 66, mv: 13722, energy: 203, concerto: 406, offtune: 6496, forte1: 1317 },
    { hitFrame: 68, mv: 1183, energy: 18, concerto: 35, offtune: 560, forte1: 114 },
    { hitFrame: 70, mv: 1183, energy: 18, concerto: 35, offtune: 560, forte1: 114 },
  ], ...TO_HUNTRESS });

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
const FHAHunt = rebeccaAction("Forte Heavy - Rat-tat-tat!: Huntress", { input: Input.BasicHold, inputPriority: 1,
  minForte1: 12000, holds: HUNTRESS, animFrames: 110, animPriority: { 0: 5, 110: 1 }, castPriority: 6, node: Node.Forte,
  cast: Cast.Heavy, type: Type.Basic, bullets: [
    { hitFrame: 12, mv: 1989, energy: 75, concerto: 100, offtune: 2216 },
    { hitFrame: 46, mv: 1989, energy: 75, concerto: 100, offtune: 2216 },
    { hitFrame: 50, mv: 1989, energy: 75, concerto: 100, offtune: 2216 },
    { hitFrame: 56, mv: 1989, energy: 75, concerto: 100, offtune: 2216 },
    { hitFrame: 84, mv: 31810, energy: 1200, concerto: 1600, offtune: 35456, forte2: 40 },
  ], castForte1: -12000, ...hacksEvery3s("Rat-tat-tat!") });
const FHAGuts = rebeccaAction("Forte Heavy - Bang-bang-bang!: Guts", { input: Input.BasicHold, inputPriority: 1,
  minForte1: 12000, holds: GUTS, animFrames: 90, animPriority: { 0: 5, 90: 2 }, castPriority: 6, node: Node.Forte,
  cast: Cast.Heavy, type: Type.Basic, bullets: [{ hitFrame: 64, mv: 27834, energy: 1500, concerto: 2000,
    offtune: 44320,
  forte2: 40 }], castForte1: -12000, ...hacksEvery3s("Bang-bang-bang!") });

const Lib1 = rebeccaAction("Liberation - Party 'til Dawn!", {
  input: Input.Liberation, animFrames: 180, castPriority: 10, timestop: [0, 180], motionStop: [0, 180],
    cooldown: 60 * 25,
  node: Node.Liberation, cast: Cast.Liberation, castEnergy: -12500, updateBuffs: () => applyCurrent(MK31_HMG, 1),
});
const Lib2 = rebeccaAction("Liberation - Mk. 31 HMG x5", { input: Input.Liberation, after: [Lib1], holds: MK31_HMG,
  animFrames: 0, castPriority: 10,
  node: Node.Liberation, type: Type.Basic, cast: Cast.Liberation, bullets: [
    { hitFrame: 0, mv: 2430, concerto: 56, offtune: 1609 },
    { hitFrame: 0, mv: 2430, concerto: 56, offtune: 1609 },
    { hitFrame: 0, mv: 2430, concerto: 56, offtune: 1609 },
    { hitFrame: 0, mv: 2430, concerto: 56, offtune: 1609 },
    { hitFrame: 0, mv: 2430, concerto: 56, offtune: 1609 },
  ],
});
const Lib3 = rebeccaAction("Liberation - Mk. 31 HMG 1st Enhancement x5", { input: Input.Liberation, after: [Lib2],
  holds: MK31_HMG,
  animFrames: 0, castPriority: 10,
  node: Node.Liberation, type: Type.Basic, cast: Cast.Liberation, bullets: [
    { hitFrame: 0, mv: 4860, concerto: 112, offtune: 3218 },
    { hitFrame: 0, mv: 4860, concerto: 112, offtune: 3218 },
    { hitFrame: 0, mv: 4860, concerto: 112, offtune: 3218 },
    { hitFrame: 0, mv: 4860, concerto: 112, offtune: 3218 },
    { hitFrame: 0, mv: 4860, concerto: 112, offtune: 3218 },
  ],
});
const Lib4 = rebeccaAction("Liberation - Mk. 31 HMG 2nd Enhancement x10", { input: Input.Liberation, after: [Lib3],
  holds: MK31_HMG,
  animFrames: 0, castPriority: 10,
  node: Node.Liberation, type: Type.Basic, cast: Cast.Liberation, bullets: [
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
  ],
});
const Boom = rebeccaAction("Liberation - BOOM! Fireworks!", { input: Input.Auto, after: [Lib4], holds: MK31_HMG,
  animFrames: 138, animPriority: { 0: 11, 138: 2 }, castPriority: 11,
  node: Node.Liberation, type: Type.Basic, cast: Cast.Liberation, bullets: [
    { hitFrame: 70, mv: 6362, energy: 200, concerto: 100, offtune: 3103 },
    { hitFrame: 83, mv: 57258, energy: 1800, concerto: 900, offtune: 27922 },
  ],
  ...hacksEvery3s("BOOM! Fireworks!"),
  updateBuffs: () => revokeCurrent(MK31_HMG),
});

// Artificial, not in the kit: keeps her from arriving before Hot Hand has refilled to 120
const INTRO_CD = new Cooldown({ frames: 60 * 24 });
const Intro = rebeccaAction("Intro - Yo, It's Big Boomin' Time!", { endPosition: Position.Grounded, input: Input.Intro,
  lacks: GUTS, animFrames: 96, blocks: { swap: 96 }, animPriority: { 96: 2 }, castPriority: 11, motionStop: [4, 93],
  cooldown: INTRO_CD, node: Node.Intro, cast: Cast.Intro, type: Type.Intro, bullets: [
    { hitFrame: 44, mv: 2704, energy: 100, offtune: 1280 },
    { hitFrame: 46, mv: 2704, energy: 100, offtune: 1280 },
    { hitFrame: 48, mv: 2704, energy: 100, offtune: 1280 },
    { hitFrame: 50, mv: 2704, energy: 100, offtune: 1280 },
    { hitFrame: 52, mv: 2704, energy: 100, offtune: 1280 },
    { hitFrame: 54, mv: 2704, energy: 100, offtune: 1280 },
    { hitFrame: 56, mv: 4056, energy: 150, offtune: 1920 },
    { hitFrame: 72, mv: 6760, energy: 250, offtune: 3200 },
  ], ...hacksEvery3s("Yo, It's Big Boomin' Time!"), ...TO_GUTS });
const EIntro = rebeccaAction("Intro - Hey, Leadhead, Come 'n' Get Me!", { endPosition: Position.Grounded,
  input: Input.Intro, holds: GUTS, animFrames: 89, blocks: { swap: 63 }, animPriority: { 69: 2 }, castPriority: 11,
  motionStop: [4, 61], cooldown: INTRO_CD, node: Node.Intro, cast: Cast.Intro, type: Type.Intro, bullets: [
    { hitFrame: 29, mv: 1014, energy: 50, offtune: 480 },
    { hitFrame: 53, mv: 3042, energy: 150, offtune: 1440 },
    { hitFrame: 54, mv: 4056, energy: 200, offtune: 1920 },
    { hitFrame: 55, mv: 4056, energy: 200, offtune: 1920 },
    { hitFrame: 57, mv: 4056, energy: 200, offtune: 1920 },
    { hitFrame: 59, mv: 4056, energy: 200, offtune: 1920 },
  ], ...hacksEvery3s("Hey, Leadhead, Come 'n' Get Me!"), ...TO_HUNTRESS });
const CominInHot = rebeccaAction("Basic - Comin' in Hot!: Huntress", { input: Input.Basic, inputPriority: 1,
  after: [ESkill, EIntro], castPosition: Position.Grounded, holds: HUNTRESS,
  castPriority: 2, node: Node.Normal, cast: Cast.Basic });
const HTD: Action = rebeccaAction("Dash - Tactical Dodge: Huntress", { castStamina: -2000,
  input: Input.Dash, castPosition: Position.Grounded, holds: HUNTRESS, lacks: DODGE_LACKS, grants: DODGE_GRANTS,
    animFrames: 36, animPriority: { 36: 2 }, castPriority: 7, node: Node.Normal, cast: Cast.Dash, type: Type.Basic,
    bullets: [
    { hitFrame: 7, mv: 1690, energy: 25, concerto: 50, offtune: 800, forte1: 179 },
    { hitFrame: 11, mv: 1690, energy: 25, concerto: 50, offtune: 800, forte1: 179 },
    { hitFrame: 17, mv: 1690, energy: 25, concerto: 50, offtune: 800, forte1: 179 },
    { hitFrame: 21, mv: 1690, energy: 25, concerto: 50, offtune: 800, forte1: 179 },
    { hitFrame: 25, mv: 1690, energy: 25, concerto: 50, offtune: 800, forte1: 179 },
  ]});
HTD.setAfter([HBA1, HBA2, HBA3, HHA, EatLead, CominInHot, HTD, Skill, ESkill, Intro, EIntro]);
const GTD: Action = rebeccaAction("Dash - Tactical Dodge: Guts", { castStamina: -2000,
  input: Input.Dash, castPosition: Position.Grounded, holds: GUTS, lacks: DODGE_LACKS, grants: DODGE_GRANTS,
  animFrames: 39, animPriority: { 39: 2 }, castPriority: 7, node: Node.Normal, cast: Cast.Dash, type: Type.Basic,
    bullets: [{ hitFrame: 8, mv: 10140, energy: 150, concerto: 300, offtune: 4800, forte1: 973 }],
  keepsChain: true,
});
GTD.setAfter([GBA1, GBA2, GBA3, GTD, Skill, ESkill, Intro, EIntro]);
const HTDF = withForward(HTD, HTD.variant(`${HTD.name} Forward`, { bullets: HTD.def.bullets!.map((b, i) =>
  i === 4 ? { ...b, hitFrame: 31 } : b) }));
const GTDF = withForward(GTD, GTD.variant(`${GTD.name} Forward`, {
  bullets: [{ ...GTD.def.bullets![0]!, hitFrame: 6 }] }));

const HUNTRESS_DASHES = new Set<Action>([HBA1, HBA2, HBA3, HHA, EatLead, CominInHot, HTD]);
const GUTS_DASHES = new Set<Action>([GBA1, GBA2, GBA3, GTD]);

const Outro = rebeccaAction("Outro - Preem Choom", {
  animFrames: 0,
  cast: Cast.Outro, type: Type.Outro, input: Input.SwapOut, minConcerto: 10000, castConcerto: -10000,
  updateBuffs: () => {
    const st = currentTeam();
    const next = st.slots[(st.active + st.outroDir + st.slots.length) % st.slots.length]!;
    if (next.resonator?.name === "Lucy") applyTeam(REBECCA_TURRET_LUCY, 4);
    else applyTeam(REBECCA_TURRET, 14);
    queueQTE(EDGERUNNER_BONDS);
  },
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

const Meltdown = rebeccaAction("Tune Hack Response - Meltdown", {
  animFrames: 0,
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
    Lib4, Boom, Intro, EIntro, Outro],
  maxEnergy: 12500,
  forteScale: [0.01, 1, 1, 1, 1],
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

const ADAM_SMASHER_REBECCA = new InstaSummonEcho("Echo - Adam Smasher", {
  mainslot: ADAM_SMASHER_MAINSLOT, cooldown: 60 * 20, inputPriority: 1, holds: REBECCA_RESONATOR,
  element: Attribute.Electro, scaling: Scaling.Atk, type: Type.Echo,
  bullets: [32, 42, 48, 53, 56, 64, 70, 81, 84, 87, 95, 102, 106, 118, 123,
    130].map((f) => ({ hitFrame: f, commitFrame: 0, mv: 1710, energy: 23 })),
});

const GBA23 = new ActionGroup("Basic - Guts 23", [GBA2, GBA3]);
const Lib1234 = new ActionGroup("Liberation - Party 'til Dawn! + Mk. 31 HMG", [Lib1, Lib2, Lib3, Lib4]);
const RB_ROTATION = new Rotation([
  Intro.firstIntro(), EIntro.firstIntro(), GBA1.hitDash(), GBA23,
  GHA,
  FHAGuts,
  GHA,
  ADAM_SMASHER_REBECCA, HYVATIA, HERON.instaDash(), STONEWALL_BRACER_1.instaDash(),Lib1234, Boom.insta(), Outro,

  Intro, EIntro.jump(), HMA,
  Skill.dash(),
  GBA1,
  FHAGuts,
  GHA,
  ADAM_SMASHER_REBECCA, HYVATIA, HERON.instaDash(), STONEWALL_BRACER_1.instaDash(),Lib1234, Boom.insta(), Outro,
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
