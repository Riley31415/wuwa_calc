import { Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, BuffTarget, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { coordinatedBuff } from "../../engine/hooks/buffs.js";
import { casting, runningAction, resetCooldown, onCast, runningAnyOf, chainAs, queueQTE, applyCurrent, applyTeam, isHeld, revokeCurrent, stacksOf, setForte1, addGain, addStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { DODGE, SWAP, Action, ActionGroup } from "../../engine/def/action.js";
import { SWAPIN } from "../../engine/def/markers.js";
import { ActionField } from "../../engine/def/field.js";
import { tuneBreak, SWORD_BREAK } from "../../engine/def/tunebreak.js";
import { UNISON, UNISON_BOON, BOON_REACTOR, grantBoon, takeBoon, respondToUnison, unisonOutro, unisonResponse, UNISON_INTRO } from "../../engine/def/unison.js";
import { RED_SPRING, UNSPOKEN_RUE } from "../../weapons/sword.js";
import { EMERALD_OF_GENESIS } from "../../weapons/standard.js";
import { LUMINGLOSS, FEATHER_EDGE } from "../../weapons/battlepass.js";
import { SUHSIN_MAINSLOT, SOULFRAYER_MAINSLOT, SWORN_VIGIL_5PC, SUHSIN, SOULFRAYER } from "../../echoes/mengzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { HERON_MAINSLOT, MOONLIT_CLOUDS_5PC, HERON } from "../../echoes/jinzhou.js";
import { timed } from "../timed.js";
import FRAMES from "../../../import/1312.json" with { type: "json" };

const DEEP_MIND = new Buff({ name: "Suoming: Deep Mind" });
const AWAKENED_MIND = new Buff({ name: "Suoming: Awakened Mind" });
const ENGRAVED_HEART_READY = new Buff({ name: "Suoming: Engraved Heart Ready" });

function suomingAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Electro, scaling: Scaling.Atk, ...def });
}

