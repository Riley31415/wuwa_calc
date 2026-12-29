import { damageFactors, defFactorOf, DOT_CONSTANT, effectiveRes, effectiveShred, ENEMY_DEF, OWN_DEF, Part, RESONATOR_LEVEL, TUNE_CONSTANT } from "./game/damage.js";
import { Stat, EnemyStat, scopedStat, splitStat, statLabel, tagKind, TAG_NAME, CAST_NAME, INPUT_NAME, statDisplayScale, ENERGY_UNIT, CONCERTO_UNIT, MV_UNIT } from "./game/stats.js";
import type { Input, Scaling, StatKey, Tag } from "./game/stats.js";
import { Bar, HIT_PRECISION, scalerValue } from "./game/trace.js";
import type { Bullet, Hit, Snap, StatEntry, TimingKind } from "./game/trace.js";
import type { Column } from "./report.js";
import { fmt } from "./ui/format.js";

export { fmt };

export interface TraceEntry {
  source: string;
  stat?: StatKey;
  value: number;
  section?: string | null;
  percent?: boolean;
  mult?: boolean;
  place?: "beforeTotal" | "afterTotal";
  joined?: boolean;
  label?: string;
  digits?: number;
  owner?: string | null;
  summary?: boolean;
  count?: number;
  text?: string;
  formula?: string;
  frame?: number;
}

export type RawRow = Record<string, number | string | null | undefined>;
export type Sources = Record<string, TraceEntry[]>;


// Truncates, never rounds up, as the game does. toFixed(6) first clears binary noise:
// 2.67 * 100 is 266.99999999999997, which would print 2.66
export const fmtPct = (v: number | string | null | undefined, pad = false): string =>
  (typeof v === "number" ? fmt(Number(v.toFixed(4)), 2, pad) : fmt(v));
export const fmtPctCell = (v: number, key: string, pad = false): string =>
  fmt(Number(v.toFixed(4)), key === "mv" ? 2 : 1, pad);

const exact = new Intl.NumberFormat("en-US", { maximumFractionDigits: 10 });
export const fmtExact = (v: number | string | null | undefined): string =>
  (typeof v === "number" ? exact.format(v) : String(v ?? ""));

const BLOCKS = ["swap", "morph", "arrival", "input", "dodge", "jump", "echo", "tuneBreak"];
export const FORTE_GAUGES = ["gauge:forte1", "gauge:forte2", "gauge:forte3"];

export const clockAt = (frame: number): string => {
  const cs = Math.floor((frame * 100) / 60);
  const min = Math.floor(cs / 6000), sec = Math.floor(cs / 100) % 60, frac = String(cs % 100).padStart(2, "0");
  return min ? `${min}:${String(sec).padStart(2, "0")}.${frac}s` : `${sec}.${frac}s`;
};

export const PAD_DIGITS_COLUMNS = new Set(["energy", "concerto", "offtune", "mv", "dmgBonus", "amp", "cr", "cd",
  "dealt", "effDef",
  ...FORTE_GAUGES]);
export const GROUPED_COLUMNS = new Set(["avg"]);

export const decimalsOf = (v: number): number => {
  const text = (Math.trunc(Number((Math.abs(v) * 100).toFixed(6))) / 100).toFixed(2);
  return text.endsWith("00") ? 0 : text.endsWith("0") ? 1 : 2;
};

export const digitsOf = (raw: RawRow, col: Column): number => {
  const own = raw[`digits:${col.key}`];
  return typeof own === "number" ? own : (col.digits ?? 0);
};

const keysFor = (snap: Snap, ...stats: (Stat | EnemyStat)[]): StatKey[] => stats.flatMap((stat) =>
  [stat, ...[snap.element, snap.type, snap.subtype].flatMap((tag) => (tag === null ? [] : scopedStat(tag, stat)))]);

