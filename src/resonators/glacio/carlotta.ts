import { Stat, Attribute, WeaponType, Type, Genre, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence, matrix } from "../../engine/def/gear.js";
import { GameBuff, GameTag, DurationPolicy, FormationPolicy, Attr, Calculation, ExtraEffect, SnapshotSide, Party } from "../../engine/def/gamebuff.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { runningAction, reduceCooldown, runningBullet, queue, applyCurrent, applyTeam, applyEnemy, stacksOfEnemy, isHeld, lostOnSwap, revokeCurrent, forte1, forte2, addGain, addStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { SWAP, ActionGroup, Action, SUCCESSFUL_DODGE, withForward } from "../../engine/def/action.js";
import { plainDodge } from "../../engine/def/body.js";
import { START } from "../../engine/def/markers.js";
import { THE_LAST_DANCE } from "../../weapons/pistol.js";
import { NEW_STD_PISTOL, STATIC_MIST } from "../../weapons/standard.js";
import { THUNDERBOLT } from "../../weapons/battlepass.js";
import { FROSTY_RESOLVE_5PC, SENTRY_CONSTRUCT_MAINSLOT, SENTRY_CONSTRUCT } from "../../echoes/rinascita.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";

/* ----------------------------------------------------------------------------------- actions */

function carlottaAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Glacio, scaling: Scaling.Atk, ...def });
}

/** "Press Resonance Skill again shortly after to cast Chromatic Splendor": Art of Violence opens a 7s window, spent
 *  by Chromatic Splendor; its BuffAction removes it as she goes off field. */
const CHROMATIC_SPLENDOR_READY = new GameBuff({ id: 11070510001, name: "Carlotta: Chromatic Splendor Ready",
  durationPolicy: DurationPolicy.HasDuration, durationMagnitude: 7, lostOnSwap: true });

/** "Using Basic Attack shortly after the landing will cast Customary Greetings": the plunge's
 *  landing opens it, and whatever she presses next closes it. */
const CUSTOMARY_GREETINGS_READY: Buff = new Buff({
  name: "Carlotta: Customary Greetings Ready",
  updateBuffs: () => {
    if (!runningAction(MA1)) revokeCurrent(CUSTOMARY_GREETINGS_READY);
  },
});

/** A pure state marker — entered on Era of New Wave, left once Fatal Finale resolves, so Final
 *  Bow can read whether it's still open. Revoked at the press's end, so a same-action reader still
 *  sees it held. */
const TWILIGHT_TANGO = new GameBuff({
  id: 11070910001, name: "Carlotta: Twilight Tango", durationPolicy: DurationPolicy.HasDuration, durationMagnitude: 10,
  afterAction: () => {
    if (runningAction(FatalFinale) || runningAction(FatalFinaleS2)) revokeCurrent(TWILIGHT_TANGO);
  },
});

/** "With Moldable Crystals, Carlotta's Basic Attack is replaced with Necessary Measures": held while
 *  forte1 > 0, so the button gives one string or the other (her Resonator keeps it in step). */
const MOLDABLE_CRYSTALS = new Buff({ name: "Carlotta: Moldable Crystals" });

/** Deconstruction on hit: Era of New Wave and the four casts Ars Gratia Artis names, each on
 *  the hits wuwalab lands it. */
const DECONSTRUCT = { updateDebuffs: () => applyEnemy(DECONSTRUCTION, 1) };
/** Dispersion on hit: both of Art of Violence's strikes. */
const DISPERSE = { updateDebuffs: () => applyEnemy(DISPERSION, 1) };

// --- basics, mid-air, dodge counter (Silent Execution)
const BA1 = carlottaAction("Basic - Silent Execution 1", { id: 1107001, input: Input.Basic,
  castPosition: Position.Grounded, maxForte1: 0, lacks: [TWILIGHT_TANGO], animFrames: 16, castPriority: 2,
  node: Node.Normal, genre: Genre.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 14, mv: 5408, energy: 80, concerto: 160, offtune: 2560 }]});
