import { SKIP, dashFor, NO_VALID_DASH } from "../def/action.js";
import type { Action } from "../def/action.js";
import { AUTO_DASH } from "../def/markers.js";
import { bulletTarget, timingProblem } from "../def/actionhelpers.js";
import { asSource } from "../hooks/stacks.js";
import { inputActions } from "./inputs.js";
import type { TeamMember } from "../state/member.js";
import type { Result, ResolvedSnapshot } from "../score/result.js";
import { resolving, ctx } from "../state/runtime.js";
import { STAMINA_TO_GLIDE } from "../state/stamina.js";
import type { State } from "../state/state.js";
import { Input, Cast } from "../def/stats.js";
import { BreakIntent, Timing, HOLD_BUFFER, INPUT_PRECISION } from "../def/actiondef.js";
import type { Position } from "../def/stats.js";
import { nextWritten, pressesOf } from "./steps.js";
import type { StepQueue } from "./steps.js";
import { sortByDue } from "../state/timed.js";

interface TransitionWatch {
  state: State; owner: TeamMember; pressed: Action; x: Action; whole: Action; next: Action; timing: Timing;
    timedFrame: number;
  start: number; horizon: number; swaps: boolean; standBefore: Position | null;
  row: Result | null; playsToBefore: number; resolve: (() => Action | null) | null;
  castable: boolean[]; mashSafe: boolean[]; available: boolean[];
  breaks: boolean[] | null;
  breakAt: number;
  inputDelay: number;
  dashes: boolean[] | null;
  dashMash: boolean[]; dashBy: Action | null;
  dash: Action | null; dashOut: number; dashDelay: number;
  target: number; first: number;
  listedFor: Action | null; listed: boolean;
  memo: { owner: TeamMember; prev: Action | null; met: Map<Action, boolean> };
  key: [number, Position | null, number, number, number, number, number, number, number, number];
  read: number; given: boolean;
  tb: Action | null;
  cutAhead: number; strideTo: number;
}
export let watching: TransitionWatch | null = null;
export const setWatching = (w: TransitionWatch): void => {
  watching = w;
};
export function openWatch(state: State, steps: StepQueue, owner: TeamMember, pressed: Action, whole: Action,
    castAt: number, timing: Timing, timedFrame: number, intent: BreakIntent): TransitionWatch | null {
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
  const resolve = resolveFn ? () => resolving(resolveFn) : null;
  let x = pressed;
  const fail = (why: string): never => {
    throw new Error(`${owner.name}: ${pressed.name}: ${why}`);
  };
  if (timing === Timing.Implied) timing = Timing.Commit;
  const noBreak = timing === Timing.InstaSwap;
  if (noBreak) {
    if (next.cast === Cast.Outro && next.animFrames > 0) fail(`.instaSwap() into ${next.name}, an Outro with an `
      + `animation — write .insta() there`);
    if (!(next.input === Input.SwapOut || next.cast === Cast.Outro)) fail(`.instaSwap() into ${next.name} — it goes `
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
  let last = Math.max(whole.animFrames, whole.blocks.swap, whole.lastHitDelay());
  for (const h of state.timed)
    if (state.slots[h.slot] === owner && h.due > castAt) last = Math.max(last, h.due - castAt);
  if (next.cast === Cast.Outro || next.input === Input.SwapOut) last = Math.max(last, state.noSwapUntil - castAt);
  const swaps = swapsOut(next);
  if (next.cast === Cast.Dash) {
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
      after.cast !== Cast.Dash && after.cast !== Cast.Jump
      ? { state, owner, pressed, x, y: after, start: castAt, timing, timedFrame, castable: [], available: [],
        mashSafe: [], dashed: false } : null;
  }
  const looks = AUTO_DASH.on && timing !== Timing.Timed && next.input !== Input.Auto && next.cast !== Cast.Dash &&
    next.cast !== Cast.Jump
    && x.cast !== Cast.Dash && x.cast !== Cast.Jump && (x.endPosition === null || x.endPosition === stood);
  return {
    state, owner, pressed, x, whole, next, timing, timedFrame, start: castAt,
      horizon: last + INPUT_PRECISION + HOLD_BUFFER + 1,
    swaps, standBefore: stood, row: null, playsToBefore: 0, resolve,
    castable: [], mashSafe: [], available: [],
    breaks: !noBreak && intent !== BreakIntent.NoBreak && state.enemy.resonator?.breakFor ? [] : null,
      breakAt: -1, inputDelay: 0,
    dashes: looks ? [] : null, dashMash: [], dashBy: null, dash: null, dashOut: 0, dashDelay: 0,
    target: timing === Timing.Instant ? 0 : timing === Timing.Hit || timing === Timing.Commit
      ? bulletTarget(x, timing, timedFrame) : x.cutFrame, first: firstHit(x),
    listedFor: null, listed: false,
    memo: { owner, prev: null, met: new Map() }, key: [-1, null, 0, 0, 0, 0, 0, 0, 0, 0],
    read: 0, given: false, tb: null, cutAhead: -1, strideTo: -1,
  };
}
const firstHit = (x: Action): number => (x.bullets.length ? bulletTarget(x, Timing.Hit, 1) : 0);
export function settleTransition(state: State): void {
  const w = watching;
  if (!w || w.state !== state || !w.row) return;
  if (state.frame >= state.fightEnd) {
    watching = null;
    return;
  }
  const now = state.real - w.start;
  w.strideTo = -1;
  if (w.cutAhead >= 0) {
    if (now === w.cutAhead) {
      watching = null;
      applyCut(state, w, now);
      return;
    }
    w.cutAhead = -1;
    w.breakAt = -1;
    w.inputDelay = 0;
  }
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
function quietFor(w: TransitionWatch): number {
  const state = w.state, real = state.real;
  if (!state.stamina.steadyAbove(STAMINA_TO_GLIDE, state.frame)) return 1;
  let q = state.timed.length ? state.timed[0]!.due - real : Infinity;
  if (q <= 1) return q;
  const frozen = state.frozenFrom(real);
  if (frozen > 0) return Math.min(q, frozen);
  q = Math.min(q, state.nextFreezeAfter(real) - real, state.motionFrom > real ? state.motionFrom - real : Infinity);
  const frame = state.frame;
  q = Math.min(q, state.nextExpiry + 1 - frame, state.fightEnd - frame);
  for (const s of w.owner.cooldowns.values()) if (s.next > frame && s.next - frame < q) q = s.next - frame;
  return q <= 1 ? q : Math.min(q, state.ticksIn());
}
function readAhead(w: TransitionWatch, f: number): void {
  if (w.dashes) return;
  const state = w.state;
  const end = Math.min(f + quietFor(w), w.horizon);
  if (!(end > f + 1)) return;
  const { x, next, tb } = w;
  const available = w.available[f]!, mashSafe = w.mashSafe[f]!, given = w.given;
  const swapsOff = next.cast === Cast.Outro || next.input === Input.SwapOut;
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
  settleDashCheck(state, w.start + (w.cutAhead >= 0 ? w.cutAhead - 1 : g - 1));
  w.strideTo = w.start + g;
}
function givesOn(owner: TeamMember, input: Input, after: Action | null): Action | null {
  let first: Action | null = null;
  for (const a of inputActions(owner, input)) {
    if (!a.availableOn(owner, null, after)) continue;
    if (a.ready(owner)) return a;
    first ??= a;
  }
  return first;
}
function recordFrame(w: TransitionWatch, f: number): void {
  ctx.state = w.state;
  ctx.slot = w.owner;
  const now = w.resolve?.();
  if (now && now !== SKIP && now.input === w.next.input) w.next = now;
  const { owner, x, next } = w, root = rootPress;
  const prev = owner.lastPress ?? w.pressed;
  const k = w.key, f5 = owner.forte, memo = w.memo;
  const stamina = Math.min(w.state.stamina.at(w.state.frame), STAMINA_TO_GLIDE);
  if (k[0] !== ctx.poolVersion || memo.prev !== prev || k[1] !== owner.position || k[2] !== owner.concerto
    || k[3] !== f5[0] || k[4] !== f5[1] || k[5] !== f5[2] || k[6] !== f5[3] || k[7] !== f5[4]
    || k[8] !== w.state.offtune || k[9] !== stamina) {
    k[0] = ctx.poolVersion; k[1] = owner.position; k[2] = owner.concerto;
    k[3] = f5[0]!; k[4] = f5[1]!; k[5] = f5[2]!; k[6] = f5[3]!; k[7] = f5[4]!;
    k[8] = w.state.offtune; k[9] = stamina;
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
    given = available ? next : listed ? givesOn(owner, next.input, prev) : null;
  } finally {
    ctx.validMemo = null;
  }
  const isNext = !!given && root(given) === root(next);
  w.given = isNext;
  const swapsOff = next.cast === Cast.Outro || next.input === Input.SwapOut;
  const gate = x.freeForNext(next, f) === f && (!swapsOff || w.start + f >= w.state.noSwapUntil);
  w.available[f] = available;
  w.castable[f] = gate && isNext;
  w.mashSafe[f] = given === null || isNext || !given.ready(owner) || x.freeForNext(given, f) !== f ||
    (swapsOff && w.start + f < w.state.noSwapUntil);
  if (w.dashes) {
    const dash = dashFor(false, prev);
    const valid = dash !== NO_VALID_DASH;
    w.dashBy = valid ? dash : null;
    w.dashes[f] = valid && dash.ready(owner) && x.freeForNext(dash, f) === f;
    const other = valid ? givesOn(owner, dash.input, prev) : null;
    w.dashMash[f] = !valid || other === null || root(other) === root(dash) || !other.ready(owner) ||
      x.freeForNext(other, f) !== f;
  }
  const enemy = w.state.enemy.resonator;
  if (w.breaks && enemy?.breakFor) {
    const tb = asSource(enemy, () => enemy.breakFor!(w.whole));
    w.tb = tb;
    w.breaks[f] = !!tb && x.freeForNext(tb, f) === f;
  }
}
function decideCut(w: TransitionWatch, f: number): number | null {
  const t = w.timing, c = w.castable;
  if (w.next.input === Input.Auto) {
    w.inputDelay = 0;
    return f >= w.whole.animFrames ? f : null;
  }
  const b = w.breaks;
  const breakDelay = !b ? null : t === Timing.Timed 
    ? (f === w.timedFrame && b[f] ? 0 : null)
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
  if (delay === null && w.dashes && freeDash(w, f)) return f;
  if (delay === null) return null;
  w.inputDelay = delay;
  if (w.swaps) return f;
  const lc = w.x.cutFrame, first = w.first;
  // A last commit inside INPUT_PRECISION cuts where instant does: either timing stands there.
  const atLast = t === Timing.Commit && w.target === lc;
  if (!atLast && f >= lc && lc > 0 && !(t === Timing.Instant && lc <= INPUT_PRECISION))
    failCut(w, ` cuts at frame ${f}, at or past its last commit (${lc}) — leave it at .commit()`);
  if (t === Timing.Instant && first > INPUT_PRECISION && f > first)
    failCut(w, ` cuts at frame ${f}, past its first hit (${first}) — write .hit() instead`);
  return f;
}
function failCut(w: TransitionWatch, why: string): never {
  throw new Error(`${w.owner.name}: ${w.pressed.name}: ${w.timing} timing into ${w.next.name}${why}`);
}
function freeDash(w: TransitionWatch, f: number): boolean {
  const P = INPUT_PRECISION, t = w.timing, lc = w.x.cutFrame, dash = w.dashBy;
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
  const { state, owner, x, next } = w, swapsOff = next.cast === Cast.Outro || next.input === Input.SwapOut;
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
  if (own === Infinity) return false;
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
interface DashCheck {
  state: State; owner: TeamMember; pressed: Action; x: Action; y: Action; start: number; timing: Timing;
  timedFrame: number; castable: boolean[]; available: boolean[]; mashSafe: boolean[];
  dashed: boolean;
}
export let dashCheck: DashCheck | null = null;
const rootPress = (a: Action): Action => {
  while (a.formOf) a = a.formOf;
  return a;
};
export function settleDashCheck(state: State, real = state.real): void {
  const c = dashCheck;
  if (!c || c.state !== state) return;
  const now = real - c.start;
  ctx.state = state;
  ctx.slot = c.owner;
  const { owner, pressed, x, y } = c;
  const swapsOff = y.cast === Cast.Outro || y.input === Input.SwapOut;
  while (c.castable.length <= now) {
    const f = c.castable.length;
    const available = y.availableOn(owner, null, pressed);
    const valid = available ? [] : inputActions(owner, y.input).filter((a) => a.availableOn(owner, null, pressed));
    const given = available ? y : valid.find((a) => a.ready(owner)) ?? valid[0] ?? null;
    const isY = !!given && rootPress(given) === rootPress(y);
    c.available[f] = available;
    c.castable[f] = isY && y.ready(owner) && x.freeForNext(y, f) === f &&
      (!swapsOff || c.start + f >= state.noSwapUntil);
    c.mashSafe[f] = given === null || isY || !given.ready(owner) || x.freeForNext(given, f) !== f ||
      (swapsOff && c.start + f < state.noSwapUntil);
  }
}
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
// The frames from the input to its coming out at `f` (0: buffered), null where it doesn't.
function cutsAt(f: number, t: Timing, target: number, held: number | null, swaps: boolean, anim: number,
  lastCommit: number, castable: readonly boolean[], available: readonly boolean[], mashSafe: readonly boolean[] | null,
): number | null {
  const P = INPUT_PRECISION;
  if (f < target || !castable[f]) return null;
  const atEnd = f === anim;
  if (held !== null) {
    if (f - P - HOLD_BUFFER < Math.max(held, target - P - HOLD_BUFFER)) return null;
    let open = false;
    for (let g = Math.max(0, f - P); g < f; g++) if (castable[g]) open = true;
    if (atEnd || (!open && f > anim)) return Math.min(f, P + HOLD_BUFFER);
    return open && f >= target + P ? P + HOLD_BUFFER : null;
  }
  const p = f - P;
  if (p < 0) return null;
  // A buffer only comes out at the animation's end, so being shut on the frame before the last
  // commit is enough. Buffers coming out sooner would change this.
  const shutAt = Math.max(0, Math.min(lastCommit, anim) - 1);
  let precise = p >= target, buffered = !swaps && f >= anim && (!atEnd || !castable[shutAt]);
  for (let g = p; g < f && (precise || buffered); g++) {
    const open = g === 0 && t === Timing.Instant ? !!available[0] : !!castable[g];
    if (!open) precise = false;
    if ((castable[g] && !atEnd) || (mashSafe !== null && !mashSafe[g])) buffered = false;
  }
  return precise ? P : buffered ? 0 : null;
}
function holdFrom(x: Action, next: Action): number | null {
  if (!next.heldInput) return null;
  const tap = next.input === Input.BasicHold ? Input.Basic : next.input === Input.SkillHold ? Input.Skill
    : Input.Liberation;
  return x.input === tap || x.input === next.input ? -INPUT_PRECISION : 0;
}
function applyCut(state: State, w: TransitionWatch, cut: number): void {
  const brk = w.breakAt === cut, swaps = w.swaps && !brk;
  const anim = w.whole.animFrames;
  const wait = !swaps && !brk && !w.dash && cut > anim + w.inputDelay ? cut - anim : 0, stop = cut - wait;
  const row = w.row!, at = w.start + stop, held = w.start + w.horizon + 1;
  if (state.playsTo === held) state.playsTo = Math.max(w.playsToBefore === held ? w.start : w.playsToBefore, at);
  let last = at;
  state.timed = state.timed.filter((h) => {
    if (h.into !== row || h.action?.half !== "hit") return true;
    if (!swaps && w.whole.bullets[h.action.hitIndex]!.commitFrame > cut) {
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
  if (w.dash) {
    row.nextInput = w.dash.input;
    state.dashCut = { action: w.dash, at, out: w.dashOut, delay: w.dashDelay };
  }
  w.owner.endsAt = w.start + (swaps ? w.whole.animFrames : stop);
  if (wait) state.waitCut = { frames: wait, forPress: w.next.name, at };
  if (cut <= INPUT_PRECISION && w.pressed.cast !== Cast.Jump) w.owner.position = w.standBefore;
  if (brk && state.lastOwn === row) state.breakCut = true;
}
const swapsOut = (next: Action): boolean => next.cast === Cast.Outro ? !next.animFrames
  : next.input === Input.SwapOut || next.timing === Timing.Background;
