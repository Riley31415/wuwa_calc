import type { ActionDef, BulletDef } from "../engine/def/actiondef.js";
import type { StaminaGain, StaminaRate } from "../engine/state/stamina.js";

type Hit = Pick<BulletDef, "hitFrame" | "commitFrame" | "mv" | "energy" | "concerto" | "offtune"
  | "forte1" | "forte2" | "forte3">;
export interface MoveFrames {
  castPriority?: number; cooldown?: number; chainFrame?: number; breakPoint?: number; endSkill: number;
    fieldFrames?: number;
    qteFrames?: number;
  animPriority: Record<number, number>;
  blocks?: { swap?: number; input?: number; dodge?: number };
  clearsBreak?: number | boolean;
  timestop?: number[]; motionStop?: number[];
  hits?: Hit[]; onCast?: Record<string, number | string>; effects?: Record<string, (number | string)[][]>;
  stamina?: number[][]; staminaRate?: (number | boolean)[][];
}
// What a kit adds to the data's hits: `hit` is one of them (1 the first, -1 the last), and what is written goes on it.
// `at` is a kind in the data's `effects` (heal, forte1.., concerto, energy): a bullet with no hit, on that kind's next
// frame and with its amount. One with a hitFrame is the kit's own.
type TimedBullet = Omit<BulletDef, "hitFrame"> & { hitFrame?: number; hit?: number; at?: string };
type TimedDef = Omit<ActionDef, "bullets"> & { bullets?: TimedBullet[] };
type Names = Record<string, string | null>;
type Part = MoveFrames | { hits: Hit[] };
const NO_HIT = { element: null, type: null, subtype: null };

// the parts' stops run on into one
const joined = (stops: number[]): number[] | undefined => stops.length ? [stops[0]!, stops.at(-1)!] : undefined;

// A press of several montages lists them in order. What the kit writes stands over the data. `names` is for a kit that
// counts a Forte gauge under another number than the game does, or by itself (null).
export const timedAs = (names: Names) => (frames: Part | Part[], def: TimedDef): ActionDef => {
  const all = [frames].flat(), parts = all.filter((part): part is MoveFrames => "endSkill" in part);
  const { castPriority, cooldown, qteFrames, blocks } = parts[0]!,
    last = parts.at(-1)!;
  const animPriority = parts.flatMap((part, i) => {
    const next = Math.min(...parts.slice(i + 1).flatMap((later) => Object.keys(later.animPriority).map(Number)));
    return Object.entries(part.animPriority).filter(([frame]) => Number(frame) < next);
  });
  const breakPoint = parts.find((part) => part.breakPoint !== undefined)?.breakPoint;
  const stops = { timestop: joined(parts.flatMap((part) => part.timestop ?? [])),
    motionStop: joined(parts.flatMap((part) => part.motionStop ?? [])) };
  const stamina = parts.flatMap((part) => part.stamina ?? []) as unknown as StaminaGain[];
  const staminaRate = parts.flatMap((part) => part.staminaRate ?? []) as unknown as StaminaRate[];
  const { bullets = [], ...own } = def;

  const nameOf = (kind: string): string | null => names[kind] === undefined ? kind : names[kind];
  const onCast = Object.entries(parts[0]!.onCast ?? {}).flatMap(([kind, amount]) => {
    const name = nameOf(kind);
    if (!name) return [];
    const field = name[0]!.toUpperCase() + name.slice(1);
    return [amount === "all" ? [`reset${field}`, true] : [`cast${field}`, amount]];
  });
  const named = (gains: Record<string, number | string | undefined>): Record<string, number> => Object.fromEntries(
    Object.entries(gains).flatMap(([kind, amount]) => typeof amount === "number" && nameOf(kind) !== null
      ? [[nameOf(kind)!, amount]] : []));

  const effects = parts.flatMap((part) => Object.entries(part.effects ?? {}));
  const placed = new Set(bullets.flatMap((b) => b.at ?? []));
  const added = [...placed].flatMap((kind) => {
    const wanted = bullets.filter((b) => b.at === kind), rows = effects.flatMap(([k, has]) => k === kind ? has : []);
    if (wanted.length !== rows.length)
      throw new Error(`the kit places ${wanted.length} on ${kind}, its frames have ${rows.length}`);
    return wanted.map(({ at: _, ...b }, i) => (
      { ...NO_HIT, ...named({ [kind]: rows[i]![1] }), ...b, hitFrame: rows[i]![0] as number }));
  });

  const hits = all.flatMap((part) => part.hits ?? []).map((hit): BulletDef => (
    { hitFrame: hit.hitFrame, ...named({ ...hit }) }));
  for (const [kind, rows] of effects) for (const [frame, amount] of placed.has(kind) ? [] : rows) {
    const hit = hits.find((h) => h.hitFrame === frame);
    if (hit) for (const [name, gain] of Object.entries(named({ [kind]: amount })) as [keyof Hit, number][])
      hit[name] = (hit[name] ?? 0) + gain;
  }
  for (const { hit, ...b } of bullets) {
    if (hit === undefined) continue;
    const on = hits.at(hit > 0 ? hit - 1 : hit);
    if (!on) throw new Error(`the kit adds to hit ${hit}, its frames have ${hits.length}`);
    Object.assign(on, b);
  }
  const ownHits = bullets.filter((b) => !b.at && b.hit === undefined) as BulletDef[];
  if (ownHits.some((b) => b.hitFrame === undefined)) throw new Error("a bullet names no hit, effect or frame");
  const landed = [...hits, ...ownHits, ...added].sort((a, b) => a.hitFrame - b.hitFrame);
  const { onCast: _, effects: __, hits: ___, ...length } = last;
  return { qteFrames, ...length, breakPoint, stamina, staminaRate, ...stops, castPriority, cooldown,
    animPriority: Object.fromEntries(animPriority),
    ...Object.fromEntries(onCast), ...own, blocks: { ...blocks, ...last.blocks, ...own.blocks },
    bullets: landed } as ActionDef;
};
export const timed = timedAs({});
// a press let go after its first hits
export const firstHits = <T extends { hits: unknown[] }>(count: number, part: T): T =>
  ({ ...part, hits: part.hits.slice(0, count) });
