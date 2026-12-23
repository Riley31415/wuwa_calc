import { Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, BuffTarget, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Debuff, Talent, Inherent, Sequence, matrix } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { currentCast, isType, casting, currentHit, onAction, runningAction, currentTeam, previousPress, chainAs, queueOn, queueQTE, isHeld, applyCurrent, applyTeam, applyEnemy, revokeCurrent, revokeTeam, revokeEnemy, stacksOfTeam, addGain, addStatAs, addStat, frozenStacks } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { DODGE, ActionGroup, Action } from "../../engine/def/action.js";
import { SWAPIN } from "../../engine/def/markers.js";
import { WILDFIRE_MARK } from "../../weapons/broadblade.js";
import { NEW_STD_BRAUDBLADE, LUSTROUS_RAZOR } from "../../weapons/standard.js";
import { AUTUMNTRACE } from "../../weapons/battlepass.js";
import { LIONESS_OF_GLORY_MAINSLOT, CLAWPRINT_5PC, LIONESS_OF_GLORY } from "../../echoes/septimont.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { HERON_MAINSLOT, MOONLIT_CLOUDS_5PC, HERON, STONEWALL_BRACER_MAINSLOT, STONEWALL_BRACER_1 } from "../../echoes/jinzhou.js";
import { JINGRAN_RESONATOR } from "./jingran.js";
import { timed } from "../timed.js";
import FRAMES from "../../../import/1207.json" with { type: "json" };

function lupaAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Fusion, scaling: Scaling.Atk, ...def });
}

const FERAL_FANG_READY = new Buff({ name: "Lupa: Feral Fang Ready", lostOnSwap: true });

const FOEBREAKER_READY = new Buff({ name: "Lupa: Foebreaker Ready" });

const WILD_HUNT = new Buff({ name: "Lupa: Wild Hunt" });

const BURNING_MATCHPOINT: Buff = new Buff({
  name: "Lupa: Burning Matchpoint", duration: 60 * 12,
  updateDebuffs: () => { if (isType(Type.Basic)) addGain({ forte1: 5 * currentHit().forte1 }); },
  updateBuffs: () => { if (runningAction(FSkill) || runningAction(UFSkill)) revokeCurrent(BURNING_MATCHPOINT); },
});
const DC = lupaAction("Flaming Star", timed(FRAMES["1207301 AM_LimitAttack"], { cast: Cast.DodgeCounter }));

const MA1 = lupaAction("Flaming Star 1", timed(FRAMES["1207401 AM_AirAttack01"],
  { cast: Cast.Basic, castPosition: Position.Midair }));
const MA2 = lupaAction("Flaming Star 2", timed(FRAMES["1207402 AM_AirAttack02"], { cast: Cast.Basic, inputPriority: 1,
  after: [MA1], castPosition: Position.Midair }));

const HA = lupaAction("Flaming Star", timed(FRAMES["1207501 AM_Attack05"], { cast: Cast.Heavy }));
const EHA3 = lupaAction("Wolf's Gnawing", timed(FRAMES["1207511 AM_Attack06"], { cast: Cast.Heavy, inputPriority: 1,
  minForte1: 5000, castForte1: -5000, castForte2: 1 }));
const EHA4 = lupaAction("Wolf's Claw", timed(FRAMES["1207512 AM_Attack07"], { cast: Cast.Heavy, inputPriority: 2,
  castPosition: Position.Grounded, minForte1: 5000, minForte2: 1, castForte1: -5000, castForte2: 1 }));

const Skill1 = lupaAction("Shewolf's Hunt", timed(FRAMES["1207601 AM_Skill01"], { cast: Cast.Skill, cooldown: 60 * 12,
  updateBuffs: () => applyCurrent(FERAL_FANG_READY, 1), updateDebuffs: () => applyEnemy(LUPA_MARK, 1),
  bullets: [{ at: "forte1" }] }));
const Skill2 = lupaAction("Feral Fang", timed(FRAMES["1207602 AM_Skill02"], { cast: Cast.Skill, inputPriority: 1,
  holds: FERAL_FANG_READY, updateBuffs: () => revokeCurrent(FERAL_FANG_READY), bullets: [{ at: "forte1" }] }));

const Liberation = lupaAction("Fire-Kissed Glory", timed(FRAMES["1207901 AM_Burst01"], { cast: Cast.Liberation,
    endPosition: Position.Grounded, cooldown: 60 * 20, castForte1: 15000, resetForte1: true, resetForte2: true,
    updateBuffs: () => {
    revokeTeam(PACK_HUNT);
    applyTeam(PACK_HUNT, 1);
    applyCurrent(FOEBREAKER_READY, 1);
  } }));

