import { Stat, Attribute, WeaponType, Type, Subtype, Cast, Node, Scaling, BuffTarget, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Debuff, Talent, Inherent, Sequence, matrix } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { coordinatedBuff } from "../../engine/hooks/buffs.js";
import { isType, currentCast, currentHit, onAction, runningAction, runningAnyOf, casting, currentTeam, currentMember, onCast, queue, queueQTE, stacksOfEnemy, applyEnemy, revokeEnemy, isHeld, applyCurrent, applyTeam, removeStack, revokeCurrent, forte1, concerto, setConcerto, addGain, addStatAs, addStat, frozenStacks } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { ActionGroup, Action, Cooldown } from "../../engine/def/action.js";
import { ActionField } from "../../engine/def/field.js";
import { HEALS } from "../../engine/def/status.js";
import { HECATE_ACTIONS } from "./phrolova.js";
import { LETHEAN_ELEGY, RIME_DRAPED_SPROUTS, STRINGMASTER, WHISPERS_OF_SIRENS } from "../../weapons/rectifier.js";
import { NEW_STD_RECTIFIER, COSMIC_RIPPLES } from "../../weapons/standard.js";
import { AUGMENT, RADIANT_DAWN } from "../../weapons/battlepass.js";
import { HERON_MAINSLOT, MOONLIT_CLOUDS_5PC, REJUV_5PC, FALLACY, HERON, NM_CROWNLESS, FALLACY_MAINSLOT } from "../../echoes/jinzhou.js";
import { MIDNIGHT_VEIL_5PC, EMPYREAN_ANTHEM_5PC, HECATE_MAINSLOT, HECATE, LORELEI, LORELEI_MAINSLOT } from "../../echoes/rinascita.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { EchoRecord } from "../../echoes/record.js";

function cantaAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Havoc, scaling: Scaling.Atk, ...def });
}

const MIRAGE: Buff = new Buff({
  name: "Cantarella: Mirage",
  duration: 60 * 8,
  applyStats: () => { if (isHeld(CA_S4)) addStatAs(CA_S4, Stat.HealingBonus, 25); },
  afterAction: () => { if (forte1() <= 0) revokeCurrent(MIRAGE); },
});

const BA1 = cantaAction("Basic - Illusion Collapse 1", { input: Input.Basic, animFrames: 27, castPriority: 2,
  node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [{ hitFrame: 14, mv: 7953, energy: 100,
    concerto: 200,
  offtune: 3200 }]});
const BA2 = cantaAction("Basic - Illusion Collapse 2", { input: Input.Basic, inputPriority: 1, after: [BA1],
  animFrames: 45, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 16, mv: 3644, energy: 46, concerto: 92, offtune: 1466 },
    { hitFrame: 23, mv: 3644, energy: 46, concerto: 92, offtune: 1466 },
    { hitFrame: 29, mv: 3644, energy: 46, concerto: 92, offtune: 1466 },
    { hitFrame: 35, mv: 3644, energy: 46, concerto: 92, offtune: 1466 },
  ]});

const EHA = cantaAction("Heavy - Delusive Dive", { castStamina: -2000,
  endPosition: Position.Midair, input: Input.BasicHold, minForte1: 1, animFrames: 43, animPriority: { 43: 1 },
    castPriority: 5,
  node: Node.Normal, cast: Cast.Heavy, type: Type.Heavy, bullets: [
    { hitFrame: 10, mv: 5305, energy: 84, concerto: 167, offtune: 2668 },
    { hitFrame: 20, mv: 5305, energy: 84, concerto: 167, offtune: 2668 },
  ],
  updateBuffs: () => applyCurrent(MIRAGE, 1),
});

const FBA1 = cantaAction("Forte Basic - Phantom Sting 1", { input: Input.Basic, inputPriority: 2, minForte1: 1,
  holds: MIRAGE, animFrames: 47, animPriority: { 0: 5, 34: 4, 37: 2 }, castPriority: 2, node: Node.Forte,
  cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 10, mv: 3533, energy: 45, concerto: 89, offtune: 1422, forte2: 1,
      updateDebuffs: () => applyCurrent(HEALS, 1), forte1: -1 },
    { hitFrame: 21, mv: 3533, energy: 45, concerto: 89, offtune: 1422 },
    { hitFrame: 28, mv: 3533, energy: 45, concerto: 89, offtune: 1422 },
  ]});
