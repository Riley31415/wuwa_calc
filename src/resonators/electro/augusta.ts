import { Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, BuffTarget, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { casting, onAction, runningAction, currentTeam, runningAnyOf, chainAs, previousPress, currentMember, queue, queueQTE, sendOthersOff, applyCurrent, applyTeam, revokeCurrent, isHeld, stacksOf, addForte3, addStatAs, addStat, frozenStacks, getStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { Action, SUCCESSFUL_DODGE } from "../../engine/def/action.js";
import { gainShield } from "../../engine/def/status.js";
import { THUNDERFLARE_DOMINION, VERDANT_SUMMIT } from "../../weapons/broadblade.js";
import { NEW_STD_BRAUDBLADE, LUSTROUS_RAZOR } from "../../weapons/standard.js";
import { AUTUMNTRACE, AUREATE_ZENITH } from "../../weapons/battlepass.js";
import { FALSE_SOVEREIGN_MAINSLOT, COV_3PC, FALSE_SOVEREIGN } from "../../echoes/septimont.js";
import { VOID_THUNDER_2PC } from "../../echoes/jinzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";

function augustaAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Electro, scaling: Scaling.Atk, ...def });
}

const SPINSLASH_WINDOW = new Buff({ name: "Augusta: Thunderoar: Spinslash Window" });
const LEAP_WINDOW = new Buff({ name: "Augusta: Undying Sunlight: Leap Window" });
const PLUNGE_WINDOW = new Buff({ name: "Augusta: Undying Sunlight: Plunge Window" });

const BA1 = augustaAction("Basic - Hunter's Path 1", { input: Input.Basic, castPosition: Position.Grounded,
  animFrames: 26, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 12, mv: 5746, energy: 73, concerto: 145, offtune: 2312, forte1: 99, forte2: 74 }]});
const MA = augustaAction("Mid-air - Hunter's Path Plunge", { castStamina: -3000, input: Input.Basic,
  castPosition: Position.Midair,
  endPosition: Position.Grounded, animFrames: 66, animPriority: { 0: 6, 66: 2 }, castPriority: 4, node: Node.Normal,
  cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 26, mv: 5965, energy: 75, concerto: 150, offtune: 2400, forte1: 25, forte2: 77 },
    { hitFrame: 45, mv: 5965, energy: 75, concerto: 150, offtune: 2400, forte1: 25, forte2: 77 },
  ]});
const DC = augustaAction("Dodge Counter - Hunter's Path 2", { inputPriority: 10, input: Input.Basic,
  after: [SUCCESSFUL_DODGE],
  animFrames: 51, animPriority: { 0: 2 }, castPriority: 2, node: Node.Normal, cast: Cast.DodgeCounter,
    type: Type.Basic,
  bullets: [
    { hitFrame: 14, mv: 6700, energy: 85, concerto: 169, offtune: 2696, forte1: 115, forte2: 86 },
    { hitFrame: 33, mv: 6700, energy: 85, concerto: 169, offtune: 2696, forte1: 115, forte2: 86 },
  ]});
const MDC = augustaAction("Dodge Counter - Hunter's Path (Mid-Air)", { castStamina: -3000, inputPriority: 10,
  input: Input.Basic,
  after: [SUCCESSFUL_DODGE],
  castPosition: Position.Midair, endPosition: Position.Grounded, castPriority: 8, node: Node.Normal,
  cast: Cast.DodgeCounter, type: Type.Basic, bullets: [{ hitFrame: 0, mv: 11930, energy: 150, concerto: 300,
  offtune: 4800, forte1: 50, forte2: 154 }] });

const HA = augustaAction("Heavy - Hunter's Path", { castStamina: -2000, input: Input.BasicHold, animFrames: 45,
  animPriority: { 0: 4,
  45: 2 }, castPriority: 2, node: Node.Normal, cast: Cast.Heavy, type: Type.Heavy, bullets: [
    { hitFrame: 22, mv: 4639, energy: 59, concerto: 117, offtune: 1867, forte1: 114, forte2: 85 },
    { hitFrame: 31, mv: 4639, energy: 59, concerto: 117, offtune: 1867, forte1: 114, forte2: 85 },
    { hitFrame: 36, commitFrame: 31, mv: 4639, energy: 59, concerto: 117, offtune: 1867, forte1: 114, forte2: 85 },
  ]});
