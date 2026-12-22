import { Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Debuff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { appliedByMember, currentHit, currentMember, currentTeam, isActive, currentCast, runningAction, runningAnyOf, queue, addBuff, applyCurrent, applyTeam, isHeld, removeStack, revokeCurrent, stacksOf, stacksOfTeam, addGain, forte1, forte2, addStatAs, addStat, getStat, maxStackIncrease, dropMaxStackIncrease, applied, applyEnemy, stacksOfEnemy } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { Action, ActionGroup, DASH, SUCCESSFUL_DODGE } from "../../engine/def/action.js";
import { SWAPIN } from "../../engine/def/markers.js";
import { ActionField } from "../../engine/def/field.js";
import { HEALS, HP_LOSS, heal, loseHp } from "../../engine/def/status.js";
import { tuneBreak, tuneConcordResponse, tuneRuptureResponse, concordResponseField, TUNE_CONCORD_RESPONDER, TUNE_CONCORD_SHIFTING, TUNE_RUPTURE_SHIFTING, TUNE_CONCORD_INTERFERED } from "../../engine/def/tunebreak.js";
import { MEOW } from "../../weapons/pistol.js";
import { NEW_STD_PISTOL, STATIC_MIST, CADENZA } from "../../weapons/standard.js";
import { VOW_FOR_TOMORROW_ECHO, VOW_FOR_TOMORROW_ECHO_MAINSLOT, VOW_FOR_TOMORROW_5PC, STARRY_RADIANCE_5PC, SPACETREK_EXPLORER_MAINSLOT, SPACETREK_EXPLORER } from "../../echoes/lahairoi.js";
import { mainstats, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { FALLACY, FALLACY_MAINSLOT, REJUV_5PC } from "../../echoes/jinzhou.js";
import { HSIN_RESONATOR } from "../electro/hsin.js";
import { SUOMING_RESONATOR } from "../electro/suoming.js";
import { JINHSI_RESONATOR } from "./jinhsi.js";
import { FORMRENDER, FORMRENDER_MAINSLOT, TINGED_YEARNING_5PC } from "../../echoes/mengzhou.js";
import { JINGRAN_RESONATOR } from "../fusion/jingran.js";

const STORM = new Buff({ name: "Lucielle: Simulated Storm Season" });
const WAVE_FORM = new Buff({ name: "Lucielle: Wave Chaser", lostWith: STORM });
const EVERBRIGHT = new Buff({ name: "Lucielle: Everbright Heart", duration: 60 * 3 });
const FORGE_HOLD = new Buff({ duration: 60 * 4 });
// A stack is 0.001% of her Max HP.
const WATCH = new Buff({ name: "Lucielle: Moby Jr.'s Watch", maxStacks: 31500 });

function lucielleAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Spectro, scaling: Scaling.Atk, ...def });
}

const atEnd = (...rows: [number, number, number, number, number?][]): object[] =>
  rows.flatMap(([mv, energy, concerto, offtune, n = 1]) => Array.from({ length: n },
    () => ({ hitFrame: 60, mv, energy, concerto, offtune })));

function forge(n: number): void {
  if (!isHeld(STORM)) addGain({ forte1: n });
}

function restoreHeartforge(costsHp: boolean): void {
  if (forte2() >= 4) return;
  addGain({ forte2: 1 });
  applyCurrent(EVERBRIGHT, 1);
  if (!costsHp) return;
  applyCurrent(HP_LOSS, 1);
  applyCurrent(WATCH, 10500);
}
const heartforgeHit = (costsHp: boolean, at: number): object => ({ hitFrame: at, element: null, type: null,
  subtype: null, updateDebuffs: () => restoreHeartforge(costsHp) });

const DC = lucielleAction("Dodge Counter - Rod Technique", { inputPriority: 10, input: Input.Basic,
  after: [SUCCESSFUL_DODGE],
  animFrames: 44, animPriority: { 0: 2 }, castPriority: 2, node: Node.Normal, cast: Cast.DodgeCounter,
    type: Type.Basic,
  bullets: [
    { hitFrame: 15, mv: 4851, energy: 88, concerto: 279, offtune: 2789 },
    { hitFrame: 22, mv: 4851, energy: 88, concerto: 279, offtune: 2789 },
    { hitFrame: 30, mv: 4851, energy: 88, concerto: 279, offtune: 2789 },
    { hitFrame: 35, mv: 4851, energy: 88, concerto: 279, offtune: 2789 },
  ], updateBuffs: () => forge(32) });
