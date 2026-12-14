/**
 * One engine run of a team under one combo, and the lines/totals read off it. DOM-free: the
 * solver's worker, precompute.ts and the scratch A/B scripts all import `runTeam` from here.
 */
import type { Gear } from "../engine/def/gear.js";
import type { Loadout } from "../engine/def/loadout.js";
import { State } from "../engine/state/state.js";
import type { HitRecord } from "../engine/state/state.js";
import type { PieceSwap } from "../engine/state/member.js";
import { withTeam, setTracing, isGenre } from "../engine/hooks/context.js";
import { equip, equipEnemy, menuStats } from "../engine/state/setup.js";
import { settleGauges } from "../engine/score/result.js";
import type { ChainGroup, Result, ResolvedSnapshot } from "../engine/score/result.js";
import { ER_SHORT, ER_TOLERANCE } from "../engine/state/gauges.js";
import { runRotations } from "../engine/play/fight.js";
import type { FightError } from "../engine/play/fight.js";
import type { ActionField } from "../engine/def/field.js";
import { TUNE_BREAK_ENEMY, placeBreaks } from "../engine/def/tunebreak.js";
import { breakPlan } from "./breakplan.js";
import { erRollValue } from "../echoes/substats.js";
import type { Spread } from "../echoes/substats.js";
import { Stat, Genre } from "../engine/def/stats.js";
import { ctx } from "../engine/state/runtime.js";
import type { Report } from "../page/report.js";
import type { EnergyNeed } from "../page/model.js";
import type { Member, Combo } from "./solver.js";

export interface TeamRun {
  /** The fight itself — null on a row rebuilt from a worker's score (`runFromScore`). */
  state: State | null;
  /** What a fight that threw said: its figures are 0, its log as far as it got (`runTeamTraced()`). */
  error?: string;
  /** Who can't fund this build (`withShort`): the figures stand, the page shows it as a warning. */
  warning?: string;
  teamKey: string;
  members: Member[];
  combo: Combo[];
  /** Every section of the fight, the opener first and the cut one last — only kept on a traced run;
   *  the table never reads them. */
  rotationLines: ChainGroup[][] | null;
  /** DPS: the fight's damage, per second of it. */
  total: number;
  bySlot: Map<string, number>;
  /** Each rotation's damage — the opener and loops 1-3 (`FIGHT_ROTATIONS`): DPR is their average. */
  sectionTotals: number[];
  sectionBySlot: Map<string, number>[];
  /** Every hit of the fight. */
  fightTotal: number;
  fightBySlot: Map<string, number>;
  /** How long the fight ran, in seconds: first cast to the last rotation's handoff — what DPS divides by. */
  seconds: number;
  /** How long each complete rotation took, in seconds — first cast to the next rotation's. */
  sectionSeconds: number[];
  /** Per member, per main-stat variant scored alongside this run (member.ts's `TeamMember.variants`). */
  variantRuns: VariantRun[][];
  /** The detail page's report, built on first open (page/model.ts's `detailFor`). */
  detail?: { report: Report; needs: Map<string, EnergyNeed> };
  /** What a run carrying main-stat variants leaves for `deriveRun` to read other main stats off. */
  base?: VariantBase;
}

/** A variant run's fight as `deriveRun` reads it: its hits by section, the ER rolls it and each
 *  variant wore, the engine's verdict on each variant, and the requirement it measured. */
export interface VariantBase {
  hits: HitRecord[][];
  complete: number;
  frames: number;
  worn: number[];
  alts: (Combo[] | null)[];
  rolls: number[][];
  engineUnsafe: boolean[][];
  measured: number[] | null;
  /** Per member, every requirement their Liberations asked for (`TeamMember.erWants`). */
  wants: number[][];
}

export interface VariantRun {
  total: number;
  bySlot: Map<string, number>;
  sectionTotals: number[];
  sectionBySlot: Map<string, number>[];
  fightTotal: number;
  fightBySlot: Map<string, number>;
  seconds: number;
  unsafe: boolean;
}

/** The snapshots a line's own totals fold: a group's members, or the lone cast. */
export const hitsOf = <S extends Result>(line: ChainGroup<S>): S[] => (line.members?.length ? line.members
  : [line.snap]);

const toLine = (snap: Result, spill = false): ChainGroup<Result> =>
  ({ id: snap.action.name, isChain: false, parts: [], snap, mv: snap.mv, avg: snap.avg, spill });

/**
 * A section's snapshots as report lines: an ActionGroup folds into one line carrying the summed
 * mv/damage but the *last* member's stat snapshot. `parts` is the whole span in resolve order,
 * spill follow-ups included; those are also emitted as their own `spill` lines so totals count them.
 */
function toLines(snaps: Result[]): ChainGroup<Result>[] {
  const lines: ChainGroup<Result>[] = [];
  const taken = new Set<number>();
  for (let i = 0; i < snaps.length; i++) {
    if (taken.has(i)) continue;
    const head = snaps[i]!;
    if (!head.group) { lines.push(toLine(head)); continue; }
    const parts: ChainGroup<Result>["parts"] = [];
    const members: Result[] = [], extras: Result[] = [], folded: Result[] = [];
    // a group folds what its own presses queued (Shorekeeper's Flare Stars), one landing past its close too
    const ownQueued = (snap: Result): boolean => snap.member === head.member
      && members.some((m) => m.action.name === snap.source?.name);
    let mv = 0, avg = 0, ended = false;
    for (let j = i; j < snaps.length; j++) {
      if (taken.has(j)) continue;
      const snap = snaps[j]!;
      // `groupEnd` separates a second press of the same group from more of the first
      const member = !ended && snap.group === head.group;
      if (!member && snap.groupSpill !== head.group && (snap.group || !ownQueued(snap))) {
        // another queued hit landing among them (Phrolova's Hecate between Lucilla's Oblivions) is
        // passed by, left for a line of its own; the next press ends the group
        if (snap.queued && !snap.group) continue;
        break;
      }
      taken.add(j);
      const dmg = { avg: snap.avg };
      parts.push({ snap, dmg });
      if (member) {
        members.push(snap);
        mv += snap.mv;
        avg += dmg.avg;
        if (snap.groupEnd) ended = true;
      } else if (ownQueued(snap)) {
        folded.push(snap);
        mv += snap.mv;
        avg += dmg.avg;
      } else extras.push(snap);
    }
    // the row reads the member its group names (a dash group's cut press, not the dash), and a
    // group named for nothing (a marker's dash group) takes that member's own name
    const trailing = members[members.length - 1]!.dashDropped ? 0 : head.group.trailing;
    const shown = members[Math.max(0, members.length - 1 - trailing)]!;
    // a group left with one press (a summon echo's dash group, whose dash never came) is just that press
    if (members.length === 1 && !folded.length) lines.push(toLine(shown));
    else lines.push({ id: head.group.name || shown.action.name, isChain: true, parts, members: [...members, ...folded],
      snap: shown, mv, avg });
    for (const snap of extras) lines.push(toLine(snap, true));
  }
  return collapseRepeats(lines);
}

