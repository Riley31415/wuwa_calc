/**
 * `Rotation`: a kit's one written array compiled into its action chains — one per way of arriving on
 * field (START sections, SWAPIN, each Intro) — and the checks on what was written. docs/rotations.md has the rules.
 */
import { holdPays, timingTarget } from "./actionhelpers.js";
import type { Mainslot } from "./resonator.js";
import { bank } from "../state/gauges.js";
import type { TeamMember, VisitGate } from "../state/member.js";
import { Cast, Input } from "./stats.js";
import { Timing, INPUT_PRECISION, HOLD_BUFFER, delaysWith, useDelays } from "./actiondef.js";
import type { Delays } from "./actiondef.js";
import { ActionGroup, DASH, EveryOther, INTRO_ENTRY, INTRO_HELPER, IntroEntry, introForm, leavesField, MoveAfter, moveOf, NO_VALID_DASH, NO_VALID_JUMP, SKIP, SWAP, ThenMove, TimedStep } from "./action.js";
import type { Action, IntroForm } from "./action.js";
import { DOUBLE_ENTRY, SWAP_EXIT, SWAPIN_OPENER, startPosition, STARTS, SWAPIN, AUTO_DASH, FREE_INTRO } from "./markers.js";

export { Timing };

/** A kit's own Outro, written bare. */
const bareOutro = (a: Action): boolean => a.cast === Cast.Outro && !a.resolveFn && !(a instanceof TimedStep);
/** A rotation's entries with each run of Intros written back to back (`Intro, EIntro`) made one
 *  entry: the Intros its chain may open on, each cut alike and opening the same kind of chain. */
function mergeIntros(written: readonly Action[]): Action[] {
  const out: Action[] = [];
  for (let k = 0; k < written.length;) {
    // a chain leaves on the one Outro it really casts
    if (bareOutro(written[k]!) && written[k + 1] && bareOutro(written[k + 1]!)) {
      throw new Error(
        `rotation: ${written[k]!.name}, ${written[k + 1]!.name} — write only the Outro this chain leaves on`);
    }
    const f = introForm(written[k]!);
    if (!f) {
      out.push(written[k++]!);
      continue;
    }
    const run: Action[] = [];
    const intros: Action[] = [];
    for (let g: IntroForm | null; k < written.length && (g = introForm(written[k]!)); k++) {
      run.push(written[k]!);
      if (g.kind !== f.kind) throw new Error(
        `rotation: ${run.map((a) => a.name).join(", ")} — Intros written together open the same chain`);
      for (const a of g.intros) {
        if (intros.includes(a)) throw new Error(`rotation: ${a.name} written twice in one run of Intros`);
        intros.push(a);
      }
    }
    out.push(f.apply(new IntroEntry(f.kind, intros)));
  }
  return out;
}
/** The Intro entry a written press opens on, cut or grouped — null for any other press. */
function entryOf(a: Action): IntroEntry | null {
  const first = unstep(a instanceof ActionGroup ? a.actions[0]! : a)[0];
  const x = first.formOf ?? first;
  return first instanceof IntroEntry ? first : x instanceof IntroEntry ? x : null;
}

/** The named position slot `i` stands in — 0 first, 1 last, -1 neither. The last slot is only
 *  last when nobody plays after it: a double-Intro leader brings their own main visit, and every
 *  other double-Intro member's, round after a last slot without one. */
export function slotPosition(rotations: Rotation[], i: number): number {
  const last = rotations.length - 1;
  if (i === 0) return 0;
  if (i !== last) return -1;
  return !rotations[0]!.doubles.length || rotations[last]!.doubles.length ? 1 : -1;
}

/* ------------------------------------------------------------------------------ the rotation */

/** One visit to the field: what this resonator does, and how they leave. The entry marker is not
 *  in `body` — an Intro is prepended by the scheduler, and neither of the other two is a cast. An
 *  inline start-of-combat section still is, brackets and all: the scheduler strips the markers and,
 *  on a first visit, everything between them (see `runRotations()`). */
