import { Stat, Attribute, WeaponType, Type, Subtype, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Debuff, Talent, Inherent, ResonanceMode, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { applied, appliedByMember, casting, isType, runningAction, currentMember, currentTeam, inflicting, queue, addBuff, revokeBuff, applyCurrent, applyEnemy, isHeld, applyTeam, asActor, maxStackIncrease, removeStack, revokeCurrent, revokeEnemy, stacksOf, stacksOfEnemy, forte3, addGain, addStatAs, addStat, frozenStacks } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { SWAP, ActionGroup, Action, SUCCESSFUL_DODGE } from "../../engine/def/action.js";
import { START } from "../../engine/def/markers.js";
import type { BulletDef } from "../../engine/def/actiondef.js";
import { TUNE_RUPTURE_SHIFTING, TUNE_SHIFTABLE, TUNE_BREAK, applyRupture, tuneRuptureResponse, tuneBreak, SWORD_BREAK, breakWhen } from "../../engine/def/tunebreak.js";
import { FUSION_BURST, FUSION_BURST_ACTIONS, queueOnApplier } from "../../engine/def/status.js";
import { EVERBRIGHT_POLESTAR } from "../../weapons/sword.js";
import { EMERALD_OF_GENESIS } from "../../weapons/standard.js";
import { FEATHER_EDGE } from "../../weapons/battlepass.js";
import { SIGILLUM_MAINSLOT, TRAILBLAZING_STAR_5PC, SIGILLUM } from "../../echoes/lahairoi.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";

function aemeathAction(id: string, def: { lays?: () => void; bullets?: BulletDef[]; [key: string]: unknown }): Action {
  const { lays, ...rest } = def;
  if (lays && rest.bullets) rest.bullets = laidBehind(rest.bullets, lays);
  return new Action(id, { element: Attribute.Fusion, scaling: Scaling.Atk, ...rest });
}
const event = (frame: number, fn: () => void, commitFrame = frame): BulletDef =>
  ({ hitFrame: frame, commitFrame, element: null, type: null, subtype: null, updateDebuffs: fn });
const laidBehind = (bullets: BulletDef[], lay: () => void): BulletDef[] =>
  bullets.flatMap((b) => [b, event(b.hitFrame + 5, lay, b.commitFrame ?? b.hitFrame)])
    .sort((a, b) => a.hitFrame - b.hitFrame);

const AEMEATH_FORM = new Buff({ name: "Aemeath: Aemeath Form" });
const MECH_FORM = new Buff({ name: "Aemeath: Mech Form" });

const SERAPHIC_DUO = new Buff({
  name: "Aemeath: Seraphic Duo",
  duration: 60 * 5,
});

const UNBOUND = new Buff({
  name: "Aemeath: Heavenfall Edict - Unbound",
  duration: 60 * 60,
  // Instant Response is ended here, not in its own hook, so that can't race the re-entry below
  afterAction: () => {
    if (runningAction(AHA2) || runningAction(MHA2) || runningAction(Lib2)) revokeCurrent(INSTANT_RESPONSE);
    if (runningAction(Lib2)) revokeCurrent(UNBOUND);
    else if (forte3() >= 4) applyCurrent(INSTANT_RESPONSE, 1);
  },
});

function toMech(): void {
  revokeCurrent(AEMEATH_FORM);
  applyCurrent(MECH_FORM, 1);
}
function toAemeath(): void {
  revokeCurrent(MECH_FORM);
  applyCurrent(AEMEATH_FORM, 1);
}
const TO_MECH = { updateBuffs: toMech };
const TO_AEMEATH = { updateBuffs: toAemeath };
const DUO = { updateBuffs: () => applyCurrent(SERAPHIC_DUO, 1) };
const AE = {};
const MECH = {};

const ABA1 = aemeathAction("Basic - Aemeath 1", { input: Input.Basic, castPosition: Position.Grounded,
  holds: AEMEATH_FORM, lacks: MECH_FORM, ...AE, animFrames: 23, animPriority: { 25: 1 }, castPriority: 2,
  node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [{ hitFrame: 16, mv: 4635, energy: 84,
    concerto: 167,
  offtune: 2664, forte2: 329 }]});
function laysEvery3s(skill: string): { lays: () => void } {
  const icd = new Buff({ name: `Aemeath: ${skill} (lay cooldown)`, duration: 60 * 3 });
  return {
    lays: () => {
      if (isHeld(icd)) return;
      applyCurrent(icd, 1);
      aemeathLays();
    },
  };
}
const AHA1 = aemeathAction("Heavy - Aemeath: Charged I", { castStamina: -2000, input: Input.BasicHold,
  holds: AEMEATH_FORM, castPriority: 2,
    ...AE, node: Node.Normal, cast: Cast.Heavy, type: Type.Liberation, bullets: [{ hitFrame: 0, mv: 9283, energy: 168,
    concerto: 334, offtune: 5337 }], updateDebuffs: () => {
  if (isHeld(AE_S3) && isHeld(INSTANT_RESPONSE)) aemeathLays();
} });
const AMA = aemeathAction("Mid-air - Aemeath Plunge", { castStamina: -3000, input: Input.Basic,
  castPosition: Position.Midair,
  holds: AEMEATH_FORM, lacks: MECH_FORM, endPosition: Position.Grounded, ...AE, animFrames: 53, animPriority: { 49: 2,
  53: 1 }, castPriority: 6, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 42, mv: 8629, energy: 155, concerto: 310, offtune: 4960, forte2: 1171 }]});