const scalingOf = (snap: Snap): Scaling => snap.press.scaling;
const tune = (snap: Snap): boolean => ["Tune", "Concord"].includes(scalingOf(snap));
const dot = (snap: Snap): boolean => scalingOf(snap) === "Dot";
const fixed = (snap: Snap): boolean => scalingOf(snap) === "Fixed";
const concord = (snap: Snap): boolean => scalingOf(snap) === "Concord";
const special = (snap: Snap): boolean => dot(snap) || tune(snap) || fixed(snap);

const SCALERS: Partial<Record<Scaling, { word: string; full: string; stats: [Stat, Stat, Stat] }>> = {
  Atk: { word: "ATK", full: "Attack", stats: [Stat.BaseAtk, Stat.BonusAtk, Stat.FlatAtk] },
  Hp: { word: "HP", full: "HP", stats: [Stat.BaseHp, Stat.BonusHp, Stat.FlatHp] },
  Def: { word: "DEF", full: "Defense", stats: [Stat.BaseDef, Stat.BonusDef, Stat.FlatDef] },
};
const scalerOf = (snap: Snap) => SCALERS[scalingOf(snap)];

const TUNE_SCALER = { value: TUNE_CONSTANT, label: `Tune Break constant at resonator level ${RESONATOR_LEVEL}` };
const CONSTANT_SCALERS: Partial<Record<Scaling, { value: number; label: string }>> = {
  Dot: { value: DOT_CONSTANT, label: `Negative Status constant at resonator level ${RESONATOR_LEVEL}` },
  Tune: TUNE_SCALER, Concord: TUNE_SCALER,
};

const VULN_PARTS = [Stat.DamageReduce, Stat.UniqueAmp1, Stat.UniqueAmp2, Stat.MatrixEqualizer] as const;
const factorsOf = (snap: Snap) => damageFactors(snap.stats, scalingOf(snap), scalerValue(snap.stats, scalingOf(snap)));
const vulnLift = (snap: Snap): number => {
  const f = factorsOf(snap);
  return (f.uniqueAmp1 * f.uniqueAmp2 * f.reduce * f.matrix * f.tuneBreakBoost - 1) * 100;
};

const FEEDS: Record<string, (snap: Snap) => StatKey[]> = {
  scaler: (s) => keysFor(s, ...scalerOf(s)?.stats ?? []),
  mv: (s) => keysFor(s, Stat.AddMv, Stat.MulMv),
  cr: (s) => (fixed(s) ? [] : special(s) ? ownKeys(s, Stat.CritRate) : keysFor(s, Stat.CritRate)),
  cd: (s) => (fixed(s) ? [] : special(s) ? ownKeys(s, Stat.CritDmg) : keysFor(s, Stat.CritDmg)),
  dmgBonus: (s) => (special(s) ? [] : keysFor(s, Stat.DmgBonus)),
  amp: (s) => (tune(s) || fixed(s) ? [] : dot(s) ? ownKeys(s, Stat.Amp) : keysFor(s, Stat.Amp)),
  dealt: (s) => (fixed(s) ? [] : tune(s) ? keysFor(s, ...VULN_PARTS, Stat.TBB)
    : dot(s) ? ownKeys(s, ...VULN_PARTS) : keysFor(s, ...VULN_PARTS)),
  effDef: (s) => (fixed(s) || concord(s) ? [] : dot(s) ? keysFor(s, EnemyStat.DefReduce)
    : keysFor(s, EnemyStat.DefReduce, Stat.DefPen, Stat.DefIgnore)),
  effRes: (s) => (fixed(s) ? [] : dot(s) ? keysFor(s, EnemyStat.ResReduce)
    : keysFor(s, Stat.ResIgnore, EnemyStat.ResReduce)),
};
// Of a stat, only what was given to the hit's own subtype.
function ownKeys({ subtype }: Snap, ...stats: Stat[]): StatKey[] {
  return subtype === null ? [] : stats.map((stat) => scopedStat(subtype, stat));
}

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

export interface InfoEntry { label: string; value: string; source?: string }

