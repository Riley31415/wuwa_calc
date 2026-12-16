/**
 * Turns evaluated lines into the report the detail page renders: columns, per-row formatted
 * values, and the hover-trace panel data behind each cell. Columns nobody moved are dropped.
 */
import { hitDamage } from "../engine/score/result.js";
import type { HitDamage, ResolvedSnapshot } from "../engine/score/result.js";
import { Stat, EnemyStat, Resource, Scaling, scopedStat, splitStat, statLabel, tagKind, TAG_NAME, GENRE_NAME, NODE_NAME, SCALING_NAME, RESOURCE_NAME, Cast, Input, POSITION_NAME, INPUT_NAME, statDisplayScale, ENERGY_UNIT, CONCERTO_UNIT, MV_UNIT } from "../engine/def/stats.js";
import { Timing } from "../engine/def/actiondef.js";
import type { Subtype, StatKey, Tag } from "../engine/def/stats.js";
import { effectiveShred, defFactorOf, OWN_DEF, effectiveRes, damageFactors, RESONATOR_LEVEL, DOT_CONSTANT, TUNE_CONSTANT } from "../engine/score/damage.js";
import { BASE_RESISTANCE, TUNE_BREAK } from "../engine/def/tunebreak.js";
import type { Action } from "../engine/def/action.js";
import type { Bullet } from "../engine/def/actiondef.js";
import type { StatEntry } from "../engine/state/row.js";
import type { Column } from "./report.js";

/** The gauges a row shows — energy, concerto, off-tune, forte 1-5 — once every hit of it is in and
 *  nothing cast after it is (result.ts's `settleGauges()`); as the row left them otherwise. */
const shown = (s: ResolvedSnapshot, i: number): number => s.shownAfter?.[i] ?? [s.energy, s.concerto, s.offtune,
  ...s.forte][i]!;
const shownBefore = (s: ResolvedSnapshot, i: number): number =>
  s.shownBefore?.[i] ?? [s.energyBefore, s.concertoBefore, s.offtuneBefore, ...s.forteBefore][i]!;

/** One line in a source-trace panel. */
export interface TraceEntry {
  source: string;
  stat?: StatKey;
  value: number;
  section?: string | null;
  percent?: boolean;
  mult?: boolean;
  place?: "beforeTotal" | "afterTotal";
  /** A summary row carrying on from the one above it, no rule between them. */
  joined?: boolean;
  label?: string;
  /** Fixed decimals for this row. Omitted, the panel prints every place the value has — a hover
   *  is where the exact figure belongs; only a derived ratio wants a length of its own. */
  digits?: number;
  /** Which team member granted this — the panel's colour bar (`Buff.owner`). */
  owner?: string | null;
  /** A total rather than a contribution: rendered like the panel's own Total row. */
  summary?: boolean;
  /** Identical contributions folded into this row (`foldDuplicates`) — the `xN` after the name. */
  count?: number;
  /** Printed in the value column in place of the number — for a row that reports something other
   *  than an amount (a gauge this cast wipes, whose own figure is "whatever was there"). */
  text?: string;
  /** How the value is worked out, with its figures in: after the label, flush right in its cell. */
  formula?: string;
  /** The real frame a gain fell on — its cast, bullet, hook or event: the panel's frame column, time stop and all. */
  frame?: number;
}

export type RawRow = Record<string, number | string | null | undefined>;
export type Sources = Record<string, TraceEntry[]>;

/** One formatter per (digits, pad, group): `toLocaleString` builds a fresh Intl.NumberFormat per
 *  call (~22µs) and a table draw makes ~30 calls a row. */
const formatters = new Map<string, Intl.NumberFormat>();

/**
 * Every figure on the page is cut at its digit count, never rounded up: the game floors what it
 * shows and a cell that reads 963 off 962.5 is claiming half a point the build does not have.
 * The scaled value is cleaned of binary noise before the cut — 2.67 x 100 is 266.99999999999997
 * in a double, and truncating that raw would print 2.66.
 */
export const fmt = (v: number | string | null | undefined, digits = 0, pad = false, group = true): string => {
  if (typeof v !== "number") return String(v ?? "");
  const scale = 10 ** digits;
  const key = `${digits}${pad ? "p" : ""}${group ? "g" : ""}`;
  let f = formatters.get(key);
  if (!f) formatters.set(key, f = new Intl.NumberFormat("en-US", { maximumFractionDigits: digits,
    minimumFractionDigits: pad ? digits : 0, useGrouping: group }));
  const cut = Math.trunc(Number((v * scale).toFixed(6))) / scale;
  // a truncated -0.4 is -0, which Intl prints with the sign still on it
  const memo = `${key}|${cut === 0 ? 0 : cut}`;
  let out = formatted.get(memo);
  if (out === undefined) {
    if (formatted.size > 50_000) formatted.clear();
    formatted.set(memo, (out = f.format(cut === 0 ? 0 : cut)));
  }
  return out;
};
/** A percent stat, cut at two decimals once cleaned to four: a talent's stored 11.9999997% reads 12%. */
export const fmtPct = (v: number | string | null | undefined, pad = false): string =>
  (typeof v === "number" ? fmt(Number(v.toFixed(4)), 2, pad) : fmt(v));
/** A percent stat's table cell: cut at one decimal (12.39 reads 12.3); the motion value keeps its two (`fmtPct`). */
export const fmtPctCell = (v: number, key: string, pad = false): string =>
  fmt(Number(v.toFixed(4)), key === "mv" ? 2 : 1, pad);
/** What `fmt` has printed, by format and value — Intl's own formatting is the slow part. */
const formatted = new Map<string, string>();

/** A hover is where the exact figure belongs, so a panel prints every decimal a value has rather
 *  than a budgeted few — cut off at ten places, which is binary noise (0.30000000000000004) and
 *  nothing a kit ever authored. */
const exact = new Intl.NumberFormat("en-US", { maximumFractionDigits: 10 });
export const fmtExact = (v: number | string | null | undefined): string =>
  (typeof v === "number" ? exact.format(v) : String(v ?? ""));

export const FORTE_GAUGES = [Resource.Forte1, Resource.Forte2, Resource.Forte3, Resource.Forte4, Resource.Forte5];

/** A fight frame as the Time column reads it: the time since the fight began, no leading zeros
 *  ("5.12s", "1:05.00s"), truncated to hundredths. */
export const clockAt = (frame: number): string => {
  const cs = Math.floor((frame * 100) / 60);
  const min = Math.floor(cs / 6000), sec = Math.floor(cs / 100) % 60, frac = String(cs % 100).padStart(2, "0");
  return min ? `${min}:${String(sec).padStart(2, "0")}.${frac}s` : `${sec}.${frac}s`;
};

/** Columns that always print their full digit count rather than trimming trailing zeros — the
 *  forte gauges among them, so a gauge's column reads down a single line of decimal points
 *  instead of every cell trimming to its own length. */
