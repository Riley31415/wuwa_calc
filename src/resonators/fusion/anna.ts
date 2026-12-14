import { Stat, Attribute, WeaponType, Type, Genre, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, ResonanceMode, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { appliedByMe, currentCast, currentHit, currentTeam, isGenre, lastHit, runningAction, runningAnyOf, queueQTE, applyCurrent, applyEnemy, isHeld, removeStack, revokeCurrent, setStacksSelf, stacksOf, addGain, forte1, addStatAs, addStat, frozenStacks, getStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { Action, ActionGroup, SUCCESSFUL_DODGE, SWAP } from "../../engine/def/action.js";
import { SWAPIN } from "../../engine/def/markers.js";
import type { BulletDef } from "../../engine/def/actiondef.js";
import type { TeamMember } from "../../engine/state/member.js";
import { HEALS } from "../../engine/def/status.js";
import { applyConcord, applyRupture, tuneBreak, tuneConcordResponse, tuneRuptureResponse, concordResponseField, TUNE_CONCORD_RESPONDER, TUNE_CONCORD_SHIFTING, TUNE_RUPTURE_SHIFTING, TUNE_SHIFTABLE } from "../../engine/def/tunebreak.js";
import { NIGHTMARES_DESIRE, STRINGMASTER, WHISPERS_OF_SIRENS } from "../../weapons/rectifier.js";
import { NEW_STD_RECTIFIER, COSMIC_RIPPLES } from "../../weapons/standard.js";
import { AUGMENT, RADIANT_DAWN } from "../../weapons/battlepass.js";
import { POLEMOS, POLEMOS_MAINSLOT, THORNS_OF_AMBITION_5PC, COLLAPSAR_BLADE_MAINSLOT, TRAILBLAZING_STAR_5PC, NEONLIGHT_LEAP_5PC, HYVATIA_MAINSLOT, REEL_5PC, VOIDWING_MOTH_MAINSLOT, HYVATIA, VOIDWING_MOTH } from "../../echoes/lahairoi.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { HERON, HERON_MAINSLOT, MOLTEN_RIFT_5PC, MOONLIT_CLOUDS_5PC, NM_INFERNO_RIDER, NM_INFERNO_RIDER_MAINSLOT, STONEWALL_BRACER_1, STONEWALL_BRACER_MAINSLOT } from "../../echoes/jinzhou.js";
import { AEMEATH_RESONATOR } from "./aemeath.js";
import { LUUK_RESONATOR } from "../spectro/luuk.js";
import { QINGXIAO_RESONATOR } from "../aero/qingxiao.js";
import { JINGRAN_RESONATOR } from "./jingran.js";

/* ----------------------------------------------------------------------------------- states */

/** Eclipse Phantom: entered by Pyre of Desire, ended by her Intro. Rosed Silverthorn is its absence. */
const ECLIPSE = new Buff({ name: "Anna: Eclipse Phantom" });
/** Bud of Desire: off Prelude Stage 3 or Rosette Voracity, spent by Efflorescent or Pyre of Desire. */
const BUD = new Buff({ name: "Anna: Bud of Desire" });
/** Bloodthirst, 100 stacks at most. */
const BLOODTHIRST = new Buff({ name: "Anna: Bloodthirst", maxStacks: 100 });

/* ----------------------------------------------------------------------------------- actions */

function annaAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Fusion, scaling: Scaling.Atk, ...def });
}

/** iris's hits as `[frame or frames, mv, energy, concerto, offtune, commit?]`, one bullet a frame, those past
 *  the row's `commit` kept from it (docs/resonators.md # frames). */
const hits = (...rows: [number | number[], number, number, number, number, number?][]): BulletDef[] =>
  rows.flatMap(([at, mv, energy, concerto, offtune, commit]) => (Array.isArray(at) ? at : [at])
    .map((hitFrame) => ({ hitFrame, ...(commit !== undefined && hitFrame > commit ? { commitFrame: commit } : {}), mv,
      energy, concerto, offtune })));
/** A press's Gluttony on hit (iris's per-press total), as a marker bullet on its last hit `at`. */
const gluttony = (n: number, at: number): BulletDef => ({ hitFrame: at, element: null, type: null, subtype: null,
  forte1: n });

/** Gluttony into Blood Frenzy: the full `n` while any is left (the bar may go below 0), else `n * rate`. */
function devour(n: number, rate: number): void {
  addGain(forte1() > 0 ? { forte1: -n, forte2: n } : { forte2: n * rate });
}
/** A press's per-hit conversions (`held`), and its empty-bar total, spread over the hits as `held` is. */
const devours = (bullets: BulletDef[], held: number[], empty: number): BulletDef[] => {
  const rate = empty / held.reduce((a, b) => a + b);
  return bullets.map((b, i) => ({ ...b, updateDebuffs: () => devour(held[i]!, rate) }));
};

