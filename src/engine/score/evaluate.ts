import { setPhaseMask, clearHookLog, actionHook, capCounts, capHooks, capList, capture, CAST_PHASES, END_PHASES, hasConversions, HIT_PHASES, logPhase, ON_HIT_PHASES, phaseMask, runGlobals, runPhase } from "./phases.js";
import { clearPrimaryAvg, anyNonZero, avgOf, cachedBase, dryVariants, primaryAvg, scorePart, scoreWithAfter } from "./variants.js";
import { Stat, Cast, DESPAWN_TIME, Position, POSITION_NAME, Input } from "../def/stats.js";
import { Timing, splitStop, DELAYS } from "../def/actiondef.js";
import type { EnemyStat } from "../def/stats.js";
import type { Action } from "../def/action.js";
import { swapInPress } from "../play/inputs.js";
import type { ActionField } from "../def/field.js";
import { bank, UNIT_FORTE, erWindow, NO_CAPS } from "../state/gauges.js";
import { ctx, pendingQueue, tagWordOf, replay, READ_APPLY, READ_CONVERT, applied as appliedRecord, hookReads, noteBackground } from "../state/runtime.js";
import { PHASE_COUNT } from "../def/gear.js";
import type { Gear } from "../def/gear.js";
import type { TeamMember } from "../state/member.js";
import { insertByDue, timedEntry } from "../state/timed.js";
import type { Timed } from "../state/timed.js";
import { ZERO_STATS, statRow, SUBTYPE_AMP_INDEX, SUBTYPE_CRIT_RATE_INDEX, SUBTYPE_CRIT_DMG_INDEX, SUBTYPE_UNIQUE_AMP1_INDEX, SUBTYPE_UNIQUE_AMP2_INDEX, SUBTYPE_DAMAGE_REDUCE_INDEX } from "../state/row.js";
import type { StatRow } from "../state/row.js";
import { EMPTY_HELD, EMPTY_FORTE, EMPTY_FIELDS, enemyDef, enemyRes } from "../state/state.js";
import type { State, HeldBuff } from "../state/state.js";
import { casting } from "../hooks/reads.js";
import { foldStat } from "./damage.js";
import type { Result, ResolvedSnapshot } from "./result.js";

