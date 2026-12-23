import { Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { runningAction, casting, applied, currentTeam, resetCooldown, runningAnyOf, onApplied, previousPress, chainAs, queueQTE, stacksOfTeam, applyCurrent, applyTeam, applyOthers, isHeld, revokeCurrent, addGain, addStatAs, addStat, frozenStacks, isActive, addStamina, NO_REGEN } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { DODGE, ActionGroup, Action, Cooldown } from "../../engine/def/action.js";
import { SHIELD } from "../../engine/def/status.js";
import { IUNO_SIG, VERITYS_HANDLE } from "../../weapons/gauntlet.js";
import { MARCATO, NEW_STD_GAUNTLET, ABYSS_SURGES } from "../../weapons/standard.js";
import { STONARD, AETHER_STRIKE } from "../../weapons/battlepass.js";
import { MYA_MAINSLOT, COV_3PC, MYA } from "../../echoes/septimont.js";
import { WINDWARD_5PC, NM_KELPIE_MAINSLOT, NM_KELPIE } from "../../echoes/rinascita.js";
import { CARTETHYIA_RESONATOR } from "./cartethyia.js";
import { CIACCONA_RESONATOR } from "./ciaccona.js";
import { ROVER_AERO_RESONATOR } from "./rover_aero.js";
import { SIERRA_GALE_2PC, HERON_MAINSLOT, MOONLIT_CLOUDS_5PC, REJUV_5PC, FALLACY_MAINSLOT, HERON, FALLACY } from "../../echoes/jinzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { timed } from "../timed.js";
import FRAMES from "../../../import/1410.json" with { type: "json" };

function iunoAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Aero, scaling: Scaling.Atk, ...def });
}

const LUNAR_CYCLE = new Buff({ name: "Iuno: Lunar Cycle", duration: 60 * 15 });
const NEW_MOON = new Buff({ name: "Iuno: New Moon", lostWith: LUNAR_CYCLE });
const CLOSING_REFRAIN_READY = new Buff({ name: "Iuno: Closing Refrain Ready", duration: 60 * 5 });