const BA2 = augustaAction("Basic - Hunter's Path 2", { input: Input.Basic, inputPriority: 1, after: [BA1, HA],
  animFrames: 51, animPriority: { 0: 2 }, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [
    { hitFrame: 14, mv: 6700, energy: 85, concerto: 169, offtune: 2696, forte1: 115, forte2: 86 },
    { hitFrame: 33, mv: 6700, energy: 85, concerto: 169, offtune: 2696, forte1: 115, forte2: 86 },
  ]});
const BA3 = augustaAction("Basic - Hunter's Path 3", { input: Input.Basic, inputPriority: 1, after: [BA2],
  animFrames: 62, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 14, mv: 6561, energy: 83, concerto: 165, offtune: 2640, forte1: 112, forte2: 84 },
    { hitFrame: 25, mv: 6561, energy: 83, concerto: 165, offtune: 2640, forte1: 112, forte2: 84 },
    { hitFrame: 54, mv: 6561, energy: 83, concerto: 165, offtune: 2640, forte1: 112, forte2: 84 },
  ]});
const BA4 = augustaAction("Basic - Hunter's Path 4", { input: Input.Basic, inputPriority: 1, after: [BA3],
  animFrames: 62, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 37, mv: 6463, energy: 82, concerto: 163, offtune: 2601, forte1: 111, forte2: 83 },
    { hitFrame: 42, mv: 6463, energy: 82, concerto: 163, offtune: 2601, forte1: 111, forte2: 83 },
    { hitFrame: 44, mv: 6463, energy: 82, concerto: 163, offtune: 2601, forte1: 111, forte2: 83 },
  ]});
const FHA1 = augustaAction("Heavy - Thunderoar: Backstep", { input: Input.BasicHold, inputPriority: 1, minForte1: 660,
  animFrames: 34, animPriority: { 0: 4, 34: 2 }, castPriority: 4, node: Node.Normal, cast: Cast.Heavy,
    type: Type.Heavy,
  bullets: [{ hitFrame: 16, mv: 5368, energy: 50, concerto: 100, offtune: 1600, forte2: 50 }], resetForte1: true,
  updateBuffs: () => applyCurrent(SPINSLASH_WINDOW, 1),
});
const FHA2 = augustaAction("Heavy - Thunderoar: Spinslash", { castStamina: -2000, input: Input.BasicHold,
  inputPriority: 1, after: [FHA1],
  holds: SPINSLASH_WINDOW, animFrames: 67, animPriority: { 0: 4, 67: 2 }, castPriority: 4, node: Node.Normal,
  cast: Cast.Heavy, type: Type.Heavy, bullets: [
    { hitFrame: 24, mv: 14172, energy: 149, concerto: 297, offtune: 4752, forte2: 248 },
    { hitFrame: 45, mv: 14172, energy: 149, concerto: 297, offtune: 4752, forte2: 248 },
    { hitFrame: 53, commitFrame: 45, mv: 14172, energy: 149, concerto: 297, offtune: 4752, forte2: 248 },
  ], updateBuffs: () => revokeCurrent(SPINSLASH_WINDOW) });
const FJump = augustaAction("Heavy - Thunderoar: Uppercut", { castStamina: -2000, input: Input.Jump, minForte1: 660,
  animFrames: 46,
  animPriority: { 45: 2 }, castPriority: 4, node: Node.Normal, cast: Cast.Heavy, type: Type.Heavy, bullets: [
    { hitFrame: 6, mv: 17893, energy: 188, concerto: 375, offtune: 6000, forte2: 191 },
    { hitFrame: 30, mv: 17893, energy: 188, concerto: 375, offtune: 6000, forte2: 191 },
  ], resetForte1: true});

const Skill = augustaAction("Skill - Warrior's Blade", { input: Input.Skill, endPosition: Position.Grounded,
  animFrames: 43, animPriority: { 49: 2 }, castPriority: 4, cooldown: 60 * 15, node: Node.Skill, cast: Cast.Skill,
  type: Type.Skill, bullets: [
    { hitFrame: 24, mv: 21870, energy: 300, offtune: 1497, forte1: 220 },
    { hitFrame: 31, mv: 21870, energy: 300, offtune: 1497, forte1: 220 },
    { hitFrame: 43, mv: 21870, energy: 300, offtune: 1497, forte1: 220 },
  ], castConcerto: 1000, castForte2: 500});