const ADC = aemeathAction("Dodge Counter - Aemeath", { inputPriority: 10, input: Input.Basic, after: [SUCCESSFUL_DODGE],
  holds: AEMEATH_FORM, ...AE, animFrames: 54, animPriority: { 0: 2, 54: 1 }, castPriority: 8, node: Node.Normal,
  cast: Cast.DodgeCounter, type: Type.Basic, bullets: [
    { hitFrame: 4, mv: 2602, energy: 32, concerto: 64, offtune: 1016, forte2: 290 },
    { hitFrame: 12, mv: 2602, energy: 32, concerto: 64, offtune: 1016, forte2: 290 },
    { hitFrame: 18, mv: 2602, energy: 32, concerto: 64, offtune: 1016, forte2: 290 },
    { hitFrame: 25, mv: 5203, energy: 64, concerto: 127, offtune: 2031, forte2: 580 },
    { hitFrame: 27, mv: 13006, energy: 159, concerto: 318, offtune: 5076, forte2: 1449 },
  ]});

const MBA1 = aemeathAction("Basic - Mech 1", { input: Input.Basic, holds: MECH_FORM, ...MECH, animFrames: 33,
  animPriority: { 35: 1 }, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 12, mv: 2320, energy: 42, concerto: 84, offtune: 1334, forte2: 215 },
    { hitFrame: 20, commitFrame: 12, mv: 2320, energy: 42, concerto: 84, offtune: 1334, forte2: 215 },
    { hitFrame: 28, commitFrame: 12, mv: 2320, energy: 42, concerto: 84, offtune: 1334, forte2: 215 },
  ]});
const MHA1 = aemeathAction("Heavy - Mech: Charged I", { input: Input.BasicHold, holds: MECH_FORM, castPriority: 2,
    ...MECH, node: Node.Normal, cast: Cast.Heavy, type: Type.Liberation,
      bullets: [{ hitFrame: 0, mv: 9283, energy: 167,
    concerto: 334, offtune: 5336 }], updateDebuffs: () => {
  if (isHeld(AE_S3) && isHeld(INSTANT_RESPONSE)) aemeathLays();
} });
const MDC = aemeathAction("Dodge Counter - Mech", { inputPriority: 10, input: Input.Basic, after: [SUCCESSFUL_DODGE],
  holds: MECH_FORM,
  ...MECH, animFrames: 66, animPriority: { 0: 2, 66: 1 }, castPriority: 8, node: Node.Normal, cast: Cast.DodgeCounter,
  type: Type.Basic, bullets: [
    { hitFrame: 0, mv: 2835, energy: 36, concerto: 72, offtune: 1150, forte2: 322 },
    { hitFrame: 10, mv: 945, energy: 12, concerto: 24, offtune: 384, forte2: 108 },
    { hitFrame: 14, commitFrame: 10, mv: 945, energy: 12, concerto: 24, offtune: 384, forte2: 108 },
    { hitFrame: 19, commitFrame: 10, mv: 945, energy: 12, concerto: 24, offtune: 384, forte2: 108 },
    { hitFrame: 23, commitFrame: 10, mv: 945, energy: 12, concerto: 24, offtune: 384, forte2: 108 },
    { hitFrame: 28, commitFrame: 10, mv: 945, energy: 12, concerto: 24, offtune: 384, forte2: 108 },
    { hitFrame: 32, commitFrame: 10, mv: 945, energy: 12, concerto: 24, offtune: 384, forte2: 108 },
    { hitFrame: 51, mv: 19844, energy: 252, concerto: 503, offtune: 8048, forte2: 2250 },
  ]});

const DUET = { node: Node.Forte, cast: Cast.Skill, type: Type.Liberation, castForte2: -10000 };
const isDuet = (): boolean => runningAction(AmyFSkill) || runningAction(MechFSkill);
const Duet = new Action("Seraphic Duet Resolver", { cast: Cast.Skill, resolve: () => (isHeld(MECH_FORM) ? MechFSkill
  : AmyFSkill) });

const Lib1 = aemeathAction("Liberation - Heavenfall Edict: Overdrive", {
  input: Input.Liberation, animFrames: 262, animPriority: { 264: 0 }, castPriority: 10, timestop: [0, 262],
    motionStop: [0, 262], cooldown: 60 * 25,
  node: Node.Liberation, cast: Cast.Liberation, type: Type.Liberation, bullets: [
    { hitFrame: 214, mv: 20080, offtune: 16800 },
    { hitFrame: 238, mv: 26774, offtune: 22400 },
    { hitFrame: 245, commitFrame: 238, mv: 26774, offtune: 22400 },
    { hitFrame: 252, commitFrame: 238, mv: 26774, offtune: 22400 },
  ], castConcerto: 2000,
  castEnergy: -12500, castForte2: 3000, castForte3: 1,
  updateBuffs: () => {
    toMech();
    applyCurrent(UNBOUND, 1);
    applyCurrent(STARDUST, 2);
  },
});
const Lib2 = aemeathAction("Liberation - Heavenfall Edict: Finale", { input: Input.Liberation, inputPriority: 1,
  minForte2: 20000, minForte3: 4, holds: UNBOUND,
  animFrames: 340, animPriority: { 342: 0 }, castPriority: 10, timestop: [0, 340], motionStop: [0, 340],
    cooldown: 60 * 25,
  node: Node.Liberation, cast: Cast.Liberation, type: Type.Liberation,
    bullets: [{ hitFrame: 260, mv: 178929, energy: 2000, offtune: 84000 }], castConcerto: 2000, castForte2: -20000,
    castForte3: -4,
  updateBuffs: () => {
    toAemeath();
    revokeCurrent(SERAPHIC_DUO);
  },
});