export function evaluate(state: State, action: Action, triggered = false, source: HeldBuff | null = null): Result {
  if (action.timing === Timing.Resolver)
    throw new Error(`${action.name}: a resolver is never cast — it stands for the press it gives`);
  const slot = state.slot;
  ctx.state = state;
  ctx.slot = slot;
  ctx.rowSlot = slot;
  ctx.act = action;
  const half = action.half;
  const castSide = half === null || half === "cast", hitSide = (half === null || half === "hit") &&
    action.bullets.length > 0;
  const lands = hitSide && action.mv > 0;
  setPhaseMask((castSide ? CAST_PHASES : 0) | (hitSide ? HIT_PHASES : 0) | (lands ? ON_HIT_PHASES : 0) |
    (half === null ? END_PHASES : 0));
  if (castSide) ctx.pressCut = false;
  const cap = slot.resonator?.caps ?? NO_CAPS;
  const swapIn = castSide && pressSwapIn;
  pressSwapIn = false;
  const realStart = state.real;
  let charged = action.cost();
  if (castSide && action.gameWait) {
    state.waitUntil = state.frame + action.animFrames;
    const len = state.realOf(state.waitUntil) - realStart;
    charged = { action: len, timestop: 0, global: 0, total: len };
  } else if (castSide && !triggered && state.real >= state.playsTo) state.waitUntil = 0;
  ctx.actFrames = charged.action + charged.global - Math.min(charged.action + charged.global, Math.max(action.timestop,
    state.frozenAhead()));
  const active = ctx.tracing && state.slot === state.slots[state.onField];
  ctx.triggered = triggered;
  ctx.tagWord = tagWordOf(action);
  ctx.overrideType = null; ctx.overrideSubtype = null; ctx.droppedCast = null;
  ctx.actionStamp++;
  state.expireBuffs(state.frame);
  const frameStart = state.frame;
  // A snapshot keeps the array its action built, so a traced run needs a fresh one every time.
  if (ctx.tracing) slot.effective = statRow();
  else slot.effective.set(ZERO_STATS);
  ctx.wrote = 0;
  const forteBefore: [number, number, number, number, number] = ctx.tracing ? [...slot.forte] : EMPTY_FORTE;
  let energyBefore = slot.shownEr >= 0 ? slot.shownEnergy : slot.energy, concertoBefore = slot.concerto;
  const offtuneBefore = state.offtune;
  if (ctx.tracing) { slot.entries = []; slot.totals = new Map(); }
  const ownPress = !triggered || action.cast === Cast.Outro;
  const carried = ctx.tracing && ownPress && action.half !== "hit" && action.cast !== Cast.TuneBreak &&
    slot.background.length ? slot.background.splice(0) : null;
  const lag = ctx.tracing && (carried ?? slot.background).length ? [0, 0, 0, 0, 0, 0, 0] : null;
  if (lag) {
    for (const c of carried ?? slot.background) for (let i = 0; i < 7; i++) lag[i] = lag[i]! + c.gains[i]!;
    energyBefore -= lag[0]!;
    concertoBefore -= lag[1]!;
    for (let i = 0; i < 5; i++) forteBefore[i] = forteBefore[i]! - lag[2 + i]!;
  }
  const behind = lag && !carried ? lag : null;

  if (castSide && casting(Cast.Intro)) adoptHandoff(state, slot, action);

  const gain = ctx.gain;
  for (let i = 0; i < gain.length; i++) gain[i] = 0;
  ctx.inCast = false;
  ctx.inHit = false;
  ctx.hit = null;
  if (ctx.tracing) ctx.adds = [];
  if (castSide) {
    ctx.inCast = true;
    actionHook(action.updateGlobalFn, 1);
    runGlobals(state, slot, false);
    capture(slot, state);
    actionHook(action.updateBuffsFn, 1);
    runPhase(1, true);
    ctx.inCast = false;
  }
  const drive = castSide && !hitSide ? ctx.driveCut : null;
  ctx.driveCut = null;
  let { realLen, timestopBanked, frames } = drive ? NO_LENGTH : pressLength(state, action, charged, realStart,
    castSide);

  if (hitSide) {
    ctx.hit = action.lastBullet;
    ctx.inHit = true;
    capture(slot, state);
    actionHook(action.updateDebuffsFn, 0);
    actionHook(ctx.hit!.updateDebuffs, 0);
    runPhase(0, true);
    actionHook(action.hitGlobalFn, 0);
    actionHook(ctx.hit!.hitGlobal, 0);
    runGlobals(state, slot, true);
    capture(slot, state);
    runPhase(7, true);
    ctx.inHit = false;
  }

  capture(slot, state);
  const heldPools = ctx.tracing ? heldPoolsOf(state, slot) : null;
  let pre: StatRow | null = null, constRow: StatRow | null = null;
  let anyDry = false;
  const statless = !hitSide;
  if (!statless && !ctx.tracing && slot.variants.length !== 0) {
    if (ctx.wrote === 0) pre = ZERO_STATS;
    else {
      pre = slot.pre;
      pre.set(slot.effective);
    }
  }
  let replay2 = 0, applyMoved = false, post2 = slot.post2;
  if (!statless) {
    if (ctx.tracing) runPhase(6, true);
    else {
      if (slot.constBaseVersion !== ctx.constVersion) {
        slot.constBase.clear();
        slot.variantAt.clear();
        slot.constBaseVersion = ctx.constVersion;
        slot.lastBaseTag = -1;
        slot.lastAtTag = -1;
      }
      let base = slot.lastBaseTag === ctx.tagWord ? slot.lastBase! : slot.constBase.get(ctx.tagWord);
      if (base === undefined) slot.constBase.set(ctx.tagWord, base = cachedBase(slot, null));
      slot.lastBaseTag = ctx.tagWord;
      slot.lastBase = base;
      constRow = base;
      const effective = slot.effective;
      if (ctx.wrote === 0) effective.set(base);
      else for (let i = 0; i < effective.length; i++) effective[i] = effective[i]! + base[i]!;
    }
    // A variant that moves no index a phase read would run the very same path, so the journaled
    // writes stand for it. Only one that moves an index a hook read runs the conversions again.
    ctx.mutHash = 0;
    ctx.recording = pre !== null;
    ctx.readStamp++;
    ctx.readPhase = READ_APPLY;
    replay.length = 0;
    actionHook(action.applyStatsFn, 2);
    runPhase(2, true);
    replay2 = replay.length;
    applyMoved = ctx.mutHash !== 0;
    if (pre !== null && hasConversions(action)) post2.set(slot.effective);
    else post2 = slot.effective;
    ctx.readPhase = READ_CONVERT;
    if (pre !== null) {
      clearHookLog();
      hookReads.length = 0;
      logPhase(action.convertStatsFn, 3);
      logPhase(action.lateConvertStatsFn, 4);
    } else {
      actionHook(action.convertStatsFn, 3);
      runPhase(3, true);
      actionHook(action.lateConvertStatsFn, 4);
      runPhase(4, true);
    }
    ctx.recording = false;
    ctx.dryRun = false;
  }

  if (pre !== null) anyDry = dryVariants(slot, action, pre, post2, replay2, applyMoved);
  let heldLocal: HeldBuff[] = EMPTY_HELD, heldGlobal: HeldBuff[] = EMPTY_HELD, heldEnemy: HeldBuff[] = EMPTY_HELD;
  if (ctx.tracing) {
    [heldLocal, heldGlobal, heldEnemy] = heldRosters(state, slot, heldPools!);
  }
  ctx.stacks = -1;
  ctx.buff = null;

  let opensFields: ActionField[] = EMPTY_FIELDS;
  if (ctx.tracing) {
    const { gears, length } = appliedRecord.list();
    for (let i = 0; i < length; i++) {
      const gear = gears[i]!;
      if (!gear.field) continue;
      if (opensFields === EMPTY_FIELDS) opensFields = [];
      opensFields.push(gear.field);
    }
  }

  const effective = slot.effective;

  const own = action.banks;
  const hitEnergy = own[0]! - action.castEnergy;
  const baseEnergy = hitEnergy > 0 ? hitEnergy * (1 + effective[Stat.HitEnergyMult]! / 100) : hitEnergy;
  const flatEnergy = action.castEnergy + gain[0]!;
  const er = effective[Stat.ER]!;
  slot.energy = bank(slot.energy, (baseEnergy > 0 ? baseEnergy * er / 100 : baseEnergy) + flatEnergy, cap[0]!);
  if (slot.shownEr >= 0) {
    slot.shownEnergy = bank(slot.shownEnergy, (baseEnergy > 0 ? baseEnergy * (er - slot.constEr + slot.shownEr) / 100
      : baseEnergy) + flatEnergy, cap[0]!);
  }
  if (baseEnergy !== 0) {
    for (const other of state.slots) {
      if (other === slot) continue;
      const was = other.shownEr >= 0 ? other.shownEnergy : other.energy;
      other.energy = bank(other.energy, baseEnergy / 2 * other.constEr / 100, other.resonator?.maxEnergy ?? 0);
      if (other.shownEr >= 0) other.shownEnergy = bank(other.shownEnergy, baseEnergy / 2 * other.shownEr / 100,
        other.resonator?.maxEnergy ?? 0);
      if (ctx.tracing) noteBackground(other, [(other.shownEr >= 0 ? other.shownEnergy : other.energy) - was, 0, 0, 0, 0,
        0, 0], action.name, slot.name, "shared");
      other.erA += baseEnergy / 2;
      other.erGot[slot.index] = (other.erGot[slot.index] ?? 0) + baseEnergy / 2;
    }
  }
  erWindow(slot, baseEnergy > 0 ? baseEnergy : 0, baseEnergy > 0 ? baseEnergy * (er - slot.constEr) / 100 : baseEnergy,
    flatEnergy);
  slot.concerto = bank(slot.concerto, own[1]! + gain[1]!, cap[1]!);
  const declared = own[7]! - action.castOfftune + gain[7]!;
  const built = declared < 0 ? declared
    : declared * (1 + effective[Stat.OfftuneMult]! / 100) * (effective[Stat.OfftuneBuildup]! / 100);
  state.offtune = bank(state.offtune, built + action.castOfftune + gain[8]!, state.enemy.resonator?.maxOfftune ?? 0);
  const forte = slot.forte;
  for (let i = 0; i < 5; i++) forte[i] = bank(action.resetForte[i] ? 0 : forte[i]!, own[2 + i]! + gain[2 + i]!,
    cap[2 + i]!);
  if (drive) {
    const solved = drive();
    if (solved >= 0) {
      ctx.holdCut = solved;
      charged = action.holdCost(solved);
    }
    ({ realLen, timestopBanked, frames } = pressLength(state, action, charged, realStart, castSide));
  }

  if (lands) {
    capture(slot, state);
    actionHook(action.onHitFn, 8);
    runPhase(8, true);
    ctx.buff = null;
  }

  let variantAvg: number[] | null = null;
  clearPrimaryAvg();
  if (pre !== null && (phaseMask & END_PHASES) === 0) variantAvg = scorePart(slot, action, effective, pre, constRow,
    anyDry);
  else if (pre !== null) variantAvg = scoreWithAfter(state, slot, action, effective, pre, constRow, anyDry);
  else {
    ctx.mutHash = 0;
    actionHook(action.afterActionFn, 5);
    runPhase(5, false);
    ctx.buff = null;
  }
  if (realStart + realLen > state.playsTo) state.playsTo = realStart + realLen;
  const mv = (action.mv + effective[Stat.AddMv]!) * (1 + effective[Stat.MulMv]! / 100);
  const avg = Number.isNaN(primaryAvg) ? avgOf(action, effective) : primaryAvg;
  const result: Result = {
    action, member: slot.name, slot: action.slot ?? slot.name, triggered, source,
    group: null, groupEnd: false, groupSpill: null, queued: false, cutAt: -1, nextInput: Input.Background, timing: null,
      timedFrame: 0, mv, avg, variantAvg, starts: frameStart,
    gain: anyNonZero(gain) ? gain.slice() : null,
    realStarts: realStart,
    ends: realStart + (half === "cast" ? (action.formOf ?? action).lastHitDelay() : 0),
    // Set from the start so every row has the same shape for V8.
    hitAt: undefined,
    pending: undefined,
  };
  if (ctx.tracing) for (const a of ctx.adds) a.at ??= realStart;
  const snapshot: ResolvedSnapshot | null = !ctx.tracing ? null : {
    ...result,
    atk: foldStat(effective, Stat.BaseAtk, Stat.BonusAtk, Stat.FlatAtk),
    hp: foldStat(effective, Stat.BaseHp, Stat.BonusHp, Stat.FlatHp),
    def: foldStat(effective, Stat.BaseDef, Stat.BonusDef, Stat.FlatDef),
    type: ctx.overrideType ?? action.lastBullet?.type ?? null,
    stat: statReader(effective), stats: effective,
    amp: effective[Stat.Amp]!,
    subtypeAmp: effective[SUBTYPE_AMP_INDEX]!,
    subtypeCritRate: effective[SUBTYPE_CRIT_RATE_INDEX]!,
    subtypeCritDmg: effective[SUBTYPE_CRIT_DMG_INDEX]!,
    subtypeUniqueAmp1: effective[SUBTYPE_UNIQUE_AMP1_INDEX]!,
    subtypeUniqueAmp2: effective[SUBTYPE_UNIQUE_AMP2_INDEX]!,
    subtypeDamageReduce: effective[SUBTYPE_DAMAGE_REDUCE_INDEX]!,
    dmgBonus: effective[Stat.DmgBonus]!,
    enemyRes: enemyRes(),
    enemyDef: enemyDef(),
    entries: slot.entries,
    adds: carried ? [...carried, ...ctx.adds] : ctx.adds,
    forte: behind ? slot.forte.map((v, i) => v - behind[2 + i]!) as [number, number, number, number, number]
      : [...slot.forte],
    forteBefore,
    maxForte: slot.resonator?.maxForte ?? EMPTY_FORTE,
    forteScale: slot.resonator?.forteScale ?? UNIT_FORTE,
    energy: (slot.shownEr >= 0 ? slot.shownEnergy : slot.energy) - (behind?.[0] ?? 0),
      concerto: slot.concerto - (behind?.[1] ?? 0), offtune: state.offtune,
    energyBefore, concertoBefore, offtuneBefore,
    seq: ++traceSeq,
    swapIn,
    delays: DELAYS,
    frame: frameStart, frames, active, timestopBanked,
    heldLocal, heldGlobal, heldEnemy,
    opensFields,
  };

  if (castSide && casting(Cast.Outro)) {
    const n = state.slots.length;
    state.active = (state.active + state.outroDir + n) % n;
  }
  ctx.hit = null;
  ctx.rowSlot = null;
  return snapshot ?? result;
}

