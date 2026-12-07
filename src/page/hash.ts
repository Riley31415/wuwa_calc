/** The URL hash: filters, pins and the open team, read and written. */
import { AXES, scopedKey, weaponBase, bestKey, comboOf, rankShown } from "../solve/solver.js";
import type { Pick, Axis, TeamCost, ScopedCompare, Filters } from "../solve/solver.js";
import { ALL_TEAMS, teamKey, teamAt } from "../resonators/teams.js";
import { resonatorFilters, echoFilters, buildFilters, tagOwner, RESONATOR_NAME_BY_COMPACT, MATRIX_RESONATORS, filters, memberNamed, joinTag, weaponPart, splitTag, rankTag, rankOfTag, rowFromKey, pinnedRows, bestPicks, TEAMS, picksOfKey, results } from "./model.js";
import type { ResonatorFilter } from "./model.js";
import { readTeamCode, teamCode } from "./teamcode.js";
import { teamMode, setTeamMode } from "./options.js";

/* --------------------------------------------------------------------------- state in the URL */
/** The whole page state lives in the hash as a query string: `mx=true` every Matrix on, `dps=true` DPS over
 *  DPR, `tc=` cost, `cw=`... compares, `c=` scoped compares, `m`/`r` mdps/other includes, `xm`/`xr` excludes,
 *  `er`/`ex` echo filters, `pin=` the pinned rows' tags, `t=` the row's own hex tag (`teamTag()`).
 *  Absent params read as defaults, so an old bare `#team=` link still works and one carrying the Teams box's
 *  `ts=` is simply read without it. */