export interface Chain {
  entry: Action;
  /** The Intro an entry casts, as the rotation wrote it (`Intro.instant()`) — unused by a SWAPIN
   *  chain. */
  cast?: Action;
  /** The Intros it opens on — the arrival whose `intro` picks one of them plays it. */
  intros?: readonly Action[];
  /** A SWAPIN chain's first press — the arrival whose `swapIn` picks it plays the chain. */
  swapIn?: Action;
  body: Action[];
  /** The outro the rotation wrote, or SWAP_EXIT for a chain that leaves on a written SWAP. */
  exit: Action;
  /** A pre-visit's swap-in entry (`Rotation.preOpeners`): a SWAPIN chain, but a pre-visit all the same. */
  pre?: boolean;
}

/** A visit's cooldown-gated presses and how many frames after its handoff each comes up, off what
 *  its presses charge the clock — for a handoff into a visit not played yet. Every gated press
 *  counts, a cooldown used twice twice. `hasIntro`: the arriving member declares one (none: no timing
 *  past it), and `resolve` reads a marker (the Intro entry cut as written, an echo) the way the
 *  incoming member would reach it, on the bars the presses before it bank; one resolving to no
 *  press takes no time. Leaves out the engine's own follow-ups, so a press can come up later than
 *  this says, never earlier. */
export function chainGates(chain: Chain, owner: TeamMember, hasIntro: boolean, resolve: (marker: Action,
    bars: readonly number[]) => Action | null, bars: readonly number[], cap: readonly number[],
    played: ReadonlyMap<object, number> = new Map()): VisitGate[] {
  // every press as it will play: a marker resolved
  const presses: { pressed: Action; a: Action; at?: number; timing?: Timing; frame?: number }[] = [];
  const { members, lastMarker } = chainMembers(chain);
  // the bars each marker resolves on: every press before it banked whole (Sigrika's Skill reads
  // the Full Stop her Schemata banked)
  const seen = [...bars];
  let gated = false;
  for (let n = 0; n < members.length; n++) {
    const m = members[n]!;
    // the Intro as written, cut and all — its entry resolves to the arriving member's own
    if (m === chain.cast && !hasIntro) break;
    const stepped = m instanceof TimedStep, marked = stepped ? m.of : m;
    const pressed = marked.resolveFn ? resolve(marked, seen) : marked;
    // a marker resolving to no press at all (a summon echo's dash), or a dash none of theirs makes there, takes no time
    if (!pressed || pressed === SKIP || pressed === NO_VALID_DASH || pressed === NO_VALID_JUMP) continue;
    if (pressed.resolveFn) break;
    // a watched press (a timing written, else last commit) is planned at its timing
    const watched = pressed.animFrames > 0 && pressed.timing !== Timing.Summon && pressed.cast !== Cast.Outro;
    // a step written only for its break intent (`.noBreak()`) keeps the timing it would have had unwritten
    const own = m instanceof TimedStep && m.timing !== Timing.Implied && m.timing !== Timing.Resolver ? m.timing : null;
    const timing = own ?? (watched ? Timing.Commit : undefined);
    // an instant one banks only the bullets committed inside `INPUT_PRECISION`
    const instant = timing === Timing.Instant || timing === Timing.InstaSwap;
    const a = instant ? committedBy(pressed, INPUT_PRECISION) : pressed;
    // ...or as it last played this fight, where it has
    presses.push({ pressed, a, ...(timing ? { at: played.get(m), timing, frame: m.timedFrame } : {}) });
    if (a.cooldown) gated = true;
    if (n < lastMarker) bankPress(seen, a, cap, -1);
  }
  if (!gated) return [];
  // the bars run through the visit, each press banking its cast and the bullets it keeps — read
  // only by a timing into a held press, so banked up to the last one and no further
  let lastHold = -1;
  for (let n = 0; n < presses.length; n++) {
    const { timing } = presses[n]!;
    if (timing && presses[n + 1]?.pressed.heldInput) lastHold = n;
  }
  const out: VisitGate[] = [];
  const g = [...bars];
  let t = 0;
  for (let n = 0; n < presses.length; n++) {
    const { pressed, a, at, timing, frame } = presses[n]!;
    if (a.cooldown) out.push({ cd: a.cooldown, offset: t, press: pressed.name });
    const next = presses[n + 1]?.pressed ?? null;
    let hold = at ?? -1;
    // a timing into a held press not played yet: out where that press can follow it, from its target and the hold
    // buffer
    if (hold < 0 && timing && next?.heldInput) {
      const paid = holdPays(pressed, owner, g, cap, next);
      hold = Math.min(pressed.freeForNext(next, Math.max(HOLD_BUFFER, paid, timingTarget(pressed, timing, frame ?? 0))),
        pressed.animFrames);
    } else if (hold < 0 && timing && next) {
      // a timing not played yet: where the next press can follow it, its target and this press's priority read
      const target = timingTarget(pressed, timing, frame ?? 0), open = pressed.freeForNext(next, target);
      hold = Math.min(timing === Timing.Timed ? target : open > target ? open : target + INPUT_PRECISION,
        pressed.animFrames);
    }
    t += (hold >= 0 ? (timing ? pressed : a).holdCost(hold) : a.cost(timing === Timing.Timed ? null : timing ??
      null)).total;
    if (n < lastHold) bankPress(g, a, cap, hold);
  }
  return out;
}