const INTRO_DEF = { node: Node.Intro, cast: Cast.Intro, type: Type.Intro, updateBuffs: () => applyCurrent(STARLUME,
  1) };
const Intro = aemeathAction("Intro - Songs Across the Universe", { input: Input.Intro, lacks: MECH_FORM,
  endPosition: Position.Grounded, qteFrames: 48, ...AE, ...laysEvery3s("Songs Across the Universe"), animFrames: 72,
  blocks: { swap: 60 }, animPriority: { 74: 2 }, castPriority: 11, motionStop: [5, 49], ...INTRO_DEF, bullets: [
    { hitFrame: 52, mv: 1346, energy: 100, offtune: 774 },
    { hitFrame: 56, mv: 1346, energy: 100, offtune: 774 },
    { hitFrame: 59, mv: 10766, energy: 800, offtune: 6189 },
  ], castConcerto: 1000, castForte2: 4000});
const EIntro = aemeathAction("Intro - Debut of Meteoric Radiance", { input: Input.Intro, holds: MECH_FORM,
  endPosition: Position.Grounded, qteFrames: 40, ...MECH, ...laysEvery3s("Debut of Meteoric Radiance"), animFrames: 74,
  blocks: { swap: 72 }, animPriority: { 76: 2 }, castPriority: 11, motionStop: [5, 44], ...INTRO_DEF, bullets: [
    { hitFrame: 42, mv: 6530, energy: 400, offtune: 3754 },
    { hitFrame: 60, mv: 9795, energy: 600, offtune: 5631 },
  ], castConcerto: 1000, castForte2: 4000});

const Outro = aemeathAction("Outro - Silent Protection", {
  animFrames: 0,
  cast: Cast.Outro, input: Input.SwapOut, minConcerto: 10000, castConcerto: -10000,
  updateBuffs: () => {
    const buff = isHeld(MODE_BURST) ? SILENT_PROTECTION_BURST : SILENT_PROTECTION_RUPTURE;
    for (const m of currentTeam().slots) {
      if (!m.resonator || m.resonator === AEMEATH_RESONATOR) continue;
      revokeBuff(m.resonator, buff);
      addBuff(m.resonator, buff, 1);
    }
  },
});

const STARLUME = new Buff({
  name: "Aemeath: Starlume Acceleration",
  duration: 60 * 15,
  updateBuffs: () => {
    if (runningAction(Lib1)) addGain({ forte3: 1 });
  },
  afterAction: () => { if (runningAction(Lib1)) revokeCurrent(STARLUME); },
});

const STARDUST = new Buff({
  name: "Aemeath: Stardust Resonance", maxStacks: 2, duration: 60 * 30,
  applyStats: () => {
    if (runningAction(Volley)) addStat(Stat.AddMv, 10935 * 5);
    if (!runningAction(DuetBurst)) return;
    addStat(Stat.MulMv, 200);
    if (isHeld(AE_S2)) addStatAs(AE_S2, Stat.MulMv, 200);
  },
  afterAction: () => { if (runningAction(Volley) || runningAction(DuetBurst)) removeStack(STARDUST, 1); },
});

const INSTANT_RESPONSE = new Buff({
  name: "Aemeath: Instant Response",
  updateBuffs: () => {
    if ((runningAction(AHA2) || runningAction(MHA2)) && isHeld(UNBOUND)) addGain({ forte2: 20000 });
  },
  afterAction: () => {
    if (isHeld(UNBOUND) || !isHeld(INSTANT_RESPONSE)) return;
    if (runningAction(AHA2) || runningAction(MHA2) || runningAction(Lib2)) revokeCurrent(INSTANT_RESPONSE);
  },
});
const AHA2 = aemeathAction("Heavy - Aemeath: Charged II", { castStamina: -2000, input: Input.BasicHold,
  inputPriority: 1,
  holds: [AEMEATH_FORM, INSTANT_RESPONSE], ...AE, animFrames: 95, animPriority: { 96: 1 }, castPriority: 3,
  node: Node.Normal, cast: Cast.Heavy, type: Type.Liberation, bullets: [
    { hitFrame: 44, mv: 1160, energy: 21, concerto: 42, offtune: 667, updateDebuffs: () => {
      if (isHeld(AE_S3) && isHeld(INSTANT_RESPONSE)) aemeathLays();
    } },
    { hitFrame: 49, commitFrame: 44, mv: 1160, energy: 21, concerto: 42, offtune: 667 },
    { hitFrame: 60, mv: 1160, energy: 21, concerto: 42, offtune: 667 },
    { hitFrame: 66, commitFrame: 60, mv: 1160, energy: 21, concerto: 42, offtune: 667 },
    { hitFrame: 81, mv: 18560, energy: 334, concerto: 667, offtune: 10669 },
  ]});
const MHA2 = aemeathAction("Heavy - Mech: Charged II", { input: Input.BasicHold, inputPriority: 1,
    holds: [MECH_FORM, INSTANT_RESPONSE], ...MECH, animFrames: 56, animPriority: { 58: 1 }, castPriority: 3,
    node: Node.Normal, cast: Cast.Heavy, type: Type.Liberation, bullets: [{ hitFrame: 40, mv: 23200, energy: 417,
    concerto: 834, offtune: 13336, updateDebuffs: () => {
  if (isHeld(AE_S3) && isHeld(INSTANT_RESPONSE)) aemeathLays();
} }]});

