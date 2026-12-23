import { Stat, Attribute, WeaponType, Type, Subtype, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Debuff, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { isType, appliedByMe, currentCast, currentHit, runningAction, runningAnyOf, currentTeam, currentFrame, runningBullet, queue, applyCurrent, applyTeam, addBuff, revokeCurrent, applyEnemy, isHeld, stacksOfEnemy, stacksOfTeam, maxStackIncrease, dropMaxStackIncrease, addStat, frozenStacks } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { DODGE, Action, ActionGroup } from "../../engine/def/action.js";
import { SWAPIN } from "../../engine/def/markers.js";
import { HEALS, HAVOC_BANE, GLACIO_CHAFE, ELECTRO_FLARE, FUSION_BURST, AERO_EROSION, SPECTRO_FRAZZLE, ELECTRO_RAGE, inflictedNegativeStatusBy, gainShield } from "../../engine/def/status.js";
import { KUMOKIRI, STARFIELD_CALIBRATOR, WILDFIRE_MARK } from "../../weapons/broadblade.js";
import { DISCORD, LUSTROUS_RAZOR, NEW_STD_BRAUDBLADE } from "../../weapons/standard.js";
import { AUTUMNTRACE } from "../../weapons/battlepass.js";
import { THRENODIAN_LEVIATHAN_MAINSLOT, THREAD_OF_SEVERED_FATE_3PC, THRENODIAN_LEVIATHAN } from "../../echoes/septimont.js";
import { BELL_BORNE_GEOCHELONE_MAINSLOT, FALLACY_MAINSLOT, HAVOC_ECLIPSE_2PC, HERON_MAINSLOT, MOONLIT_CLOUDS_2PC, MOONLIT_CLOUDS_5PC, REJUV_2PC, REJUV_5PC, FALLACY, HERON, BELL_BORNE_GEOCHELONE } from "../../echoes/jinzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { timedAs } from "../timed.js";
import FRAMES from "../../../import/1508.json" with { type: "json" };

const timed = timedAs({ forte2: null, forte3: null });

function chisaAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Havoc, scaling: Scaling.Atk, ...def });
}

const CHAINSAW_MODE = new Buff({ name: "Chisa: Chainsaw Mode" });
const RENDING_LUNGE_READY = new Buff({ name: "Chisa: Rending Lunge Ready" });
const READY_LUNGE = { updateBuffs: () => applyCurrent(RENDING_LUNGE_READY, 1) };

const Intro = chisaAction("Reverberance - Return", timed(FRAMES["1508600 AM_SkillQte"], { cast: Cast.Intro }));
const Outro = chisaAction("Unraveling - Law Zero", { cast: Cast.Outro, totalFrames: 0,
  updateBuffs: () => applyTeam(RESONANT_THREAD_OF_CLOSURE, 1)
});

const blitz = () => ({
  updateBuffs: () => applyCurrent(RING_CONSUMED, -currentCast().bullets.reduce((n, b) => n + b.forte1, 0)),
});
const MARK_SNARE = { updateDebuffs: () => applyEnemy(UNSEEN_SNARE, 1) };
const SNIP_HEAL = { updateDebuffs: () => applyCurrent(HEALS, 1) };