export const PAD_DIGITS_COLUMNS = new Set(["energy", "concerto", "offtune", "mv", "dmgBonus", "amp", "cr", "cd",
  "dealt", "effDef",
  ...FORTE_GAUGES.map((key) => `gauge:${RESOURCE_NAME[key]}`)]);
/** The one column that keeps thousands separators. */
export const GROUPED_COLUMNS = new Set(["avg"]);

/** How many decimals a value needs, two at most and cut like `fmt` — 4 is none, 4.5 is one, 4.52 is two. */
export const decimalsOf = (v: number): number => {
  const text = (Math.trunc(Number((Math.abs(v) * 100).toFixed(6))) / 100).toFixed(2);
  return text.endsWith("00") ? 0 : text.endsWith("0") ? 1 : 2;
};

/** How many decimals this cell prints: the count `buildReport` stamped for that resonator where it
 *  stamped one (the forte gauges), else the column's own. */
export const digitsOf = (raw: RawRow, col: Column): number => {
  const own = raw[`digits:${col.key}`];
  return typeof own === "number" ? own : (col.digits ?? 0);
};

/** A stat plus the same stat scoped to the action's element and damage types. */
const keysFor = (action: Action, ...stats: (Stat | EnemyStat)[]): StatKey[] =>
  stats.flatMap((stat) => [
    stat,
    ...[action.lastDamage?.element ?? null, action.lastDamage?.type ?? null, action.lastDamage?.subtype ??
      null].filter((tag) => tag !== null)
      .map((tag) => scopedStat(tag!, stat)),
  ]);

/** The subtype a row's stats were read under: its last damaging hit's. */
const sub = (action: Action): Subtype | null => action.lastDamage?.subtype ?? null;
/** Tune Concord is the Tune formula with DEF left out (damage.ts), so it reads as tune here. */
const tune = (action: Action): boolean => action.scaling === Scaling.Tune || action.scaling === Scaling.Concord;
const special = (action: Action): boolean =>
  action.scaling === Scaling.Dot || tune(action) || action.scaling === Scaling.Fixed;
const fixed = (action: Action): boolean => action.scaling === Scaling.Fixed;
const concord = (action: Action): boolean => action.scaling === Scaling.Concord;

/** The stat the SCALER column reads for an action — its scaling's own. Dot/Tune scale off a
 *  constant instead (`CONSTANT_SCALERS`), and Fixed off nothing at all. */
const SCALERS: Partial<Record<Scaling, { key: "atk" | "hp" | "def"; word: string; full: string;
    stats: [Stat, Stat, Stat] }>> = {
  [Scaling.Atk]: { key: "atk", word: "ATK", full: "Attack", stats: [Stat.BaseAtk, Stat.BonusAtk, Stat.FlatAtk] },
  [Scaling.Hp]: { key: "hp", word: "HP", full: "HP", stats: [Stat.BaseHp, Stat.BonusHp, Stat.FlatHp] },
  [Scaling.Def]: { key: "def", word: "DEF", full: "Defense", stats: [Stat.BaseDef, Stat.BonusDef, Stat.FlatDef] },
};

const scalerOf = (action: Action) => (action.scaling === null ? undefined : SCALERS[action.scaling]);

/** What a dot/tune hit reads in place of a stat: the level-90 figure damage.ts multiplies by, and
 *  the one line its SCALER panel says instead of a source trace — there is nothing to trace, the
 *  number is the resonator's level and nothing else. */
const CONSTANT_SCALERS: Partial<Record<Scaling, { value: number; label: string }>> = {
  [Scaling.Dot]: { value: DOT_CONSTANT, label: `Negative Status constant at resonator level ${RESONATOR_LEVEL}` },
  [Scaling.Tune]: { value: TUNE_CONSTANT, label: `Tune Break constant at resonator level ${RESONATOR_LEVEL}` },
  [Scaling.Concord]: { value: TUNE_CONSTANT, label: `Tune Break constant at resonator level ${RESONATOR_LEVEL}` },
};
const constantScalerOf = (action: Action) => (action.scaling === null ? undefined : CONSTANT_SCALERS[action.scaling]);

/** The stats the vuln column multiplies, each its own factor (damage.ts), in the order its panel lists them. */
const VULN_PARTS = [Stat.DamageReduce, Stat.UniqueAmp1, Stat.UniqueAmp2, Stat.MatrixEqualizer] as const;
/** The vuln column's figure: its factors' product as a lift, in percent. */
const vulnLift = (snap: ResolvedSnapshot): number => {
  const f = damageFactors(snap);
  return (f.uniqueAmp1Factor * f.uniqueAmp2Factor * f.reduceFactor * f.matrixFactor * f.tbbFactor - 1) * 100;
};

/** Which stats feed a column (damage.ts's `damageFactors`): dot/tune read no damage bonus and crit
 *  only off their Negative Status's scoped crit; tune reads no amp, a dot only its status-scoped
 *  amp and neither Damage Dealt nor penetration; fixed reads nothing. */
const FEEDS: Record<string, (action: Action) => StatKey[]> = {
  scaler: (a) => { const s = scalerOf(a); return s ? keysFor(a, ...s.stats) : []; },
  mv: (a) => keysFor(a, Stat.AddMv, Stat.MulMv),
  cr: (a) => (fixed(a) ? [] : !special(a) ? keysFor(a, Stat.CritRate) : !sub(a) ? []
    : [scopedStat(sub(a)!, Stat.CritRate)]),
  cd: (a) => (fixed(a) ? [] : !special(a) ? keysFor(a, Stat.CritDmg) : !sub(a) ? []
    : [scopedStat(sub(a)!, Stat.CritDmg)]),
  dmgBonus: (a) => (special(a) ? [] : keysFor(a, Stat.DmgBonus)),
  amp: (a) => (tune(a) || fixed(a) ? []
    : a.scaling !== Scaling.Dot ? keysFor(a, Stat.Amp)
    : !sub(a) ? [] : [scopedStat(sub(a)!, Stat.Amp)]),
  dealt: (a) => (fixed(a) ? []
    : tune(a) ? keysFor(a, ...VULN_PARTS, Stat.TBB)
    : a.scaling !== Scaling.Dot ? keysFor(a, ...VULN_PARTS)
    : !sub(a) ? [] : VULN_PARTS.map((stat) => scopedStat(sub(a)!, stat))),
  effDef: (a) => (fixed(a) || concord(a) ? []
    : a.scaling === Scaling.Dot ? keysFor(a, EnemyStat.DefReduce)
    : keysFor(a, EnemyStat.DefReduce, Stat.DefPen, Stat.DefIgnore)),
  effRes: (a) => (a.scaling === Scaling.Dot ? keysFor(a, EnemyStat.ResReduce)
    : fixed(a) ? []
    : keysFor(a, Stat.ResIgnore, EnemyStat.ResReduce)),
  // energy/concerto/offtune are running totals — `rowValues()` builds their panels by hand
};

