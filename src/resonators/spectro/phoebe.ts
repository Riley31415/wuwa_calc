import { Stat, EnemyStat, Attribute, WeaponType, Type, Subtype, Cast, Node, Scaling, BuffTarget, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Debuff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { currentTeam, onAction, runningAction, queue, applyCurrent, applyEnemy, applyTeam, isHeld, revokeCurrent, stacksOfEnemy, forte2, addStat, addEnemyStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { DODGE, Action, ActionGroup } from "../../engine/def/action.js";
import { SWAPIN } from "../../engine/def/markers.js";
import { FRAZZLE_SLOWED, SPECTRO_FRAZZLE } from "../../engine/def/status.js";
import { LUMINOUS_HYMN, STRINGMASTER } from "../../weapons/rectifier.js";
import { NEW_STD_RECTIFIER, COSMIC_RIPPLES, OCEANS_GIFT } from "../../weapons/standard.js";
import { AUGMENT, RADIANT_DAWN } from "../../weapons/battlepass.js";
import { ETERNAL_RADIANCE_5PC, CAPITANEUS_MAINSLOT, CAPITANEUS } from "../../echoes/rinascita.js";
import { HERON_MAINSLOT, MOONLIT_CLOUDS_5PC, HERON } from "../../echoes/jinzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { timedAs } from "../timed.js";
import FRAMES from "../../../import/1506.json" with { type: "json" };

const timed = timedAs({ forte1: null });

const ABSOLUTION = new Buff({ name: "Phoebe: Absolution" });
const CONFESSION = new Buff({ name: "Phoebe: Confession" });

const RING_OF_MIRRORS = new Buff({ name: "Phoebe: Ring of Mirrors", duration: 60 * 30 });

const STARFLASH_READY = new Buff({ name: "Phoebe: Starflash Ready" });
function readyStarflash(): void {
  if (forte2() > 0) applyCurrent(STARFLASH_READY, 1);
}

function phoebeAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Spectro, scaling: Scaling.Atk, ...def });
}

