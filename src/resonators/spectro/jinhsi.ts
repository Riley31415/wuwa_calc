import { Stat, Attribute, WeaponType, Type, Subtype, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence, matrix } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { currentCast, currentHit, onAction, runningAction, runningAnyOf, runningBullet, isType, currentTeam, chainAs, applyCurrent, applyTeam, isHeld, revokeCurrent, revokeTeam, setStacksSelf, stacksOf, addStat, frozenStacks } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { SWAP, ActionGroup, Action, Cooldown, SUCCESSFUL_DODGE } from "../../engine/def/action.js";
import { START_LAST, SWAPIN } from "../../engine/def/markers.js";
import { AGES_OF_HARVEST } from "../../weapons/broadblade.js";
import { NEW_STD_BRAUDBLADE, LUSTROUS_RAZOR } from "../../weapons/standard.js";
import { JUE_MAINSLOT, CELESTIAL_LIGHT_5PC, JUE } from "../../echoes/jinzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { UNISON, unisonOutro } from "../../engine/def/unison.js";
import { SUHSIN_MAINSLOT, SWORN_VIGIL_5PC, SUHSIN } from "../../echoes/mengzhou.js";

function jinhsiAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Spectro, scaling: Scaling.Atk, ...def });
}

const RADIANCE_WINDOW = new Buff({ name: "Jinhsi: Overflowing Radiance", duration: 60 * 5 });
const INCARNATION = new Buff({ name: "Jinhsi: Incarnation", duration: 60 * 10 });
const ORDINATION_GLOW = new Buff({ name: "Jinhsi: Ordination Glow", duration: 60 * 5 });

const BA1 = jinhsiAction("Basic - Slash of Breaking Dawn 1", { input: Input.Basic, castPosition: Position.Grounded,
  lacks: [ORDINATION_GLOW], animFrames: 28, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 17, mv: 6647, energy: 124, concerto: 248, offtune: 3960 }]});
const BA2 = jinhsiAction("Basic - Slash of Breaking Dawn 2", { input: Input.Basic, inputPriority: 1, after: [BA1],
  castPosition: Position.Grounded, lacks: [ORDINATION_GLOW], animFrames: 45, castPriority: 2, node: Node.Normal,
  cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 14, mv: 3899, energy: 73, concerto: 146, offtune: 2324 },
    { hitFrame: 27, mv: 1950, energy: 37, concerto: 73, offtune: 1162 },
    { hitFrame: 34, mv: 1950, energy: 37, concerto: 73, offtune: 1162 },
    { hitFrame: 42, mv: 1950, energy: 37, concerto: 73, offtune: 1162 },
  ]});
const BA3 = jinhsiAction("Basic - Slash of Breaking Dawn 3", { input: Input.Basic, inputPriority: 1, after: [BA2],
  animFrames: 47, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 15, mv: 1065, energy: 20, concerto: 40, offtune: 635 },
    { hitFrame: 18, mv: 1065, energy: 20, concerto: 40, offtune: 635 },
    { hitFrame: 21, mv: 1065, energy: 20, concerto: 40, offtune: 635 },
    { hitFrame: 24, mv: 1065, energy: 20, concerto: 40, offtune: 635 },
    { hitFrame: 27, mv: 1065, energy: 20, concerto: 40, offtune: 635 },
    { hitFrame: 30, mv: 1065, energy: 20, concerto: 40, offtune: 635 },
    { hitFrame: 33, mv: 1065, energy: 20, concerto: 40, offtune: 635 },
    { hitFrame: 39, mv: 3194, energy: 60, concerto: 119, offtune: 1904 },
  ]});
