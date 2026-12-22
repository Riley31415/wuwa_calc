import { Cast, Position, SUBTYPE_BITS } from "../def/stats.js";
import type { Type, Subtype } from "../def/stats.js";
import type { Action, Cooldown } from "../def/action.js";
import type { Bullet } from "../def/actiondef.js";
import { ctx, noteMutation, tagWord, applied as appliedRecord, consumed as consumedRecord } from "../state/runtime.js";
import type { Gear, Trigger } from "../def/gear.js";
import type { State } from "../state/state.js";
import type { TeamMember } from "../state/member.js";

export function setTracing(on: boolean): void { ctx.tracing = on; }

export function currentCast(): Readonly<Action> {
  if (!ctx.inCast && !ctx.inEnd && !ctx.inStats && ctx.hit === null) throw new Error(
    `${ctx.buff?.name ?? "?"}: currentCast() outside a cast, hit, stat or end hook (${ctx.act?.name ?? "?"})`);
  const a = ctx.act!;
  return a.half !== null ? a.formOf ?? a : a;
}
export function currentHit(): Bullet {
  if (ctx.hit === null || ctx.inEnd)
    throw new Error(`${ctx.buff?.name ?? "?"}: currentHit() outside a hit hook (${ctx.act?.name ?? "?"})`);
  return ctx.hit;
}
export function lastHit(): boolean {
  if (ctx.hit === null || ctx.inEnd)
    throw new Error(`${ctx.buff?.name ?? "?"}: lastHit() outside a hit hook (${ctx.act?.name ?? "?"})`);
  return ctx.hitsLeft <= 1;
}
export const hitting = (): boolean => ctx.hit !== null && !ctx.inEnd;

export const triggeredAction = (): boolean => ctx.triggered;
export const pressCut = (): boolean => ctx.pressCut;
export const currentTeam = (): State => ctx.state!;
export const currentMember = (): TeamMember => ctx.slot!;


export function casting(cast: Cast): boolean {
  return isCast(ctx.act!, cast) && ctx.droppedCast !== cast;
}

export function dropCast(cast: Cast): void {
  ctx.droppedCast = cast;
}

// Use this, not `currentCast() === X`: a cut or a part of X is another Action (`formOf`).
export function runningAction(action: Action): boolean {
  for (let a: Action | null = ctx.act!; a; a = a.formOf) if (a === action) return true;
  return false;
}

export function runningBullet(action: Action, index: number): boolean {
  return ctx.hit !== null && runningAction(action) && ctx.hit.index === (index < 0 ? action.bullets.length + index
    : index);
}

export function runningAnyOf(actions: ReadonlySet<Action>): boolean {
  for (let a: Action | null = ctx.act!; a; a = a.formOf) if (actions.has(a)) return true;
  return false;
}

export function isActive(): boolean {
  return ctx.state!.slot === ctx.state!.slots[ctx.state!.onField];
}

export const elapsed = (): number => (ctx.act!.half === "hit" || ctx.act!.half === "end" ? ctx.pressFrames
  : ctx.actFrames);

export const currentFrame = (): number => ctx.state!.frame;
export const castFrame = (): number => (ctx.act!.half === "hit" || ctx.act!.half === "end" ? ctx.pressStart : ctx.state!
  .real);

const cooldownOf = (of: Action | Cooldown): Cooldown | null => ("wait" in of ? of : of.cooldown);

export function chainAs(action: Action | null): void {
  noteMutation(0x5e, 1);
  if (ctx.dryRun || !action) return;
  ctx.slot!.chainKept = action;
}
export const nextPress = (): Action | null => {
  for (const a of ctx.nextPresses()) return a;
  return null;
};
export const nextPresses = (): Iterable<Action> => ctx.nextPresses();
export const previousPress = (): Action | null => ctx.slot!.lastPress;