const BA1 = lucielleAction("Basic - Rod Technique 1", { input: Input.Basic, castPosition: Position.Grounded,
  animFrames: 28, animPriority: { 0: 2 }, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [
    { hitFrame: 15, mv: 3911, energy: 71, concerto: 225, offtune: 2248 },
    { hitFrame: 22, mv: 1956, energy: 36, concerto: 113, offtune: 1124 },
    { hitFrame: 27, mv: 1956, energy: 36, concerto: 113, offtune: 1124 },
  ],
  updateBuffs: () => forge(12) });
const BA2 = lucielleAction("Basic - Rod Technique 2", { input: Input.Basic, inputPriority: 1, after: [BA1],
  animFrames: 44, animPriority: { 0: 2 }, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [
    { hitFrame: 15, mv: 2763, energy: 50, concerto: 159, offtune: 1589 },
    { hitFrame: 22, mv: 2763, energy: 50, concerto: 159, offtune: 1589 },
    { hitFrame: 30, mv: 2763, energy: 50, concerto: 159, offtune: 1589 },
    { hitFrame: 35, mv: 2763, energy: 50, concerto: 159, offtune: 1589 },
  ],
  updateBuffs: () => forge(16) });
const BA3 = lucielleAction("Basic - Rod Technique 3", { input: Input.Basic, inputPriority: 1, after: [BA2, DC],
  animFrames: 100, animPriority: { 0: 2 }, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [
    { hitFrame: 9, mv: 1698, energy: 31, concerto: 98, offtune: 976 },
    { hitFrame: 17, mv: 1698, energy: 31, concerto: 98, offtune: 976 },
    { hitFrame: 25, mv: 1698, energy: 31, concerto: 98, offtune: 976 },
    { hitFrame: 33, mv: 1698, energy: 31, concerto: 98, offtune: 976 },
    { hitFrame: 54, mv: 6792, energy: 122, concerto: 391, offtune: 3904 },
  ],
  updateBuffs: () => {
    forge(22);
    applyCurrent(HEALS, 1);
  },
});
const MA = lucielleAction("Mid-air - Rod Technique Plunge", { castStamina: -3000, input: Input.Basic,
  castPosition: Position.Midair,
  endPosition: Position.Grounded, animFrames: 60, animPriority: { 0: 6 }, castPriority: 6, node: Node.Normal,
  cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 35, mv: 8888, energy: 160, concerto: 511, offtune: 5109 }] });

// PLACEHOLDER FRAMES (Flash and Perfect)
const QuickDrawFlash = lucielleAction("Heavy - Quick Draw: Flash", { animFrames: 60, castPriority: 2, node: Node.Normal,
  cast: Cast.Heavy, type: Type.Heavy,
  bullets: atEnd([12247, 220, 704, 7040]) });
const QuickDrawPerfect = lucielleAction("Heavy - Quick Draw: Perfect", { animFrames: 60, castPriority: 2,
  node: Node.Normal, cast: Cast.Heavy, type: Type.Heavy,
  bullets: atEnd([24494, 220, 704, 7040], [7349, 66, 212, 2112, 5]),
  updateBuffs: () => {
    if (!isHeld(QUICK_DRAW_DUEL)) return;
    revokeCurrent(QUICK_DRAW_DUEL);
    queue(QuickDrawDuel);
  },
});
const QuickDrawOvercharge = lucielleAction("Heavy - Quick Draw: Overcharge", { castStamina: -2000,
  input: Input.BasicHold,
  castPosition: Position.Grounded, animFrames: 187, animPriority: { 0: 4 }, castPriority: 4, node: Node.Normal,
  cast: Cast.Heavy, type: Type.Heavy,
  bullets: [
    { hitFrame: 152, commitFrame: 151, mv: 3675, energy: 66, concerto: 212, offtune: 2112 },
    { hitFrame: 159, commitFrame: 158, mv: 3675, energy: 66, concerto: 212, offtune: 2112 },
    { hitFrame: 166, commitFrame: 165, mv: 3675, energy: 66, concerto: 212, offtune: 2112 },
    { hitFrame: 173, commitFrame: 172, mv: 3675, energy: 66, concerto: 212, offtune: 2112 },
    { hitFrame: 180, commitFrame: 179, mv: 3675, energy: 66, concerto: 212, offtune: 2112 },
    { hitFrame: 187, commitFrame: 186, mv: 12247, energy: 220, concerto: 704, offtune: 7040 },
  ] });

