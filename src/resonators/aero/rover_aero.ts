import { Rarity, Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { coordinatedBuff } from "../../engine/hooks/buffs.js";
import { onAction, runningAction, applyCurrent, applyTeam, revokeTeam, applyEnemy, revokeEnemy, revokeCurrent, stacksOfEnemy, maxStackIncrease, isHeld, asSource, addStat, currentCast, forte1, queue } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { DODGE, Action } from "../../engine/def/action.js";
import { SWAPIN } from "../../engine/def/markers.js";
import { AERO_EROSION, SPECTRO_FRAZZLE, HAVOC_BANE, FUSION_BURST, GLACIO_CHAFE, ELECTRO_FLARE, HEALS, heal } from "../../engine/def/status.js";
import { BLOODPACTS_PLEDGE, BLOODPACT_AERO_AMP } from "../../weapons/standard.js";
import { FEATHER_EDGE } from "../../weapons/battlepass.js";
import { REJUV_5PC, HERON_MAINSLOT, MOONLIT_CLOUDS_5PC, BELL_BORNE_GEOCHELONE_MAINSLOT, FALLACY, BELL_BORNE_GEOCHELONE, HERON, FALLACY_MAINSLOT } from "../../echoes/jinzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { FLEURDELYS_MAINSLOT, WINDWARD_5PC, FLEURDELYS } from "../../echoes/rinascita.js";
import { tuneBreak, SWORD_BREAK } from "../../engine/def/tunebreak.js";
import { timed } from "../timed.js";
import FRAMES from "../../../import/1408.json" with { type: "json" };

function roverAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Aero, scaling: Scaling.Atk, ...def });
}

const CLOUDBURST_READY = new Buff({ name: "Aero Rover: Cloudburst Dance Ready" });

