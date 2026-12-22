import type { ActionDef } from "./actiondef.js";
import { listOf, names } from "./actionhelpers.js";
import { after, notAfter, grounded, midair, currentTeam } from "../hooks/reads.js";
import { holds, lacks } from "../hooks/stacks.js";
import { concerto, forte1, forte2, forte3, forte4, forte5, stamina } from "../state/gauges.js";
import { STAMINA_TO_SPEND } from "../state/stamina.js";
import { ctx } from "../state/runtime.js";
import { Cast, Position } from "./stats.js";
import type { Buff, Gear } from "./gear.js";

export const GONE_CONDITIONS = ["requireBuff", "forbidBuff", "position", "heldInput", "minEnergy", "maxEnergy",
  "yieldsTo", "valid"];
export const CONDITIONS = ["after", "notAfter", "castPosition", "holds", "lacks", "minConcerto", "maxConcerto",
  "minForte1", "maxForte1",
  "minForte2", "maxForte2", "minForte3", "maxForte3", "minForte4", "maxForte4", "minForte5", "maxForte5",
    "minOfftune", "minStamina"] as const;
const BARS = [["Concerto", concerto], ["Forte1", forte1], ["Forte2", forte2], ["Forte3", forte3], ["Forte4", forte4],
  ["Forte5", forte5]] as const;
interface Term { test: () => boolean; why: () => string; }
export function buildTerms(def: ActionDef): Term[] {
  const terms: Term[] = [];
  const prev = (): string => (ctx.validPrev !== undefined ? ctx.validPrev : ctx.slot!.lastPress)?.name ?? "nothing";
  if (def.after) {
    const l = listOf(def.after);
    terms.push({ test: () => after(...l()), why: () => `after ${names(l())}, not ${prev()}` });
  }
  if (def.notAfter) {
    const l = listOf(def.notAfter);
    terms.push({ test: () => notAfter(...l()), why: () => `not after ${prev()}` });
  }
  if (def.castPosition !== undefined) {
    const ground = def.castPosition === Position.Grounded;
    terms.push({ test: ground ? grounded : midair, why: () => (ground ? "grounded, not mid-air"
      : "mid-air, not grounded") });
  }
  if (def.holds) {
    const l = listOf(def.holds);
    const has = def.cast === Cast.Intro ? (g: Gear): boolean => holds(g) || ctx.state!.outroQueue.includes(g as Buff)
      : (g: Gear): boolean => holds(g);
    terms.push({ test: () => l().every(has), why: () => `holding ${names(l().filter((g) => !has(g)))}` });
  }
  if (def.lacks) {
    const l = listOf(def.lacks);
    terms.push({ test: () => lacks(...l()), why: () => `not holding ${names(l().filter((g) => !lacks(g)))}` });
  }
  for (const [bar, read] of BARS) {
    const lo = (def as Record<string, unknown>)[`min${bar}`] as number | undefined, hi = (def as Record<string,
      unknown>)[`max${bar}`] as number | undefined;
    if (lo !== undefined) terms.push({ test: () => read() >= lo, why: () => `${bar} at least ${lo} (at ${read()})` });
    if (hi !== undefined) terms.push({ test: () => read() <= hi, why: () => `${bar} at most ${hi} (at ${read()})` });
  }
  if (def.minOfftune !== undefined) {
    const lo = def.minOfftune;
    terms.push({ test: () => currentTeam().offtune >= lo,
      why: () => `off-tune at least ${lo} (at ${currentTeam().offtune})` });
  }
  const least = def.minStamina ?? ((def.castStamina ?? 0) < 0 ? STAMINA_TO_SPEND : undefined);
  if (least !== undefined) {
    terms.push({ test: () => stamina() >= least, why: () => `Stamina at least ${least} (at ${stamina()})` });
  }
  return terms;
}
export function buildValid(def: ActionDef): (() => boolean) | null {
  const terms = buildTerms(def).map((t) => t.test);
  if (!terms.length) return null;
  if (terms.length === 1) return terms[0]!;
  return () => {
    for (const t of terms) if (!t()) return false;
    return true;
  };
}
