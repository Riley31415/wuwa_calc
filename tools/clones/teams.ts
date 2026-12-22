import { FREE_INTRO } from "../../src/engine/def/markers.js";
import type { Loadout } from "../../src/engine/def/loadout.js";
import type { TeamEntry } from "../../src/resonators/teams.js";
import * as first from "../../src/resonators/teams.js?clone=1";
import * as second from "../../src/resonators/teams.js?clone=2";
import * as third from "../../src/resonators/teams.js?clone=3";
import * as status1 from "../../src/engine/def/status.js?clone=1";
import * as status2 from "../../src/engine/def/status.js?clone=2";
import * as status3 from "../../src/engine/def/status.js?clone=3";

export type { TeamEntry };
type Roster = typeof import("../../src/resonators/teams.js");
type Status = typeof import("../../src/engine/def/status.js");

FREE_INTRO.on = true;

// "a Negative Status" means any clone's copy of it, so every copy's list takes the others' too
const statusLists = [status1, status2, status3].map((s) => (s as Status).NEGATIVE_STATUSES);
statusLists[0]!.forEach((_, k) => {
  const kin = statusLists.map((list) => list[k]!);
  for (const [n, s] of [status1, status2, status3].entries()) (s as Status).STATUS_KIN.set(kin[n]!, kin);
});
const everyStatus = statusLists.flat();
for (const list of statusLists) list.splice(0, list.length, ...everyStatus);

const loadoutsOf = (teams: TeamEntry[]): Loadout[] => [...new Set(teams.flatMap((t) => t.loadouts))];
const copies = [first, second, third].map((clone) => loadoutsOf((clone as Roster).ALL_TEAMS));

export const ALL_TEAMS: TeamEntry[] = copies[0]!.map((l, i) => {
  const loadouts = copies.map((list) => list[i]!);
  if (new Set(loadouts.map((c) => c.resonator)).size !== 3 || loadouts.some((c) => c.id !== l.id)) throw new Error(
    `${l.resonator.name}: the clones share a kit — load them through build.mjs's bundle or node.mjs's hooks`);
  return { loadouts, mdps: [true, false, false], shown: true, from: i };
});
copies.forEach((list, n) => {
  for (const r of new Set(list.map((l) => l.resonator))) r.name = `${r.name} #${n + 1}`;
});

export const PRIMARY_TEAM: boolean[] = ALL_TEAMS.map(() => true);

export const teamKey = (index: number): string => `c${index}`;

export const teamAt = (key: string): TeamEntry | undefined =>
  /^c\d+$/.test(key) ? ALL_TEAMS[Number(key.slice(1))] : undefined;
