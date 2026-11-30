/**
 * What a hook asks about the moment it runs in: the current cast, hit, member and team, what was
 * applied or consumed this action, and the triggers and type tests built from them.
 */
import { Cast, Position, SUBTYPE_BITS } from "../def/stats.js";
import type { Type, Subtype } from "../def/stats.js";
import type { Action, Cooldown } from "../def/action.js";
import type { Bullet } from "../def/actiondef.js";
import { ctx, noteMutation, tagWord, applied as appliedRecord, consumed as consumedRecord } from "../state/runtime.js";
import type { Gear, Trigger } from "../def/gear.js";
import type { State } from "../state/state.js";
import type { TeamMember } from "../state/member.js";

/** The three pools a phase reads — the acting slot's own, then team-wide, then enemy — as the
 *  arrays they held when `capture()` last ran. Three references apiece, nothing copied: a Pool's
 *  arrays are copy-on-write, so whatever a hook grants or spends mid-phase lands in new arrays and
 *  these keep describing the roster the phase started on. Module-level scratch rather than an
 *  object per capture — `evaluate()` is never re-entered, so one shared set is safe. */

/** Whether this run is capturing the report's own per-entry trace — every `StatEntry`, the scoped
 *  `totals` behind it, and the held-buff rosters each snapshot carries for the resonator popover.
 *
 *  Off by default: the comparison table runs thousands of teams and reads nothing but each row's
 *  own damage/member/action, while building that trace means an object allocation and a
 *  `Gear.toString()` (which formats "Name xN") for every stat every buff contributes on every
 *  action — by far the most expensive thing this engine does, and pure waste for a row nobody has
 *  opened. `setTracing(true)` before re-running the one team whose detail page is actually being
 *  shown; see model.ts's own `detailFor()`. */
export function setTracing(on: boolean): void { ctx.tracing = on; }

/** The press being run, whichever part of it this is — its cast, one of its hits, or its end: its
 *  name, node and what its cast banks (`castEnergy`, `castForte`, ...). Only inside a cast hook, a
 *  hit hook, a stat hook or `afterAction`; read-only, since every team a worker runs shares the one
 *  Action. */
export function currentCast(): Readonly<Action> {
  if (!ctx.inCast && !ctx.inEnd && !ctx.inStats && ctx.hit === null) throw new Error(
    `${ctx.buff?.name ?? "?"}: currentCast() outside a cast, hit, stat or end hook (${ctx.act?.name ?? "?"})`);
  const a = ctx.act!;
  return a.half !== null ? a.formOf ?? a : a;
}
/** The bullet landing: what it deals and banks of its own (`mv`, `forte1`, ...) and which of its
 *  press's bullets it is (`index`). Only inside a hit hook — `updateDebuffs`, `hitGlobal`, the stat
 *  hooks and `afterHit` on a hit — never on a cast or at the press's end. */
export function currentHit(): Bullet {
  if (ctx.hit === null || ctx.inEnd)
    throw new Error(`${ctx.buff?.name ?? "?"}: currentHit() outside a hit hook (${ctx.act?.name ?? "?"})`);
  return ctx.hit;
}
/** On a hit: is it the last of its press to land, however early the press was cut — where a spend
 *  the whole press pays goes (`afterHit`), its end (`afterAction`) maybe already behind it. */
export function lastHit(): boolean {
  if (ctx.hit === null || ctx.inEnd)
    throw new Error(`${ctx.buff?.name ?? "?"}: lastHit() outside a hit hook (${ctx.act?.name ?? "?"})`);
  return ctx.hitsLeft <= 1;
}
/** Is a bullet landing — for a trigger that fires on the cast or the hit alike (`inflicting()`)
 *  and must tell the two apart. */
export const hitting = (): boolean => ctx.hit !== null && !ctx.inEnd;

/** True while the fight is part-way through an `ActionGroup` — set on every member but the last
 *  (see `run()`), and so still true across any follow-up queued off a mid-group cast. Only
 *  tunebreak.ts reads it: a group is one beat, so the bar may fill inside one but the break waits
 *  for the cast that ends it. Module state rather than a snapshot field because it has to answer
 *  for the action being evaluated *right now*, from inside a hook. */
