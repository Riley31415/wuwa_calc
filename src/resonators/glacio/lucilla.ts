import { Stat, EnemyStat, Attribute, WeaponType, Type, Subtype, Genre, Node, Scaling, BuffTarget, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Debuff, Talent, Inherent, ResonanceMode, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { typeOverride, applied, onAction, runningAction, runningAnyOf, currentTeam, isActive, reduceCooldown, queue, queueQTE, applyCurrent, applyTeam, applyEnemy, isHeld, removeStackTeam, revokeCurrent, addGain, forte1, addStat, addEnemyStat, frozenStacks } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { SWAP, ActionGroup, Action, Cooldown, SUCCESSFUL_DODGE } from "../../engine/def/action.js";
import { START_LAST } from "../../engine/def/markers.js";
import { ActionField } from "../../engine/def/field.js";
import { GLACIO_CHAFE, GLACIO_CHAFE_ACTIONS, OWN_CHAFE_RUNGS } from "../../engine/def/status.js";
import { FREEZE_FRAME, STRINGMASTER, LETHEAN_ELEGY } from "../../weapons/rectifier.js";
import { NEW_STD_RECTIFIER, COSMIC_RIPPLES } from "../../weapons/standard.js";
import { AUGMENT, RADIANT_DAWN } from "../../weapons/battlepass.js";
import { BELL_BORNE_GEOCHELONE_MAINSLOT, HERON_MAINSLOT, MOONLIT_CLOUDS_2PC, MOONLIT_CLOUDS_5PC, REJUV_2PC, BELL_BORNE_GEOCHELONE, HERON, FALLACY, FALLACY_MAINSLOT } from "../../echoes/jinzhou.js";
import { DREAM_OF_THE_LOST_3PC, LAW_OF_HARMONY_3PC } from "../../echoes/septimont.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { GLOMMOTH_MAINSLOT, QUIET_SNOWFALL_2PC, QUIET_SNOWFALL_5PC, GLOMMOTH } from "../../echoes/lahairoi.js";

/* ----------------------------------------------------------------------------------- actions */

function lucillaAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Glacio, scaling: Scaling.Atk, ...def });
}

// energy/concerto/offtune all come off nanoka's own per-hit Damage Data (energy/Elemental DMG
// columns straight off each named hit, offtune off its Weakness Break DMG column), not the
// migrated sheet — that sheet predates offtune entirely and undercounted several figures
// outright. Liberation costs no Resonance Energy at all (maxEnergy: 0 below), so no energy field.
// Clip It and Oblivion (Chafe) each inflict a stack of Glacio Chafe
const CHAFES = { updateDebuffs: () => applyEnemy(GLACIO_CHAFE, 1) };
/** The Glacio Chafe hits of her own visit, filed under one field her Intro opens (Hiyuki's Glacio
 *  Bite does the same): the shared rungs, somewhere of hers to sit in the table. */
const CHAFE_FIELD = new ActionField("Lucilla: Glacio Chafe");
const CHAFE_WINDOW = new Buff({ field: CHAFE_FIELD });
const CHAFE_RUNGS: (Action | null)[] = GLACIO_CHAFE_ACTIONS.map((a) => a?.variant(a.name, { field: CHAFE_FIELD }) ??
  null);
/** Reminiscence: entered by Clear As Day, ended by Letting It Go — the stance Tracing Forms,
 *  Letting It Go and Clip It: Hard Cut are cast from. */