/** Panel section per stat: atk/hp/def fold `base x (1 + bonus%) + flat` (damage.ts's `foldStat`); DEF reduce,
 *  pen and ignore each their own section, as their own steps in `shredOf`'s order. */
const SECTION_OF: Partial<Record<Stat | EnemyStat, string>> = {
  [Stat.BaseAtk]: "Base ATK", [Stat.BonusAtk]: "Bonus ATK", [Stat.FlatAtk]: "Flat ATK",
  [Stat.BaseHp]: "Base HP", [Stat.BonusHp]: "Bonus HP", [Stat.FlatHp]: "Flat HP",
  [Stat.BaseDef]: "Base DEF", [Stat.BonusDef]: "Bonus DEF", [Stat.FlatDef]: "Flat DEF",
  [Stat.DefIgnore]: "DEF Ignore", [Stat.DefPen]: "DEF Pen",
  [EnemyStat.DefReduce]: "DEF Reduce",
  [Stat.ResIgnore]: "RES Ignore", [EnemyStat.ResReduce]: "RES Reduce",
  [Stat.UniqueAmp1]: "Unique Amplification 1", [Stat.UniqueAmp2]: "Unique Amplification 2",
  [Stat.DamageReduce]: "Damage Taken", [Stat.MatrixEqualizer]: "Matrix Equalizer", [Stat.TBB]: "Tune Break Boost",
};

/** One line of the hover on an action's name. `source` marks a row whose value is a *name* (what
 *  queued this), coloured by the kit it came from. */
export interface InfoEntry { label: string; value: string; source?: string }

export const actionInfo = (snap: ResolvedSnapshot): InfoEntry[] => {
  const { action, type, source } = snap;
  const info: InfoEntry[] = [];
  const push = (label: string, value: string | null) => { if (value) info.push({ label, value }); };
  // the frames are the whole press's, however it was cut or swapped out of
  let press = action;
  // a kit's own Tune Break is a form of the placeholder one: stop on the kit's
  while (press.formOf && press.formOf !== TUNE_BREAK) press = press.formOf!;
  push("Input", press.input === Input.Background ? null : INPUT_NAME[press.input]);
  push("Node", action.node === null ? null : NODE_NAME[action.node]);
  push("Cast", action.cast === Cast.None ? null : GENRE_NAME[action.cast]);
  push("Subcast", action.subcast === Cast.None ? null : GENRE_NAME[action.subcast]);
  // every attribute/type/subtype its hits dealt as, and the type its last hit was assigned
  const kinds = (of: (h: Bullet) => Tag | null, also: Tag | null = null): string | null => {
    const seen = new Set<Tag>(action.bullets.map(of).filter((v): v is Tag => v !== null));
    if (also !== null) seen.add(also);
    return seen.size ? [...seen].map((v) => TAG_NAME[v]).join(", ") : null;
  };
  push("Attribute", kinds((h) => h.element));
  // a press with no bullets scales nothing
  push("Scaling", action.scaling === null || !press.bullets.length ? null : SCALING_NAME[action.scaling]);
  push("Type", kinds((h) => h.type, type));
  push("Subtype", kinds((h) => h.subtype));
  push("End Position", press.endPosition === null ? null : POSITION_NAME[press.endPosition]);
  push("Cast Priority", press.castPriority === null ? null : String(press.castPriority));
  push("Animation", `${press.animFrames}f`);
  // its own windows only: the cast priority holding until the first is the row above
  push("Anim Priority", press.animPriority.length ? press.animPriority.map(([f, t]) => `${f}f: ${t}`).join(", ")
    : null);
  const blocks = Object.entries(press.blocks).filter(([, f]) => f > 0);
  push("Blocks", blocks.length ? blocks.map(([b, f]) => `${b} ${f}f`).join(", ") : null);
  push("Outro Buff", press.qteFrames ? `${press.qteFrames}f` : null);
  push("Time Stop", press.timestop ? `${press.timestopFrom}f-${press.timestopFrom + press.timestop}f` : null);
  push("Motion Stop", press.motionStop ? `${press.motionStopFrom}f-${press.motionStopFrom + press.motionStop}f` : null);
  push("Bullets", press.bullets.length ? press.bullets.map((h) => `${h.hitFrame}f`).join(", ") : null);
  // a bullet committing ahead of its hit
  push("Commits", press.bullets.some((h) => h.commitFrame !== h.hitFrame)
    ? press.bullets.map((h) => `${h.commitFrame}f`).join(", ") : null);
  // cast where its `valid` handler read false
  // what queued it — a buff, a piece of gear, the cast it followed — in its owner's colour
  if (source) info.push({ label: "Source", value: source.name, source: source.source });
  return info;
};

/** Sort rank: unscoped first, then element-, type-, subtype-scoped. */
function tagRank(key: StatKey): number {
  const tag = splitStat(key)[1];
  return tag === null ? 0 : tagKind(tag);
}

/** Each row's trace entries by stat, as positions into `entries` — so a column reads only its own
 *  stats' entries rather than scanning them all, in the same order the full scan visits them. */
const entryIndex = new WeakMap<StatEntry[], Map<StatKey, number[]>>();
function entriesOf(entries: StatEntry[], stats: StatKey[]): number[] {
  let index = entryIndex.get(entries);
  if (!index) {
    index = new Map();
    for (let i = 0; i < entries.length; i++) {
      const at = index.get(entries[i]!.stat);
      if (at) at.push(i);
      else index.set(entries[i]!.stat, [i]);
    }
    entryIndex.set(entries, index);
  }
  const out: number[] = [];
  for (const stat of new Set(stats)) {
    const at = index.get(stat);
    if (at) for (const i of at) out.push(i);
  }
  return out.sort((a, b) => a - b);
}

/** Every entry that fed `stats`, summed per source Gear — two that read alike (three clones' Havoc Bane x6, two
 *  copies of one buff at the same stacks) stay rows of their own — (`merge: false` keeps each grant its own row:
 *  the resource panels, where the count matters), sorted broadest scope first. */
function tracing(snapshot: ResolvedSnapshot, stats: StatKey[], merge = true): TraceEntry[] {
  const by = new Map<string, TraceEntry>();
  const rows: TraceEntry[] = [];
  const entries = snapshot.entries;
  for (const i of entriesOf(entries, stats)) {
    const e = entries[i]!;
    const key = `${e.gear ? `#${e.gear.engineId}` : e.source} ${e.source} ${e.stat}`;
    const seen = merge ? by.get(key) : undefined;
    if (seen) seen.value += e.value / statDisplayScale(splitStat(e.stat)[0]);
    else {
      const [stat, tag] = splitStat(e.stat);
      // the enemy's own 20% is held as RES Reduce (tunebreak.ts) but reads as a baseline
      const base = e.source === BASE_RESISTANCE.name;
      const row = {
        source: e.source ?? "", stat: e.stat, value: e.value / statDisplayScale(stat),
        section: base ? "Base RES" : SECTION_OF[stat] ?? (tag === null ? null : statLabel(e.stat)),
        owner: e.owner ?? null,
      };
      by.set(key, row);
      rows.push(row);
    }
  }
  return rows.sort((a, b) => tagRank(a.stat ?? 0) - tagRank(b.stat ?? 0));
}

