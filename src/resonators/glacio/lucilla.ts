import { Stat, EnemyStat, Attribute, WeaponType, Type, Subtype, Cast, Node, Scaling, BuffTarget, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Debuff, Talent, Inherent, ResonanceMode, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { typeOverride, applied, onAction, runningAction, runningAnyOf, currentTeam, isActive, reduceCooldown, queue, queueQTE, applyCurrent, applyTeam, applyEnemy, isHeld, removeStackTeam, revokeCurrent, addGain, forte1, addStat, addEnemyStat, frozenStacks } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { DODGE, SWAP, ActionGroup, Action, Cooldown } from "../../engine/def/action.js";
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
import { timed } from "../timed.js";
import FRAMES from "../../../import/1109.json" with { type: "json" };

function lucillaAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Glacio, scaling: Scaling.Atk, ...def });
}

const CHAFES = { updateDebuffs: () => applyEnemy(GLACIO_CHAFE, 1) };
const CHAFE_FIELD = new ActionField("Lucilla: Glacio Chafe");
const CHAFE_WINDOW = new Buff({ field: CHAFE_FIELD });
const CHAFE_RUNGS: (Action | null)[] = GLACIO_CHAFE_ACTIONS.map((a) => a?.variant(a.label, { field: CHAFE_FIELD }) ??
  null);
const REMINISCENCE = new Buff({ name: "Lucilla: Reminiscence" });
const Intro = lucillaAction("Clip It", timed(FRAMES["1109601 AM_Skill_QTE"], { cast: Cast.Intro, lacks: REMINISCENCE,
  updateBuffs: () => applyCurrent(CHAFE_WINDOW, 1), bullets: [{ hit: 1, ...CHAFES }] }));
const HardCut = lucillaAction("Clip It: Hard Cut", { cast: Cast.Intro, qteFrames: 5,
  holds: REMINISCENCE, chainFrames: 52, totalFrames: 53, animPriority: { 52: 0 }, blocks: { swap: 52 },
    motionStop: [5, 51],
  bullets: [{ hitFrame: 27, mv: 14941, energy: 1209,
    concerto: 493, offtune: 6680, ...CHAFES }], updateBuffs: () => applyCurrent(CHAFE_WINDOW, 1)
});
const Outro = lucillaAction("Montage", { cast: Cast.Outro, totalFrames: 0,
  updateBuffs: () => {
    if (isHeld(MODE_CHAFE)) applyTeam(MONTAGE_CHAFE, 1);
    else queueQTE(MONTAGE_HANDOFF);
  }
});