const BA1 = lupaAction("Flaming Star 1", timed(FRAMES["1207101 AM_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded }));

const USkill = lupaAction("Foebreaker", timed(FRAMES["1207610 AM_Skill01_Sp"], { cast: Cast.Skill, input: [Input.Skill,
    Input.Basic], endPosition: Position.Midair, inputPriority: 10, after: [Liberation], holds: FOEBREAKER_READY,
    node: Node.Liberation, updateBuffs: () => {
    revokeCurrent(FOEBREAKER_READY);
    applyCurrent(BURNING_MATCHPOINT, 1);
  } }));

const BACKUP = { updateBuffs: () => applyTeam(LUPA_BACKUP_READY, 1) };
const FSkill = lupaAction("Dance With the Wolf", timed(FRAMES["1207513 AM_Skill02_Spts"],
  { inputPriority: 1, minForte2: 2, node: Node.Forte, cast: Cast.Skill, type: Type.Liberation, castForte2: -2,
  ...BACKUP, resetForte1: false }));
const UFSkill = lupaAction("Dance With the Wolf: Climax", timed(FRAMES["1207612 AM_Skill02_Sp_Ultra"],
  { inputPriority: 11, minForte2: 2, holds: BURNING_MATCHPOINT, node: Node.Forte, cast: Cast.Skill,
  type: Type.Liberation, castForte2: -2, ...BACKUP, resetForte1: false }));
const fskillFUA = lupaAction("Forte Skill - Set the Arena Ablaze", { input: Input.Auto, totalFrames: 96,
  node: Node.Forte, type: Type.Skill, bullets: [{ hitFrame: 57, mv: 4235, offtune: 1920 }, { hitFrame: 70, mv: 16940,
  offtune: 7680 }]});

const Intro = lupaAction("Try Focusing, Eh?", timed(FRAMES["1207800 AM_SkillQTE"], { cast: Cast.Intro, lacks: WILD_HUNT,
  endPosition: Position.Midair }));
const MA3 = lupaAction("Flaming Star 3", timed([FRAMES["1207403 AM_AirAttack03_Start"],
  FRAMES["1207403 AM_AirAttack03_End midair"]], { cast: Cast.Basic, inputPriority: 1, after: [MA2, Intro],
  castPosition: Position.Midair }));

const MA = lupaAction("Flaming Star: Plunge", timed([FRAMES["1207201 AM_DownAttack_Start"],
  FRAMES["1207201 AM_DownAttack_End midair"]], { cast: Cast.Basic, castPosition: Position.Midair, after: [MA3],
  endPosition: Position.Grounded, bullets: [{ hit: 1, forte1: 125 }, { hit: 2, forte1: 250 },
  { hit: 3, forte1: 125 }] }));
const EBA = lupaAction("Flaming Star: Starfall", timed(FRAMES["1207802 AM_DownAttack_End_Extra"],
  { cast: Cast.Basic, inputPriority: 1, after: [MA], castPosition: Position.Grounded }));
const BA2 = lupaAction("Flaming Star 2", timed(FRAMES["1207102 AM_Attack02"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA1, DC, EBA, Skill1,
  Skill2], castPosition: Position.Grounded }));
const BA3 = lupaAction("Flaming Star 3", timed(FRAMES["1207103 AM_Attack03"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA2], castPosition: Position.Grounded, endPosition: Position.Midair }));
const BA4 = lupaAction("Flaming Star 4", timed(FRAMES["1207104 AM_Attack04"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA3], castPosition: Position.Grounded }));
const EMA3 = lupaAction("Firestrike", timed([FRAMES["1207404 AM_AirAttack03SP_Start"],
  FRAMES["1207404 AM_AirAttack03SP_End midair"]], { cast: Cast.Basic, inputPriority: 2, after: [MA2, Intro],
  castPosition: Position.Midair, minForte1: 5000, endPosition: Position.Grounded, type: Type.Heavy, castForte1: -5000,
  castForte2: 1 }));
const EIntro = lupaAction("Nowhere to Run!", timed(FRAMES["1207801 AM_SkillQte_Sp"],
    { cast: Cast.Intro, type: Type.Liberation, holds: WILD_HUNT, updateGlobal: () => {
    revokeTeam(WILD_HUNT);
    if (isHeld(LP_S6)) return;
    revokeTeam(PACK_HUNT);
    revokeTeam(GLORY);
  } }));
const Outro = lupaAction("Stand by Me, Warrior", { cast: Cast.Outro, totalFrames: 0,
  updateBuffs: () => queueQTE(LUPA_OUTRO)
});