const REMINISCENCE = new Buff({ name: "Lucilla: Reminiscence" });
// Reminiscence replaces her Intro, Basic Attack and Dodge Counter (its plunge stands in for its own,
// see swapInAir) and bars her Resonance Skill and Liberation
const Intro = lucillaAction("Intro - Clip It", { input: Input.Intro, lacks: REMINISCENCE,
  endPosition: Position.Grounded, animFrames: 81, blocks: { swap: 82 }, animPriority: { 42: 4 }, castPriority: 11,
    motionStop: [6, 79],
   node: Node.Intro, genre: Genre.Intro, type: Type.Intro, bullets: [{ hitFrame: 38, mv: 9742, energy: 1175,
     concerto: 413, offtune: 5600, forte1: 100, ...CHAFES }], updateBuffs: () => applyCurrent(CHAFE_WINDOW, 1),
});
/** Clip It's Reminiscence form: its own hit and Chafe stack, no Trace (only Clip It restores any). */
const HardCut = lucillaAction("Intro - Clip It: Hard Cut", { endPosition: Position.Grounded, qteFrames: 5,
  input: Input.Intro, holds: REMINISCENCE, animFrames: 52, blocks: { swap: 52 }, castPriority: 11, motionStop: [5, 51],
    node: Node.Intro, genre: Genre.Intro, type: Type.Intro, bullets: [{ hitFrame: 27, mv: 14941, energy: 1209,
    concerto: 493, offtune: 6680, ...CHAFES }], updateBuffs: () => applyCurrent(CHAFE_WINDOW, 1),
});
// mutually exclusive: Echo hands off MONTAGE_HANDOFF, Chafe grants MONTAGE_CHAFE team-wide
const Outro = lucillaAction("Outro - Montage", {
  animFrames: 0,
  genre: Genre.Outro, input: Input.SwapOut, minConcerto: 10000, castConcerto: -10000,
  updateBuffs: () => {
    if (isHeld(MODE_CHAFE)) applyTeam(MONTAGE_CHAFE, 1);
    else queueQTE(MONTAGE_HANDOFF);
  }
});

// normal attacks: Basic 1/2, Basic 3 (Focus Ring, always assumed Perfect/Commendable)
const BA1 = lucillaAction("Basic - Snapshot 1", { input: Input.Basic, castPosition: Position.Grounded,
  lacks: REMINISCENCE, animFrames: 30, castPriority: 2, node: Node.Normal, genre: Genre.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 14, mv: 5929, energy: 107, concerto: 171, offtune: 3408 }]});
const MA = lucillaAction("Mid-air - Snapshot Plunge", { input: Input.Basic, castPosition: Position.Midair,
  endPosition: Position.Grounded, castPriority: 6, node: Node.Normal, genre: Genre.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 0, mv: 8629, energy: 155, concerto: 366, offtune: 4960 }] });
const DC = lucillaAction("Dodge Counter - Snapshot", { inputPriority: 10, input: Input.Basic, after: [SUCCESSFUL_DODGE],
  animFrames: 32,
  animPriority: { 0: 2 }, castPriority: 8, node: Node.Normal, genre: Genre.DodgeCounter, type: Type.Basic, bullets: [
    { hitFrame: 14, mv: 6783, energy: 122, concerto: 288, offtune: 3899 },
    { hitFrame: 24, mv: 8290, energy: 149, concerto: 352, offtune: 4766 },
  ] });

