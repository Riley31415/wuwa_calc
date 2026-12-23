import { Rarity, Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { casting, onAction, runningAction, runningAnyOf, queue, queueQTE, applyCurrent, applyTeam, revokeTeam, isHeld, revokeCurrent, forte2, addForte2, setForte1, setForte2, addStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { ActionGroup, Action, Cooldown, SWAP, JUMP, DODGE } from "../../engine/def/action.js";
import { tuneBreak, SWORD_BREAK } from "../../engine/def/tunebreak.js";
import { inflictElectroFlare, inflictedNegativeStatus, HEALS } from "../../engine/def/status.js";
import { EMERALD_OF_GENESIS } from "../../weapons/standard.js";
import { HERON_MAINSLOT, MOONLIT_CLOUDS_5PC, HERON } from "../../echoes/jinzhou.js";
import { SOULFRAYER_MAINSLOT, SWORN_VIGIL_5PC, ELECTRIC_REFLECTION_5PC, SUHSIN_MAINSLOT, SOULFRAYER, SUHSIN } from "../../echoes/mengzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { BLAZING_BRILLIANCE, RED_SPRING, UNSPOKEN_RUE } from "../../weapons/sword.js";
import { FEATHER_EDGE } from "../../weapons/battlepass.js";
import { HSIN_RESONATOR } from "./hsin.js";
import { START } from "../../engine/def/markers.js";
import { timed } from "../timed.js";
import FRAMES from "../../../import/1310.json" with { type: "json" };

const THUNDER_BANE_MV = 3977;
// the data counts the Thunder Bane of each hit, which the kit queues itself
const thrum = <T extends { hits: { mv?: number }[] }>(move: T): T =>
  ({ ...move, hits: move.hits.filter(({ mv }) => mv !== THUNDER_BANE_MV) });

function roverAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Electro, scaling: Scaling.Atk, ...def });
}

