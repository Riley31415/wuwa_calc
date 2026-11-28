/**
 * Lucielle — a Spectro Pistols support who answers both Tune Rupture and Tune Concord (see
 * tunebreak.ts) and shifts nothing herself. Text only: no frames, so every press is 60f with its hits
 * on its last frame (docs/betakit.md).
 *
 * - **Tacetite Forge Energy** (100): her Intro and Resonance Skill give 50 each, so the pair deploys
 *   Simulated Storm Season. In it the Skill button is Wave Chaser, which builds Heartforge (4).
 *   Out of it she drains 5 a second (paused 4s after a Rod Technique press, Skill or Intro on
 *   field), in it 10 (paused by Everbright Heart, 3s off every Heartforge restored).
 * - **Liberation**: spends all Tacetite Forge Energy, ending Storm Season, and at 4 Heartforge spends
 *   them for Reel-In Ready: +50% Off-Tune Buildup Rate to the team for 30s.
 * - **Heartforge - Synchrony / Pursuit**: whoever lays a Rupture or Concord Shifting gets both (a
 *   Concord one gives everyone Synchrony); each is +20% ATK beside Reel-In Ready.
 * - **Outro**: +25% All DMG Amplification to the team, and Moby Jr.'s Aid off teammates' hits.
 * - **Moby Jr.'s Watch** (36% of Max HP, held in hundredths of a percent): 80% of every Wave Chaser HP
 *   cost; Moby Jr.'s Aid spends 17% of its cap healing the on-field teammate, and deploying Storm
 *   Season spends the rest healing her. Every heal and HP loss is marked (status.ts) for the gear
 *   that answers one; Second Heartbeat's needs a fatal blow and never happens here.
 *
 * Every buff scaled by her Energy Regen is read at its cap for the team (260% ER, the loadout's
 * floor) and off her real ER for her own Liberation and Wave Chaser.
 *
 * PREDICTED, no source gives them: Tacetite Forge Energy off Rod Technique Stages 1/2/3 and its
 * Dodge Counter (10/15/25/15, on the press's last frame) — the string's 50 and her Skill's fill the
 * bar on a swap-in, as her Intro's and Skill's do on an Intro.
 *
 * MVs, energy, concerto and off-tune off nanoka.cc (character 1513, 4.0.0 data). Wave Chaser and
 * the Liberation scale off HP, everything else off ATK.
 */
import { Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, Position } from "../../engine/stats.js";
import { Buff, Talent, Inherent, Sequence, Resonator, Loadout, EchoLoadout } from "../../engine/gear.js";
import {
  addBuff,
  addGain,
  addStat,
  addStatAs,
  appliedByMember,
  applyCurrent,
  applyTeam,
  currentHit,
  currentMember,
  currentTeam,
  forte1,
  forte2,
  forte3,
  isActive,
  currentCast,
  getStat,
  isHeld,
  queue,
  removeStack,
  revokeCurrent,
  runningAction,
  runningAnyOf,
  stacksOfTeam,
} from "../../engine/context.js";
import { Action, ActionGroup, ActionField, Rotation, SUCCESSFUL_DODGE, SWAPIN } from "../../engine/rotation.js";
import { HEALS, HP_LOSS, heal, loseHp } from "../status.js";
import {
  concordLockout, tuneConcordResponse, tuneRuptureResponse,
  concordResponseField, TUNE_CONCORD_RESPONDER, TUNE_CONCORD_SHIFTING, TUNE_RUPTURE_SHIFTING,
} from "../tunebreak.js";
import { MEOW } from "../../weapons/pistol.js";
import { NEW_STD_PISTOL, STATIC_MIST, CADENZA } from "../../weapons/standard.js";
import {
  VOW_FOR_TOMORROW_ECHO, VOW_FOR_TOMORROW_ECHO_MAINSLOT, VOW_FOR_TOMORROW_5PC,
  REACTOR_HUSK, REACTOR_HUSK_MAINSLOT, STARRY_RADIANCE_5PC,
  SPACETREK_EXPLORER_MAINSLOT,
  SPACETREK_EXPLORER,
} from "../../echoes/lahairoi.js";
import { mainstats, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { FALLACY, FALLACY_MAINSLOT, REJUV_5PC } from "../../echoes/jinzhou.js";
import { HSIN_RESONATOR } from "../electro/hsin.js";
import { SUOMING_RESONATOR } from "../electro/suoming.js";
import { JINHSI_RESONATOR } from "./jinhsi.js";
import { FORMRENDER, FORMRENDER_MAINSLOT, TINGED_YEARNING_5PC } from "../../echoes/mengzhou.js";
import { JINGRAN_RESONATOR } from "../fusion/jingran.js";

/* ----------------------------------------------------------------------------------- states */

/** Simulated Storm Season: deployed at full Tacetite Forge Energy, over once the bar empties. */
const STORM = new Buff({ name: "Lucielle: Simulated Storm Season" });
/** Everbright Heart: 3s off a Heartforge restored, holding Storm Season's drain. */
const EVERBRIGHT = new Buff({ name: "Lucielle: Everbright Heart", duration: 60 * 3 });
/** The 4s after a Rod Technique press, her Skill or her Intro that hold the on-field drain. */
const FORGE_HOLD = new Buff({ duration: 60 * 4 });

/* ----------------------------------------------------------------------------------- actions */

function lucielleAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Spectro, scaling: Scaling.Atk, ...def });
}

