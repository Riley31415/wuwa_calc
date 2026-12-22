import { Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { runningAction, casting, applied, currentTeam, resetCooldown, runningAnyOf, onApplied, previousPress, chainAs, queueQTE, stacksOfTeam, applyCurrent, applyTeam, applyOthers, isHeld, revokeCurrent, addGain, addStatAs, addStat, frozenStacks, isActive, addStamina } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { ActionGroup, Action, Cooldown, SUCCESSFUL_DODGE } from "../../engine/def/action.js";
import { SHIELD } from "../../engine/def/status.js";
import { IUNO_SIG, VERITYS_HANDLE } from "../../weapons/gauntlet.js";
import { MARCATO, NEW_STD_GAUNTLET, ABYSS_SURGES } from "../../weapons/standard.js";
import { STONARD, AETHER_STRIKE } from "../../weapons/battlepass.js";
import { MYA_MAINSLOT, COV_3PC, MYA } from "../../echoes/septimont.js";
import { WINDWARD_5PC, NM_KELPIE_MAINSLOT, NM_KELPIE } from "../../echoes/rinascita.js";
import { CARTETHYIA_RESONATOR } from "./cartethyia.js";
import { CIACCONA_RESONATOR } from "./ciaccona.js";
import { ROVER_AERO_RESONATOR } from "./rover_aero.js";
import { SIERRA_GALE_2PC, HERON_MAINSLOT, MOONLIT_CLOUDS_5PC, REJUV_5PC, FALLACY_MAINSLOT, HERON, FALLACY } from "../../echoes/jinzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";

function iunoAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Aero, scaling: Scaling.Atk, ...def });
}

const LUNAR_CYCLE = new Buff({ name: "Iuno: Lunar Cycle", duration: 60 * 15 });
const NEW_MOON = new Buff({ name: "Iuno: New Moon", lostWith: LUNAR_CYCLE });
const CLOSING_REFRAIN_READY = new Buff({ name: "Iuno: Closing Refrain Ready", duration: 60 * 5 });

const BA1 = iunoAction("Basic - Moonring 1", { input: Input.Basic, castPosition: Position.Grounded, lacks: NEW_MOON,
  animFrames: 29, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 16, mv: 8768, energy: 123, concerto: 123, offtune: 3920, forte1: 5 }]});
const BA2 = iunoAction("Basic - Moonring 2", { input: Input.Basic, inputPriority: 1, after: [BA1], animFrames: 51,
  castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 25, mv: 4606, energy: 65, concerto: 65, offtune: 2060 },
    { hitFrame: 32, mv: 4606, energy: 65, concerto: 65, offtune: 2060 },
    { hitFrame: 42, mv: 4746, energy: 67, concerto: 67, offtune: 2122, forte1: 10 },
  ]});
const DC = iunoAction("Dodge Counter - Moonring", { inputPriority: 10, input: Input.Basic, after: [SUCCESSFUL_DODGE],
  animFrames: 51,
  animPriority: { 0: 5, 51: 1 }, castPriority: 8, node: Node.Normal, cast: Cast.DodgeCounter, type: Type.Basic,
  bullets: [
    { hitFrame: 25, mv: 8208, energy: 66, concerto: 131, offtune: 2086 },
    { hitFrame: 32, mv: 8208, energy: 66, concerto: 131, offtune: 2086 },
    { hitFrame: 42, mv: 8457, energy: 68, concerto: 135, offtune: 2149, forte1: 10 },
  ]});
const BA3 = iunoAction("Basic - Moonring 3", { input: Input.Basic, inputPriority: 1, after: [BA2, DC], animFrames: 100,
  castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 29, mv: 8798, energy: 123, concerto: 123, offtune: 3934 },
    { hitFrame: 56, mv: 8798, energy: 123, concerto: 123, offtune: 3934 },
    { hitFrame: 67, mv: 9065, energy: 127, concerto: 127, offtune: 4053, forte1: 20 },
  ],
  updateBuffs: () => { if (!isHeld(LUNAR_CYCLE)) applyCurrent(CLOSING_REFRAIN_READY, 1); },
});

