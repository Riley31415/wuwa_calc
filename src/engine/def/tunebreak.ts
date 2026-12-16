/**
 * The Tune Break: the enemy itself as a dummy resonator, the break, its cooldown, and the two
 * enemy states around it. The engine owns nothing but the off-tune bar as a counter — the rest is
 * here, equipped onto `State.enemy` the way a member's own kit is equipped onto them.
 */
import { Attribute, Cast, EnemyStat, Input, Position, Scaling, Stat, Type, WeaponType } from "./stats.js";
import { Buff, Debuff, Gear } from "./gear.js";
import type { BuffDef } from "./gear.js";
import { Resonator, DEFAULT_PRESSES } from "./resonator.js";
import { applied, currentCast, currentHit, runningAction, currentTeam, isCast, isType, hitting, lastHit, chainAs, nextPresses, currentMember, queue, queueEvent, applyEnemy, revokeEnemy, stacksOfEnemy, consume, addEnemyStat, addStat, getStat, triggeredAction } from "../hooks/context.js";
import type { State } from "../state/state.js";
import { equip } from "../state/setup.js";
import { Action, isPlainDash } from "./action.js";
import { ActionField } from "./field.js";
import { pickInput } from "../play/inputs.js";
import type { ActionDef } from "./actiondef.js";
import { ENEMY_MAX_OFFTUNE } from "../score/damage.js";

/* ---------------------------------------------------------------------------- the enemy */

export { ENEMY_MAX_OFFTUNE };

/** The enemy's own 20% resistance to every attribute, as seven scoped RES Reduce entries of -20 —
 *  so the res column's own trace lists it beside every shred and ignore and foots to the total. */
export const BASE_RESISTANCE = new Gear({
  name: "Base Resistance",
  constantStats: () => {
    for (const attribute of [Attribute.Aero, Attribute.Electro, Attribute.Fusion, Attribute.Glacio, Attribute.Spectro,
        Attribute.Havoc, Attribute.Physical]) {
      addEnemyStat(EnemyStat.ResReduce, -20, attribute);
    }
  },
});

/** Tune Break Cooldown: on the target from the break, and while it stands every off-tune gain is
 *  taken straight back off the bar — for the three seconds after the break. */
export const TUNE_BREAK_COOLDOWN: Debuff = new Debuff({
  name: "Tune Break Cooldown", duration: 60 * 3,
  // the Buildup Rate down to nothing, last of all, so nothing this action *builds* reaches the bar.
  // What a kit puts on the bar directly (direct off-tune, Denia's half-bar surge) and a drain skip
  // the rate, so neither is a gain the cooldown holds off.
  lateConvertStats: () => addStat(Stat.OfftuneBuildup, -getStat(Stat.OfftuneBuildup)),
});

/** A break queued and waiting for the press playing to run out (`queueEvent()`): the bar
 *  stays full until it is cast, and this keeps a second one from queuing behind it meanwhile. */
const TUNE_BREAK_QUEUED: Debuff = new Debuff({});

/** The target can be Rupture, Strain or Hack shifted: put on it at the start of the fight by each
 *  kit that lays a Shifting, and while it stands only a shifted target breaks. */
export const TUNE_SHIFTABLE: Debuff = new Debuff({});

/** The break is available from a damaging hit, anyone's, landing on a bar already full (the hit filling it isn't
 *  one) until a clear: an Intro input's cast, a transform's, the first frame of any time stop (the break's own too).
 *  Each holds a real frame as its stack count, plus 1: that hit's, and a time stop's still to come. */
const BREAK_AVAILABLE: Debuff = new Debuff({ maxStacks: 1e9 });
const CLEAR_PENDING: Debuff = new Debuff({ maxStacks: 1e9 });
/** The real frame `d` holds, -1 for none. */
const frameIn = (d: Debuff): number => stacksOfEnemy(d) - 1;
function holdFrame(d: Debuff, frame: number): void {
  revokeEnemy(d);
  applyEnemy(d, Math.ceil(frame) + 1);
}
/** Is the break available at real frame `t`: a pending time stop `t` has reached clears a hit at or before it. */
function availableAt(t: number): boolean {
  const at = frameIn(BREAK_AVAILABLE), pending = frameIn(CLEAR_PENDING);
  return at >= 0 && !(pending >= 0 && pending <= t && at <= pending);
}
/** A pending time stop the clock has reached clears what it would. */
function settleClear(t: number): void {
  const pending = frameIn(CLEAR_PENDING);
  if (pending < 0 || pending > t) return;
  if (!availableAt(t)) revokeEnemy(BREAK_AVAILABLE);
  revokeEnemy(CLEAR_PENDING);
}