const BA4 = jinhsiAction("Basic - Slash of Breaking Dawn 4", { input: Input.Basic, inputPriority: 1, after: [BA3],
  animFrames: 74, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 25, mv: 6309, energy: 118, concerto: 236, offtune: 3760 },
    { hitFrame: 33, mv: 9463, energy: 177, concerto: 353, offtune: 5640 },
  ],
  updateBuffs: () => applyCurrent(RADIANCE_WINDOW, 1),
});
const HA = jinhsiAction("Heavy - Slash of Breaking Dawn", { castStamina: -2500, input: Input.BasicHold, animFrames: 106,
  castPriority: 2,
  node: Node.Normal, cast: Cast.Heavy, type: Type.Heavy, bullets: [
    { hitFrame: 15, mv: 2386, energy: 40, concerto: 80, offtune: 1280 },
    { hitFrame: 22, commitFrame: 15, mv: 2386, energy: 40, concerto: 80, offtune: 1280 },
    { hitFrame: 29, commitFrame: 15, mv: 2386, energy: 40, concerto: 80, offtune: 1280 },
    { hitFrame: 37, commitFrame: 15, mv: 2386, energy: 40, concerto: 80, offtune: 1280 },
    { hitFrame: 44, commitFrame: 15, mv: 2386, energy: 40, concerto: 80, offtune: 1280 },
    { hitFrame: 75, mv: 3579, energy: 60, concerto: 120, offtune: 1920 },
    { hitFrame: 90, mv: 8351, energy: 140, concerto: 280, offtune: 4480 },
  ]});
const MA = jinhsiAction("Mid-air - Slash of Breaking Dawn Plunge", { castStamina: -3000, input: Input.Basic,
  castPosition: Position.Midair,
  lacks: [ORDINATION_GLOW], endPosition: Position.Grounded, animFrames: 95, animPriority: { 71: 2 }, castPriority: 6,
  node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 7, mv: 1233, energy: 6, concerto: 10, offtune: 496 },
    { hitFrame: 38, mv: 2466, energy: 11, concerto: 20, offtune: 992 },
    { hitFrame: 52, mv: 8629, energy: 37, concerto: 70, offtune: 3472 },
  ]});
const DC = jinhsiAction("Dodge Counter - Slash of Breaking Dawn", { input: Input.Basic, inputPriority: 11,
  after: [SUCCESSFUL_DODGE], animFrames: 48, castPriority: 2, node: Node.Normal, cast: Cast.DodgeCounter,
  type: Type.Basic, bullets: [
    { hitFrame: 15, mv: 1468, energy: 28, concerto: 55, offtune: 875 },
    { hitFrame: 18, mv: 1468, energy: 28, concerto: 55, offtune: 875 },
    { hitFrame: 21, mv: 1468, energy: 28, concerto: 55, offtune: 875 },
    { hitFrame: 24, mv: 1468, energy: 28, concerto: 55, offtune: 875 },
    { hitFrame: 27, mv: 1468, energy: 28, concerto: 55, offtune: 875 },
    { hitFrame: 30, mv: 1468, energy: 28, concerto: 55, offtune: 875 },
    { hitFrame: 33, mv: 1468, energy: 28, concerto: 55, offtune: 875 },
    { hitFrame: 39, mv: 4402, energy: 82, concerto: 164, offtune: 2624 },
  ]});

const SKILL_CD = new Cooldown({ frames: 60 * 3 });
const Skill = jinhsiAction("Skill - Trailing Lights of Eons", { input: Input.Skill, animFrames: 64,
  animPriority: { 64: 2 }, castPriority: 4, cooldown: SKILL_CD, node: Node.Skill, cast: Cast.Skill, type: Type.Skill,
  bullets: [
    { hitFrame: 11, mv: 1946, energy: 28, concerto: 55, offtune: 870 },
    { hitFrame: 16, mv: 1946, energy: 28, concerto: 55, offtune: 870 },
    { hitFrame: 21, mv: 1946, energy: 28, concerto: 55, offtune: 870 },
    { hitFrame: 26, mv: 1946, energy: 28, concerto: 55, offtune: 870 },
    { hitFrame: 42, mv: 7784, energy: 109, concerto: 218, offtune: 3480 },
  ]});
