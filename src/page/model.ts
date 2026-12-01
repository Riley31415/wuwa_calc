/**
 * The page's state, with no DOM in it: the teams, the filter maps, which rows exist under them,
 * the solve/run caches, the solves kept across reloads, and the URL hash the state round-trips
 * through. Everything that draws (table.ts, detail.ts) reads from here; index.ts drives it.
 */
import { Rarity, Stat } from "../engine/def/stats.js";
import { menuStats } from "../engine/state/setup.js";
import { baseSequence } from "../engine/def/gear.js";
import type { Weapon } from "../engine/def/resonator.js";
import { buildReport } from "./report.js";
import type { Report } from "./report.js";
import { member, comboOf, eligibleWeapons, shownRanks, sequenceLevels, grantToOne, scopedKey, axisUsed, weaponBase, echoLabel, echoPicks, defaultFilters, bestKey, axisOpen, filterSignature, loadoutName, compares, costBuild, costRefine, grantHolders, hasBuild, isSignature, standardWeapon, rankValue } from "../solve/solver.js";
import type { Member, Combo, Pick, Filters, Solved, Axis, TeamCost, ScopedCompare } from "../solve/solver.js";
import { runTeamTraced, runFromScore, erRollsFor } from "../solve/teamrun.js";
import type { TeamRun } from "../solve/teamrun.js";
import { teamKey, ALL_TEAMS, PRIMARY_TEAM } from "../resonators/teams.js";

/* ------------------------------------------------------------------------------------ teams */

/** Every team, keyed by its `ALL_TEAMS` slot (`teamKey()`) — what a worker is handed to rebuild it. */
export const TEAMS: Record<string, Member[]> = Object.fromEntries(ALL_TEAMS.map(({ loadouts, mdps }, i) => [
  teamKey(i),
  loadouts.map((l, j) => member(l, mdps[j]!)),
]));

/** The team keys whose support the teams list names outright — the only ones solved until the
 *  supports `orSupport()` adds behind them are opened (`teamWanted()`). */
const PRIMARY_TEAMS = new Set(PRIMARY_TEAM.flatMap((primary, i) => (primary ? [teamKey(i)] : [])));

/** The resonators that may stand in two teams (2 vigor); everyone else has 1. */
export const TWO_VIGOR = new Set(["Shorekeeper", "Mornye", "Suisui", "Lily", "Verina", "Buling", "Baizhi", "Lucielle"]);
/** A member's role on their team, the tier list's three blocks: `mdps` in the team's mdps slot, else
 *  `support` where 2 vigor, else `subdps`. */
export type Role = "mdps" | "subdps" | "support";
export const roleOf = (m: Member): Role => (m.mainDps ? "mdps" : TWO_VIGOR.has(m.name) ? "support" : "subdps");

export type ResonatorFilter = "include" | "exclude";
// no main stats: a roll reaches nobody but its wearer, so it is read off the table, never filtered
export type GearKind = "echo";
/** Every resonator who is mdps on some team — what decides whether picking them widens the pool or
 *  narrows it (see `teamWanted()`). */
const MDPS_NAMES = new Set<string>();
for (const members of Object.values(TEAMS)) for (const m of members) if (m.mainDps) MDPS_NAMES.add(m.name);

/** Spaceless hash forms back to the plain name — the role-tagged forms an older link may carry
 *  (`ElectroRover(mdps)`) land on the same name, since a filter is by resonator now, not by role. */
export const RESONATOR_NAME_BY_COMPACT = new Map<string, string>();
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
      if (w.tier === Rarity.Limited && !SIGNATURE_HUE.has(weaponBase(w))) SIGNATURE_HUE.set(weaponBase(w),
        l.resonator.color);
    }
  }
}
/** A weapon's colour: a signature its resonator's, a 5-star standard (or Rover's) white, a 4-star
 *  (battlepass, concerto) purple — the star read off its base ATK (5-stars 500+). */