/** Fold a back-to-back run of the same triggered hit on the same slot into one `x N` line. Field
 *  summons are left alone — `collapseFields` is their fold. */
function collapseRepeats(lines: ChainGroup<Result>[]): ChainGroup<Result>[] {
  const out: ChainGroup<Result>[] = [];
  for (let i = 0; i < lines.length;) {
    const head = lines[i]!;
    const snap = head.snap;
    let j = i + 1;
    if (!head.isChain && snap.triggered && !snap.action.field) {
      while (j < lines.length) {
        const next = lines[j]!;
        if (next.isChain || !next.snap.triggered || !!next.spill !== !!head.spill || next.snap.action.field) break;
        // by name, not identity: a same-named variant reads as the same cast
        if (next.snap.action.name !== snap.action.name || next.snap.slot !== snap.slot) break;
        j++;
      }
    }
    if (j - i < 2) { out.push(head); i++; continue; }
    const run = lines.slice(i, j);
    out.push({
      id: `${snap.action.name} x${run.length}`,
      isChain: true,
      parts: run.map((l) => ({ snap: l.snap, dmg: { avg: l.avg } })),
      members: run.map((l) => l.snap),
      snap: run[run.length - 1]!.snap,
      mv: run.reduce((n, l) => n + l.mv, 0),
      avg: run.reduce((n, l) => n + l.avg, 0),
      spill: head.spill,
    });
    i = j;
  }
  return out;
}

/**
 * Display-only: one `aggregate` summary line per field opening, placed under the cast that opened
 * it (or ahead of the first hit for a field carried in from an earlier section). The hits stay
 * lines of their own, tagged with the same `fieldKey`, so totals never count the summary.
 */
export function collapseFields(sections: ChainGroup[][]): ChainGroup[][] {
  const lines = sections.flat();
  const fields = new Map<ActionField, number[]>();
  lines.forEach((l, i) => {
    const field = l.snap.action.field;
    if (!field || !hitsOf(l).every((h) => h.action.field === field)) return;
    const at = fields.get(field);
    if (at) at.push(i); else fields.set(field, [i]);
  });
  if (!fields.size) return sections;

  // a key names one opening inside this run: the same run reads the same every time
  let nextFieldKey = 0;
  const keyOf = new Map<number, string>();
  const after = new Map<number, ChainGroup[]>(), before = new Map<number, ChainGroup[]>();
  const file = (map: Map<number, ChainGroup[]>, at: number, summary: ChainGroup): void => {
    const list = map.get(at);
    if (list) list.push(summary); else map.set(at, [summary]);
  };
  for (const [field, at] of fields) {
    const opens = lines.flatMap((l, i) => (l.snap.opensFields.includes(field) ? [i] : []));
    // a hit belongs to the last opening at or before it; -1 = opened before this run's sections
    const groups = new Map<number, number[]>();
    for (const i of at) {
      let open = -1;
      for (const o of opens) { if (o > i) break; open = o; }
      const list = groups.get(open);
      if (list) list.push(i); else groups.set(open, [i]);
    }
    for (const [open, hits] of groups) {
      const key = `f${nextFieldKey++}`;
      for (const i of hits) keyOf.set(i, key);
      const parts = hits.flatMap((i) => {
        const l = lines[i]!;
        return l.members?.length ? l.parts : [{ snap: l.snap, dmg: { avg: l.avg } }];
      });
      const one = parts[0]!.snap.action.name;
      const summary: ChainGroup = {
        id: parts.every((p) => p.snap.action.name === one) ? `${one} x${parts.length}`
          : `${field.name} x${parts.length}`,
        isChain: true, aggregate: true, fieldKey: key, parts,
        members: parts.map((p) => p.snap),
        // the opening hit's: the row sits under the cast that opened the window, and a window
        // spanning a visit ends holding buffs that cast never had (Undulating Mist's ATK, bought
        // by the Iai after Hiyuki's Intro); each part still pays off its own snapshot
        snap: parts[0]!.snap,
        mv: hits.reduce((sum, i) => sum + lines[i]!.mv, 0),
        avg: hits.reduce((sum, i) => sum + lines[i]!.avg, 0),
      };
      if (open >= 0) file(after, open, summary); else file(before, hits[0]!, summary);
    }
  }

  const out: ChainGroup[][] = sections.map(() => []);
  let i = 0;
  sections.forEach((section, sec) => {
    for (const l of section) {
      for (const summary of before.get(i) ?? []) out[sec]!.push(summary);
      const key = keyOf.get(i);
      out[sec]!.push(key === undefined ? l : { ...l, fieldKey: key });
      for (const summary of after.get(i) ?? []) out[sec]!.push(summary);
      i++;
    }
  });
  return out;
}

/** `damage` dealt over `frames`, per second. */
const perSecond = (damage: number, frames: number): number => (damage * 60) / frames;

/** A run's figures: each complete rotation (the first `complete` sections) on its own, and every hit of
 *  the fight, the cut section's included, as DPS over its frames and as its whole damage. */
type RunSums = Pick<TeamRun, "total" | "bySlot" | "sectionTotals" | "sectionBySlot" | "fightTotal" | "fightBySlot"
  | "seconds">;