const BA123 = new ActionGroup("Basic - Moonring 123", [BA1, BA2, BA3]);

const MA1 = iunoAction("Basic - Moonbow 1", { input: Input.Basic, maxForte1: 0,
  holds: NEW_MOON, animFrames: 34, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Liberation,
  bullets: [{ hitFrame: 15, mv: 12645, energy: 233, concerto: 265, offtune: 4240 }]});
const MDC = iunoAction("Dodge Counter - Moonbow", { inputPriority: 10, input: Input.Basic, after: [SUCCESSFUL_DODGE],
  holds: NEW_MOON,
  animFrames: 45, animPriority: { 0: 5, 45: 1 }, castPriority: 8, node: Node.Normal, cast: Cast.DodgeCounter,
  type: Type.Liberation, bullets: [
    { hitFrame: 10, mv: 10339, energy: 59, concerto: 117, offtune: 1867 },
    { hitFrame: 17, mv: 10339, energy: 59, concerto: 117, offtune: 1867 },
    { hitFrame: 24, mv: 10339, energy: 59, concerto: 117, offtune: 1867 },
  ]});

const Skill = iunoAction("Skill - Pulse of Origins", { input: Input.Skill, animFrames: 69, animPriority: { 69: 2 },
  castPriority: 4, cooldown: 60 * 6, node: Node.Skill, cast: Cast.Skill, type: Type.Skill, bullets: [
    { hitFrame: 28, mv: 1865, energy: 33, offtune: 578 },
    { hitFrame: 32, mv: 1865, energy: 33, offtune: 578 },
    { hitFrame: 35, mv: 1865, energy: 33, offtune: 578 },
    { hitFrame: 39, mv: 1865, energy: 33, offtune: 578 },
    { hitFrame: 42, mv: 1865, energy: 33, offtune: 578 },
    { hitFrame: 46, mv: 1865, energy: 33, offtune: 578 },
    { hitFrame: 50, mv: 1865, energy: 33, offtune: 578 },
    { hitFrame: 58, mv: 13052, energy: 227, offtune: 4040 },
  ], castConcerto: 600,
  updateBuffs: () => { if (!isHeld(LUNAR_CYCLE)) applyCurrent(CLOSING_REFRAIN_READY, 1); },
});
const ESkill = iunoAction("Skill - Closing Refrain", { input: Input.Skill, inputPriority: 1,
  holds: CLOSING_REFRAIN_READY, animFrames: 109, animPriority: { 109: 2 }, castPriority: 4, cooldown: 60 * 8,
  node: Node.Skill, cast: Cast.Skill, type: Type.Skill, bullets: [
    { hitFrame: 14, mv: 14073, energy: 269, offtune: 4356 },
    { hitFrame: 74, mv: 14073, energy: 269, offtune: 4356 },
    { hitFrame: 82, mv: 14500, energy: 277, offtune: 4488 },
  ], castConcerto: 800, castForte1: 25,
  updateBuffs: () => revokeCurrent(CLOSING_REFRAIN_READY),
  afterAction: () => {
    if (!isHeld(LUNAR_CYCLE)) revokeCurrent(NEW_MOON);
    applyCurrent(LUNAR_CYCLE, 1);
  },
});
const ARC_CD = new Cooldown({ frames: 60 * 10, charges: 2 });
const MSkill = iunoAction("Skill - Arc Beyond the Edge", { input: Input.Skill, inputPriority: 2, maxForte1: 0,
  holds: NEW_MOON, animFrames: 85, animPriority: { 85: 2 }, castPriority: 4, cooldown: ARC_CD, node: Node.Skill,
  cast: Cast.Skill, type: Type.Liberation, bullets: [
    { hitFrame: 50, mv: 21979, energy: 468, offtune: 5360 },
    { hitFrame: 78, commitFrame: 50, mv: 21979, energy: 468, offtune: 5360 },
  ], castConcerto: 800});

