import { Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence, matrix } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { casting, currentCast, currentHit, runningAction, onType, elapsed, chainAs, currentMember, queue, queueOutro, queueQTE, queueOn, applyCurrent, isHeld, revokeCurrent, removeStack, addGain, addStat, getStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { SWAP, Action, DODGE } from "../../engine/def/action.js";
import { tuneBreak, midairBreak, SWORD_BREAK } from "../../engine/def/tunebreak.js";
import { HEALS, gainShield } from "../../engine/def/status.js";
import { UNFLICKERING_VALOR } from "../../weapons/sword.js";
import { EMERALD_OF_GENESIS, NEW_STD_SWORD, BLOODPACTS_PLEDGE } from "../../weapons/standard.js";
import { LUMINGLOSS } from "../../weapons/battlepass.js";
import { DRAGON_OF_DIRGE_MAINSLOT, TIDEBREAKING_5PC, DRAGON_OF_DIRGE } from "../../echoes/rinascita.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { NM_INFERNO_RIDER_MAINSLOT, MOLTEN_RIFT_5PC, NM_INFERNO_RIDER } from "../../echoes/jinzhou.js";
import { alone, timed } from "../timed.js";
import FRAMES from "../../../import/1206.json" with { type: "json" };

function brantAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Fusion, scaling: Scaling.Atk, ...def });
}

const INTERLUDE_APPLAUSE = new Buff({ name: "Brant: Interlude Applause", lostOnSwap: true });
const Intro = brantAction("Applaud for Me!", timed(FRAMES["1206400 AM_SkillQTE_F"],
  { cast: Cast.Intro, endPosition: Position.Midair, updateBuffs: () => applyCurrent(INTERLUDE_APPLAUSE, 1),
  castForte1: 0, bullets: [{ hit: 1, updateDebuffs: () => applyCurrent(HEALS, 1) }] }));
const Outro = brantAction("The Course is Set!", { cast: Cast.Outro,
  updateBuffs: () => queueQTE(BRANT_OUTRO) });

const Skill = brantAction("Anchors Aweigh!", timed(FRAMES["1206201 AM_Skill01"],
  { cast: Cast.Skill, castPosition: Position.Grounded, endPosition: Position.Midair }));
const Liberation = brantAction("To the Horizon", timed(FRAMES["1206300 AM_Burst_Fall"], { cast: Cast.Liberation,
    endPosition: Position.Midair, afterAction: () => {
    applyCurrent(AFLAME, 1);
    revokeCurrent(THEATRICAL_MOMENT);
    applyCurrent(MY_MOMENT, 1);
  } }));

const FSkill = brantAction("Returned from Ashes", timed([FRAMES["1206203 AM_Skill_DS01_Start"],
    FRAMES["1206203 AM_Skill_DS01_End"]], { cast: Cast.Skill, inputPriority: 1, minForte1: 10000,
    endPosition: Position.Grounded, node: Node.Forte, type: Type.Basic, updateBuffs: () => {
  if (isHeld(BR_S6)) queue(AshesBlast, 158);
}, afterAction: () => {
    revokeCurrent(AFLAME);
    revokeCurrent(MY_MOMENT);
    applyCurrent(THEATRICAL_MOMENT, 1);
  }, bullets: [{ hit: 1, updateDebuffs: () => {
        gainShield();
        if (isHeld(BR_S4)) applyCurrent(HEALS, 1);
      } }] }));
const HA = brantAction("Captain's Rhapsody", timed(FRAMES["1206100 AM_Attack10_N"],
  { cast: Cast.Heavy, castPosition: Position.Grounded }));
const DC = brantAction("Captain's Rhapsody", { cast: Cast.DodgeCounter,
  castPriority: 8, bullets: [
    { hitFrame: 0, mv: 3803, energy: 57, concerto: 113, offtune: 1800 },
    { hitFrame: 0, mv: 3803, energy: 57, concerto: 113, offtune: 1800 },
    { hitFrame: 0, mv: 3803, energy: 57, concerto: 113, offtune: 1800 },
    { hitFrame: 0, mv: 5704, energy: 85, concerto: 169, offtune: 2700 },
    { hitFrame: 0, mv: 5704, energy: 85, concerto: 169, offtune: 2700 },
  ]});
const Plunge = brantAction("Plunging Attack", timed(FRAMES["1206200 AM_Skill_DS00_End midair"],
  { cast: Cast.Skill, castPosition: Position.Midair, endPosition: Position.Grounded, type: Type.Basic }));