/** Rows of `[mv, energy, concerto, offtune, count?]`, every hit on frame 60 (docs/betakit.md). */
const atEnd = (...rows: [number, number, number, number, number?][]): object[] =>
  rows.flatMap(([mv, energy, concerto, offtune, n = 1]) => Array.from({ length: n }, () => ({ hitFrame: 60, mv, energy, concerto, offtune })));

/** Tacetite Forge Energy outside Storm Season, from a hit or a cast. */
function forge(n: number): void {
  if (!isHeld(STORM)) addGain({ forte1: n });
}
/** A Rod Technique press's own Forge Energy, PREDICTED, as a marker bullet on its last frame. */
const forgeHit = (n: number): object => ({ hitFrame: 60, element: null, type: null, subtype: null, updateDebuffs: () => forge(n) });

/** Moby Jr.'s Watch up to its 36% cap — a gain the cap stops rather than one banked past it. */
function fillWatch(n: number): void {
  const room = 3600 - Math.max(0, forte3());
  if (room > 0) addGain({ forte3: Math.min(n, room) });
}

/** One Heartforge below 4: Everbright Heart, and where the hit costs one, 15% of Max HP, 80% of it
 *  into Moby Jr.'s Watch. */
function restoreHeartforge(costsHp: boolean): void {
  if (forte2() >= 4) return;
  addGain({ forte2: 1 });
  applyCurrent(EVERBRIGHT, 1);
  if (!costsHp) return;
  applyCurrent(HP_LOSS, 1);
  fillWatch(1200);
}
const heartforgeHit = (costsHp: boolean): object => ({ hitFrame: 60, element: null, type: null, subtype: null, updateDebuffs: () => restoreHeartforge(costsHp) });

// --- Rod Technique; Stage 3 heals the team
const BA1 = lucielleAction("Basic - Rod Technique 1", { notAfter: () => [BA1, BA2, DC], animFrames: 60, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [...atEnd([3911, 71, 225, 2248], [1956, 36, 113, 1124, 2]), forgeHit(10)] });
const BA2 = lucielleAction("Basic - Rod Technique 2", { after: () => [BA1], animFrames: 60, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [...atEnd([2763, 50, 159, 1589, 4]), forgeHit(15)] });
const BA3 = lucielleAction("Basic - Rod Technique 3", { after: () => [BA2, DC], animFrames: 60, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [...atEnd([1698, 31, 98, 976, 4], [6792, 122, 391, 3904]), forgeHit(25)],
  updateBuffs: () => applyCurrent(HEALS, 1) });
const MA = lucielleAction("Mid-air - Rod Technique Plunge", { castPosition: Position.Midair, endPosition: Position.Grounded, animFrames: 60, castPriority: 6, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: atEnd([8888, 160, 511, 5109]) });
const DC = lucielleAction("Dodge Counter - Rod Technique", { after: [SUCCESSFUL_DODGE], animFrames: 60, castPriority: 8, node: Node.Normal, cast: Cast.DodgeCounter, type: Type.Basic,
  bullets: [...atEnd([4851, 88, 279, 2789, 4]), forgeHit(15)], castConcerto: 1000 });