const FBA2 = cantaAction("Forte Basic - Phantom Sting 2", { input: Input.Basic, inputPriority: 3, after: [FBA1],
  minForte1: 1, holds: MIRAGE, animFrames: 41, animPriority: { 0: 5, 24: 4, 30: 2 }, castPriority: 2, node: Node.Forte,
  cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 16, mv: 6293, energy: 80, concerto: 159, offtune: 2532, forte2: 1,
      updateDebuffs: () => applyCurrent(HEALS, 1), forte1: -1 },
    { hitFrame: 32, mv: 6293, energy: 80, concerto: 159, offtune: 2532 },
  ]});
const FBA3 = cantaAction("Forte Basic - Phantom Sting 3", { input: Input.Basic, inputPriority: 3, after: [FBA2],
  minForte1: 1, holds: MIRAGE, animFrames: 82, animPriority: { 0: 5, 48: 2 }, castPriority: 2, node: Node.Forte,
  cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 19, commitFrame: 0, mv: 6462, energy: 82, concerto: 163, offtune: 2600, forte2: 1,
      subtype: Subtype.Coordinated, updateDebuffs: () => applyCurrent(HEALS, 1), forte1: -1 },
    { hitFrame: 25, commitFrame: 8, mv: 6462, energy: 82, concerto: 163, offtune: 2600, subtype: Subtype.Coordinated },
    { hitFrame: 27, commitFrame: 15, mv: 6462, energy: 82, concerto: 163, offtune: 2600, subtype: Subtype.Coordinated },
    { hitFrame: 45, mv: 6462, energy: 82, concerto: 163, offtune: 2600, subtype: null },
  ],
  updateBuffs: () => dreamweavers(StingDreamweaver),
});

const Skill = cantaAction("Skill - Graceful Step", { input: Input.Skill, animFrames: 38, animPriority: { 37: 1 },
  castPriority: 3, cooldown: 60 * 6, node: Node.Skill, cast: Cast.Skill, type: Type.Skill,
  bullets: [{ hitFrame: 14, mv: 7360, energy: 78, offtune: 2468 }, { hitFrame: 22, mv: 7360, energy: 78,
  offtune: 2468 }], castConcerto: 1000, castForte1: 1});
const ESkill = cantaAction("Skill - Flickering Reverie", {
  input: Input.Skill, inputPriority: 1, holds: MIRAGE, animFrames: 28, animPriority: { 28: 2 }, castPriority: 4,
    cooldown: 60 * 12,
  node: Node.Skill, cast: Cast.Skill, subcast: Cast.Echo, type: Type.Skill,
    bullets: [{ hitFrame: 12, mv: 19623, energy: 165, offtune: 5264 }], castConcerto: 1000,
  afterAction: () => applyEnemy(HAZY_DREAM, 1),
});
const FSkill = cantaAction("Forte Skill - Perception Drain", { input: Input.Skill, inputPriority: 2, minForte2: 3,
  holds: MIRAGE,
  animFrames: 80, animPriority: { 0: 5 }, castPriority: 8, cooldown: 60 * 18,
  node: Node.Forte, cast: Cast.Skill, subcast: Cast.Echo, type: Type.Basic, bullets: [
    { hitFrame: 41, mv: 66799, energy: 1055, offtune: 28932 },
    { hitFrame: 53, mv: 66799, energy: 1055, offtune: 28932 },
  ], castConcerto: 1200, castForte2: -3,
  updateBuffs: () => applyCurrent(HEALS, 1),
  afterAction: () => applyEnemy(HAZY_DREAM, 1),
});

const Liberation = cantaAction("Liberation - Beneath the Sea", {
  input: Input.Liberation, animFrames: 214, castPriority: 10, timestop: [0, 214], motionStop: [0, 170],
    cooldown: 60 * 25,
  node: Node.Liberation, cast: Cast.Liberation, subcast: Cast.Echo, type: Type.Basic,
    bullets: [{ hitFrame: 170, mv: 37600, offtune: 48000 }], castForte1: 3, castEnergy: -12500,
  updateBuffs: () => applyTeam(DIFFUSION_WINDOW, isHeld(CA_S5) ? 26 : 21),
});
const DIFFUSION_FIELD = new ActionField("Cantarella: Diffusion");
const ACTION_DIFFUSION = cantaAction("Liberation - Diffusion", { node: Node.Liberation, type: Type.Basic,
  subtype: Subtype.Coordinated, bullets: [{ hitFrame: 0, mv: 1454 }], field: DIFFUSION_FIELD });

