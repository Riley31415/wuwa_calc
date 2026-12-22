import { Rarity, Stat, Attribute, WeaponType, Type, Subtype, Cast, Input, Node, Scaling, BuffTarget, Position, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { casting, currentCast, onAction, runningAction, isType, elapsed, queue, queueOn, queueQTE, applyCurrent, applyTeam, revokeTeam, stacksOfTeam, removeStackTeam, revokeCurrent, addGain, frozenStacks, addStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { DODGE, ActionGroup, Action } from "../../engine/def/action.js";
import { ActionField } from "../../engine/def/field.js";
import { STATIC_MIST, CADENZA, NEW_STD_PISTOL } from "../../weapons/standard.js";
import { HERON_MAINSLOT, STONEWALL_BRACER_MAINSLOT, MOONLIT_CLOUDS_5PC, HERON, STONEWALL_BRACER_1 } from "../../echoes/jinzhou.js";
import { JINGRAN_RESONATOR } from "./jingran.js";
import { EMPYREAN_ANTHEM_5PC, HECATE_MAINSLOT, HECATE } from "../../echoes/rinascita.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { THE_LAST_DANCE } from "../../weapons/pistol.js";
import { THUNDERBOLT } from "../../weapons/battlepass.js";

function mortefiAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Fusion, scaling: Scaling.Atk, ...def });
}

const BA1 = mortefiAction("Impromptu Show 1", { cast: Cast.Basic, castPosition: Position.Grounded, animFrames: 21,
  bullets: [{ hitFrame: 12, mv: 4830, energy: 86, concerto: 277, offtune: 2800, forte1: 5 }]});
const BA2 = mortefiAction("Impromptu Show 2", { cast: Cast.Basic, inputPriority: 1, after: [BA1], animFrames: 35,
  bullets: [
    { hitFrame: 10, mv: 4078, energy: 73, concerto: 234, offtune: 2360, forte1: 5 },
    { hitFrame: 18, mv: 4078, energy: 73, concerto: 234, offtune: 2360, forte1: 5 },
  ]});
const BA3 = mortefiAction("Impromptu Show 3", { cast: Cast.Basic, inputPriority: 1, after: [BA2], animFrames: 40,
  bullets: [{ hitFrame: 24, mv: 10730, energy: 192, concerto: 616, offtune: 6160, forte1: 10 }]});
const BA4 = mortefiAction("Impromptu Show 4", { cast: Cast.Basic, inputPriority: 1, after: [BA3], animFrames: 91,
  bullets: [
    { hitFrame: 18, mv: 2102, energy: 37, concerto: 120, offtune: 1200, forte1: 2 },
    { hitFrame: 24, mv: 2102, energy: 37, concerto: 120, offtune: 1200, forte1: 2 },
    { hitFrame: 30, mv: 2102, energy: 37, concerto: 120, offtune: 1200, forte1: 2 },
    { hitFrame: 36, mv: 2102, energy: 37, concerto: 120, offtune: 1200, forte1: 2 },
    { hitFrame: 54, mv: 12693, energy: 228, concerto: 729, offtune: 7280, forte1: 17 },
  ]});

const HA = mortefiAction("Impromptu Show", { cast: Cast.Heavy, castPriority: 2,
  bullets: [{ hitFrame: 0, mv: 16701, energy: 240, concerto: 768,
  offtune: 9600 }] });
const MA1 = mortefiAction("Impromptu Show 1", { cast: Cast.Basic, castStamina: -500, castPosition: Position.Midair,
  animFrames: 11, castPriority: 2,
  bullets: [{ hitFrame: 0, mv: 2325, energy: 41, concerto: 100, offtune: 1360, forte1: 2 }]});
const MA2 = mortefiAction("Impromptu Show 2", { cast: Cast.Basic, castStamina: -500, inputPriority: 1, after: [MA1],
  castPosition: Position.Midair, animFrames: 11, castPriority: 2,
  bullets: [{ hitFrame: 0, mv: 2325, energy: 41, concerto: 100, offtune: 1360, forte1: 2 }]});
const DC = mortefiAction("Impromptu Show", { cast: Cast.DodgeCounter,
  animFrames: 48, animPriority: { 7: 2 }, castPriority: 8,
  bullets: [{ hitFrame: 32, mv: 19498, energy: 350, concerto: 640, offtune: 6400, forte1: 20 }]});

