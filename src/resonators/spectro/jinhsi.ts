import { Stat, Attribute, WeaponType, Type, Subtype, Cast, Input, Node, Scaling, Position, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence, matrix } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { currentCast, currentHit, onAction, runningAction, runningAnyOf, runningBullet, isType, currentTeam, chainAs, applyCurrent, applyTeam, isHeld, revokeCurrent, revokeTeam, setStacksSelf, stacksOf, addStat, frozenStacks } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { DODGE, JUMP, SWAP, ActionGroup, Action, Cooldown, SUCCESSFUL_DODGE } from "../../engine/def/action.js";
import { START_LAST, SWAPIN } from "../../engine/def/markers.js";
import { AGES_OF_HARVEST } from "../../weapons/broadblade.js";
import { NEW_STD_BRAUDBLADE, LUSTROUS_RAZOR } from "../../weapons/standard.js";
import { JUE_MAINSLOT, CELESTIAL_LIGHT_5PC, JUE } from "../../echoes/jinzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { UNISON, unisonOutro } from "../../engine/def/unison.js";
import { SUHSIN_MAINSLOT, SWORN_VIGIL_5PC, SUHSIN } from "../../echoes/mengzhou.js";
import { timed } from "../timed.js";
import FRAMES from "../../../import/1304.json" with { type: "json" };

function jinhsiAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Spectro, scaling: Scaling.Atk, ...def });
}

const RADIANCE_WINDOW = new Buff({ name: "Jinhsi: Overflowing Radiance", duration: 60 * 5 });
const INCARNATION = new Buff({ name: "Jinhsi: Incarnation", duration: 60 * 10 });
const ORDINATION_GLOW = new Buff({ name: "Jinhsi: Ordination Glow", duration: 60 * 5 });

const BA1 = jinhsiAction("Slash of Breaking Dawn 1", timed(FRAMES["1304001 AM_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded, lacks: [ORDINATION_GLOW] }));
const BA2 = jinhsiAction("Slash of Breaking Dawn 2", timed(FRAMES["1304002 AM_Attack02"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA1], castPosition: Position.Grounded, lacks: [ORDINATION_GLOW] }));
const BA3 = jinhsiAction("Slash of Breaking Dawn 3", timed(FRAMES["1304003 AM_Attack03"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA2] }));
const BA4 = jinhsiAction("Slash of Breaking Dawn 4", timed(FRAMES["1304004 AM_Attack04"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA3], updateBuffs: () => applyCurrent(RADIANCE_WINDOW, 1) }));
const HA = jinhsiAction("Slash of Breaking Dawn", timed(FRAMES["1304100 AM_Attack06"],
  { cast: Cast.Heavy }));
const MA = jinhsiAction("Slash of Breaking Dawn Plunge", timed([FRAMES["1304006 AM_AirAttack_Start"],
  FRAMES["1304006 AM_AirAttack_End midair"]], { cast: Cast.Basic, castPosition: Position.Midair,
    lacks: [ORDINATION_GLOW], endPosition: Position.Grounded }));
const DC = jinhsiAction("Slash of Breaking Dawn", timed(FRAMES["1304600 AM_Attack03_LimitDodge"],
  { cast: Cast.DodgeCounter, inputPriority: 11 }));

const SKILL_CD = new Cooldown({ frames: 60 * 3 });
const Skill = jinhsiAction("Trailing Lights of Eons", timed(FRAMES["1304200 AM_Skill01_1"],
  { cast: Cast.Skill, cooldown: SKILL_CD }));
const Skill2 = jinhsiAction("Overflowing Radiance", timed(FRAMES["1304210 AM_Skill01_2"],
  { cast: Cast.Skill, inputPriority: 1, holds: RADIANCE_WINDOW, updateBuffs: () => {
    revokeCurrent(RADIANCE_WINDOW);
    applyCurrent(INCARNATION, 1);
  } }));

const IncBA1 = jinhsiAction("Incarnation 1", timed(FRAMES["1304101 AM_Skill_Attack01"],
  { cast: Cast.Basic, inputPriority: 2, holds: INCARNATION, lacks: ORDINATION_GLOW, node: Node.Forte,
    type: Type.Skill }));
const IncBA2 = jinhsiAction("Incarnation 2", timed(FRAMES["1304102 AM_Skill_Attack02"],
  { cast: Cast.Basic, inputPriority: 3, after: [IncBA1], holds: INCARNATION, node: Node.Forte, type: Type.Skill }));
const IncBA3 = jinhsiAction("Incarnation 3", timed(FRAMES["1304103 AM_Skill_Attack03"],
  { cast: Cast.Basic, inputPriority: 3, after: [IncBA2], holds: INCARNATION, node: Node.Forte, type: Type.Skill }));