/** A gauge cell's "/cap" — `maxForteN` where the Resonator declares one. The cap prints at its own
 *  decimals rather than the column's, so a bar capped at 100 stays `/100` beside a value printed to
 *  two places. */
export const gaugeSuffix = (raw: RawRow, key: string): string => {
  const cap = raw[`max:${key}`];
  return typeof cap === "number" ? `/${fmt(cap, decimalsOf(cap), false, false)}` : "";
};

/** Off-tune's raw unit runs finer than the game's displayed points — display-only /10000. */
const RESOURCE_SCALE = { energy: ENERGY_UNIT, concerto: CONCERTO_UNIT, offtune: 10000 } as const;

export interface RowValues {
  raw: RawRow;
  sources: Sources;
  /** Columns a stat buff actually moved this action (not just carried its own declared trace). */
  buffed: Set<string>;
  /** What each damaging hit dealt, the avg column's panel, `n` its place in its own press. */
  hits: RowHit[];
}

/** A hit the avg panel lists: its press's name, and the real frame it landed on. */
export type RowHit = HitDamage & { n: number; source: string; owner: string; frame: number };

/** Columns a group row recombines across its members; everything else is the last member's. */
const COMBINED_COLUMNS = ["mv", "energy", "concerto", "offtune",
  ...FORTE_GAUGES.map((key) => `gauge:${RESOURCE_NAME[key]}`)];

const wentThrough = (row: TraceEntry): boolean => row.mult === true || row.section === MV_MULTIPLIER;

/** Rows identical in all but amount fold into one `Name xN` summing them; a multiplier folds the
 *  other way (kept once, value unchanged). */
function foldDuplicates(rows: TraceEntry[]): TraceEntry[] {
  const out: TraceEntry[] = [];
  const at = new Map<string, { row: TraceEntry; n: number }>();
  for (const row of rows) {
    if (perBullet.has(row)) {
      out.push(row);
      continue;
    }
    const key = [row.source, row.section ?? "", row.label ?? "", row.stat ?? "", row.owner ?? "", row.place ?? "",
      row.mult ? 1 : 0].join("|");
    const seen = at.get(key);
    if (!seen) {
      const copy = { ...row };
      at.set(key, { row: copy, n: row.count ?? 1 });
      out.push(copy);
      continue;
    }
    seen.n += row.count ?? 1;
    if (wentThrough(row)) continue;
    seen.row.value += row.value;
    seen.row.count = seen.n;
  }
  return out;
}

/** Off-tune's buildup-rate and multiplier sections and energy's hit multiplier: stats, not banked
 *  amounts, so a group row takes them from its last member only. */
const OFFTUNE_RATE = "Buildup Rate";
const OFFTUNE_MULT = "Offtune Multiplier";
const HIT_ENERGY_MULT = "Hit Energy Multiplier";
/** Energy's two banked sections: what the cast banks, then what its hits do. */
const CAST_ENERGY = "Cast Energy";
const HIT_ENERGY = "Energy";
/** What moved a bar between this member's rows (a tick, a teammate's energy share), carried to the next. */
const BETWEEN = "Between Actions";
/** The sections a group row reads off one member rather than summing. */
export const RATE_SECTIONS = new Set([OFFTUNE_RATE, OFFTUNE_MULT, HIT_ENERGY_MULT]);
/** Energy's Energy Regen section, below its Total: what the press's own energy was scaled by. */
const ENERGY_REGEN = "Energy Regen";
/** The MV panel's multiplying half (Stat.MulMv), kept out of the summing section. */
const MV_MULTIPLIER = "MV Multiplier";

/** The tag box a row wears, read off where its press was cut and the next press's input (`next`): none where the next
 *  input came at or past its animation's end (the cut less its input delay); red inside `INPUT_PRECISION`, yellow short
 *  of its last commit, blue past it. `note`: the old written cancel. */
export function tagOf(snap: ResolvedSnapshot, next = snap.nextInput):
    { text: string; kind: string; note: string } | null {
  let press = snap.action;
  const cut = snap.cutAt;
  // counted from where the next input began, a hold's included; a mashed one came out where the animation ran out, and
  // one out on its last frame played it out (no input charged, as the time hover reads it)
  const pressed = cut - (snap.inputDelay ?? 0);
  // an Outro is never cut: it hands the field on as cast, its animation (Lynae's) playing out behind the arrival
  if (cut < 0 || press.input === Input.Background || press.cast === Cast.Outro || cut === press.animFrames ||
    pressed >= press.animFrames) return null;
  const word = NEXT_WORD[next] ?? "cancel";
  // a swap is always purple, whatever its timing
  const kind = word === "swap" ? "swap" : cut <= snap.delays.precision ? "insta" : cut < press.cutFrame ? "hit"
    : "cancel";
  return { text: `${word} @ ${cut}f`, kind, note: intentNote(snap) };
}
/** What the rotation meant the cut as: its timing, else the last-commit default. */
function intentNote(snap: ResolvedSnapshot): string {
  const kind = snap.timing ?? Timing.Commit, n = snap.timedFrame ?? 0;
  if (kind === Timing.Timed) return `Cancel at exactly ${snap.timedFrame}f`;
  // a hit or commit named by number (`.hit(2)`, `.commit(1)`); unnumbered, the first hit or the last commit
  if (kind === Timing.Hit && n > 1) return `Cancel after hit ${n}`;
  if (kind === Timing.Hit && n === 0) return "Cancel after last hit";
  if (kind === Timing.Hit && n < 0) return `Cancel after hit ${1 - n} from the end`;
  if (kind === Timing.Commit && n > 0 && n < snap.action.bullets.length) return `Cancel endlag after commit ${n}`;
  if (kind === Timing.Commit && n < 0) return `Cancel endlag after commit ${1 - n} from the end`;
  return INTENT_NOTE[kind];
}
const INTENT_NOTE: Record<Exclude<Timing, Timing.Timed>, string> = {
  [Timing.Implied]: "Cancel endlag after lastcommit, or into a swap as soon as possible",
  [Timing.Instant]: "Cancel as soon as possible",
  [Timing.InstaSwap]: "Swap as soon as possible, no Tune Break before it",
  [Timing.Hit]: "Cancel after first hit",
  [Timing.Commit]: "Cancel endlag after lastcommit",
  [Timing.Summon]: "Plays its animation as the press before it is cut",
  [Timing.Background]: "Plays behind the field",
  [Timing.Resolver]: "Stands for the press it gives",
};
/** A press an arrival with no Intro opened on (evaluate.ts's `checkPress()`): cut at once, its tag is SWAPIN CANCEL. */
export const swappedIn = (snap: ResolvedSnapshot): boolean => snap.swapIn;
/** The word a tag box names its next press by: a dash, jump or swap, else a plain cancel. */
const NEXT_WORD: Partial<Record<Input, string>> = { [Input.Dash]: "dash", [Input.SuccessfulDodge]: "dash",
  [Input.Jump]: "jump", [Input.SwapOut]: "swap", [Input.TuneBreak]: "break" };