// Phantom Frame (the pull-in dash, held to deploy Focus Ring) into either Compensate (cursor
// outside Perfect Focus) or Spotlight (cursor within it); the rotation below only places
// Spotlight, Compensate exported for completeness.
// an unheld on-field press casts Compensate directly, so both draw on the one 16s cooldown
const SKILL_CD = new Cooldown({ frames: 60 * 16 });
// also reduces the Resonance Skill's own cooldown by 8s
const Compensate = lucillaAction("Skill - Compensate", { input: Input.Skill, lacks: REMINISCENCE,
  animFrames: 60, castPriority: 5, cooldown: SKILL_CD,
  node: Node.Skill, genre: Genre.Skill, type: Type.Skill, bullets: [
    { hitFrame: 16, mv: 1326, energy: 42, concerto: 69, offtune: 1334 },
    { hitFrame: 22, commitFrame: 16, mv: 1326, energy: 42, concerto: 69, offtune: 1334 },
    { hitFrame: 28, commitFrame: 16, mv: 1326, energy: 42, concerto: 69, offtune: 1334 },
    { hitFrame: 53, mv: 24907, energy: 931, concerto: 308, offtune: 4176, forte1: 25 },
  ],
  updateBuffs: () => reduceCooldown(SKILL_CD, 60 * 8),
});
// Spotlight lays a Chafe stack too, but only in Glacio Chafe mode, on the big shot (wuwalab's frame 101)
const Spotlight = lucillaAction("Skill - Spotlight", { input: Input.SkillHold, lacks: REMINISCENCE,
  animFrames: 107, castPriority: 5, blocks: { swap: 101 }, cooldown: SKILL_CD, node: Node.Skill, genre: Genre.Skill,
    type: Type.Skill, bullets: [
    { hitFrame: 16, mv: 1326, energy: 42, concerto: 69, offtune: 1334 },
    { hitFrame: 22, commitFrame: 16, mv: 1326, energy: 42, concerto: 69, offtune: 1334 },
    { hitFrame: 28, commitFrame: 16, mv: 1326, energy: 42, concerto: 69, offtune: 1334 },
    { hitFrame: 57, mv: 8235, energy: 419, concerto: 102, offtune: 1381 },
    { hitFrame: 70, mv: 8235, energy: 419, concerto: 102, offtune: 1381 },
    { hitFrame: 101, mv: 27448, energy: 1394, concerto: 2340, offtune: 4602, forte1: 50,
      updateDebuffs: () => {
        if (isHeld(MODE_CHAFE)) applyEnemy(GLACIO_CHAFE, 1);
      } },
    { hitFrame: 143, commitFrame: 101, mv: 10980, energy: 558, concerto: 136, offtune: 1841 },
  ],
});
// the plunge, Compensate and Spotlight each lead into Basic 2; the dodge counter into Basic 3
const BA2 = lucillaAction("Basic - Snapshot 2", { input: Input.Basic, inputPriority: 1, after: [BA1, MA, Compensate,
  Spotlight], animFrames: 32, castPriority: 2, node: Node.Normal, genre: Genre.Basic, type: Type.Basic, bullets: [
    { hitFrame: 14, mv: 2689, energy: 49, concerto: 78, offtune: 1546 },
    { hitFrame: 24, mv: 4034, energy: 73, concerto: 116, offtune: 2319 },
  ]});
const BA3 = lucillaAction("Basic - Snapshot 3 - Commendable", { input: Input.Basic, inputPriority: 1, after: [BA2, DC],
  animFrames: 106, castPriority: 3, node: Node.Normal, genre: Genre.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 50, mv: 23527, energy: 423, concerto: 677, offtune: 13524, forte1: 50 }]});

// Echo Skill DMG under Echo mode; Chafe mode's own typeOverride makes it Basic Attack DMG instead
// (see MODE_CHAFE) — one action, not one per mode
const Liberation = lucillaAction("Liberation - Clear As Day", { input: Input.Liberation, minForte1: 150,
  lacks: REMINISCENCE,
  animFrames: 266, castPriority: 10, timestop: [3, 266], motionStop: [3, 266], cooldown: 60 * 25,
  node: Node.Liberation, genre: Genre.Liberation, type: Type.Echo,
    bullets: [{ hitFrame: 204, mv: 14274, offtune: 38400 }], castForte1: -150,
  updateDebuffs: () => addGain({ forte1: 150 }),
  updateBuffs: () => {
    applyCurrent(LIB_SELF_DMG, 1);
    applyCurrent(REMINISCENCE, 1);
    if (isHeld(MODE_CHAFE)) applyTeam(FILM_ROLL, 4); else applyTeam(ZOOM, 1);
  },
});

// Reminiscence: Basic Attack - Tracing Forms (unconditionally Basic Attack DMG) and Letting It Go
// (mode-typed). Stage 3 itself triggers Oblivion once per Photo actually banked (forte1, max 3).
const UBA1 = lucillaAction("Basic - Tracing Forms 1", { input: Input.Basic, inputPriority: 1,
  castPosition: Position.Grounded, holds: REMINISCENCE, animFrames: 27, castPriority: 2, node: Node.Liberation,
  genre: Genre.Basic, type: Type.Basic, bullets: [
    { hitFrame: 8, mv: 3064, energy: 43, concerto: 83, offtune: 1370 },
    { hitFrame: 19, mv: 4595, energy: 65, concerto: 124, offtune: 2055 },
  ]});
