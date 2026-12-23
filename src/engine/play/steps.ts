import { SKIP, TimedStep, WAIT } from "../def/action.js";
import type { Action, ActionGroup } from "../def/action.js";
import type { Result } from "../score/result.js";
import { ctx, resolving, pendingQueue } from "../state/runtime.js";
import type { HeldBuff, State } from "../state/state.js";
import { Timing } from "../def/actiondef.js";
import type { BreakIntent, Wait } from "../def/actiondef.js";
import type { Timed } from "../state/timed.js";

export interface Step {
  action: Action; slot: number; by: HeldBuff | null; group: ActionGroup | null; end: boolean; spill: ActionGroup | null;
    queued: boolean; event: boolean; timing?: Timing | null; timedFrame?: number; breakIntent?: BreakIntent;
    at?: number;
    into?: Result | null; away?: boolean; frames?: number; closes?: boolean; triggered?: boolean; hold?: boolean;
    waited?: boolean; holdShift?: number; endCut?: boolean; dodge?: { out: number; delay: number;
    }; inputDelay?: number; wait?: Wait | null;
}
export class StepQueue {
  private front: Step[] = [];
  private at = 0;
  constructor(private readonly list: Step[]) { }
  get size(): number { return this.front.length + this.list.length - this.at; }
  peek(): Step | undefined { return this.front.length ? this.front[this.front.length - 1] : this.list[this.at]; }
  take(): Step { return this.front.length ? this.front.pop()! : this.list[this.at++]!; }
  unshift(steps: Step[]): void { for (let k = steps.length - 1; k >= 0; k--) this.front.push(steps[k]!); }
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
  *written(): Generator<Step> {
    for (let k = this.front.length - 1; k >= 0; k--)
      if (this.front[k]!.slot < 0 && !this.front[k]! .queued) yield this.front[k]!;
    for (let k = this.at; k < this.list.length; k++)
      if (this.list[k]!.slot < 0 && !this.list[k]! .queued) yield this.list[k]!;
  }
}
export function pastSummons(steps: StepQueue): Action | null {
  for (const a of pressesOf(steps.written())) if (a.timing !== Timing.Summon) return a;
  return null;
}
export function* pressesOf(steps: Iterable<Step>): Generator<Action> {
  for (const step of steps) {
    const a = step.action.resolveFn ? resolving(step.action.resolveFn) : step.action;
    if (a && a !== SKIP) yield a;
  }
}
// Made outside `run()`: a closure there would move the locals it captures into a heap context,
// allocated every loop pass.
export function writtenPresses(steps: StepQueue): () => Iterable<Action> {
  return () => pressesOf(steps.written());
}
export function nextWritten(state: State, steps: StepQueue): Action | null {
  ctx.state = state;
  ctx.slot = state.slot;
  const ahead = steps.ahead(state);
  if (!ahead || ahead.queued || ahead.slot >= 0) return null;
  let next = ahead.action.resolveFn ? resolving(ahead.action.resolveFn) : ahead.action;
  if (next?.timing === Timing.Summon) next = pastSummons(steps);
  return next && next !== SKIP ? next : null;
}
export function takeQueued(steps: StepQueue, spillGroup: ActionGroup | null, at: number | undefined): void {
  const queued: Step[] = [];
  for (const q of pendingQueue) queued.push(queuedStep(q, spillGroup, at));
  steps.unshift(queued);
  pendingQueue.length = 0;
}
export function queuedStep(q: (typeof pendingQueue)[number], spillGroup: ActionGroup | null, at: number
    | undefined): Step {
  const step = newStep(q.action, q.slot, q.by, null, false, q.event ? null : spillGroup, true, q.event ? undefined
    : at);
  step.event = q.event;
  return step;
}
export function newStep(
  action: Action, slot: number, by: HeldBuff | null, group: ActionGroup | null, end: boolean, spill: ActionGroup | null,
    queued: boolean,
  at: number | undefined = undefined, from: Timed | null = null, hold = false): Step {
  return {
    action, slot, by, group, end, spill, queued, event: false, at,
    into: from ? from.into : undefined, away: from ? from.away : undefined,
    frames: from ? from.frames : undefined, closes: from ? from.closes : undefined, triggered: from ? from.triggered
      : undefined, endCut: from?.cut,
    hold, waited: false, holdShift: undefined, wait: null,
  };
}
export function waitStep(wait: Wait, at?: number, slot = -1, hold = false): Step {
  const step = newStep(wait.press ?? WAIT, slot, null, null, false, null, false, at, null, hold);
  step.wait = wait;
  return step;
}
export function unwrap(a: Action): Action {
  return a instanceof TimedStep ? a.of : a;
}
// An off-field hit due on the very frame the next press starts lands after it: Intro first.
export function isDue(h: Timed, draining: boolean, first: number, frame: number, walking: boolean): boolean {
  return draining ? h.due <= first : h.due < frame || (h.due === frame && (walking || !h.away));
}