const BA1 = suomingAction("Furled Canopy 1", timed(FRAMES["1312001 AM_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded, holds: AWAKENED_MIND, lacks: DEEP_MIND }));
const MA = suomingAction("Furled Canopy Plunge", timed(FRAMES["1312007 AM_AirAttack_End midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, endPosition: Position.Grounded }));
const DC = suomingAction("Furled Canopy", timed(FRAMES["1312004 AM_Attack02"], { cast: Cast.DodgeCounter,
  holds: AWAKENED_MIND }));
const UDC = suomingAction("Unfurled Canopy", timed(FRAMES["1312015 AM_Attack_II_02"], { cast: Cast.DodgeCounter,
  holds: DEEP_MIND }));

const RiftCleaver = suomingAction("Furled Canopy: Rift Cleaver", timed(FRAMES["1312005 AM_Skill_02"],
    { cast: Cast.Skill, lacks: ENGRAVED_HEART_READY, cooldown: 60 * 8, updateBuffs: () => {
    if (!isHeld(UNISON)) return;
    addGain({ concerto: -2000 });
    setForte1(0);
    revokeCurrent(UNISON);
    if (isHeld(BOON_RESPONSE)) takeBoon();
    revokeCurrent(BOON_RESPONSE);
    if (!isHeld(ALIGNED_SEALS)) applyCurrent(SEAL_MASTER, 1);
  } }));
const BA2 = suomingAction("Furled Canopy 2", timed(FRAMES["1312002 AM_Attack02"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA1, RiftCleaver], holds: AWAKENED_MIND }));
const CrimsonGleamParry = suomingAction("Unfurled Canopy: Crimson Gleam", timed(FRAMES["1312053 AM_AttackGP"],
  { cast: Cast.Skill, after: [RiftCleaver] }));
const BA3 = suomingAction("Furled Canopy 3", timed(FRAMES["1312003 AM_Attack03"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA2, DC, CrimsonGleamParry], holds: AWAKENED_MIND }));

const Liberation = suomingAction("Umbral Canopy: Miasma Lock", timed(FRAMES["1312050 AM_Burst01"],
    { cast: Cast.Liberation, holds: DEEP_MIND, cooldown: 60 * 25, updateBuffs: () => {
  applyCurrent(UNISON, 1);
} }));
const BLIGHT_RAIN_FIELD = new ActionField("Suoming: Blight Rain, Miasmic Thunder");
const ThunderCrest = suomingAction("Liberation - Blight Rain, Miasmic Thunder", {
  type: Type.Liberation, // No Subtype.Coordinated: the game data does not mark it as coordinated damage
  bullets: [{ hitFrame: 3, commitFrame: 0, mv: 5965 }], field: BLIGHT_RAIN_FIELD,
});

const INTRO_FURLED = timed(FRAMES["1312040 AM_Skill_01_QTE"], { cast: Cast.Intro, resetForte1: true, type: Type.Basic,
  castConcerto: 1000, castForte1: 0 });
const IntroFlashRift = suomingAction("Furled Canopy: Flash Rift", { lacks: DEEP_MIND, endPosition: Position.Grounded,
    ...INTRO_FURLED, updateBuffs: () => {
  applyCurrent(DEEP_MIND, 1);
  revokeCurrent(AWAKENED_MIND);
  resetCooldown(RiftCleaver);
} });
const IntroSealedDelusion = suomingAction("Furled Canopy: Sealed Delusion (Unison)",
    { inputPriority: 1, holds: UNISON_INTRO, lacks: DEEP_MIND, endPosition: Position.Grounded, ...INTRO_FURLED,
    updateBuffs: () => {
  respondToUnison();
  applyCurrent(DEEP_MIND, 1);
  revokeCurrent(AWAKENED_MIND);
  resetCooldown(RiftCleaver);
} });

const INTRO_UNFURLED = timed(FRAMES["1312040 AM_Attack_III_01_QTE"], { cast: Cast.Intro, type: Type.Basic,
  castConcerto: 1000 });
const IntroThunderRending = suomingAction("Unfurled Canopy: Thunder Rending", { holds: DEEP_MIND, ...INTRO_UNFURLED });
const IntroWhirlingThunder = suomingAction("Unfurled Canopy: Whirling Thunder (Unison)",
  { inputPriority: 1, holds: [DEEP_MIND, UNISON_INTRO], ...INTRO_UNFURLED, updateBuffs: respondToUnison });

const INTROS = new Set<Action>([IntroFlashRift, IntroThunderRending, IntroSealedDelusion, IntroWhirlingThunder]);

const SealedDelusion = suomingAction("Furled Canopy: Sealed Delusion", timed(FRAMES["1312010 AM_Skill_01"],
    { cast: Cast.Skill, inputPriority: 1, minForte1: 800, holds: AWAKENED_MIND, node: Node.Forte, type: Type.Basic,
    updateBuffs: () => {
    applyCurrent(DEEP_MIND, 1);
    revokeCurrent(AWAKENED_MIND);
    resetCooldown(RiftCleaver);
  } }));
const UnforsakenMind = suomingAction("Unfurled Canopy: Unforsaken Mind", timed(FRAMES["1312030 AM_Skill_01_SP"],
    { cast: Cast.Skill, inputPriority: 1, minForte1: 800, holds: DEEP_MIND, lacks: ENGRAVED_HEART_READY,
    node: Node.Forte, type: Type.Basic, afterAction: () => {
    applyCurrent(ENGRAVED_HEART_READY, 1);
  } }));
const EngravedHeart = suomingAction("Umbral Canopy: Engraved Heart", timed([FRAMES["1312031 AM_Attack_01_SP_Start"],
    FRAMES["1312031 AM_Attack_01_SP_Loop_L"], FRAMES["1312031 AM_Attack_01_SP_End"]],
    { cast: Cast.Basic, input: [Input.SkillHold, Input.Skill, Input.BasicHold, Input.Basic], inputPriority: 2,
    holds: ENGRAVED_HEART_READY, node: Node.Forte, updateBuffs: () => {
    revokeCurrent(DEEP_MIND);
    revokeCurrent(ENGRAVED_HEART_READY);
  }, afterAction: () => applyCurrent(AWAKENED_MIND, 1) }));

const Outro = suomingAction("Canopy Rumble", { cast: Cast.Outro, totalFrames: 0,
  updateBuffs: () => {
    queueQTE(CANOPY_RUMBLE);
    queueQTE(CANOPY_RUMBLE_SKILL);
    if (isHeld(UNISON)) {
      applyCurrent(ALIGNED_SEALS, 1); revokeCurrent(SEAL_MASTER);
      applyTeam(BLIGHT_RAIN, BLIGHT_RAIN.maxStacks);
    }
    if (isHeld(ALIGNED_SEALS)) queueQTE(ALIGNED_SEALS_HANDOFF);
  }
});
const OutroUnison = unisonOutro(Outro);

const RAIN_SOAKED_COVENANT = new Buff({
  name: "Suoming: Rain-Soaked Covenant",
  duration: 60 * 15,
  lostOnSwap: true,
  stats: [[Stat.DmgBonus, 50, Attribute.Electro]],
});
const RAIN_SOAKED_INHERENT = new Inherent({
  name: "Inherent: Rain-Soaked Covenant",
  grants: [{ on: () => runningAnyOf(INTROS), buff: RAIN_SOAKED_COVENANT }],
  updateBuffs: () => {
    if (runningAction(IntroSealedDelusion) || runningAction(IntroWhirlingThunder)) addGain({ concerto: 1000 });
  },
});
const SEAL_MASTER = new Buff({
  name: "Suoming: Seal Master",
  duration: 60 * 12,
  updateBuffs: () => {
    if (isHeld(UNISON) && casting(Cast.Liberation)) revokeCurrent(SEAL_MASTER);
    else if (runningAnyOf(SEAL_MASTER_STAGES)) addGain({ concerto: 500 });
    if (runningAction(UBA4)) chainAs(UBA1);
  },
  applyStats: () => {
    addStat(Stat.CritDmg, 100);
    if (!runningAnyOf(SEAL_MASTER_STAGES)) return;
    addStat(Stat.MulMv, 100);
    addStat(Stat.OfftuneMult, 40);
  },
  lostOnSwap: true,
});

const ALIGNED_SEALS = new Buff({ name: "Suoming: Aligned Seals", duration: 60 * 30 });
const SUNKEN_SEAL = new Inherent({ name: "Inherent: Sunken Seal, Forged Lock" });

const CANOPY_RUMBLE = new Buff({
  name: "Suoming: Outro",
  duration: 60 * 8,
  lostOnSwap: true,
  stats: [[Stat.Amp, 20, Attribute.Electro]],
});
const CANOPY_RUMBLE_SKILL = new Buff({
  name: "Suoming: Outro (skill)", lostOnSwap: true, duration: 60 * 8,
  stats: [[Stat.Amp, 25, Type.Skill]], when: () => stacksOf(UNISON_BOON) > 0,
});

const ALIGNED_SEALS_HANDOFF = new Buff({
  name: "Suoming: Outro (aligned)",
  duration: 60 * 8,
  lostOnSwap: true,
  applyStats: () => addStat(Stat.DmgBonus, 30 + Math.min(40, 20 * stacksOf(UNISON_BOON)), Attribute.Electro),
});

// Six Thunder Crests over the 8s window, hence one every 4/3s
const BLIGHT_RAIN = coordinatedBuff("Suoming: Blight Rain, Miasmic Thunder", 8, () => SUOMING_RESONATOR, ThunderCrest,
  { every: 4 / 3 });

const BOON_RESPONSE = new Buff({});

const SM_S1 = new Sequence({
  name: "Suoming S1: Into the Blight Rain",
  applyStats: () => { if (runningAnyOf(INTROS)) addStat(Stat.MulMv, 60); },
});

const BREAKING_THUNDER_HANDOFF = new Buff({
  name: "Suoming S2: Outro",
  duration: 60 * 30,
  lostOnSwap: true,
  applyStats: () => addStat(Stat.CritDmg, 10 + Math.min(24, 6 * stacksOf(UNISON_BOON))),
});
const SM_S2 = new Sequence({
  name: "Suoming S2: Breaking Thunder, Slaying Evil",
  stats: [[Stat.CritDmg, 40]],
  grants: [{ on: onCast(Cast.Outro), buff: BREAKING_THUNDER_HANDOFF, to: BuffTarget.Next }],
});

const LONE_CANOPY = new Buff({
  name: "Suoming S3: Lone Canopy, Solitary Road",
  duration: 60 * 25,
  stats: [[Stat.Amp, 30, Type.Basic]],
});
const SM_S3 = new Sequence({
  name: "Suoming S3: Lone Canopy, Solitary Road",
  updateBuffs: () => {
    if (runningAction(IntroFlashRift) || runningAction(IntroThunderRending)) grantBoon(BOON_RESPONSE);
    if (casting(Cast.Liberation)) applyCurrent(LONE_CANOPY, 1);
  },
});

const SM_S4 = new Sequence({
  name: "Suoming S4: Covenant Borne Upon the Heart",
  stats: [[Stat.BonusAtk, 20]],
});

const SM_S5 = new Sequence({
  name: "Suoming S5: Seal Deep, Never Forgotten",
  applyStats: () => { if (runningAction(Liberation)) addStat(Stat.MulMv, 40); },
});

const NINE_SHADOWS = new Buff({
  name: "Suoming S6: Nine Shadows at Her Side",
  applyStats: () => addStat(Stat.UniqueAmp2, 1.5 * stacksOf(UNISON_BOON)),
});
const SM_S6 = new Sequence({
  name: "Suoming S6: Nine Shadows at Her Side",
  combatStart: () => applyTeam(NINE_SHADOWS, 1),
  applyStats: () => {
    if (runningAction(EngravedHeart)) addStat(Stat.MulMv, 50);
    if (isHeld(SEAL_MASTER)) addStat(Stat.CritDmg, 200);
  },
});

const SM_SEQUENCES = [SM_S1, SM_S2, SM_S3, SM_S4, SM_S5, SM_S6];

const SUOMING_TALENTS = new Talent({
  name: "Suoming: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.CritRate, 8]],
});

const BA12 = new ActionGroup([BA1, BA2]);

const SM_ECHOES = [
  new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC),
  new EchoLoadout(SUHSIN_MAINSLOT, SWORN_VIGIL_5PC),
  new EchoLoadout(SOULFRAYER_MAINSLOT, SWORN_VIGIL_5PC),
];

const UBA1 = suomingAction("Unfurled Canopy 1", timed(FRAMES["1312011 AM_Attack_II_01"],
  { cast: Cast.Basic, castPosition: Position.Grounded, holds: DEEP_MIND, lacks: ENGRAVED_HEART_READY }));
const UBA2 = suomingAction("Unfurled Canopy 2", timed(FRAMES["1312012 AM_Attack_II_02"],
  { cast: Cast.Basic, inputPriority: 1, after: [UBA1], holds: DEEP_MIND }));
const UBA3 = suomingAction("Unfurled Canopy 3", timed(FRAMES["1312013 AM_Attack_II_03"],
  { cast: Cast.Basic, inputPriority: 1, after: [UBA2, RiftCleaver, UDC], holds: DEEP_MIND }));
const UBA4 = suomingAction("Unfurled Canopy 4", timed(FRAMES["1312014 AM_Attack_II_04"],
  { cast: Cast.Basic, inputPriority: 1, after: [UBA3, CrimsonGleamParry], holds: DEEP_MIND }));
const UHA1 = suomingAction("Unfurled Canopy: Whirling Thunder 1", timed(FRAMES["1312021 AM_Attack_III_01"],
  { cast: Cast.Basic, input: Input.BasicHold, inputPriority: 1, after: [UBA2, UDC], holds: DEEP_MIND,
  lacks: ENGRAVED_HEART_READY }));
const UHA2 = suomingAction("Unfurled Canopy: Whirling Thunder 2", timed(FRAMES["1312022 AM_Attack_III_02"],
  { cast: Cast.Basic, input: Input.BasicHold, inputPriority: 1, after: [UHA1, IntroThunderRending,
  IntroWhirlingThunder], holds: DEEP_MIND, lacks: ENGRAVED_HEART_READY }));

const SEAL_MASTER_STAGES = new Set<Action>([UBA1, UBA2, UBA3, UBA4, UHA1, UHA2]);

export const SUOMING_RESONATOR = new Resonator({
  id: 1312,
  body: Body.FemaleS,
  release: 3.75,
  name: "Suoming",
  stats: [[Stat.BaseHp, 10300], [Stat.BaseAtk, 462.5], [Stat.BaseDef, 1112.2202]],
  talent: SUOMING_TALENTS,
  inherent1: RAIN_SOAKED_INHERENT,
  inherent2: SUNKEN_SEAL,
  element: Attribute.Electro,
  weapon: WeaponType.Sword,
  color: "#ea5d64",
  actions: [BA1, BA1.swapIn(), BA2, BA3, MA, MA.swapIn(), DC, UBA1, UBA1.onInput(Input.SwapIn,
    timed(FRAMES["1312011 AM_Attack_II_01"], { castPosition: Position.Grounded, holds: DEEP_MIND })), UBA2, UBA3, UBA4,
      UHA1, UHA2, UDC,
    RiftCleaver, CrimsonGleamParry, Liberation, IntroFlashRift, IntroSealedDelusion, IntroThunderRending,
    IntroWhirlingThunder, SealedDelusion, UnforsakenMind, EngravedHeart, Outro, OutroUnison, tuneBreak(90, 92, [0, 91],
    [0, 70], SWORD_BREAK)],
  maxEnergy: 12500,
  maxForte1: 800,
  updateBuffs: () => {
    if (unisonResponse()) grantBoon(BOON_RESPONSE);
  },
  combatStart: () => {
    applyCurrent(BOON_REACTOR, 1);
    applyCurrent(AWAKENED_MIND, 1);
  },
});

const UBA12UHA12 = new ActionGroup([UBA1, UBA2, UHA1, UHA2], "Unfurled Canopy 12 + Whirling Thunder 12");
const UBA12UHA1 = new ActionGroup([UBA1, UBA2, UHA1], "Unfurled Canopy 12 + Whirling Thunder 1");
const UBA234 = new ActionGroup([UBA2, UBA3, UBA4]);
const UBA34 = new ActionGroup([UBA3, UBA4]);
const UBA12 = new ActionGroup([UBA1, UBA2]);
const UBA1234 = new ActionGroup([UBA1, UBA2, UBA3, UBA4]);
const UBA123 = new ActionGroup([UBA1, UBA2, UBA3]);

const SM_ROTATION = new Rotation([
 
  SWAPIN, BA12.commit(0, DODGE), BA12.commit(0, DODGE), BA1.commit(0, DODGE), BA1, SealedDelusion,

  IntroFlashRift.previsit(), IntroSealedDelusion.previsit(), 
  IntroThunderRending.previsit(),IntroWhirlingThunder.previsit(),
  Liberation, OutroUnison,

  IntroFlashRift, IntroSealedDelusion, IntroThunderRending, IntroWhirlingThunder,
  UHA2.commit(0, DODGE), UBA12,
  UnforsakenMind, EngravedHeart, HERON.insta(), SUHSIN, SOULFRAYER, Outro,
]);

const SM_ROTATION_MDPS = new Rotation([
  //IntroThunderRending.insta(), IntroWhirlingThunder.insta(),

  IntroFlashRift, IntroSealedDelusion,
  Liberation,
  RiftCleaver.commit(0, DODGE),
  UBA12UHA12.commit(0, DODGE),
  //UBA12UHA12,
  UBA12UHA1.hit(4, DODGE), UBA1,
  UnforsakenMind, EngravedHeart, SUHSIN,
  Outro,
]);

const SM_ROTATION_MDPS_DOUBLE = new Rotation([
  IntroFlashRift.previsit(), IntroSealedDelusion.previsit(), 
  UBA12.insta(), SWAP,

  IntroThunderRending.previsit(), IntroWhirlingThunder.previsit(), 
  UHA2.insta(), SWAP,

  IntroThunderRending, IntroWhirlingThunder,
  Liberation,
  RiftCleaver.commit(0, DODGE),
  UBA12UHA12.commit(0, DODGE),
  UBA12UHA12,
  UnforsakenMind, EngravedHeart, BA1, 
  Outro,
]);

export const SUOMING = new Loadout({
  id: 13121,
  resonator: SUOMING_RESONATOR,
  weapons: [UNSPOKEN_RUE, EMERALD_OF_GENESIS, RED_SPRING, FEATHER_EDGE],
  echoes: new Echoes({
    sets: SM_ECHOES,
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Electro3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Liberation, Substat.Skill),
  }),
  sequences: SM_SEQUENCES,
  rotation: SM_ROTATION,
});

export const SUOMING_MDPS = new Loadout({
  id: 13122,
  retired: [13124],
  resonator: SUOMING_RESONATOR,
  weapons: [UNSPOKEN_RUE, EMERALD_OF_GENESIS, RED_SPRING, LUMINGLOSS],
  echoes: new Echoes({
    sets: [new EchoLoadout(SUHSIN_MAINSLOT, SWORN_VIGIL_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Electro3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Liberation, Substat.Skill),
  }),
  sequences: SM_SEQUENCES,
  rotation: [SM_ROTATION_MDPS, SM_ROTATION_MDPS_DOUBLE],
});