// --- Quick Draw, by how long the Heavy is charged
const QuickDrawFlash = lucielleAction("Heavy - Quick Draw: Flash", { animFrames: 60, castPriority: 2, node: Node.Normal, cast: Cast.Heavy, type: Type.Heavy,
  bullets: atEnd([12247, 220, 704, 7040]) });
const QuickDrawPerfect = lucielleAction("Heavy - Quick Draw: Perfect", { animFrames: 60, castPriority: 2, node: Node.Normal, cast: Cast.Heavy, type: Type.Heavy,
  bullets: atEnd([24494, 220, 704, 7040], [7349, 66, 212, 2112, 5]),
  updateBuffs: () => {
    if (!isHeld(QUICK_DRAW_DUEL)) return;
    revokeCurrent(QUICK_DRAW_DUEL);
    queue(QuickDrawDuel);
  },
});
const QuickDrawOvercharge = lucielleAction("Heavy - Quick Draw: Overcharge", { animFrames: 60, castPriority: 2, node: Node.Normal, cast: Cast.Heavy, type: Type.Heavy,
  bullets: atEnd([12247, 220, 704, 7040], [3675, 66, 212, 2112, 5]) });

// heals her and the team; in Storm Season the button is Wave Chaser instead
const Skill = lucielleAction("Skill - Rod Technique", { forbidBuff: STORM, cooldown: 60 * 20, animFrames: 60, castPriority: 4, node: Node.Skill, cast: Cast.Skill, type: Type.Skill,
  bullets: atEnd([1248, 103, 95, 717, 6], [17461, 1434, 1319, 10038]), castConcerto: 1600,
  updateBuffs: () => {
    forge(50);
    applyCurrent(HEALS, 1);
  },
});

// --- Wave Chaser, riding Moby Jr. in Storm Season: Stages 1 and 2 restore a Heartforge each at 15%
//     of Max HP, Stage 3 one off its middle hit (free) and one off its last (15%)
const WC1 = lucielleAction("Basic - Wave Chaser 1", { notAfter: () => [WC1, WC2], requireBuff: STORM, scaling: Scaling.Hp, animFrames: 60, castPriority: 2, node: Node.Forte, cast: Cast.Basic, type: Type.Basic,
  bullets: [...atEnd([81, 24, 75, 743, 4], [324, 93, 298, 2972]), heartforgeHit(true)] });
const WC2 = lucielleAction("Basic - Wave Chaser 2", { after: () => [WC1], requireBuff: STORM, scaling: Scaling.Hp, animFrames: 60, castPriority: 2, node: Node.Forte, cast: Cast.Basic, type: Type.Basic,
  bullets: [...atEnd([170, 49, 156, 1557, 5]), heartforgeHit(true)] });
const WC3 = lucielleAction("Basic - Wave Chaser 3", { after: () => [WC2], requireBuff: STORM, scaling: Scaling.Hp, animFrames: 60, castPriority: 2, node: Node.Forte, cast: Cast.Basic, type: Type.Basic,
  bullets: [...atEnd([153, 44, 141, 1402, 5], [762, 219, 701, 7008]), heartforgeHit(false), heartforgeHit(true)] });
const WAVE_CHASER = new Set<Action>([WC1, WC2, WC3]);

/** Her own Crit. Rate and Spectro DMG off Energy Regen past 100% (S6's Crit. DMG too). */
const Liberation = lucielleAction("Liberation - Reel in the Big One", {
  animFrames: 60, noSwapFrames: 60, castPriority: 10, timestop: [0, 60], motionStop: [0, 60], cooldown: 60 * 25,
  node: Node.Liberation, cast: Cast.Liberation, type: Type.Liberation, scaling: Scaling.Hp,
  bullets: atEnd([544, 0, 0, 9000, 4], [2175, 0, 0, 36000]), castConcerto: 2000, castEnergy: -17500,
  // "consumes all Tacetite Forge Energy", which ends Storm Season
  resetForte1: true,
  updateBuffs: () => {
    revokeCurrent(STORM);
    let heartforge = forte2();
    // S3's first Liberation: 55 Concerto, and Heartforge filled first, each point 15% of Max HP
    if (isHeld(WATCH_AT_STORMS_END)) {
      revokeCurrent(WATCH_AT_STORMS_END);
      addGain({ concerto: 5500 });
      fillWatch(3600);
      // one HP loss now, the rest one every 0.5s
      const restored = Math.max(0, 4 - heartforge);
      if (restored) {
        addGain({ forte2: restored });
        applyCurrent(HP_LOSS, 1);
        if (restored > 1) applyCurrent(WATCH_DRAIN, restored - 1);
        heartforge = 4;
      }
    }
    if (heartforge < 4) return;
    addGain({ forte2: -heartforge });
    applyTeam(REEL_IN_READY, 1);
  },
  convertStats: () => {
    const over = Math.max(0, getStat(Stat.ER) - 100);
    addStat(Stat.CritRate, Math.min(80, 0.5 * over));
    addStat(Stat.TotalDmg, Math.min(120, 0.75 * over));
    if (isHeld(LU_S6)) addStatAs(LU_S6, Stat.CritDmg, Math.min(500, 3.125 * over));
  },
});

