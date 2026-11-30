/** `evaluate()`: one action through its phases — cast, hit and end hooks, stats, damage and the gauges it banks. */
import { setPhaseMask, clearHookLog, actionHook, capCounts, capHooks, capList, capture, CAST_PHASES, END_PHASES, hasConversions, HIT_PHASES, logPhase, ON_HIT_PHASES, phaseMask, runGlobals, runPhase } from "./phases.js";
import { clearPrimaryAvg, anyNonZero, avgOf, cachedBase, dryVariants, primaryAvg, scorePart, scoreWithAfter } from "./variants.js";
import { Stat, Cast, DESPAWN_TIME, Position, POSITION_NAME, Input } from "../def/stats.js";
import { Timing, splitStop, DELAYS } from "../def/actiondef.js";
import type { EnemyStat } from "../def/stats.js";
import type { Action } from "../def/action.js";
import { swapInPress } from "../play/inputs.js";
import type { ActionField } from "../def/field.js";
import { bank, UNIT_FORTE, erWindow, NO_CAPS } from "../state/gauges.js";
import { ctx, pendingQueue, tagWordOf, replay, READ_APPLY, READ_CONVERT, applied as appliedRecord, hookReads, noteBackground } from "../state/runtime.js";
import { PHASE_COUNT } from "../def/gear.js";
import type { Gear } from "../def/gear.js";
import type { TeamMember } from "../state/member.js";
import { insertByDue, timedEntry } from "../state/timed.js";
import type { Timed } from "../state/timed.js";
import { ZERO_STATS, statRow, SUBTYPE_AMP_INDEX, SUBTYPE_CRIT_RATE_INDEX, SUBTYPE_CRIT_DMG_INDEX, SUBTYPE_TOTAL_DMG_INDEX, SUBTYPE_DAMAGE_TAKEN_INDEX } from "../state/row.js";
import type { StatRow } from "../state/row.js";
import { EMPTY_HELD, EMPTY_FORTE, EMPTY_FIELDS, enemyDef, enemyRes } from "../state/state.js";
import type { State, HeldBuff } from "../state/state.js";
import { casting } from "../hooks/reads.js";
import { foldStat } from "./damage.js";
import type { Result, ResolvedSnapshot } from "./result.js";

/** Evaluate one action on `state`'s active slot — a whole press, or one part of a press whose hits
 *  are queued (`Action.half`). The cast: an Intro adopts whatever's queued for it, then every held
 *  Gear's updateGlobal() (every slot's own gear, see `runGlobals`), then updateBuffs(). Each hit, at
 *  its own frame: on the first, updateDebuffs() and hitGlobal(); on every one, eachHit(), the grants
 *  its inflictions trigger, applyStats(), convertStats(), lateConvertStats(), and the onHit grants
 *  once it has banked. The end (`closePress`): afterAction(). An Outro's cast advances the active
 *  slot afterward.
 *
 *  The action itself is a Gear too, and its own hook for a phase runs first in that phase, ahead
 *  of every held Gear's (see `actionHook`) — so a cast's own effect is in place before anything
 *  reacting to it looks. */