const Skill2 = jinhsiAction("Skill - Overflowing Radiance", {
  animFrames: 84, castPriority: 4, cooldown: 60 * 12, input: Input.Skill, inputPriority: 1, holds: RADIANCE_WINDOW,
  node: Node.Skill, cast: Cast.Skill, type: Type.Skill, bullets: [
    { hitFrame: 11, mv: 987, energy: 7, offtune: 199 },
    { hitFrame: 16, mv: 987, energy: 7, offtune: 199 },
    { hitFrame: 21, mv: 987, energy: 7, offtune: 199 },
    { hitFrame: 26, mv: 987, energy: 7, offtune: 199 },
    { hitFrame: 33, mv: 2959, energy: 19, offtune: 596 },
    { hitFrame: 41, mv: 2959, energy: 19, offtune: 596 },
    { hitFrame: 49, mv: 2959, energy: 19, offtune: 596 },
    { hitFrame: 56, mv: 2959, energy: 19, offtune: 596 },
    { hitFrame: 74, mv: 3945, energy: 25, offtune: 794 },
  ], castConcerto: 400,
  updateBuffs: () => {
    revokeCurrent(RADIANCE_WINDOW);
    applyCurrent(INCARNATION, 1);
  },
});

const IncBA1 = jinhsiAction("Basic - Incarnation 1", { input: Input.Basic, inputPriority: 2, holds: INCARNATION,
  lacks: ORDINATION_GLOW, animFrames: 26, castPriority: 2, node: Node.Forte, cast: Cast.Basic, type: Type.Skill,
  bullets: [{ hitFrame: 15, commitFrame: 12, mv: 8862, energy: 124, concerto: 124, offtune: 3960 }]});
const IncBA2 = jinhsiAction("Basic - Incarnation 2", { input: Input.Basic, inputPriority: 3, after: [IncBA1],
  holds: INCARNATION, animFrames: 41, castPriority: 2, node: Node.Forte, cast: Cast.Basic, type: Type.Skill,
    bullets: [
    { hitFrame: 16, commitFrame: 13, mv: 7797, energy: 109, concerto: 109, offtune: 3485 },
    { hitFrame: 25, commitFrame: 13, mv: 2599, energy: 37, concerto: 37, offtune: 1162 },
    { hitFrame: 29, commitFrame: 13, mv: 2599, energy: 37, concerto: 37, offtune: 1162 },
  ]});
const IncBA3 = jinhsiAction("Basic - Incarnation 3", { input: Input.Basic, inputPriority: 3, after: [IncBA2],
  holds: INCARNATION, animFrames: 54, castPriority: 2, node: Node.Forte, cast: Cast.Basic, type: Type.Skill,
    bullets: [
    { hitFrame: 26, commitFrame: 18, mv: 9944, energy: 139, concerto: 139, offtune: 4445 },
    { hitFrame: 31, mv: 6630, energy: 93, concerto: 93, offtune: 2964 },
  ]});
const IncBA4 = jinhsiAction("Basic - Incarnation 4", {
  input: Input.Basic, inputPriority: 3, after: [IncBA3], holds: INCARNATION, animFrames: 87, castPriority: 2,
  node: Node.Forte, cast: Cast.Basic, type: Type.Skill, bullets: [
    { hitFrame: 0, mv: 1867, energy: 27, concerto: 27, offtune: 835 },
    { hitFrame: 9, commitFrame: 0, mv: 1867, energy: 27, concerto: 27, offtune: 835 },
    { hitFrame: 18, commitFrame: 0, mv: 1867, energy: 27, concerto: 27, offtune: 835 },
    { hitFrame: 27, commitFrame: 0, mv: 1867, energy: 27, concerto: 27, offtune: 835 },
    { hitFrame: 36, commitFrame: 0, mv: 1867, energy: 27, concerto: 27, offtune: 835 },
    { hitFrame: 45, commitFrame: 0, mv: 1867, energy: 27, concerto: 27, offtune: 835 },
    { hitFrame: 71, commitFrame: 0, mv: 7467, energy: 105, concerto: 105, offtune: 3338 },
  ],
  updateBuffs: () => {
    revokeCurrent(INCARNATION);
    applyCurrent(ORDINATION_GLOW, 1);
  },
});
const IncHeavy = jinhsiAction("Heavy - Incarnation", { castStamina: -3000,
  input: Input.Basic, holds: ORDINATION_GLOW, animFrames: 78,
  animPriority: { 0: 6, 67: 2 }, castPriority: 2, node: Node.Forte, cast: Cast.Basic, type: Type.Heavy, bullets: [
    { hitFrame: 36, mv: 4772, energy: 60, concerto: 60, offtune: 1920 },
    { hitFrame: 48, mv: 11134, energy: 140, concerto: 140, offtune: 4480 },
  ]});
