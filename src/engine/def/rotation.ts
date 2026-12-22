import type { Mainslot } from "./resonator.js";
import { Cast, Input } from "./stats.js";
import { Timing, delaysWith, useDelays } from "./actiondef.js";
import type { Delays } from "./actiondef.js";
import { ActionGroup, CONTINUE, DODGE, EveryOther, INTRO_ENTRY, INTRO_HELPER, IntroEntry, introForm, leavesField, moveAfter, moveOf, pressBefore, SWAP, ThenMove, TimedStep } from "./action.js";
import type { Action, IntroForm } from "./action.js";
import { DOUBLE_ENTRY, SWAP_EXIT, SWAPIN_OPENER, startPosition, STARTS, SWAPIN, AUTO_DODGE, FREE_INTRO } from "./markers.js";

export { Timing };

const bareOutro = (a: Action): boolean => a.cast === Cast.Outro && !a.resolveFn && !(a instanceof TimedStep);
function mergeIntros(written: readonly Action[]): Action[] {
  const out: Action[] = [];
  for (let k = 0; k < written.length;) {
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
function entryOf(a: Action): IntroEntry | null {
  const first = unstep(a instanceof ActionGroup ? a.actions[0]! : a)[0];
  const x = first.formOf ?? first;
  return first instanceof IntroEntry ? first : x instanceof IntroEntry ? x : null;
}

// A double-Intro leader plays their main visit after a last slot with no pre-visit, so that slot
// isn't last.
export function slotPosition(rotations: Rotation[], i: number): number {
  const last = rotations.length - 1;
  if (i === 0) return 0;
  if (i !== last) return -1;
  return !rotations[0]!.doubles.length || rotations[last]!.doubles.length ? 1 : -1;
}

export interface Chain {
  entry: Action;
  cast?: Action;
  intros?: readonly Action[];
  swapIn?: Action;
  body: Action[];
  exit: Action;
  pre?: boolean;
}

interface Building {
  kind: "intro" | "preVisit" | "noIntro" | "noIntroOpener";
  body: Action[];
  exit: Action | null;
  into: Building | null;
}

export class Rotation {
  startCombat: (Action[] | null)[] = [null, null, null];
  openers: Chain[] = [];
  mains: Chain[] = [];
  doubles: Chain[] = [];
  preOpeners: Chain[] = [];
  firstDoubles: Chain[] = [];
  firstIntros: Chain[] = [];
  firstOpeners: Chain[] = [];
  slotIntros: [Chain[], Chain[]] = [[], []];
  error: Error | null = null;
  delays: Delays | null = null;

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
    const close = (exit: Action): void => {
      if (!open) throw new Error(`rotation: ${exit.name} closes a chain that was never opened`);
      open.exit = exit;
      open = null;
    };
    const leftOnSwap = (): boolean => {
      const b = open as Building | null;
      return !!b && !inStart.length && b.body.length > 0 && leavesField(b.body[b.body.length - 1]!);
    };
    const entries = mergeIntros(written.flatMap((a) => (a instanceof ThenMove
      ? [a.first, moveAfter(a.first, a.then)] : [a]))
      .filter((a, i, all) => !AUTO_DODGE.strip || moveOf(a) !== DODGE || (AUTO_DODGE.strip !== true &&
        !AUTO_DODGE.strip(all[i - 1]!, all.slice(i + 1)))));
    checkEchoRuns(entries);
    checkNoBreaks(written);
    while (entries.length) {
      const action = entries.shift()!;
      const [bare, step] = unstep(action);
      const entry = entryOf(action);
      const now = open as Building | null;
      if (pressOf(action) === CONTINUE && (!now || now.body.length || !["noIntro", "noIntroOpener"].includes(now.kind)))
        throw new Error("rotation: CONTINUE goes right after a SWAPIN — it plays on what the member was still doing");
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
        starts[at] = [];
        inStart.push(at);
      } else if (inStart.length) {
        if (isOutro(action) || opensChain(action)) {
          throw new Error(
            `rotation: the ${inStart.map((at) => STARTS[at]!.name).join(" / ")} section is never closed by a SWAP`);
        }
        for (const at of inStart) starts[at]!.push(action);
        if (leavesField(action) && !besideEcho(action, entries[0])) inStart = [];
      } else if (opensChain(action) && leftOnSwap()) {
        close(SWAP_EXIT);
        entries.unshift(action);
      } else if (action === SWAPIN || action === SWAPIN_OPENER) {
        const kind = action === SWAPIN ? "noIntro" : "noIntroOpener";
        if (now && now.kind !== kind) throw new Error(`rotation: ${action.name} opens a chain while one is still open`);
        const b = begin(kind);
        if (now) now.into = b;
      } else if (entry) {
        const kind = entry.kind, pre = kind === "double" || kind === "firstDouble";
        if (now && (now.kind === "intro" || now.kind === "preVisit")) {
          if ((now.kind === "preVisit") !== pre) {
            throw new Error(pre
              ? `rotation: ${entry.name}${INTRO_HELPER[kind]} opens a pre-visit inside an every-visit chain`
              : "rotation: a double-Intro pre-visit runs into the Intro without leaving on a SWAP");
          }
          now.body.push(action);
          continue;
        }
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

    const tail = (b: Building, k: number, own = true): Action[] => {
      const out: Action[] = [];
      let cast = own;
      for (const a of b.body.slice(k + 1)) {
        const press = pressBefore(a);
        if (entryOf(a)) cast = false;
        else if (cast || !press || !introForm(press)) out.push(a);
      }
      return out;
    };
    for (const b of built) {
      if (b.kind !== "intro" && b.kind !== "preVisit") continue;
      b.body.forEach((cast, k) => {
        const at = entryOf(cast);
        if (!at) return;
        const chain: Chain = { entry: b.kind === "preVisit" ? DOUBLE_ENTRY : INTRO_ENTRY, cast, intros: at.intros,
          body: tail(b, k), exit: b.exit! };
        const into = { main: this.mains, opener: this.firstIntros, first: this.slotIntros[0], last: this.slotIntros[1],
          double: this.doubles, firstDouble: this.firstDoubles }[at.kind];
        into.push(chain);
      });
    }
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

    const resolved = (b: Building): { body: Action[]; exit: Action | null } => {
      const into = b.into;
      if (!into) return { body: b.body, exit: b.exit };
      if (into.kind === "noIntro" || into.kind === "noIntroOpener") {
        const r = resolved(into);
        return { body: [...b.body, ...r.body], exit: b.exit ?? r.exit };
      }
      return { body: [...b.body, ...tail(into, 0, false)], exit: b.exit ?? into.exit };
    };
    const target = (b: Building): Building | null =>
      !b.into ? null : b.into.kind === "noIntro" || b.into.kind === "noIntroOpener" ? target(b.into) : b.into;
    for (const b of built) {
      if (b.kind !== "noIntro" && b.kind !== "noIntroOpener") continue;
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

export function pressOf(a: Action): Action {
  let x = unstep(a instanceof ActionGroup ? a.actions[0]! : a)[0];
  while (x.formOf) x = x.formOf;
  return x;
}
function introOf(a: Action): Action {
  const first = a instanceof ActionGroup ? a.actions[0]! : a;
  const bare = unstep(first)[0];
  return bare;
}
const isIntro = (a: Action): boolean => introOf(a).cast === Cast.Intro;
const isOutro = (a: Action): boolean => a.cast === Cast.Outro;
const opensChain = (a: Action): boolean =>
  isIntro(a) || [SWAPIN, SWAPIN_OPENER].includes(a);
const unstep = (a: Action): [Action, TimedStep | null] => (a instanceof TimedStep ? [a.of, a] : [a, null]);

function echoOf(a: Action): Mainslot | null {
  const first = a instanceof ActionGroup ? a.actions[0]! : a;
  return unstep(first)[0].mainslot;
}
function besideEcho(a: Action, b: Action | undefined): boolean {
  const own = echoOf(a), other = b ? echoOf(b) : null;
  return own !== null && other !== null && own !== other;
}
export function trailingRun(list: Action[]): number {
  let k = list.length - 1;
  while (k > 0 && echoOf(list[k]!) && echoOf(list[k - 1]!)) k--;
  return k;
}
function checkEchoRuns(list: readonly Action[]): void {
  let lead: Action | null = null;
  for (let k = 0; k < list.length; k++) {
    const a = list[k]!, next = list[k + 1], own = echoOf(a);
    if (!own) {
      lead = null;
      continue;
    }
    if (next && echoOf(next) === own) continue;
    if (lead && leavesField(lead) !== leavesField(a)) {
      throw new Error(
        `rotation: ${lead.name} and ${a.name} stand in for each other, but only one of them swaps out — write a SWAP `
          + `after both, or neither`);
    }
    lead ??= a;
  }
}
function pressesIn(a: Action): Action[] {
  if (a instanceof ActionGroup) return a.actions.flatMap(pressesIn);
  if (a instanceof TimedStep) return pressesIn(a.of);
  if (a instanceof EveryOther) return pressesIn(a.gated);
  if (a instanceof ThenMove) return [...pressesIn(a.first), ...pressesIn(a.then)];
  return [a];
}
function checkNoBreaks(list: readonly Action[]): void {
  for (const a of list.flatMap(pressesIn)) {
    if (a.input === Input.TuneBreak) throw new Error(
      `rotation: ${a.name} is a Tune Break — the engine casts it on a full bar, so no rotation writes one`);
  }
}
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

export function teamPlayable(rotations: Rotation[], names: string[]): string | null {
  const openerChain = (i: number): Chain | null => rotations[i]!.openers[0] ?? rotations[i]!.firstOpeners[0] ?? null;
  const leaderPre = rotations[0]!.doubles.length > 0;
  if (!FREE_INTRO.on && !openerChain(0) && !(leaderPre && rotations[0]! .preOpeners.length))
    return `${names[0]} leads the team but declares no SWAPIN chain`;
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
    // A lone outro-form pre-visit needs no check: it hands forward, not back.
  }
  return null;
}
