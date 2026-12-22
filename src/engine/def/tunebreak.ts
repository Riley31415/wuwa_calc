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

export { ENEMY_MAX_OFFTUNE };

export const BASE_RESISTANCE = new Gear({
  name: "Base Resistance",
  constantStats: () => {
    for (const attribute of [Attribute.Aero, Attribute.Electro, Attribute.Fusion, Attribute.Glacio, Attribute.Spectro,
        Attribute.Havoc, Attribute.Physical]) {
      addEnemyStat(EnemyStat.ResReduce, -20, attribute);
    }
  },
});

export const TUNE_BREAK_COOLDOWN: Debuff = new Debuff({
  name: "Tune Break Cooldown", duration: 60 * 3,
  // In the last stat phase, to cancel every Buildup Rate source; direct off-tune still lands.
  lateConvertStats: () => addStat(Stat.OfftuneBuildup, -getStat(Stat.OfftuneBuildup)),
});

const TUNE_BREAK_QUEUED: Debuff = new Debuff({});

export const TUNE_SHIFTABLE: Debuff = new Debuff({});

// Both hold a real frame as their stack count, plus 1 so frame 0 still counts as held.
const BREAK_AVAILABLE: Debuff = new Debuff({ maxStacks: 1e9 });
const CLEAR_PENDING: Debuff = new Debuff({ maxStacks: 1e9 });
const frameIn = (d: Debuff): number => stacksOfEnemy(d) - 1;
function holdFrame(d: Debuff, frame: number): void {
  revokeEnemy(d);
  applyEnemy(d, Math.ceil(frame) + 1);
}
function availableAt(t: number): boolean {
  const at = frameIn(BREAK_AVAILABLE), pending = frameIn(CLEAR_PENDING);
  return at >= 0 && !(pending >= 0 && pending <= t && at <= pending);
}
function settleClear(t: number): void {
  const pending = frameIn(CLEAR_PENDING);
  if (pending < 0 || pending > t) return;
  if (!availableAt(t)) revokeEnemy(BREAK_AVAILABLE);
  revokeEnemy(CLEAR_PENDING);
}

function anyShifting(): boolean {
  for (const s of SHIFTINGS) if (stacksOfEnemy(s) > 0) return true;
  return false;
}

function breakReady(behind: Readonly<Action>): boolean {
  const team = currentTeam();
  if (team.offtune < ENEMY_MAX_OFFTUNE || stacksOfEnemy(TUNE_BREAK_QUEUED) || !availableAt(team.real)) return false;
  if (stacksOfEnemy(TUNE_SHIFTABLE) && !anyShifting()) return false;
  // waitFor() rows are all named "Wait ...": a wait is no press to break behind.
  if (behind.name.startsWith("Wait ")) return false;
  if (isCast(behind, Cast.Dash) || isCast(behind, Cast.Jump)) return false;
  if (team.frozenFrom(team.real) !== 0) return false;
  const tb = breakPress();
  if (!tb) return false;
  const member = currentMember(), stood = member.position, at = tb.endPosition ?? stood;
  let skipped = false, first = true;
  for (const next of nextPresses()) {
    if (!skipped && isCast(next, Cast.Dash) && isPlainDash(next)) {
      skipped = true;
      continue;
    }
    if (first && next.missesOn(member, tb, at)) return false;
    const keeps: boolean = first && next.keepsChain;
    first = keeps;
    if (next.swapOut) return at === stood;
    if (next.def.castPosition !== undefined && next.def.castPosition !== at) return false;
    if (keeps) continue;
    if (next.def.castPosition !== undefined) return true;
    if (next.endPosition !== null) return true;
  }
  return true;
}

export interface PlacedBreaks {
  holds: readonly number[]; at: number[]; shifted: boolean;
  passed: number; passedAt: number; presses: number;
}
const BREAK_FIGHTS = new WeakMap<State, PlacedBreaks>();
export function placeBreaks(state: State, holds: readonly number[]): void {
  BREAK_FIGHTS.set(state, { holds, at: [], shifted: false, passed: 0, passedAt: -1, presses: 0 });
}
export const placedBreaks = (state: State): PlacedBreaks | undefined => BREAK_FIGHTS.get(state);