const BA2 = carlottaAction("Basic - Silent Execution 2", { id: 1107002, input: Input.Basic, inputPriority: 1,
  after: [BA1], lacks: [TWILIGHT_TANGO], animFrames: 44, castPriority: 2, node: Node.Normal, genre: Genre.Basic,
  type: Type.Basic, bullets: [
    { hitFrame: 17, mv: 3955, energy: 59, concerto: 117, offtune: 1872, forte1: 3 },
    { hitFrame: 31, mv: 3955, energy: 59, concerto: 117, offtune: 1872 },
    { hitFrame: 39, mv: 5273, energy: 78, concerto: 156, offtune: 2496 },
  ]});
// the landing opens Customary Greetings
const MA1 = carlottaAction("Mid-air - Silent Execution Plunge", { id: 1107021, input: Input.Basic,
  castPosition: Position.Midair, endPosition: Position.Grounded, animFrames: 47, animPriority: { 41: 2 },
  castPriority: 6, bullets: [
    { hitFrame: 36, mv: 10478, energy: 300, concerto: 600, offtune: 9600,
      updateDebuffs: () => applyCurrent(CUSTOMARY_GREETINGS_READY, 1) },
  ], node: Node.Normal, genre: Genre.Basic, type: Type.Basic});
// "Using Basic Attack shortly after the landing will cast Customary Greetings"
const MA2 = carlottaAction("Basic - Silent Execution: Customary Greetings", { id: 1107003, input: Input.Basic,
  inputPriority: 1, after: [MA1], holds: CUSTOMARY_GREETINGS_READY, animFrames: 56, castPriority: 2, bullets: [
    { hitFrame: 8, mv: 10799, energy: 95, concerto: 189, offtune: 3024 },
    { hitFrame: 47, mv: 13199, energy: 116, concerto: 231, offtune: 3696 },
  ], node: Node.Normal, genre: Genre.Basic, type: Type.Basic, castForte1: 3,
  updateBuffs: () => revokeCurrent(CUSTOMARY_GREETINGS_READY),
});
const DC = carlottaAction("Dodge Counter - Silent Execution", { id: 1107004, inputPriority: 10, input: Input.Basic,
  after: [SUCCESSFUL_DODGE], minForte1: 1, node: Node.Normal, genre: Genre.DodgeCounter, type: Type.Basic, bullets: [
    { hitFrame: 12, mv: 10377, energy: 154, concerto: 308, offtune: 4913, forte1: -1 },
    { hitFrame: 43, mv: 13755, energy: 204, concerto: 407, offtune: 6512, forte2: 10 },
  ], animFrames: 54, animPriority: { 0: 2 }, castPriority: 8});

// Necessary Measures: Basic Attack replaced while holding Moldable Crystals, each stage spending
// one; "Cannot perform Basic Attack Necessary Measures ... while in Twilight Tango".
const NM1 = carlottaAction("Basic - Silent Execution: Necessary Measures 1", { id: 1107011, input: Input.Basic,
  inputPriority: 2, castPosition: Position.Grounded, minForte1: 1, holds: MOLDABLE_CRYSTALS, lacks: TWILIGHT_TANGO,
  animFrames: 27, castPriority: 2, node: Node.Normal, genre: Genre.Basic, type: Type.Basic, bullets: [
    { hitFrame: 13, mv: 6591, energy: 98, concerto: 195, offtune: 3120, forte1: -1, forte2: 10 },
  ]});
const NM2 = carlottaAction("Basic - Silent Execution: Necessary Measures 2", { id: 1107012, input: Input.Basic,
  inputPriority: 3, after: [NM1], holds: MOLDABLE_CRYSTALS, lacks: TWILIGHT_TANGO, animFrames: 52, castPriority: 2,
  node: Node.Normal, genre: Genre.Basic, type: Type.Basic, bullets: [
    { hitFrame: 17, mv: 6008, energy: 89, concerto: 178, offtune: 2844, forte1: -1 },
    { hitFrame: 40, mv: 7343, energy: 109, concerto: 218, offtune: 3476, forte2: 10 },
  ]});