const UBA2 = lucillaAction("Basic - Tracing Forms 2", { input: Input.Basic, inputPriority: 2, after: [UBA1],
  holds: REMINISCENCE, animFrames: 54, castPriority: 2, node: Node.Liberation, genre: Genre.Basic, type: Type.Basic,
  bullets: [
    { hitFrame: 10, mv: 5977, energy: 84, concerto: 161, offtune: 2672 },
    { hitFrame: 31, mv: 8965, energy: 126, concerto: 241, offtune: 4008 },
  ]});
// Hard Cut leads into Stage 3 too
const UBA3 = lucillaAction("Basic - Tracing Forms 3", {
  input: Input.Basic, inputPriority: 2, after: [UBA2, HardCut], holds: REMINISCENCE, animFrames: 142, castPriority: 2,
  node: Node.Liberation, genre: Genre.Basic, type: Type.Basic, bullets: [
    { hitFrame: 34, mv: 5212, energy: 73, concerto: 140, offtune: 2330,
      // on Stage 3's hit
      updateDebuffs: () => {
        const photos = Math.min(3, Math.floor(forte1() / 50));
        for (let i = 0; i < photos; i++) queue((isHeld(MODE_CHAFE) ? OBLIVION_CHAFE : OBLIVION_ECHO)[i]!);
      } },
    { hitFrame: 46, mv: 5212, energy: 73, concerto: 140, offtune: 2330 },
    { hitFrame: 58, mv: 5212, energy: 73, concerto: 140, offtune: 2330 },
    { hitFrame: 70, mv: 5212, energy: 73, concerto: 140, offtune: 2330 },
    { hitFrame: 82, mv: 5212, energy: 73, concerto: 140, offtune: 2330 },
    { hitFrame: 94, mv: 5212, energy: 73, concerto: 140, offtune: 2330 },
    { hitFrame: 106, mv: 5212, energy: 73, concerto: 140, offtune: 2330 },
    { hitFrame: 118, mv: 5212, energy: 73, concerto: 140, offtune: 2330 },
  ],
});

/** Spends a banked Photo for an extra hit — queued by Stage 3 itself. Under Echo mode this is
 *  Echo Skill DMG and a real Echo cast; under Chafe mode it's Basic Attack DMG and inflicts 1
 *  stack of Glacio Chafe. No Energy/Concerto Regen on the page — a real 0. Still two actions,
 *  unlike the Liberation and Letting It Go below: the modes differ in *cast* here too (Echo mode's
 *  is a real Echo cast, what "on Echo cast" watchers fire on; Chafe mode's is no cast at all), and
 *  typeOverride only assigns a damage type. One per Photo, Oblivion 1-3: "Each cast of Oblivion is
 *  considered as casting a different Echo Skill", so each is its own echo name (record.ts's `echoName()`). */
const OBLIVION_ECHO = [1, 2, 3].map((n) => lucillaAction(`Forte Echo - Oblivion ${n}`, { animFrames: 0,
  castPriority: 2, node: Node.Forte, genre: Genre.Basic, subgenre: Genre.Echo, type: Type.Echo,
  bullets: [{ hitFrame: 0, mv: 28548, offtune: 9600 }], castForte1: -50 }));
const OBLIVION_CHAFE = [1, 2, 3].map((n) => lucillaAction(`Forte - Oblivion ${n} (Chafe)`, { animFrames: 0,
  node: Node.Forte, type: Type.Basic, bullets: [{ hitFrame: 0, mv: 28548, offtune: 9600 }], castForte1: -50,
  ...CHAFES }));
/** Every Oblivion, either mode. */
const OBLIVIONS: ReadonlySet<Action> = new Set([...OBLIVION_ECHO, ...OBLIVION_CHAFE]);

