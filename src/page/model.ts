/**
 * The page's state, with no DOM in it: the teams, the filter maps, which rows exist under them,
 * the solve/run caches, the solves kept across reloads, and the URL hash the state round-trips
 * through. Everything that draws (table.ts, detail.ts) reads from here; index.ts drives it.
 */
import { Rarity, Stat } from "../engine/stats.js";
import { menuStats } from "../engine/context.js";
import { baseSequence } from "../engine/gear.js";
import type { Weapon } from "../engine/gear.js";
import { teamCode, readTeamCode } from "./teamcode.js";
import { TUNE_BREAK_ENEMY } from "../resonators/tunebreak.js";
import { buildReport } from "./display.js";
import type { Report } from "./display.js";
import { member, comboOf, eligibleWeapons, refineLevels, shownRanks, shownWeapons, sequenceLevels, grantToOne, scopedKey, axisUsed, weaponBase, echoLabel, echoPicks, defaultFilters, bestKey, picksKey, axisOpen, filterSignature, loadoutName, compares, AXES, costBuild, costLevel, costRefine, grantHolders, hasBuild, isSignature, standardWeapon, rankValue, shownExtraLevels } from "../solve/solver.js";
import type { Member, Combo, Pick, Filters, Solved, SolveSave, Axis, TeamCost, ScopedCompare } from "../solve/solver.js";
import { runTeam, runTeamTraced, runFromScore, erRollsFor } from "../solve/teamrun.js";
import type { TeamRun } from "../solve/teamrun.js";
import { teamKey, teamAt, ALL_TEAMS, PRIMARY_TEAM, INTERCHANGEABLE } from "../resonators/teams.js";

/* ------------------------------------------------------------------------------------ teams */

/** Every team, keyed by its `ALL_TEAMS` slot (`teamKey()`) — what a worker is handed to rebuild it. */
export const TEAMS: Record<string, Member[]> = Object.fromEntries(ALL_TEAMS.map(({ loadouts, mdps }, i) => [
  teamKey(i),
  loadouts.map((l, j) => member(l, mdps[j]!)),
]));

/** The team keys that stand for their interchangeable group — the only ones solved until a group is
 *  opened (`groupOpen`). */
const PRIMARY_TEAMS = new Set(PRIMARY_TEAM.flatMap((primary, i) => (primary ? [teamKey(i)] : [])));

export type ResonatorFilter = "include" | "exclude";
// no main stats: a roll reaches nobody but its wearer, so it is read off the table, never filtered
export type GearKind = "echo";
/** Every resonator who leads some team — what decides whether picking them widens the pool or
 *  narrows it (see `teamWanted()`). */
const MDPS_NAMES = new Set<string>();
for (const members of Object.values(TEAMS)) for (const m of members) if (m.mainDps) MDPS_NAMES.add(m.name);

/** Spaceless hash forms back to the plain name — the role-tagged forms an older link may carry
 *  (`ElectroRover(mdps)`) land on the same name, since a filter is by resonator now, not by role. */
const RESONATOR_NAME_BY_COMPACT = new Map<string, string>();
for (const members of Object.values(TEAMS)) {
  for (const m of members) {
    for (const form of [m.name, `${m.name} (mdps)`, `${m.name} (support)`]) {
      RESONATOR_NAME_BY_COMPACT.set(form.replace(/ /g, ""), m.name);
    }
  }
}

/** Every resonator's colour by name, for chips of anyone the table can field. */
export const RESONATOR_HUE = new Map(
  ALL_TEAMS.flatMap((t) => t.loadouts).map((l) => [l.resonator.name, l.resonator.color] as const),
);
export const FALLBACK_HUE = "#ff0000";

/** A signature weapon's owner's colour: the first loadout to list it as its own best weapon, else the
 *  first to list it at all — pinned for an owner with no team on the page (their kit's own colour). */
const SIGNATURE_HUE = new Map<string, string>([["Blazing Brilliance", "#f38b68"], ["Verity's Handle", "#6b74e8"]]);
for (const pass of [true, false]) {
  for (const l of ALL_TEAMS.flatMap((t) => t.loadouts)) {
    for (const w of pass ? l.weapons.slice(0, 1) : l.weapons) {
      if (w.tier === Rarity.Limited && !SIGNATURE_HUE.has(weaponBase(w))) SIGNATURE_HUE.set(weaponBase(w), l.resonator.color);
    }
  }
}
/** A weapon's colour: a signature its resonator's, a 5-star standard (or Rover's) white, a 4-star
 *  (battlepass, concerto) purple — the star read off its base ATK (5-stars 500+). */
export function weaponHue(w: Weapon): string {
  if (w.tier === Rarity.Limited) return SIGNATURE_HUE.get(weaponBase(w)) ?? FALLBACK_HUE;
  const atk = w.decl.stats.find((line) => line[0] === Stat.BaseAtk)?.[1] ?? 0;
  return atk >= 500 ? "#ffffff" : "#b07cff";
}

/** Everyone whose kit carries a Matrix — the only names the Matrix filter offers, and what a
 *  legacy `f=x` link (Matrix Mode, when it was one box for the whole table) reads as. */
export const MATRIX_RESONATORS = new Set(
  ALL_TEAMS.flatMap((t) => t.loadouts).filter((l) => l.resonator.matrix).map((l) => l.resonator.name),
);

/* ---------------------------------------------------------------------------------- filters */

/** Resonators required/barred as one build, keyed as the name cell reads it with the weapon on the
 *  end where it isn't their default ("Phrolova", "Phrolova S2R1", "Phrolova S2 Cosmic Ripples R3":
 *  `memberTag`). The names pick which teams are built, the levels and weapons which rows show. */
export const resonatorFilters = new Map<string, ResonatorFilter>();
/** The same by the echo set a row runs — only ever set while that axis has a column on screen. */
export const echoFilters = new Map<string, ResonatorFilter>();

export const OPTION_FILTER_MAPS = { echo: echoFilters } as const;
export type OptionKind = keyof typeof OPTION_FILTER_MAPS;

export const filters: Filters = defaultFilters();

/** Row keys pinned from the table's Pin column: listed whatever every other filter says. */
export const pinnedRows = new Set<string>();

/** Every gear pick some member comparing that axis can run — cached per filter signature. */
let gearCache: { sig: string; offered: Record<GearKind, Set<string>> } | null = null;
export function offeredGear(kind: GearKind, f: Filters = filters): Set<string> {
  const sig = filterSignature(f);
  if (gearCache?.sig !== sig) {
    const offered: Record<GearKind, Set<string>> = { echo: new Set() };
    for (const members of Object.values(TEAMS)) {
      for (const m of members) {
        if (axisOpen(m, f, "echoes")) for (const e of echoPicks(m, members)) offered.echo.add(echoLabel(m.loadout, m.loadout.echoLoadouts[e]!));
      }
    }
    gearCache = { sig, offered };
  }
  return gearCache.offered[kind];
}

/** Drop every gear filter no open compare offers any more, so no chip is stranded. */
export function pruneGearFilters(): void {
  for (const kind of ["echo"] as const) {
    const offered = offeredGear(kind);
    for (const key of [...OPTION_FILTER_MAPS[kind].keys()]) if (!offered.has(key)) OPTION_FILTER_MAPS[kind].delete(key);
  }
}

/** Keep each resonator's level filters on levels their rows can still run: an include the cost or a
 *  shut Sequences compare took away moves to the lowest they can. */
export function settleLevels(): void {
  const reach = new Map<string, Set<number>>();
  for (const ms of Object.values(TEAMS)) for (const m of ms) {
    if (!reach.has(m.name)) reach.set(m.name, new Set());
    for (const n of memberLevels(m)) reach.get(m.name)!.add(n);
  }
  for (const name of new Set([...resonatorFilters.keys()].map(tagOwner))) {
    const levels = [...(reach.get(name) ?? [])].sort((a, b) => a - b);
    const keys = [...resonatorFilters].filter(([key]) => tagOwner(key) === name);
    for (const [key] of keys) if (!levels.includes(parseTag(key).sequence)) resonatorFilters.delete(key);
    if (!keys.some(([, mode]) => mode === "include") || included(name) || !levels.length) continue;
    const m = memberNamed(name);
    const tag = m ? buildTag(m, filters.cost, false) ?? buildTag(m, filters.cost, true) : null;
    resonatorFilters.set(tag ?? joinTag(name, levels[0]!, ""), "include");
  }
}

