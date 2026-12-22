import type { Action } from "../def/action.js";
import { currentTeam, currentMember, casting } from "./reads.js";
import { applyOn, queue, queueOn } from "./queue.js";
import { applyCurrent, revokeCurrent, stacksOf, removeStack, stacksOfTeam, removeStackTeam, removeStackEnemy } from "./stacks.js";
import { frozenStacks } from "./statwrite.js";
import { Buff } from "../def/gear.js";
import type { Debuff } from "../def/gear.js";
import type { Resonator } from "../def/resonator.js";
import { Cast } from "../def/stats.js";

// Stack 1 is the holder's visit; stack 2 means they swapped out, and the buff lasts until the
// next visit's first press that isn't an Intro or their own follow-up.
function handoffWindow(buff: Buff): void {
  const mine = currentTeam().slot === currentMember();
  if (frozenStacks() < 2) {
    if (mine && casting(Cast.Outro)) applyCurrent(buff, 1);
    return;
  }
  if (!mine && !casting(Cast.Intro)) revokeCurrent(buff);
}
export function handoff(name: string, applyStats: () => void, seconds = 15): Buff {
  const buff: Buff = new Buff({
    name, maxStacks: 2, applyStats, duration: 60 * seconds,
    display: () => name,
    updateGlobal: () => handoffWindow(buff),
  });
  return buff;
}
export function coordinatedBuff(name: string, seconds: number, owner: (() => Resonator) | null, tick: Action
    | (() => void), { hits = 1, every = 1, applyStats, onTick }: { hits?: number; every?: number;
    applyStats?: () => void; onTick?: (n: number) => void; } = {}): Buff {
  const window: Buff = new Buff({
    name, maxStacks: Math.floor(seconds / every + 1e-9), applyStats,
    field: typeof tick === "function" ? null : tick.field,
    tickOwner: owner ?? undefined,
    tick: {
      every: Math.round(60 * every),
      fire: (n) => {
        for (let k = 0; k < hits; k++) {
          if (typeof tick === "function") applyOn(owner?.() ?? null, tick);
          else if (owner === null) queue(tick);
          else queueOn(owner(), tick);
        }
        onTick?.(n);
        if (stacksOf(window)) removeStack(window, 1);
        else if (stacksOfTeam(window)) removeStackTeam(window, 1);
        else removeStackEnemy(window as Debuff, 1);
      },
    },
  });
  return window;
}