const IncDodge = jinhsiAction("Dodge Counter - Incarnation", { input: Input.Basic, inputPriority: 14,
  after: [SUCCESSFUL_DODGE], holds: INCARNATION, animFrames: 87, castPriority: 2, node: Node.Forte,
  cast: Cast.DodgeCounter, type: Type.Basic, bullets: [
    { hitFrame: 20, mv: 4389, concerto: 62, offtune: 1962 },
    { hitFrame: 48, mv: 3292, concerto: 46, offtune: 1472 },
    { hitFrame: 56, mv: 3292, concerto: 46, offtune: 1472 },
    { hitFrame: 71, mv: 10971, concerto: 154, offtune: 4904 },
  ]});
const Skill3 = jinhsiAction("Skill - Crescent Divinity", { input: Input.Skill, inputPriority: 1, holds: INCARNATION,
  animFrames: 87, castPriority: 4, cooldown: SKILL_CD, cooldownFrames: 60 * 10, node: Node.Forte, cast: Cast.Skill,
  type: Type.Skill, bullets: [
    { hitFrame: 20, commitFrame: 29, mv: 10076, energy: 64, offtune: 2028 },
    { hitFrame: 53, mv: 7557, energy: 48, offtune: 1521 },
    { hitFrame: 60, mv: 7557, energy: 48, offtune: 1521 },
    { hitFrame: 71, mv: 25190, energy: 159, offtune: 5068 },
  ], castConcerto: 800});

const Skill4 = jinhsiAction("Forte Skill - Illuminous Epiphany", {
  animFrames: 174, castPriority: 10, timestop: [0, 132], motionStop: [0, 174], input: Input.Skill, inputPriority: 1,
    holds: ORDINATION_GLOW,
  node: Node.Forte, cast: Cast.Skill, type: Type.Skill, bullets: [
    { hitFrame: 87, mv: 1989, energy: 33, offtune: 2400 },
    { hitFrame: 93, commitFrame: 87, mv: 1989, energy: 33, offtune: 2400 },
    { hitFrame: 99, commitFrame: 87, mv: 1989, energy: 33, offtune: 2400 },
    { hitFrame: 105, commitFrame: 87, mv: 1989, energy: 33, offtune: 2400 },
    { hitFrame: 111, commitFrame: 87, mv: 1989, energy: 33, offtune: 2400 },
    { hitFrame: 117, commitFrame: 87, mv: 1989, energy: 33, offtune: 2400 },
    { hitFrame: 128, mv: 34792, energy: 567, offtune: 42002 },
  ], castConcerto: 2000,
  updateBuffs: () => revokeCurrent(ORDINATION_GLOW),
});
const UNISON_CD = new Cooldown({ frames: 60 * 25 });
const Skill4_Unison = Skill4.variant("Forte Skill - Illuminous Epiphany", { inputPriority: 2, cooldown: UNISON_CD,
  holds: ORDINATION_GLOW,
  updateBuffs: () => {
    revokeCurrent(ORDINATION_GLOW);
    applyCurrent(UNISON, 1);
  }
});
const INCARNATION_STAGES = [IncBA1, IncBA2, IncBA3, IncBA4];
const INCARNATION_STAGE = new Buff({ maxStacks: 3, lostOnSwap: true });

const EPIPHANY = new Set<Action>([Skill4, Skill4_Unison]);
const stellaGlamor = (): boolean => runningBullet(Skill4, -1) || runningBullet(Skill4_Unison, -1);

