import { Buff } from "../engine/def/gear.js";
import type { Gear } from "../engine/def/gear.js";
import type { Action } from "../engine/def/action.js";
import { currentCast, stacksOf, stacksOfTeam, applyCurrent, applyTeam, revokeCurrent, revokeTeam } from "../engine/hooks/context.js";

export function echoName(a: Readonly<Action>): unknown {
  while (a.formOf) a = a.formOf;
  return a.mainslot ?? a.name;
}

export class EchoRecord {
  private readonly markers = new Map<unknown, Buff>();
  constructor(private readonly def: { lostWith?: Gear; team?: boolean } = {}) {}

  claim(): boolean {
    const key = echoName(currentCast());
    let marker = this.markers.get(key);
    if (!marker) this.markers.set(key, (marker = new Buff({ lostWith: this.def.lostWith })));
    if (this.def.team ? stacksOfTeam(marker) : stacksOf(marker)) return false;
    if (this.def.team) applyTeam(marker);
    else applyCurrent(marker);
    return true;
  }
  clear(): void {
    for (const m of this.markers.values()) {
      if (this.def.team) revokeTeam(m);
      else revokeCurrent(m);
    }
  }
}
