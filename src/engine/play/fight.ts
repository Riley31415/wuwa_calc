/** The scheduler: plays every member's rotation round the team until the fight ends (`runRotations`). */
import { resolvedIntro, INTRO_ENTRY, SWAP, leavesField } from "../def/action.js";
import type { Action } from "../def/action.js";
import { DOUBLE_ENTRY, SWAP_EXIT, FREE_INTRO } from "../def/markers.js";
import { isCast } from "../hooks/reads.js";
import { PLAYING, run } from "./run.js";
import type { Result } from "../score/result.js";
import { NO_CAPS } from "../state/gauges.js";
import { swapInPress, inputActions } from "./inputs.js";
import type { VisitGate } from "../state/member.js";
import { teamPlayable, pressOf, slotPosition, chainGates, checkSwapOuts, trailingRun } from "../def/rotation.js";
import type { Rotation, Chain } from "../def/rotation.js";
import { ctx, resolving } from "../state/runtime.js";
import type { State } from "../state/state.js";
import { DESPAWN_TIME, Position, Cast, Input } from "../def/stats.js";
import { useDelays, atDelays } from "../def/actiondef.js";

/** Each team's learned visit successors (`State.successor`), by its rotations — the order visits
 *  come in depends on the rotations alone, so every run of the team shares one map. */
const SUCCESSORS = new Map<string, Map<object, { slot: number; visit: object; }>>();
const ROTATION_ID = new WeakMap<Rotation, number>();
const rotationsKey = (rotations: Rotation[]): string => rotations.map((r) => {
  let id = ROTATION_ID.get(r);
  if (id === undefined) ROTATION_ID.set(r, (id = ROTATION_ID_NEXT.n++));
  return id;
}).join(",");
const ROTATION_ID_NEXT = { n: 0 };
/** A fight's rotations: each section's rows, the game frame each opens on, where the fight ended, how
 *  many sections closed (all of them but a cut one), and `blind`: a handoff found no successor learned
 *  yet (see `State.successorMissed`) — the caller plays the fight again, every successor now known. */
export interface Fight { sections: Result[][]; starts: number[]; end: number; complete: number; blind: boolean; }
/** A fight that threw: the sections it had played, the chain it threw in last, and its state there. */
export interface FightError extends Error { fight?: { sections: Result[][]; state: State; }; }

/**
 * Run every member's rotation across `state`, in the order the fight actually goes.
 *
 * The opening scramble first: every start-of-combat section written for the position its own
 * member actually stands in, in team order, each ending on a
 * plain swap into the next (and the last of them swapping to slot 1). A section written inline in
 * its own rotation is then skipped on that member's first visit — they just spent it — and plays
 * normally on every visit after. Then slot 1's own SWAPIN
 * chain, since nobody has outro'd yet and so nobody has an Intro to cast. From there it is Intro
 * chains all the way — an Outro hands the field on, whoever it lands on runs theirs — until every
 * section is filled.
 *
 * A leader with a DOUBLE_INTRO section of their own changes the trip's shape: every pre-visit in
 * team order, a member without one playing their only visit in its place, then every main visit
 * in team order (Jinhsi > Hsin > Shorekeeper reads Jin1 Hsin1 SK Jin2 Hsin2), the opener standing
 * in for the leader's first pre-visit.
 *
 * A section closes on the *last* slot's own Outro or swap — one full trip round the team — and the
 * next opens on that handoff frame: the incoming Intro, the outro's follow-ups and every hit landing
 * past it are the next section's. Trips go on until `count` sections have closed; the fight ends on
 * the final Outro or swap itself, and nothing landing past it counts. With a `limit` (game frames) they
 * go on until the game timer reaches it instead: the fight is cut there, mid-visit, nothing pressed past
 * it, and `complete` counts the sections that closed by then.
 */