const Liberation = jinhsiAction("Liberation - Purge of Light", {
  input: Input.Liberation, animFrames: 231, animPriority: { 203: 0 }, castPriority: 10, timestop: [0, 231],
    motionStop: [0, 231], cooldown: 60 * 24,
  node: Node.Liberation, cast: Cast.Liberation, type: Type.Liberation,
    bullets: [{ hitFrame: 106, mv: 49981, offtune: 25200 }, { hitFrame: 114, mv: 116622, offtune: 58800 }],
    castEnergy: -15000,
});

const Intro = jinhsiAction("Intro - Loong's Halo", {
  input: Input.Intro, endPosition: Position.Grounded, qteFrames: 42, animFrames: 60, blocks: { swap: 78 },
    animPriority: { 60: 1 }, castPriority: 11, motionStop: [4, 37],
  node: Node.Intro, cast: Cast.Intro, type: Type.Intro, bullets: [{ hitFrame: 49, mv: 15905, energy: 1000,
    offtune: 8000 }],
  updateBuffs: () => {
    if (!isHeld(INCARNATION)) applyCurrent(RADIANCE_WINDOW, 1);
  },
});
const Outro = jinhsiAction("Outro - Temporal Bender", {
  animFrames: 0,
  cast: Cast.Outro, input: Input.SwapOut, minConcerto: 10000, castConcerto: -10000,
  updateBuffs: () => applyCurrent(TEMPORAL_BENDER, 1),
});
const OutroUnison = unisonOutro(Outro);

const TEMPORAL_BENDER = new Buff({ name: "Jinhsi: Temporal Bender", duration: 60 * 20 });

// [any damage, Coordinated Attack] by element; a stack count is the fight frame it reopens at.
const ERAS_CHANNELS = new Map<Attribute, [Buff, Buff]>();
for (const attribute of [Attribute.Aero, Attribute.Electro, Attribute.Fusion, Attribute.Glacio, Attribute.Spectro,
    Attribute.Havoc]) {
  ERAS_CHANNELS.set(attribute, [new Buff({ maxStacks: 1e9 }), new Buff({ maxStacks: 1e9 })]);
}
const ERAS_IN_UNITY = new Buff({
  name: "Jinhsi: Eras in Unity",
  hitGlobal: () => {
    const element = currentHit().element;
    if (currentCast().scaling === Scaling.Dot || !element || element === Attribute.Physical) return;
    const [plain, coordinated] = ERAS_CHANNELS.get(element)!;
    const now = currentTeam().frame, shut = now + (isHeld(TEMPORAL_BENDER) ? 60 : 180);
    if (stacksOf(plain) <= now) {
      setStacksSelf(plain, shut);
      applyTeam(INCANDESCENCE, 1);
    }
    if (isType(Subtype.Coordinated) && stacksOf(coordinated) <= now) {
      setStacksSelf(coordinated, shut);
      applyTeam(INCANDESCENCE, 2);
    }
  },
});

const INCANDESCENCE = new Buff({
  name: "Jinhsi: Incandescence", maxStacks: 50,
  applyStats: () => { if (stellaGlamor()) addStat(Stat.AddMv, 4454 * frozenStacks()); },
  afterAction: () => { if (runningAnyOf(EPIPHANY)) revokeTeam(INCANDESCENCE); },
});

const RADIANT_SURGE = new Inherent({
  name: "Inherent: Radiant Surge",
  stats: [[Stat.DmgBonus, 20, Attribute.Spectro]],
});

const CONVERGED_FLASH = new Inherent({
  name: "Inherent: Converged Flash",
  applyStats: () => { if (runningAction(Intro)) addStat(Stat.MulMv, 50); },
});

const HERALD_OF_REVIVAL = new Buff({
  name: "Jinhsi S1: Herald of Revival", maxStacks: 4, duration: 60 * 6,
  applyStats: () => {
    if (runningAnyOf(EPIPHANY)) addStat(Stat.DmgBonus, 20 * frozenStacks());
  },
  afterAction: () => { if (runningAnyOf(EPIPHANY)) revokeCurrent(HERALD_OF_REVIVAL); },
});

const JX_S1 = new Sequence({
  name: "Jinhsi S1: Abyssal Ascension",
  updateBuffs: () => {
    if (runningAction(IncBA1) || runningAction(IncBA2) || runningAction(IncBA3) || runningAction(IncBA4) ||
        runningAction(Skill3)) {
      applyCurrent(HERALD_OF_REVIVAL, 1);
    }
  },
});