const Liberation = iunoAction("Liberation - Beneath Lunar Tides", {
  input: Input.Liberation, animFrames: 250, animPriority: { 240: 2 }, castPriority: 10, timestop: [0, 240],
    motionStop: [0, 240], cooldown: 60 * 25,
  node: Node.Liberation, cast: Cast.Liberation, type: Type.Liberation,
    bullets: [{ hitFrame: 196, mv: 109346, offtune: 96000 }], castForte1: 60, castEnergy: -12500,
  afterAction: () => {
    if (!isHeld(LUNAR_CYCLE)) revokeCurrent(NEW_MOON);
    applyCurrent(LUNAR_CYCLE, 1);
  },
});

const Intro = iunoAction("Intro - Illuminated Manifestation", {
  input: Input.Intro, endPosition: Position.Grounded, qteFrames: 36, animFrames: 81, blocks: { swap: 84 },
    animPriority: { 81: 2 }, castPriority: 11, motionStop: [6, 32],
  node: Node.Intro, cast: Cast.Intro, type: Type.Intro, bullets: [
    { hitFrame: 48, mv: 1591, energy: 100, offtune: 1040 },
    { hitFrame: 52, mv: 1591, energy: 100, offtune: 1040 },
    { hitFrame: 55, mv: 1591, energy: 100, offtune: 1040 },
    { hitFrame: 59, mv: 1591, energy: 100, offtune: 1040 },
    { hitFrame: 62, mv: 1591, energy: 100, offtune: 1040 },
    { hitFrame: 66, mv: 1591, energy: 100, offtune: 1040 },
    { hitFrame: 70, mv: 1591, energy: 100, offtune: 1040 },
    { hitFrame: 76, mv: 4772, energy: 300, offtune: 3120 },
  ], castForte1: 40,
  updateBuffs: () => { if (!isHeld(LUNAR_CYCLE)) applyCurrent(CLOSING_REFRAIN_READY, 1); },
});
const Outro = iunoAction("Outro - From Gloom to Gleam", {
  animFrames: 0,
  cast: Cast.Outro, type: Type.Outro, bullets: [{ hitFrame: 0, mv: 10000 }], input: Input.SwapOut, minConcerto: 10000,
    castConcerto: -10000,
  updateBuffs: () => queueQTE(IUNO_OUTRO),
});

const JumpHeavy = iunoAction("Heavy - Flux: Moonbow", { castStamina: -2500, input: Input.Jump, holds: LUNAR_CYCLE,
  endPosition: Position.Midair, animFrames: 86,
  animPriority: { 86: 2 }, castPriority: 4, node: Node.Forte, cast: Cast.Heavy, type: Type.Liberation,
  bullets: [{ hitFrame: 70, mv: 25051, energy: 350, concerto: 700, offtune: 11200 }],
  updateBuffs: () => applyCurrent(NEW_MOON, 1),
});
const FJump = iunoAction("Heavy - Flux: Moonring", { castStamina: -2500, input: Input.Jump, inputPriority: 1,
  holds: NEW_MOON,
  animFrames: 114, animPriority: { 114: 2 }, castPriority: 4, node: Node.Forte,
    cast: Cast.Heavy, type: Type.Liberation,
  bullets: [
    { hitFrame: 66, mv: 7918, energy: 111, concerto: 222, offtune: 3540 },
    { hitFrame: 82, mv: 7918, energy: 111, concerto: 222, offtune: 3540 },
    { hitFrame: 90, mv: 7918, energy: 111, concerto: 222, offtune: 3540 },
    { hitFrame: 97, mv: 7918, energy: 111, concerto: 222, offtune: 3540 },
  ],
  updateBuffs: () => revokeCurrent(NEW_MOON),
});
const FMA1 = iunoAction("Forte Basic - Enhanced Moonbow 1", { input: Input.Basic, minForte1: 1,
  holds: NEW_MOON, animFrames: 34, castPriority: 2, node: Node.Forte, cast: Cast.Basic,
  type: Type.Liberation, bullets: [{ hitFrame: 15, mv: 20597, energy: 233, concerto: 265, offtune: 4240 }],
  castConcerto: 400, castForte1: -10});