/** One walk over a fight's hits (all whole numbers): the run's figures off each member's own hits, or where
 *  `pick` names one, member i's variant `pick[i]`'s; member i's variants with their own hits at `src[i][v]`
 *  (-1 the run's own). `quiet` drops what a run wouldn't record. */
function sumHits(sections: HitRecord[][], complete: number, frames: number, members: Member[], pick: readonly number[]
  | null,
  src: number[][], unsafe: (i: number, v: number) => boolean,
      quiet: boolean): RunSums & { variantRuns: VariantRun[][] } {
  const nameIndex = new Map(members.map((m, i) => [m.name, i]));
  const slotIndex = new Map<string, number>(), slotNames: string[] = [];
  // per member, variant v's delta on slot k sits at `v * stride + k`: every member and the enemy fit
  const stride = members.length + 1;
  const secs = sections.map((lines) => {
    const by: number[] = [], order: number[] = [];
    let total = 0;
    const deltaBy = src.map((s) => new Float64Array(s.length * stride));
    const deltaTotal = src.map((s) => new Float64Array(s.length));
    // hits run in stretches of one member's, so each lookup is kept for the next hit
    let member: string | null = null, i: number | undefined, slot: string | null = null, k: number | undefined;
    for (const h of lines) {
      if (h.member !== member) {
        member = h.member;
        i = nameIndex.get(member);
      }
      const own = i === undefined ? null : src[i]!;
      const p = pick !== null && i !== undefined && pick[i]! >= 0 ? h.variantAvg![pick[i]!]! : h.avg;
      if (quiet && p === 0 && !own?.length) continue;
      if (h.slot !== slot) {
        slot = h.slot;
        k = slotIndex.get(slot);
      }
      if (k === undefined) {
        slotIndex.set(h.slot, k = slotNames.length);
        slotNames.push(h.slot);
        if (k >= stride) throw new Error(`teamrun.ts: more report slots than ${stride}`);
      }
      if (by[k] === undefined) {
        by[k] = 0;
        order.push(k);
      }
      by[k] = by[k]! + p;
      total += p;
      if (!own?.length || h.variantAvg === null) continue;
      const at = deltaBy[i!]!, sums = deltaTotal[i!]!;
      for (let v = 0; v < own.length; v++) {
        const s = own[v]!;
        const d = (s < 0 ? h.avg : h.variantAvg[s]!) - p;
        at[v * stride + k] = at[v * stride + k]! + d;
        sums[v] = sums[v]! + d;
      }
    }
    return { by, order, total, deltaBy, deltaTotal };
  });
  // one member's variant `v` (-1 the run's own): each section's slots and total, and the slots' wholes
  // over the complete sections, floored as the column floors them
  const figures = (i: number, v: number): RunSums => {
    const sectionTotals: number[] = [], sectionBySlot: Map<string, number>[] = [];
    const fightBySlot = new Map<string, number>(), bySlot = new Map<string, number>();
    const whole: number[] = [], wholeOrder: number[] = [];
    let fightTotal = 0;
    secs.forEach((s, sec) => {
      const delta = v < 0 ? null : s.deltaBy[i]!;
      const by = new Map<string, number>();
      for (const k of s.order) {
        const x = s.by[k]! + (delta ? delta[v * stride + k]! : 0);
        by.set(slotNames[k]!, x);
        if (whole[k] === undefined) {
          whole[k] = 0;
          wholeOrder.push(k);
        }
        whole[k] = whole[k]! + x;
      }
      const sum = v < 0 ? s.total : s.total + s.deltaTotal[i]![v]!;
      if (sec < complete) {
        sectionTotals.push(sum);
        sectionBySlot.push(by);
      }
      for (const [slot, x] of by) fightBySlot.set(slot, (fightBySlot.get(slot) ?? 0) + x);
      fightTotal += sum;
    });
    let total = 0;
    for (const k of wholeOrder) {
      const x = perSecond(whole[k]!, frames);
      bySlot.set(slotNames[k]!, x);
      total += x;
    }
    return { total, bySlot, sectionTotals, sectionBySlot, fightTotal, fightBySlot, seconds: frames / 60 };
  };
  // a variant's DPS, made now; the rest (DPR's section totals too) the first time something reads it
  const variantTotal = (i: number, v: number): number => {
    const whole: number[] = [], wholeOrder: number[] = [];
    for (let sec = 0; sec < secs.length; sec++) {
      const s = secs[sec]!, delta = s.deltaBy[i]!;
      for (const k of s.order) {
        if (whole[k] === undefined) {
          whole[k] = 0;
          wholeOrder.push(k);
        }
        whole[k] = whole[k]! + (s.by[k]! + delta[v * stride + k]!);
      }
    }
    let total = 0;
    for (const k of wholeOrder) total += perSecond(whole[k]!, frames);
    return total;
  };
  return {
    ...figures(-1, -1),
    variantRuns: src.map((own, i) => own.map((_, v) => new VariantFigures(variantTotal(i, v), frames / 60, unsafe(i, v),
      () => figures(i, v)))),
  };
}

type VariantDetail = Pick<VariantRun, "bySlot" | "sectionTotals" | "sectionBySlot" | "fightTotal" | "fightBySlot">;
/** One variant's `VariantRun`, its breakdown built on first read (`sumHits`). */
class VariantFigures implements VariantRun {
  private made: VariantDetail | null = null;
  constructor(public total: number, public seconds: number, public unsafe: boolean,
    private readonly make: () => VariantDetail) {}
  private get detail(): VariantDetail { return (this.made ??= this.make()); }
  get bySlot(): Map<string, number> { return this.detail.bySlot; }
  get sectionTotals(): number[] { return this.detail.sectionTotals; }
  get sectionBySlot(): Map<string, number>[] { return this.detail.sectionBySlot; }
  get fightTotal(): number { return this.detail.fightTotal; }
  get fightBySlot(): Map<string, number> { return this.detail.fightBySlot; }
}

