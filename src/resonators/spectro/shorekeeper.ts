import { Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, Position, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { runningAction, currentTeam, casting, queue, applyOn, applyTeam, applyCurrent, addBuff, revokeBuff, stacksOfTeam, isHeld, revokeTeam, revokeCurrent, addGain as addResource, addStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { DODGE, JUMP, ActionGroup, Action } from "../../engine/def/action.js";
import { SWAPIN_OPENER, SWAPIN } from "../../engine/def/markers.js";
import { HEALS, heal } from "../../engine/def/status.js";
import { STELLAR_SYMPHONY } from "../../weapons/rectifier.js";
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

function skAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Spectro, scaling: Scaling.Atk, ...def });
}

const REALM_LIFE = [new Buff({ duration: 60 * 30 }), new Buff({ duration: 60 * 40 })];
const stellarealm = (stage: string, stats: [Stat, number][]): Buff => new Buff({
  name: `Shorekeeper: ${stage} Stellarealm`, stats });
const OUTER_REALM = stellarealm("Outer", []);
const INNER_REALM = stellarealm("Inner", [[Stat.CritRate, 12.5]]);
const SUPERNAL_REALM = stellarealm("Supernal", [[Stat.CritRate, 12.5], [Stat.CritDmg, 25]]);
const REALMS = [OUTER_REALM, INNER_REALM, SUPERNAL_REALM];
const realmStage = (): number => REALMS.findIndex((realm) => stacksOfTeam(realm) > 0) + 1;
function endRealm(): void {
  for (const buff of [...REALM_LIFE, ...REALMS, SK_S2_TEAM]) revokeTeam(buff);
}

const REALM_HEALS: Buff = new Buff({
  name: "Shorekeeper: Stellarealm (heals)",
  tickOwner: () => SHOREKEEPER_RESONATOR,
  tick: {
    every: 60 * 3,
    fire: () => {
      if (!realmStage()) {
        revokeTeam(REALM_HEALS);
        return;
      }
      applyOn(SHOREKEEPER_RESONATOR, heal);
    },
  },
});

const Butterfly = skAction("Forte - Flare Star Butterfly", { node: Node.Forte, type: Type.Basic, bullets: [
    { hitFrame: 36, commitFrame: 0, mv: 3729, energy: 59, concerto: 100 },
  ]});

const CORES: Buff[] = [1, 2, 3, 4, 5].map((n) => {
  const core: Buff = new Buff({
    name: `Collapsed Core ${n}`,
    duration: 60 * 6,
    tick: { every: 60 * 6, fire: () => queue(Butterfly) },
  });
  return core;
});

const CONSUMED_STARS = [42, 45, 48, 53, 56].map((hitFrame, k) => skAction(`Forte - Flare Star Butterfly ${k + 1}`,
  { node: Node.Forte, type: Type.Basic, bullets: [
    { hitFrame, commitFrame: 0, mv: 3729, energy: 59, concerto: 100 },
  ]}));

const turnCores = (): void => {
  const held = CORES.filter((core) => isHeld(core));
  held.forEach((core, k) => {
    queue(CONSUMED_STARS[k]!);
    revokeCurrent(core);
  });
};

const collapseCore = (): void => {
  const free = CORES.find((core) => !isHeld(core));
  if (free) applyCurrent(free, 1);
  else queue(Butterfly);
};

const BA1 = skAction("Origin Calculus 1", { cast: Cast.Basic, castPosition: Position.Grounded, animFrames: 23,
  animPriority: { 0: 2 }, bullets: [
    { hitFrame: 15, mv: 3178, energy: 50, concerto: 160, offtune: 2664, forte1: 1, updateDebuffs: collapseCore },
  ]});

const DC = skAction("Origin Calculus", { cast: Cast.DodgeCounter,
  animFrames: 33, animPriority: { 0: 2 }, castPriority: 2, bullets: [
    { hitFrame: 8, mv: 8748, energy: 138, concerto: 440, offtune: 4400, forte1: 1, updateDebuffs: collapseCore },
    { hitFrame: 20, mv: 8748, energy: 138, concerto: 440, offtune: 4400, updateDebuffs: collapseCore },
  ]});

