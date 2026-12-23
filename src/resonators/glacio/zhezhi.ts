import { Stat, Attribute, WeaponType, Type, Subtype, Cast, Input, Node, Scaling, BuffTarget, Position, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence, matrix } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { coordinatedBuff } from "../../engine/hooks/buffs.js";
import { onAction, runningAction, casting, currentTeam, chainAs, previousPress, queueOutro, queueQTE, queue, queueOn, applyCurrent, revokeCurrent, applyTeam, isHeld, removeStack, addGain, forte1 } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { ActionGroup, Action, DODGE, JUMP } from "../../engine/def/action.js";
import { SWAPIN } from "../../engine/def/markers.js";
import { ActionField } from "../../engine/def/field.js";
import { RIME_DRAPED_SPROUTS, STRINGMASTER, LETHEAN_ELEGY, WHISPERS_OF_SIRENS } from "../../weapons/rectifier.js";
import { VARIATION, NEW_STD_RECTIFIER, COSMIC_RIPPLES } from "../../weapons/standard.js";
import { AUGMENT, RADIANT_DAWN } from "../../weapons/battlepass.js";
import { EMPYREAN_ANTHEM_5PC, NM_LAMPY_MAINSLOT, NM_LAMPY } from "../../echoes/rinascita.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { HERON_MAINSLOT, MOONLIT_CLOUDS_5PC, HERON } from "../../echoes/jinzhou.js";
import { timed } from "../timed.js";
import FRAMES from "../../../import/1105.json" with { type: "json" };

const PHANTASMIC_IMPRINT = new Buff({ name: "Zhezhi: Phantasmic Imprint", maxStacks: 3, duration: 60 * 15 });

function zhezhiAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Glacio, scaling: Scaling.Atk, ...def });
}