/** `raw`'s tag box fields off `snap`, its next press's input `next`; a `swapIn` press cut at once wears the green
 *  SWAPIN CANCEL box (kind `swapin`) for its insta one. */
export function putTag(raw: RawRow, snap: ResolvedSnapshot, swapIn = swappedIn(snap), next = snap.nextInput): void {
  const tag = tagOf(snap, next);
  if (!tag) return;
  const swapCut = swapIn && tag.kind === "insta";
  raw["tag:action"] = swapCut ? `swapin ${tag.text}` : tag.text;
  raw["tagkind:action"] = swapCut ? "swapin" : tag.kind;
  raw["tagnote:action"] = swapCut ? `Forced by swap in. ${tag.note}` : tag.note;
}

/** Gauge gains `foldDuplicates` passes through: each bullet's, and each hook's on one, stands on its own line. */
const perBullet = new WeakSet<TraceEntry>();
/** Mark `rows` as gains `foldDuplicates` leaves a line each. */
function apart(rows: TraceEntry[]): TraceEntry[] {
  for (const r of rows) perBullet.add(r);
  return rows;
}
/** A press's own share of gauge `key`: its cast's row (`castSection`), then one per bullet banking any. */
function ownShares(snap: ResolvedSnapshot, cast: number, key: BankKey, unit: number, castSection?: string,
    hitSection?: string): TraceEntry[] {
  const own = (value: number, frame: number | undefined, section?: string): TraceEntry => ({ source: snap.action.name,
    value, owner: snap.member, frame, ...(section ? { section } : {}) });
  const rows = cast ? [own(cast, snap.realStarts, castSection)] : [];
  const bullets = snap.action.bullets;
  for (let k = 0; k < bullets.length; k++) {
    const b = bullets[k]!;
    if (!b[key] || !landed(snap, k)) continue;
    // a split press's hit lands on its own step; an unsplit one lands as it is cast
    const at = snap.gaugeLog ? snap.gaugeLog.find((s) => s.hit === k)?.at : snap.realStarts;
    const row = own(b[key] * unit, at, hitSection);
    perBullet.add(row);
    rows.push(row);
  }
  return rows;
}
type BankKey = "energy" | "concerto" | "offtune" | "mv" | "forte1" | "forte2" | "forte3" | "forte4" | "forte5";
/** Whether bullet `k` of a row's press landed: an unsplit press's all land as it is cast, a split one's only where
 *  a hit of its own was banked (`gaugeLog`), none past where the press was cut or the fight ended. */
const landed = (s: ResolvedSnapshot, k: number): boolean => s.pending === undefined ||
  !!s.gaugeLog?.some((step) => step.hit === k);
/** The bullets a row's press landed. */
export const landedBullets = (s: ResolvedSnapshot): readonly Bullet[] => s.action.bullets.filter((_, k) =>
  landed(s, k));
/** What a press's landed bullets bank of `key` between them — its hits' own share, the cast's aside. */
const hitsBank = (s: ResolvedSnapshot, key: BankKey): number =>
  landedBullets(s).reduce((n, b) => n + b[key], 0);
/** `mvPercent` over the bullets the press landed. */
export const landedMv = (s: ResolvedSnapshot): number => {
  const base = hitsBank(s, "mv");
  return base || !s.action.mv ? (base + s.stats[Stat.AddMv]!) * (1 + s.stats[Stat.MulMv]! / 100) : 0;
};

/** The columns a row shows its press's stats in — blank on a press with no bullets. */
const STAT_COLUMNS = ["scaler", "mv", "dmgBonus", "amp", "cr", "cd", "dealt", "effDef", "effRes", "avg"] as const;

