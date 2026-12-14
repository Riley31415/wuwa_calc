/** The transition watch: solves where a watched press is cut into the next one, frame by frame, and the dash checks. */
import { SKIP, dashFor, NO_VALID_DASH } from "../def/action.js";
import type { Action } from "../def/action.js";
import { AUTO_DASH } from "../def/markers.js";
import { bulletTarget, timingProblem } from "../def/actionhelpers.js";
import { asSource } from "../hooks/stacks.js";
import { inputActions } from "./inputs.js";
import type { TeamMember } from "../state/member.js";
import type { Result, ResolvedSnapshot } from "../score/result.js";
import { resolving, ctx } from "../state/runtime.js";
import type { State } from "../state/state.js";
import { Input, Genre } from "../def/stats.js";
import { BreakIntent, Timing, HOLD_BUFFER, INPUT_PRECISION } from "../def/actiondef.js";
import type { Position } from "../def/stats.js";
import { nextWritten, pressesOf } from "./steps.js";
import type { StepQueue } from "./steps.js";
import { sortByDue } from "../state/timed.js";

/** A press written with a timing, watched as the fight plays until the frame its transition into `next` comes:
 *  each frame it records what the fight shows there — `next` available, castable, mashing its input safe — and the
 *  cut is the first frame the timing's rules (`cutsAt()`) are met on frames already seen.
 *  It holds the field (`horizon` frames on the clock) until then. */