/** Whether a resonator has more than one option on an axis anywhere in the roster. */
export function comparable(name: string, axis: Axis): boolean {
  for (const members of Object.values(TEAMS)) {
    for (const m of members) {
      if (m.name !== name) continue;
      const l = m.loadout;
      const n = axis === "weapons" ? l.weapons.length : axis === "echoes" ? echoPicks(m, members).length
        : axis === "mainstats" ? l.mainstats.length : axis === "substats" ? 2
        : axis === "refines" ? Math.max(...l.refinements.map((r) => r.length))
        : (l.sequences.length ? l.sequences.length - Math.max(l.minSequence, l.resonator.tier === Rarity.FreeS6 ? 0 : Math.min(baseSequence(l.resonator), l.sequences.length)) + 1 : 1);
      if (n > 1) return true;
    }
  }
  return false;
}

/** Whole-table row ceiling: every filter change is costed against it before it lands (`prospectiveRows`). */
export const ROW_CAP = 3_000;

/* ------------------------------------------------------------------------------------- rows */

/** Every solved team by `bestKey()`; `picksCache` each team's best build by `picksKey()`, so most
 *  box flips redo the rows alone. */
export const bestPicks = new Map<string, Solved>();
export const picksCache = new Map<string, Pick[]>();
/** Every combo run this session by `TeamRow.key` — a row is simulated once and never again. */
export const results = new Map<string, TeamRun>();

export function storeSolved(teamKey: string, solved: Solved, f: Filters = filters): void {
  bestPicks.set(bestKey(teamKey, TEAMS[teamKey]!, f), solved);
  picksCache.set(picksKey(teamKey, TEAMS[teamKey]!, f), solved.picks);
  solvesDirty = true;
}

/** One team under one combo per member — the table's row unit. `key` is hash-safe by construction. */
export interface TeamRow { key: string; teamKey: string; members: Member[]; combo: Combo[]; }

/** The rows the current filters open — exactly what the table renders. */
export let visibleRows: TeamRow[] = [];
export const setVisibleRows = (rows: TeamRow[]): void => { visibleRows = rows; };

const namesHold = (map: Map<string, ResonatorFilter>, names: string[]): boolean =>
  [...map].every(([name, mode]) => names.includes(name) === (mode === "include"));

/** Every resonator name, longest first, so "Havoc Rover S6" finds Havoc Rover rather than a shorter name. */
const NAMES_LONGEST = [...RESONATOR_HUE.keys()].sort((a, b) => b.length - a.length);
/** Whose tag this is: "Lupa S3", "Hsin S6R5" and "Phrolova S2 Cosmic Ripples R3" all belong to their resonator. */
export const tagOwner = (tag: string): string => NAMES_LONGEST.find((n) => tag === n || tag.startsWith(`${n} `)) ?? tag;
/** A tag read back: whose, at which level, and its weapon part — "" their standard at a rank the cost
 *  hands out, "R3" their signature, "Cosmic Ripples R3" any other weapon. */
export function parseTag(tag: string): { owner: string; sequence: number; part: string } {
  const owner = tagOwner(tag);
  const [, seq, joined, sig, named] = /^(?: S(\d))?(?:(R\d)| (R\d)| (.+ R\d))?$/.exec(tag.slice(owner.length)) ?? [];
  return { owner, sequence: +(seq ?? 0), part: joined ?? sig ?? named ?? "" };
}
/** Any member of that name, for reading their loadout's weapons. */
const memberNamed = (name: string): Member | undefined => {
  for (const ms of Object.values(TEAMS)) for (const m of ms) if (m.name === name) return m;
  return undefined;
};
const signatureOf = (m: Member): string | null => (isSignature(m.loadout, 0) ? weaponBase(m.loadout.weapons[0]!) : null);
/** A member's weapon as their tag names it: their signature by its rank alone, their standard bare at a
 *  rank the cost hands out, anything else by name and rank (which opens the Weapon column for it). */
export function weaponPart(m: Member, weapon: Weapon, cost: TeamCost = filters.cost): string {
  const l = m.loadout, base = weaponBase(weapon), std = standardWeapon(l);
  if (base === signatureOf(m)) return `R${weapon.refinement}`;
  if (base === weaponBase(l.weapons[std]!) && [true, false].some((h) => l.refinements[std]![costRefine(m, std, cost, h)]!.name === weapon.name)) return "";
  return `${base} R${weapon.refinement}`;
}
/** A tag from its parts: the level joins a signature rank ("S2R1"), anything else follows a space. */
export const joinTag = (name: string, sequence: number, part: string): string =>
  name + (sequence ? ` S${sequence}` : "") + (!part ? "" : /^R\d$/.test(part) && sequence ? part : ` ${part}`);
/** A member's build as their tag: "Phrolova S2R1", "Phrolova S2 Cosmic Ripples R3". */
export const memberTag = (m: Member, combo: Combo, cost: TeamCost = filters.cost): string =>
  joinTag(m.name, combo.sequence, weaponPart(m, combo.weapon, cost));
/** The tag of a member's build under `cost`, holding its grant or not (`costBuild`). */
function buildTag(m: Member, cost: TeamCost, holds: boolean): string | null {
  const b = costBuild(m, cost, holds);
  return b ? joinTag(m.name, b.sequence, weaponPart(m, m.loadout.refinements[b.weapon]![b.refine]!, cost)) : null;
}
/** A member's tag as the current cost builds them: their build without its grant, else with it. */
export const costTag = (m: Member): string => buildTag(m, filters.cost, false) ?? buildTag(m, filters.cost, true) ?? m.name;
/** The weapon a tag's part names, off this member's loadout — the standard at `cost`'s rank for a bare one. */
function tagWeapon(m: Member, part: string, cost: TeamCost): Weapon | undefined {
  const l = m.loadout, all = l.refinements.flat();
  if (!part) {
    const std = standardWeapon(l);
    return l.refinements[std]![costRefine(m, std, cost, false)];
  }
  if (/^R\d$/.test(part)) return signatureOf(m) ? l.refinements[0]!.find((w) => `R${w.refinement}` === part) : undefined;
  return all.find((w) => `${weaponBase(w)} R${w.refinement}` === part);
}
/** Every level a member can run on some row here: an `mdps` grant lands on the main DPS alone. */
export const memberLevels = (m: Member, f: Filters = filters): number[] =>
  [...new Set(grantToOne(f.cost) ? sequenceLevels(m, f, m.mainDps) : sequenceLevels(m, f, true))].sort((a, b) => a - b);
/** Whether `name` has a tag of theirs in the include pool. */
export const included = (name: string): boolean =>
  [...resonatorFilters].some(([key, mode]) => mode === "include" && tagOwner(key) === name);
/** Whether include `tag` holds for this member: its level unless their Sequences are compared, its
 *  weapon unless their Weapons are, its rank unless their refines are — while their includes are only
 *  their cost builds. Any other include of theirs narrows every compare to the builds named. */
function tagHolds(tag: string, m: Member, combo: Combo, f: Filters = filters): boolean {
  // a cost-tier build (with or without the grant) stands for the other too: "Phrolova R1" under s3m
  // is also her S3R1 where she holds it
  const tiers = [true, false].map((h) => buildTag(m, f.cost, h));
  if (tiers.includes(tag) && tiers.includes(memberTag(m, combo, f.cost))) return true;
  // a row a "Show" entry put there (another rank or level) stands beside the build the tag names
  if (shownRanks(m, f).some(([w, r, s]) => s === combo.sequence && m.loadout.refinements[w]?.[r]?.name === combo.weapon.name)) return true;
  const t = parseTag(tag);
  const all = [...resonatorFilters].every(([key, mode]) => mode !== "include" || tagOwner(key) !== m.name || tiers.includes(key));
  if (t.sequence !== combo.sequence && !(all && axisOpen(m, f, "sequences"))) return false;
  if (all && axisOpen(m, f, "weapons")) return true;
  const part = weaponPart(m, combo.weapon, f.cost), unranked = (p: string): string => p.replace(/ ?R\d$/, "");
  return part === t.part || (all && axisUsed(m, f, "refines") && unranked(part) === unranked(t.part));
}

/** Each resonator's tags carried from cost `from` to `to` by role. A tag that was their build holding
 *  the grant becomes their holding build under `to`, where some team (shown or not) hands it to them;
 *  one that was their build without it becomes that, where some team leaves it to another — so S0 into
 *  s2r1 mdps is S2 where they lead and S0 where they don't, and back again folds both onto S0. A tag
 *  that was neither (an S1 or S3 of their own picking, another weapon) keeps its level and weapon. */