// concerto is 7.88 off its own 3 Damage Data hits, plus a separate flat +20 the page states
// Letting It Go "additionally restores" — both folded into the one number below.
// Echo Skill DMG, retagged Basic Attack DMG by Chafe mode the same way the Liberation is
// performed out of Tracing Forms Stage 3, released or finished
const LettingGo = lucillaAction("Basic - Letting It Go", { input: Input.Auto, inputPriority: 2, after: [UBA3],
  holds: REMINISCENCE, animFrames: 77, animPriority: { 0: 4 }, castPriority: 2, blocks: { swap: 90 },
    node: Node.Liberation,
  genre: Genre.Basic, type: Type.Echo, bullets: [
    { hitFrame: 0, mv: 8481, energy: 34, concerto: 79, offtune: 3652 },
    { hitFrame: 12, commitFrame: 0, mv: 8481, energy: 34, concerto: 79, offtune: 3652 },
    { hitFrame: 24, commitFrame: 0, mv: 8481, energy: 34, concerto: 79, offtune: 3652 },
    { hitFrame: 54, mv: 59364, energy: 234, concerto: 2551, offtune: 25558 },
  ], // casting it ends Reminiscence
  updateBuffs: () => revokeCurrent(REMINISCENCE),
 });

/* ------------------------------------------------------------------------------------ buffs */

/** A loadout equips exactly one. Neither carries its own stat line — both are pure markers other
 *  pieces read via `isHeld(MODE_ECHO)`, same as checking a sequence Gear. */
const MODE_ECHO = new ResonanceMode({ name: "Resonance Mode - Echo" });
/** Chafe mode is also what makes Clear As Day and Letting It Go Basic Attack DMG rather than Echo
 *  Skill DMG — assigned through typeOverride, the first phase of the hit, so every scoped stat
 *  and hit-side isType() check sees Basic. */
const MODE_CHAFE = new ResonanceMode({
  name: "Resonance Mode - Glacio Chafe",
  // the retag has to land in the hit's first phase, before anything there reads the type
  updateDebuffs: () => { if (runningAction(Liberation) || runningAction(LettingGo)) typeOverride(Type.Basic); },
});

/** Slow Motion (Inherent Skill): while casting Spotlight, Echo mode grants the whole team +25%
 *  Echo Skill DMG Bonus for 30s — permanent uptime. Team-wide since it lands on whoever's own
 *  turn it currently is, not just Lucilla's own. */
const SLOW_MOTION_TEAM = new Buff({
  name: "Inherent: Slow Motion (echo)",
  duration: 60 * 30,
  stats: [[Stat.DmgBonus, 25, Type.Echo]],
});
/** Chafe-mode payout: -8% Glacio RES on the target for 30s — a genuine enemy debuff, permanent
 *  uptime once granted. */
const SLOW_MOTION_CHAFE = new Debuff({
  name: "Inherent: Slow Motion (chafe)",
  duration: 60 * 30,
  applyStats: () => addEnemyStat(EnemyStat.ResReduce, 8, Attribute.Glacio),
});
const LC_INHERENT_1 = new Inherent({
  name: "Inherent: Slow Motion",
  updateBuffs: () => {
    if (!runningAction(Spotlight)) return;
    if (isHeld(MODE_ECHO)) applyTeam(SLOW_MOTION_TEAM, 1);
    else if (isHeld(MODE_CHAFE)) applyEnemy(SLOW_MOTION_CHAFE, 1);
  },
});

/** Déjà Vu (Forte Circuit, base kit): Liberation grants 1 stack of Zoom under Echo mode, or 4
 *  stacks of Film Roll under Chafe (see LUCILLA_RESONATOR's own updateBuffs() for the Echo half, LC_INHERENT_2
 *  for the Chafe half). Zoom is team-wide (lands on whichever teammate is attacking); Film Roll
 *  is hers alone. */
const ZOOM = new Buff({
  name: "Lucilla: Zoom", maxStacks: 4, duration: 60 * 30,
  applyStats: () => { if (isActive()) addStat(Stat.CritDmg, 10 * frozenStacks(), Type.Echo); },
});
/** Any *other* active resonator inflicting Glacio Chafe spends a stack of this
 *  Her own casts never trigger it. Cap 10;
 *
 *  Held team-wide, so it ticks on whoever is acting; `currentTeam().slot` is that actor. This runs
 *  in updateDebuffs, where the acting kit's own inflictions have already landed (its gear comes
 *  before team gear in the phase) and its own stacks still reach everything reading `applied()`. */