interface TransitionWatch {
  state: State; owner: TeamMember; pressed: Action; x: Action; whole: Action; next: Action; timing: Timing;
    timedFrame: number;
  start: number; horizon: number; swaps: boolean; standBefore: Position | null;
  row: Result | null; playsToBefore: number; resolve: (() => Action | null) | null;
  castable: boolean[]; mashSafe: boolean[]; available: boolean[];
  /** Where the enemy's break (a Tune Break) could come out on each frame (`breakFor()`, past this press's priority and
   *  transform frames): a candidate cut of its own, ahead of the next press. */
  breaks: boolean[] | null;
  /** The frame the watch cut for the break, -1 where it cut for the next press. */
  breakAt: number;
  /** The input delay of the cut it found (`cutsAt()`). */
  inputDelay: number;
  /** A free dash (`AUTO_DASH`), null where none is looked for or it is decided: on each frame whether the member's dash
   *  (`dashBy`, its latest) could come out, and its input giving no other press. */
  dashes: boolean[] | null;
  dashMash: boolean[]; dashBy: Action | null;
  /** The dash the watch cut for (null: none), the frames from it to the next press, and that cut's input delay. */
  dash: Action | null; dashOut: number; dashDelay: number;
  /** The frame its timing aims at (`targetOf()`) and its press's first hit, worked out once. */
  target: number; first: number;
  /** Whether `listedFor` (the next press as last resolved) is on its owner's list for its input. */
  listedFor: Action | null; listed: boolean;
  /** The conditions read so far under `key` — the pools' version, the chain, the stand and the bars they read — kept
   *  until any of it moves. */
  memo: { owner: TeamMember; prev: Action | null; met: Map<Action, boolean> };
  key: [number, Position | null, number, number, number, number, number, number, number];
  /** Frames recorded on the clock; any past it were read ahead (`readAhead()`) and stand only if the clock gets to
   *  them with nothing in between. `given`: the last recorded frame's input gave the next press. */
  read: number; given: boolean;
  /** The enemy's break as the last recorded frame found it (null: none could come out). */
  tb: Action | null;
  /** The cut read ahead (-1: none), and the real frame the clock next stops on for this watch (-1: the next one). */
  cutAhead: number; strideTo: number;
}
export let watching: TransitionWatch | null = null;
/** Start watching the press `run()` just cast. */
export const setWatching = (w: TransitionWatch): void => {
  watching = w;
};
/** The watch for `pressed`, cast at `castAt`, into the next written press — null where none follows. */
export function openWatch(state: State, steps: StepQueue, owner: TeamMember, pressed: Action, whole: Action,
    castAt: number, timing: Timing, timedFrame: number, intent: BreakIntent): TransitionWatch | null {
  // the next press reads this one as what it follows, and stands where it leaves its owner
  const stood = owner.position;
  const asNext = <T,>(read: () => T): T => {
    const was = owner.lastPress, at = owner.position;
    owner.lastPress = pressed;
    if (pressed.endPosition !== null) owner.position = pressed.endPosition;
    try {
      return read();
    } finally {
      owner.lastPress = was;
      owner.position = at;
    }
  };
  const next = asNext(() => nextWritten(state, steps));
  if (!next) return null;
  // a resolver written next is read again each frame: what it gives may change as this press's hits land
  // (the step `nextWritten()` reads: past an echo cast with the press after it)
  const written = asNext(() => {
    const ahead = steps.ahead(state);
    const a = ahead && (ahead.action.resolveFn ? resolving(ahead.action.resolveFn) : ahead.action);
    if (a?.timing !== Timing.Summon) return ahead;
    for (const s of steps.written()) {
      const b = s.action.resolveFn ? resolving(s.action.resolveFn) : s.action;
      if (b && b !== SKIP && b.timing !== Timing.Summon) return s;
    }
    return undefined;
  })?.action;
  const resolveFn = written?.resolveFn && next.timing !== Timing.Summon ? written.resolveFn : null;
  // ...read as the fight stands once cast: what it follows is the owner's chain by then
  const resolve = resolveFn ? () => resolving(resolveFn) : null;
  let x = pressed;
  const fail = (why: string): never => {
    throw new Error(`${owner.name}: ${pressed.name}: ${why}`);
  };
  // an unwritten press plays at last commit, into a swap as well: a sooner swap would land its hits off field, past
  // whatever it loses on swapping out — a kit writes `.instant()` where it means that
  if (timing === Timing.Implied) timing = Timing.Commit;
  // an insta swap goes only into a swap or an Outro with no animation, and plays as instant with no break ahead of it
  const noBreak = timing === Timing.InstaSwap;
  if (noBreak) {
    if (next.genre === Genre.Outro && next.animFrames > 0) fail(`.instaSwap() into ${next.name}, an Outro with an `
      + `animation — write .insta() there`);
    if (!(next.input === Input.SwapOut || next.genre === Genre.Outro)) fail(`.instaSwap() into ${next.name} — it goes `
      + `only before a swap or an Outro with no animation`);
    timing = Timing.Instant;
  }
  const why = timingProblem(x, timing, timedFrame);
  if (why) fail(why);
  if (next.input === Input.Auto && !(timing === Timing.Commit && bulletTarget(x, timing, timedFrame) === x.cutFrame)) {
    fail(`${timing} timing into ${next.name}, which plays itself as the animation ends — leave it at .commit()`);
  }
  const from = holdFrom(x, next);
  if (from !== null && timing === Timing.Timed && timedFrame < from + INPUT_PRECISION + HOLD_BUFFER) {
    fail(`a hold into ${next.name} can't make frame ${timedFrame}: it is out `
      + `${from + INPUT_PRECISION + HOLD_BUFFER} frames at the soonest`);
  }
  // as far as any timing could cut: the animation, its no-swap frames and every hit, then a hold or a precise input
  let last = Math.max(whole.animFrames, whole.blocks.swap, whole.lastHitDelay());
  for (const h of state.timed)
    if (state.slots[h.slot] === owner && h.due > castAt) last = Math.max(last, h.due - castAt);
  // ...and a swap or an Outro the banked no-swap frames
  if (next.genre === Genre.Outro || next.input === Input.SwapOut) last = Math.max(last, state.noSwapUntil - castAt);
  const swaps = swapsOut(next);
  // a dash written next: what comes after it, read as if the dash weren't there (`DashCheck`), and logged against the
  // free dashes found (`AUTO_DASH`)
  if (next.genre === Genre.Dash) {
    const after = asNext(() => {
      let k = 0;
      for (const a of pressesOf(steps.written())) if (k++ === 1) return a;
      return null;
    });
    if (AUTO_DASH.on && AUTO_DASH.log) {
      AUTO_DASH.found.push({ member: owner.name, press: pressed.name, next: after?.name ?? "(none)", at: castAt,
        dashAt: -1, outAt: -1, dash: next.name, written: true, inserted: false });
    }
    dashCheck = after && after !== SKIP && timing !== Timing.Timed && after.timing !== Timing.Summon &&
      after.genre !== Genre.Dash && after.genre !== Genre.Jump
      ? { state, owner, pressed, x, y: after, start: castAt, timing, timedFrame, castable: [], available: [],
        mashSafe: [], dashed: false } : null;
  }
  // none behind a press that moves its member (an `endPosition` other than where they stood as it was cast: on which
  // frame isn't known, so neither is the dash it allows)
  const looks = AUTO_DASH.on && timing !== Timing.Timed && next.input !== Input.Auto && next.genre !== Genre.Dash &&
    next.genre !== Genre.Jump
    && x.genre !== Genre.Dash && x.genre !== Genre.Jump && (x.endPosition === null || x.endPosition === stood);
  return {
    state, owner, pressed, x, whole, next, timing, timedFrame, start: castAt,
      horizon: last + INPUT_PRECISION + HOLD_BUFFER + 1,
    swaps, standBefore: stood, row: null, playsToBefore: 0, resolve,
    castable: [], mashSafe: [], available: [],
    // `.noBreak()`: the break waits for a later press
    breaks: !noBreak && intent !== BreakIntent.NoBreak && state.enemy.resonator?.breakFor ? [] : null,
      breakAt: -1, inputDelay: 0,
    dashes: looks ? [] : null, dashMash: [], dashBy: null, dash: null, dashOut: 0, dashDelay: 0,
    target: timing === Timing.Instant ? 0 : timing === Timing.Hit || timing === Timing.Commit
      ? bulletTarget(x, timing, timedFrame) : x.cutFrame, first: firstHit(x),
    listedFor: null, listed: false,
    memo: { owner, prev: null, met: new Map() }, key: [-1, null, 0, 0, 0, 0, 0, 0, 0],
    read: 0, given: false, tb: null, cutAhead: -1, strideTo: -1,
  };
}
/** A press's first hit frame — what `.hit()` aims at — 0 where it has no bullet. */
const firstHit = (x: Action): number => (x.bullets.length ? bulletTarget(x, Timing.Hit, 1) : 0);
/** Record every frame of the watched press played since the last, and cut it on the first that its timing's rules
 *  are met — throwing past its horizon with none. */