/** `a` with only the bullets committed by frame `frames` (the planner's instant press), made once per frame count. */
const COMMITTED = new WeakMap<Action, Map<number, Action>>();
function committedBy(a: Action, frames: number): Action {
  let byFrames = COMMITTED.get(a);
  if (!byFrames) COMMITTED.set(a, (byFrames = new Map()));
  let out = byFrames.get(frames);
  if (!out) byFrames.set(frames,
    (out = a.variant(a.name, { bullets: a.bullets.filter((h) => h.commitFrame <= frames) })));
  return out;
}
/** A chain's presses as written, its Intro first and every group opened, and the position of the
 *  last one that is a marker — what `chainGates()` walks, made once per chain. */
const CHAIN_MEMBERS = new WeakMap<Chain, { members: Action[]; lastMarker: number }>();
function chainMembers(chain: Chain): { members: Action[]; lastMarker: number } {
  let known = CHAIN_MEMBERS.get(chain);
  if (!known) {
    const members = (chain.cast ? [chain.cast, ...chain.body]
      : chain.body).flatMap((entry) => (entry as ActionGroup).actions ?? [entry]);
    let lastMarker = -1;
    members.forEach((m, n) => { if ((m instanceof TimedStep ? m.of : m).resolveFn) lastMarker = n; });
    CHAIN_MEMBERS.set(chain, (known = { members, lastMarker }));
  }
  return known;
}

/** `g` (energy, concerto, forte 1-5) as `a`'s cast and bullets bank it — only the bullets committed
 *  by `hold` where a hold cancel lets go there (-1: every one). */
function bankPress(g: number[], a: Action, cap: readonly number[], hold: number): void {
  const reset = a.resetBars, bullets = a.bullets;
  for (let k = 0; k < 7; k++) {
    // a zero gain banks as `+ 0`, which only the closing `+ 0` can still show
    let v = reset[k] ? 0 : g[k]!;
    const from = a.gainFrom[k]!, by = a.gainBy[k]!;
    for (let t = 0; t < from.length; t++) {
      const j = from[t]!;
      if (j >= 0 && hold >= 0 && bullets[j]!.commitFrame > hold) continue;
      v = bank(v, by[t]!, cap[k]!);
    }
    g[k] = v + 0;
  }
}

/** A chain as the compiler builds it: its casts so far and how it leaves — an Intro chain's (or a
 *  pre-visit's) with every Intro entry it holds where it is written, each a place an arrival on one
 *  of its Intros starts — and `into`, for a no-Intro chain, the Intro chain it ran into and shares
 *  its tail with. */
interface Building {
  kind: "intro" | "preVisit" | "noIntro" | "noIntroOpener";
  body: Action[];
  exit: Action | null;
  into: Building | null;
}

/** A resonator's rotation, compiled into the ways they can arrive. Only an every-visit Intro chain
 *  is required: a resonator with no start-of-combat section for the position they stand in sits
 *  out the fight's opening scramble, one with no SWAPIN chain simply can't lead a team, and
 *  `doubles` are the pre-visits a double Intro declares (see `runRotations()`). Each kind of Intro
 *  chain is a list, one chain per set of Intros it opens on: the arrival plays the one listing the
 *  Intro their `intro` picks. */