const FILM_ROLL: Buff = new Buff({
  name: "Lucilla: Film Roll", maxStacks: 10, duration: 60 * 30,
  updateDebuffs: () => {
    if (!isActive() || currentTeam().slot.resonator === LUCILLA_RESONATOR) return;
    const n = Math.min(applied(GLACIO_CHAFE), frozenStacks());
    if (n <= 0) return;
    removeStackTeam(FILM_ROLL, 1);
    applyEnemy(GLACIO_CHAFE, 2);
  },
});

/** Remembrance (Inherent Skill): each Photo consumed (each Oblivion cast) grants 1 Zoom under
 *  Echo mode or 2 Film Roll under Chafe — on top of Déjà Vu's own flat Liberation grant. */
const LC_INHERENT_2 = new Inherent({
  name: "Inherent: Remembrance",
  grants: [{ on: onAction(...OBLIVION_ECHO), buff: ZOOM, to: BuffTarget.Team }, { on: onAction(...OBLIVION_CHAFE),
    buff: FILM_ROLL, stacks: 2, to: BuffTarget.Team }],
});

/** Clear As Day's own cast: +30% Basic Attack/Echo Skill DMG Bonus (Chafe/Echo), 10s. */
const LIB_SELF_DMG = new Buff({
  name: "Lucilla: Clear As Day",
  duration: 60 * 10,
  applyStats: () => addStat(Stat.DmgBonus, 30, isHeld(MODE_CHAFE) ? Type.Basic : Type.Echo),
});

/** Montage (Outro Skill), Echo mode: the incoming resonator gets +50% Echo Skill DMG
 *  Amplification for 14s. */
const MONTAGE_HANDOFF = new Buff({
  name: "Lucilla: Outro (echo)",
  duration: 60 * 14,
  stats: [[Stat.Amp, 50, Type.Echo]],
  lostOnSwap: true,
});

/** Montage, Chafe mode: +60% Glacio Chafe DMG Amplification for 30s to whoever's active,
 *  team-wide rather than a handoff — permanent uptime once granted. Scoped to
 *  `Subtype.GlacioChafe`, the one amplification a dot hit reads (damage.ts). */
const MONTAGE_CHAFE = new Buff({
  name: "Lucilla: Outro (chafe)",
  duration: 60 * 30,
  stats: [[Stat.Amp, 60, Subtype.GlacioChafe]],
});

// stat-tree bonus alone, its own piece of gear so it's independently identifiable from her kit
const LUCILLA_TALENTS = new Talent({
  name: "Lucilla: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.CritRate, 8]],
});

// Perfect Focus (Basic 3, Spotlight) is assumed always hit, as the kit page's "perfect" rows are
const LUCILLA_RESONATOR = new Resonator({
  id: 1109,
  body: Body.FemaleXL,
  release: 3.45,
  name: "Lucilla",
  talent: LUCILLA_TALENTS,
  inherent1: LC_INHERENT_1,
  inherent2: LC_INHERENT_2,
  element: Attribute.Glacio,
  weapon: WeaponType.Rectifier,
  color: "#4f74c2",
  actions: [Intro, HardCut, Outro, BA1, BA1.swapIn(), BA2, BA3, MA, MA.swapIn(), DC, Compensate, Spotlight, Liberation,
    UBA1, UBA1.swapIn(), UBA2, UBA3, LettingGo],
  maxEnergy: 0,
  maxForte1: 150,

  stats: [[Stat.BaseHp, 12237.5], [Stat.BaseAtk, 375], [Stat.BaseDef, 1197.7756]],
});
OWN_CHAFE_RUNGS.set(LUCILLA_RESONATOR, CHAFE_RUNGS);