const NM3 = carlottaAction("Basic - Silent Execution: Necessary Measures 3", { id: 1107013, input: Input.Basic,
  inputPriority: 3, after: [NM2], holds: MOLDABLE_CRYSTALS, lacks: TWILIGHT_TANGO, animFrames: 83, castPriority: 2,
  node: Node.Normal, genre: Genre.Basic, type: Type.Basic, bullets: [
    { hitFrame: 15, commitFrame: 6, mv: 2333, energy: 35, concerto: 69, offtune: 1104 },
    { hitFrame: 17, commitFrame: 8, mv: 2333, energy: 35, concerto: 69, offtune: 1104 },
    { hitFrame: 21, commitFrame: 12, mv: 2333, energy: 35, concerto: 69, offtune: 1104 },
    { hitFrame: 23, commitFrame: 14, mv: 2333, energy: 35, concerto: 69, offtune: 1104 },
    { hitFrame: 46, element: null, type: null, subtype: null, forte1: -1 },
    { hitFrame: 59, mv: 13993, energy: 207, concerto: 414, offtune: 6624, forte2: 10 },
  ]});

// base cast, and Containment Tactics once Substance is full
const HA = carlottaAction("Heavy - Silent Execution", { id: 1107060, input: Input.BasicHold, animFrames: 54,
  castPriority: 2, node: Node.Normal, genre: Genre.Heavy, type: Type.Heavy, bullets: [
    { hitFrame: 15, mv: 2282, energy: 34, concerto: 68, offtune: 1080 },
    { hitFrame: 16, mv: 2282, energy: 34, concerto: 68, offtune: 1080 },
    { hitFrame: 18, mv: 2282, energy: 34, concerto: 68, offtune: 1080 },
    { hitFrame: 19, mv: 2282, energy: 34, concerto: 68, offtune: 1080 },
    { hitFrame: 39, mv: 6084, energy: 90, concerto: 180, offtune: 2880 },
  ], castForte1: 3});
// Imminent Oblivion takes the button while its cooldown is ready
const EHA = carlottaAction("Heavy - Silent Execution: Containment Tactics", { id: 1107061, input: Input.BasicHold,
  inputPriority: 1, minForte2: 120, animFrames: 54, animPriority: { 0: 2 }, castPriority: 6, bullets: [
    { hitFrame: 15, mv: 3423, energy: 34, offtune: 1080 },
    { hitFrame: 16, mv: 3423, energy: 34, offtune: 1080 },
    { hitFrame: 18, mv: 3423, energy: 34, offtune: 1080 },
    { hitFrame: 19, mv: 3423, energy: 34, offtune: 1080 },
    { hitFrame: 39, mv: 9126, energy: 90, offtune: 2880 },
  ], castConcerto: 1500,
  node: Node.Normal, genre: Genre.Heavy, type: Type.Heavy, castForte2: -120,
  updateBuffs: () => reduceCooldown(Skill1, 60 * 6),
});

// Art of Violence, then Chromatic Splendor (press again shortly after) — Chromatic Splendor's
// own Substance gain/crystal spend is dynamic (its 70f bullet)
// pressed again inside the window it opens, the button gives Chromatic Splendor
const Skill1 = carlottaAction("Skill - Art of Violence", { id: 1107051, input: Input.Skill,
  animFrames: 46, animPriority: { 46: 2 }, castPriority: 4, cooldown: 60 * 14,
  node: Node.Skill, genre: Genre.Skill, type: Type.Skill, bullets: [
    { hitFrame: 9, mv: 14411, energy: 100, offtune: 3068, ...DISPERSE },
    { hitFrame: 36, mv: 14411, energy: 100, offtune: 3068, ...DISPERSE },
  ], castConcerto: 500, castForte1: 3,
  updateBuffs: () => applyCurrent(CHROMATIC_SPLENDOR_READY, 1),
});
// "Press Resonance Skill again shortly after"; she ends it airborne (Flawless Purity: "After casting
// Resonance Skill Chromatic Splendor, Carlotta can perform Mid-air Attacks")
// holds 6 from its start (AM_Attack07), so no echo cuts it
const Skill2 = carlottaAction("Skill - Chromatic Splendor", { id: 1107052,
  input: Input.Skill, inputPriority: 1, holds: CHROMATIC_SPLENDOR_READY, endPosition: Position.Midair,
  animFrames: 104, animPriority: { 0: 6 }, castPriority: 4,
  node: Node.Skill, genre: Genre.Skill, type: Type.Skill, bullets: [
    { hitFrame: 45, mv: 11273, energy: 60, offtune: 2400 },
    { hitFrame: 58, mv: 11273, energy: 60, offtune: 2400 },
    // every crystal held becomes 10 Substance, where wuwalab spends them
    { hitFrame: 70, element: null, type: null, subtype: null, updateDebuffs: () => {
      const crystals = Math.min(6, forte1());
      addGain({ forte1: -crystals, forte2: 10 * crystals });
    } },
    { hitFrame: 87, mv: 33818, energy: 180, offtune: 7200, ...DECONSTRUCT },
  ], castConcerto: 500,
  updateBuffs: () => revokeCurrent(CHROMATIC_SPLENDOR_READY),
});