export class Rotation {
  /** What each start-of-combat section holds, by the team position it is for (START_FIRST/LAST,
   *  then START's for any) — body only, closing cast included. `null` where none is declared. */
  startCombat: (Action[] | null)[] = [null, null, null];
  /** The SWAPIN chains, one per press a swap-in may open on (`swapInPress()`). */
  openers: Chain[] = [];
  /** The every-visit Intro chains. */
  mains: Chain[] = [];
  /** The double-Intro pre-visits: each `exit` SWAP_EXIT for the swap-back form (a written
   *  SWAP, running into the Intro) or its outro for the outro-back form, all alike. */
  doubles: Chain[] = [];
  /** The pre-visits' swap-in entries: a SWAPIN chain run into a `.previsit()` chain, played when the
   *  pre-visit is reached on a swap rather than an outro. */
  preOpeners: Chain[] = [];
  /** The pre-visits' first-arrival forms (`.firstPrevisit()`), played in place of one on this
   *  resonator's first arrival. */
  firstDoubles: Chain[] = [];
  /** The first-arrival chains (`.firstIntro()`), played in place of an every-visit one on this
   *  resonator's first arrival. */
  firstIntros: Chain[] = [];
  /** The SWAPIN_OPENER chains, played in place of `openers` on that same first arrival. */
  firstOpeners: Chain[] = [];
  /** The chains played in place of an every-visit one while this resonator stands first or last
   *  (`.inFirstSlot()` / `.inLastSlot()`, `slotPosition()`). */
  slotIntros: [Chain[], Chain[]] = [[], []];
  /** What compiling the written list threw: the loadout naming this rotation throws it under its
   *  resonator's name (`Loadout`), which the list itself doesn't know. */
  error: Error | null = null;
  /** The delays its member's presses play at (`withDelays()`), null for the defaults. */
  delays: Delays | null = null;

  /** A rotation played at delays of its own (`{ precision: 1 }`): `write` builds its list
   *  under them, so its insta and on-hit cuts keep what they commit by then, and its member's presses play at them. */
  static withDelays(d: Partial<Delays>, write: () => readonly Action[]): Rotation {
    const delays = delaysWith(d);
    useDelays(delays);
    try {
      const out = new Rotation(write());
      out.delays = delays;
      return out;
    } finally {
      useDelays(null);
    }
  }

  constructor(actions: readonly Action[]) {
    try {
      this.compile(actions);
    } catch (e) {
      this.error = e instanceof Error ? e : new Error(String(e));
    }
  }

