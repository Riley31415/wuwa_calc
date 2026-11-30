/** Team setup, outside any fight: `equip()`, and a loadout's stats read cold for the menus. */
import { attribute } from "../hooks/stacks.js";
import { foldStat } from "../score/damage.js";
import { Mainslot, Resonator } from "../def/resonator.js";
import type { Gear } from "../def/gear.js";
import { TeamMember } from "./member.js";
import type { StatEntry } from "./row.js";
import { ctx } from "./runtime.js";
import { State } from "./state.js";
import { Attribute, Type, Subtype, Stat } from "../def/stats.js";

/** Every value the three tag enums hold, for `menuStats()`'s own zipped passes below. */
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
/**
 * A loadout's own equipped gear, read cold — no action ever cast, just every `constantStats()`
 * call each piece makes. Drives the ordinary `addStat()`/`pushStat()` path exactly as a real
 * action would, unmodified: since there is no acting action here, a scoped call (a mainslot's
 * own attribute+type dmg bonus, a sonata 2pc's) is replayed once per Attribute/Type/Subtype value
 * so it lands on whichever pass actually matches its own tag — the three bands are independent,
 * so one pass tests one attribute and one Type and one Subtype candidate at once, `ALL_TYPES`'s
 * own length many passes covering the lot. An unscoped call (`tag === undefined`) matches every
 * pass regardless, so only its first pass's entry is kept. For the
 * loadout hover's own "menu stats" section (index.ts).
 */
export function menuStats(gear: Gear[]): StatEntry[] {
  const slot = new TeamMember("");
  const state = new State([]);
  // the ambient pointers this cold run borrows, put back with an Object.assign below —
  // `menuStats` is called mid-render, and a real fight may be part-way through one
  const saved = { slot: ctx.slot, state: ctx.state, buff: ctx.buff, stacks: ctx.stacks, tagWord: ctx.tagWord,
    tracing: ctx.tracing, inConst: ctx.inConst };
  ctx.slot = slot;
  ctx.state = state;
  ctx.stacks = 1;
  ctx.tracing = true;
  ctx.inConst = true;
  // the wearer, for a piece paying by who wears it (Adam Smasher's crit)
  slot.resonator = gear.find((g): g is Resonator => g instanceof Resonator) ?? null;
  const passes = ALL_TYPES.length;
  // every line is traced on every pass whatever its tag, and a conditional one only on its own: each
  // is kept as often as any one pass wrote it, so two lines of one stat on one piece stay two entries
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
/** The character screen's HP, ATK and DEF for `gear` read cold — every constant stat, nothing else. */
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
/** Grant during team setup, not mid-fight — same as `applySelf` but also fires this Gear's own
 *  `combatStart()` exactly once, and (unlike every stack-modifying function below) takes any
 *  Gear, not just a Buff — this is the one place a Resonator/Mainslot/weapon's own "equipped"
 *  status is ever granted. Use this (not `applySelf`) for a resonator's own kit/talents, weapon,
 *  echoes, and mainstat/substat rolls when first assembling a team. */
export function equip(gear: Gear, n = 1): number {
  attribute(gear);
  const result = ctx.slot!.addStack(gear, n);
  ctx.slot!.equipped.add(gear);
  if (gear instanceof Mainslot) ctx.slot!.mainslot = gear;
  // as `ctx.buff` for the call, same as every other hook: what combatStart() grants inherits
  // this gear's own source, and maxStackIncrease() can name it
  const prevBuff = ctx.buff;
  ctx.buff = gear;
  try { gear.combatStartFn?.(); } finally { ctx.buff = prevBuff; }
  return result;
}
/** `equip()` onto the enemy (`State.enemy`) rather than the acting slot — for the Tune Break
 *  resonator and its gear at team setup (solver.ts, as it builds a team). */
export function equipEnemy(gear: Gear, n = 1): number {
  const prev = ctx.slot;
  ctx.slot = ctx.state!.enemy;
  try { return equip(gear, n); } finally { ctx.slot = prev; }
}
