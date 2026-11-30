/** What `evaluate()` returns — `Result`, the traced `ResolvedSnapshot` — and the report-side reads over them. */
import { damageFactors } from "./damage.js";
import type { Action, ActionGroup } from "../def/action.js";
import type { ActionField } from "../def/field.js";
import type { StatRow, StatEntry } from "../state/row.js";
import type { GainAdd } from "../state/runtime.js";
import type { HeldBuff } from "../state/state.js";
import type { Stat, EnemyStat, Input, Position, Type } from "../def/stats.js";
import type { Timing, Delays } from "../def/actiondef.js";

export interface Snapshot {
  action: Action;
  member: string;
  stat(key: Stat | EnemyStat): number;
  /** The same totals `stat()` reads, as the array itself — indexed by the stat, for damage.ts's
   *  dozen reads per row. */
  stats: StatRow;
  atk: number; hp: number; def: number;
  amp: number; dmgBonus: number;
  /** The `Subtype`-scoped part of `amp` on its own — the only amplification a dot row reads (see
   *  SUBTYPE_AMP_INDEX and damage.ts's own `ampFactor`). */
  subtypeAmp: number;
  subtypeCritRate: number; subtypeCritDmg: number;
  subtypeTotalDmg: number; subtypeDamageTaken: number;
  enemyRes: number; enemyDef: number;
}
/** What one evaluated action leaves for the search and the report's own grouping: who cast
 *  what, how the row folds, and its damage. All an untraced run builds; a traced one returns
 *  the full `ResolvedSnapshot` below, which extends it. */