// considered Resonance Skill DMG, spends all Substance; Tinted Crystal's 22s cooldown is this cast's
const FHA = carlottaAction("Forte Heavy - Imminent Oblivion", { id: 1107061, input: Input.BasicHold, inputPriority: 2,
  minForte2: 120, animFrames: 124, animPriority: { 0: 10, 104: 4, 122: 2 }, castPriority: 6, cooldown: 60 * 22,
  node: Node.Forte, genre: Genre.Heavy, type: Type.Skill, bullets: [
    { hitFrame: 18, mv: 6683, energy: 136, offtune: 7789 },
    { hitFrame: 25, mv: 6683, energy: 136, offtune: 7789 },
    { hitFrame: 31, mv: 6683, energy: 136, offtune: 7789 },
    { hitFrame: 38, mv: 6683, energy: 136, offtune: 7789 },
    { hitFrame: 42, mv: 6683, energy: 136, offtune: 7789 },
    { hitFrame: 92, mv: 50121, energy: 1020, offtune: 58416, ...DECONSTRUCT },
  ], castConcerto: 1500, castForte2: -120,
  updateBuffs: () => reduceCooldown(Skill1, 60 * 6),
});

// Era of New Wave opens Twilight Tango; Death Knell (up to 4, each granting 1 Meta Vector) then
// Fatal Finale (requires and spends all 4) close it out. Death Knell's shots are real presses of
// about a second each, not a frozen-world cinematic, so they carry no time stop and count as time
const Lib1 = carlottaAction("Liberation - Era of New Wave", { id: 1107091,
  input: Input.Liberation, animFrames: 182, animPriority: { 181: 2 }, castPriority: 10, timestop: [0, 182],
    motionStop: [0, 138],
  cooldown: 60 * 25,
  node: Node.Liberation, genre: Genre.Liberation, type: Type.Skill,
    bullets: [{ hitFrame: 130, mv: 40271, offtune: 33600,
    ...DECONSTRUCT }], castConcerto: 2000, castEnergy: -12500,
  resetForte2: true, // Twilight Tango removes all Substance on opening
  updateBuffs: () => applyCurrent(TWILIGHT_TANGO, 1),
  resetForte3: true,
});
/** The Death Knell a rotation writes: the S6 form once S6 is held. */
const DeathKnellResolver = new Action("Death Knell Resolver", { resolve: () => (isHeld(CL_S6) ? DeathKnellS6
  : DeathKnell) });
/** The Fatal Finale a rotation writes: the S2 form once S2 is held. */
const FatalFinaleResolver = new Action("Fatal Finale Resolver", { resolve: () => (isHeld(CL_S2) ? FatalFinaleS2
  : FatalFinale) });

const Intro = carlottaAction("Intro - Wintertime Aria", { id: 1107081,
  input: Input.Intro, endPosition: Position.Grounded, qteFrames: 58, animFrames: 84, blocks: { swap: 70 },
    animPriority: { 70: 2 }, castPriority: 11, motionStop: [0, 84],
  node: Node.Intro, genre: Genre.Intro, type: Type.Intro, bullets: [
    { hitFrame: 0, element: null, type: null, subtype: null, forte1: 3 },
    { hitFrame: 64, commitFrame: 56, mv: 17893, energy: 600, offtune: 5601, ...DECONSTRUCT },
    { hitFrame: 73, commitFrame: 56, mv: 5965, energy: 200, offtune: 1867, ...DECONSTRUCT },
    { hitFrame: 88, commitFrame: 56, mv: 5965, energy: 200, offtune: 1867, ...DECONSTRUCT },
  ], castForte2: 30
});
/** "Restore 3 Moldable Crystals upon a successful Dodge" — a perfect dodge, so a press a rotation
 *  writes before a Dodge Counter rather than every dash. She has no dodge of her own: her body's, both ways. */
