/** The step queue `run()` walks: written presses, queued follow-ups, and the look-ahead over both. */
import { SKIP, TimedStep } from "../def/action.js";
import type { Action, ActionGroup } from "../def/action.js";
import type { Result } from "../score/result.js";
import { ctx, resolving, pendingQueue } from "../state/runtime.js";
import type { HeldBuff, State } from "../state/state.js";
import { Timing } from "../def/actiondef.js";
import type { BreakIntent } from "../def/actiondef.js";
import type { Timed } from "../state/timed.js";

/** One step `run()` plays. */
export interface Step {
  action: Action; slot: number; by: HeldBuff | null; group: ActionGroup | null; end: boolean; spill: ActionGroup | null;
    queued: boolean; event: boolean; timing?: Timing | null; timedFrame?: number; breakIntent?: BreakIntent;
    at?: number;
    into?: Result | null; away?: boolean; frames?: number; closes?: boolean; triggered?: boolean; hold?: boolean;
    waited?: boolean; holdShift?: number; endCut?: boolean; dash?: { out: number; delay: number;
    }; inputDelay?: number;
}
/** The steps still to play: whatever was put in front (a stack, its top playing next) ahead of the
 *  rest of the written list, walked by index — so putting a follow-up in front of the rest moves
 *  nothing already queued. */
export class StepQueue {
  private front: Step[] = [];
  private at = 0;
  constructor(private readonly list: Step[]) { }
  get size(): number { return this.front.length + this.list.length - this.at; }
  peek(): Step | undefined { return this.front.length ? this.front[this.front.length - 1] : this.list[this.at]; }
  take(): Step { return this.front.length ? this.front.pop()! : this.list[this.at++]!; }
  /** `steps` next, in order, ahead of everything left. */
  unshift(steps: Step[]): void { for (let k = steps.length - 1; k >= 0; k--) this.front.push(steps[k]!); }
  /** The next step to play, past every written one resolving to `SKIP` (an echo not worn, a skipped `everyOther()`,
   *  the move of a skipped press) and the rest of their groups — the press that really comes next. */
  ahead(state: State): Step | undefined {
    let skipping: ActionGroup | null = null;
    for (const step of this.upcoming()) {
      if (skipping && step.group === skipping) continue;
      skipping = null;
      if (step.queued || step.slot >= 0 || !step.action.resolveFn) return step;
      ctx.state = state;
      ctx.slot = state.slot;
      if (resolving(step.action.resolveFn) !== SKIP) return step;
      skipping = step.group;
    }
    return undefined;
  }
  private *upcoming(): Generator<Step> {
    for (let k = this.front.length - 1; k >= 0; k--) yield this.front[k]!;
    for (let k = this.at; k < this.list.length; k++) yield this.list[k]!;
  }
  /** The steps the rotation wrote still to come, past anything queued in front of them. */
  *written(): Generator<Step> {
    for (let k = this.front.length - 1; k >= 0; k--)
      if (this.front[k]!.slot < 0 && !this.front[k]! .queued) yield this.front[k]!;
    for (let k = this.at; k < this.list.length; k++)
      if (this.list[k]!.slot < 0 && !this.list[k]! .queued) yield this.list[k]!;
  }
}
/** The first press the rotation wrote past the summons ahead (a summon echo cuts nothing:
 *  it is cast as the press past it starts, and that press makes the cut), null where none is. */
export function pastSummons(steps: StepQueue): Action | null {
  for (const a of pressesOf(steps.written())) if (a.timing !== Timing.Summon) return a;
  return null;
}
/** `steps`' presses, each resolved as it is reached — none for a marker resolving to nothing or a skip. */
export function* pressesOf(steps: Iterable<Step>): Generator<Action> {
  for (const step of steps) {
    const a = step.action.resolveFn ? resolving(step.action.resolveFn) : step.action;
    if (a && a !== SKIP) yield a;
  }
}
/* `run()`'s own closures, made here: one inside it would move every local it captures into a heap
 * context, allocated per loop pass. */
/** What `nextPresses()` hands a kit: `steps`' written presses, read as reached. */
export function writtenPresses(steps: StepQueue): () => Iterable<Action> {
  return () => pressesOf(steps.written());
}
/** The same with `step`, the one being reached, ahead of them. */
function presentPresses(step: Step, steps: StepQueue): () => Iterable<Action> {
  return () => pressesOf([step, ...steps.written()]);
}
/** The written press after the one just played, as it resolves — null where none is, or it is queued. */
export function nextWritten(state: State, steps: StepQueue): Action | null {
  ctx.state = state;
  ctx.slot = state.slot;
  const ahead = steps.ahead(state);
  if (!ahead || ahead.queued || ahead.slot >= 0) return null;
  let next = ahead.action.resolveFn ? resolving(ahead.action.resolveFn) : ahead.action;
  if (next?.timing === Timing.Summon) next = pastSummons(steps);
  return next && next !== SKIP ? next : null;
}
/** What the last hook queued (`pendingQueue`), put in front of the steps — at `at` where given. */
export function takeQueued(steps: StepQueue, spillGroup: ActionGroup | null, at: number | undefined): void {
  const queued: Step[] = [];
  for (const q of pendingQueue) queued.push(queuedStep(q, spillGroup, at));
  steps.unshift(queued);
  pendingQueue.length = 0;
}
/** A step for one queued cast: an engine event (`queueEvent()`) is nobody's spill, and waits out the
 *  press playing to go where the clock then is. */
export function queuedStep(q: (typeof pendingQueue)[number], spillGroup: ActionGroup | null, at: number
    | undefined): Step {
  const step = newStep(q.action, q.slot, q.by, null, false, q.event ? null : spillGroup, true, q.event ? undefined
    : at);
  step.event = q.event;
  return step;
}
/** A step with every field set, in one order — `run()` then reads one shape. `from`: the clock entry it
 *  lands off, whose own fields it carries. */
export function newStep(
  action: Action, slot: number, by: HeldBuff | null, group: ActionGroup | null, end: boolean, spill: ActionGroup | null,
    queued: boolean,
  at: number | undefined = undefined, from: Timed | null = null, hold = false): Step {
  return {
    action, slot, by, group, end, spill, queued, event: false, at,
    into: from ? from.into : undefined, away: from ? from.away : undefined,
    frames: from ? from.frames : undefined, closes: from ? from.closes : undefined, triggered: from ? from.triggered
      : undefined, endCut: from?.cut,
    hold, waited: false, holdShift: undefined,
  };
}
/** A timed step plays its own Action. */
export function unwrap(a: Action): Action {
  return a instanceof TimedStep ? a.of : a;
}
/** Whether a queued hit lands now: `run()`'s test, its loop state passed in. */
export function isDue(h: Timed, draining: boolean, first: number, frame: number, walking: boolean): boolean {
  return draining ? h.due <= first : h.due < frame || (h.due === frame && (walking || !h.away));
}