// heals her 30% of Max HP
const Intro = lucielleAction("Intro - High Noon", { endPosition: Position.Grounded, animFrames: 60, castPriority: 11, node: Node.Intro, cast: Cast.Intro, type: Type.Intro,
  bullets: atEnd([5184, 500, 298, 2980], [2592, 250, 149, 1490, 2]), castConcerto: 1000,
  updateBuffs: () => {
    forge(50);
    applyCurrent(HEALS, 1);
  },
});

/** Justice Calls: the team's +25% Amplification, and Moby Jr.'s Aid reset to its full 8 and 30s. */
const Outro = lucielleAction("Outro - Justice Calls", {
  animFrames: 0,
  cast: Cast.Outro, minConcerto: 10000, castConcerto: -10000,
  updateBuffs: () => {
    applyTeam(JUSTICE_CALLS, 1);
    revokeCurrent(MOBY_AID);
    applyCurrent(MOBY_AID, MOBY_AID.maxStacks);
  },
});
/** Moby Jr.'s Aid: Outro Skill DMG, spending 17% of the Watch's cap to heal the teammate it answers
 *  (and her, a tenth of it) — no heal off an empty Watch. */
const MOBY_AID_FIELD = new ActionField("Lucielle: Moby Jr.'s Aid");
const MobyAid = lucielleAction("Outro - Moby Jr.'s Aid", {
  animFrames: 0, field: MOBY_AID_FIELD,
  type: Type.Outro, bullets: [{ hitFrame: 0, mv: 1989, updateDebuffs: () => {
    const spent = Math.min(612, Math.max(0, forte3()));
    if (!spent) return;
    addGain({ forte3: -spent });
    applyCurrent(HEALS, 1);
  } }],
});

const ChamberedConcord = lucielleAction("Tune Concord Response - Chambered Round", {
  animFrames: 0, field: concordResponseField("Lucielle: Chambered Round"),
  node: Node.Forte, cast: Cast.TuneBreak, type: Type.Concord, scaling: Scaling.Concord, bullets: [{ hitFrame: 0, mv: 2983 }],
});
const ChamberedRupture = lucielleAction("Tune Rupture Response - Chambered Round", {
  animFrames: 0,
  node: Node.Forte, cast: Cast.TuneBreak, type: Type.Rupture, scaling: Scaling.Tune, bullets: [{ hitFrame: 0, mv: 29822 }],
});
const CHAMBERED_LOCKOUT = concordLockout();

/* ------------------------------------------------------------------------------------- buffs */

/** Tacetite Forge Energy's clock, a second at a time: 10 in Storm Season bar Everbright Heart, else 5
 *  bar the 4s hold on field — and Storm Season goes with the last point. Its end deploys Storm
 *  Season once a press fills the bar, spending Moby Jr.'s Watch to heal her. It also keeps the
 *  Heartforge clock below: started as she leaves the field, stopped as she presses on it. */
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
    const watch = forte3();
    if (watch <= 0) return;
    addGain({ forte3: -watch });
    heal();
  },
});
/** Heartforge off field: a point every 3s, counted from when she left; arriving stops it. */
const HEARTFORGE_CLOCK = new Buff({
  tick: {
    every: 60 * 3,
    fire: () => { if (forte2() > 0) addGain({ forte2: -1 }); },
  },
});