const AE_INHERENT_1 = new Inherent({
  name: "Inherent: Before All Sounds",
  applyStats: () => {
    if ((isHeld(INSTANT_RESPONSE) || isHeld(BRILLIANCE)) && casting(Cast.Heavy)) addStat(Stat.Amp, 200);
  },
});

const AEMEATH_TALENTS = new Talent({
  name: "Aemeath: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.CritRate, 8]],
});

const AE_INHERENT_2 = new Inherent({
  name: "Inherent: Between the Stars",
  hitGlobal: () => {
    const actor = currentTeam().slot;
    const slot = 1 << currentTeam().active;
    if (isHeld(MODE_BURST)) {
      if (!appliedByMember(FUSION_BURST, actor) || (stacksOf(BETWEEN_THE_STARS_BURST) & slot) !== 0) return;
      applyCurrent(BETWEEN_THE_STARS_BURST, slot);
      return;
    }
    if (!appliedByMember(TUNE_RUPTURE_SHIFTING, actor) && !isType(Type.Rupture)) return;
    if ((stacksOf(BETWEEN_THE_STARS_RUPTURE) & slot) !== 0) return;
    applyCurrent(BETWEEN_THE_STARS_RUPTURE, slot);
  },
});

const TB_BASE = breakWhen(tuneBreak(90, 90, [0, 89], [0, 68], SWORD_BREAK), { lacks: MECH_FORM });
const TB_FORM = breakWhen(tuneBreak(94, 94, [0, 94], [0, 64], [[4, 17334], [48, 22666], [74, 120000]]),
  { holds: MECH_FORM });

const BRILLIANCE = new Buff({
  name: "Aemeath S1: Instant Response - Brilliance",
  updateBuffs: () => {
    if ((runningAction(AHA2) || runningAction(MHA2)) && !isHeld(UNBOUND)) addGain({ forte2: 10000 });
  },
  afterAction: () => {
    if (runningAction(AHA2) || runningAction(MHA2) || runningAction(Lib2)) revokeCurrent(BRILLIANCE);
  },
});
const AE_S1 = new Sequence({
  name: "Aemeath S1: Gilded Glimmer of the First Dawn",
  combatStart: () => {
    applyCurrent(BRILLIANCE, 1);
    applyCurrent(INSTANT_RESPONSE, 1);
  },
  applyStats: () => {
    if ((isHeld(INSTANT_RESPONSE) || isHeld(BRILLIANCE)) && casting(Cast.Heavy)) addStat(Stat.CritDmg, 300);
  },
});

const AE_S2 = new Sequence({
  name: "Aemeath S2: Downy Notes of Snowfluff",
  applyStats: () => {
    if (isDuet()) addStat(Stat.MulMv, 100);
    if (runningAction(Volley)) addStat(Stat.MulMv, isHeld(STARDUST) ? 70 : 40);
  },
});

const AE_S3 = new Sequence({
  name: "Aemeath S3: Fervor Sightly Burns Bright as New",
  applyStats: () => {
    if (runningAction(Lib2)) addStat(Stat.MulMv, 100);
    if (runningAction(Lib1)) addStat(Stat.MulMv, 40);
  },
});

const ETHEREAL_WALTZ = new Buff({
  name: "Aemeath S4: Ethereal Waltz on Binary Tides",
  duration: 60 * 30,
  stats: [[Stat.DmgBonus, 20]],
});
const AE_S4 = new Sequence({
  name: "Aemeath S4: Ethereal Waltz on Binary Tides",
  updateBuffs: () => {
    if (runningAction(Intro) || runningAction(EIntro) || runningAction(ArmamentMerge) || runningAction(CallOfDawn) ||
      isDuet()) applyTeam(ETHEREAL_WALTZ, 1);
  },
});

const AE_S5 = new Sequence({ name: "Aemeath S5: Voyage to the Astral Shore" });

// The 140 UniqueAmp1 is a fixed 80%/275% crit averaged out (0.2 + 0.8 x 2.75 = 2.4):
// Tune Rupture DMG has no Subtype to scope a crit to
const AE_S6 = new Sequence({
  name: "Aemeath S6: A Zephyr-Kissed Journey to You",
  // Not in combatStart: her Resonance Mode isn't equipped yet there
  updateGlobal: () => {
    if (!isHeld(MODE_BURST)) { maxStackIncrease(RUPTUROUS_TRAIL, 30); return; }
    maxStackIncrease(FUSION_TRAIL, 30);
  },
  hitGlobal: () => {
    if (!isHeld(MODE_BURST)) return;
    asActor(() => {
      addStat(Stat.CritRate, 80, Subtype.FusionBurst);
      addStat(Stat.CritDmg, 275, Subtype.FusionBurst);
    });
  },
  applyStats: () => {
    addStat(Stat.DamageReduce, -40, Type.Liberation);
    if (runningAction(Volley) || runningAction(Starburst)) addStat(Stat.UniqueAmp1, 140);
  },
});

const AE_SEQUENCES = [AE_S1, AE_S2, AE_S3, AE_S4, AE_S5, AE_S6];