const DREAMWEAVER = { type: Type.Basic, subtype: Subtype.Coordinated };
const IntroDreamweaver = cantaAction("Intro - Dreamweaver", { animFrames: 5, node: Node.Liberation, ...DREAMWEAVER,
  bullets: [{ hitFrame: 5, commitFrame: 0, mv: 1454 }] });
const StingDreamweaver = cantaAction("Basic - Dreamweaver", { animFrames: 5, node: Node.Liberation, ...DREAMWEAVER,
  bullets: [{ hitFrame: 5, commitFrame: 0, mv: 1454 }] });
function dreamweavers(tick: Action): void { for (let i = 0; i < 3; i++) queue(tick); }

const Intro = cantaAction("Intro - Ripple", {
  input: Input.Intro, lacks: MIRAGE, endPosition: Position.Grounded, qteFrames: 33, animFrames: 76,
    blocks: { swap: 80 },
    animPriority: { 76: 2 }, castPriority: 11, motionStop: [4, 30],
  node: Node.Intro, cast: Cast.Intro, type: Type.Intro, bullets: [
    { hitFrame: 36, mv: 4225, energy: 250, offtune: 2528 },
    { hitFrame: 42, mv: 4225, energy: 250, offtune: 2528 },
    { hitFrame: 48, mv: 4225, energy: 250, offtune: 2528 },
    { hitFrame: 54, mv: 4225, energy: 250, offtune: 2528 },
  ], castForte1: 1,
});
const REBIRTH_CD = new Cooldown({ frames: 60 * 25 });
const IntroRebirth = Intro.variant("Intro - Ripple (Abyssal Rebirth)", { inputPriority: 1, cooldown: REBIRTH_CD,
  updateBuffs: () => applyCurrent(ABYSSAL_REBIRTH, 6) });
const BA3 = cantaAction("Basic - Illusion Collapse 3", { input: Input.Basic, inputPriority: 1,
  after: [BA2, Intro, IntroRebirth], animFrames: 50, castPriority: 2, node: Node.Normal, cast: Cast.Basic,
  type: Type.Basic, bullets: [
    { hitFrame: 4, mv: 7257, energy: 92, concerto: 183, offtune: 2920, forte1: 1 },
    { hitFrame: 19, mv: 7257, energy: 92, concerto: 183, offtune: 2920 },
  ]});
const EIntro = cantaAction("Intro - Tidal Surge", { endPosition: Position.Grounded, qteFrames: 36,
  input: Input.Intro, holds: MIRAGE, animFrames: 83, blocks: { swap: 80 }, animPriority: { 83: 2 }, castPriority: 11,
    motionStop: [4, 49],
  node: Node.Intro, cast: Cast.Intro, type: Type.Intro, bullets: [
    { hitFrame: 26, mv: 1690, energy: 100, offtune: 1064, subtype: Subtype.Coordinated },
    { hitFrame: 32, mv: 1690, energy: 100, offtune: 1064, subtype: Subtype.Coordinated },
    { hitFrame: 35, mv: 1690, energy: 100, offtune: 1064, subtype: Subtype.Coordinated },
    { hitFrame: 48, mv: 11830, energy: 700, offtune: 7448, subtype: null },
  ], castForte1: 1,
  updateBuffs: () => dreamweavers(IntroDreamweaver),
});
const EIntroRebirth = EIntro.variant("Intro - Tidal Surge (Abyssal Rebirth)", { inputPriority: 1, cooldown: REBIRTH_CD,
  updateBuffs: () => { applyCurrent(ABYSSAL_REBIRTH, 6); dreamweavers(IntroDreamweaver); } });
const Outro = cantaAction("Outro - Gentle Tentacles", {
  animFrames: 0,
  cast: Cast.Outro, input: Input.SwapOut, minConcerto: 10000, castConcerto: -10000,
  updateBuffs: () => queueQTE(CANTARELLA_OUTRO),
});