  private compile(written: readonly Action[]): void {
    // which positions' start-of-combat sections are open — more than one where the markers were
    // written back to back, which is how a section that reads the same from two positions is
    // spelled (`START_FIRST, START_LAST, Skill, SWAP`) — and what each has collected
    let inStart: number[] = [];
    const starts: (Action[] | null)[] = [null, null, null];
    const built: Building[] = [];
    let open: Building | null = null;
    const begin = (kind: Building["kind"]): Building => {
      const b: Building = { kind, body: [], exit: null, into: null };
      built.push(b);
      open = b;
      return b;
    };
    // an Outro entry or SWAP_EXIT ending whichever chain is open
    const close = (exit: Action): void => {
      if (!open) throw new Error(`rotation: ${exit.name} closes a chain that was never opened`);
      open.exit = exit;
      open = null;
    };
    // the chain open, its last entry a group ending on SWAP — what closes it without an outro
    const leftOnSwap = (): boolean => {
      const b = open as Building | null;
      return !!b && !inStart.length && b.body.length > 0 && leavesField(b.body[b.body.length - 1]!);
    };
    const entries = mergeIntros(written.flatMap((a) => (a instanceof ThenMove
      ? [a.first, new MoveAfter(a.first, a.then)] : [a]))
      .filter((a, i, all) => !AUTO_DASH.strip || moveOf(a) !== DASH || (AUTO_DASH.strip !== true &&
        !AUTO_DASH.strip(all[i - 1]!, all.slice(i + 1)))));
    checkEchoRuns(entries);
    checkNoBreaks(written);
    while (entries.length) {
      const action = entries.shift()!;
      const [bare, step] = unstep(action);
      const entry = entryOf(action);
      const now = open as Building | null;
      // a written SWAP closes the chain open on the press before it — the scheduler plays it as the visit's
      // last press like any written one, behind any wait for the next visit (a section keeps it as its last entry)
      if (action === SWAP && !inStart.length) {
        if (entries[0] && isOutro(unstep(entries[0])[0])) throw new Error(
          "rotation: SWAP right before an Outro — the Outro is the swap: write one or the other");
        if (!now || !now.body.length) throw new Error("rotation: SWAP with no press before it in its chain");
        close(SWAP_EXIT);
        continue;
      }
      if (step && (isOutro(bare) || bare === SWAPIN || bare === SWAPIN_OPENER || startPosition(bare) >= 0)) {
        throw new Error(`rotation: ${bare.name} can't be cut short`);
      }
      if (startPosition(action) >= 0) {
        const at = startPosition(action);
        if (starts[at]) throw new Error(`rotation: only one ${action.name} section`);
        if (now) throw new Error(`rotation: ${action.name} opens its section inside a chain; it goes ahead of them`);
        // opens alongside whatever is already open rather than closing it: every position whose
        // marker is still open collects what follows, so back-to-back markers share one body and
        // a marker written part-way through takes only the tail after it
        starts[at] = [];
        inStart.push(at);
      } else if (inStart.length) {
        if (isOutro(action) || opensChain(action)) {
          throw new Error(
            `rotation: the ${inStart.map((at) => STARTS[at]!.name).join(" / ")} section is never closed by a SWAP`);
        }
        for (const at of inStart) starts[at]!.push(action);
        // the cast that leaves the field is the section's last, the other mainslots' beside it included
        if (leavesField(action) && !besideEcho(action, entries[0])) inStart = [];
      } else if (opensChain(action) && leftOnSwap()) {
        // a chain whose last entry left on its SWAP is closed by it: the entry opens the next
        close(SWAP_EXIT);
        entries.unshift(action);
      } else if (action === SWAPIN || action === SWAPIN_OPENER) {
        const kind = action === SWAPIN ? "noIntro" : "noIntroOpener";
        // a no-Intro chain still open runs into the next of its kind, sharing its tail: a grounded
        // swap-in's lead-in into the mid-air one (`SWAPIN, BA1.instaJump(), SWAPIN, MA12, ...`)
        if (now && now.kind !== kind) throw new Error(`rotation: ${action.name} opens a chain while one is still open`);
        const b = begin(kind);
        if (now) now.into = b;
      } else if (entry) {
        const kind = entry.kind, pre = kind === "double" || kind === "firstDouble";
        // an Intro inside an open Intro chain is another place it starts: an arrival on it opens
        // there, and one opening earlier passes it by
        if (now && (now.kind === "intro" || now.kind === "preVisit")) {
          if ((now.kind === "preVisit") !== pre) {
            throw new Error(pre
              ? `rotation: ${entry.name}${INTRO_HELPER[kind]} opens a pre-visit inside an every-visit chain`
              : "rotation: a double-Intro pre-visit runs into the Intro without leaving on a SWAP");
          }
          now.body.push(action);
          continue;
        }
        // the walk-through: an Intro reached inside an open no-Intro chain isn't cast there, it just
        // marks where the tail the two share begins — a SWAPIN chain into an every-visit or a
        // pre-visit chain, a SWAPIN_OPENER into a first-arrival one
        const walks = now && ((now.kind === "noIntro" && (kind === "main" || kind === "double")) ||
          (now.kind === "noIntroOpener" && kind === "opener"));
        if (now && !walks)
          throw new Error(`rotation: ${entry.name}${INTRO_HELPER[kind]} opens a chain while one is still open`);
        const b = begin(pre ? "preVisit" : "intro");
        b.body.push(action);
        if (now) now.into = b;
      } else if (isOutro(action)) {
        close(action);
      } else {
        if (!now) throw new Error(`rotation: ${action.name} sits outside any action chain`);
        now.body.push(action);
      }
    }

    if (inStart.length) throw new Error(
      `rotation: the ${inStart.map((at) => STARTS[at]!.name).join(" / ")} section is never closed by a SWAP`);
    if (open && leftOnSwap()) close(SWAP_EXIT);
    if (open) throw new Error("rotation: a chain is left open with neither an outro nor a SWAP to close it");
    this.startCombat = starts.map((cast) => (cast && cast.length ? cast : null));

    // what an arrival starting at `k` plays: the casts after it, every other Intro entry passed by with the move
    // written on it (`Intro.dash()`); `own` false where entry `k` itself is passed by (a no-Intro chain's walk-through)
    const tail = (b: Building, k: number, own = true): Action[] => {
      const out: Action[] = [];
      // the move behind an Intro goes where its Intro does: kept behind the entry cast, dropped behind one passed by
      let cast = own;
      for (const a of b.body.slice(k + 1)) {
        if (entryOf(a)) cast = false;
        else if (!(a instanceof MoveAfter && introForm(a.press)) || cast) out.push(a);
      }
      return out;
    };
    for (const b of built) {
      if (b.kind !== "intro" && b.kind !== "preVisit") continue;
      b.body.forEach((cast, k) => {
        const at = entryOf(cast);
        if (!at) return;
        // a first-arrival chain's entry is an Intro chain's: it is one in every way the scheduler
        // cares about, and only which visit plays it differs
        const chain: Chain = { entry: b.kind === "preVisit" ? DOUBLE_ENTRY : INTRO_ENTRY, cast, intros: at.intros,
          body: tail(b, k), exit: b.exit! };
        const into = { main: this.mains, opener: this.firstIntros, first: this.slotIntros[0], last: this.slotIntros[1],
          double: this.doubles, firstDouble: this.firstDoubles }[at.kind];
        into.push(chain);
      });
    }
    // a rotation written only for named positions has no every-visit chain of its own: the first
    // position written stands in wherever no chain is named
    if (!this.mains.length) this.mains = [...(this.slotIntros.find((c) => c.length) ?? [])];
    if (!this.mains.length) throw new Error("rotation: every rotation needs an Intro chain closed by an outro");
    if (this.firstDoubles.length && !this.doubles.length) throw new Error(
      "rotation: a .firstPrevisit() pre-visit stands in for a .previsit() one, and there is none");
    const pre = [...this.doubles, ...this.firstDoubles];
    if (pre.some((c) => (c.exit === SWAP_EXIT) !== (pre[0]!.exit === SWAP_EXIT))) {
      throw new Error("rotation: every double-Intro pre-visit leaves the same way — all on a SWAP, or all on an outro");
    }
    for (const [what, chains] of [["Intro", this.mains], ["first-arrival", this.firstIntros],
      ["first-slot", this.slotIntros[0]], ["last-slot", this.slotIntros[1]],
      ["double-Intro", this.doubles], ["first double-Intro", this.firstDoubles]] as const) {
      const seen = new Set<Action>();
      for (const c of chains) {
        for (const a of c.intros!) {
          if (seen.has(a)) throw new Error(`rotation: two ${what} chains both open on ${a.name}`);
          seen.add(a);
        }
      }
    }

    // a no-Intro chain: its own casts, then whatever the Intro chain it ran into does, minus the
    // Intro nobody could have handed them — leaving as that chain does, or on an outro of its own
    // a no-Intro chain whole: its own casts, then whatever it ran into — another no-Intro chain's
    // whole body, or an Intro chain's tail minus the Intro nobody could have handed them
    const resolved = (b: Building): { body: Action[]; exit: Action | null } => {
      const into = b.into;
      if (!into) return { body: b.body, exit: b.exit };
      if (into.kind === "noIntro" || into.kind === "noIntroOpener") {
        const r = resolved(into);
        return { body: [...b.body, ...r.body], exit: b.exit ?? r.exit };
      }
      return { body: [...b.body, ...tail(into, 0, false)], exit: b.exit ?? into.exit };
    };
    // the chain a no-Intro chain finally runs into, past any other no-Intro chains on the way
    const target = (b: Building): Building | null =>
      !b.into ? null : b.into.kind === "noIntro" || b.into.kind === "noIntroOpener" ? target(b.into) : b.into;
    for (const b of built) {
      if (b.kind !== "noIntro" && b.kind !== "noIntroOpener") continue;
      // run into a pre-visit leaving on a swap, it is that pre-visit's swap-in entry rather than a visit
      // of its own; one run into an outro-form pre-visit stays the plain SWAPIN chain it always was
      const into = target(b);
      const pre = into?.kind === "preVisit" && (!into.exit || into.exit === SWAP_EXIT);
      const { body, exit } = resolved(b);
      if (!body.length) throw new Error("rotation: a SWAPIN chain with no press to open on");
      const chain: Chain = { entry: SWAPIN, swapIn: pressOf(body[0]!), body, exit: exit!, ...(pre ? { pre: true }
        : {}) };
      const list = pre ? this.preOpeners : b.kind === "noIntro" ? this.openers : this.firstOpeners;
      if (list.some((c) => c.swapIn === chain.swapIn)) throw new Error(`rotation: two `
        + `${pre ? "pre-visit SWAPIN" : b.kind === "noIntro" ? "SWAPIN" : "SWAPIN_OPENER"} chains both open on `
          + `${chain.swapIn!.name}`);
      list.push(chain);
    }
  }
}