const Skill = lucielleAction("Skill - Rod Technique", { input: Input.Skill, lacks: STORM, cooldown: 60 * 16,
  animFrames: 94, animPriority: { 0: 4 }, castPriority: 4, node: Node.Skill, cast: Cast.Skill, type: Type.Skill,
  bullets: [
    { hitFrame: 9, mv: 1248, energy: 103, concerto: 95, offtune: 717 },
    { hitFrame: 16, commitFrame: 9, mv: 1248, energy: 103, concerto: 95, offtune: 717 },
    { hitFrame: 25, mv: 1248, energy: 103, concerto: 95, offtune: 717 },
    { hitFrame: 32, commitFrame: 25, mv: 1248, energy: 103, concerto: 95, offtune: 717 },
    { hitFrame: 37, commitFrame: 25, mv: 1248, energy: 103, concerto: 95, offtune: 717 },
    { hitFrame: 45, mv: 1248, energy: 103, concerto: 95, offtune: 717 },
    { hitFrame: 71, mv: 17461, energy: 1434, concerto: 1319, offtune: 10038 },
  ], castConcerto: 1000,
  updateBuffs: () => {
    forge(50);
    applyCurrent(HEALS, 1);
  },
});

const WC1 = lucielleAction("Basic - Wave Chaser 1", { input: Input.Skill, inputPriority: 1, holds: STORM,
  scaling: Scaling.Hp, animFrames: 42, animPriority: { 0: 4 }, castPriority: 4, node: Node.Forte, cast: Cast.Basic,
  type: Type.Basic,
  bullets: [
    { hitFrame: 12, mv: 81, energy: 24, concerto: 75, offtune: 743 },
    { hitFrame: 21, commitFrame: 12, mv: 81, energy: 24, concerto: 75, offtune: 743 },
    { hitFrame: 29, commitFrame: 12, mv: 81, energy: 24, concerto: 75, offtune: 743 },
    { hitFrame: 38, commitFrame: 12, mv: 81, energy: 24, concerto: 75, offtune: 743 },
    { hitFrame: 53, commitFrame: 12, mv: 324, energy: 93, concerto: 298, offtune: 2972 },
    heartforgeHit(true, 13),
  ],
  updateBuffs: () => applyCurrent(WAVE_FORM, 1) });
const WC2 = lucielleAction("Basic - Wave Chaser 2", { input: Input.Skill, inputPriority: 2, after: [WC1, DASH],
  holds: WAVE_FORM,
  scaling: Scaling.Hp, animFrames: 56, animPriority: { 0: 4 }, castPriority: 4, node: Node.Forte, cast: Cast.Basic,
  type: Type.Basic,
  bullets: [
    { hitFrame: 19, mv: 170, energy: 49, concerto: 156, offtune: 1557 },
    { hitFrame: 28, commitFrame: 19, mv: 170, energy: 49, concerto: 156, offtune: 1557 },
    { hitFrame: 37, commitFrame: 19, mv: 170, energy: 49, concerto: 156, offtune: 1557 },
    { hitFrame: 47, commitFrame: 19, mv: 170, energy: 49, concerto: 156, offtune: 1557 },
    { hitFrame: 55, commitFrame: 19, mv: 170, energy: 49, concerto: 156, offtune: 1557 },
    heartforgeHit(true, 20),
  ],
  updateBuffs: () => applyCurrent(WAVE_FORM, 1) });
