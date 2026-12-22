import { resolvedIntro, INTRO_ENTRY, SWAP, CONTINUE, leavesField, ActionGroup, pressBefore, TimedStep, SKIP, EveryOther } from "../def/action.js";
import type { Action } from "../def/action.js";
import { DOUBLE_ENTRY, SWAP_EXIT, FREE_INTRO } from "../def/markers.js";
import { isCast } from "../hooks/reads.js";
import { PLAYING, run, swapInOf, swapInAt } from "./run.js";
import type { Result } from "../score/result.js";
import { teamPlayable, slotPosition, checkSwapOuts, trailingRun, pressOf } from "../def/rotation.js";
import type { Rotation, Chain } from "../def/rotation.js";
import { inputActions } from "./inputs.js";
import { ctx, resolving } from "../state/runtime.js";
import type { State } from "../state/state.js";
import { Position, Cast, Input } from "../def/stats.js";
import { useDelays } from "../def/actiondef.js";

const SUCCESSORS = new Map<string, Map<object, { slot: number; visit: object; }>>();
const ROTATION_ID = new WeakMap<Rotation, number>();
const rotationsKey = (rotations: Rotation[]): string => rotations.map((r) => {
  let id = ROTATION_ID.get(r);
  if (id === undefined) ROTATION_ID.set(r, (id = ROTATION_ID_NEXT.n++));
  return id;
}).join(",");
const ROTATION_ID_NEXT = { n: 0 };
export interface Fight { sections: Result[][]; starts: number[]; end: number; complete: number; blind: boolean; }
function pressNow(entry: Action): Action | null {
  let a: Action | null = entry instanceof ActionGroup ? entry.actions[0]! : entry;
  if (a instanceof TimedStep) a = a.of;
  while (a && a !== SKIP && a.resolveFn) a = resolving(a.resolveFn);
  return a === SKIP ? null : a;
}
function fromNeutral(state: State, list: Action[]): Action[] {
  const entry = list[0];
  if (!entry) return list;
  const group = entry instanceof ActionGroup ? entry : null;
  const first = group ? group.actions[0]! : entry;
  ctx.state = state;
  ctx.slot = state.slot;
  if ((first instanceof TimedStep && first.noSkip) || !pressNow(first)) return list;
  const rest = group && group.actions.length - 1 > group.trailing
    ? [group.withoutFirst(), ...list.slice(1)]
    : list.slice(list[1] && pressBefore(list[1]) === entry ? 2 : 1);
  for (const later of rest) {
    const next = pressNow(later);
    if (!next) continue;
    if (!next.availableOn(state.slot, null, null, Position.Grounded)) return list;
    state.neutral = true;
    if ((first instanceof TimedStep ? first.of : first) instanceof EveryOther) state.slot.everyOther++;
    return rest;
  }
  return list;
}
export interface FightError extends Error { fight?: { sections: Result[][]; state: State; }; }

