import { Buff } from "../engine/def/gear.js";
import type { Gear } from "../engine/def/gear.js";
import type { Action } from "../engine/def/action.js";
import { currentCast, stacksOf, stacksOfTeam, applyCurrent, applyTeam, revokeCurrent, revokeTeam } from "../engine/hooks/context.js";

const BITS = 30, WORDS = 5;

function echoOf(a: Readonly<Action>): number {
  while (a.formOf) a = a.formOf;
  return a.echoNumber;
}

// The echoes cast so far, a bit each: a word's stack count holds 30 of them.
export class EchoRecord {
  private readonly words: readonly Buff[];
  constructor(private readonly def: { lostWith?: Gear; team?: boolean } = {}) {
    this.words = Array.from({ length: WORDS }, () => new Buff({ maxStacks: 2 ** BITS - 1, lostWith: def.lostWith }));
  }

  claim(): boolean {
    const echo = echoOf(currentCast()), word = this.words[Math.floor(echo / BITS)], bit = 1 << (echo % BITS);
    if (!word) throw new Error(`${currentCast().name}: echo number ${echo} is past an EchoRecord's ${BITS * WORDS}`);
    if ((this.def.team ? stacksOfTeam(word) : stacksOf(word)) & bit) return false;
    if (this.def.team) applyTeam(word, bit);
    else applyCurrent(word, bit);
    return true;
  }
  clear(): void {
    for (const word of this.words) {
      if (this.def.team) revokeTeam(word);
      else revokeCurrent(word);
    }
  }
}
