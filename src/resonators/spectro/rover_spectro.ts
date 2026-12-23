import { Rarity, Stat, EnemyStat, Attribute, WeaponType, Type, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Debuff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { casting, onAction, runningAction, queue, currentMember, applyCurrent, applyEnemy, revokeCurrent, revokeEnemy, isHeld, addStat, addEnemyStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { Action, ActionGroup, Cooldown, SWAP } from "../../engine/def/action.js";
import { START, SWAPIN } from "../../engine/def/markers.js";
import { pickInput } from "../../engine/play/inputs.js";
import { tuneBreak, SWORD_BREAK } from "../../engine/def/tunebreak.js";
import { SPECTRO_FRAZZLE, SHIMMER, HEALS } from "../../engine/def/status.js";
import { EMERALD_OF_GENESIS } from "../../weapons/standard.js";
import { BLAZING_BRILLIANCE, RED_SPRING } from "../../weapons/sword.js";
import { LUMINGLOSS, FEATHER_EDGE } from "../../weapons/battlepass.js";
import { REJUV_5PC, HERON_MAINSLOT, MOONLIT_CLOUDS_5PC, FALLACY, HERON, FALLACY_MAINSLOT } from "../../echoes/jinzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { timed } from "../timed.js";
import FRAMES from "../../../import/1502.json" with { type: "json" };

const RESONANCE_READY = new Buff({ name: "Spectro Rover: Heavy Attack Resonance Ready" });
const AFTERTUNE_READY = new Buff({ name: "Spectro Rover: Heavy Attack Aftertune Ready" });
const ECHOES_READY = new Buff({ name: "Spectro Rover: Resonating Echoes Ready" });

function roverAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Spectro, scaling: Scaling.Atk, ...def });
}