const spanText = (span: [number, number] | null): string | null => span && `${span[0]}f-${span[1]}f`;
export const actionInfo = ({ press, type, source }: Snap): InfoEntry[] => {
  const info: InfoEntry[] = [];
  const push = (label: string, value: string | null): void => { if (value) info.push({ label, value }); };
  const frame = (n: number | null): string | null => (n === null ? null : `${n}f`);
  const named = (name: string): string | null => (name === "None" ? null : name);
  push("Input", press.input === "None" ? null : press.inputs.map((i) => INPUT_NAME[i]).join(" / "));
  push("Node", named(press.node));
  push("Cast", named(CAST_NAME[press.cast]));
  push("Subcast", named(CAST_NAME[press.subcast]));
  const { bullets } = press;
  const kinds = (of: (h: Bullet) => Tag | null, also: Tag | null = null): string | null =>
    [...new Set([...bullets.map(of), also])].flatMap((tag) => (tag === null ? [] : TAG_NAME[tag])).join(", ");
  push("Attribute", kinds((h) => h.element));
  push("Scaling", bullets.length ? named(press.scaling)?.toUpperCase() ?? null : null);
  push("Type", kinds((h) => h.type, type));
  push("Subtype", kinds((h) => h.subtype));
  push("End Position", press.ends?.toUpperCase() ?? null);
  push("Cast Priority", press.castPriority === null ? null : String(press.castPriority));
  push("Chain Frame", frame(press.chainFrame));
  push("Break Point", frame(press.breakPoint));
  push("End Skill", frame(press.endSkill || null));
  push("Anim Priority", press.animPriority.map(([f, level]) => `${f}f: ${level}`).join(", "));
  push("Blocks", BLOCKS.filter((b) => press.blocks[b]! > 0).map((b) => `${b} ${press.blocks[b]}f`).join(", "));
  push("Outro Buff", frame(press.outroBuff || null));
  push("Time Stop", spanText(press.timeStop));
  push("Motion Stop", spanText(press.motionStop));
  push("Bullets", bullets.map((h) => `${h.at}f`).join(", "));
  push("Commits", bullets.some((h) => h.commit !== h.at) ? bullets.map((h) => `${h.commit}f`).join(", ") : null);
  if (source) info.push({ label: "Source", value: source.name, source: source.owner });
  return info;
};

function tagRank(key: StatKey): number {
  const tag = splitStat(key)[1];
  return tag === null ? 0 : tagKind(tag);
}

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

