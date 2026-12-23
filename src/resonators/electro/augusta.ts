import { Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, BuffTarget, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { currentCast, casting, onAction, runningAction, currentTeam, runningAnyOf, chainAs, previousPress, currentMember, queue, queueQTE, sendOthersOff, applyCurrent, applyTeam, revokeCurrent, isHeld, stacksOf, addForte3, addStatAs, addStat, frozenStacks, getStat, dodging } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { Action } from "../../engine/def/action.js";
import { gainShield } from "../../engine/def/status.js";
import { THUNDERFLARE_DOMINION, VERDANT_SUMMIT } from "../../weapons/broadblade.js";
import { NEW_STD_BRAUDBLADE, LUSTROUS_RAZOR } from "../../weapons/standard.js";
import { AUTUMNTRACE, AUREATE_ZENITH } from "../../weapons/battlepass.js";
import { FALSE_SOVEREIGN_MAINSLOT, COV_3PC, FALSE_SOVEREIGN } from "../../echoes/septimont.js";
import { VOID_THUNDER_2PC } from "../../echoes/jinzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { timed } from "../timed.js";
import FRAMES from "../../../import/1306.json" with { type: "json" };

function augustaAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Electro, scaling: Scaling.Atk, ...def });
}

const SPINSLASH_WINDOW = new Buff({ name: "Augusta: Thunderoar: Spinslash Window" });
const LEAP_WINDOW = new Buff({ name: "Augusta: Undying Sunlight: Leap Window" });
const PLUNGE_WINDOW = new Buff({ name: "Augusta: Undying Sunlight: Plunge Window" });

const BA1 = augustaAction("Hunter's Path 1", timed(FRAMES["1306001 AM_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded }));
const MA = augustaAction("Hunter's Path Plunge", timed([FRAMES["1306200 AM_AirAttack01_Start"],
  FRAMES["1306200 AM_AirAttack01_End midair"]], { cast: Cast.Basic, castPosition: Position.Midair,
  endPosition: Position.Grounded }));
const DC = augustaAction("Hunter's Path 2", timed(FRAMES["1306002 AM_Attack02"], { cast: Cast.DodgeCounter }));
const MDC = augustaAction("Hunter's Path (Mid-Air)", { cast: Cast.DodgeCounter, castStamina: -3000,
  castPosition: Position.Midair, endPosition: Position.Grounded, castPriority: 8,
  bullets: [{ hitFrame: 0, mv: 11930, energy: 150, concerto: 300,
  offtune: 4800, forte1: 50, forte2: 154 }] });

const HA = augustaAction("Hunter's Path", timed(FRAMES["1306100 AM_Attack_HeavyHack"], { cast: Cast.Heavy }));
const BA2 = augustaAction("Hunter's Path 2", timed(FRAMES["1306002 AM_Attack02"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA1, HA] }));
const BA3 = augustaAction("Hunter's Path 3", timed(FRAMES["1306003 AM_Attack03"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA2] }));
const BA4 = augustaAction("Hunter's Path 4", timed(FRAMES["1306004 AM_Attack04"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA3] }));
const FHA1 = augustaAction("Thunderoar: Backstep", timed(FRAMES["1306210 AM_Attack_Pull"],
  { cast: Cast.Heavy, inputPriority: 1, minForte1: 660, updateBuffs: () => applyCurrent(SPINSLASH_WINDOW, 1) }));
const FHA2 = augustaAction("Thunderoar: Spinslash", timed(FRAMES["1306211 AM_Attack_SpeedDrive"],
  { cast: Cast.Heavy, inputPriority: 1, after: [FHA1], holds: SPINSLASH_WINDOW,
  updateBuffs: () => revokeCurrent(SPINSLASH_WINDOW) }));
const FJump = augustaAction("Thunderoar: Uppercut", timed(FRAMES["1306311 AM_RiseKick_Zero"],
  { cast: Cast.Heavy, input: Input.Jump, minForte1: 660 }));
const UppercutAfterHeavy = FJump.onInput(Input.Basic, timed(FRAMES["1306311 AM_RiseKick_Zero"],
  { inputPriority: 2, after: [HA], minForte1: 660 }));

const Skill = augustaAction("Warrior's Blade", timed(FRAMES["1306300 AM_Skill_JumpHack"],
  { cast: Cast.Skill, endPosition: Position.Grounded, castForte2: 500 }));
const UppercutAfterSkill = FJump.onInput(Input.Skill, timed(FRAMES["1306311 AM_RiseKick_Zero"],
  { inputPriority: 1, after: [Skill], minForte1: 660, maxForte2: 3999 }));
