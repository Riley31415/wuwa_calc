import { Rarity, Stat, Attribute, WeaponType, Type, Subtype, Cast, Input, Node, Scaling, Position, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { coordinatedBuff } from "../../engine/hooks/buffs.js";
import { casting, runningAction, queue, applyTeam, revokeTeam, applyEnemy, isHeld, applyCurrent, addGain, addStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { JUMP, Action, ActionGroup } from "../../engine/def/action.js";
import { SWAPIN } from "../../engine/def/markers.js";
import { ActionField } from "../../engine/def/field.js";
import { HEALS, heal } from "../../engine/def/status.js";
import { VARIATION } from "../../weapons/standard.js";
import { REJUV_5PC, FALLACY, FALLACY_MAINSLOT } from "../../echoes/jinzhou.js";
import { mainstats, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { SPACETREK_EXPLORER_MAINSLOT, STARRY_RADIANCE_5PC, SPACETREK_EXPLORER } from "../../echoes/lahairoi.js";
import { FORMRENDER_MAINSLOT, TINGED_YEARNING_5PC, FORMRENDER } from "../../echoes/mengzhou.js";
import { JINGRAN_RESONATOR } from "../fusion/jingran.js";
import { JINHSI_RESONATOR } from "./jinhsi.js";
import { SUOMING_RESONATOR } from "../electro/suoming.js";
import { HSIN_RESONATOR } from "../electro/hsin.js";
import { timed } from "../timed.js";
import FRAMES from "../../../import/1503.json" with { type: "json" };

function verinaAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Spectro, scaling: Scaling.Atk, ...def });
}

const BA1 = verinaAction("Cultivation 1", timed(FRAMES["1503001 AM_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded }));
const BA2 = verinaAction("Cultivation 2", timed(FRAMES["1503002 AM_Attack02"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA1] }));
const BA3 = verinaAction("Cultivation 3", timed(FRAMES["1503003 AM_Attack03"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA2], castPosition: Position.Grounded }));
const BA3_SWAPIN = BA3.onInput(Input.SwapIn, timed(FRAMES["1503008 AM_EnterSkill_Floor"],
  { castPosition: Position.Grounded }));
const BA4 = verinaAction("Cultivation 4", timed(FRAMES["1503004 AM_Attack05"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA3] }));
const BA5 = verinaAction("Cultivation 5", timed(FRAMES["1503005 AM_Attack06"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA4] }));
const HA = verinaAction("Cultivation", timed(FRAMES["1503608 AM_Skill03_End"], { cast: Cast.Heavy, castStamina: -3000,
  maxForte1: 0, castPosition: Position.Grounded }));
const MA1 = verinaAction("Cultivation 1", timed(FRAMES["1503011 AM_AirAttack01"],
  { cast: Cast.Basic, castPosition: Position.Midair, maxForte1: 0 }));
const MHA = verinaAction("Cultivation (Mid-air)", timed(FRAMES["1503103 AM_AirSkill01_End midair"],
  { cast: Cast.Heavy, castPosition: Position.Midair, endPosition: Position.Grounded }));
const DC = verinaAction("Cultivation", timed(FRAMES["1503007 AM_Attack03_Limitdodge"], { cast: Cast.DodgeCounter }));

const Skill = verinaAction("Botany Experiment", timed(FRAMES["1503021 AM_Skill02"],
  { cast: Cast.Skill }));

const STARFLOWER_CONCERTO = { updateDebuffs: () => addGain({ concerto: 1200 }) };

const StarflowerHeavy = verinaAction("Starflower Blooms", timed(FRAMES["1503609 AM_Skill03_End_Special"],
  { cast: Cast.Heavy, endPosition: Position.Midair, castPosition: Position.Grounded, minForte1: 1, node: Node.Forte,
    bullets: [{ hit: 1, ...STARFLOWER_CONCERTO }], castForte1: -1 }));
const ForteMidair1 = verinaAction("Starflower Blooms 1", timed(FRAMES["1503011 AM_AirAttack01 强化空中攻击1"],
    { castPosition: Position.Midair, minForte1: 1, node: Node.Forte, cast: Cast.Basic, castForte1: -1,
      ...STARFLOWER_CONCERTO }));
const MA2 = verinaAction("Cultivation 2", timed(FRAMES["1503012 AM_AirAttack02"], { cast: Cast.Basic, inputPriority: 1,
  maxForte1: 0, after: [MA1, ForteMidair1], castPosition: Position.Midair }));
const ForteMidair2 = verinaAction("Starflower Blooms 2", timed(FRAMES["1503012 AM_AirAttack02 强化空中攻击2"],
    { inputPriority: 1, after: [ForteMidair1, MA1], castPosition: Position.Midair, minForte1: 1, node: Node.Forte,
      cast: Cast.Basic, castForte1: -1, ...STARFLOWER_CONCERTO }));