const BA1 = lucillaAction("Snapshot 1", timed(FRAMES["1109001 AM_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded, lacks: REMINISCENCE }));
const MA = lucillaAction("Snapshot Plunge", timed(FRAMES["1109006 AM_AirAttack_End midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, endPosition: Position.Grounded }));
const DC = lucillaAction("Snapshot", timed(FRAMES["1109501 AM_Attack02_LimitDodge"], { cast: Cast.DodgeCounter }));

const SKILL_CD = new Cooldown({ frames: 60 * 16 });
const Compensate = lucillaAction("Compensate", { cast: Cast.Skill, lacks: REMINISCENCE, totalFrames: 60,
  castPriority: 5,
  cooldown: SKILL_CD, bullets: [
    { hitFrame: 16, mv: 1326, energy: 42, concerto: 69, offtune: 1334 },
    { hitFrame: 22, commitFrame: 16, mv: 1326, energy: 42, concerto: 69, offtune: 1334 },
    { hitFrame: 28, commitFrame: 16, mv: 1326, energy: 42, concerto: 69, offtune: 1334 },
    { hitFrame: 53, mv: 24907, energy: 931, concerto: 308, offtune: 4176, forte1: 25 },
  ], updateBuffs: () => reduceCooldown(SKILL_CD, 60 * 8)
});
const Spotlight = lucillaAction("Spotlight", { cast: Cast.Skill, input: Input.SkillHold, lacks: REMINISCENCE,
  totalFrames: 107, castPriority: 5, blocks: { swap: 101 }, cooldown: SKILL_CD, bullets: [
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
  ]
});
const BA2 = lucillaAction("Snapshot 2", timed(FRAMES["1109002 AM_Attack02"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA1, MA, Compensate,
  Spotlight] }));
const BA3 = lucillaAction("Snapshot 3 - Commendable", timed(FRAMES["1109005 AM_Attack03_End2"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA2, DC] }));

const Liberation = lucillaAction("Clear As Day", timed(FRAMES["1109401 AM_Burst01"], { cast: Cast.Liberation,
    minForte1: 150, lacks: REMINISCENCE, cooldown: 60 * 25, type: Type.Echo, castForte1: -150,
    updateDebuffs: () => addGain({ forte1: 150 }), updateBuffs: () => {
    applyCurrent(LIB_SELF_DMG, 1);
    applyCurrent(REMINISCENCE, 1);
    if (isHeld(MODE_CHAFE)) applyTeam(FILM_ROLL, 4); else applyTeam(ZOOM, 1);
  } }));

const UBA1 = lucillaAction("Tracing Forms 1", timed(FRAMES["1109101 AM_Attack_Sp01"],
  { cast: Cast.Basic, inputPriority: 1, castPosition: Position.Grounded, holds: REMINISCENCE, node: Node.Liberation }));
const UMA = lucillaAction("Tracing Forms Plunge", timed(FRAMES["1109104 AM_AirAttack_Sp_End midair"],
  { cast: Cast.Basic, inputPriority: 1, castPosition: Position.Midair, holds: REMINISCENCE,
  endPosition: Position.Grounded, node: Node.Liberation }));
const UBA2 = lucillaAction("Tracing Forms 2", timed(FRAMES["1109102 AM_Attack_Sp02"],
  { cast: Cast.Basic, inputPriority: 2, after: [UBA1, UMA], holds: REMINISCENCE, node: Node.Liberation }));
const UBA3 = lucillaAction("Tracing Forms 3", timed(FRAMES["1109103 AM_Attack_Sp03"],
    { cast: Cast.Basic, inputPriority: 2, after: [UBA2, HardCut], holds: REMINISCENCE, node: Node.Liberation,
    bullets: [{ hit: 1, updateDebuffs: () => {
        const photos = Math.min(3, Math.floor(forte1() / 50));
        for (let i = 0; i < photos; i++) queue((isHeld(MODE_CHAFE) ? OBLIVION_CHAFE : OBLIVION_ECHO)[i]!);
      } }] }));

const OBLIVION_ECHO = [1, 2, 3].map((n) => lucillaAction(`Oblivion ${n}`, { cast: Cast.Basic, input: Input.None,
  totalFrames: 0, castPriority: 2, node: Node.Forte, subcast: Cast.Echo, type: Type.Echo,
  bullets: [{ hitFrame: 0, mv: 28548, offtune: 9600 }], castForte1: -50 }));
const OBLIVION_CHAFE = [1, 2, 3].map((n) => lucillaAction(`Forte - Oblivion ${n} (Chafe)`, { totalFrames: 0,
  node: Node.Forte, type: Type.Basic, bullets: [{ hitFrame: 0, mv: 28548, offtune: 9600 }], castForte1: -50,
  ...CHAFES }));
const OBLIVIONS: ReadonlySet<Action> = new Set([...OBLIVION_ECHO, ...OBLIVION_CHAFE]);

const LettingGo = lucillaAction("Letting It Go", { cast: Cast.Basic, input: Input.Auto, inputPriority: 2, after: [UBA3],
  holds: REMINISCENCE, chainFrames: 61, totalFrames: 78, animPriority: { 0: 4 }, blocks: { swap: 90 },
    node: Node.Liberation,
  type: Type.Echo, bullets: [
    { hitFrame: 0, mv: 8481, energy: 34, concerto: 79, offtune: 3652 },
    { hitFrame: 12, commitFrame: 0, mv: 8481, energy: 34, concerto: 79, offtune: 3652 },
    { hitFrame: 24, commitFrame: 0, mv: 8481, energy: 34, concerto: 79, offtune: 3652 },
    { hitFrame: 54, mv: 59364, energy: 234, concerto: 2551, offtune: 25558 },
  ], updateBuffs: () => revokeCurrent(REMINISCENCE)
});

const MODE_ECHO = new ResonanceMode({ name: "Resonance Mode - Echo" });
const MODE_CHAFE = new ResonanceMode({
  name: "Resonance Mode - Glacio Chafe",
  updateDebuffs: () => { if (runningAction(Liberation) || runningAction(LettingGo)) typeOverride(Type.Basic); },
});

const SLOW_MOTION_TEAM = new Buff({
  name: "Inherent: Slow Motion (echo)",
  duration: 60 * 30,
  stats: [[Stat.DmgBonus, 25, Type.Echo]],
});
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

const ZOOM = new Buff({
  name: "Lucilla: Zoom", maxStacks: 4, duration: 60 * 30,
  applyStats: () => { if (isActive()) addStat(Stat.CritDmg, 10 * frozenStacks(), Type.Echo); },
});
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

const LC_INHERENT_2 = new Inherent({
  name: "Inherent: Remembrance",
  grants: [{ on: onAction(...OBLIVION_ECHO), buff: ZOOM, to: BuffTarget.Team }, { on: onAction(...OBLIVION_CHAFE),
    buff: FILM_ROLL, stacks: 2, to: BuffTarget.Team }],
});

const LIB_SELF_DMG = new Buff({
  name: "Lucilla: Clear As Day",
  duration: 60 * 10,
  applyStats: () => addStat(Stat.DmgBonus, 30, isHeld(MODE_CHAFE) ? Type.Basic : Type.Echo),
});

const MONTAGE_HANDOFF = new Buff({
  name: "Lucilla: Outro (echo)",
  duration: 60 * 14,
  stats: [[Stat.Amp, 50, Type.Echo]],
  lostOnSwap: true,
});

const MONTAGE_CHAFE = new Buff({
  name: "Lucilla: Outro (chafe)",
  duration: 60 * 30,
  stats: [[Stat.Amp, 60, Subtype.GlacioChafe]],
});

const LUCILLA_TALENTS = new Talent({
  name: "Lucilla: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.CritRate, 8]],
});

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
    UBA1, UBA1.swapIn(), UMA, UMA.swapIn(), UBA2, UBA3, LettingGo],
  maxEnergy: 0,
  maxForte1: 150,

  stats: [[Stat.BaseHp, 12237.5], [Stat.BaseAtk, 375], [Stat.BaseDef, 1197.7756]],
});
OWN_CHAFE_RUNGS.set(LUCILLA_RESONATOR, CHAFE_RUNGS);

const DISTANT_NOON = new Buff({
  name: "Lucilla S1: Distant Noon",
  duration: 60 * 10,
  stats: [[Stat.CritRate, 20]],
});
const LC_S1 = new Sequence({
  name: "Lucilla S1: Distant Noon",
  grants: [{ on: onAction(Spotlight), buff: DISTANT_NOON }],
});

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

const LC_S3 = new Sequence({
  name: "Lucilla S3: Days Fade Unheard",
  applyStats: () => { if (runningAction(LettingGo)) addStat(Stat.MulMv, 100); },
});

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

const LC_S5 = new Sequence({
  name: "Lucilla S5: Time is Like a Stream",
  applyStats: () => {
    if (runningAnyOf(OBLIVIONS)) addStat(Stat.MulMv, 50);
  },
});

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

const UBA123 = new ActionGroup([UBA1, UBA2, UBA3]);

const LC_ROTATION = new Rotation([
  Intro, Spotlight, Liberation,
  UBA123, LettingGo, BELL_BORNE_GEOCHELONE.insta(), HERON.insta(), FALLACY, GLOMMOTH, Outro,

  START_LAST, BA1, Spotlight, SWAP,

  Intro.inLastSlot(),
  BELL_BORNE_GEOCHELONE.insta(), HERON.insta(DODGE), FALLACY, GLOMMOTH,
  Liberation, UBA123, LettingGo, BA1,
  Spotlight,
  Outro,
]);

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