/** Per team, the constant ER each member's rotation was last measured to need, and per member the
 *  need measured on each build of their own (`Combo.build`) they have run in. It is a property of
 *  the rotation and who is standing in it, not of the constant gear: the engine banks RealEnergy at
 *  a flat 100%, so what a window generated and what it generated weighted by the ER it was taken
 *  at solve for the requirement directly, and no constant ER the build carries can move it. What
 *  moves it is buffs — a member's own weapon and echoes far more than a teammate's picks — so an
 *  unrun combo is guessed off the last run of the same build, and off the team's last run only
 *  where there is none. What the build carries decides how much of it is already paid. */
const ER_LAST = new Map<string, number[]>();
const ER_SEEN = new Map<string, Map<string, number>[]>();

/** The requirement as one *combo* actually showed it, keyed by that combo — the team-level figure
 *  above is only the opening guess, and the buffs a build holds move the real one. Filled by
 *  `runTeam` off the run it just did, so a combo pays at most one corrective re-run and every read
 *  of it after is free. */
const ER_NEED_AT = new Map<string, number[]>();
const needKey = (teamKey: string, combo: Combo[]): string => `${teamKey}|${combo.map((c) => c.key).join(",")}`;

/** Per loadout and build, the least any team has measured it to need: the opening guess for a team
 *  not run yet. The least, since a guess too high costs a whole re-run and one too low only the part
 *  of a run up to the Liberation it can't fill. */
const ER_PRIOR = new WeakMap<Loadout, Map<string, number>>();

/** Per loadout, the constant ER a combo's own gear adds up to, by combo and then ER rolls — the same
 *  pieces recur across a team's combos, so this is read far more often than it is filled. */
const ER_HELD = new WeakMap<Loadout, Map<string, number[]>>();

/** The opening guess for a combo not yet run. No probe run: a team opens on the tier each kit
 *  named and the first run of it measures what was really needed (`runTeam`), which both corrects
 *  that run and becomes the guess every combo after starts from. */
export function erNeedFor(teamKey: string, members: Member[], combo: Combo[]): number[] {
  const last = ER_LAST.get(teamKey), seen = ER_SEEN.get(teamKey);
  return members.map((m, i) => seen?.[i]?.get(combo[i]!.build) ?? last?.[i] ?? ER_PRIOR.get(m.loadout)
    ?.get(combo[i]!.build) ?? 0);
}

/** Bank what a run of `combo` measured (or, with `member`, what one cast of theirs asked for). */
function remember(teamKey: string, members: Member[], combo: Combo[], need: number[], member = -1): void {
  ER_LAST.set(teamKey, need);
  let seen = ER_SEEN.get(teamKey);
  if (!seen) {
    seen = combo.map(() => new Map());
    ER_SEEN.set(teamKey, seen);
  }
  need.forEach((n, i) => {
    if (member >= 0 && member !== i) return;
    seen![i]!.set(combo[i]!.build, n);
    let prior = ER_PRIOR.get(members[i]!.loadout);
    if (!prior) ER_PRIOR.set(members[i]!.loadout, prior = new Map());
    const was = prior.get(combo[i]!.build);
    if (was === undefined || n < was) prior.set(combo[i]!.build, n);
  });
}

/** What each member's own gear, this combo's picks included, already pays towards that. */
function erHeld(m: Member, c: Combo, rolls: number): number {
  let per = ER_HELD.get(m.loadout);
  if (!per) {
    per = new Map();
    ER_HELD.set(m.loadout, per);
  }
  let byRolls = per.get(c.key);
  if (!byRolls) per.set(c.key, (byRolls = []));
  const hit = byRolls[rolls];
  if (hit !== undefined) return hit;
  // constant stats are one piece's own, so the pieces' ER sums — and each is priced once (`gearEr`)
  let held = 0;
  for (const g of m.loadout.pieces(c.weapon, c.echo, c.mainstat, c.sequence, c.matrix !== null, c.highSubs,
    rolls)) held += gearEr(g);
  byRolls[rolls] = held;
  return held;
}

/** How many ER rolls each member's spread has to carry under this combo. Can come back higher than
 *  any spread can pay — `shortOf` is what tests that, and the solver drops those combos rather
 *  than the team, since a sonata or mainslot carrying ER often covers what the rotation needs. */
export function erRollsFor(teamKey: string, members: Member[], combo: Combo[]): number[] {
  const need = ER_NEED_AT.get(needKey(teamKey, combo)) ?? erNeedFor(teamKey, members, combo);
  return members.map((m, i) => erRollsWanted(m, combo[i]!, need[i] ?? 0));
}

/** One member's ER rolls under one combo, given the requirement `need` — or the kit's own minimum
 *  (`Loadout.minEr`), where that is the higher — each priced at the spread the combo wears. */
function erRollsWanted(m: Member, c: Combo, need: number): number {
  const base = (c.highSubs ? m.loadout.highSubstat : m.loadout.substat).tiers[0]!.rolls;
  need = Math.max(need, m.loadout.minEr);
  if (!need) return base;
  return base + Math.max(0, Math.ceil((need - erHeld(m, c, base) - ER_TOLERANCE) / erRollValue(c.highSubs)));
}

/** How much constant ER one piece carries — the mainstat sweep compares two picks by this rather
 *  than pricing a whole combo for each. Per Buff, so it is computed once for the whole solve. */
const GEAR_ER = new WeakMap<Gear, number>();
export function gearEr(gear: Gear): number {
  let er = GEAR_ER.get(gear);
  if (er === undefined) {
    er = menuStats([gear]).reduce((n, e) => n + (e.stat === Stat.ER ? e.value : 0), 0);
    GEAR_ER.set(gear, er);
  }
  return er;
}

/** Per loadout and combo, the Crit Rate its pieces show on the character screen at each ER tier. */
const CR_HELD = new WeakMap<Loadout, Map<string, number[]>>();
function crHeld(m: Member, c: Combo, rolls: number): number {
  let per = CR_HELD.get(m.loadout);
  if (!per) CR_HELD.set(m.loadout, (per = new Map()));
  let byRolls = per.get(c.key);
  if (!byRolls) per.set(c.key, (byRolls = []));
  const hit = byRolls[rolls];
  if (hit !== undefined) return hit;
  const held = menuStats(m.loadout.pieces(c.weapon, c.echo, c.mainstat, c.sequence, c.matrix !== null, c.highSubs,
    rolls))
    .reduce((n, e) => n + (e.stat === Stat.CritRate ? e.value : 0), 0);
  byRolls[rolls] = held;
  return held;
}