const MA3 = verinaAction("Cultivation 3", timed(FRAMES["1503013 AM_AirAttack03"], { cast: Cast.Basic, inputPriority: 1,
  maxForte1: 0, after: [MA2, ForteMidair2], castPosition: Position.Midair }));
const ForteMidair3 = verinaAction("Starflower Blooms 3", timed(FRAMES["1503013 AM_AirAttack03 强化空中攻击3"],
    { cast: Cast.Basic, inputPriority: 1, after: [ForteMidair2, MA2], castPosition: Position.Midair, minForte1: 1,
      node: Node.Forte, bullets: [{ hit: 1, ...STARFLOWER_CONCERTO }], castForte1: -1 }));

const Liberation = verinaAction("Arboreal Flourish", timed(FRAMES["1503031 AM_Burst01"], { cast: Cast.Liberation,
  bullets: [{ at: "heal", updateDebuffs: () => applyCurrent(HEALS, 1) }],
  updateBuffs: () => applyEnemy(PHOTOSYNTHESIS_MARK, 12) }));
const PHOTOSYNTHESIS_FIELD = new ActionField("Verina: Photosynthesis Mark");
const PhotosynthesisTick = verinaAction("Liberation - Photosynthesis Mark", {
  node: Node.Liberation, type: Type.Basic, subtype: Subtype.Coordinated, field: PHOTOSYNTHESIS_FIELD,
  bullets: [{ hitFrame: 22, mv: 995, updateDebuffs: () => applyCurrent(HEALS, 1) }],
});
const S6Tick = PhotosynthesisTick.variant("Liberation - Photosynthesis Mark (S6)", { field: null,
  bullets: [{ hitFrame: 32, commitFrame: 0, mv: 995, updateDebuffs: () => applyCurrent(HEALS, 1) }],
});

const Intro = verinaAction("Verdant Growth", timed([FRAMES["1503401 AM_SkillQte"], FRAMES["1503402 AM_Skill03_End"]],
  { cast: Cast.Intro }));
const Outro = verinaAction("Blossom", { cast: Cast.Outro, totalFrames: 0,
  updateBuffs: () => {
    applyTeam(VERINA_OUTRO, 1);
    applyTeam(BLOSSOM_HEALS, BLOSSOM_HEALS.maxStacks);
    if (isHeld(VERINA_S1)) {
      applyCurrent(HEALS, 1);
      applyTeam(S1_HEALS, S1_HEALS.maxStacks);
    }
  }
});
const BLOSSOM_HEALS = coordinatedBuff("Verina: Blossom (heals)", 5, () => VERINA_RESONATOR, heal);

const GIFT_OF_NATURE = new Buff({
  name: "Inherent: Gift of Nature",
  duration: 60 * 20,
  stats: [[Stat.BonusAtk, 20]],
  afterAction: () => { if (casting(Cast.Intro) && isHeld(VERINA_RESONATOR)) revokeTeam(GIFT_OF_NATURE); },
});
const VR_INHERENT_1 = new Inherent({
  name: "Inherent: Gift of Nature",
  updateBuffs: () => {
    if (runningAction(StarflowerHeavy) || runningAction(ForteMidair1) || runningAction(Liberation) ||
      runningAction(Outro)) applyTeam(GIFT_OF_NATURE, 1);
  },
});

const VR_INHERENT_2 = new Inherent({ name: "Inherent: Grace of Life" });

const VERINA_OUTRO = new Buff({
  name: "Verina: Blossom",
  duration: 60 * 30,
  stats: [[Stat.Amp, 15]],
});

const PHOTOSYNTHESIS_MARK = coordinatedBuff("Verina: Photosynthesis Mark", 12, () => VERINA_RESONATOR,
  PhotosynthesisTick);

const VERINA_S2 = new Sequence({
  name: "Verina S2: Sprouting Reflections",
  updateBuffs: () => {
    if (runningAction(Skill)) addGain({ forte1: 1, concerto: 1000 });
  },
});

const VERINA_S4 = new Sequence({
  name: "Verina S4: Blossoming Embrace",
  updateBuffs: () => {
    if (runningAction(StarflowerHeavy) || runningAction(ForteMidair1) || runningAction(Liberation) ||
      runningAction(Outro)) applyTeam(S4_TEAM, 1);
  },
});
const S4_TEAM = new Buff({
  name: "Verina S4: Blossoming Embrace", duration: 60 * 24, stats: [[Stat.DmgBonus, 15, Attribute.Spectro]],
});