export const midActionGroup = (): boolean => ctx.insideGroup;
/** Whether the action being evaluated was queued rather than played — an engine-spawned follow-up
 *  or event, a summon echo's own hit, or an outro handoff. The same answer the snapshot reports
 *  (`ResolvedSnapshot.triggered`), readable mid-action by gear that must not fire off one. */
export const triggeredAction = (): boolean => ctx.triggered;
/** Whether the press closing (its afterAction) was cut short by its watch or left on a swap; false where it played out.
 *  */
export const pressCut = (): boolean => ctx.pressCut;
/** The press closing (its afterAction) was watched for its cut: whatever cut it, the watch already decided. */
export const watchedPress = (): boolean => ctx.pressWatched;
export const currentTeam = (): State => ctx.state!;
/** Whichever member the engine is mid-call for — the acting slot in every ordinary phase, and the
 *  gear's *own holder* inside updateGlobal() (see `evaluate()`). What a rotation marker's own
 *  `resolve()` reads to find the resonator/mainslot it stands in for. */
export const currentMember = (): TeamMember => ctx.slot!;

/** A resolver read while a handoff plans the visit it opens, its Outro not cast yet — state that
 *  Outro moves (Shorekeeper's realm) still reads as before it. */
export const handoffPending = (): boolean => ctx.handoffPending;

/** Is the action being evaluated this cast type — checks both `cast` and `subcast`. */
export function casting(cast: Cast): boolean {
  return isCast(ctx.act!, cast) && ctx.droppedCast !== cast;
}

/**
 * Stop this action counting as `cast` — for a press that is two casts at once (Qiuyuan's Thus
 * Spoke the Blade trio are Heavy Attacks that also count as an Echo Skill) whose second half its
 * own kit only pays out some of the time. It lasts one half: assign it from the action's own
 * `updateGlobal` for the cast (ahead of every reader there) and its own `updateDebuffs` for the hit.
 *
 * The action's primary `cast` can be dropped too, and the Action itself is never touched — kits
 * compare actions by identity, and a mutated singleton would leak across the teams a worker runs.
 * Only `casting()` consults this: `isCast()` is asked about actions that are not the one being
 * evaluated (a queued cast, a snapshot after the fact), where an ambient would be meaningless.
 */
export function dropCast(cast: Cast): void {
  ctx.droppedCast = cast;
}

/** Is the action being evaluated this one — counting its dash- or jump-cancelled form as the same
 *  cast. A cancel is a fresh Action carrying the original's hooks (rotation.ts's own insta forms),
 *  so `currentCast() === X` silently reads false on one and a kit's node quietly stops paying.
 *  Always prefer this to comparing `currentCast()` by identity. */
export function runningAction(action: Action): boolean {
  // a Unison outro or a part of a press is the cast a kit named, told apart only by how
  // it ended (rotation.ts's `formOf`) — followed all the way down, since an off-field
  // outro is a form of a Unison outro that is a form of the plain one
  for (let a: Action | null = ctx.act!; a; a = a.formOf) if (a === action) return true;
  return false;
}

/** Is the hit being evaluated `action`'s bullet `index` (from the end where negative: -1 is its
 *  final one)? What a flat addition to one hit of a press reads; false off a hit. */
export function runningBullet(action: Action, index: number): boolean {
  return ctx.hit !== null && runningAction(action) && ctx.hit.index === (index < 0 ? action.bullets.length + index
    : index);
}

/** `runningAction()` over a set: is the acting press any of `actions`, cut or swapped out or not? */
export function runningAnyOf(actions: ReadonlySet<Action>): boolean {
  for (let a: Action | null = ctx.act!; a; a = a.formOf) if (actions.has(a)) return true;
  return false;
}

/** Is the member acting the resonator on field — the engine's own `State.onField`, whatever the
 *  action is: a coordinated hit landing on the on-field slot is active, a follow-up on an off-field
 *  slot is not. The *acting* member, so inside updateGlobal it still asks about the action rather
 *  than the gear's holder. */
export function isActive(): boolean {
  return ctx.state!.slot === ctx.state!.slots[ctx.state!.onField];
}

/** The frames the action being evaluated runs the fight clock by: its `animFrames` (or cut) as a press,
 *  0 for a follow-up (it lands inside the press that queued it) or a cancelled press (the dash
 *  that cut it carries the time); on a queued hit, its press's. What a rate per second scales by
 *  (Iuno's Energy a second in her domain), and the test for "a press that takes time". */
