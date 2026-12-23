import type { ActionDef, BulletDef } from "../engine/def/actiondef.js";

type Hit = Pick<BulletDef, "hitFrame" | "commitFrame" | "mv" | "energy" | "concerto" | "offtune"
  | "forte1" | "forte2" | "forte3">;
export interface MoveFrames {
  castPriority?: number; cooldown?: number; chainFrames?: number; totalFrames: number; fieldFrames?: number;
    qteFrames?: number;
  animPriority: Record<number, number>;
  blocks?: { swap?: number; input?: number; dodge?: number };
  clearsBreak?: number | boolean;
  timestop?: number[]; motionStop?: number[];
  hits?: Hit[]; onCast?: Record<string, number | string>; effects?: Record<string, (number | string)[][]>;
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
  const all = [frames].flat(), parts = all.filter((part): part is MoveFrames => "totalFrames" in part);
  const { castPriority, cooldown, qteFrames, blocks } = parts[0]!,
    last = parts.at(-1)!;
  const animPriority = parts.flatMap((part, i) => {
    const next = Math.min(...parts.slice(i + 1).flatMap((later) => Object.keys(later.animPriority).map(Number)));
    return Object.entries(part.animPriority).filter(([frame]) => Number(frame) < next);
  });
  const stops = { timestop: joined(parts.flatMap((part) => part.timestop ?? [])),
    motionStop: joined(parts.flatMap((part) => part.motionStop ?? [])) };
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
    if (hit) Object.assign(hit, named({ [kind]: amount }));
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
  return { qteFrames, ...length, ...stops, castPriority, cooldown, animPriority: Object.fromEntries(animPriority),
    ...Object.fromEntries(onCast), ...own, blocks: { ...blocks, ...last.blocks, ...own.blocks },
    bullets: landed } as ActionDef;
};
export const timed = timedAs({});
// another body deals these, so the caster's cut stops none: its frames and gains are not the move's
export const apart = ({ hits = [] }: MoveFrames): Part => ({ hits: hits.map((h) => ({ ...h, commitFrame: 0 })) });