export function evaluate(state: State, action: Action, triggered = false, source: HeldBuff | null = null): Result {
  if (action.timing === Timing.Resolver)
    throw new Error(`${action.name}: a resolver is never cast — it stands for the press it gives`);
  // always whoever is on field. A Negative Status's own damage used to be diverted onto a
  // resonator-less slot of its own, which meant no attacker's gear reached it and the one
  // amplification a dot row does read (`Subtype`-scoped, see damage.ts) could only ever be granted
  // team-wide. It now resolves on the acting slot exactly the way a Tune Break does — their stats,
  // their `Subtype` amplification — and, unlike a break, reports in their damage column too: the
  // status is theirs. It is still not their *action*: it is an ordinary active cast all the same,
  // exactly like a Tune Break — the resonator really is on field for it — so no "lost on swap"
  // buff mistakes it for its holder leaving. What separates it from a real press is
  // `triggeredAction()`, which a passive counting those tests instead.
  const slot = state.slot;
  ctx.state = state;
  ctx.slot = slot;
  ctx.rowSlot = slot;
  ctx.act = action;
  // each part of a split press runs its own side, and a whole press all — a hit's hooks on a hit
  // alone: a press with no bullet has its cast and nothing else
  const half = action.half;
  const castSide = half === null || half === "cast", hitSide = (half === null || half === "hit") &&
    action.bullets.length > 0;
  // a bullet dealing nothing (an event's marker) runs its own hooks but sets off no onHit
  const lands = hitSide && action.mv > 0;
  setPhaseMask((castSide ? CAST_PHASES : 0) | (hitSide ? HIT_PHASES : 0) | (lands ? ON_HIT_PHASES : 0) |
    (half === null ? END_PHASES : 0));
  if (castSide) ctx.pressCut = false;
  if (half === null) ctx.pressWatched = false;
  const cap = slot.resonator?.caps ?? NO_CAPS;
  // the press's own `valid`, read as it was pressed (`checkPress()`)
  const invalid = castSide && pressInvalid;
  const swapIn = castSide && pressSwapIn;
  pressInvalid = pressSwapIn = false;
  const realStart = state.real;
  let charged = action.cost();
  // a wait on the game timer plays the real frames that take, held on by any time stop landing
  // inside it (`State.freeze()`); any other press the field moves on to ends one
  if (castSide && action.gameWait) {
    state.waitUntil = state.frame + action.animFrames;
    const len = state.realOf(state.waitUntil) - realStart;
    charged = { action: len, timestop: 0, global: 0, total: len };
  } else if (castSide && !triggered && state.real >= state.playsTo) state.waitUntil = 0;
  // the press's game frames: its real ones less what its own time stop, or one still standing, froze
  ctx.actFrames = charged.action + charged.global - Math.min(charged.action + charged.global, Math.max(action.timestop,
    state.frozenAhead()));
  const active = ctx.tracing && state.slot === state.slots[state.onField];
  ctx.triggered = triggered;
  ctx.tagWord = tagWordOf(action);
  // every action starts on its own type; a held Gear reassigns it from updateDebuffs() below, and
  // `typeOverride()` rebuilds `ctx.tagWord` when one does
  ctx.overrideType = null; ctx.overrideSubtype = null; ctx.droppedCast = null;
  // what this action grants and spends is recorded under this stamp (see runtime.ts's `applied`)
  ctx.actionStamp++;
  // whatever ran out by now goes first of all, so no phase below ever visits it — a buff running
  // out on this very frame still standing for a hit landing on it, gone for a press cast on it
  state.expireBuffs(state.frame, action.half !== "hit");
  const frameStart = state.frame;
  // Replaced rather than cleared/copied: the snapshot below keeps whichever array this action built,
  // so handing it a fresh one here is what makes that snapshot immutable at zero copying cost (the
  // old code cleared these and then cloned `totals` at the end, paying an O(entries) copy per
  // action for the same guarantee).
  // ...untraced, nothing keeps the array past this action, so it is cleared in place instead
  if (ctx.tracing) slot.effective = statRow();
  else slot.effective.set(ZERO_STATS);
  ctx.wrote = 0;
  // What each gauge held coming into this action. The report needs it to tell a row that
  // moved a gauge from one that merely reports the same balance again, and it cannot be
  // inferred from the traced deltas: a kit that sets a gauge outright (`setForteN`) moves it
  // with no delta to trace. Captured here, ahead of every phase, since updateBuffs can already
  // have set one by the time the declared deltas bank. Trace-only, same as `forte` below.
  const forteBefore: [number, number, number, number, number] = ctx.tracing ? [...slot.forte] : EMPTY_FORTE;
  // and the same for the three running totals, for the same reason
  let energyBefore = slot.shownEr >= 0 ? slot.shownEnergy : slot.energy, concertoBefore = slot.concerto;
  const offtuneBefore = state.offtune;
  if (ctx.tracing) { slot.entries = []; slot.totals = new Map(); }
  // a press of this member's own (their Outro too; a hit landing joins its press's, and a follow-up or
  // a Tune Break is nobody's) carries what moved their bars outside any row since: its before is the
  // bars ahead of that
  const ownPress = !triggered || action.cast === Cast.Outro;
  const carried = ctx.tracing && ownPress && action.half !== "hit" && action.cast !== Cast.TuneBreak &&
    slot.background.length ? slot.background.splice(0) : null;
  // ...and a row ahead of that press reads its bars without them, before and after alike
  const lag = ctx.tracing && (carried ?? slot.background).length ? [0, 0, 0, 0, 0, 0, 0] : null;
  if (lag) {
    for (const c of carried ?? slot.background) for (let i = 0; i < 7; i++) lag[i] = lag[i]! + c.gains[i]!;
    energyBefore -= lag[0]!;
    concertoBefore -= lag[1]!;
    for (let i = 0; i < 5; i++) forteBefore[i] = forteBefore[i]! - lag[2 + i]!;
  }
  const behind = lag && !carried ? lag : null;

  if (castSide && casting(Cast.Intro)) adoptHandoff(state, slot, action);

  // A phase's own roster and stack counts are captured before it runs (see `capture()`), so
  // nothing a gear does mid-phase shifts the ground under whatever this engine iterates to next.
  //
  // The cast: updateGlobal() first, for every slot's own held gear — not just the acting slot's —
  // plus global and enemy gear, whoever is casting. That's what lets a kit react to "any team
  // member's cast" through gear held locally (a self buff) instead of making it team-wide just to
  // be reachable. For a locally-held gear `ctx.slot` is switched to *its own holder* for the call,
  // so `revoke()`/`applySelf()`/`stacksOf()` inside it resolve against whoever holds it; global and
  // enemy gear keep `ctx.slot` on the actor. Then updateBuffs() over what that left.
  const gain = ctx.gain;
  for (let i = 0; i < gain.length; i++) gain[i] = 0;
  ctx.inCast = false;
  ctx.inHit = false;
  ctx.hit = null;
  if (ctx.tracing) ctx.adds = [];
  if (castSide) {
    ctx.inCast = true;
    actionHook(action.updateGlobalFn, 1);
    runGlobals(state, slot, false);
    capture(slot, state);
    actionHook(action.updateBuffsFn, 1);
    runPhase(1, true);
    ctx.inCast = false;
  }
  // a press with no written cut is let go where the engine solves it: its length is set once its cast has run and
  // banked (below), so the solve reads its buffs and bars as the cast leaves them
  const drive = castSide && !hitSide ? ctx.driveCut : null;
  ctx.driveCut = null;
  let { realLen, timestopBanked, frames } = drive ? NO_LENGTH : pressLength(state, action, charged, realStart,
    castSide);

  // Every hit: the action's own updateDebuffs() and the hit's, every held Gear's, then the same for
  // hitGlobal(), then the grants its inflictions trigger
  if (hitSide) {
    // the bullet stays current through the hit's stat phases and its onHit, its gains added ahead of those
    ctx.hit = action.lastBullet;
    ctx.inHit = true;
    capture(slot, state);
    actionHook(action.updateDebuffsFn, 0);
    actionHook(ctx.hit!.updateDebuffs, 0);
    runPhase(0, true);
    actionHook(action.hitGlobalFn, 0);
    actionHook(ctx.hit!.hitGlobal, 0);
    runGlobals(state, slot, true);
    capture(slot, state);
    runPhase(7, true);
    ctx.inHit = false;
  }

  // ...then applyStats()/convertStats() pay out over what's held *now*, not what was held a
  // moment ago: a buff updateBuffs() just granted pays into this same action, and one it just
  // revoked pays nothing. Captured again at post-update counts, so a buff that gained or spent
  // stacks reports the count it actually ended on to its own applyStats() — and this one capture
  // serves every stat phase from here down, none of which may change what is held.
  capture(slot, state);
  // The popover's own roster: what applyStats()/convertStats() pay out over *is* this action's
  // finalized buff set. Counts come along, since a hookless Gear is in no phase list and so in no
  // `frozen` below.
  const heldPools = ctx.tracing ? heldPoolsOf(state, slot) : null;
  // Every held Gear's constantStats first, ahead of any applyStats. Traced, they run like any
  // other phase so the report gets its per-entry sources; untraced, the slot's cached sum for
  // this action's tag word lands in one pass — built by running them just once (see `constBase`).
  // ...and what the acting member's main-stat variants (if any) start from: everything the phases
  // so far contributed, before the real build's constant base goes in
  // (all zeroes when the grant phases wrote no stat, the usual case — then `ZERO_STATS` itself,
  // read-only, and the base below is copied in rather than added onto zeroes)
  let pre: StatRow | null = null, constRow: StatRow | null = null;
  let anyDry = false;
  // stats pay into hits alone: a bare cast deals nothing, its row reads its hits' stats, and what
  // it banks (`castEnergy`, `castOfftune`, a cast hook's gain) is flat
  const statless = !hitSide;
  if (!statless && !ctx.tracing && slot.variants.length !== 0) {
    if (ctx.wrote === 0) pre = ZERO_STATS;
    else {
      pre = slot.pre;
      pre.set(slot.effective);
    }
  }
  // the stat phases change nothing in the fight, so a variant's dry re-run needs no snapshot of it —
  // only an afterAction (a whole press's) can, and that takes its own below
  let replay2 = 0, applyMoved = false, post2 = slot.post2;
  if (!statless) {
    if (ctx.tracing) runPhase(6, true);
    else {
      // ...and the variants' own bases alongside it: they are the same sum with one main stat
      // swapped, so whatever stales one stales the other. Load-bearing the moment anything that
      // comes and goes declares `constantStats` — without it a variant is scored against a base
      // built before the buff landed, and the search picks a main stat on numbers that never
      // happened.
      if (slot.constBaseVersion !== ctx.constVersion) {
        slot.constBase.clear();
        slot.variantAt.clear();
        slot.constBaseVersion = ctx.constVersion;
        slot.lastBaseTag = -1;
        slot.lastAtTag = -1;
      }
      // hits run in stretches of one tag word, so the last one's base is kept beside the map
      let base = slot.lastBaseTag === ctx.tagWord ? slot.lastBase! : slot.constBase.get(ctx.tagWord);
      if (base === undefined) slot.constBase.set(ctx.tagWord, base = cachedBase(slot, null));
      slot.lastBaseTag = ctx.tagWord;
      slot.lastBase = base;
      constRow = base;
      const effective = slot.effective;
      if (ctx.wrote === 0) effective.set(base);
      else for (let i = 0; i < effective.length; i++) effective[i] = effective[i]! + base[i]!;
    }
    // The stat phases are journaled while variants are in play (see `replay`/`reads`): a variant
    // whose main-stat piece moves no index a phase read would have run that phase's hooks down the
    // very same path, so the journaled writes stand for it (bit-identical, same order) and nothing
    // is re-run. Only a variant that moves an index a hook actually read runs the conversions again.
    ctx.mutHash = 0;
    ctx.recording = pre !== null;
    ctx.readStamp++;
    ctx.readPhase = READ_APPLY;
    replay.length = 0;
    actionHook(action.applyStatsFn, 2);
    runPhase(2, true);
    // the applyStats journal alone, and whether the phase moved anything, for a variant that must
    // still re-run the conversions: a replayed applyStats can stand in only if it moved nothing,
    // since its dry run starts from the fight as it stood before it
    replay2 = replay.length;
    applyMoved = ctx.mutHash !== 0;
    // ...and the real build's row as applyStats left it, the same variant's own starting point — the
    // finished row itself where no conversion follows
    if (pre !== null && hasConversions(action)) post2.set(slot.effective);
    else post2 = slot.effective;
    ctx.readPhase = READ_CONVERT;
    if (pre !== null) {
      clearHookLog();
      hookReads.length = 0;
      logPhase(action.convertStatsFn, 3);
      logPhase(action.lateConvertStatsFn, 4);
    } else {
      actionHook(action.convertStatsFn, 3);
      runPhase(3, true);
      // ...and one phase later again, for a conversion that reads what another gear's convertStats()
      // just granted (see GearDef.lateConvertStats).
      actionHook(action.lateConvertStatsFn, 4);
      runPhase(4, true);
    }
    ctx.recording = false;
    ctx.dryRun = false;
  }

  // A variant's row differs from the real build's only where its main-stat piece differs from the
  // held one (`variantDiff`): it is the real build's row copied, with those indices recomputed
  // from the same operands in the same order — the variant's own base, then the journaled writes
  // to them. Pure through here, that happens after afterAction below, off the finished row. An
  // impure variant runs the conversion phases again now, dry, on the same captured roster — the
  // stat phases change nothing, so every hook reads exactly what it read in the real build, live
  // reads included. A variant whose resource stats would bank differently, or whose afterAction
  // would change the fight differently, is marked unsafe: its fight would not have been this fight.
  if (pre !== null) anyDry = dryVariants(slot, action, pre, post2, replay2, applyMoved);
  // What belongs in the resonator popover is what's held while applyStats()/convertStats() run —
  // `heldPools` above. Buffs only: everything this
  // member `equip()`-ped is gear (see TeamMember.equipped), and the loadout popover on their own
  // name already names all of it. Globals need no such filter — equip() only ever writes to a
  // slot, so nothing equipped can reach globalStacks.
  //
  // Names are generated only now, after applyStats()/convertStats() have both run — a display() reading a
  // stat one of them just contributed (Jingran's HP-based step counts) needs the final number.
  // The *roster* named is `heldPools`, taken before those hooks ran (see above); only the naming
  // happens here. `currentHeldStacks` is still the same frozen map applyStats()/convertStats() just used
  // (not re-frozen here), so a buff's own stack-count display reports the count it held at that point.
  // Trace-only: every one of these is a `Gear.toString()`,
  // and nothing but the detail page's own resonator popover ever reads them (see `ctx.tracing`).
  let heldLocal: HeldBuff[] = EMPTY_HELD, heldGlobal: HeldBuff[] = EMPTY_HELD, heldEnemy: HeldBuff[] = EMPTY_HELD;
  if (ctx.tracing) {
    // the counts applyStats()/convertStats() just ran with, so a stack-count display still reports what it
    // actually held then rather than whatever a live re-read would show now
    // walked through the phase lists rather than `list` itself, since a dropped Gear stays in
    // `list` (see Pool)
    [heldLocal, heldGlobal, heldEnemy] = heldRosters(state, slot, heldPools!);
  }
  ctx.stacks = -1;
  ctx.buff = null;

  // which fields this action put out — read off the same grant record `applied()` answers from,
  // so every path counts (a team grant, a mark on the enemy, an outro handoff adopted at an Intro)
  let opensFields: ActionField[] = EMPTY_FIELDS;
  if (ctx.tracing) {
    const { gears, length } = appliedRecord.list();
    for (let i = 0; i < length; i++) {
      const gear = gears[i]!;
      if (!gear.field) continue;
      if (opensFields === EMPTY_FIELDS) opensFields = [];
      opensFields.push(gear.field);
    }
  }

  // Handed straight to the snapshot rather than cloned: this action's own map was created fresh at
  // the top of this call and the next `evaluate()` on this slot replaces it rather than clearing
  // it, so nothing can write to it again — the same immutability the old clone bought, without the
  // copy. Every scope matching this action is already folded in (see `pushStat`), so reading a
  // stat is one lookup rather than a re-sum across three freshly-built key strings.
  const effective = slot.effective;

  // bank what this part declares of its own (its cast's `castX`, its bullet's) plus whatever its
  // hooks added (`addGain()`), each part with its own: no kit ever touches these directly. Every bar
  // banks the one way (gauges.ts's `bank`): past its cap freely, a spend (an Outro's -100 Concerto,
  // a Liberation's whole Energy bar, a forte drain, the Tune Break's off-tune) from the cap rather
  // than the overrun, and a gain on a bar a spend left below empty from 0.
  const own = action.banks;
  // Energy: the hits' own through the Hit Energy Multiplier and ER; half of it, the multiplier in but
  // not the giver's ER, handed to every other member through their own constant ER (an off-field
  // member's stats are not read per hit). The cast's (`castEnergy`) and a hook's are flat, unshared
  const hitEnergy = own[0]! - action.castEnergy;
  const baseEnergy = hitEnergy > 0 ? hitEnergy * (1 + effective[Stat.HitEnergyMult]! / 100) : hitEnergy;
  const flatEnergy = action.castEnergy + gain[0]!;
  const er = effective[Stat.ER]!;
  slot.energy = bank(slot.energy, (baseEnergy > 0 ? baseEnergy * er / 100 : baseEnergy) + flatEnergy, cap[0]!);
  // the Energy column's own bar: the same gains with the constant ER swapped for the requirement
  if (slot.shownEr >= 0) {
    slot.shownEnergy = bank(slot.shownEnergy, (baseEnergy > 0 ? baseEnergy * (er - slot.constEr + slot.shownEr) / 100
      : baseEnergy) + flatEnergy, cap[0]!);
  }
  if (baseEnergy !== 0) {
    for (const other of state.slots) {
      if (other === slot) continue;
      const was = other.shownEr >= 0 ? other.shownEnergy : other.energy;
      other.energy = bank(other.energy, baseEnergy / 2 * other.constEr / 100, other.resonator?.maxEnergy ?? 0);
      if (other.shownEr >= 0) other.shownEnergy = bank(other.shownEnergy, baseEnergy / 2 * other.shownEr / 100,
        other.resonator?.maxEnergy ?? 0);
      if (ctx.tracing) noteBackground(other, [(other.shownEr >= 0 ? other.shownEnergy : other.energy) - was, 0, 0, 0, 0,
        0, 0], action.name, slot.name, "shared");
      other.erA += baseEnergy / 2;
      other.erGot[slot.index] = (other.erGot[slot.index] ?? 0) + baseEnergy / 2;
    }
  }
  erWindow(slot, baseEnergy > 0 ? baseEnergy : 0, baseEnergy > 0 ? baseEnergy * (er - slot.constEr) / 100 : baseEnergy,
    flatEnergy);
  // A Unison outro declares no Concerto spend (resonators/unison.ts), so it leaves the bar as it stands
  slot.concerto = bank(slot.concerto, own[1]! + gain[1]!, cap[1]!);
  // Off-Tune Buildup Rate and its multiplier scale what an action *builds*, never what lands on the
  // bar directly: direct off-tune (Denia's half-bar surge) is already the amount the bar moves, so it
  // goes on untouched, and a declared negative comes off in full. The cast's own (`castOfftune`, a
  // Tune Break's drain) runs no stat, so it lands as direct does.
  const declared = own[7]! - action.castOfftune + gain[7]!;
  const built = declared < 0 ? declared
    : declared * (1 + effective[Stat.OfftuneMult]! / 100) * (effective[Stat.OfftuneBuildup]! / 100);
  state.offtune = bank(state.offtune, built + action.castOfftune + gain[8]!, state.enemy.resonator?.maxOfftune ?? 0);
  // whichever forte gauges this action declares a delta on — a kit assigns its own meaning onto
  // whichever slot fits (Jingran's Qi is forte1, his Mingfire is forte2) — plus whatever a hook
  // added (`addGain()`: Jingran's Fire of Life refunding Qi off its own Mingfire spend). A
  // `resetForteN` cast (rotation.ts's own ActionDef) empties the gauge ahead of its own delta.
  const forte = slot.forte;
  for (let i = 0; i < 5; i++) forte[i] = bank(action.resetForte[i] ? 0 : forte[i]!, own[2 + i]! + gain[2 + i]!,
    cap[2 + i]!);
  if (drive) {
    const solved = drive();
    if (solved >= 0) {
      ctx.holdCut = solved;
      charged = action.holdCost(solved);
    }
    ({ realLen, timestopBanked, frames } = pressLength(state, action, charged, realStart, castSide));
  }

  // the hit is dealt and banked: its onHit grants, which pay from the next hit on
  if (lands) {
    capture(slot, state);
    actionHook(action.onHitFn, 8);
    runPhase(8, true);
    ctx.buff = null;
  }

  // Everything this action banks is now banked, so afterAction() is the one phase that can read a
  // gauge as the action actually leaves it — and the last chance to spend one back down before the
  // snapshot below reports it. Same frozen roster the stat phases just ran on.
  //
  // The variants' own afterAction runs first, dry, so each sees the roster and gauges exactly as
  // the real build's is about to — and each variant's damage is read here, off its own totals.
  // The real build's afterAction runs first, journaled, from the banked fight. A variant still pure
  // through it is the finished row with its own indices recomputed over the whole journal; any
  // other re-runs afterAction dry from the banked fight, on the row as afterAction found it — one
  // it already re-ran the conversions into, or the real build's with its indices recomputed — and
  // the real build's own result is put back after.
  let variantAvg: number[] | null = null;
  clearPrimaryAvg();
  if (pre !== null && (phaseMask & END_PHASES) === 0) variantAvg = scorePart(slot, action, effective, pre, constRow,
    anyDry);
  else if (pre !== null) variantAvg = scoreWithAfter(state, slot, action, effective, pre, constRow, anyDry);
  else {
    ctx.mutHash = 0;
    actionHook(action.afterActionFn, 5);
    runPhase(5, false);
    ctx.buff = null;
  }
  // the rest of the press is `run()`'s to walk, landing whatever hit falls due inside it
  if (realStart + realLen > state.playsTo) state.playsTo = realStart + realLen;
  const mv = (action.mv + effective[Stat.AddMv]!) * (1 + effective[Stat.MulMv]! / 100);
  // the variants' scoring already worked out the real build's own, off this very row
  const avg = Number.isNaN(primaryAvg) ? avgOf(action, effective) : primaryAvg;
  // `group`/`groupEnd`/`groupSpill`/`queued` are stamped by run() the moment this returns — nothing
  // mid-action reads them, unlike `triggered`, so none has to be threaded through this call
  const result: Result = {
    action, member: slot.name, slot: action.slot ?? slot.name, triggered, source,
    group: null, groupEnd: false, groupSpill: null, queued: false, cutAt: -1, nextInput: Input.Background, timing: null,
      timedFrame: 0, mv, avg, variantAvg, starts: frameStart,
    gain: anyNonZero(gain) ? gain.slice() : null,
    // the last hit is in at its own frame, not at the press's end or after the delay a cut costs
    realStarts: realStart,
    ends: realStart + (half === "cast" ? (action.formOf ?? action).lastHitDelay() : 0),
    // filled in by the first hit landing (`landHit()`); present from the start so every row is one shape
    hitAt: undefined,
    pending: undefined,
  };
  // each hook gain this part banked is stamped with its frame (the report's frame column)
  if (ctx.tracing) for (const a of ctx.adds) a.at ??= frameStart;
  const snapshot: ResolvedSnapshot | null = !ctx.tracing ? null : {
    ...result,
    atk: foldStat(effective, Stat.BaseAtk, Stat.BonusAtk, Stat.FlatAtk),
    hp: foldStat(effective, Stat.BaseHp, Stat.BonusHp, Stat.FlatHp),
    def: foldStat(effective, Stat.BaseDef, Stat.BonusDef, Stat.FlatDef),
    type: ctx.overrideType ?? action.lastBullet?.type ?? null,   // the effective type — see ResolvedSnapshot.type
    stat: statReader(effective), stats: effective,
    amp: effective[Stat.Amp]!,
    subtypeAmp: effective[SUBTYPE_AMP_INDEX]!,
    subtypeCritRate: effective[SUBTYPE_CRIT_RATE_INDEX]!,
    subtypeCritDmg: effective[SUBTYPE_CRIT_DMG_INDEX]!,
    subtypeTotalDmg: effective[SUBTYPE_TOTAL_DMG_INDEX]!,
    subtypeDamageTaken: effective[SUBTYPE_DAMAGE_TAKEN_INDEX]!,
    dmgBonus: effective[Stat.DmgBonus]!,
    enemyRes: enemyRes(),
    enemyDef: enemyDef(),
    entries: slot.entries,
    adds: carried ? [...carried, ...ctx.adds] : ctx.adds,
    forte: behind ? slot.forte.map((v, i) => v - behind[2 + i]!) as [number, number, number, number, number]
      : [...slot.forte],
    forteBefore,
    maxForte: slot.resonator?.maxForte ?? EMPTY_FORTE,
    forteScale: slot.resonator?.forteScale ?? UNIT_FORTE,
    energy: (slot.shownEr >= 0 ? slot.shownEnergy : slot.energy) - (behind?.[0] ?? 0),
      concerto: slot.concerto - (behind?.[1] ?? 0), offtune: state.offtune,
    energyBefore, concertoBefore, offtuneBefore,
    seq: ++traceSeq,
    invalid, swapIn,
    delays: DELAYS,
    frame: frameStart, frames, active, timestopBanked,
    heldLocal, heldGlobal, heldEnemy,
    opensFields,
  };

  if (castSide && casting(Cast.Outro)) {
    const n = state.slots.length;
    state.active = (state.active + state.outroDir + n) % n;
  }
  ctx.hit = null;
  ctx.rowSlot = null;
  return snapshot ?? result;
}