const WC3 = lucielleAction("Basic - Wave Chaser 3", { input: Input.Skill, inputPriority: 2, after: [WC2], holds: STORM,
  scaling: Scaling.Hp, animFrames: 110, animPriority: { 0: 4 }, castPriority: 4, node: Node.Forte, cast: Cast.Basic,
  type: Type.Basic,
  bullets: [
    { hitFrame: 20, mv: 153, energy: 44, concerto: 141, offtune: 1402 },
    { hitFrame: 29, mv: 153, energy: 44, concerto: 141, offtune: 1402 },
    { hitFrame: 38, mv: 153, energy: 44, concerto: 141, offtune: 1402 },
    { hitFrame: 48, mv: 153, energy: 44, concerto: 141, offtune: 1402 },
    { hitFrame: 56, mv: 153, energy: 44, concerto: 141, offtune: 1402 },
    { hitFrame: 98, commitFrame: 66, mv: 762, energy: 219, concerto: 701, offtune: 7008 },
    heartforgeHit(false, 20),
    { ...heartforgeHit(true, 98), commitFrame: 66 },
  ],
  updateBuffs: () => revokeCurrent(WAVE_FORM) });
const WAVE_CHASER = new Set<Action>([WC1, WC2, WC3]);
// PLACEHOLDER FRAMES
const Shock = lucielleAction("Basic - Moby Jr.'s Shock", { input: Input.Jump, holds: WAVE_FORM, animFrames: 60,
  castPriority: 2, node: Node.Forte, cast: Cast.Basic, type: Type.Basic,
  bullets: atEnd([1392, 25, 80, 800, 5]),
  updateBuffs: () => revokeCurrent(WAVE_FORM) });

const Liberation = lucielleAction("Liberation - Reel in the Big One", {
  // minForte2 isn't in the kit text: at 3, the 4th Heartforge can still land before frame 100's check
  input: Input.Liberation, minForte2: 3, animFrames: 276, blocks: { swap: 276 }, animPriority: { 0: 10 },
    castPriority: 10,
    timestop: [0, 276], motionStop: [0, 276], cooldown: 60 * 25,
  node: Node.Liberation, cast: Cast.Liberation, type: Type.Liberation, scaling: Scaling.Hp,
  bullets: [
    { hitFrame: 140, mv: 544, offtune: 9000 },
    { hitFrame: 149, mv: 544, offtune: 9000 },
    { hitFrame: 158, mv: 544, offtune: 9000 },
    { hitFrame: 168, mv: 544, offtune: 9000 },
    { hitFrame: 196, mv: 2175, offtune: 36000 },
    { hitFrame: 100, element: null, type: null, subtype: null, updateDebuffs: () => {
      if (forte2() < 4) return;
      addGain({ forte2: -forte2() });
      applyTeam(REEL_IN_READY, 1);
    } },
  ], castEnergy: -17500,
  resetForte1: true,
  updateBuffs: () => {
    revokeCurrent(STORM);
    if (!isHeld(WATCH_AT_STORMS_END)) return;
    revokeCurrent(WATCH_AT_STORMS_END);
    addGain({ concerto: 5500 });
    applyCurrent(WATCH, 31500);
    const restored = Math.max(0, 4 - forte2());
    if (!restored) return;
    addGain({ forte2: restored });
    applyCurrent(HP_LOSS, 1);
    if (restored > 1) applyCurrent(WATCH_DRAIN, restored - 1);
  },
  convertStats: () => {
    const over = Math.max(0, getStat(Stat.ER) - 100);
    addStat(Stat.CritRate, Math.min(80, 0.5 * over));
    addStat(Stat.DmgBonus, Math.min(120, 0.75 * over), Attribute.Spectro);
    if (isHeld(LU_S6)) addStatAs(LU_S6, Stat.CritDmg, Math.min(500, 3.125 * over));
  },
});

const Intro = lucielleAction("Intro - High Noon", { input: Input.Intro, endPosition: Position.Grounded, animFrames: 80,
  blocks: { swap: 80 }, animPriority: { 0: 11 }, castPriority: 11, timestop: [0, 48], motionStop: [0, 80],
    node: Node.Intro,
  cast: Cast.Intro, type: Type.Intro,
  bullets: [
    { hitFrame: 60, mv: 5184, energy: 500, concerto: 298, offtune: 2980 },
    { hitFrame: 66, mv: 2592, energy: 250, concerto: 149, offtune: 1490 },
    { hitFrame: 73, mv: 2592, energy: 250, concerto: 149, offtune: 1490 },
  ], castConcerto: 200,
  updateBuffs: () => {
    forge(50);
    revokeCurrent(WAVE_FORM);
    applyCurrent(HEALS, 1);
  },
});