function pressLength(state: State, action: Action, charged: ReturnType<Action["cost"]>, realStart: number,
    castSide: boolean): { realLen: number; timestopBanked: number; frames: number } {
  const realLen = charged.action + charged.global;
  const stop = splitStop(action.timestopFrom, action.timestop, charged.action, realLen);
  if (castSide && stop.own + stop.banked) state.freeze(realStart + action.timestopFrom, stop.own, stop.banked);
  const frozenIn = Math.min(realLen, state.frozenWithin(realStart, realStart + realLen));
  const timestopBanked = Math.max(0, frozenIn - charged.timestop);
  ctx.actFrames = realLen - frozenIn;
  ctx.actReal = realLen;
  const hold = splitStop(action.motionStopFrom, action.motionStop, charged.action, realLen);
  ctx.offFieldFrom = realStart + action.motionStopFrom;
  ctx.offFieldShift = castSide && hold.own + hold.banked ? state.holdOffField(ctx.offFieldFrom, hold.own, hold.banked)
    : 0;
  return { realLen, timestopBanked, frames: ctx.actFrames };
}
const NO_LENGTH = { realLen: 0, timestopBanked: 0, frames: 0 };

function adoptHandoff(state: State, slot: TeamMember, action: Action): void {
  for (const gear of state.outroQueue.splice(0)) slot.addStack(gear, 1);
  const intro = action.formOf ?? action, qte = intro.qteFrames;
  if (!qte) landQTE(state, slot);
  else insertByDue(state.timed, qteLanding(state, slot, state.real + qte));
  pendingQueue.push(...state.introQueue.splice(0));
}