const Skill = mortefiAction("Passionate Variation", { cast: Cast.Skill, animFrames: 46, animPriority: { 22: 3 },
  castPriority: 4, cooldown: 60 * 14, bullets: [{ hitFrame: 16, mv: 20876, energy: 1000,
    offtune: 7200, forte1: 40 }], castConcerto: 1800, updateBuffs: () => applyCurrent(PASSIONATE_TAIL, 1)
});

const FSkill = mortefiAction("Fury Fugue", { cast: Cast.Skill, inputPriority: 1, minForte1: 100, animFrames: 67,
  animPriority: { 41: 3 }, castPriority: 4, node: Node.Forte,
  bullets: [{ hitFrame: 20, mv: 32605, energy: 1000, offtune: 8000 }], castConcerto: 1800, castForte1: -100});

const Liberation = mortefiAction("Violent Finale", { cast: Cast.Liberation, animFrames: 120, timestop: [0, 120],
  motionStop: [0, 64], cooldown: 60 * 20, bullets: [{ hitFrame: 62, mv: 15905, offtune: 96000 }], castEnergy: -12500,
  updateBuffs: () => { revokeCurrent(VIBRATO); applyTeam(BURNING_RHAPSODY, 28); }
});
const MARCATO_FIELD = new ActionField("Mortefi: Burning Rhapsody");
const ACTION_MARCATO = mortefiAction("Liberation - Marcato", {
  node: Node.Liberation, type: Type.Liberation, subtype: Subtype.Coordinated, bullets: [{ hitFrame: 32, mv: 3181 }],
    field: MARCATO_FIELD,
  updateBuffs: () => applyCurrent(VIBRATO, 1),
});
const ACTION_MARCATO_PAIRED = ACTION_MARCATO.paired();
const ACTION_S5_MARCATO = mortefiAction("Liberation - Marcato (S5 Funerary Quartet)", {
  node: Node.Liberation, type: Type.Liberation, subtype: Subtype.Coordinated, bullets: [{ hitFrame: 0, mv: 3181 }],
  updateBuffs: () => applyCurrent(VIBRATO, 1),
  applyStats: () => addStat(Stat.DmgBonus, -50),
});

const Intro = mortefiAction("Dissonance", { cast: Cast.Intro, qteFrames: 50,
  animFrames: 90, blocks: { swap: 90 }, motionStop: [4, 49],
  bullets: [{ hitFrame: 44, mv: 16899, energy: 1000, offtune: 8000, forte1: 60 }]});
const Outro = mortefiAction("Rage Transposition", { cast: Cast.Outro, animFrames: 0,
  updateBuffs: () => queueQTE(MORTEFI_OUTRO)
});

const PASSIONATE_TAIL = new Buff({
  name: "Mortefi: Passionate Variation",
  duration: 60 * 5,
  updateDebuffs: () => { if (casting(Cast.Basic)) addGain({ forte1: 7 }); },
});

const BURNING_RHAPSODY = new Buff({
  name: "Mortefi: Burning Rhapsody",
  // More than the Liberation's own 28 stacks means S4's 20 are in, and with them its 17s
  maxStacks: 48, duration: (n) => 60 * (n > 28 ? 17 : 10),
  field: MARCATO_FIELD,
  updateBuffs: () => {
    if (!elapsed()) return;
    const heavy = casting(Cast.Heavy);
    const press = currentCast();
    if (!heavy && !(casting(Cast.Basic) && press.bullets.length > 0)) return;
    const n = Math.min(3, stacksOfTeam(BURNING_RHAPSODY));
    for (let i = 0; i < n; i++) {
      queueOn(MORTEFI_RESONATOR, ACTION_MARCATO);
      if (heavy) queueOn(MORTEFI_RESONATOR, ACTION_MARCATO_PAIRED);
    }
    removeStackTeam(BURNING_RHAPSODY, n);
  },
});

const VIBRATO = new Buff({
  name: "Inherent: Rhythmic Vibrato",
  maxStacks: 50,
  applyStats: () => { if (isType(Subtype.Coordinated)) addStat(Stat.DmgBonus, 1.5 * frozenStacks()); },
});

const HARMONIC_CONTROL = new Buff({
  name: "Inherent: Harmonic Control",
  duration: 60 * 8,
  applyStats: () => { if (runningAction(FSkill)) addStat(Stat.DmgBonus, 25); },
});
const MO_INHERENT_1 = new Inherent({
  name: "Inherent: Harmonic Control",
  grants: [{ on: onAction(Skill), buff: HARMONIC_CONTROL }],
});