const BA1 = roverAction("Deterrence 1", timed(FRAMES["1310001 AM_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded }));
const ParryStance = roverAction("Parry Stance", { cast: Cast.Heavy, castStamina: -2000, totalFrames: 10,
  castPriority: 2 });
const Riposte = roverAction("Riposte Strike", timed(FRAMES["1310101 AM_Skill01_E"],
  { cast: Cast.Basic, inputPriority: 1, after: [ParryStance] }));
const BA2 = roverAction("Deterrence 2", timed(FRAMES["1310002 AM_Attack02"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA1, Riposte] }));
const DC = roverAction("Deterrence", timed(FRAMES["1310030 AM_Attack02_LimitDodge"], { cast: Cast.DodgeCounter,
  castPosition: Position.Grounded }));
const BA3 = roverAction("Deterrence 3", timed(FRAMES["1310003 AM_Attack03"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA2, DC] }));

const APEX_RESONANCE = new Buff({
  name: "Electro Rover: Apex Resonance",
  updateBuffs: () => {
    if (casting(Cast.Outro)) leaveApex();
  },
});

const Skill1 = roverAction("Thunderclap", timed(FRAMES["1310011 AM_Attack11_2"],
  { cast: Cast.Skill, cooldown: 60 * 10 }));
const Skill2 = roverAction("Repel", timed(FRAMES["1310005 AM_Attack04_End"], { cast: Cast.Basic, inputPriority: 1,
  after: [Skill1], node: Node.Skill }));
const MA = roverAction("Deterrence Plunge", timed(FRAMES["1310020 AM_AirAttack_End midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, endPosition: Position.Grounded }));

const OVERSHOCK = { cast: Cast.Skill, cooldown: new Cooldown({ frames: 60 * 25 }), node: Node.Forte
};
const Overshock = roverAction("Overshock",timed(FRAMES["1310111 AM_Skill02_Air"], { inputPriority: 1, minForte1: 12000,
  ...OVERSHOCK, updateBuffs: () => applyTeam(OVERSHOCK_ATK, 1),
  bullets: [{ hit: 9, updateDebuffs: () => inflictElectroFlare(10), forte1: -12000 }] }));
const OvershockHold = roverAction("Overshock (Hold)", timed(FRAMES["1310112 AM_Skill02_Air"], { input: Input.SkillHold,
  minConcerto: 6000, minForte1: 12000, ...OVERSHOCK, resetForte2: true, castForte2: 10000,
  updateBuffs: () => applyCurrent(APEX_RESONANCE, 1), bullets: [{ hit: 9, updateDebuffs: () => inflictElectroFlare(10),
  forte1: -12000 }, { hitFrame: 107, element: null, type: null, subtype: null,
  updateDebuffs: () => applyCurrent(RAGE_DRAIN, 1) }] }));
const BA4 = roverAction("Deterrence 4", timed(FRAMES["1310004 AM_Attack04_End"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA3, Overshock,
  OvershockHold] }));

const ThrumSpectro1 = roverAction("Thrum of All Sounds: Spectro 1", timed(thrum(FRAMES["1310125 AM_Skill02_Light_A3"]),
  { cast: Cast.Skill, inputPriority: 1, castPosition: Position.Grounded, minForte2: 1, holds: APEX_RESONANCE,
  node: Node.Forte, element: Attribute.Spectro, hitGlobal: () => queue(ThunderBane) }));
const ThrumSpectro2 = roverAction("Thrum of All Sounds: Spectro 2", timed(thrum(FRAMES["1310117 AM_Skill02_Light_A1"]),
  { cast: Cast.Skill, inputPriority: 2, after: [ThrumSpectro1], castPosition: Position.Grounded, minForte2: 1,
  holds: APEX_RESONANCE, node: Node.Forte, element: Attribute.Spectro, hitGlobal: () => queue(ThunderBane) }));
const ThrumSpectro3 = roverAction("Thrum of All Sounds: Spectro 3", timed(thrum(FRAMES["1310118 AM_Skill02_Light_A2"]),
  { cast: Cast.Skill, inputPriority: 2, after: [ThrumSpectro2], castPosition: Position.Grounded, minForte2: 1,
  holds: APEX_RESONANCE, node: Node.Forte, element: Attribute.Spectro, hitGlobal: () => queue(ThunderBane) }));
const ThrumHavoc1 = roverAction("Thrum of All Sounds: Havoc 1", timed(thrum(FRAMES["1310119 AM_Skill02_Dark_A1"]),
  { cast: Cast.Skill, inputPriority: 2, after: [ThrumSpectro3], castPosition: Position.Grounded, minForte2: 1,
  holds: APEX_RESONANCE, node: Node.Forte, element: Attribute.Havoc, hitGlobal: () => queue(ThunderBane) }));
const ThrumHavoc2 = roverAction("Thrum of All Sounds: Havoc 2", timed(thrum(FRAMES["1310120 AM_Skill02_Dark_A2"]),
  { cast: Cast.Skill, inputPriority: 2, after: [ThrumHavoc1], castPosition: Position.Grounded, minForte2: 1,
  holds: APEX_RESONANCE, node: Node.Forte, element: Attribute.Havoc, hitGlobal: () => queue(ThunderBane) }));
const ThrumHavoc3 = roverAction("Thrum of All Sounds: Havoc 3", timed(thrum(FRAMES["1310121 AM_Skill02_Dark_A3"]),
  { cast: Cast.Skill, inputPriority: 2, after: [ThrumHavoc2], castPosition: Position.Grounded, minForte2: 1,
  holds: APEX_RESONANCE, node: Node.Forte, element: Attribute.Havoc, hitGlobal: () => queue(ThunderBane) }));
const ThrumAeroLeap = roverAction("Thrum of All Sounds: Aero (Hold)", { cast: Cast.Skill, input: Input.SkillHold,
  castPosition: Position.Grounded, minForte2: 1, holds: APEX_RESONANCE, endPosition: Position.Midair, totalFrames: 28,
  animPriority: { 47: 2 }, castPriority: 2,
  bullets: [{ hitFrame: 20, mv: 15809, energy: 128, concerto: 459, offtune: 10200, forte2: 561 }], node: Node.Forte,
  element: Attribute.Aero, hitGlobal: () => queue(ThunderBane) });
const ThrumAeroPlunge = roverAction("Thrum of All Sounds: Aero (Plunge)",
  timed([FRAMES["1310113 AM_Skill02_Wind_A_Start"], thrum(FRAMES["1310113 AM_Skill02_Wind_A_End midair"])],
  { cast: Cast.Skill, input: Input.SkillHold, castPosition: Position.Midair, minForte2: 1, holds: APEX_RESONANCE,
  endPosition: Position.Grounded, node: Node.Forte, element: Attribute.Aero, hitGlobal: () => queue(ThunderBane) }));
const ThrumAeroFinal = roverAction("Thrum of All Sounds: Silencing Blade",
  timed([thrum(FRAMES["1310126 AM_Skill02_Wind_A3"]), thrum(FRAMES["1310126 AM_Skill02_Wind_A4"])],
  { cast: Cast.Skill, inputPriority: 2, after: [ThrumHavoc3, ThrumAeroPlunge], castPosition: Position.Grounded,
  minForte2: 1, holds: APEX_RESONANCE, node: Node.Forte, element: Attribute.Aero,
  hitGlobal: () => queue(ThunderBane) }));

const ThunderBane = roverAction("Forte Skill - Thunder Bane", { node: Node.Forte, type: Type.Skill,
  bullets: [{ hitFrame: 2, mv: THUNDER_BANE_MV }] });

const Liberation = roverAction("Ultimate Tactics", timed(FRAMES["1310200 AM_Burst01"], { cast: Cast.Liberation,
  cooldown: 60 * 25 }));
const Intro = roverAction("Thunderous Fury", timed(FRAMES["1310300 AM_SkillQte"],
  { cast: Cast.Intro, updateBuffs: () => revokeTeam(OVERSHOCK_ATK) }));
const Outro = roverAction("Rumbling Thunders", { cast: Cast.Outro, totalFrames: 0,
  resetForte2: true, updateBuffs: () => queueQTE(ELECTRO_CORE)
});

const RAGE_DRAIN: Buff = new Buff({
  name: "Electro Rover: Thunder Rage Drain",
  tick: {
    every: 30,
    fire: () => {
      if (forte2() > 10000) setForte2(10000);
      if (addForte2(-500) > 0) return;
      setForte2(0);
      leaveApex();
    },
  },
});
function leaveApex(): void {
  revokeCurrent(APEX_RESONANCE);
  revokeCurrent(RAGE_DRAIN);
  setForte1(0);
}

const OVERSHOCK_ATK = new Buff({
  name: "Electro Rover: Overshock ATK",
  duration: 60 * 20,
  stats: [[Stat.BonusAtk, 10]],
});

const ER_INHERENT_1 = new Inherent({ name: "Inherent: Decipher" });

const REGRESSION = new Buff({
  name: "Inherent: Regression",
  duration: 60 * 20,
  stats: [[Stat.DmgBonus, 20, Type.Skill]],
  lostOnSwap: true,
});
const ER_INHERENT_2 = new Inherent({
  name: "Inherent: Regression",
  grants: [{ on: onAction(OvershockHold), buff: REGRESSION }],
});

const ELECTRO_CORE = new Buff({
  name: "Electro Rover: Electro Core",
  duration: 60 * 20,
  updateDebuffs: () => {
    if (inflictedNegativeStatus()) {
      applyCurrent(ER_OUTRO, 1);
      revokeCurrent(ELECTRO_CORE);
    }
  },
  lostOnSwap: true,
});
const ER_OUTRO = new Buff({
  name: "Electro Rover: Outro",
  duration: 60 * 14,
  stats: [[Stat.Amp, 25]],
  lostOnSwap: true,
});

const ER_S1 = new Sequence({ name: "Electro Rover S1: Celestial Ingenuity" });

const ER_S2 = new Sequence({
  name: "Electro Rover S2: Thousandfold Artifice",
  updateDebuffs: () => {
    if (runningAction(Liberation)) inflictElectroFlare(5);
  },
});

const ER_S3 = new Sequence({
  name: "Electro Rover S3: Alchemy of Wonders",
  applyStats: () => {
    if (runningAction(Overshock) || runningAction(OvershockHold)) addStat(Stat.MulMv, 20);
  },
});

const ER_S4 = new Sequence({
  name: "Electro Rover S4: Earthquaking Rumble",
  applyStats: () => { if (runningAction(Liberation)) addStat(Stat.MulMv, 20); },
});

const ER_S5 = new Sequence({
  name: "Electro Rover S5: Principle of Change",
  applyStats: () => { if (isHeld(APEX_RESONANCE)) addStat(Stat.CritDmg, 20); },
});

const ER_S6 = new Sequence({
  name: "Electro Rover S6: Mind's Depths in a Casket",
  applyStats: () => { if (runningAction(ThunderBane) || runningAnyOf(THRUMS)) addStat(Stat.MulMv, 20); },
});

const ROVER_ELECTRO_TALENTS = new Talent({
  name: "Electro Rover: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.CritRate, 8]],
});



const ThrumMaHavoc1 = roverAction("Thrum of All Sounds: Havoc 1 (Mid-Air)",
  timed(thrum(FRAMES["1310122 AM_Skill02_Dark_Air1"]), { cast: Cast.Skill, inputPriority: 1,
  castPosition: Position.Midair, minForte2: 1, holds: APEX_RESONANCE, node: Node.Forte, element: Attribute.Havoc,
  hitGlobal: () => queue(ThunderBane) }));
const ThrumMaHavoc2 = roverAction("Thrum of All Sounds: Havoc 2 (Mid-Air)",
  timed(thrum(FRAMES["1310123 AM_Skill02_Dark_Air2"]), { cast: Cast.Skill, inputPriority: 2, after: [ThrumMaHavoc1],
  castPosition: Position.Midair, minForte2: 1, holds: APEX_RESONANCE, node: Node.Forte, element: Attribute.Havoc,
  hitGlobal: () => queue(ThunderBane) }));
const ThrumMaHavoc3 = roverAction("Thrum of All Sounds: Havoc 3 (Mid-Air)",
  timed(thrum(FRAMES["1310124 AM_Skill02_Dark_Air3"]), { cast: Cast.Skill, inputPriority: 2, after: [ThrumMaHavoc2],
  castPosition: Position.Midair, minForte2: 1, holds: APEX_RESONANCE, node: Node.Forte, element: Attribute.Havoc,
  hitGlobal: () => queue(ThunderBane) }));
const ThrumMaAero1 = roverAction("Thrum of All Sounds: Aero 1 (Mid-Air)",
  timed(thrum(FRAMES["1310114 AM_Skill02_Wind_A1"]), { cast: Cast.Skill, inputPriority: 2, after: [ThrumMaHavoc3],
  castPosition: Position.Midair, minForte2: 1, holds: APEX_RESONANCE, node: Node.Forte, element: Attribute.Aero,
  hitGlobal: () => queue(ThunderBane) }));
const ThrumMaAero2 = roverAction("Thrum of All Sounds: Aero 2 (Mid-Air)",
  timed(thrum(FRAMES["1310115 AM_Skill02_Wind_A2"]), { cast: Cast.Skill, inputPriority: 2, after: [ThrumMaAero1],
  castPosition: Position.Midair, minForte2: 1, holds: APEX_RESONANCE, node: Node.Forte, element: Attribute.Aero,
  hitGlobal: () => queue(ThunderBane) }));
const ThrumAeroPlungeStage = ThrumAeroPlunge.variant(ThrumAeroPlunge.label, { input: Input.Skill, inputPriority: 2,
  after: [ThrumMaAero2], castPosition: Position.Midair, minForte2: 1, holds: APEX_RESONANCE });
ThrumAeroPlungeStage.formOf = ThrumAeroPlunge;

const THRUMS = new Set<Action>([
  ThrumSpectro1, ThrumSpectro2, ThrumSpectro3,
  ThrumHavoc1, ThrumHavoc2, ThrumHavoc3,
  ThrumAeroFinal, ThrumAeroLeap,
  ThrumMaHavoc1, ThrumMaHavoc2, ThrumMaHavoc3,
  ThrumMaAero1, ThrumMaAero2, ThrumAeroPlunge, ThrumAeroPlungeStage,
]);

const ROVER_ELECTRO_RESONATOR = new Resonator({
  id: 1309,
  body: Body.MaleM,
  release: 3.5,
  name: "Electro Rover",
  altName: "Rover: Electro",
  stats: [[Stat.BaseHp, 10775], [Stat.BaseAtk, 437.5], [Stat.BaseDef, 1136.6646]],
  talent: ROVER_ELECTRO_TALENTS,
  inherent1: ER_INHERENT_1,
  inherent2: ER_INHERENT_2,
  element: Attribute.Electro,
  weapon: WeaponType.Sword,
  color: "#b98ce8",
  actions: [BA1, BA1.swapIn(), BA2, BA3, BA4, ParryStance, Riposte, DC, Skill1, Skill2, MA, MA.swapIn(), Overshock,
    OvershockHold, ThrumSpectro1,
    ThrumSpectro2, ThrumSpectro3, ThrumHavoc1, ThrumHavoc2, ThrumHavoc3, ThrumAeroFinal, ThrumAeroLeap, ThrumMaHavoc1,
    ThrumMaHavoc2, ThrumMaHavoc3, ThrumMaAero1, ThrumMaAero2, ThrumAeroPlunge, ThrumAeroPlungeStage, Liberation,
    Intro, Outro,
    tuneBreak(90, 90, [0, 91], [0, 70], SWORD_BREAK)],
  maxEnergy: 12500,
  forteScale: [0.01, 0.01, 1],
  maxForte1: 12000,
  maxForte2: 10000,
  tier: Rarity.FreeS6,

  updateDebuffs: () => {
    if (runningAction(ThrumMaAero1) || runningAction(ThrumMaAero2)) applyCurrent(HEALS, 1);
  },

});

const BA1234 = new ActionGroup([BA1, BA2, BA3, BA4]);
const BA123 = new ActionGroup([BA1, BA2, BA3]);

const ER_ROTATION = new Rotation([
  Intro, BA1234, Skill1, Skill2, Liberation, Overshock, HERON.insta(), SOULFRAYER, SUHSIN, Outro,
]);

const THRUM_SPECTRO = new ActionGroup([ThrumSpectro1, ThrumSpectro2, ThrumSpectro3]);
const THRUM_HAVOC = new ActionGroup([ThrumHavoc1, ThrumHavoc2, ThrumHavoc3]);
const THRUM_AERO = new ActionGroup([ThrumAeroPlunge, ThrumAeroFinal],
  "Thrum of All Sounds: Aero Plunge + Silencing Blade");

const ER_ROTATION_MDPS = new Rotation([
  Intro, BA1234, Skill1, Skill2, OvershockHold, Liberation,
  JUMP,THRUM_AERO.hit(-1),
  JUMP,THRUM_AERO.hit(-1),
  JUMP,THRUM_AERO.hit(-1),
  JUMP,THRUM_AERO.insta(),
  SUHSIN, Outro,
]);

export const ROVER_ELECTRO = new Loadout({
  id: 13091,
  resonator: ROVER_ELECTRO_RESONATOR,
  weapons: [EMERALD_OF_GENESIS, BLAZING_BRILLIANCE, RED_SPRING, UNSPOKEN_RUE, FEATHER_EDGE],
  echoes: new Echoes({
    sets: [
    new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC),
    //new EchoLoadout(SUHSIN_MAINSLOT, ELECTRIC_REFLECTION_5PC),
    new EchoLoadout(SOULFRAYER_MAINSLOT, ELECTRIC_REFLECTION_5PC).requires(HSIN_RESONATOR),
    new EchoLoadout(SUHSIN_MAINSLOT, SWORN_VIGIL_5PC),
    //new EchoLoadout(SOUL_OF_DESPAIR, SWORN_VIGIL_5PC),
  ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Electro3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.Skill, Substat.AtkPct, Substat.FlatAtk,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Skill, Substat.FlatAtk,
      Substat.Liberation, Substat.Basic),
  }),
    rotation: ER_ROTATION,
  sequences: [
    ER_S1, ER_S2,
    ER_S3, ER_S4, ER_S5, ER_S6
  ],
});

export const ROVER_ELECTRO_MDPS = new Loadout({
  id: 13092,
  resonator: ROVER_ELECTRO_RESONATOR,
  weapons: [BLAZING_BRILLIANCE, EMERALD_OF_GENESIS, RED_SPRING, UNSPOKEN_RUE, FEATHER_EDGE],
  echoes: new Echoes({
    sets: [
    new EchoLoadout(SUHSIN_MAINSLOT, SWORN_VIGIL_5PC),
  ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Electro3,
      Mainstat.ATK1),
    substats: substats(Substat.CritRate, Substat.CritDmg, Substat.Skill, Substat.AtkPct, Substat.FlatAtk,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Skill, Substat.FlatAtk,
      Substat.Liberation, Substat.Basic),
  }),
  rotation: ER_ROTATION_MDPS,
  sequences: [ER_S1, ER_S2, ER_S3, ER_S4, ER_S5, ER_S6],
});