// Functions of their own, never closures inside `evaluate()`: one there would move the locals it
// captures into a heap context on every call.

export function heldPoolsOf(state: State, slot: TeamMember): (readonly [Gear, number, number])[][] {
  return [slot.stacks, state.globalStacks, state.enemyStacks].map((pool) => pool.gears()
    .map((g) => [g, pool.get(g) ?? 0, pool.left(g)] as const));
}

export function checkPress(state: State, press: Action, at: number): void {
  const slot = state.slot, from = state.lastActor, arriving = from !== slot.index;
  if (arriving) {
    slot.lastPress = slot.lastCast = null;
    if (at - slot.endsAt >= DESPAWN_TIME) slot.position = null;
    if (slot.position === null) slot.position = (from >= 0 && !state.inStart ? state.slots[from]!.position : null) ??
      Position.Grounded;
    state.lastActor = slot.index;
  }
  let opens = false;
  const neutral = state.neutral;
  state.neutral = false;
  if (arriving && press.cast !== Cast.Intro && !neutral) {
    const air = !state.inStart && slot.position === Position.Midair;
    ctx.state = state;
    ctx.slot = slot;
    const want = swapInPress(slot, air ? Position.Midair : Position.Grounded);
    if (!want) throw new Error(
      `${slot.name}: swaps in ${POSITION_NAME[slot.position!]} but none of their actions on Input.SwapIn is valid`);
    let base: Action = want;
    while (base.formOf) base = base.formOf;
    for (let a: Action | null = press; a && !opens; a = a.formOf) opens = a === want || a === base;
    if (!opens) throw new Error(
      `${slot.name}: swaps in ${POSITION_NAME[slot.position!]} on ${press.name} — a swap-in opens on ${want.name}`);
  }
  ctx.state = state;
  ctx.slot = slot;
  ctx.validChainFree = opens;
  slot.chainKept = null;
  try {
    if (!press.available()) throw new Error(`${slot.name}: ${press.name} is cast where it isn't valid — it needs `
      + (press.unmetOn(slot, slot.lastPress).join("; ") || "conditions none of its own reads false (a kit handler)"));
  } finally {
    ctx.validChainFree = false;
  }
  pressSwapIn = opens;
  if (press.cast === Cast.Intro && press.endPosition === null)
    throw new Error(`${slot.name}: ${press.name} declares no endPosition — every Intro places its owner`);
}