export function carryTags(from: TeamCost, to: TeamCost): void {
  const roles = (name: string, cost: TeamCost): { hold: Set<string>; rest: Set<string> } => {
    const f = { ...filters, cost }, hold = new Set<string>(), rest = new Set<string>();
    for (const ms of Object.values(TEAMS)) {
      const i = ms.findIndex((m) => m.name === name);
      if (i < 0 || !ms.every((m) => hasBuild(m, f))) continue;
      const holders = grantHolders(ms, f);
      const h = holders.includes(i) ? buildTag(ms[i]!, cost, true) : null;
      const r = holders.length === 1 && holders[0] === i ? null : buildTag(ms[i]!, cost, false);
      if (h) hold.add(h);
      if (r) rest.add(r);
    }
    return { hold, rest };
  };
  const reach = (name: string, cost: TeamCost): Set<number> => {
    const f = { ...filters, cost }, out = new Set<number>();
    for (const ms of Object.values(TEAMS)) for (const m of ms) if (m.name === name) for (const n of memberLevels(m, f)) out.add(n);
    return out;
  };
  for (const name of new Set([...resonatorFilters.keys()].map(tagOwner))) {
    const was = roles(name, from), now = roles(name, to), m = memberNamed(name);
    for (const [tag, mode] of [...resonatorFilters].filter(([key]) => tagOwner(key) === name)) {
      const out = new Set<string>();
      if (was.hold.has(tag)) for (const t of now.hold) out.add(t);
      if (was.rest.has(tag)) for (const t of now.rest) out.add(t);
      if (!was.hold.has(tag) && !was.rest.has(tag)) {
        // its own pick: the same weapon and level, named as the new cost reads it; a level the new
        // cost can't run moves to the level it builds them at (S0R3 into s6r5 is S6R3)
        const t = parseTag(tag), w = m ? tagWeapon(m, t.part, from) : undefined;
        const b = m && !reach(name, to).has(t.sequence) ? costBuild(m, to, false) ?? costBuild(m, to, true) : null;
        out.add(m && w ? joinTag(name, b?.sequence ?? t.sequence, weaponPart(m, w, to)) : tag);
      } else if (!out.size) for (const t of [...now.rest, ...now.hold]) out.add(t);
      resonatorFilters.delete(tag);
      for (const t of out) if (!resonatorFilters.has(t)) resonatorFilters.set(t, mode);
    }
  }
}

/** The rank shows the include tags stand for: a weapon or rank none of their cost builds wears
 *  ("Phrolova S2 Cosmic Ripples R3", "Phrolova S2R3") goes beside their rows as "Show X Rk" would,
 *  and comes off with its tag. Kept apart from shows picked by hand, which have chips of their own. */
const tagShows = new Set<string>();
export const isTagShow = (s: ScopedCompare): boolean => tagShows.has(scopedKey(s));
export function syncTagShows(): void {
  const want = new Map<string, ScopedCompare>();
  for (const [tag, mode] of resonatorFilters) {
    const t = parseTag(tag), m = memberNamed(t.owner);
    if (mode !== "include" || !t.part || !m || [true, false].some((h) => buildTag(m, filters.cost, h) === tag)) continue;
    const w = tagWeapon(m, t.part, filters.cost);
    if (!w) continue;
    const s: ScopedCompare = { resonator: t.owner, on: "rank", value: rankValue(w.name, t.sequence), axis: "refines" };
    want.set(scopedKey(s), s);
  }
  filters.scoped = filters.scoped.filter((s) => !tagShows.has(scopedKey(s)) || want.has(scopedKey(s)));
  for (const key of [...tagShows]) if (!want.has(key)) tagShows.delete(key);
  for (const [key, s] of want) {
    if (filters.scoped.some((x) => scopedKey(x) === key)) continue;
    filters.scoped.push(s);
    tagShows.add(key);
  }
}

/** `namesHold` for the level and rank tags, where two includes naming the same resonator mean
 *  *either*: a member runs one chain level and one refinement at a time, so "Lupa S0" and "Lupa S3"
 *  set together can never both be true and would leave the table empty. Includes are grouped by
 *  whose tag they are and ORed inside a group; across resonators they still stack, so Lupa S0 with
 *  Galbrena S6 is a row where both hold.
 *
 *  A group says which of that resonator's levels to keep, not that they have to be on the team at
 *  all: `fielded` is who this row plays, and a group naming somebody it hasn't got stands aside.
 *  Adding Luuk and Qingxiao and then Qingxiao S1 leaves every Luuk team where it was, and narrows
 *  the Qingxiao ones. Excludes are absolute either way — a level not on the row cannot be on it. */
function tagsHold(row: TeamRow): boolean {
  const wanted = new Map<number, string[]>();
  for (const [tag, mode] of resonatorFilters) {
    const at = row.members.findIndex((m) => m.name === tagOwner(tag));
    if (mode === "exclude") {
      if (at >= 0 && memberTag(row.members[at]!, row.combo[at]!) === tag) return false;
      continue;
    }
    if (at >= 0) wanted.set(at, [...(wanted.get(at) ?? []), tag]);
  }
  return [...wanted].every(([at, tags]) => tags.some((tag) => tagHolds(tag, row.members[at]!, row.combo[at]!)));
}

/** The pool as each added leader answers for it: the others added, and how many of them the best
 *  team *they lead* manages to hold at once. Memoised on the pool itself, since it reads the whole
 *  roster and the pool changes far more rarely than this is asked.
 *
 *  A team they only support is not one of theirs, so it never raises their need: two leaders where
 *  one plays support behind the other (Suoming behind Hsin) would otherwise each read the shared
 *  team as "my own teams can hold the other", and the one who merely supports there would lose
 *  every team of their own that hasn't got the other on it. They still get an entry from such a
 *  team — they answer for every team fielding them, led or not — it just stays at 0.
 *
 *  The exception is a team the pool fills outright: once three added resonators are a real team,
 *  that team is what the three of them were picked for, and each of them needs both of the others
 *  from then on — led or supported. Any two of the three stop opening teams of their own, so the
 *  trio shows the teams it actually forms rather than every team any pair of them appears on. */
let poolAdded: string[] = [];
let poolNeeds = new Map<string, number>();
/** The added names who share no team with anyone else added, where one of them is its main DPS:
 *  each opens every team fielding them. */
let poolAlone = new Set<string>();
let poolKey: string | null = null;
function leaderNeeds(): Map<string, number> {
  const added = [...new Set([...resonatorFilters].filter(([, mode]) => mode === "include").map(([key]) => tagOwner(key)))];
  const key = added.join("\0");
  if (key === poolKey) return poolNeeds;
  [poolKey, poolAdded, poolNeeds] = [key, added, new Map()];
  poolAlone = new Set(added);
  for (const ms of Object.values(TEAMS)) {
    const here = added.filter((o) => ms.some((x) => x.name === o));
    // added names share a team only where one of them leads it: two supports on one team are no pair
    if (here.length > 1 && ms.some((x) => x.mainDps && here.includes(x.name))) for (const o of here) poolAlone.delete(o);
    // a team every one of whose slots is added: it counts for each of the three, not just whoever leads
    const whole = ms.every((x) => added.includes(x.name));
    for (const m of ms) {
      if (!MDPS_NAMES.has(m.name) || !added.includes(m.name)) continue;
      const held = m.mainDps || whole ? added.filter((o) => o !== m.name && ms.some((x) => x.name === o)).length : 0;
      // at least one partner, never all of them: a leader shows beside any one of the others added
      poolNeeds.set(m.name, Math.max(poolNeeds.get(m.name) ?? 0, Math.min(1, held)));
    }
  }
  return poolNeeds;
}

/**
 * Which teams the resonator pool opens. Each added resonator who leads somewhere (`MDPS_NAMES`)
 * brings in the teams they lead, and answers for them by how well the pool can be satisfied on a
 * team they *lead* at all, which is the count their best one manages (a team they only support
 * behind another leader is that leader's, and asks nothing of them):
 *
 * - can their best team field one or more of the others added? then their teams fielding at least
 *   one — any one, so naming two partners shows the leader beside either or both;
 * - none? then all of their teams stand, so a second leader added alongside the first never costs
 *   the first any rows.
 *
 * A team they only *support* is not theirs to bring in on its own once somebody else is added
 * beside them: it stands only while it pairs them with another name in the pool. Qiuyuan and Iuno
 * together are Qiuyuan's own teams holding Iuno and every team Iuno leads — not the Jiyan and
 * Jingran teams Iuno merely plays behind, which say nothing about the two of them. With a single
 * name in the pool there is nobody to pair with and the rule would empty the table, so there it
 * still reads as "every team fielding them" — adding Phrolova alone reaches the Xuanling teams.
 *
 * Their sets are ORed, and anyone hidden strikes out every team they appear on. With none of them
 * added there is nothing to lead the narrowing, so it falls back to the whole roster narrowed by
 * everyone added: a lone support reads as "every team fielding them". And anyone added who shares
 * no team with any other name added reads the same, led or not — Sanhua beside Hsin, who never
 * play together, still brings in every Sanhua team.
 */
