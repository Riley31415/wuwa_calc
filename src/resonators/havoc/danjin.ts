import { Rarity, Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Debuff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { casting, onAction, runningAction, currentHit, queueQTE, applyCurrent, applyTeam, applyEnemy, revokeCurrent, revokeTeam, isHeld, stacksOfEnemy, addGain, forte1, addStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { ActionGroup, Action, SUCCESSFUL_DODGE } from "../../engine/def/action.js";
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

const MA = danjinAction("Mid-air - Execution Plunge", { castStamina: -3000, input: Input.Basic,
  castPosition: Position.Midair,
  endPosition: Position.Grounded, animFrames: 62, animPriority: { 50: 2 }, castPriority: 6, node: Node.Normal,
  cast: Cast.Basic, type: Type.Basic, bullets: [{ hitFrame: 36, mv: 9861, energy: 51, concerto: 100,
    offtune: 9600 }]});
const HA = danjinAction("Heavy - Execution", { castStamina: -2000, input: Input.BasicHold, animFrames: 40,
  castPriority: 2,
  node: Node.Normal, cast: Cast.Heavy, type: Type.Heavy, bullets: [
    { hitFrame: 9, mv: 3712, energy: 58, concerto: 70, offtune: 1786 },
    { hitFrame: 13, commitFrame: 12, mv: 3712, energy: 58, concerto: 70, offtune: 1786 },
    { hitFrame: 17, commitFrame: 16, mv: 3712, energy: 58, concerto: 70, offtune: 1786 },
  ]});
const DC = danjinAction("Dodge Counter - Ruby Shades", { inputPriority: 10, input: Input.Basic,
  after: [SUCCESSFUL_DODGE], animFrames: 43,
  castPriority: 2, node: Node.Normal, cast: Cast.DodgeCounter, type: Type.Basic, bullets: [
    { hitFrame: 6, mv: 6362, energy: 100, concerto: 60, offtune: 1600 },
    { hitFrame: 15, mv: 6362, energy: 100, concerto: 60, offtune: 1600 },
    { hitFrame: 29, mv: 6362, energy: 100, concerto: 60, offtune: 1600 },
  ], ...READY_EROSION });

const CarmineGleam = danjinAction("Skill - Carmine Gleam", { input: Input.Skill, animFrames: 29, castPriority: 2,
  node: Node.Skill, cast: Cast.Skill, type: Type.Skill, bullets: [
    { hitFrame: 12, mv: 3818, energy: 60, offtune: 1480 },
    { hitFrame: 15, element: null, type: null, subtype: null, concerto: 800, forte1: 5 },
    { hitFrame: 21, mv: 3818, energy: 60, offtune: 1480 },
    { hitFrame: 25, element: null, type: null, subtype: null, forte1: 5 },
  ]});

const Chaoscleave = danjinAction("Forte Heavy - Chaoscleave", { castStamina: -2000, input: Input.BasicHold,
  inputPriority: 11,
  minForte1: 60,
  animFrames: 72, castPriority: 2,
  node: Node.Forte, cast: Cast.Heavy, type: Type.Heavy, bullets: [
    { hitFrame: 9, commitFrame: 8, mv: 5965, energy: 200, offtune: 1654,
      updateDebuffs: () => applyCurrent(HEALS, 1) },
    { hitFrame: 17, commitFrame: 15, mv: 5965, energy: 200, offtune: 1654 },
    { hitFrame: 24, commitFrame: 23, mv: 5965, energy: 200, offtune: 1654 },
    { hitFrame: 31, commitFrame: 30, mv: 5965, energy: 200, offtune: 1654 },
    { hitFrame: 39, commitFrame: 38, mv: 5965, energy: 200, offtune: 1654 },
    { hitFrame: 46, commitFrame: 45, mv: 5965, energy: 200, offtune: 1654 },
    { hitFrame: 62, commitFrame: 61, mv: 5965, energy: 200, offtune: 1654 },
  ], castConcerto: 5000, resetForte1: true
});
const Scatterbloom = danjinAction("Forte Heavy - Scatterbloom", { input: Input.Basic, inputPriority: 10,
  after: [Chaoscleave], animFrames: 49, castPriority: 2, bullets: [{ hitFrame: 19, mv: 17893, energy: 600,
  offtune: 5360 }], node: Node.Forte, cast: Cast.Heavy, type: Type.Heavy});
const FullChaoscleave = danjinAction("Forte Heavy - Chaoscleave (Full Energy)", { castStamina: -2000,
  input: Input.BasicHold,
  inputPriority: 12, minForte1: 120,
  animFrames: 72, castPriority: 2,
  node: Node.Forte, cast: Cast.Heavy, type: Type.Heavy, bullets: [
    { hitFrame: 9, commitFrame: 8, mv: 14315, energy: 200, offtune: 1654,
      updateDebuffs: () => applyCurrent(HEALS, 1) },
    { hitFrame: 17, commitFrame: 15, mv: 14315, energy: 200, offtune: 1654 },
    { hitFrame: 24, commitFrame: 23, mv: 14315, energy: 200, offtune: 1654 },
    { hitFrame: 31, commitFrame: 30, mv: 14315, energy: 200, offtune: 1654 },
    { hitFrame: 39, commitFrame: 38, mv: 14315, energy: 200, offtune: 1654 },
    { hitFrame: 46, mv: 14315, energy: 200, offtune: 1654 },
    { hitFrame: 62, commitFrame: 61, mv: 14315, energy: 200, offtune: 1654 },
  ], castForte1: -120, castConcerto: 5000,
});

const BA1 = danjinAction("Basic - Execution 1", { input: Input.Basic, castPosition: Position.Grounded, animFrames: 16,
  castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
    bullets: [{ hitFrame: 9, mv: 5726, energy: 90,
  concerto: 108, offtune: 1680 }]});
const BA2 = danjinAction("Basic - Execution 2", { input: Input.Basic, inputPriority: 1, after: [BA1], animFrames: 25,
  castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 10, mv: 5885, energy: 92, concerto: 111, offtune: 2960 }], ...READY_EROSION });