const JX_S2 = new Sequence({ name: "Jinhsi S2: Chronofrost Repose" ,
  combatStart: () => { applyTeam(INCANDESCENCE, 50); },
});

const IMMORTALS_DESCENDANCY = new Buff({
  name: "Jinhsi S3: Immortal's Descendancy", maxStacks: 2, duration: 60 * 20,
  stats: [[Stat.BonusAtk, 25]], perStack: true,
});

const JX_S3 = new Sequence({
  name: "Jinhsi S3: Celestial Incarnate",
  grants: [{ on: onAction(Intro), buff: IMMORTALS_DESCENDANCY }],
});

const JX_S4_TEAM = new Buff({
  name: "Jinhsi S4: Benevolent Grace",
  duration: 60 * 20,
  stats: [[Stat.DmgBonus, 20]],
});

const JX_S4 = new Sequence({
  name: "Jinhsi S4: Benevolent Grace",
  updateBuffs: () => {
    if (runningAction(Liberation) || runningAnyOf(EPIPHANY)) applyTeam(JX_S4_TEAM, 1);
  },
});

const JX_S5 = new Sequence({
  name: "Jinhsi S5: Frostfire Illumination",
  applyStats: () => { if (runningAction(Liberation)) addStat(Stat.MulMv, 120); },
});

const JX_S6 = new Sequence({
  name: "Jinhsi S6: Thawing Triumph",
  applyStats: () => {
    if (runningAnyOf(EPIPHANY)) addStat(Stat.MulMv, 45);
  },
});

const JINHSI_TALENTS = new Talent({
  name: "Jinhsi: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.CritRate, 8]],
});

export const JINHSI_RESONATOR = new Resonator({
  id: 1304,
  body: Body.FemaleM,
  release: 1.1,
  name: "Jinhsi",
  matrix: matrix("Jinhsi", 25),
  talent: JINHSI_TALENTS,
  inherent1: RADIANT_SURGE,
  inherent2: CONVERGED_FLASH,
  element: Attribute.Spectro,
  weapon: WeaponType.Broadblade,
  color: "#c2ecfb",
  actions: [BA1, BA2, BA2.swapIn(), BA3, BA4, HA, MA, MA.swapIn(), DC, Skill, Skill2, IncBA1, IncBA1.swapIn(), IncBA2,
    IncBA3, IncBA4, IncHeavy, IncHeavy.swapIn(), IncDodge, Skill3, Skill4, Liberation, Intro, Outro, Skill4_Unison,
    OutroUnison],
  maxEnergy: 15000,

  updateBuffs: () => {
    const stage = INCARNATION_STAGES.findIndex((a) => runningAction(a));
    if (stage === 3 || !isHeld(INCARNATION)) revokeCurrent(INCARNATION_STAGE);
    else if (stage >= 0) setStacksSelf(INCARNATION_STAGE, stage + 1);
    else if (isHeld(INCARNATION_STAGE) && !runningAction(SUCCESSFUL_DODGE))
      chainAs(INCARNATION_STAGES[stacksOf(INCARNATION_STAGE) - 1]!);
  },

  combatStart: () => applyCurrent(ERAS_IN_UNITY, 1),

  stats: [[Stat.BaseHp, 10825], [Stat.BaseAtk, 412.5], [Stat.BaseDef, 1258.8866]],
});

const BA1234 = new ActionGroup("Basic - Slash of Breaking Dawn 1234", [BA1, BA2, BA3, BA4]);
const BA234 = new ActionGroup("Basic - Slash of Breaking Dawn 234", [BA2, BA3, BA4]);

const IncBA12 = new ActionGroup("Basic - Incarnation 12", [IncBA1, IncBA2]);
const IncBA34 = new ActionGroup("Basic - Incarnation 34", [IncBA3, IncBA4]);
const IncBA123 = new ActionGroup("Basic - Incarnation 123", [IncBA1, IncBA2, IncBA3]);