const MA1 = brantAction("Captain's Rhapsody 1", timed(FRAMES["1206010 AM_SwAttack01_Pre_Sec02"],
  { cast: Cast.Basic, castPosition: Position.Midair }));
 // never valid: the missed-Grapple branch
// const MASlash = brantAction("Mid-air - Captain's Rhapsody 1 Slash", { input: Input.Basic, valid: () => false,
// castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
//     { hitFrame: 0, mv: 2817, energy: 42, concerto: 84, offtune: 1333 },
//     { hitFrame: 0, mv: 2817, energy: 42, concerto: 84, offtune: 1333 },
//     { hitFrame: 0, mv: 2817, energy: 42, concerto: 84, offtune: 1333 },
//   ]});

const flip = (): boolean => runningAction(MAFlip1) || runningAction(MAFlip2) || runningAction(MAFlip3);
const midAir = (): boolean => runningAction(MA1) || runningAction(MA1C) || runningAction(MA2)
  || runningAction(MA2C) || runningAction(MA3) || flip()
  || runningAction(MA4) || runningAction(Plunge)

const AFLAME = new Buff({
  name: "Brant: Aflame", duration: 60 * 12,
  updateDebuffs: () => {
    const node = currentCast().node;
    if (node === Node.Normal || node === Node.Skill) addGain({ forte1: currentHit().forte1 });
  },
});

const THEATRICAL_MOMENT = new Buff({
  name: "Brant: Theatrical Moment",
  readsStats: [Stat.ER],
  convertStats: () => addStat(Stat.FlatAtk, Math.min(1560, 12 * Math.max(0, getStat(Stat.ER) - 150))),
});
const MY_MOMENT = new Buff({
  name: "Brant: \"My\" Moment",
  readsStats: [Stat.ER],
  convertStats: () => addStat(Stat.FlatAtk, Math.min(2600, 20 * Math.max(0, getStat(Stat.ER) - 150))),
});

const BRANT_OUTRO = new Buff({
  name: "Brant: Outro",
  duration: 60 * 14,
  stats: [[Stat.Amp, 20, Attribute.Fusion], [Stat.Amp, 25, Type.Skill]],
    lostOnSwap: true,
});

const BR_TRIAL_INHERENT = new Inherent({
  name: "Inherent: Trial by Fire and Tide",
  stats: [[Stat.DmgBonus, 15, Attribute.Fusion]],
});

const BR_VOYAGE_INHERENT = new Inherent({
  name: "Inherent: Voyager's Blaze",
  stats: [[Stat.HealingBonus, 20]],
});

const BY_CURRENTS = new Buff({
  name: "Brant S1: By Currents and Winds", maxStacks: 3, duration: 60 * 5,
  stats: [[Stat.DmgBonus, 20]], perStack: true,
});
const BR_S1 = new Sequence({
  name: "Brant S1: By Currents and Winds",
  updateBuffs: () => { if (flip()) applyCurrent(BY_CURRENTS, 1); },
  afterAction: () => { if (runningAction(Intro)) applyCurrent(BY_CURRENTS, 1); },
});

const CourseBlast = brantAction("Outro - The Course is Set! (S2 Blast)", { node: Node.Normal, type: Type.Basic,
  bullets: [{ hitFrame: 3, commitFrame: 0, mv: 44000 }] });
const COURSE_BLAST = new Buff({
  name: "Brant S2: The Course is Set!", maxStacks: 2, duration: 60 * 20,
  updateBuffs: () => {
    if (!elapsed() || !casting(Cast.Skill)) return;
    queueOn(BRANT_RESONATOR, CourseBlast);
    removeStack(COURSE_BLAST, 1);
  },
});
const BR_S2 = new Sequence({
  name: "Brant S2: For Smiles and Cheers",
  applyStats: () => { if (midAir() || runningAction(FSkill)) addStat(Stat.CritRate, 30); },
  updateBuffs: () => { if (runningAction(Outro)) { queueOutro(COURSE_BLAST); queueOutro(COURSE_BLAST); } },
});

const BR_S3 = new Sequence({
  name: "Brant S3: Through Storms I Sail",
  applyStats: () => { if (runningAction(FSkill) || runningAction(AshesBlast)) addStat(Stat.MulMv, 42); },
});

const BR_S4 = new Sequence({ name: "Brant S4: To Freedom I Sing" });