export function teamWanted(key: string, members: Member[]): boolean {
  const has = (name: string): boolean => members.some((m) => m.name === name);
  // the bench behind one pairing: both teammates beside the interchangeable slot named, and every
  // support who can stand in it is solved. Short of that only the group's own team is, so the ones
  // it stands for cost nothing to leave out — except when the name added is an interchangeable
  // support themselves, which asks about them rather than about the pairing, and every group they
  // are the stood-down half of has to answer for them
  if (!PRIMARY_TEAMS.has(key)
    && !members.some((m) => INTERCHANGEABLE.has(m.loadout) && included(m.name))
    && !members.every((m) => INTERCHANGEABLE.has(m.loadout) || included(m.name))) return false;
  // a tag strikes out a team only where it rules out every build that member can run there: both
  // their cost builds hidden with nothing compared, or no include of theirs at a level they reach
  for (const m of members) {
    const keys = [...resonatorFilters].filter(([key]) => tagOwner(key) === m.name);
    if (!keys.length) continue;
    const open = axisOpen(m, filters, "sequences") || axisOpen(m, filters, "weapons") || axisUsed(m, filters, "refines") || shownRanks(m, filters).length > 0;
    const builds = [true, false].map((h) => buildTag(m, filters.cost, h)).filter((t): t is string => t !== null);
    if (!open && builds.length && builds.every((t) => resonatorFilters.get(t) === "exclude")) return false;
    const levels = memberLevels(m);
    if (!filters.sequences.includes(m.name) && keys.some(([, mode]) => mode === "include")
      && !keys.some(([key, mode]) => mode === "include" && levels.includes(parseTag(key).sequence))) return false;
  }
  const needs = leaderNeeds();
  if (poolAdded.length > 1 && poolAdded.some((o) => poolAlone.has(o) && has(o))) return true;
  if (!needs.size) return poolAdded.every(has);
  for (const m of members) {
    const need = needs.get(m.name);
    if (need === undefined) continue;
    const others = poolAdded.filter((o) => o !== m.name && has(o)).length;
    // where they only support, the team has to pair them with somebody else added
    const wants = m.mainDps || poolAdded.length < 2 ? need : Math.max(need, 1);
    if (others >= wants) return true;
  }
  return false;
}

/** "Phrolova S5" on a name cell while the Sequences compare is open — the level its scoped compares
 *  hang off. Null with the compare closed. */
export function sequenceTagAt(m: Member, sequence: number, f: Filters = filters): string | null {
  if (!axisOpen(m, f, "sequences")) return null;
  return `${m.name} S${sequence}`;
}
export const sequenceTag = (m: Member, combo: Combo): string | null => sequenceTagAt(m, combo.sequence);

export const refineTag = (m: Member, combo: Combo): string => `${m.name} R${combo.weapon.refinement}`;

function rowWanted(row: TeamRow): boolean {
  return namesHold(echoFilters, row.combo.map((c, i) => echoLabel(row.members[i]!.loadout, c.echo))) && tagsHold(row);
}

/** Loosen the option filters just enough for this build to be listed: a hidden pick it wears and an
 *  include it can't meet on gear go, and a level or rank include gains the build's own beside it. */
export function admitBuild(members: Member[], combo: Combo[]): void {
  const fielded = members.map((m) => m.name);
  const fit = (map: Map<string, ResonatorFilter>, names: string[], tagged: boolean): void => {
    for (const [name, mode] of [...map]) {
      if (names.includes(name) === (mode === "include")) continue;
      // a level, rank or weapon include reads as "either" beside its own resonator's others (`tagsHold`)
      const own = tagged && mode === "include" ? names.find((n) => tagOwner(n) === tagOwner(name)) : undefined;
      if (own) map.set(own, "include");
      else if (!tagged || mode === "exclude" || fielded.includes(tagOwner(name))) map.delete(name);
    }
  };
  fit(echoFilters, combo.map((c, i) => echoLabel(members[i]!.loadout, c.echo)), false);
  fit(resonatorFilters, combo.map((c, i) => memberTag(members[i]!, c)), true);
}

/** Bring a team back onto the table: its hidden members come off the hidden list, and while it
 *  still stands outside the pool its members join it one at a time. */
export function admitTeam(teamKey: string): void {
  const members = TEAMS[teamKey]!;
  for (const [key, mode] of [...resonatorFilters]) {
    if (mode === "exclude" && members.some((m) => m.name === tagOwner(key))) resonatorFilters.delete(key);
  }
  const holders = grantHolders(members, filters);
  for (const [i, m] of members.entries()) {
    if (teamWanted(teamKey, members)) return;
    const tag = buildTag(m, filters.cost, holders.includes(i)) ?? buildTag(m, filters.cost, false);
    if (tag) resonatorFilters.set(tag, "include");
  }
}

/** Every filter as it stands now, and the call that puts them all back. */
export function snapshotFilters(): () => void {
  const kept = structuredClone(filters);
  const maps = [resonatorFilters, ...Object.values(OPTION_FILTER_MAPS)].map((map) => [map, [...map]] as const);
  return () => {
    Object.assign(filters, kept);
    for (const [map, entries] of maps) {
      map.clear();
      for (const [name, mode] of entries) map.set(name, mode);
    }
  };
}

/** One team's rows: every combo its solve opened (solver.ts `rowPicks()`) as real gear, filed as
 *  already run off the solve's scores, filtered to what the option filters want — or every one of
 *  them with `all`, the table's own filters aside. */
function expandTeam(teamKey: string, members: Member[], all = false, f: Filters = filters): TeamRow[] {
  const solved = bestPicks.get(bestKey(teamKey, members, f));
  if (!solved || (!all && !teamWanted(teamKey, members))) return [];
  const rows = new Map<string, TeamRow>();
  const file = (picks: Pick[], score: Solved["scores"][number] | undefined, list: boolean): void => {
    const combo = picks.map((p, i) => comboOf(members[i]!.loadout, p));
    const key = `${teamKey}-${combo.map((c) => c.key).join("-")}`;
    if (list && !rows.has(key)) rows.set(key, { key, teamKey, members, combo });
    if (score && !results.has(key)) results.set(key, runFromScore(teamKey, members, combo, score));
  };
  solved.rows.forEach((picks, r) => file(picks, solved.scores[r], true));
  // hidden rows are filed as run for the gear compares, never listed
  (solved.hidden ?? []).forEach((picks, r) => file(picks, solved.hiddenScores?.[r], false));
  return all ? [...rows.values()] : [...rows.values()].filter(rowWanted);
}

/** Every row the filters open, then each pinned row they left out, built straight off its key. */
export function teamRows(): TeamRow[] {
  const rows = Object.entries(TEAMS).flatMap(([key, members]) => expandTeam(key, members));
  const listed = new Set(rows.map((row) => row.key));
  for (const key of pinnedRows) {
    const row = listed.has(key) ? null : rowFromKey(key);
    if (row) rows.push(row);
  }
  return rows;
}
/** Every row one team's solve listed under `f`, whether the table would show it or not. */
export const solvedRows = (teamKey: string, f: Filters = filters): TeamRow[] => expandTeam(teamKey, TEAMS[teamKey]!, true, f);

/** Ways one axis can be filled across a team under its option filters. `null` = a closed box (one
 *  unknown pick). Excludes are exact per member; includes are counted by inclusion-exclusion;
 *  both are dropped (overcounting, the safe way) wherever a name can't be tested. */
function axisWays(lists: (string[] | null)[], map: Map<string, ResonatorFilter>, cap = Infinity, tagged = false): number {
  const excluded = [...map].filter(([, mode]) => mode === "exclude").map(([n]) => n);
  const sizes = (drop: string[]): number[] =>
    lists.map((l) => (l === null ? 1 : l.filter((n) => !drop.includes(n)).length));
  const product = (drop: string[]): number =>
    sizes(drop).reduce((p, n) => p * Math.min(cap, n), 1);

  const untestable = lists.includes(null) || sizes(excluded).some((n) => n > cap);
  const included = untestable ? [] : [...map].filter(([, mode]) => mode === "include").map(([n]) => n);
  // what has to hold at once: one name each normally, but for the level and rank tags one
  // *resonator* each, whose own names are an either-or (`tagsHold`) and so fall together
  const groups = new Map<string, string[]>();
  for (const name of included) {
    const key = tagged ? tagOwner(name) : name;
    groups.set(key, [...(groups.get(key) ?? []), name]);
  }
  // a level/rank group narrows only the teams fielding that resonator (`tagsHold`); one naming
  // somebody this team hasn't got stands aside rather than ruling the team out
  const wanted = [...groups.values()].filter((group) => !tagged
    || lists.some((l) => l?.some((n) => tagOwner(n) === tagOwner(group[0]!))));
  let total = 0;
  for (let mask = 0; mask < (1 << wanted.length); mask++) {
    const chosen = wanted.filter((_, k) => mask & (1 << k));
    total += (chosen.length % 2 ? -1 : 1) * product([...excluded, ...chosen.flat()]);
  }
  return total;
}