const MA = skAction("Origin Calculus Plunge", { cast: Cast.Basic, castStamina: -3000, castPosition: Position.Midair,
  maxForte1: 4, endPosition: Position.Grounded, animFrames: 50, animPriority: { 0: 6, 50: 2 }, castPriority: 6,
  bullets: [
    { hitFrame: 46, mv: 7396, energy: 155, concerto: 500, offtune: 4960, forte1: 1, updateDebuffs: collapseCore },
  ]});

const Skill = skAction("Chaos Theory", { cast: Cast.Skill, animFrames: 39, animPriority: { 0: 4, 39: 2 },
  castPriority: 5, cooldown: 60 * 16, bullets: [
    { hitFrame: 16, element: null, type: null, subtype: null, updateDebuffs: () => applyCurrent(HEALS, 1) },
    { hitFrame: 55, commitFrame: 17, mv: 3131, energy: 200, concerto: 200, offtune: 1050 },
    { hitFrame: 58, commitFrame: 17, mv: 3131, energy: 200, concerto: 200, offtune: 1050 },
    { hitFrame: 60, commitFrame: 17, mv: 3131, energy: 200, concerto: 200, offtune: 1050 },
    { hitFrame: 63, commitFrame: 17, mv: 3131, energy: 200, concerto: 200, offtune: 1050 },
    { hitFrame: 65, commitFrame: 17, mv: 3131, energy: 200, concerto: 200, offtune: 1050 },
  ], castConcerto: 2000});

const Illation = skAction("Illation", { cast: Cast.Heavy, castStamina: -2500, minForte1: 5, animFrames: 48,
  animPriority: { 0: 4 }, castPriority: 4, node: Node.Forte, bullets: [
    { hitFrame: 22, commitFrame: 5, mv: 1897, energy: 40, offtune: 1272 },
    { hitFrame: 34, commitFrame: 5, mv: 1897, energy: 40, offtune: 1272 },
    { hitFrame: 46, commitFrame: 5, mv: 1897, energy: 40, offtune: 1272 },
    { hitFrame: 58, commitFrame: 5, mv: 1897, energy: 40, offtune: 1272 },
    { hitFrame: 64, commitFrame: 5, mv: 1897, energy: 40, offtune: 1272 },
  ], castConcerto: 600, castForte1: -5, updateBuffs: turnCores});

const Transmutation = skAction("Transmutation", { cast: Cast.Basic, castStamina: -3000, castPosition: Position.Midair,
  minForte1: 5, endPosition: Position.Grounded, animFrames: 50, animPriority: { 0: 6, 50: 2 }, castPriority: 6,
  node: Node.Forte, bullets: [
    { hitFrame: 46, mv: 7396, energy: 155, offtune: 4960 },
  ], castConcerto: 600, castForte1: -5, updateBuffs: turnCores});
const BA2 = skAction("Origin Calculus 2", { cast: Cast.Basic, inputPriority: 1, after: [BA1, MA, Transmutation, Skill],
  castPosition: Position.Grounded, animFrames: 33, animPriority: { 0: 2 }, bullets: [
    { hitFrame: 8, mv: 2386, energy: 38, concerto: 120, offtune: 2000, forte1: 1, updateDebuffs: collapseCore },
    { hitFrame: 20, mv: 2386, energy: 38, concerto: 120, offtune: 2000, updateDebuffs: collapseCore },
  ]});
const BA3 = skAction("Origin Calculus 3", { cast: Cast.Basic, inputPriority: 1, after: [BA2], animFrames: 47,
  animPriority: { 0: 2 }, bullets: [
    { hitFrame: 20, mv: 2332, energy: 37, concerto: 118, offtune: 1955, updateDebuffs: collapseCore },
    { hitFrame: 29, commitFrame: 20, mv: 2332, energy: 37, concerto: 118, offtune: 1955, forte1: 1 },
    { hitFrame: 38, commitFrame: 20, mv: 2332, energy: 37, concerto: 118, offtune: 1955, forte1: 1 },
  ]});
