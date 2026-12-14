import { Stat, Attribute, WeaponType, Type, Genre, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { GameBuff, GameTag, DurationPolicy, FormationPolicy, Attr, Calculation, ExtraEffect, PROTAGONIST } from "../../engine/def/gamebuff.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { runningAction, casting, queue, applyOn, applyTeam, applyCurrent, stacksOfTeam, isHeld, revokeTeam, revokeCurrent, addGain as addResource, addStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { ActionGroup, Action, SUCCESSFUL_DODGE } from "../../engine/def/action.js";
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

/* ----------------------------------------------------------------------------------- actions */

function skAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Spectro, scaling: Scaling.Atk, ...def });
}

/* The Stellarealm as the game's rows hold it. End Loop's GA closes any realm, then opens one on the realm summon
 * (here the team): its 30s clock, and the team's In Stellarealm, under which each stage's tag stands. */
const REALM_UP = new GameTag("Shorekeeper: Stellarealm up");
const REALM_GONE = new GameTag("Shorekeeper: Stellarealm gone");
const IN_REALM = new GameTag("Shorekeeper: in Stellarealm");
const SK_SELF = new GameTag("Shorekeeper");
const SK_S2_TAG = new GameTag("Shorekeeper: S2");
const STAGE_TAGS = [1, 2, 3].map((n) => new GameTag(`Shorekeeper: Stellarealm ${n}`));

/** The realm's lifetime, on the summon: 30s, 40s under S1 (+10s), whichever End Loop opened. */
const REALM_ROWS = [
  new GameBuff({ id: 1505402004, durationPolicy: DurationPolicy.HasDuration, durationMagnitude: 30,
    grantedTags: [REALM_UP], removalTagRequirements: [REALM_GONE] }),
  new GameBuff({ id: 1505402044, durationPolicy: DurationPolicy.HasDuration, durationMagnitude: 40,
    grantedTags: [REALM_UP], removalTagRequirements: [REALM_GONE] }),
];
/** Discernment ending the realm, a moment on the team. */
const REALM_END = new GameBuff({ id: 1505402006, durationPolicy: DurationPolicy.HasDuration, durationMagnitude: 0.1,
  formationPolicy: FormationPolicy.Team, grantedTags: [REALM_GONE] });
const IN_REALM_ROW = new GameBuff({ id: 1505402110, durationPolicy: DurationPolicy.HasDuration,
  formationPolicy: FormationPolicy.Team, grantedTags: [IN_REALM] });
/** Outer, Inner, Supernal: each a tag the team holds while In Stellarealm, the lower ones kept as it climbs. */
const STAGES = ["Outer", "Inner", "Supernal"].map((stage, k) => new GameBuff({
  id: 1505404001 + k, name: `Shorekeeper: ${stage} Stellarealm`, durationPolicy: DurationPolicy.Infinite,
  formationPolicy: FormationPolicy.Team, grantedTags: [STAGE_TAGS[k]!], ongoingTagRequirements: [IN_REALM],
}));
/** Inner: 0.01% Crit Rate per 0.2% of her ER, up to 12.5%; Supernal: 0.01% Crit DMG per 0.1%, up to 25%. Both
 *  read her ER as the realm opens. */