const BA3 = danjinAction("Basic - Execution 3", { input: Input.Basic, inputPriority: 1, after: [BA2], animFrames: 28,
  castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 12, mv: 7953, energy: 125, concerto: 150, offtune: 3120 }],
  updateBuffs: () => applyCurrent(SANGUINE_READY, 1),
});

// NOTE 40.5 forte for sanguine pulse 123, not sure on individual
const SanguinePulse1 = danjinAction("Skill - Sanguine Pulse 1", { input: Input.Skill, inputPriority: 1, after: [BA3],
  holds: SANGUINE_READY, animFrames: 33, castPriority: 2, node: Node.Skill, cast: Cast.Skill, type: Type.Skill,
  bullets: [
    { hitFrame: 8, mv: 5607, energy: 150, concerto: 800, offtune: 1880, forte1: 5 },
    { hitFrame: 20, mv: 5607, energy: 150, offtune: 1880, forte1: 5 },
  ]});
const SanguinePulse2 = danjinAction("Skill - Sanguine Pulse 2", { input: Input.Skill, inputPriority: 1,
  after: [SanguinePulse1], holds: SANGUINE_READY, animFrames: 37, castPriority: 2, node: Node.Skill, cast: Cast.Skill,
  type: Type.Skill, bullets: [
    { hitFrame: 4, mv: 4295, energy: 100, offtune: 1413 },
    { hitFrame: 6, element: null, type: null, subtype: null, forte1: 5 },
    { hitFrame: 8, mv: 4295, energy: 100, offtune: 1413, forte1: 5 },
    { hitFrame: 9, element: null, type: null, subtype: null, concerto: 800 },
    { hitFrame: 24, mv: 4295, energy: 100, offtune: 1413, forte1: 5 },
  ]});
const SanguinePulse3 = danjinAction("Skill - Sanguine Pulse 3", { input: Input.Skill, inputPriority: 1,
  after: [SanguinePulse2], holds: SANGUINE_READY, animFrames: 59, castPriority: 2, node: Node.Skill, cast: Cast.Skill,
  type: Type.Skill, bullets: [
    { hitFrame: 6, mv: 6442, energy: 133, offtune: 2133, forte1: 5 },
    { hitFrame: 9, element: null, type: null, subtype: null, concerto: 800 },
    { hitFrame: 16, mv: 6442, energy: 133, offtune: 2133, forte1: 5 },
    { hitFrame: 36, mv: 6442, energy: 133, offtune: 2133 },
    { hitFrame: 44, element: null, type: null, subtype: null, forte1: 5 },
  ]});