/** Is any Shifting on the target — a loop, as this is read on every hit's end. */
function anyShifting(): boolean {
  for (const s of SHIFTINGS) if (stacksOfEnemy(s) > 0) return true;
  return false;
}

/** Whether a full bar breaks behind `behind`: every gate but the press's own priority (it may take the place of a
 *  dodge written next). Only reads. */
function breakReady(behind: Readonly<Action>): boolean {
  const team = currentTeam();
  if (team.offtune < ENEMY_MAX_OFFTUNE || stacksOfEnemy(TUNE_BREAK_QUEUED) || !availableAt(team.real)) return false;
  // a team that can shift the target waits for one of theirs to be on it
  if (stacksOfEnemy(TUNE_SHIFTABLE) && !anyShifting()) return false;
  // ...nor behind a wait (`waitFor()`'s rows, every one named "Wait ..."): it is no press at all
  if (behind.name.startsWith("Wait ")) return false;
  // ...nor behind a dodge or a jump, played out or not: the bar waits for the press after it
  if (isCast(behind, Cast.Dash) || isCast(behind, Cast.Jump)) return false;
  // ...nor inside a time stop standing now
  if (team.frozenFrom(team.real) !== 0) return false;
  // ...nor while the on-field resonator's own break is barred (none of theirs valid)
  const tb = breakPress();
  if (!tb) return false;
  // ...nor where the press after it can't follow a break (in a plain dodge's place, the press after the dodge:
  // `breakTaken()`), nor where the next press that stands somewhere can't stand where the break leaves them
  const member = currentMember(), stood = member.position, at = tb.endPosition ?? stood;
  let skipped = false, first = true;
  for (const next of nextPresses()) {
    if (!skipped && isCast(next, Cast.Dash) && isPlainDash(next)) {
      skipped = true;
      continue;
    }
    if (first && next.missesOn(member, tb, at)) return false;
    // a press that keeps the chain (`keepsChain`: a summon, a dodge that doesn't reset it) hands the break on to the
    // next, its own stand read on the way
    const keeps: boolean = first && next.keepsChain;
    first = keeps;
    // a swap hands the field on where its owner stands: the break may not move them
    if (next.swapOut) return at === stood;
    if (next.def.castPosition !== undefined && next.def.castPosition !== at) return false;
    if (keeps) continue;
    if (next.def.castPosition !== undefined) return true;
    // past a press that moves them, where the break left them no longer matters
    if (next.endPosition !== null) return true;
  }
  return true;
}

/* ------------------------------------------------------------------------- break placement */

/** One fight's placement: break k waits out `holds[k]` presses it was ready behind (none past the list). What the
 *  fight showed is kept alongside: each break's real frame, and whether a Rupture or Strain Shifting went on. */
export interface PlacedBreaks {
  holds: readonly number[]; at: number[]; shifted: boolean;
  /** Ready presses the next break has waited out, the last one's press count, and the member presses so far. */
  passed: number; passedAt: number; presses: number;
}
const BREAK_FIGHTS = new WeakMap<State, PlacedBreaks>();
/** Place `state`'s breaks by `holds` (all 0: every one at its first chance, the fight logged). */
export function placeBreaks(state: State, holds: readonly number[]): void {
  BREAK_FIGHTS.set(state, { holds, at: [], shifted: false, passed: 0, passedAt: -1, presses: 0 });
}
export const placedBreaks = (state: State): PlacedBreaks | undefined => BREAK_FIGHTS.get(state);

/** A ready break the placement holds back: each press counts once, however many of its frames ask. */
function heldOff(): boolean {
  const p = BREAK_FIGHTS.get(currentTeam());
  if (!p) return false;
  if (p.passedAt === p.presses) return true;
  if (p.passed >= (p.holds[p.at.length] ?? 0)) return false;
  p.passed++;
  p.passedAt = p.presses;
  return true;
}

