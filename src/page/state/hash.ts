import { AXES, scopedKey, weaponBase, bestKey, comboOf } from "../../solve/solver.js";
import type { Pick, Axis, TeamCost, ScopedCompare, Filters } from "../../solve/solver.js";
import { ALL_TEAMS, teamKey, teamAt } from "../../resonators/teams.js";
import { resonatorFilters, echoFilters, buildFilters, tagOwner, RESONATOR_NAME_BY_COMPACT, MATRIX_RESONATORS, filters, memberNamed, joinTag, weaponPart, splitTag, rankTag, rankOfTag, rowFromKey, pinnedRows, bestPicks, TEAMS, picksOfKey, results } from "../model.js";
import type { ResonatorFilter } from "../model.js";
import { readTeamCode, teamCode } from "./teamcode.js";
import { teamMode, setTeamMode } from "../ui/options.js";

export const hashParams = (): URLSearchParams => new URLSearchParams(location.hash.replace(/^#/, ""));
const COMPARE_PARAM: Record<Axis, string> = { weapons: "cw", echoes: "ce", mainstats: "cm", substats: "cb",
  sequences: "cq", refines: "cr" };
const SCOPED_PARAM = "c";
const MDPS_PARAM = "m";
const COST_CODE: Record<TeamCost, string> = {
  s0r0: "r0", s0r1mdps: "r1m", s0r1: "r1",
  s2r1mdps: "s2m", s3r1mdps: "s3m", s6r1mdps: "s6m", s6r1mdps_s2r1: "s6ms2", s6r5mdps: "s6r5m", s6r5: "s6r5",
};
const TAG_PARAMS: [string, ResonatorFilter, boolean][] = [[MDPS_PARAM, "include", true], ["r", "include", false],
  ["xm", "exclude", true], ["xr", "exclude", false]];
const ECHO_INCLUDE = "er", ECHO_EXCLUDE = "ex", BUILD_EXCLUDE = "xb";
const compactTag = (tag: string): string => {
  const owner = tagOwner(tag), main = tag.endsWith(" (main)");
  return owner.replace(/ /g, "") + tag.slice(owner.length, main ? -" (main)".length : undefined).replace(/^ /, "");
};
const COMPACT_LONGEST = [...RESONATOR_NAME_BY_COMPACT.keys()].sort((a, b) => b.length - a.length);
export function applyHash(): boolean {
  const params = hashParams();
  let changed = false;

  {
    const legacy = (params.get("f") ?? "").split(",").filter(Boolean);
    const next = params.get("mx") || legacy.includes("x") || legacy.includes("matrix") ? [...MATRIX_RESONATORS] : [];
    const cur = filters.matrix;
    if (next.length !== cur.length || next.some((n) => !cur.includes(n))) { filters.matrix = next; changed = true; }
  }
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
  const resonatorKey = (v: string): string => {
    const old = v.startsWith("mdps"), body = old ? v.slice("mdps".length) : v;
    const compact = COMPACT_LONGEST.find((c) => body.startsWith(c)) ?? body;
    const rest = body.slice(compact.length).replace(/ ?\(mdps\)$/, "").trim(), main = old || body.endsWith("(mdps)");
    return `${RESONATOR_NAME_BY_COMPACT.get(compact) ?? compact}${rest ? ` ${rest}` : ""}${main ? " (main)" : ""}`;
  };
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
  const costChip = (text: string): ScopedCompare => {
    const tag = resonatorKey(text), owner = tagOwner(tag);
    return { resonator: owner, on: "rank", value: rankOfTag(owner, tag.slice(owner.length).trim()), axis: "refines" };
  };
  sync(buildFilters, new Map((params.get(BUILD_EXCLUDE) ?? "").split(",").filter(Boolean)
    .map((e): [string, ResonatorFilter] => [scopedKey(costChip(decodeURIComponent(e))), "exclude"])));
  {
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
    const next = (params.get("pin") ?? "").split(",").filter(Boolean).map(keyOfTag).filter((key) => rowFromKey(key));
    if (next.length !== pinnedRows.size || next.some((key) => !pinnedRows.has(key))) {
      pinnedRows.clear();
      for (const key of next) pinnedRows.add(key);
      changed = true;
    }
  }
  return changed;
}
export const gearShut = (f: Filters): Filters => ({
  ...f, echoes: [], mainstats: [], scoped: f.scoped.filter((s) => s.axis !== "echoes" && s.axis !== "mainstats"),
});
function optimalGear(teamKey: string, picks: Pick[], f: Filters = filters): Pick[] | null {
  const solved = bestPicks.get(bestKey(teamKey, TEAMS[teamKey]!, gearShut(picks.some((p) => p.matrix) ? withMatrix(f)
    : f)));
  const same = (a: Pick, b: Pick): boolean => a.weapon === b.weapon && a.refine === b.refine &&
    a.sequence === b.sequence
    && a.highSubs === b.highSubs && a.matrix === b.matrix;
  return solved?.rows.find((row) => row.every((p, i) => same(p, picks[i]!))) ?? null;
}
const withMatrix = (f: Filters): Filters => (f.matrix.length ? f : { ...f, matrix: [...MATRIX_RESONATORS] });
export const tagFilters = (tag: string, f: Filters = filters): Filters => (readTeamCode(tag)?.matrix ? withMatrix(f)
  : f);
const TEAM_BY_LOADOUTS = new Map(ALL_TEAMS.map((t, i): [string, string] => [t.loadouts.map((l) => l.id).join("."),
  teamKey(i)]));
const RETIRED = new Map(ALL_TEAMS.flatMap((t) => t.loadouts).flatMap((l) => l.retired.map((id) => [id, l.id])));
const currentId = (id: number): number => RETIRED.get(id) ?? id;
function teamTag(key: string, full = false): string {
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
    }), picks.some((p) => p.matrix), picks.every((p, i) => p.rotation === optimal?.[i]!.rotation) ? null
      : picks.map((p) => p.rotation));
  } catch {
    return key;
  }
}
export function hashTeam(): string | null {
  const tag = hashParams().get("t") ?? hashParams().get("team");
  return tag ? keyOfTag(tag) : tag;
}
const knownTeam = (): string | null => {
  const key = hashTeam();
  return key && rowFromKey(key) ? key : null;
};
export function tagTeam(tag: string): string | null {
  const read = readTeamCode(tag);
  if (!read) return null;
  return TEAM_BY_LOADOUTS.get(read.members.map((m) => currentId(m.resonator * 10 + m.loadout)).join(".")) ?? null;
}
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
      rotation: read.rotations?.[i] ?? -1,
    });
  }
  const ungeared = picks.some((p) => p.echo < 0 || p.mainstat < 0);
  if (ungeared || !read.rotations) {
    const optimal = optimalGear(teamKey, picks);
    if (!optimal && ungeared) return tag;
    picks.forEach((p, i) => {
      if (p.rotation < 0) p.rotation = optimal?.[i]!.rotation ?? 0;
      if (!optimal || p.echo >= 0 && p.mainstat >= 0) return;
      p.echo = optimal[i]!.echo;
      p.mainstat = optimal[i]!.mainstat;
    });
  }
  return [teamKey, ...picks.map((p, i) => comboOf(members[i]!.loadout, p).key)].join("-");
}
export function syncHash(team: string | null = knownTeam()): void {
  const next = hashOf(team);
  if (next !== location.hash) history.replaceState(history.state, "", `${location.pathname}${location.search}${next}`);
  linkPages();
}
function linkPages(): void {
  const state = hashOf(null);
  for (const a of document.querySelectorAll<HTMLAnchorElement>(".pagetoggle a[href]")) {
    a.setAttribute("href", a.getAttribute("href")!.replace(/#.*$/, "") + state);
  }
}
export function reopenDetail(team: string): void {
  history.replaceState(history.state, "", `${location.pathname}${location.search}${hashOf(team)}`);
}
export function resonatorUrl(...tags: string[]): string {
  const split = tags.map(splitTag), shows = split.flatMap(({ show }) => show ?? []);
  const parts = split.map(({ who }) =>
    `${who.endsWith(" (main)") ? MDPS_PARAM : "r"}=${encodeURIComponent(compactTag(who))}`);
  if (filters.matrix.length) parts.push("mx=true");
  if (teamMode === "dps") parts.push("dps=true");
  if (filters.cost !== "s0r1") parts.push(`tc=${COST_CODE[filters.cost]}`);
  if (shows.length) parts.push(`${SCOPED_PARAM}=${shows.map((s) => encodeURIComponent(scopedText(s))).join(",")}`);
  return `./#${parts.join("&")}`;
}
const scopedText = (s: ScopedCompare): string => (s.on === "rank" ? compactTag(rankTag(s.resonator, s.value))
  : scopedKey(s));
export const pageUrl = (team: string | null): string => `${team ? "./team" : "./"}${hashOf(team)}`;
function hashOf(team: string | null): string {
  const parts: string[] = [];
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
  if (pinnedRows.size) parts.push(`pin=${[...pinnedRows].map((key) => teamTag(key, true)).join(",")}`);
  return parts.length ? `#${parts.join("&")}` : "";
}
export const routeTeam = (): string | null => {
  const key = hashTeam();
  return key && results.has(key) ? key : null;
};
