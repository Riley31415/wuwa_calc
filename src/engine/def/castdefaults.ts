import { Cast, GENRE_NAME, Input, Node, Position, Type } from "./stats.js";
import type { Action } from "./action.js";
import type { ActionDef } from "./actiondef.js";

type Defaults = Pick<ActionDef, "type" | "node" | "castPriority" | "castConcerto" | "after" | "inputPriority"
  | "endPosition"> & { input?: Input; };

export const DODGE_COUNTER_AFTER: Action[] = [];

const CAST_DEFAULTS: Partial<Record<Cast, Defaults>> = {
  [Cast.Basic]: { input: Input.Basic, type: Type.Basic, node: Node.Normal, castPriority: 2 },
  [Cast.DodgeCounter]: { input: Input.Basic, type: Type.Basic, node: Node.Normal, inputPriority: 10,
    after: DODGE_COUNTER_AFTER },
  [Cast.Heavy]: { input: Input.BasicHold, type: Type.Heavy, node: Node.Normal },
  [Cast.Skill]: { input: Input.Skill, type: Type.Skill, node: Node.Skill },
  [Cast.Liberation]: { input: Input.Liberation, type: Type.Liberation, node: Node.Liberation, castPriority: 10 },
  [Cast.Intro]: { input: Input.Intro, type: Type.Intro, node: Node.Intro, castPriority: 11,
    endPosition: Position.Grounded },
  [Cast.Outro]: { input: Input.SwapOut, castConcerto: -10000 },
  [Cast.GroundDodge]: { input: Input.Dodge },
  [Cast.PerfectDodge]: { input: Input.Dodge },
  [Cast.AirDodge]: { input: Input.Dodge },
  [Cast.Jump]: { input: Input.Jump },
};

const isMidairBasic = (def: ActionDef): boolean => def.cast === Cast.Basic && def.castPosition === Position.Midair;

export function withCastDefaults(def: ActionDef): ActionDef {
  const base = def.resolve || def.cast === undefined ? undefined : CAST_DEFAULTS[def.cast];
  if (!base) return def;
  const out: Record<string, unknown> = { ...def };
  for (const [field, usual] of Object.entries(base)) if (out[field] === undefined) out[field] = usual;
  if (out.input === Input.None || isMidairBasic(def)) out.castPriority = def.castPriority;
  if (def.cast === Cast.Outro) out.minConcerto ??= -(out.castConcerto as number) || undefined;
  return out;
}

export function castPrefix(def: ActionDef): string {
  if (def.resolve || def.cast === undefined || def.cast === Cast.None) return "";
  const kind = isMidairBasic(def) ? "Mid-air" : GENRE_NAME[def.cast];
  return def.node === Node.Forte ? `Forte ${kind}` : kind;
}
