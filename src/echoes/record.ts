/** "Echoes of the same name can only trigger this effect once": the echoes an effect has seen, as hidden markers. */
import { Buff } from "../engine/def/gear.js";
import type { Gear } from "../engine/def/gear.js";
import type { Action } from "../engine/def/action.js";
import { currentCast, stacksOf, stacksOfTeam, applyCurrent, applyTeam, revokeCurrent, revokeTeam } from "../engine/hooks/context.js";

/** The echo name an Echo Skill cast counts as: its echo's, else its own press's (Oblivion 1 and 2 are two). */
export function echoName(a: Readonly<Action>): unknown {
  while (a.formOf) a = a.formOf;
  return a.mainslot ?? a.name;
}

/**
 * One effect's record: a hidden marker Buff per echo name, held in the fight's own stacks (the hook's member, or the
 * team's with `team`), so every run keeps its own. `lostWith` resets it when that buff ends on the same holder.
 */
export class EchoRecord {
  private readonly markers = new Map<unknown, Buff>();
  constructor(private readonly def: { lostWith?: Gear; team?: boolean } = {}) {}

  /** The Echo Skill being cast, unless its name is recorded already: records it and says true. */
  claim(): boolean {
    const key = echoName(currentCast());
    let marker = this.markers.get(key);
    if (!marker) this.markers.set(key, (marker = new Buff({ lostWith: this.def.lostWith })));
    if (this.def.team ? stacksOfTeam(marker) : stacksOf(marker)) return false;
    if (this.def.team) applyTeam(marker);
    else applyCurrent(marker);
    return true;
  }
  /** Forget every echo recorded ("resets the record"). */
  clear(): void {
    for (const m of this.markers.values()) {
      if (this.def.team) revokeTeam(m);
      else revokeCurrent(m);
    }
  }
}