const Starburst = aemeathAction("Tune Rupture Response - Starburst", { animFrames: 0, node: Node.Forte,
  cast: Cast.RuptureResponse, type: Type.Rupture, bullets: [{ hitFrame: 0, mv: 59643 }], scaling: Scaling.Tune });

const Volley = aemeathAction("Forte - Seraphic Duet: Tune Rupture", { node: Node.Forte, type: Type.Rupture,
  bullets: [{ hitFrame: 0, mv: 10935 * 5 }], scaling: Scaling.Tune });

const RUPTUROUS_TRAIL = new Debuff({
  name: "Aemeath: Rupturous Trail", maxStacks: 30, duration: 60 * 30,
  applyStats: () => { if (runningAction(Volley)) addStat(Stat.MulMv, 4 * frozenStacks()); },
  afterHit: () => { if (runningAction(Volley) && stacksOf(STARDUST) !== 2) revokeEnemy(RUPTUROUS_TRAIL); },
});

// The stacks are a bitmask: one bit per team slot that has triggered it
const betweenTheStars = (): number => {
  const slots = frozenStacks();
  return (slots & 1) + ((slots >> 1) & 1) + ((slots >> 2) & 1);
};

const BETWEEN_THE_STARS_RUPTURE = new Buff({
  name: "Inherent: Between the Stars (rupture)", maxStacks: 1 + 2 + 4,
  display: () => `Inherent: Between the Stars (rupture) x${betweenTheStars()}`,
  applyStats: () => {
    const tiers = betweenTheStars();
    if (isHeld(AE_S3)) addStatAs(AE_S3, Stat.CritDmg, 60);
    else addStat(Stat.CritDmg, 20 * tiers);
    if (!runningAction(Lib2)) return;
    if (tiers >= 3) addStat(Stat.Amp, 25);
    else if (isHeld(AE_S3)) addStatAs(AE_S3, Stat.Amp, 25);
  },
});

const SILENT_PROTECTION_RUPTURE = new Buff({
  name: "Aemeath: Outro (rupture)", maxStacks: 2, duration: 60 * 20,
  grants: [{ on: inflicting(() => appliedByMember(TUNE_RUPTURE_SHIFTING, currentMember()) > 0) }],
  applyStats: () => addStat(Stat.Amp, frozenStacks() === 2 ? 20 : 10),
});

function aemeathLays(): void {
  if (isHeld(MODE_BURST)) applyEnemy(FUSION_BURST, 1);
  else if (isHeld(MODE_RUPTURE)) applyRupture();
}
function duetLands(): void {
  if (isHeld(AE_S6)) applyEnemy(isHeld(MODE_BURST) ? FUSION_TRAIL : RUPTUROUS_TRAIL, 10);
}
function duetFlumes(): void {
  if (isHeld(MODE_RUPTURE)) queue(Volley);
}
function duetDetonates(): void {
  if (isHeld(MODE_BURST)) queue(DuetBurst);
}

const MODE_RUPTURE = new ResonanceMode({
  name: "Resonance Mode - Tune Rupture",
  combatStart: () => applyEnemy(TUNE_SHIFTABLE, 1),
  hitGlobal: () => {
    tuneRuptureResponse(Starburst);
    if (isType(Type.Rupture) && !runningAction(Volley)) applyEnemy(RUPTUROUS_TRAIL, isHeld(AE_S6) ? 20 : 10);
  },
});

const DuetBurst = new Action("Forte - Seraphic Duet: Fusion Burst", {
  element: Attribute.Fusion, type: Type.Status, subtype: Subtype.FusionBurst, scaling: Scaling.Dot,
    bullets: [{ hitFrame: 0 }],
});

const FUSION_TRAIL = new Debuff({
  name: "Aemeath: Fusion Trail", maxStacks: 30, duration: 60 * 30,
  applyStats: () => {
    if (!runningAction(DuetBurst)) return;
    // Read here: inside `addStatAs` the current gear is the sequence, not this debuff
    const trail = frozenStacks();
    addStat(Stat.MulMv, 10 * trail);
    if (isHeld(AE_S2)) addStatAs(AE_S2, Stat.MulMv, 5 * trail);
  },
  afterHit: () => { if (runningAction(DuetBurst) && stacksOf(STARDUST) !== 2) revokeEnemy(FUSION_TRAIL); },
});

const BETWEEN_THE_STARS_BURST = new Buff({
  name: "Inherent: Between the Stars (burst)", maxStacks: 1 + 2 + 4,
  display: () => `Inherent: Between the Stars (burst) x${Math.min(2, betweenTheStars())}`,
  applyStats: () => {
    const n = Math.min(2, betweenTheStars());
    if (isHeld(AE_S3)) addStatAs(AE_S3, Stat.CritDmg, 60);
    else addStat(Stat.CritDmg, 30 * n);
    if (!runningAction(Lib2)) return;
    if (n >= 2) addStat(Stat.Amp, 25);
    else if (isHeld(AE_S3)) addStatAs(AE_S3, Stat.Amp, 25);
  },
});

const SILENT_PROTECTION_BURST = new Buff({
  name: "Aemeath: Outro (burst)", maxStacks: 2, duration: 60 * 20,
  grants: [{ on: inflicting(() => appliedByMember(FUSION_BURST, currentMember()) > 0) }],
  applyStats: () => addStat(Stat.Amp, frozenStacks() === 2 ? 20 : 10),
});