/** How many rows a team will open, known before it is solved — candidate counts only. Reads high, never low. */
export function estimatedRowCount(members: Member[], f: Filters = filters): number {
  // a weapon filter names a level and rank the count can't see, so it narrows nothing here (reads high)
  return axisWays(members.map((m) => (axisOpen(m, f, "weapons")
      ? eligibleWeapons(m, f).map((i) => m.loadout.weapons[i]!.name) : null)), new Map())
    * axisWays(members.map((m) => (axisOpen(m, f, "echoes")
      ? echoPicks(m, members).map((e) => echoLabel(m.loadout, m.loadout.echoLoadouts[e]!)) : null)), echoFilters)
    // an open box shows every roll (solver.ts's own `rowPicks()`), and no filter narrows them
    * members.reduce((n, m) => n * (axisOpen(m, f, "mainstats") ? m.loadout.mainstats.length : 1), 1)
    // every level a member reaches, unnarrowed by the tags (reads high, never low)
    * members.reduce((n, m) => n * Math.max(1, memberLevels(m, f).length), 1)
    * members.reduce((n, m) => n * (axisOpen(m, f, "substats") ? 2 : 1), 1)
    * members.reduce((n, m) => n * (axisUsed(m, f, "refines")
      ? Math.max(...eligibleWeapons(m, f).map((i) => m.loadout.refinements[i]!.length))
      : 1 + shownRanks(m, f).length), 1)
    // a scoped sonata/main-stat compare is costed as if it opened every row
    * members.reduce((n, m) => n
      * (!axisOpen(m, f, "echoes") && axisUsed(m, f, "echoes") ? echoPicks(m, members).length : 1)
      * (!axisOpen(m, f, "mainstats") && axisUsed(m, f, "mainstats") ? m.loadout.mainstats.length : 1), 1);
}

export function prospectiveRows(f: Filters = filters): number {
  return Object.entries(TEAMS)
    .filter(([key, members]) => teamWanted(key, members))
    .reduce((sum, [, members]) => sum + estimatedRowCount(members, f), pinnedRows.size);
}

/** One member's combo key (`comboOf()`): weapon.echo.mainstat.sN.rN, then .m and .h. */
const COMBO_KEY = /^(\d+)\.(\d+)\.(\d+)\.s(\d+)\.r(\d+)(\.m)?(\.h)?$/;

/** A row key's picks, member by member — null where a combo key doesn't parse. */
export function picksOfKey(key: string): Pick[] | null {
  const picks: Pick[] = [];
  for (const k of key.split("-").slice(1)) {
    const p = COMBO_KEY.exec(k);
    if (!p) return null;
    picks.push({ weapon: +p[1]!, echo: +p[2]!, mainstat: +p[3]!, sequence: +p[4]!, refine: +p[5]!, matrix: !!p[6], highSubs: !!p[7] });
  }
  return picks;
}

/** A row straight from its key (team + per-member combo keys), for a `/team#t=` link with no table
 *  build. `null` for a stale key. */
export function rowFromKey(key: string): TeamRow | null {
  const teamKey = key.split("-")[0];
  const members = teamKey ? TEAMS[teamKey] : undefined;
  const picks = picksOfKey(key);
  if (!teamKey || !members || !picks || picks.length !== members.length) return null;
  const combo: Combo[] = [];
  for (let i = 0; i < members.length; i++) {
    const l = members[i]!.loadout;
    const pick = picks[i]!;
    if (!l.refinements[pick.weapon]?.[pick.refine] || !echoPicks(members[i]!, members).includes(pick.echo) || !l.mainstats[pick.mainstat] || !l.fits(pick.echo, pick.mainstat) || (pick.matrix && !l.resonator.matrix) || pick.sequence < l.minSequence) return null;
    combo.push(comboOf(l, pick));
  }
  return { key, teamKey, members, combo };
}

/** The detail page's report, built on first open: the table's pass is untraced and keeps no lines,
 *  so the one team opened is re-run traced (deterministic, a few ms). The whole re-run is kept,
 *  its `state` included — the trace-only maps the hovers read (`State.grantedBy`) belong to the
 *  run that produced these lines, and the untraced pass's own state has none of them. */
export function detailFor(run: TeamRun): { report: Report; needs: Map<string, EnergyNeed> } {
  if (run.detail) return run.detail;
  if (!run.rotationLines || !run.state) {
    const traced = runTeamTraced(run.teamKey, run.members, run.combo);
    run.rotationLines = traced.rotationLines;
    run.state = traced.state;
    if (traced.error !== undefined) run.error = traced.error;
  }
  run.detail = { report: buildReport(run.rotationLines!.flat()), needs: energyNeeds(run) };
  return run.detail;
}

/** One member's energy as the Energy Regen label reads it: the constant ER their energy spends ask
 *  for (evaluate.ts's `erWindow`, null where none asks any), the kit's own minimum, the constant
 *  ER the build wears, and what they banked going into the spend that asked the most — their own
 *  hits and each ally's half before any ER, their flat gains, and the spend itself. At the
 *  requirement `(hit + shared) x bar / 100 + flat` is the spend, less what ER buffs on their own
 *  hits added. */
export interface EnergyNeed {
  bar: number | null;
  minEr: number;
  constant: number;
  gen: { hit: number; flat: number; spend: number; shared: [string, number][] } | null;
}

function energyNeeds(run: TeamRun): Map<string, EnergyNeed> {
  const erOf = erRollsFor(run.teamKey, run.members, run.combo);
  return new Map(run.members.map((m, idx) => {
    const combo = run.combo[idx]!;
    const constant = menuStats(m.loadout.pieces(combo.weapon, combo.echo, combo.mainstat, combo.sequence, combo.matrix !== null, combo.highSubs, erOf[idx]!))
      .reduce((n, e) => n + (e.stat === Stat.ER ? e.value : 0), 0);
    const slot = run.state!.slots[idx]!;
    const worst = m.loadout.resonator.maxEnergy ? slot.erWorst : 0;
    // the requirement only rises spend to spend, so the first to reach its last value set it
    const parts = worst > 0 ? slot.erParts[slot.erWants.indexOf(worst)] : undefined;
    const gen = parts ? {
      hit: parts.hit, flat: parts.flat, spend: parts.spend,
      shared: run.state!.slots.filter((s) => s !== slot).map((s): [string, number] => [s.name, parts.got[s.index] ?? 0]),
    } : null;
    return [m.name, { bar: worst > 0 ? worst : null, minEr: m.loadout.minEr, constant, gen }];
  }));
}

/** A member's name cell: the resonator, then `S?R?` — the name cell's menu offers the level and
 *  rank as filter lines of its own (`openNameMenu`). `inCell`: a Weapon cell on this row carries the rank;
 *  `showMode`: the Resonance Mode follows the name, for every member who has one. */
export function memberLabel(m: Member, combo: Combo, inCell: boolean, showMode = true): string {
  return [showMode ? loadoutName(m.loadout) : m.name, `${seqToken(m, combo)}${rankToken(m, combo, inCell)}`]
    .filter(Boolean).join(" ");
}
/** Any level above S0 is named — the one a chain comes with, and the one a cost mode hands out —
 *  and every level is once the chain is compared, so an S0 row reads S0 beside its S1. */
const seqToken = (m: Member, combo: Combo): string =>
  combo.sequence > 0 || axisOpen(m, filters, "sequences") ? `S${combo.sequence}` : "";
/** "" while a Weapon cell carries the rank. A signature reads its rank, as does any weapon while refines
 *  are compared or a rank of it is shown; a standard or free weapon otherwise reads none. */
const rankToken = (m: Member, combo: Combo, inCell: boolean): string =>
  inCell ? ""
  : compares(m, filters, "refines", combo) || combo.weapon.tier === Rarity.Limited
    || shownRanks(m, filters).some(([w, , s]) => weaponBase(m.loadout.weapons[w]!) === weaponBase(combo.weapon)
      && s === combo.sequence) ? `R${combo.weapon.refinement}`
  : "";

/* --------------------------------------------------------------- solves kept across reloads */

/** Solves are kept in localStorage keyed on the build: under dev.py the build is `/__solvestamp`'s
 *  hash of everything the solver reaches bar the kits, plus a hash per kit checked team by team, so
 *  a kit edit re-solves only its teams and a UI edit none; on a static host it is the shipped
 *  `dist/solves/index.json` stamp (a hash of the bundle), whose files are loaded first and
 *  localStorage restored on top. Over quota, the save drops. */
const SOLVES_KEY = "wuwa.solves.v1";
let buildStamp: string | null = null;
/** dev.py only: resonator name -> hash of their kit, as of this page load's bundle. */
let kitStamps: Record<string, string> | null = null;
type DevSave = SolveSave & { kits?: Record<string, string> };
let solvesDirty = false;
/** Shipped states as filter signature -> the files holding its keys, and what has been pulled in.
 *  More than one file when a state shares keys with another (precompute.ts solves each key once). */