/** The press a written entry makes, whatever its cut — a group's first: what a swap-in opens on. */
export function pressOf(a: Action): Action {
  let x = unstep(a instanceof ActionGroup ? a.actions[0]! : a)[0];
  while (x.formOf) x = x.formOf;
  return x;
}
/** The Intro-cast press a written entry holds — cut or not, or a group's first. */
function introOf(a: Action): Action {
  const first = a instanceof ActionGroup ? a.actions[0]! : a;
  const bare = unstep(first)[0];
  return bare;
}
/** Is this written entry an Intro cast (`cast` Intro), however it is written? */
const isIntro = (a: Action): boolean => introOf(a).cast === Cast.Intro;
/** Is it an outro — the kit's Outro or its Outro Resolver? What closes a chain. */
const isOutro = (a: Action): boolean => a.cast === Cast.Outro;
/** Does it open a chain — an Intro or an entry marker — what a chain left
 *  open on a SWAP runs into. */
const opensChain = (a: Action): boolean =>
  isIntro(a) || [SWAPIN, SWAPIN_OPENER].includes(a);
const unstep = (a: Action): [Action, TimedStep | null] => (a instanceof TimedStep ? [a.of, a] : [a, null]);

/** The mainslot an entry's echo cast plays for, cut or grouped, or null for no echo's. */
function echoOf(a: Action): Mainslot | null {
  const first = a instanceof ActionGroup ? a.actions[0]! : a;
  return unstep(first)[0].mainslot;
}
/** Is `b` another mainslot's echo written beside `a`'s: of the two, at most one ever plays. */
function besideEcho(a: Action, b: Action | undefined): boolean {
  const own = echoOf(a), other = b ? echoOf(b) : null;
  return own !== null && other !== null && own !== other;
}
/** Where the run of mainslot echoes `list` ends on starts — `list.length - 1` where it ends on
 *  anything else. */