const MA2 = iunoAction("Basic - Moonbow 2", { input: Input.Basic, inputPriority: 1, maxForte1: 0, after: [MA1, FMA1],
  holds: NEW_MOON, animFrames: 45, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Liberation,
  bullets: [
    { hitFrame: 10, mv: 5567, energy: 109, concerto: 117, offtune: 1867 },
    { hitFrame: 17, mv: 5567, energy: 109, concerto: 117, offtune: 1867 },
    { hitFrame: 24, mv: 5567, energy: 109, concerto: 117, offtune: 1867 },
  ]});
const FMA2 = iunoAction("Forte Basic - Enhanced Moonbow 2", { input: Input.Basic, inputPriority: 1, after: [FMA1, MA1],
  minForte1: 1, holds: NEW_MOON, animFrames: 45, castPriority: 2, node: Node.Forte, cast: Cast.Basic,
  type: Type.Liberation, bullets: [
    { hitFrame: 10, mv: 9543, energy: 109, concerto: 117, offtune: 1867 },
    { hitFrame: 17, mv: 9543, energy: 109, concerto: 117, offtune: 1867 },
    { hitFrame: 24, mv: 9543, energy: 109, concerto: 117, offtune: 1867 },
  ], castConcerto: 600, castForte1: -15});
const MA3 = iunoAction("Basic - Moonbow 3", { input: Input.Basic, inputPriority: 1, maxForte1: 0,
  after: [MA2, FMA2, MDC], holds: NEW_MOON, animFrames: 92, castPriority: 2, node: Node.Normal, cast: Cast.Basic,
  type: Type.Liberation, bullets: [
    { hitFrame: 18, mv: 16701, energy: 300, concerto: 350, offtune: 5600 },
    { hitFrame: 53, mv: 16701, energy: 300, concerto: 350, offtune: 5600 },
  ]});

const MA123 = new ActionGroup("Basic - Moonbow 123", [MA1, MA2, MA3]);
const FMA3 = iunoAction("Forte Basic - Enhanced Moonbow 3", { input: Input.Basic, inputPriority: 1,
  after: [FMA2, MA2, MDC], minForte1: 1, holds: NEW_MOON, animFrames: 92, castPriority: 2, node: Node.Forte,
  cast: Cast.Basic, type: Type.Liberation, bullets: [
    { hitFrame: 18, mv: 26641, energy: 300, concerto: 350, offtune: 5600 },
    { hitFrame: 53, mv: 26641, energy: 300, concerto: 350, offtune: 5600 },
  ], castConcerto: 1000, castForte1: -25});
const FMSkill = iunoAction("Forte Skill - Enhanced Arc Beyond the Edge", { input: Input.Skill, inputPriority: 2,
  minForte1: 1, holds: NEW_MOON, animFrames: 85, animPriority: { 85: 2 }, castPriority: 4, cooldown: ARC_CD,
  node: Node.Forte, cast: Cast.Skill, type: Type.Liberation, bullets: [
    { hitFrame: 50, mv: 31919, energy: 468, offtune: 5360 },
    { hitFrame: 78, commitFrame: 50, mv: 31919, energy: 468, offtune: 5360 },
  ], castConcerto: 1800, castForte1: -25});

const FMA123 = new ActionGroup("Forte - Enhanced Moonbow 123", [FMA1, FMA2, FMA3]);

const FHA = iunoAction("Heavy - Absolute Fullness", {
  animFrames: 89, cooldown: 60 * 25, animPriority: { 0: 5, 89: 2 }, castPriority: 8,
  node: Node.Forte, cast: Cast.Heavy, type: Type.Liberation, bullets: [{ hitFrame: 66, mv: 15905, energy: 500,
    offtune: 2400 }], input: Input.BasicHold, inputPriority: 2, minConcerto: 10000,
  updateBuffs: () => {
    applyTeam(IUNO_DOMAIN, 1);
    revokeCurrent(LUNAR_CYCLE);
    revokeCurrent(NEW_MOON);
    if (!isHeld(IO_S6)) return;
    applyCurrent(LUNAR_CYCLE, 1);
    applyCurrent(NEW_MOON, 1);
  },
});