const BA1 = iunoAction("Moonring 1", timed(FRAMES["1410001 AM_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded, lacks: NEW_MOON }));
const BA2 = iunoAction("Moonring 2", timed(FRAMES["1410002 AM_Attack02"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA1] }));
const MA = iunoAction("Moonring Plunge", timed([FRAMES["1410100 AM_AirAttack_Start"],
  FRAMES["1410100 AM_AirAttack_End midair"]], { cast: Cast.Basic, castPosition: Position.Midair, lacks: NEW_MOON,
  endPosition: Position.Grounded, bullets: [{ hit: 1, forte1: 0 }, { hit: 2, forte1: 0 }] }));
const DC = iunoAction("Moonring", timed(FRAMES["1410500 AM_Attack02_LimitDodge"], { cast: Cast.DodgeCounter,
  castConcerto: 0, castForte1: 0, bullets: [{ hit: 1, forte1: 0 }, { hit: 2, forte1: 0 }, { hit: 3, forte1: 10 }] }));
const BA3 = iunoAction("Moonring 3", timed(FRAMES["1410003 AM_Attack03"], { cast: Cast.Basic, inputPriority: 1,
    after: [BA2, DC], updateBuffs: () => {
  if (!isHeld(LUNAR_CYCLE)) applyCurrent(CLOSING_REFRAIN_READY, 1);
} }));

const BA123 = new ActionGroup([BA1, BA2, BA3]);

const MA1 = iunoAction("Moonbow 1", timed(FRAMES["1410101 AM_Attack01_Ex"], { cast: Cast.Basic, maxForte1: 0,
  holds: NEW_MOON, staminaRate: NO_REGEN, type: Type.Liberation, castConcerto: 0, castForte1: 0 }));
const MDC = iunoAction("Moonbow", timed(FRAMES["1410500 AM_Attack02_Ex_LimitDodge"], { cast: Cast.DodgeCounter,
  holds: NEW_MOON, staminaRate: NO_REGEN, type: Type.Liberation, castConcerto: 0, castForte1: 0 }));

const Skill = iunoAction("Pulse of Origins", timed(FRAMES["1410201 AM_Skill01"], { cast: Cast.Skill,
    updateBuffs: () => {
  if (!isHeld(LUNAR_CYCLE)) applyCurrent(CLOSING_REFRAIN_READY, 1);
} }));
const ESkill = iunoAction("Closing Refrain", timed(FRAMES["1410202 AM_Skill02"], { cast: Cast.Skill, inputPriority: 1,
    holds: CLOSING_REFRAIN_READY, updateBuffs: () => revokeCurrent(CLOSING_REFRAIN_READY),
    afterAction: () => {
    if (!isHeld(LUNAR_CYCLE)) revokeCurrent(NEW_MOON);
    applyCurrent(LUNAR_CYCLE, 1);
  } }));
const ARC_CD = new Cooldown({ frames: 60 * 10, charges: 2 });
const MSkill = iunoAction("Arc Beyond the Edge", timed(FRAMES["1410204 AM_Skill03"],
  { cast: Cast.Skill, inputPriority: 2, maxForte1: 0, holds: NEW_MOON, staminaRate: NO_REGEN, cooldown: ARC_CD,
    type: Type.Liberation,
  castForte1: 0 }));

const Liberation = iunoAction("Beneath Lunar Tides", timed(FRAMES["1410300 AM_Burst01"], { cast: Cast.Liberation,
    afterAction: () => {
    if (!isHeld(LUNAR_CYCLE)) revokeCurrent(NEW_MOON);
    applyCurrent(LUNAR_CYCLE, 1);
  } }));

const Intro = iunoAction("Illuminated Manifestation", timed(FRAMES["1410600 AM_SkillQte"],
    { cast: Cast.Intro, updateBuffs: () => {
  if (!isHeld(LUNAR_CYCLE)) applyCurrent(CLOSING_REFRAIN_READY, 1);
} }));
const Outro = iunoAction("From Gloom to Gleam", { cast: Cast.Outro, endSkill: 0, type: Type.Outro,
  bullets: [{ hitFrame: 0, mv: 10000 }],
  updateBuffs: () => queueQTE(IUNO_OUTRO)
});

const JumpHeavy = iunoAction("Flux: Moonbow", timed(FRAMES["1410004 AM_Attack04_Ex"], { input: Input.Jump,
  holds: LUNAR_CYCLE, staminaRate: NO_REGEN, endPosition: Position.Midair, node: Node.Forte, cast: Cast.Heavy,
    type: Type.Liberation,
  updateBuffs: () => applyCurrent(NEW_MOON, 1) }));
const FJump = iunoAction("Flux: Moonring", timed(FRAMES["1410005 AM_Attack04"], { input: Input.Jump, inputPriority: 1,
  holds: NEW_MOON, node: Node.Forte, cast: Cast.Heavy, type: Type.Liberation,
  updateBuffs: () => revokeCurrent(NEW_MOON) }));
const FMA1 = iunoAction("Enhanced Moonbow 1", timed(FRAMES["1410101 AM_Attack01_Ex 2ae167bf"],
  { cast: Cast.Basic, minForte1: 1, holds: NEW_MOON, staminaRate: NO_REGEN, node: Node.Forte, type: Type.Liberation }));
const MA2 = iunoAction("Moonbow 2", timed(FRAMES["1410102 AM_Attack02_Ex"], { cast: Cast.Basic, inputPriority: 1,
  maxForte1: 0, after: [MA1, FMA1], holds: NEW_MOON, staminaRate: NO_REGEN, type: Type.Liberation, castConcerto: 0,
    castForte1: 0 }));
const FMA2 = iunoAction("Enhanced Moonbow 2", timed(FRAMES["1410102 AM_Attack02_Ex 2ae167bf"],
  { cast: Cast.Basic, inputPriority: 1, after: [FMA1, MA1], minForte1: 1, holds: NEW_MOON, staminaRate: NO_REGEN,
    node: Node.Forte,
  type: Type.Liberation }));
const MA3 = iunoAction("Moonbow 3", timed(FRAMES["1410103 AM_Attack03_Ex"], { cast: Cast.Basic, inputPriority: 1,
  maxForte1: 0, after: [MA2, FMA2, MDC], holds: NEW_MOON, staminaRate: NO_REGEN, type: Type.Liberation, castConcerto: 0,
    castForte1: 0 }));

const MA123 = new ActionGroup([MA1, MA2, MA3]);
const FMA3 = iunoAction("Enhanced Moonbow 3", timed(FRAMES["1410103 AM_Attack03_Ex 2ae167bf"],
  { cast: Cast.Basic, inputPriority: 1, after: [FMA2, MA2, MDC], minForte1: 1, holds: NEW_MOON, staminaRate: NO_REGEN,
    node: Node.Forte,
  type: Type.Liberation }));
const FMSkill = iunoAction("Enhanced Arc Beyond the Edge", timed(FRAMES["1410204 AM_Skill03 2ae167bf"],
  { cast: Cast.Skill, inputPriority: 2, minForte1: 1, holds: NEW_MOON, staminaRate: NO_REGEN, cooldown: ARC_CD,
    node: Node.Forte,
  type: Type.Liberation, castConcerto: 1800 }));

const FMA123 = new ActionGroup([FMA1, FMA2, FMA3]);

const FHA = iunoAction("Absolute Fullness", timed(FRAMES["1410205 AM_Skill04"], { cast: Cast.Heavy, cooldown: 60 * 25,
    node: Node.Forte, type: Type.Liberation, inputPriority: 2, minConcerto: 10000, updateBuffs: () => {
    applyTeam(IUNO_DOMAIN, 1);
    revokeCurrent(LUNAR_CYCLE);
    revokeCurrent(NEW_MOON);
    if (!isHeld(IO_S6)) return;
    applyCurrent(LUNAR_CYCLE, 1);
    applyCurrent(NEW_MOON, 1);
  } }));

const IUNO_BLESSING = new Buff({
  name: "Iuno: Blessing of the Wan Light", maxStacks: 10, duration: 60 * 10,
  stats: [[Stat.Amp, 4]], perStack: true,
  applyStats: () => {
    if (frozenStacks() >= 10 && currentTeam().slots.find((m) => m.resonator === IUNO_RESONATOR)?.isHeld(IO_S2)) {
      addStatAs(IO_S2, Stat.Amp, 40);
    }
  },
  lostOnSwap: true,
});

const IUNO_DOMAIN = new Buff({
  name: "Iuno: Full Moon Domain", duration: 60 * 30,
  tick: { every: 60 * 5, fire: () => { if (isActive()) addStamina(2000); } },
  grants: [{ on: onApplied(SHIELD), buff: IUNO_BLESSING, stacks: () => applied(SHIELD) }],
});

const IO_INHERENT_2 = new Inherent({
  name: "Inherent: Derivation",
  updateBuffs: () => { if (casting(Cast.Intro) || casting(Cast.Liberation)) applyCurrent(IUNO_BLESSING, 5); },
});
const IO_INHERENT_1 = new Inherent({ name: "Inherent: Waxing Ascent" });

const IUNO_OUTRO = new Buff({
  name: "Iuno: Outro",
  duration: 60 * 14,
  stats: [[Stat.Amp, 50, Type.Heavy]],
  lostOnSwap: true,
});

const MOONBOW = new Set<Action>([MA1, MA2, MA3, MDC, MSkill, FMA1, FMA2, FMA3, FMSkill]);
const MOONBOW_CYCLE = new Set<Action>([MA1, MA2, MA3, MDC, FMA1, FMA2, FMA3]);

const SHIELDING = new Set<Action>([
  BA1, BA2, BA3, DC, MA1, MA2, MA3, MDC, Skill, ESkill, MSkill, Liberation, Intro,
  JumpHeavy, FJump, FMA1, FMA2, FMA3, FMSkill, FHA,
]);

const IUNO_TALENTS = new Talent({
  name: "Iuno: Talents",
  stats: [[Stat.CritRate, 8], [Stat.BonusAtk, 11.9999997]],
});

const IUNO_RESONATOR = new Resonator({
  id: 1410,
  body: Body.FemaleM,
  release: 2.65,
  name: "Iuno",
  stats: [[Stat.BaseHp, 10525], [Stat.BaseAtk, 450], [Stat.BaseDef, 1124.4424]],
  talent: IUNO_TALENTS,
  inherent1: IO_INHERENT_1,
  inherent2: IO_INHERENT_2,
  element: Attribute.Aero,
  weapon: WeaponType.Gauntlets,
  color: "#2d8cd4",
  actions: [BA1, BA1.swapIn(), BA2, BA3, MA, MA.swapIn(), DC, MA1, MA1.swapIn(), MA2, MA3, MDC, Skill, ESkill, MSkill,
    Liberation, Intro,
    Outro, JumpHeavy, FJump, FMA1, FMA1.swapIn(), FMA2, FMA3, FMSkill, FHA],
  maxEnergy: 12500,
  maxForte1: 100,

  updateBuffs: () => {
    if (runningAnyOf(SHIELDING)) applyCurrent(SHIELD, 1);
  },

});

const IO_S1_REGEN = new Buff({
  name: "Iuno S1: Wax or Wane, All Gild the Bough (Energy)",
  tick: {
    every: () => (stacksOfTeam(IUNO_DOMAIN) > 0 && currentTeam().slots[currentTeam().onField]!
      .resonator === IUNO_RESONATOR ? 60 : 0),
    fire: () => addGain({ energy: 100 }),
  },
});

const IO_S1 = new Sequence({
  name: "Iuno S1: Wax or Wane, All Gild the Bough",
  combatStart: () => applyCurrent(IO_S1_REGEN, 1),
  applyStats: () => {
    if (isHeld(LUNAR_CYCLE)) addStat(Stat.BonusAtk, 40);
  },
});

const IO_S2 = new Sequence({ name: "Iuno S2: Day or Night, Let This Be Eternal" });

const IO_S3 = new Sequence({
  name: "Iuno S3: I Drink Deep of Their Forgetting",
  updateBuffs: () => {
    if (!runningAction(MSkill) && !runningAction(FMSkill)) return;
    for (let p = previousPress(); p; p = p.formOf) {
      if (MOONBOW_CYCLE.has(p)) chainAs(p);
    }
  },
  applyStats: () => { if (runningAnyOf(MOONBOW) && isHeld(LUNAR_CYCLE)) addStat(Stat.Amp, 65); },
});

const IO_S4 = new Sequence({
  name: "Iuno S4: Rainy Season Dwell in My Eyes",
  updateDebuffs: () => {
    if (runningAction(FHA)) applyOthers(IUNO_BLESSING, 1);
  },
});

const IO_S5 = new Sequence({
  name: "Iuno S5: A Thousand Futile Glimpses",
  stats: [[Stat.DmgBonus, 20, Type.Liberation]],
});

const IO_S6 = new Sequence({
  name: "Iuno S6: I Am the Constant in the Chaos",
  applyStats: () => { if (runningAction(FHA)) addStat(Stat.AddMv, 160000); },
  updateDebuffs: () => { if (runningAction(FHA)) addGain({ forte1: 100 }); },
  updateBuffs: () => { if (runningAction(FHA)) resetCooldown(ARC_CD); },
});

const IO_SEQUENCES = [IO_S1, IO_S2, IO_S3, IO_S4, IO_S5, IO_S6];

const IO_ROTATION = new Rotation([
  Intro, MYA, HERON.insta(DODGE), FALLACY, NM_KELPIE.insta(DODGE),
  Liberation, JumpHeavy,
  FMA123, FMSkill.commit(0, DODGE), FMSkill,
  FHA.insta(), Outro,
]);

const IO_ROTATION_MDPS = new Rotation([
  Intro, ESkill,
  JumpHeavy,
  FMSkill.commit(0, DODGE),
  FMA123, MYA, Liberation,
  FMA123, FMSkill,
  MA123,
  FHA.insta(), Outro,
]);

const IO_ROTATION_MDPS_S6 = new Rotation([
  Intro, Liberation, JumpHeavy,
  FMSkill.commit(0, DODGE),
  FMA123, FMSkill,
  FHA, MYA,
  FMSkill,
  FMA123, FMSkill, Outro,
]);

export const IUNO = new Loadout({
  id: 14101,
  resonator: IUNO_RESONATOR,
  weapons: [IUNO_SIG, NEW_STD_GAUNTLET, MARCATO, ABYSS_SURGES, VERITYS_HANDLE, STONARD, AETHER_STRIKE],
  echoes: new Echoes({
    sets: [
    new EchoLoadout(MYA_MAINSLOT, COV_3PC, SIERRA_GALE_2PC),
    new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC),
    new EchoLoadout(FALLACY_MAINSLOT, REJUV_5PC),
  ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Aero3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.Liberation, Substat.AtkPct, Substat.FlatAtk,
      Substat.Skill),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.Liberation, Substat.AtkPct, Substat.FlatAtk,
      Substat.Skill, Substat.Basic),
  }),
  rotation: IO_ROTATION,
  sequences: IO_SEQUENCES,
});

export const IUNO_MDPS = new Loadout({
  id: 14102,
  resonator: IUNO_RESONATOR,
  weapons: [IUNO_SIG, NEW_STD_GAUNTLET, ABYSS_SURGES, VERITYS_HANDLE, STONARD, AETHER_STRIKE],
  echoes: new Echoes({
    sets: [
    new EchoLoadout(MYA_MAINSLOT, COV_3PC, SIERRA_GALE_2PC),
    new EchoLoadout(NM_KELPIE_MAINSLOT, WINDWARD_5PC).requires(CARTETHYIA_RESONATOR, CIACCONA_RESONATOR,
      ROVER_AERO_RESONATOR),
  ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Aero3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.Liberation, Substat.AtkPct, Substat.FlatAtk,
      Substat.Skill),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.Liberation, Substat.AtkPct, Substat.FlatAtk,
      Substat.Skill, Substat.Basic),
  }),
  rotation: { 0: IO_ROTATION_MDPS, 6: IO_ROTATION_MDPS_S6 },
  sequences: IO_SEQUENCES,
});
