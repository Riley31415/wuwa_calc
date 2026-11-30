/**
 * The clones tool's roster, bundled in place of resonators/teams.ts (build.mjs), so the site's own pages and solver
 * run it: every loadout as a team of three clones of itself ("Lupa #1" to "#3"), each the kit, its weapons and
 * its echoes evaluated again (hooks.mjs), so the three share no Resonator, buff, debuff or piece — a Negative Status
 * included, one of each per clone. Tune Break and Unison stay the team's one copy. The leader opens on a free Intro (`FREE_INTRO`), so a loadout
 * needs no SWAPIN chain to lead.
 */
import { FREE_INTRO } from "../../src/engine/def/markers.js";
import type { Loadout } from "../../src/engine/def/loadout.js";
import type { TeamEntry } from "../../src/resonators/teams.js";
import * as first from "../../src/resonators/teams.js?clone=1";
import * as second from "../../src/resonators/teams.js?clone=2";
import * as third from "../../src/resonators/teams.js?clone=3";

export type { TeamEntry };
type Roster = typeof import("../../src/resonators/teams.js");

FREE_INTRO.on = true;

const loadoutsOf = (teams: TeamEntry[]): Loadout[] => [...new Set(teams.flatMap((t) => t.loadouts))];
const copies = [first, second, third].map((clone) => loadoutsOf((clone as Roster).ALL_TEAMS));

/** One team per loadout the roster fields: its three clones, the first the team's main DPS. */
export const ALL_TEAMS: TeamEntry[] = copies[0]!.map((l, i) => {
  const loadouts = copies.map((list) => list[i]!);
  if (new Set(loadouts.map((c) => c.resonator)).size !== 3 || loadouts.some((c) => c.id !== l.id)) throw new Error(
    `${l.resonator.name}: the clones share a kit — load them through build.mjs's bundle or node.mjs's hooks`);
  return { loadouts, mdps: [true, false, false], shown: true, from: i };
});
// a clone is a resonator of its own, and the engine files buffs, hits and Energy needs by name: "Lupa #2"
copies.forEach((list, n) => {
  for (const r of new Set(list.map((l) => l.resonator))) r.name = `${r.name} #${n + 1}`;
});

export const PRIMARY_TEAM: boolean[] = ALL_TEAMS.map(() => true);

/** A clone team's key: `c` and its loadout's place among the roster's — never a roster team's (`t`). No dash. */
export const teamKey = (index: number): string => `c${index}`;

export const teamAt = (key: string): TeamEntry | undefined =>
  /^c\d+$/.test(key) ? ALL_TEAMS[Number(key.slice(1))] : undefined;
