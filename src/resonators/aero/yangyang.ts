import { Rarity, Stat, Attribute, WeaponType, Type, Cast, Input, Node, Scaling, BuffTarget, Position, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { isType, onAction, runningAction, queueQTE, applyCurrent, isHeld, addGain, addStat, addStamina } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { JUMP, Action, ActionGroup } from "../../engine/def/action.js";
import { SWAPIN } from "../../engine/def/markers.js";
import { tuneBreak, SWORD_BREAK } from "../../engine/def/tunebreak.js";
import { EMERALD_OF_GENESIS, OVERTURE } from "../../weapons/standard.js";
import { HERON_MAINSLOT, MOONLIT_CLOUDS_5PC, HERON } from "../../echoes/jinzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { FEATHER_EDGE, LUMINGLOSS } from "../../weapons/battlepass.js";
import { timed } from "../timed.js";
import FRAMES from "../../../import/1402.json" with { type: "json" };

function yangyangAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Aero, scaling: Scaling.Atk, ...def });
}

const Intro = yangyangAction("Cerulean Song", timed(FRAMES["1402601 AM_SkillQte"],
  { cast: Cast.Intro, endPosition: Position.Midair }));
const Outro = yangyangAction("Whispering Breeze", { cast: Cast.Outro, totalFrames: 0,
  updateBuffs: () => queueQTE(WHISPERING_BREEZE)
});

const BA1 = yangyangAction("Feather as Blade 1", timed(FRAMES["1402001 AM_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded }));
const BA2 = yangyangAction("Feather as Blade 2", timed(FRAMES["1402002 AM_Attack02"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA1] }));
const BA3 = yangyangAction("Feather as Blade 3", timed(FRAMES["1402003 AM_Attack03"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA2] }));
const BA4 = yangyangAction("Feather as Blade 4", timed(FRAMES["1402004 AM_Attack04"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA3] }));

const HA = yangyangAction("Feather as Blade", timed(FRAMES["1402100 AM_Skill02"], { cast: Cast.Heavy }));
const DC = yangyangAction("Feather as Blade", timed(FRAMES["1402407 AM_Attack05_limitdodge"], { cast: Cast.DodgeCounter,
  type: Type.Heavy }));
const ZephyrSong = yangyangAction("Zephyr Song", timed(FRAMES["1402007 AM_Attack06"],
  { cast: Cast.Basic, inputPriority: 1, after: [HA, DC], type: Type.Heavy }));