let shippedStates: Record<string, string | string[]> | null = null;
const shippedFetched = new Set<string>();
const shippedFiles = new Set<string>();
/** Keys that came from shipped files — never re-saved to localStorage (tens of MB). */
const shippedKeys = new Set<string>();
let restoredSolves = false;

/** Throw away every solve not computed this session, for a restored solve that blew up past the
 *  checks. `false` if nothing was restored — the error was ours. */
export function discardRestoredSolves(): boolean {
  if (!restoredSolves) return false;
  restoredSolves = false;
  bestPicks.clear(); picksCache.clear(); results.clear();
  shippedKeys.clear(); shippedStates = null; shippedFiles.clear(); shippedFetched.clear();
  try { localStorage.removeItem(SOLVES_KEY); } catch { /* no storage */ }
  return true;
}

/** The filter state a `bestKey()` was made under, read back off the key. */
function filtersOfKey(key: string, members: Member[]): Filters {
  const [, cost, bits] = key.split("|");
  const f = defaultFilters();
  f.cost = cost as TeamCost;
  (bits ?? "").split(",").forEach((entry, i) => {
    const m = members[i];
    if (!m) return;
    const [head, scoped] = entry.split(":");
    // the member's own Matrix bit leads their entry, the six axis bits follow
    const b = head!.startsWith("m") ? head!.slice(1) : head!;
    if (head!.startsWith("m")) f.matrix.push(m.loadout.resonator.name);
    AXES.forEach((a, k) => { if (b[k] === "1") f[a].push(m.loadout.resonator.name); });
    for (const s of (scoped ?? "").split(";").filter(Boolean)) {
      const [on, value, axis] = s.split("~") as [ScopedCompare["on"], string, ScopedCompare["axis"]];
      f.scoped.push({ resonator: m.loadout.resonator.name, on, value, axis });
    }
  });
  return f;
}

function picksFit(key: string, picks: Pick[]): boolean {
  const team = teamAt(key.split("|")[0]!);
  if (!team) return false;
  // a pick the team no longer meets the prerequisite of is stale too (`EchoLoadout.requires()`)
  const roster = team.loadouts.map((l) => l.resonator);
  return picks.length === team.loadouts.length && picks.every((p, i) => {
    const l = team.loadouts[i]!;
    return p.weapon < l.weapons.length && p.refine < (l.refinements[p.weapon]?.length ?? 0) && !!l.echoLoadouts[p.echo]?.fits(roster) && p.mainstat < l.mainstats.length && l.fits(p.echo, p.mainstat)
      && p.sequence >= l.minSequence;
  });
}

/** Whether no pick sits above the chain level its key's cost can give that member (held grant or an
 *  S6-only build's floor): a pick carried over from a team now at another slot (a Rover's S6) does. */
function levelsFit(key: string, picks: Pick[]): boolean {
  const [slot, cost] = key.split("|");
  const team = teamAt(slot!);
  return !!team && picks.every((p, i) => {
    const l = team.loadouts[i]!;
    return p.sequence <= Math.max(costLevel(member(l, team.mdps[i]!), cost as TeamCost, true) ?? 0, l.minSequence);
  });
}

/** Whether a solve's scores name this team: every slot one of its members (or the tune break),
 *  every main DPS among them. A solve saved before teams were added names whoever sat there then. */
function namesFit(key: string, solved: Solved): boolean {
  const team = teamAt(key.split("|")[0]!);
  if (!team) return false;
  // a solve that threw names nobody: nothing to check it against
  if (solved.scores.some((s) => s.error !== undefined)) return true;
  const members = team.loadouts.map((l, i) => member(l, team.mdps[i]!));
  const names = new Set([...members.map((m) => m.name), TUNE_BREAK_ENEMY.name]);
  const dps = members.filter((m) => m.mainDps).map((m) => m.name);
  return solved.scores.every((s) => s.bySlot.every(([n]) => names.has(n)) && dps.every((d) => s.bySlot.some(([n]) => n === d)));
}

/** The team slots a save's solves show to have moved (`namesFit`): every solve and pick it filed under
 *  them belongs to another team, the picks too, which carry no names of their own. */
const movedTeams = (solves: [string, Solved][]): Set<string> =>
  new Set(solves.filter(([k, v]) => !namesFit(k, v)).map(([k]) => k.split("|")[0]!));

/** Does a solve made by other code (shipped, localStorage, a stale worker) fit this build: every
 *  pick indexes inside its loadout, every score names this team, and the rows carry exactly the
 *  sequence x rank cross `sequenceLevels()`/`refineLevels()` open now. */
export function solveFits(key: string, solved: Solved, f?: Filters): boolean {
  const team = teamAt(key.split("|")[0]!);
  if (!team) return false;
  // a team the solver dropped (an orSupport()-added one short on ER) is saved empty, and stands as solved
  if (!solved.picks.length && !solved.rows.length) return true;
  const members = team.loadouts.map((l, i) => member(l, team.mdps[i]!));
  f ??= filtersOfKey(key, members);
  if (!picksFit(key, solved.picks) || !solved.rows.every((r) => picksFit(key, r)) || !(solved.hidden ?? []).every((r) => picksFit(key, r))) return false;
  if (!levelsFit(key, solved.picks) || !namesFit(key, solved)) return false;
  // a solve that threw is one row on the cost's own build, whatever the compares open
  if (solved.scores.some((s) => s.error !== undefined)) return true;
  const expected = members.reduce((n, m, i) => {
    const pairs = new Set<string>();
    const weapons = axisOpen(m, f, "weapons") ? eligibleWeapons(m, f) : [solved.picks[i]!.weapon];
    const levels = axisOpen(m, f, "sequences") ? sequenceLevels(m, f) : [solved.picks[i]!.sequence];
    for (const sequence of levels) for (const weapon of [...weapons, ...shownWeapons(m, f, weapons)]) {
      for (const refine of refineLevels(m, f, { ...solved.picks[i]!, weapon, sequence }, weapons.includes(weapon))) pairs.add(`${sequence}.${refine}`);
    }
    if (!axisOpen(m, f, "sequences")) for (const [, refine, sequence] of shownExtraLevels(m, f, solved.picks[i]!.sequence)) pairs.add(`${sequence}.${refine}`);
    return n * pairs.size;
  }, 1);
  const patterns = new Set(solved.rows.map((r) => r.map((p) => `${p.sequence}.${p.refine}`).join(".")));
  return patterns.size === expected;
}

/** Pull in the shipped solves for one filter state, once — every file its keys were written to, and
 *  each file only the first time any state names it. Never overwrites a live solve. Each entry is
 *  checked against the filters its own key was made under, since a shared file carries another
 *  state's keys too (`solveFits` reads them back off the key). */
export async function loadShipped(f: Filters): Promise<void> {
  const sig = filterSignature(f);
  if (!shippedStates || shippedFetched.has(sig)) return;
  shippedFetched.add(sig);
  const entry = shippedStates[sig];
  if (!entry) return;
  for (const file of typeof entry === "string" ? [entry] : entry) {
    if (shippedFiles.has(file)) continue;
    shippedFiles.add(file);
    try {
      const res = await fetch(`./dist/solves/${file}`, { cache: "no-store" });
      if (!res.ok) continue;
      const saved = (await res.json()) as { solves: [string, Solved][]; picks: [string, Pick[]][] };
      const moved = movedTeams(saved.solves);
      for (const [k, v] of saved.solves) if (!bestPicks.has(k) && !moved.has(k.split("|")[0]!) && solveFits(k, v)) { bestPicks.set(k, v); shippedKeys.add(k); restoredSolves = true; }
      for (const [k, v] of saved.picks) if (!picksCache.has(k) && !moved.has(k.split("|")[0]!) && picksFit(k, v) && levelsFit(k, v)) { picksCache.set(k, v); restoredSolves = true; }
    } catch { /* missing or stale — that state solves here */ }
  }
}

