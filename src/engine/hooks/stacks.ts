/** Granting, spending and revoking Gear on the acting member, the team and the enemy. */
import type { Action } from "../def/action.js";
import type { Gear, Buff, Debuff } from "../def/gear.js";
import type { Resonator } from "../def/resonator.js";
import { ctx, noteMutation, recordConsumed } from "../state/runtime.js";

// local — the acting resonator's own held Gear. Read-only, so these still take any Gear
// (checking whether a Mainslot/Resonator is equipped is legitimate); only the stack-modifying
// functions below are Buff-only — a Resonator/Mainslot/weapon's own "equipped" identity is
// established once, by equip(), and never granted/revoked again mid-fight.

export function stacksOf(gear: Gear): number { return ctx.slot!.stacksOf(gear); }
export function isHeld(gear: Gear): boolean { return ctx.slot!.isHeld(gear); }
/** Does every one of `gears` stand on the acting member, the team or the target — a stance or window a press needs. */
export function holds(...gears: Gear[]): boolean {
  if (ctx.validAnyBuff) return true;
  const slot = ctx.slot!, state = ctx.state!;
  for (const g of gears) if (!(slot.isHeld(g) || state.globalStacks.has(g) || state.enemyStacks.has(g))) return false;
  return true;
}
/** Does none of `gears` stand on the acting member, the team or the target — a form a press can't be under. */
export function lacks(...gears: Gear[]): boolean {
  if (ctx.validAnyBuff) return true;
  const slot = ctx.slot!, state = ctx.state!;
  for (const g of gears) if (slot.isHeld(g) || state.globalStacks.has(g) || state.enemyStacks.has(g)) return false;
  return true;
}
/** Record whose kit this Gear came from (see `State.sourceOf`). Called by every grant, so a buff
 *  is attributed the moment it lands rather than guessed at from its name later.
 *
 *  Whatever is granting right now is `ctx.buff` — the Gear whose own updateBuffs() is mid-run — so
 *  a buff a buff puts up inherits that buff's source. Outside any Gear's update (which is only
 *  ever `equip()` during team setup) there's nothing to inherit from, so it's sourced to the
 *  member being equipped. */
export function attribute(gear: Gear): void {
  const inherited = ctx.buff ? ctx.state!.sourceOf.get(ctx.buff) : undefined;
  ctx.state!.sourceOf.set(gear, inherited ?? ctx.slot!.name);
  inheritPiece(gear);
}
/** Which equipped piece this Gear came off, inherited from whatever is running right now — the
 *  `grantedBy` half of `attribute()` above, split out for the paths that must *not* touch
 *  `sourceOf`: a queued action is not granted, and its source is the slot that pressed it.
 *  Trace-only, like `slot.entries` — only the detail page's loadout hovers read the map. */
export function inheritPiece(gear: Gear): void {
  if (!ctx.tracing || !ctx.buff) return;
  // First put-up wins. A buff is re-granted all through its life — a stack on top, a handoff
  // window stepping its own count on (buffs.ts's `handoff`) — and whoever does that later is not who
  // it came from: Impermanence Heron's handoff is re-applied on the *receiver's* Outro, which
  // would credit the echo's payout to whoever it was handed to.
  const state = ctx.state!;
  if (!state.grantedOn.has(gear)) state.grantedOn.set(gear, ctx.slot!.name);
  // an echo's cast is its mainslot's: what it grants (Voidwing Moth's outro handoff) came off that piece
  const piece = (ctx.buff as Partial<Action>).mainslot ?? ctx.buff;
  if (!state.grantedBy.has(gear)) state.grantedBy.set(gear, state.grantedBy.get(ctx.buff) ?? piece);
}

/** One grant onto a pool holding `held`: `n` stacks, or the buff's own count where none is named (`Buff.stacksFor`);
 *  none where the buff refuses it, and a team-only game row anywhere but on the team throws. */