const BA4 = skAction("Origin Calculus 4", { cast: Cast.Basic, inputPriority: 1, after: [BA3], animFrames: 52,
  animPriority: { 0: 2 }, bullets: [
    { hitFrame: 25, mv: 7272, energy: 115, concerto: 366, offtune: 6096, forte1: 1, updateDebuffs: collapseCore },
  ]});

const FHA = new ActionGroup([Illation]);
const FMA = new ActionGroup([Transmutation]);

const Liberation = skAction("End Loop", { cast: Cast.Liberation, animFrames: 207, timestop: [0, 207],
  motionStop: [0, 207], cooldown: 60 * 25, castEnergy: -17500, updateBuffs: () => {
    endRealm();
    applyTeam(REALM_LIFE[isHeld(SK_S1) ? 1 : 0]!, 1);
    applyTeam(OUTER_REALM, 1);
    if (isHeld(SK_S2)) applyTeam(SK_S2_TEAM, 1);
    revokeTeam(REALM_HEALS);
    applyTeam(REALM_HEALS, 1);
  }
});

const Intro = skAction("Enlightenment", { cast: Cast.Intro, qteFrames: 40,
  animFrames: 85, blocks: { swap: 65 }, animPriority: { 85: 2 }, castPriority: 10, motionStop: [0, 36],
  type: Type.Skill, bullets: [
    { hitFrame: 38, element: null, type: null, subtype: null, updateDebuffs: () => applyCurrent(HEALS, 1) },
    { hitFrame: 82, commitFrame: 44, mv: 4530, energy: 200, concerto: 200, offtune: 2279 },
    { hitFrame: 85, commitFrame: 44, mv: 4530, energy: 200, concerto: 200, offtune: 2279 },
    { hitFrame: 87, commitFrame: 44, mv: 4530, energy: 200, concerto: 200, offtune: 2279 },
    { hitFrame: 90, commitFrame: 44, mv: 4530, energy: 200, concerto: 200, offtune: 2279 },
    { hitFrame: 92, commitFrame: 44, mv: 4530, energy: 200, concerto: 200, offtune: 2279 },
  ]});
const EIntro = skAction("Discernment", { cast: Cast.Intro, qteFrames: 142,
  inputPriority: 1, holds: SUPERNAL_REALM, animFrames: 215, castPriority: 10, timestop: [0, 142], motionStop: [0, 141],
  type: Type.Liberation, scaling: Scaling.Hp, bullets: [
    { hitFrame: 143, mv: 1964, energy: 334, offtune: 24414 },
    { hitFrame: 144, element: null, type: null, subtype: null, updateDebuffs: () => applyCurrent(HEALS, 1) },
    { hitFrame: 155, commitFrame: 143, mv: 1964, energy: 334, offtune: 24414 },
    { hitFrame: 167, commitFrame: 143, mv: 1964, energy: 334, offtune: 24414 },
  ], castConcerto: 1000, applyStats: () => { addStat(Stat.CritRate, 100); }, updateBuffs: () => {
    if (isHeld(SK_S1)) return;
    endRealm();
    const rover = currentTeam().slots.find((s) => s.resonator?.name.includes("Rover"))?.resonator;
    if (rover) revokeBuff(rover, SK_ROVER_GRAVITATION);
  }
});

const Outro = skAction("Binary Butterfly", { cast: Cast.Outro, animFrames: 0,
  updateBuffs: () => applyTeam(SK_OUTRO, 1)
});

const SK_OUTRO = new Buff({
  name: "Shorekeeper: Outro",
  duration: 60 * 30,
  stats: [[Stat.Amp, 15]],
});

const SK_ROVER_GRAVITATION = new Buff({
  name: "Inherent: Self Gravitation",
  applyStats: () => { if (realmStage()) addStat(Stat.ER, 10); },
});

const SK_INHERENT_2 = new Inherent({
  name: "Inherent: Self Gravitation",
  applyStats: () => {
    if (realmStage()) addStat(Stat.ER, 10);
  },
  updateGlobal: () => {
    if (!realmStage()) return;
    const rover = currentTeam().slots.find((s) => s.resonator?.name.includes("Rover"))?.resonator;
    if (rover) addBuff(rover, SK_ROVER_GRAVITATION);
  },
});