const VERINA_S6 = new Sequence({
  name: "Verina S6: Joyous Harvest",
  updateBuffs: () => {
    if (runningAction(StarflowerHeavy) || runningAction(ForteMidair1) || runningAction(ForteMidair2) ||
      runningAction(ForteMidair3)) queue(S6Tick);
  },
  applyStats: () => {
    if (runningAction(StarflowerHeavy) || runningAction(ForteMidair1) || runningAction(ForteMidair2) ||
      runningAction(ForteMidair3)) addStat(Stat.DmgBonus, 20);
  },
});

const VERINA_S1 = new Sequence({ name: "Verina S1: Moment of Emergence" });
const S1_HEALS = coordinatedBuff("Verina S1: Moment of Emergence (heals)", 25, () => VERINA_RESONATOR, heal,
  { every: 5 });

const VERINA_S3 = new Sequence({ name: "Verina S3: The Choice to Flourish" });
const VERINA_S5 = new Sequence({ name: "Verina S5: Miraculous Blooms" });

const VERINA_TALENTS = new Talent({
  name: "Verina: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.HealingBonus, 12]],
});

const VERINA_RESONATOR = new Resonator({
  id: 1503,
  body: Body.FemaleS,
  release: 1.0,
  name: "Verina",
  stats: [[Stat.BaseHp, 14237.5], [Stat.BaseAtk, 337.5], [Stat.BaseDef, 1099.998]],
  talent: VERINA_TALENTS,
  inherent1: VR_INHERENT_1,
  inherent2: VR_INHERENT_2,
  element: Attribute.Spectro,
  weapon: WeaponType.Rectifier,
  color: "#cfee7a",
  actions: [BA1, BA2, BA3, BA3_SWAPIN, BA4, BA5, HA, MA1, MA1.onInput(Input.SwapIn, { castPosition: Position.Midair }),
    MA2, MA3, MHA, DC, Skill, StarflowerHeavy,
    ForteMidair1, ForteMidair2, ForteMidair3, Liberation, Intro, Outro],
  maxEnergy: 17500,
  maxForte1: 4,

  tier: Rarity.FreeS0,

  updateBuffs: () => {
    if (runningAction(StarflowerHeavy) || runningAction(ForteMidair1) || runningAction(ForteMidair2) ||
      runningAction(ForteMidair3) || runningAction(Outro)) applyCurrent(HEALS, 1);
  },

});

const BA345 = new ActionGroup([BA3, BA4, BA5]);

const VR_LOOP = new Rotation([
  SWAPIN, BA345, Liberation,
  Skill.commit(0, JUMP), ForteMidair1, ForteMidair2,
  FALLACY, SPACETREK_EXPLORER, FORMRENDER, Outro,

  Intro, Liberation,
  Skill.commit(0, JUMP), ForteMidair1, ForteMidair2,
  FALLACY, SPACETREK_EXPLORER, FORMRENDER, Outro,
]);

const VR_LOOP_S2 = new Rotation([
  SWAPIN, BA3, Liberation,
  Skill.commit(0, JUMP), ForteMidair1, ForteMidair2,
  FALLACY, SPACETREK_EXPLORER, FORMRENDER, Outro,

  Intro, Liberation,
  Skill.commit(0, JUMP), ForteMidair1, ForteMidair2,
  FALLACY, SPACETREK_EXPLORER, FORMRENDER, Outro,
]);

export const VERINA = new Loadout({
  id: 15031,
  resonator: VERINA_RESONATOR,
  weapons: [VARIATION],
  echoes: new Echoes({
    sets: [
    new EchoLoadout(FALLACY_MAINSLOT, REJUV_5PC),
    new EchoLoadout(SPACETREK_EXPLORER_MAINSLOT, STARRY_RADIANCE_5PC).requires(JINGRAN_RESONATOR),
    new EchoLoadout(FORMRENDER_MAINSLOT, TINGED_YEARNING_5PC).requires(JINHSI_RESONATOR, SUOMING_RESONATOR,
      HSIN_RESONATOR),
    //new EchoLoadout(BELL_BORNE_GEOCHELONE_MAINSLOT, MOONLIT_CLOUDS_5PC),
    //new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC),
    ],
    mainstats: [mainstats(Mainstat.ATK4, Mainstat.ER3, Mainstat.ER3, Mainstat.ATK1, Mainstat.ATK1)],
    substats: substats(Substat.Er, Substat.CritRate, Substat.CritDmg, Substat.Liberation, Substat.AtkPct,
      Substat.Basic),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.Er, Substat.Liberation, Substat.AtkPct,
      Substat.Basic, Substat.Heavy),
  }),
  rotation: { 0: VR_LOOP, 2: [VR_LOOP_S2, VR_LOOP] },
  sequences: [VERINA_S1, VERINA_S2, VERINA_S3, VERINA_S4, VERINA_S5, VERINA_S6],
});