// --- Rosed Silverthorn: Thornrose Prelude
const DC = annaAction("Dodge Counter - Rosed Silverthorn", { inputPriority: 10, input: Input.Basic,
  after: [SUCCESSFUL_DODGE],
  lacks: ECLIPSE, animFrames: 60, animPriority: { 0: 2 }, castPriority: 8, node: Node.Normal, genre: Genre.DodgeCounter,
  type: Type.Basic,
  bullets: [...hits([15, 7597, 100, 199, 3175], [[30, 38], 5698, 75, 149, 2381]), gluttony(19, 38)] });
const BA1 = annaAction("Basic - Thornrose Prelude 1", { input: Input.Basic, castPosition: Position.Grounded,
  lacks: ECLIPSE, animFrames: 19, animPriority: { 0: 2 }, castPriority: 2, node: Node.Normal, genre: Genre.Basic,
  type: Type.Basic,
  bullets: [...hits([7, 3830, 81, 161, 2568]), gluttony(6, 7)] });
const BA2 = annaAction("Basic - Thornrose Prelude 2", { input: Input.Basic, inputPriority: 1, after: [BA1],
  lacks: ECLIPSE, animFrames: 60, animPriority: { 0: 2 }, castPriority: 2, node: Node.Normal, genre: Genre.Basic,
  type: Type.Basic,
  bullets: [...hits([15, 4734, 100, 199, 3175], [[30, 38], 3550, 75, 149, 2381]), gluttony(19, 38)] });
// twenty hits over 173 frames, each kept only from its own; Efflorescent can follow from 47
const BA3 = annaAction("Basic - Thornrose Prelude 3", { input: Input.Basic, inputPriority: 1, after: [BA2, DC],
  lacks: ECLIPSE, animFrames: 173, animPriority: { 0: 2 }, castPriority: 2, node: Node.Normal, genre: Genre.Basic,
  type: Type.Basic,
  bullets: [...hits([[9, 10, 19, 28, 38, 46, 55, 64, 73, 82, 92, 101, 110, 119, 128, 137, 146, 155, 163, 172], 1790,
    38, 75, 1200]), gluttony(60, 172)],
  updateBuffs: () => applyCurrent(BUD, 1) });
const Efflorescent = annaAction("Basic - Thornrose Prelude: Efflorescent", { input: Input.Basic, inputPriority: 2,
  castPosition: Position.Grounded, holds: BUD, animFrames: 73, animPriority: { 0: 2 }, castPriority: 2,
  node: Node.Normal, genre: Genre.Basic, type: Type.Basic,
  bullets: [...hits([[3, 10, 15, 21], 1093, 23, 46, 733, 3], [48, 10196, 214, 428, 6838]), gluttony(23, 48)],
  updateBuffs: () => revokeCurrent(BUD) });
// "Holding Resonance Liberation ends the Eclipse Phantom form, clears both Gluttony and Blood Frenzy, and
// casts ... Efflorescent": her way back to Rosed Silverthorn without an Intro
const EfflorescentHold = annaAction("Basic - Thornrose Prelude: Efflorescent (Liberation)",
  { input: Input.LiberationHold, holds: ECLIPSE, animFrames: 73, animPriority: { 0: 2 }, castPriority: 10,
  node: Node.Normal, genre: Genre.Basic, type: Type.Basic,
  bullets: [...hits([[4, 11, 16, 22], 1093, 23, 46, 733, 4], [48, 10196, 214, 428, 6838]), gluttony(23, 48)],
  resetForte1: true, resetForte2: true,
  updateBuffs: () => revokeCurrent(ECLIPSE) });
const MA = annaAction("Mid-air - Rosed Silverthorn Plunge", { input: Input.Basic, castPosition: Position.Midair,
  endPosition: Position.Grounded, lacks: ECLIPSE, animFrames: 51, animPriority: { 0: 6 }, castPriority: 6,
  node: Node.Normal, genre: Genre.Basic, type: Type.Basic,
  bullets: hits([34, 10152, 213, 426, 6808]) });
// at full Gluttony the button is Pyre of Desire instead
const RosetteVoracity = annaAction("Skill - Rosette Voracity", { input: Input.Skill, lacks: ECLIPSE, maxForte1: 99,
  animFrames: 59, animPriority: { 0: 4, 54: 2 }, castPriority: 4, cooldown: 60 * 12, node: Node.Skill,
    genre: Genre.Skill,
  type: Type.Skill,
  bullets: hits([10, 4656, 117, 196, 3122], [53, 6983, 176, 293, 4683, 43]), castForte1: 30,
  updateBuffs: () => applyCurrent(BUD, 1) });

// --- Eclipse Phantom: Crescent Moon Waltz
const EDC = annaAction("Dodge Counter - Eclipse Phantom", { inputPriority: 10, input: Input.Basic,
  after: [SUCCESSFUL_DODGE],
  holds: ECLIPSE, animFrames: 56, animPriority: { 0: 2 }, castPriority: 8, node: Node.Normal, genre: Genre.DodgeCounter,
  type: Type.Basic,
  bullets: devours(hits([[5, 21], 9045, 82, 163, 2604], [[32, 38], 6030, 55, 109, 1736, 32]), [3, 3, 2, 2], 4) });
