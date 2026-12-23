import { Rarity, Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Debuff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { casting, onAction, runningAction, currentHit, queueQTE, applyCurrent, applyTeam, applyEnemy, revokeCurrent, revokeTeam, isHeld, stacksOfEnemy, addGain, forte1, addStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { ActionGroup, Action } from "../../engine/def/action.js";
import { tuneBreak, SWORD_BREAK } from "../../engine/def/tunebreak.js";
import { HEALS } from "../../engine/def/status.js";
import { EMERALD_OF_GENESIS } from "../../weapons/standard.js";
import { BLAZING_BRILLIANCE, EMERALD_SENTENCE } from "../../weapons/sword.js";
import { LUMINGLOSS, FEATHER_EDGE } from "../../weapons/battlepass.js";
import { NM_HERON_MAINSLOT, MIDNIGHT_VEIL_5PC, NM_HERON } from "../../echoes/rinascita.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { CROWNLESS_MAINSLOT, HAVOC_ECLIPSE_5PC, HERON_MAINSLOT, MOONLIT_CLOUDS_5PC, REJUV_5PC, HERON, FALLACY, CROWNLESS_1, FALLACY_MAINSLOT } from "../../echoes/jinzhou.js";
import { timed } from "../timed.js";
import FRAMES from "../../../import/1602.json" with { type: "json" };

function danjinAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Havoc, scaling: Scaling.Atk, ...def });
}

const EROSION_READY: Buff = new Buff({
  name: "Danjin: Crimson Erosion Ready",
  updateBuffs: () => {
    if (casting(Cast.TuneBreak)) return;
    if (!runningAction(BA2) && !runningAction(DC) && !runningAction(Intro) && !runningAction(CrimsonErosion1))
      revokeCurrent(EROSION_READY);
  },
});
const SANGUINE_READY: Buff = new Buff({
  name: "Danjin: Sanguine Pulse Ready",
  updateBuffs: () => {
    if (casting(Cast.TuneBreak)) return;
    if (!runningAction(BA3) && !runningAction(SanguinePulse1) && !runningAction(SanguinePulse2))
      revokeCurrent(SANGUINE_READY);
  },
});
const READY_EROSION = { updateBuffs: () => applyCurrent(EROSION_READY, 1) };