const FSkill1 = augustaAction("Forte Skill - Undying Sunlight: Strike", { castStamina: -1000,
  endPosition: Position.Midair,
  input: Input.Skill, inputPriority: 1, minForte2: 4000, animFrames: 48, animPriority: { 0: 6 }, castPriority: 6,
  node: Node.Forte, cast: Cast.Skill, type: Type.Skill, bullets: [
    { hitFrame: 27, mv: 13917, energy: 250, concerto: 350, offtune: 9120 },
    { hitFrame: 39, mv: 13917, energy: 250, concerto: 350, offtune: 9120 },
  ], updateBuffs: () => applyCurrent(LEAP_WINDOW, 1) });
const FSkill2 = augustaAction("Forte Skill - Undying Sunlight: Leap", { castStamina: -1000, input: Input.Skill,
  inputPriority: 2,
  after: [FSkill1], castPosition: Position.Midair, holds: LEAP_WINDOW, animFrames: 66, animPriority: { 66: 4 },
  castPriority: 6, node: Node.Forte, cast: Cast.Skill, type: Type.Skill, bullets: [
    { hitFrame: 6, mv: 22267, energy: 400, concerto: 560, offtune: 8960 },
    { hitFrame: 17, mv: 2784, energy: 50, concerto: 70, offtune: 1120 },
    { hitFrame: 58, mv: 2784, energy: 50, concerto: 70, offtune: 1120 },
  ],
  updateBuffs: () => {
    revokeCurrent(LEAP_WINDOW);
    applyCurrent(PLUNGE_WINDOW, 1);
  },
});
const FSkill3 = augustaAction("Forte Skill - Undying Sunlight: Plunge", {
  input: Input.Skill, inputPriority: 2, after: [FSkill2], castPosition: Position.Midair, holds: PLUNGE_WINDOW,
    endPosition: Position.Grounded,
  animFrames: 80, castPriority: 6,
  node: Node.Forte, cast: Cast.Skill, type: Type.Heavy, bullets: [{ hitFrame: 38, mv: 8659, energy: 110,
    offtune: 2400 }, { hitFrame: 69, mv: 77924, energy: 990, offtune: 21600, forte3: 1 }], castConcerto: 700,
    resetForte2: true,
  updateBuffs: () => revokeCurrent(PLUNGE_WINDOW),
});

const Lib1 = augustaAction("Liberation - Sword of Eternal Oath", { input: Input.Liberation, animFrames: 106,
  castPriority: 8, cooldown: 60 * 25, node: Node.Liberation, cast: Cast.Liberation, type: Type.Heavy, bullets: [
    { hitFrame: 4, mv: 3299, energy: 15, offtune: 881 },
    { hitFrame: 10, commitFrame: 4, mv: 3299, energy: 15, offtune: 881 },
    { hitFrame: 22, mv: 13194, energy: 57, offtune: 3521 },
    { hitFrame: 28, commitFrame: 22, mv: 13194, energy: 57, offtune: 3521 },
    { hitFrame: 34, commitFrame: 22, mv: 13194, energy: 57, offtune: 3521 },
    { hitFrame: 62, mv: 3299, energy: 15, offtune: 881 },
    { hitFrame: 68, commitFrame: 62, mv: 3299, energy: 15, offtune: 881 },
    { hitFrame: 85, mv: 57170, energy: 243, offtune: 15255 },
  ], castConcerto: 2000, castForte2: 2000, castEnergy: -12500 });