const MO_INHERENT_2 = new Inherent({ name: "Inherent: Rhythmic Vibrato" });

const MORTEFI_OUTRO = new Buff({
  name: "Mortefi: Outro",
  duration: 60 * 14,
  stats: [[Stat.Amp, 38, Type.Heavy]],
  lostOnSwap: true,
});

const S6_TEAM_ATK = new Buff({
  name: "Mortefi S6: Apoplectic Instrumental",
  duration: 60 * 20,
  stats: [[Stat.BonusAtk, 20]],
  afterAction: () => { if (runningAction(Intro)) revokeTeam(S6_TEAM_ATK); },
});

const MORTEFI_S1 = new Sequence({
  name: "Mortefi S1: Solitary Etude",
  updateGlobal: () => {
    if (!casting(Cast.Skill) || stacksOfTeam(BURNING_RHAPSODY) === 0) return;
    queueOn(MORTEFI_RESONATOR, ACTION_MARCATO);
    queueOn(MORTEFI_RESONATOR, ACTION_MARCATO_PAIRED);
  },
});

const MORTEFI_S2 = new Sequence({
  name: "Mortefi S2: Hypocritical Hymn",
  updateBuffs: () => { if (casting(Cast.Echo)) addGain({ energy: 1000 }); },
});

const MORTEFI_S3 = new Sequence({
  name: "Mortefi S3: Flaming Recitativo",
  stats: [[Stat.CritDmg, 30, Subtype.Coordinated]],
});

const MORTEFI_S4 = new Sequence({
  name: "Mortefi S4: Cathartic Waltz",
  grants: [{ on: onAction(Liberation), buff: BURNING_RHAPSODY, stacks: 20, to: BuffTarget.Team }],
});

const MORTEFI_S5 = new Sequence({
  name: "Mortefi S5: Funerary Quartet",
  updateDebuffs: () => {
    if (runningAction(Skill) || runningAction(FSkill)) for (let i = 0; i < 4; i++) queue(ACTION_S5_MARCATO);
  },
});

const MORTEFI_S6 = new Sequence({
  name: "Mortefi S6: Apoplectic Instrumental",
  grants: [{ on: onAction(Liberation), buff: S6_TEAM_ATK, to: BuffTarget.Team }],
});

const MORTEFI_TALENTS = new Talent({
  name: "Mortefi: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.DmgBonus, 12, Attribute.Fusion]],
});

const MORTEFI_RESONATOR = new Resonator({
  id: 1204,
  body: Body.MaleXL,
  release: 1.0,
  name: "Mortefi",
  talent: MORTEFI_TALENTS,
  inherent1: MO_INHERENT_1,
  inherent2: MO_INHERENT_2,
  element: Attribute.Fusion,
  weapon: WeaponType.Pistols,
  color: "#d7370f",
  actions: [BA1, BA2, BA3, BA4, BA4.onInput(Input.SwapIn, { castPosition: Position.Grounded }), HA, MA1, MA1.swapIn(),
    MA2, DC, Skill, FSkill, Liberation, Intro, Outro],
  maxEnergy: 12500,
  maxForte1: 100,
  tier: Rarity.FreeS6,

  stats: [[Stat.BaseHp, 10025], [Stat.BaseAtk, 250], [Stat.BaseDef, 1136.6646]],
});

const BA1234 = new ActionGroup([BA1, BA2, BA3, BA4]);

const MO_ROTATION = new Rotation([
  Intro, Skill, FSkill.commit(0, DODGE),
  BA1234,
  FSkill,
  Liberation,
  HERON.insta(), STONEWALL_BRACER_1.insta(), HECATE, Outro,
]);

export const MORTEFI = new Loadout({
  id: 12041,
  resonator: MORTEFI_RESONATOR,
  weapons: [STATIC_MIST, CADENZA, NEW_STD_PISTOL, THE_LAST_DANCE, THUNDERBOLT],
  echoes: new Echoes({
    sets: [
    new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC),
    new EchoLoadout(STONEWALL_BRACER_MAINSLOT, MOONLIT_CLOUDS_5PC).requires(JINGRAN_RESONATOR),
    new EchoLoadout(HECATE_MAINSLOT, EMPYREAN_ANTHEM_5PC),
  ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Fusion3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Liberation, Substat.Skill),
  }),
    rotation: MO_ROTATION,
  sequences: [MORTEFI_S1, MORTEFI_S2, MORTEFI_S3, MORTEFI_S4, MORTEFI_S5, MORTEFI_S6],
});
