import { setPhaseMask, END_PHASES, capture, actionHook, runPhase } from "../score/phases.js";
import { setWatching, dodgeCheck, checkWrittenDodge, openWatch, watching, settleTransition, settleDodgeCheck } from "./transition.js";
import { ActionGroup, SWAP, SKIP, EveryOther, NO_VALID_DODGE, NO_VALID_JUMP, waitFor, CONTINUE, isPlainDodge, moveOf, DODGE, ANY_INTRO, resolvedIntro } from "../def/action.js";
import type { Action, Cooldown } from "../def/action.js";
import { isCast } from "../hooks/reads.js";
import { asSource } from "../hooks/stacks.js";
import { heldRosters, heldPoolsOf, checkPress, evaluate } from "../score/evaluate.js";
import type { Gear } from "../def/gear.js";
import { inputActions, swapInPress } from "./inputs.js";
import { pressOf } from "../def/rotation.js";
import { endHeld, dropPast, leaveField, queueHits, dropUncommitted, queueEnd, hitsLeft, endLeft, landHit, takeBehindNext, concertoFilledAt } from "./land.js";
import type { Result, ResolvedSnapshot } from "../score/result.js";
import { ctx, tagWordOf, resolving, pendingQueue } from "../state/runtime.js";
import type { State } from "../state/state.js";
import type { TeamMember } from "../state/member.js";
import { Cast, Input, Position, isDodge } from "../def/stats.js";
import { useDelays, DELAYS, Timing, BreakIntent } from "../def/actiondef.js";
import { unwrap, newStep, StepQueue, writtenPresses, nextWritten, takeQueued, isDue, queuedStep } from "./steps.js";
import type { Step } from "./steps.js";
import { sortByDue, dropUnspawned } from "../state/timed.js";
import type { Timed } from "../state/timed.js";