export async function loadSolves(): Promise<void> {
  const restore = (saved: DevSave): void => {
    if (saved.stamp !== buildStamp) return;
    // under dev.py, a team is kept only while every member's kit hashes as it did when it was saved
    const kitsSame = (key: string): boolean => !kitStamps || !!teamAt(key.split("|")[0]!)?.loadouts
      .every((l) => saved.kits?.[l.resonator.name] === kitStamps![l.resonator.name]);
    // kit hashes miss a team list that grew around unchanged kits: the solves' names catch that
    const moved = movedTeams(saved.solves);
    for (const [k, v] of saved.solves) {
      // one saved before errored solves were left out is dropped here too
      if (v.scores.some((s) => s.error !== undefined)) continue;
      if (kitsSame(k) && !moved.has(k.split("|")[0]!) && solveFits(k, v)) {
        bestPicks.set(k, v);
        restoredSolves = true;
      }
    }
    for (const [k, v] of saved.picks) if (kitsSame(k) && !moved.has(k.split("|")[0]!) && picksFit(k, v) && levelsFit(k, v)) { picksCache.set(k, v); restoredSolves = true; }
  };
  try {
    const live = await fetch("/__solvestamp", { cache: "no-store" }).catch(() => null);
    if (live?.ok) {
      const dev = (await live.json()) as { global: string; kits: Record<string, string> };
      buildStamp = `dev:${dev.global}`;
      kitStamps = dev.kits;
    } else {
      const idx = await fetch("./dist/solves/index.json", { cache: "no-store" });
      if (!idx.ok) return;
      const meta = (await idx.json()) as { stamp: string; states: Record<string, string | string[]> };
      buildStamp = meta.stamp;
      shippedStates = meta.states;
      await loadShipped(filters);
    }
    const raw = localStorage.getItem(SOLVES_KEY);
    if (raw) restore(JSON.parse(raw) as SolveSave);
  } catch { /* no stamp, no storage, or a stale shape */ }
}

export function saveSolves(): void {
  if (buildStamp === null || !solvesDirty) return;
  solvesDirty = false;
  try {
    const save: DevSave = {
      stamp: buildStamp,
      // a solve that threw is solved again next load: what threw may sit outside every stamp
      solves: [...bestPicks].filter(([k, v]) => !shippedKeys.has(k) && !v.scores.some((s) => s.error !== undefined)),
      picks: [...picksCache],
      ...(kitStamps ? { kits: kitStamps } : {}),
    };
    localStorage.setItem(SOLVES_KEY, JSON.stringify(save));
  } catch { /* over quota — solved again next load */ }
}

/* --------------------------------------------------------------------------- state in the URL */

/** The whole page state lives in the hash as a query string: `mx=true` every Matrix on, `tc=` cost, `cw=`...
 *  compares, `cs=` scoped compares, `r`/`x` + `wr`/`wx`... include/exclude lists, `pin=` the pinned
 *  rows' tags, `t=` the row's
 *  own hex tag (`teamTag()`), `c=` its detail page's chosen figure. Absent params read as defaults, so an old bare `#team=` link still
 *  works and one carrying the Teams box's `ts=` is simply read without it. */