export function settleTransition(state: State): void {
  const w = watching;
  if (!w || w.state !== state || !w.row) return;
  // the fight is over: nothing comes after it to hand over to
  if (state.frame >= state.fightEnd) {
    watching = null;
    return;
  }
  const now = state.real - w.start;
  w.strideTo = -1;
  if (w.cutAhead >= 0) {
    // the cut read ahead is taken on its frame — unless the clock stopped short of it: something came first
    if (now === w.cutAhead) {
      watching = null;
      applyCut(state, w, now);
      return;
    }
    w.cutAhead = -1;
    w.breakAt = -1;
    w.inputDelay = 0;
  }
  // frames read ahead stand up to where the clock got with nothing in between; from there they are read again
  const keep = Math.max(w.read, Math.floor(now) + (Number.isInteger(now) ? 0 : 1));
  if (w.castable.length > keep) {
    w.castable.length = w.available.length = w.mashSafe.length = keep;
    if (w.breaks) w.breaks.length = keep;
  }
  let last = -1;
  while (w.castable.length <= now) {
    const f = w.castable.length;
    recordFrame(w, f);
    w.read = f + 1;
    last = f;
    const cut = decideCut(w, f);
    if (cut !== null) {
      watching = null;
      applyCut(state, w, cut);
      return;
    }
  }
  if (w.read < w.castable.length) w.read = w.castable.length;
  if (last === now && now < w.horizon) readAhead(w, now);
  if (now >= w.horizon) {
    watching = null;
    const target = w.timing === Timing.Timed ? w.timedFrame : w.target;
    throw new Error(
      `${w.owner.name}: ${w.pressed.name}: ${w.timing} timing into ${w.next.name} found no frame to cut `
        + `on — ${whyNoCut(w, target)}`);
  }
}
/** Why a watch found no cut from frame `target` to its horizon, read off the frames it recorded. */
function whyNoCut(w: TransitionWatch, target: number): string {
  const from = Math.min(target, w.castable.length - 1), end = w.castable.length - 1;
  const span = `frames ${from}-${end}`;
  const frames = (on: boolean[]): number[] => on.flatMap((v, f) => (v && f >= from ? [f] : []));
  const runs = (fs: number[]): string => fs.reduce<[number, number][]>((out, f) => {
    const last = out[out.length - 1];
    if (last && last[1] === f - 1) last[1] = f; else out.push([f, f]);
    return out;
  }, []).map(([a, b]) => (a === b ? `${a}` : `${a}-${b}`)).join(", ");
  const avail = frames(w.available), cast = frames(w.castable);
  if (!avail.length) {
    // what it still lacks at the horizon, read as recordFrame() reads it: following the owner's last press
    ctx.state = w.state;
    const unmet = w.next.unmetOn(w.owner, w.owner.lastPress ?? w.pressed);
    return `${w.next.name} never became castable over ${span}: it needs `
      + `${unmet.length ? unmet.join("; ") : "conditions none of its own reads false (a kit handler)"}`;
  }
  if (!cast.length) {
    return `${w.next.name} was available on frames ${runs(avail)}, but ${w.x.name} never let it out there `
      + `(its priority${w.swaps ? ", no-swap frames" : ""} or its input giving another press)`;
  }
  if (w.next.heldInput) return `${w.next.name} was castable on frames ${runs(cast)}, never early enough for a `
    + `hold's ${HOLD_BUFFER}-frame buffer from the target`;
  return `${w.next.name} was castable on frames ${runs(cast)}, but never for the ${INPUT_PRECISION} frames running `
    + `that an input needs`
    + `${w.swaps ? "" : ", nor shut long enough to buffer into"}`;
}
/** The frames from now the fight stands exactly as it is, the clock aside: to the first hit or end due, the thaw of
 *  a time stop standing, the next buff running out, tick, or charge of the owner's coming back, or the fight's end. */