const REALM_CRIT = new GameBuff({
  id: 1505402120, name: "Shorekeeper: Inner Stellarealm", durationPolicy: DurationPolicy.HasDuration,
  formationPolicy: FormationPolicy.Team, gameAttributeId: Attr.Crit, modifierMagnitude: 10000,
  calculationPolicy: [Calculation.Attribute, Attr.EnergyEfficiency, 1, 1, 1, 0, 20, 1250],
  ongoingTagRequirements: [STAGE_TAGS[1]!],
});
const REALM_CRIT_DMG = new GameBuff({
  id: 1505402130, name: "Shorekeeper: Supernal Stellarealm", durationPolicy: DurationPolicy.HasDuration,
  formationPolicy: FormationPolicy.Team, gameAttributeId: Attr.CritDamage, modifierMagnitude: 10000,
  calculationPolicy: [Calculation.Attribute, Attr.EnergyEfficiency, 1, 1, 1, 0, 10, 2500],
  ongoingTagRequirements: [STAGE_TAGS[2]!],
});
/** S2: "+40% ATK" for the team in the realm, put up only by a Shorekeeper holding S2's tag. */
const SK_S2_ATK = new GameBuff({
  id: 1505402140, name: "Shorekeeper S2: Night's Gift and Refusal", durationPolicy: DurationPolicy.HasDuration,
  formationPolicy: FormationPolicy.Team, gameAttributeId: Attr.Atk, modifierMagnitude: 4000,
  calculationPolicy: [Calculation.Base], applicationSourceTagRequirements: [SK_S2_TAG],
});
const SK_S2_ROW = new GameBuff({ id: 1505900210, durationPolicy: DurationPolicy.Infinite, grantedTags: [SK_S2_TAG] });
const SK_SELF_ROW = new GameBuff({ id: 1505000002, durationPolicy: DurationPolicy.Infinite, grantedTags: [SK_SELF] });
const inRealm = (): boolean => stacksOfTeam(IN_REALM_ROW) > 0;

/** What the realm summon holds up on the team, and goes with it. */
const REALM_HELD = [IN_REALM_ROW, ...STAGES, REALM_CRIT, REALM_CRIT_DMG, SK_S2_ATK];
/** End Loop: the old realm closed, a new one opened at Outer, its rows reading her ER on her next hit. */
function openRealm(): void {
  for (const row of [...REALM_ROWS, ...REALM_HELD]) revokeTeam(row);
  applyTeam(REALM_ROWS[isHeld(SK_S1) ? 1 : 0]!);
  for (const row of [IN_REALM_ROW, STAGES[0]!, REALM_CRIT, REALM_CRIT_DMG, SK_S2_ATK]) applyTeam(row);
}
/** The summon gone (its clock run out, or Discernment): its rows go with it. */
function closeRealm(): void {
  if (!inRealm() || REALM_ROWS.some((row) => stacksOfTeam(row) > 0)) return;
  for (const row of REALM_HELD) revokeTeam(row);
}

/** The realm's heal, "once every 3s" while any stage stands (wuwalab's on-field Stellarealm heal):
 *  the first on End Loop's cast, then this clock, which stops itself the first tick it finds none. */
const REALM_HEALS: Buff = new Buff({
  name: "Shorekeeper: Stellarealm (heals)",
  tickOwner: () => SHOREKEEPER_RESONATOR,
  tick: {
    every: 60 * 3,
    fire: () => {
      if (!inRealm()) {
        revokeTeam(REALM_HEALS);
        return;
      }
      applyOn(SHOREKEEPER_RESONATOR, heal);
    },
  },
});

/** A Collapsed Core run out (6s on) or one past five: a butterfly firing on its own behind the fight. */
const Butterfly = skAction("Forte - Flare Star Butterfly", { node: Node.Forte, type: Type.Basic, bullets: [
    { hitFrame: 36, commitFrame: 0, mv: 3729, energy: 59, concerto: 100 },
  ]});

/** Collapsed Cores: five slots, each its own 6s clock, so every core keeps the time it was made. */
const CORES: Buff[] = [1, 2, 3, 4, 5].map((n) => {
  const core: Buff = new Buff({
    name: `Collapsed Core ${n}`,
    duration: 60 * 6,
    // its butterfly, on the frame the duration runs out
    tick: { every: 60 * 6, fire: () => queue(Butterfly) },
  });
  return core;
});

// Illation/Transmutation turn every core at once, the k-th riding wuwalab's k-th butterfly frame
const CONSUMED_STARS = [42, 45, 48, 53, 56].map((hitFrame, k) => skAction(`Forte - Flare Star Butterfly ${k + 1}`,
  { node: Node.Forte, type: Type.Basic, bullets: [
    { hitFrame, commitFrame: 0, mv: 3729, energy: 59, concerto: 100 },
  ]}));

// queued from the forte press's cast, so each is cast on its frame 0, one per core held
const turnCores = (): void => {
  const held = CORES.filter((core) => isHeld(core));
  held.forEach((core, k) => {
    queue(CONSUMED_STARS[k]!);
    revokeCurrent(core);
  });
};

