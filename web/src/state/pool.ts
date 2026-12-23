import { dropQueued } from "./ask.js";
import { bestKey, picksKey } from "../game/picks.js";
import type { Filters, Member } from "../game/picks.js";
import { solveTeam } from "../game/run.js";
import { picksCache } from "../model.js";
import { showError } from "../ui/errors.js";
import { storeSolved } from "./solvestore.js";

// Two frames, not one: the first callback runs before its frame is painted
export const paint = (): Promise<void> =>
  new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(() => resolve())));

const inFlight = new Map<string, Promise<void>>();

export const cancelQueued = dropQueued;

async function solve(key: string, members: Member[], f: Filters, onShare: (share: number) => void): Promise<void> {
  const bk = bestKey(key, members, f), onDrop = (): void => { inFlight.delete(bk); };
  try {
    const known = picksCache.get(picksKey(key, members, f)) ?? null;
    const solved = await solveTeam(members, f, known, { onShare, onDrop });
    if (!solved) return;
    storeSolved(key, solved, f);
  } catch (error) {
    showError(`${members.map((m) => m.name).join(" / ")}: ${error instanceof Error ? error.message : String(error)}`);
  }
  onDrop();
}

export async function solveAll(teams: [string, Member[]][], f: Filters, share: (members: Member[],
    part: number) => void): Promise<void> {
  await Promise.all(teams.map(async ([key, members]) => {
    const bk = bestKey(key, members, f);
    const solving = inFlight.get(bk) ?? solve(key, members, f, (part) => share(members, part));
    inFlight.set(bk, solving);
    await solving;
    share(members, 1);
  }));
}