const SuccessfulDodge = plainDodge(Body.FemaleMS).variant("Dodge - Successful Dodge", { inputPriority: 0,
  castForte1: 3 });
SuccessfulDodge.formOf = SUCCESSFUL_DODGE;
const SuccessfulDodgeF = withForward(SuccessfulDodge, plainDodge(Body.FemaleMS, true).variant(
  "Dodge - Successful Dodge Forward", { inputPriority: 0, castForte1: 3 }));
/** No handoff buff of any kind is described on her own kit page — left as a plain damage hit. */
// castPriority lowered from 11 to 10: the swap input caps at 10, or an Outro would cut into a Liberation holding 10
const Outro = carlottaAction("Outro - Closing Remark", { id: 1107085, animFrames: 0, castPriority: 10,
  genre: Genre.Outro, type: Type.Outro, bullets: [
    { hitFrame: 0, mv: 79420 },
    // S3's Kaleidoscope Sparks, queued where wuwalab sets it off
    { hitFrame: 9, commitFrame: 0, element: null, type: null, subtype: null, updateDebuffs: () => {
      if (isHeld(CL_S3)) queue(Sparks);
    } },
  ], input: Input.SwapOut, minConcerto: 10000, castConcerto: -10000});

/* ------------------------------------------------------------------------------------ buffs */

/** Her own tags: Ars Gratia Artis held, and the one Deconstruction's DEF cut looks for on whoever hits. */
const PASSIVE_2 = new GameTag("Carlotta: Ars Gratia Artis");
const SHATTER_READER = new GameTag("Carlotta");
const SHATTERED = new GameTag("Carlotta: Deconstruction");
const PASSIVE_2_ROW = new GameBuff({ id: 11071200001, durationPolicy: DurationPolicy.Infinite,
  grantedTags: [PASSIVE_2] });
const SHATTER_READER_ROW = new GameBuff({ id: 11071000002, durationPolicy: DurationPolicy.Infinite,
  grantedTags: [SHATTER_READER] });

/** Deconstruction, the Ars Gratia Artis row: 4s on the target, its DEF 18% lower on Carlotta's own hits. */
const DECONSTRUCTION = new GameBuff({
  id: 11071000000, name: "Carlotta: Deconstruction", durationPolicy: DurationPolicy.HasDuration, durationMagnitude: 4,
  grantedTags: [SHATTERED], applicationSourceTagRequirements: [PASSIVE_2], extraEffectId: ExtraEffect.SnapshotModify,
  extraEffectParameters: [SnapshotSide.TargetOwn, Attr.Def, Calculation.Base], extraEffectGrow1: -1800,
  extraEffectRequirements: [{ party: Party.Opponent, exist: true, tags: [SHATTER_READER] }],
});

/** Art of Violence's immobilize, 1.5s (a TimeScale on the target): all it does here is what S1 reads. Matched by its
 *  length and cue, its granting hit not traced. */
const DISPERSION = new GameBuff({ id: 11070510003, name: "Carlotta: Dispersion",
  durationPolicy: DurationPolicy.HasDuration, durationMagnitude: 1.5 });

const CL_INHERENT_1 = new Inherent({
  name: "Inherent: Flawless Purity",
  // interrupt immune
});

// Deconstruction is laid by the hits that inflict it (Intro x3, Chromatic Splendor's last, Death
// Knell's shot, Imminent Oblivion's last) — inherents are always held, so no isHeld gate
const CL_INHERENT_2 = new Inherent({
  name: "Inherent: Ars Gratia Artis",
  combatStart: () => applyCurrent(PASSIVE_2_ROW),
});

/** +80% DMG Multiplier on Era of New Wave, Death Knell and Fatal Finale — entered the moment
 *  Substance fills (CARLOTTA_RESONATOR's own afterAction), whatever action did it, and spending
 *  it again (Imminent Oblivion, Containment Tactics) does not end it: only being switched off
 *  field while Twilight Tango is up does. Identity check since these three share `type: Skill`
 *  with other hits that shouldn't get it. */