/** The enemy, as the dummy resonator every fight has: its name is the bucket the break's damage
 *  reports under (a break is nobody's turn) and its colour the hue that bucket wears, and it holds
 *  the machinery that fires the break. setup.ts `equipEnemy()`s it onto `State.enemy` as it
 *  builds a team — never onto a team slot, so it casts no Intro or Outro — and its own start of
 *  combat puts its Base Resistance on. */
export const TUNE_BREAK_ENEMY = new Resonator({
  id: 0, name: "Tune Break", enemy: true, maxOfftune: ENEMY_MAX_OFFTUNE,
  element: Attribute.Physical, weapon: WeaponType.Sword,
  // deliberately paler than any resonator's hue: it marks a row as *not* somebody's damage
  color: "#c9d2de",
  combatStart: () => equip(BASE_RESISTANCE),

  // A break starts the cooldown as it is cast; its own `castOfftune` drain spends from the bar's
  // ceiling (gauges.ts's `bank`), so it lands the bar on empty exactly.
  updateBuffs: () => {
    const team = currentTeam(), t = team.real, press = currentCast(), placed = BREAK_FIGHTS.get(team);
    if (placed && !triggeredAction()) placed.presses++;
    settleClear(t);
    // an Intro input's cast and a transform's clear it as cast; a time stop on its first frame — the break's own too
    if (press.input === Input.Intro || press.blocks.morph > 0 || (press.timestop > 0 && press.timestopFrom === 0))
      revokeEnemy(BREAK_AVAILABLE);
    // a later one replaces any still to come, as its freeze drops that one's (`State.freeze()`)
    else if (press.timestop > 0) holdFrame(CLEAR_PENDING, t + press.timestopFrom);
    if (!runningAction(TUNE_BREAK)) return;
    revokeEnemy(TUNE_BREAK_QUEUED);
    applyEnemy(TUNE_BREAK_COOLDOWN, 1);
    if (placed) {
      placed.at.push(t);
      placed.passed = 0;
      placed.passedAt = -1;
    }
  },
  // ahead of the hit's own off-tune: a damaging hit, whoever's, on a bar already full makes the break available
  updateDebuffs: () => {
    if (!hitting()) return;
    const team = currentTeam();
    settleClear(team.real);
    if (team.offtune >= ENEMY_MAX_OFFTUNE && currentHit().mv > 0) holdFrame(BREAK_AVAILABLE, team.real);
  },
  // the one path a break comes out on: behind a watched press on this frame, in a dodge written next's place or ahead
  // of the next press (the watch reads the press's own priority and transform frames)
  breakFor: (behind) => (breakReady(behind) && !heldOff() ? breakPress() : null),
  // the watch cut for it: it plays ahead of the next step, mid-group or not, a swap's Outro still after it
  takeBreak: () => {
    applyEnemy(TUNE_BREAK_QUEUED, 1);
    queueEvent(TUNE_BREAK_PRESS);
  },
});

/** Always this one tune-scaled hit, whichever Shifting steered it — a Tune Break scales off Tune
 *  Break, and the Shifting only decides which Interfered it leaves behind. Reports under the
 *  enemy's own bucket rather than whoever was on field. */
export const TUNE_BREAK = new Action("Tune Break (Auto Generated)", {
  element: Attribute.Physical, scaling: Scaling.Tune, cast: Cast.TuneBreak, type: Type.Break,
  // every break, a kit's own too: only on a full bar
  input: Input.TuneBreak, minOfftune: ENEMY_MAX_OFFTUNE,
  bullets: [{ hitFrame: 90, mv: 160000 }], slot: TUNE_BREAK_ENEMY.name,
  // the world stands still for all of it, so the game timer charges none
  animFrames: 90, castPriority: 11, timestop: [0, 90], motionStop: [0, 70],
  // A cast nobody pressed, so `run()` counts it triggered by its cast: every per-action clock in
  // the fight — the two below, a sonata's own cadence, an inherent counting presses — reads
  // `triggeredAction()` and passes it over, rather than each having to know the break by name.
  // The whole bar, straight off it on the cast: a drain is an amount the bar moves by, not
  // something the team's Off-Tune Buildup Rate builds, so the negative comes off in full
  castOfftune: -ENEMY_MAX_OFFTUNE,
  // nearly every break lands its caster on the ground (`midairBreak()` for the ones that don't)
  endPosition: Position.Grounded,
  // nobody's press, so no break in the chain — but what a kit says follows a Tune Break may follow it
  updateBuffs: () => chainAs(currentCast() as Action),
});

