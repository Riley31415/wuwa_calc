import type { Gear } from "../engine/def/gear.js";
import type { Loadout } from "../engine/def/loadout.js";
import { State } from "../engine/state/state.js";
import type { HitRecord } from "../engine/state/state.js";
import type { PieceSwap } from "../engine/state/member.js";
import { withTeam, setTracing, isCast } from "../engine/hooks/context.js";
import { equip, equipEnemy, menuStats } from "../engine/state/setup.js";
import { settleGauges, rowName } from "../engine/score/result.js";
import type { ChainGroup, Result, ResolvedSnapshot } from "../engine/score/result.js";
import { ER_SHORT, ER_TOLERANCE } from "../engine/state/gauges.js";
import { runRotations } from "../engine/play/fight.js";
import type { FightError } from "../engine/play/fight.js";
import type { ActionField } from "../engine/def/field.js";
import { TUNE_BREAK_ENEMY, placeBreaks } from "../engine/def/tunebreak.js";
import { breakPlan } from "./breakplan.js";
import { erRollValue } from "../echoes/substats.js";
import type { Spread } from "../echoes/substats.js";
import { Stat, Cast } from "../engine/def/stats.js";
import { ctx } from "../engine/state/runtime.js";
import type { Report } from "../page/report.js";
import type { EnergyNeed } from "../page/model.js";
import type { Member, Combo } from "./solver.js";

export interface TeamRun {
  state: State | null;
  error?: string;
  warning?: string;
  teamKey: string;
  members: Member[];
  combo: Combo[];
  rotationLines: ChainGroup[][] | null;
  total: number;
  bySlot: Map<string, number>;
  sectionTotals: number[];
  sectionBySlot: Map<string, number>[];
  fightTotal: number;
  fightBySlot: Map<string, number>;
  seconds: number;
  sectionSeconds: number[];
  variantRuns: VariantRun[][];
  detail?: { report: Report; needs: Map<string, EnergyNeed> };
  base?: VariantBase;
}