const PACK_HUNT = new Buff({
  name: "Lupa: Pack Hunt", maxStacks: 3, duration: 60 * 35,
  stats: [[Stat.BonusAtk, 6]], perStack: true,
  grants: [{ on: () => currentCast().input === Input.Intro, to: BuffTarget.Team }],
  applyStats: () => {
    addStat(Stat.DmgBonus, 10, Attribute.Fusion);
    const fusionCount = currentTeam().slots.filter((s) => s.resonator?.element === Attribute.Fusion).length;
    if (fusionCount >= 3) addStat(Stat.DmgBonus, 10, Attribute.Fusion);
    else if (lupaHolds(LP_S3)) addStatAs(LP_S3, Stat.DmgBonus, 10, Attribute.Fusion);
  },
});

const lupaHolds = (node: Sequence): boolean =>
  currentTeam().slots.find((m) => m.resonator === LUPA_RESONATOR)?.isHeld(node) ?? false;

const GLORY = new Buff({
  name: "Lupa: Glory", maxStacks: 3, duration: 60 * 35,
  display: () => `Lupa: Glory (${frozenStacks()} Fusion)`,
  applyStats: () => {
    if (lupaHolds(LP_S3)) { addStatAs(LP_S3, Stat.ResIgnore, 15, Attribute.Fusion); return; }
    addStat(Stat.ResIgnore, 3 * frozenStacks(), Attribute.Fusion);
    if (frozenStacks() >= 3) addStat(Stat.ResIgnore, 6, Attribute.Fusion);
  },
});

const LUPA_OUTRO = new Buff({
  name: "Lupa: Outro",
  duration: 60 * 14,
  stats: [[Stat.Amp, 20, Attribute.Fusion], [Stat.Amp, 25, Type.Basic]],
  lostOnSwap: true,
});

const WILDFIRE_BANNER = new Buff({
  name: "Lupa: Wildfire Banner",
  duration: 60 * 8,
  stats: [[Stat.BonusAtk, 12]],
  afterAction: () => { if (runningAction(fskillFUA)) revokeCurrent(WILDFIRE_BANNER); },
});

const LP_INHERENT_1 = new Inherent({ name: "Inherent: Remember My Name" });
const LP_INHERENT_2 = new Inherent({
  name: "Inherent: Applause of Victory",
  updateBuffs: () => {
    if (runningAction(Liberation)) {
      revokeTeam(GLORY);
      applyTeam(GLORY, currentTeam().slots.filter((s) => s.resonator?.element === Attribute.Fusion).length);
    }
  },
});

const LUPA_MARK = new Debuff({
  name: "Lupa: Mark",
  duration: 60 * 8,
  applyStats: () => { if (runningAction(Skill2)) addStat(Stat.MulMv, 50); },
  afterAction: () => { if (runningAction(Skill2) || runningAction(Liberation)) revokeEnemy(LUPA_MARK); },
});

const LUPA_BACKUP_READY = new Buff({
    name: "Lupa: Set the Arena Ablaze",
    duration: 60 * 8,
    updateBuffs: () => {
        if (casting(Cast.Liberation) && currentTeam().slot.resonator !== LUPA_RESONATOR) {
            queueOn(LUPA_RESONATOR, fskillFUA);
            revokeTeam(LUPA_BACKUP_READY);
        }
    }
});

const NAMELESS_ONE = new Buff({
  name: "Lupa S1: Behold the Nameless One",
  duration: 60 * 10,
  stats: [[Stat.CritRate, 20]],
});
const LP_S1 = new Sequence({
  name: "Lupa S1: Behold the Nameless One",
  grants: [{ on: onAction(Liberation), buff: NAMELESS_ONE }],
  updateDebuffs: () => { if (runningAction(Liberation)) addGain({ concerto: 1000 }); },
});

const HER_HUNTING_FIELD = new Buff({
  name: "Lupa S2: Every Ground, Her Hunting Field", maxStacks: 2, duration: 60 * 30,
  stats: [[Stat.DmgBonus, 20, Attribute.Fusion]], perStack: true,
});
const LP_S2 = new Sequence({
  name: "Lupa S2: Every Ground, Her Hunting Field",
  updateBuffs: () => {
    if (runningAction(Liberation) || runningAction(EHA3) || runningAction(EHA4) || runningAction(EMA3))
      applyTeam(HER_HUNTING_FIELD, 1);
  },
});

const LP_S3 = new Sequence({
  name: "Lupa S3: Wolflame Howls in Her Wake",
  applyStats: () => { if (runningAction(EIntro)) addStat(Stat.MulMv, 100); },
});

const LP_S4 = new Sequence({
  name: "Lupa S4: High and Aflame Is Her Banner",
  applyStats: () => { if (runningAction(UFSkill)) addStat(Stat.MulMv, 125); },
});