export const CAST_MARKERS = new Map<Action, Cast>();
function formOfAny(prev: Action | null, presses: readonly Action[]): boolean {
  if (!prev) return false;
  for (const entry of presses) {
    const cast = CAST_MARKERS.get(entry) ?? Cast.None;
    for (let a: Action | null = prev; a; a = a.formOf)
      if (cast !== Cast.None ? a.cast === cast : a === entry) return true;
  }
  return false;
}
export function after(...presses: Action[]): boolean {
  if (ctx.validChainFree) return true;
  return missed(formOfAny(ctx.validPrev !== undefined ? ctx.validPrev : ctx.slot!.lastPress, presses));
}
export function notAfter(...presses: Action[]): boolean {
  if (ctx.validChainFree) return true;
  return missed(!formOfAny(ctx.validPrev !== undefined ? ctx.validPrev : ctx.slot!.lastPress, presses));
}
export const previousCast = (): Action | null => ctx.slot!.lastCast;
const standing = (): Position | null => (ctx.validPosition !== undefined ? ctx.validPosition : ctx.slot!.position);
export const grounded = (): boolean => ctx.validAnyStand || missed(standing() === Position.Grounded);
export const midair = (): boolean => ctx.validAnyStand || missed(standing() === Position.Midair);
const missed = (ok: boolean): boolean => {
  if (!ok) ctx.validMiss = true;
  return ok;
};

export function resetCooldown(of: Action | Cooldown, charges = Infinity): void {
  noteMutation(0x5c, 1);
  const cd = cooldownOf(of);
  if (ctx.dryRun || !cd) return;
  const s = ctx.slot!.cooldownAt(cd, ctx.state!.frame);
  s.charges = Math.min(cd.charges(), s.charges + charges);
  if (s.charges === cd.charges()) s.next = Infinity;
}

export function reduceCooldown(of: Action | Cooldown, frames: number): void {
  noteMutation(0x5d, frames);
  const cd = cooldownOf(of);
  if (ctx.dryRun || !cd) return;
  const s = ctx.slot!.cooldownAt(cd, ctx.state!.frame);
  if (s.next === Infinity) return;
  s.next -= frames;
  ctx.slot!.cooldownAt(cd, ctx.state!.frame);
}

export function ticksOf(gear: Gear): number { return ctx.slot!.stacks.ticksOf(gear); }
export function ticksOfTeam(gear: Gear): number { return ctx.state!.globalStacks.ticksOf(gear); }
export function tickInEnemy(gear: Gear): number { return ctx.state!.enemyStacks.tickIn(gear); }

// Call it from updateDebuffs(), the action's first phase: every later isType() and stat reads it.
export function typeOverride(type: Type | Subtype): void {
  const h = ctx.act!.lastBullet;
  if (type & SUBTYPE_BITS) ctx.overrideSubtype = type as Subtype;
  else ctx.overrideType = type as Type;
  ctx.tagWord = tagWord(h?.element ?? null, ctx.overrideType ?? h?.type ?? null, ctx.overrideSubtype ?? h?.subtype ??
    null);
}

// Loops, not `.some()`: run on every grant check, where a callback would be allocated per call.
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

export function isType(type: Type | Subtype): boolean {
  const h = ctx.act!.lastBullet;
  if (!h) return false;
  return (ctx.overrideType ?? h.type) === type || (ctx.overrideSubtype ?? h.subtype) === type;
}

export function isCast(action: Pick<Action, "cast" | "subcast">, cast: Cast): boolean {
  return action.cast === cast || action.subcast === cast;
}

export function applied(gear: Gear): number { return appliedRecord.get(gear); }

// In updateGlobal() this asks about the gear's holder, not the actor: use
// `appliedByMember(gear, currentTeam().slot)` there.
export function appliedByMe(gear: Gear): number {
  return appliedByMember(gear, ctx.slot!);
}

export function appliedByMember(gear: Gear, member: TeamMember): number {
  return appliedRecord.getBy(gear, member.index);
}

export function consumed(gear: Gear): number { return consumedRecord.get(gear); }

export function consumedByMe(gear: Gear): number {
  return consumedByMember(gear, ctx.slot!);
}

export function consumedByMember(gear: Gear, member: TeamMember): number {
  return consumedRecord.getBy(gear, member.index);
}

export function consumedAny(): number {
  let total = 0;
  const { gears, length } = consumedRecord.list();
  for (let i = 0; i < length; i++) total += consumedRecord.get(gears[i]!);
  return total;
}

export function withTeam(state: State, fn: () => void): void {
  const prevState = ctx.state, prevSlot = ctx.slot, prevBuff = ctx.buff, prevAction = ctx.act;
  ctx.state = state;
  ctx.slot = state.slot;
  try { fn(); } finally {
    ctx.state = prevState; ctx.slot = prevSlot; ctx.buff = prevBuff; ctx.act = prevAction;
  }
}