function quietFor(w: TransitionWatch): number {
  const state = w.state, real = state.real;
  let q = state.timed.length ? state.timed[0]!.due - real : Infinity;
  if (q <= 1) return q;
  // nothing on the game timer moves inside a time stop, and one starting ahead ends the stretch
  const frozen = state.frozenFrom(real);
  if (frozen > 0) return Math.min(q, frozen);
  q = Math.min(q, state.nextFreezeAfter(real) - real, state.motionFrom > real ? state.motionFrom - real : Infinity);
  const frame = state.frame;
  q = Math.min(q, state.nextExpiry + 1 - frame, state.fightEnd - frame);
  for (const s of w.owner.cooldowns.values()) if (s.next > frame && s.next - frame < q) q = s.next - frame;
  // a tick fires on the step that reaches its frame, which is read as the fight then stands
  return q <= 1 ? q : Math.min(q, state.ticksIn());
}
/** Frame `f` just recorded with no cut: the frames after it that nothing can change (`quietFor()`) are read off it —
 *  only what this press lets out moves with the frame — and decided in turn; the clock then strides to the first frame
 *  not read, or to the cut found. What a resolver gives and whether the enemy's break is ready stand with the fight:
 *  both read it, never the clock. Not while a free dash is still to be decided. */
function readAhead(w: TransitionWatch, f: number): void {
  if (w.dashes) return;
  const state = w.state;
  const end = Math.min(f + quietFor(w), w.horizon);
  if (!(end > f + 1)) return;
  const { x, next, tb } = w;
  const available = w.available[f]!, mashSafe = w.mashSafe[f]!, given = w.given;
  const swapsOff = next.genre === Genre.Outro || next.input === Input.SwapOut;
  let g = f + 1;
  for (; g < end; g++) {
    w.available[g] = available;
    w.castable[g] = given && x.freeForNext(next, g) === g && (!swapsOff || w.start + g >= state.noSwapUntil);
    w.mashSafe[g] = mashSafe;
    if (w.breaks) w.breaks[g] = !!tb && x.freeForNext(tb, g) === g;
    if (decideCut(w, g) !== null) {
      w.cutAhead = g;
      break;
    }
  }
  // a written dash's own check reads the same frames, the fight as it stands
  settleDashCheck(state, w.start + (w.cutAhead >= 0 ? w.cutAhead - 1 : g - 1));
  w.strideTo = w.start + g;
}
/** What `input` gives `owner` following `after`: its highest available press, a charge ready first. */
function givesOn(owner: TeamMember, input: Input, after: Action | null): Action | null {
  let first: Action | null = null;
  for (const a of inputActions(owner, input)) {
    if (!a.availableOn(owner, null, after)) continue;
    if (a.ready(owner)) return a;
    first ??= a;
  }
  return first;
}
/** What frame `f` of the watched press shows, read off the fight as it stands now. */
function recordFrame(w: TransitionWatch, f: number): void {
  ctx.state = w.state;
  ctx.slot = w.owner;
  const now = w.resolve?.();
  if (now && now !== SKIP && now.input === w.next.input) w.next = now;
  const { owner, x, next } = w, root = rootPress;
  // what the next press follows: the chain as the cast left it (`chainAs()`, a press that keeps it)
  const prev = owner.lastPress ?? w.pressed;
  // the conditions read on the last frame stand while nothing they read has moved: the pools, chain, stand and bars
  const k = w.key, f5 = owner.forte, memo = w.memo;
  if (k[0] !== ctx.poolVersion || memo.prev !== prev || k[1] !== owner.position || k[2] !== owner.concerto
    || k[3] !== f5[0] || k[4] !== f5[1] || k[5] !== f5[2] || k[6] !== f5[3] || k[7] !== f5[4]
    || k[8] !== w.state.offtune) {
    k[0] = ctx.poolVersion; k[1] = owner.position; k[2] = owner.concerto;
    k[3] = f5[0]!; k[4] = f5[1]!; k[5] = f5[2]!; k[6] = f5[3]!; k[7] = f5[4]!;
    k[8] = w.state.offtune;
    memo.prev = prev;
    memo.met.clear();
  }
  if (w.listedFor !== next) {
    w.listedFor = next;
    w.listed = inputActions(owner, next.input).some((a) => root(a) === root(next));
  }
  const listed = w.listed;
  ctx.validMemo = memo;
  let available: boolean, given: Action | null;
  try {
    available = next.availableOn(owner, null, prev);
    // what its input gives: the press itself where it is available, else its highest available one
    given = available ? next : listed ? givesOn(owner, next.input, prev) : null;
  } finally {
    ctx.validMemo = null;
  }
  const isNext = !!given && root(given) === root(next);
  w.given = isNext;
  // where x lets `next` out: its priority and transform, and a swap the banked no-swap frames
  const swapsOff = next.genre === Genre.Outro || next.input === Input.SwapOut;
  const gate = x.freeForNext(next, f) === f && (!swapsOff || w.start + f >= w.state.noSwapUntil);
  w.available[f] = available;
  w.castable[f] = gate && isNext;
  // mashing is safe unless what its input gives instead would come out here: a charge ready, let out by this press
  w.mashSafe[f] = given === null || isNext || !given.ready(owner) || x.freeForNext(given, f) !== f ||
    (swapsOff && w.start + f < w.state.noSwapUntil);
  // a free dash, until it is decided: the member's own valid one, let out by this press
  if (w.dashes) {
    const dash = dashFor(false, prev);
    const valid = dash !== NO_VALID_DASH;
    w.dashBy = valid ? dash : null;
    w.dashes[f] = valid && dash.ready(owner) && x.freeForNext(dash, f) === f;
    const other = valid ? givesOn(owner, dash.input, prev) : null;
    w.dashMash[f] = !valid || other === null || root(other) === root(dash) || !other.ready(owner) ||
      x.freeForNext(other, f) !== f;
  }
  // the break is a press of its own: ready as the fight stands, and let out by this press's priority and transform
  const enemy = w.state.enemy.resonator;
  if (w.breaks && enemy?.breakFor) {
    const tb = asSource(enemy, () => enemy.breakFor!(w.whole));
    w.tb = tb;
    w.breaks[f] = !!tb && x.freeForNext(tb, f) === f;
  }
}
/** The cut on frame `f` (null: none yet) from the frames seen up to it (`cutsAt()`). */
function decideCut(w: TransitionWatch, f: number): number | null {
  const t = w.timing, c = w.castable;
  // a press on no button plays itself the frame the animation ends: nothing else read
  if (w.next.input === Input.Auto) {
    w.inputDelay = 0;
    return f >= w.whole.animFrames ? f : null;
  }
  // the break first: where the press's own timing brings it out, it cuts there, ahead of the next press — a swap too,
  // at any timing: the press is cut there, so its bullets not yet committed are dropped, as any cut drops them
  const b = w.breaks;
  const breakDelay = !b ? null : t === Timing.Timed 
    ? (f === w.timedFrame && b[f] ? 0 : null)
    // never buffered: a break is always a precise input, `INPUT_PRECISION` after it opens
    : cutsAt(f, t, w.target, null, true, w.whole.animFrames, w.whole.cutFrame, b, b, null);
  if (breakDelay !== null) {
    w.breakAt = f;
    w.inputDelay = breakDelay;
    return f;
  }
  if (t === Timing.Timed) {
    if (f !== w.timedFrame) return null;
    if (!c[f]) failCut(w, `: ${w.next.name} isn't castable at frame ${f}`);
    w.inputDelay = 0;
    return f;
  }
  const delay = cutsAt(f, t, w.target, holdFrom(w.x, w.next), w.swaps, w.whole.animFrames, w.whole.cutFrame, c,
    w.available, w.mashSafe);
  // a free dash, decided on the frame the press's own timing brings the dash out (`freeDash()`)
  if (delay === null && w.dashes && freeDash(w, f)) return f;
  if (delay === null) return null;
  w.inputDelay = delay;
  if (w.swaps) return f;
  // cutting later than another timing aims refuses it for that one
  const lc = w.x.cutFrame, first = w.first;
  // a last commit at frame 0, or inside INPUT_PRECISION under instant, cuts where instant does: either stands there
  const atLast = t === Timing.Commit && w.target === lc;
  if (!atLast && f >= lc && lc > 0 && !(t === Timing.Instant && lc <= INPUT_PRECISION))
    failCut(w, ` cuts at frame ${f}, at or past its last commit (${lc}) — leave it at .commit()`);
  if (t === Timing.Instant && first > INPUT_PRECISION && f > first)
    failCut(w, ` cuts at frame ${f}, past its first hit (${first}) — write .hit() instead`);
  return f;
}
/** Refuse the watched timing: `why`, under the press and the timing it was written at. */
function failCut(w: TransitionWatch, why: string): never {
  throw new Error(`${w.owner.name}: ${w.pressed.name}: ${w.timing} timing into ${w.next.name}${why}`);
}
/** The free dash, decided once, looking ahead: on the first frame `f` the press's own timing brings its member's dash
 *  out (`cutsAt()`, as it would any next press — an instant one out at `INPUT_PRECISION`, never later to step round a
 *  hit), it is cut for where the next press comes out behind it sooner than on its own; a tie goes to the press on
 *  its own. Both are read ahead off frame `f`, as `readAhead()` reads: this press's priority moving with the frame,
 *  the next press's conditions as they stand. Past the decision nothing more is recorded for it. True: cut at `f`. */