const ESKILL_JOLT = new Action("Jolt", { animFrames: 0, node: Node.Skill, element: Attribute.Havoc,
  scaling: Scaling.Atk, type: Type.Basic, bullets: [{ hitFrame: 0, mv: 19881 }]});

const DIFFUSION_WINDOW = coordinatedBuff("Cantarella: Diffusion", 26, () => CANTARELLA_RESONATOR, ACTION_DIFFUSION);

const POISON = new Buff({
  name: "Inherent: Poison", maxStacks: 2, duration: 60 * 10,
  stats: [[Stat.DmgBonus, 6, Attribute.Havoc]], perStack: true,
});

const ABYSSAL_REBIRTH: Buff = new Buff({
  name: "Cantarella: Abyssal Rebirth", maxStacks: 6, duration: 60 * 25,
  updateGlobal: () => {
    if (!casting(Cast.Echo) || frozenStacks() <= 0 || !REBIRTH_ECHOES.claim()) return;
    removeStack(ABYSSAL_REBIRTH, 1);
    if (currentTeam().slot === currentMember()) addGain({ concerto: 600 });
    else setConcerto(concerto() + 600);
  },
});
const REBIRTH_ECHOES = new EchoRecord({ lostWith: ABYSSAL_REBIRTH });

const HAZY_DREAM = new Debuff({
  name: "Cantarella: Hazy Dream",
  duration: 60 * 6.5,
  hitGlobal: () => {
    if (stacksOfEnemy(HAZY_DREAM) <= 0) return;
    if (runningAction(ESKILL_JOLT) || currentCast().field || isType(Subtype.Coordinated) || isType(Type.Utility) ||
      !currentHit().mv) return;
    if (runningAnyOf(HECATE_ACTIONS)) return;
    revokeEnemy(HAZY_DREAM);
    if (currentTeam().slot.resonator === CANTARELLA_RESONATOR) queue(ESKILL_JOLT);
  },
});

const CANTARELLA_OUTRO = new Buff({
  name: "Cantarella: Outro",
  duration: 60 * 14,
  stats: [[Stat.Amp, 20, Attribute.Havoc], [Stat.Amp, 25, Type.Skill]],
  lostOnSwap: true,
});

const CA_INHERENT_1 = new Inherent({
  name: "Inherent: \"Cure\"",
  stats: [[Stat.HealingBonus, 20]],
});
const CA_INHERENT_2 = new Inherent({
  name: "Inherent: \"Poison\"",
  grants: [{ on: onCast(Cast.Echo), buff: POISON }],
});

const CANTARELLA_TALENTS = new Talent({
  name: "Cantarella: Talents",
  stats: [[Stat.CritRate, 8], [Stat.BonusAtk, 11.9999997]],
});

const CANTARELLA_RESONATOR = new Resonator({
  id: 1607,
  body: Body.FemaleXL,
  release: 2.2,
  name: "Cantarella",
  stats: [[Stat.BaseHp, 11600], [Stat.BaseAtk, 400], [Stat.BaseDef, 1099.998]],
  matrix: matrix("Cantarella", 25),
  talent: CANTARELLA_TALENTS,
  inherent1: CA_INHERENT_1,
  inherent2: CA_INHERENT_2,
  element: Attribute.Havoc,
  weapon: WeaponType.Rectifier,
  color: "#896fd6",
  actions: [BA1, BA1.swapIn(), BA2, BA3, EHA, FBA1, FBA1.swapIn(), FBA2, FBA3, Skill, ESkill, FSkill, Liberation, Intro,
    IntroRebirth, EIntro, EIntroRebirth, Outro],
  maxEnergy: 12500,
  maxForte1: 5,
  maxForte2: 3,

});

const CA_S1 = new Sequence({
  name: "Cantarella S1: Embrace the Endless Waves",
  updateBuffs: () => {
    if (runningAction(Skill) || runningAction(ESkill) || runningAction(FSkill)) addGain({ forte1: 1 });
  },
  applyStats: () => {
    if (runningAction(Skill) || runningAction(ESkill) || runningAction(FSkill)) addStat(Stat.MulMv, 50);
  },
});