function grant(buff: Buff, team: boolean, held: number, n: number | undefined, add: (n: number) => number): number {
  attribute(buff);
  if (buff.teamOnly && !team) throw new Error(`${buff.name}: its FormationPolicy hands it to the team`);
  if (!buff.admits()) return held;
  const out = add(n ?? buff.stacksFor(held));
  buff.granted();
  return out;
}

export function applyCurrent(buff: Buff, n?: number): number {
  const slot = ctx.slot!;
  return grant(buff, false, slot.stacksOf(buff), n, (k) => slot.addStack(buff, k));
}

export function setStacksSelf(buff: Buff, n: number): number {
  attribute(buff);
  return ctx.slot!.setStacks(buff, n);
}
export function removeStack(buff: Buff, n = 1): number { return ctx.slot!.removeStack(buff, n); }
export function revokeCurrent(buff: Buff): void { ctx.slot!.revoke(buff); }
/** Push a held buff's own expiry `frames` later — "extends its duration by Ns". */
export function extendCurrent(buff: Buff, frames: number): void {
  noteMutation(buff.engineId, 9e6 + frames);
  ctx.slot!.stacks.extend(buff, frames);
}
/** The Gear whose hook is running right now — what `lostOnSwap()` below revokes; nothing inside a
 *  kit needs it, since a hook already knows which gear it belongs to. */
export function currentGear(): Gear { return ctx.buff!; }
/** Shortcut for a buff whose own kit text says "lost on swap" — revokes itself on the action that
 *  takes its holder off the field (`Action.swapOut`: an Outro or a SWAP).
 *  Call it from `updateBuffs()` if it should stop contributing before that same action's own
 *  stats apply, or from `convertStats()` if it should still pay out on it first — same choice as any
 *  other revoke, just this one condition spelled out once instead of copied at every call site. */
export function lostOnSwap(): void {
  if (ctx.act!.swapOut) revokeCurrent(currentGear() as Buff);
}
/** Whether the acting resonator is `name` — for an echo whose cast or bonus is a named wearer's own. */
export function wears(name: string): boolean {
  return ctx.slot!.resonator?.name === name;
}
/** Run `fn` with its stats sourced to `gear` rather than to the Gear whose hook is running — for
 *  a value a status contributes on another Gear's behalf, where the source that reads is the one
 *  the number came off (a Negative Status ladder's own rung, "Electro Flare - 13 Stacks", rather
 *  than the status entry itself; see status.ts). Only the attribution moves: what `fn` grants,
 *  spends and reads is the caller's as it always was.
 *
 *  The running gear's frozen stack count does not follow it, since it counts the *caller* and
 *  means nothing on the gear the value is now filed under — left in place, a rung named for the
 *  stacks it stands for would read its own name plus the status's live count ("Fusion Burst - 13
 *  Stacks x2"). Inside `fn`, `frozenStacks()` falls back to the new gear's own held count. */
export function asSource<T>(gear: Gear, fn: () => T): T {
  const prev = ctx.buff, prevStacks = ctx.stacks;
  ctx.buff = gear;
  ctx.stacks = -1;
  try { return fn(); } finally { ctx.buff = prev; ctx.stacks = prevStacks; }
}
/** Run `fn` as whoever is *acting* rather than as the Gear's own holder — for the one hook where
 *  those differ, `updateGlobal` on locally-held gear (see evaluate.ts), and a contribution that
 *  belongs to the cast being evaluated rather than to the resonator whose kit grants it. A stat is
 *  the case that needs it: `addStat()` writes onto the current slot, so a node paying into
 *  everyone's hits (Aemeath's fixed Fusion Burst crit, which every burst near the active resonator
 *  reads) would otherwise bank it all on its own holder and reach none of them. */
export function asActor<T>(fn: () => T): T {
  const prev = ctx.slot;
  ctx.slot = ctx.state!.slot;
  try { return fn(); } finally { ctx.slot = prev; }
}
// team-wide — one shared copy, ticks on every slot's own turn regardless of who's acting