const SK_INHERENT_1 = new Inherent({ name: "Inherent: Life Entwined" });

const SK_S1 = new Sequence({ name: "Shorekeeper S1: Unspoken Conjecture" });

const SK_S2_TEAM = new Buff({
  name: "Shorekeeper S2: Night's Gift and Refusal",
  stats: [[Stat.BonusAtk, 40]],
});

const SK_S2 = new Sequence({ name: "Shorekeeper S2: Night's Gift and Refusal" });

const SK_S3 = new Sequence({
  name: "Shorekeeper S3: Infinity Awaits Me",
  updateBuffs: () => { if (runningAction(Liberation)) addResource({ concerto: 2000 }); },
});

const SK_S4 = new Sequence({
  name: "Shorekeeper S4: Overflowing Quietude",
  applyStats: () => { if (runningAction(Skill)) addStat(Stat.HealingBonus, 70); },
});

const SK_S5 = new Sequence({ name: "Shorekeeper S5: Echoes in Silence" });

const SK_S6 = new Sequence({
  name: "Shorekeeper S6: To the New World",
  applyStats: () => { if (runningAction(EIntro)) { addStat(Stat.MulMv, 42); addStat(Stat.CritDmg, 500); } },
});

const SHOREKEEPER_TALENTS = new Talent({
  name: "Shorekeeper: Talents",
  stats: [
    [Stat.BonusHp, 11.9999997],
    [Stat.HealingBonus, 12],
  ],
});

const SHOREKEEPER_RESONATOR = new Resonator({
  id: 1505,
  body: Body.FemaleM,
  release: 1.3,
  name: "Shorekeeper",
  altName: "The Shorekeeper",
  stats: [[Stat.BaseHp, 16712.5], [Stat.BaseAtk, 287.5], [Stat.BaseDef, 1099.998]],
  talent: SHOREKEEPER_TALENTS,
  inherent1: SK_INHERENT_1,
  inherent2: SK_INHERENT_2,
  element: Attribute.Spectro,
  weapon: WeaponType.Rectifier,
  color: "#728cf3",
  actions: [BA1, BA1.swapIn(), BA2, BA3, BA4, DC, MA, MA.swapIn(), Skill, Illation, Transmutation,
    Transmutation.swapIn(), Liberation, Intro,
    EIntro, Outro],
  maxEnergy: 17500,
  maxForte1: 5,
  updateGlobal: () => {
    const stage = realmStage();
    if (!stage) return;
    if (!REALM_LIFE.some((life) => stacksOfTeam(life) > 0)) {
      endRealm();
      return;
    }
    if (!casting(Cast.Outro) || stage === REALMS.length) return;
    revokeTeam(REALMS[stage - 1]!);
    applyTeam(REALMS[stage]!, 1);
  },
  updateBuffs: () => {
    if (runningAction(Liberation)) applyCurrent(HEALS, 1);
  },

});

const BA1234 = new ActionGroup([BA1, BA2, BA3, BA4]);
const BA123 = new ActionGroup([BA1, BA2, BA3]);
const BA23 = new ActionGroup([BA2, BA3]);
const BA12 = new ActionGroup([BA1, BA2]);

const SK_LOOP = new Rotation([
  SWAPIN_OPENER,
  BA123, Liberation, Skill, BA23, FHA.commit(0, DODGE),
  FALLACY, SPACETREK_EXPLORER, FORMRENDER,
  BA123, FHA.commit(0, JUMP), MA.insta(), Outro,

  SWAPIN,
  BA12, Skill.commit(0, DODGE), BA123.noBreak(), FHA.commit(0, DODGE), BA123, FHA.commit(0, JUMP),
  FALLACY, SPACETREK_EXPLORER, FORMRENDER, Liberation, MA.insta(), Outro,

  Intro, EIntro,
  BA12, Skill, 
  FALLACY, SPACETREK_EXPLORER, FORMRENDER, Liberation,
  BA12.hit(1), FHA.commit(0, JUMP), MA.insta(), Outro,

  Intro.firstIntro(),
  BA123, Skill, 
  FALLACY, SPACETREK_EXPLORER, FORMRENDER, Liberation,
  BA12.hit(1), FHA.commit(0, JUMP), MA.insta(), Outro,
]);