export interface Result {
  action: Action;
  member: string;
  slot: string;
  triggered: boolean;
  /** A split press's hits still to land, counted down as each does (`lastHit()`). */
  pending?: number;
  /** The rotation this row was placed in (`runRotations()`), stamped once the fight is over. */
  section?: number;
  /** The ActionGroup this row was pressed as part of, and whether it is that group's last cast —
   *  stamped by `run()` as it expands a group, and read by nothing but the report, which folds a
   *  group's members into one row. Null/false on every action pressed on its own, and on every
   *  follow-up queued *during* a group: a follow-up is not one of the casts the group names, and
   *  the report keeps it as a row of its own (after the group when collapsed, back in place when
   *  opened). */
  group: ActionGroup | null;
  groupEnd: boolean;
  /** The ActionGroup a follow-up was queued *out of* — set on every cast the engine queued while a
   *  group was being pressed, the last member's own follow-ups included (they land after the group
   *  has ended, but they are still that beat's spill). Null on the group's members themselves, on
   *  anything a rotation placed, and on an engine event (`queueEvent()`, the Tune Break): an event
   *  belongs to nobody, so it ends the spill rather than joining it. The report tucks a group's
   *  spill under it while it is collapsed (teamrun.ts's own `toLines()`). */
  groupSpill: ActionGroup | null;
  /** What queued this action, when something did: the Gear whose hook called
   *  `queue()`/`queueOn()`/`queueEvent()` — a buff, a piece of gear, or the cast it followed (an
   *  Action is a Gear too) — named and attributed exactly like a held buff, so the report can give
   *  it the same source colour. Null on every action a rotation placed itself, and on the
   *  `triggered` rows nothing queued: an Outro (a handoff), a summon echo's hit, a Tune Break.
   *  Trace-only — the action hover names it. */
  source: HeldBuff | null;
  /** Whether this cast reached the queue mid-fight (`queue()`/`queueOn()`/`queueEvent()`, or the
   *  Intro queue) rather than standing on the rotation list — stamped by `run()`. Broader than
   *  `source` (an event is queued by nobody) and narrower than `triggered` (a rotation's own
   *  summon echo is triggered but not queued): it is exactly "spliced in behind something else", which
   *  is what the scheduler reads to keep an Intro's own follow-ups with it (rotation.ts). */
  queued: boolean;
  /** Real frames from its cast to where the next written press started (-1: none followed it), and that press's
   *  input: what its row's tag box reads. */
  cutAt: number;
  /** Of `cutAt`, the frames between the next press's input and its coming out (`cutsAt()`): `INPUT_PRECISION` on a
   *  precise
   *  cut, that and `HOLD_BUFFER` into a held input, 0 buffered or timed; unset on a press nothing watched. */
  inputDelay?: number;
  nextInput: Input;
  /** How the press handed over: the timing the rotation wrote (`.instant()`, `.firstHit()`, `.timed(n)`), else its own
   *  (`Action.timing`); null on a row that is no press of the rotation's. */
  timing: Timing | null;
  /** The frame `.timed(n)` was written at, 0 otherwise. */
  timedFrame: number;
  /** This action's own average damage under each of the acting member's main-stat variants (see
   *  `TeamMember.variants`), in their order — `null` on every action of a member without any, and
   *  on every traced run. Its hit record carries it (`State.hits`), which teamrun.ts sums the way it
   *  sums the real `avg`; a split press's row keeps its cast's. */
  variantAvg: number[] | null;
  /** This action's motion value and average damage, computed here so an untraced run never
   *  builds the stat snapshot the report reads them back from (damage.ts's `mvPercent`/`damageFactors`
   *  give the same numbers off a traced one). */
  mv: number;
  avg: number;
  /** The frame a split press's last hit landed, which filled this cast row in — what its Time cell
   *  reads. Unset on every other row. */
  hitAt?: number;
  /** What a new resonator coming in costs, charged to the row that handed the field over: none for a plain handoff. */
  swapFrames?: number;
  /** Where its member stood as the press was cast — trace-only, for the report. */
  position?: Position | null;
  /** The game timer as this press was cast (`State.frame`) — a landed hit's, its own. */
  starts: number;
  /** What hooks added to the press (`addGain()`), every part of it summed: energy, concerto, forte
   *  1-5, off-tune, direct off-tune; null for none. */
  gain: number[] | null;
  /** Its group's trailing dash was dropped for what took its place (`replaceNextDash()`): the
   *  group ends on this press, which its row then reads. */
  dashDropped?: boolean;
  /** The real timer as this press was cast (`State.real`), and as its last hit lands. */
  realStarts: number;
  ends: number;
}
/** A snapshot with everything the old report/display layer also wants: the raw per-entry trace
 *  (`entries`), a `slot` alias for `member` (display.ts's own field name), and resource counters
 *  — always empty here, since this engine banks Energy/Concerto/Offtune into running counters
 *  of its own (`TeamMember.energy`, `State.offtune`); a column fed entirely by
 *  zeroes is dropped by `buildReport()` itself, so this degrades to "not shown" rather than
 *  lying with a fake number. `triggered` is set by `run()`, not here — only it knows whether an
 *  action came off the rotation list or was queued mid-fight. */