const FullScatterbloom = danjinAction("Heavy - Scatterbloom (Full Energy)", { input: Input.BasicHold, inputPriority: 10,
  after: [FullChaoscleave], animFrames: 49, castPriority: 2, node: Node.Forte, cast: Cast.Heavy, type: Type.Heavy,
  bullets: [{ hitFrame: 19, mv: 42943, energy: 600, offtune: 5360 }]});

const Liberation = danjinAction("Liberation - Crimson Bloom", { input: Input.Liberation, animFrames: 192,
  castPriority: 10, timestop: [0, 195], motionStop: [0, 180], cooldown: 60 * 16, node: Node.Liberation,
  cast: Cast.Liberation, type: Type.Liberation, bullets: [
    { hitFrame: 74, mv: 4909, offtune: 3840 },
    { hitFrame: 80, mv: 4909, offtune: 3840 },
    { hitFrame: 91, mv: 4909, offtune: 3840 },
    { hitFrame: 95, mv: 4909, offtune: 3840 },
    { hitFrame: 102, mv: 4909, offtune: 3840 },
    { hitFrame: 106, mv: 4909, offtune: 3840 },
    { hitFrame: 120, mv: 4909, offtune: 3840 },
    { hitFrame: 128, mv: 4909, offtune: 3840 },
    { hitFrame: 169, mv: 39265, offtune: 30720 },
  ], castEnergy: -10000 });

const Intro = danjinAction("Intro - Vindication", { input: Input.Intro, endPosition: Position.Grounded, qteFrames: 62,
  animFrames: 103, blocks: { swap: 92 }, animPriority: { 99: 1 }, castPriority: 11, motionStop: [4, 51],
    node: Node.Intro,
  cast: Cast.Intro, type: Type.Intro, bullets: [
    { hitFrame: 54, mv: 4971, energy: 250, offtune: 3060 },
    { hitFrame: 64, mv: 4971, energy: 250, offtune: 3060 },
    { hitFrame: 73, mv: 4971, energy: 250, offtune: 3060 },
    { hitFrame: 81, mv: 4971, energy: 250, offtune: 3060 },
  ], castEnergy: 1000, ...READY_EROSION });
const CrimsonErosion1 = danjinAction("Skill - Crimson Erosion 1", { input: Input.Skill, inputPriority: 1,
  after: [BA2, DC, Intro], holds: EROSION_READY, animFrames: 37, castPriority: 2, node: Node.Skill, cast: Cast.Skill,
  type: Type.Skill, bullets: [
    { hitFrame: 10, mv: 6442, energy: 125, concerto: 800, offtune: 2120, forte1: 5 },
    { hitFrame: 18, mv: 6442, energy: 125, offtune: 2120, forte1: 5 },
  ]});
const CrimsonErosion2 = danjinAction("Skill - Crimson Erosion 2", {
  input: Input.Skill, inputPriority: 1, after: [CrimsonErosion1], holds: EROSION_READY, animFrames: 46, castPriority: 2,
  node: Node.Skill, cast: Cast.Skill, type: Type.Skill, bullets: [
    { hitFrame: 11, mv: 5965, energy: 125, concerto: 800, offtune: 2000, forte1: 10,
      updateDebuffs: () => applyEnemy(INCINERATING_WILL, 1) },
    { hitFrame: 20, mv: 5965, energy: 125, offtune: 2000 },
  ],
});
const Outro = danjinAction("Outro - Duality", {
  animFrames: 0,
  cast: Cast.Outro, input: Input.SwapOut, minConcerto: 10000, castConcerto: -10000,
  updateBuffs: () => queueQTE(DANJIN_OUTRO),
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
    FullScatterbloom.onInput(Input.Basic), Liberation, Intro, Outro, tuneBreak(91, 90, [0, 91], [0, 70], SWORD_BREAK)],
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

const BA123 = new ActionGroup("Basic - Execution 123", [BA1, BA2, BA3]);
const Crimson12 = new ActionGroup("Skill - Crimson Erosion 12", [CrimsonErosion1, CrimsonErosion2])
const Sanguine123 = new ActionGroup("Skill - Sanguine Pulse 123", [SanguinePulse1, SanguinePulse2, SanguinePulse3])
const Forte12 = new ActionGroup("Forte Heavy - Chaoscleave + Scatterbloom", [Chaoscleave, Scatterbloom])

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