export function runRotations(state: State, rotations: Rotation[], count: number, limit = Infinity): Fight {
  // each member presses at their own rotation's delays (run() puts them in effect), the defaults after
  rotations.forEach((r, i) => {
    state.slots[i]!.delays = r.delays;
  });
  state.fightEnd = limit;
  const out: Result[][] = [[]], depth = PLAYING.length;
  try {
    return playRotations(state, rotations, count, limit, out);
  } catch (e) {
    // the log as far as it got: the chain it threw in (the outermost run still playing) on the last section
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
  // Whoever has already played, and so which of the two forms of a chain an arrival takes: the
  // first-arrival ones are the chain a resonator plays the one time they turn up having never
  // acted, whichever entry that arrival uses.
  const visited = new Set<number>();
  // the press member `i` would swap in on now (`swapInPress()` off where they will stand),
  // read as them — the stand evaluate.ts's `checkPress` finds on their press
  const arrivingSwapIn = (i: number): Action | null => {
    const slot = state.slots[i]!, from = state.lastActor;
    let at = from !== i && state.real - slot.endsAt >= DESPAWN_TIME ? null : slot.position;
    if (at === null) at = (from >= 0 && !state.inStart ? state.slots[from]!.position : null) ?? Position.Grounded;
    ctx.state = state;
    const want = swapInPress(slot, at === Position.Midair && !state.inStart ? Position.Midair : Position.Grounded);
    return want && pressOf(want);
  };
  // a slot's own no-Intro chain opening on the press they swap in on: its first-arrival form, else
  // the plain one
  const openerChain = (i: number): Chain | null => {
    const r = rotations[i]!;
    const lists = [!visited.has(i) ? r.firstOpeners : [], r.openers.length ? r.openers : r.firstOpeners];
    if (!lists.some((l) => l.length)) return null;
    const want = arrivingSwapIn(i);
    for (const list of lists) for (const c of list) if (c.swapIn === want) return c;
    // where only one chain could play it stands, and its first press checks what is really cast
    const only = lists.find((l) => l.length)!;
    if (only.length === 1) return only[0]!;
    const listed = [...new Set(lists.flat().map((c) => c.swapIn!.name))];
    throw new Error(`${state.slots[i]!.name} swaps in on ${want?.name ?? "nothing"}, but their rotation has no SWAPIN `
      + `chain opening on it (only ${listed.join(", ")}) — write one`);
  };
  // the Intro member `i` would arrive on now, read as them — ahead of the Outro that hands it to
  // them where that handoff is still being planned (`handoffPending()`)
  const arrivingIntro = (i: number, pending: boolean): Action => {
    const was = ctx.slot, wasPending = ctx.handoffPending;
    ctx.state = state;
    ctx.slot = state.slots[i]!;
    ctx.handoffPending = pending;
    try {
      return resolving(resolvedIntro);
    } finally {
      ctx.slot = was;
      ctx.handoffPending = wasPending;
    }
  };
  // of the chains a visit may play, the first list holding one that opens on that Intro
  const chainFor = (i: number, pending: boolean, lists: readonly (readonly Chain[])[]): Chain => {
    const intro = arrivingIntro(i, pending);
    for (const list of lists) for (const c of list) if (c.intros!.includes(intro)) return c;
    // read ahead of the swap landing, what they arrive on can still change by the Intro's own row:
    // where only one chain could play it stands, and its row checks what is really cast
    const only = lists.find((l) => l.length);
    if (only?.length === 1) return only[0]!;
    const listed = [...new Set(lists.flat().flatMap((c) => c.intros!.map((a) => a.name)))];
    throw new Error(`${state.slots[i]!.name} arrives on ${intro.name}, but their rotation has no chain opening on it `
      + `here (only ${listed.join(", ")}) — list it`);
  };
  // a pre-visit's swap-in entry, opening on the press they swap in on
  const preOpenerChain = (i: number): Chain => {
    const list = rotations[i]!.preOpeners;
    if (!list.length) throw new Error(
      `${state.slots[i]!.name} is swapped into for a pre-visit but declares no SWAPIN chain running into it`);
    const want = arrivingSwapIn(i);
    return list.find((c) => c.swapIn === want) ?? (list.length === 1 ? list[0]! : (() => {
      throw new Error(`${state.slots[i]!.name} swaps in on ${want?.name ?? "nothing"} for a pre-visit, but no `
        + `pre-visit SWAPIN chain opens on it`);
    })());
  };
  // ...and its double-Intro pre-visit the same way, undefined where it declares none
  const doubleChain = (i: number): Chain | undefined => {
    const r = rotations[i]!;
    if (!r.doubles.length) return undefined;
    return chainFor(i, false, [!visited.has(i) ? r.firstDoubles : [], r.doubles]);
  };
  const last = state.slots.length - 1;
  // the slot whose own visit ends a trip round the team: the last, unless a double-Intro leader
  // moves it (see that branch below)
  let closer = last;
  // the frame each section opens on: its last member's swap out, where the next opens (see `place()`)
  const starts: number[] = [0];
  let opensAt = 0;
  let section = 0;
  // another visit is due until `count` sections have closed, or the game timer reaches the limit
  const going = (): boolean => section + (closing ? 1 : 0) < count &&
    state.gameOf(Math.max(state.real, state.playsTo)) < limit;
  // the fight ends past the last handoff's swap, where the next Intro would have begun; the hits
  // still in flight land then, in the section that cast them
  const finish = (): Fight => {
    state.plannedGates = null;
    state.handoffWaits = false;
    const blind = state.successorMissed;
    state.successor = null;
    state.lastHandoff = null;
    // Transition at the limit: a section opened at or past it never began, every row cast past it is gone,
    // and a section counts as complete only where its closing handoff came by then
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
    // The fight ends on the last trip's Outro or swap: that row stays, and whatever is still in
    // flight past it never lands.
    let end = 0, endReal = 0, cutoff = 0;
    // a break already draining as the fight ends holds its end back
    const drainUntil = state.drainUntil;
    // the Outro the fight closes on — inside a wait (`fightEnd`) or as the final visit's exit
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
      // the last member's swap out: SWAP played
      cutoff = endReal = Math.max(state.real, state.playsTo);
    }
    end = state.gameOf(endReal);
    state.timed = state.timed.filter((h) => h.due <= cutoff);
    // ...and nothing what lands queues past it plays either (Hecate's next attack, say)
    if (state.timed.length || state.behindNext.length) out[section]!.push(...run(state, [], true, cutoff));
    // a break the drain cast can't be swapped out of: the swap, and the fight's end, come after it
    if (drainUntil > endReal && drainUntil < Infinity) {
      endReal = drainUntil;
      end = state.gameOf(endReal);
    }
    out.forEach((rows, k) => {
      for (const r of rows) r.section = k;
    });
    return { sections: out, starts, end, complete: out.length, blind };
  };

  // The section the last slot has just outro'd or swapped out of ends with that visit: `closing`
  // says the next section opens on the next rows placed, the incoming Intro among them.
  let closing = false;
  // How many frames are waiting for the field to come back for a main visit of their own (see
  // `visit()`), and a section-closing trip that finished while one was. The last slot's own outro
  // is what ends a trip round the team, but its visit can run *inside* another slot's wait — the
  // DPS half of a double-Intro pair, whose partner still owes a main visit — and cutting there
  // would leave that partner's own visit to open the next section. So it is held until the wait
  // it ran inside is over.
  let awaiting = 0, closePending = false;
  // the outro the fight's last trip left on, where it closed inside a wait rather than as the
  // final visit (which leaves on no outro at all): the fight ends at its handoff
  let fightEnd: Result | null = null;
  // the fight's last visit left on its Outro: who it hands to (-1 for none), and whose Outro it is
  let finalTo = -1, finalFrom = -1;
  // where a held close's outro sits in its section, and the frame the incoming member was handed
  // the field there
  let pendingAt = -1, pendingOpens = 0;
  // Which slots have had their own visit this trip round the team, and which slot the trip opened
  // on. A double-Intro pair spends its pre-visits *inside* the trip, so the field can come back to
  // a slot that is already done with — it steps over that slot rather than giving it a second
  // visit, and the trip begins again when it reaches the one that opened it.
  const doubled = new Set<number>(), mained = new Set<number>();
  let cycleStart = 0;
  const place = (snaps: Result[]): void => {
    // nothing past the last section: a visit that runs two chains (a double-Intro pre-visit and
    // then its own) can close the final section on the first and still place the second
    if (closing) {
      section++;
      closing = false;
      out.push([]);
      starts.push(opensAt);
    }
    out[section]!.push(...snaps);
  };

  // A `.firstIntro()` chain stands in for the ordinary one until this slot has played at all — the
  // same `visited` the no-Intro pair reads, so a leader's opening visit spends whichever
  // first-arrival chain it enters on rather than leaving the other standing for the next.
  const introChain = (i: number, pending = false): Chain => {
    const r = rotations[i]!, at = slotPosition(rotations, i);
    // the first arrival's, then the chain written for the position this slot stands in, where one
    // opens on the Intro they arrive on
    return chainFor(i, pending, [!visited.has(i) ? r.firstIntros : [], at >= 0 ? r.slotIntros[at]! : [], r.mains]);
  };
  // whether the field arrived on a plain swap rather than an outro: no Intro to cast, so the
  // slot swapped into plays their SWAPIN chain instead (`teamPlayable()` requires one)
  let swapped = false;
  const arrival = (i: number): Chain => {
    if (!swapped) return introChain(i);
    swapped = false;
    const c = openerChain(i);
    if (!c) throw new Error(`${state.slots[i]!.name} is swapped into but declares no SWAPIN chain`);
    return c;
  };

  // a handoff with nothing learned yet times the visit it opens off that visit's own presses — the
  // one it was seen to open, else the slot's usual one
  const planned = (to: number, swap: boolean, visit: object | null = null): VisitGate[] | null => {
    // a learned Intro successor stands only where it opens on the Intro they would arrive on (see `playIntro`)
    const learned = visit as Chain | null;
    const fits = !!learned && (swap || !learned.cast || !!learned.intros?.includes(arrivingIntro(to, true)));
    const chain = (fits ? learned : null) ?? (swap ? openerChain(to) : introChain(to, true));
    if (!chain) return null;
    // a marker reads the fight through the "current" pointers, here as the member arriving, and
    // an Outro handoff's ahead of that Outro (`handoffPending()`), their bars as the visit has
    // banked them by then — put back once read
    const into = state.slots[to]!;
    const resolve = (marker: Action, bars: readonly number[]): Action | null => {
      const was = ctx.slot, energy = into.energy, concerto = into.concerto, forte = [...into.forte];
      ctx.state = state;
      ctx.slot = into;
      ctx.handoffPending = !swap;
      into.energy = bars[0]!;
      into.concerto = bars[1]!;
      for (let i = 0; i < 5; i++) into.forte[i] = bars[2 + i]!;
      try {
        return resolving(marker.resolveFn!) ?? null;
      } finally {
        into.energy = energy;
        into.concerto = concerto;
        for (let i = 0; i < 5; i++) into.forte[i] = forte[i]!;
        ctx.slot = was;
        ctx.handoffPending = false;
      }
    };
    // timed at the arrival's own delays, not the one handing over's
    return atDelays(into.delays, () => chainGates(chain, into, inputActions(into, Input.Intro).length > 0, resolve,
      [into.energy, into.concerto, ...into.forte], into.resonator?.caps ?? NO_CAPS, state.playedCuts));
  };
  state.plannedGates = (to, visit) => planned(to, false, visit);
  state.handoffWaits = true;
  if (rotations.some((r) => r.doubles.length)) {
    const key = rotationsKey(rotations);
    let known = SUCCESSORS.get(key);
    if (!known) SUCCESSORS.set(key, (known = new Map()));
    state.successor = known;
  } else state.successor = null;
  state.successorMissed = false;
  const runChain = (i: number, chain: Chain): void => {
    state.active = i;
    // the handoff that brought the field here: which visit really follows that one, and the
    // arrival the gates are learned from, where the Outro's own guess named another slot
    if (state.lastHandoff) {
      if (state.successor && state.lastHandoff.from) state.successor.set(state.lastHandoff.from,
        { slot: i, visit: chain });
      state.slots[i]!.arrive(state.lastHandoff.from, state.lastHandoff.at);
      state.lastHandoff = null;
    }
    if (!state.slots[i]!.resonator) throw new Error(`${state.slots[i]!.name} outros but has no Resonator equipped`);
    // a DOUBLE_INTRO section's own outro hands the field *backward*, to whoever plays while its
    // owner waits on their main Intro; every other outro advances
    const preVisit = chain.entry === DOUBLE_ENTRY || !!chain.pre;
    state.outroDir = preVisit ? -1 : 1;
    visited.add(i);
    const casts = chain.body;
    // a trip round the team is its members' own visits; a pre-visit is an extra, not one of them
    if (!preVisit) { if (!mained.size) cycleStart = i; mained.add(i); }
    // the outro is the one its chain wrote: a kit's Unison form
    // depends on what the visit granted by then
    // a chain leaving on a written SWAP plays it as its last press, the one before it cut into it
    swapped = chain.exit === SWAP_EXIT;
    // the visit that closes the fight leaves on its Outro too, into the incoming Intro the fight
    // ends on (`finish()`); one leaving on a swap ends there
    const closes = i === closer && !preVisit && !awaiting;
    const final = closes && section + 1 >= count;
    const exit = [swapped ? SWAP : chain.exit];
    const list = chain.entry === INTRO_ENTRY || chain.entry === DOUBLE_ENTRY ? [chain.cast!, ...casts, ...exit]
      : [...casts, ...exit];
    state.slots[i]!.visitChain = chain;
    checkSwapOuts(state.slots[i]!.name, list);
    // whoever a swap out of this visit brings in: the next slot that hasn't played this trip, or the one that
    // opened it once everyone has (`visit()` passes the rest straight through)
    let to = (i + 1) % rotations.length;
    for (let k = 0; k < rotations.length && mained.has(to) && !(to === cycleStart &&
        mained.size >= rotations.length) && to !== i; k++) {
      to = (to + 1) % rotations.length;
    }
    // its SWAP holds first, on the one swapping out, until the incoming visit's cooldown-gated press would land
    // ready — the fight's last one for the visit after it too, so the last rotation ends where the others do
    if (swapped) {
      let held = 0;
      state.exitHolds = () => {
        const from = state.gameOf(Math.max(state.real, state.playsTo));
        if (held === 0) {
          held = 1;
          const seen = final && state.successor ? state.successorOf(chain) : null;
          const into = !final ? -1 : state.successor ? seen?.slot ?? -1 : (i + 1) % rotations.length;
          const short = into >= 0 && state.handoffWaits ? state.slots[into]!.handoffShortfall(chain, from,
            planned(into, false, seen?.visit ?? null)) : null;
          if (short) return short.cd.wait(short.frames, short.press);
        }
        if (held === 1) {
          held = 2;
          const seen = state.successor ? state.successorOf(chain) : null;
          const short = (!state.successor || seen?.slot === to) && state.handoffWaits ? state.slots[to]!
            .handoffShortfall(chain, from, planned(to, true, seen?.visit ?? null)) : null;
          if (short) return short.cd.wait(short.frames, short.press);
        }
        return null;
      };
    }
    // an exit resolver may play a plain swap in the list itself
    state.swapTo = to;
    const snaps = run(state, list);
    state.swapTo = -1;
    state.exitHolds = null;
    state.outroDir = 1;
    // an exit resolver that played a plain swap (no Outro, so no Intro) hands over as a written SWAP does
    const name = state.slots[i]!.name;
    const resolvedSwap = !swapped && !!chain.exit?.resolveFn && snaps.some((r) => r.member === name &&
      r.action.input === Input.SwapOut && r.action.cast !== Cast.Outro && !r.queued);
    if (resolvedSwap) swapped = true;
    // an Outro row advances the field itself (evaluate.ts); a swap hands it forward here
    if (final && !swapped) {
      const next = state.successor ? state.successorOf(chain) : null;
      finalTo = state.successor ? next?.slot ?? -1 : (i + 1) % rotations.length;
      finalFrom = i;
    }
    if (swapped) {
      const handoff = state.gameOf(Math.max(state.real, state.playsTo));
      state.slots[to]!.swappedInto(Math.max(state.real, state.playsTo));
      state.active = to;
      state.slots[to]!.arrive(chain, handoff);
      state.lastHandoff = { from: chain, at: handoff };
    }
    // A rotation ends as its last member swaps out: the Outro that swap triggers, and everything
    // from it on, opens the next one.
    let at = -1;
    if (closes && !swapped && !final) {
      const name = state.slots[i]!.name;
      for (let k = snaps.length - 1; k >= 0 && at < 0; k--)
        if (snaps[k]!.member === name && isCast(snaps[k]!.action, Cast.Outro) && !snaps[k]!.queued) at = k;
    }
    if (at >= 0) {
      place(snaps);
      closing = true;
      // the section's time opens where the incoming member was handed the field
      opensAt = state.slots[state.active]!.handoffAt;
      return;
    }
    place(snaps);
    // one full trip round the team is done — the section ends on this outro, and the Intro it
    // hands into opens the next (see `place()`). A double-Intro visit never closes one: its
    // owner's main outro does.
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

  // the fight's own first seconds — everyone who declares a section for them, in team order, each
  // swapping into the next; the last hands over to slot 1, whose opener starts the rotation cycle
  const starters: number[] = [];
  // the section for the position a slot stands in, else the one for any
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
    // the section leaves on its written SWAP; with nobody to swap to, the resonator carries straight on
    const opening = startOf(i)!;
    const last = opening[opening.length - 1]!;
    checkSwapOuts(state.slots[i]!.name, opening);
    const stays = next === i && leavesField(last);
    // ...the SWAP dropped where nobody is swapped to (a run of echoes before it with it)
    const tail = trailingRun(opening);
    const chain = stays ? [...opening.slice(0, tail), ...(last === SWAP ? [] : opening.slice(tail))] : opening;
    state.swapTo = stays ? -1 : next;
    out[section]!.push(...run(state, chain));
    state.swapTo = -1;
    if (!stays) state.slots[next]!.swappedInto(Math.max(state.real, state.playsTo));
    state.active = next;
  }
  state.inStart = false;
  state.toOpener = false;

  // a leader whose pre-visit has a swap-in entry opens the fight on it: the opener is that first pre-visit
  // under `FREE_INTRO` it opens on the leader's Intro chain instead, their pre-visit's where they have one
  const opener = FREE_INTRO.on ? doubleChain(0) ?? introChain(0)
    : rotations[0]!.doubles.length && rotations[0]!.preOpeners.length ? preOpenerChain(0) : openerChain(0)!;
  runChain(0, opener);

  // Whose double-Intro pre-visit has already run this cycle — set when it plays, cleared by the
  // owner's own main-Intro visit, so the next cycle round runs it again. `mained` is the same for
  // the main visit, and only ever read by the frame that just handed the field away (see below).
  // Which slot a pre-visit just handed the field back to, for the visit it hands into: what that
  // visit owes the field back to in turn, if it has a pre-visit of its own (Suoming behind a
  // double-Intro DPS — his pre-visit hands to her, hers hands straight back to him).
  let handedBack: number | null = null;
  const visit = (i: number): void => {
    const from = handedBack;
    handedBack = null;
    // A double-Intro pre-visit fires on the arrival *before* its owner: the outro that landed
    // here was really theirs. Swap form: their Intro and section casts, a plain swap back, and
    // this slot's SWAPIN chain fills the field until its own outro hands forward for the main
    // Intro. Outro form: their section leaves on a real outro back here, and this slot plays its
    // whole normal visit in between instead.
    const nxt = (i + 1) % rotations.length;
    // Already played this trip: the field passes straight through — its partner in a double-Intro
    // pair is still owed a visit and is who it is really on its way to. Back at the slot the trip
    // opened on with every other slot played, the trip is over and the next one starts here.
    if (mained.has(i)) {
      if (i !== cycleStart || mained.size < rotations.length) { state.active = nxt; return; }
      mained.clear();
    }
    // Who this visit owes the field back to, if it turns out to be a pre-visit of its own: the
    // previous slot, whose forward outro is the ordinary way the field arrives here — or the
    // *next* slot instead, when what arrived was their own pre-visit's backward hand.
    let giver = from ?? (i + rotations.length - 1) % rotations.length;
    // A slot still owing an outro-form pre-visit this trip round.
    const preVisitDue = (at: number): boolean => !mained.has(at) && !doubled.has(at) && !!rotations[at]!
      .doubles.length && rotations[at]!.doubles[0]!.exit !== SWAP_EXIT;
    // Both halves of a pair owe one: they fire in team order, this slot's first (see the `own`
    // block below, which hands the field *forward* to the partner rather than back the way it
    // came). The look-ahead stands down for it — the partner runs theirs on their own arrival.
    const paired = !!mained.size && preVisitDue(i) && preVisitDue(nxt);
    // Outro-form pre-visits belong behind the trip's own opening visit — a fresh trip plays that
    // first, and only then does the pair fire. A lone one still fires from the slot ahead (a 3rd
    // member's pre-visit hands to the 2nd, whose whole visit runs before the 3rd's main Intro). A
    // swap-form one takes the outro into the slot before its owner wherever that falls, a trip's
    // opening visit included (a slot-2 owner's, off the last slot's outro): no slot is special.
    const ahead = !mained.has(nxt) && !paired ? doubleChain(nxt) : undefined;
    const d = ahead && (mained.size || ahead.exit === SWAP_EXIT) ? ahead : undefined;
    if (d && !doubled.has(nxt)) {
      doubled.add(nxt);
      if (d.exit !== SWAP_EXIT) {
        runChain(nxt, d); // its outro hands straight back here; fall through to the normal visit
        giver = nxt;
      } else {
        state.active = nxt;
        // the section leaves on its SWAP, back to the slot it came from
        state.outroDir = -1;
        const body = [d.cast!, ...d.body];
        checkSwapOuts(state.slots[nxt]!.name, body);
        state.swapTo = i;
        place(run(state, [...body, SWAP]));
        state.swapTo = -1;
        state.outroDir = 1;
        state.slots[i]!.swappedInto(Math.max(state.real, state.playsTo));
        state.active = i;
        runChain(i, openerChain(i)!); // the SWAPIN fill; its outro hands forward
        return;
      }
    }
    // A swap-form pre-visit nobody's outro could carry ahead of this slot (a slot-2 owner on the
    // fight's first trip, behind the leader's opener): it plays off the outro that brought this
    // slot in, swaps back to the giver, whose SWAPIN fill hands forward for the main Intro below.
    const ownSwap = doubleChain(i);
    if (ownSwap && ownSwap.exit === SWAP_EXIT && !doubled.has(i) && !mained.has(i)) {
      doubled.add(i);
      state.outroDir = -1;
      const body = [ownSwap.cast!, ...ownSwap.body];
      checkSwapOuts(state.slots[i]!.name, body);
      state.swapTo = giver;
      place(run(state, [...body, SWAP]));
      state.swapTo = -1;
      state.outroDir = 1;
      state.slots[giver]!.swappedInto(Math.max(state.real, state.playsTo));
      state.active = giver;
      runChain(giver, openerChain(giver)!);
      // the fill's outro hands forward, back to this slot, for the main Intro
    }
    // A pre-visit of this slot's own, still to play — either arrived at directly (the first cycle,
    // before anyone has arrived *before* them: Jinhsi leading off slot 2 behind a Suoming who
    // answers her Unison outro), or handed the field by the pre-visit just run above, which is
    // Suoming's own shape: the slot behind her opens, she leaves on her Unison outro straight
    // back to them, and their whole visit runs before her main Intro below. Outro form only.
    const own = mained.size ? doubleChain(i) : undefined;
    let waited = false;
    if (own && own.exit !== SWAP_EXIT && !doubled.has(i)) {
      doubled.add(i);
      runChain(i, own);
      // ...and the field goes to whoever plays while this slot waits: the partner ahead when they
      // owe a pre-visit of their own, since the pair fires in team order and theirs is next, else
      // back the way it came. Either way it works its way round to this slot again — which is when
      // the main Intro below is due. The giver's own visit may bring it straight back (the
      // ordinary Jinhsi shape) or hand it on around the rest of the team first; this waits for it
      // rather than assuming.
      handedBack = i;
      // the giver already played this trip (a slot-2 owner behind the leader): the slot ahead plays
      // between instead — the order is the same whether the visits leave on outros or swaps
      state.active = paired || (mained.has(giver) && giver !== nxt) ? nxt : giver;
      mained.delete(i);
      awaiting++;
      waited = true;
      while (state.active !== i && !mained.has(i) && going()) visit(state.active);
      awaiting--;
      // the trip round played this slot's own main visit on the way (a DPS whose pre-visit hands
      // to a sub-DPS: hers hands straight back, and his main visit runs inside her wait) — there
      // is no second one to play
      if (mained.has(i)) { closeIfPending(); return; }
    }
    doubled.delete(i);
    runChain(i, arrival(i));
    if (waited) closeIfPending();
  };

  /** The trip that ended inside this slot's own wait ends here instead, now that its main visit
   *  has run — the next section opens on whoever intros next, as it would have anyway. */
  function closeIfPending(): void {
    if (awaiting || !closePending) return;
    closePending = false;
    closing = true;
    // the next section opens where the field was handed on, as an unheld close's does
    if (pendingAt >= 0) opensAt = pendingOpens;
  }

  // A leader with a double Intro of their own: pre-visits in team order, a slot without one playing
  // its whole visit in its place, then the main visits in team order (see the header). The trip
  // ends on the last of those. Outro-form sections only — a swap-back form leans on the previous
  // slot's SWAPIN fill, which this shape has no place for.
  if (rotations[0]!.doubles.length) {
    closer = rotations.reduce((at, r, i) => (r.doubles.length ? i : at), 0);
    let first = true, trips = 0;
    while (going()) {
      if (++trips > 1000) throw new Error("rotation scheduler never closed its sections");
      // the opener already stood in for the leader's first pre-visit; a pre-visit reached on a swap
      // plays its swap-in entry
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