const THUNDEROUS_TRIUMPH = new Buff({
  name: "Lupa S5: Embrace the Thunderous Triumph",
  duration: 60 * 10,
  stats: [[Stat.DmgBonus, 15, Type.Liberation]],
});
const LP_S5 = new Sequence({
  name: "Lupa S5: Embrace the Thunderous Triumph",
  updateBuffs: () => { if (runningAction(Intro) || runningAction(EIntro)) applyCurrent(THUNDEROUS_TRIUMPH, 1); },
});

const LP_S6 = new Sequence({
  name: "Lupa S6: To the Brightest Flaming Star",
  applyStats: () => {
    if (runningAction(UFSkill) || runningAction(Liberation) || runningAction(EIntro)) addStat(Stat.DefPen, 30);
  },
  updateDebuffs: () => { if (runningAction(Skill2)) addGain({ forte1: 10000 }); },
});

const LP_SEQUENCES = [LP_S1, LP_S2, LP_S3, LP_S4, LP_S5, LP_S6];

const LUPA_TALENTS = new Talent({
  name: "Lupa: Talents",
  stats: [[Stat.CritRate, 8], [Stat.BonusAtk, 11.9999997]],
});

// const LUPA_MATRIX_TEAM = new Buff({
//   name: "Lupa: Matrix Buff", duration: 60 * 30,
//   stats: [[Stat.DmgBonus, 20, Attribute.Fusion]],
// });
// const LUPA_MATRIX = matrix("Lupa", 20, {
//   updateBuffs: () => { if (casting(Cast.Liberation)) applyTeam(LUPA_MATRIX_TEAM); },
// });

const LUPA_RESONATOR = new Resonator({
  id: 1207,
  body: Body.FemaleM,
  release: 2.45,
  name: "Lupa",
  // matrix: LUPA_MATRIX,
  stats: [[Stat.BaseHp, 11912.5], [Stat.BaseAtk, 387.5], [Stat.BaseDef, 1185.5534]],
  talent: LUPA_TALENTS,
  inherent1: LP_INHERENT_1,
  inherent2: LP_INHERENT_2,
  element: Attribute.Fusion,
  weapon: WeaponType.Broadblade,
  color: "#e8483a",
  actions: [BA1, BA2, BA2.swapIn(), BA3, BA4, EBA, MA, DC, MA1, MA1.swapIn(), MA2, MA3, HA, EMA3, EHA3, EHA4, Skill1,
    Skill2, USkill, Liberation, FSkill, UFSkill, Intro, EIntro, Outro],
  maxEnergy: 12500,
  forteScale: [0.01, 1, 1],
  maxForte1: 10000,
  maxForte2: 2,

  updateGlobal: () => {
    if (currentCast().input === Input.Intro && stacksOfTeam(PACK_HUNT) === 2) applyTeam(WILD_HUNT, 1);
  },

  updateBuffs: () => {
    if (runningAction(Skill2) || runningAction(EHA3) || runningAction(EHA4) || runningAction(EMA3) ||
        runningAction(Liberation) || runningAction(FSkill) || runningAction(UFSkill)) {
      applyCurrent(WILDFIRE_BANNER, 1);
    }
    if (runningAction(MA2) || runningAction(MA3) || runningAction(EMA3)) return;
    for (let p = previousPress(); p; p = p.formOf) {
      if (p === MA1 || p === MA2) chainAs(p);
    }
  },

});

const MA12 = new ActionGroup([MA1, MA2]);

const LP_LOOP = new Rotation([
  SWAPIN, BA2.hit(1), Skill1,
  
  EIntro, HERON.insta(DODGE), STONEWALL_BRACER_1.insta(DODGE), Intro, LIONESS_OF_GLORY, Liberation,
  USkill, MA12, EMA3, EHA4, UFSkill, Outro,
]);

export const LUPA = new Loadout({
  id: 12071,
  resonator: LUPA_RESONATOR,
  weapons: [WILDFIRE_MARK, NEW_STD_BRAUDBLADE, LUSTROUS_RAZOR, AUTUMNTRACE],
  echoes: new Echoes({
    sets: [
    new EchoLoadout(LIONESS_OF_GLORY_MAINSLOT, CLAWPRINT_5PC),
    new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC),
      new EchoLoadout(STONEWALL_BRACER_MAINSLOT, MOONLIT_CLOUDS_5PC).requires(JINGRAN_RESONATOR),
  ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Fusion3,
      Mainstat.ATK1),
    substats: substats(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Liberation, Substat.FlatAtk,
      Substat.Skill),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Liberation, Substat.FlatAtk,
      Substat.Skill, Substat.Heavy),
  }),
  rotation: { 0: LP_LOOP },
  sequences: LP_SEQUENCES,
});