/** A press's real frames as `charged` charges them: its time stop frozen from its own start frame (what outlasts the
 *  animation stacked behind it all) and its motion stop holding every inactive resonator — `ctx.actFrames` its game
 *  ones. */
function pressLength(state: State, action: Action, charged: ReturnType<Action["cost"]>, realStart: number,
    castSide: boolean): { realLen: number; timestopBanked: number; frames: number } {
  const realLen = charged.action + charged.global;
  const stop = splitStop(action.timestopFrom, action.timestop, charged.action, realLen);
  if (castSide && stop.own + stop.banked) state.freeze(realStart + action.timestopFrom, stop.own, stop.banked);
  const frozenIn = Math.min(realLen, state.frozenWithin(realStart, realStart + realLen));
  const timestopBanked = Math.max(0, frozenIn - charged.timestop);
  ctx.actFrames = realLen - frozenIn;
  ctx.actReal = realLen;
  // its motion stop holds every inactive resonator's animations and clocks from its cast the same way, pushing their
  // queued hits back (`shiftOffField()`)
  const hold = splitStop(action.motionStopFrom, action.motionStop, charged.action, realLen);
  ctx.offFieldFrom = realStart + action.motionStopFrom;
  ctx.offFieldShift = castSide && hold.own + hold.banked ? state.holdOffField(ctx.offFieldFrom, hold.own, hold.banked)
    : 0;
  return { realLen, timestopBanked, frames: ctx.actFrames };
}
const NO_LENGTH = { realLen: 0, timestopBanked: 0, frames: 0 };