const FINAL_BOW = new Buff({
  name: "Carlotta: Final Bow",
  applyStats: () => {
    if (runningAction(Lib1) || runningAction(DeathKnell) || runningAction(DeathKnellS6) || runningAction(FatalFinale) ||
        runningAction(FatalFinaleS2)) {
      addStat(Stat.MulMv, 80);
    }
  },
  updateBuffs: () => {
    if (isHeld(TWILIGHT_TANGO)) lostOnSwap();
  },
});

/* --------------------------------------------------------------------------- resonance chain */

/** S1's row: +12.5% Crit Rate on her hits into a target under Deconstruction. */
const CL_S1_CRIT = new GameBuff({
  id: 11072000001, name: "Carlotta S1: Beauty Blazes Brightest Before It Fades",
  durationPolicy: DurationPolicy.Infinite, extraEffectId: ExtraEffect.SnapshotModify,
  extraEffectParameters: [SnapshotSide.AttackerOwn, Attr.Crit, Calculation.Add], extraEffectGrow1: 1250,
  extraEffectRequirements: [{ party: Party.Opponent, exist: true, tags: [SHATTERED] }],
});
/** S1: its Crit Rate row, and Chromatic Splendor's first hit (wuwalab's trigger_s2_dispersion) restoring 30 more
 *  Substance on a target still under Dispersion. */
const CL_S1 = new Sequence({
  name: "Carlotta S1: Beauty Blazes Brightest Before It Fades",
  combatStart: () => applyCurrent(CL_S1_CRIT),
  updateDebuffs: () => {
    if (runningBullet(Skill2, 0) && stacksOfEnemy(DISPERSION) > 0) addGain({ forte2: 30 });
  },
});

/** S2: Fatal Finale's multiplier +126% — FatalFinaleS2, which the rotation's resolver plays. */
const CL_S2 = new Sequence({ name: "Carlotta S2: Fallen Petals Give Life to New Blooms" });
const FatalFinale = carlottaAction("Liberation - Fatal Finale", { id: 1107092, input: Input.Liberation,
  inputPriority: 2, minForte3: 4, holds: TWILIGHT_TANGO, lacks: CL_S2,
  animFrames: 170, animPriority: { 0:10, // added to reflect ingame testing
     160: 2 }, castPriority: 2, timestop: [0, 170], motionStop: [0, 140],
  node: Node.Liberation, genre: Genre.Liberation, type: Type.Skill,
    bullets: [{ hitFrame: 138, mv: 64433, offtune: 50400 }], castConcerto: 1000, castForte3: -4, resetForte2: true
});
/** S2's Fatal Finale: nanoka's own S2 row (1456.17%, the base's +126%), which Final Bow's +80%
 *  then scales like any other row. */
const FatalFinaleS2 = FatalFinale.variant("Liberation - Fatal Finale (S2)", { inputPriority: 2, minForte3: 4,
  holds: [TWILIGHT_TANGO, CL_S2], bullets: [{ hitFrame: 138, mv: 145617, offtune: 50400 }] });

/** S3: one more strike at the end of Closing Remark — 1032.18% ATK, queued by the outro's own late
 *  bullet on her slot — and +93% multiplier on Art of Violence and Chromatic Splendor. */
const Sparks = carlottaAction("Outro - Kaleidoscope Sparks", { id: 1107085, animFrames: 0, type: Type.Outro,
  bullets: [{ hitFrame: 0, mv: 103218 }]});
const CL_S3 = new Sequence({
  name: "Carlotta S3: Adelante, Cortado, Spinning in Grace",
  applyStats: () => { if (runningAction(Skill1) || runningAction(Skill2)) addStat(Stat.MulMv, 93); },
});

/** S4: any of her three Heavy Attacks gives the whole team +25% Resonance Skill DMG Bonus for 30s —
 *  "all Resonators in the team", so it pays off-field too, and long enough to be permanent. */