// a core at each of wuwalab's generate_collapsed_core events; with five already held, a butterfly instead
const collapseCore = (): void => {
  const free = CORES.find((core) => !isHeld(core));
  if (free) applyCurrent(free, 1);
  else queue(Butterfly);
};

// Empirical Data (forte1): 1 a stage (2 on Stage 3), capped at 5; Illation/Transmutation spend it whole.
const BA1 = skAction("Basic - Origin Calculus 1", { id: 1505001, input: Input.Basic, castPosition: Position.Grounded,
  animFrames: 23, animPriority: { 0: 2 }, castPriority: 2, node: Node.Normal, genre: Genre.Basic, type: Type.Basic,
  bullets: [
    { hitFrame: 15, mv: 3178, energy: 50, concerto: 160, offtune: 2664, forte1: 1, updateDebuffs: collapseCore },
  ]});

const DC = skAction("Dodge Counter - Origin Calculus", { id: 1505012, inputPriority: 10, input: Input.Basic,
  after: [SUCCESSFUL_DODGE], animFrames: 33,
  animPriority: { 0: 2 }, castPriority: 2, node: Node.Normal, genre: Genre.DodgeCounter, type: Type.Basic, bullets: [
    { hitFrame: 8, mv: 8748, energy: 138, concerto: 440, offtune: 4400, forte1: 1, updateDebuffs: collapseCore },
    { hitFrame: 20, mv: 8748, energy: 138, concerto: 440, offtune: 4400, updateDebuffs: collapseCore },
  ]});

// at 5 Empirical Data the Mid-air Attack comes out as Transmutation instead
const MA = skAction("Mid-air - Origin Calculus Plunge", { id: 1505202, input: Input.Basic,
  castPosition: Position.Midair, maxForte1: 4, endPosition: Position.Grounded, animFrames: 50,
  animPriority: { 0: 6, 50: 2 }, castPriority: 6,
  node: Node.Normal, genre: Genre.Basic, type: Type.Basic, bullets: [
    { hitFrame: 46, mv: 7396, energy: 155, concerto: 500, offtune: 4960, forte1: 1, updateDebuffs: collapseCore },
  ]});

const Skill = skAction("Skill - Chaos Theory", { id: 1505301, input: Input.Skill, animFrames: 39,
  animPriority: { 0: 4, 39: 2 }, castPriority: 5, cooldown: 60 * 16, node: Node.Skill, genre: Genre.Skill,
  type: Type.Skill, bullets: [
    // its heal, ahead of the hits
    { hitFrame: 16, element: null, type: null, subtype: null, updateDebuffs: () => applyCurrent(HEALS, 1) },
    { hitFrame: 55, commitFrame: 17, mv: 3131, energy: 200, concerto: 200, offtune: 1050 },
    { hitFrame: 58, commitFrame: 17, mv: 3131, energy: 200, concerto: 200, offtune: 1050 },
    { hitFrame: 60, commitFrame: 17, mv: 3131, energy: 200, concerto: 200, offtune: 1050 },
    { hitFrame: 63, commitFrame: 17, mv: 3131, energy: 200, concerto: 200, offtune: 1050 },
    { hitFrame: 65, commitFrame: 17, mv: 3131, energy: 200, concerto: 200, offtune: 1050 },
  ], castConcerto: 2000});

// both spend all 5 Empirical Data and turn every core into a butterfly (CONSUMED_STARS)
const Illation = skAction("Forte Heavy - Illation", { id: 1505211, input: Input.BasicHold, minForte1: 5, animFrames: 48,
  animPriority: { 0: 4 }, castPriority: 4, node: Node.Forte, genre: Genre.Heavy, type: Type.Heavy, bullets: [
    { hitFrame: 22, commitFrame: 5, mv: 1897, energy: 40, offtune: 1272 },
    { hitFrame: 34, commitFrame: 5, mv: 1897, energy: 40, offtune: 1272 },
    { hitFrame: 46, commitFrame: 5, mv: 1897, energy: 40, offtune: 1272 },
    { hitFrame: 58, commitFrame: 5, mv: 1897, energy: 40, offtune: 1272 },
    { hitFrame: 64, commitFrame: 5, mv: 1897, energy: 40, offtune: 1272 },
  ], castConcerto: 600, castForte1: -5, updateBuffs: turnCores});