/** An Intro's cast: what an outro handed over lands, the Outro's own buffs on its QTE frame (their
 *  durations starting there), and whatever waited on this Intro right behind it (`queueOnIntro()`). */
function adoptHandoff(state: State, slot: TeamMember, action: Action): void {
  for (const gear of state.outroQueue.splice(0)) slot.addStack(gear, 1);
  const intro = action.formOf ?? action, qte = intro.qteFrames;
  if (!qte) for (const gear of state.qteQueue.splice(0)) slot.addStack(gear, 1);
  else insertByDue(state.timed, qteLanding(state, slot, state.real + qte));
  pendingQueue.push(...state.introQueue.splice(0));
}

/* The traced-only reads below are functions of their own, never closures inside `evaluate()`/`run()`:
 * a closure there would move every local it captures into a heap context, on every call. */

/** The three pools' live Gear with their counts and time left, for the resonator popover. */
export function heldPoolsOf(state: State, slot: TeamMember): (readonly [Gear, number, number])[][] {
  return [slot.stacks, state.globalStacks, state.enemyStacks].map((pool) => pool.gears()
    .map((g) => [g, pool.get(g) ?? 0, pool.left(g)] as const));
}

/** `press` by the acting member at real frame `at`: an arrival restarts their chain and spawns them, then its
 *  swap-in is checked and its `valid` read — a saved chain it followed spent, a false one warned. */