/** What keeps each member off this combo, or null: "er" where the ER it asks for (the bar's, or
 *  the kit's `minEr`) is past what a spread carries, "cr" where the character screen's Crit Rate
 *  is under the kit's `minCritRate`. */
export function shortOf(teamKey: string, members: Member[], combo: Combo[]): ("er" | "cr" | null)[] {
  const rolls = erRollsFor(teamKey, members, combo);
  return members.map((m, i) => {
    const l = m.loadout;
    const { tiers } = combo[i]!.highSubs ? l.highSubstat : l.substat;
    if (rolls[i]! > tiers[tiers.length - 1]!.rolls) return "er";
    if (l.minCritRate && crHeld(m, combo[i]!, rolls[i]!) < l.minCritRate) return "cr";
    return null;
  });
}

/** `run` warned where a member can't fund its combo (`shortOf`), its figures left standing. */
export function withShort<T extends TeamRun>(run: T): T {
  const short = shortOf(run.teamKey, run.members, run.combo);
  const i = short.findIndex((s) => s !== null);
  if (i < 0) return run;
  const m = run.members[i]!, l = m.loadout, c = run.combo[i]!, { tiers } = c.highSubs ? l.highSubstat : l.substat;
  run.warning = short[i] === "cr"
    ? `${m.name} on ${c.mainstat.name} shows under their ${l.minCritRate}% Crit Rate`
    : `${m.name} on ${c.mainstat.name} cannot fill their Energy bar using ${tiers[tiers.length - 1]!.rolls} ER rolls.`;
  return run;
}

/** What each member's Liberation actually needed over this run — the same solve `erNeedFor` does,
 *  read off the slots the run left behind rather than off a probe. Independent of the ER the build
 *  was wearing: the constant it ran at comes back out of the buffed term. */
function measureNeed(members: Member[], _combo: Combo[], state: State): number[] {
  return members.map((m, i) => (m.loadout.resonator.maxEnergy ? state.slots[i]!.erWorst : 0));
}

/** What `alt` on `altSpread` wears in place of `c`'s pieces on `spread`: the same build but for
 *  constant-stat pieces (the five echoes, an echo set's 2pc), which is what lets one run score it as a
 *  variant of the other. */
function swapsOf(l: Loadout, c: Combo, alt: Combo, spread: Spread, altSpread: Spread): PieceSwap[] {
  const from = l.echoes.pieces(c.echo, c.mainstat, spread), to = l.echoes.pieces(alt.echo, alt.mainstat, altSpread);
  const same = from.length === to.length && c.weapon === alt.weapon && c.sequence === alt.sequence &&
    c.matrix === alt.matrix && c.highSubs === alt.highSubs;
  const swaps: PieceSwap[] = [];
  for (let k = 0; same && k < from.length; k++) {
    if (from[k] === to[k]) continue;
    if (!from[k]!.constantOnly || !to[k]!.constantOnly) break;
    swaps.push([from[k]!, to[k]!]);
  }
  if (!same || swaps.length !== from.filter((g, k) => g !== to[k]) .length)
    throw new Error(`teamrun.ts: ${alt.key} is no constant-stat variant of ${c.key}`);
  return swaps;
}

/** `combo` with member `i`'s replaced by `alt` — the combo one of their variants stands for. */
const variantCombo = (combo: Combo[], i: number, alt: Combo): Combo[] => combo.map((c, j) => (j === i ? alt : c));

/** The ER rolls member `i` would be asked on `alt` in place of their pick — `erRollsFor()`'s own figure
 *  for them, the alt combo's requirement first set to `measured` where none is on record. */
function askedOf(teamKey: string, members: Member[], combo: Combo[], i: number, alt: Combo,
    measured: number[]): number {
  const altKey = needKey(teamKey, variantCombo(combo, i, alt));
  let need = ER_NEED_AT.get(altKey);
  if (!need) ER_NEED_AT.set(altKey, (need = measured));
  return erRollsWanted(members[i]!, alt, need[i] ?? 0);
}

/** A run that threw: the build it threw on (`runTeam`), which the solve's errored row then wears. */
export interface RunError extends Error { combo?: Combo[]; }

/** How many rotations a fight plays, the opener first; it ends on the last one's Outro or swap. */
const FIGHT_ROTATIONS = 4;

/** @param trace  keep per-entry traces and the resolved lines (the detail page); off for the bulk pass.
 *  @param variants  per member, combos differing from `combo` in that member's main stat alone, to
 *  score as engine variants of it (not with `trace`).
 *  @param sections  how many rotations the fight plays: 1 is the opener alone (a timing bench); left
 *  out, `FIGHT_ROTATIONS`. */