export const elapsed = (): number => (ctx.act!.half === "hit" || ctx.act!.half === "end" ? ctx.pressFrames
  : ctx.actFrames);

/** The fight clock as the action being evaluated found it, in frames (`State.frame`). */
export const currentFrame = (): number => ctx.state!.frame;
/** The frame the press being evaluated was cast — its own start, or on a queued hit its cast's:
 *  what a count spread over the press's frames (`elapsed()`) is laid from. */
export const castFrame = (): number => (ctx.act!.half === "hit" || ctx.act!.half === "end" ? ctx.pressStart : ctx.state!
  .real);

const cooldownOf = (of: Action | Cooldown): Cooldown | null => ("wait" in of ? of : of.cooldown);

/** The acting member's next press follows `action` in place of the one being cast, which the chain never
 *  sees (Brant's Intro: `chainAs(MA1)`; a stage kept through a dodge: `chainAs(previousPress())`). */
export function chainAs(action: Action | null): void {
  noteMutation(0x5e, 1);
  if (ctx.dryRun || !action) return;
  ctx.slot!.chainKept = action;
}
/** The next press the rotation has its acting member make, resolved — null where none is left in reach. */
export const nextPress = (): Action | null => {
  for (const a of ctx.nextPresses()) return a;
  return null;
};
/** Every press the rotation still has the acting member make this visit, each resolved as it is reached. */
export const nextPresses = (): Iterable<Action> => ctx.nextPresses();
/** What the acting member's press being cast follows this visit (OFF_FIELD ones aside, `chainAs()` read) —
 *  null first in it. Read it from a cast hook: a hit may already find the press itself. */
export const previousPress = (): Action | null => ctx.slot!.lastPress;

/* The reads a `valid` handler is written from (`ActionDef.valid`), beside the bars and buff counts. */

/** The markers `after()`/`notAfter()` read as any press of their cast: action.ts's DASH and JUMP. */
export const CAST_MARKERS = new Map<Action, Cast>();
/** Is `prev`, any form of it, one of `presses` — a DASH/JUMP marker standing for any press of its cast? */
function formOfAny(prev: Action | null, presses: readonly Action[]): boolean {
  if (!prev) return false;
  for (const entry of presses) {
    const cast = CAST_MARKERS.get(entry) ?? Cast.None;
    for (let a: Action | null = prev; a; a = a.formOf)
      if (cast !== Cast.None ? a.cast === cast : a === entry) return true;
  }
  return false;
}
/** Does the press being checked directly follow one of `presses`: what its owner's next press follows
 *  (their last press, or what an effect stood in for it — `chainAs()`). False first in a visit. */
export function after(...presses: Action[]): boolean {
  if (ctx.validChainFree) return true;
  return missed(formOfAny(ctx.validPrev !== undefined ? ctx.validPrev : ctx.slot!.lastPress, presses));
}
/** ...follows none of `presses`. True first in a visit. */
export function notAfter(...presses: Action[]): boolean {
  if (ctx.validChainFree) return true;
  return missed(!formOfAny(ctx.validPrev !== undefined ? ctx.validPrev : ctx.slot!.lastPress, presses));
}
/** The acting member's last press as cast this visit, whatever the chain follows in its place (`chainAs()`). */
export const previousCast = (): Action | null => ctx.slot!.lastCast;
/** Where the press being checked finds its owner standing. */
const standing = (): Position | null => (ctx.validPosition !== undefined ? ctx.validPosition : ctx.slot!.position);
export const grounded = (): boolean => ctx.validAnyStand || missed(standing() === Position.Grounded);
export const midair = (): boolean => ctx.validAnyStand || missed(standing() === Position.Midair);
/** `ok`, noting a false one as a miss on the chain or the stand (`ctx.validMiss`). */
const missed = (ok: boolean): boolean => {
  if (!ok) ctx.validMiss = true;
  return ok;
};

/** Give back `charges` of the acting member's cooldown on `of` (a cast or a shared Cooldown) —
 *  every charge where none is named, the kit text's "resets the Cooldown". */