// a play that starts `by` frames after its press, without the skill's cast
export const later = (by: number, { onCast: _, ...part }: MoveFrames): MoveFrames => {
  const moved = (value: unknown): any => typeof value === "number" ? value + by
    : Array.isArray(value) ? value.map(moved)
      : Object.fromEntries(Object.entries(value as object).map(([key, frame]) => [key, moved(frame)]));
  const { animPriority, hits = [], effects = {}, stamina = [], staminaRate = [], castPriority, cooldown, clearsBreak,
    ...frames } = part;
  return { ...moved(frames), castPriority, cooldown, clearsBreak,
    animPriority: Object.fromEntries(Object.entries(animPriority).map(([frame, level]) => [moved(+frame), level])),
    hits: hits.map((hit) => ({ ...hit, hitFrame: moved(hit.hitFrame),
      ...(hit.commitFrame !== undefined && { commitFrame: moved(hit.commitFrame) }) })),
    stamina: stamina.map(([frame, amount]) => [moved(frame), amount]),
    staminaRate: staminaRate.map(([from, to, ...rate]) => [moved(from), moved(to), ...rate]),
    effects: Object.fromEntries(Object.entries(effects).map(([kind, rows]) =>
      [kind, rows.map(([frame, ...amount]) => [moved(frame), ...amount])])) } as MoveFrames;
};
// a later part of a skill as a press of its own: its frames count from where it starts
export const alone = (part: MoveFrames): MoveFrames =>
  later(-Math.min(...Object.keys(part.animPriority).map(Number)), part);
// one play the kit splits into several presses: the one from its frame `from` up to `to`, where the next goes on
export const during = (whole: MoveFrames, from: number, to = whole.endSkill): MoveFrames => {
  const { chainFrame, breakPoint, fieldFrames, animPriority, ...part } = later(-from, whole);
  const within = (rows: any[][]): any[][] => rows.filter(([frame]) => frame >= 0 && frame < to - from);
  const levels = Object.entries(animPriority).map(([frame, level]) => [+frame, level] as const);
  const opens = levels.filter(([frame]) => frame <= 0).sort(([x], [y]) => y - x)[0]?.[1];
  return { ...part, ...(to === whole.endSkill && { chainFrame, breakPoint, fieldFrames }), endSkill: to - from,
    animPriority: { ...(opens !== undefined && { 0: opens }), ...Object.fromEntries(within(levels as any)) },
    hits: (part.hits ?? []).filter((hit) => within([[hit.hitFrame]]).length),
    stamina: within(part.stamina ?? []),
    staminaRate: (part.staminaRate ?? []).filter(([start, end]) => +end! > 0 && +start! < to - from)
      .map(([start, end, ...rate]) => [Math.max(+start!, 0), Math.min(+end!, to - from), ...rate]),
    effects: Object.fromEntries(Object.entries(part.effects ?? {}).map(([kind, rows]) => [kind, within(rows)])),
    ...(!from && whole.onCast && { onCast: whole.onCast }) };
};
// another body deals these, so the caster's cut stops none: its frames and gains are not the move's
export const apart = ({ hits = [] }: MoveFrames): Part => ({ hits: hits.map((h) => ({ ...h, commitFrame: 0 })) });