const BURST_CHECK = new Buff({
  tick: {
    every: 12,
    fire: () => {
      if (stacksOfEnemy(FUSION_BURST) <= 5) return;
      queueOnApplier(FUSION_BURST, FUSION_BURST_ACTIONS[currentTeam().enemyMax(FUSION_BURST)]!);
      revokeEnemy(FUSION_BURST);
      applyEnemy(FUSION_BURST, 1);
      applyEnemy(FUSION_TRAIL, isHeld(AE_S6) ? 2 : 1);
    },
  },
});

const MODE_BURST = new ResonanceMode({
  name: "Resonance Mode - Fusion Burst",
  combatStart: () => applyCurrent(BURST_CHECK, 1),
  hitGlobal: () => {
    if (stacksOfEnemy(FUSION_BURST) === 0) {
      applyEnemy(FUSION_BURST, 1);
    }
    const landed = applied(FUSION_BURST);
    if (landed > 0) applyEnemy(FUSION_TRAIL, isHeld(AE_S6) ? landed * 2 : landed);
  },
});
const AmyFSkill = aemeathAction("Forte - Seraphic Duet: Overture", { input: Input.Skill, inputPriority: 1,
  minForte2: 10000, holds: [SERAPHIC_DUO, AEMEATH_FORM], animFrames: 180, blocks: { swap: 180 },
    animPriority: { 183: 2 },
  castPriority: 10, timestop: [0, 99], motionStop: [0, 99], ...DUET, bullets: [
    { hitFrame: 0, mv: 1790, energy: 25, concerto: 50, offtune: 800 },
    { hitFrame: 40, mv: 1492, energy: 21, concerto: 42, offtune: 667 },
    { hitFrame: 44, commitFrame: 40, mv: 1492, energy: 21, concerto: 42, offtune: 667 },
    { hitFrame: 48, commitFrame: 40, mv: 1492, energy: 21, concerto: 42, offtune: 667 },
    { hitFrame: 52, commitFrame: 40, mv: 1492, energy: 21, concerto: 42, offtune: 667 },
    { hitFrame: 56, commitFrame: 40, mv: 1492, energy: 21, concerto: 42, offtune: 667 },
    { hitFrame: 60, commitFrame: 40, mv: 1492, energy: 21, concerto: 42, offtune: 667 },
    { hitFrame: 120, mv: 2386, energy: 34, concerto: 67, offtune: 1067 },
    { hitFrame: 124, commitFrame: 120, mv: 2386, energy: 34, concerto: 67, offtune: 1067 },
    { hitFrame: 128, commitFrame: 120, mv: 2386, energy: 34, concerto: 67, offtune: 1067 },
    { hitFrame: 153, commitFrame: 120, mv: 5965, energy: 84, concerto: 167, offtune: 2667 },
    { hitFrame: 159, commitFrame: 120, mv: 5965, energy: 84, concerto: 167, offtune: 2667 },
    event(160, duetLands),
    { hitFrame: 165, commitFrame: 120, mv: 5965, energy: 84, concerto: 167, offtune: 2667, forte3: 1 },
    event(165, duetFlumes),
    event(180, duetDetonates),
  ], updateBuffs: () => {
    toMech();
    revokeCurrent(SERAPHIC_DUO);
  } });
const MechFSkill = aemeathAction("Forte - Seraphic Duet: Encore", { input: Input.Skill, inputPriority: 1,
  minForte2: 10000, holds: [SERAPHIC_DUO, MECH_FORM], animFrames: 145, blocks: { swap: 145 }, animPriority: { 146: 2 },
  castPriority: 10, timestop: [0, 60], motionStop: [0, 60], ...DUET, bullets: [
    { hitFrame: 0, mv: 1790, energy: 25, concerto: 50, offtune: 800 },
    { hitFrame: 6, commitFrame: 0, mv: 1790, energy: 25, concerto: 50, offtune: 800 },
    { hitFrame: 68, mv: 3579, energy: 50, concerto: 100, offtune: 1600 },
    { hitFrame: 80, commitFrame: 68, mv: 3579, energy: 50, concerto: 100, offtune: 1600 },
    { hitFrame: 89, mv: 1790, energy: 25, concerto: 50, offtune: 800 },
    { hitFrame: 101, commitFrame: 89, mv: 1790, energy: 25, concerto: 50, offtune: 800 },
    { hitFrame: 120, mv: 17893, energy: 250, concerto: 500, offtune: 8000 },
    { hitFrame: 124, mv: 3579, energy: 50, concerto: 100, offtune: 1600, forte3: 1 },
    event(135, duetLands),
    event(141, duetFlumes),
    event(145, duetDetonates),
  ], updateBuffs: () => {
    toAemeath();
    revokeCurrent(SERAPHIC_DUO);
  } });
const ABA2 = aemeathAction("Basic - Aemeath 2", { input: Input.Basic, inputPriority: 1, holds: AEMEATH_FORM, ...AE,
  animFrames: 43, animPriority: { 45: 1 }, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [
    { hitFrame: 6, mv: 1389, energy: 25, concerto: 50, offtune: 799, forte2: 129 },
    { hitFrame: 11, mv: 2084, energy: 38, concerto: 75, offtune: 1198, forte2: 193 },
    { hitFrame: 23, mv: 3473, energy: 63, concerto: 125, offtune: 1996, forte2: 322 },
  ]});