function freeDash(w: TransitionWatch, f: number): boolean {
  const P = INPUT_PRECISION, t = w.timing, lc = w.x.cutFrame, dash = w.dashBy;
  // the press's own timing refuses a cut at or past its last commit, and an instant one past its first hit
  if ((!(t === Timing.Commit && w.target === lc) && f >= lc && lc > 0) || (t === Timing.Instant && w.first > P &&
    f > w.first)) {
    w.dashes = null;
    return false;
  }
  if (!dash || !w.dashes![f]) return false;
  const delay = cutsAt(f, t, w.target, null, false, w.whole.animFrames, w.whole.cutFrame, w.dashes!, w.dashes!,
    w.dashMash);
  if (delay === null) return false;
  w.dashes = null;
  const { state, owner, x, next } = w, swapsOff = next.genre === Genre.Outro || next.input === Input.SwapOut;
  // on its own: the frames after f read ahead, the first its timing cuts on
  const c = w.castable.slice(0, f + 1), a = w.available.slice(0, f + 1), m = w.mashSafe.slice(0, f + 1);
  let own = Infinity;
  const ownFrom = holdFrom(x, next), dashFrom = holdFrom(dash, next);
  for (let g = f + 1; g <= w.horizon; g++) {
    c[g] = w.given && x.freeForNext(next, g) === g && (!swapsOff || w.start + g >= state.noSwapUntil);
    a[g] = a[f]!;
    m[g] = m[f]!;
    if (cutsAt(g, t, w.target, ownFrom, w.swaps, w.whole.animFrames, w.whole.cutFrame, c, a, m) !== null) {
      own = g;
      break;
    }
  }
  // no dash where the press on its own can't be read ahead (not castable as the fight stands): the dash can't be shown
  // to bring it out sooner — the next press may open on this press's own end (its stand, its chain)
  if (own === Infinity) return false;
  // behind the dash: the next press as its input gives it after the dash (one keeping the chain, after this press),
  // let out by the dash's own frames
  const prev = owner.lastPress ?? w.pressed, by = dash.keepsChain ? prev : dash, root = rootPress;
  const behind = next.availableOn(owner, null, by) ? next : w.listed ? givesOn(owner, next.input, by) : null;
  const ok = !!behind && root(behind) === root(next), mash = behind === null || ok || !behind.ready(owner);
  const dc: boolean[] = [], da: boolean[] = [], dm: boolean[] = [];
  let out = -1, after = 0;
  for (let g = 0; f + g < own && g <= dash.animFrames + P + HOLD_BUFFER; g++) {
    dc[g] = ok && dash.freeForNext(next, g) === g && (!swapsOff || w.start + f + g >= state.noSwapUntil);
    da[g] = ok;
    dm[g] = mash;
    const d = cutsAt(g, Timing.Commit, dash.cutFrame, dashFrom, w.swaps, dash.animFrames, dash.cutFrame, dc, da, dm);
    if (d !== null) {
      out = g;
      after = d;
      break;
    }
  }
  if (out < 0) return false;
  if (AUTO_DASH.log) AUTO_DASH.found.push({ member: owner.name, press: w.pressed.name, next: next.name, at: w.start,
    dashAt: f, outAt: out, dash: dash.name, written: false, inserted: AUTO_DASH.insert });
  if (!AUTO_DASH.insert) return false;
  w.dash = dash;
  w.dashOut = out;
  w.dashDelay = after;
  w.inputDelay = delay;
  return true;
}
/** A DASH written between `pressed` and `y`: from `pressed`'s cast on, frame by frame, `y` as if no dash were there
 *  (following `pressed`, let out by `x`), read until `y` comes out behind the dash (`checkWrittenDash()`). */