export function resetCooldown(of: Action | Cooldown, charges = Infinity): void {
  noteMutation(0x5c, 1);
  const cd = cooldownOf(of);
  if (ctx.dryRun || !cd) return;
  const s = ctx.slot!.cooldownAt(cd, ctx.state!.frame);
  s.charges = Math.min(cd.charges(), s.charges + charges);
  if (s.charges === cd.charges()) s.next = Infinity;
}

/** Bring the acting member's next charge of `of` forward by `frames` ("reduces the Cooldown by Ns"). */
export function reduceCooldown(of: Action | Cooldown, frames: number): void {
  noteMutation(0x5d, frames);
  const cd = cooldownOf(of);
  if (ctx.dryRun || !cd) return;
  const s = ctx.slot!.cooldownAt(cd, ctx.state!.frame);
  if (s.next === Infinity) return;
  s.next -= frames;
  ctx.slot!.cooldownAt(cd, ctx.state!.frame);
}

/** How many ticks a held buff with a clock (`BuffDef.tick`) has fired since its grant — the
 *  acting slot's own, the team's, the enemy's. 0 where it is not held. */
export function ticksOf(gear: Gear): number { return ctx.slot!.stacks.ticksOf(gear); }
export function ticksOfTeam(gear: Gear): number { return ctx.state!.globalStacks.ticksOf(gear); }
/** Frames until a held enemy debuff's next tick — for a status's own "(tick in Ns)" display. */
export function tickInEnemy(gear: Gear): number { return ctx.state!.enemyStacks.tickIn(gear); }

/** Assign the action being evaluated a different damage type, for a kit whose state changes what a
 *  cast *counts as* rather than what it does — Denia's Breakdown Form hits becoming Resonance
 *  Liberation DMG while she holds Void Particle, Lucilla's Chafe mode making Clear As Day Basic
 *  Attack DMG. Pass a `Type` to stand in for the action's own `type`, or a `Subtype` for its
 *  `subtype`; the assignment *replaces* that slot, so a Basic hit assigned Liberation is not Basic
 *  any more, and it lasts the one action (every action starts clean).
 *
 *  **Call it from `updateDebuffs()`** — not a debuff, but that is the first phase of the action,
 *  and everything that could care runs after it: `updateGlobal`/`updateBuffs`, every
 *  `applyStats`/`convertStats`, every `isType()` anywhere, the tags each scoped stat matches
 *  against (rebuilt here, so a Liberation-scoped bonus pays on a retagged Basic), and the
 *  snapshot's own `type`. The one gap is that phase itself: another gear's `updateDebuffs` may
 *  already have run and asked `isType()` before this call lands, so don't assign from anywhere
 *  later and don't rely on ordering within it.
 *
 *  The Action is never touched — kits compare actions by identity, and a mutated singleton would
 *  leak across the teams a worker runs. */
export function typeOverride(type: Type | Subtype): void {
  const h = ctx.act!.lastBullet;
  if (type & SUBTYPE_BITS) ctx.overrideSubtype = type as Subtype;
  else ctx.overrideType = type as Type;
  // the same three tags `tagWordOf()` folds, with the assignment standing in for whichever slot
  // it claimed
  ctx.tagWord = tagWord(h?.element ?? null, ctx.overrideType ?? h?.type ?? null, ctx.overrideSubtype ?? h?.subtype ??
    null);
}

/* ---------------------------------------------------------------------------------- triggers */

/** The conditions a `Grant` fires on (gear.ts's `Trigger`) — the same questions the closures ask,
 *  as values a def can hold. `onInflict` is "when *you* inflict" (`appliedByMe`), `onApplied` any
 *  application this action; `either` ORs any of them. `onAction` names the presses themselves,
 *  which is what a resonator's own kit reaches for where a weapon only knows the cast. */