const Lib2 = augustaAction("Liberation - Sublime is the Sun", { input: Input.LiberationHold, minForte3: 2,
  animFrames: 503, castPriority: 10, timestop: [0, 503], motionStop: [0, 503], cooldown: 60 * 25, castForte3: -2,
  node: Node.Liberation, cast: Cast.Liberation, type: Type.Heavy, bullets: [
    { hitFrame: 100, mv: 11929, concerto: 200, offtune: 7200 },
    { hitFrame: 116, mv: 11929, concerto: 200, offtune: 7200 },
    { hitFrame: 141, mv: 11929, concerto: 200, offtune: 7200 },
    { hitFrame: 161, mv: 11929, concerto: 200, offtune: 7200 },
    { hitFrame: 178, mv: 11929, concerto: 200, offtune: 7200 },
    { hitFrame: 204, mv: 11929, concerto: 200, offtune: 7200 },
    { hitFrame: 225, mv: 11929, concerto: 200, offtune: 7200 },
    { hitFrame: 241, mv: 11929, concerto: 200, offtune: 7200 },
    { hitFrame: 268, mv: 11929, concerto: 200, offtune: 7200 },
    { hitFrame: 389, mv: 23858, concerto: 200, offtune: 10080, updateDebuffs: () => sendOthersOff() },
    { hitFrame: 425, mv: 89465, concerto: 750, offtune: 37800 },
    { hitFrame: 435, mv: 597, concerto: 5, offtune: 252 },
    { hitFrame: 440, commitFrame: 435, mv: 597, concerto: 5, offtune: 252 },
    { hitFrame: 444, commitFrame: 435, mv: 597, concerto: 5, offtune: 252 },
    { hitFrame: 449, commitFrame: 435, mv: 597, concerto: 5, offtune: 252 },
    { hitFrame: 454, commitFrame: 435, mv: 597, concerto: 5, offtune: 252 },
    { hitFrame: 458, commitFrame: 435, mv: 597, concerto: 5, offtune: 252 },
    { hitFrame: 463, commitFrame: 435, mv: 597, concerto: 5, offtune: 252 },
    { hitFrame: 468, commitFrame: 435, mv: 597, concerto: 5, offtune: 252 },
    { hitFrame: 472, commitFrame: 435, mv: 597, concerto: 5, offtune: 252 },
    { hitFrame: 477, commitFrame: 435, mv: 597, concerto: 5, offtune: 252 },
  ],
  updateBuffs: () => applyTeam(RULERS_REALM, 1),
});

const ThunderRage = augustaAction("Heavy - Thunder Rage (S6)", { node: Node.Forte, type: Type.Heavy,
  bullets: [{ hitFrame: 0, mv: 20000 }] });

const Intro = augustaAction("Intro - Stride of Goldenflare", { input: Input.Intro, endPosition: Position.Grounded,
  qteFrames: 59, animFrames: 73, blocks: { swap: 68 }, animPriority: { 73: 2 }, castPriority: 11, motionStop: [6, 15],
  node: Node.Intro, cast: Cast.Intro, type: Type.Intro, bullets: [{ hitFrame: 46, mv: 9941, energy: 500,
  offtune: 4800 }, { hitFrame: 63, mv: 9941, energy: 500, offtune: 4800 }], castForte1: 660,
  castForte2: 1000});
const Outro = augustaAction("Outro - Battlesong of the Unyielding", {
  animFrames: 0,
  cast: Cast.Outro, input: Input.SwapOut, minConcerto: 10000, castConcerto: -10000,
  updateBuffs: () => queueQTE(BATTLESONG),
});

const CROWN_OF_WILLS = new Buff({
  name: "Augusta: Crown of Wills", maxStacks: 4,
  stats: [[Stat.DmgBonus, 15, Attribute.Electro]], perStack: true,
  applyStats: () => {
    const n = frozenStacks();
    if (isHeld(AG_S1)) addStatAs(AG_S1, Stat.CritDmg, 15 * n);
    if (isHeld(AG_S2)) addStatAs(AG_S2, Stat.CritRate, 20 * n);
  },
  afterAction: () => { if (runningAction(Lib2)) revokeCurrent(CROWN_OF_WILLS); },
});
function gainCrown(n: number): void {
  const room = (isHeld(AG_S6) ? 4 : isHeld(AG_S1) ? 2 : 1) - stacksOf(CROWN_OF_WILLS);
  if (room > 0) applyCurrent(CROWN_OF_WILLS, Math.min(n, room));
}

const RULERS_REALM = new Buff({
  name: "Augusta: Ruler's Realm",
  duration: 60 * 30,
  updateBuffs: () => { if (casting(Cast.Intro)) gainShield(); },
});

const BATTLESONG = new Buff({
  name: "Augusta: Outro",
  duration: 60 * 14,
  lostOnSwap: true,
  stats: [[Stat.Amp, 15]],
});

const SHIELDS = new Set<Action>([BA1, BA2, BA3, BA4, MA, DC, MDC, HA, FHA1, FHA2, FJump, Skill, FSkill1, FSkill2,
  FSkill3, Lib1, Lib2, Intro]);
const AG_INHERENT_1 = new Inherent({
  name: "Inherent: Glory's Favor",
  updateDebuffs: () => {
    if (runningAnyOf(SHIELDS)) gainShield();
  },
});

const AG_INHERENT_2 = new Inherent({
  name: "Inherent: Blazing Valor",
  combatStart: () => {
    addForte3(1);
    gainCrown(4);
  },
});

const AUGUSTA_TALENTS = new Talent({
  name: "Augusta: Talents",
  stats: [[Stat.CritRate, 8], [Stat.BonusAtk, 11.9999997]],
});

