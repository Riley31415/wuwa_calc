import { Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, BuffTarget, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence, matrix } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { currentCast, onAction, runningAction, casting, currentMember, currentTeam, isActive, onCast, runningAnyOf, triggeredAction, runningBullet, queue, queueQTE, queueOn, queueOnBehindNext, cancelHits, applyCurrent, applyEnemy, stacksOf, revokeCurrent, isHeld, setStacksSelf, asSource, lostOnSwap, addBuff, addForte1, addStat, frozenStacks } from "../../engine/hooks/context.js";
import type { TeamMember } from "../../engine/state/member.js";
import { Rotation } from "../../engine/def/rotation.js";
import { DODGE, ActionGroup, Action, waitFor, DEFAULT_DODGE } from "../../engine/def/action.js";
import { SWAPIN } from "../../engine/def/markers.js";
import { DODGE_LACKS } from "../../engine/def/dodge.js";
import { CLASS_TUNE_BREAK, breakWhen } from "../../engine/def/tunebreak.js";
import { LETHEAN_ELEGY, STRINGMASTER } from "../../weapons/rectifier.js";
import { COSMIC_RIPPLES } from "../../weapons/standard.js";
import { DREAM_OF_THE_LOST_3PC } from "../../echoes/septimont.js";
import { NM_HECATE_MAINSLOT, NM_HECATE } from "../../echoes/rinascita.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { HAVOC_ECLIPSE_2PC } from "../../echoes/jinzhou.js";
import { EchoRecord } from "../../echoes/record.js";
import { timedAs } from "../timed.js";
import FRAMES from "../../../import/1608.json" with { type: "json" };

const timed = timedAs({ forte3: null });

function phroAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Havoc, scaling: Scaling.Atk, ...def });
}

const REINCARNATE = new Buff({ name: "Phrolova: Reincarnate" });
const RESOLVING_CHORD = new Buff({ name: "Phrolova: Resolving Chord" });

const CURTAIN_CALL_READY = new Buff({ name: "Phrolova: Curtain Call Ready" });
const CURTAIN_CALL_OPEN = new Buff({ /* name: "Phrolova: Curtain Call Open" */ });
const NOTE_LEFT = [new Buff({ /* name: "Phrolova: Strings Leftmost" */ }),
  new Buff({ /* name: "Phrolova: Winds Leftmost" */ }), new Buff({ /* name: "Phrolova: Cadenza Leftmost" */ })];
function syncNotes(m: TeamMember): void {
  const note = m.stacksOf(NOTES) & 3;
  NOTE_LEFT.forEach((b, i) => { if (!!m.stacksOf(b) !== (note === i + 1)) m.setStacks(b, note === i + 1 ? 1 : 0); });
}
function syncCurtainCall(m: TeamMember): void {
  const open = !!m.stacksOf(MAESTRO) || !!m.stacksOf(CURTAIN_CALL_READY);
  if (!!m.stacksOf(CURTAIN_CALL_OPEN) !== open) m.setStacks(CURTAIN_CALL_OPEN, open ? 1 : 0);
}

export const MAESTRO = new Buff({
  name: "Phrolova: Maestro",
  stats: [[Stat.BonusAtk, 120]],
  tick: { every: 240, fire: () => consumeNotes(1) },
  updateBuffs: () => { if (!triggeredAction() && endsMaestro(currentCast())) endMaestro(); },
  updateGlobal: () => {
    if (!casting(Cast.Echo) || !isActive()) return;
    const word = her().stacksOf(NOTES);
    if (!((word >> 12) & 15) || !ECHOES_SENT.claim()) return;
    her().setStacks(NOTES, word - (1 << 12));
    syncNotes(her());
    queueEnhanced(1);
  },
});
const ECHOES_SENT = new EchoRecord({ lostWith: MAESTRO });