const FINEST_WINE = new GameBuff({
  id: 11072000301, name: "Carlotta S4: Yesterday's Raindrops Make Finest Wine",
  durationPolicy: DurationPolicy.HasDuration, durationMagnitude: 30, formationPolicy: FormationPolicy.TeamCopies,
  gameAttributeId: Attr.DamageChangeNormalSkill, modifierMagnitude: 2500,
});
const CL_S4 = new Sequence({
  name: "Carlotta S4: Yesterday's Raindrops Make Finest Wine",
  updateBuffs: () => { if (runningAction(HA) || runningAction(EHA) || runningAction(FHA)) applyTeam(FINEST_WINE, 1); },
});

/** S5: Imminent Oblivion's multiplier +47%. */
const CL_S5 = new Sequence({
  name: "Carlotta S5: Toast to Past, Today, and Every Day to Come",
  applyStats: () => { if (runningAction(FHA)) addStat(Stat.MulMv, 47); },
});

/** S6: Death Knell's shots hit harder and double up — DeathKnellS6, which the rotation's Death
 *  Knell resolves to while this is held. Scattering's immobilize is nothing this engine models. */
const CL_S6 = new Sequence({ name: "Carlotta S6: As the Curtain Falls, I Remain What I Am" });
// id: the first of its four stage rows (1107031-34)
const DeathKnell = carlottaAction("Liberation - Death Knell", { id: 1107031,
  animFrames: 75, animPriority: { 74: 2 }, castPriority: 2, input: Input.Liberation, inputPriority: 1,
    holds: TWILIGHT_TANGO, lacks: CL_S6,
  node: Node.Liberation, genre: Genre.Liberation, type: Type.Skill, bullets: [
    { hitFrame: 41, mv: 18364, energy: 500, offtune: 9600, ...DECONSTRUCT },
    { hitFrame: 64, commitFrame: 55, mv: 1450 },
    { hitFrame: 64, commitFrame: 55, mv: 1450 },
    { hitFrame: 66, commitFrame: 57, mv: 1450 },
    { hitFrame: 66, commitFrame: 57, mv: 1450 },
  ], castConcerto: 700, castForte3: 1,
});
/** S6's Death Knell: nanoka's own twin row (576.61% + 14.50%*8) — a harder shot and twice the
 *  shards, the S6 node's "+186.6% in total" as real hits. */
const DeathKnellS6 = DeathKnell.variant("Liberation - Death Knell (S6)", { inputPriority: 1, holds: [TWILIGHT_TANGO,
  CL_S6], bullets: [
    { hitFrame: 41, mv: 57661, energy: 500, offtune: 9600, ...DECONSTRUCT },
    { hitFrame: 64, commitFrame: 55, mv: 1450 },
    { hitFrame: 64, commitFrame: 55, mv: 1450 },
    { hitFrame: 66, commitFrame: 57, mv: 1450 },
    { hitFrame: 66, commitFrame: 57, mv: 1450 },
    { hitFrame: 89, commitFrame: 54, mv: 1450 },
    { hitFrame: 89, commitFrame: 54, mv: 1450 },
    { hitFrame: 91, commitFrame: 56, mv: 1450 },
    { hitFrame: 91, commitFrame: 56, mv: 1450 },
  ]});

// stat-tree bonus alone, its own piece of gear so it's independently identifiable from her kit
const CARLOTTA_TALENTS = new Talent({
  name: "Carlotta: Talents",
  stats: [[Stat.CritRate, 8], [Stat.BonusAtk, 11.9999997]],
});

const CARLOTTA_RESONATOR = new Resonator({
  id: 1107,
  body: Body.FemaleMS,
  release: 2.0,
  name: "Carlotta",
  stats: [[Stat.BaseHp, 12450], [Stat.BaseAtk, 462.5], [Stat.BaseDef, 1197.7756]],
  matrix: matrix("Carlotta", 25),
  talent: CARLOTTA_TALENTS,
  inherent1: CL_INHERENT_1,
  inherent2: CL_INHERENT_2,
  element: Attribute.Glacio,
  weapon: WeaponType.Pistols,
  color: "#8fb3d9",
  actions: [BA1, BA1.swapIn(), BA2, MA1, MA1.swapIn(), MA2, DC, NM1, NM1.swapIn(), NM2, NM3, HA, EHA, Skill1, Skill2,
    FHA, Lib1, DeathKnell, FatalFinale, Intro, SuccessfulDodge, SuccessfulDodgeF, Outro, DeathKnellS6, FatalFinaleS2],
  maxEnergy: 12500,
  maxForte1: 6,
  maxForte2: 120,
  maxForte3: 4,
  combatStart: () => applyCurrent(SHATTER_READER_ROW),

  // Final Bow is a state entered on the gauge filling, so it is read off the gauge as each
  // action leaves it — the only phase that sees Chromatic Splendor's own conversion banked
  afterAction: () => {
    if (forte2() >= 120) applyCurrent(FINAL_BOW, 1);
    if (forte1() > 0) applyCurrent(MOLDABLE_CRYSTALS, 1);
    else revokeCurrent(MOLDABLE_CRYSTALS);
  },
  // Moldable Crystals follows the gauge once each hit banks, so the next press reads it in step
  afterHit: () => {
    if (forte1() > 0) applyCurrent(MOLDABLE_CRYSTALS, 1);
    else revokeCurrent(MOLDABLE_CRYSTALS);
  },

});