// "Casting Thorncage ... converts Gluttony", so on its cast; its 12s cooldown is its own
const Thorncage = annaAction("Skill - Voracity: Thorncage", { input: Input.Skill, holds: ECLIPSE, animFrames: 53,
  animPriority: { 0: 4, 50: 1 }, castPriority: 4, cooldown: 60 * 12, node: Node.Skill, genre: Genre.Skill,
  type: Type.Skill,
  bullets: hits([[6, 13, 18], 1454, 37, 128, 975], [42, 6542, 166, 575, 4388]),
  updateBuffs: () => devour(30, 0.5) });
const CBA1 = annaAction("Basic - Crescent Moon Waltz 1", { input: Input.Basic, castPosition: Position.Grounded,
  holds: ECLIPSE, animFrames: 30, animPriority: { 0: 2 }, castPriority: 2, node: Node.Normal, genre: Genre.Basic,
  type: Type.Basic,
  bullets: devours(hits([18, 5905, 124, 248, 3960]), [5], 2) });
// Thorncage leads into Stage 2
const CBA2 = annaAction("Basic - Crescent Moon Waltz 2", { input: Input.Basic, inputPriority: 1,
  after: [CBA1, Thorncage], holds: ECLIPSE, animFrames: 56, animPriority: { 0: 2 }, castPriority: 2, node: Node.Normal,
  genre: Genre.Basic, type: Type.Basic,
  bullets: devours(hits([[5, 21], 3883, 82, 73, 2604], [[32, 38], 2589, 55, 49, 1736, 32]), [3, 3, 2, 2], 4) });
// timed off Stage 2 or the Dodge Counter, and leads into Stage 3
const Overture = annaAction("Basic - Crescent Moon Waltz: Overture", { input: Input.Basic, inputPriority: 1,
  after: [CBA2, EDC], holds: ECLIPSE, animFrames: 63, animPriority: { 0: 2 }, castPriority: 2, node: Node.Normal,
  genre: Genre.Basic, type: Type.Basic,
  bullets: [...hits([[17, 24, 29, 35, 42], 785, 17, 33, 527, 17], [51, 9152, 192, 384, 6138]), gluttony(28, 51)] });
const CBA3 = annaAction("Basic - Crescent Moon Waltz 3", { input: Input.BasicHold, inputPriority: 1,
  after: [CBA2, Overture, EDC], holds: ECLIPSE, animFrames: 48, animPriority: { 0: 2 }, castPriority: 2,
  node: Node.Normal, genre: Genre.Basic, type: Type.Basic,
  bullets: devours(hits([[6, 13, 21, 29], 1098, 23, 36, 736], [37, 6585, 138, 216, 4416]), [2, 2, 2, 2, 12], 10) });
// spends up to 40 Bloodthirst: the next Outro within 8s hands Bloodbathed over on it
const CBA4 = annaAction("Basic - Crescent Moon Waltz 4", { input: Input.BasicHold, inputPriority: 1, after: [CBA3],
  holds: ECLIPSE, animFrames: 94, animPriority: { 0: 2 }, castPriority: 2, node: Node.Normal, genre: Genre.Basic,
  type: Type.Basic,
  bullets: devours(hits([[3, 9, 14, 20], 900, 19, 31, 603, 3], [56, 8392, 176, 282, 5628]), [3, 3, 3, 3, 28], 15),
  updateBuffs: () => {
    const n = Math.min(40, stacksOf(BLOODTHIRST));
    if (!n) return;
    removeStack(BLOODTHIRST, n);
    revokeCurrent(BLOODBATHED_READY);
    applyCurrent(BLOODBATHED_READY, n);
  },
});
// timed off Stage 3; spends no Bloodthirst
const Finale = annaAction("Basic - Crescent Moon Waltz: Finale", { input: Input.Basic, inputPriority: 1, after: [CBA3],
  holds: ECLIPSE, animFrames: 125, animPriority: { 0: 2 }, castPriority: 2, node: Node.Normal, genre: Genre.Basic,
  type: Type.Basic,
  bullets: devours(hits([[11, 32], 4470, 94, 188, 2998], [81, 5960, 125, 250, 3997]), [12, 12, 16], 16) });
const EMA = annaAction("Mid-air - Eclipse Phantom Plunge", { input: Input.Basic, castPosition: Position.Midair,
  endPosition: Position.Grounded, holds: ECLIPSE, animFrames: 68, animPriority: { 0: 6 }, castPriority: 6,
  node: Node.Normal, genre: Genre.Basic, type: Type.Basic,
  bullets: hits([38, 20058, 281, 561, 8968]) });