export const hashParams = (): URLSearchParams => new URLSearchParams(location.hash.replace(/^#/, ""));

const COMPARE_PARAM: Record<Axis, string> = { weapons: "cw", echoes: "ce", mainstats: "cm", substats: "cb", sequences: "cq", refines: "cr" };
const SCOPED_PARAM = "cs";
const COST_CODE: Record<TeamCost, string> = {
  s0r0: "r0", s0r1mdps: "r1m", s0r1: "r1",
  s2r1mdps: "s2m", s3r1mdps: "s3m", s6r1mdps: "s6m", s6r1mdps_s2r1: "s6ms2", s6r5mdps: "s6r5m", s6r5: "s6r5",
};

const FILTER_GROUPS: { include: string; exclude: string; map: Map<string, ResonatorFilter> }[] = [
  { include: "r", exclude: "x", map: resonatorFilters },
  { include: "er", exclude: "ex", map: echoFilters },
];
/** A tag in the hash: the resonator's name compact, the rest as it reads ("PhrolovaS2R1",
 *  "PhrolovaS2 Cosmic Ripples R3"). */
const compactTag = (tag: string): string => {
  const owner = tagOwner(tag);
  return owner.replace(/ /g, "") + tag.slice(owner.length).replace(/^ /, "");
};
/** Compact names longest first, for reading a tag's owner back off the front of it. */
const COMPACT_LONGEST = [...RESONATOR_NAME_BY_COMPACT.keys()].sort((a, b) => b.length - a.length);

/** Pull the hash into `filters` and the maps; `true` if anything moved (the caller owes a `refresh()`). */
export function applyHash(): boolean {
  const params = hashParams();
  let changed = false;

  {
    // `mx=true` runs every kit's Matrix. An older link naming resonators there, or carrying `f=x`
    // (the box that once turned it on table-wide), reads the same.
    const legacy = (params.get("f") ?? "").split(",").filter(Boolean);
    const next = params.get("mx") || legacy.includes("x") || legacy.includes("matrix") ? [...MATRIX_RESONATORS] : [];
    const cur = filters.matrix;
    if (next.length !== cur.length || next.some((n) => !cur.includes(n))) { filters.matrix = next; changed = true; }
  }
  const code = params.get("tc");
  const cost = (Object.keys(COST_CODE) as TeamCost[]).find((c) => COST_CODE[c] === code) ?? "s0r1";
  if (filters.cost !== cost) { filters.cost = cost; changed = true; }
  for (const axis of AXES) {
    const next = (params.get(COMPARE_PARAM[axis]) ?? "").split(",").filter(Boolean)
      .map((n) => RESONATOR_NAME_BY_COMPACT.get(n) ?? n);
    const cur = filters[axis];
    if (next.length !== cur.length || next.some((n) => !cur.includes(n))) { filters[axis] = next; changed = true; }
  }
  {
    const next = (params.get(SCOPED_PARAM) ?? "").split(",").filter(Boolean).map((e): ScopedCompare => {
      const [resonator, on, value, axis] = decodeURIComponent(e).split("~") as [string, ScopedCompare["on"], string, ScopedCompare["axis"]];
      return { resonator, on, value, axis };
    });
    // a tag's own show is the tag's, never the link's
    const cur = filters.scoped.filter((s) => !isTagShow(s)).map(scopedKey);
    if (next.length !== cur.length || next.some((s) => !cur.includes(scopedKey(s)))) { filters.scoped = next; changed = true; }
  }
  // a tag travels with its resonator compact on the front (`compactTag`); an older link's level
  // filters (`sr`/`sx`, "Phrolova S2") read as the same
  const resonatorKey = (v: string): string => {
    const compact = COMPACT_LONGEST.find((c) => v.startsWith(c)) ?? v;
    const rest = v.slice(compact.length).trim();
    return `${RESONATOR_NAME_BY_COMPACT.get(compact) ?? compact}${rest ? ` ${rest}` : ""}`;
  };
  // an older link's weapon filters ("Hsin S6 Blooming Jadehaven R5") become that member's tag
  const weaponKey = (v: string): string | null => {
    const owner = tagOwner(v), m = memberNamed(owner);
    const [, seq, name] = /^(?: S(\d))? (.+)$/.exec(v.slice(owner.length)) ?? [];
    const w = m && name ? m.loadout.refinements.flat().find((x) => x.name === name || weaponBase(x) === name) : undefined;
    return m && w ? joinTag(owner, +(seq ?? 0), weaponPart(m, w, filters.cost)) : null;
  };
  const named = (v: string | null, mode: ResonatorFilter, resonators: boolean): [string, ResonatorFilter][] =>
    (v ?? "").split(",").filter(Boolean).map((name) => [resonators ? resonatorKey(name) : name, mode]);
  const legacy = (v: string | null, mode: ResonatorFilter): [string, ResonatorFilter][] =>
    (v ?? "").split(",").filter(Boolean).flatMap((name) => { const tag = weaponKey(name); return tag ? [[tag, mode] as [string, ResonatorFilter]] : []; });
  for (const { include, exclude, map } of FILTER_GROUPS) {
    const resonators = map === resonatorFilters;
    const read = (key: string, old: string): string | null =>
      [params.get(key), resonators ? params.get(old) : null].filter(Boolean).join(",") || null;
    const next = new Map([...named(read(exclude, "sx"), "exclude", resonators), ...named(read(include, "sr"), "include", resonators),
      ...(resonators ? [...legacy(params.get("wx"), "exclude"), ...legacy(params.get("wr"), "include")] : [])]);
    if (next.size !== map.size || [...next].some(([n, m]) => map.get(n) !== m)) {
      map.clear();
      for (const [name, mode] of next) map.set(name, mode);
      changed = true;
    }
  }
  if (changed) syncTagShows();
  {
    // a pin whose key no longer resolves (a roster change) is dropped
    const next = (params.get("pin") ?? "").split(",").filter(Boolean).map(keyOfTag).filter((key) => rowFromKey(key));
    if (next.length !== pinnedRows.size || next.some((key) => !pinnedRows.has(key))) {
      pinnedRows.clear();
      for (const key of next) pinnedRows.add(key);
      changed = true;
    }
  }
  return changed;
}


/** `f` with every gear compare shut — each member's echoes and main stats the solver's own pick. */
export const gearShut = (f: Filters): Filters => ({
  ...f, echoes: [], mainstats: [], scoped: f.scoped.filter((s) => s.axis !== "echoes" && s.axis !== "mainstats"),
});

/** Each member's echo set and main-stat build as the solver picks them for `picks`: its row with every
 *  gear compare shut and every other pick as `picks` has them. Null where that solve isn't to hand. */
function optimalGear(teamKey: string, picks: Pick[], f: Filters = filters): Pick[] | null {
  // a build wearing a Matrix the filters leave off (a Value page link, a code's own flag) reads the
  // solve made with every Matrix on
  const solved = bestPicks.get(bestKey(teamKey, TEAMS[teamKey]!, gearShut(picks.some((p) => p.matrix) ? withMatrix(f) : f)));
  const same = (a: Pick, b: Pick): boolean => a.weapon === b.weapon && a.refine === b.refine && a.sequence === b.sequence
    && a.highSubs === b.highSubs && a.matrix === b.matrix;
  return solved?.rows.find((row) => row.every((p, i) => same(p, picks[i]!))) ?? null;
}

/** `f` with every Matrix on, where it hasn't already. */
const withMatrix = (f: Filters): Filters => (f.matrix.length ? f : { ...f, matrix: [...MATRIX_RESONATORS] });
/** The filters a team code's build is solved under: the page's own, with every Matrix on where the
 *  code carries its Matrix flag. */
export const tagFilters = (tag: string, f: Filters = filters): Filters => (readTeamCode(tag)?.matrix ? withMatrix(f) : f);

/** Every team by its loadouts' ids in slot order. */
const TEAM_BY_LOADOUTS = new Map(ALL_TEAMS.map((t, i): [string, string] => [t.loadouts.map((l) => l.id).join("."), teamKey(i)]));

/** The `t=` tag: a row key as its team code (teamcode.ts), each member's gear named only where it
 *  isn't the solver's own pick for the rest of the build — or always, `full`, for a pin that has to
 *  read back with nothing solved. A key the code can't hold is written out plain; `hashTeam()`
 *  reads both. */
export function teamTag(key: string, full = false): string {
  const team = teamAt(key.split("-")[0] ?? "");
  const picks = picksOfKey(key);
  if (!team || !picks || picks.length !== team.loadouts.length) return key;
  const optimal = full ? null : optimalGear(key.split("-")[0]!, picks);
  try {
    return teamCode(team.loadouts.map((l, i) => {
      const p = picks[i]!, best = optimal?.[i];
      return {
        loadout: l, sequence: p.sequence, weapon: l.refinements[p.weapon]![p.refine]!, highSubs: p.highSubs,
        gear: best && best.echo === p.echo && best.mainstat === p.mainstat ? null : { echo: l.echoLoadouts[p.echo]!, mainstat: l.mainstats[p.mainstat]! },
      };
    }), picks.some((p) => p.matrix));
  } catch {
    return key;
  }
}

/** The hash's team as a row key (`keyOfTag()`). */
export function hashTeam(): string | null {
  // `team=` is the name an older link gave it
  const tag = hashParams().get("t") ?? hashParams().get("team");
  return tag ? keyOfTag(tag) : tag;
}

/** The hash's team where it reads as a row the roster has — an unknown or broken tag as none, so
 *  the next `syncHash()` leaves it out of the URL. */
export const knownTeam = (): string | null => {
  const key = hashTeam();
  return key && rowFromKey(key) ? key : null;
};

/** The team a team code names, where it names one this roster has — what a load waits on solving when
 *  the code leaves gear to the solver and no solve is to hand yet (index.ts's `bootDetail()`). */
export function tagTeam(tag: string): string | null {
  const read = readTeamCode(tag);
  return read ? TEAM_BY_LOADOUTS.get(read.members.map((m) => m.resonator * 10 + m.loadout).join(".")) ?? null : null;
}

/** A team code back to its row key: the gear it names where the loadout offers it, the solver's own
 *  pick for the rest. The value as written for a plain-key link, and for a code naming what the
 *  roster doesn't have, or leaving gear to a solve that isn't to hand. */
export function keyOfTag(tag: string): string {
  const read = readTeamCode(tag);
  const teamKey = tagTeam(tag);
  if (!read || !teamKey) return tag;
  const members = TEAMS[teamKey]!;
  const picks: Pick[] = [];
  for (const [i, m] of read.members.entries()) {
    const l = members[i]!.loadout;
    const weapon = l.refinements.findIndex((ranks) => ranks[0]!.id === m.weapon);
    const refine = weapon < 0 ? -1 : l.refinements[weapon]!.findIndex((w) => w.refinement === m.refinement);
    if (refine < 0) return tag;
    const g = m.gear;
    const sorted = (xs: readonly number[]): string => [...xs].sort((x, y) => x - y).join(",");
    picks.push({
      weapon, refine, sequence: m.sequence, highSubs: m.highSubs, matrix: read.matrix && !!l.resonator.matrix,
      echo: g ? l.echoLoadouts.findIndex((e) => e.mainslot.id === g.mainslot && e.sets.map((x) => x.id).join(",") === g.sets.join(",")) : -1,
      mainstat: g ? l.mainstats.findIndex((b) => sorted(b.slots) === sorted(g.mainstats)) : -1,
    });
  }
  // gear the code leaves out, or names and the loadout doesn't offer, is the solver's own pick
  if (picks.some((p) => p.echo < 0 || p.mainstat < 0)) {
    const optimal = optimalGear(teamKey, picks);
    if (!optimal) return tag;
    picks.forEach((p, i) => {
      if (p.echo >= 0 && p.mainstat >= 0) return;
      p.echo = optimal[i]!.echo;
      p.mainstat = optimal[i]!.mainstat;
    });
  }
  return [teamKey, ...picks.map((p, i) => comboOf(members[i]!.loadout, p).key)].join("-");
}

/** Write the state back into the URL. `replaceState`, so a filter flip never fires `hashchange` and
 *  never buries the page under Back entries — every caller routes for itself. */
export function syncHash(team: string | null = knownTeam()): void {
  const next = hashOf(team);
  if (next === location.hash) return;
  history.replaceState(history.state, "", `${location.pathname}${location.search}${next}`);
}

/** The team page's own team swapped for another under new filters, in place of the entry it stands on. */
export function reopenDetail(team: string): void {
  history.replaceState(history.state, "", `${location.pathname}${location.search}${hashOf(team)}`);
}

/** The Team Cost alone into the URL (`#tc=`, none at s0r1), for a page whose other filters are its
 *  own fixed ones (value.ts). */
export function syncCost(): void {
  const hash = filters.cost === "s0r1" ? "" : `#tc=${COST_CODE[filters.cost]}`;
  if (hash !== location.hash) history.replaceState(history.state, "", `${location.pathname}${location.search}${hash}`);
}

/** Where a page lives with the filters as they stand: the comparison page, or `team`'s own. */
export const pageUrl = (team: string | null): string => `${team ? "./team" : "./"}${hashOf(team)}`;

/** The whole page state as the hash `syncHash()` writes, `team` the detail page open over it. */
function hashOf(team: string | null): string {
  const named = (map: Map<string, ResonatorFilter>, mode: ResonatorFilter): string => [...map]
    // a resonator's spaces are dropped (`ElectroRover`); gear names keep theirs
    .filter(([, m]) => m === mode).map(([name]) => encodeURIComponent(map === resonatorFilters ? compactTag(name) : name)).join(",");
  // the resonator and gear filters first, then the matrix and cost, then the compares
  const parts: string[] = [];
  for (const { include, exclude, map } of FILTER_GROUPS) {
    if (named(map, "include")) parts.push(`${include}=${named(map, "include")}`);
    if (named(map, "exclude")) parts.push(`${exclude}=${named(map, "exclude")}`);
  }
  if (filters.matrix.length) parts.push("mx=true");
  if (filters.cost !== "s0r1") parts.push(`tc=${COST_CODE[filters.cost]}`);
  for (const axis of AXES) {
    if (filters[axis].length) parts.push(`${COMPARE_PARAM[axis]}=${filters[axis].map((n) => encodeURIComponent(n.replace(/ /g, ""))).join(",")}`);
  }
  // a tag's own rank show travels with the tag, not here
  const scoped = filters.scoped.filter((s) => !isTagShow(s));
  if (scoped.length) parts.push(`${SCOPED_PARAM}=${scoped.map((s) => encodeURIComponent(scopedKey(s))).join(",")}`);
  if (team) parts.push(`t=${teamTag(team)}`);
  // last of all, being the longest: a pin names its whole build, so it reads back with nothing solved
  if (pinnedRows.size) parts.push(`pin=${[...pinnedRows].map((key) => teamTag(key, true)).join(",")}`);
  return parts.length ? `#${parts.join("&")}` : "";
}

/** A detail route is valid iff `results` has actually run it. */
export const routeTeam = (): string | null => {
  const key = hashTeam();
  return key && results.has(key) ? key : null;
};