const BA1 = phoebeAction("O Come Divine Light 1", timed(FRAMES["1506001 AM_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded, lacks: RING_OF_MIRRORS }));
const BA2 = phoebeAction("O Come Divine Light 2", timed(FRAMES["1506002 AM_Attack02"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA1] }));
const BA3 = phoebeAction("O Come Divine Light 3", timed(FRAMES["1506003 AM_Attack03"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA2], updateBuffs: () => readyStarflash() }));
const DC = phoebeAction("O Come Divine Light", timed(FRAMES["1506031 AM_Move_Attack"], { cast: Cast.DodgeCounter,
  updateBuffs: () => readyStarflash() }));
const MA = phoebeAction("O Come Divine Light", timed(FRAMES["1506020 AM_AirAttack_End midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, endPosition: Position.Grounded }));
const HA = phoebeAction("O Come Divine Light", timed(FRAMES["1506011 AM_Attack_Hold"],
  { cast: Cast.Heavy, minForte2: 1, lacks: STARFLASH_READY }));

const CBA1 = phoebeAction("Chamuel's Star 1", timed(FRAMES["1506004 AM_Attack01Ex"],
  { cast: Cast.Basic, castPosition: Position.Grounded, holds: RING_OF_MIRRORS }));
const CBA2 = phoebeAction("Chamuel's Star 2", timed(FRAMES["1506005 AM_Attack02Ex"],
  { cast: Cast.Basic, inputPriority: 1, after: [CBA1], holds: RING_OF_MIRRORS }));
const CBA3 = phoebeAction("Chamuel's Star 3", timed(FRAMES["1506006 AM_Attack03Ex"],
  { cast: Cast.Basic, inputPriority: 1, after: [CBA2], holds: RING_OF_MIRRORS, updateBuffs: () => readyStarflash() }));
const CDC = phoebeAction("Chamuel's Star", timed(FRAMES["1506032 AM_Move_AttackEx"], { cast: Cast.DodgeCounter,
  holds: RING_OF_MIRRORS, updateBuffs: () => readyStarflash() }));
const CBA123 = new ActionGroup([CBA1, CBA2, CBA3]);

const Skill = phoebeAction("To Where Light Shines", timed(FRAMES["1506101 AM_Skill01"],
  { cast: Cast.Skill, updateBuffs: () => applyCurrent(RING_OF_MIRRORS, 1) }));
const SkillTeleport = phoebeAction("To Where Light Shines (Teleport)", timed(FRAMES["1506102 AM_Skill05"],
  { cast: Cast.Skill, inputPriority: 1, after: [Skill], holds: RING_OF_MIRRORS, cooldown: 42 }));
const Refracted = phoebeAction("Skill - Ring of Mirrors: Refracted Holy Light", {
  totalFrames: 18,
  node: Node.Skill, type: Type.Basic, bullets: [{ hitFrame: 6, mv: 1492 }, { hitFrame: 18, mv: 1492 }],
});

const HeavyAbs = phoebeAction("Absolution Litany", timed(FRAMES["1506501 AM_Mode1"],
  { cast: Cast.Heavy, node: Node.Forte, bullets: [{ hit: 1, updateDebuffs: () => applyEnemy(SPECTRO_FRAZZLE, 1) }],
      maxForte2: 0, updateBuffs: () => {
    revokeCurrent(CONFESSION);
    applyCurrent(ABSOLUTION, 1);
  } }));
const SkillConf = phoebeAction("Utter Confession", timed(FRAMES["1506502 AM_Mode2"],
  { cast: Cast.Skill, node: Node.Forte, bullets: [{ hit: 1, updateDebuffs: () => applyEnemy(SPECTRO_FRAZZLE, 1) }],
      input: Input.SkillHold, maxForte2: 0, updateBuffs: () => {
    revokeCurrent(ABSOLUTION);
    applyCurrent(CONFESSION, 1);
  } }));

const FHA = phoebeAction("Starflash", timed(FRAMES["1506012 AM_Attack_HoldEx1"], { cast: Cast.Heavy, node: Node.Forte,
  castForte2: -30, holds: STARFLASH_READY, minForte2: 1, updateBuffs: () => revokeCurrent(STARFLASH_READY) }));
const FHA_ABS = FHA.variant("Starflash (Absolution)", { castStamina: -2500, inputPriority: 2,
  castPriority: 3,
  holds: [ABSOLUTION, STARFLASH_READY], minForte2: 1,
  castForte2: -15,
  applyStats: () => {
    if (stacksOfEnemy(SPECTRO_FRAZZLE) > 0) addStat(Stat.Amp, 256);
  },
});
const Starflash = new Action("Starflash Resolver", { resolve: () => {
  if (isHeld(ABSOLUTION)) return FHA_ABS;
  if (!isHeld(CONFESSION)) return FHA;
  return isHeld(PHOEBE_S3) ? FHA_S3 : FHA_CONF;
} });
const StarflashFreeAbs = FHA_ABS.variant("Forte Heavy - Starflash (Ring of Mirrors, Absolution)", {
  cast: Cast.None, type: Type.Heavy, castForte2: 0, input: undefined, updateBuffs: undefined,
});

const dawn = (frames: typeof FRAMES["1506200 AM_Burst"], s1 = {}) => timed(frames, { cast: Cast.Liberation,
  castPosition: Position.Grounded, bullets: [{ hit: 1, ...s1, updateDebuffs: () => {
    if (!isHeld(CONFESSION)) return;
    applyEnemy(SPECTRO_FRAZZLE, isHeld(PHOEBE_S1) ? currentTeam().enemyMax(SPECTRO_FRAZZLE) : 8);
  } }] });
const DAWN = FRAMES["1506200 AM_Burst"], DAWN_ABSOLUTION = FRAMES["1506200 AM_Burst 65bec1d9"];
const LibPlain = phoebeAction("Dawn of Enlightenment", dawn(DAWN));
const Liberation = new Action("Liberation Resolver", {
  cast: Cast.Liberation,
  resolve: () => {
    if (isHeld(ABSOLUTION)) return isHeld(PHOEBE_S1) ? LibAbsolutionS1 : LibAbsolution;
    if (!isHeld(CONFESSION)) return LibPlain;
    return isHeld(PHOEBE_S1) ? LibConfessionS1 : LibConfession;
  },
});

const Intro = phoebeAction("Golden Grace", timed(FRAMES["1506300 AM_SkillQte"],
  { cast: Cast.Intro }));

const Outro = phoebeAction("Attentive Heart", timed(FRAMES["1506400 AM_ExitSkill"],
  { cast: Cast.Outro, type: Type.Outro, applyStats: () => {
    if (isHeld(ABSOLUTION)) addStat(Stat.MulMv, 255);
    if (isHeld(PHOEBE_S2) && isHeld(ABSOLUTION) && stacksOfEnemy(SPECTRO_FRAZZLE) > 0) addStat(Stat.Amp, 120);
  }, updateBuffs: () => {
    if (!isHeld(CONFESSION)) return;
    applyTeam(SILENT_PRAYER, 1);
    if (isHeld(PHOEBE_S2)) applyTeam(SILENT_PRAYER_S2, 1);
    applyEnemy(FRAZZLE_SLOWED, 1);
  } }));

const PHOEBE_INHERENT_1 = new Inherent({ name: "Inherent: Presence" });

const PHOEBE_INHERENT_2 = new Inherent({
  name: "Inherent: Revelation",
  applyStats: () => {
    if (isHeld(ABSOLUTION) || isHeld(CONFESSION)) addStat(Stat.DmgBonus, 12, Attribute.Spectro);
  },
});

// Team-wide, though the text hands it to one Resonator: Spectro Frazzle DMG belongs to whoever
// applied it, rarely the one who came in.
const SILENT_PRAYER = new Buff({
  name: "Phoebe: Silent Prayer",
  stats: [[Stat.Amp, 100, Subtype.SpectroFrazzle]],
  applyStats: () => addEnemyStat(EnemyStat.ResReduce, 10, Attribute.Spectro),
});

const SILENT_PRAYER_S2 = new Buff({
  name: "Phoebe S2: A Boat Adrift in Tears",
  stats: [[Stat.Amp, 120, Subtype.SpectroFrazzle]],
});

const PHOEBE_S1 = new Sequence({ name: "Phoebe S1: Warm Light and Bedside Wishes" });
const LibAbsolution = LibPlain.variant("Dawn of Enlightenment (Absolution)",
  { inputPriority: 2, castPosition: Position.Grounded, holds: ABSOLUTION, lacks: PHOEBE_S1,
    bullets: dawn(DAWN_ABSOLUTION).bullets });
const LibAbsolutionS1 = LibPlain.variant("Dawn of Enlightenment (Absolution S1)",
  { inputPriority: 2, castPosition: Position.Grounded, holds: [ABSOLUTION, PHOEBE_S1], bullets: dawn(DAWN_ABSOLUTION,
    { mv: 232926,
  offtune: 48000 }).bullets });
const LibConfession = LibPlain.variant("Dawn of Enlightenment (Confession)",
  { inputPriority: 1, castPosition: Position.Grounded, holds: CONFESSION, lacks: PHOEBE_S1,});
const LibConfessionS1 = LibPlain.variant("Dawn of Enlightenment (Confession S1)",
  { inputPriority: 1, castPosition: Position.Grounded, holds: [CONFESSION, PHOEBE_S1],
    bullets: dawn(DAWN, { mv: 76304, offtune: 84000 }).bullets });

const PHOEBE_S2 = new Sequence({ name: "Phoebe S2: A Boat Adrift in Tears" });

const PHOEBE_S3 = new Sequence({
  name: "Phoebe S3: Daisy Wreaths and Dreams",
  applyStats: () => {
    if (runningAction(FHA_ABS) || runningAction(StarflashFreeAbs)) addStat(Stat.MulMv, 91);
  },
});
const FHA_CONF = FHA.variant("Starflash (Confession)",
  timed(FRAMES["1506012 AM_Attack_HoldEx1"], { inputPriority: 1, holds: [CONFESSION, STARFLASH_READY], lacks: PHOEBE_S3,
    minForte2: 1, bullets: [{ hit: 1, updateDebuffs: () => applyEnemy(SPECTRO_FRAZZLE, 5) }] }));
const FHA_S3 = FHA.variant("Starflash (S3 Confession)", timed(FRAMES["1506013 AM_Attack_HoldEx2 共鸣3"],
  { inputPriority: 1, holds: [CONFESSION, PHOEBE_S3,
  STARFLASH_READY], minForte2: 1, bullets: [{ hit: 1, updateDebuffs: () => applyEnemy(SPECTRO_FRAZZLE, 5) }] }));
const StarflashFreeConf = FHA_CONF.variant("Forte Heavy - Starflash (Ring of Mirrors, Confession)", {
  cast: Cast.None, type: Type.Heavy, castForte2: 0, input: undefined, updateBuffs: undefined,
});
const StarflashFreeS3 = FHA_S3.variant("Forte Heavy - Starflash (Ring of Mirrors, S3 Confession)", {
  cast: Cast.None, type: Type.Heavy, castForte2: 0, input: undefined, updateBuffs: undefined,
});

const S4_SPECTRO_RES = new Debuff({
  name: "Phoebe S4: Ringing Bells on Wings Aloft",
  applyStats: () => addEnemyStat(EnemyStat.ResReduce, 10, Attribute.Spectro),
});
const PHOEBE_S4 = new Sequence({
  name: "Phoebe S4: Ringing Bells on Wings Aloft",
  grants: [{ on: onAction(BA1, BA2, BA3, DC, CBA1, CBA2, CBA3, CDC), buff: () => S4_SPECTRO_RES,
    to: BuffTarget.Enemy }],
});

const S5_SPECTRO = new Buff({
  name: "Phoebe S5: Prayer to the Distant Light", duration: 60 * 15,
  stats: [[Stat.DmgBonus, 12, Attribute.Spectro]],
});
const PHOEBE_S5 = new Sequence({
  name: "Phoebe S5: Prayer to the Distant Light",
  grants: [{ on: onAction(Intro), buff: S5_SPECTRO }],
});

const S6_ATK = new Buff({
  name: "Phoebe S6: Whispering Chirps in Silence", duration: 60 * 20,
  stats: [[Stat.BonusAtk, 10]],
});
const PHOEBE_S6 = new Sequence({
  name: "Phoebe S6: Whispering Chirps in Silence",
  updateBuffs: () => {
    if (!runningAction(Skill) || !(isHeld(ABSOLUTION) || isHeld(CONFESSION))) return;
    applyCurrent(S6_ATK, 1);
    if (isHeld(ABSOLUTION)) queue(StarflashFreeAbs);
    else queue(isHeld(PHOEBE_S3) ? StarflashFreeS3 : StarflashFreeConf);
  },
});

const PHOEBE_SEQUENCES = [PHOEBE_S1, PHOEBE_S2, PHOEBE_S3, PHOEBE_S4, PHOEBE_S5, PHOEBE_S6];

const PHOEBE_TALENTS = new Talent({
  name: "Phoebe: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.CritDmg, 16]],
});

const PHOEBE_RESONATOR = new Resonator({
  id: 1506,
  body: Body.FemaleMS,
  release: 2.1,
  name: "Phoebe",
  talent: PHOEBE_TALENTS,
  inherent1: PHOEBE_INHERENT_1,
  inherent2: PHOEBE_INHERENT_2,
  element: Attribute.Spectro,
  weapon: WeaponType.Rectifier,
  color: "#f2e5c0",
  actions: [BA1, BA1.swapIn(), BA2, BA3, DC, MA, MA.swapIn(), HA, CBA1, CBA1.swapIn(), CBA2, CBA3, CDC, Skill,
    SkillTeleport, HeavyAbs, SkillConf, FHA, LibPlain, Intro, Outro, FHA_CONF, FHA_ABS, FHA_S3, LibAbsolution,
    LibAbsolutionS1, LibConfession, LibConfessionS1],
  maxEnergy: 12500,
  maxForte2: 60,

  stats: [[Stat.BaseHp, 10825], [Stat.BaseAtk, 412.5], [Stat.BaseDef, 1258.8866]],
});

const BA1Resolver = new Action("Basic 1 Resolver", { cast: Cast.Basic, resolve: () => (isHeld(RING_OF_MIRRORS) ? CBA1
  : BA1) });
const PHOEBE_CONFESSION_ROTATION = new Rotation([
  SWAPIN, BA1Resolver, SkillConf, Liberation, Skill.commit(0, DODGE),
  CBA123, Starflash,
  CBA123.commit(0, DODGE),
  CBA123, Starflash, HERON.insta(), Outro,

  Intro, Liberation, SkillConf.commit(0, DODGE), Skill.commit(0, DODGE),
  CBA123, Starflash,
  CBA123, Starflash, HERON.insta(), Outro,
]);

const PHOEBE_ABSOLUTION_ROTATION = new Rotation([
  Intro, CAPITANEUS, Liberation, HeavyAbs.commit(0, DODGE), Skill.commit(0, DODGE),
  CBA123, Starflash,
  CBA123, Starflash,
  CBA123, Starflash,
  CBA123, Starflash,
  Outro,
]);

const PHOEBE_BUILD = {
  resonator: PHOEBE_RESONATOR,
  weapons: [LUMINOUS_HYMN, COSMIC_RIPPLES, NEW_STD_RECTIFIER, STRINGMASTER, AUGMENT, RADIANT_DAWN, OCEANS_GIFT[4]!],
  sequences: PHOEBE_SEQUENCES,
};
const PEEB_ROLLS = {
  mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Spectro3, Mainstat.ATK1),
  substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Heavy, Substat.Basic, Substat.FlatAtk),
  highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Heavy, Substat.FlatAtk,
    Substat.Basic, Substat.Liberation),
};
const PEEB_ECHOES_CONF = [
  new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC),
  new EchoLoadout(CAPITANEUS_MAINSLOT, ETERNAL_RADIANCE_5PC),
];
const PEEB_ECHOES_ABS = [
  new EchoLoadout(CAPITANEUS_MAINSLOT, ETERNAL_RADIANCE_5PC),
];
export const PHOEBE_CONFESSION = new Loadout({ id: 15061, ...PHOEBE_BUILD, rotation: PHOEBE_CONFESSION_ROTATION,
  echoes: new Echoes({ ...PEEB_ROLLS, sets: PEEB_ECHOES_CONF }) });
export const PHOEBE_ABSOLUTION = new Loadout({ id: 15062, ...PHOEBE_BUILD, rotation: PHOEBE_ABSOLUTION_ROTATION,
  echoes: new Echoes({ ...PEEB_ROLLS, sets: PEEB_ECHOES_ABS }), useAltIcon: true });