// --- Forte Circuit
const Pyre = annaAction("Forte Skill - Pyre of Desire", { input: Input.Skill, inputPriority: 1, lacks: ECLIPSE,
  minForte1: 100, animFrames: 99, blocks: { swap: 98 }, animPriority: { 0: 10 }, castPriority: 4, node: Node.Forte,
  genre: Genre.Skill, type: Type.Skill,
  bullets: hits([18, 2148, 150, 240, 1440], [[32, 39, 44, 50, 57, 63, 68], 307, 22, 35, 206], [81, 17178, 1200, 1920,
    11520]),
  // "clears all Blood Frenzy"
  resetForte2: true,
  updateBuffs: () => {
    revokeCurrent(BUD);
    applyCurrent(ECLIPSE, 1);
  },
});
// Eclipse above Evernight, as Lynae's Visual Impact over Iridescent Splash: it takes the button only with
// its charge ready, so Evernight is the press while it cools, and a written Eclipse waits its cooldown out.
// The 25s is the text's: wuwalab and iris list none. 4.0.3's 4th middle hit (frame 148) is PREDICTED
const Eclipse = annaAction("Forte Skill - Voracity: Eclipse", { input: Input.Skill, inputPriority: 2, holds: ECLIPSE,
  minForte2: 100, cooldown: 60 * 25, animFrames: 181, blocks: { swap: 162 }, animPriority: { 0: 10 }, castPriority: 6,
  timestop: [0, 162], motionStop: [0, 162], node: Node.Forte, genre: Genre.Skill, type: Type.Basic,
  bullets: hits([[58, 65, 70, 76], 6362, 100, 100, 2400], [[130, 137, 142, 148], 6362, 100, 100, 2400, 130],
    [150, 76344, 1200, 1200, 28800]),
  resetForte2: true,
  // up to 100 Bloodthirst, each +2% DMG Bonus on this cast alone
  updateBuffs: () => {
    const n = Math.min(100, stacksOf(BLOODTHIRST));
    if (!n) return;
    removeStack(BLOODTHIRST, n);
    applyCurrent(ECLIPSE_FEAST, n);
  },
});
const Evernight = annaAction("Forte Skill - Voracity: Evernight", { input: Input.Skill, inputPriority: 1,
  holds: ECLIPSE, minForte2: 100, animFrames: 181, blocks: { swap: 162 }, animPriority: { 0: 10 }, castPriority: 6,
  timestop: [0, 162], motionStop: [0, 162], node: Node.Forte, genre: Genre.Skill, type: Type.Basic,
  bullets: hits([[58, 65, 70, 76], 1591, 100, 100, 2400], [[130, 137, 142, 148], 1591, 100, 100, 2400, 130],
    [150, 19086, 1200, 1200, 28800]),
  resetForte2: true });

const Liberation = annaAction("Liberation - Moonlit Kiss", {
  input: Input.Liberation, animFrames: 288, blocks: { swap: 288 }, animPriority: { 0: 10 }, castPriority: 10,
    timestop: [0, 288], motionStop: [0, 288], cooldown: 60 * 25,
  node: Node.Liberation, genre: Genre.Liberation, type: Type.Liberation,
  bullets: hits([240, 95429, 0, 0, 48000]), castEnergy: -12500,
  updateBuffs: () => applyCurrent(BLOODTHIRST, 40),
});

// clears both gauges and Eclipse Phantom, then gives 70 Gluttony
const Intro = annaAction("Intro - Thornrose Bloodrite", { input: Input.Intro, endPosition: Position.Grounded,
  animFrames: 67, blocks: { swap: 60 }, animPriority: { 0: 11 }, castPriority: 11, motionStop: [0, 48],
    node: Node.Intro,
  genre: Genre.Intro, type: Type.Intro,
  bullets: hits([[4, 11, 16, 22], 1003, 22, 43, 673, 4], [48, 9361, 197, 393, 6278]), resetForte1: true, castForte1: 70,
    resetForte2: true,
  updateBuffs: () => revokeCurrent(ECLIPSE),
});

/** Her Tune Break Skill: the Rectifier's own a frame longer, its hit on frame 76. */
const TuneBreak = tuneBreak(91, 90, [0, 90], [0, 54], [[76, 160000]]);

/** Lingering Scent, by mode, and Bloodbathed when Stage 4 has armed it. */
const Outro = annaAction("Outro - Lingering Scent", {
  animFrames: 0,
  genre: Genre.Outro, input: Input.SwapOut, minConcerto: 10000, castConcerto: -10000,
  updateBuffs: () => {
    queueQTE(isHeld(MODE_CONCORD) ? LINGERING_CONCORD : LINGERING_RUPTURE);
    if (!isHeld(BLOODBATHED_READY)) return;
    setStacksSelf(BLOODBATHED_SOURCE, stacksOf(BLOODBATHED_READY));
    revokeCurrent(BLOODBATHED_READY);
    queueQTE(BLOODBATHED);
    if (isHeld(AN_S2) && isHeld(MODE_RUPTURE)) queueQTE(BLOODBATHED_S2);
    if (isHeld(AN_S6)) queueQTE(EVERNIGHT_REVELRY_AMP);
  },
});

const BloomConcord = annaAction("Tune Concord Response - Bloom of Voracity", {
  animFrames: 0, field: concordResponseField("Anna: Bloom of Voracity"),
  node: Node.Forte, genre: Genre.ConcordResponse, type: Type.Concord, scaling: Scaling.Concord,
    bullets: [{ hitFrame: 0, mv: 19881 }],
});
const BloomRupture = annaAction("Tune Rupture Response - Bloom of Voracity", {
  animFrames: 0,
  node: Node.Forte, genre: Genre.RuptureResponse, type: Type.Rupture, scaling: Scaling.Tune,
    bullets: [{ hitFrame: 0, mv: 225894 }],
});