const IncBA4 = jinhsiAction("Incarnation 4", timed(FRAMES["1304104 AM_Skill_Attack04"],
  { cast: Cast.Basic, inputPriority: 3, after: [IncBA3], holds: INCARNATION, node: Node.Forte, type: Type.Skill,
      updateBuffs: () => {
    revokeCurrent(INCARNATION);
    applyCurrent(ORDINATION_GLOW, 1);
  } }));
const IncHeavy = jinhsiAction("Incarnation", timed([FRAMES["1304106 AM_SkillAirAttack_Start"],
  FRAMES["1304106 AM_SkillAirAttack_End"]], { cast: Cast.Basic, holds: ORDINATION_GLOW, node: Node.Forte,
    type: Type.Heavy }));
const IncDodge = jinhsiAction("Incarnation", timed(FRAMES["1304601 AM_Skill03_LimitDodge"], { cast: Cast.DodgeCounter,
  inputPriority: 14, holds: INCARNATION, node: Node.Forte }));
const Skill3 = jinhsiAction("Crescent Divinity", timed(FRAMES["1304110 AM_Skill03"],
  { cast: Cast.Skill, inputPriority: 1, holds: INCARNATION, cooldown: SKILL_CD, cooldownFrames: 60 * 10,
    node: Node.Forte }));

const Skill4 = jinhsiAction("Illuminous Epiphany", timed(FRAMES["1304310 AM_Skill02"],
  { cast: Cast.Skill, inputPriority: 1, holds: ORDINATION_GLOW, node: Node.Forte,
    updateBuffs: () => revokeCurrent(ORDINATION_GLOW) }));
const UNISON_CD = new Cooldown({ frames: 60 * 25 });
const Skill4_Unison = Skill4.variant("Illuminous Epiphany", { inputPriority: 2, cooldown: UNISON_CD,
  holds: ORDINATION_GLOW,
  updateBuffs: () => {
    revokeCurrent(ORDINATION_GLOW);
    applyCurrent(UNISON, 1);
  }
});
const INCARNATION_STAGES = [IncBA1, IncBA2, IncBA3, IncBA4];
const INCARNATION_NEXT = [IncBA2, IncBA3, IncBA4].map(() => new Buff({ lostWith: INCARNATION }));

const EPIPHANY = new Set<Action>([Skill4, Skill4_Unison]);
const stellaGlamor = (): boolean => runningBullet(Skill4, -1) || runningBullet(Skill4_Unison, -1);

const Liberation = jinhsiAction("Purge of Light", timed(FRAMES["1304300 AM_Burst01"], { cast: Cast.Liberation,
  castEnergy: -15000 }));

const Intro = jinhsiAction("Loong's Halo", timed(FRAMES["1304402 AM_SkillQte"],
  { cast: Cast.Intro, updateBuffs: () => {
    if (!isHeld(INCARNATION)) applyCurrent(RADIANCE_WINDOW, 1);
  } }));
const Outro = jinhsiAction("Temporal Bender", { cast: Cast.Outro, totalFrames: 0,
  updateBuffs: () => applyCurrent(TEMPORAL_BENDER, 1)
});
const OutroUnison = unisonOutro(Outro);

const TEMPORAL_BENDER = new Buff({ name: "Jinhsi: Temporal Bender", duration: 60 * 20 });

// [any damage, Coordinated Attack] by element; a stack count is the fight frame it reopens at.
const ERAS_CHANNELS = new Map<Attribute, [Buff, Buff]>();
for (const attribute of [Attribute.Aero, Attribute.Electro, Attribute.Fusion, Attribute.Glacio, Attribute.Spectro,
    Attribute.Havoc]) {
  ERAS_CHANNELS.set(attribute, [new Buff({ maxStacks: 1e9 }), new Buff({ maxStacks: 1e9 })]);
}
const ERAS_IN_UNITY = new Buff({
  name: "Jinhsi: Eras in Unity",
  hitGlobal: () => {
    const element = currentHit().element;
    if (currentCast().scaling === Scaling.Dot || !element || element === Attribute.Physical) return;
    const [plain, coordinated] = ERAS_CHANNELS.get(element)!;
    const now = currentTeam().frame, shut = now + (isHeld(TEMPORAL_BENDER) ? 60 : 180);
    if (stacksOf(plain) <= now) {
      setStacksSelf(plain, shut);
      applyTeam(INCANDESCENCE, 1);
    }
    if (isType(Subtype.Coordinated) && stacksOf(coordinated) <= now) {
      setStacksSelf(coordinated, shut);
      applyTeam(INCANDESCENCE, 2);
    }
  },
});