export function trailingRun(list: Action[]): number {
  let k = list.length - 1;
  while (k > 0 && echoOf(list[k]!) && echoOf(list[k - 1]!)) k--;
  return k;
}
/** A run of echoes written for several mainslots, each its stages in turn, is one entry to whatever
 *  reads where the visit leaves: every mainslot's last press leaves the field, or none does. */
function checkEchoRuns(list: readonly Action[]): void {
  let lead: Action | null = null;
  for (let k = 0; k < list.length; k++) {
    const a = list[k]!, next = list[k + 1], own = echoOf(a);
    if (!own) {
      lead = null;
      continue;
    }
    // a mainslot's earlier stages: only its last press can leave
    if (next && echoOf(next) === own) continue;
    if (lead && leavesField(lead) !== leavesField(a)) {
      throw new Error(
        `rotation: ${lead.name} and ${a.name} stand in for each other, but only one of them swaps out — write a SWAP `
          + `after both, or neither`);
    }
    lead ??= a;
  }
}
/** The presses a written entry holds: a group's each, the press under a timing, `everyOther()` or `.dash()`. */
function pressesIn(a: Action): Action[] {
  if (a instanceof ActionGroup) return a.actions.flatMap(pressesIn);
  if (a instanceof TimedStep) return pressesIn(a.of);
  if (a instanceof EveryOther) return pressesIn(a.gated);
  if (a instanceof ThenMove) return [...pressesIn(a.first), ...pressesIn(a.then)];
  return [a];
}
/** A Tune Break is the engine's own, cast where a full bar lets it: no rotation writes a press on its input. */
function checkNoBreaks(list: readonly Action[]): void {
  for (const a of list.flatMap(pressesIn)) {
    if (a.input === Input.TuneBreak) throw new Error(
      `rotation: ${a.name} is a Tune Break — the engine casts it on a full bar, so no rotation writes one`);
  }
}
/** A SWAP goes last in its chain or section — `list` as `who`
 *  plays it. The other mainslots' echoes written beside it never play with it. */