interface DashCheck {
  state: State; owner: TeamMember; pressed: Action; x: Action; y: Action; start: number; timing: Timing;
  timedFrame: number; castable: boolean[]; available: boolean[]; mashSafe: boolean[];
  /** The dash was cast, and a default one: a break that took its place (`breakTaken()`) leaves nothing to judge, nor
   *  does a kit's own dodge (an attack of its own, Rebecca's or Galbrena's). */
  dashed: boolean;
}
export let dashCheck: DashCheck | null = null;
const rootPress = (a: Action): Action => {
  while (a.formOf) a = a.formOf;
  return a;
};
/** Record every frame of a written dash's check played since the last, the fight as it stands now. */
export function settleDashCheck(state: State, real = state.real): void {
  const c = dashCheck;
  if (!c || c.state !== state) return;
  const now = real - c.start;
  ctx.state = state;
  ctx.slot = c.owner;
  const { owner, pressed, x, y } = c;
  const swapsOff = y.genre === Genre.Outro || y.input === Input.SwapOut;
  while (c.castable.length <= now) {
    const f = c.castable.length;
    const available = y.availableOn(owner, null, pressed);
    const valid = available ? [] : inputActions(owner, y.input).filter((a) => a.availableOn(owner, null, pressed));
    const given = available ? y : valid.find((a) => a.ready(owner)) ?? valid[0] ?? null;
    const isY = !!given && rootPress(given) === rootPress(y);
    c.available[f] = available;
    // ...with a charge ready: one waiting on its cooldown waits it out whether the dash is there or not
    c.castable[f] = isY && y.ready(owner) && x.freeForNext(y, f) === f &&
      (!swapsOff || c.start + f >= state.noSwapUntil);
    c.mashSafe[f] = given === null || isY || !given.ready(owner) || x.freeForNext(given, f) !== f ||
      (swapsOff && c.start + f < state.noSwapUntil);
  }
}
/** `pressed` comes out at real frame `at` behind a written dash: where the press after the dash would have come out
 *  by then without it, under the press before it's own timing, the dash is no use — refused. */