export interface ResolvedSnapshot extends Result, Snapshot {
  entries: StatEntry[];
  /** What hooks added to the press (`addGain()`), every part of it, by who. */
  adds: GainAdd[];
  /** The damage type the hit was actually evaluated as — its own `type`, unless a held Gear called
   *  `typeOverride()` on it: what `isType()` answered against. */
  type: Type | null;
  /** This slot's own forte gauges 1-5, as they stood once this action resolved. */
  forte: [number, number, number, number, number];
  /** The same five, as they stood *before* it — what the report compares against to decide whether
   *  a row actually moved a gauge (index.ts's own running-column blanking), which the traced deltas
   *  alone can't answer for a kit that sets one outright. Trace-only, same as `forte`. */
  forteBefore: [number, number, number, number, number];
  /** This slot's Resonator's own declared caps (`maxForte1`-`maxForte5`, gear.ts), 0 where a gauge
   *  has none (a count-down gauge, or one nobody capped) — what the report prints a gauge cell's
   *  own cap against (display.ts's own `gaugeSuffix`). Already a fixed array on the Resonator
   *  itself, so unlike `forte` it needs no per-action copy or `ctx.tracing` gate. */
  maxForte: [number, number, number, number, number];
  /** What a unit of each gauge reads as (`ResonatorDef.forteScale`). */
  forteScale: [number, number, number, number, number];
  /** Running totals as they stood once this action resolved — energy/concerto are this slot's
   *  own (TeamMember.energy/concerto), offtune is the enemy's shared one (State.offtune). All
   *  three are banked automatically by evaluate() itself, a hook's own through `addGain()`. */
  energy: number;
  concerto: number;
  offtune: number;
  /** The same three, as they stood *before* this action — what the report compares against to
   *  decide whether a row actually moved one (index.ts's own running-column blanking). Kept here
   *  rather than read off the previous row, so a row with no previous row of its own — a group's
   *  own opened members, a member's first cast — still answers it. Trace-only, same as `forte`. */
  energyBefore: number;
  concertoBefore: number;
  offtuneBefore: number;
  /** The order this was evaluated in, across the whole run — a split press's row keeps its cast's. */
  seq: number;
  /** A split press's own steps, cast then each hit in, each with what it moved (`gaugeDelta`). */
  gaugeLog?: GaugeStep[];
  /** ...and what each of its damaging hits dealt, in the order they landed (`landHit`). */
  hitLog?: HitDamage[];
  /** The gauges as the report shows them (`settleGauges()`): energy, concerto, off-tune, forte 1-5,
   *  before the press and once every hit of it is in, counting each press cast earlier in full and
   *  nothing cast later. */
  shownBefore?: number[];
  shownAfter?: number[];
  /** ...and which of them a step of the press moved to below empty (`bank`): a spend it couldn't cover. */
  shownShort?: boolean[];
  /** The press was cast where its `valid` handler read false: what the report reads to flag its row red. */
  invalid: boolean;
  /** The press an arrival with no Intro opened on, its swap-in press (`checkPress()`): its row's SWAP IN tag. */
  swapIn: boolean;
  /** The delays the press played at (its member's rotation's, `Rotation.withDelays()`): what its cut is read at after.
   *  */
  delays: Delays;
  /** The fight clock as this action's cast started, in frames (`State.frame`), and how many frames
   *  the press charged the clock — its `animFrames` or its cut when it was an on-field press, else 0. */
  frame: number;
  frames: number;
  /** Was its owner the resonator on field (`State.onField`) — what dims a row whose owner was off it. */
  active: boolean;
  /** Real frames of this press the game timer stood still for past its own time stop — another
   *  press's time stop still standing (`State.freeze()`). */
  timestopBanked: number;
  /** Every Buff actually held once this action resolved — local (this slot's own), global
   *  (team-wide), and enemy (debuffs on the target — `State.enemyStacks`) kept apart, since
   *  that's a real distinction to a resonator popover, not just a formatting detail. Equipped
   *  gear is excluded (see `TeamMember.equipped`); each entry carries its own name (`toString()`,
   *  so "Name xN" where it stacks) and whose kit it came from (`State.sourceOf`). */
  heldLocal: HeldBuff[];
  heldGlobal: HeldBuff[];
  heldEnemy: HeldBuff[];
  /** The fields this action put out — every `ActionField` whose own Buff was granted while it
   *  resolved (`applied()`, so an outro handoff adopted at an Intro counts there). This is what
   *  files a field's whole run of summons under the cast that created it, and what starts a fresh
   *  row each time one is opened again (teamrun.ts's `collapseFields`). Report-only. */
  opensFields: ActionField[];
}

