import { attribute } from "../hooks/stacks.js";
import { foldStat } from "../score/damage.js";
import { Mainslot, Resonator } from "../def/resonator.js";
import type { Gear } from "../def/gear.js";
import { TeamMember } from "./member.js";
import type { StatEntry } from "./row.js";
import { ctx } from "./runtime.js";
import { State } from "./state.js";
import { Attribute, Type, Subtype, Stat } from "../def/stats.js";

const ALL_ATTRIBUTES: Attribute[] = [
  Attribute.Aero, Attribute.Electro, Attribute.Fusion, Attribute.Glacio,
  Attribute.Spectro, Attribute.Havoc, Attribute.Physical,
];
const ALL_TYPES: Type[] = [
  Type.Basic, Type.Heavy, Type.Skill, Type.Liberation, Type.Intro, Type.Outro,
  Type.Echo, Type.Status, Type.Break, Type.Rupture, Type.Concord, Type.Hack, Type.Utility,
];
const ALL_SUBTYPES: Subtype[] = [
  Subtype.Coordinated, Subtype.SpectroFrazzle, Subtype.AeroErosion,
  Subtype.FusionBurst, Subtype.GlacioChafe, Subtype.ElectroFlare,
];
// A scoped stat only lands where its tag matches, so each piece runs once per type, with an
// attribute and a subtype tried alongside.
export function menuStats(gear: Gear[]): StatEntry[] {
  const slot = new TeamMember("");
  const state = new State([]);
  const saved = { slot: ctx.slot, state: ctx.state, buff: ctx.buff, stacks: ctx.stacks, tagWord: ctx.tagWord,
    tracing: ctx.tracing, inConst: ctx.inConst };
  ctx.slot = slot;
  ctx.state = state;
  ctx.stacks = 1;
  ctx.tracing = true;
  ctx.inConst = true;
  slot.resonator = gear.find((g): g is Resonator => g instanceof Resonator) ?? null;
  const passes = ALL_TYPES.length;
  // Unscoped lines repeat on every pass: each line is kept as often as any single pass wrote it.
  const kept: StatEntry[] = [];
  for (const g of gear) {
    if (!g.constantStatsFn) continue;
    ctx.buff = g;
    const most = new Map<string, StatEntry[]>();
    for (let i = 0; i < passes; i++) {
      ctx.tagWord = (ALL_ATTRIBUTES[i] ?? 0) | ALL_TYPES[i]! | (ALL_SUBTYPES[i] ?? 0);
      const from = slot.entries.length;
      g.constantStatsFn();
      const pass = new Map<string, StatEntry[]>();
      for (let k = from; k < slot.entries.length; k++) {
        const e = slot.entries[k]!, key = `${e.stat}|${e.value}`;
        const same = pass.get(key);
        if (same) same.push(e);
        else pass.set(key, [e]);
      }
      for (const [key, es] of pass) if (es.length > (most.get(key)?.length ?? 0)) most.set(key, es);
    }
    for (const es of most.values()) kept.push(...es);
  }
  Object.assign(ctx, saved);
  return kept;
}
export function panelStats(gear: Gear[]): { hp: number; atk: number; def: number; } {
  const slot = new TeamMember("");
  const saved = { slot: ctx.slot, state: ctx.state, buff: ctx.buff, stacks: ctx.stacks, tagWord: ctx.tagWord,
    tracing: ctx.tracing, inConst: ctx.inConst, recording: ctx.recording };
  Object.assign(ctx, { slot, state: new State([]), stacks: 1, tagWord: 0, tracing: false, inConst: true,
    recording: false });
  slot.resonator = gear.find((g): g is Resonator => g instanceof Resonator) ?? null;
  for (const g of gear) {
    if (!g.constantStatsFn) continue;
    ctx.buff = g;
    g.constantStatsFn();
  }
  Object.assign(ctx, saved);
  const e = slot.effective;
  return { hp: foldStat(e, Stat.BaseHp, Stat.BonusHp, Stat.FlatHp), atk: foldStat(e, Stat.BaseAtk, Stat.BonusAtk,
    Stat.FlatAtk), def: foldStat(e, Stat.BaseDef, Stat.BonusDef, Stat.FlatDef) };
}
export function equip(gear: Gear, n = 1): number {
  attribute(gear);
  const result = ctx.slot!.addStack(gear, n);
  ctx.slot!.equipped.add(gear);
  if (gear instanceof Mainslot) ctx.slot!.mainslot = gear;
  const prevBuff = ctx.buff;
  ctx.buff = gear;
  try { gear.combatStartFn?.(); } finally { ctx.buff = prevBuff; }
  return result;
}
export function equipEnemy(gear: Gear, n = 1): number {
  const prev = ctx.slot;
  ctx.slot = ctx.state!.enemy;
  try { return equip(gear, n); } finally { ctx.slot = prev; }
}