/** A kit's break `tb`, castable only under `conditions` as well as on a full bar — still a form of
 *  `TUNE_BREAK` (a kit with two forms lists one for each), above the class's own. */
export function breakWhen(tb: Action, conditions: ActionDef): Action {
  const out = tb.variant(tb.name, { inputPriority: 0, minOfftune: ENEMY_MAX_OFFTUNE, ...conditions });
  out.formOf = TUNE_BREAK;
  return out;
}

/** A sword's and a broadblade's break hits (wuwalab), [frame, mv, commit?]; the other classes land one. */
export type TuneBreakHit = [hitFrame: number, mv: number, commitFrame?: number];
export const SWORD_BREAK: TuneBreakHit[] = [[30, 10000], [36, 10000, 30], [42, 10000, 30], [48, 10000, 30],
  [72, 120000]];
export const BROADBLADE_BREAK: TuneBreakHit[] = [[4, 17334], [26, 22666], [66, 120000]];

/** The break as one resonator performs it: its bullets, played over their own frames — a form of
 *  `TUNE_BREAK`, so every `runningAction(TUNE_BREAK)` still reads it. Its priority holds to its end
 *  unless the kit's own break drops sooner (`animPriority`); `noSwap` is wuwalab's `no_swap`. */
export function tuneBreak(animFrames: number, noSwap: number, timestop: readonly [number, number],
    motionStop: readonly [number, number], bullets: TuneBreakHit[],
    animPriority = TUNE_BREAK.def.animPriority): Action {
  const out = TUNE_BREAK.variant(TUNE_BREAK.name, { animFrames, blocks: { swap: noSwap }, animPriority, timestop,
    motionStop, bullets: bullets.map(([hitFrame, mv, commitFrame]) => ({ hitFrame, mv, commitFrame })) });
  out.formOf = TUNE_BREAK;
  return out;
}

/** A break that leaves its caster in mid-air rather than on the ground (Brant's, Luuk's). */
export function midairBreak(tb: Action): Action {
  const out = tb.variant(tb.name, { endPosition: Position.Midair });
  out.formOf = TUNE_BREAK;
  return out;
}

/** A class's break, below any of a kit's own on the input (`inputPriority` -1). */
function classBreak(tb: Action): Action {
  const out = tb.variant(tb.name, { inputPriority: -1 });
  out.formOf = TUNE_BREAK;
  return out;
}

/** Each weapon class's own Tune Break (wuwalab's "Tune Break Skill", the class's usual one). */
export const CLASS_TUNE_BREAK: Record<WeaponType, Action> = {
  [WeaponType.Sword]: classBreak(tuneBreak(90, 90, [0, 90], [0, 70], SWORD_BREAK)),
  [WeaponType.Broadblade]: classBreak(tuneBreak(94, 94, [0, 94], [0, 64], BROADBLADE_BREAK)),
  [WeaponType.Rectifier]: classBreak(tuneBreak(90, 90, [0, 90], [0, 54], [[56, 160000]])),
  [WeaponType.Pistols]: classBreak(tuneBreak(96, 96, [0, 96], [0, 70], [[72, 160000]])),
  [WeaponType.Gauntlets]: classBreak(tuneBreak(92, 92, [0, 92], [0, 70], [[72, 160000]])),
};

DEFAULT_PRESSES.tuneBreak = (weapon) => CLASS_TUNE_BREAK[weapon];

/** What a full bar queues: the on-field resonator's valid `Input.TuneBreak` press, their kit's own else
 *  their class's. None valid bars the break (Phrolova commanding Hecate): the bar waits full. */
function breakPress(): Action | null {
  const member = currentMember();
  return member.resonator ? pickInput(member, Input.TuneBreak) : TUNE_BREAK;
}
const TUNE_BREAK_PRESS = new Action("Tune Break Placeholder", { resolve: breakPress });