export const hashParams = (): URLSearchParams => new URLSearchParams(location.hash.replace(/^#/, ""));
const COMPARE_PARAM: Record<Axis, string> = { weapons: "cw", echoes: "ce", mainstats: "cm", substats: "cb",
  sequences: "cq", refines: "cr" };
const SCOPED_PARAM = "c";
const MDPS_PARAM = "m";
const COST_CODE: Record<TeamCost, string> = {
  s0r0: "r0", s0r1mdps: "r1m", s0r1: "r1",
  s2r1mdps: "s2m", s3r1mdps: "s3m", s6r1mdps: "s6m", s6r1mdps_s2r1: "s6ms2", s6r5mdps: "s6r5m", s6r5: "s6r5",
};
/** Resonator tags by role and mode: the param names the role, so a tag carries no role of its own. */
const TAG_PARAMS: [string, ResonatorFilter, boolean][] = [[MDPS_PARAM, "include", true], ["r", "include", false],
  ["xm", "exclude", true], ["xr", "exclude", false]];
const ECHO_INCLUDE = "er", ECHO_EXCLUDE = "ex", BUILD_EXCLUDE = "xb";
/** A tag in the hash: the resonator's name compact, the rest as it reads, its role left to the param
 *  (`TAG_PARAMS`): "PhrolovaS2R1", "PhrolovaS2 Cosmic Ripples R3". */
const compactTag = (tag: string): string => {
  const owner = tagOwner(tag), main = tag.endsWith(" (main)");
  return owner.replace(/ /g, "") + tag.slice(owner.length, main ? -" (main)".length : undefined).replace(/^ /, "");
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
  // `dps=true` reads and ranks every team by DPS rather than DPR
  const mode = params.get("dps") ? "dps" : "dpr";
  if (teamMode !== mode) { setTeamMode(mode); changed = true; }
  const code = params.get("tc");
  const cost = (Object.keys(COST_CODE) as TeamCost[]).find((c) => COST_CODE[c] === code) ?? "s0r1";
  if (filters.cost !== cost) { filters.cost = cost; changed = true; }
  for (const axis of AXES) {
    const next = (params.get(COMPARE_PARAM[axis]) ?? "").split(",").filter(Boolean)
      .map((n) => RESONATOR_NAME_BY_COMPACT.get(n) ?? n);
    const cur = filters[axis];
    if (next.length !== cur.length || next.some((n) => !cur.includes(n))) { filters[axis] = next; changed = true; }
  }
  // a tag travels with its resonator compact on the front (`compactTag`); an older link's level filters
  // (`sr`/`sx`, "Phrolova S2"), its "mdpsPhrolova" and its `Phrolova(mdps)` read as the same
  const resonatorKey = (v: string): string => {
    const old = v.startsWith("mdps"), body = old ? v.slice("mdps".length) : v;
    const compact = COMPACT_LONGEST.find((c) => body.startsWith(c)) ?? body;
    const rest = body.slice(compact.length).replace(/ ?\(mdps\)$/, "").trim(), main = old || body.endsWith("(mdps)");
    return `${RESONATOR_NAME_BY_COMPACT.get(compact) ?? compact}${rest ? ` ${rest}` : ""}${main ? " (main)" : ""}`;
  };
  // an older link's weapon filters ("Hsin S6 Blooming Jadehaven R5") become that member's tag
  const weaponKey = (v: string): string | null => {
    const owner = tagOwner(v), m = memberNamed(owner);
    const [, seq, name] = /^(?: S(\d))? (.+)$/.exec(v.slice(owner.length)) ?? [];
    const w = m && name ? m.loadout.refinements.flat().find((x) => x.name === name || weaponBase(x) === name)
      : undefined;
    return m && w ? joinTag(owner, +(seq ?? 0), weaponPart(m, w, filters.cost), m.mainDps) : null;
  };
  const legacy = (v: string | null, mode: ResonatorFilter): [string, ResonatorFilter][] => (v ?? "").split(",")
      .filter(Boolean).flatMap((name) => {
    const tag = weaponKey(name);
    return tag ? [[tag, mode] as [string, ResonatorFilter]] : [];
  });
  // each role's chips with no "mdps" on the front (`TAG_PARAMS`); an older link's `r`/`x` (the mdps role's with it)
  // and `sr`/`sx` read through the same
  const tags = (key: string, mode: ResonatorFilter, mdps = false): [string, ResonatorFilter][] => (params.get(key)
    ?? "").split(",").filter(Boolean).map((v) => {
    const tag = resonatorKey(v);
    return [mdps && !tag.endsWith(" (main)") ? `${tag} (main)` : tag, mode];
  });
  const sync = (map: Map<string, ResonatorFilter>, next: Map<string, ResonatorFilter>): void => {
    if (next.size === map.size && [...next].every(([n, m]) => map.get(n) === m)) return;
    map.clear();
    for (const [name, mode] of next) map.set(name, mode);
    changed = true;
  };
  // an older link's tag naming a build is its resonator chip, and a cost chip where that build isn't the cost's own
  const shows: ScopedCompare[] = [];
  {
    const next = new Map<string, ResonatorFilter>();
    for (const [tag, mode] of [...tags("x", "exclude"), ...tags("sx", "exclude"), ...legacy(params.get("wx"),
      "exclude"), ...TAG_PARAMS.flatMap(([key, mode, mdps]) => tags(key, mode, mdps)), ...tags("sr", "include"),
    ...legacy(params.get("wr"), "include")]) {
      const { who, show } = splitTag(tag);
      next.set(who, mode);
      if (show && mode === "include") shows.push(show);
    }
    sync(resonatorFilters, next);
  }
  // a cost chip reads as its tag with the resonator compact ("LucielleS2R1")
  const costChip = (text: string): ScopedCompare => {
    const tag = resonatorKey(text), owner = tagOwner(tag);
    return { resonator: owner, on: "rank", value: rankOfTag(owner, tag.slice(owner.length).trim()), axis: "refines" };
  };
  sync(buildFilters, new Map((params.get(BUILD_EXCLUDE) ?? "").split(",").filter(Boolean)
    .map((e): [string, ResonatorFilter] => [scopedKey(costChip(decodeURIComponent(e))), "exclude"])));
  {
    // a shown cost chip as its tag (`costChip`), a compare as its `scopedKey`
    const next = [...shows, ...[SCOPED_PARAM, "cs"].flatMap((key) => (params.get(key) ?? "").split(","))
      .filter(Boolean).map((e): ScopedCompare => {
        const text = decodeURIComponent(e);
        if (!text.includes("~")) return costChip(text);
        const [resonator, on, value, axis] = text.split("~") as [string, ScopedCompare["on"], string,
          ScopedCompare["axis"]];
        return { resonator, on, value, axis };
      })].filter((s, i, all) => all.findIndex((x) => scopedKey(x) === scopedKey(s)) === i);
    const cur = filters.scoped.map(scopedKey);
    if (next.length !== cur.length || next.some((s) => !cur.includes(scopedKey(s)))) {
      filters.scoped = next;
      changed = true;
    }
  }
  sync(echoFilters, new Map([...(params.get(ECHO_EXCLUDE) ?? "").split(",").filter(Boolean)
    .map((n): [string, ResonatorFilter] => [n, "exclude"]), ...(params.get(ECHO_INCLUDE) ?? "").split(",")
    .filter(Boolean).map((n): [string, ResonatorFilter] => [n, "include"])]));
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
  const solved = bestPicks.get(bestKey(teamKey, TEAMS[teamKey]!, gearShut(picks.some((p) => p.matrix) ? withMatrix(f)
    : f)));
  const same = (a: Pick, b: Pick): boolean => a.weapon === b.weapon && a.refine === b.refine &&
    a.sequence === b.sequence
    && a.highSubs === b.highSubs && a.matrix === b.matrix;
  return solved?.rows.find((row) => row.every((p, i) => same(p, picks[i]!))) ?? null;
}
/** `f` with every Matrix on, where it hasn't already. */
const withMatrix = (f: Filters): Filters => (f.matrix.length ? f : { ...f, matrix: [...MATRIX_RESONATORS] });
/** The filters a team code's build is solved under: the page's own, with every Matrix on where the
 *  code carries its Matrix flag. */
export const tagFilters = (tag: string, f: Filters = filters): Filters => (readTeamCode(tag)?.matrix ? withMatrix(f)
  : f);
/** Every team by its loadouts' ids in slot order. */
const TEAM_BY_LOADOUTS = new Map(ALL_TEAMS.map((t, i): [string, string] => [t.loadouts.map((l) => l.id).join("."),
  teamKey(i)]));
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
        gear: best && best.echo === p.echo && best.mainstat === p.mainstat ? null : { echo: l.echoLoadouts[p.echo]!,
          mainstat: l.mainstats[p.mainstat]! },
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
 *  the code leaves gear to the solver and no solve is to hand yet (team.ts's `bootDetail()`). */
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
      echo: g ? l.echoLoadouts.findIndex((e) => e.mainslot.id === g.mainslot && e.sets.map((x) => x.id)
        .join(",") === g.sets.join(",")) : -1,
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
 *  never buries the page under Back entries — every caller routes for itself. The nav's page links follow. */
export function syncHash(team: string | null = knownTeam()): void {
  const next = hashOf(team);
  if (next !== location.hash) history.replaceState(history.state, "", `${location.pathname}${location.search}${next}`);
  linkPages();
}
/** The nav's links to the other pages carry the whole state as it stands (`hashOf`), so every filter and
 *  setting holds from one page to the next. */
function linkPages(): void {
  const state = hashOf(null);
  for (const a of document.querySelectorAll<HTMLAnchorElement>(".pagetoggle a[href]")) {
    a.setAttribute("href", a.getAttribute("href")!.replace(/#.*$/, "") + state);
  }
}
/** The team page's own team swapped for another under new filters, in place of the entry it stands on. */
export function reopenDetail(team: string): void {
  history.replaceState(history.state, "", `${location.pathname}${location.search}${hashOf(team)}`);
}
/** The comparison page showing the teams of `tag` alone (a member's tag, "Phrolova S2R1", or a bare name), at the
 *  Team Cost and Matrix as they stand: every other filter, compare and pin dropped. */
export function resonatorUrl(tag: string): string {
  const { who, show } = splitTag(tag);
  const parts = [`${who.endsWith(" (main)") ? MDPS_PARAM : "r"}=${encodeURIComponent(compactTag(who))}`];
  if (filters.matrix.length) parts.push("mx=true");
  if (teamMode === "dps") parts.push("dps=true");
  if (filters.cost !== "s0r1") parts.push(`tc=${COST_CODE[filters.cost]}`);
  if (show) parts.push(`${SCOPED_PARAM}=${encodeURIComponent(scopedText(show))}`);
  return `./#${parts.join("&")}`;
}
/** A scoped entry as the link writes it: a cost chip as its compact tag ("DeniaS2R1"), a compare as its key. */
const scopedText = (s: ScopedCompare): string => (s.on === "rank" ? compactTag(rankTag(s.resonator, s.value))
  : scopedKey(s));
/** Where a page lives with the filters as they stand: the comparison page, or `team`'s own. */
export const pageUrl = (team: string | null): string => `${team ? "./team" : "./"}${hashOf(team)}`;
/** The whole page state as the hash `syncHash()` writes, `team` the detail page open over it. */
function hashOf(team: string | null): string {
  // the resonator and gear filters first, then the matrix and cost, then the compares
  const parts: string[] = [];
  // a resonator's spaces are dropped (`ElectroRover`), the role is the param's; gear names keep theirs
  for (const [key, mode, mdps] of TAG_PARAMS) {
    const named = [...resonatorFilters].filter(([t, m]) => m === mode && t.endsWith(" (main)") === mdps)
      .map(([t]) => encodeURIComponent(compactTag(t)));
    if (named.length) parts.push(`${key}=${named.join(",")}`);
  }
  for (const [key, mode] of [[ECHO_INCLUDE, "include"], [ECHO_EXCLUDE, "exclude"]] as const) {
    const named = [...echoFilters].filter(([, m]) => m === mode).map(([n]) => encodeURIComponent(n));
    if (named.length) parts.push(`${key}=${named.join(",")}`);
  }
  if (buildFilters.size) parts.push(`${BUILD_EXCLUDE}=${[...buildFilters.keys()].map((key) => {
    const [resonator, on, value, axis] = key.split("~") as [string, ScopedCompare["on"], string, ScopedCompare["axis"]];
    return encodeURIComponent(scopedText({ resonator, on, value, axis }));
  }).join(",")}`);
  if (filters.matrix.length) parts.push("mx=true");
  if (teamMode === "dps") parts.push("dps=true");
  if (filters.cost !== "s0r1") parts.push(`tc=${COST_CODE[filters.cost]}`);
  for (const axis of AXES) {
    if (filters[axis].length) parts.push(
      `${COMPARE_PARAM[axis]}=${filters[axis].map((n) => encodeURIComponent(n.replace(/ /g, ""))).join(",")}`);
  }
  if (filters.scoped.length) parts.push(`${SCOPED_PARAM}=${filters.scoped.map((s) => encodeURIComponent(scopedText(s)))
    .join(",")}`);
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