// loops, not `.some()`: these run on every grant check, and a callback would be allocated per call
export const onCast = (...casts: Cast[]): Trigger => () => {
  for (let i = 0; i < casts.length; i++) if (casting(casts[i]!)) return true;
  return false;
};
export const onAction = (...actions: Action[]): Trigger => () => {
  for (let i = 0; i < actions.length; i++) if (runningAction(actions[i]!)) return true;
  return false;
};
export const onType = (...types: (Type | Subtype)[]): Trigger => () => {
  for (let i = 0; i < types.length; i++) if (isType(types[i]!)) return true;
  return false;
};
export const onInflict = (...gears: Gear[]): Trigger => inflicting(() => {
  for (let i = 0; i < gears.length; i++) if (appliedByMe(gears[i]!) > 0) return true;
  return false;
});
export const onApplied = (...gears: Gear[]): Trigger => inflicting(() => {
  for (let i = 0; i < gears.length; i++) if (applied(gears[i]!) > 0) return true;
  return false;
});
export const either = (...triggers: Trigger[]): Trigger => combined(() => {
  for (let i = 0; i < triggers.length; i++) if (triggers[i]!()) return true;
  return false;
}, triggers);
export const both = (...triggers: Trigger[]): Trigger => combined(() => {
  for (let i = 0; i < triggers.length; i++) if (!triggers[i]!()) return false;
  return true;
}, triggers);
/** A trigger reading what the action inflicted: its grant fires wherever the inflicting was. */
export function inflicting(fn: () => boolean): Trigger {
  const t: Trigger = fn;
  t.inflicts = true;
  return t;
}
function combined(fn: () => boolean, parts: Trigger[]): Trigger {
  const t: Trigger = fn;
  if (parts.some((p) => p.inflicts)) t.inflicts = true;
  return t;
}

/** Is the hit being evaluated this damage type — its own `type` or `subtype`, or whichever of the
 *  two a held Gear's `typeOverride` assigned for this evaluation (a Basic hit assigned Liberation
 *  answers Liberation, not Basic). A cast has no type: false there, always. */
export function isType(type: Type | Subtype): boolean {
  const h = ctx.act!.lastBullet;
  if (!h) return false;
  return (ctx.overrideType ?? h.type) === type || (ctx.overrideSubtype ?? h.subtype) === type;
}

/** The same question about an action that isn't the one being evaluated — a snapshot's own, after
 *  the fact. Nothing outside this file should ever read `.cast`/`.subcast` directly: an action can
 *  count as two casts at once (Qiuyuan's Thus Spoke the Blade trio are Heavy Attacks whose
 *  performance also counts as performing an Echo Skill, which is what feeds Sigrika's own
 *  Soliskin Vitality), and a bare `.cast === X` silently misses every one of them. */
export function isCast(action: Pick<Action, "cast" | "subcast">, cast: Cast): boolean {
  return action.cast === cast || action.subcast === cast;
}

/** How many stacks of this Gear were applied *during the action being evaluated* — 0 if none.
 *  Every grant path (self, team, enemy, an outro handoff adopted at an Intro) records here, before
 *  any cap or "already held at that count" early-out, so re-inflicting a 1-stack debuff that's
 *  already on the target still reads as inflicted this action. Cleared at the top of every
 *  `evaluate()`. This is what a piece of gear reacting to "inflicts Tune Strain - Shifting" /
 *  "inflicts Fusion Burst" / "gains a shield" reads (see status.ts) — the counts, not just a
 *  yes/no, so a two-shield cast still counts twice. */
export function applied(gear: Gear): number { return appliedRecord.get(gear); }

/** Same as `applied()`, but only counting it when *the resonator whose turn it is* is what put it
 *  on — 0 when it landed on this action off somebody else's kit.
 *
 *  The two differ exactly when one resonator's marker inflicts something off the back of a
 *  *teammate's* cast (Chisa's Unseen Snare handing out Havoc Bane on whoever is hitting the marked
 *  target). `applied()` is a plain "did this land this action", which is right for a kit reacting
 *  to the fight — Lucy's Countermeasure watching for anyone's Hack - Shifting, Lucilla's Film Roll
 *  answering a teammate's Chafe. It is wrong for a "when *you* inflict X" passive: a weapon or
 *  sonata worn by the teammate whose swing merely triggered Chisa's marker would read the Bane as
 *  theirs and pay out, when the kit text credits it to Chisa alone. Those read this instead.
 *
 *  "Whose doing" is `State.sourceOf`, already maintained on every grant path (see `attribute()`),
 *  so a debuff inherits the source of whichever Gear granted it rather than whoever was on field.
 *  It is compared against the acting slot, *not* against the asking Gear's own source: an outro
 *  handoff (Electro Rover's Electro Core) is sourced to whoever granted it but held and triggered
 *  by the resonator who received it, and that resonator inflicting the status is exactly the case
 *  it must still fire on.
 *
 *  Only meaningful for locally-held gear reading it in `updateBuffs`/`applyStats`, where the acting
 *  slot *is* the wearer. Inside `updateGlobal` a locally-held gear runs with `ctx.slot` switched
 *  to its own holder rather than the actor, so this would ask about the holder: a passive watching
 *  the whole team from there wants plain `applied()` for "did this land at all", or
 *  `appliedByMember()` below against `currentTeam().slot` for "did the acting slot land it".
 *
 *  Returns the acting slot's *own share*, not the action's whole count: when a marker inflicts
 *  alongside the actor (see runtime.ts's `GrantRecord`), the two are genuinely different numbers, and the share
 *  is the one a "when you inflict" passive means. Every caller today only asks whether it is
 *  nonzero. */