export function runTeam(teamKey: string, members: Member[], combo: Combo[], trace = false, variants: (Combo[] | null)[]
    | null = null, sections = FIGHT_ROTATIONS): TeamRun {
  // a solo team only benches an opener: past it, its Outro hands back to someone who never left
  if (members.length < 2 && sections > 1)
    throw new Error(`${teamKey}: a team of one plays its opener alone, not ${sections} rotations`);
  // restored, not cleared: `erRollsFor` probes a team by running it, and that run sits *inside* the
  // traced one that triggered it — clearing here would leave the outer run untraced from then on
  const outer = ctx.tracing;
  setTracing(trace);
  try {
    // Each attempt equips the tier the requirement known so far asks for. A Liberation that fires
    // on a bar that tier could never fill abandons the run where it stands (evaluate's ER_SHORT)
    // rather than finishing it, and the next attempt wears what that cast wanted — strictly more,
    // so the loop climbs. A run that finishes measures what it really needed, and one that wore
    // more than that is run again on the tier it measured: what a run reports is always the tier
    // `erRollsFor` names for it afterwards, whatever guess it started from. At the top tier there
    // is nothing left to climb to, so the run finishes short, which is what `shortOf` reports.
    // `floor` keeps a climb from being undone by the descent — they disagree only by rounding.
    const floor = members.map(() => 0);
    let reshown = false;
    const top = (m: Member): number => m.loadout.substat.tiers[m.loadout.substat.tiers.length - 1]!.rolls;
    for (;;) {
      const key = needKey(teamKey, combo);
      const known = ER_NEED_AT.has(key);
      const worn = erRollsFor(teamKey, members, combo).map((r, i) => Math.max(r, floor[i]!));
      const guard = members.map((m, i) => !combo[i]!.highSubs && worn[i]! < top(m));
      let run: TeamRun;
      try {
        run = runTeamInner(teamKey, members, combo, trace, variants, worn, guard, false, sections);
      } catch (e) {
        if (e !== ER_SHORT) {
          // the build that threw, for the solve's errored row; a nested run's own stands
          if (e instanceof Error) (e as RunError).combo ??= combo;
          throw e;
        }
        // the cast that gave up says what it wanted; raise that member and equip again
        const at = members.findIndex((m) => m.name === ER_SHORT.member);
        const raised = (ER_NEED_AT.get(key) ?? erNeedFor(teamKey, members, combo)).slice();
        raised[at] = Math.max(raised[at] ?? 0, ER_SHORT.need);
        remember(teamKey, members, combo, raised, at);
        if (known) ER_NEED_AT.set(key, raised);
        floor[at] = erRollsFor(teamKey, members, combo)[at]!;
        continue;
      }
      // a run that finished tells us what it really needed, so every combo after starts from there
      const measured = run.state ? measureNeed(members, combo, run.state) : null;
      if (run.base) run.base.measured = measured;
      if (measured && !known) {
        ER_NEED_AT.set(key, measured);
        remember(teamKey, members, combo, measured);
      }
      if (measured) {
        const asked = erRollsFor(teamKey, members, combo);
        const over = members.some((m, i) => !combo[i]!.highSubs && m.loadout.substat.at(Math.max(asked[i]!,
          floor[i]!)) !== m.loadout.substat.at(worn[i]!));
        if (over) continue;
        // an Energy column read off a guess at the requirement runs once more on the measured one
        const stale = run.state!.slots.some((s, i) => s.shownEr !== shownErOf(members[i]!, measured[i]!, s.constEr));
        if (trace && stale && !reshown) {
          reshown = true;
          ER_NEED_AT.set(key, measured);
          continue;
        }
      }
      // A variant wore the tier the requirement known before the run asked of it, so one that ends
      // up on another tier than a run of its own would — the one the measurement names, since it
      // has the same buffs and so the same need — is scored for real instead. Every alt combo is
      // known on the same terms as this one, which is what that run of its own reads.
      if (variants && measured) {
        members.forEach((m, i) => {
          const alts = variants[i];
          if (!alts?.length) return;
          const slot = run.state!.slots[i]!;
          alts.forEach((alt, v) => {
            const asked = askedOf(teamKey, members, combo, i, alt, measured);
            if (!alt.highSubs && m.loadout.substat.at(asked) !== m.loadout.substat.at(slot.variantRolls[v]!))
              run.variantRuns[i]![v]!.unsafe = true;
          });
        });
      }
      return withShort(run);
    }
  } finally {
    setTracing(outer);
  }
}

/**
 * The run `combo` would get, read off `from`'s fight instead of fought again — every member on
 * `from`'s own pick or on one of the builds it carried as variants, where a constant-stat piece only
 * ever changes its wearer's figures. Only where that run would be `from`'s very fight: every variant
 * leaned on one the engine vouched for (its rows re-run dry where a hook read what it moves), every
 * member wearing the substat piece `from`'s rows wore, and no Liberation of `from`'s asking more than
 * a member moving gear ER would wear (a run there gives up and climbs; a constant ER shift moves no
 * ask). The ER bookkeeping such a run makes is made here as `runTeam` makes it, so what comes after
 * reads the same.
 * `variants`: what the run would carry, as `runTeam` takes them. Null where it must be fought — after
 * the bookkeeping of a first attempt that would be run again lower, which `runTeam` then picks up.
 */