/* ------------------------------------------------------------------------------------- modes */

/** The presses whose damage lays her mode's Shifting, 25s — longer than a loop, so it simply stays. */
const SHIFTERS = new Set<Action>([Intro, CBA3, CBA4, Pyre, Thorncage, Eclipse, Evernight, Liberation]);
const shifts = (): boolean => runningAnyOf(SHIFTERS) && currentHit().mv > 0;

/** A response's first hit, of `genre` — what a Bloodthirst gain off "responds to X" reads. */
const responding = (cast: Genre): boolean => isGenre(currentCast(), cast) && currentHit().index === 0;

/** Tune Concord: she lays Concord - Shifting, answers Concord - Interfered, and +2 Bloodthirst off
 *  every teammate's response to it (each once a second, as the responses already are). */
const MODE_CONCORD = new ResonanceMode({
  name: "Resonance Mode - Tune Concord",
  combatStart: () => {
    applyEnemy(TUNE_SHIFTABLE, 1);
    applyCurrent(TUNE_CONCORD_RESPONDER, 1);
  },
  updateDebuffs: () => { if (shifts()) applyConcord(); },
  hitGlobal: () => {
    tuneConcordResponse(BloomConcord);
    if (responding(Genre.ConcordResponse)) applyCurrent(BLOODTHIRST, 2);
  },
});
/** Tune Rupture: she lays Rupture - Shifting, answers Rupture - Interfered alone, and +10 Bloodthirst
 *  off every Rupture response (each once a break). */
const MODE_RUPTURE = new ResonanceMode({
  name: "Resonance Mode - Tune Rupture",
  combatStart: () => applyEnemy(TUNE_SHIFTABLE, 1),
  updateDebuffs: () => { if (shifts()) applyRupture(); },
  hitGlobal: () => {
    tuneRuptureResponse(BloomRupture);
    if (responding(Genre.RuptureResponse)) applyCurrent(BLOODTHIRST, 10);
  },
});

/* ------------------------------------------------------------------------------------- buffs */

/** Her own slot, for a buff a teammate holds that reads her gear. */
const her = (): TeamMember | undefined => currentTeam().slots.find((m) => m.resonator === ANNA_RESONATOR);

/** Voracity: Eclipse's Bloodthirst, +2% DMG Bonus a stack (S6 +2% more), revoked by its last hit. */
const ECLIPSE_FEAST: Buff = new Buff({
  name: "Anna: Voracity: Eclipse (Bloodthirst)", maxStacks: 100,
  applyStats: () => {
    if (!runningAction(Eclipse)) return;
    addStat(Stat.DmgBonus, 2 * frozenStacks());
    if (isHeld(AN_S6)) addStatAs(AN_S6, Stat.DmgBonus, 2 * frozenStacks());
  },
  afterHit: () => { if (runningAction(Eclipse) && lastHit()) revokeCurrent(ECLIPSE_FEAST); },
});

/** The Bloodthirst Stage 4 spent, held 8s for her next Outro. */
const BLOODBATHED_READY = new Buff({ name: "Anna: Bloodbathed Ready", maxStacks: 40, duration: 60 * 8 });
/** The count the last Bloodbathed was handed, kept on her for its 16s so the holder can read it. */
const BLOODBATHED_SOURCE = new Buff({ maxStacks: 40, duration: 60 * 16 });

/** Bloodbathed: 1% DMG Bonus a stack Stage 4 spent, up to 40%, 16s or until switched out; the first
 *  Shifting of her mode the holder lays starts the Tune Break Boost below. */
const BLOODBATHED: Buff = new Buff({
  name: "Anna: Bloodbathed",
  duration: 60 * 16,
  lostOnSwap: true,
  applyStats: () => {
    addStat(Stat.DmgBonus, Math.min(40, her()?.stacksOf(BLOODBATHED_SOURCE) ?? 0));
  },
  updateDebuffs: () => {
    if (isHeld(BLOODBATHED_SHIFTED)) return;
    const shifting = her()?.isHeld(MODE_CONCORD) ? TUNE_CONCORD_SHIFTING : TUNE_RUPTURE_SHIFTING;
    if (!appliedByMe(shifting)) return;
    applyCurrent(BLOODBATHED_SHIFTED, 1);
    applyCurrent(BLOODBATHED_TBB, 1);
  },
});
const BLOODBATHED_SHIFTED = new Buff({ lostWith: BLOODBATHED });
/** +8 Tune Break Boost a full 10% of the holder's Off-Tune Buildup Rate past 100%, up to 40, for 30s
 *  (S2 in Concord mode, +12 more a 10%, up to 60). In convertStats, once every Buildup Rate source has landed and
 *  before the late readers of Tune Break Boost (Pact of Neonlight Leap's handoff) look. */