const JX_ROTATION_FULL = new Rotation([
  START_LAST, BA1.insta(), Liberation, Skill.insta(), SWAP,

  Intro.previsit(), Skill2,
  IncBA12, Skill3, IncBA34,
  JUE, SUHSIN, Skill4_Unison, OutroUnison,

  Intro, Skill2,
  IncBA12, Skill3, IncBA34,
  Skill4, Liberation, Outro,
]);

const JX_ROTATION_EVERY_OTHER = new Rotation([
  START_LAST, BA2.insta(), Liberation.everyOther(), Skill.insta(), SWAP,

  SWAPIN, BA234.insta(), Skill2.insta(), JUE, SUHSIN, Liberation.everyOther(),
  IncBA1, IncBA2.instantJump(), IncBA3.instantJump(), IncBA4,
  Skill4_Unison, OutroUnison,

  Intro.previsit(), Skill2.instaDash(),
  IncBA12, Skill3, IncBA34,
  JUE, SUHSIN, Skill4_Unison, Liberation.everyOther(), OutroUnison,

  Intro, Skill2.instaDash(),
  IncBA12, Skill3, IncBA34,
  Skill4, Outro,
]);

const JX_ROTATION_SUPPORT = new Rotation([
  START_LAST, BA2.insta(), Liberation.everyOther(), Skill.insta(), SWAP,

  SWAPIN, BA234.insta(), Skill2.insta(), JUE, SUHSIN, Liberation.everyOther(),
  IncBA1, IncBA2.instantJump(), IncBA3.instantJump(), IncBA4,
  Skill4_Unison, OutroUnison,

  Intro, Skill2.instaDash(), JUE, SUHSIN,
  IncBA12, Skill3, IncBA34,
  Skill4_Unison, Liberation.everyOther(), OutroUnison,
]);

const JX_ECHOES = [
  new EchoLoadout(JUE_MAINSLOT, CELESTIAL_LIGHT_5PC),
  new EchoLoadout(SUHSIN_MAINSLOT, SWORN_VIGIL_5PC),
];

export const JINHSI = new Loadout({
  id: 13041,
  resonator: JINHSI_RESONATOR,
  weapons: [AGES_OF_HARVEST, NEW_STD_BRAUDBLADE, LUSTROUS_RAZOR],
  echoes: new Echoes({
    sets: JX_ECHOES,
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Spectro3, Mainstat.ATK1),
    substats: substats(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Skill, Substat.FlatAtk,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Skill, Substat.FlatAtk,
      Substat.Liberation, Substat.Basic),
  }),
  sequences: [JX_S1, JX_S2, JX_S3, JX_S4, JX_S5, JX_S6],
  rotation: JX_ROTATION_EVERY_OTHER,
});
export const JINHSI_FULL = new Loadout({
  id: 13042,
  resonator: JINHSI_RESONATOR,
  weapons: [AGES_OF_HARVEST, NEW_STD_BRAUDBLADE, LUSTROUS_RAZOR],
  echoes: new Echoes({
    sets: JX_ECHOES,
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Spectro3, Mainstat.ATK1),
    substats: substats(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Skill, Substat.FlatAtk,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Skill, Substat.FlatAtk,
      Substat.Liberation, Substat.Basic),
  }),
  sequences: [JX_S1, JX_S2, JX_S3, JX_S4, JX_S5, JX_S6],
  rotation: JX_ROTATION_FULL,
});
export const JINHSI_SUPPORT = new Loadout({
  id: 13043,
  resonator: JINHSI_RESONATOR,
  weapons: [AGES_OF_HARVEST, NEW_STD_BRAUDBLADE, LUSTROUS_RAZOR],
  echoes: new Echoes({
    sets: JX_ECHOES,
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Spectro3, Mainstat.ATK1),
    substats: substats(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Skill, Substat.FlatAtk,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Skill, Substat.FlatAtk,
      Substat.Liberation, Substat.Basic),
  }),
  sequences: [JX_S1, JX_S2, JX_S3, JX_S4, JX_S5, JX_S6],
  rotation: JX_ROTATION_SUPPORT,
});