const BA1 = chisaAction("Reign of Silence 1", timed(FRAMES["1508001 AM_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded, lacks: CHAINSAW_MODE }));
const DodgeCounterBA2 = chisaAction("Reign of Silence 2", timed(FRAMES["1508011 AM_Attack02_LimitDodge"],
  { cast: Cast.DodgeCounter, ...READY_LUNGE }));
const ReignOfSilenceMidAir = chisaAction("Reign of Silence Plunge", timed(FRAMES["1508008 AM_AirAttack_End midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, endPosition: Position.Grounded }));

const HA = chisaAction("Reign of Silence", timed(FRAMES["1508000 AM_H_Attack01"],
  { cast: Cast.Heavy, endPosition: Position.Midair }));
const SeveredFacet = chisaAction("Severed Facet (Mid-Air)", timed(FRAMES["1508016 AM_Attack_Ex2_Air"],
  { cast: Cast.Heavy, after: [HA], castPosition: Position.Midair }));

const Skill = chisaAction("Eye of Unraveling", timed(FRAMES["1508200 AM_Skill01"], { cooldown: 60 * 12,
    cast: Cast.Skill, ...MARK_SNARE, updateBuffs: () => {
  if (!isHeld(CHAINSAW_MODE)) applyCurrent(RENDING_LUNGE_READY, 1);
} }));

const ENTER_CHAINSAW = {
  updateBuffs: () => {
    revokeCurrent(RENDING_LUNGE_READY);
    applyCurrent(CHAINSAW_MODE, 1);
  },
};
const SerratedLoop = chisaAction("Serrated Loop", timed({ ...FRAMES["1508300 AM_Skill02"],
  hits: FRAMES["1508300 AM_Skill02"].hits.slice(0, 8) }, { inputPriority: 1, castPosition: Position.Grounded,
  minForte1: 100, cast: Cast.Skill, bullets: [{ hit: 8, forte1: 100 }], castForte1: -100, ...MARK_SNARE,
  ...ENTER_CHAINSAW }));
const SerratedLoopHold = chisaAction("Serrated Loop (Hold)", timed(FRAMES["1508300 AM_Skill02"],
  { input: Input.SkillHold, castPosition: Position.Grounded, minForte1: 100, cast: Cast.Skill, ...MARK_SNARE,
  ...ENTER_CHAINSAW }));

const Liberation = chisaAction("Moment of Nihility", timed(FRAMES["1508500 AM_Burst01"], { cast: Cast.Liberation,
  cooldown: 60 * 25, updateBuffs: () => applyCurrent(WOVEN_MYRIAD_CONVERGENCE, 1),
  bullets: [{ hitFrame: 170, element: null, type: null, subtype: null, updateDebuffs: () => applyCurrent(HEALS,
  1) }] }));
const BA2 = chisaAction("Reign of Silence 2", timed(FRAMES["1508002 AM_Attack02"],
  { inputPriority: 1, after: [BA1, ReignOfSilenceMidAir, Liberation, Intro], cast: Cast.Basic, ...READY_LUNGE }));
const RendingLunge = chisaAction("Rending Lunge", timed(FRAMES["1508007 AM_Attack_Ex3"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA2, DodgeCounterBA2, Skill], holds: RENDING_LUNGE_READY,
  updateBuffs: () => revokeCurrent(RENDING_LUNGE_READY) }));
const HangingFinality = chisaAction("Hanging Finality", timed([FRAMES["1508003 AM_Attack03_Start"],
  FRAMES["1508003 AM_Attack03_End midair"]], { cast: Cast.Basic, inputPriority: 1, after: [HA, SeveredFacet,
  RendingLunge], castPosition: Position.Midair, endPosition: Position.Grounded }));
const DeathSnip = chisaAction("Death Snip", { cast: Cast.Basic, inputPriority: 1, after: [RendingLunge,
  HangingFinality], castPosition: Position.Grounded, totalFrames: 15, type: Type.Liberation, bullets: [
    { hitFrame: 14, mv: 2981, energy: 42, concerto: 84, offtune: 1333, forte1: 4 },
  ]});
const Spread = chisaAction("Death Snip: Spread", { cast: Cast.Basic, inputPriority: 1, after: [DeathSnip],
  totalFrames: 3, type: Type.Liberation, bullets: [
    { hitFrame: 17, commitFrame: 0, mv: 4778, energy: 67, concerto: 134, offtune: 2136, forte1: 9 },
  ]});
const DeathSnipEnd = chisaAction("Basic - Death Snip (End)", { input: Input.Auto, after: [DeathSnip, Spread],
  totalFrames: 58, castPriority: 2, node: Node.Normal, type: Type.Liberation, bullets: [
    { hitFrame: 39, mv: 1491, energy: 21, concerto: 42, offtune: 667, forte1: 2 },
    { hitFrame: 50, mv: 10434, energy: 146, concerto: 292, offtune: 4665, forte1: 12 },
    { hitFrame: 52, element: null, type: null, subtype: null, ...SNIP_HEAL },
  ]});
/*
const ThreadWithdrawn = chisaAction("Basic - Thread Withdrawn", { input: Input.Basic, inputPriority: 1, after: [Spread],
  totalFrames: 56, animPriority: { 0: 4, 34: 2 }, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type:
    Type.Basic,
  bullets: [
    { hitFrame: 6, mv: 1015, energy: 22, concerto: 43, offtune: 681, forte1: 3 },
    { hitFrame: 15, commitFrame: 6, mv: 1015, energy: 22, concerto: 43, offtune: 681, forte1: 3 },
    { hitFrame: 48, commitFrame: 6, mv: 4735, energy: 100, concerto: 199, offtune: 3176, forte1: 10 },
  ]});
  */

const Blitz1 = chisaAction("Sawring Blitz 1", timed(FRAMES["1508401 AM_Sp_Attack01"], { castPosition: Position.Grounded,
  holds: CHAINSAW_MODE, node: Node.Forte, cast: Cast.Basic, type: Type.Liberation, ...blitz() }));

const Blitz2 = chisaAction("Sawring Blitz 2", { inputPriority: 1, after: [Blitz1, SerratedLoop], minForte1: 1,
  holds: CHAINSAW_MODE, chainFrames: 52, totalFrames: 89, animPriority: { 48: 2 }, castPriority: 3, node: Node.Forte,
    cast: Cast.Basic,
  type: Type.Liberation, bullets: [
    { hitFrame: 19, mv: 1064, energy: 15, concerto: 30, offtune: 476, forte1: -2 },
    { hitFrame: 21, mv: 1064, energy: 15, concerto: 30, offtune: 476, forte1: -3 },
    { hitFrame: 23, commitFrame: 21, mv: 1064, energy: 15, concerto: 30, offtune: 476, forte1: -2 },
    { hitFrame: 25, commitFrame: 21, mv: 1064, energy: 15, concerto: 30, offtune: 476, forte1: -3 },
    { hitFrame: 33, mv: 1064, energy: 15, concerto: 30, offtune: 476, forte1: -3 },
    { hitFrame: 38, commitFrame: 33, mv: 1064, energy: 15, concerto: 30, offtune: 476, forte1: -3 },
    { hitFrame: 39, mv: 1064, energy: 15, concerto: 30, offtune: 476, forte1: -3 },
    { hitFrame: 43, commitFrame: 39, mv: 1064, energy: 15, concerto: 30, offtune: 476, forte1: -3 },
  ], ...blitz() });
const Blitz2DodgeCounter = chisaAction("Sawring Blitz 2", {
  holds: CHAINSAW_MODE, chainFrames: 52, totalFrames: 89, animPriority: { 0: 3, 52: 2 }, castPriority: 8,
    node: Node.Forte,
  cast: Cast.DodgeCounter, type: Type.Liberation, bullets: [
    { hitFrame: 19, mv: 1064, energy: 15, concerto: 30, offtune: 476, forte1: -2 },
    { hitFrame: 21, mv: 1064, energy: 15, concerto: 30, offtune: 476, forte1: -3 },
    { hitFrame: 23, commitFrame: 21, mv: 1064, energy: 15, concerto: 30, offtune: 476, forte1: -2 },
    { hitFrame: 25, commitFrame: 21, mv: 1064, energy: 15, concerto: 30, offtune: 476, forte1: -3 },
    { hitFrame: 33, mv: 1064, energy: 15, concerto: 30, offtune: 476, forte1: -3 },
    { hitFrame: 38, commitFrame: 33, mv: 1064, energy: 15, concerto: 30, offtune: 476, forte1: -3 },
    { hitFrame: 39, mv: 1064, energy: 15, concerto: 30, offtune: 476, forte1: -3 },
    { hitFrame: 43, commitFrame: 39, mv: 1064, energy: 15, concerto: 30, offtune: 476, forte1: -3 },
  ], ...blitz() });
const Blitz2AfterPlunge = chisaAction("Sawring Blitz 2 (After Plunge)", { inputPriority: 1,
  after: [ReignOfSilenceMidAir, HangingFinality], holds: CHAINSAW_MODE, totalFrames: 43, animPriority: { 38: 2 },
  castPriority: 3, node: Node.Forte, cast: Cast.Basic, type: Type.Liberation, bullets: [
    { hitFrame: 11, mv: 1064, energy: 15, concerto: 30, offtune: 476, forte1: -2 },
    { hitFrame: 14, mv: 1064, energy: 15, concerto: 30, offtune: 476, forte1: -3 },
    { hitFrame: 14, mv: 1064, energy: 15, concerto: 30, offtune: 476, forte1: -2 },
    { hitFrame: 18, commitFrame: 14, mv: 1064, energy: 15, concerto: 30, offtune: 476, forte1: -3 },
    { hitFrame: 25, mv: 1064, energy: 15, concerto: 30, offtune: 476, forte1: -3 },
    { hitFrame: 29, mv: 1064, energy: 15, concerto: 30, offtune: 476, forte1: -3 },
    { hitFrame: 32, commitFrame: 25, mv: 1064, energy: 15, concerto: 30, offtune: 476, forte1: -3 },
    { hitFrame: 35, commitFrame: 29, mv: 1064, energy: 15, concerto: 30, offtune: 476, forte1: -3 },
  ], ...blitz() });
const Blitz2Discordance = chisaAction("Forte Basic - Sawring Blitz 2: Discordance", { input: Input.Auto,
  holds: CHAINSAW_MODE, totalFrames: 160, animPriority: { 0: 0 }, castPriority: 3, node: Node.Forte,
  type: Type.Liberation, bullets: [
    { hitFrame: 4, mv: 358, energy: 5, concerto: 10, offtune: 160, forte1: -1 },
    { hitFrame: 8, mv: 358, energy: 5, concerto: 10, offtune: 160, forte1: -1 },
    { hitFrame: 17, mv: 358, energy: 5, concerto: 10, offtune: 160, forte1: -1 },
  ], ...blitz() });

const Blitz2Hold = chisaAction("Sawring Blitz 2 (Hold)", timed(FRAMES["1508402 AM_Sp_Attack05"],
  { input: Input.BasicHold, inputPriority: 1, holds: CHAINSAW_MODE, node: Node.Forte, cast: Cast.Basic,
  type: Type.Liberation, ...blitz() }));
const Blitz2HoldDodgeCounter = chisaAction("Sawring Blitz 2 (Hold)", timed(FRAMES["1508402 AM_Sp_Attack05"],
  { input: Input.BasicHold, inputPriority: 12, holds: CHAINSAW_MODE, node: Node.Forte, cast: Cast.DodgeCounter,
  type: Type.Liberation, ...blitz() }));
const Blitz2HoldAfterPlunge = chisaAction("Sawring Blitz 2 (Hold After Plunge)",
  timed(FRAMES["1508432 AM_Sp_Attack05_1"], { input: Input.BasicHold, inputPriority: 2, after: [ReignOfSilenceMidAir,
  HangingFinality], holds: CHAINSAW_MODE, node: Node.Forte, cast: Cast.Basic, type: Type.Liberation, ...blitz() }));

const STAGE_2 = [Blitz2, Blitz2Hold, Blitz2AfterPlunge, Blitz2HoldAfterPlunge, Blitz2DodgeCounter,
  Blitz2HoldDodgeCounter];
const Blitz3 = chisaAction("Sawring Blitz 3", { inputPriority: 1, after: [...STAGE_2], minForte1: 1,
  holds: CHAINSAW_MODE, totalFrames: 67, castPriority: 3, node: Node.Forte, cast: Cast.Basic, type: Type.Liberation,
  bullets: [
    { hitFrame: 32, mv: 1598, energy: 23, concerto: 45, offtune: 715, forte1: -3 },
    { hitFrame: 38, mv: 1598, energy: 23, concerto: 45, offtune: 715, forte1: -3 },
    { hitFrame: 41, commitFrame: 32, mv: 1598, energy: 23, concerto: 45, offtune: 715, forte1: -3 },
    { hitFrame: 47, commitFrame: 38, mv: 1598, energy: 23, concerto: 45, offtune: 715, forte1: -3 },
    { hitFrame: 50, mv: 1598, energy: 23, concerto: 45, offtune: 715, forte1: -3 },
    { hitFrame: 56, mv: 1598, energy: 23, concerto: 45, offtune: 715, forte1: -3 },
    { hitFrame: 62, commitFrame: 50, mv: 1598, energy: 23, concerto: 45, offtune: 715, forte1: -4 },
    { hitFrame: 66, commitFrame: 56, mv: 1598, energy: 23, concerto: 45, offtune: 715, forte1: -4 },
  ], ...blitz() });
const Blitz3Falltone = chisaAction("Forte Basic - Sawring Blitz 3: Falltone", { input: Input.Auto, holds: CHAINSAW_MODE,
  totalFrames: 45, animPriority: { 0: 5, 29: 3 }, castPriority: 3, node: Node.Forte, type: Type.Liberation, bullets: [
    { hitFrame: 2, mv: 358, energy: 5, concerto: 10, offtune: 160, forte1: -1 },
    { hitFrame: 6, mv: 358, energy: 5, concerto: 10, offtune: 160, forte1: -1 },
    { hitFrame: 9, mv: 358, energy: 5, concerto: 10, offtune: 160, forte1: -1 },
  ], ...blitz() });
const Blitz3Hold = chisaAction("Sawring Blitz 3 (Hold)", timed(FRAMES["1508403 AM_Sp_Attack03"],
  { input: Input.BasicHold, inputPriority: 2, after: [...STAGE_2], holds: CHAINSAW_MODE, node: Node.Forte,
  cast: Cast.Basic, type: Type.Liberation, ...blitz() }));

const Blitz2D = new ActionGroup([Blitz2, Blitz2Discordance], "Sawring Blitz 2 (Discordance)");
const Blitz3F = new ActionGroup([Blitz3, Blitz3Falltone], "Sawring Blitz 3 (Falltone)");
const Eradication = chisaAction("Sawring Eradication", timed(FRAMES["1508404 AM_Sp_Attack03_Ex"],
  { cast: Cast.Basic, inputPriority: 1, after: [Blitz3, Blitz3Hold], holds: CHAINSAW_MODE, node: Node.Forte,
  type: Type.Liberation, updateBuffs: () => revokeCurrent(CHAINSAW_MODE),
  bullets: [{ hit: 1, updateDebuffs: () => gainShield() }] }));

const BLITZ_CHAIN = new Set<Action>([
  Blitz1,
  Blitz2, Blitz2DodgeCounter, Blitz2AfterPlunge, Blitz2Discordance,
  Blitz2Hold, Blitz2HoldDodgeCounter, Blitz2HoldAfterPlunge,
  Blitz3, Blitz3Falltone, Blitz3Hold,
  Eradication,
]);

const WOVEN_MYRIAD_CONVERGENCE = new Buff({
  name: "Chisa: Woven Myriad - Convergence",
  duration: 60 * 15,
  applyStats: () => { if (runningAnyOf(BLITZ_CHAIN)) addStat(Stat.MulMv, 120); },
  afterAction: () => { if (runningAction(Eradication)) revokeCurrent(WOVEN_MYRIAD_CONVERGENCE); },
});

const RING_CONSUMED = new Buff({
  name: "Chisa: Ring of Chainsaw Consumed", maxStacks: 100,
  applyStats: () => {
    if (runningBullet(Eradication, -1)) addStat(Stat.AddMv, 259 * frozenStacks());
  },
  afterAction: () => { if (runningAction(Eradication)) revokeCurrent(RING_CONSUMED); },
});

const ALL_ENDS_HERE = new Buff({
  name: "Inherent: All Ends Here",
  duration: 60 * 12,
  stats: [[Stat.DmgBonus, 20, Attribute.Havoc], [Stat.HealingBonus, 20]],
});

// Its stack count is the fight frame the Snare can next inflict at, so a replay restores it.
const SNARE_READY = new Debuff({ maxStacks: 1e9 });
const SNARE_HASTE = new Debuff({});

const UNSEEN_SNARE = new Debuff({
  name: "Chisa: Unseen Snare",
  duration: 60 * 30,
  display: () => `Chisa: Unseen Snare${stacksOfEnemy(SNARE_FINALITY) ? " - Finality" : ""}`,
  // The Bane counts as Chisa's, not the hitter's: `applyEnemy()` here takes this marker's source.
  // In `updateDebuffs` so that every `hitGlobal` watcher sees it.
  updateDebuffs: () => {
    if (isType(Type.Status) || !currentHit().mv) return;
    const now = currentFrame(), was = stacksOfEnemy(SNARE_READY);
    if (now < was) return;
    applyEnemy(HAVOC_BANE, 1);
    applyEnemy(SNARE_READY, now + (stacksOfEnemy(SNARE_HASTE) ? 60 : 120) - was);
  },
});

const NEGATIVE_STATUS_CAPS = [HAVOC_BANE, GLACIO_CHAFE, ELECTRO_FLARE, FUSION_BURST, AERO_EROSION, SPECTRO_FRAZZLE,
  ELECTRO_RAGE];

const RESONANT_THREAD_OF_CLOSURE = new Buff({
  name: "Chisa: Outro",
  duration: 60 * 20,
  hitGlobal: () => {
    for (const m of currentTeam().slots) if (m.resonator && inflictedNegativeStatusBy(m)) addBuff(m.resonator,
      THREAD_OF_BANE, 1);
    if (isType(Type.Status)) applyCurrent(THREAD_OF_BANE, 1);
  },
});

const CLOSURE_CAPS = new Debuff({ name: "Chisa: Outro (Negative Status caps)", duration: 60 * 15 });
function closureCaps(): void {
  if (stacksOfTeam(RESONANT_THREAD_OF_CLOSURE)) applyEnemy(CLOSURE_CAPS, 1);
  const up = stacksOfEnemy(CLOSURE_CAPS) > 0;
  for (const d of NEGATIVE_STATUS_CAPS) {
    if (up) maxStackIncrease(d, 3);
    else dropMaxStackIncrease(d);
  }
}

const THREAD_OF_BANE = new Buff({
  name: "Chisa: Thread of Bane",
  duration: 60 * 15,
  applyStats: () => {
    if (stacksOfEnemy(UNSEEN_SNARE) > 0) addStat(Stat.DefIgnore, 18);
    if (stacksOfTeam(WEB_OF_BONDS)) addStat(Stat.DmgBonus, 50);
  },
});

const DESOLATE_CORRIDORS = new Buff({
  name: "Chisa S1: Wandering Through the Desolate Corridors",
  duration: 60 * 15,
  stats: [[Stat.BonusAtk, 30]],
});
const SnareStrike = chisaAction("Basic - Unseen Snare (S1)", { type: Type.Basic, scaling: Scaling.Fixed,
  bullets: [{ hitFrame: 0, mv: 6180300 }] });
const SNARE_STRUCK = new Buff({});
const CS_S1 = new Sequence({
  name: "Chisa S1: Wandering Through the Desolate Corridors",
  updateDebuffs: () => {
    if (!appliedByMe(UNSEEN_SNARE)) return;
    applyCurrent(DESOLATE_CORRIDORS, 1);
    if (!isHeld(SNARE_STRUCK)) {
      applyCurrent(SNARE_STRUCK, 1);
      queue(SnareStrike);
    }
  },
});

const WEB_OF_BONDS = new Buff({ name: "Chisa S2: Into the Web of Endless Bonds" });
const CS_S2 = new Sequence({
  name: "Chisa S2: Into the Web of Endless Bonds",
  combatStart: () => applyTeam(WEB_OF_BONDS, 1),
  stats: [[Stat.ResIgnore, 10, Attribute.Havoc]],
});

const CS_S3 = new Sequence({
  name: "Chisa S3: Across the Confusion of the Long Night",
  applyStats: () => { if (runningAnyOf(BLITZ_CHAIN)) addStat(Stat.MulMv, 120); },
});

const CS_S4 = new Sequence({
  name: "Chisa S4: Severing the Endless Cycle of Tragic Fate",
  combatStart: () => applyEnemy(SNARE_HASTE, 1),
});

const CS_S5 = new Sequence({
  name: "Chisa S5: Thousands of Lights to Guide the Way Home",
  applyStats: () => { if (runningAction(Liberation)) addStat(Stat.DmgBonus, 100); },
});

const SNARE_FINALITY = new Debuff({
  name: "Chisa S6: Unseen Snare - Finality",
  duration: 60 * 30,
  applyStats: () => {
    for (const tag of [Subtype.SpectroFrazzle, Subtype.FusionBurst, Subtype.GlacioChafe, Subtype.AeroErosion,
      Subtype.ElectroFlare]) addStat(Stat.Amp, 30, tag);
    if (isHeld(CHISA_RESONATOR)) addStat(Stat.DamageReduce, -40);
  },
});
const CS_S6 = new Sequence({
  name: "Chisa S6: Thus, Hope is Rekindled with the Rising Dawn",
  updateDebuffs: () => {
    if (stacksOfEnemy(UNSEEN_SNARE) && !stacksOfEnemy(SNARE_FINALITY)) applyEnemy(SNARE_FINALITY, 1);
  },
});

const CS_SEQUENCES = [CS_S1, CS_S2, CS_S3, CS_S4, CS_S5, CS_S6];

const CS_INHERENT_1 = new Inherent({ name: "Inherent: Inescapable Fate" });

const CS_INHERENT_2 = new Inherent({
  name: "Inherent: All Ends Here",
  updateBuffs: () => { if (runningAction(Intro) || runningAction(Liberation)) applyCurrent(ALL_ENDS_HERE, 1); },
});

const CHISA_TALENTS = new Talent({
  name: "Chisa: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.CritRate, 8]],
});

const CHISA_RESONATOR = new Resonator({
  id: 1508,
  body: Body.FemaleM,
  release: 2.8,
  name: "Chisa",
  talent: CHISA_TALENTS,
  inherent1: CS_INHERENT_1,
  inherent2: CS_INHERENT_2,
  element: Attribute.Havoc,
  weapon: WeaponType.Broadblade,
  color: "#8a3b47",
  actions: [Intro, Outro, BA1, BA1.swapIn(), BA2, DodgeCounterBA2, RendingLunge, DeathSnip, Spread, DeathSnipEnd,
    ReignOfSilenceMidAir, ReignOfSilenceMidAir.swapIn(), HA, SeveredFacet, HangingFinality, Skill, SerratedLoop,
    SerratedLoopHold, Liberation, Blitz1, Blitz1.swapIn(), Blitz2, Blitz2DodgeCounter, Blitz2AfterPlunge, Blitz2Hold,
    Blitz2HoldDodgeCounter, Blitz2HoldAfterPlunge, Blitz3, Blitz3Hold, Eradication],
  maxEnergy: 12500,
  maxForte1: 100,

  stats: [[Stat.BaseHp, 10775], [Stat.BaseAtk, 437.5], [Stat.BaseDef, 1136.6646]],
  hitGlobal: closureCaps,
});

const CS_ROTATION = new Rotation([
  SWAPIN, BA1, BA2, Skill, RendingLunge, DeathSnip, Spread, DeathSnipEnd,
  THRENODIAN_LEVIATHAN, FALLACY, HERON.insta(DODGE), BELL_BORNE_GEOCHELONE, Liberation,
  SerratedLoop, Blitz2Hold, Blitz3Hold, Eradication.insta(),
  Outro,

  Intro, Skill, RendingLunge, DeathSnip, DeathSnipEnd,
  THRENODIAN_LEVIATHAN, FALLACY, HERON.insta(DODGE), BELL_BORNE_GEOCHELONE, Liberation,
  SerratedLoop, Blitz2Hold, Blitz3Hold, Eradication.insta(),
  Outro,
]);

const CS_ROTATION_FAST = new Rotation([
  SWAPIN, BA1, BA2, Skill, RendingLunge, DeathSnip, Spread, DeathSnipEnd,
  THRENODIAN_LEVIATHAN, FALLACY, HERON.insta(DODGE), BELL_BORNE_GEOCHELONE, Liberation,
  SerratedLoop, Blitz2Hold, Blitz3Hold, Eradication.insta(),
  Outro,

  Intro, Skill, RendingLunge, DeathSnip, Spread, DeathSnipEnd,
  THRENODIAN_LEVIATHAN, FALLACY, HERON.insta(DODGE), BELL_BORNE_GEOCHELONE, Liberation,
  SerratedLoop, Blitz2, Blitz3, Eradication.insta(),
  Outro,
]);

const CS_ECHOES = [
  new EchoLoadout(THRENODIAN_LEVIATHAN_MAINSLOT, THREAD_OF_SEVERED_FATE_3PC, HAVOC_ECLIPSE_2PC),
  new EchoLoadout(FALLACY_MAINSLOT, THREAD_OF_SEVERED_FATE_3PC, REJUV_2PC),
  new EchoLoadout(HERON_MAINSLOT, THREAD_OF_SEVERED_FATE_3PC, MOONLIT_CLOUDS_2PC),
  new EchoLoadout(BELL_BORNE_GEOCHELONE_MAINSLOT, THREAD_OF_SEVERED_FATE_3PC, MOONLIT_CLOUDS_2PC),
  new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC),
  new EchoLoadout(BELL_BORNE_GEOCHELONE_MAINSLOT, REJUV_5PC),
  new EchoLoadout(FALLACY_MAINSLOT, REJUV_5PC),
];

export const CHISA = new Loadout({
  id: 15081,
  retired: [15082],
  resonator: CHISA_RESONATOR,
  weapons: [KUMOKIRI, LUSTROUS_RAZOR, NEW_STD_BRAUDBLADE, DISCORD, WILDFIRE_MARK, AUTUMNTRACE, STARFIELD_CALIBRATOR],
  echoes: new Echoes({
    sets: CS_ECHOES,
    mainstats: mainstatOptions(Mainstat.CD4, Mainstat.CR4, Mainstat.ATK3, Mainstat.Havoc3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Liberation, Substat.FlatAtk,
      Substat.Basic),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Liberation, Substat.FlatAtk,
      Substat.Skill, Substat.Basic),
  }),
  rotation: [CS_ROTATION, CS_ROTATION_FAST],
  sequences: CS_SEQUENCES,
});