const MA = danjinAction("Execution Plunge", timed(FRAMES["1602021 AM_AirAttack_End midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, endPosition: Position.Grounded }));
const HA = danjinAction("Execution", timed(FRAMES["1602100 AM_Burst_Attack01"], { cast: Cast.Heavy }));
const DC = danjinAction("Ruby Shades", timed(FRAMES["1602024 AM_LimitAttack"], { cast: Cast.DodgeCounter,
  ...READY_EROSION }));

const CarmineGleam = danjinAction("Carmine Gleam", timed(FRAMES["1602200 AM_NewSkill01_1"], { cast: Cast.Skill }));

const Chaoscleave = danjinAction("Chaoscleave", timed(FRAMES["1602101 AM_Burst_Attack02"],
  { cast: Cast.Heavy, inputPriority: 11, minForte1: 60, node: Node.Forte, castEnergy: 0,
  bullets: [{ hit: 1, updateDebuffs: () => applyCurrent(HEALS, 1) }] }));
const Scatterbloom = danjinAction("Scatterbloom", timed(FRAMES["1602102 AM_Burst_Attack03"],
  { cast: Cast.Heavy, input: Input.Basic, inputPriority: 10, after: [Chaoscleave], node: Node.Forte }));
const FullChaoscleave = danjinAction("Chaoscleave (Full Energy)", timed(FRAMES["1602103 AM_Burst_Attack02_FallPower"],
  { cast: Cast.Heavy, inputPriority: 12, minForte1: 120, node: Node.Forte,
  bullets: [{ hit: 1, updateDebuffs: () => applyCurrent(HEALS, 1) }] }));

const BA1 = danjinAction("Execution 1", timed(FRAMES["1602001 AM_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded }));
const BA2 = danjinAction("Execution 2", timed(FRAMES["1602002 AM_Attack02"], { inputPriority: 1, after: [BA1],
  cast: Cast.Basic, ...READY_EROSION }));
const BA3 = danjinAction("Execution 3", timed(FRAMES["1602003 AM_Attack03"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA2], updateBuffs: () => applyCurrent(SANGUINE_READY, 1) }));

// NOTE 40.5 forte for sanguine pulse 123, not sure on individual
const SanguinePulse1 = danjinAction("Sanguine Pulse 1", timed(FRAMES["1602204 AM_NewSkill03_1"],
  { cast: Cast.Skill, inputPriority: 1, after: [BA3], holds: SANGUINE_READY }));
const SanguinePulse2 = danjinAction("Sanguine Pulse 2", timed(FRAMES["1602205 AM_NewSkill03_2"],
  { cast: Cast.Skill, inputPriority: 1, after: [SanguinePulse1], holds: SANGUINE_READY }));
const SanguinePulse3 = danjinAction("Sanguine Pulse 3", timed(FRAMES["1602206 AM_NewSkill03_3"],
  { cast: Cast.Skill, inputPriority: 1, after: [SanguinePulse2], holds: SANGUINE_READY, bullets: [{ at: "forte1" },
  { at: "forte1" }, { at: "forte1" }, { at: "concerto" }] }));
const FullScatterbloom = danjinAction("Scatterbloom (Full Energy)", timed(FRAMES["1602104 AM_Burst_Attack03_FullPower"],
  { cast: Cast.Heavy, input: [Input.BasicHold,
  Input.Basic], inputPriority: 10, after: [FullChaoscleave], node: Node.Forte }));

const Liberation = danjinAction("Crimson Bloom", timed(FRAMES["1602301 AM_Burst01"], { cast: Cast.Liberation,
  cooldown: 60 * 16 }));

const Intro = danjinAction("Vindication", timed(FRAMES["1602501 AM_SkillQte"], { cast: Cast.Intro, castEnergy: 1000,
  ...READY_EROSION }));
const CrimsonErosion1 = danjinAction("Crimson Erosion 1", timed(FRAMES["1602202 AM_NewSkill02_1"],
  { cast: Cast.Skill, inputPriority: 1, after: [BA2, DC, Intro], holds: EROSION_READY }));
const CrimsonErosion2 = danjinAction("Crimson Erosion 2", timed(FRAMES["1602203 AM_NewSkill02_2"],
  { cast: Cast.Skill, inputPriority: 1, after: [CrimsonErosion1], holds: EROSION_READY,
  bullets: [{ hit: 1, updateDebuffs: () => applyEnemy(INCINERATING_WILL, 1) }] }));
const Outro = danjinAction("Duality", { cast: Cast.Outro, totalFrames: 0,
  updateBuffs: () => queueQTE(DANJIN_OUTRO)
});

const INCINERATING_WILL = new Debuff({
  name: "Danjin: Incinerating Will", duration: 60 * 12,
  applyStats: () => { if (isHeld(DANJIN_RESONATOR)) addStat(Stat.DmgBonus, 20); },
});

const OVERFLOW = new Buff({
  name: "Inherent: Overflow",
  duration: 60 * 5,
  stats: [[Stat.DmgBonus, 30, Type.Heavy]],
});
const DJ_INHERENT_OVERFLOW = new Inherent({
  name: "Inherent: Overflow",
  grants: [{ on: onAction(SanguinePulse3), buff: OVERFLOW }],
});

const CRIMSON_LIGHT = new Buff({
  name: "Inherent: Crimson Light",
  applyStats: () => { if (runningAction(CrimsonErosion1)) addStat(Stat.DmgBonus, 20); },
  updateDebuffs: () => { if (runningAction(CrimsonErosion1)) addGain({ forte1: currentHit().forte1 }); },
  updateBuffs: () => { if (!runningAction(CrimsonErosion1)) revokeCurrent(CRIMSON_LIGHT); },
});
const DJ_INHERENT_CRIMSON_LIGHT = new Inherent({
  name: "Inherent: Crimson Light",
  grants: [{ on: onAction(DC), buff: CRIMSON_LIGHT }],
});

const DANJIN_OUTRO = new Buff({
  name: "Danjin: Outro",
  duration: 60 * 14,
  stats: [[Stat.Amp, 23, Attribute.Havoc]],
  lostOnSwap: true,
});

const DANJIN_TALENTS = new Talent({
  name: "Danjin: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.DmgBonus, 12, Attribute.Havoc]],
});

const DANJIN_RESONATOR = new Resonator({
  id: 1602,
  body: Body.FemaleM,
  release: 1.0,
  name: "Danjin",
  talent: DANJIN_TALENTS,
  inherent1: DJ_INHERENT_OVERFLOW,
  inherent2: DJ_INHERENT_CRIMSON_LIGHT,
  element: Attribute.Havoc,
  weapon: WeaponType.Sword,
  color: "#a83250",
  actions: [BA1, BA1.swapIn(), BA2, BA3, MA, MA.swapIn(), HA, DC, CarmineGleam, CrimsonErosion1, CrimsonErosion2,
    SanguinePulse1, SanguinePulse2, SanguinePulse3, Chaoscleave, Scatterbloom, FullChaoscleave, FullScatterbloom,
    Liberation, Intro, Outro, tuneBreak(91, 90, [0, 91], [0, 70], SWORD_BREAK)],
  maxEnergy: 10000,
  maxForte1: 120,
  tier: Rarity.FreeS6,

  stats: [[Stat.BaseHp, 9437.5], [Stat.BaseAtk, 262.5], [Stat.BaseDef, 1148.8868]],
});

const DJ_S1_STACKS = new Buff({
  name: "Danjin S1: Crimson Heart of Justice", maxStacks: 6, duration: 60 * 6,
  stats: [[Stat.BonusAtk, 5]], perStack: true,
});
const DJ_S1 = new Sequence({
  name: "Danjin S1: Crimson Heart of Justice",
  updateDebuffs: () => {
    if (stacksOfEnemy(INCINERATING_WILL) > 0) applyCurrent(DJ_S1_STACKS, 1);
  },
});

const DJ_S2 = new Sequence({
  name: "Danjin S2: Dusted Mirror",
  applyStats: () => { if (stacksOfEnemy(INCINERATING_WILL)) addStat(Stat.DmgBonus, 20); },
});

const DJ_S3 = new Sequence({
  name: "Danjin S3: Fleeting Blossom",
  stats: [[Stat.DmgBonus, 30, Type.Liberation]],
});

const DJ_S4_ACTIVE = new Buff({
  name: "Danjin S4: Solitary Carnation",
  stats: [[Stat.CritRate, 15]],
});
const DJ_S4 = new Sequence({
  name: "Danjin S4: Solitary Carnation",
  updateBuffs: () => {
    if (forte1() > 60) applyCurrent(DJ_S4_ACTIVE, 1);
    else if (!runningAction(Chaoscleave) && !runningAction(FullChaoscleave) && !runningAction(Scatterbloom) &&
      !runningAction(FullScatterbloom)) revokeCurrent(DJ_S4_ACTIVE);
  },
});

const DJ_S5 = new Sequence({
  name: "Danjin S5: Reigning Blade",
  stats: [[Stat.DmgBonus, 30, Attribute.Havoc]],
});

const DJ_S6_TEAM = new Buff({
  name: "Danjin S6: Bloodied Jade",
  duration: 60 * 20,
  stats: [[Stat.BonusAtk, 20]],
  afterAction: () => { if (casting(Cast.Intro) && isHeld(DANJIN_RESONATOR)) revokeTeam(DJ_S6_TEAM); },
});
const DJ_S6 = new Sequence({
  name: "Danjin S6: Bloodied Jade",
  updateBuffs: () => { if (runningAction(Chaoscleave) || runningAction(FullChaoscleave)) applyTeam(DJ_S6_TEAM, 1); },
});

const BA123 = new ActionGroup([BA1, BA2, BA3]);
const Crimson12 = new ActionGroup([CrimsonErosion1, CrimsonErosion2])
const Sanguine123 = new ActionGroup([SanguinePulse1, SanguinePulse2, SanguinePulse3])
const Forte12 = new ActionGroup([Chaoscleave, Scatterbloom], "Chaoscleave + Scatterbloom")

const DJ_ROTATION = new Rotation([
  Intro, Crimson12,
  Liberation,
  CarmineGleam, BA123,
  Sanguine123,
  Forte12,
  NM_HERON.insta(), HERON.insta(), FALLACY, CROWNLESS_1, Outro,
]);

export const DANJIN = new Loadout({
  id: 16021,
  resonator: DANJIN_RESONATOR,
  weapons: [EMERALD_OF_GENESIS, EMERALD_SENTENCE, BLAZING_BRILLIANCE, LUMINGLOSS, FEATHER_EDGE],
  echoes: new Echoes({
    sets: [new EchoLoadout(NM_HERON_MAINSLOT, MIDNIGHT_VEIL_5PC),
    new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC),
    new EchoLoadout(FALLACY_MAINSLOT, REJUV_5PC),
    new EchoLoadout(CROWNLESS_MAINSLOT, HAVOC_ECLIPSE_5PC),
  ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Havoc3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Heavy, Substat.FlatAtk,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Heavy, Substat.FlatAtk,
      Substat.Liberation, Substat.Skill),
  }),
    rotation: DJ_ROTATION,
  sequences: [DJ_S1, DJ_S2, DJ_S3, DJ_S4, DJ_S5, DJ_S6],
});