const IUNO_BLESSING = new Buff({
  name: "Iuno: Blessing of the Wan Light", maxStacks: 10, duration: 60 * 10,
  stats: [[Stat.Amp, 4]], perStack: true,
  applyStats: () => {
    if (frozenStacks() >= 10 && currentTeam().slots.find((m) => m.resonator === IUNO_RESONATOR)?.isHeld(IO_S2)) {
      addStatAs(IO_S2, Stat.Amp, 40);
    }
  },
  lostOnSwap: true,
});

const IUNO_DOMAIN = new Buff({
  name: "Iuno: Full Moon Domain", duration: 60 * 30,
  tick: { every: 60 * 5, fire: () => { if (isActive()) addStamina(2000); } },
  grants: [{ on: onApplied(SHIELD), buff: IUNO_BLESSING, stacks: () => applied(SHIELD) }],
});

const IO_INHERENT_2 = new Inherent({
  name: "Inherent: Derivation",
  updateBuffs: () => { if (casting(Cast.Intro) || casting(Cast.Liberation)) applyCurrent(IUNO_BLESSING, 5); },
});
const IO_INHERENT_1 = new Inherent({ name: "Inherent: Waxing Ascent" });

const IUNO_OUTRO = new Buff({
  name: "Iuno: Outro",
  duration: 60 * 14,
  stats: [[Stat.Amp, 50, Type.Heavy]],
  lostOnSwap: true,
});

const MOONBOW = new Set<Action>([MA1, MA2, MA3, MDC, MSkill, FMA1, FMA2, FMA3, FMSkill]);
const MOONBOW_CYCLE = new Set<Action>([MA1, MA2, MA3, MDC, FMA1, FMA2, FMA3]);

const SHIELDING = new Set<Action>([
  BA1, BA2, BA3, DC, MA1, MA2, MA3, MDC, Skill, ESkill, MSkill, Liberation, Intro,
  JumpHeavy, FJump, FMA1, FMA2, FMA3, FMSkill, FHA,
]);

const IUNO_TALENTS = new Talent({
  name: "Iuno: Talents",
  stats: [[Stat.CritRate, 8], [Stat.BonusAtk, 11.9999997]],
});

const IUNO_RESONATOR = new Resonator({
  id: 1410,
  body: Body.FemaleM,
  release: 2.65,
  name: "Iuno",
  stats: [[Stat.BaseHp, 10525], [Stat.BaseAtk, 450], [Stat.BaseDef, 1124.4424]],
  talent: IUNO_TALENTS,
  inherent1: IO_INHERENT_1,
  inherent2: IO_INHERENT_2,
  element: Attribute.Aero,
  weapon: WeaponType.Gauntlets,
  color: "#2d8cd4",
  actions: [BA1, BA1.swapIn(), BA2, BA3, DC, MA1, MA1.swapIn(), MA2, MA3, MDC, Skill, ESkill, MSkill, Liberation, Intro,
    Outro, JumpHeavy, FJump, FMA1, FMA1.swapIn(), FMA2, FMA3, FMSkill, FHA],
  maxEnergy: 12500,
  maxForte1: 100,

  updateBuffs: () => {
    if (runningAnyOf(SHIELDING)) applyCurrent(SHIELD, 1);
  },

});

const IO_S1_REGEN = new Buff({
  name: "Iuno S1: Wax or Wane, All Gild the Bough (Energy)",
  tick: {
    every: () => (stacksOfTeam(IUNO_DOMAIN) > 0 && currentTeam().slots[currentTeam().onField]!
      .resonator === IUNO_RESONATOR ? 60 : 0),
    fire: () => addGain({ energy: 100 }),
  },
});

const IO_S1 = new Sequence({
  name: "Iuno S1: Wax or Wane, All Gild the Bough",
  combatStart: () => applyCurrent(IO_S1_REGEN, 1),
  applyStats: () => {
    if (isHeld(LUNAR_CYCLE)) addStat(Stat.BonusAtk, 40);
  },
});

const IO_S2 = new Sequence({ name: "Iuno S2: Day or Night, Let This Be Eternal" });