const BA1 = roverAction("Vibration Manifestation 1", timed(FRAMES["1502001 AM_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded }));
const BA2 = roverAction("Vibration Manifestation 2", timed(FRAMES["1502002 AM_Attack02"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA1] }));
const BA3 = roverAction("Vibration Manifestation 3", timed(FRAMES["1502003 AM_Attack03"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA2], updateBuffs: () => applyCurrent(RESONANCE_READY, 1) }));
const BA4 = roverAction("Vibration Manifestation 4", timed(FRAMES["1502004 AM_Attack04"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA3] }));
const MA = roverAction("Vibration Manifestation Plunge", timed(FRAMES["1502009 AM_AirAttack_End midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, endPosition: Position.Grounded }));
const DC = roverAction("Vibration Manifestation", timed(FRAMES["1502007 AM_LimitAttack_01"], { cast: Cast.DodgeCounter,
  bullets: [{ hit: 1, updateDebuffs: () => applyCurrent(AFTERTUNE_READY, 1) }] }));

const HA1 = roverAction("Vibration Manifestation", timed(FRAMES["1502008 AM_Attack09"],
  { cast: Cast.Heavy, updateBuffs: () => applyCurrent(RESONANCE_READY, 1) }));
const HA2 = roverAction("Resonance", timed(FRAMES["1502006 AM_Attack_EX01"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA3, HA1], holds: RESONANCE_READY, updateBuffs: () => revokeCurrent(RESONANCE_READY), type: Type.Heavy,
  bullets: [{ hit: 1, updateDebuffs: () => applyCurrent(AFTERTUNE_READY, 1) }] }));
const HA3 = roverAction("Aftertune", timed(FRAMES["1502016 AM_Attack_EX02 Debuff"],
  { cast: Cast.Basic, inputPriority: 1,
  after: [HA2, DC], holds: AFTERTUNE_READY, updateBuffs: () => revokeCurrent(AFTERTUNE_READY), type: Type.Heavy }));
const HA123 = new ActionGroup([HA1, HA2, HA3], "Attack + Resonance + Aftertune");

const SKILL_CD = new Cooldown({ frames: 60 * 6 });
const Skill = roverAction("Resonating Slashes", timed(FRAMES["1502100 AM_Skill01"],
  { cast: Cast.Skill, cooldown: SKILL_CD }));
const FSkill1 = roverAction("Resonating Spin", { cast: Cast.Skill, cooldown: SKILL_CD, inputPriority: 1, minForte1: 50,
  updateBuffs: () => applyCurrent(ECHOES_READY, 1), chainFrames: 58, totalFrames: 78, animPriority: { 43: 0 },
    castPriority: 4,
  node: Node.Forte, bullets: [
    {
      hitFrame: 19, mv: 12908, energy: 500, offtune: 10920,
      updateDebuffs: () => {
        applyEnemy(SPECTRO_FRAZZLE, 2);
        applyEnemy(SHIMMER, 1);
        queue(ResonatingWhirl);
      },
    },
    { hitFrame: 31, mv: 12908, energy: 500, offtune: 10920 },
  ], castConcerto: 2000, castForte1: -50
});
const ResonatingWhirl = roverAction("Forte Skill - Resonating Whirl", { node: Node.Forte, type: Type.Skill,
  bullets: [{ hitFrame: 0, mv: 3977, energy: 200 }] });
const FBA = roverAction("Resonating Echoes", timed(FRAMES["1502401 AM_Attack05"], { cast: Cast.Basic, inputPriority: 1,
  after: [FSkill1], holds: ECHOES_READY, updateBuffs: () => revokeCurrent(ECHOES_READY), node: Node.Forte,
  type: Type.Skill }));

const Liberation = roverAction("Echoing Orchestra", timed(FRAMES["1502301 AM_Burst01"], { cast: Cast.Liberation,
    bullets: [{ hit: 1, updateDebuffs: () => {
        applyCurrent(HEALS, 1);
        applyEnemy(SPECTRO_FRAZZLE, 6);
      } }], castEnergy: -12500 }));
const Intro = roverAction("Waveshock", timed(FRAMES["1502501 AM_SkillQte"],
  { cast: Cast.Intro }));
const Outro = roverAction("Instant", { cast: Cast.Outro, totalFrames: 0});

const SPR_INHERENT_1 = new Inherent({
  name: "Inherent: Reticence",
  applyStats: () => { if (runningAction(FBA)) addStat(Stat.DmgBonus, 60); },
});

const SILENT_LISTENER = new Buff({
  name: "Inherent: Silent Listener",
  duration: 60 * 5,
  stats: [[Stat.BonusAtk, 15]],
});
const SPR_INHERENT_2 = new Inherent({
  name: "Inherent: Silent Listener",
  grants: [{ on: onAction(HA2), buff: SILENT_LISTENER }],
});

const S1_CRIT = new Buff({
  name: "Spectro Rover S1: Odyssey of Beginnings",
  duration: 60 * 7,
  stats: [[Stat.CritRate, 15]],
});

const S6_RES_SHRED = new Debuff({
  name: "Spectro Rover S6: Echoes of Wanderlust",
  duration: 60 * 20,
  applyStats: () => addEnemyStat(EnemyStat.ResReduce, 10, Attribute.Spectro),
  afterAction: () => { if (casting(Cast.Intro) && isHeld(ROVER_SPECTRO_RESONATOR)) revokeEnemy(S6_RES_SHRED); },
});

const SPR_S1 = new Sequence({
  name: "Spectro Rover S1: Odyssey of Beginnings",
  updateBuffs: () => {
    if (runningAction(Skill) || runningAction(FSkill1)) applyCurrent(S1_CRIT, 1);
  },
});

const SPR_S2 = new Sequence({
  name: "Spectro Rover S2: Microcosmic Murmurs",
  stats: [[Stat.DmgBonus, 20, Attribute.Spectro]],
});

const SPR_S3 = new Sequence({
  name: "Spectro Rover S3: Visages of Dust",
  stats: [[Stat.ER, 20]],
});

const SPR_S4 = new Sequence({ name: "Spectro Rover S4: Resonating Lamella" });

const SPR_S5 = new Sequence({
  name: "Spectro Rover S5: Temporal Virtuoso",
  stats: [[Stat.DmgBonus, 40, Type.Liberation]],
});

const SPR_S6 = new Sequence({
  name: "Spectro Rover S6: Echoes of Wanderlust",
  afterAction: () => {
    if (runningAction(Skill) || runningAction(FSkill1)) applyEnemy(S6_RES_SHRED, 1);
  },
});

const ROVER_SPECTRO_TALENTS = new Talent({
  name: "Spectro Rover: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.DmgBonus, 12, Attribute.Spectro]],
});

const ROVER_SPECTRO_RESONATOR = new Resonator({
  id: 1501,
  body: Body.FemaleM,
  release: 1.0,
  name: "Spectro Rover",
  altName: "Rover: Spectro",
  talent: ROVER_SPECTRO_TALENTS,
  inherent1: SPR_INHERENT_1,
  inherent2: SPR_INHERENT_2,
  element: Attribute.Spectro,
  weapon: WeaponType.Sword,
  color: "#e8d98f",
  actions: [BA1, BA2, BA2.onInput(Input.SwapIn, { castPosition: Position.Grounded }), BA3, BA4, MA, MA.swapIn(), DC,
    HA1, HA2, HA3, Skill, FSkill1, FBA, Liberation,
    Intro, Outro, tuneBreak(91, 91, [0, 91], [0, 70], SWORD_BREAK)],
  maxEnergy: 12500,
  maxForte1: 100,
  tier: Rarity.FreeS6,

  stats: [[Stat.BaseHp, 11400], [Stat.BaseAtk, 375], [Stat.BaseDef, 1368.8864]],
});

const SPR_ROTATION = new Rotation([
  SWAPIN, BA2, HA123, FSkill1, Liberation,
  HA123, HA123, FSkill1,
  FALLACY, HERON.insta(), Outro,

  Intro, FSkill1, FBA, Liberation,
  HA123, HA123, FSkill1,
  FALLACY, HERON.insta(), Outro,
]);

const OutroOrSwap = new Action("Outro Or Swap Resolver", { cast: Cast.Outro, resolve: () => pickInput(currentMember(),
  Input.SwapOut)! });

const SPR_ROTATION_FAST = new Rotation([
  START, BA2.insta(), Liberation, Skill.insta(SWAP),

  Intro, Liberation, FSkill1.insta(),
  FALLACY, HERON.insta(), OutroOrSwap,
]);


export const ROVER_SPECTRO = new Loadout({
  id: 15011,
  retired: [15012],
  resonator: ROVER_SPECTRO_RESONATOR,
  weapons: [EMERALD_OF_GENESIS, BLAZING_BRILLIANCE, RED_SPRING, LUMINGLOSS, FEATHER_EDGE],
  echoes: new Echoes({
    sets: [
    new EchoLoadout(FALLACY_MAINSLOT, REJUV_5PC),
    new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC),
  ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Spectro3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Liberation, Substat.FlatAtk,
      Substat.Skill),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Liberation, Substat.FlatAtk,
      Substat.Skill, Substat.Heavy),
  }),
    rotation: [SPR_ROTATION, SPR_ROTATION_FAST],
  sequences: [SPR_S1, SPR_S2, SPR_S3, SPR_S4, SPR_S5, SPR_S6],
});