export function checkPress(state: State, press: Action, at: number): void {
  const slot = state.slot, from = state.lastActor, arriving = from !== slot.index;
  if (arriving) {
    slot.lastPress = slot.lastCast = null;
    if (at - slot.endsAt >= DESPAWN_TIME) slot.position = null;
    // still standing, they keep where they stand; despawned, they come in where the one leaving does (START: grounded)
    if (slot.position === null) slot.position = (from >= 0 && !state.inStart ? state.slots[from]!.position : null) ??
      Position.Grounded;
    state.lastActor = slot.index;
  }
  // an arrival with no Intro opens on its swap-in press, its own chains waived
  let opens = false;
  if (arriving && press.cast !== Cast.Intro) {
    const air = !state.inStart && slot.position === Position.Midair;
    ctx.state = state;
    ctx.slot = slot;
    const want = swapInPress(slot, air ? Position.Midair : Position.Grounded);
    if (!want) throw new Error(
      `${slot.name}: swaps in ${POSITION_NAME[slot.position!]} but none of their actions on Input.SwapIn is valid`);
    // the swap-in press is a copy of the written one on `Input.SwapIn` (`swapIn()`)
    let base: Action = want;
    while (base.formOf) base = base.formOf;
    for (let a: Action | null = press; a && !opens; a = a.formOf) opens = a === want || a === base;
    if (!opens) throw new Error(
      `${slot.name}: swaps in ${POSITION_NAME[slot.position!]} on ${press.name} — a swap-in opens on ${want.name}`);
  }
  // `after()`/`notAfter()` read what the press follows; a swap-in's opening press waives them
  ctx.state = state;
  ctx.slot = slot;
  ctx.validChainFree = opens;
  slot.chainKept = null;
  let ok: boolean;
  try {
    ok = press.available();
  } finally {
    ctx.validChainFree = false;
  }
  pressInvalid = !ok;
  pressSwapIn = opens;
  if (!ok) warnInvalid(state, slot, press);
  // an Intro always places its owner, wherever they came in
  if (press.cast === Cast.Intro && press.endPosition === null)
    throw new Error(`${slot.name}: ${press.name} declares no endPosition — every Intro places its owner`);
}