const INCANDESCENCE = new Buff({
  name: "Jinhsi: Incandescence", maxStacks: 50,
  applyStats: () => { if (stellaGlamor()) addStat(Stat.AddMv, 4454 * frozenStacks()); },
  afterAction: () => { if (runningAnyOf(EPIPHANY)) revokeTeam(INCANDESCENCE); },
});

const RADIANT_SURGE = new Inherent({
  name: "Inherent: Radiant Surge",
  stats: [[Stat.DmgBonus, 20, Attribute.Spectro]],
});

const CONVERGED_FLASH = new Inherent({
  name: "Inherent: Converged Flash",
  applyStats: () => { if (runningAction(Intro)) addStat(Stat.MulMv, 50); },
});

const HERALD_OF_REVIVAL = new Buff({
  name: "Jinhsi S1: Herald of Revival", maxStacks: 4, duration: 60 * 6,
  applyStats: () => {
    if (runningAnyOf(EPIPHANY)) addStat(Stat.DmgBonus, 20 * frozenStacks());
  },
  afterAction: () => { if (runningAnyOf(EPIPHANY)) revokeCurrent(HERALD_OF_REVIVAL); },
});

const JX_S1 = new Sequence({
  name: "Jinhsi S1: Abyssal Ascension",
  updateBuffs: () => {
    if (runningAction(IncBA1) || runningAction(IncBA2) || runningAction(IncBA3) || runningAction(IncBA4) ||
        runningAction(Skill3)) {
      applyCurrent(HERALD_OF_REVIVAL, 1);
    }
  },
});

const JX_S2 = new Sequence({ name: "Jinhsi S2: Chronofrost Repose" ,
  combatStart: () => { applyTeam(INCANDESCENCE, 50); },
});

const IMMORTALS_DESCENDANCY = new Buff({
  name: "Jinhsi S3: Immortal's Descendancy", maxStacks: 2, duration: 60 * 20,
  stats: [[Stat.BonusAtk, 25]], perStack: true,
});

const JX_S3 = new Sequence({
  name: "Jinhsi S3: Celestial Incarnate",
  grants: [{ on: onAction(Intro), buff: IMMORTALS_DESCENDANCY }],
});

const JX_S4_TEAM = new Buff({
  name: "Jinhsi S4: Benevolent Grace",
  duration: 60 * 20,
  stats: [[Stat.DmgBonus, 20]],
});

const JX_S4 = new Sequence({
  name: "Jinhsi S4: Benevolent Grace",
  updateBuffs: () => {
    if (runningAction(Liberation) || runningAnyOf(EPIPHANY)) applyTeam(JX_S4_TEAM, 1);
  },
});

const JX_S5 = new Sequence({
  name: "Jinhsi S5: Frostfire Illumination",
  applyStats: () => { if (runningAction(Liberation)) addStat(Stat.MulMv, 120); },
});

const JX_S6 = new Sequence({
  name: "Jinhsi S6: Thawing Triumph",
  applyStats: () => {
    if (runningAnyOf(EPIPHANY)) addStat(Stat.MulMv, 45);
  },
});

const JINHSI_TALENTS = new Talent({
  name: "Jinhsi: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.CritRate, 8]],
});

export const JINHSI_RESONATOR = new Resonator({
  id: 1304,
  body: Body.FemaleM,
  release: 1.1,
  name: "Jinhsi",
  matrix: matrix("Jinhsi", 25),
  talent: JINHSI_TALENTS,
  inherent1: RADIANT_SURGE,
  inherent2: CONVERGED_FLASH,
  element: Attribute.Spectro,
  weapon: WeaponType.Broadblade,
  color: "#c2ecfb",
  actions: [BA1, BA2, BA2.onInput(Input.SwapIn, { castPosition: Position.Grounded }), BA3, BA4, HA, MA, MA.swapIn(), DC,
    Skill, Skill2, IncBA1, IncBA1.swapIn(), IncBA2,
    IncBA3, IncBA4, ...[IncBA2, IncBA3, IncBA4].map((a, i) => a.onInput(Input.SwapIn, {
      holds: [INCARNATION, INCARNATION_NEXT[i]!], lacks: ORDINATION_GLOW })),
    IncHeavy, IncHeavy.onInput(Input.SwapIn, { castPosition: Position.Midair, holds: ORDINATION_GLOW }), IncDodge,
      Skill3, Skill4, Liberation, Intro, Outro, Skill4_Unison,
    OutroUnison],
  maxEnergy: 15000,

  updateBuffs: () => {
    const stage = INCARNATION_STAGES.findIndex((a) => runningAction(a));
    if (stage >= 0) INCARNATION_NEXT.forEach((b, i) => (i === stage ? applyCurrent(b, 1) : revokeCurrent(b)));
    else if (!runningAction(SUCCESSFUL_DODGE))
      chainAs(INCARNATION_STAGES[INCARNATION_NEXT.findIndex((b) => isHeld(b))] ?? null);
  },

  combatStart: () => applyCurrent(ERAS_IN_UNITY, 1),

  stats: [[Stat.BaseHp, 10825], [Stat.BaseAtk, 412.5], [Stat.BaseDef, 1258.8866]],
});