function tracing(snapshot: Snap, stats: StatKey[], merge = true): TraceEntry[] {
  const by = new Map<string, TraceEntry>();
  const rows: TraceEntry[] = [];
  const entries = snapshot.entries;
  for (const i of entriesOf(entries, stats)) {
    const e = entries[i]!;
    const key = `${e.owner} ${e.source} ${e.stat}`;
    const seen = merge ? by.get(key) : undefined;
    if (seen) seen.value += e.value / statDisplayScale(splitStat(e.stat)[0]);
    else {
      const [stat, tag] = splitStat(e.stat);
      const base = e.source === BASE_RESISTANCE;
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

export const gaugeSuffix = (raw: RawRow, key: string): string => {
  const cap = raw[`max:${key}`];
  return typeof cap === "number" ? `/${fmt(cap, decimalsOf(cap), false, false)}` : "";
};

const BASE_RESISTANCE = "Base Resistance";
const RESOURCE_SCALE = { energy: ENERGY_UNIT, concerto: CONCERTO_UNIT, offtune: 10000 } as const;

export interface RowValues {
  raw: RawRow;
  sources: Sources;
  buffed: Set<string>;
  hits: RowHit[];
}

export interface RowHit extends Hit { source: string; owner: string }

const RUNNING = [["energy", Bar.Energy], ["concerto", Bar.Concerto], ["offtune", Bar.Offtune]] as const;
const COMBINED_COLUMNS = ["mv", "energy", "concerto", "offtune",
  ...FORTE_GAUGES];

const wentThrough = (row: TraceEntry): boolean => row.mult === true || row.section === MV_MULTIPLIER;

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

const OFFTUNE_RATE = "Buildup Rate";
const OFFTUNE_MULT = "Offtune Multiplier";
const HIT_ENERGY_MULT = "Hit Energy Multiplier";
const CAST_ENERGY = "Cast Energy";
const HIT_ENERGY = "Energy";
const BETWEEN = "Between Actions";
export const RATE_SECTIONS = new Set([OFFTUNE_RATE, OFFTUNE_MULT, HIT_ENERGY_MULT]);
const ENERGY_REGEN = "Energy Regen";
const MV_MULTIPLIER = "MV Multiplier";

export function tagOf(snap: Snap, next = snap.cut?.into): { text: string; kind: string; note: string } | null {
  const { cut, press } = snap;
  if (!cut || press.input === "None" || press.cast === "Outro" || cut.at === press.opensAt ||
    cut.at - cut.delay >= press.opensAt) return null;
  const word = next && NEXT_WORD[next] || "cancel";
  const kind = word === "swap" ? "swap" : cut.at <= HIT_PRECISION ? "insta" : cut.at < press.cutFrame ? "hit"
    : "cancel";
  return { text: `${word} @ ${cut.at}f`, kind, note: intentNote(snap) };
}
function intentNote({ cut, press }: Snap): string {
  const { timing, nth } = cut!;
  if (timing === "Hit" && nth > 1) return `Cancel after hit ${nth}`;
  if (timing === "Hit" && nth === 0) return "Cancel after last hit";
  if (timing === "Hit" && nth < 0) return `Cancel after hit ${1 - nth} from the end`;
  if (timing === "Commit" && nth > 0 && nth < press.bullets.length) return `Cancel endlag after commit ${nth}`;
  if (timing === "Commit" && nth < 0) return `Cancel endlag after commit ${1 - nth} from the end`;
  return INTENT_NOTE[timing];
}
const INTENT_NOTE: Record<TimingKind, string> = {
  Implied: "Cancel endlag after lastcommit, or into a swap as soon as possible",
  Instant: "Cancel as soon as possible",
  Hit: "Cancel after first hit",
  Commit: "Cancel endlag after lastcommit",
};
const NEXT_WORD: Partial<Record<Input, string>> = { Dodge: "dodge", Jump: "jump", SwapOut: "swap",
  TuneBreak: "break" };
export function putTag(raw: RawRow, snap: Snap, swapIn = snap.opens, next = snap.cut?.into): void {
  const tag = tagOf(snap, next);
  if (!tag) return;
  const swapCut = swapIn && tag.kind === "insta";
  raw["tag:action"] = swapCut ? `swapin ${tag.text}` : tag.text;
  raw["tagkind:action"] = swapCut ? "swapin" : tag.kind;
  raw["tagnote:action"] = swapCut ? `Forced by swap in. ${tag.note}` : tag.note;
}

const perBullet = new WeakSet<TraceEntry>();
function apart(rows: TraceEntry[]): TraceEntry[] {
  for (const r of rows) perBullet.add(r);
  return rows;
}
type Share = "mv" | Bar;
const shareOf = (b: Bullet, of: Share): number => (of === "mv" ? b.mv : b.gives[of]!);
function ownShares(snap: Snap, cast: number, of: Share, unit: number, castSection?: string,
    hitSection?: string): TraceEntry[] {
  const own = (value: number, frame: number, section?: string): TraceEntry => ({ source: snap.press.name, value,
    owner: snap.member, frame, ...(section ? { section } : {}) });
  const rows = cast ? [own(cast, snap.at, castSection)] : [];
  snap.press.bullets.forEach((b, k) => {
    if (!shareOf(b, of) || !landed(snap, k)) return;
    const row = own(shareOf(b, of) * unit, landedAt(snap, k)?.at ?? snap.at + b.at, hitSection);
    perBullet.add(row);
    rows.push(row);
  });
  return rows;
}
const landedAt = (s: Snap, k: number): Hit | undefined => s.hits.find((hit) => hit.bullet === k);
const landed = (s: Snap, k: number): boolean => !s.press.bullets[k]!.mv || !!landedAt(s, k);
const hitsBank = (s: Snap, of: Share): number =>
  s.press.bullets.reduce((n, b, k) => n + (landed(s, k) ? shareOf(b, of) : 0), 0);

const STAT_COLUMNS = ["scaler", "mv", "dmgBonus", "amp", "cr", "cd", "dealt", "effDef", "effRes", "avg"] as const;

export function rowValues(snap: Snap, { mv, avg }: { mv: number; avg: number }, members: Snap[] = []): RowValues {
  const dealsDamage = mv !== 0, { stats, press } = snap;
  const scaler = scalerOf(snap), constant = CONSTANT_SCALERS[scalingOf(snap)];
  const scaled = scalerValue(stats, scalingOf(snap));
  const own = (whole: Stat, ofSubtype: Part): number => stats[special(snap) ? ofSubtype : whole]!;
  const buffed = new Set<string>();
  const raw: RawRow = {
    member: snap.member,
    scaler: scaler ? scaled : constant?.value ?? null,
    mv: dealsDamage && !fixed(snap) ? mv / MV_UNIT : null,
    dmgBonus: special(snap) ? null : stats[Stat.DmgBonus]!,
    amp: fixed(snap) || tune(snap) ? null : own(Stat.Amp, Part.SubtypeAmp),
    cr: fixed(snap) ? null : own(Stat.CritRate, Part.SubtypeCritRate),
    cd: fixed(snap) ? null : own(Stat.CritDmg, Part.SubtypeCritDmg),
    dealt: fixed(snap) ? null : vulnLift(snap),
    effDef: fixed(snap) || concord(snap) ? null : effectiveShred(stats, scalingOf(snap)) * 100,
    effRes: fixed(snap) ? null : effectiveRes(stats, scalingOf(snap)),
    avg: dealsDamage ? avg : null,
  };
  for (const [key, bar] of RUNNING) {
    raw[key] = snap.after[bar]! / RESOURCE_SCALE[key];
    raw[`before:${key}`] = snap.before[bar]! / RESOURCE_SCALE[key];
    raw[`short:${key}`] = snap.short[bar] ? 1 : 0;
  }
  FORTE_GAUGES.forEach((key, i) => {
    const unit = snap.forteScale[i]!;
    raw[key] = snap.after[Bar.Forte + i]! * unit;
    raw[`before:${key}`] = snap.before[Bar.Forte + i]! * unit;
    if (snap.maxForte[i]) raw[`max:${key}`] = snap.maxForte[i]! * unit;
    raw[`short:${key}`] = snap.short[Bar.Forte + i] ? 1 : 0;
  });

  const sources: Sources = {};
  for (const [key, feeds] of Object.entries(FEEDS)) sources[key] = tracing(snap, feeds(snap));
  if (constant) raw["empty:scaler"] = constant.label;
  sources.effRes = (sources.effRes ?? []).map((r) => ({ ...r, value: -r.value }));
  if (!fixed(snap) && !concord(snap)) {
    const pct = (v: number): string => `${fmtPct(v)}%`;
    const reduce = stats[EnemyStat.DefReduce]!;
    const pen = dot(snap) ? 0 : stats[Stat.DefPen]!;
    const ignore = dot(snap) ? 0 : stats[Stat.DefIgnore]!;
    const n = (v: number): string => fmt(v, 4, false, false);
    const floored = reduce ? Math.floor(ENEMY_DEF * (1 - reduce / 100)) : ENEMY_DEF;
    const reducedDef = floored - ENEMY_DEF * pen / 100;
    const finalDef = (1 - effectiveShred(stats, scalingOf(snap))) * ENEMY_DEF;
    const base = n(ENEMY_DEF), final = n(finalDef), own = n(OWN_DEF);
    const step = (label: string, formula: string, value: number, more: Partial<TraceEntry> = {}): TraceEntry =>
      ({ source: "", label, formula, value, summary: true, place: "afterTotal", joined: true, ...more });
    sources.effDef = [
      ...(sources.effDef ?? []),
      step("Enemy Base DEF", `792 + 8 × ${n((ENEMY_DEF - 792) / 8)}`, ENEMY_DEF, { joined: false }),
      ...reduce ? [step("Enemy Reduced DEF", `floor(${base} × (1 − ${pct(reduce)}))`, floored)] : [],
      ...pen ? [step("Enemy Penetrated DEF", `${n(floored)} − ${base} × ${pct(pen)}`, reducedDef)] : [],
      ...ignore ? [step("Enemy Ignored DEF", `${n(reducedDef)} × (1 − ${pct(ignore)})`, finalDef)] : [],
      ...reduce || pen || ignore ? [step("Total DEF Shred", `1 − ${final} / ${base}`, effectiveShred(stats,
        scalingOf(snap)) * 100,
        { percent: true })] : [],
      step("Attacker Value", `800 + 8 × ${RESONATOR_LEVEL}`, OWN_DEF, { joined: false }),
      step("Defense Multiplier", `${own} / (${own} + ${final})`, defFactorOf(stats, scalingOf(snap)),
        { digits: 4, mult: true }),
    ];
  }

  const added = (bar: Bar): TraceEntry[] => snap.gains.filter((g) => g.gains[bar] !== 0 && g.when !== "shared")
    .map((g) => ({
      source: g.source, value: g.gains[bar]!, owner: g.owner ?? undefined, frame: g.at,
      ...(g.when === "between" ? { label: "between actions", section: BETWEEN }
        : g.when === "cast" ? { label: "on cast" } : {}),
    }));
  for (const [key, bar] of RUNNING) {
    let traced = added(bar).map((r) => ({ ...r, value: r.value / RESOURCE_SCALE[key] }));
    const energy = key === "energy";
    const own = ownShares(snap, press.gives[bar]! / RESOURCE_SCALE[key], bar, 1 / RESOURCE_SCALE[key],
      energy ? CAST_ENERGY : undefined, energy ? HIT_ENERGY : undefined);
    if (energy) {
      const at = (section: string) => (r: TraceEntry): TraceEntry => ({ ...r, section });
      const onCast = (r: TraceEntry): boolean => r.label === "on cast";
      const between = (r: TraceEntry): boolean => r.section === BETWEEN;
      traced = [...traced.filter(onCast).map(at(CAST_ENERGY)), ...traced.filter((r) => !onCast(r) && !between(r))
        .map(at(HIT_ENERGY)), ...traced.filter(between)];
    }
    const rows: TraceEntry[] = [...own, ...apart(traced)];
    if (rows.length) sources[key] = rows;
    if (traced.length) buffed.add(key);
    raw[`moved:${key}`] = rows.reduce((n, r) => n + r.value, 0);
  }
  raw["gen:energy"] = (hitsBank(snap, Bar.Energy) + Math.max(0, press.gives[Bar.Energy]!)) / RESOURCE_SCALE.energy;
  const hitEnergy = hitsBank(snap, Bar.Energy);
  if (hitEnergy > 0) {
    const scaled = hitEnergy / RESOURCE_SCALE.energy * (1 + stats[Stat.HitEnergyMult]! / 100);
    const rate = tracing(snap, keysFor(snap, Stat.HitEnergyMult));
    sources.energy = [...(sources.energy ?? []), ...rate.map((r) => ({ ...r, section: HIT_ENERGY_MULT }))];
    raw["moved:energy"] = (Number(raw["moved:energy"]) || 0) - hitEnergy / RESOURCE_SCALE.energy + scaled;
    const shared: TraceEntry = { source: "", label: "Energy Shared", value: scaled / 2, summary: true, joined: true,
      place: "afterTotal" };
    const regen = tracing(snap, keysFor(snap, Stat.ER), false)
      .map((r) => ({ ...r, percent: true, section: ENERGY_REGEN, place: "afterTotal" as const }));
    sources.energy = [...sources.energy, shared, ...regen];
    if (regen.length) {
      sources.energy.push({
        source: "", label: "Total", value: regen.reduce((n, r) => n + r.value, 0), percent: true, summary: true,
        section: ENERGY_REGEN, place: "afterTotal",
      });
    }
  }
  const declaredOfftune = hitsBank(snap, Bar.Offtune) + added(Bar.Offtune).reduce((n, r) => n + r.value, 0);
  const buildingOfftune = declaredOfftune < 0 ? declaredOfftune
    : declaredOfftune * (1 + stats[Stat.OfftuneMult]! / 100);
  if (buildingOfftune > 0) {
    const mult = tracing(snap, keysFor(snap, Stat.OfftuneMult));
    if (mult.length) sources.offtune = [...(sources.offtune ?? []),
      ...mult.map((r) => ({ ...r, section: OFFTUNE_MULT }))];
    const rate = tracing(snap, keysFor(snap, Stat.OfftuneBuildup));
    if (rate.length) sources.offtune = [...(sources.offtune ?? []),
      ...rate.map((r) => ({ ...r, section: OFFTUNE_RATE }))];
  }
  const direct = added(Bar.DirectOfftune);
  raw["moved:offtune"] = ((buildingOfftune < 0
    ? buildingOfftune
    : buildingOfftune * (stats[Stat.OfftuneBuildup]! / 100))
    + press.gives[Bar.Offtune]! + direct.reduce((n, r) => n + r.value, 0)) / RESOURCE_SCALE.offtune;
  if (direct.length) {
    sources.offtune = [...(sources.offtune ?? []), ...apart(direct.map((r) => ({
      ...r, value: r.value / RESOURCE_SCALE.offtune, section: "Direct Offtune",
    })))];
    buffed.add("offtune");
  }
  FORTE_GAUGES.forEach((key, i) => {
    const unit = snap.forteScale[i]!;
    const traced = added(Bar.Forte + i).map((r) => ({ ...r, value: r.value * unit }));
    const rows: TraceEntry[] = [];
    if (press.empties[i]) {
      rows.push({ source: press.name, value: 0, text: "Reset", owner: snap.member, frame: snap.at });
    }
    rows.push(...ownShares(snap, press.gives[Bar.Forte + i]! * unit, Bar.Forte + i, unit));
    rows.push(...apart(traced));
    if (rows.length) sources[key] = rows;
    raw[`moved:${key}`] = rows.reduce((n, r) => n + r.value, 0);
    if (press.empties[i]) raw[`clear:${key}`] = 1;
  });
  if (!raw.mv) delete sources.mv;
  else {
    const isFactor = (r: TraceEntry) => r.stat !== undefined && splitStat(r.stat)[0] === Stat.MulMv;
    const parts = sources.mv ?? [];
    if (parts.length) buffed.add("mv");
    sources.mv = [
      ...apart(ownShares(snap, 0, "mv", 1 / MV_UNIT).map((r) => ({ ...r, percent: true }))),
      ...parts.filter((r) => !isFactor(r)),
      ...parts.filter(isFactor).map((r) => ({ ...r, section: MV_MULTIPLIER })),
    ];
  }

  if (sources.dealt?.length) {
    const order = [Stat.DamageReduce, Stat.UniqueAmp1, Stat.UniqueAmp2, Stat.TBB, Stat.MatrixEqualizer];
    const rank = (r: TraceEntry) => (r.stat === undefined ? order.length : order.indexOf(splitStat(r.stat)[0] as Stat));
    sources.dealt = sources.dealt.map((r) => (rank(r) === 0 ? { ...r, value: -r.value } : r))
      .sort((a, b) => rank(a) - rank(b));
  }

  const tracedScaler = sources.scaler;
  if (scaler && tracedScaler) {
    const [baseStat, bonusStat, flatStat] = scaler.stats;
    const sum = (stat: Stat) => tracedScaler
      .filter((r) => r.stat !== undefined && splitStat(r.stat)[0] === stat)
      .reduce((n, r) => n + r.value, 0);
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
        { source: "", label: "Total", value: scaled, section: final, summary: true },
        { source: "", label: `${scaler.full} Multiplier`, value: factorsOf(snap).finalStat, mult: true,
          section: final, summary: true, joined: true },
        { source: "", label: `Effective ${scaler.word} Bonus`, value: (scaled / base - 1) * 100,
          section: final, percent: true, digits: 2, summary: true },
      ];
    }
  }

  if (dealsDamage && !fixed(snap)) {
    const f = factorsOf(snap);
    const below = (key: string, label: string, value: number, mult = true): void => {
      if (!sources[key]) return;
      sources[key] = [...sources[key]!, { source: "", label, value, digits: 3, summary: true, joined: true,
        place: "afterTotal", ...(mult ? { mult: true } : {}) }];
    };
    below("dmgBonus", "Damage Bonus Multiplier", f.bonus);
    below("amp", "Amplification Multiplier", f.amp);
    if (sources.dealt) {
      const pct = (factor: number): string => `${fmtPct((factor - 1) * 100)}%`;
      const terms = [f.reduce, f.uniqueAmp1, f.uniqueAmp2, f.tuneBreakBoost]
        .filter((x) => x !== 1).map((x) => `(1 + ${pct(x)})`).join(" × ")
        + (f.matrix !== 1 ? ` / (1 + ${pct(1 / f.matrix)})` : "");
      const lift = vulnLift(snap);
      sources.dealt = [...sources.dealt,
        { source: "", label: "Total Vulnerability", formula: terms ? `${terms} − 1` : undefined, value: lift,
          percent: true, summary: true, place: "afterTotal" },
        { source: "", label: "Vulnerability Multiplier", formula: `1 + ${fmtPct(lift)}%`, value: 1 + lift / 100,
          digits: 3, mult: true, summary: true, joined: true, place: "afterTotal" }];
    }
    below("effRes", "Resistance Multiplier", f.res);
    below("cr", "Average Crit Multiplier", f.crit);
    below("cd", "Average Crit Multiplier", f.crit);
  }

  if (members.length > 1) {
    const per = members.map((m) => rowValues(m, { mv: m.mv, avg: 0 }));
    for (const key of [...RUNNING.map(([k]) => k), ...FORTE_GAUGES].map((k) => `short:${k}`)) {
      raw[key] = per.some((p) => Number(p.raw[key])) ? 1 : 0;
    }
    for (const key of COMBINED_COLUMNS) {
      if (sources[key] === undefined && key === "mv") continue;
      const rated = per.map((p) => (p.sources[key] ?? []).some((r) => r.section === ENERGY_REGEN ||
        RATE_SECTIONS.has(r.section ?? "")));
      const last = rated.lastIndexOf(true) < 0 ? per.length - 1 : rated.lastIndexOf(true);
      const kept = per.flatMap((p, k) => (p.sources[key] ?? [])
        .filter((r) => (r.section !== ENERGY_REGEN && !RATE_SECTIONS.has(r.section ?? "")) || k === last));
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
    const first = members[0]!, mine = members.filter((m) => m.member === snap.member), end = mine.at(-1) ?? snap;
    FORTE_GAUGES.forEach((key, i) => {
      raw[`before:${key}`] = first.before[Bar.Forte + i]! * first.forteScale[i]!;
      raw[key] = end.after[Bar.Forte + i]! * end.forteScale[i]!;
    });
    for (const [key, bar] of RUNNING) {
      raw[`before:${key}`] = first.before[bar]! / RESOURCE_SCALE[key];
      const k = per.map((p, j) => members[j]!.member === snap.member && (Math.abs((Number(p.raw[key]) || 0)
        - (Number(p.raw[`before:${key}`]) || 0)) >= 1e-9 || (p.sources[key] ?? []).some((r) =>
        !RATE_SECTIONS.has(r.section ?? "")))).lastIndexOf(true);
      raw[key] = (k < 0 ? end : members[k]!).after[bar]! / RESOURCE_SCALE[key];
    }
  }

  const hits = dealsDamage ? (members.length ? members : [snap]).flatMap((m) =>
    m.hits.map((hit): RowHit => ({ ...hit, source: m.press.name, owner: m.member }))) : [];
  if (dealsDamage) sources.avg = [];

  if (!(members.length ? members : [snap]).some((m) => m.press.bullets.length)) {
    for (const key of STAT_COLUMNS) {
      raw[key] = null;
      delete sources[key];
      buffed.delete(key);
    }
    delete raw["empty:scaler"];
  }
  return { raw, sources, buffed, hits };
}