let traceSeq = 0;
/** Presses already warned cast where their `valid` read false: one line per team, member and press. */
const warned = new Set<string>();
/** Warn that `action` was cast where its `valid` handler read false — once per team. */
function warnInvalid(state: State, slot: TeamMember, action: Action): void {
  const team = state.slots.map((m) => m.name).join(" / ");
  const key = `${team}|${slot.name}|${action.name}`;
  if (warned.has(key)) return;
  warned.add(key);
  const bars = `concerto ${slot.concerto / 100}, forte `
    + `${slot.forte.map((v, i) => v * (slot.resonator?.forteScale[i] ?? 1)).join("/")}`;
  console.warn(`[${team}] ${slot.name}: ${action.name} cast where it isn't valid `
    + `(after ${slot.lastPress?.name ?? "nothing"}, ${bars})`);
}
/** Whether the press `checkPress()` just read was cast where it isn't valid — taken by its row (`evaluate()`). */
let pressInvalid = false;
/** Whether that press was the one an arrival with no Intro opened on — taken by its row too. */
let pressSwapIn = false;

/** The clock entry that lands an Outro's own buffs (`queueQTE`) on the Intro's QTE frame `due`. */
function qteLanding(state: State, slot: TeamMember, due: number): Timed {
  const land = (): void => {
    for (const gear of state.qteQueue.splice(0)) slot.addStack(gear, 1);
  };
  return timedEntry(due, null, state.active, null, undefined, land, undefined, undefined, undefined);
}