// the kit page's own line, both modes: a held Phantom Frame -> Spotlight opener, Liberation into
// Reminiscence, the Tracing Forms combo (Stage 3 auto-queues its own Oblivion/Letting It Go
// hits) closes it out. The mode held decides the typing (and which Oblivion Stage 3 queues), not
// the rotation. She's never the team's own lead, so this covers both opener and loop.

/* --------------------------------------------------------------------------------- sequences */

/** S1: +20% Crit. Rate for 10s off Spotlight — a short self buff, so it is gone by her next visit
 *  (CLAUDE.md's own window rule). Its Perfect Focus auto-fill only saves the aim her rows already
 *  assume, and the interrupt immunity is no stat. */
const DISTANT_NOON = new Buff({
  name: "Lucilla S1: Distant Noon",
  duration: 60 * 10,
  stats: [[Stat.CritRate, 20]],
});
const LC_S1 = new Sequence({
  name: "Lucilla S1: Distant Noon",
  grants: [{ on: onAction(Spotlight), buff: DISTANT_NOON }],
});

/** S2, off Clear As Day and branching on the mode she is committed to: Chafe amplifies every
 *  Glacio Chafe around the active resonator by 80% (`Subtype.GlacioChafe`, the one amp a dot hit
 *  reads), Echo hands the team +40% Echo Skill DMG Bonus. Both stand for the whole of Reminiscence
 *  and 30s past it, so both are permanent — and one team buff each, since a teammate holds neither
 *  her mode nor this node to branch on. */
const SLUMBERING_CHAFE = new Buff({
  name: "Lucilla S2: Slumbering Moonlight (chafe)",
  stats: [[Stat.Amp, 80, Subtype.GlacioChafe]],
});
const SLUMBERING_ECHO = new Buff({
  name: "Lucilla S2: Slumbering Moonlight (echo)",
  stats: [[Stat.DmgBonus, 40, Type.Echo]],
});
const LC_S2 = new Sequence({
  name: "Lucilla S2: Slumbering Moonlight",
  updateBuffs: () => {
    if (!runningAction(Liberation)) return;
    applyTeam(isHeld(MODE_CHAFE) ? SLUMBERING_CHAFE : SLUMBERING_ECHO, 1);
  },
});

/** S3: +100% DMG Multiplier on Letting It Go. */
const LC_S3 = new Sequence({
  name: "Lucilla S3: Days Fade Unheard",
  applyStats: () => { if (runningAction(LettingGo)) addStat(Stat.MulMv, 100); },
});

/** S4: +10% ATK a stack off each Oblivion, up to 3 — 6s, so the three Photos Stage 3 spends and
 *  the Letting It Go behind them are the whole of it. The damage reduction is out of scope. */
const PAST_FADES = new Buff({
  name: "Lucilla S4: The Past Fades Into Silence", maxStacks: 3, duration: 60 * 6,
  stats: [[Stat.BonusAtk, 10]], perStack: true,
});
const LC_S4 = new Sequence({
  name: "Lucilla S4: The Past Fades Into Silence",
  updateBuffs: () => {
    if (runningAnyOf(OBLIVIONS)) applyCurrent(PAST_FADES, 1);
  },
});

/** S5: +50% DMG Multiplier on Oblivion, either form. */
const LC_S5 = new Sequence({
  name: "Lucilla S5: Time is Like a Stream",
  applyStats: () => {
    if (runningAnyOf(OBLIVIONS)) addStat(Stat.MulMv, 50);
  },
});

/** S6: a Remembrance stack per Photo spent, up to 3, each +200% DMG on Letting It Go — which then
 *  spends the lot, so the count it pays on is whatever the Oblivions ahead of it banked. Its
 *  Longing half only refills Trace out of combat. */
const REMEMBRANCE_S6 = new Buff({
  name: "Lucilla S6: Remembrance", maxStacks: 3,
  applyStats: () => { if (runningAction(LettingGo)) addStat(Stat.DmgBonus, 200 * frozenStacks()); },
  afterAction: () => { if (runningAction(LettingGo)) revokeCurrent(REMEMBRANCE_S6); },
});
const LC_S6 = new Sequence({
  name: "Lucilla S6: Gazing In the Mist of Time",
  updateBuffs: () => {
    if (runningAnyOf(OBLIVIONS)) applyCurrent(REMEMBRANCE_S6, 1);
  },
});