let traceSeq = 0;
let pressSwapIn = false;

function landQTE(state: State, slot: TeamMember): void {
  for (const gear of state.qteQueue.splice(0)) slot.addStack(gear, 1);
  for (const gear of state.qteTeamQueue.splice(0)) state.addStackGlobal(gear, 1);
}
function qteLanding(state: State, slot: TeamMember, due: number): Timed {
  const land = (): void => landQTE(state, slot);
  return timedEntry(due, null, state.active, null, undefined, land, undefined, undefined, undefined);
}

export function heldRosters(state: State, slot: TeamMember, heldPools: (readonly [Gear, number, number])[][],
    frozenCounts = true): [HeldBuff[], HeldBuff[], HeldBuff[]] {
  const frozen = new Map<Gear, number>();
  for (let q = 0; q < (frozenCounts ? 3 : 0); q++) {
    const list = capList[q]!, counts = capCounts[q]!, hooks = capHooks[q]!;
    for (let p = 0; p < PHASE_COUNT; p++) for (const k of hooks[p]!) frozen.set(list[k]!, counts[k]!);
  }
  const describe = ([g, n, left]: readonly [Gear, number, number]): HeldBuff => {
    ctx.buff = g;
    ctx.stacks = frozen.get(g) ?? n;
    return { name: g.toString(), source: state.sourceOf.get(g) ?? "", left };
  };
  const named = (b: HeldBuff): boolean => b.name !== "";
  return [
    heldPools[0]!.filter(([g]) => !slot.equipped.has(g)).map(describe).filter(named),
    heldPools[1]!.map(describe).filter(named),
    heldPools[2]!.filter(([g]) => !state.enemy.equipped.has(g)).map(describe).filter(named),
  ];
}

const statReader = (row: StatRow) => (k: Stat | EnemyStat): number => row[k]!;

true;