export function checkSwapOuts(who: string, list: Action[]): void {
  list.forEach((a, k) => {
    let n = k + 1;
    while (besideEcho(a, list[n])) n++;
    const next = list[n];
    const inner = a instanceof ActionGroup && a.actions.slice(0, -1).some(leavesField);
    if (!inner && !(leavesField(a) && next && !isOutro(next))) return;
    throw new Error(`${who}: ${a.name} swaps out with ${next?.name ?? "its own group"} still to play — a SWAP goes `
      + `last in its chain`);
  });
}

/* ----------------------------------------------------------------------------- the scheduler */

/** Why a team can't be scheduled at all, or `null` if it can — the checks the scheduler makes
 *  up front, per team, so a failure names the composition rather than surfacing mid-fight. Also
 *  what teams.ts asks before listing a team: one that can't play is left out of the roster.
 *
 *  - the leader needs a no-Intro chain to open on (none under `FREE_INTRO`);
 *  - a chain closed by a SWAP rather than an outro hands to the next slot's no-Intro chain;
 *  - a swap-form double Intro bounces to the previous slot's no-Intro chain — unless the leader has
 *    one too: then every pre-visit plays in team order and then every main visit, and a swap out of
 *    either hands forward to the next slot's no-Intro chain;
 *  A lone outro-form double Intro right after a leader without one is playable: the leader has
 *  already played, so its outro hands forward to the third slot, whose visit runs between the
 *  owner's two (Lupa > Brant > Denia > Brant). */
export function teamPlayable(rotations: Rotation[], names: string[]): string | null {
  const openerChain = (i: number): Chain | null => rotations[i]!.openers[0] ?? rotations[i]!.firstOpeners[0] ?? null;
  const leaderPre = rotations[0]!.doubles.length > 0;
  if (!FREE_INTRO.on && !openerChain(0) && !(leaderPre && rotations[0]! .preOpeners.length))
    return `${names[0]} leads the team but declares no SWAPIN chain`;
  // a leader with a pre-visit: pre-visits in team order, then main visits — every swap hands forward
  if (leaderPre) {
    for (let i = 0; i < rotations.length; i++) {
      const r = rotations[i]!, nxt = (i + 1) % rotations.length;
      const leaves = [...r.mains, ...r.doubles, ...r.firstDoubles, ...r.preOpeners, ...r.openers];
      const into = rotations[nxt]!;
      if (leaves.some((c) => c.exit === SWAP_EXIT) && !openerChain(nxt) && !into.preOpeners.length) {
        return `${names[nxt]} follows ${names[i]}'s swap-out but declares no SWAPIN chain`;
      }
    }
    return null;
  }
  for (let i = 0; i < rotations.length; i++) {
    const r = rotations[i]!, nxt = (i + 1) % rotations.length;
    const at = slotPosition(rotations, i);
    const visits = [...(at >= 0 ? r.slotIntros[at]! : []), ...r.mains, ...r.firstIntros, ...r.firstOpeners,
      ...r.openers];
    if (visits.some((c) => c?.exit === SWAP_EXIT) && !openerChain(nxt)) {
      return `${names[nxt]} follows ${names[i]}'s swap-out but declares no SWAPIN chain`;
    }
    const d = r.doubles[0];
    if (!d) continue;
    const prev = (i + rotations.length - 1) % rotations.length;
    if (d.exit === SWAP_EXIT && !openerChain(prev))
      return `${names[prev]} plays during ${names[i]}'s double Intro but declares no SWAPIN chain`;
    if (d.exit === SWAP_EXIT && rotations[0]! .doubles.length)
      return `${names[i]}: a swap-form double Intro can't play in a team whose leader has a `
        + `double Intro`;
    // a lone outro-form double Intro right behind a leader without one hands forward instead of back
    // (`visit()`), so the slot after it plays between its two visits
  }
  return null;
}