const CA_S2 = new Sequence({
  name: "Cantarella S2: Surrender to the Illusive Reverie",
  grants: [{ on: onAction(Liberation), buff: HAZY_DREAM, to: BuffTarget.Enemy, onHit: true }],
  applyStats: () => { if (runningAction(ESKILL_JOLT)) addStat(Stat.MulMv, 245); },
});

const CA_S3 = new Sequence({
  name: "Cantarella S3: Gaze into the Abyss",
  applyStats: () => { if (runningAction(Liberation)) addStat(Stat.MulMv, 370); },
  grants: [{ on: onAction(Liberation), buff: MIRAGE }],
});

const CA_S4 = new Sequence({ name: "Cantarella S4: Behold Your Own Soul" });

const CA_S5 = new Sequence({ name: "Cantarella S5: Rest in Your Reflection" });

const FALL_DEEPER = new Buff({
  name: "Cantarella S6: Fall, Fall... and Fall Deeper into the Dream",
  duration: 60 * 10,
  stats: [[Stat.DefIgnore, 30]],
});
const CA_S6 = new Sequence({
  name: "Cantarella S6: Fall, Fall... and Fall Deeper into the Dream",
  applyStats: () => { if (runningAction(FBA1) || runningAction(FBA2) || runningAction(FBA3)) addStat(Stat.MulMv, 80); },
  grants: [{ on: onAction(Liberation), buff: FALL_DEEPER }],
});

const CA_SEQUENCES = [CA_S1, CA_S2, CA_S3, CA_S4, CA_S5, CA_S6];

const FBA123 = new ActionGroup("Forte Basic - Phantom Sting 123", [FBA1, FBA2, FBA3]);
const BA123 = new ActionGroup("Basic - Illusion Collapse 123", [BA1, BA2, BA3]);

const CA_ROTATION = new Rotation([
  IntroRebirth, BA3, Skill.insta(), LORELEI.dash(), 
  FALLACY, HERON.instaDash(), NM_CROWNLESS.instaDash(), HECATE, Liberation,
  EHA, FBA1, ESkill, FBA1, FBA2, FSkill, Outro,
]);

export const CANTARELLA = new Loadout({
  id: 16071,
  resonator: CANTARELLA_RESONATOR,
  weapons: [WHISPERS_OF_SIRENS, COSMIC_RIPPLES, NEW_STD_RECTIFIER, STRINGMASTER, LETHEAN_ELEGY, RIME_DRAPED_SPROUTS,
    AUGMENT, RADIANT_DAWN],
  echoes: new Echoes({
    sets: [
    new EchoLoadout(LORELEI_MAINSLOT, MIDNIGHT_VEIL_5PC),
    new EchoLoadout(FALLACY_MAINSLOT, REJUV_5PC),
    new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC),
    new EchoLoadout(HECATE_MAINSLOT, EMPYREAN_ANTHEM_5PC),
  ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Havoc3, Mainstat.ATK1),
    substats: substats(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Skill),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Skill, Substat.Heavy),
  }),
  rotation: CA_ROTATION,
  sequences: CA_SEQUENCES,
});

// her real 43311 build: resonator + talents + both Inherent Skills, viable weapons, and three real
// echo choices sharing Impermanence Heron as mainslot — Midnight Veil, Rejuvenating Glow, Moonlit
// Clouds — all automatically iterated (see gear.ts's own EchoLoadout)
// export const CANTARELLA_MDPS = new Loadout({
//   id: 16072,
//   resonator: CANTARELLA_RESONATOR,
//   weapons: [WHISPERS_OF_SIRENS, COSMIC_RIPPLES, NEW_STD_RECTIFIER, STRINGMASTER, LETHEAN_ELEGY, RIME_DRAPED_SPROUTS,
//   AUGMENT, RADIANT_DAWN],
//   echoes: new Echoes({
//     sets: [
//     new EchoLoadout(NM_CROWNLESS_MAINSLOT, HAVOC_ECLIPSE_5PC),
//   ],
//     mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Havoc3,
//     Mainstat.ATK1),
//     substats: substats(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
//     Substat.Skill),
//     highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
//     Substat.Skill, Substat.Heavy),
//   }),
//   // same ER 3-cost her support build carries: her own bar wants more than a spread holds
//   rotation: {},
//   sequences: CA_SEQUENCES,
// });