/* ------------------------------------------------------------- shifting and interfered */

/** How long a Rupture or Hack Interfered lasts: 8s from the break that inflicts it, or until the next break replaces
 *  it (`shifting()`). */
export function interferedWindow(def: BuffDef): Debuff {
  return new Debuff({ ...def, duration: 60 * 8 });
}

/** What a break leaves behind, replacing any other Interfered (`shifting()`). Rupture and Hack run out on the window
 *  above. Strain lasts 30s, or until another break's replaces it: capped at 1 as declared, with a kit that
 *  responds to it raising the target's own limit with `maxStackIncrease()`, so the real ceiling is
 *  whoever is on the team. */
export const TUNE_RUPTURE_INTERFERED = interferedWindow({ name: "Tune Rupture - Interfered" });
export const TUNE_STRAIN_INTERFERED = new Debuff({ name: "Tune Strain - Interfered", maxStacks: 1, duration: 60 * 30 });

/** The Strain payout, for a responder's own kit to call from its `lateConvertStats`: every point of
 *  its own Tune Break Boost is +0.12% Unique Amplification 2 a stack of Interfered (the server's own factor) — every
 *  hit but the Tune
 *  Break's own, which it does not raise. Late, by when every Tbb source has landed. Called by the piece that makes the
 *  kit a responder — Luuk's resonator,
 *  Denia's Strain mode — so the loadout hover files it under that piece. */
export const strainPayout = (): Buff => new Buff({
  lateConvertStats: () => tuneStrainPayout(),
});

const tuneStrainPayout = (): void => {
  const stacks = stacksOfEnemy(TUNE_STRAIN_INTERFERED);
  if (!stacks || isType(Type.Break)) return;
  addStat(Stat.UniqueAmp2, 0.12 * getStat(Stat.TBB) * stacks);
};
export const TUNE_HACK_INTERFERED = interferedWindow({ name: "Tune Hack - Interfered" });
/** Tune Concord - Interfered: a break fills it to its cap (5 baseline, `maxStackIncrease()` raises it), each
 *  response spending one, for 30s. */
export const TUNE_CONCORD_INTERFERED = new Debuff({
  name: "Tune Concord - Interfered", maxStacks: 5, duration: 60 * 30,
});
/** The marker a hit sets on an Interfered target, spending one stack: every responder answers it. It stays 1s, the
 *  cooldown in which no hit sets another. */
const CONCORD_MARKER = new Debuff({ duration: 60 });
/** Report-only: each responder's Concord responses read as one group under the break that laid
 *  the stacks. Each kit makes its own with `concordResponseField()`; every Concord break opens them all. */
const TUNE_CONCORD_WINDOWS: Debuff[] = [];
export function concordResponseField(name: string): ActionField {
  const field = new ActionField(name);
  TUNE_CONCORD_WINDOWS.push(new Debuff({ field }));
  return field;
}

const INTERFEREDS = [TUNE_RUPTURE_INTERFERED, TUNE_STRAIN_INTERFERED, TUNE_HACK_INTERFERED, TUNE_CONCORD_INTERFERED];
/** What a kit puts on the target to steer the next break — and where every Interfered comes from:
 *  on the break, the Shifting steering it spends itself and applies its own, through the same
 *  `applyEnemy()` a kit uses, so `applied()` sees it like any other inflicted debuff. Enemy-pool
 *  gear runs last in the phase, so a kit adding its own Interfered still sees the Shifting up.
 *  25s, refreshed on every apply (Lynae, Luuk: "inflicts ... Shifting on targets for 25s"). */
