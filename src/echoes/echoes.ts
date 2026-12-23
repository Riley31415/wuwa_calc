import { Gear } from "../engine/def/gear.js";
import type { StatLine } from "../engine/def/gear.js";
import type { Mainslot } from "../engine/def/resonator.js";
import type { EchoLoadout } from "../engine/def/loadout.js";
import { asSource, addStat } from "../engine/hooks/context.js";
import { scopedStat } from "../engine/def/stats.js";
import type { Stat, StatKey, Tag } from "../engine/def/stats.js";
import { costOf, mainLines, slotName } from "./mainstats.js";
import type { MainstatBuild } from "./mainstats.js";
import { rollLine } from "./substats.js";
import type { ErSpread, Spread } from "./substats.js";

export class Echo extends Gear {
  sources: Gear[] = [];
}

const SOURCES = new WeakMap<MainstatBuild | Spread, Gear>();
function sourceOf(of: MainstatBuild | Spread): Gear {
  let gear = SOURCES.get(of);
  if (!gear) SOURCES.set(of, (gear = new Gear({ name: of.name })));
  return gear;
}

export interface EchoesDef {
  sets: EchoLoadout[];
  mainstats: MainstatBuild[];
  substats: ErSpread;
  highSubstats: ErSpread;
}

export class Echoes {
  sets: EchoLoadout[];
  mainstats: MainstatBuild[];
  substat: ErSpread;
  highSubstat: ErSpread;
  constructor(def: EchoesDef) {
    this.sets = def.sets;
    this.mainstats = def.mainstats;
    this.substat = def.substats;
    this.highSubstat = def.highSubstats;
  }

  fits(set: EchoLoadout, build: MainstatBuild): boolean {
    let bySet = this.fitMade.get(set);
    if (!bySet) this.fitMade.set(set, (bySet = new Map()));
    let fit = bySet.get(build);
    if (fit === undefined) {
      fit = build.slots.some((key) => costOf(key) === set.mainslot.cost)
        && build.slots.filter((key) => costOf(key) === 4).length <= set.fours;
      bySet.set(build, fit);
    }
    return fit;
  }
  private readonly fitMade = new Map<EchoLoadout, Map<MainstatBuild, boolean>>();

  pieces(set: EchoLoadout, build: MainstatBuild, spread: Spread): Gear[] {
    return [...set.pieces(), ...this.worn(set, build, spread)];
  }

  worn(set: EchoLoadout, build: MainstatBuild, spread: Spread): Echo[] {
    return echoesOf(build, spread, set.mainslot);
  }
}

const ECHOES = new WeakMap<MainstatBuild, WeakMap<Spread, Map<Mainslot, Echo[]>>>();
function echoesOf(build: MainstatBuild, spread: Spread, mainslot: Mainslot): Echo[] {
  let bySpread = ECHOES.get(build);
  if (!bySpread) ECHOES.set(build, (bySpread = new WeakMap()));
  let bySlot = bySpread.get(spread);
  if (!bySlot) bySpread.set(spread, (bySlot = new Map()));
  let made = bySlot.get(mainslot);
  if (made) return made;

  const at = build.slots.findIndex((key) => costOf(key) === mainslot.cost);
  if (at < 0) throw new Error(`${mainslot.name} is a ${mainslot.cost}-cost and ${build.name} has no slot for it`);
  const subs: StatLine[][] = build.slots.map(() => []);
  const order = [...new Set(spread.rolls.map(([s]) => s))];
  let next = 0;
  for (const s of order) {
    const rolls = spread.rolls.filter(([r]) => r === s);
    if (rolls.length > subs.length)
      throw new Error(`${spread.name}: ${rolls.length} rolls of one substat over ${subs.length} echoes`);
    for (const [, value] of rolls) subs[next++ % subs.length]!.push(rollLine(s, value));
  }
  const asMain = sourceOf(build), asSubs = sourceOf(spread);
  made = build.slots.map((key, i) => {
    const main = summed(mainLines(key)), rolled = summed(subs[i]!);
    const worn = i === at ? mainslot : null;
    const add = (lines: StatLine[]) => () => {
      for (const [stat, value, tag] of lines) addStat(stat as Stat, value, tag);
    };
    const echo = new Echo({
      name: slotName(key),
      constantStats: () => {
        asSource(asMain, add(main));
        asSource(asSubs, add(rolled));
        if (worn?.echoStatsFn) asSource(worn, worn.echoStatsFn);
      },
    });
    echo.sources = [asMain, asSubs];
    return echo;
  });
  bySlot.set(mainslot, made);
  return made;
}

function summed(lines: StatLine[]): StatLine[] {
  const by = new Map<StatKey, [Stat, number, Tag | undefined]>();
  for (const [stat, value, tag] of lines) {
    const key = tag === undefined ? stat : scopedStat(tag, stat);
    const seen = by.get(key);
    if (seen) seen[1] += value;
    else by.set(key, [stat as Stat, value, tag]);
  }
  return [...by.values()].map(([stat, value, tag]) => (tag === undefined ? [stat, value] : [stat, value, tag]));
}