export let endRow: Result | null = null;
let endState: State | null = null;
export const endPools = new Map<number, (readonly [Gear, number, number])[][]>();
const endsAside = new WeakMap<State, [Result, Map<number, (readonly [Gear, number, number])[][]>]>();
function pressEnd(state: State, at: number): void {
  const row = endRow!;
  endRow = null;
  let pools: (readonly [Gear, number, number])[][] | null = null, from = at;
  if (at < state.real) {
    for (const [f, p] of endPools) {
      if (f > at || (pools !== null && f <= from)) continue;
      pools = p;
      from = f;
    }
  }
  endPools.clear();
  const slot = state.slots.find((s) => s.name === row.slot);
  if (!slot) return;
  const gone = state.gameOf(at) - state.gameOf(from);
  if (pools && gone)
    pools = pools.map((pool) => pool.map(([g, n, left]) => [g, n, left === 0 ? 0 : left - gone] as const)
    .filter(([, , left]) => left >= 0));
  const was = ctx.slot, wasState = ctx.state;
  ctx.state = state;
  ctx.slot = slot;
  const shown = row as unknown as ResolvedSnapshot;
  [shown.heldLocal, shown.heldGlobal, shown.heldEnemy] = heldRosters(state, slot, pools ?? heldPoolsOf(state, slot),
    false);
  ctx.buff = null;
  ctx.stacks = -1;
  ctx.slot = was;
  ctx.state = wasState;
  endHeld.add(row);
}
function shiftOffField(state: State, shift: number, from: number): void {
  for (const h of state.timed) {
    if (h.slot === state.presser || h.due <= from) continue;
    h.due = Math.max(from, h.due + shift);
  }
  state.slots.forEach((slot, i) => {
    if (i === state.presser) return;
    if (slot.endsAt > from) slot.endsAt = Math.max(from, slot.endsAt + shift);
    if (slot.transformUntil > from) slot.transformUntil = Math.max(from, slot.transformUntil + shift);
  });
  sortByDue(state.timed);
}
function closePress(state: State, action: Action, triggered: boolean, cut: boolean): void {
  const slot = state.slot;
  ctx.state = state;
  ctx.slot = slot;
  ctx.act = action;
  ctx.pressCut = cut;
  setPhaseMask(END_PHASES);
  ctx.actFrames = 0;
  ctx.triggered = triggered;
  ctx.tagWord = tagWordOf(action);
  ctx.overrideType = null; ctx.overrideSubtype = null; ctx.droppedCast = null;
  ctx.actionStamp++;
  state.expireBuffs(state.frame);
  capture(slot, state);
  ctx.mutHash = 0;
  actionHook(action.afterActionFn, 5);
  runPhase(5, false);
  ctx.buff = null;
  ctx.stacks = -1;
}
export function run(state: State, rotation: Action[], flush = false, until = Infinity): Result[] {
  if (flush) state.drainUntil = until;
  if (endState !== state) {
    if (endState && endRow) endsAside.set(endState, [endRow, new Map(endPools)]);
    const back = endsAside.get(state);
    endsAside.delete(state);
    endRow = back?.[0] ?? null;
    endPools.clear();
    if (back) for (const [f, p] of back[1]) endPools.set(f, p);
    endState = state;
  }
  const out: Result[] = [];
  PLAYING.push(out);
  const written: Step[] = [];
  for (const entry of rotation) {
    const group = entry instanceof ActionGroup ? entry : null;
    const members = group ? group.actions : [entry];
    for (let k = 0; k < members.length; k++) {
      const m = members[k]!;
      if (m instanceof ActionGroup) throw new Error(
        `${group!.name}: holds the group ${m.name} — cut the outer group instead`);
      const a = unwrap(m);
      const s = newStep(a, -1, null, group, group !== null && k === members.length - 1, null, false);
      s.timing = m.timing;
      s.timedFrame = m.timedFrame;
      s.breakIntent = m.breakIntent;
      written.push(s);
    }
  }
  const steps = new StepQueue(written);
  ctx.insideGroup = false;
  const nextWas = ctx.nextPresses;
  ctx.nextPresses = writtenPresses(steps);
  let spillGroup: ActionGroup | null = null;
  let guard = 0;
  while (steps.size || (flush && (state.timed.length || state.behindNext.length))) {
    if (++guard > 200000) throw new Error("action queue did not drain");
    if (flush && until < Infinity) {
      dropPast(state, until);
      if (!steps.size && !state.timed.length && !state.behindNext.length) break;
    }
    if (flush && !steps.size && state.behindNext.length) {
      steps.unshift(state.behindNext.splice(0).map((b) => newStep(b.action, b.slot, b.by, null, false, null, true,
        b.at)));
    }
    const ahead = steps.peek();
    const walking = ahead?.queued && !ahead.event ? state.real < state.playsTo : walk(state, steps, spillGroup);
    landDue(state, steps, spillGroup, flush && !steps.size, walking);
    if (!steps.size) continue;
    const up = steps.peek()!;
    if ((!up.queued || up.event) && state.real < state.playsTo) continue;
    const step = steps.take();
    if (state.frame >= state.fightEnd) continue;
    useDelays(state.slots[step.slot >= 0 ? step.slot : state.active]?.delays ?? null);
    if (step.at === undefined ? state.real > until : step.at > until) continue;
    const unswappable = flush && until < Infinity && step.event;
    if (step.closes) {
      runEnd(state, steps, step, spillGroup);
      continue;
    }
    if (endRow && !step.queued && step.slot < 0) pressEnd(state, step.at ?? state.real);
    const presses = step.action.cast !== Cast.None || step.action.bullets.length > 0 || !!step.action.resolveFn;
    const pressing = !step.queued && step.slot < 0 && presses && step.action !== SWAP &&
      step.action.cast !== Cast.Outro;
    const stillThere = pressing && !step.hold && step.action.cast !== Cast.Intro &&
      state.lastActor !== state.active && state.slot.standsAt(state.real);
    if (pressing && !stillThere && step.action !== CONTINUE && landBehind(state, steps, step)) continue;
    if (!step.queued && !step.hold && state.presser >= 0 && state.presser !== state.active) {
      paySwap(state, steps, step);
      continue;
    }
    if (stillThere) {
      takeControl(state, steps, step);
      continue;
    }
    if (!step.queued && !step.hold) {
      state.onField = state.active;
      state.presser = state.active;
    }
    spillGroup = step.group ?? step.spill;
    if (step.group) ctx.insideGroup = !step.end;
    const before = state.active;
    if (step.slot >= 0) state.active = step.slot;
    let action: Action | null = step.action;
    if (step.action.resolveFn) {
      ctx.state = state;
      ctx.slot = state.slot;
      action = resolving(step.action.resolveFn);
      while (action && action !== SKIP && action.resolveFn) action = resolving(action.resolveFn);
      if (!action) continue;
      if ((action === NO_VALID_DODGE || action === NO_VALID_JUMP) && step.slot < 0 && !step.queued) {
        throw new Error(`${state.slot.name}: no ${action === NO_VALID_JUMP ? "jump" : "dodge"} of theirs is valid `
          + `after ${state.lastOwn?.action.name ?? "their arrival"}`);
      }
      if (action === SKIP) {
        if (step.action instanceof EveryOther) state.slot.everyOther++;
        if (step.group) {
          while (steps.size && steps.peek()!.group === step.group) steps.take();
          ctx.insideGroup = false;
        }
        continue;
      }
    }
    if (step.slot < 0 && !step.queued && action.input === Input.SwapOut) {
      ctx.state = state;
      ctx.slot = state.slot;
      if (inputActions(state.slot, Input.SwapOut).includes(action) && !action.available()) {
        action = inputActions(state.slot, Input.SwapOut).find((a) => a !== SWAP && a.available()) ?? action;
      }
    }
    if (state.waitCut && step.slot < 0 && !step.queued) {
      const { frames, forPress, at } = state.waitCut;
      state.waitCut = null;
      steps.unshift([newStep(waitFor(frames, forPress), -1, null, null, false, null, false, at), step]);
      continue;
    }
    if (state.dodgeCut && step.slot < 0 && !step.queued) {
      const { action: move, at, out, delay } = state.dodgeCut;
      state.dodgeCut = null;
      const free = newStep(move, -1, null, null, false, null, false, at);
      free.dodge = { out, delay };
      steps.unshift([free, step]);
      continue;
    }
    if (state.breakCut && step.slot < 0 && !step.queued) {
      state.breakCut = false;
      const behind = state.lastOwn;
      if (behind && behind.member === state.slot.name && state.enemy.resonator?.takeBreak) {
        breakTaken(state, steps, step, action, behind, spillGroup);
        continue;
      }
    }
    if (step.slot < 0 && (isCast(action, Cast.Outro) || action.swapOut)) {
      const castAt = Math.max(state.real, state.playsTo);
      if (castAt < state.noSwapUntil) {
        steps.unshift([newStep(waitFor(Math.ceil(state.noSwapUntil - castAt), "No-swap frames"), -1, null, null, false,
          null, false), step]);
        continue;
      }
      const ready = !isCast(action, Cast.Outro) && state.swapTo >= 0 ? state.slots[state.swapTo]!.swapReadyAt : -1;
      if (castAt < ready) {
        steps.unshift([newStep(waitFor(Math.ceil(ready - castAt), "Swap cooldown"), -1, null, null, false, null, false),
          step]);
        continue;
      }
      const to = state.swapTo, swapIn = to >= 0 && !isCast(action, Cast.Outro) && (!state.inStart || state.toOpener);
      if (swapIn && arrivalWaits(state, steps, step, to, castAt, () => swapInOf(state, to))) continue;
    }
    if (step.slot < 0 && isCast(action, Cast.Outro) && outroWaits(state, steps, step, action)) continue;
    if (step.slot < 0 && action.plainSwap && !state.swapPaid &&
        !step.waited && DELAYS.precision > 0) {
      step.waited = true;
      steps.unshift([newStep(waitFor(DELAYS.precision, "Swap"), -1, null, null, false, null, false), step]);
      continue;
    }
    if (step.slot < 0 && action.plainSwap) {
      state.swapPaid = true;
      leaveField(state, state.slot);
    }
    if (step.slot < 0 && action.cooldown && cooldownWaits(state, steps, step, action, action.cooldown)) continue;
    if (step.action instanceof EveryOther) state.slot.everyOther++;
    if (pendingQueue.length) pendingQueue.length = 0;
    const by = step.by;
    const triggered = action.timing === Timing.Background || by !== null;
    const pressed = action;
    const written = !!step.timing && step.timing !== Timing.Resolver;
    const timing = written ? step.timing! : pressed.timing, timedFrame = written ? step.timedFrame ?? 0
      : pressed.timedFrame;
    if (step.slot < 0 && !step.queued && !triggered && (action.cast !== Cast.None || action.bullets.length > 0) &&
        !((action.castPriority ?? 0) >= 1)) {
      throw new Error(`${action.name}: pressed at cast priority ${action.castPriority ?? 0} — a press needs 1 or more`);
    }
    const mover = step.slot < 0 && !step.queued && by === null && pressed.input !== Input.None
      && (pressed.cast !== Cast.None || pressed.bullets.length > 0) ? state.slot : null;
    if (mover) checkPress(state, pressed, step.at ?? state.real);
    if (dodgeCheck && dodgeCheck.state === state && mover === dodgeCheck.owner) {
      if (isDodge(pressed.cast)) dodgeCheck.dodged = isPlainDodge(pressed);
      else checkWrittenDodge(state, pressed, step.at ?? state.real);
    }
    const left = step.action === CONTINUE ? state.slot.playing : null;
    const breaker = pressed.cast === Cast.TuneBreak && pressed.half === null ? state.slot : null;
    const whole = action;
    const splits = whole.splitsHit();
    const castAt = step.at ?? state.real, away = splits && whole.hitsAway();
    if (!step.into && (mover || pressed.castStamina)) state.stamina.press(state.gameOf(castAt), pressed.castStamina,
      pressed.totalFrames, pressed.staminaRate);
    let split: Timed[] | null = null, splitEnd: Timed | null = null;
    if (splits) {
      split = left ? hitsLeft(state, left) : queueHits(state, whole, castAt, away);
      action = action.castPart();
    }
    const n = state.slots.length, next = (state.active + state.outroDir + n) % n;
    if (isCast(action, Cast.Outro) && action.half !== "hit") {
      state.onField = next;
      leaveField(state, state.slots[state.active]!);
      state.slots[next]!.swapReadyAt = -Infinity;
      const real = Math.max(state.real, state.playsTo), at = state.gameOf(real);
      state.slots[next]!.handoffAt = at;
      state.lastHandoff = { from: state.slots[state.active]!.visitChain, real, at };
    }
    const now = state.real, field = state.onField;
    if (step.at !== undefined) state.setReal(step.at);
    if (step.away) state.onField = -1;
    ctx.pressFrames = step.frames ?? 0;
    ctx.pressStart = step.into?.realStarts ?? state.real;
    const watch = mover && !step.into && !step.dodge && splits && whole.totalFrames > 0 &&
      pressed.timing !== Timing.Summon && whole.cast !== Cast.Outro
      ? openWatch(state, steps, mover, pressed, whole, castAt, timing, timedFrame,
        step.breakIntent ?? BreakIntent.Default) : null;
    // One past the horizon, so the walk still reaches the horizon itself.
    if (watch) ctx.driveCut = () => watch.horizon + 1;
    else if (mover && pressed.timing === Timing.Summon) {
      const after = nextWritten(state, steps);
      if (after && after.timestop > 0 && after.timestopFrom === 0) ctx.driveCut = () => DELAYS.precision;
    }
    ctx.hitsLeft = step.into?.pending ?? 1;
    const result = evaluate(state, action, triggered, by);
    ctx.driveCut = null;
    const swapsOut = !!watch?.swaps;
    if (watch) {
      watch.row = result;
      watch.playsToBefore = state.playsTo;
      setWatching(watch);
    }
    if (step.into?.pending) step.into.pending--;
    ctx.hitsLeft = 1;
    if (action.plainSwap) state.onField = -1;
    if (unswappable) state.drainUntil = until = Math.max(until, state.playsTo);
    const motionAdd = ctx.offFieldShift, stamp = ctx.actionStamp;
    if (ctx.holdCut >= 0) {
      if (split && !swapsOut) split = dropUncommitted(state, split, whole, ctx.holdCut);
      ctx.holdCut = -1;
    }
    if (split && step.holdShift) {
      for (const h of split) h.due += step.holdShift;
      sortByDue(state.timed);
    }
    if (result.avg !== 0 || result.variantAvg) state.hits.push({ at: result.starts, slot: result.slot,
      member: result.member, avg: result.avg, variantAvg: result.variantAvg, res: step.into ?? result });
    if (ctx.offFieldShift !== 0) shiftOffField(state, ctx.offFieldShift, Math.max(now, ctx.offFieldFrom));
    if (split) splitEnd = (left && endLeft(state, left, swapsOut)) ??
      queueEnd(state, whole, split, castAt, swapsOut, away, triggered, step.holdShift ?? 0,
      !!watch);
    const stander = mover ?? breaker ?? state.slot;
    if (ctx.tracing) result.position = stander !== mover && !stander.standsAt(state.real) ? null
      : stander.position;
    if (breaker && pressed.endPosition !== null) breaker.position = pressed.endPosition;
    if (breaker && breaker.chainKept) {
      breaker.lastPress = breaker.chainKept;
      breaker.chainKept = null;
    }
    if (mover) {
      if (pressed.endPosition !== null) mover.position = pressed.endPosition;
      if (!pressed.swapOut || whole.totalFrames) {
        if (whole.cast === Cast.Intro) state.timed = dropUnspawned(state.timed, mover.playing, castAt);
        mover.lastPress = mover.chainKept ?? (pressed.keepsChain && mover.lastPress ? mover.lastPress : pressed);
        mover.playing = result;
        const outro = whole.cast === Cast.Outro;
        mover.endsAt = castAt + (swapsOut || outro ? whole.fieldFrames : ctx.actReal) + (step.holdShift ?? 0);
        mover.fades = outro;
        mover.transformUntil = whole.blocks.arrival ? castAt + whole.blocks.arrival + (step.holdShift ?? 0)
          : Math.min(mover.transformUntil, castAt);
      }
      mover.chainKept = null;
      if (whole.blocks.swap > 0) state.noSwapUntil = castAt + whole.blocks.swap + (step.holdShift ?? 0);
    }
    if (step.inputDelay) result.inputDelay = step.inputDelay;
    if (mover && !step.into) {
      result.cutAt = ctx.actReal;
      result.nextInput = nextWritten(state, steps)?.input ?? Input.None;
      result.timing = watch?.timing ?? timing;
      result.timedFrame = timedFrame;
      if (step.dodge) {
        result.cutAt = step.dodge.out;
        result.inputDelay = step.dodge.delay;
        const shown = result as Partial<ResolvedSnapshot>;
        if (shown.frames !== undefined) shown.frames = step.dodge.out;
        mover.endsAt = castAt + step.dodge.out;
      }
    }
    if (step.at !== undefined) {
      state.setReal(Math.max(now, state.real));
      state.onField = field;
    }
    if (step.into) {
      landHit(step.into, result, result.starts);
    } else {
      result.group = step.group;
      result.groupEnd = step.end;
      result.groupSpill = step.spill;
      result.queued = step.queued;
      if (split) {
        for (const h of split) h.into = result;
        result.pending = split.length;
        splitEnd!.into = result;
        result.action = whole;
      }
      out.push(result);
      if (ctx.tracing && !step.queued && step.slot < 0) {
        endRow = result;
        endPools.clear();
      }
      if (swapsOut) state.swapPaid = true;
      if (!step.queued && !triggered && !isCast(action, Cast.Outro)) {
        state.lastOwn = result;
        state.breakCut = false;
      }
    }
    if (step.slot >= 0 && state.active === step.slot) state.active = before;

    if (pendingQueue.length) {
      const from = split ? result.realStarts : result.ends;
      takeQueued(steps, spillGroup, step.at ?? (from < state.real ? from : undefined));
    }
    if (state.behindNext.length && !step.queued && !triggered && step.slot < 0) {
      const held = takeBehindNext(state, stamp, motionAdd);
      if (held.length) steps.unshift(held);
    }
  }
  ctx.nextPresses = nextWas;
  PLAYING.pop();
  return out;
}
// A run that throws never pops its rows: `runRotations()` reads the chain it threw in off here.
export const PLAYING: Result[][] = [];
function landDue(state: State, steps: StepQueue, spillGroup: ActionGroup | null, draining: boolean,
    walking: boolean): void {
  const timed = state.timed, first = draining && timed.length ? timed[0]!.due : 0, limit = draining ? first
    : state.real;
  let head = 0, anyDue = false;
  for (; head < timed.length && timed[head]!.due <= limit; head++)
    if (isDue(timed[head]!, draining, first, state.real, walking)) anyDue = true;
  if (!anyDue) return;
  const due: Timed[] = [];
  let w = 0;
  for (let k = 0; k < head; k++) {
    const h = timed[k]!;
    if (isDue(h, draining, first, state.real, walking)) due.push(h);
    else timed[w++] = h;
  }
  // In place: `splice` would allocate the entries it drops.
  for (let r = head; r < timed.length; r++) timed[w++] = timed[r]!;
  timed.length = w;
  const spill = ctx.insideGroup ? spillGroup : null;
  const landed: Step[] = [];
  for (const h of due) {
    if (h.action) {
      landed.push(newStep(h.action, h.slot, h.by, null, false, spill, true, h.due, h));
      continue;
    }
    const now = state.real;
    state.setReal(h.due);
    ctx.state = state;
    ctx.slot = state.slots[h.slot]!;
    h.apply?.();
    state.setReal(Math.max(now, draining ? h.due : state.real));
    for (const q of pendingQueue) landed.push(queuedStep(q, spillGroup, h.due));
    pendingQueue.length = 0;
  }
  steps.unshift(landed);
}
function runEnd(state: State, steps: StepQueue, step: Step, spillGroup: ActionGroup | null): void {
  const now = state.real, field = state.onField, before = state.active;
  state.active = step.slot;
  state.setReal(step.at!);
  if (step.away) state.onField = -1;
  ctx.pressFrames = step.frames ?? 0;
  ctx.pressStart = step.into?.realStarts ?? state.real;
  closePress(state, step.action, !!step.triggered, !!step.endCut);
  state.setReal(Math.max(now, state.real));
  state.onField = field;
  state.active = before;
  if (pendingQueue.length) takeQueued(steps, spillGroup, step.at);
}
function paySwap(state: State, steps: StepQueue, step: Step): void {
  const holdFn = state.slot.resonator?.holdFn;
  if (holdFn && step.slot < 0) {
    ctx.state = state;
    ctx.slot = state.slot;
    const hold = holdFn(step.action);
    if (hold) {
      steps.unshift([newStep(hold, state.presser, null, null, false, null, false, undefined, null, true), step]);
      return;
    }
  }
  if (state.swapPaid) {
    state.swapPaid = false;
    state.presser = state.active;
    steps.unshift([step]);
    return;
  }
  state.presser = state.active;
  state.playsTo = state.real;
  steps.unshift([step]);
}
function breakTaken(state: State, steps: StepQueue, step: Step, action: Action, behind: Result, spillGroup: ActionGroup
    | null): void {
  ctx.state = state;
  ctx.slot = state.slot;
  const enemy = state.enemy.resonator!;
  asSource(enemy, () => enemy.takeBreak!());
  if (moveOf(step.action) === DODGE && isPlainDodge(action) && isDodge(action.cast)) {
    state.slot.lastPress = action;
    if (step.end) {
      behind.groupEnd = true;
      behind.dodgeDropped = true;
    }
  } else steps.unshift([step]);
  if (pendingQueue.length) takeQueued(steps, spillGroup, undefined);
}
function outroWaits(state: State, steps: StepQueue, step: Step, outro: Action): boolean {
  const next = state.successor ? state.successorOf(state.slot.visitChain!) : null;
  const to = state.successor ? next?.slot ?? -1
    : (state.active + state.outroDir + state.slots.length) % state.slots.length;
  const into = to >= 0 ? state.slots[to]!.resonator : null;
  ctx.state = state;
  ctx.slot = state.slot;
  const hold = into?.holdFn && into.inputActions(Input.Intro).length ? into.holdFn(ANY_INTRO) : null;
  if (hold) {
    steps.unshift([newStep(hold, -1, null, null, false, null, false), step]);
    return true;
  }
  const castAt = Math.max(state.real, state.playsTo);
  const fill = concertoFilledAt(state, outro);
  if (fill !== null && fill > castAt) {
    steps.unshift([newStep(waitFor(fill - castAt, "Concerto"), -1, null, null, false, null, false), step]);
    return true;
  }
  const intro = !!into?.inputActions(Input.Intro).length;
  if (intro && arrivalWaits(state, steps, step, to, castAt, resolvedIntro)) return true;
  if (state.swapPaid) return false;
  state.playsTo = Math.max(state.real, state.playsTo);
  state.swapPaid = true;
  steps.unshift([step]);
  return true;
}
function cooldownWaits(state: State, steps: StepQueue, step: Step, action: Action, cd: Cooldown): boolean {
  ctx.state = state;
  ctx.slot = state.slot;
  const row = cooldownRow(state.slot, action, cd, state.frame);
  if (row) {
    steps.unshift([row, step]);
    return true;
  }
  state.slot.spendCooldown(cd, state.frame, action.cooldownFrames || undefined);
  return false;
}
function cooldownRow(member: TeamMember, press: Action, cd: Cooldown, now: number): Step | null {
  const s = member.cooldownAt(cd, now);
  if (s.charges > 0) return null;
  const other = inputActions(member, press.contest).some((a) => a !== press && a.ready(member) &&
    a.availableOn(member, null));
  const delay = other ? DELAYS.precision : 0;
  const row = newStep(cd.wait(s.next - now + delay, press.label), -1, null, null, false, null, false);
  if (delay) row.inputDelay = delay;
  return row;
}
function arrivalWaits(state: State, steps: StepQueue, step: Step, to: number, castAt: number, read: () => Action
    | null): boolean {
  const member = state.slots[to]!, was = ctx.slot;
  ctx.state = state;
  ctx.slot = member;
  try {
    const press = resolving(read), cd = press?.cooldown;
    const row = cd ? cooldownRow(member, press!, cd, state.gameOf(castAt)) : null;
    if (!row) return false;
    steps.unshift([row, step]);
    return true;
  } finally {
    ctx.slot = was;
  }
}
export function swapInOf(state: State, i: number): Action | null {
  if (state.slots[i]!.standsAt(Math.max(state.real, state.playsTo))) return null;
  return swapInAt(state, i);
}
export function swapInAt(state: State, i: number): Action | null {
  const from = state.lastActor;
  const at = (from >= 0 && !state.inStart ? state.slots[from]!.position : null) ?? Position.Grounded;
  ctx.state = state;
  const want = swapInPress(state.slots[i]!, at);
  return want && pressOf(want);
}
function takeControl(state: State, steps: StepQueue, step: Step): void {
  state.lastActor = state.active;
  if (step.action === CONTINUE) {
    steps.unshift([step]);
    return;
  }
  const input = DELAYS.precision + (step.action.heldInput ? DELAYS.holdBuffer : 0);
  state.timed = dropUnspawned(state.timed, state.slot.playing, state.real + input);
  if (input) steps.unshift([newStep(waitFor(input, "Input"), -1, null, null, false, null, false), step]);
  else steps.unshift([step]);
}
function landBehind(state: State, steps: StepQueue, step: Step): boolean {
  const owner = state.active, now = state.real;
  let behind = false;
  for (const h of state.timed) {
    if (!h.behind || h.slot !== owner || h.due <= now) continue;
    behind = true;
    break;
  }
  if (!behind) return false;
  const ends = state.timed.filter((h) => h.behind && h.slot === owner && h.due > now);
  const open = state.timed.filter((h) => ends.some((e) => e === h || (h.into !== null && h.into === e.into &&
    (h.at ?? h.due) <= now)));
  if (!open.length) return false;
  state.timed = state.timed.filter((h) => !open.includes(h));
  open.sort((a, b) => Number(!!a.closes) - Number(!!b.closes) || a.due - b.due);
  steps.unshift([...open.map((h) => newStep(h.action!, h.slot, h.by, null, false, null, true, now, h)), step]);
  return true;
}
export function walk(state: State, steps: StepQueue, spillGroup: ActionGroup | null): boolean {
  while (state.real < state.playsTo) {
    settleTransition(state);
    settleDodgeCheck(state);
    if (state.real >= state.playsTo) break;
    const next = state.timed.length ? state.timed[0]!.due : Infinity;
    const from = state.real;
    const ahead = Math.min(state.nextFreezeAfter(from), state.motionFrom > from ? state.motionFrom : Infinity);
    const watched = watching?.state !== state ? Infinity : watching.strideTo > from ? watching.strideTo : from + 1;
    const to = Math.min(next < state.playsTo ? Math.max(from, next) : state.playsTo, ahead, watched);
    const thaw = Math.min(to, from + state.frozenFrom(from)), gameFrom = state.frame;
    const stop = Math.max(0, Math.min(to, state.motionUntil) - Math.max(thaw, state.motionFrom));
    ctx.state = state;
    ctx.slot = state.slot;
    state.runTicks(gameFrom, state.gameOf(to), stop, thaw);
    state.setReal(to);
    state.expireBuffs(state.frame);
    if (endRow) {
      const slot = state.slots.find((s) => s.name === endRow!.slot);
      if (slot) endPools.set(to, heldPoolsOf(state, slot));
    }
    if (pendingQueue.length) takeQueued(steps, spillGroup, undefined);
    if (to < state.playsTo) return true;
  }
  return false;
}