const IO_S3 = new Sequence({
  name: "Iuno S3: I Drink Deep of Their Forgetting",
  updateBuffs: () => {
    if (!runningAction(MSkill) && !runningAction(FMSkill)) return;
    for (let p = previousPress(); p; p = p.formOf) {
      if (MOONBOW_CYCLE.has(p)) chainAs(p);
    }
  },
  applyStats: () => { if (runningAnyOf(MOONBOW) && isHeld(LUNAR_CYCLE)) addStat(Stat.Amp, 65); },
});

const IO_S4 = new Sequence({
  name: "Iuno S4: Rainy Season Dwell in My Eyes",
  updateDebuffs: () => {
    if (runningAction(FHA)) applyOthers(IUNO_BLESSING, 1);
  },
});

const IO_S5 = new Sequence({
  name: "Iuno S5: A Thousand Futile Glimpses",
  stats: [[Stat.DmgBonus, 20, Type.Liberation]],
});

const IO_S6 = new Sequence({
  name: "Iuno S6: I Am the Constant in the Chaos",
  applyStats: () => { if (runningAction(FHA)) addStat(Stat.AddMv, 160000); },
  updateDebuffs: () => { if (runningAction(FHA)) addGain({ forte1: 100 }); },
  updateBuffs: () => { if (runningAction(FHA)) resetCooldown(ARC_CD); },
});

const IO_SEQUENCES = [IO_S1, IO_S2, IO_S3, IO_S4, IO_S5, IO_S6];

const IO_ROTATION = new Rotation([
  Intro, MYA, HERON.instaDash(), FALLACY, NM_KELPIE.instaDash(),
  Liberation, JumpHeavy,
  FMA123, FMSkill.dash(), FMSkill,
  FHA.insta(), Outro,
]);

const IO_ROTATION_MDPS = new Rotation([
  Intro, ESkill,
  JumpHeavy,
  FMSkill.dash(),
  FMA123, MYA, Liberation,
  FMA123, FMSkill,
  MA123,
  FHA.insta(), Outro,
]);

const IO_ROTATION_MDPS_S6 = new Rotation([
  Intro, Liberation, JumpHeavy,
  FMSkill.dash(),
  FMA123, FMSkill,
  FHA, MYA,
  FMSkill,
  FMA123, FMSkill, Outro,
]);

export const IUNO = new Loadout({
  id: 14101,
  resonator: IUNO_RESONATOR,
  weapons: [IUNO_SIG, NEW_STD_GAUNTLET, MARCATO, ABYSS_SURGES, VERITYS_HANDLE, STONARD, AETHER_STRIKE],
  echoes: new Echoes({
    sets: [
    new EchoLoadout(MYA_MAINSLOT, COV_3PC, SIERRA_GALE_2PC),
    new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC),
    new EchoLoadout(FALLACY_MAINSLOT, REJUV_5PC),
  ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Aero3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.Liberation, Substat.AtkPct, Substat.FlatAtk,
      Substat.Skill),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.Liberation, Substat.AtkPct, Substat.FlatAtk,
      Substat.Skill, Substat.Basic),
  }),
  rotation: IO_ROTATION,
  sequences: IO_SEQUENCES,
});

export const IUNO_MDPS = new Loadout({
  id: 14102,
  resonator: IUNO_RESONATOR,
  weapons: [IUNO_SIG, NEW_STD_GAUNTLET, ABYSS_SURGES, VERITYS_HANDLE, STONARD, AETHER_STRIKE],
  echoes: new Echoes({
    sets: [
    new EchoLoadout(MYA_MAINSLOT, COV_3PC, SIERRA_GALE_2PC),
    new EchoLoadout(NM_KELPIE_MAINSLOT, WINDWARD_5PC).requires(CARTETHYIA_RESONATOR, CIACCONA_RESONATOR,
      ROVER_AERO_RESONATOR),
  ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Aero3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.Liberation, Substat.AtkPct, Substat.FlatAtk,
      Substat.Skill),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.Liberation, Substat.AtkPct, Substat.FlatAtk,
      Substat.Skill, Substat.Basic),
  }),
  rotation: { 0: IO_ROTATION_MDPS, 6: IO_ROTATION_MDPS_S6 },
  sequences: IO_SEQUENCES,
});