const MA = yangyangAction("Feather as Blade Plunge", timed(FRAMES["1402006 AM_AirAttack_End midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, maxForte1: 2, endPosition: Position.Grounded }));

const STORMY = [
  { hitFrame: 31, mv: 3802, energy: 63, concerto: 204, offtune: 2040 },
  { hitFrame: 39, mv: 3802, energy: 63, concerto: 204, offtune: 2040 },
];
const StormyStrike = yangyangAction("Stormy Strike", { cast: Cast.Heavy, castStamina: -2500,
  endPosition: Position.Midair, inputPriority: 1, minForte1: 3, totalFrames: 48, animPriority: { 0: 2 },
    castPriority: 2,
  node: Node.Forte, bullets: [
    { hitFrame: 15, mv: 1988, energy: 33, concerto: 106, offtune: 1067 },
    { hitFrame: 19, commitFrame: 15, mv: 1988, energy: 33, concerto: 106, offtune: 1067 },
    { hitFrame: 23, commitFrame: 15, mv: 1988, energy: 33, concerto: 106, offtune: 1067 },
    ...STORMY,
  ]});
const StormyDC = yangyangAction("Stormy Strike", { cast: Cast.DodgeCounter, inputPriority: 11,
  minForte1: 3, endPosition: Position.Midair, totalFrames: 64, animPriority: { 0: 8, 7: 2 },
  castPriority: 8, node: Node.Forte, type: Type.Heavy, bullets: [
    { hitFrame: 21, mv: 8707, energy: 136, concerto: 198, offtune: 2000 },
    { hitFrame: 27, commitFrame: 21, mv: 8707, energy: 136, concerto: 198, offtune: 2000 },
    { hitFrame: 47, mv: 3802, energy: 63, concerto: 204, offtune: 2040 },
    { hitFrame: 54, mv: 3802, energy: 63, concerto: 204, offtune: 2040 },
  ]});
const FeatherRelease = yangyangAction("Feather Release", timed([FRAMES["1402304 AM_AirAttack_Start_2"],
  FRAMES["1402304 AM_AirAttack_End_2 midair"]], { cast: Cast.Basic, inputPriority: 1, castPosition: Position.Midair,
  minForte1: 3, endPosition: Position.Grounded, resetForte1: true, node: Node.Forte }));

const Skill = yangyangAction("Zephyr Domain", timed(FRAMES["1402401 AM_Skill01"], { cast: Cast.Skill, cooldown: 60 * 10,
  castForte1: 1 }));

const SPIRAL = { commitFrame: 63, mv: 4658, offtune: 3072 };
const Liberation = yangyangAction("Wind Spirals", timed(FRAMES["1402300 AM_Burst01"], { cast: Cast.Liberation,
  cooldown: 60 * 16, castEnergy: -10000, bullets: [{ hit: 1, ...SPIRAL }, { hit: 2, ...SPIRAL }, { hit: 3, ...SPIRAL },
  { hit: 4, ...SPIRAL }, { hit: 5, ...SPIRAL }, { hit: 6, ...SPIRAL }, { hit: 7, ...SPIRAL }, { hit: 8, ...SPIRAL },
  { hit: 9, ...SPIRAL }, { hit: 10, ...SPIRAL }, { hit: 11, ...SPIRAL }, { hit: 12, ...SPIRAL }] }));

const LAZULINE_MERCY = new Buff({
  name: "Inherent: Lazuline Mercy",
  duration: 60 * 8,
  stats: [[Stat.DmgBonus, 8, Attribute.Aero]],
});
const YY_INHERENT_1 = new Inherent({
  name: "Inherent: Lazuline Mercy",
  grants: [{ on: onAction(Intro), buff: LAZULINE_MERCY }],
});
const YY_INHERENT_2 = new Inherent({
  name: "Inherent: Compassion",
  updateBuffs: () => { if (runningAction(FeatherRelease)) addStamina(3000); },
});

const WHISPERING_BREEZE = new Buff({
  name: "Yangyang: Outro",
  duration: 60 * 5,
  tick: { every: 60, fire: () => addGain({ energy: 400 }) },
});

const S1_AERO = new Buff({
  name: "Yangyang S1: Sapphire Skies, Soaring Sparrows",
  duration: 60 * 8,
  stats: [[Stat.DmgBonus, 15, Attribute.Aero]],
});
const S2_COOLDOWN = new Buff({ name: "Yangyang S2: cooldown", duration: 60 * 20 });
const S6_TEAM_ATK = new Buff({
  name: "Yangyang S6: A Tribute to Life's Sweet Hymn",
  duration: 60 * 20,
  stats: [[Stat.BonusAtk, 20]],
});

const YY_S1 = new Sequence({
  name: "Yangyang S1: Sapphire Skies, Soaring Sparrows",
  grants: [{ on: onAction(Intro), buff: S1_AERO }],
});

const YY_S2 = new Sequence({
  name: "Yangyang S2: Nesting Twigs, in Beaks They Harrow",
  updateDebuffs: () => {
    if (!isType(Type.Heavy) || isHeld(S2_COOLDOWN)) return;
    addGain({ energy: 1000 });
    applyCurrent(S2_COOLDOWN, 1);
  },
});

const YY_S3 = new Sequence({
  name: "Yangyang S3: Nature Sings in Symphony",
  stats: [[Stat.DmgBonus, 40, Type.Skill]],
});

const YY_S4 = new Sequence({
  name: "Yangyang S4: Close Your Eyes and Listen in",
  applyStats: () => { if (runningAction(FeatherRelease)) addStat(Stat.DmgBonus, 95); },
});

const YY_S5 = new Sequence({
  name: "Yangyang S5: Winds Whisper in Harmony",
  applyStats: () => { if (runningAction(Liberation)) addStat(Stat.DmgBonus, 85); },
});

const YY_S6 = new Sequence({
  name: "Yangyang S6: A Tribute to Life's Sweet Hymn",
  grants: [{ on: onAction(FeatherRelease), buff: S6_TEAM_ATK, to: BuffTarget.Team }],
});

const YANGYANG_TALENTS = new Talent({
  name: "Yangyang: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.DmgBonus, 12, Attribute.Aero]],
});

const YANGYANG_RESONATOR = new Resonator({
  id: 1402,
  body: Body.FemaleM,
  release: 1.0,
  name: "Yangyang",
  talent: YANGYANG_TALENTS,
  inherent1: YY_INHERENT_1,
  inherent2: YY_INHERENT_2,
  element: Attribute.Aero,
  weapon: WeaponType.Sword,
  color: "#4e82d9",
  actions: [Intro, Outro, BA1, BA2, BA3, BA3.onInput(Input.SwapIn, timed(FRAMES["1402003 AM_Attack03"],
    { castPosition: Position.Grounded })), BA4, HA, DC,
    ZephyrSong, MA, MA.swapIn(), StormyStrike, StormyDC,
    FeatherRelease, FeatherRelease.swapIn(), Skill, Liberation, tuneBreak(89, 89, [0, 90], [0, 70], SWORD_BREAK)],
  maxEnergy: 10000,
  maxForte1: 3,
  tier: Rarity.FreeS6,

  stats: [[Stat.BaseHp, 10200], [Stat.BaseAtk, 250], [Stat.BaseDef, 1099.998]],
});

const HA12 = new ActionGroup([HA, ZephyrSong], "Feather as Blade + Zephyr Song");

const YY_ROTATION = new Rotation([
  SWAPIN,
  HA12,
  Liberation,
  HA12,
  Skill.commit(0, JUMP), FeatherRelease,
  HERON.insta(), Outro,

  Intro, MA,
  Liberation, BA1,
  HA12,
  Skill.commit(0, JUMP), FeatherRelease,
  HERON.insta(), Outro,
]);

export const YANGYANG = new Loadout({
  id: 14021,
  resonator: YANGYANG_RESONATOR,
  weapons: [EMERALD_OF_GENESIS, OVERTURE, LUMINGLOSS, FEATHER_EDGE],
  echoes: new Echoes({
    sets: [new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Aero3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Liberation, Substat.FlatAtk,
      Substat.Basic),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Liberation, Substat.FlatAtk,
      Substat.Basic, Substat.Skill),
  }),
  rotation: YY_ROTATION,
  sequences: [YY_S1, YY_S2, YY_S3, YY_S4, YY_S5, YY_S6],
});