const Outro = lucielleAction("Outro - Justice Calls", {
  animFrames: 0,
  cast: Cast.Outro, input: Input.SwapOut, minConcerto: 10000, castConcerto: -10000,
  updateBuffs: () => {
    applyTeam(JUSTICE_CALLS, 1);
    revokeCurrent(MOBY_AID);
    applyCurrent(MOBY_AID, MOBY_AID.maxStacks);
  },
});
const MOBY_AID_FIELD = new ActionField("Lucielle: Moby Jr.'s Aid");
const MobyAid = lucielleAction("Outro - Moby Jr.'s Aid", {
  animFrames: 0, field: MOBY_AID_FIELD,
  type: Type.Outro, bullets: [{ hitFrame: 0, mv: 1989, updateDebuffs: () => {
    if (!stacksOf(WATCH)) return;
    removeStack(WATCH, 5355);
    applyCurrent(HEALS, 1);
  } }],
});

const ChamberedConcord = lucielleAction("Tune Concord Response - Chambered Round", {
  animFrames: 0, field: concordResponseField("Lucielle: Chambered Round"),
  node: Node.Forte, cast: Cast.ConcordResponse, type: Type.Concord, scaling: Scaling.Concord,
    bullets: [{ hitFrame: 0, mv: 2983 }],
});
const ChamberedRupture = lucielleAction("Tune Rupture Response - Chambered Round", {
  animFrames: 0,
  node: Node.Forte, cast: Cast.RuptureResponse, type: Type.Rupture, scaling: Scaling.Tune,
    bullets: [{ hitFrame: 0, mv: 29822 }],
});

const TuneBreak = tuneBreak(97, 96, [0, 96], [0, 70], [[72, 160000]]);

const FORGE_HOLDERS = new Set<Action>([BA1, BA2, BA3, DC, Skill, Intro]);
const FORGE_CLOCK = new Buff({
  tick: {
    every: 60,
    fire: () => {
      const left = forte1();
      if (left <= 0) return;
      const team = currentTeam(), onField = team.slots[team.onField] === currentMember();
      const storm = isHeld(STORM);
      const loss = storm ? (isHeld(EVERBRIGHT) ? 0 : 10) : (onField && isHeld(FORGE_HOLD) ? 0 : 5);
      if (!loss) return;
      addGain({ forte1: -Math.min(left, loss) });
      if (storm && left <= loss) revokeCurrent(STORM);
    },
  },
  updateBuffs: () => {
    if (runningAnyOf(FORGE_HOLDERS)) applyCurrent(FORGE_HOLD, 1);
    if (currentCast().swapOut) {
      revokeCurrent(HEARTFORGE_CLOCK);
      applyCurrent(HEARTFORGE_CLOCK, 1);
    } else if (isActive()) revokeCurrent(HEARTFORGE_CLOCK);
  },
  afterAction: () => {
    if (isHeld(STORM) || forte1() < 100) return;
    applyCurrent(STORM, 1);
    if (!stacksOf(WATCH)) return;
    revokeCurrent(WATCH);
    heal();
  },
});
const HEARTFORGE_CLOCK = new Buff({
  tick: {
    every: 60 * 3,
    fire: () => { if (forte2() > 0) addGain({ forte2: -1 }); },
  },
});

const REEL_IN_READY = new Buff({ name: "Lucielle: Reel-In Ready", duration: 60 * 30,
  stats: [[Stat.OfftuneBuildup, 50]] });
const heartforge = (name: string): Buff => new Buff({
  name, duration: 60 * 30,
  applyStats: () => { if (stacksOfTeam(REEL_IN_READY)) addStat(Stat.BonusAtk, 20); },
});
const SYNCHRONY = heartforge("Lucielle: Heartforge - Synchrony");
const PURSUIT = heartforge("Lucielle: Heartforge - Pursuit");
const AMBUSH = new Buff({
  name: "Lucielle S2: Heartforge - Ambush", duration: 60 * 30,
  applyStats: () => {
    if (!stacksOfTeam(REEL_IN_READY)) return;
    addStat(Stat.CritDmg, 40);
    addStat(Stat.OfftuneBuildup, 20);
  },
});