const Transmutation = skAction("Forte Mid-air - Transmutation", { id: 1505212, input: Input.Basic,
  castPosition: Position.Midair, minForte1: 5, endPosition: Position.Grounded, animFrames: 50,
  animPriority: { 0: 6, 50: 2 }, castPriority: 6,
  node: Node.Forte, genre: Genre.Basic, type: Type.Basic, bullets: [
    { hitFrame: 46, mv: 7396, energy: 155, offtune: 4960 },
  ], castConcerto: 600, castForte1: -5, updateBuffs: turnCores});
// after the Plunging Attack, Transmutation or Chaos Theory, Basic Attack starts at Stage 2
const BA2 = skAction("Basic - Origin Calculus 2", { id: 1505002, input: Input.Basic, inputPriority: 1,
  after: [BA1, MA, Transmutation, Skill], castPosition: Position.Grounded, animFrames: 33, animPriority: { 0: 2 },
  castPriority: 2, node: Node.Normal, genre: Genre.Basic, type: Type.Basic, bullets: [
    { hitFrame: 8, mv: 2386, energy: 38, concerto: 120, offtune: 2000, forte1: 1, updateDebuffs: collapseCore },
    { hitFrame: 20, mv: 2386, energy: 38, concerto: 120, offtune: 2000, updateDebuffs: collapseCore },
  ]});
const BA3 = skAction("Basic - Origin Calculus 3", { id: 1505003, input: Input.Basic, inputPriority: 1, after: [BA2],
  animFrames: 47, animPriority: { 0: 2 }, castPriority: 2, node: Node.Normal, genre: Genre.Basic, type: Type.Basic,
  bullets: [
    { hitFrame: 20, mv: 2332, energy: 37, concerto: 118, offtune: 1955, updateDebuffs: collapseCore },
    { hitFrame: 29, commitFrame: 20, mv: 2332, energy: 37, concerto: 118, offtune: 1955, forte1: 1 },
    { hitFrame: 38, commitFrame: 20, mv: 2332, energy: 37, concerto: 118, offtune: 1955, forte1: 1 },
  ]});
const BA4 = skAction("Basic - Origin Calculus 4", { id: 1505004, input: Input.Basic, inputPriority: 1, after: [BA3],
  animFrames: 52, animPriority: { 0: 2 }, castPriority: 2, node: Node.Normal, genre: Genre.Basic, type: Type.Basic,
  bullets: [
    { hitFrame: 25, mv: 7272, energy: 115, concerto: 366, offtune: 6096, forte1: 1, updateDebuffs: collapseCore },
  ]});

// one-press groups: the report folds the butterflies each queues into its row, a plain row with none
const FHA = new ActionGroup("Forte Heavy - Illation", [Illation]);
const FMA = new ActionGroup("Forte Mid-air - Transmutation", [Transmutation]);

const Liberation = skAction("Liberation - End Loop", { id: 1505401,
  input: Input.Liberation, animFrames: 207, castPriority: 10, timestop: [0, 207], motionStop: [0, 207],
    cooldown: 60 * 25,
  node: Node.Liberation, genre: Genre.Liberation, castEnergy: -17500,
  // "Generate the Outer Stellarealm": a new realm, whatever stood (S1's carried through Discernment included)
  updateBuffs: () => {
    openRealm();
    // a new realm restarts the heal clock
    revokeTeam(REALM_HEALS);
    applyTeam(REALM_HEALS, 1);
  },
});