const ACTORS_STAGE = new Buff({
  name: "Brant S5: All the World's an Actor's Stage",
  duration: 60 * 10,
  stats: [[Stat.DmgBonus, 15, Type.Basic]],
});
const BR_S5 = new Sequence({
  name: "Brant S5: All the World's an Actor's Stage",
  grants: [{ on: onType(Type.Basic), buff: ACTORS_STAGE, onHit: true }],
});

const AshesBlast = brantAction("Forte - Returned from Ashes (S6 Blast)", { node: Node.Forte, type: Type.Basic,
  bullets: [{ hitFrame: 0, mv: 56661 }] });
const BR_S6 = new Sequence({
  name: "Brant S6: All the World's a Captain's Carnevale",
  applyStats: () => { if (midAir()) addStat(Stat.MulMv, 30); },
});

const BRANT_TALENTS = new Talent({
  name: "Brant: Talents",
  stats: [[Stat.CritRate, 8], [Stat.BonusAtk, 11.9999997]],
});
const MA1C = brantAction("Captain's Rhapsody 1 (Charged)", timed([FRAMES["1206010 AM_SwAttack01_Pre_Sec02"],
  FRAMES["1206010 AM_SwAttack01_R"]], { cast: Cast.Basic, input: Input.BasicHold, castPosition: Position.Midair }));
const MAFlip1 = brantAction("Captain's Rhapsody 1 (Flip)", timed(alone(FRAMES["1206010 AM_SwAttack01_F"]),
  { cast: Cast.Basic, input: Input.Auto, after: [MA1, MA1C], castPosition: Position.Midair }));
const MA2 = brantAction("Captain's Rhapsody 2", timed(FRAMES["1206020 AM_SwAttack02_Pre_Sec02"],
  { cast: Cast.Basic, inputPriority: 1, after: [MAFlip1], castPosition: Position.Midair }));
const MA2C = brantAction("Captain's Rhapsody 2 (Charged)", timed([FRAMES["1206020 AM_SwAttack02_Pre_Sec02"],
  FRAMES["1206020 AM_SwAttack02_R"]], { cast: Cast.Basic, input: Input.BasicHold, inputPriority: 1, after: [MAFlip1],
  castPosition: Position.Midair }));
const MAFlip2 = brantAction("Captain's Rhapsody 2 (Flip)", timed(alone(FRAMES["1206020 AM_SwAttack02_F"]),
  { cast: Cast.Basic, input: Input.Auto, after: [MA2, MA2C], castPosition: Position.Midair }));
const MA3 = brantAction("Captain's Rhapsody 3", timed(FRAMES["1206030 AM_SwAttack03_Pre"],
  { cast: Cast.Basic, inputPriority: 1, after: [MAFlip2, DODGE], castPosition: Position.Midair }));
const MAFlip3 = brantAction("Captain's Rhapsody 3 (Flip)", timed(alone(FRAMES["1206030 AM_SwAttack03_F midair"]),
  { cast: Cast.Basic, input: Input.Auto, after: [MA3], castPosition: Position.Midair }));
const MA4 = brantAction("Captain's Rhapsody 4", timed(FRAMES["1206040 AM_SwAttack_DS01_Start"],
  { cast: Cast.Basic, inputPriority: 1, after: [MAFlip3], castPosition: Position.Midair,
  endPosition: Position.Grounded }));

const BA1 = brantAction("Captain's Rhapsody 1", timed(FRAMES["1206001 AM_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded }));
const BA2 = brantAction("Captain's Rhapsody 2", timed(FRAMES["1206002 AM_Attack02"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA1] }));
const BA3 = brantAction("Captain's Rhapsody 3", timed(FRAMES["1206003 AM_Attack03"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA2] }));
const BA4 = brantAction("Captain's Rhapsody 4", timed(FRAMES["1206004 AM_Attack04"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA3] }));
const HARiff = brantAction("Rhapsodic Riff", timed(FRAMES["1206101 AM_Attack10_L"],
  { cast: Cast.Heavy, inputPriority: 1, after: [BA2, BA4, MA4], castPosition: Position.Grounded }));