export interface ChainGroup<S extends Result = ResolvedSnapshot> {
  id: string;
  isChain: boolean;
  parts: { snap: S; dmg: { avg: number; }; }[];
  snap: S;
  mv: number;
  avg: number;
  /** The parts whose columns actually fold into this row — an ActionGroup's own casts, or every
   *  repeat of one triggered hit. The rest of `parts` are rows in their own right that merely
   *  resolved inside the span (a follow-up queued mid-group), and contribute nothing to the folded
   *  row's motion value, damage or resource totals. Empty on an ordinary single-action line. */
  members?: S[];
  /** A follow-up that fired *during* an ActionGroup, and so reads after it while the group is
   *  collapsed. Still a line of its own — its damage is its own and every total counts it here,
   *  once — but the report tucks it inside the group's own block so opening the group hides it and
   *  shows it back in its real place among the members instead (index.ts). */
  spill?: boolean;
  /** A field window's own summary row (teamrun.ts's `collapseFields`): the whole window read as one
   *  beat after the cast that opened it. Its motion value and damage are the hits' own, which stay
   *  lines of their own in the places they fired — so every total skips this row and only the
   *  display reads it. */
  aggregate?: boolean;
  /** Which field window this line belongs to — on the summary row, and on every hit it stands for,
   *  so the renderer can swap the one for the others (index.ts). */
  fieldKey?: string;
}
/** One hit's damage: on average, on a crit, and on none; `at` the game frame it landed on (`landHit`). */
export interface HitDamage { avg: number; crit: number; noCrit: number; at?: number; }
/** A hit's own `HitDamage`, its average the one the fight banked. */
export const hitDamage = (hit: ResolvedSnapshot): HitDamage => {
  const f = damageFactors(hit);
  return { avg: hit.avg, crit: f.crit, noCrit: f.noCrit };
};
/** One step of a press — its cast, or one of its hits — and what it moved: energy, concerto,
 *  off-tune, forte 1-5; `at` the game frame it fell on, `hit` a hit's bullet index (-1 the cast). */
export interface GaugeStep { seq: number; delta: number[]; at?: number; hit?: number; }
// a gain on a bar left below 0 starts it from 0 (`bank`), so what that step banked is where it ended
export const gaugeDelta = (r: ResolvedSnapshot): number[] => [r.energy, r.concerto, r.offtune, ...r.forte].map((after,
    i) => {
  const before = [r.energyBefore, r.concertoBefore, r.offtuneBefore, ...r.forteBefore][i]!;
  return before < 0 && after > before ? after : after - before;
});
/** The gauges each row shows (`shownBefore`/`shownAfter`): the bars as the press was cast, plus
 *  every hit still to land of a press cast before it, then plus every step of its own that lands —
 *  with nothing cast after it counted, whatever order the hits came in. Off-tune is the team's,
 *  the rest each member's own. */
export function settleGauges(rows: ResolvedSnapshot[]): void {
  const stepsOf = (r: ResolvedSnapshot): GaugeStep[] => r.gaugeLog ?? [{ seq: r.seq, delta: gaugeDelta(r) }];
  // only a press with a step after some later cast can be in flight then
  const open = rows.filter((r) => stepsOf(r).some((st) => st.seq > r.seq));
  for (const r of rows) {
    const before = [r.energyBefore, r.concertoBefore, r.offtuneBefore, ...r.forteBefore];
    for (const x of open) {
      if (x === r || x.seq > r.seq) continue;
      for (const st of stepsOf(x)) {
        if (st.seq <= r.seq) continue;
        for (let i = 0; i < before.length; i++) if (i === 2 || x.member === r.member) before[i]! += st.delta[i]!;
      }
    }
    // a forte bar its own cast empties first (`resetForteN`)
    for (let i = 3; i < before.length; i++) if (before[i]! < 0 && r.action.resetForte[i - 3]) before[i] = 0;
    const after = before.slice();
    const short = before.map(() => false);
    for (const st of stepsOf(r)) {
      for (let i = 0; i < after.length; i++) {
        // a gain on a bar left below empty starts it from 0
        if (st.delta[i]! > 0 && after[i]! < 0) after[i] = 0;
        after[i]! += st.delta[i]!;
        if (after[i]! < -1e-9 && st.delta[i] !== 0) short[i] = true;
      }
    }
    r.shownBefore = before;
    r.shownAfter = after;
    r.shownShort = short;
  }
}