const BLOODBATHED_TBB = new Buff({
  name: "Anna: Bloodbathed (Tune Break Boost)",
  duration: 60 * 30,
  convertStats: () => {
    const tens = Math.floor((getStat(Stat.OfftuneBuildup) - 100) / 10);
    if (tens <= 0) return;
    addStat(Stat.TBB, Math.min(40, 8 * tens));
    const anna = her();
    if (anna?.isHeld(AN_S2) && anna.isHeld(MODE_CONCORD)) addStatAs(AN_S2, Stat.TBB, Math.min(60, 12 * tens));
  },
});

/** Lingering Scent under Tune Concord: +15% All DMG and +25% Basic Attack DMG Amplification, 16s. */
const LINGERING_CONCORD = new Buff({
  name: "Anna: Outro",
  duration: 60 * 16,
  lostOnSwap: true,
  stats: [[Stat.Amp, 15], [Stat.Amp, 25, Type.Basic]],
});
/** ...under Tune Rupture: +15% All DMG Amplification, 40% once the holder lays Rupture - Shifting. */
const LINGERING_RUPTURE: Buff = new Buff({
  name: "Anna: Outro",
  duration: 60 * 16,
  lostOnSwap: true,
  updateDebuffs: () => { if (appliedByMe(TUNE_RUPTURE_SHIFTING)) applyCurrent(LINGERING_SHIFTED, 1); },
  applyStats: () => addStat(Stat.Amp, isHeld(LINGERING_SHIFTED) ? 40 : 15),
});
const LINGERING_SHIFTED = new Buff({ lostWith: LINGERING_RUPTURE });

/* --------------------------------------------------------------------------------- inherents */

/** Abloom: 40 Tune Break Boost for 30s and +40% Basic Attack DMG Bonus for 8s (ended by switching
 *  out), off a Liberation cast in Eclipse Phantom, or one cast in Rosed Silverthorn once she enters
 *  Eclipse Phantom within the 8s after. */
const ABLOOM_TBB = new Buff({ name: "Inherent: Abloom (Tune Break Boost)", duration: 60 * 30,
  stats: [[Stat.TBB, 40]] });
const ABLOOM_BASIC = new Buff({ name: "Inherent: Abloom", duration: 60 * 8, lostOnSwap: true,
  stats: [[Stat.DmgBonus, 40, Type.Basic]] });
const ABLOOM_WINDOW = new Buff({ name: "Inherent: Abloom (window)", duration: 60 * 8 });
function bloom(): void {
  applyCurrent(ABLOOM_TBB, 1);
  applyCurrent(ABLOOM_BASIC, 1);
}
const ABLOOM = new Inherent({
  name: "Inherent: Abloom",
  updateBuffs: () => {
    if (runningAction(Liberation)) {
      if (isHeld(ECLIPSE)) bloom();
      else applyCurrent(ABLOOM_WINDOW, 1);
    } else if (runningAction(Pyre) && isHeld(ABLOOM_WINDOW)) {
      revokeCurrent(ABLOOM_WINDOW);
      bloom();
    }
  },
});
/** First Embrace: the Liberation heals her 3000 HP, and Pyre of Desire 2000 once every 25s — her
 *  healing marker (status.ts), for every "on heal" piece she wears. The revive reaches nothing. */
const FIRST_EMBRACE_LOCK = new Buff({ duration: 60 * 25 });
const FIRST_EMBRACE = new Inherent({
  name: "Inherent: First Embrace",
  updateBuffs: () => {
    if (runningAction(Liberation)) applyCurrent(HEALS, 1);
    else if (runningAction(Pyre) && !isHeld(FIRST_EMBRACE_LOCK)) {
      applyCurrent(FIRST_EMBRACE_LOCK, 1);
      applyCurrent(HEALS, 1);
    }
  },
});

/* --------------------------------------------------------------------------------- sequences */

/** Every Crescent Moon Waltz press. */
const WALTZ = new Set<Action>([CBA1, CBA2, CBA3, CBA4, Overture, Finale]);

/** S1: +100% DMG Multiplier on Crescent Moon Waltz; the rest is interruption and pull. */
const AN_S1 = new Sequence({
  name: "Anna S1: Scarlet Verdict",
  applyStats: () => { if (runningAnyOf(WALTZ)) addStat(Stat.MulMv, 100); },
});
/** S2: read by Bloodbathed's Tune Break Boost, which the holder carries, and the Outro. */
const AN_S2 = new Sequence({ name: "Anna S2: New Moon Eclipsed" });
/** S2 in Rupture mode: as much DMG Bonus again as Bloodbathed, given with it, for 16s of its own. */
const BLOODBATHED_S2 = new Buff({
  name: "Anna S2: New Moon Eclipsed",
  duration: 60 * 16,
  applyStats: () => addStat(Stat.DmgBonus, Math.min(40, her()?.stacksOf(BLOODBATHED_SOURCE) ?? 0)),
});
/** S3: +80% DMG Multiplier on both Voracity skills; Finale grants 20 Bloodthirst. */
const AN_S3 = new Sequence({
  name: "Anna S3: Full Moon Crowned",
  updateBuffs: () => { if (runningAction(Finale)) applyCurrent(BLOODTHIRST, 20); },
  applyStats: () => { if (runningAction(Eclipse) || runningAction(Evernight)) addStat(Stat.MulMv, 80); },
});
const AN_S4 = new Sequence({ name: "Anna S4: Beyond the Sun, Within the Shade", stats: [[Stat.BonusAtk, 20]] });
const AN_S5 = new Sequence({
  name: "Anna S5: Flawed Justice",
  applyStats: () => { if (runningAction(Liberation)) addStat(Stat.MulMv, 50); },
});