const BA1 = zhezhiAction("Dimming Brush 1", timed(FRAMES["1105001 AM_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded }));
const BA1_SWAPIN = BA1.onInput(Input.SwapIn, timed(FRAMES["1105006 AM_Attack01_1"],
  { castPosition: Position.Grounded }));
const BA2 = zhezhiAction("Dimming Brush 2", timed(FRAMES["1105002 AM_Attack02"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA1] }));
const BA3 = zhezhiAction("Dimming Brush 3", timed(FRAMES["1105003 AM_Attack03"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA2] }));

const MA1 = zhezhiAction("Dimming Brush 1", timed(FRAMES["1105007 AM_Attack02_Air"],
  { cast: Cast.Basic, castPosition: Position.Midair }));
const MA2 = zhezhiAction("Dimming Brush 2", timed(FRAMES["1105004 AM_Airattack_End midair"],
  { cast: Cast.Basic, inputPriority: 1, after: [MA1], castPosition: Position.Midair, endPosition: Position.Grounded }));
const DC = zhezhiAction("Dimming Brush", timed(FRAMES["1105005 AM_LimmitAtt"], { cast: Cast.DodgeCounter,
  castConcerto: 1000 }));
const HA = zhezhiAction("Dimming Brush", timed(FRAMES["1105010 AM_Attack04"],
  { cast: Cast.Heavy, updateBuffs: () => chainAs(previousPress()) }));

const Skill = zhezhiAction("Manifestation", timed(FRAMES["1105101 AM_Skill01"], { cast: Cast.Skill, cooldown: 60 * 6,
    castForte1: -6000, updateBuffs: () => {
    if (forte1() >= 6000) applyCurrent(PHANTASMIC_IMPRINT, 2);
  } }));
const FSkill = zhezhiAction("Stroke of Genius", timed(FRAMES["1105110 AM_Skill03"],
    { cast: Cast.Skill, holds: PHANTASMIC_IMPRINT, endPosition: Position.Grounded, node: Node.Forte, type: Type.Basic,
    castForte2: 1, updateBuffs: () => removeStack(PHANTASMIC_IMPRINT, 1), bullets: [{ hit: 1, updateDebuffs: () => {
    if (isHeld(ZZ_S6)) queue(ACTION_HERALD_S6);
  } }] }));
const FSkill3 = zhezhiAction("Creation's Zenith", timed(FRAMES["1105112 AM_Skill05"],
    { cast: Cast.Skill, inputPriority: 1, minForte2: 2, holds: PHANTASMIC_IMPRINT, node: Node.Forte, type: Type.Basic,
    castForte2: -2, updateBuffs: () => {
    removeStack(PHANTASMIC_IMPRINT, 1);
    applyCurrent(IVORY_HERALD, 1);
  }, bullets: [{ hit: 1, updateDebuffs: () => {
      if (isHeld(ZZ_S6)) queue(ACTION_HERALD_S6);
    } }] }));

const FHA = zhezhiAction("Conjuration", timed(FRAMES["1105015 AM_Attack05"], { cast: Cast.Heavy, inputPriority: 1,
    after: [BA3, Skill, FSkill, FSkill3, DODGE, JUMP, MA1, MA2], node: Node.Forte, castForte1: -3000,
    updateBuffs: () => {
    if (forte1() >= 3000) applyCurrent(PHANTASMIC_IMPRINT, 1);
  } }));

const Liberation = zhezhiAction("Living Canvas", timed(FRAMES["1105040 AM_Burst01"], { cast: Cast.Liberation,
  updateBuffs: () => applyTeam(INKLIT_SPIRITS, isHeld(ZZ_S2) ? 27 : 21) }));
const INKLIT_FIELD = new ActionField("Zhezhi: Inklit Spirits");
const ACTION_INKLIT = zhezhiAction("Liberation - Inklit Spirit", {
  node: Node.Liberation, type: Type.Basic, subtype: Subtype.Coordinated,
    bullets: [{ hitFrame: 37, mv: 6521, offtune: 4572 }], field: INKLIT_FIELD,
});

const ACTION_INKLIT_S5 = zhezhiAction("Liberation - Inklit Spirit (S5)", {
  node: Node.Liberation, type: Type.Basic, subtype: Subtype.Coordinated, bullets: [{ hitFrame: 37, mv: 9130 }],
    field: INKLIT_FIELD,
});
const ACTION_HERALD_S6 = zhezhiAction("Skill - Ivory Herald (S6)", {
  node: Node.Forte, type: Type.Basic, bullets: [{ hitFrame: 0, mv: 35786 }],
});

const Intro = zhezhiAction("Radiant Ruin", timed(FRAMES["1105030 AM_SkillQTE"], { cast: Cast.Intro }));
const Outro = zhezhiAction("Carve and Draw", { cast: Cast.Outro, totalFrames: 0,
  updateBuffs: () => queueQTE(ZHEZHI_OUTRO)
});

const INKLIT_SPIRITS = coordinatedBuff("Zhezhi: Inklit Spirits", 27, () => ZHEZHI_RESONATOR, ACTION_INKLIT, {
  onTick: (n) => {
    if (n % 3 === 0 && currentTeam().memberOf(ZHEZHI_RESONATOR).isHeld(ZZ_S5)) queueOn(ZHEZHI_RESONATOR,
      ACTION_INKLIT_S5);
  },
});

const CALLIGRAPHERS_TOUCH = new Buff({
  name: "Inherent: Calligrapher's Touch", maxStacks: 3, duration: 60 * 27,
  stats: [[Stat.BonusAtk, 6]], perStack: true,
});
const ZZ_INHERENT_1 = new Inherent({
  name: "Inherent: Calligrapher's Touch",
  updateBuffs: () => { if (runningAction(FSkill) || runningAction(FSkill3)) applyCurrent(CALLIGRAPHERS_TOUCH, 1); },
});

const IVORY_HERALD = new Buff({
  name: "Zhezhi: Ivory Herald",
  duration: 60 * 27,
  stats: [[Stat.DmgBonus, 18, Type.Basic]],
});

const ZHEZHI_OUTRO = new Buff({
  name: "Zhezhi: Outro",
  duration: 60 * 14,
  stats: [[Stat.Amp, 20, Attribute.Glacio], [Stat.Amp, 25, Type.Skill]],
  lostOnSwap: true,
});

const ZZ_FLOURISH = new Buff({
  name: "Inherent: Flourish",
  updateBuffs: () => {
    if (casting(Cast.Intro)) addGain({ energy: 1500 });
  },
  afterAction: () => { if (casting(Cast.Intro)) revokeCurrent(ZZ_FLOURISH); },
});

const ZZ_INHERENT_2 = new Inherent({
  name: "Inherent: Flourish",
  updateBuffs: () => {
    if (runningAction(Outro)) {
      queueOutro(ZZ_FLOURISH);
    }
  }
});

const ZHEZHI_TALENTS = new Talent({
  name: "Zhezhi: Talents",
  stats: [[Stat.CritRate, 8], [Stat.BonusAtk, 11.9999997]],
});

const ZHEZHI_MATRIX = matrix("Zhezhi", 20, {
  updateBuffs: () => { if (casting(Cast.Liberation)) applyTeam(ZHEZHI_MATRIX_TEAM); },
});

const ZHEZHI_RESONATOR = new Resonator({
  id: 1105,
  body: Body.FemaleM,
  release: 1.2,
  name: "Zhezhi",
  matrix: ZHEZHI_MATRIX,
  talent: ZHEZHI_TALENTS,
  inherent1: ZZ_INHERENT_1,
  inherent2: ZZ_INHERENT_2,
  element: Attribute.Glacio,
  weapon: WeaponType.Rectifier,
  color: "#8fd3e8",
  actions: [BA1, BA1_SWAPIN, BA2, BA3, MA1, MA1.swapIn(), MA2, DC, HA, Skill, FHA, FSkill, FSkill3, Liberation, Intro,
    Outro],
  maxEnergy: 12500,
  forteScale: [0.01, 1, 1],
  maxForte1: 9000,
  maxForte2: 2,

  stats: [[Stat.BaseHp, 12250], [Stat.BaseAtk, 375], [Stat.BaseDef, 1197.7756]],
});

const BA123 = new ActionGroup([BA1, BA2, BA3]);

const ZZ_ROTATION = new Rotation([
  SWAPIN, BA123,

  Intro,
  BA123, NM_LAMPY, HERON.insta(DODGE), Liberation,
  Skill, FHA, FSkill.commit(0, JUMP), FSkill.commit(0, JUMP), FSkill3.insta(),
  Outro,
]);

const BRUSHWORKS_FINISH = new Buff({
  name: "Zhezhi S1: Brushwork's Finish",
  duration: 60 * 27,
  stats: [[Stat.CritRate, 10]],
});
const ZZ_S1 = new Sequence({
  name: "Zhezhi S1: Brushwork's Finish",
  updateBuffs: () => {
    if (runningAction(FSkill3)) addGain({ energy: 1500 });
  },
  grants: [{ on: onAction(FSkill3), buff: BRUSHWORKS_FINISH }],
});

const ZZ_S2 = new Sequence({ name: "Zhezhi S2: Vivid Strokes" });

const REFLECTIONS_GRACE = new Buff({
  name: "Zhezhi S3: Reflection's Grace", maxStacks: 3, duration: 60 * 27,
  stats: [[Stat.BonusAtk, 15]], perStack: true,
});
const ZZ_S3 = new Sequence({
  name: "Zhezhi S3: Reflection's Grace",
  updateBuffs: () => {
    if (runningAction(Skill) || runningAction(FSkill) || runningAction(FSkill3)) applyCurrent(REFLECTIONS_GRACE, 1);
  },
});

const HUES_SPECTRUM = new Buff({
  name: "Zhezhi S4: Hue's Spectrum",
  duration: 60 * 30,
  stats: [[Stat.BonusAtk, 20]],
});
const ZZ_S4 = new Sequence({
  name: "Zhezhi S4: Hue's Spectrum",
  grants: [{ on: onAction(Liberation), buff: HUES_SPECTRUM, to: BuffTarget.Team }],
});

const ZZ_S5 = new Sequence({ name: "Zhezhi S5: Composition's Clue" });

const ZZ_S6 = new Sequence({ name: "Zhezhi S6: Infinite Legacy" });

const ZZ_SEQUENCES = [ZZ_S1, ZZ_S2, ZZ_S3, ZZ_S4, ZZ_S5, ZZ_S6];

const ZHEZHI_MATRIX_TEAM = new Buff({
  name: "Zhezhi: Matrix Buff", duration: 60 * 30,
  stats: [[Stat.DmgBonus, 30, Type.Skill]],
});

export const ZHEZHI = new Loadout({
  id: 11051,
  resonator: ZHEZHI_RESONATOR,
  weapons: [RIME_DRAPED_SPROUTS, COSMIC_RIPPLES, VARIATION, NEW_STD_RECTIFIER, STRINGMASTER, LETHEAN_ELEGY,
    WHISPERS_OF_SIRENS, AUGMENT, RADIANT_DAWN],
  echoes: new Echoes({
    sets: [
    new EchoLoadout(NM_LAMPY_MAINSLOT, EMPYREAN_ANTHEM_5PC),
    new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC),
  ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Glacio3, Mainstat.ATK1),
    substats: substats(Substat.CritRate, Substat.CritDmg, Substat.Basic, Substat.AtkPct, Substat.FlatAtk,
      Substat.Skill),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.Basic, Substat.AtkPct, Substat.FlatAtk,
      Substat.Skill, Substat.Heavy),
  }),
  rotation: ZZ_ROTATION,
  sequences: ZZ_SEQUENCES,
});