const BA1234 = new ActionGroup([BA1, BA2, BA3, BA4]);
const BA234 = new ActionGroup([BA2, BA3, BA4]);

const IncBA12 = new ActionGroup([IncBA1, IncBA2]);
const IncBA34 = new ActionGroup([IncBA3, IncBA4]);
const IncBA123 = new ActionGroup([IncBA1, IncBA2, IncBA3]);

const JX_ROTATION_FULL = new Rotation([
  START_LAST, BA1.insta(), Liberation, Skill.insta(), SWAP,

  Intro.previsit(), Skill2,
  IncBA12, Skill3, IncBA34,
  JUE, SUHSIN, Skill4_Unison, OutroUnison,

  Intro, Skill2,
  IncBA12, Skill3, IncBA34,
  Skill4, Liberation, Outro,
]);

const JX_ROTATION_EVERY_OTHER = new Rotation([
  START_LAST, BA2.insta(), Liberation.everyOther(), Skill.insta(), SWAP,

  SWAPIN, BA234.insta(), Skill2.insta(), JUE, SUHSIN, Liberation.everyOther(),
  IncBA1, IncBA2.insta(JUMP), IncBA3.insta(JUMP), IncBA4,
  Skill4_Unison, OutroUnison,

  Intro.previsit(), Skill2.insta(DODGE),
  IncBA12, Skill3, IncBA34,
  JUE, SUHSIN, Skill4_Unison, Liberation.everyOther(), OutroUnison,

  Intro, Skill2.insta(DODGE),
  IncBA12, Skill3, IncBA34,
  Skill4, Outro,
]);

const JX_ROTATION_SUPPORT = new Rotation([
  START_LAST, BA2.insta(), Liberation.everyOther(), Skill.insta(), SWAP,

  SWAPIN, BA234.insta(), Skill2.insta(), JUE, SUHSIN, Liberation.everyOther(),
  IncBA1, IncBA2.insta(JUMP), IncBA3.insta(JUMP), IncBA4,
  Skill4_Unison, OutroUnison,

  Intro, Skill2.insta(DODGE), JUE, SUHSIN,
  IncBA12, Skill3, IncBA34,
  Skill4_Unison, Liberation.everyOther(), OutroUnison,
]);

const JX_ECHOES = [
  new EchoLoadout(JUE_MAINSLOT, CELESTIAL_LIGHT_5PC),
  new EchoLoadout(SUHSIN_MAINSLOT, SWORN_VIGIL_5PC),
];

export const JINHSI = new Loadout({
  id: 13041,
  retired: [13043],
  resonator: JINHSI_RESONATOR,
  weapons: [AGES_OF_HARVEST, NEW_STD_BRAUDBLADE, LUSTROUS_RAZOR],
  echoes: new Echoes({
    sets: JX_ECHOES,
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Spectro3, Mainstat.ATK1),
    substats: substats(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Skill, Substat.FlatAtk,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Skill, Substat.FlatAtk,
      Substat.Liberation, Substat.Basic),
  }),
  sequences: [JX_S1, JX_S2, JX_S3, JX_S4, JX_S5, JX_S6],
  rotation: [JX_ROTATION_EVERY_OTHER, JX_ROTATION_SUPPORT],
});
export const JINHSI_FULL = new Loadout({
  id: 13042,
  resonator: JINHSI_RESONATOR,
  weapons: [AGES_OF_HARVEST, NEW_STD_BRAUDBLADE, LUSTROUS_RAZOR],
  echoes: new Echoes({
    sets: JX_ECHOES,
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Spectro3, Mainstat.ATK1),
    substats: substats(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Skill, Substat.FlatAtk,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Skill, Substat.FlatAtk,
      Substat.Liberation, Substat.Basic),
  }),
  sequences: [JX_S1, JX_S2, JX_S3, JX_S4, JX_S5, JX_S6],
  rotation: JX_ROTATION_FULL,
});