export function deriveRun(teamKey: string, members: Member[], combo: Combo[], from: TeamRun,
    variants: (Combo[] | null)[] | null): TeamRun | null {
  const b = from.base;
  if (!b || !b.measured) return null;
  // each member on `from`'s own pick (-1), else the variant it carried for this one
  const pick: number[] = [];
  for (let j = 0; j < members.length; j++) {
    const c = combo[j]!;
    if (c.key === from.combo[j]!.key) {
      pick.push(-1);
      continue;
    }
    const v = b.alts[j]?.findIndex((a) => a.key === c.key) ?? -1;
    if (v < 0 || b.engineUnsafe[j]![v]) return null;
    pick.push(v);
  }
  // the substat spread a row of `from` wore: its own build's, or a variant's own
  const rowPiece = (j: number, v: number): Spread => {
    const l = members[j]!.loadout, c = from.combo[j]!;
    return v < 0 || c.highSubs ? l.spread(c.highSubs, b.worn[j]!) : l.substat.at(b.rolls[j]![v]!);
  };
  // the first attempt wears what the requirement known now asks, as `runTeam`'s does
  const key = needKey(teamKey, combo);
  const known = ER_NEED_AT.has(key);
  const worn = erRollsFor(teamKey, members, combo);
  for (let j = 0; j < members.length; j++) {
    if (members[j]!.loadout.spread(combo[j]!.highSubs, worn[j]!) !== rowPiece(j, pick[j]!)) return null;
  }
  // a piece moving gear ER moves the constant each Liberation is held to: where one of `from`'s asks
  // (unmoved by a constant shift) is past it, a real run would give up (ER_SHORT), so it is fought
  for (let j = 0; j < members.length; j++) {
    const m = members[j]!, c = combo[j]!;
    if (pick[j]! < 0 || c.highSubs) continue;
    const held = erHeld(m, c, worn[j]!);
    if (held === erHeld(m, from.combo[j]!, worn[j]!)) continue;
    if (worn[j]! >= m.loadout.substat.tiers[m.loadout.substat.tiers.length - 1]!.rolls) continue;
    if (b.wants[j]!.some((w) => w > held + ER_TOLERANCE + 1e-9)) return null;
  }
  // ...and its variants the rolls `runTeamInner` hands them, off the same rows of `from`
  const source: number[][] = [];
  const variantRolls: number[][] = [];
  if (variants) {
    const own = ER_NEED_AT.get(key) ?? erNeedFor(teamKey, members, combo);
    for (let i = 0; i < members.length; i++) {
      const m = members[i]!, alts = variants[i] ?? [];
      source.push([]);
      variantRolls.push([]);
      for (const alt of alts) {
        const rolls = erRollsWanted(m, alt, (ER_NEED_AT.get(needKey(teamKey, variantCombo(combo, i, alt))) ?? own)[i] ??
          0);
        const src = alt.key === from.combo[i]!.key ? -1 : b.alts[i]?.findIndex((a) => a.key === alt.key) ?? -1;
        if (src < 0 && alt.key !== from.combo[i]!.key) return null;
        const piece = combo[i]!.highSubs ? m.loadout.spread(true, worn[i]!) : m.loadout.substat.at(rolls);
        if (piece !== rowPiece(i, src)) return null;
        source[i]!.push(src);
        variantRolls[i]!.push(rolls);
      }
    }
  }
  // the attempt has finished: what it measured is `from`'s, the same fight on the same pieces
  const measured = b.measured;
  if (!known) {
    ER_NEED_AT.set(key, measured);
    remember(teamKey, members, combo, measured);
  }
  const asked = erRollsFor(teamKey, members, combo);
  if (members.some((m, i) => !combo[i]!.highSubs && m.loadout.substat.at(asked[i]!) !== m.loadout.substat.at(worn[i]!)))
    return null;

  // judged as `runTeam` judges a variant after the run: the engine's verdict on the rows it reads,
  // and the tier its own combo asks for against the one it wore
  const unsafe = members.map((m, i) => (variants?.[i] ?? []).map((alt, v) => {
    const askedAlt = askedOf(teamKey, members, combo, i, alt, measured);
    const src = source[i]![v]!;
    return (src >= 0 && b.engineUnsafe[i]![src]!) ||
      (!alt.highSubs && m.loadout.substat.at(askedAlt) !== m.loadout.substat.at(variantRolls[i]![v]!));
  }));
  const { variantRuns, ...sums } = sumHits(b.hits, b.complete, b.frames, members, pick,
    members.map((_, i) => (variants?.[i]?.length ? source[i]! : [])),
    (i, v) => unsafe[i]![v]!, true);
  return withShort({
    state: from.state, teamKey, members, combo, rotationLines: null, ...sums, sectionSeconds: from.sectionSeconds,
      variantRuns,
  });
}

/** The constant ER a traced run's Energy column reads at: exactly what its spends ask (or the kit's
 *  own minimum, if higher), where the build wears more — -1, the bar as worn, where nothing asks or
 *  the build falls short, so a shortfall still reads red. */
const shownErOf = (m: Member, need: number, worn: number): number => {
  // a hair over, so the hit-by-hit sum can't land a float's width under empty and read "-0.00"
  const at = Math.max(need, m.loadout.minEr) + 1e-6;
  return need > 0 && at < worn ? at : -1;
};

/** One run of exactly the build `combo` wears: the ER tiers its requirement already names, the guard
 *  off, nothing climbed or recorded. `extra[i]` is worn on top of member `i`'s pieces, which moves their
 *  stats but never what their Liberations ask (the page's Substat Value). */
export function runFixed(teamKey: string, members: Member[], combo: Combo[], extra: Gear[][] = []): TeamRun {
  const outer = ctx.tracing;
  setTracing(false);
  try {
    return runTeamInner(teamKey, members, combo, false, null, erRollsFor(teamKey, members, combo), [], false,
      FIGHT_ROTATIONS, extra);
  } finally {
    setTracing(outer);
  }
}