export function weaponHue(w: Weapon): string {
  if (w.tier === Rarity.Limited) return SIGNATURE_HUE.get(weaponBase(w)) ?? FALLBACK_HUE;
  const atk = w.decl.stats.find((line) => line[0] === Stat.BaseAtk)?.[1] ?? 0;
  return atk >= 500 ? "#ffffff" : "var(--violet)";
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
        if (axisOpen(m, f, "echoes")) for (const e of echoPicks(m, members)) offered.echo.add(echoLabel(m.loadout,
          m.loadout.echoLoadouts[e]!));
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
        : (l.sequences.length ? l.sequences.length - Math.max(l.minSequence, l.resonator.tier === Rarity.FreeS6 ? 0
          : Math.min(baseSequence(l.resonator), l.sequences.length)) + 1 : 1);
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
export const memberNamed = (name: string): Member | undefined => {
  for (const ms of Object.values(TEAMS)) for (const m of ms) if (m.name === name) return m;
  return undefined;
};
const signatureOf = (m: Member): string | null => (isSignature(m.loadout, 0) ? weaponBase(m.loadout.weapons[0]!)
  : null);
/** A member's weapon as their tag names it: their signature by its rank alone, their standard bare at a
 *  rank the cost hands out, anything else by name and rank (which opens the Weapon column for it). */
export function weaponPart(m: Member, weapon: Weapon, cost: TeamCost = filters.cost): string {
  const l = m.loadout, base = weaponBase(weapon), std = standardWeapon(l);
  if (base === signatureOf(m)) return `R${weapon.refinement}`;
  if (base === weaponBase(l.weapons[std]!) && [true, false].some((h) => l.refinements[std]![costRefine(m, std, cost,
    h)]!.name === weapon.name)) return "";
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
export const costTag = (m: Member): string => buildTag(m, filters.cost, false) ?? buildTag(m, filters.cost, true) ??
  m.name;
/** The weapon a tag's part names, off this member's loadout — the standard at `cost`'s rank for a bare one. */
function tagWeapon(m: Member, part: string, cost: TeamCost): Weapon | undefined {
  const l = m.loadout, all = l.refinements.flat();
  if (!part) {
    const std = standardWeapon(l);
    return l.refinements[std]![costRefine(m, std, cost, false)];
  }
  if (/^R\d$/.test(part)) return signatureOf(m) ? l.refinements[0]!.find((w) => `R${w.refinement}` === part)
    : undefined;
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
  if (shownRanks(m, f).some(([w, r, s]) => s === combo.sequence &&
    m.loadout.refinements[w]?.[r]?.name === combo.weapon.name)) return true;
  const t = parseTag(tag);
  const all = [...resonatorFilters].every(([key, mode]) => mode !== "include" || tagOwner(key) !== m.name ||
    tiers.includes(key));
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
    for (const ms of Object.values(TEAMS)) for (const m of ms) if (m.name === name) for (const n of memberLevels(m,
      f)) out.add(n);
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
    if (mode !== "include" || !t.part || !m || [true, false].some((h) => buildTag(m, filters.cost, h) === tag))
      continue;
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

/** The pool as each added mdps answers for it: the others added, and how many of them the best
 *  team *they are mdps on* manages to hold at once. Memoised on the pool itself, since it reads the
 *  whole roster and the pool changes far more rarely than this is asked.
 *
 *  A team where they are subdps or support is not one of theirs, so it never raises their need: two
 *  mdps where one plays subdps behind the other (Suoming behind Hsin) would otherwise each read the
 *  shared team as "my own teams can hold the other", and the one who is only subdps there would lose
 *  every team of their own that hasn't got the other on it. They still get an entry from such a
 *  team — they answer for every team fielding them, mdps or not — it just stays at 0.
 *
 *  The exception is a team the pool fills outright with exactly one support in it: naming that
 *  support beside the mdps and subdps picks who fills the slot, so each of the three needs both of
 *  the others from then on — whatever their role — and the trio shows that team, not every support
 *  standing in beside the pair or every team any pair of them appears on. With two supports in it
 *  neither pins a slot, so the trio still shows every combo. */
let poolAdded: string[] = [];
let poolNeeds = new Map<string, number>();
/** The added names who share no team with anyone else added, where one of them is its mdps:
 *  each opens every team fielding them. */
let poolAlone = new Set<string>();
let poolKey: string | null = null;
function mdpsNeeds(): Map<string, number> {
  const added = [...new Set([...resonatorFilters].filter(([, mode]) => mode === "include")
    .map(([key]) => tagOwner(key)))];
  const key = added.join("\0");
  if (key === poolKey) return poolNeeds;
  [poolKey, poolAdded, poolNeeds] = [key, added, new Map()];
  poolAlone = new Set(added);
  for (const ms of Object.values(TEAMS)) {
    const here = added.filter((o) => ms.some((x) => x.name === o));
    // added names share a team only where one of them is its mdps: its subdps and support are no pair
    if (here.length > 1 && ms.some((x) => roleOf(x) === "mdps" && here.includes(x.name)))
      for (const o of here) poolAlone.delete(o);
    // a team every one of whose slots is added: it counts for each of the three, not just its mdps
    const whole = ms.every((x) => added.includes(x.name));
    // naming the one support of a whole team picks that slot's support: the trio alone
    const exact = whole && ms.filter((x) => roleOf(x) === "support").length === 1;
    for (const m of ms) {
      if (!MDPS_NAMES.has(m.name) || !added.includes(m.name)) continue;
      const held = roleOf(m) === "mdps" || whole ? added.filter((o) => o !== m.name && ms.some((x) => x.name === o))
        .length : 0;
      // otherwise at least one partner, never all of them: an mdps shows beside any one of the others
      poolNeeds.set(m.name, Math.max(poolNeeds.get(m.name) ?? 0, exact ? held : Math.min(1, held)));
    }
  }
  return poolNeeds;
}

/**
 * Which teams the resonator pool opens, by role on each team: `mdps` (its mdps slot), `support`
 * (2 vigor) and `subdps` (anyone else — see `roleOf()`). Each added resonator who is mdps somewhere
 * (`MDPS_NAMES`) brings in the teams they are mdps on, and answers for them by how well the pool can
 * be satisfied on such a team at all, which is the count their best one manages (a team where they
 * are subdps or support is its own mdps's, and asks nothing of them):
 *
 * - can their best team field one or more of the others added? then their teams fielding at least
 *   one — any one, so naming two partners shows the mdps beside either or both;
 * - none? then all of their teams stand, so a second mdps added alongside the first never costs
 *   the first any rows.
 *
 * A team where they are *not* mdps is not theirs to bring in on its own once somebody else is added
 * beside them: it stands only while it pairs them with another name in the pool. Qiuyuan and Iuno
 * together are Qiuyuan's own teams holding Iuno and every team Iuno is mdps on — not the Jiyan and
 * Jingran teams Iuno is only subdps on, which say nothing about the two of them. With a single
 * name in the pool there is nobody to pair with and the rule would empty the table, so there it
 * still reads as "every team fielding them" — adding Phrolova alone reaches the Xuanling teams.
 *
 * Their sets are ORed, and anyone hidden strikes out every team they appear on. With no mdps added
 * there is nothing to lead the narrowing, so it falls back to the whole roster narrowed by everyone
 * added: a lone subdps or support reads as "every team fielding them". And anyone added who shares
 * no team with any other name added reads the same, mdps or not — Sanhua beside Hsin, who never
 * play together, still brings in every Sanhua team.
 */
export function teamWanted(key: string, members: Member[]): boolean {
  const has = (name: string): boolean => members.some((m) => m.name === name);
  // the bench behind one pairing: its mdps and subdps both named, and every support who can stand
  // in beside them is solved. Short of that only the team the list names is, so the supports
  // `orSupport()` adds cost nothing to leave out — except when the name added is a support
  // themselves, which asks about them rather than about the pairing, and every team they stand in on
  // has to answer for them
  if (!PRIMARY_TEAMS.has(key) && !members.some((m) => roleOf(m) === "support" && included(m.name)) &&
    !members.every((m) => roleOf(m) === "support" || included(m.name))) return false;
  // a tag strikes out a team only where it rules out every build that member can run there: both
  // their cost builds hidden with nothing compared, or no include of theirs at a level they reach
  for (const m of members) {
    const keys = [...resonatorFilters].filter(([key]) => tagOwner(key) === m.name);
    if (!keys.length) continue;
    const open = axisOpen(m, filters, "sequences") || axisOpen(m, filters, "weapons") || axisUsed(m, filters,
      "refines") || shownRanks(m, filters).length > 0;
    const builds = [true, false].map((h) => buildTag(m, filters.cost, h)).filter((t): t is string => t !== null);
    if (!open && builds.length && builds.every((t) => resonatorFilters.get(t) === "exclude")) return false;
    const levels = memberLevels(m);
    if (!filters.sequences.includes(m.name) && keys.some(([, mode]) => mode === "include") &&
      !keys.some(([key, mode]) => mode === "include" && levels.includes(parseTag(key).sequence))) return false;
  }
  const needs = mdpsNeeds();
  if (poolAdded.length > 1 && poolAdded.some((o) => poolAlone.has(o) && has(o))) return true;
  if (!needs.size) return poolAdded.every(has);
  for (const m of members) {
    const need = needs.get(m.name);
    if (need === undefined) continue;
    const others = poolAdded.filter((o) => o !== m.name && has(o)).length;
    // where they are subdps or support, the team has to pair them with somebody else added
    const wants = roleOf(m) === "mdps" || poolAdded.length < 2 ? need : Math.max(need, 1);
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
export const solvedRows = (teamKey: string, f: Filters = filters): TeamRow[] => expandTeam(teamKey, TEAMS[teamKey]!,
  true, f);

/** Ways one axis can be filled across a team under its option filters. `null` = a closed box (one
 *  unknown pick). Excludes are exact per member; includes are counted by inclusion-exclusion;
 *  both are dropped (overcounting, the safe way) wherever a name can't be tested. */
function axisWays(lists: (string[] | null)[], map: Map<string, ResonatorFilter>, cap = Infinity,
    tagged = false): number {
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
    picks.push({ weapon: +p[1]!, echo: +p[2]!, mainstat: +p[3]!, sequence: +p[4]!, refine: +p[5]!, matrix: !!p[6],
      highSubs: !!p[7] });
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
    if (!l.refinements[pick.weapon]?.[pick.refine] || !echoPicks(members[i]!, members).includes(pick.echo) ||
      !l.mainstats[pick.mainstat] || !l.fits(pick.echo, pick.mainstat) || (pick.matrix && !l.resonator.matrix) ||
      pick.sequence < l.minSequence) return null;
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
 *  for (gauges.ts's `erWindow`, null where none asks any), the kit's own minimum, the constant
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
    const constant = menuStats(m.loadout.pieces(combo.weapon, combo.echo, combo.mainstat, combo.sequence,
      combo.matrix !== null, combo.highSubs, erOf[idx]!))
      .reduce((n, e) => n + (e.stat === Stat.ER ? e.value : 0), 0);
    const slot = run.state!.slots[idx]!;
    const worst = m.loadout.resonator.maxEnergy ? slot.erWorst : 0;
    // the requirement only rises spend to spend, so the first to reach its last value set it
    const parts = worst > 0 ? slot.erParts[slot.erWants.indexOf(worst)] : undefined;
    const gen = parts ? {
      hit: parts.hit, flat: parts.flat, spend: parts.spend,
      shared: run.state!.slots.filter((s) => s !== slot).map((s): [string, number] => [s.name, parts.got[s.index] ??
        0]),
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