function heartforgeGrants(): void {
  const team = currentTeam(), actor = team.slot;
  const concord = appliedByMember(TUNE_CONCORD_SHIFTING, actor) > 0;
  if (!concord && !appliedByMember(TUNE_RUPTURE_SHIFTING, actor)) return;
  const resonator = actor.resonator!;
  addBuff(resonator, SYNCHRONY);
  addBuff(resonator, PURSUIT);
  if (isHeld(LU_S2)) addBuff(resonator, AMBUSH);
  if (!concord) return;
  for (const m of team.slots) if (m.resonator) addBuff(m.resonator, SYNCHRONY);
}

const JUSTICE_CALLS = new Buff({ name: "Lucielle: Outro", duration: 60 * 30, stats: [[Stat.Amp, 25]] });

const MOBY_COOLDOWN = new Buff({ duration: 60 * 4 });
const MOBY_AID = new Buff({
  name: "Lucielle: Moby Jr.'s Aid", maxStacks: 8, duration: 60 * 30, field: MOBY_AID_FIELD,
  hitGlobal: () => {
    const team = currentTeam();
    if (team.slot === currentMember() || team.slot !== team.slots[team.onField]) return;
    if (currentHit().mv <= 0 || isHeld(MOBY_COOLDOWN)) return;
    applyCurrent(MOBY_COOLDOWN, 1);
    removeStack(MOBY_AID, 1);
    queue(MobyAid);
  },
});

const QUICK_DRAW_DUEL = new Buff({ name: "Lucielle S1: Quick-Draw Duel" });
const QuickDrawDuel = lucielleAction("Heavy - Quick Draw: Perfect (S1)", {
  animFrames: 0,
  type: Type.Rupture, scaling: Scaling.Tune, bullets: [{ hitFrame: 0, mv: 145000 }],
});
const LU_S1 = new Sequence({
  name: "Lucielle S1: Quick-Draw Duel",
  combatStart: () => applyCurrent(QUICK_DRAW_DUEL, 1),
  updateBuffs: () => {
    if (!runningAction(Liberation)) return;
    for (const m of currentTeam().slots) {
      if (!m.resonator) continue;
      addBuff(m.resonator, SYNCHRONY);
      addBuff(m.resonator, PURSUIT);
    }
  },
});
const MIND_AND_HEART = new Debuff({ name: "Lucielle S2: Concord - Interfered Cap", duration: 60 * 15 });
const MIND_AND_HEART_CAP = new Buff({
  updateDebuffs: () => { if (!stacksOfEnemy(MIND_AND_HEART)) dropMaxStackIncrease(TUNE_CONCORD_INTERFERED); },
  hitGlobal: () => {
    if (!applied(TUNE_CONCORD_SHIFTING)) return;
    applyEnemy(MIND_AND_HEART, 1);
    maxStackIncrease(TUNE_CONCORD_INTERFERED, 2);
  },
});
const LU_S2 = new Sequence({
  name: "Lucielle S2: Mind and Heart",
  combatStart: () => applyTeam(MIND_AND_HEART_CAP, 1),
  updateBuffs: () => { if (runningAction(Intro) || runningAction(Liberation)) applyCurrent(AMBUSH, 1); },
});
const WATCH_AT_STORMS_END = new Buff({ name: "Lucielle S3: A Watch at Storm's End" });
const WATCH_DRAIN: Buff = new Buff({
  maxStacks: 3,
  tick: {
    every: 30,
    fire: () => {
      loseHp();
      removeStack(WATCH_DRAIN, 1);
    },
  },
});
const LU_S3 = new Sequence({
  name: "Lucielle S3: A Watch at Storm's End",
  combatStart: () => applyCurrent(WATCH_AT_STORMS_END, 1),
});
const LU_S4 = new Sequence({
  name: "Lucielle S4: Beyond the Sunset",
  applyStats: () => { if (runningAction(QuickDrawDuel)) addStat(Stat.MulMv, 30); },
});
const LU_S5 = new Sequence({
  name: "Lucielle S5: Unspoken Understanding",
  convertStats: () => {
    if (!runningAnyOf(WAVE_CHASER)) return;
    const over = Math.max(0, getStat(Stat.ER) - 100);
    addStat(Stat.CritRate, Math.min(80, 0.5 * over));
    addStat(Stat.DmgBonus, Math.min(40, 0.25 * over), Attribute.Spectro);
  },
});
const LU_S6 = new Sequence({
  name: "Lucielle S6: What I Believe In",
  applyStats: () => { if (runningAction(Liberation)) addStat(Stat.MulMv, 40); },
});