// Order: start-of-combat sections, slot 1's SWAPIN chain, then Intro chains round the team.
// A leader with a double Intro: pre-visits (or only visits) in team order, then main visits.
export function runRotations(state: State, rotations: Rotation[], count: number, limit = Infinity): Fight {
  rotations.forEach((r, i) => {
    state.slots[i]!.delays = r.delays;
    state.slots[i]!.intros = [...r.mains, ...r.firstIntros, ...r.slotIntros.flat(), ...r.doubles, ...r.firstDoubles]
      .flatMap((c) => c.intros ?? []);
  });
  state.fightEnd = limit;
  const out: Result[][] = [[]], depth = PLAYING.length;
  try {
    return playRotations(state, rotations, count, limit, out);
  } catch (e) {
    if (e instanceof Error && !(e as FightError).fight) {
      const sections = out.map((rows) => rows.slice());
      sections[sections.length - 1]!.push(...(PLAYING[depth] ?? []));
      sections.forEach((rows, k) => {
        for (const r of rows) r.section = k;
      });
      (e as FightError).fight = { sections, state };
    }
    throw e;
  } finally {
    PLAYING.length = depth;
    useDelays(null);
    state.fightEnd = Infinity;
  }
}
function playRotations(state: State, rotations: Rotation[], count: number, limit: number, out: Result[][]): Fight {
  const why = teamPlayable(rotations, state.slots.map((s) => s.name));
  if (why) throw new Error(why);
  const visited = new Set<number>();
  const swapInto = (i: number): void => state.slots[i]!.swappedInto(Math.max(state.real, state.playsTo));
  const arrivingSwapIn = (i: number): Action | null => swapInOf(state, i);
  const chainOverriding = (i: number, chains: readonly Chain[]): Chain => {
    const slot = state.slots[i]!, goesOn = slot.canContinue(Math.max(state.real, state.playsTo));
    const carriesOn = goesOn && chains.find((c) => c.swapIn === CONTINUE);
    if (carriesOn) return carriesOn;
    const swapIns = new Set(inputActions(slot, Input.SwapIn).map(pressOf)), usual = swapInAt(state, i);
    const open = chains.filter((c) => {
      ctx.slot = slot;
      const press = c.swapIn === CONTINUE ? null : pressNow(c.swapIn!);
      return !!press && press.availableOn(slot, null);
    });
    const chain = open.find((c) => !swapIns.has(c.swapIn!)) ?? open.find((c) => c.swapIn === usual) ?? open[0] ??
      (chains.length === 1 ? chains[0] : undefined);
    if (!chain) throw new Error(`${slot.name} is swapped back into during their ${slot.playing!.action.name}, but no `
      + `SWAPIN chain opens on a press that can end it (only ${chains.map((c) => c.swapIn!.name).join(", ")}) — write `
      + `one${goesOn ? ", or CONTINUE to play it on" : ""}`);
    return chain;
  };
  const stillThere = (i: number): boolean => state.slots[i]!.standsAt(Math.max(state.real, state.playsTo));
  const openerChain = (i: number): Chain | null => {
    const r = rotations[i]!;
    const lists = [!visited.has(i) ? r.firstOpeners : [], r.openers.length ? r.openers : r.firstOpeners];
    if (!lists.some((l) => l.length)) return null;
    if (stillThere(i)) return chainOverriding(i, lists.flat());
    const want = arrivingSwapIn(i);
    for (const list of lists) for (const c of list) if (c.swapIn === want) return c;
    const only = lists.find((l) => l.length)!;
    if (only.length === 1) return only[0]!;
    const listed = [...new Set(lists.flat().map((c) => c.swapIn!.name))];
    throw new Error(`${state.slots[i]!.name} swaps in on ${want?.name ?? "nothing"}, but their rotation has no SWAPIN `
      + `chain opening on it (only ${listed.join(", ")}) — write one`);
  };
  const arrivingIntro = (i: number): Action => {
    const was = ctx.slot;
    ctx.state = state;
    ctx.slot = state.slots[i]!;
    try {
      return resolving(resolvedIntro);
    } finally {
      ctx.slot = was;
    }
  };
  const chainFor = (i: number, lists: readonly (readonly Chain[])[]): Chain => {
    const intro = arrivingIntro(i);
    for (const list of lists) for (const c of list) if (c.intros!.includes(intro)) return c;
    const only = lists.find((l) => l.length);
    if (only?.length === 1) return only[0]!;
    const listed = [...new Set(lists.flat().flatMap((c) => c.intros!.map((a) => a.name)))];
    throw new Error(`${state.slots[i]!.name} arrives on ${intro.name}, but their rotation has no chain opening on it `
      + `here (only ${listed.join(", ")}) — list it`);
  };
  const preOpenerChain = (i: number): Chain => {
    const list = rotations[i]!.preOpeners;
    if (!list.length) throw new Error(
      `${state.slots[i]!.name} is swapped into for a pre-visit but declares no SWAPIN chain running into it`);
    if (stillThere(i)) return chainOverriding(i, list);
    const want = arrivingSwapIn(i);
    return list.find((c) => c.swapIn === want) ?? (list.length === 1 ? list[0]! : (() => {
      throw new Error(`${state.slots[i]!.name} swaps in on ${want?.name ?? "nothing"} for a pre-visit, but no `
        + `pre-visit SWAPIN chain opens on it`);
    })());
  };
  const doubleChain = (i: number): Chain | undefined => {
    const r = rotations[i]!;
    if (!r.doubles.length) return undefined;
    return chainFor(i, [!visited.has(i) ? r.firstDoubles : [], r.doubles]);
  };
  const last = state.slots.length - 1;
  let closer = last;
  const starts: number[] = [0];
  let opensAt = 0;
  let section = 0;
  const going = (): boolean => section + (closing ? 1 : 0) < count &&
    state.gameOf(Math.max(state.real, state.playsTo)) < limit;
  const finish = (): Fight => {
    const blind = state.successorMissed;
    state.successor = null;
    state.lastHandoff = null;
    if (section + (closing ? 1 : 0) < count) {
      const ends = [...starts.slice(1), closing ? opensAt : Infinity];
      while (starts.length > 1 && starts[starts.length - 1]! >= limit) {
        starts.pop();
        out.pop();
        ends.pop();
      }
      for (let k = 0; k < out.length; k++) out[k] = out[k]!.filter((r) => r.starts < limit);
      out.forEach((rows, k) => {
        for (const r of rows) r.section = k;
      });
      return { sections: out, starts, end: limit, complete: ends.filter((at) => at <= limit).length, blind };
    }
    let end = 0, endReal = 0, cutoff = 0;
    const drainUntil = state.drainUntil;
    let outro = fightEnd;
    if (!outro && finalTo >= 0) {
      const rows = out[section]!, name = state.slots[finalFrom]!.name;
      for (let k = rows.length - 1; k >= 0 && !outro; k--)
        if (rows[k]!.member === name && isCast(rows[k]!.action, Cast.Outro) && !rows[k]!.queued) outro = rows[k]!;
    }
    if (outro) {
      const rows = out[section]!;
      rows.length = rows.indexOf(outro) + 1;
      cutoff = endReal = outro.realStarts;
    } else {
      cutoff = endReal = Math.max(state.real, state.playsTo);
    }
    end = state.gameOf(endReal);
    state.timed = state.timed.filter((h) => h.due <= cutoff);
    if (state.timed.length || state.behindNext.length) out[section]!.push(...run(state, [], true, cutoff));
    if (drainUntil > endReal && drainUntil < Infinity) {
      endReal = drainUntil;
      end = state.gameOf(endReal);
    }
    out.forEach((rows, k) => {
      for (const r of rows) r.section = k;
    });
    return { sections: out, starts, end, complete: out.length, blind };
  };

  let closing = false;
  // The closing slot's visit can run inside another slot's wait for its main visit: the close is
  // held until that wait ends, or the waiting slot's main visit would open the next section.
  let awaiting = 0, closePending = false;
  let fightEnd: Result | null = null;
  let finalTo = -1, finalFrom = -1;
  let pendingAt = -1, pendingOpens = 0;
  // `doubled`: pre-visit played, main visit still owed. `mained`: main visit played this trip.
  const doubled = new Set<number>(), mained = new Set<number>();
  let cycleStart = 0;
  const place = (snaps: Result[]): void => {
    if (closing) {
      section++;
      closing = false;
      out.push([]);
      starts.push(opensAt);
    }
    out[section]!.push(...snaps);
  };

  const introChain = (i: number): Chain => {
    const r = rotations[i]!, at = slotPosition(rotations, i);
    return chainFor(i, [!visited.has(i) ? r.firstIntros : [], at >= 0 ? r.slotIntros[at]! : [], r.mains]);
  };
  let swapped = false;
  const arrival = (i: number): Chain => {
    if (!swapped) return introChain(i);
    swapped = false;
    const c = openerChain(i);
    if (!c) throw new Error(`${state.slots[i]!.name} is swapped into but declares no SWAPIN chain`);
    return c;
  };

  if (rotations.some((r) => r.doubles.length)) {
    const key = rotationsKey(rotations);
    let known = SUCCESSORS.get(key);
    if (!known) SUCCESSORS.set(key, (known = new Map()));
    state.successor = known;
  } else state.successor = null;
  state.successorMissed = false;
  let fresh = true;
  const runChain = (i: number, chain: Chain): void => {
    state.active = i;
    if (state.lastHandoff) {
      if (state.successor && state.lastHandoff.from) state.successor.set(state.lastHandoff.from,
        { slot: i, visit: chain });
      if (chain.cast) state.slots[i]!.arrive(state.lastHandoff.real);
      state.slots[i]!.handoffAt = state.lastHandoff.at;
      state.lastHandoff = null;
    }
    if (!state.slots[i]!.resonator) throw new Error(`${state.slots[i]!.name} outros but has no Resonator equipped`);
    const preVisit = chain.entry === DOUBLE_ENTRY || !!chain.pre;
    state.outroDir = preVisit ? -1 : 1;
    visited.add(i);
    const casts = chain.body;
    if (!preVisit) { if (!mained.size) cycleStart = i; mained.add(i); }
    swapped = chain.exit === SWAP_EXIT;
    const closes = i === closer && !preVisit && !awaiting;
    const final = closes && section + 1 >= count;
    const exit = [swapped ? SWAP : chain.exit];
    const list = chain.entry === INTRO_ENTRY || chain.entry === DOUBLE_ENTRY ? [chain.cast!, ...casts, ...exit]
      : [...casts, ...exit];
    state.slots[i]!.visitChain = chain;
    checkSwapOuts(state.slots[i]!.name, list);
    let to = (i + 1) % rotations.length;
    for (let k = 0; k < rotations.length && mained.has(to) && !(to === cycleStart &&
        mained.size >= rotations.length) && to !== i; k++) {
      to = (to + 1) % rotations.length;
    }
    state.swapTo = to;
    const snaps = run(state, fresh && list[0] !== chain.cast ? fromNeutral(state, list) : list);
    fresh = false;
    state.swapTo = -1;
    state.outroDir = 1;
    const name = state.slots[i]!.name;
    const resolvedSwap = !swapped && !!chain.exit?.resolveFn && snaps.some((r) => r.member === name &&
      r.action.plainSwap && !r.queued);
    if (resolvedSwap) swapped = true;
    if (final && !swapped) {
      const next = state.successor ? state.successorOf(chain) : null;
      finalTo = state.successor ? next?.slot ?? -1 : (i + 1) % rotations.length;
      finalFrom = i;
    }
    if (swapped) {
      const real = Math.max(state.real, state.playsTo), at = state.gameOf(real);
      swapInto(to);
      state.active = to;
      state.slots[to]!.handoffAt = at;
      state.lastHandoff = { from: chain, real, at };
    }
    let at = -1;
    if (closes && !swapped && !final) {
      const name = state.slots[i]!.name;
      for (let k = snaps.length - 1; k >= 0 && at < 0; k--)
        if (snaps[k]!.member === name && isCast(snaps[k]!.action, Cast.Outro) && !snaps[k]!.queued) at = k;
    }
    if (at >= 0) {
      place(snaps);
      closing = true;
      opensAt = state.slots[state.active]!.handoffAt;
      return;
    }
    place(snaps);
    if (i === closer && !preVisit) {
      if (section + 1 >= count && !final && !swapped) {
        const name = state.slots[i]!.name;
        for (let k = snaps.length - 1; k >= 0 && !fightEnd; k--)
          if (snaps[k]!.member === name && isCast(snaps[k]!.action, Cast.Outro) && !snaps[k]!.queued)
          fightEnd = snaps[k]!;
      }
      opensAt = state.gameOf(Math.max(state.real, state.playsTo));
      if (awaiting) {
        closePending = true;
        const rows = out[section]!, name = state.slots[i]!.name;
        pendingAt = -1;
        for (let k = rows.length - 1; k >= rows.length - snaps.length && pendingAt < 0; k--)
          if (rows[k]!.member === name && isCast(rows[k]!.action, Cast.Outro) && !rows[k]!.queued) pendingAt = k;
        pendingOpens = state.slots[state.active]!.handoffAt;
      } else {
        closing = true;
      }
    }
  };

  const starters: number[] = [];
  const startOf = (i: number): Action[] | null => {
    const r = rotations[i]!, at = slotPosition(rotations, i);
    return (at >= 0 ? r.startCombat[at] : null) ?? r.startCombat[2]!;
  };
  rotations.forEach((_, i) => { if (startOf(i)) starters.push(i); });
  state.inStart = true;
  for (let k = 0; k < starters.length; k++) {
    const i = starters[k]!;
    const next = starters[k + 1] ?? 0;
    state.active = i;
    state.toOpener = k === starters.length - 1;
    const opening = startOf(i)!;
    const last = opening[opening.length - 1]!;
    checkSwapOuts(state.slots[i]!.name, opening);
    const stays = next === i && leavesField(last);
    const tail = trailingRun(opening);
    const chain = stays ? [...opening.slice(0, tail), ...(last === SWAP ? [] : opening.slice(tail))] : opening;
    state.swapTo = stays ? -1 : next;
    out[section]!.push(...run(state, fresh ? fromNeutral(state, chain) : chain));
    fresh = false;
    state.swapTo = -1;
    if (!stays) swapInto(next);
    state.active = next;
  }
  state.inStart = false;
  state.toOpener = false;

  const opener = FREE_INTRO.on ? doubleChain(0) ?? introChain(0)
    : rotations[0]!.doubles.length && rotations[0]!.preOpeners.length ? preOpenerChain(0) : openerChain(0)!;
  runChain(0, opener);

  let handedBack: number | null = null;
  const visit = (i: number): void => {
    const from = handedBack;
    handedBack = null;
    const nxt = (i + 1) % rotations.length;
    if (mained.has(i)) {
      if (i !== cycleStart || mained.size < rotations.length) { state.active = nxt; return; }
      mained.clear();
    }
    let giver = from ?? (i + rotations.length - 1) % rotations.length;
    const preVisitDue = (at: number): boolean => !mained.has(at) && !doubled.has(at) && !!rotations[at]!
      .doubles.length && rotations[at]!.doubles[0]!.exit !== SWAP_EXIT;
    const paired = !!mained.size && preVisitDue(i) && preVisitDue(nxt);
    // An outro-form pre-visit waits for the trip's opening visit; a swap-form one may precede it.
    const ahead = !mained.has(nxt) && !paired ? doubleChain(nxt) : undefined;
    const d = ahead && (mained.size || ahead.exit === SWAP_EXIT) ? ahead : undefined;
    if (d && !doubled.has(nxt)) {
      doubled.add(nxt);
      if (d.exit !== SWAP_EXIT) {
        runChain(nxt, d);
        giver = nxt;
      } else {
        state.active = nxt;
        state.outroDir = -1;
        if (state.lastHandoff) state.slots[nxt]!.arrive(state.lastHandoff.real);
        const body = [d.cast!, ...d.body];
        checkSwapOuts(state.slots[nxt]!.name, body);
        state.swapTo = i;
        place(run(state, [...body, SWAP]));
        state.swapTo = -1;
        state.outroDir = 1;
        swapInto(i);
        state.active = i;
        runChain(i, openerChain(i)!);
        return;
      }
    }
    const ownSwap = doubleChain(i);
    if (ownSwap && ownSwap.exit === SWAP_EXIT && !doubled.has(i) && !mained.has(i)) {
      doubled.add(i);
      state.outroDir = -1;
      if (state.lastHandoff) state.slots[i]!.arrive(state.lastHandoff.real);
      const body = [ownSwap.cast!, ...ownSwap.body];
      checkSwapOuts(state.slots[i]!.name, body);
      state.swapTo = giver;
      place(run(state, [...body, SWAP]));
      state.swapTo = -1;
      state.outroDir = 1;
      swapInto(giver);
      state.active = giver;
      runChain(giver, openerChain(giver)!);
    }
    const own = mained.size ? doubleChain(i) : undefined;
    let waited = false;
    if (own && own.exit !== SWAP_EXIT && !doubled.has(i)) {
      doubled.add(i);
      runChain(i, own);
      handedBack = i;
      state.active = paired || (mained.has(giver) && giver !== nxt) ? nxt : giver;
      mained.delete(i);
      awaiting++;
      waited = true;
      while (state.active !== i && !mained.has(i) && going()) visit(state.active);
      awaiting--;
      if (mained.has(i)) { closeIfPending(); return; }
    }
    doubled.delete(i);
    runChain(i, arrival(i));
    if (waited) closeIfPending();
  };

  function closeIfPending(): void {
    if (awaiting || !closePending) return;
    closePending = false;
    closing = true;
    if (pendingAt >= 0) opensAt = pendingOpens;
  }

  if (rotations[0]!.doubles.length) {
    closer = rotations.reduce((at, r, i) => (r.doubles.length ? i : at), 0);
    let first = true, trips = 0;
    while (going()) {
      if (++trips > 1000) throw new Error("rotation scheduler never closed its sections");
      for (let i = first ? 1 : 0; i < rotations.length && going(); i++) {
        runChain(i, !rotations[i]!.doubles.length ? arrival(i) : swapped ? (swapped = false, preOpenerChain(i))
          : doubleChain(i)!);
      }
      first = false;
      for (let i = 0; i < rotations.length && going(); i++) {
        if (rotations[i]!.doubles.length) runChain(i, arrival(i));
      }
    }
    return finish();
  }

  let guard = 0;
  while (going()) {
    if (++guard > 1000) throw new Error("rotation scheduler never closed its sections");
    visit(state.active);
  }
  return finish();
}