/** The popover's three rosters (`heldPools`), named at the counts the stat phases ran with. */
export function heldRosters(state: State, slot: TeamMember, heldPools: (readonly [Gear, number, number])[][],
    frozenCounts = true): [HeldBuff[], HeldBuff[], HeldBuff[]] {
  const frozen = new Map<Gear, number>();
  // a press's end reads the pools as they stand, no phase having run on them
  for (let q = 0; q < (frozenCounts ? 3 : 0); q++) {
    const list = capList[q]!, counts = capCounts[q]!, hooks = capHooks[q]!;
    for (let p = 0; p < PHASE_COUNT; p++) for (const k of hooks[p]!) frozen.set(list[k]!, counts[k]!);
  }
  // Gear with no hook at all is in none of those phase lists and so in no freeze, and falls back
  // to the count captured alongside it in `heldPools` — its own pool's, at the same moment the
  // phases captured theirs — a global or enemy Gear is never in `slot.stacks` to begin with.
  const describe = ([g, n, left]: readonly [Gear, number, number]): HeldBuff => {
    ctx.buff = g;
    ctx.stacks = frozen.get(g) ?? n;
    return { name: g.toString(), source: state.sourceOf.get(g) ?? "", left };
  };
  // nameless gear is engine machinery someone's setup put there, not a buff a kit put up
  // (tunebreak.ts's own watcher), so it belongs in no popover — same exclusion equipped gear gets
  const named = (b: HeldBuff): boolean => b.name !== "";
  return [
    heldPools[0]!.filter(([g]) => !slot.equipped.has(g)).map(describe).filter(named),
    heldPools[1]!.map(describe).filter(named),
    heldPools[2]!.filter(([g]) => !state.enemy.equipped.has(g)).map(describe).filter(named),
  ];
}

const statReader = (row: StatRow) => (k: Stat | EnemyStat): number => row[k]!;

true;