const BA1 = roverAction("Wind Cutter 1", timed(FRAMES["1408001 AM_W_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded }));
const BA2 = roverAction("Wind Cutter 2", timed(FRAMES["1408002 AM_W_Attack02"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA1] }));
const HA = roverAction("Wind Cutter", timed(FRAMES["1408101 AM_W_Attack10"], { cast: Cast.Heavy }));
const BA3 = roverAction("Wind Cutter 3", timed(FRAMES["1408003 AM_W_Attack03"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA2, HA] }));
const MA = roverAction("Wind Cutter Plunge", timed(FRAMES["1408007 AM_AirAttack_End02 midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, endPosition: Position.Grounded }));
const BA4 = roverAction("Wind Cutter 4", timed(FRAMES["1408004 AM_W_Attack04"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA3, MA] }));
const DC = roverAction("Wind Cutter", timed(FRAMES["1408010 AM_W_Attack03_Child"], { cast: Cast.DodgeCounter }));
const RazorWind = roverAction("Razor Wind", timed(FRAMES["1408103 AM_W_Attack04_1"],
  { cast: Cast.Heavy, after: [BA3, DC, HA], endPosition: Position.Midair,
  updateBuffs: () => applyCurrent(CLOUDBURST_READY, 1) }));

const Skill = roverAction("Awakening Gale", timed(FRAMES["1408201 AM_Skill01"],
  { cast: Cast.Skill, castPosition: Position.Grounded, endPosition: Position.Midair, cooldown: 60 * 3,
  updateBuffs: () => applyCurrent(CLOUDBURST_READY, 1) }));
const CONVERT_TO_EROSION = {
  updateDebuffs: () => {
    let removed = 0;
    for (const status of [SPECTRO_FRAZZLE, HAVOC_BANE, FUSION_BURST, GLACIO_CHAFE, ELECTRO_FLARE]) {
      removed += stacksOfEnemy(status);
      revokeEnemy(status);
    }
    if (removed > 0) applyEnemy(AERO_EROSION, removed);
  },
};
const SkyfallSeverance = roverAction("Skyfall Severance", timed(FRAMES["1408204 AM_W_Attack11"],
  { cast: Cast.Skill, castPosition: Position.Midair, cooldown: 60 * 12, bullets: [{ hit: 1, ...CONVERT_TO_EROSION },
  { hit: 2, ...CONVERT_TO_EROSION }, { hit: 3, ...CONVERT_TO_EROSION }, { hit: 4, ...CONVERT_TO_EROSION }] }));
const UNBOUND_SWAP_WINDOW: Buff = new Buff({
  name: "Aero Rover: Unbound Flow Swap Window",
  duration: 25,
  updateBuffs: () => {
    if (!currentCast().swapOut || forte1() < 60) return;
    revokeCurrent(UNBOUND_SWAP_WINDOW);
    applyCurrent(UNBOUND_SWAP_QUEUED, 1);
  },
});
const UNBOUND_SWAP_QUEUED = new Buff({ name: "Aero Rover: Unbound Flow 2 Queued" });

const UnboundFlow1 = roverAction("Unbound Flow 1", timed(FRAMES["1408202 AM_Skill02"],
    { cast: Cast.Skill, inputPriority: 1, minForte1: 120, node: Node.Forte, afterAction: () => {
    revokeCurrent(UNBOUND_SWAP_WINDOW);
    if (!isHeld(UNBOUND_SWAP_QUEUED)) return;
    revokeCurrent(UNBOUND_SWAP_QUEUED);
    queue(UnboundFlow2Swap);
  }, bullets: [{ hitFrame: 0, element: null, type: null, subtype: null, updateDebuffs: () => {
      if (!isHeld(AR_S2)) return;
      applyCurrent(HEALS, 1);
      revokeTeam(S2_HEALS);
      applyTeam(S2_HEALS, S2_HEALS.maxStacks);
    } }, { hitFrame: 3, element: null, type: null, subtype: null, updateDebuffs: () => applyCurrent(UNBOUND_SWAP_WINDOW,
      1) }] }));
const UnboundFlow2 = roverAction("Unbound Flow 2", timed(FRAMES["1408203 AM_Skill03"],
  { cast: Cast.Skill, inputPriority: 2, after: [UnboundFlow1], node: Node.Forte }));
const UnboundFlow2Swap = UnboundFlow2.onInput(Input.None);

const Liberation = roverAction("Omega Storm", timed(FRAMES["1408301 AM_Burst01"], { cast: Cast.Liberation,
  cooldown: 60 * 24, bullets: [{ hitFrame: 151, element: null, type: null, subtype: null,
  updateDebuffs: () => applyCurrent(HEALS, 1) }] }));
const Intro = roverAction("Relentless Squall", timed(FRAMES["1408401 AM_SkillQTE"],
  { cast: Cast.Intro, endPosition: Position.Midair, updateBuffs: () => applyCurrent(CLOUDBURST_READY, 1) }));

const Cloudburst1 = roverAction("Cloudburst Dance 1", timed(FRAMES["1408005 AM_W_Attack05"],
  { cast: Cast.Basic, inputPriority: 1, after: [Skill, Intro, RazorWind], castPosition: Position.Midair,
  holds: CLOUDBURST_READY, updateBuffs: () => revokeCurrent(CLOUDBURST_READY), node: Node.Forte, type: Type.Skill,
  bullets: [{ hitFrame: 0, element: null, type: null, subtype: null, updateDebuffs: () => applyCurrent(HEALS, 1) }] }));
const Cloudburst2 = roverAction("Cloudburst Dance 2", timed(FRAMES["1408006 AM_W_Attack06"],
  { cast: Cast.Basic, inputPriority: 2, after: [Cloudburst1], castPosition: Position.Midair, node: Node.Forte,
  type: Type.Skill, bullets: [{ hitFrame: 0, element: null, type: null, subtype: null,
  updateDebuffs: () => applyCurrent(HEALS, 1) }] }));
const Outro = roverAction("Storm's Echo", { cast: Cast.Outro,
  updateBuffs: () => applyTeam(AEOLIAN_REALM, 1)
});

const SAND_IN_THE_STORM = new Buff({
  name: "Inherent: Sand in the Storm",
  duration: 60 * 10,
  stats: [[Stat.BonusAtk, 20]],
});
const AR_INHERENT_1 = new Inherent({
  name: "Inherent: Sand in the Storm",
  grants: [{ on: onAction(Intro), buff: SAND_IN_THE_STORM }],
});
const AR_INHERENT_2 = new Inherent({ 
  name: "Inherent: Boundless Winds"
});

const AEOLIAN_REALM = new Buff({
  name: "Aero Rover: Aeolian Realm",
  duration: 60 * 30,
  updateDebuffs: () => maxStackIncrease(AERO_EROSION, 3),
});

const S4_SKILL_BONUS = new Buff({
  name: "Aero Rover S4: Boundaries Shatter in an Instant",
  duration: 60 * 5,
  stats: [[Stat.DmgBonus, 15, Type.Skill]],
});

const AR_S1 = new Sequence({ name: "Aero Rover S1: Storm Subsides in the Void" });

const S2_HEALS = coordinatedBuff("Aero Rover S2: Glimmers Fade into the Dark (heals)", 30, () => ROVER_AERO_RESONATOR,
  heal, { every: 3 });
const AR_S2 = new Sequence({ name: "Aero Rover S2: Glimmers Fade into the Dark" });

const AR_S3 = new Sequence({
  name: "Aero Rover S3: Illusions Collapse in a Grip",
  stats: [[Stat.DmgBonus, 15, Attribute.Aero]],
});

const AR_S4 = new Sequence({
  name: "Aero Rover S4: Boundaries Shatter in an Instant",
  updateBuffs: () => {
    if (runningAction(Cloudburst1) || runningAction(Cloudburst2)) applyCurrent(S4_SKILL_BONUS, 1);
  },
});

const AR_S5 = new Sequence({
  name: "Aero Rover S5: Life and Death Intertwine",
  applyStats: () => { if (runningAction(Liberation)) addStat(Stat.MulMv, 20); },
});

const AR_S6 = new Sequence({
  name: "Aero Rover S6: All Crumble in the Wind",
  applyStats: () => {
    if (runningAction(UnboundFlow1) || runningAction(UnboundFlow2)) addStat(Stat.MulMv, 30);
  },
});

const ROVER_AERO_TALENTS = new Talent({
  name: "Aero Rover: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.HealingBonus, 12]],
});

export const ROVER_AERO_RESONATOR = new Resonator({
  id: 1406,
  body: Body.MaleM,
  release: 2.2,
  name: "Aero Rover",
  altName: "Rover: Aero",
  stats: [[Stat.BaseHp, 10775], [Stat.BaseAtk, 437.5], [Stat.BaseDef, 1136.6646]],
  talent: ROVER_AERO_TALENTS,
  inherent1: AR_INHERENT_1,
  inherent2: AR_INHERENT_2,
  element: Attribute.Aero,
  weapon: WeaponType.Sword,
  color: "#6fd6b0",
  actions: [BA1, BA2, BA2.onInput(Input.SwapIn, timed(FRAMES["1408002 AM_W_Attack02"],
    { castPosition: Position.Grounded })), BA3, BA4, HA, RazorWind, MA,
    MA.swapIn(), DC, Skill, SkyfallSeverance, Cloudburst1,
    Cloudburst2, UnboundFlow1, UnboundFlow2, Liberation, Intro, Outro, tuneBreak(90, 90, [0, 91], [0, 70],
    SWORD_BREAK)],
  maxEnergy: 15000,
  maxForte1: 120,
  tier: Rarity.FreeS6,

  updateBuffs: () => {
    const rank = BLOODPACTS_PLEDGE.findIndex((w) => isHeld(w));
    if (!(runningAction(UnboundFlow1) || runningAction(UnboundFlow2)) || rank < 0) return;
    asSource(BLOODPACTS_PLEDGE[rank]!, () => applyTeam(BLOODPACT_AERO_AMP[rank]!, 1));
  },

});

const AR_ROTATION = new Rotation([
  SWAPIN, BA2, Skill,
  Intro, Cloudburst1, Cloudburst2, SkyfallSeverance,  MA, BA4,
  FALLACY, BELL_BORNE_GEOCHELONE, HERON.insta(DODGE), FLEURDELYS,
  Liberation,
  Skill, Cloudburst1, Cloudburst2, MA, BA4,
  UnboundFlow1.insta(), Outro,
]);

export const ROVER_AERO = new Loadout({
  id: 14061,
  resonator: ROVER_AERO_RESONATOR,
  weapons: [BLOODPACTS_PLEDGE[4]!, FEATHER_EDGE],
  echoes: new Echoes({
    sets: [
    new EchoLoadout(FALLACY_MAINSLOT, REJUV_5PC),
    new EchoLoadout(BELL_BORNE_GEOCHELONE_MAINSLOT, REJUV_5PC),
    new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC),
    new EchoLoadout(BELL_BORNE_GEOCHELONE_MAINSLOT, MOONLIT_CLOUDS_5PC),
    new EchoLoadout(FLEURDELYS_MAINSLOT, WINDWARD_5PC),
  ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Aero3, Mainstat.ATK1),
    substats: substats(Substat.CritRate, Substat.CritDmg, Substat.Skill, Substat.AtkPct, Substat.FlatAtk,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.Skill, Substat.AtkPct, Substat.FlatAtk,
      Substat.Liberation, Substat.Basic),
  }),
    rotation: AR_ROTATION,
  sequences: [AR_S1, AR_S2, AR_S3, AR_S4, AR_S5, AR_S6],
});