export function stacksOfTeam(gear: Gear): number { return ctx.state!.stacksOfGlobal(gear); }
export function applyTeam(buff: Buff, n?: number): number {
  const state = ctx.state!;
  return grant(buff, true, state.stacksOfGlobal(buff), n, (k) => state.addStackGlobal(buff, k));
}
export function removeStackTeam(buff: Buff, n = 1): number { return ctx.state!.removeStackGlobal(buff, n); }
/** How many frames a held team buff has left — 0 where it is untimed or nobody holds it. For a
 *  buff granted inside another's window that has to run out with it (xuanling.ts's Tonal Switch). */
export function leftOnTeam(buff: Buff): number {
  return ctx.state!.globalStacks.left(buff);
}
export function revokeTeam(buff: Buff): void { ctx.state!.revokeGlobal(buff); }
// placed on the enemy rather than any resonator — same "ticks on every slot's own turn" shape as
// the Team functions above, kept as its own pool so the report can tell the two apart (see
// State.enemyStacks)

export function stacksOfEnemy(gear: Gear): number { return ctx.state!.stacksOfEnemy(gear); }
export function applyEnemy(debuff: Debuff, n?: number): number {
  const state = ctx.state!;
  return grant(debuff, false, state.stacksOfEnemy(debuff), n, (k) => state.addStackEnemy(debuff, k));
}
export function removeStackEnemy(debuff: Debuff, n = 1): number { return ctx.state!.removeStackEnemy(debuff, n); }
/** Spend stacks off the target *and say so*: `removeStackEnemy()` plus the record `consumed()` /
 *  `consumedByMe()` read (see runtime.ts's `consumed`). Any kit whose text is "consumes N stacks of X" should
 *  reach for this rather than the plain remove, so a teammate's "when you consume" passive can see
 *  it — nothing else in the engine ever notices a stack leaving the target.
 *
 *  Logs what actually left, not what was asked for: spending ten off a target holding four records
 *  four. Returns the target's new count, same as `removeStackEnemy()`. */
export function consume(debuff: Debuff, n = 1): number {
  const before = ctx.state!.stacksOfEnemy(debuff);
  const after = ctx.state!.removeStackEnemy(debuff, n);
  if (!ctx.dryRun) recordConsumed(debuff, before - after);
  return after;
}
export function revokeEnemy(debuff: Debuff): void { ctx.state!.revokeEnemy(debuff); }
/** Raise an enemy debuff's cap for the rest of the fight: its effective max becomes its own
 *  declared maxStacks plus every increase granted. Works before the debuff is ever applied, so a
 *  kit can call it from combatStart(). Deduplicated by whichever Gear is running — one gear only
 *  ever raises a given debuff's cap once, so an "on hit, not stackable" raise can just be called
 *  on every hit (see `State.enemyMaxSources`). */
export function maxStackIncrease(debuff: Debuff, n = 1): void {
  ctx.state!.increaseMaxEnemy(debuff, n, ctx.buff?.name ?? ctx.slot!.name);
}
/** Grant/spend a Buff on one specific resonator's own local frozenStacks, regardless of whose turn it
 *  is — for a kit that reacts to the whole team but pays out onto one specific member (Jingran's
 *  Trace the Vestige, feeding his own Ghost Shroud off anyone's shield). Resolved via
 *  `State.memberOf()`, so it throws rather than silently no-opping if that resonator isn't
 *  actually on this team. */
export function addBuff(resonator: Resonator, buff: Buff, n?: number): number {
  const member = ctx.state!.memberOf(resonator);
  return grant(buff, false, member.stacksOf(buff), n, (k) => member.addStack(buff, k));
}
export function removeBuff(resonator: Resonator, buff: Buff, n = 1): number {
  return ctx.state!.memberOf(resonator).removeStack(buff, n);
}
export function revokeBuff(resonator: Resonator, buff: Buff): void {
  ctx.state!.memberOf(resonator).revoke(buff);
}
/** Grant to every slot except the one currently acting. */
export function applyOthers(buff: Buff, n?: number): void {
  for (const s of ctx.state!.slots) {
    if (s !== ctx.slot) grant(buff, false, s.stacksOf(buff), n, (k) => s.addStack(buff, k));
  }
}