/** S6: Pyre of Desire, once every 25s, gives Crescent Moon Waltz and Voracity: Eclipse +300% Crit.
 *  DMG for 8s; Eclipse's Bloodthirst pays +2% more a stack (ECLIPSE_FEAST); Bloodbathed carries
 *  +25% All DMG Amplification for 16s. */
const EVERNIGHT_REVELRY = new Buff({
  name: "Anna S6: Evernight Revelry",
  duration: 60 * 8,
  applyStats: () => { if (runningAnyOf(WALTZ) || runningAction(Eclipse)) addStat(Stat.CritDmg, 300); },
});
const EVERNIGHT_REVELRY_LOCK = new Buff({ duration: 60 * 25 });
const EVERNIGHT_REVELRY_AMP = new Buff({
  name: "Anna S6: Evernight Revelry (Bloodbathed)",
  duration: 60 * 16,
  lostOnSwap: true,
  stats: [[Stat.Amp, 25]],
});
const AN_S6 = new Sequence({
  name: "Anna S6: Evernight Revelry",
  updateBuffs: () => {
    if (!runningAction(Pyre) || isHeld(EVERNIGHT_REVELRY_LOCK)) return;
    applyCurrent(EVERNIGHT_REVELRY, 1);
    applyCurrent(EVERNIGHT_REVELRY_LOCK, 1);
  },
});

const AN_SEQUENCES = [AN_S1, AN_S2, AN_S3, AN_S4, AN_S5, AN_S6];

/* --------------------------------------------------------------------------- kit and loadout */

const ANNA_TALENTS = new Talent({
  name: "Anna: Talents",
  stats: [[Stat.BonusAtk, 12], [Stat.CritRate, 8]],
});

// Blood Frenzy per hit as listed; PREDICTED: the empty-bar total spread over the hits
export const ANNA_RESONATOR = new Resonator({
  id: 1213,
  body: Body.FemaleXL,
  release: 4.0,
  name: "Anna",
  talent: ANNA_TALENTS,
  inherent1: ABLOOM,
  inherent2: FIRST_EMBRACE,
  element: Attribute.Fusion,
  weapon: WeaponType.Rectifier,
  color: "#e26b77",
  // a swap-in opens on Prelude 1 or, in Eclipse Phantom, Waltz 1 (mid-air: the plunge of the form she is in)
  actions: [BA1, BA1.swapIn(), BA2, BA3, Efflorescent, EfflorescentHold, MA, MA.swapIn(), DC, RosetteVoracity, Pyre,
    CBA1, CBA1.swapIn(), CBA2, Overture, CBA3, CBA4, Finale, EMA, EMA.swapIn(), EDC, Thorncage, Eclipse, Evernight,
    Liberation, Intro, Outro, TuneBreak],
  maxEnergy: 12500,
  maxForte1: 100,
  maxForte2: 100,
  stats: [
    [Stat.BaseHp, 12237.5], [Stat.BaseAtk, 375], [Stat.BaseDef, 1197.7756],
    // the flat 10 every tune-break-era resonator carries (nanoka's own weakness_mastery)
    [Stat.TBB, 10],
  ],
});

/* ---------------------------------------------------------------------------------- rotation */

/** Her sub-DPS visit: Intro (on a swap-in, Thornrose Prelude 1-3) and Rosette Voracity fill Gluttony for Pyre of
 *  Desire; the Liberation, cast in
 *  Eclipse Phantom, sets off Abloom; Stages 1-4 and Thorncage turn the 100 Gluttony into Blood Frenzy for
 *  Voracity: Eclipse, and Stage 4 spends the Liberation's Bloodthirst to arm Bloodbathed for the Outro.
 *  One echo cast per mainslot she may wear. */
const CBA12 = new ActionGroup("Basic - Crescent Moon Waltz 12", [CBA1, CBA2]);
const CBA123 = new ActionGroup("Basic - Crescent Moon Waltz 123", [CBA1, CBA2, CBA3]);
const CBA234 = new ActionGroup("Basic - Crescent Moon Waltz 234", [CBA2, CBA3, CBA4]);
const CBA1234 = new ActionGroup("Basic - Crescent Moon Waltz 1234", [CBA1, CBA2, CBA3, CBA4]);
const CBA123finale = new ActionGroup("Basic - Crescent Moon Waltz 123 Finale", [CBA1, CBA2, CBA3, Finale]);
const CBA23finale = new ActionGroup("Basic - Crescent Moon Waltz 23 Finale", [CBA2, CBA3, Finale]);
const CBA12Overture34 = new ActionGroup("Basic - Crescent Moon Waltz 12 Overture 34", [CBA1, CBA2, Overture, CBA3,
  CBA4]);