const LC_SEQUENCES = [LC_S1, LC_S2, LC_S3, LC_S4, LC_S5, LC_S6];

const UBA123 = new ActionGroup("Basic - Tracing Forms 123", [UBA1, UBA2, UBA3]);

const LC_ROTATION = new Rotation([
  Intro, Spotlight, Liberation,
  UBA123, LettingGo, BELL_BORNE_GEOCHELONE.insta(), HERON.insta(), FALLACY, GLOMMOTH, Outro,

  START_LAST, BA1, Spotlight, SWAP,

  Intro.inLastSlot(),
  BELL_BORNE_GEOCHELONE.insta(), HERON.instaDash(), FALLACY, GLOMMOTH,
  Liberation, UBA123, LettingGo, BA1,
  Spotlight,
  Outro,
]);

/* ----------------------------------------------------------------------------------- loadout */

// her real 43311 build: resonator + talents + both Inherent Skills, weapon, mainslot echo,
// sonata pieces, mainstat/substat, Resonance Mode (Echo). Freeze Frame, her own signature.
// every echo choice, shared by both her Echo and Chafe mode loadouts — automatically iterated
// (see gear.ts's own EchoLoadout)
const LC_ECHOES = [
  new EchoLoadout(BELL_BORNE_GEOCHELONE_MAINSLOT, DREAM_OF_THE_LOST_3PC, MOONLIT_CLOUDS_2PC),
  new EchoLoadout(HERON_MAINSLOT, DREAM_OF_THE_LOST_3PC, MOONLIT_CLOUDS_2PC),
  new EchoLoadout(FALLACY_MAINSLOT, DREAM_OF_THE_LOST_3PC, REJUV_2PC),

  new EchoLoadout(BELL_BORNE_GEOCHELONE_MAINSLOT, LAW_OF_HARMONY_3PC, MOONLIT_CLOUDS_2PC),
  new EchoLoadout(FALLACY_MAINSLOT, LAW_OF_HARMONY_3PC, REJUV_2PC),

  new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC),
  new EchoLoadout(BELL_BORNE_GEOCHELONE_MAINSLOT, MOONLIT_CLOUDS_5PC),
];

const LC_ECHOES_CHAFE = [
  new EchoLoadout(GLOMMOTH_MAINSLOT, DREAM_OF_THE_LOST_3PC, QUIET_SNOWFALL_2PC),
  new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC),
  new EchoLoadout(GLOMMOTH_MAINSLOT, QUIET_SNOWFALL_5PC),
];

export const LUCILLA = new Loadout({
  id: 11091,
  resonator: LUCILLA_RESONATOR,
  weapons: [FREEZE_FRAME, COSMIC_RIPPLES, NEW_STD_RECTIFIER, STRINGMASTER, LETHEAN_ELEGY, AUGMENT, RADIANT_DAWN],
  echoes: new Echoes({
    sets: LC_ECHOES,
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Glacio3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Skill),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.FlatAtk, Substat.Basic,
      Substat.Skill, Substat.Liberation),
  }),
  rotation: LC_ROTATION,
  sequences: LC_SEQUENCES,
  mode: MODE_ECHO,
});

// same weapons/mainstat/substat/echo choices and rotation, the other Resonance Mode
export const LUCILLA_CHAFE = new Loadout({
  id: 11092,
  resonator: LUCILLA_RESONATOR,
  weapons: [FREEZE_FRAME, COSMIC_RIPPLES, NEW_STD_RECTIFIER, STRINGMASTER, AUGMENT, RADIANT_DAWN],
  echoes: new Echoes({
    sets: LC_ECHOES_CHAFE,
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Glacio3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Skill),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Skill, Substat.Liberation),
  }),
  rotation: LC_ROTATION,
  sequences: LC_SEQUENCES,
  mode: MODE_CHAFE,
});