const AUGUSTA_RESONATOR = new Resonator({
  id: 1306,
  body: Body.FemaleXL,
  release: 2.6,
  name: "Augusta",
  stats: [[Stat.BaseHp, 10300], [Stat.BaseAtk, 462.5], [Stat.BaseDef, 1112.2202]],
  talent: AUGUSTA_TALENTS,
  inherent1: AG_INHERENT_1,
  inherent2: AG_INHERENT_2,
  element: Attribute.Electro,
  weapon: WeaponType.Broadblade,
  color: "#e8734f",
  actions: [BA1, BA1.swapIn(), BA2, BA3, BA4, MA, MA.swapIn(), DC, MDC, HA, FHA1, FHA2, FJump, Skill, FSkill1, FSkill2,
    FSkill3, Lib1, Lib2, Intro, Outro],
  maxEnergy: 12500,
  maxForte1: 660,
  maxForte2: 4000,
  maxForte3: 2,

  updateGlobal: () => {
    if (casting(Cast.Outro) && currentTeam().slot.isHeld(BATTLESONG)) {
      addForte3(1);
      gainCrown(1);
    }
  },

  updateBuffs: () => {
    const prev = previousPress();
    const me = currentMember();
    if (casting(Cast.Dash) && prev && (FHA2.follows(me, prev) || FSkill2.follows(me, prev) ||
      FSkill3.follows(me, prev))) chainAs(prev);
  },

});

const AG_S1 = new Sequence({
  name: "Augusta S1: Stained in Scorched Earth",
  updateBuffs: () => { if (runningAction(Intro)) gainCrown(1); },
});

const AG_S2 = new Sequence({
  name: "Augusta S2: Cleansed in Crimson War",
  lateConvertStats: () => addStat(Stat.CritDmg, Math.min(100, Math.max(0, (getStat(Stat.CritRate) - 100) * 2))),
});

const AG_S3_HITS = new Set<Action>([FHA1, FHA2, FJump, FSkill3, Lib2]);
const AG_S3 = new Sequence({
  name: "Augusta S3: Forged in Rot and Ruin",
  applyStats: () => { if (runningAnyOf(AG_S3_HITS)) addStat(Stat.MulMv, 25); },
});

const STRIDE_OF_GOLDENFLARE = new Buff({ name: "Augusta S4: Ascent in Sun and Glory", duration: 60 * 30,
  stats: [[Stat.BonusAtk, 20]] });
const AG_S4 = new Sequence({
  name: "Augusta S4: Ascent in Sun and Glory",
  grants: [{ on: onAction(Intro), buff: STRIDE_OF_GOLDENFLARE, to: BuffTarget.Team }],
});

const AG_S5 = new Sequence({ name: "Augusta S5: Unshaken in Wrathful Tides" });

const AG_S6 = new Sequence({
  name: "Augusta S6: Engraved in Radiant Light",
  updateBuffs: () => {
    if (!runningAction(FHA2) && !runningAction(FJump)) return;
    gainCrown(2);
    queue(ThunderRage);
  },
  lateConvertStats: () => addStat(Stat.CritDmg, Math.min(50, Math.max(0, (getStat(Stat.CritRate) - 150) * 2))),
});

const AG_SEQUENCES = [AG_S1, AG_S2, AG_S3, AG_S4, AG_S5, AG_S6];

const AG_ROTATION = new Rotation([
  Intro, FHA1, FHA2, Skill, FHA1, FHA2, HA, Lib1, HA,
  FSkill1, FSkill2, FSkill3, Lib2, FJump, FALSE_SOVEREIGN.insta(), Outro,
]);

export const AUGUSTA = new Loadout({
  id: 13061,
  resonator: AUGUSTA_RESONATOR,
  weapons: [THUNDERFLARE_DOMINION, NEW_STD_BRAUDBLADE, LUSTROUS_RAZOR, VERDANT_SUMMIT, AUTUMNTRACE, AUREATE_ZENITH],
  echoes: new Echoes({
    sets: [new EchoLoadout(FALSE_SOVEREIGN_MAINSLOT, COV_3PC, VOID_THUNDER_2PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Electro3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.Heavy, Substat.AtkPct, Substat.FlatAtk,
      Substat.Skill),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.Heavy, Substat.AtkPct, Substat.FlatAtk,
      Substat.Skill, Substat.Basic),
  }),
  rotation: AG_ROTATION,
  sequences: AG_SEQUENCES,
});