const LU_SEQUENCES = [LU_S1, LU_S2, LU_S3, LU_S4, LU_S5, LU_S6];

const LU_INHERENT_1 = new Inherent({ name: "Inherent: Second Heartbeat" });
const LU_INHERENT_2 = new Inherent({ name: "Inherent: Moby Jr.'s Blessing" });

const LUCIELLE_TALENTS = new Talent({
  name: "Lucielle: Talents",
  stats: [[Stat.BonusHp, 12], [Stat.HealingBonus, 12]],
});

export const LUCIELLE_RESONATOR = new Resonator({
  id: 1513,
  body: Body.FemaleMS,
  release: 4.05,
  name: "Lucielle",
  talent: LUCIELLE_TALENTS,
  inherent1: LU_INHERENT_1,
  inherent2: LU_INHERENT_2,
  element: Attribute.Spectro,
  weapon: WeaponType.Pistols,
  color: "#e8b66a",
  actions: [BA1, BA1.swapIn(), BA2, BA3, MA, MA.swapIn(), DC, QuickDrawOvercharge, Skill, WC1, WC1.swapIn(), WC2, WC3,
    Shock, Liberation, Intro, Outro, TuneBreak],
  maxEnergy: 17500,
  maxForte1: 100,
  maxForte2: 4,
  combatStart: () => {
    applyCurrent(TUNE_CONCORD_RESPONDER, 1);
    applyCurrent(FORGE_CLOCK, 1);
  },
  hitGlobal: () => {
    tuneRuptureResponse(ChamberedRupture);
    tuneConcordResponse(ChamberedConcord);
    heartforgeGrants();
  },
  stats: [
    [Stat.BaseHp, 16712.5], [Stat.BaseAtk, 287.5], [Stat.BaseDef, 1099.998],
    [Stat.TBB, 10],
  ],
});

const BA123 = new ActionGroup("Basic - Rod Technique 123", [BA1, BA2, BA3]);
const WC123 = new ActionGroup("Basic - Wave Chaser 123", [WC1, WC2, WC3]);
const LU_ROTATION = new Rotation([
  SWAPIN, BA123, Skill, WC123, Liberation, BA1.instaSwap(),
  VOW_FOR_TOMORROW_ECHO, FALLACY, FORMRENDER, SPACETREK_EXPLORER, Outro,

  Intro, Skill, WC123, Liberation,  BA1.instaSwap(),
  VOW_FOR_TOMORROW_ECHO, FALLACY, FORMRENDER, SPACETREK_EXPLORER, Outro,
]);

const LU_ECHOES = [
  new EchoLoadout(VOW_FOR_TOMORROW_ECHO_MAINSLOT, VOW_FOR_TOMORROW_5PC),    
  new EchoLoadout(FALLACY_MAINSLOT, REJUV_5PC),
  new EchoLoadout(SPACETREK_EXPLORER_MAINSLOT, STARRY_RADIANCE_5PC).requires(JINGRAN_RESONATOR),
  new EchoLoadout(FORMRENDER_MAINSLOT, TINGED_YEARNING_5PC).requires(JINHSI_RESONATOR, SUOMING_RESONATOR,
    HSIN_RESONATOR),
];

export const LUCIELLE = new Loadout({
  id: 15131,
  minEr: 260,
  resonator: LUCIELLE_RESONATOR,
  weapons: [MEOW, CADENZA],
  echoes: new Echoes({
    sets: LU_ECHOES,
    mainstats: [mainstats(Mainstat.HP4, Mainstat.ER3, Mainstat.ER3, Mainstat.HP1, Mainstat.HP1)],
    substats: substats(Substat.Er, Substat.HpPct, Substat.CritRate, Substat.CritDmg, Substat.Liberation,
      Substat.FlatHp),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.Er, Substat.HpPct, Substat.Liberation,
      Substat.FlatHp, Substat.Basic),
  }),
  rotation: LU_ROTATION,
  sequences: LU_SEQUENCES,
});