const Intro = skAction("Intro - Enlightenment", { id: 1505505, input: Input.Intro, endPosition: Position.Grounded,
  qteFrames: 40, animFrames: 85, blocks: { swap: 65 }, animPriority: { 85: 2 }, castPriority: 10, motionStop: [0, 36],
  node: Node.Intro, genre: Genre.Intro, type: Type.Skill, bullets: [
    // its heal, ahead of the hits
    { hitFrame: 38, element: null, type: null, subtype: null, updateDebuffs: () => applyCurrent(HEALS, 1) },
    { hitFrame: 82, commitFrame: 44, mv: 4530, energy: 200, concerto: 200, offtune: 2279 },
    { hitFrame: 85, commitFrame: 44, mv: 4530, energy: 200, concerto: 200, offtune: 2279 },
    { hitFrame: 87, commitFrame: 44, mv: 4530, energy: 200, concerto: 200, offtune: 2279 },
    { hitFrame: 90, commitFrame: 44, mv: 4530, energy: 200, concerto: 200, offtune: 2279 },
    { hitFrame: 92, commitFrame: 44, mv: 4530, energy: 200, concerto: 200, offtune: 2279 },
  ]});
// replaces plain Intro under a Supernal Stellarealm (see SHOREKEEPER_RESONATOR's own intro() below); scales
// off HP, counts as liberation damage, always crits, and ends the realm on resolving
// Her Intro is Discernment once the Stellarealm stands at its third stage. No rotation plans it a stage early
// (Inner standing, its Outro still to lift it): every run reads Supernal already held there.
const EIntro = skAction("Intro - Discernment", { id: 1505505, endPosition: Position.Grounded, qteFrames: 142,
  // "When a Supernal Stellarealm is generated, Shorekeeper's first Intro Skill ... is replaced"
  input: Input.Intro, inputPriority: 1, holds: STAGES[2]!, animFrames: 215, castPriority: 10, timestop: [0, 142],
    motionStop: [0, 141],
  node: Node.Intro, genre: Genre.Intro, type: Type.Liberation, scaling: Scaling.Hp, bullets: [
    { hitFrame: 143, mv: 1964, energy: 334, offtune: 24414 },
    // its heal, a frame behind
    { hitFrame: 144, element: null, type: null, subtype: null, updateDebuffs: () => applyCurrent(HEALS, 1) },
    { hitFrame: 155, commitFrame: 143, mv: 1964, energy: 334, offtune: 24414 },
    { hitFrame: 167, commitFrame: 143, mv: 1964, energy: 334, offtune: 24414 },
  ], castConcerto: 1000,
  applyStats: () => { addStat(Stat.CritRate, 100); },
  updateBuffs: () => {
    // One Discernment per Supernal realm generated (its own text), with nothing here to enforce
    // it: her End Loop stands between any two of her Intros and puts a fresh Outer realm up, so
    // the stage alone can never still read Supernal by the time she arrives again.
    // S1: "Casting Intro Skill Discernment no longer ends the existing Stellarealm" — it stands as it is (Supernal,
    // until her next End Loop replaces it)
    if (isHeld(SK_S1)) return;
    applyTeam(REALM_END);
    closeRealm();
  },
});

/** Puts Binary Butterfly on the team, so amplification starts with whoever she hands the field to. */
const Outro = skAction("Outro - Binary Butterfly", { id: 1505504,
  animFrames: 0, genre: Genre.Outro, input: Input.SwapOut, minConcerto: 10000, castConcerto: -10000,
  updateBuffs: () => applyTeam(SK_OUTRO),
});

/* ------------------------------------------------------------------------------------ buffs */

/** Binary Butterfly: every member's damage amplified 15% for 30s, from the incoming Intro (here the Outro). */
const SK_OUTRO = new GameBuff({
  id: 2002202312, name: "Shorekeeper: Outro", durationPolicy: DurationPolicy.HasDuration, durationMagnitude: 30,
  formationPolicy: FormationPolicy.TeamCopies, extraEffectId: ExtraEffect.DamageAmplifyOnHit, extraEffectGrow1: 1500,
});

/** Self Gravitation: +10% ER in the realm, a copy on every member held up by a passive every 1.1s; one row pays on
 *  Shorekeeper (her own tag), the other on a Rover. */
const SK_GRAVITATION = [SK_SELF, PROTAGONIST].map((tag, k) => new GameBuff({
  id: 1505701002 + k, name: "Inherent: Self Gravitation", durationPolicy: DurationPolicy.HasDuration,
  durationMagnitude: 1.1, formationPolicy: FormationPolicy.TeamCopies, gameAttributeId: Attr.EnergyEfficiency,
  modifierMagnitude: 1000, ongoingTagRequirements: [tag, IN_REALM],
}));
const SK_INHERENT_2 = new Inherent({
  name: "Inherent: Self Gravitation",
  updateGlobal: () => {
    if (inRealm()) for (const row of SK_GRAVITATION) applyTeam(row);
  },
});