// Intro (+30 Substance, on the 30 the last Chromatic Splendor left) into Art of Violence/Chromatic
// Splendor (six crystals, +60) fills the gauge — Final Bow — which Imminent Oblivion then spends
// before Liberation opens Twilight Tango with the state still up.
// She's never the team's own lead, so this covers both opener and loop.

const Skill12 = new ActionGroup("Skill - Art of Violence + Chromatic Splendor", [Skill1, Skill2]);
const NM123 = new ActionGroup("Silent Execution: Necessary Measures 123", [NM1, NM2, NM3]);

const CL_ROTATION = new Rotation([
  START, BA1.insta(), Skill12.insta(), SWAP,
  Intro, Skill12, MA1, FHA,
  Lib1,
  DeathKnellResolver,
  DeathKnellResolver,
  DeathKnellResolver,
  Skill1,
  DeathKnellResolver,
  FatalFinaleResolver,
  Skill2, SENTRY_CONSTRUCT.insta(), Outro,
]);
const CL_ROTATION_FAST = new Rotation([
  START, BA1.insta(), Skill12.insta(), SWAP,
  Intro, Skill12, MA1, FHA,
  Lib1,
  DeathKnellResolver,
  DeathKnellResolver,
  DeathKnellResolver,
  Skill1,
  DeathKnellResolver,
  FatalFinaleResolver,
  Skill2.insta(), Outro,
]);

/* ----------------------------------------------------------------------------------- loadout */

// her real 43311 build: resonator + talents + both Inherent Skills, weapon, mainslot echo,
// sonata pieces, mainstat/substat
export const CARLOTTA = new Loadout({
  id: 11071,
  resonator: CARLOTTA_RESONATOR,
  sequences: [CL_S1, CL_S2, CL_S3, CL_S4, CL_S5, CL_S6],
  weapons: [THE_LAST_DANCE, NEW_STD_PISTOL, STATIC_MIST, THUNDERBOLT],
  echoes: new Echoes({
    sets: [new EchoLoadout(SENTRY_CONSTRUCT_MAINSLOT, FROSTY_RESOLVE_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Glacio3, Mainstat.ATK1),
    substats: substats(Substat.CritRate, Substat.CritDmg, Substat.Skill, Substat.AtkPct, Substat.FlatAtk,
      Substat.Basic),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Skill, Substat.FlatAtk,
      Substat.Basic, Substat.Heavy),
  }),
    rotation: CL_ROTATION,
});
export const CARLOTTA_FAST = new Loadout({
  id: 11072,
  resonator: CARLOTTA_RESONATOR,
  sequences: [CL_S1, CL_S2, CL_S3, CL_S4, CL_S5, CL_S6],
  weapons: [THE_LAST_DANCE, NEW_STD_PISTOL, STATIC_MIST, THUNDERBOLT],
  echoes: new Echoes({
    sets: [new EchoLoadout(SENTRY_CONSTRUCT_MAINSLOT, FROSTY_RESOLVE_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Glacio3, Mainstat.ATK1),
    substats: substats(Substat.CritRate, Substat.CritDmg, Substat.Skill, Substat.AtkPct, Substat.FlatAtk,
      Substat.Basic),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Skill, Substat.FlatAtk,
      Substat.Basic, Substat.Heavy),
  }),
    rotation: CL_ROTATION_FAST,
});