export interface VariantBase {
  hits: HitRecord[][];
  complete: number;
  frames: number;
  worn: number[];
  alts: (Combo[] | null)[];
  rolls: number[][];
  engineUnsafe: boolean[][];
  measured: number[] | null;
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

export const hitsOf = <S extends Result>(line: ChainGroup<S>): S[] => (line.members?.length ? line.members
  : [line.snap]);

const toLine = (snap: Result, spill = false): ChainGroup<Result> =>
  ({ id: rowName(snap), isChain: false, parts: [], snap, mv: snap.mv, avg: snap.avg, spill });

function toLines(snaps: Result[]): ChainGroup<Result>[] {
  const lines: ChainGroup<Result>[] = [];
  const taken = new Set<number>();
  for (let i = 0; i < snaps.length; i++) {
    if (taken.has(i)) continue;
    const head = snaps[i]!;
    if (!head.group) { lines.push(toLine(head)); continue; }
    const parts: ChainGroup<Result>["parts"] = [];
    const members: Result[] = [], extras: Result[] = [], folded: Result[] = [];
    const ownQueued = (snap: Result): boolean => snap.member === head.member
      && members.some((m) => m.action.name === snap.source?.name);
    let mv = 0, avg = 0, ended = false;
    for (let j = i; j < snaps.length; j++) {
      if (taken.has(j)) continue;
      const snap = snaps[j]!;
      const member = !ended && snap.group === head.group;
      if (!member && snap.groupSpill !== head.group && (snap.group || !ownQueued(snap))) {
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
    const trailing = members[members.length - 1]!.dodgeDropped ? 0 : head.group.trailing;
    const shown = members[Math.max(0, members.length - 1 - trailing)]!;
    if (members.length === 1 && !folded.length) lines.push(toLine(shown));
    else lines.push({ id: head.group.name || shown.action.name, isChain: true, parts, members: [...members, ...folded],
      snap: shown, mv, avg });
    for (const snap of extras) lines.push(toLine(snap, true));
  }
  return collapseRepeats(lines);
}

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

  let nextFieldKey = 0;
  const keyOf = new Map<number, string>();
  const after = new Map<number, ChainGroup[]>(), before = new Map<number, ChainGroup[]>();
  const file = (map: Map<number, ChainGroup[]>, at: number, summary: ChainGroup): void => {
    const list = map.get(at);
    if (list) list.push(summary); else map.set(at, [summary]);
  };
  for (const [field, at] of fields) {
    const opens = lines.flatMap((l, i) => (l.snap.opensFields.includes(field) ? [i] : []));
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

const perSecond = (damage: number, frames: number): number => (damage * 60) / frames;

type RunSums = Pick<TeamRun, "total" | "bySlot" | "sectionTotals" | "sectionBySlot" | "fightTotal" | "fightBySlot"
  | "seconds">;

function sumHits(sections: HitRecord[][], complete: number, frames: number, members: Member[], pick: readonly number[]
  | null,
  src: number[][], unsafe: (i: number, v: number) => boolean,
      quiet: boolean): RunSums & { variantRuns: VariantRun[][] } {
  const nameIndex = new Map(members.map((m, i) => [m.name, i]));
  const slotIndex = new Map<string, number>(), slotNames: string[] = [];
  const stride = members.length + 1;
  const secs = sections.map((lines) => {
    const by: number[] = [], order: number[] = [];
    let total = 0;
    const deltaBy = src.map((s) => new Float64Array(s.length * stride));
    const deltaTotal = src.map((s) => new Float64Array(s.length));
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

// The need moves with buffs, never with the constant ER worn, so an unrun combo is guessed off
// the last run of the same build, then off the team's last run.
const ER_LAST = new Map<string, number[]>();
const ER_SEEN = new Map<string, Map<string, number>[]>();

const ER_NEED_AT = new Map<string, number[]>();
const needKey = (teamKey: string, combo: Combo[]): string => `${teamKey}|${combo.map((c) => c.key).join(",")}`;

const ER_PRIOR = new WeakMap<Loadout, Map<string, number>>();

const ER_HELD = new WeakMap<Loadout, Map<string, number[]>>();

export function erNeedFor(teamKey: string, members: Member[], combo: Combo[]): number[] {
  const last = ER_LAST.get(teamKey), seen = ER_SEEN.get(teamKey);
  return members.map((m, i) => seen?.[i]?.get(combo[i]!.build) ?? last?.[i] ?? ER_PRIOR.get(m.loadout)
    ?.get(combo[i]!.build) ?? 0);
}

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
  let held = 0;
  for (const g of m.loadout.pieces(c.weapon, c.echo, c.mainstat, c.sequence, c.matrix !== null, c.highSubs,
    rolls)) held += gearEr(g);
  byRolls[rolls] = held;
  return held;
}

export function erRollsFor(teamKey: string, members: Member[], combo: Combo[]): number[] {
  const need = ER_NEED_AT.get(needKey(teamKey, combo)) ?? erNeedFor(teamKey, members, combo);
  return members.map((m, i) => erRollsWanted(m, combo[i]!, need[i] ?? 0));
}

function erRollsWanted(m: Member, c: Combo, need: number): number {
  const base = (c.highSubs ? m.loadout.highSubstat : m.loadout.substat).tiers[0]!.rolls;
  need = Math.max(need, m.loadout.minEr);
  if (!need) return base;
  return base + Math.max(0, Math.ceil((need - erHeld(m, c, base) - ER_TOLERANCE) / erRollValue(c.highSubs)));
}

const GEAR_ER = new WeakMap<Gear, number>();
export function gearEr(gear: Gear): number {
  let er = GEAR_ER.get(gear);
  if (er === undefined) {
    er = menuStats([gear]).reduce((n, e) => n + (e.stat === Stat.ER ? e.value : 0), 0);
    GEAR_ER.set(gear, er);
  }
  return er;
}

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

function measureNeed(members: Member[], _combo: Combo[], state: State): number[] {
  return members.map((m, i) => (m.loadout.resonator.maxEnergy ? state.slots[i]!.erWorst : 0));
}

function swapsOf(l: Loadout, c: Combo, alt: Combo, spread: Spread, altSpread: Spread): PieceSwap[] {
  const from = l.echoes.pieces(c.echo, c.mainstat, spread), to = l.echoes.pieces(alt.echo, alt.mainstat, altSpread);
  const same = from.length === to.length && c.weapon === alt.weapon && c.sequence === alt.sequence &&
    c.rotation === alt.rotation && c.matrix === alt.matrix && c.highSubs === alt.highSubs;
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

const variantCombo = (combo: Combo[], i: number, alt: Combo): Combo[] => combo.map((c, j) => (j === i ? alt : c));

function askedOf(teamKey: string, members: Member[], combo: Combo[], i: number, alt: Combo,
    measured: number[]): number {
  const altKey = needKey(teamKey, variantCombo(combo, i, alt));
  let need = ER_NEED_AT.get(altKey);
  if (!need) ER_NEED_AT.set(altKey, (need = measured));
  return erRollsWanted(members[i]!, alt, need[i] ?? 0);
}

export interface RunError extends Error { combo?: Combo[]; }

const FIGHT_ROTATIONS = 4;

export function runTeam(teamKey: string, members: Member[], combo: Combo[], trace = false, variants: (Combo[] | null)[]
    | null = null, sections = FIGHT_ROTATIONS): TeamRun {
  if (members.length < 2 && sections > 1)
    throw new Error(`${teamKey}: a team of one plays its opener alone, not ${sections} rotations`);
  // Restored, not cleared: a run can sit inside a traced one.
  const outer = ctx.tracing;
  setTracing(trace);
  try {
    // Climbs on ER_SHORT to the tier the failing cast asked for, and comes down to the tier a
    // finished run measured. `floor` keeps the descent from undoing a climb.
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
          if (e instanceof Error) (e as RunError).combo ??= combo;
          throw e;
        }
        const at = members.findIndex((m) => m.name === ER_SHORT.member);
        const raised = (ER_NEED_AT.get(key) ?? erNeedFor(teamKey, members, combo)).slice();
        raised[at] = Math.max(raised[at] ?? 0, ER_SHORT.need);
        remember(teamKey, members, combo, raised, at);
        if (known) ER_NEED_AT.set(key, raised);
        floor[at] = erRollsFor(teamKey, members, combo)[at]!;
        continue;
      }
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
        const stale = run.state!.slots.some((s, i) => s.shownEr !== shownErOf(members[i]!, measured[i]!, s.constEr));
        if (trace && stale && !reshown) {
          reshown = true;
          ER_NEED_AT.set(key, measured);
          continue;
        }
      }
      // A variant that ends up on another substat tier than the one it wore is scored for real instead.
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

// Reads `combo`'s run off `from`'s fight, only where it would be that very fight: vouched
// variants, same substat pieces, no Liberation a real run would give up on. Else null: fight it.
export function deriveRun(teamKey: string, members: Member[], combo: Combo[], from: TeamRun,
    variants: (Combo[] | null)[] | null): TeamRun | null {
  const b = from.base;
  if (!b || !b.measured) return null;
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
  const rowPiece = (j: number, v: number): Spread => {
    const l = members[j]!.loadout, c = from.combo[j]!;
    return v < 0 || c.highSubs ? l.spread(c.highSubs, b.worn[j]!) : l.substat.at(b.rolls[j]![v]!);
  };
  const key = needKey(teamKey, combo);
  const known = ER_NEED_AT.has(key);
  const worn = erRollsFor(teamKey, members, combo);
  for (let j = 0; j < members.length; j++) {
    if (members[j]!.loadout.spread(combo[j]!.highSubs, worn[j]!) !== rowPiece(j, pick[j]!)) return null;
  }
  for (let j = 0; j < members.length; j++) {
    const m = members[j]!, c = combo[j]!;
    if (pick[j]! < 0 || c.highSubs) continue;
    const held = erHeld(m, c, worn[j]!);
    if (held === erHeld(m, from.combo[j]!, worn[j]!)) continue;
    if (worn[j]! >= m.loadout.substat.tiers[m.loadout.substat.tiers.length - 1]!.rolls) continue;
    if (b.wants[j]!.some((w) => w > held + ER_TOLERANCE + 1e-9)) return null;
  }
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
  const measured = b.measured;
  if (!known) {
    ER_NEED_AT.set(key, measured);
    remember(teamKey, members, combo, measured);
  }
  const asked = erRollsFor(teamKey, members, combo);
  if (members.some((m, i) => !combo[i]!.highSubs && m.loadout.substat.at(asked[i]!) !== m.loadout.substat.at(worn[i]!)))
    return null;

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

const shownErOf = (m: Member, need: number, worn: number): number => {
  // A hair over, so float error can't land the bar just under empty and read "-0.00".
  const at = Math.max(need, m.loadout.minEr) + 1e-6;
  return need > 0 && at < worn ? at : -1;
};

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
  const holds = breakPlan(teamKey, members, combo, runTeam);
  const state = new State(members.map((m) => m.name));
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
  withTeam(state, () => equipEnemy(TUNE_BREAK_ENEMY));
  if (holds) placeBreaks(state, holds);

  const { sections, starts, end: frames, complete, blind } = runRotations(state,
    members.map((m, i) => m.loadout.rotationsAt(combo[i]!.sequence)[combo[i]!.rotation]!), count);
  if (blind && !replay) return runTeamInner(teamKey, members, combo, trace, variants, erRolls, guard, true, count,
    extra);
  if (trace) settleGauges(sections.flat() as ResolvedSnapshot[]);
  const rotationLines = trace ? sections.map(toLines) : null;
  const sectionSeconds = starts.slice(0, complete).map((at, k) => ((starts[k + 1] ?? frames) - at) / 60);

  const hits: HitRecord[][] = starts.map(() => []);
  for (const h of state.hits) {
    // An Outro's own hits land past its handoff: the next rotation's, or none for the last.
    const outro = !!h.res && isCast(h.res.action, Cast.Outro);
    if (h.at > frames || (outro && h.at === frames)) {
      h.res = null;
      continue;
    }
    let k = 0;
    while (k + 1 < starts.length && h.at >= starts[k + 1]!) k++;
    // Any other hit on the frame a rotation closes stays in the rotation that dealt it.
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

  return {
    state, teamKey, members, combo, rotationLines: rotationLines && collapseFields(rotationLines as ChainGroup[][]),
    total, bySlot, sectionTotals, sectionBySlot, fightTotal, fightBySlot, seconds, sectionSeconds, variantRuns, base,
  };
}

export interface RowScore {
  total: number; bySlot: [string, number][]; sectionTotals: number[]; sectionBySlot: [string, number][][];
  fightTotal: number; fightBySlot: [string, number][]; seconds: number; sectionSeconds?: number[];
  error?: string;
  warning?: string;
}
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
  sectionSeconds: score.sectionSeconds ?? score.sectionTotals.map(() => score.seconds / Math.max(1,
    score.sectionTotals.length)),
  ...(score.error !== undefined ? { error: score.error } : {}),
  ...(score.warning !== undefined ? { warning: score.warning } : {}),
});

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