/** Reel-In Ready: +50% Off-Tune Buildup Rate to the team for 30s. */
const REEL_IN_READY = new Buff({ name: "Lucielle: Reel-In Ready", duration: 60 * 30, stats: [[Stat.OfftuneBuildup, 50]] });
/** Synchrony and Pursuit: +20% ATK each beside Reel-In Ready, 30s — taken at the cap (260% ER). */
const heartforge = (name: string): Buff => new Buff({
  name, duration: 60 * 30,
  applyStats: () => { if (stacksOfTeam(REEL_IN_READY)) addStat(Stat.BonusAtk, 20); },
});
const SYNCHRONY = heartforge("Lucielle: Heartforge - Synchrony");
const PURSUIT = heartforge("Lucielle: Heartforge - Pursuit");
/** S2's Ambush: +40% Crit. DMG (at the cap) and +20% Off-Tune Buildup Rate beside Reel-In Ready, 30s. */
const AMBUSH = new Buff({
  name: "Lucielle S2: Heartforge - Ambush", duration: 60 * 30,
  applyStats: () => {
    if (!stacksOfTeam(REEL_IN_READY)) return;
    addStat(Stat.CritDmg, 40);
    addStat(Stat.OfftuneBuildup, 20);
  },
});

/** Whoever lays a Rupture or Concord Shifting: Synchrony and Pursuit (and S2's Ambush); a Concord one
 *  hands everyone Synchrony. */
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

/** Justice Calls: +25% All DMG Amplification to the team for 30s. */
const JUSTICE_CALLS = new Buff({ name: "Lucielle: Outro", duration: 60 * 30, stats: [[Stat.Amp, 25]] });

/** Moby Jr.'s Aid: 8 summons over 30s, one at most every 4s, each off the on-field teammate's
 *  damage — never her own, Moby Jr.'s included. */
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

/* --------------------------------------------------------------------------------- sequences */

/** S1: out of combat at the start, so her first Quick Draw - Perfect adds 720% Tune AMP of Tune
 *  Concord DMG; her Liberation hands the team Synchrony and Pursuit. */