const SK_INHERENT_1 = new Inherent({ name: "Inherent: Life Entwined" });
 // revive

/* --------------------------------------------------------------------------- resonance chain */

/** S1: the realm's +10s (End Loop opens the 40s one) and Discernment no longer ending it, read by EIntro above. The
 *  range reaches nothing here. */
const SK_S1 = new Sequence({ name: "Shorekeeper S1: Unspoken Conjecture" });

/** S2: its tag on her, which End Loop's +40% ATK row needs to go up (SK_S2_ATK). */
const SK_S2 = new Sequence({
  name: "Shorekeeper S2: Night's Gift and Refusal",
  combatStart: () => applyCurrent(SK_S2_ROW),
});

const SK_S3 = new Sequence({
  name: "Shorekeeper S3: Infinity Awaits Me",
  updateBuffs: () => { if (runningAction(Liberation)) addResource({ concerto: 2000 }); },
});

/** S4: Healing Bonus is out of this calculator's formula, so this is tracked for completeness the
 *  way her talents' own 12% is. Named Overflowing Quietude, which is a chain node and not the
 *  Inherent Skill an older comment on Chaos Theory called it. */
const SK_S4 = new Sequence({
  name: "Shorekeeper S4: Overflowing Quietude",
  applyStats: () => { if (runningAction(Skill)) addStat(Stat.HealingBonus, 70); },
});

/** S5: two pull ranges. Nothing here has a range, so this is held for its name alone. */
const SK_S5 = new Sequence({ name: "Shorekeeper S5: Echoes in Silence" });

const SK_S6 = new Sequence({
  name: "Shorekeeper S6: To the New World",
  applyStats: () => { if (runningAction(EIntro)) { addStat(Stat.MulMv, 42); addStat(Stat.CritDmg, 500); } },
});