const ABA3 = aemeathAction("Basic - Aemeath 3", { input: Input.Basic, inputPriority: 1, after: [ABA2, AHA2, Intro,
  TUNE_BREAK], holds: AEMEATH_FORM, ...AE, ...laysEvery3s("Aemeath 3"), animFrames: 46, animPriority: { 48: 1 },
  castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 4, mv: 932, energy: 17, concerto: 34, offtune: 536, forte2: 167 },
    { hitFrame: 12, mv: 932, energy: 17, concerto: 34, offtune: 536, forte2: 167 },
    { hitFrame: 18, mv: 932, energy: 17, concerto: 34, offtune: 536, forte2: 167 },
    { hitFrame: 25, mv: 1863, energy: 34, concerto: 67, offtune: 1071, forte2: 333 },
    { hitFrame: 27, mv: 4656, energy: 84, concerto: 168, offtune: 2676, forte2: 832 },
  ]});
const ABA4 = aemeathAction("Basic - Aemeath 4", { input: Input.Basic, inputPriority: 1, after: [ABA3, ADC],
  holds: AEMEATH_FORM, ...AE, ...laysEvery3s("Aemeath 4"), animFrames: 60, animPriority: { 62: 1 }, castPriority: 2,
  node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 0, mv: 673, energy: 13, concerto: 25, offtune: 387, forte2: 117 },
    { hitFrame: 2, mv: 673, energy: 13, concerto: 25, offtune: 387, forte2: 117 },
    { hitFrame: 11, mv: 673, energy: 13, concerto: 25, offtune: 387, forte2: 117 },
    { hitFrame: 20, mv: 673, energy: 13, concerto: 25, offtune: 387, forte2: 117 },
    { hitFrame: 29, mv: 673, energy: 13, concerto: 25, offtune: 387, forte2: 117 },
    { hitFrame: 46, mv: 10094, energy: 182, concerto: 363, offtune: 5802, forte2: 1746 },
  ], ...DUO });

const ArmamentMerge = aemeathAction("Skill - Sync Strike: Armament Merge", { input: Input.Skill,
  after: [ABA2, ABA3, ABA4, AHA1, AHA2, ADC], holds: AEMEATH_FORM, ...AE, ...laysEvery3s("Sync Strike: Armament Merge"),
  animFrames: 79, animPriority: { 81: 2 }, castPriority: 4, node: Node.Skill, cast: Cast.Skill, type: Type.Skill,
  bullets: [
    { hitFrame: 6, mv: 6729, energy: 121, concerto: 242, offtune: 3868, forte2: 914 },
    { hitFrame: 44, mv: 2692, energy: 49, concerto: 97, offtune: 1548, forte2: 366 },
    { hitFrame: 65, mv: 4038, energy: 73, concerto: 146, offtune: 2321, forte2: 549 },
  ], ...TO_MECH });
const MBA2 = aemeathAction("Basic - Mech 2", { input: Input.Basic, inputPriority: 1, after: [MBA1, MHA1, ArmamentMerge,
  Lib1, AmyFSkill], holds: MECH_FORM, ...MECH, animFrames: 47, animPriority: { 49: 1 }, castPriority: 2,
  node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 10, mv: 1857, energy: 34, concerto: 67, offtune: 1068, forte2: 192 },
    { hitFrame: 31, mv: 7426, energy: 134, concerto: 267, offtune: 4269, forte2: 768 },
  ]});
const MBA3 = aemeathAction("Basic - Mech 3", { input: Input.Basic, inputPriority: 1, after: [MBA2, MHA2, EIntro,
  TUNE_BREAK], holds: MECH_FORM, ...MECH, ...laysEvery3s("Mech 3"), animFrames: 64, animPriority: { 66: 1 },
  castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 0, mv: 1165, energy: 21, concerto: 42, offtune: 670, forte2: 199 },
    { hitFrame: 10, mv: 389, energy: 7, concerto: 14, offtune: 224, forte2: 67 },
    { hitFrame: 14, commitFrame: 10, mv: 389, energy: 7, concerto: 14, offtune: 224, forte2: 67 },
    { hitFrame: 19, commitFrame: 10, mv: 389, energy: 7, concerto: 14, offtune: 224, forte2: 67 },
    { hitFrame: 23, commitFrame: 10, mv: 389, energy: 7, concerto: 14, offtune: 224, forte2: 67 },
    { hitFrame: 28, commitFrame: 10, mv: 389, energy: 7, concerto: 14, offtune: 224, forte2: 67 },
    { hitFrame: 32, commitFrame: 10, mv: 389, energy: 7, concerto: 14, offtune: 224, forte2: 67 },
    { hitFrame: 51, mv: 8154, energy: 147, concerto: 293, offtune: 4688, forte2: 1387 },
  ]});
const MBA4 = aemeathAction("Basic - Mech 4", { input: Input.Basic, inputPriority: 1, after: [MBA3, MDC],
  holds: MECH_FORM, ...MECH, ...laysEvery3s("Mech 4"), animFrames: 62, animPriority: { 64: 1 }, castPriority: 2,
  node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 38, mv: 4038, energy: 73, concerto: 146, offtune: 2321, forte2: 699 },
    { hitFrame: 71, commitFrame: 38, mv: 9421, energy: 170, concerto: 339, offtune: 5416, forte2: 1629 },
  ], ...DUO });