export function checkWrittenDash(state: State, pressed: Action, at: number): void {
  const c = dashCheck!;
  dashCheck = null;
  if (!c.dashed || rootPress(pressed) !== rootPress(c.y)) return;
  settleDashCheck(state);
  const target = c.timing === Timing.Instant ? 0 : c.timing === Timing.Hit || c.timing === Timing.Commit
    ? bulletTarget(c.x, c.timing, c.timedFrame) : c.x.cutFrame;
  const out = Math.round(at - c.start), swaps = swapsOut(c.y);
  for (let f = target; f <= out && f < c.castable.length; f++) {
    if (cutsAt(f, c.timing, target, holdFrom(c.x, c.y), swaps, c.x.animFrames, c.x.cutFrame, c.castable, c.available,
      c.mashSafe) === null)
      continue;
    throw new Error(
      `${c.owner.name}: ${c.pressed.name}, DASH, ${c.y.name}: ${c.y.name} comes out at frame ${f} without the dash, `
      + `${out} with it — the dash isn't needed: leave it out`);
  }
}
/** Does a transition into a press at untimed `t`, aimed at `target`, come out at frame `f` (`castable` read up to f),
 *  castable there and from the target on — the frames from its input to f where it does (null where it doesn't):
 *  - held (`held` the soonest frame it may be pressed, `holdFrom()`; null: not a hold): pressed
 *    `INPUT_PRECISION + HOLD_BUFFER` before it comes out, from that long before the target on but never sooner than
 *    `held`; castable on any of the `INPUT_PRECISION` frames before f, a hold begun early would come out early, so it
 *    is timed precisely: f at the target + `INPUT_PRECISION` at the soonest
 *  - precise: aimed at f - `INPUT_PRECISION` (from the target on), castable through every frame to f (instant's aim at
 *    0 only available); the one way into a swap
 *  - buffered (never a swap): only from the animation's end `anim` on — at it, shut on the frame before the press's
 *    last commit `lastCommit`; past it, castable on none of the `INPUT_PRECISION`
 *    frames before f — its input giving no other press through them */