function heldOff(): boolean {
  const p = BREAK_FIGHTS.get(currentTeam());
  if (!p) return false;
  if (p.passedAt === p.presses) return true;
  if (p.passed >= (p.holds[p.at.length] ?? 0)) return false;
  p.passed++;
  p.passedAt = p.presses;
  return true;
}

export const TUNE_BREAK_ENEMY = new Resonator({
  id: 0, name: "Tune Break", enemy: true, maxOfftune: ENEMY_MAX_OFFTUNE,
  element: Attribute.Physical, weapon: WeaponType.Sword,
  color: "#c9d2de",
  combatStart: () => equip(BASE_RESISTANCE),

  updateBuffs: () => {
    const team = currentTeam(), t = team.real, press = currentCast(), placed = BREAK_FIGHTS.get(team);
    if (placed && !triggeredAction()) placed.presses++;
    settleClear(t);
    if (press.input === Input.Intro || press.blocks.morph > 0 || (press.timestop > 0 && press.timestopFrom === 0))
      revokeEnemy(BREAK_AVAILABLE);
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
  updateDebuffs: () => {
    if (!hitting()) return;
    const team = currentTeam();
    settleClear(team.real);
    if (team.offtune >= ENEMY_MAX_OFFTUNE && currentHit().mv > 0) holdFrame(BREAK_AVAILABLE, team.real);
  },
  breakFor: (behind) => (breakReady(behind) && !heldOff() ? breakPress() : null),
  takeBreak: () => {
    applyEnemy(TUNE_BREAK_QUEUED, 1);
    queueEvent(TUNE_BREAK_PRESS);
  },
});

export const TUNE_BREAK = new Action("Tune Break (Auto Generated)", {
  element: Attribute.Physical, scaling: Scaling.Tune, cast: Cast.TuneBreak, type: Type.Break,
  input: Input.TuneBreak, minOfftune: ENEMY_MAX_OFFTUNE,
  bullets: [{ hitFrame: 90, mv: 160000 }], slot: TUNE_BREAK_ENEMY.name,
  animFrames: 90, castPriority: 11, timestop: [0, 90], motionStop: [0, 70],
  castOfftune: -ENEMY_MAX_OFFTUNE,
  endPosition: Position.Grounded,
  updateBuffs: () => chainAs(currentCast() as Action),
});

export function breakWhen(tb: Action, conditions: ActionDef): Action {
  const out = tb.variant(tb.name, { inputPriority: 0, minOfftune: ENEMY_MAX_OFFTUNE, ...conditions });
  out.formOf = TUNE_BREAK;
  return out;
}

export type TuneBreakHit = [hitFrame: number, mv: number, commitFrame?: number];
export const SWORD_BREAK: TuneBreakHit[] = [[30, 10000], [36, 10000, 30], [42, 10000, 30], [48, 10000, 30],
  [72, 120000]];
export const BROADBLADE_BREAK: TuneBreakHit[] = [[4, 17334], [26, 22666], [66, 120000]];

export function tuneBreak(animFrames: number, noSwap: number, timestop: readonly [number, number],
    motionStop: readonly [number, number], bullets: TuneBreakHit[],
    animPriority = TUNE_BREAK.def.animPriority): Action {
  const out = TUNE_BREAK.variant(TUNE_BREAK.name, { animFrames, blocks: { swap: noSwap }, animPriority, timestop,
    motionStop, bullets: bullets.map(([hitFrame, mv, commitFrame]) => ({ hitFrame, mv, commitFrame })) });
  out.formOf = TUNE_BREAK;
  return out;
}

export function midairBreak(tb: Action): Action {
  const out = tb.variant(tb.name, { endPosition: Position.Midair });
  out.formOf = TUNE_BREAK;
  return out;
}

function classBreak(tb: Action): Action {
  const out = tb.variant(tb.name, { inputPriority: -1 });
  out.formOf = TUNE_BREAK;
  return out;
}

export const CLASS_TUNE_BREAK: Record<WeaponType, Action> = {
  [WeaponType.Sword]: classBreak(tuneBreak(90, 90, [0, 90], [0, 70], SWORD_BREAK)),
  [WeaponType.Broadblade]: classBreak(tuneBreak(94, 94, [0, 94], [0, 64], BROADBLADE_BREAK)),
  [WeaponType.Rectifier]: classBreak(tuneBreak(90, 90, [0, 90], [0, 54], [[56, 160000]])),
  [WeaponType.Pistols]: classBreak(tuneBreak(96, 96, [0, 96], [0, 70], [[72, 160000]])),
  [WeaponType.Gauntlets]: classBreak(tuneBreak(92, 92, [0, 92], [0, 70], [[72, 160000]])),
};

DEFAULT_PRESSES.tuneBreak = (weapon) => CLASS_TUNE_BREAK[weapon];

function breakPress(): Action | null {
  const member = currentMember();
  return member.resonator ? pickInput(member, Input.TuneBreak) : TUNE_BREAK;
}
const TUNE_BREAK_PRESS = new Action("Tune Break Placeholder", { resolve: breakPress });

export function interferedWindow(def: BuffDef): Debuff {
  return new Debuff({ ...def, duration: 60 * 8 });
}

export const TUNE_RUPTURE_INTERFERED = interferedWindow({ name: "Tune Rupture - Interfered" });
export const TUNE_STRAIN_INTERFERED = new Debuff({ name: "Tune Strain - Interfered", maxStacks: 1, duration: 60 * 30 });

export const strainPayout = (): Buff => new Buff({
  lateConvertStats: () => tuneStrainPayout(),
});

const tuneStrainPayout = (): void => {
  const stacks = stacksOfEnemy(TUNE_STRAIN_INTERFERED);
  if (!stacks || isType(Type.Break)) return;
  addStat(Stat.UniqueAmp2, 0.12 * getStat(Stat.TBB) * stacks);
};
export const TUNE_HACK_INTERFERED = interferedWindow({ name: "Tune Hack - Interfered" });
export const TUNE_CONCORD_INTERFERED = new Debuff({
  name: "Tune Concord - Interfered", maxStacks: 5, duration: 60 * 30,
});
const CONCORD_MARKER = new Debuff({ duration: 60 });
const TUNE_CONCORD_WINDOWS: Debuff[] = [];
export function concordResponseField(name: string): ActionField {
  const field = new ActionField(name);
  TUNE_CONCORD_WINDOWS.push(new Debuff({ field }));
  return field;
}

const INTERFEREDS = [TUNE_RUPTURE_INTERFERED, TUNE_STRAIN_INTERFERED, TUNE_HACK_INTERFERED, TUNE_CONCORD_INTERFERED];
function shifting(name: string, interfered: Debuff, full = false, windows: Debuff[] = []): Debuff {
  const self: Debuff = new Debuff({
    name, duration: 60 * 25,
    updateDebuffs: () => {
      // The last hit only: a Shifting the break's own hits lay waits for the next break.
      if (!runningAction(TUNE_BREAK) || !hitting() || !lastHit()) return;
      revokeEnemy(self);
      for (const other of INTERFEREDS) if (other !== interfered) revokeEnemy(other);
      applyEnemy(interfered, full ? currentTeam().enemyMax(interfered) : 1);
      // The break's time stop holds the game timer, so an older marker would outlast it.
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

const SHIFTINGS = [TUNE_RUPTURE_SHIFTING, TUNE_STRAIN_SHIFTING, TUNE_HACK_SHIFTING, TUNE_CONCORD_SHIFTING];
function applyShifting(shifting: Debuff): void {
  for (const other of SHIFTINGS) if (other !== shifting) revokeEnemy(other);
  applyEnemy(shifting, 1);
}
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

export const tuneRuptureResponse = (action: Action): void => {
  if (runningAction(TUNE_BREAK) && applied(TUNE_RUPTURE_INTERFERED)) queue(action);
};
export const tuneHackResponse = (action: Action): void => {
  if (runningAction(TUNE_BREAK) && applied(TUNE_HACK_INTERFERED)) queue(action);
};

export const TUNE_CONCORD_RESPONDER = new Buff({});

export function tuneConcordResponse(response: Action): void {
  if (!applied(CONCORD_MARKER)) {
    if (!stacksOfEnemy(TUNE_CONCORD_INTERFERED) || stacksOfEnemy(CONCORD_MARKER) || currentHit().mv <= 0) return;
    if (!currentTeam().slot.isHeld(TUNE_CONCORD_RESPONDER) || isType(Type.Concord)) return;
    applyEnemy(CONCORD_MARKER, 1);
    consume(TUNE_CONCORD_INTERFERED, 1);
  }
  queue(response);
}