const CallOfDawn = aemeathAction("Skill - Sync Strike: Call of Dawn", { input: Input.Skill, after: [MBA2, MBA3, MBA4,
  MHA1, MHA2, MDC], holds: MECH_FORM, ...MECH, ...laysEvery3s("Sync Strike: Call of Dawn"), animFrames: 72,
  animPriority: { 74: 2 }, castPriority: 4, node: Node.Skill, cast: Cast.Skill, type: Type.Skill, bullets: [
    { hitFrame: 10, mv: 1633, energy: 30, concerto: 59, offtune: 939, forte2: 222 },
    { hitFrame: 52, mv: 1633, energy: 30, concerto: 59, offtune: 939, forte2: 222 },
    { hitFrame: 56, mv: 1633, energy: 30, concerto: 59, offtune: 939, forte2: 222 },
    { hitFrame: 59, mv: 11428, energy: 206, concerto: 411, offtune: 6569, forte2: 1552 },
  ], ...TO_AEMEATH });
ABA2.setAfter([ABA1, AHA1, AMA, CallOfDawn, MechFSkill]);

export const AEMEATH_RESONATOR = new Resonator({
  id: 1210,
  body: Body.FemaleM,
  forms: [{ buff: MECH_FORM, body: Body.FemaleZ2 }],
  release: 3.1,
  name: "Aemeath",
  talent: AEMEATH_TALENTS,
  inherent1: AE_INHERENT_1,
  inherent2: AE_INHERENT_2,
  element: Attribute.Fusion,
  weapon: WeaponType.Sword,
  color: "#ff4680",
  actions: [ABA1, ABA1.swapIn(), ABA2, ABA3, ABA4, AHA1, AHA2, AMA, AMA.swapIn(), ADC, MBA1, MBA1.swapIn(), MBA2, MBA3,
    MBA4, MHA1, MHA2, MDC, ArmamentMerge, CallOfDawn, AmyFSkill, MechFSkill, Lib1, Lib2, Intro, EIntro, Outro, TB_BASE,
    TB_FORM],
  maxEnergy: 12500,
  forteScale: [1, 0.01, 1, 1, 1],
  maxForte2: 20000,
  maxForte3: 4,
  combatStart: () => applyCurrent(AEMEATH_FORM, 1),

  stats: [
    [Stat.BaseHp, 11025], [Stat.BaseAtk, 425], [Stat.BaseDef, 1148.8868],
    [Stat.TBB, 10],
  ],
});

const ABA123 = new ActionGroup("Basic - Aemeath 123", [ABA1, ABA2, ABA3]);
const ABA234 = new ActionGroup("Basic - Aemeath 234", [ABA2, ABA3, ABA4]);
const ABA1234 = new ActionGroup("Basic - Aemeath 1234", [ABA1, ABA2, ABA3, ABA4]);
const MBA234 = new ActionGroup("Basic - Mech 234", [MBA2, MBA3, MBA4]);

const ABA34 = new ActionGroup("Basic - Aemeath 34", [ABA3, ABA4]);

const AE_ROTATION_BURST = new Rotation([
  Intro, SIGILLUM, ABA34, Lib1,
  MBA234, Duet,
  ABA234, Duet,
  MHA2, Lib2,
  Outro,
]);

const AE_ROTATION_S1_BURST = new Rotation([
  START, ABA1.insta(), AHA2.insta(), SWAP,

  Intro, SIGILLUM, ABA34, Lib1,
  MBA234, Duet,
  ABA234, Duet,
  MHA2, Lib2,
  Outro,
]);

const AE_ROTATION_RUPTURE = new Rotation([
  Intro, SIGILLUM, ABA34, Lib1,
  MBA234, Duet,
  ABA234, Duet,
  MHA2, Lib2, ABA123.instaSwap(),
  Outro,
]);
const AE_ROTATION_S1_RUPTURE = new Rotation([
  START, ABA1.insta(), AHA2.insta(), SWAP,

  Intro, SIGILLUM, ABA34, Lib1,
  MBA234, Duet,
  ABA234, Duet,
  MHA2, Lib2, ABA123.instaSwap(),
  Outro,
]);

export const AEMEATH_RUPTURE = new Loadout({
  id: 12101,
  resonator: AEMEATH_RESONATOR,
  weapons: [EVERBRIGHT_POLESTAR, EMERALD_OF_GENESIS, FEATHER_EDGE],
  echoes: new Echoes({
    sets: [new EchoLoadout(SIGILLUM_MAINSLOT, TRAILBLAZING_STAR_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Fusion3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.Liberation, Substat.AtkPct, Substat.FlatAtk,
      Substat.Basic),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Liberation, Substat.FlatAtk,
      Substat.Basic, Substat.Skill),
  }),
  rotation: { 0: AE_ROTATION_RUPTURE, 1: AE_ROTATION_S1_RUPTURE },
  sequences: AE_SEQUENCES,
  mode: MODE_RUPTURE,
});

export const AEMEATH_BURST = new Loadout({
  id: 12102,
  resonator: AEMEATH_RESONATOR,
  weapons: [EVERBRIGHT_POLESTAR, EMERALD_OF_GENESIS, FEATHER_EDGE],
  echoes: new Echoes({
    sets: [
    new EchoLoadout(SIGILLUM_MAINSLOT, TRAILBLAZING_STAR_5PC),
  ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Fusion3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.Liberation, Substat.AtkPct, Substat.FlatAtk,
      Substat.Basic),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.Liberation, Substat.AtkPct, Substat.FlatAtk,
      Substat.Basic, Substat.Skill),
  }),
  rotation: { 0: AE_ROTATION_BURST, 1: AE_ROTATION_S1_BURST },
  sequences: AE_SEQUENCES,
  mode: MODE_BURST,
});