const FSkill1 = augustaAction("Undying Sunlight: Strike", timed(FRAMES["1306400 AM_Skill_Strike"],
  { cast: Cast.Skill, endPosition: Position.Midair, inputPriority: 1, minForte2: 4000, node: Node.Forte,
  updateBuffs: () => applyCurrent(LEAP_WINDOW, 1) }));
const FSkill2 = augustaAction("Undying Sunlight: Leap", timed(FRAMES["1306411 AM_Skill_Strike_Rise"],
    { cast: Cast.Skill, inputPriority: 2, after: [FSkill1], castPosition: Position.Midair, holds: LEAP_WINDOW,
    node: Node.Forte, updateBuffs: () => {
    revokeCurrent(LEAP_WINDOW);
    applyCurrent(PLUNGE_WINDOW, 1);
  } }));
const FSkill3 = augustaAction("Undying Sunlight: Plunge", timed([FRAMES["1306420 AM_AirAttack01_Sp_Start"],
  FRAMES["1306420 AM_AirAttack01_Sp_End midair"]], { cast: Cast.Skill, inputPriority: 2, after: [FSkill2],
  castPosition: Position.Midair, holds: PLUNGE_WINDOW, endPosition: Position.Grounded, node: Node.Forte,
  type: Type.Heavy, updateBuffs: () => revokeCurrent(PLUNGE_WINDOW), bullets: [{ hit: 2, forte3: 1 }] }));

const Lib1 = augustaAction("Sword of Eternal Oath", { cast: Cast.Liberation, chainFrame: 106, endSkill: 124,
  castPriority: 8,
  cooldown: 60 * 25, type: Type.Heavy, bullets: [
    { hitFrame: 4, mv: 3299, energy: 15, offtune: 881 },
    { hitFrame: 10, commitFrame: 4, mv: 3299, energy: 15, offtune: 881 },
    { hitFrame: 22, mv: 13194, energy: 57, offtune: 3521 },
    { hitFrame: 28, commitFrame: 22, mv: 13194, energy: 57, offtune: 3521 },
    { hitFrame: 34, commitFrame: 22, mv: 13194, energy: 57, offtune: 3521 },
    { hitFrame: 62, mv: 3299, energy: 15, offtune: 881 },
    { hitFrame: 68, commitFrame: 62, mv: 3299, energy: 15, offtune: 881 },
    { hitFrame: 85, mv: 57170, energy: 243, offtune: 15255 },
  ], castConcerto: 2000, castForte2: 2000, castEnergy: -12500 });
const Lib2 = augustaAction("Sublime is the Sun", { cast: Cast.Liberation, input: Input.LiberationHold, minForte3: 2,
  endSkill: 503, timestop: [0, 503], motionStop: [0, 503], cooldown: 60 * 25, castForte3: -2, type: Type.Heavy,
  bullets: [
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
  ], updateBuffs: () => applyTeam(RULERS_REALM, 1)
});

const ThunderRage = augustaAction("Heavy - Thunder Rage (S6)", { node: Node.Forte, type: Type.Heavy,
  bullets: [{ hitFrame: 0, mv: 20000 }] });

const Intro = augustaAction("Stride of Goldenflare", timed(FRAMES["1306800 AM_SkillQTE"],
  { cast: Cast.Intro, castForte1: 660 }));
const Outro = augustaAction("Battlesong of the Unyielding", { cast: Cast.Outro, endSkill: 0,
  updateBuffs: () => queueQTE(BATTLESONG)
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
  updateBuffs: () => { if (currentCast().input === Input.Intro) gainShield(); },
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
  actions: [BA1, BA1.swapIn(), BA2, BA3, BA4, MA, MA.swapIn(), DC, MDC, HA, FHA1, FHA2, FJump, UppercutAfterHeavy,
    UppercutAfterSkill, Skill, FSkill1, FSkill2,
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
    if (dodging() && prev && (FHA2.follows(me, prev) || FSkill2.follows(me, prev) ||
      FSkill3.follows(me, prev))) chainAs(prev);
  },

});

const AG_S1 = new Sequence({
  name: "Augusta S1: Stained in Scorched Earth",
  updateBuffs: () => { if (runningAction(Intro)) gainCrown(1); },
});

const AG_S2 = new Sequence({
  name: "Augusta S2: Cleansed in Crimson War",
  readsStats: [Stat.CritRate],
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
  readsStats: [Stat.CritRate],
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
