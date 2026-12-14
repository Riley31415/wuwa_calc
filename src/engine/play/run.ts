/** `run()`: plays one visit's steps on the clock — casts, queued hits, ends, swaps, waits and breaks. */
import { setPhaseMask, END_PHASES, capture, actionHook, runPhase } from "../score/phases.js";
import { setWatching, dashCheck, checkWrittenDash, openWatch, watching, settleTransition, settleDashCheck } from "./transition.js";
import { ActionGroup, SWAP, SKIP, EveryOther, NO_VALID_DASH, NO_VALID_JUMP, waitFor, isPlainDash, moveOf, DASH, ANY_INTRO, resolvedIntro } from "../def/action.js";
import type { Action, Cooldown } from "../def/action.js";
import { isGenre } from "../hooks/reads.js";
import { asSource } from "../hooks/stacks.js";
import { heldRosters, heldPoolsOf, checkPress, evaluate } from "../score/evaluate.js";
import type { Gear } from "../def/gear.js";
import { inputActions, swapInPress } from "./inputs.js";
import { pressOf } from "../def/rotation.js";
import { FREE_INTRO } from "../def/markers.js";
import { endHeld, dropPast, leaveField, queueHits, dropUncommitted, queueEnd, landHit, takeBehindNext, concertoFilledAt } from "./land.js";
import type { Result, ResolvedSnapshot } from "../score/result.js";
import { ctx, tagWordOf, resolving, pendingQueue } from "../state/runtime.js";
import type { State } from "../state/state.js";
import type { TeamMember } from "../state/member.js";
import { Genre, Input, DESPAWN_TIME, Position } from "../def/stats.js";
import { useDelays, DELAYS, Timing, BreakIntent } from "../def/actiondef.js";
import { unwrap, newStep, StepQueue, writtenPresses, nextWritten, takeQueued, isDue, queuedStep } from "./steps.js";
import type { Step } from "./steps.js";
import { sortByDue } from "../state/timed.js";
import type { Timed } from "../state/timed.js";

/* Traced only: a written step's row shows the buffs held where its press ends — the frame the next
 * written step is cast on, its cut and any delay in — not at its last hit. */
/** The last written step's row, waiting on that frame; null untraced. */
export let endRow: Result | null = null;
let endState: State | null = null;
/** The pools as each frame walked meanwhile left them, by real frame: for a next step cast at a frame
 *  the clock has already passed (a free dash, a cut's wait row). */
export const endPools = new Map<number, (readonly [Gear, number, number])[][]>();
const endsAside = new WeakMap<State, [Result, Map<number, (readonly [Gear, number, number])[][]>]>();
/** `endRow`'s buffs as held at real frame `at`: live, or off the walked frame at or before it. */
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
  // a walked frame's timers run on to `at`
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
/** `slot`'s bars — energy, concerto, forte 1-5 — in one scratch array, read before anything banks again. */
const BARS = [0, 0, 0, 0, 0, 0, 0];
/** A press's motion stop on every inactive resonator's queued hits (`ctx.offFieldShift`, the real
 *  frames it held them past the hold already standing): each due after its cast at `from` comes
 *  that much later. Time stop moves none of them: animations play on through it. */