const CBA12Overture3 = new ActionGroup("Basic - Crescent Moon Waltz 12 Overture 3", [CBA1, CBA2, Overture, CBA3]);
const CBA2Overture34 = new ActionGroup("Basic - Crescent Moon Waltz 2 Overture 34", [CBA2, Overture, CBA3,CBA4]);
const CBA2Overture3 = new ActionGroup("Basic - Crescent Moon Waltz 2 Overture 3", [CBA2, Overture, CBA3]);
const CBA23 = new ActionGroup("Basic - Crescent Moon Waltz 23", [CBA2, CBA3]);
const CBA2Overture3finale = new ActionGroup("Basic - Crescent Moon Waltz 2 Overture 3 Finale", [CBA2, Overture, CBA3,
  Finale]);
const CBA12Overture3finale = new ActionGroup("Basic - Crescent Moon Waltz 12 Overture 3 Finale", [CBA1, CBA2, Overture,
  CBA3, Finale]);

const BA123 = new ActionGroup("Basic - Thornrose Prelude 123", [BA1, BA2, BA3]);

const ANNA_ROT_SUBDPS = new Rotation([
  SWAPIN, BA123, 
  Intro, RosetteVoracity.hit(), 
  POLEMOS, HYVATIA, HERON.instaDash(), STONEWALL_BRACER_1.instaDash(), VOIDWING_MOTH.instaDash(),
  Liberation, Pyre,
  Thorncage, CBA234, 
  Eclipse,
   Outro,
]);

const ANNA_ROT_MDPS = new Rotation([
  Intro, RosetteVoracity.hit(), 
  Liberation, Pyre, 
  Thorncage, CBA23finale, 
  Eclipse, 
  CBA12Overture3finale,
  Outro,
]);

export const ANNA_RUPTURE = new Loadout({
  id: 12131,
  resonator: ANNA_RESONATOR,
  weapons: [NIGHTMARES_DESIRE, COSMIC_RIPPLES, NEW_STD_RECTIFIER, WHISPERS_OF_SIRENS, STRINGMASTER, AUGMENT,
    RADIANT_DAWN],
  echoes: new Echoes({
  sets: [
    new EchoLoadout(COLLAPSAR_BLADE_MAINSLOT, TRAILBLAZING_STAR_5PC),
    // Reel's team Tune Break Boost only pays a Tune DMG dealer
    new EchoLoadout(VOIDWING_MOTH_MAINSLOT, REEL_5PC).requires(AEMEATH_RESONATOR, LUUK_RESONATOR, QINGXIAO_RESONATOR),
    new EchoLoadout(HYVATIA_MAINSLOT, NEONLIGHT_LEAP_5PC),
    new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC),
          // worn for the shield, which Jingran's Trace the Vestige feeds on //STONEWALL_BRACER_1.instaDash(),
          new EchoLoadout(STONEWALL_BRACER_MAINSLOT, MOONLIT_CLOUDS_5PC).requires(JINGRAN_RESONATOR),
  ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Fusion3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Liberation, Substat.Skill),
  }),
  rotation: ANNA_ROT_SUBDPS,
  sequences: AN_SEQUENCES,
  mode: MODE_RUPTURE,
});

export const ANNA_CONCORD = new Loadout({
  id: 12132,
  resonator: ANNA_RESONATOR,
  weapons: [NIGHTMARES_DESIRE, COSMIC_RIPPLES, NEW_STD_RECTIFIER, WHISPERS_OF_SIRENS, STRINGMASTER, AUGMENT,
    RADIANT_DAWN],
  echoes: new Echoes({
  sets: [
      new EchoLoadout(NM_INFERNO_RIDER_MAINSLOT, MOLTEN_RIFT_5PC),
    new EchoLoadout(POLEMOS_MAINSLOT, THORNS_OF_AMBITION_5PC),
    // Reel's team Tune Break Boost only pays a Tune DMG dealer
    new EchoLoadout(HYVATIA_MAINSLOT, NEONLIGHT_LEAP_5PC),
    new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC),
  ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Fusion3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Liberation, Substat.Skill),
  }),
  rotation: ANNA_ROT_SUBDPS,
  sequences: AN_SEQUENCES,
  mode: MODE_CONCORD,
});

export const ANNA_RUPTURE_MDPS = new Loadout({
  id: 12133,
  resonator: ANNA_RESONATOR,
  weapons: [NIGHTMARES_DESIRE, COSMIC_RIPPLES, WHISPERS_OF_SIRENS, STRINGMASTER, AUGMENT, RADIANT_DAWN],
  echoes: new Echoes({
  sets: [
    new EchoLoadout(COLLAPSAR_BLADE_MAINSLOT, TRAILBLAZING_STAR_5PC),
    
  ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Fusion3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Liberation, Substat.Skill),
  }),
  rotation: ANNA_ROT_MDPS,
  sequences: AN_SEQUENCES,
  mode: MODE_RUPTURE,
});