// stat-tree bonus alone, its own piece of gear so it's independently identifiable from her kit
const SHOREKEEPER_TALENTS = new Talent({
  name: "Shorekeeper: Talents",
  stats: [
    [Stat.BonusHp, 11.9999997],
    [Stat.HealingBonus, 12], // stat-tree Healing Bonus+ nodes — unused by the formula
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
  actions: [BA1, BA1.swapIn(), BA2, BA3, BA4, DC, MA, MA.swapIn(), Skill, Illation, Transmutation, Liberation, Intro,
    EIntro, Outro],
  maxEnergy: 17500,
  maxForte1: 5,
  combatStart: () => applyCurrent(SK_SELF_ROW),
  // her passive on the realm summon: any member's Intro (here an Outro) steps the realm a stage; its end closes it
  updateGlobal: () => {
    closeRealm();
    if (!casting(Genre.Outro) || !REALM_ROWS.some((row) => stacksOfTeam(row) > 0)) return;
    const next = STAGES.find((stage) => !stacksOfTeam(stage));
    if (next) applyTeam(next);
  },
  updateBuffs: () => {
    // her healing marker, on the healer alone: the realm's first heal on End Loop's cast (it lands no
    // hit; REALM_HEALS ticks the rest); Chaos Theory's and both Intros' are 0-MV bullets
    if (runningAction(Liberation)) applyCurrent(HEALS, 1);
  },

});

// INTRO resolves to plain Intro or Discernment on its own — same marker for opener and loop.
// The loop is shorter than the opener; it generates just over the 100 concerto the outro spends.
// SWAPIN ROTATIONS DO NOT HAVE AN INTRO

const BA1234 = new ActionGroup("Basic - Origin Calculus 1234", [BA1, BA2, BA3, BA4]);
const BA123 = new ActionGroup("Basic - Origin Calculus 123", [BA1, BA2, BA3]);
const BA23 = new ActionGroup("Basic - Origin Calculus 23", [BA2, BA3]);
const BA12 = new ActionGroup("Basic - Origin Calculus 12", [BA1, BA2]);

/* How both rotations are optimized (tools/explorer/sksearch.ts, `npx tsc && node dist/tools/explorer/sksearch.js`):
 * - every string is played through the engine at the default delays in a duo, Lily standing in for the team
 * - an opener starts on Basic 1, a loop on her Intro; the Liberation goes in once, the echoes right before it
 *   or as the swap, and the string runs to an Outro, which needs her 100 Concerto
 * - cuts (no mash cancels): into Illation a hold, or a cancel or insta cut no earlier than the hold would let go; into
 * the
 *   Skill or the Liberation a cancel; Illation's own an insta cut (an insta jump into a plunge); a jump into
 *   a plunge or Transmutation; Basic 1 played out or dodged into; the Liberation played out
 * - a string is dropped where a press is cast outside its condition (forte read off her bar, not counted)
 * - of two strings ending on the same press, one is dropped only where the other is no later and no worse on
 *   Concerto landed, in hand as the last press is cast, and still to land past it (carried over a swap)
 * - a loop must leave the forte it arrived with, and is played twice so it also stands behind itself */

/** The fastest loop:
 *  1. of the 200 fastest openers leaving exactly 1 forte, take the one carrying the most Concerto into the
 *     next Intro (its last Illation's butterflies landing after the swap; the faster one on a tie)
 *  2. search the fastest steady loop behind it
 *  3. try that loop behind each of those openers: the fastest it plays behind as fast is the opener here */
const SK_LOOP = new Rotation([
  // the opener leaving 1 forte under the precise hold (scratch search, Nov 29 2026): Mid-air's point lands past the
  // swap, as the loop's does
  SWAPIN_OPENER,
  BA123, Liberation, Skill, BA23, FHA.dash(),
  FALLACY, SPACETREK_EXPLORER, FORMRENDER,
  BA123, FHA.jump(), MA.instaSwap(), Outro,

  // swapped in mid-fight (no Outro handed her the field): leaving 1 forte under the precise hold (scratch search, Nov
  // 29 2026), the jump keeping her mid-air through the Liberation for Mid-air's point past the swap. no Tune Break out
  // of the first Stage 3: its 90 frames let the last forte hit land before Illation, capped and the 1 lost
  SWAPIN,
  BA12, Skill.dash(), BA123.noBreak(), FHA.dash(), BA123, FHA.jump(),
  FALLACY, SPACETREK_EXPLORER, FORMRENDER, Liberation, MA.instaSwap(), Outro,

  Intro, EIntro,
  BA12, Skill, 
  FALLACY, SPACETREK_EXPLORER, FORMRENDER, Liberation,
  // Illation's butterflies land after the swap, into the next Intro's Concerto
  BA12.hit(), FHA.jump(), MA.instaSwap(), Outro,

  // a first arrival with no opener before it carries no forte in: Basic 3 makes up the 1
  Intro.firstIntro(),
  BA123, Skill, 
  FALLACY, SPACETREK_EXPLORER, FORMRENDER, Liberation,
  BA12.hit(), FHA.jump(), MA.instaSwap(), Outro,
]);

/* ----------------------------------------------------------------------------------- loadout */

// her real 43311 build: resonator + talents + both Inherent Skills, weapon, mainslot echo,
// sonata pieces, mainstat/substat
export const SHOREKEEPER = new Loadout({
  id: 15051,
  // her kit scales off Energy Regen: 240% on the character screen at least
  minEr: 240,
  resonator: SHOREKEEPER_RESONATOR,
  weapons: [STELLAR_SYMPHONY, VARIATION],
  echoes: new Echoes({
    sets: [
    new EchoLoadout(FALLACY_MAINSLOT, REJUV_5PC),
    // worn for Spacetrek's shield, which Jingran's Trace the Vestige feeds on; Tinged Yearning for a Unison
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
    rotation: SK_LOOP,
});

/** Her presses, for the rotation explorer (tools/explorer/), which writes rotations out of them. */
export const SHOREKEEPER_PRESSES = { BA1, BA2, BA3, BA4, MA, Skill, FHA, FMA, Liberation, Outro, Intro, EIntro, BA123,
  BA23, BA12 };