export function appliedByMe(gear: Gear): number {
  return appliedByMember(gear, ctx.slot!);
}

/** The same question about a *specific* member rather than whoever is current — how many stacks of
 *  this Gear that member is themselves responsible for on the action being evaluated.
 *
 *  `appliedByMe()` is this asked about `ctx.slot`, which is the right slot everywhere except
 *  `updateGlobal`: there a locally-held gear runs as its own *holder* while some teammate is the
 *  one acting, so a passive watching the whole team for "each resonator who inflicts X" has to name
 *  the acting slot (`currentTeam().slot`) instead of asking about itself. Hiyuki's Fine Snow, which
 *  banks one stack of Snow Rust per resonator who lands a Negative Status, is that case. */
export function appliedByMember(gear: Gear, member: TeamMember): number {
  return appliedRecord.getBy(gear, member.index);
}

/** How many stacks of this Gear were *spent off the target* on the action being evaluated, by
 *  anyone — `applied()`'s counterpart, and the same per-action lifetime: cleared at the top of
 *  every `evaluate()`, so it answers "did this cast consume any" and nothing longer.
 *
 *  Only counts a spend a kit actually declared as one, through `consume()` (see runtime.ts's `consumed`).
 *  Note when in the action a consumption is visible: a cast that spends its stacks in `afterAction`
 *  — the usual place, so the cast itself still reads the full count — is invisible to any reader
 *  earlier in that same action, and a passive paying out for it wants `afterAction` too. */
export function consumed(gear: Gear): number { return consumedRecord.get(gear); }

/** Same as `consumed()`, but only the share the member whose turn it is spent themselves. This is
 *  what a "when *you* consume X" passive means — Suisui's Ceaseless Landscape paying the resonator
 *  who spends Havoc Bane, not whoever happens to be watching. Same `ctx.slot` caveat as
 *  `appliedByMe()`: inside `updateGlobal` that is the asking gear's own holder rather than the
 *  actor, so a team-wide watcher there wants `consumedByMember()` against `currentTeam().slot`. */
export function consumedByMe(gear: Gear): number {
  return consumedByMember(gear, ctx.slot!);
}

/** The same question about a *specific* member rather than whoever is current. */
export function consumedByMember(gear: Gear, member: TeamMember): number {
  return consumedRecord.getBy(gear, member.index);
}

/** How many stacks of *anything* were consumed on this action, across every Gear and member — for
 *  a passive whose text names no particular status ("when they consume Negative Status or Electro
 *  Rage stacks", Suisui's Undulating Mist). Every `consume()` call site is a Negative Status being
 *  spent, so the total needs no filtering; a caller wanting one specific status asks `consumed()`
 *  instead. */
export function consumedAny(): number {
  let total = 0;
  const { gears, length } = consumedRecord.list();
  for (let i = 0; i < length; i++) total += consumedRecord.get(gears[i]!);
  return total;
}

/** Run `fn` (a resonator's initial grants, before any rotation has evaluated) with the "current"
 *  pointers aimed at `state`'s active slot. Save/restore, so nested use can't corrupt an outer
 *  in-flight call. */
export function withTeam(state: State, fn: () => void): void {
  const prevState = ctx.state, prevSlot = ctx.slot, prevBuff = ctx.buff, prevAction = ctx.act;
  ctx.state = state;
  ctx.slot = state.slot;
  try { fn(); } finally {
    ctx.state = prevState; ctx.slot = prevSlot; ctx.buff = prevBuff; ctx.act = prevAction;
  }
}