function shiftOffField(state: State, shift: number, from: number): void {
  for (const h of state.timed) {
    if (h.slot === state.presser || h.due <= from) continue;
    // a hold cut short gives back what it held, never past where the new one starts
    h.due = Math.max(from, h.due + shift);
  }
  sortByDue(state.timed);
}
/** The end of a split press, where its animation (or its cut) runs out: afterAction() alone, over
 *  the roster as it stands, with no row of its own. */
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
  ctx.overrideType = null; ctx.overrideSubtype = null; ctx.droppedGenre = null;
  ctx.actionStamp++;
  // a press ending on the frame a buff runs out no longer has it
  state.expireBuffs(state.frame);
  capture(slot, state);
  ctx.mutHash = 0;
  actionHook(action.afterActionFn, 5);
  runPhase(5, false);
  ctx.buff = null;
  ctx.stacks = -1;
}
/** `until`: a flush's end — what would land after that real frame, queued on the way included, never does. */
export function run(state: State, rotation: Action[], flush = false, until = Infinity): Result[] {
  if (flush) state.drainUntil = until;
  // a row waiting is its own fight's: another's run in between (a probe) sets it aside till it is back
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
  // held until this run returns: one that throws leaves its rows here for the fight's log so far
  PLAYING.push(out);
  // The steps to play (`StepQueue`): each rotation entry (`slot` -1: run on whoever is active when
  // its turn comes), and each queued follow-up put in right behind whatever queued it. An
  // ActionGroup is expanded here, before anything runs: from this point down only real casts
  // exist, and a group survives purely as the `group`/`end` tags the report reads back off each result.
  // a timed step plays its own Action
  const written: Step[] = [];
  for (const entry of rotation) {
    const group = entry instanceof ActionGroup ? entry : null;
    const members = group ? group.actions : [entry];
    for (let k = 0; k < members.length; k++) {
      const m = members[k]!;
      // a group expands one level: a cut group inside another is written cut on the outer one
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
  // The group whose beat is still resolving — its own members, then the follow-ups they queued,
  // the last member's included. Every cast spliced in while this stands is that group's spill, and
  // the next rotation entry (or an engine event) clears it.
  let spillGroup: ActionGroup | null = null;
  let guard = 0;
  while (steps.size || (flush && (state.timed.length || state.behindNext.length))) {
    // a watched transition walks a frame at a time
    if (++guard > 200000) throw new Error("action queue did not drain");
    // the fight's end: nothing is coming to cast behind, so what waited for it is cast now — and
    // whatever would land past the end is dropped as it is queued
    if (flush && until < Infinity) {
      dropPast(state, until);
      if (!steps.size && !state.timed.length && !state.behindNext.length) break;
    }
    if (flush && !steps.size && state.behindNext.length) {
      steps.unshift(state.behindNext.splice(0).map((b) => newStep(b.action, b.slot, b.by, null, false, null, true,
        b.at)));
    }
    // whatever is already queued plays before the clock moves on, but an engine event, which
    // waits out the press playing (`queueEvent()`)
    const ahead = steps.peek();
    const walking = ahead?.queued && !ahead.event ? state.real < state.playsTo : walk(state, steps, spillGroup);
    // a flush's end plays out what is left on the clock a frame at a time, in its own order
    landDue(state, steps, spillGroup, flush && !steps.size, walking);
    if (!steps.size) continue;
    // a rotation press waits for the last one to finish playing: the walk only stopped short of it
    // to land what fell due on the way
    const up = steps.peek()!;
    if ((!up.queued || up.event) && state.real < state.playsTo) continue;
    const step = steps.take();
    // the fight is cut at its time limit: from then on nothing is pressed at all
    if (state.frame >= state.fightEnd) continue;
    // the presser's own delays (their rotation's), a step of the slot it names or of whoever is active
    useDelays(state.slots[step.slot >= 0 ? step.slot : state.active]?.delays ?? null);
    // the fight is over at its end: nothing is cast past it (a break queued behind the last outro) —
    // but one cast by then that can't be swapped out of plays out, and the end waits for it
    if (step.at === undefined ? state.real > until : step.at > until) continue;
    const unswappable = flush && until < Infinity && step.event;
    if (step.closes) {
      runEnd(state, steps, step, spillGroup);
      continue;
    }
    // the last written step's press ends where this one is cast
    if (endRow && !step.queued && step.slot < 0) pressEnd(state, step.at ?? state.real);
    // a member pressing again is done with any press of theirs still playing on behind a swap: its end
    // lands now, ahead of the new cast, behind the hits a hold kept past their own frame — the hits
    // still to come stay where they are, the kit's to cut (an Outro or SWAP is the swap-out itself)
    // ...a real press: a wait (a cooldown's, a handoff's) has no cast and no bullets, and presses nothing
    const presses = step.action.genre !== Genre.None || step.action.bullets.length > 0 || !!step.action.resolveFn;
    if (!step.queued && step.slot < 0 && presses && step.action !== SWAP && step.action.genre !== Genre.Outro) {
      if (landBehind(state, steps, step)) continue;
    }
    // A new resonator's first press takes the field: a plain handoff costs nothing, charged to the row that
    // handed the field over. The buff clocks run through them, and what a tick queues there plays
    // ahead of the press.
    if (!step.queued && !step.hold && state.presser >= 0 && state.presser !== state.active) {
      paySwap(state, steps, step);
      continue;
    }
    // the field is whoever makes the next press: a swap hands nothing over, the next press takes it
    if (!step.queued && !step.hold) {
      state.onField = state.active;
      state.presser = state.active;
    }
    spillGroup = step.group ?? step.spill;
    // A follow-up spliced in between two members is still *inside* the group, so this only moves on
    // a member's own row: set on every member but the last, cleared by the last. That is what lets
    // the bar fill part-way through a group and still break only on the cast that ends it.
    if (step.group) ctx.insideGroup = !step.end;
    const before = state.active;
    if (step.slot >= 0) state.active = step.slot;
    let action: Action | null = step.action;
    if (step.action.resolveFn) {
      // a marker reads state via the "current" pointers, same as any other kit logic — evaluate()
      // sets them again immediately after anyway, so no save/restore needed here
      ctx.state = state;
      ctx.slot = state.slot;
      action = resolving(step.action.resolveFn);
      // a resolver may give another (Havoc Rover's Outro-or-swap gives `SWAP`): resolved down to the press it plays
      while (action && action !== SKIP && action.resolveFn) action = resolving(action.resolveFn);
      // an `everyOther()` reached for real, not peeked at: its count moves on, play or skip
      if (step.action instanceof EveryOther) state.slot.everyOther++;
      // resolved to no cast at all this step (deferred onto a later one — see `queueOnIntro()`)
      if (!action) continue;
      // a DASH or JUMP with none of the member's valid here: they can't
      if ((action === NO_VALID_DASH || action === NO_VALID_JUMP) && step.slot < 0 && !step.queued) {
        throw new Error(`${state.slot.name}: no ${action === NO_VALID_JUMP ? "jump" : "dash"} of theirs is valid `
          + `after ${state.lastOwn?.action.name ?? "their arrival"}`);
      }
      // skipped, and the rest of its group with it
      if (action === SKIP) {
        if (step.group) {
          while (steps.size && steps.peek()!.group === step.group) steps.take();
          ctx.insideGroup = false;
        }
        continue;
      }
    }
    // a written Outro of the kit's own that isn't valid gives way to whichever of its Outros is (its Unison
    // form while Unison is held), else plays as written
    if (step.slot < 0 && !step.queued && action.input === Input.SwapOut) {
      ctx.state = state;
      ctx.slot = state.slot;
      if (inputActions(state.slot, Input.SwapOut).includes(action) && !action.available()) {
        action = inputActions(state.slot, Input.SwapOut).find((a) => a !== SWAP && a.available()) ?? action;
      }
    }
    // what the watch cut past the animation and an input (`applyCut()`): waited out on a row of its own
    if (state.waitCut && step.slot < 0 && !step.queued) {
      const { frames, forPress, at } = state.waitCut;
      state.waitCut = null;
      // played at the frame the press stopped, which the clock has already passed (as the free dash is)
      steps.unshift([newStep(waitFor(frames, forPress), -1, null, null, false, null, false, at), step]);
      continue;
    }
    // the free dash the watch cut for (`applyCut()`): cast where it cut, unwatched, the step behind it
    if (state.dashCut && step.slot < 0 && !step.queued) {
      const { action: move, at, out, delay } = state.dashCut;
      state.dashCut = null;
      const free = newStep(move, -1, null, null, false, null, false, at);
      free.dash = { out, delay };
      steps.unshift([free, step]);
      continue;
    }
    // the break the watch cut for (`applyCut()`) plays as the rotation's next step comes up: in a written
    // dodge's place, else ahead of the step — a swap's Outro or SWAP still after it
    if (state.breakCut && step.slot < 0 && !step.queued) {
      state.breakCut = false;
      const behind = state.lastOwn;
      if (behind && behind.member === state.slot.name && state.enemy.resonator?.takeBreak) {
        breakTaken(state, steps, step, action, behind, spillGroup);
        continue;
      }
    }
    // a swap or an Outro waits out the banked no-swap frames (`State.noSwapUntil`), on a row of its own
    if (step.slot < 0 && (isGenre(action, Genre.Outro) || action.input === Input.SwapOut)) {
      const castAt = Math.max(state.real, state.playsTo);
      if (castAt < state.noSwapUntil) {
        steps.unshift([newStep(waitFor(Math.ceil(state.noSwapUntil - castAt), "No-swap frames"), -1, null, null, false,
          null, false), step]);
        continue;
      }
      // ...and a plain SWAP the swap cooldown of whoever it brings in (`State.swapTo`), on a row of its own too
      const ready = !isGenre(action, Genre.Outro) && state.swapTo >= 0 ? state.slots[state.swapTo]!.swapReadyAt : -1;
      if (castAt < ready) {
        steps.unshift([newStep(waitFor(Math.ceil(ready - castAt), "Swap cooldown"), -1, null, null, false, null, false),
          step]);
        continue;
      }
      // ...and the press they swap in on its cooldown, where they open a SWAPIN chain (not a start section's)
      const to = state.swapTo, swapIn = to >= 0 && !isGenre(action, Genre.Outro) && (!state.inStart || state.toOpener &&
        !FREE_INTRO.on);
      if (swapIn && arrivalWaits(state, steps, step, to, castAt, () => swapInOf(state, to, castAt))) continue;
    }
    if (step.slot < 0 && isGenre(action, Genre.Outro) && outroWaits(state, steps, step, action)) continue;
    // a SWAP is the swap itself: after a watched swap, that press's own delay is the handoff; else the swap
    // delay is waited out on a row of its own first
    if (step.slot < 0 && action.input === Input.SwapOut && action.genre !== Genre.Outro && !state.swapPaid &&
        !step.waited && DELAYS.precision > 0) {
      step.waited = true;
      steps.unshift([newStep(waitFor(DELAYS.precision, "Swap"), -1, null, null, false, null, false), step]);
      continue;
    }
    if (step.slot < 0 && action.input === Input.SwapOut && action.genre !== Genre.Outro) {
      state.swapPaid = true;
      leaveField(state, state.slot);
    }
    // a rotation entry with no charge left waits it out on a row of its own, spliced in ahead of
    // it so whatever the wait queues runs first, and then comes round again
    if (step.slot < 0 && action.cooldown && cooldownWaits(state, steps, step, action, action.cooldown)) continue;
    if (pendingQueue.length) pendingQueue.length = 0;
    // "not really this resonator's own turn" rows the report dims: a follow-up the engine itself
    // queued (Phrolova's Hecate procs, Cantarella's Jolt, ...), a rotation marker or a cast that
    // declares itself one, and an outro (a handoff, not an attack).
    // An engine-level event is not one by virtue of being an event — `queueEvent` says where a cast
    // lands and on whom, not whose press it is (Hiyuki's Stage 3 is an event *and* a press of her
    // own). A Tune Break declares itself one instead, the way the markers do, so every per-action
    // clock passes it over without knowing it by name — see tunebreak.ts.
    // Handed to evaluate() rather than stamped on the result after: gear reacting mid-action
    // needs it too (tunebreak.ts's own watcher won't auto-fire off one) — see triggeredAction().
    // A summon echo is a press of its wearer like any other, its own 8 frames.
    const by = step.by;
    // an OFF_FIELD press, an Outro (a handoff), or anything with a source to name, is nobody's press
    const triggered = action.timing === Timing.Background || by !== null;
    const pressed = action;
    // the timing the step wrote, else (a resolver's place, a queued press) the press's own
    const written = !!step.timing && step.timing !== Timing.Resolver;
    const timing = written ? step.timing! : pressed.timing, timedFrame = written ? step.timedFrame ?? 0
      : pressed.timedFrame;
    // nothing is cast at priority 0, the floor any press has to beat; what the engine queues aside is no
    // press, nor a wait (no cast, no hits)
    if (step.slot < 0 && !step.queued && !triggered && (action.genre !== Genre.None || action.bullets.length > 0) &&
        !((action.castPriority ?? 0) >= 1)) {
      throw new Error(`${action.name}: pressed at cast priority ${action.castPriority ?? 0} — a press needs 1 or more`);
    }
    // a member's own press off the rotation, OFF_FIELD ones aside: what it follows and where they stand
    const mover = step.slot < 0 && !step.queued && by === null && pressed.input !== Input.Background
      && (pressed.genre !== Genre.None || pressed.bullets.length > 0) ? state.slot : null;
    if (mover) checkPress(state, pressed, step.at ?? state.real);
    // the press after a written dash comes out: as soon without the dash, it throws (`checkWrittenDash()`)
    if (dashCheck && dashCheck.state === state && mover === dashCheck.owner) {
      if (pressed.genre === Genre.Dash) dashCheck.dashed = isPlainDash(pressed);
      else checkWrittenDash(state, pressed, step.at ?? state.real);
    }
    const breaker = pressed.genre === Genre.TuneBreak && pressed.half === null ? state.slot : null;
    // a press that takes time casts now and queues each hit on the time-ordered queue at its own
    // frame, and its end where it runs out
    const whole = action;
    const splits = whole.splitsHit();
    const castAt = step.at ?? state.real, away = splits && whole.hitsAway();
    // a transform holds its owner through its window, even swapped out; their own next press ends it
    if (step.slot < 0 && !step.queued && whole.input !== Input.SwapOut && whole.genre !== Genre.Outro) {
      const held = whole.blocks.morph - 1;
      const slot = state.slot;
      if (held >= 0) slot.transformUntil = state.gameOf(castAt + held + 1);
      else if (slot.transformUntil > state.gameOf(castAt)) slot.transformUntil = state.gameOf(castAt);
    }
    let split: Timed[] | null = null, splitEnd: Timed | null = null;
    if (splits) {
      split = queueHits(state, whole, castAt, away);
      action = action.castPart();
    }
    // an Outro hands the field on as it is cast
    const n = state.slots.length, next = (state.active + state.outroDir + n) % n;
    if (isGenre(action, Genre.Outro) && action.half !== "hit") {
      state.onField = next;
      // an Intro answers the Outro: it bypasses the swap cooldown and clears it
      leaveField(state, state.slots[state.active]!);
      state.slots[next]!.swapReadyAt = -Infinity;
      const handoff = state.gameOf(Math.max(state.real, state.playsTo));
      state.slots[next]!.arrive(handoff);
      state.lastHandoff = { from: state.slots[state.active]!.visitChain, at: handoff };
    }
    // a landing hit is played at its own frame, then the clock goes back to where the fight is —
    // a split one off field whoever holds it: its owner left on the press it split from
    const now = state.real, field = state.onField;
    if (step.at !== undefined) state.setReal(step.at);
    if (step.away) state.onField = -1;
    ctx.pressFrames = step.frames ?? 0;
    ctx.pressStart = step.into?.realStarts ?? state.real;
    // a press plays the cut the engine finds from its timing into the next written press,
    // watched as the fight plays (`TransitionWatch`): it holds the field until that cut comes
    const watch = mover && !step.into && !step.dash && splits && whole.animFrames > 0 &&
      pressed.timing !== Timing.Summon && whole.genre !== Genre.Outro
      ? openWatch(state, steps, mover, pressed, whole, castAt, timing, timedFrame,
        step.breakIntent ?? BreakIntent.Default) : null;
    // held one frame past its horizon, so the walk reaches the horizon itself
    if (watch) ctx.driveCut = () => watch.horizon + 1;
    // a summon's caster slow ends as a time stop starts: into one from the next press's first frame it is cut
    // as an instant one is, the input's precision in
    else if (mover && pressed.timing === Timing.Summon) {
      const after = nextWritten(state, steps);
      if (after && after.timestop > 0 && after.timestopFrom === 0) ctx.driveCut = () => DELAYS.precision;
    }
    ctx.hitsLeft = step.into?.pending ?? 1;
    const result = evaluate(state, action, triggered, by);
    ctx.driveCut = null;
    // a watched swap cuts nothing: its press plays on behind it to its end
    const swapsOut = !!watch?.swaps;
    if (watch) {
      watch.row = result;
      watch.playsToBefore = state.playsTo;
      setWatching(watch);
    }
    if (step.into?.pending) step.into.pending--;
    ctx.hitsLeft = 1;
    // SWAP takes its owner off the field, as an Outro does: whoever presses next takes it
    if (action.input === Input.SwapOut && action.genre !== Genre.Outro) state.onField = -1;
    if (unswappable) state.drainUntil = until = Math.max(until, state.playsTo);
    const motionAdd = ctx.offFieldShift, stamp = ctx.actionStamp;
    // ...and a bullet it let go of before its commit never lands
    if (ctx.holdCut >= 0) {
      // a solved swap cuts nothing: its press plays on behind it
      if (split && !swapsOut) split = dropUncommitted(state, split, whole, ctx.holdCut);
      ctx.holdCut = -1;
    }
    // cast behind a press that stopped motion on its frame, it is held by that the way everything
    // off field already playing was
    if (split && step.holdShift) {
      for (const h of split) h.due += step.holdShift;
      sortByDue(state.timed);
    }
    // what this evaluation dealt, at the frame it landed: what the rotations' damage is summed from
    if (result.avg !== 0 || result.variantAvg) state.hits.push({ at: result.starts, slot: result.slot,
      member: result.member, avg: result.avg, variantAvg: result.variantAvg, res: step.into ?? result });
    if (ctx.offFieldShift !== 0) shiftOffField(state, ctx.offFieldShift, Math.max(now, ctx.offFieldFrom));
    // each hit carries its press's length, and the end (afterAction) is where the press stops: a cut
    // one at its cut and delay, ahead of any committed hit still to land, else past its last hit
    if (split) splitEnd = queueEnd(state, whole, split, castAt, swapsOut, away, triggered, step.holdShift ?? 0,
      !!watch);
    // where its member stood as it was cast — one off field this long past their last press has
    // despawned (null), as an arrival would find them
    const stander = mover ?? breaker ?? state.slot;
    if (ctx.tracing) result.position = stander !== mover && state.real - stander.endsAt >= DESPAWN_TIME ? null
      : stander.position;
    // a Tune Break is nobody's press, but it moves who casts it
    if (breaker && pressed.endPosition !== null) breaker.position = pressed.endPosition;
    // ...and what its press-maker's next press follows, where it says (`chainAs()`)
    if (breaker && breaker.chainKept) {
      breaker.lastPress = breaker.chainKept;
      breaker.chainKept = null;
    }
    if (mover) {
      // the chain follows the press, what it stood in for (`chainAs()`), or for a summon echo the one before it
      mover.lastPress = mover.chainKept ?? (pressed.keepsChain && mover.lastPress ? mover.lastPress : pressed);
      mover.lastCast = pressed;
      mover.chainKept = null;
      // where it leaves its owner; a watched press cut within an input's precision is put back (`applyCut()`)
      if (pressed.endPosition !== null) mover.position = pressed.endPosition;
      // where the press itself stops — a swap plays it on to its animation's end, a cut at its cut —
      // whatever of its hits lands after: past that they are no longer standing there
      mover.endsAt = castAt + (swapsOut ? whole.animFrames : ctx.actReal) + (step.holdShift ?? 0);
      // its no-swap frames bank, past any cut out of it
      if (whole.blocks.swap > 0) state.noSwapUntil = castAt + whole.blocks.swap + (step.holdShift ?? 0);
    }
    // a wait's input precision, shown apart in its time hover
    if (step.inputDelay) result.inputDelay = step.inputDelay;
    // where the next written press started, and its input: what the row's tag box reads
    if (mover && !step.into) {
      result.cutAt = ctx.actReal;
      result.nextInput = nextWritten(state, steps)?.input ?? Input.Background;
      // the timing it played at: an unwritten one as the watch resolved it, an insta swap as written
      result.timing = timing === Timing.InstaSwap ? timing : watch?.timing ?? timing;
      result.timedFrame = timedFrame;
      // a free dash hands over where the watch found the next press comes out behind it
      if (step.dash) {
        result.cutAt = step.dash.out;
        result.inputDelay = step.dash.delay;
        const shown = result as Partial<ResolvedSnapshot>;
        if (shown.frames !== undefined) shown.frames = step.dash.out;
        mover.endsAt = castAt + step.dash.out;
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
      // one row stands for the whole press, in cast order: each hit adds itself in as it lands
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
      // a watched swap's own delay is the swap's: the Outro or SWAP after it pays none
      if (swapsOut) state.swapPaid = true;
      if (!step.queued && !triggered && !isGenre(action, Genre.Outro)) {
        state.lastOwn = result;
        state.breakCut = false;
      }
    }
    // a queued follow-up's own turn doesn't stick — restore whoever was actually active,
    // unless the follow-up was itself an outro (genuinely advances the team)
    if (step.slot >= 0 && state.active === step.slot) state.active = before;

    if (pendingQueue.length) {
      // spliced in right after the action that queued them, i.e. at the read cursor. A follow-up
      // is never one of the casts a group names, whatever it was queued from; it belongs to
      // whatever beat spawned it — an engine event to nobody (`queueEvent`)
      // a follow-up lands with whatever queued it: a hit at its own frame (a tick's, a queued hit's),
      // a cast at its cast, a whole press at its hit rather than after the rest of its frames
      const from = split ? result.realStarts : result.ends;
      takeQueued(steps, spillGroup, step.at ?? (from < state.real ? from : undefined));
    }
    // what waited for the next rotation press is cast right behind it, on its own frame
    // (`queueOnBehindNext()`) — never behind the press that queued it
    if (state.behindNext.length && !step.queued && !triggered && step.slot < 0) {
      const held = takeBehindNext(state, stamp, motionAdd);
      if (held.length) steps.unshift(held);
    }
  }
  ctx.nextPresses = nextWas;
  PLAYING.pop();
  return out;
}
/** The rows of every `run()` still playing, outermost first: a run that threw never takes its own off,
 *  so `runRotations()` reads the chain it threw in here, then trims the stack back. */
export const PLAYING: Result[][] = [];
/* `run()`'s rarer turns, each a function of its own so the loop itself stays small; the ones
 * returning true have queued what plays first, and the loop moves on. */
/** Land what fell due on the clock: a hit whose time has come lands before the next cast, at its own
 *  frame — but one landing off field (an Outro's, an insta swap's) due on the very frame the next press
 *  starts lands after it, so the incoming Intro is cast first. `draining`: a flush's end, playing out
 *  what is left a frame at a time. */
function landDue(state: State, steps: StepQueue, spillGroup: ActionGroup | null, draining: boolean,
    walking: boolean): void {
  // the clock is kept in due order, so what can be due is a run at its head
  const timed = state.timed, first = draining && timed.length ? timed[0]!.due : 0, limit = draining ? first
    : state.real;
  let head = 0, anyDue = false;
  for (; head < timed.length && timed[head]!.due <= limit; head++)
    if (isDue(timed[head]!, draining, first, state.real, walking)) anyDue = true;
  if (!anyDue) return;
  // the due ones leave the head in place, the rest keeping their order
  const due: Timed[] = [];
  let w = 0;
  for (let k = 0; k < head; k++) {
    const h = timed[k]!;
    if (isDue(h, draining, first, state.real, walking)) due.push(h);
    else timed[w++] = h;
  }
  // compacted in place: `splice` would allocate the entries it drops
  for (let r = head; r < timed.length; r++) timed[w++] = timed[r]!;
  timed.length = w;
  // one landing mid-group is that group's spill, like any follow-up there, so its row stays whole
  const spill = ctx.insideGroup ? spillGroup : null;
  const landed: Step[] = [];
  for (const h of due) {
    if (h.action) {
      landed.push(newStep(h.action, h.slot, h.by, null, false, spill, true, h.due, h));
      continue;
    }
    // a function on the clock (a heal tick's, a kit's scheduled one) runs on its slot at its
    // frame, no row of its own — and what it queues plays there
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
/** A split press's end, at its own frame on its owner: afterAction, then what it queued. */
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
/** A new resonator's first press takes the field: a plain handoff costs nothing (a watched swap paid its own
 *  delay already), and the row that handed the field over carries none. The buff clocks run through them, and what a
 *  tick queues there plays
 *  ahead of the press, which comes round again. */
function paySwap(state: State, steps: StepQueue, step: Step): void {
  // a kit that keeps the field waiting (`ResonatorDef.holdBefore`) has the one leaving wait on
  // a row of their own before the swap — an Outro's was asked ahead of the Outro itself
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
    // an Outro or a watched swap handed over: the swap was paid before it
    state.swapPaid = false;
    state.presser = state.active;
    steps.unshift([step]);
    return;
  }
  state.presser = state.active;
  state.playsTo = state.real;
  steps.unshift([step]);
}
/** The break the watch cut `behind` for, played as `step` comes up: in a written plain dodge's place (the dodge
 *  still what the next press follows, the group it closed closing on `behind`), else ahead of `step`. */
function breakTaken(state: State, steps: StepQueue, step: Step, action: Action, behind: Result, spillGroup: ActionGroup
    | null): void {
  ctx.state = state;
  ctx.slot = state.slot;
  const enemy = state.enemy.resonator!;
  asSource(enemy, () => enemy.takeBreak!());
  if (moveOf(step.action) === DASH && isPlainDash(action) && action.genre === Genre.Dash) {
    state.slot.lastPress = state.slot.lastCast = action;
    if (step.end) {
      behind.groupEnd = true;
      behind.dashDropped = true;
    }
  } else steps.unshift([step]);
  if (pendingQueue.length) takeQueued(steps, spillGroup, undefined);
}
/** An Outro waits, on the outgoing member and as one row, where the arriving kit keeps the field waiting
 *  (`ResonatorDef.holdBefore`), asked again each time round (Hecate's next enhanced attack); a cooldown the
 *  incoming visit reaches is waited out inside it, as is the Intro's own cooldown. Then the swap out is paid ahead
 *  of it. */
function outroWaits(state: State, steps: StepQueue, step: Step, outro: Action): boolean {
  // the visit this really opens: the next slot along, or with a double Intro in the team the one
  // this visit was seen to hand to (none the first time round)
  const next = state.successor ? state.successorOf(state.slot.visitChain!) : null;
  const to = state.successor ? next?.slot ?? -1
    : (state.active + state.outroDir + state.slots.length) % state.slots.length;
  const into = to >= 0 ? state.slots[to]!.resonator : null;
  ctx.state = state;
  ctx.slot = state.slot;
  // asked with an Intro, the one the arrival will cast read only once reached
  const hold = into?.holdFn && into.inputActions(Input.Intro).length ? into.holdFn(ANY_INTRO) : null;
  if (hold) {
    steps.unshift([newStep(hold, -1, null, null, false, null, false), step]);
    return true;
  }
  // read at where the Outro would be cast: a hit landing mid-wait stops the clock short of it,
  // and the swap delay still to pay comes first
  const castAt = Math.max(state.real, state.playsTo);
  // short of its Concerto, the Outro waits for the outgoing member's own hits still to land (a summoned
  // butterfly's, a swapped-out press's): cast as the one that fills it lands, where that is later than the
  // press before it ends. One that never fills it is cast as it stands
  const fill = concertoFilledAt(state, outro);
  if (fill !== null && fill > castAt) {
    steps.unshift([newStep(waitFor(fill - castAt, "Concerto"), -1, null, null, false, null, false), step]);
    return true;
  }
  // the Intro the arrival casts still on its cooldown: the outgoing member waits it out, not the arrival
  const intro = !!into?.inputActions(Input.Intro).length;
  if (intro && arrivalWaits(state, steps, step, to, castAt, resolvedIntro)) return true;
  // the swap out is paid on the way off, by the outgoing member's own last press, and the
  // Outro it triggers is cast once it has played — the Outro never carries the delay
  if (state.swapPaid) return false;
  state.playsTo = Math.max(state.real, state.playsTo);
  state.swapPaid = true;
  steps.unshift([step]);
  return true;
}
/** A rotation press gated by `cd`: waited out on a row of its own where no charge is left (true), or a charge
 *  spent. */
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
/** The row `member` waits on from game frame `now` for a charge of `press`'s `cd`, null with one ready: the cooldown,
 *  and the input precision on top (its `inputDelay`) where another press on its input is valid and ready now (pressed
 *  on the frame, that one comes out). */
function cooldownRow(member: TeamMember, press: Action, cd: Cooldown, now: number): Step | null {
  const s = member.cooldownAt(cd, now);
  if (s.charges > 0) return null;
  const other = inputActions(member, press.input).some((a) => a !== press && a.ready(member) &&
    a.availableOn(member, null));
  const delay = other ? DELAYS.precision : 0;
  const row = newStep(cd.wait(s.next - now + delay, press.name), -1, null, null, false, null, false);
  if (delay) row.inputDelay = delay;
  return row;
}
/** The press slot `to` arrives on (`read` as them) still on its cooldown at `castAt`: waited out ahead of `step`, the
 *  Outro or SWAP handing to them, on the outgoing member's own row (true). */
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
/** The press member `i` would swap in on at real frame `real` (`swapInPress()` off where they will stand), read as
 *  them — the stand evaluate.ts's `checkPress` finds on their press. */
export function swapInOf(state: State, i: number, real: number): Action | null {
  const slot = state.slots[i]!, from = state.lastActor;
  let at = from !== i && real - slot.endsAt >= DESPAWN_TIME ? null : slot.position;
  if (at === null) at = (from >= 0 && !state.inStart ? state.slots[from]!.position : null) ?? Position.Grounded;
  ctx.state = state;
  const want = swapInPress(slot, at === Position.Midair && !state.inStart ? Position.Midair : Position.Grounded);
  return want && pressOf(want);
}
/** The active member's presses still playing on behind a swap, pressing `step`: each one's end lands
 *  now, ahead of it, behind the hits a hold kept past their own frame. False where none is. */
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
/** Walk the clock toward where the last press ends, stopping at the first queued hit due before
 *  then: the timers run up to it, and it lands there. True while the walk is still short of its end. */
export function walk(state: State, steps: StepQueue, spillGroup: ActionGroup | null): boolean {
  while (state.real < state.playsTo) {
    // a watched transition reads the frame it stands on, everything due there played: it may cut there
    settleTransition(state);
    settleDashCheck(state);
    if (state.real >= state.playsTo) break;
    // the earliest due: the clock is kept in due order
    const next = state.timed.length ? state.timed[0]!.due : Infinity;
    const from = state.real;
    // a stop starting ahead (mid-press) ends the stretch there, so each one stands from its start
    const ahead = Math.min(state.nextFreezeAfter(from), state.motionFrom > from ? state.motionFrom : Infinity);
    // ...and while a transition is watched, every frame it has not read ahead (`settleTransition()`)
    const watched = watching?.state !== state ? Infinity : watching.strideTo > from ? watching.strideTo : from + 1;
    const to = Math.min(next < state.playsTo ? Math.max(from, next) : state.playsTo, ahead, watched);
    // the clocks run on the game timer, which time stop stands still from `from` to where it
    // thaws; an off-field one also loses whatever of the rest motion stop still holds
    const thaw = Math.min(to, from + state.frozenFrom(from)), gameFrom = state.frame;
    const stop = Math.max(0, Math.min(to, state.motionUntil) - Math.max(thaw, state.motionFrom));
    ctx.state = state;
    ctx.slot = state.slot;
    state.runTicks(gameFrom, state.gameOf(to), stop, thaw);
    state.setReal(to);
    // what runs out on `to` itself is gone for the hits and ends landing there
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