function cutsAt(f: number, t: Timing, target: number, held: number | null, swaps: boolean, anim: number,
  lastCommit: number, castable: readonly boolean[], available: readonly boolean[], mashSafe: readonly boolean[] | null,
): number | null {
  const P = INPUT_PRECISION;
  if (f < target || !castable[f]) return null;
  // an input put in ahead (a buffer, a hold begun early) comes out as the press's animation (`anim`) ends, or past it
  // the first frame it can — never into an earlier cut, which only a precise input takes
  const atEnd = f === anim;
  // a hold pressed before the cast is on the press's clock only from the cast
  if (held !== null) {
    if (f - P - HOLD_BUFFER < Math.max(held, target - P - HOLD_BUFFER)) return null;
    let open = false;
    for (let g = Math.max(0, f - P); g < f; g++) if (castable[g]) open = true;
    if (atEnd || (!open && f > anim)) return Math.min(f, P + HOLD_BUFFER);
    return open && f >= target + P ? P + HOLD_BUFFER : null;
  }
  const p = f - P;
  if (p < 0) return null;
  // a buffer is pressed on a frame it can't come out on; it only ever comes out at the animation's end, so being shut
  // on the frame before the last commit is enough (inside the animation, frame 0 at the least). buffers coming out
  // sooner: change this
  const shutAt = Math.max(0, Math.min(lastCommit, anim) - 1);
  let precise = p >= target, buffered = !swaps && f >= anim && (!atEnd || !castable[shutAt]);
  for (let g = p; g < f && (precise || buffered); g++) {
    const open = g === 0 && t === Timing.Instant ? !!available[0] : !!castable[g];
    if (!open) precise = false;
    if ((castable[g] && !atEnd) || (mashSafe !== null && !mashSafe[g])) buffered = false;
  }
  return precise ? P : buffered ? 0 : null;
}
/** The soonest frame of `x`'s clock a hold into `next` may be pressed on (null: `next` is no hold): `INPUT_PRECISION`
 *  before the cast where `x` is on the same button (Basic into a held Basic), else from the cast (Basic into a held
 *  Skill). */
function holdFrom(x: Action, next: Action): number | null {
  if (!next.heldInput) return null;
  const tap = next.input === Input.BasicHold ? Input.Basic : next.input === Input.SkillHold ? Input.Skill
    : Input.Liberation;
  return x.input === tap || x.input === next.input ? -INPUT_PRECISION : 0;
}
/** Let the watched press go at frame `cut`: the clock gives back the rest of its horizon, its bullets not committed by
 *  then never land (a swap's all do), its end comes there, and its row reads the cut. */
function applyCut(state: State, w: TransitionWatch, cut: number): void {
  // a cut for the break cuts like any press's, even ahead of a swap: the swap comes after the break
  const brk = w.breakAt === cut, swaps = w.swaps && !brk;
  // one past the animation's end and the input it took (`INPUT_PRECISION` precise, none buffered, a hold's lead)
  // stops the press at its animation's end (a summon's own frames stay its): the rest, that input included, is a
  // wait row of its own, its bullets kept or dropped by the whole cut
  const anim = w.whole.animFrames;
  const wait = !swaps && !brk && !w.dash && cut > anim + w.inputDelay ? cut - anim : 0, stop = cut - wait;
  const row = w.row!, at = w.start + stop, held = w.start + w.horizon + 1;
  if (state.playsTo === held) state.playsTo = Math.max(w.playsToBefore === held ? w.start : w.playsToBefore, at);
  let last = at;
  state.timed = state.timed.filter((h) => {
    if (h.into !== row || h.action?.half !== "hit") return true;
    if (!swaps && w.whole.bullets[h.action.hitIndex]!.commitFrame > cut) {
      // a bullet that never lands is no hit still to come: the last that does reads `lastHit()`
      if (row.pending) row.pending--;
      return false;
    }
    last = Math.max(last, h.due);
    return true;
  });
  const frames = stop - Math.min(stop, state.frozenWithin(w.start, at));
  for (const h of state.timed) {
    if (h.into !== row) continue;
    if (h.action?.half === "end") {
      if (!swaps) h.due = last;
      // its end reads it cut (`pressCut()`)
      h.cut = true;
    }
    h.frames = frames;
  }
  sortByDue(state.timed);
  const shown = row as Partial<ResolvedSnapshot>;
  if (shown.frames !== undefined) shown.frames = frames;
  row.cutAt = stop;
  row.inputDelay = w.inputDelay;
  if (brk) row.nextInput = Input.TuneBreak;
  // the free dash plays as the rotation's next step comes up, at its own frame
  if (w.dash) {
    row.nextInput = w.dash.input;
    state.dashCut = { action: w.dash, at, out: w.dashOut, delay: w.dashDelay };
  }
  w.owner.endsAt = w.start + (swaps ? w.whole.animFrames : stop);
  if (wait) state.waitCut = { frames: wait, forPress: w.next.name, at };
  // cut within an input's precision (an insta swap too), a press never gets where it goes; a jump always lifts
  if (cut <= INPUT_PRECISION && w.pressed.genre !== Genre.Jump) w.owner.position = w.standBefore;
  // the break plays as the rotation's next step comes up (`breakTaken()`)
  if (brk && state.lastOwn === row) state.breakCut = true;
}
/** Is `next` a background press the one before plays on behind — a SWAP, an Outro with no animation of its own, or
 *  any other `Timing.Background` cast. An animated Outro cuts the press before it like any press. */
const swapsOut = (next: Action): boolean => next.genre === Genre.Outro ? !next.animFrames
  : next.input === Input.SwapOut || next.timing === Timing.Background;