function runTeamInner(teamKey: string, members: Member[], combo: Combo[], trace: boolean, variants: (Combo[] | null)[]
    | null, erRolls = erRollsFor(teamKey, members, combo), guard: boolean[] = [], replay = false,
    count = FIGHT_ROTATIONS, extra: Gear[][] = []): TeamRun {
  // ahead of the fight: the first ask of a team searches its placement, fighting it on runs of its own
  const holds = breakPlan(teamKey, members, combo, runTeam);
  const state = new State(members.map((m) => m.name));
  // this combo's requirement as known now, read once for every member's variants
  let own: number[] | undefined;
  members.forEach((m, i) => {
    state.active = i;
    const c = combo[i]!;
    withTeam(state, () => {
      for (const g of m.loadout.pieces(c.weapon, c.echo, c.mainstat, c.sequence, c.matrix !== null, c.highSubs,
        erRolls[i])) equip(g, 1);
      for (const g of extra[i] ?? []) equip(g, 1);
    });
    state.slots[i]!.constEr = erHeld(m, c, erRolls[i]!);
    if (trace) {
      const need = (ER_NEED_AT.get(needKey(teamKey, combo)) ?? erNeedFor(teamKey, members, combo))[i] ?? 0;
      state.slots[i]!.shownEr = shownErOf(m, need, state.slots[i]!.constEr);
    }
    state.slots[i]!.erGuard = guard[i] ?? false;
    const alts = variants?.[i];
    if (alts?.length) {
      const slot = state.slots[i]!;
      slot.variantAt = new Map();
      slot.variantUnsafe = alts.map(() => false);
      // a piece carrying ER moves the tier the spread wears, so each variant's echoes wear its own
      // tier — at the rolls the requirement known so far asks.
      // A variant has this build's buffs and so its need: where its own combo is not yet known,
      // this one's measurement is the guess, ahead of the team's
      const worn = m.loadout.spread(c.highSubs, erRolls[i]!);
      own ??= ER_NEED_AT.get(needKey(teamKey, combo)) ?? erNeedFor(teamKey, members, combo);
      const known = own;
      slot.variantRolls = alts.map((alt) => erRollsWanted(m, alt,
        (ER_NEED_AT.get(needKey(teamKey, variantCombo(combo, i, alt))) ?? known)[i] ?? 0));
      slot.variants = alts.map((alt, v) => swapsOf(m.loadout, c, alt, worn, c.highSubs ? worn
        : m.loadout.substat.at(slot.variantRolls[v]!)));
    }
  });
  state.active = 0;
  // the enemy is equipped like a member: the Tune Break resonator fires the break itself (tunebreak.ts)
  withTeam(state, () => equipEnemy(TUNE_BREAK_ENEMY));
  if (holds) placeBreaks(state, holds);

  // one continuous fight, the opener first: `count` rotations, ending on the last one's handoff
  const { sections, starts, end: frames, complete, blind } = runRotations(state,
    members.map((m, i) => m.loadout.rotationAt(combo[i]!.sequence)), count);
  // a handoff that went blind is played again, every visit's successor known by now
  if (blind && !replay) return runTeamInner(teamKey, members, combo, trace, variants, erRolls, guard, true, count,
    extra);
  if (trace) settleGauges(sections.flat() as ResolvedSnapshot[]);
  // the report's lines, which only a traced run hands back: the whole fight
  const rotationLines = trace ? sections.map(toLines) : null;
  const sectionSeconds = starts.slice(0, complete).map((at, k) => ((starts[k + 1] ?? frames) - at) / 60);

  // a rotation's damage is the hits landing inside its frames, swap to swap, whatever row shows them
  const hits: HitRecord[][] = starts.map(() => []);
  for (const h of state.hits) {
    // an Outro's own hits land past the handoff it makes: the next rotation's, or none for the last
    const outro = !!h.res && isGenre(h.res.action, Genre.Outro);
    if (h.at > frames || (outro && h.at === frames)) {
      h.res = null;
      continue;
    }
    let k = 0;
    while (k + 1 < starts.length && h.at >= starts[k + 1]!) k++;
    // any other hit on the very frame a rotation closes (its closing handoff) stays in that rotation
    if (k > 0 && h.at === starts[k] && !outro && h.res?.section === k - 1) k--;
    h.res = null;
    hits[k]!.push(h);
  }
  const { total, bySlot, sectionTotals, sectionBySlot, fightTotal, fightBySlot, seconds, variantRuns } = sumHits(hits,
    complete, frames, members,
    null, members.map((_, i) => (variants?.[i] ?? []).map((_, v) => v)), (i, v) => state.slots[i]!.variantUnsafe[v]!,
      false);
  const base: VariantBase | undefined = variants ? {
    hits, complete, frames, worn: erRolls.slice(), alts: variants, measured: null,
      wants: state.slots.map((s) => s.erWants),
    rolls: state.slots.map((s, i) => (variants[i]?.length ? s.variantRolls.slice() : [])),
    engineUnsafe: state.slots.map((s, i) => (variants[i]?.length ? s.variantUnsafe.slice() : [])),
  } : undefined;

  // a traced run's results are the full snapshots (see `Result`), which the report's own folds read
  return {
    state, teamKey, members, combo, rotationLines: rotationLines && collapseFields(rotationLines as ChainGroup[][]),
    total, bySlot, sectionTotals, sectionBySlot, fightTotal, fightBySlot, seconds, sectionSeconds, variantRuns, base,
  };
}

/** A row's figures as plain data a worker can post back: `TeamRun`'s own, Maps as entries. */
export interface RowScore {
  total: number; bySlot: [string, number][]; sectionTotals: number[]; sectionBySlot: [string, number][][];
  fightTotal: number; fightBySlot: [string, number][]; seconds: number; sectionSeconds?: number[];
  /** A solve that threw: every figure 0, the row kept so its team can still be opened. */
  error?: string;
  /** `TeamRun.warning`. */
  warning?: string;
}
/** The score a team whose solve threw stands on. */
export const errorScore = (error: string): RowScore => ({
  total: 0, bySlot: [], sectionTotals: [], sectionBySlot: [], fightTotal: 0, fightBySlot: [], seconds: 0,
    sectionSeconds: [], error,
});

export const scoreOf = (run: TeamRun): RowScore => ({
  total: run.total, bySlot: [...run.bySlot], sectionTotals: run.sectionTotals,
    sectionBySlot: run.sectionBySlot.map((by) => [...by]),
  fightTotal: run.fightTotal, fightBySlot: [...run.fightBySlot], seconds: run.seconds,
    sectionSeconds: run.sectionSeconds, ...(run.warning !== undefined ? { warning: run.warning } : {}),
});

export const runFromScore = (teamKey: string, members: Member[], combo: Combo[], score: RowScore): TeamRun => ({
  state: null, teamKey, members, combo, rotationLines: null, variantRuns: [],
  total: score.total, bySlot: new Map(score.bySlot), sectionTotals: score.sectionTotals,
  sectionBySlot: score.sectionBySlot.map((by) => new Map(by)),
  fightTotal: score.fightTotal, fightBySlot: new Map(score.fightBySlot), seconds: score.seconds,
  // a score saved before it: each rotation the average of the time they took
  sectionSeconds: score.sectionSeconds ?? score.sectionTotals.map(() => score.seconds / Math.max(1,
    score.sectionTotals.length)),
  ...(score.error !== undefined ? { error: score.error } : {}),
  ...(score.warning !== undefined ? { warning: score.warning } : {}),
});

/** `runTeam()` traced, for the detail page: a fight that throws still hands back its log as far as it
 *  got, its figures 0 and the error kept. One that threw before any rotation played throws as before. */
export function runTeamTraced(teamKey: string, members: Member[], combo: Combo[]): TeamRun {
  try {
    return runTeam(teamKey, members, combo, true);
  } catch (e) {
    const fight = (e as FightError).fight;
    if (!fight) throw e;
    const sections = fight.sections as ResolvedSnapshot[][];
    settleGauges(sections.flat());
    console.warn(`${teamKey}: the fight threw; showing its log as far as it got\n${(e as Error).stack ?? e}`);
    return {
      state: fight.state, teamKey, members, combo,
        rotationLines: collapseFields(sections.map(toLines) as ChainGroup[][]),
      total: 0, bySlot: new Map(), sectionTotals: [], sectionBySlot: [], fightTotal: 0, fightBySlot: new Map(),
        seconds: 0,
      sectionSeconds: [], variantRuns: [], error: e instanceof Error ? e.message : String(e),
    };
  }
}