const QUICK_DRAW_DUEL = new Buff({ name: "Lucielle S1: Quick-Draw Duel" });
const QuickDrawDuel = lucielleAction("Heavy - Quick Draw: Perfect (S1)", {
  animFrames: 0,
  type: Type.Concord, scaling: Scaling.Concord, bullets: [{ hitFrame: 0, mv: 72000 }],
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
/** S2: Ambush (heartforgeGrants), and her own off her Intro or Liberation. */
const LU_S2 = new Sequence({
  name: "Lucielle S2: Mind and Heart",
  updateBuffs: () => { if (runningAction(Intro) || runningAction(Liberation)) applyCurrent(AMBUSH, 1); },
});
/** S3: out of combat at the start, so her first Liberation carries it (see Liberation). */
const WATCH_AT_STORMS_END = new Buff({ name: "Lucielle S3: A Watch at Storm's End" });
/** The HP losses S3's Liberation still owes, one every 0.5s. */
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
/** S4 is healing only. */
const LU_S4 = new Sequence({ name: "Lucielle S4: Beyond the Sunset" });
/** S5: Wave Chaser's Crit. Rate and Spectro DMG dealt off her Energy Regen past 100% — "deals more",
 *  the same wording as her Liberation's. */
const LU_S5 = new Sequence({
  name: "Lucielle S5: Unspoken Understanding",
  convertStats: () => {
    if (!runningAnyOf(WAVE_CHASER)) return;
    const over = Math.max(0, getStat(Stat.ER) - 100);
    addStat(Stat.CritRate, Math.min(80, 0.5 * over));
    addStat(Stat.TotalDmg, Math.min(40, 0.25 * over));
  },
});
/** S6: +40% DMG Multiplier on her Liberation, and its Crit. DMG (see Liberation). Its out-of-combat
 *  Energy refill reaches nothing here. */
const LU_S6 = new Sequence({
  name: "Lucielle S6: What I Believe In",
  applyStats: () => { if (runningAction(Liberation)) addStat(Stat.MulMv, 40); },
});

const LU_SEQUENCES = [LU_S1, LU_S2, LU_S3, LU_S4, LU_S5, LU_S6];

/* --------------------------------------------------------------------------- kit and loadout */

/** Second Heartbeat and Moby Jr.'s Blessing are survival only. */
const LU_INHERENT_1 = new Inherent({ name: "Inherent: Second Heartbeat" });
const LU_INHERENT_2 = new Inherent({ name: "Inherent: Moby Jr.'s Blessing" });

const LUCIELLE_TALENTS = new Talent({
  name: "Lucielle: Talents",
  stats: [[Stat.BonusHp, 12], [Stat.HealingBonus, 12]],
});

export const LUCIELLE_RESONATOR = new Resonator({
  id: 1513,
  name: "Lucielle",
  talent: LUCIELLE_TALENTS,
  inherent1: LU_INHERENT_1,
  inherent2: LU_INHERENT_2,
  element: Attribute.Spectro,
  weapon: WeaponType.Pistols,
  color: "#e8b66a",
  intro: Intro,
  swapIn: () => (isHeld(STORM) ? WC1 : BA1),
  swapInAir: MA,
  maxEnergy: 17500,
  maxForte1: 100,
  maxForte2: 4,
  forteScale: [1, 1, 0.01, 1, 1],
  maxForte3: 3600,
  combatStart: () => {
    applyCurrent(TUNE_CONCORD_RESPONDER, 1);
    applyCurrent(FORGE_CLOCK, 1);
  },
  hitGlobal: () => {
    tuneRuptureResponse(ChamberedRupture);
    tuneConcordResponse(ChamberedConcord, CHAMBERED_LOCKOUT);
    heartforgeGrants();
  },
  stats: [
    [Stat.BaseHp, 16712.5], [Stat.BaseAtk, 287.5], [Stat.BaseDef, 1099.998],
    // the flat 10 every tune-break-era resonator carries (nanoka's own weakness_mastery)
    [Stat.TBB, 10],
  ],
});

/* ---------------------------------------------------------------------------------- rotation */

/** Intro and Skill fill the bar for Storm Season (on a swap-in, the Rod Technique string and the
 *  Skill); Wave Chaser's three stages build all 4 Heartforge (its HP costs and the Skill's heal set off
 *  Vow for Tomorrow); the Liberation spends them for Reel-In Ready. Nothing is cut: every hit lands on
 *  its press's last frame. */

const BA123 = new ActionGroup("Basic - Rod Technique 123", [BA1, BA2, BA3]);
const WC123 = new ActionGroup("Basic - Wave Chaser 123", [WC1, WC2, WC3]);
const LU_ROTATION = new Rotation([
  SWAPIN, BA123, Skill, WC123, Liberation,
  VOW_FOR_TOMORROW_ECHO, FALLACY, FORMRENDER, SPACETREK_EXPLORER, Outro,

  Intro, Skill, WC123, Liberation,
  VOW_FOR_TOMORROW_ECHO, FALLACY, FORMRENDER, SPACETREK_EXPLORER, Outro,
]);

const LU_ECHOES = [
  new EchoLoadout(VOW_FOR_TOMORROW_ECHO_MAINSLOT, VOW_FOR_TOMORROW_5PC),    
  new EchoLoadout(FALLACY_MAINSLOT, REJUV_5PC),
  // worn for Spacetrek's shield, which Jingran's Trace the Vestige feeds on; Tinged Yearning for a Unison
  new EchoLoadout(SPACETREK_EXPLORER_MAINSLOT, STARRY_RADIANCE_5PC).requires(JINGRAN_RESONATOR),
  new EchoLoadout(FORMRENDER_MAINSLOT, TINGED_YEARNING_5PC).requires(JINHSI_RESONATOR, SUOMING_RESONATOR, HSIN_RESONATOR),
];

export const LUCIELLE = new Loadout({
  id: 15131,
  // every Energy Regen scaling she has caps at 260%
  minEr: 260,
  resonator: LUCIELLE_RESONATOR,
  weapons: [MEOW, CADENZA, STATIC_MIST, NEW_STD_PISTOL],
  echoes: new Echoes({
    sets: LU_ECHOES,
    mainstats: [mainstats(Mainstat.HP4, Mainstat.ER3, Mainstat.ER3, Mainstat.HP1, Mainstat.HP1)],
    substats: substats(Substat.Er, Substat.HpPct, Substat.CritRate, Substat.CritDmg, Substat.Liberation, Substat.FlatHp),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.Er, Substat.HpPct, Substat.Liberation, Substat.FlatHp, Substat.Basic),
  }),
  rotation: LU_ROTATION,
  sequences: LU_SEQUENCES,
});