function shifting(name: string, interfered: Debuff, full = false, windows: Debuff[] = []): Debuff {
  const self: Debuff = new Debuff({
    name, duration: 60 * 25,
    updateDebuffs: () => {
      // a break spends it on its last hit only, the game's 击破 bullet: one its own hits lay waits for the next break
      if (!runningAction(TUNE_BREAK) || !hitting() || !lastHit()) return;
      revokeEnemy(self);
      // only one Interfered on the target at a time: the break's own replaces any other still standing
      for (const other of INTERFEREDS) if (other !== interfered) revokeEnemy(other);
      // a full one (Concord) lays the target's whole ceiling, raised caps included (Lucielle S2)
      applyEnemy(interfered, full ? currentTeam().enemyMax(interfered) : 1);
      // the break's time stop holds the game timer, so a marker from before it would outlast it: the next hit responds
      revokeEnemy(CONCORD_MARKER);
      for (const w of windows) applyEnemy(w, 1);
    },
  });
  return self;
}
export const TUNE_RUPTURE_SHIFTING = shifting("Tune Rupture - Shifting", TUNE_RUPTURE_INTERFERED);
export const TUNE_STRAIN_SHIFTING = shifting("Tune Strain - Shifting", TUNE_STRAIN_INTERFERED);
export const TUNE_HACK_SHIFTING = shifting("Tune Hack - Shifting", TUNE_HACK_INTERFERED);
export const TUNE_CONCORD_SHIFTING = shifting("Tune Concord - Shifting", TUNE_CONCORD_INTERFERED, true,
  TUNE_CONCORD_WINDOWS);

/** Only one Shifting on the target at a time: applying one clears the others. Nothing backs these
 *  but the debuff itself — there is no engine-side field for which variant is up. */
const SHIFTINGS = [TUNE_RUPTURE_SHIFTING, TUNE_STRAIN_SHIFTING, TUNE_HACK_SHIFTING, TUNE_CONCORD_SHIFTING];
function applyShifting(shifting: Debuff): void {
  for (const other of SHIFTINGS) if (other !== shifting) revokeEnemy(other);
  applyEnemy(shifting, 1);
}
/** A Rupture or Strain applier in a placed fight: what makes its breaks worth placing. */
function shifted(): void {
  const p = BREAK_FIGHTS.get(currentTeam());
  if (p) p.shifted = true;
}
export const applyRupture = (): void => {
  applyShifting(TUNE_RUPTURE_SHIFTING);
  shifted();
};
export const applyStrain = (): void => {
  applyShifting(TUNE_STRAIN_SHIFTING);
  shifted();
};
export const applyHack = (): void => applyShifting(TUNE_HACK_SHIFTING);
export const applyConcord = (): void => applyShifting(TUNE_CONCORD_SHIFTING);

/** A kit's answer to the break resolving as this variant, queued off the Interfered it just left.
 *  Call from the kit's own updateGlobal(), which is what pins the follow-up to the kit's holder.
 *  On the break itself rather than on `applied()` alone: a break is the only thing that inflicts an
 *  Interfered, while the window above re-adds the same debuff on every action it counts off, so
 *  this answers the break once and never the ticks after it. */
export const tuneRuptureResponse = (action: Action): void => {
  if (runningAction(TUNE_BREAK) && applied(TUNE_RUPTURE_INTERFERED)) queue(action);
};
export const tuneHackResponse = (action: Action): void => {
  if (runningAction(TUNE_BREAK) && applied(TUNE_HACK_INTERFERED)) queue(action);
};

/* ------------------------------------------------------------------------------ tune concord */

/** Held from combat start by every resonator who answers Tune Concord - Interfered: only their damaging hits set a
 *  response off (Lucielle's Moby Jr.'s Aid among them). */
export const TUNE_CONCORD_RESPONDER = new Buff({});

/** A Concord responder's answer, called from its kit's own hitGlobal: a responder's damaging hit on an Interfered
 *  target with no marker on it sets one (one stack spent, however many respond), and each responder queues `response`
 *  off it. A Tune Concord hit (every response is one) never sets it; a responder's own break does, on the hit that
 *  lays the stacks (the server's damage reply comes back after the bullet's on-hit buffs). */
export function tuneConcordResponse(response: Action): void {
  if (!applied(CONCORD_MARKER)) {
    if (!stacksOfEnemy(TUNE_CONCORD_INTERFERED) || stacksOfEnemy(CONCORD_MARKER) || currentHit().mv <= 0) return;
    if (!currentTeam().slot.isHeld(TUNE_CONCORD_RESPONDER) || isType(Type.Concord)) return;
    applyEnemy(CONCORD_MARKER, 1);
    consume(TUNE_CONCORD_INTERFERED, 1);
  }
  queue(response);
}