export function rowValues(
  snap: ResolvedSnapshot,
  { mv, avg }: { mv: number; avg: number },
  members: ResolvedSnapshot[] = [],
): RowValues {
  // no motion value = not a damage cast: mv/avg blank rather than "0"
  const dealsDamage = mv !== 0;
  const scaler = scalerOf(snap.action);
  const constant = constantScalerOf(snap.action);
  const buffed = new Set<string>();
  const raw: RawRow = {
    member: snap.member,
    // the stat this action scales off; a dot/tune hit reads its own constant instead, and a fixed
    // hit reads nothing, so its cell is blank
    scaler: scaler ? snap[scaler.key] : constant?.value ?? null,
    // a fixed hit's motion value *is* its damage rather than a multiplier, so no mv cell either
    mv: dealsDamage && !fixed(snap.action) ? mv / MV_UNIT : null,
    // what a dot/tune/fixed hit doesn't read is blank, matching `FEEDS`
    dmgBonus: special(snap.action) ? null : snap.dmgBonus,
    amp: fixed(snap.action) ? null : tune(snap.action) ? null
      : snap.action.scaling === Scaling.Dot ? snap.subtypeAmp : snap.amp,
    cr: fixed(snap.action) ? null : special(snap.action) ? snap.subtypeCritRate : snap.stat(Stat.CritRate),
    cd: fixed(snap.action) ? null : special(snap.action) ? snap.subtypeCritDmg : snap.stat(Stat.CritDmg),
    // the column is its parts' combined lift, since the unique amps and Damage Reduce multiply — and a
    // tune hit's Tune Break Boost with them (damage.ts's own factors, status-scoped on a dot)
    dealt: fixed(snap.action) ? null : vulnLift(snap),
    effDef: fixed(snap.action) || concord(snap.action) ? null : effectiveShred(snap) * 100,
    effRes: fixed(snap.action) ? null : effectiveRes(snap),
    energy: shown(snap, 0) / RESOURCE_SCALE.energy,
    concerto: shown(snap, 1) / RESOURCE_SCALE.concerto,
    offtune: shown(snap, 2) / RESOURCE_SCALE.offtune,
    // what each held coming in — the running-column blanking reads these (page/detail.ts stepRow)
    "before:energy": shownBefore(snap, 0) / RESOURCE_SCALE.energy,
    "before:concerto": shownBefore(snap, 1) / RESOURCE_SCALE.concerto,
    "before:offtune": shownBefore(snap, 2) / RESOURCE_SCALE.offtune,
    avg: dealsDamage ? avg : null,
  };
  FORTE_GAUGES.forEach((key, i) => {
    // a gauge reads in its resonator's own units (`forteScale`)
    const unit = snap.forteScale[i]!;
    raw[`gauge:${RESOURCE_NAME[key]}`] = shown(snap, 3 + i) * unit;
    raw[`before:gauge:${RESOURCE_NAME[key]}`] = shownBefore(snap, 3 + i) * unit;
    if (snap.maxForte[i]) raw[`max:gauge:${RESOURCE_NAME[key]}`] = snap.maxForte[i]! * unit;
  });
  // red flags for the action table, every bar alike: one a step of the press left below empty (a spend
  // it couldn't cover)
  const low = (i: number): boolean => snap.shownShort?.[i] ?? shown(snap, i) < 0;
  raw["short:energy"] = low(0) ? 1 : 0;
  raw["short:concerto"] = low(1) ? 1 : 0;
  raw["short:offtune"] = low(2) ? 1 : 0;
  FORTE_GAUGES.forEach((key, i) => { raw[`short:gauge:${RESOURCE_NAME[key]}`] = low(3 + i) ? 1 : 0; });
  // ...and the press itself, cast where its `valid` read false

  // a panel with a heading and Total 0 is an answer; only blank cells drop theirs
  const sources: Sources = {};
  for (const [key, feeds] of Object.entries(FEEDS)) sources[key] = tracing(snap, feeds(snap.action));
  // nothing feeds a constant scaler (`FEEDS`), so its panel is the heading alone — and the heading
  // says which constant it is rather than the column's own name
  if (constant) raw["empty:scaler"] = constant.label;
  // res shows what's *left*, so every feeding row is negated to add up to it
  sources.effRes = (sources.effRes ?? []).map((r) => ({ ...r, value: -r.value }));
  // the defense multiplier worked through, each step its formula with this row's figures in, then what it comes to
  if (!fixed(snap.action) && !concord(snap.action)) {
    const dot = snap.action.scaling === Scaling.Dot;
    const pct = (v: number): string => `${fmtPct(v)}%`;
    // reduce floored, the pen then taken off base unfloored (damage.ts's `shredOf`); a dot reads neither ignore
    const reduce = snap.stat(EnemyStat.DefReduce);
    const pen = dot ? 0 : snap.stat(Stat.DefPen);
    const ignore = dot ? 0 : snap.stat(Stat.DefIgnore);
    // plain figures, no grouping, as the game's own formula reads
    const n = (v: number): string => fmt(v, 4, false, false);
    const floored = reduce ? Math.floor(snap.enemyDef * (1 - reduce / 100)) : snap.enemyDef;
    const reducedDef = floored - snap.enemyDef * pen / 100;
    const finalDef = (1 - effectiveShred(snap)) * snap.enemyDef;
    const base = n(snap.enemyDef), final = n(finalDef), own = n(OWN_DEF);
    const step = (label: string, formula: string, value: number, more: Partial<TraceEntry> = {}): TraceEntry =>
      ({ source: "", label, formula, value, summary: true, place: "afterTotal", joined: true, ...more });
    sources.effDef = [
      ...(sources.effDef ?? []),
      step("Enemy Base DEF", `792 + 8 × ${n((snap.enemyDef - 792) / 8)}`, snap.enemyDef, { joined: false }),
      ...reduce ? [step("Enemy Reduced DEF", `floor(${base} × (1 − ${pct(reduce)}))`, floored)] : [],
      ...pen ? [step("Enemy Penetrated DEF", `${n(floored)} − ${base} × ${pct(pen)}`, reducedDef)] : [],
      ...ignore ? [step("Enemy Ignored DEF", `${n(reducedDef)} × (1 − ${pct(ignore)})`, finalDef)] : [],
      ...reduce || pen || ignore ? [step("Total DEF Shred", `1 − ${final} / ${base}`, effectiveShred(snap) * 100,
        { percent: true })] : [],
      step("Attacker Value", `800 + 8 × ${RESONATOR_LEVEL}`, OWN_DEF, { joined: false }),
      step("Defense Multiplier", `${own} / (${own} + ${final})`, defFactorOf(snap), { digits: 4, mult: true }),
    ];
  }

  // running totals: the panel shows what moved the counter *this* action, footed to `moved:`
  const CAST_SHARE = { energy: snap.action.castEnergy, concerto: snap.action.castConcerto,
    offtune: snap.action.castOfftune } as const;
  // what hooks added to the press (`addGain()`), gauge by gauge: energy, concerto, forte 1-5,
  // off-tune, direct off-tune
  // the half of another member's hit energy handed over between actions is theirs to show, not this panel's
  const added = (i: number): TraceEntry[] => (snap.adds ?? [])
    .filter((c) => c.gains[i] !== 0 && !(c.background && c.label === "shared"))
    .map((c) => ({
      source: c.source, value: c.gains[i]!, owner: c.owner ?? undefined, frame: c.at,
      // what moved the bar since this member's last row, carried here
      ...(c.background ? { label: c.label ?? "between actions", section: BETWEEN } : c.onCast ? { label: "on cast" }
        : {}),
    }));
  const ADDED = { energy: 0, concerto: 1, offtune: 7 } as const;
  for (const key of ["energy", "concerto", "offtune"] as const) {
    let traced = added(ADDED[key]).map((r) => ({ ...r, value: r.value / RESOURCE_SCALE[key] }));
    // energy's sections say where each gain banked: the cast's (and a hook's on it) first, then the hits'
    const energy = key === "energy";
    const own = ownShares(snap, CAST_SHARE[key] / RESOURCE_SCALE[key], key, 1 / RESOURCE_SCALE[key],
      energy ? CAST_ENERGY : undefined, energy ? HIT_ENERGY : undefined);
    if (energy) {
      const at = (section: string) => (r: TraceEntry): TraceEntry => ({ ...r, section });
      const onCast = (r: TraceEntry): boolean => r.label === "on cast";
      const between = (r: TraceEntry): boolean => r.section === BETWEEN;
      traced = [...traced.filter(onCast).map(at(CAST_ENERGY)), ...traced.filter((r) => !onCast(r) && !between(r))
        .map(at(HIT_ENERGY)), ...traced.filter(between)];
    }
    // every gain stands on its own line, a bullet's or a hook's on one, however alike they read
    const rows: TraceEntry[] = [...own, ...apart(traced)];
    if (rows.length) sources[key] = rows;
    if (traced.length) buffed.add(key);
    raw[`moved:${key}`] = rows.reduce((n, r) => n + r.value, 0);
  }
  // what the press itself generates, unbuffed: its landed hits' and a positive cast's, no ER, nothing shared
  raw["gen:energy"] = (hitsBank(snap, "energy") + Math.max(0, snap.action.castEnergy)) / RESOURCE_SCALE.energy;
  // energy banks `hits x (1 + Hit Energy Multiplier) x ER + cast + added` (evaluate.ts): the hits'
  // multiplier its own section, the Total before ER, and ER below it
  const hitEnergy = hitsBank(snap, "energy");
  if (hitEnergy > 0) {
    const scaled = hitEnergy / RESOURCE_SCALE.energy * (1 + snap.stat(Stat.HitEnergyMult) / 100);
    const rate = tracing(snap, keysFor(snap.action, Stat.HitEnergyMult));
    sources.energy = [...(sources.energy ?? []), ...rate.map((r) => ({ ...r, section: HIT_ENERGY_MULT }))];
    raw["moved:energy"] = (Number(raw["moved:energy"]) || 0) - hitEnergy / RESOURCE_SCALE.energy + scaled;
    // ...then the half every teammate is handed, the multiplier in but not this ER (each takes it
    // through their own), and the Energy Regen
    // the hits were scaled by: each source on its own row, unmerged, so a kit's conditional bonus
    // reads apart from its base 100%, then their sum
    const shared: TraceEntry = { source: "", label: "Energy Shared", value: scaled / 2, summary: true, joined: true,
      place: "afterTotal" };
    const regen = tracing(snap, keysFor(snap.action, Stat.ER), false)
      .map((r) => ({ ...r, percent: true, section: ENERGY_REGEN, place: "afterTotal" as const }));
    sources.energy = [...sources.energy, shared, ...regen];
    if (regen.length) {
      sources.energy.push({
        source: "", label: "Total", value: regen.reduce((n, r) => n + r.value, 0), percent: true, summary: true,
        section: ENERGY_REGEN, place: "afterTotal",
      });
    }
  }
  // off-tune: built amount x its multiplier x Buildup Rate, then the cast's own and direct off-tune
  // on top (a drain skips both)
  const declaredOfftune = hitsBank(snap, "offtune") + added(7).reduce((n, r) => n + r.value, 0);
  const buildingOfftune = declaredOfftune < 0 ? declaredOfftune
    : declaredOfftune * (1 + snap.stat(Stat.OfftuneMult) / 100);
  if (buildingOfftune > 0) {
    const mult = tracing(snap, keysFor(snap.action, Stat.OfftuneMult));
    if (mult.length) sources.offtune = [...(sources.offtune ?? []),
      ...mult.map((r) => ({ ...r, section: OFFTUNE_MULT }))];
    const rate = tracing(snap, keysFor(snap.action, Stat.OfftuneBuildup));
    if (rate.length) sources.offtune = [...(sources.offtune ?? []),
      ...rate.map((r) => ({ ...r, section: OFFTUNE_RATE }))];
  }
  const direct = added(8);
  raw["moved:offtune"] = ((buildingOfftune < 0
    ? buildingOfftune
    : buildingOfftune * (snap.stat(Stat.OfftuneBuildup) / 100))
    + snap.action.castOfftune + direct.reduce((n, r) => n + r.value, 0)) / RESOURCE_SCALE.offtune;
  if (direct.length) {
    sources.offtune = [...(sources.offtune ?? []), ...apart(direct.map((r) => ({
      ...r, value: r.value / RESOURCE_SCALE.offtune, section: "Direct Offtune",
    })))];
    buffed.add("offtune");
  }
  // forte: the action's declared delta plus whatever a hook added (`addGain()`)
  const FORTE_FIELD = ["forte1", "forte2", "forte3", "forte4", "forte5"] as const;
  FORTE_GAUGES.forEach((key, i) => {
    const unit = snap.forteScale[i]!;
    const traced = added(2 + i).map((r) => ({ ...r, value: r.value * unit }));
    const rows: TraceEntry[] = [];
    // a cast that wipes the bar first: its own row says so rather than carrying a figure, since
    // what it takes off is whatever happened to be there
    if (snap.action.resetForte[i]) {
      rows.push({ source: snap.action.name, value: 0, text: "Reset", owner: snap.member, frame: snap.realStarts });
    }
    // the same two decimals the gauge's own column prints, so a fractional gain reads as one
    rows.push(...ownShares(snap, snap.action.castForte[i]! * unit, FORTE_FIELD[i]!, unit));
    rows.push(...apart(traced));
    if (rows.length) sources[`gauge:${RESOURCE_NAME[key]}`] = rows;
    raw[`moved:gauge:${RESOURCE_NAME[key]}`] = rows.reduce((n, r) => n + r.value, 0);
    if (snap.action.resetForte[i]) raw[`clear:gauge:${RESOURCE_NAME[key]}`] = 1;
  });
  // mv: `(base + added) x (1 + MulMv)` — the multiplying rows get their own section
  if (!raw.mv) delete sources.mv;
  else {
    const isFactor = (r: TraceEntry) => r.stat !== undefined && splitStat(r.stat)[0] === Stat.MulMv;
    const parts = sources.mv ?? [];
    if (parts.length) buffed.add("mv");
    // the base a line per bullet, at the frame it lands, as the gauges' own shares are
    sources.mv = [
      ...apart(ownShares(snap, 0, "mv", 1 / MV_UNIT).map((r) => ({ ...r, percent: true }))),
      ...parts.filter((r) => !isFactor(r)),
      ...parts.filter(isFactor).map((r) => ({ ...r, section: MV_MULTIPLIER })),
    ];
  }

  // vuln: Damage Reduce reads flipped, as the vulnerability it is; sections in VULN_PARTS order, TBB before the
  // Equalizer, and no Totals: the panel ends on the product worked through (below)
  if (sources.dealt?.length) {
    const order = [Stat.DamageReduce, Stat.UniqueAmp1, Stat.UniqueAmp2, Stat.TBB, Stat.MatrixEqualizer];
    const rank = (r: TraceEntry) => (r.stat === undefined ? order.length : order.indexOf(splitStat(r.stat)[0] as Stat));
    sources.dealt = sources.dealt.map((r) => (rank(r) === 0 ? { ...r, value: -r.value } : r))
      .sort((a, b) => rank(a) - rank(b));
  }

  // scaler: a Total per section, then a "Final X" section with the stat itself and how far the
  // build lifts it over base — the fold is the engine's (damage.ts's `foldStat`), read back off
  // the figure it already produced rather than worked out a second time here
  const tracedScaler = sources.scaler;
  if (scaler && tracedScaler) {
    const [baseStat, bonusStat, flatStat] = scaler.stats;
    const sum = (stat: Stat) => tracedScaler
      .filter((r) => r.stat !== undefined && splitStat(r.stat)[0] === stat)
      .reduce((n, r) => n + r.value, 0);
    // the fold floors the base before taking the percentage, so the lift is measured off that
    const base = Math.floor(sum(baseStat));
    if (base) {
      const subtotal = (stat: Stat, percent: boolean): TraceEntry[] => (
        tracedScaler.some((r) => r.stat !== undefined && splitStat(r.stat)[0] === stat)
          ? [{ source: "", label: "Total", value: sum(stat), section: SECTION_OF[stat], percent, summary: true }]
          : []);
      const final = `Final ${scaler.word}`;
      sources.scaler = [
        ...tracedScaler,
        ...subtotal(baseStat, false), ...subtotal(bonusStat, true), ...subtotal(flatStat, false),
        { source: "", label: "Total", value: snap[scaler.key], section: final, summary: true },
        // the stat as the damage formula takes it, floored
        { source: "", label: `${scaler.full} Multiplier`, value: damageFactors(snap).finalStat, mult: true,
          section: final, summary: true, joined: true },
        { source: "", label: `Effective ${scaler.word} Bonus`, value: (snap[scaler.key] / base - 1) * 100,
          section: final, percent: true, digits: 2, summary: true },
      ];
    }
  }

  // below each column's Total, the factor it puts into the damage formula (damage.ts `damageFactors`);
  // a tune hit's Tune Break Boost reads under vuln
  if (dealsDamage && !fixed(snap.action)) {
    const f = damageFactors(snap);
    const below = (key: string, label: string, value: number, mult = true): void => {
      if (!sources[key]) return;
      sources[key] = [...sources[key]!, { source: "", label, value, digits: 3, summary: true, joined: true,
        place: "afterTotal", ...(mult ? { mult: true } : {}) }];
    };
    below("dmgBonus", "Damage Bonus Multiplier", f.bonusFactor);
    below("amp", "Amplification Multiplier", f.ampFactor);
    if (sources.dealt) {
      // each factor as `(1 + x%)`, the Equalizer dividing; the TBB factor is 1 off a tune hit
      const pct = (factor: number): string => `${fmtPct((factor - 1) * 100)}%`;
      const terms = [f.reduceFactor, f.uniqueAmp1Factor, f.uniqueAmp2Factor, f.tbbFactor]
        .filter((x) => x !== 1).map((x) => `(1 + ${pct(x)})`).join(" × ")
        + (f.matrixFactor !== 1 ? ` / (1 + ${pct(1 / f.matrixFactor)})` : "");
      const lift = vulnLift(snap);
      sources.dealt = [...sources.dealt,
        { source: "", label: "Total Vulnerability", formula: terms ? `${terms} − 1` : undefined, value: lift,
          percent: true, summary: true, place: "afterTotal" },
        { source: "", label: "Vulnerability Multiplier", formula: `1 + ${fmtPct(lift)}%`, value: 1 + lift / 100,
          digits: 3, mult: true, summary: true, joined: true, place: "afterTotal" }];
    }
    below("effRes", "Resistance Multiplier", f.resFactor);
    below("cr", "Average Crit Multiplier", f.critFactor);
    below("cd", "Average Crit Multiplier", f.critFactor);
  }

  // a group row: stat columns are the last member's; the accumulating columns are rebuilt across
  // every member, panels laid end to end and folded
  if (members.length > 1) {
    const per = members.map((m) => rowValues(m, { mv: landedMv(m), avg: 0 }));
    for (const key of ["short:energy", "short:concerto", "short:offtune",
        ...FORTE_GAUGES.map((k) => `short:gauge:${RESOURCE_NAME[k]}`)]) {
      raw[key] = per.some((p) => Number(p.raw[key])) ? 1 : 0;
    }
    for (const key of COMBINED_COLUMNS) {
      if (sources[key] === undefined && key === "mv") continue;
      // the rate sections are the last member's to carry one, a member banking no energy aside
      const rated = per.map((p) => (p.sources[key] ?? []).some((r) => r.section === ENERGY_REGEN ||
        RATE_SECTIONS.has(r.section ?? "")));
      const last = rated.lastIndexOf(true) < 0 ? per.length - 1 : rated.lastIndexOf(true);
      const kept = per.flatMap((p, k) => (p.sources[key] ?? [])
        .filter((r) => (r.section !== ENERGY_REGEN && !RATE_SECTIONS.has(r.section ?? "")) || k === last));
      // the Energy Regen section stands as the last member's, never folded: a kit's base and its own
      // bonus share a source
      const rows = [...foldDuplicates(kept.filter((r) => r.section !== ENERGY_REGEN)),
        ...kept.filter((r) => r.section === ENERGY_REGEN)];
      if (rows.length) sources[key] = rows; else delete sources[key];
      if (per.some((p) => p.buffed.has(key))) buffed.add(key);
      const moved = `moved:${key}`;
      if (per.some((p) => p.raw[moved] !== undefined)) raw[moved] = per.reduce((n, p) => n + (Number(p.raw[moved]) ||
        0), 0);
    }
    raw["gen:energy"] = per.reduce((n, p, k) => n + (members[k]!.member === snap.member ? Number(p.raw["gen:energy"]) ||
      0 : 0), 0);
    FORTE_GAUGES.forEach((key, i) => {
      raw[`before:gauge:${RESOURCE_NAME[key]}`] = shownBefore(members[0]!, 3 + i) * members[0]!.forteScale[i]!;
    });
    raw["before:energy"] = shownBefore(members[0]!, 0) / RESOURCE_SCALE.energy;
    raw["before:concerto"] = shownBefore(members[0]!, 1) / RESOURCE_SCALE.concerto;
    raw["before:offtune"] = shownBefore(members[0]!, 2) / RESOURCE_SCALE.offtune;
    // ...and leaves them where the group's last press of its member does: a trailing dash's own too
    const own = members.filter((m) => m.member === snap.member), end = own[own.length - 1] ?? snap;
    // a running gauge reads where the last of them to move or feed it left it, as the opened rows do: a queued hit
    // landing past a Tune Break reads the bar the break drained
    (["energy", "concerto", "offtune"] as const).forEach((key, i) => {
      const k = per.map((p, j) => members[j]!.member === snap.member && (Math.abs((Number(p.raw[key]) || 0)
        - (Number(p.raw[`before:${key}`]) || 0)) >= 1e-9 || (p.sources[key] ?? []).some((r) =>
        !RATE_SECTIONS.has(r.section ?? "")))).lastIndexOf(true);
      raw[key] = shown(k < 0 ? end : members[k]!, i) / RESOURCE_SCALE[key];
    });
    FORTE_GAUGES.forEach((key, i) => { raw[`gauge:${RESOURCE_NAME[key]}`] = shown(end, 3 + i) * end.forteScale[i]!; });
  }

  // avg: every damaging hit the row landed, its members' in turn, each press counted from 1 — the
  // panel is a table of them (popovers.ts `hitsPopover`), so the column's own rows are left empty
  const hits: RowHit[] = dealsDamage
    ? (members.length ? members : [snap]).flatMap((m) => (m.hitLog ?? (landedMv(m) ? [hitDamage(m)] : [])).map((h,
      k) => ({ ...h, n: k + 1, source: m.action.name, owner: m.member, frame: h.at ?? m.realStarts })))
    : [];
  if (dealsDamage) sources.avg = [];

  // a press with no bullets deals as nothing, so it shows no stats — only the gauges its cast moved
  if (!(members.length ? members : [snap]).some((m) => m.action.bullets.length)) {
    for (const key of STAT_COLUMNS) {
      raw[key] = null;
      delete sources[key];
      buffed.delete(key);
    }
    delete raw["empty:scaler"];
  }
  return { raw, sources, buffed, hits };
}