const BRANT_RESONATOR = new Resonator({
  id: 1206,
  body: Body.MaleXL,
  release: 2.15,
  name: "Brant",
  matrix: matrix("Brant", 25),
  talent: BRANT_TALENTS,
  inherent1: BR_TRIAL_INHERENT,
  inherent2: BR_VOYAGE_INHERENT,
  element: Attribute.Fusion,
  weapon: WeaponType.Sword,
  color: "#8f54d7",
  actions: [Intro, Outro, Skill, Liberation, FSkill, BA1, BA1.swapIn(), BA2, BA3, BA4, HA, HARiff, DC, Plunge, MA1,
    MA1.swapIn(), MA1C, MA2, MA2C, MA3, MA4, MAFlip1, MAFlip2, MAFlip3, midairBreak(tuneBreak(90, 90, [0, 90], [0, 70],
    SWORD_BREAK))],
  maxEnergy: 17500,
  forteScale: [0.01, 1, 1],
  maxForte1: 10000,

  combatStart: () => applyCurrent(THEATRICAL_MOMENT, 1),
  updateBuffs: () => {
    if (!isHeld(INTERLUDE_APPLAUSE)) return;
    if (midAir()) revokeCurrent(INTERLUDE_APPLAUSE);
    else chainAs(MAFlip1);
  },
  afterAction: () => { if (currentMember().position === Position.Grounded) revokeCurrent(INTERLUDE_APPLAUSE); },

  stats: [[Stat.BaseHp, 11675], [Stat.BaseAtk, 375], [Stat.BaseDef, 1307.7754]],
});

const BR_ROTATION = new Rotation([
  Intro, Liberation, MA2C, MAFlip2, MA3, MAFlip3, FSkill, Outro,
]);

const BR_ROTATION_MDPS = new Rotation([
  Intro, MA2.insta(), Liberation, MA1C, MAFlip1, MA2C, MAFlip2, 
  MA3, DRAGON_OF_DIRGE.insta(DODGE), NM_INFERNO_RIDER.insta(DODGE), MA3, MAFlip3, MA4, FSkill, Outro,
]);

const BR_DOUBLE_ANCHOR = new Rotation([
  Intro.previsit(), MA2C, MAFlip2, 
  MA3.hit(1), DRAGON_OF_DIRGE.insta(DODGE), NM_INFERNO_RIDER.insta(DODGE), MA3, MAFlip3,
  MA4.commit(), SWAP,

  Intro, MA2.insta(), FSkill, Liberation,
  MA1, MAFlip1, MA2C, MAFlip2, MA3, MAFlip3, MA4,
  FSkill, Outro,
]);

export const BRANT = new Loadout({
  id: 12061,
  resonator: BRANT_RESONATOR,
  sequences: [BR_S1, BR_S2, BR_S3, BR_S4, BR_S5, BR_S6],
  weapons: [UNFLICKERING_VALOR, EMERALD_OF_GENESIS, NEW_STD_SWORD, BLOODPACTS_PLEDGE[4]!, LUMINGLOSS],
  echoes: new Echoes({
    sets: [
    new EchoLoadout(DRAGON_OF_DIRGE_MAINSLOT, TIDEBREAKING_5PC),
    new EchoLoadout(NM_INFERNO_RIDER_MAINSLOT, MOLTEN_RIFT_5PC),
  ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ER3, Mainstat.Fusion3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.Er, Substat.Basic, Substat.AtkPct, Substat.FlatAtk),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.Er, Substat.Basic, Substat.AtkPct,
      Substat.FlatAtk, Substat.Liberation),
  }),
    rotation: BR_ROTATION,
});

export const BRANT_MDPS = new Loadout({
  id: 12062,
  retired: [12063],
  resonator: BRANT_RESONATOR,
  sequences: [BR_S1, BR_S2, BR_S3, BR_S4, BR_S5, BR_S6],
  weapons: [UNFLICKERING_VALOR, EMERALD_OF_GENESIS, NEW_STD_SWORD, BLOODPACTS_PLEDGE[4]!, LUMINGLOSS],
  echoes: new Echoes({
    sets: [
    new EchoLoadout(DRAGON_OF_DIRGE_MAINSLOT, TIDEBREAKING_5PC),
    new EchoLoadout(NM_INFERNO_RIDER_MAINSLOT, MOLTEN_RIFT_5PC),
  ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ER3, Mainstat.Fusion3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.Er, Substat.Basic, Substat.AtkPct, Substat.FlatAtk),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.Er, Substat.Basic, Substat.AtkPct,
      Substat.FlatAtk, Substat.Liberation),
  }),
    rotation: [BR_ROTATION_MDPS, BR_DOUBLE_ANCHOR],
});
