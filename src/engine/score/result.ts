import { damageFactors } from "./damage.js";
import type { Action, ActionGroup } from "../def/action.js";
import type { ActionField } from "../def/field.js";
import type { StatRow, StatEntry } from "../state/row.js";
import type { GainAdd } from "../state/runtime.js";
import type { HeldBuff } from "../state/state.js";
import type { Stat, EnemyStat, Input, Position, Type } from "../def/stats.js";
import type { Timing, Delays, Wait } from "../def/actiondef.js";

export interface Snapshot {
  action: Action;
  member: string;
  stat(key: Stat | EnemyStat): number;
  stats: StatRow;
  atk: number; hp: number; def: number;
  amp: number; dmgBonus: number;
  subtypeAmp: number;
  subtypeCritRate: number; subtypeCritDmg: number;
  subtypeUniqueAmp1: number; subtypeUniqueAmp2: number; subtypeDamageReduce: number;
  enemyRes: number; enemyDef: number;
}
export interface Result {
  action: Action;
  wait: Wait | null;
  member: string;
  slot: string;
  triggered: boolean;
  pending?: number;
  section?: number;
  group: ActionGroup | null;
  groupEnd: boolean;
  groupSpill: ActionGroup | null;
  source: HeldBuff | null;
  queued: boolean;
  cutAt: number;
  inputDelay?: number;
  nextInput: Input;
  timing: Timing | null;
  timedFrame: number;
  variantAvg: number[] | null;
  mv: number;
  avg: number;
  hitAt?: number;
  swapFrames?: number;
  position?: Position | null;
  starts: number;
  gain: number[] | null;
  dodgeDropped?: boolean;
  realStarts: number;
  ends: number;
}
export const rowName = ({ action, wait }: Pick<Result, "action" | "wait">): string => (wait
  ? `Wait ${(wait.frames / 60).toFixed(2)}s for ${wait.what}` : action.name);
export interface ResolvedSnapshot extends Result, Snapshot {
  entries: StatEntry[];
  adds: GainAdd[];
  type: Type | null;
  forte: [number, number, number];
  forteBefore: [number, number, number];
  maxForte: [number, number, number];
  forteScale: [number, number, number];
  energy: number;
  concerto: number;
  offtune: number;
  energyBefore: number;
  concertoBefore: number;
  offtuneBefore: number;
  seq: number;
  gaugeLog?: GaugeStep[];
  hitLog?: HitDamage[];
  shownBefore?: number[];
  shownAfter?: number[];
  shownShort?: boolean[];
  swapIn: boolean;
  delays: Delays;
  frame: number;
  frames: number;
  active: boolean;
  timestopBanked: number;
  heldLocal: HeldBuff[];
  heldGlobal: HeldBuff[];
  heldEnemy: HeldBuff[];
  opensFields: ActionField[];
}

export interface ChainGroup<S extends Result = ResolvedSnapshot> {
  id: string;
  isChain: boolean;
  parts: { snap: S; dmg: { avg: number; }; }[];
  snap: S;
  mv: number;
  avg: number;
  members?: S[];
  spill?: boolean;
  aggregate?: boolean;
  fieldKey?: string;
}
export interface HitDamage { avg: number; crit: number; noCrit: number; at?: number; }
export const hitDamage = (hit: ResolvedSnapshot): HitDamage => {
  const f = damageFactors(hit);
  return { avg: hit.avg, crit: f.crit, noCrit: f.noCrit };
};
export interface GaugeStep { seq: number; delta: number[]; at?: number; hit?: number; }
export const gaugeDelta = (r: ResolvedSnapshot): number[] => [r.energy, r.concerto, r.offtune, ...r.forte].map((after,
    i) => {
  const before = [r.energyBefore, r.concertoBefore, r.offtuneBefore, ...r.forteBefore][i]!;
  return before < 0 && after > before ? after : after - before;
});
// Each row shows the bars as if every press landed whole, in cast order, whenever its hits came.
export function settleGauges(rows: ResolvedSnapshot[]): void {
  const stepsOf = (r: ResolvedSnapshot): GaugeStep[] => r.gaugeLog ?? [{ seq: r.seq, delta: gaugeDelta(r) }];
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
    for (let i = 3; i < before.length; i++) if (before[i]! < 0 && r.action.resetForte[i - 3]) before[i] = 0;
    const after = before.slice();
    const short = before.map(() => false);
    for (const st of stepsOf(r)) {
      for (let i = 0; i < after.length; i++) {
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