const SK_LOOP_S3 = new Rotation([
  SWAPIN_OPENER,
  BA123, Liberation, Skill, BA23, FHA.commit(0, DODGE),
  FALLACY, SPACETREK_EXPLORER, FORMRENDER, Outro,

  SWAPIN,
  BA12, Skill.commit(0, DODGE), BA123.noBreak(), FHA.commit(0, DODGE), BA123, FHA.commit(0, JUMP),
  FALLACY, SPACETREK_EXPLORER, FORMRENDER, Liberation, MA.insta(), Outro,

  Intro, EIntro,
  BA12, Skill,
  FALLACY, SPACETREK_EXPLORER, FORMRENDER, Liberation,
  BA12.hit(1), FHA.commit(0, JUMP), MA.insta(), Outro,

  Intro.firstIntro(),
  BA123, Skill,
  FALLACY, SPACETREK_EXPLORER, FORMRENDER, Liberation,
  BA12.hit(1), FHA.commit(0, JUMP), MA.insta(), Outro,
]);

const SK_LOOP_S3_SHORT = new Rotation([
  SWAPIN_OPENER,
  BA123, Liberation, Skill, BA23, FHA.commit(0, DODGE),
  FALLACY, SPACETREK_EXPLORER, FORMRENDER, Outro,

  SWAPIN,
  BA12, Skill.commit(0, DODGE), BA123.noBreak(), FHA.commit(0, DODGE), BA123, FHA.commit(0, JUMP),
  FALLACY, SPACETREK_EXPLORER, FORMRENDER, Liberation, MA.insta(), Outro,

  Intro, EIntro,
  BA12, Skill,
  FALLACY, SPACETREK_EXPLORER, FORMRENDER, Liberation, Outro,

  Intro.firstIntro(),
  BA123, Skill,
  FALLACY, SPACETREK_EXPLORER, FORMRENDER, Liberation, Outro,
]);

export const SHOREKEEPER = new Loadout({
  id: 15051,
  minEr: 240,
  resonator: SHOREKEEPER_RESONATOR,
  weapons: [STELLAR_SYMPHONY, VARIATION],
  echoes: new Echoes({
    sets: [
    new EchoLoadout(FALLACY_MAINSLOT, REJUV_5PC),
    new EchoLoadout(SPACETREK_EXPLORER_MAINSLOT, STARRY_RADIANCE_5PC).requires(JINGRAN_RESONATOR),
    new EchoLoadout(FORMRENDER_MAINSLOT, TINGED_YEARNING_5PC).requires(JINHSI_RESONATOR, SUOMING_RESONATOR,
      HSIN_RESONATOR),
    //new EchoLoadout(BELL_BORNE_GEOCHELONE_MAINSLOT, MOONLIT_CLOUDS_5PC),
    //new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC),
  ],
    mainstats: [mainstats(Mainstat.HP4, Mainstat.ER3, Mainstat.ER3, Mainstat.HP1, Mainstat.HP1)],
    substats: substats(Substat.Er, Substat.CritDmg, Substat.CritRate, Substat.Liberation, Substat.HpPct, Substat.Heavy),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.Er, Substat.Liberation, Substat.HpPct,
      Substat.Heavy, Substat.Basic),
  }),
  sequences: [SK_S1, SK_S2, SK_S3, SK_S4, SK_S5, SK_S6],
  rotation: { 0: SK_LOOP, 3: [SK_LOOP_S3, SK_LOOP_S3_SHORT, SK_LOOP] },
});

export const SHOREKEEPER_PRESSES = { BA1, BA2, BA3, BA4, MA, Skill, FHA, FMA, Liberation, Outro, Intro, EIntro, BA123,
  BA23, BA12 };