const BA1 = phroAction("Movement of Life and Death 1", timed(FRAMES["1608001 AM_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded }));
const MA = phroAction("Movement of Life and Death Plunge", timed(FRAMES["1608007 AM_AirAttack01_End midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, endPosition: Position.Grounded }));
const HA = phroAction("Movement of Life and Death", timed(FRAMES["1608005 AM_Attack04"], { cast: Cast.Heavy }));
const BA2 = phroAction("Movement of Life and Death 2", timed(FRAMES["1608002 AM_Attack02"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA1, HA], castPosition: Position.Grounded, lacks: [REINCARNATE, MAESTRO,
  CURTAIN_CALL_READY] }));
const DC = phroAction("Movement of Life and Death", timed(FRAMES["1608008 AM_Attack02_LimitDodge"],
  { cast: Cast.DodgeCounter }));

const Skill = phroAction("Whispers in a Fleeting Dream", timed(FRAMES["1608101 AM_Skill01"],
  { cast: Cast.Skill, bullets: [ { hitFrame: 10, mv: 10597, energy: 667, offtune: 2132, forte1: 1,
  updateDebuffs: () => gainNote(2) }, { hitFrame: 48, commitFrame: 18, mv: 10597, energy: 667, offtune: 2132 }, ],
  updateBuffs: () => applyCurrent(REINCARNATE, 1) }));

const FBA = phroAction("Movement of Fate and Finality", timed(FRAMES["1608004 AM_AttackPro01"],
  { cast: Cast.Basic, inputPriority: 2, castPosition: Position.Grounded, holds: REINCARNATE, node: Node.Forte,
  type: Type.Skill, updateBuffs: () => revokeCurrent(REINCARNATE), bullets: [{ hit: 1, updateDebuffs: () => gainNote(1),
  forte1: 1 }] }));
const FSkill = phroAction("Murmurs in a Haunting Dream", timed(FRAMES["1608102 AM_SkillPro01"],
  { cast: Cast.Skill, inputPriority: 1, castPosition: Position.Grounded, holds: REINCARNATE, node: Node.Forte,
  updateBuffs: () => revokeCurrent(REINCARNATE), bullets: [{ hit: 1, updateDebuffs: () => gainNote(2), forte1: 1 }] }));

const ScarletCoda = phroAction("Scarlet Coda", timed(FRAMES["1608006 AM_Attack04Pro"],
  { cast: Cast.Heavy, inputPriority: 1, minForte1: 6, cooldown: 60 * 25, subcast: Cast.Echo, type: Type.Skill,
  castForte1: -6, bullets: [{ hit: 11, updateDebuffs: () => applyCurrent(RESOLVING_CHORD, 1) }] }));

const Liberation = phroAction("Waltz of Forsaken Depths", timed(FRAMES["1608301 AM_Burst01"], { cast: Cast.Liberation,
    type: null, endPosition: Position.Midair, resetForte1: true, holds: RESOLVING_CHORD, updateBuffs: () => {
  revokeCurrent(RESOLVING_CHORD);
  startMaestro();
}, afterAction: () => { her().revoke(HECATE_BUSY); hecateNext(); } }));
export const CurtainCall = phroAction("Curtain Call", timed(FRAMES["1608302 AM_Burst_NomalEnd"],
    { cast: Cast.Liberation, castPosition: Position.Grounded, holds: CURTAIN_CALL_OPEN, updateBuffs: () => {
    revokeCurrent(RESOLVING_CHORD);
    endMaestro();
  } }));

const Intro = phroAction("Suite of Quietus", timed(FRAMES["1608401 AM_SkillQte"],
  { cast: Cast.Intro, lacks: MAESTRO }));
const EIntro = phroAction("Suite of Immortality", timed(FRAMES["1608402 AM_SkillQte_Pro"],
  { cast: Cast.Intro, type: Type.Skill, resetForte1: true, holds: MAESTRO, updateBuffs: () => endMaestro() }));
const BA3 = phroAction("Movement of Life and Death 3", timed(FRAMES["1608003 AM_Attack03"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA2, Intro, EIntro, DC], updateBuffs: () => applyCurrent(REINCARNATE,
  1), bullets: [{ hit: 1, updateDebuffs: () => gainNote(1), forte1: 1 }] }));
const Outro = phroAction("Unfinished Piece", { cast: Cast.Outro, endSkill: 0,
  updateBuffs: () => {
    queueQTE(PHROLOVA_OUTRO);
    if (stacksOf(MAESTRO)) queueEnhanced(2, true);
  }
});

function hecateAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Havoc, scaling: Scaling.Atk, node: Node.Liberation, type: Type.Echo,
    ...def });
}
const hecateMove = (id: string, endSkill: number, bullets: [number, number, object?][], animPriority: Record<number,
    number>, castPriority: number): Action => hecateAction(id, {
  input: Input.Auto, endSkill, animPriority, castPriority,
    bullets: bullets.map(([hitFrame, mv, extra]) => ({ hitFrame, mv, ...extra })), afterAction: () => hecateEnded(),
});
const HECATE_1 = hecateMove("Basic - Hecate 1", 40, [[10, 2784]], { 0: 2, 35: 0 }, 2);
const HECATE_2 = hecateMove("Basic - Hecate 2", 49, [[4, 1392], [22, 1392]], { 0: 2, 43: 0 }, 2);
const NOTE_MOVES = [
  hecateMove("Enhanced Hecate Strings", 91, [[26, 10438], [56, 24355]], { 0: 4, 90: 0 }, 4),
  hecateMove("Enhanced Hecate Winds", 71, [[26, 9916], [56, 23137]], { 0: 4, 70: 0 }, 4),
  hecateMove("Enhanced Hecate Cadenza", 71, [[26, 10438], [56, 24355]], { 0: 4, 70: 0 }, 4),
].map((move) => move.variant(move.label, { updateBuffs: () => addBuff(PHROLOVA_RESONATOR, AFTERSOUND, 1) }));

const HBA1 = HECATE_1.variant("Hecate 1", { input: Input.Basic, inputPriority: 1, holds: MAESTRO,
  cast: Cast.Basic,
  afterAction: undefined,  });
const HBA2 = HECATE_2.variant("Hecate 2", { input: Input.Basic, inputPriority: 2, after: [HBA1],
  holds: MAESTRO,
  cast: Cast.Basic, afterAction: undefined,  });
const COMMANDS = NOTE_MOVES.map((move, i) => move.variant(`${move.label} (Command)`, {
  input: Input.Basic, inputPriority: 2, cast: Cast.Basic, after: [HBA2], holds: [MAESTRO, NOTE_LEFT[i]!],
    updateBuffs: () => startEnhanced(),
}));
const HecateDodge = DEFAULT_DODGE.variant("Hecate", { inputPriority: 0, castPosition: Position.Grounded,
  holds: MAESTRO, lacks: DODGE_LACKS });
const PHRO_TUNE_BREAK = breakWhen(CLASS_TUNE_BREAK[WeaponType.Rectifier], { lacks: MAESTRO });
const EnhancedHecate = new Action("Enhanced Hecate Resolver", {
  resolve: () => {
    const note = stacksOf(NOTES) & 3;
    return note ? COMMANDS[note - 1]! : null;
  },
});

const BASIC_MOVES = new Set<Action>([HECATE_1, HECATE_2]);
const MOVES = new Set<Action>([HECATE_1, HECATE_2, ...NOTE_MOVES, ...COMMANDS, HBA1, HBA2]);
const NOTE_ATTACKS = new Set<Action>([...NOTE_MOVES, ...COMMANDS]);
const TO_HIT = new Map([...NOTE_ATTACKS].map((a) => [a, `${a.name} to hit`]));

export const HECATE_ACTIONS = new Set<Action>([...MOVES, HBA1, HBA2]);

// A full store drops its leftmost Strings or Winds and slides the later notes down for the new one;
// six Cadenzas drop nothing, and the gain is lost.
function gainNote(note: number): void {
  if (isHeld(ACCIDENTAL)) { note = 3; revokeCurrent(ACCIDENTAL); }
  const word = stacksOf(NOTES);
  for (let shift = 0; shift < 12; shift += 2) {
    if ((word >> shift) & 3) continue;
    setStacksSelf(NOTES, word | (note << shift));
    syncNotes(currentMember());
    return;
  }
  for (let shift = 0; shift < 12; shift += 2) {
    if (((word >> shift) & 3) === 3) continue;
    const notes = word & 0xfff;
    setStacksSelf(NOTES, (word & ~0xfff) | (notes & ((1 << shift) - 1)) | (((notes >> (shift + 2)) << shift) & 0xfff) |
      (note << 10));
    syncNotes(currentMember());
    return;
  }
}

// Packed: bits 0-5 the enhanced attacks queued, 6-7 what she is playing (0 nothing, 1 Hecate 1,
// 2 Hecate 2, 3 an enhanced attack), 16 always set so it stays held.
const HECATE_QUEUE = new Buff({ maxStacks: 0x1ffff });
// Its stack count is the real frame Phrolova lands on, plus one: Hecate starts nothing on it.
const ARRIVING = new Buff({ maxStacks: 1 << 24 });
const HECATE_BUSY = new Buff({});
const her = () => currentTeam().memberOf(PHROLOVA_RESONATOR);
const queued = (): number => her().stacksOf(HECATE_QUEUE);
function setQueue(enhanced: number, playing: number): void {
  her().setStacks(HECATE_QUEUE, (1 << 16) | enhanced | (playing << 6));
}

function offField(): boolean {
  const team = currentTeam();
  if (team.slots[team.onField] !== her()) return true;
  return team.slot === her() && currentCast().swapOut;
}

function endsMaestro(a: Readonly<Action>): boolean {
  if (a.cast === Cast.None) return false;
  for (let x: Readonly<Action> | null = a; x; x = x.formOf) {
    if (HECATE_ACTIONS.has(x as Action) || x === HecateDodge || x === Liberation || x === Outro) return false;
  }
  return true;
}

function hecateHold(next: Action): Action | null {
  if (!her().stacksOf(MAESTRO) || !endsMaestro(next) || ((queued() >> 6) & 3) !== 3) return null;
  const team = currentTeam();
  let end = -1, toHit = "Hecate to hit";
  for (const h of team.timed) {
    if (!h.closes || !h.action) continue;
    for (let x: Action | null = h.action; x; x = x.formOf) {
      if (NOTE_ATTACKS.has(x) && h.due > end) { end = h.due; toHit = TO_HIT.get(x)!; }
    }
  }
  if (end < 0) return null;
  // then the queued ones back to back, each on the note in front by then: a note goes every 240
  // frames, and the last one ends Maestro and the attacks with it
  const word = her().stacksOf(NOTES) & 0xfff;
  let pairs = 0;
  for (let w = word; w; w >>= 2) pairs++;
  const firstTick = team.realOf(team.frame + her().stacks.tickIn(MAESTRO));
  const consumedBy = (t: number): number => (t < firstTick ? 0 : Math.floor((t - firstTick) / 240) + 1);
  const maestroEnds = pairs ? firstTick + (pairs - 1) * 240 : team.real;
  for (let k = queued() & 63; k > 0 && end < maestroEnds; k--) {
    const note = (word >> (2 * consumedBy(end))) & 3;
    if (!note) break;
    end += NOTE_MOVES[note - 1]!.endSkill;
  }
  end = Math.min(end, maestroEnds);
  const introAt = Math.max(team.real, team.playsTo);
  const frames = end - introAt;
  if (frames <= 0) return null;
  const wait = waitFor(frames, toHit), behind = end + 1;
  return wait.variant(wait.label, { updateBuffs: () => her().setStacks(ARRIVING, behind) });
}

function playHecate(enhanced: number, playing: number, move: Action, behind: boolean): void {
  setQueue(enhanced, playing);
  asSource(MAESTRO, () => (behind ? queueOnBehindNext(PHROLOVA_RESONATOR, move) : queueOn(PHROLOVA_RESONATOR, move)));
}

function startEnhanced(): void {
  setQueue(queued() & 63, 3);
}

function hecateEnded(): void {
  const now = queued();
  setQueue(now & 63, 0);
  hecateNext((now >> 6) & 3);
}

function hecateNext(ended = 0, behind = false): void {
  if (!her().stacksOf(MAESTRO) || !offField()) return;
  if (her().stacksOf(HECATE_BUSY) || her().stacksOf(ARRIVING) === currentTeam().real + 1) return;
  const w = queued();
  if ((w >> 6) & 3) return;
  const enhanced = w & 63, note = her().stacksOf(NOTES) & 3;
  if (enhanced && note) playHecate(enhanced - 1, 3, NOTE_MOVES[note - 1]!, behind);
  else if (ended === 1) playHecate(enhanced, 2, HECATE_2, behind);
  else playHecate(enhanced, 1, HECATE_1, behind);
}

function queueEnhanced(n: number, behind = false): void {
  const w = queued(), playing = (w >> 6) & 3;
  setQueue((w & 63) + n, playing);
  if (!her().stacksOf(MAESTRO) || !offField()) return;
  if (playing === 1 || playing === 2) {
    cancelHits(BASIC_MOVES);
    setQueue((w & 63) + n, 0);
  }
  hecateNext(0, behind);
}

function startMaestro(): void {
  applyCurrent(MAESTRO, 1);
  syncCurtainCall(currentMember());
  setStacksSelf(NOTES, (stacksOf(NOTES) & ~(15 << 12)) | (10 << 12));
  syncNotes(currentMember());
  cancelHits(MOVES);
  setQueue(0, 0);
  her().addStack(HECATE_BUSY, 1);
}

function endMaestro(keepHits = false): void {
  if (!her().stacksOf(MAESTRO)) return;
  her().revoke(MAESTRO);
  her().revoke(HECATE_BUSY);
  if (!keepHits) cancelHits(MOVES);
  if (offField()) her().addStack(CURTAIN_CALL_READY, 1);
  setQueue(0, 0);
  her().setStacks(NOTES, 1 << 16);
  syncNotes(her());
  syncCurtainCall(her());
}

function consumeNotes(n: number): void {
  for (let k = 0; k < n; k++) {
    const word = her().stacksOf(NOTES);
    if (!(word & 3)) break;
    const next = (word & ~0xfff) | ((word & 0xfff) >> 2);
    her().setStacks(NOTES, next);
    syncNotes(her());
    if (!(next & 0xfff)) {
      endMaestro();
      return;
    }
  }
}

const AFTERSOUND = new Buff({
  name: "Phrolova: Aftersound", maxStacks: 124,
  applyStats: () => {
    const n = frozenStacks(), held = Math.min(n, 24), overflow = n - held;
    addStat(Stat.CritDmg, Math.min(100, held * 2.5 + overflow));

    if (runningBullet(ScarletCoda, -1)) addStat(Stat.AddMv, 8255 * held);
  },
});

// Packed: bits 0-11 six 2-bit notes, oldest first (1 Strings, 2 Winds, 3 Cadenza), 12-15 the Echo
// cast chances left, 16 always set so an empty store stays held.
export const NOTES = new Buff({
  name: "Phrolova: Volatile Notes", maxStacks: 0xfffff,
  display: (): string => {
    let slots = "";
    for (let shift = 0; shift < 12; shift += 2) slots += "-SWC"[(frozenStacks() >> shift) & 3]!;
    return `Phrolova: Volatile Notes [${slots}]`;
  },
});

const ACCIDENTAL = new Buff({
  name: "Inherent: Accidental",
});
const PH_INHERENT_1 = new Inherent({
  name: "Inherent: Accidental",
  updateBuffs: () => {
    if (runningAction(Intro) || runningAction(EIntro) || casting(Cast.Echo)) applyCurrent(ACCIDENTAL, 1);
  },
});
const PH_INHERENT_2 = new Inherent({ name: "Inherent: Octet" ,

  combatStart: () => { applyCurrent(AFTERSOUND, 10); },
});

const PHROLOVA_OUTRO = new Buff({
  name: "Phrolova: Outro",
  duration: 60 * 14,
  stats: [[Stat.Amp, 20, Attribute.Havoc], [Stat.Amp, 25, Type.Heavy]],
  updateBuffs: () => lostOnSwap(),
});

const Apparition = phroAction("Hecate - Apparition of Beyond",
  { type: Type.Echo, bullets: [{ hitFrame: 70, commitFrame: 0, mv: 21642 }] });
HECATE_ACTIONS.add(Apparition);

const PH_S1 = new Sequence({
  name: "Phrolova S1: A Key to Netherworld's Secrets",
  combatStart: () => {
    applyCurrent(NOTES, 3 | (3 << 2));
    syncNotes(currentMember());
    addForte1(2);
  },
  applyStats: () => { if (runningAction(FBA) || runningAction(FSkill)) addStat(Stat.MulMv, 80); },
});

const PH_S2 = new Sequence({
  name: "Phrolova S2: A Rope Tied to a Life Beyond",
  grants: [{ on: onAction(ScarletCoda), buff: AFTERSOUND, stacks: 14 }],
  applyStats: () => { if (runningAction(ScarletCoda)) addStat(Stat.MulMv, 75); },
});

const PH_S3_ATK_DOWN = new Buff({ name: "Phrolova S3: Target ATK -20%", duration: 60 * 15 });
const CADENZA_ATTACKS = new Set<Action>([NOTE_MOVES[2]!, COMMANDS[2]!]);

const PH_S3 = new Sequence({
  name: "Phrolova S3: A Dagger to Cut Clean Obsessions",
  stats: [[Stat.Amp, 80, Type.Echo]],
  updateDebuffs: () => { if (runningAnyOf(CADENZA_ATTACKS)) applyEnemy(PH_S3_ATK_DOWN, 1); },
  updateBuffs: () => {
    if (!runningAction(ScarletCoda)) return;
    let word = stacksOf(NOTES);
    for (let shift = 0; shift < 12; shift += 2) if ((word >> shift) & 3) word |= 3 << shift;
    setStacksSelf(NOTES, word);
    syncNotes(currentMember());
  },
});

const PH_S4_TEAM = new Buff({
  name: "Phrolova S4: A Torch Illuminating the Path",
  duration: 60 * 30,
  stats: [[Stat.DmgBonus, 20]],
});
const PH_S4 = new Sequence({
  name: "Phrolova S4: A Torch Illuminating the Path",
  grants: [{ on: onCast(Cast.Echo), buff: PH_S4_TEAM, to: BuffTarget.Team }],
});

const PH_S5 = new Sequence({ name: "Phrolova S5: A Forked Road in Fate's Heartland" });

const PH_S6 = new Sequence({
  name: "Phrolova S6: A Night to Depart From Eternal Rest",
  updateBuffs: () => {
    if (runningAction(FBA) || runningAction(FSkill)) queue(Apparition);
  },
  afterAction: () => {
    if (runningAction(Apparition)) applyCurrent(AFTERSOUND, 8);
  },
  applyStats: () => {
    if (runningAnyOf(NOTE_ATTACKS)) addStat(Stat.MulMv, 24);
    if (stacksOf(MAESTRO)) {
      if (isActive()) addStat(Stat.DmgBonus, 60, Attribute.Havoc);
      else addStat(Stat.DamageReduce, -40);
    }
  },
});

const PHROLOVA_TALENTS = new Talent({
  name: "Phrolova: Talents",
  stats: [[Stat.CritRate, 8], [Stat.BonusAtk, 11.9999997]],
});

export const PHROLOVA_RESONATOR = new Resonator({
  id: 1608,
  body: Body.FemaleM,
  release: 2.5,
  name: "Phrolova",
  // matrix: matrix("Phrolova", 25),
  talent: PHROLOVA_TALENTS,
  inherent1: PH_INHERENT_1,
  inherent2: PH_INHERENT_2,
  element: Attribute.Havoc,
  weapon: WeaponType.Rectifier,
  color: "#c63568",
  actions: [BA1, BA2, BA2.onInput(Input.SwapIn, timed(FRAMES["1608002 AM_Attack02"],
    { castPosition: Position.Grounded })), BA3, MA, MA.swapIn(), HA, DC,
    Skill, FBA, FSkill, ScarletCoda, Liberation, CurtainCall,
    CurtainCall.onInput(Input.SwapIn, timed(FRAMES["1608302 AM_Burst_NomalEnd"],
      { inputPriority: 2, holds: CURTAIN_CALL_OPEN })), Intro, EIntro, Outro, HBA1, HBA2,
      ...COMMANDS, HecateDodge, PHRO_TUNE_BREAK],
  maxEnergy: 0,
  maxForte1: 6,
  holdBefore: (next) => hecateHold(next),

  combatStart: () => {
    applyCurrent(NOTES, 1 << 16);
    syncNotes(currentMember());
    applyCurrent(HECATE_QUEUE, 1 << 16);
  },
  updateBuffs: () => {
    if (currentCast().swapOut && stacksOf(MAESTRO)) hecateNext(0, true);
    if (!triggeredAction()) revokeCurrent(CURTAIN_CALL_READY);
    syncCurtainCall(currentMember());
  },
  sentOff: () => endMaestro(true),

  stats: [[Stat.BaseHp, 10775], [Stat.BaseAtk, 437.5], [Stat.BaseDef, 1136.6646]],
});

const BA123 = new ActionGroup([BA1, BA2, BA3]);
const BA23 = new ActionGroup([BA2, BA3]);
const HBA12 = new ActionGroup([HBA1, HBA2]);

const PHRO_3FBA_MANUAL = new Rotation([
  SWAPIN, BA23.hit(1), NM_HECATE, FBA.commit(0, DODGE),
  BA123.hit(1, DODGE), FBA, Skill, FBA,
  ScarletCoda, Liberation, Outro,
  
  Intro, EIntro, BA3.hit(1, DODGE), FBA, NM_HECATE,
  BA123.hit(1, DODGE), FBA, Skill, FBA,
  ScarletCoda, Liberation, HBA12.hit(1, DODGE), EnhancedHecate.insta(), Outro,
]);

const PHRO_3FBA = new Rotation([
  SWAPIN, BA23.hit(1), NM_HECATE, FBA.commit(0, DODGE),
  BA123.hit(1, DODGE), FBA, Skill, FBA,
  ScarletCoda, Liberation, Outro,
  
  Intro, EIntro, BA3.hit(1, DODGE), FBA, NM_HECATE,
  BA123.hit(1, DODGE), FBA, Skill, FBA,
  ScarletCoda, Liberation, Outro,
]);
const PHRO_3FBA_S2 = new Rotation([
  SWAPIN, BA23.insta(), NM_HECATE, FBA.commit(0, DODGE),
  BA123.insta(DODGE), FBA, Skill, FBA,
  ScarletCoda, Liberation, Outro,
  
  Intro, EIntro, BA3.hit(1, DODGE), FBA, NM_HECATE,
  BA123.hit(1, DODGE), FBA, Skill, FBA,
  ScarletCoda, Liberation, Outro,
]);

const PHRO_4FBA = new Rotation([
  SWAPIN, BA23.hit(1), NM_HECATE, FBA.commit(0, DODGE),
  BA123.hit(1, DODGE), FBA, Skill, FBA,
  ScarletCoda, Liberation, Outro,

  Intro, EIntro, BA3.hit(1, DODGE), FBA.commit(0, DODGE),
  BA123.insta(DODGE), FBA,  NM_HECATE,
  BA123.insta(DODGE), FBA, Skill, FBA,
  ScarletCoda, Liberation, Outro,
]);
const PHRO_4FBA_S2 = new Rotation([
  SWAPIN, BA23.insta(), NM_HECATE, FBA.commit(0, DODGE),
  BA123.insta(DODGE), FBA, Skill, FBA,
  ScarletCoda, Liberation, Outro,

  Intro, EIntro, BA3.hit(1, DODGE), FBA.commit(0, DODGE),
  BA123.insta(DODGE), FBA, NM_HECATE,
  BA123.insta(DODGE), FBA, Skill, FBA,
  ScarletCoda, Liberation, Outro,
]);

const PHRO_5FBA = new Rotation([
  SWAPIN, BA23.hit(1), NM_HECATE, FBA.commit(0, DODGE),
  BA123.hit(1, DODGE), FBA, Skill, FBA,
  ScarletCoda, Liberation, Outro,

  Intro, EIntro, BA3.insta(DODGE), FBA.commit(0, DODGE),
  BA123.insta(DODGE), FBA.commit(0, DODGE),
  BA123.insta(DODGE), FBA,  NM_HECATE,
  BA123.insta(DODGE), FBA, Skill, FBA,
  ScarletCoda, Liberation, Outro,
]);
const PHRO_5FBA_S2 = new Rotation([
  SWAPIN, BA23.insta(), NM_HECATE, FBA.commit(0, DODGE),
  BA123.insta(DODGE), FBA, Skill, FBA,
  ScarletCoda, Liberation, Outro,

  Intro, EIntro, BA3.insta(DODGE), FBA.commit(0, DODGE),
  BA123.insta(DODGE), FBA.commit(0, DODGE),
  BA123.insta(DODGE), FBA, NM_HECATE,
  BA123.insta(DODGE), FBA, Skill, FBA,
  ScarletCoda, Liberation, Outro,
]);

export const PHROLOVA = new Loadout({
  id: 16081,
  retired: [16082, 16083],
  resonator: PHROLOVA_RESONATOR,
  weapons: [LETHEAN_ELEGY, COSMIC_RIPPLES, STRINGMASTER],
  echoes: new Echoes({
    sets: [new EchoLoadout(NM_HECATE_MAINSLOT, DREAM_OF_THE_LOST_3PC, HAVOC_ECLIPSE_2PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Havoc3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Skill, Substat.FlatAtk,
      Substat.Basic),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Skill, Substat.FlatAtk,
      Substat.Basic, Substat.Liberation),
  }),
  rotation: { 0: [PHRO_3FBA, PHRO_4FBA, PHRO_5FBA], 2: [PHRO_3FBA_S2, PHRO_4FBA_S2, PHRO_5FBA_S2] },
  sequences: [PH_S1, PH_S2, PH_S3, PH_S4, PH_S5, PH_S6],
});
