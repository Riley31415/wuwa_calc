/** The comparison table: its markup, the windowed rows, ranks and hue. */
import { Rarity } from "../../engine/def/stats.js";
import { axisUsed, compares, echoLabel, axisOpen, shownRanks, weaponBase, sequenceLevels, echoLines, costRefine } from "../../solve/solver.js";
import type { Combo, Member } from "../../solve/solver.js";
import type { TeamRun } from "../../solve/teamrun.js";
import { BANNERS, memberOfId, rolesOfId } from "../ui/banners.js";
import { fmt } from "../display.js";
import { esc, CLICK, deferredPop, rect } from "../ui/dom.js";
import { comparisonFilters } from "./filterbar.js";
import { iconOf, loadoutIcon, ICON_SLOT } from "../ui/icons.js";
import { pinnedRows, results, filters, weaponPart, sequenceTag, refineTag, memberLabel, weaponHue, resonatorFilters, included, memberBare, signatureOf } from "../model.js";
import type { OptionKind, TeamRow } from "../model.js";
import { subsLabel } from "../ui/popovers.js";
import { teamMode } from "../ui/options.js";
import { app, withRowCap } from "./tableactions.js";

/* ------------------------------------------------------------------------------ the table */
const PIN_MARK = `<svg class="pinmark" viewBox="0 0 24 24" aria-hidden="true"><path d="M16 9V4h1a1 1 0 0 0 0-2H7a1 1 0 `
  + `0 0 0 2h1v5a3 3 0 0 1-3 3v2h5.97v7l1 1 1-1v-7H19v-2a3 3 0 0 1-3-3z"/></svg>`;
/** The row's Pin toggle: lit while the row is pinned (`pinnedRows`). */
const pinCell = (key: string): string => {
  const on = pinnedRows.has(key);
  return `<div class="c pin${on ? " on" : ""}" data-pin="${esc(key)}"`
    + ` title="${CLICK} to ${on ? "unpin this row" : "pin this row, shown whatever the other "
      + "filters say"}">${PIN_MARK}</div>`;
};
/** A gear pick cell; `data-kind`/`data-value` are what the click handlers filter on. Empty when
 *  the axis is open at this position but not for this member. */
function optionCell(kind: OptionKind | "weapon", value: string, color: string, lines: string[] = [value],
    resonator = "", icons: string[] = [], ink = ""): string {
  // the wash is the member's; a weapon's text reads in its own colour (`weaponHue`)
  const style = ink ? `--mem:${color};--wpn:${ink}` : `--mem:${color}`;
  if (!value) return `<div class="c option" style="${style}"></div>`;
  return `<div class="c option" `
    + `data-kind="${kind}" data-value="${esc(value)}"${resonator ? ` data-resonator="${esc(resonator)}"` : ""} style="`
      + `${style}">${lines.map((line, k) => (icons[k] ?? "") + esc(line)).join("<br>")}</div>`;
}
let hueShown = true;
export const toggleHue = (): boolean => (hueShown = !hueShown);
/** Which positions show a Personal DPR column of their own, opened and shut on that position's Slot
 *  heading. It opens itself only for a new Sequences or Weapons compare; every Compare % column shows
 *  only while it is open, being a share of that figure. */
export const personalOpen = [false, false, false];
/** The `axis|position` Compare columns standing on the last draw — a key arriving is the edge
 *  `personalOpen` opens on, so each new Compare opens the figure it is a share of. */
const cmpDrawn = new Set<string>();
// the team column reads, and the table ranks by, the Settings box's DPR or DPS (`teamMode`)
const TEAM_HEAD = { dpr: "Team Avg DPR", dps: "Team DPS" };
export const teamFigure = (run: TeamRun): number => Math.floor(teamMode === "dpr"
  ? run.sectionTotals.reduce((a, b) => a + b, 0) / Math.max(1, run.sectionTotals.length)
  : run.total);
/** One member's share of those sections, always per section whatever the team column reads. */
export const personalFigure = (run: TeamRun, name: string): number => Math.floor(run.sectionBySlot.reduce((a,
  by) => a + (by.get(name) ?? 0), 0) / Math.max(1, run.sectionTotals.length));
/** Beside DPR, the first 4 rotations' average length as a dimmed subscript — plain for the sizing
 *  row. DPS reads alone. Truncated like the summary card's (panels.ts), never rounded up. */
const loopTime = (run: TeamRun): string => `${fmt(run.sectionSeconds.slice(0, 4).reduce((a, b) => a + b, 0)
  / Math.max(1, Math.min(4, run.sectionSeconds.length)), 1, true)}s`;
const teamText = (run: TeamRun): string => (run.error !== undefined ? "error"
  : fmt(teamFigure(run)) + (teamMode === "dpr" ? loopTime(run) : ""));
// a team whose solve threw reads "error", the message on hover; its row still opens to the log so far
const teamHtml = (run: TeamRun): string => (run.error !== undefined
  ? `<span class="runerr" title="${esc(run.error)}">error</span>`
  : fmt(teamFigure(run)) + (teamMode === "dpr" ? `<sub class="looptime">${loopTime(run)}</sub>` : ""));
/** A compare's share, one decimal truncated — never rounded up to a gain it didn't make. */
export const pctTrunc = (ratio: number): string => `${fmt(Math.trunc(ratio * 1000) / 10, 1, true)}%`;
interface TableView {
  sorted: (readonly [string, TeamRun])[];
  ranks: RowRank[];
  head: string;
  /** The zero-height sizing row, for the team column's current mode (see `teamMode`). */
  ghost: () => string;
  rowHtml: (key: string, run: TeamRun, rank: RowRank) => string;
  /** Lines per row (echo cells stack a line per set) and the running extra-line count above each. */
  lines: number[];
  extra: number[];
}
interface RowRank { hue: number; pct: string; pinned: boolean; }
export let tableView: TableView | null = null;
/** The whole page's markup: the aside and the table shell. Rows are drawn by `drawWindow()`. */
export function comparisonTable(rows: TeamRow[]): string {
  const seq = (run: TeamRun): number => run.combo.reduce((n, c) => n + c.sequence, 0);
  // a tie is the rank buying nothing, and the row that paid for it is the one that answers
  // "is R5 worth it" — so the higher rank stands above the one it drew with rather than under it
  const rank = (run: TeamRun): number => run.combo.reduce((n, c) => n + c.weapon.refinement, 0);
  // pinned rows stand above the rest; both run down the column on Team DPR/DPS alone, ties to the deeper chain
  const keyed = rows.map((row) => ({ pair: [row.key, results.get(row.key)!] as const,
    run: results.get(row.key)!, pinned: pinnedRows.has(row.key) }));
  const sorted = keyed.sort((a, b) => {
    if (a.pinned !== b.pinned) return a.pinned ? -1 : 1;
    return teamFigure(b.run) - teamFigure(a.run) || seq(b.run) - seq(a.run) || rank(b.run) - rank(a.run);
  }).map((k) => k.pair);

  // column order, left to right — the same order the name menu offers the compares in
  // (solver.ts's own AXES), with the substat spread last: it is the whole build's investment
  // rather than one of the picks beside it
  const GEAR_AXES = ["weapons", "echoes", "mainstats", "substats"] as const;
  type GearAxis = typeof GEAR_AXES[number];
  type CmpAxis = GearAxis | "sequences" | "refines";
  const CMP_AXES: readonly CmpAxis[] = [...GEAR_AXES, "sequences", "refines"];
  // a cost chip puts another level, rank or weapon beside the cost's own build, so it compares as an open box does
  const hasChip = (m: Member): boolean => shownRanks(m, filters).length > 0;
  const shows = (m: Member, axis: CmpAxis): boolean => axisUsed(m, filters, axis)
    || (axis === "sequences" || axis === "refines" || axis === "weapons") && hasChip(m);
  const showsRow = (m: Member, axis: CmpAxis, combo: Combo): boolean => compares(m, filters, axis, combo);
  const AXIS_HEAD: Record<GearAxis, string> = { weapons: "Weapon", echoes: "Echo Set", mainstats: "Mainstats",
    substats: "Substats" };

  // Gear compares: a row measures against its "twins" — same gear everywhere but main stats
  // (free for everyone) and, on the compared member, the one axis. Teammates' sonatas are held
  // (they can buff the member); the solver's hidden rows supply baselines the table never shows.
  // Refines have a column of their own beside this one, so a sequence compare holds the rank
  // rather than folding it in. The closed-echo re-search settles each level's build on its own,
  // so a row's twin — the baseline level in *its* sets — is a hidden row the solver runs for it
  // (solver.ts's `rowPicks()`), never a row wearing other sets.
  const gearKey = (c: Combo, axis: CmpAxis | null): string => {
    const [w, e, , seq, ref, ...rest] = c.key.split(".");
    const anyRank = axis === "weapons" || axis === "refines";
    return [axis === "weapons" ? "*" : w, axis === "echoes" ? "*" : e, "*", axis === "sequences" ? "*" : seq, anyRank
      ? "*" : ref, rest.includes("m"), axis === "substats" || axis === null ? "*" : rest.includes("h")].join("|");
  };
  const twinKey = (run: TeamRun, pos: number, axis: CmpAxis): string =>
    `${run.teamKey}|${pos}|${axis}|${run.combo.map((c, k) => gearKey(c, k === pos ? axis : null)).join("-")}`;
  // which axes have a column at each position, off the rows on screen
  const openAt: Record<CmpAxis, boolean[]> = { weapons: [false, false, false], echoes: [false, false, false],
    mainstats: [false, false, false], substats: [false, false, false], sequences: [false, false, false],
    refines: [false, false, false] };
  for (const row of rows) {
    row.members.forEach((m, pos) => {
      for (const axis of CMP_AXES) if (shows(m, axis)) openAt[axis][pos] = true;
    });
  }
  // ...and a column only earns its place while there is more than one option left behind it. A
  // compare filtered down to a single level or set (`sr=Jinhsi S1` with Jinhsi's sequences open)
  // repeats the one pick down the table with nothing to measure it against, so it closes again.
  // Counted per member rather than per position: a position several resonators share keeps its
  // column as long as any one of them still has a choice there.
  const optionOf = (axis: CmpAxis, m: Member, c: Combo): string =>
    axis === "weapons" ? c.weapon.name
      : axis === "echoes" ? echoLabel(m.loadout, c.echo)
        : axis === "mainstats" ? c.mainstat.name
          : axis === "substats" ? subsLabel(c)
            : axis === "sequences" ? String(c.sequence)
              : String(c.weapon.refinement);
  const seenAt = new Map<string, Set<string>>();
  for (const row of rows) {
    row.members.forEach((m, pos) => {
      for (const axis of CMP_AXES) {
        if (!shows(m, axis)) continue;
        const key = `${axis}|${pos}|${m.name}`;
        let seen = seenAt.get(key);
        if (!seen) seenAt.set(key, seen = new Set());
        seen.add(optionOf(axis, m, row.combo[pos]!));
      }
    });
  }
  // ...except a compared Weapon column, which keeps its cell on a single weapon so the reader can still
  // read which one is running — only the Compare beside it goes. One only a cost chip opened just closes
  const soloWeapon = [false, false, false];
  for (const axis of CMP_AXES) {
    openAt[axis].forEach((open, pos) => {
      if (!open) return;
      const choices = [...seenAt].some(([key, seen]) => key.startsWith(`${axis}|${pos}|`) && seen.size > 1);
      if (choices) return;
      if (axis === "weapons" && rows.some((r) => axisUsed(r.members[pos]!, filters, "weapons"))) soloWeapon[pos] = true;
      else openAt[axis][pos] = false;
    });
  }
  // a shown rank can put two weapons in a team's rows that the name would read alike, so the Weapon
  // column opens on them (no Compare). A signature's rank rides on the name, a standard's never does
  const worn = new Map<string, Map<string, Set<string>>>();
  for (const row of rows) {
    row.members.forEach((m, pos) => {
      if (axisOpen(m, filters, "weapons") || !shownRanks(m, filters).length) return;
      const key = `${row.teamKey}|${pos}`, c = row.combo[pos]!;
      const reads = `${c.sequence}${c.weapon.tier === Rarity.Limited || weaponBase(c.weapon) === signatureOf(m)
        ? `R${c.weapon.refinement}` : ""}`;
      const byName = worn.get(key) ?? new Map<string, Set<string>>();
      worn.set(key, byName.set(reads, (byName.get(reads) ?? new Set()).add(c.weapon.name)));
    });
  }
  const multiWeapon = new Set([...worn].filter(([, byName]) => [...byName.values()].some((seen) => seen.size > 1))
    .map(([key]) => key));
  // ...and a weapon the tag has to name (neither their signature nor their standard at the cost's rank)
  // is read in that column whatever else the team's rows wear
  for (const row of rows) {
    row.members.forEach((m, pos) => {
      const part = axisOpen(m, filters, "weapons") ? "" : weaponPart(m, row.combo[pos]!.weapon);
      if (part && !/^R\d$/.test(part)) multiWeapon.add(`${row.teamKey}|${pos}`);
    });
  }
  for (const key of multiWeapon) {
    const pos = Number(key.slice(key.lastIndexOf("|") + 1));
    if (!openAt.weapons[pos]) soloWeapon[pos] = true;
    openAt.weapons[pos] = true;
  }
  /** Whether a cost chip puts a weapon other than this member's own beside their rows at `pos`. */
  const chipWeapons = (m: Member, pos: number): boolean =>
    hasChip(m) && (seenAt.get(`weapons|${pos}|${m.name}`)?.size ?? 0) > 1;
  /** Whether this row's member at `pos` has a Weapon cell of their own. */
  const weaponCell = (run: TeamRun, m: Member, pos: number): boolean =>
    axisOpen(m, filters, "weapons") || multiWeapon.has(`${run.teamKey}|${pos}`) || chipWeapons(m, pos);
  // the Personal column, which the reader holds (`personalOpen`), opens itself only for a new
  // Sequences or Weapons column: those are what it is read against by eye
  for (let i = 0; i < personalOpen.length; i++) for (const axis of CMP_AXES) {
    const key = `${axis}|${i}`;
    if (!openAt[axis][i]) cmpDrawn.delete(key);
    else if (!cmpDrawn.has(key)) {
      cmpDrawn.add(key);
      if (axis === "sequences" || axis === "weapons") personalOpen[i] = true;
    }
  }
  const dprAt = (i: number): boolean => !!personalOpen[i];
  /** Whether this axis draws a Compare cell at this position: only beside the Personal figure it is a
   *  share of, and never where there is nothing to measure — a Weapon column standing on one weapon,
   *  or a refine one beside a Weapon Compare that already measures against R1. */
  const cmpOpen = (axis: CmpAxis, i: number): boolean =>
    !openAt[axis][i] ? false
    : axis === "weapons" ? !soloWeapon[i]
    : axis === "refines" ? !cmpOpen("weapons", i)
    : true;
  const cmpAt = (axis: CmpAxis, i: number): boolean => dprAt(i) && cmpOpen(axis, i);
  // indexed only for the axes and positions with a Compare on screen, over the teams on screen —
  // `results` holds every run of the session, and the default table has no compare at all
  const onScreen = new Set(rows.map((r) => r.key));
  const teamsOnScreen = new Set(rows.map((r) => r.teamKey));
  const openAxes = CMP_AXES.filter((axis) => openAt[axis].some((_, pos) => cmpAt(axis, pos)));
  // which options each team still has on screen at a compared position: a twin wearing one the
  // filters took off the table stands for nothing the reader can see, so it can't hold a baseline
  const offeredAt = new Map<string, Set<string>>();
  for (const row of rows) {
    row.members.forEach((m, pos) => {
      for (const axis of openAxes) {
        if (!cmpAt(axis, pos)) continue;
        const key = `${axis}|${pos}|${row.teamKey}`;
        let seen = offeredAt.get(key);
        if (!seen) offeredAt.set(key, seen = new Set());
        seen.add(optionOf(axis, m, row.combo[pos]!));
      }
    });
  }
  const twins = new Map<string, { combo: Combo; dpr: number; shown: boolean; offered: boolean }[]>();
  for (const [key, run] of results) {
    if (!openAxes.length || !teamsOnScreen.has(run.teamKey)) continue;
    run.members.forEach((m, pos) => {
      for (const axis of openAxes) {
        if (!cmpAt(axis, pos)) continue;
        const twin = twinKey(run, pos, axis);
        const list = twins.get(twin) ?? [];
        const offered = offeredAt.get(`${axis}|${pos}|${run.teamKey}`)?.has(optionOf(axis, m, run.combo[pos]!)) ??
          false;
        list.push({ combo: run.combo[pos]!, dpr: personalFigure(run, m.name), shown: onScreen.has(key), offered });
        twins.set(twin, list);
      }
    });
  }
  // the baseline: the best twin wearing the axis's own baseline — the weapon picked below at the
  // rank the cost hands out (R5 under an R5 cost), any sonata/main stat, the default subs, the
  // lowest chain level — on screen or run by the solver beside them
  type Twin = { combo: Combo; dpr: number };
  const bestOf = (pool: Twin[], run: TeamRun, pos: number, axis: CmpAxis): Twin | null => {
    // the loadout's leftmost standard weapon, the one it runs with no signature (CLAUDE.md), where
    // the table shows it; else the best standard one; with none, `gearRatio` falls to the worst
    const shownWeapons = axis === "weapons" ? [...offeredAt.get(`weapons|${pos}|${run.teamKey}`) ??
      []].map((n) => n.replace(/ R\d$/, "")) : [];
    const leftmost = run.members[pos]!.loadout.weapons.find((w) => w.tier !== Rarity.Limited);
    const baseWeapon = leftmost && shownWeapons.includes(weaponBase(leftmost)) ? leftmost : undefined;
    let base: Twin | null = null;
    for (const t of pool) {
      if (axis === "weapons") {
        if (t.combo.weapon.tier === Rarity.Limited ||
          (baseWeapon && weaponBase(t.combo.weapon) !== weaponBase(baseWeapon))) continue;
        // R1 is the baseline under a refines compare, else the rank the cost hands out (a chip can show others)
        const [w, , , , r] = t.combo.key.split("."), m = run.members[pos]!;
        if (axisUsed(m, filters, "refines") ? r !== "r0"
          : ![true, false].some((h) => `r${costRefine(m, +w!, filters.cost, h)}` === r)) continue;
      }
      if (axis === "refines" && t.combo.key.split(".")[4] !== "r0") continue;
      if (axis === "substats" && t.combo.highSubs) continue;
      if (axis === "sequences" && (t.combo.sequence !== sequenceLevels(run.members[pos]!, filters)[0] ||
        (!shows(run.members[pos]!, "refines") && t.combo.key.split(".")[4] !== "r0"))) continue;
      if (t.dpr > 0 && t.dpr > (base?.dpr ?? 0)) base = t;
    }
    return base;
  };
  /** The row's share of its baseline, and whether that baseline is the row's own build. */
  const gearRatio = (run: TeamRun, pos: number, axis: CmpAxis): { ratio: number; self: boolean } | null => {
    const dpr = personalFigure(run, run.members[pos]!.name);
    const all = twins.get(twinKey(run, pos, axis)) ?? [];
    const shown = all.filter((t) => t.shown);
    const offered = all.filter((t) => t.offered);
    // a hidden twin counts as much as one on screen: a standard weapon run on this row's own sets
    // can beat every one the table lists on them (another's row settling on other sets)
    const own = run.combo[pos]!.key;
    const base = bestOf([...shown, ...offered], run, pos, axis);
    if (base) return { ratio: dpr / base.dpr, self: base.combo.key === own };
    // a compare only a cost chip opened reads blank without its baseline, never against the row itself
    if (!axisUsed(run.members[pos]!, filters, axis)) return null;
    // ...and with the baseline itself filtered away the weakest option still on the table takes its
    // place, so the column reads against something on screen rather than a row nobody can see
    const left = shown.length ? shown : offered;
    if (!left.length) return null;
    const low = left.reduce((a, b) => (b.dpr < a.dpr ? b : a));
    return low.dpr > 0 ? { ratio: dpr / low.dpr, self: low.combo.key === own } : null;
  };
  const gearCompare = (run: TeamRun, pos: number, axis: CmpAxis): string => {
    const ratio = gearRatio(run, pos, axis);
    return ratio == null ? "" : pctTrunc(ratio.ratio);
  };
  /** Whether this member's cell reads a Compare on `axis`: its box open, a scoped compare or a cost chip. */
  const cellCompares = (m: Member, combo: Combo, axis: CmpAxis, pos: number): boolean =>
    axis === "sequences" ? axisOpen(m, filters, "sequences") || hasChip(m)
    : axis === "refines" ? compares(m, filters, "refines", combo) || hasChip(m)
    : axis === "weapons" ? showsRow(m, axis, combo) || chipWeapons(m, pos)
    : showsRow(m, axis, combo);
  // a Compare column stands only where some row on the table is measured against another build
  const measured = new Set<string>();
  for (const [, run] of sorted) {
    run.members.forEach((m, pos) => {
      for (const axis of openAxes) {
        const key = `${axis}|${pos}`;
        if (measured.has(key) || !cmpAt(axis, pos) || !cellCompares(m, run.combo[pos]!, axis, pos)) continue;
        const r = gearRatio(run, pos, axis);
        if (r && !r.self) measured.add(key);
      }
    });
  }
  const cmpShown = (axis: CmpAxis, i: number): boolean => cmpAt(axis, i) && measured.has(`${axis}|${i}`);

  const rowHtml = (key: string, run: TeamRun, rank: RowRank): string => {
    const grand = teamFigure(run);
    const memberNames = run.members.map((m) => m.name).join("|");
    const memberCell = (m: Member, combo: Combo, i: number) => {
      // the level and rank ride on the name cell as filter tags wherever the rows differ on them;
      // with a Weapon column open the rank is that cell's business
      const seqTag = sequenceTag(m, combo);
      const inCell = weaponCell(run, m, i);
      const refTag = axisUsed(m, filters, "refines") && !inCell ? refineTag(m, combo) : null;
      const name = `<div class="c name res" data-resonator="${esc(m.name)}"`
        + (seqTag ? ` data-sequence="${esc(seqTag)}" data-seq-gate="${combo.sequence}"` : "")
        + (refTag ? ` data-refine="${esc(refTag)}" data-ref-gate="${combo.weapon.refinement}"` : "")
        + ` style="--mem:${m.color}">`
        + `${loadoutIcon(m.loadout)}<span class="res-label">${esc(memberLabel(m, combo, inCell))}</span>`
        + `</div>`;
      const dpr = dprAt(i)
        ? `<div class="c num slotdpr" style="--mem:${m.color}">${fmt(personalFigure(run, m.name))}</div>` : "";
      const seqCmp = cmpShown("sequences", i) ? `<div class="c num slotcompare" style="--mem:${m.color}">`
        + `${cellCompares(m, combo, "sequences", i) ? gearCompare(run, i, "sequences") : ""}</div>` : "";
      const refCmp = cmpShown("refines", i) ? `<div class="c num slotcompare" style="--mem:${m.color}">`
        + `${cellCompares(m, combo, "refines", i) ? gearCompare(run, i, "refines") : ""}</div>` : "";
      const gear = GEAR_AXES.map((axis) => {
        if (!openAt[axis][i]) return "";
        const open = axis === "weapons" ? inCell : showsRow(m, axis, combo);
        const cell = axis === "weapons" ? optionCell("weapon", open ? combo.weapon.name : "", m.color,
          [combo.weapon.name], m.name, [iconOf(combo.weapon)], open ? weaponHue(combo.weapon) : "")
          : axis === "echoes" ? optionCell("echo", open ? echoLabel(m.loadout, combo.echo) : "", m.color, open
            ? echoLines(m.loadout, combo.echo) : [], m.name, open ? [...combo.echo.sets,
            combo.echo.mainslot].map(iconOf) : [])
          // Neither a main-stat roll nor a substat spread is ever filtered on — they reach nobody
          // but their own wearer, so "every team using this roll" says nothing. Their cells carry
          // the axis instead, and their menu only turns the compare that opened the column back
          // off (`openStatMenu`).
          : `<div class="c option"${open ? ` data-stat="${axis}" data-resonator="${esc(m.name)}"` : ""} style="--mem:`
            + `${m.color}">`
            + `${open ? esc(axis === "mainstats" ? combo.mainstat.name : subsLabel(combo)) : ""}</div>`;
        return cell + (cmpShown(axis, i)
          ? `<div class="c num slotcompare" style="--mem:${m.color}">${open ? gearCompare(run, i, axis) : ""}</div>`
          : "");
      }).join("");
      return name + seqCmp + refCmp + gear + dpr;
    };
    const memberCells = run.members.map((m, i) => memberCell(m, run.combo[i]!, i)).join("");
    return `<div class="trow${rank.pinned ? " isbaseline" : ""}" style="--hue:${rank.hue}" data-team="${esc(key)}" `
      + `data-team-key="${esc(run.teamKey)}"`
      + ` data-members="${esc(memberNames)}" data-total="${grand}">`
      + memberCells
      + `<div class="c num total teamdpr${teamMode === "dps" ? " mid" : ""}" `
        + `title="${CLICK} to view the team's damage breakdown"${deferredPop("dpr", key)}>${teamHtml(run)}</div>`
      + `<div class="c num total baseline" `
        + `data-team="${esc(key)}" title="${CLICK} to measure every team against this one">${rank.pct}</div>`
      + `<div class="c gotodetail" data-team="${esc(key)}">view details<span class="arrow">›</span></div>`
      + pinCell(key)
      + `</div>`;
  };

  const memberHead = (n: number, i: number) => `<div class="c slothead${dprAt(i) ? " open" : ""}" data-slot="${i}"`
    + ` title="${CLICK} to ${dprAt(i) ? "hide" : "show"} this slot's Personal DPR">Slot ${n}<span `
      + `class="arrow">›</span></div>`
    + (cmpShown("sequences", i) ? `<div class="c num">Compare</div>` : "")
    + (cmpShown("refines", i) ? `<div class="c num">Compare</div>` : "")
    + GEAR_AXES.map((axis) => (openAt[axis][i]
      ? `<div class="c">${AXIS_HEAD[axis]}</div>${cmpShown(axis, i) ? `<div class="c num">Compare</div>` : ""}` : ""))
      .join("")
    + (dprAt(i) ? `<div class="c num">Personal</div>` : "");
  const head = `<div class="trow thead">`
    + memberHead(3, 0) + memberHead(2, 1) + memberHead(1, 2)
    + `<div class="c num dprhead${teamMode === "dps" ? " mid" : ""}">${TEAM_HEAD[teamMode]}</div>`
    + `<div class="c num huehead mid" title="${CLICK} to colour the column by rank">Compare</div>`
    + `<div class="c mid">Details</div>`
    + `<div class="c pinhead mid">Pin</div>`
    + `</div>`;

  // one grid track per column rendered above, position by position
  const posCols = (i: number) => `max-content`
    + `${cmpShown("sequences", i) ? " max-content" : ""}${cmpShown("refines", i) ? " max-content"
      : ""}${GEAR_AXES.map((axis) => (openAt[axis][i] ? ` max-content${cmpShown(axis, i) ? " max-content" : ""}` : ""))
      .join("")}${dprAt(i) ? " max-content" : ""}`;
  const gridStyle =
    `grid-template-columns:${posCols(0)} ${posCols(1)} ${posCols(2)} max-content max-content max-content max-content`;

  const rowLines = (run: TeamRun): number => Math.max(1, ...run.members.map((m, i) =>
    (openAt.echoes[i] && axisOpen(m, filters, "echoes")) ? echoLines(m.loadout, run.combo[i]!.echo).length : 1));
  const lines = sorted.map(([, run]) => rowLines(run));
  const extra: number[] = [0];
  for (const n of lines) extra.push(extra[extra.length - 1]! + n - 1);
  const ranks = rankAll(sorted);

  // the widest cell per column over *every* row (the tracks are max-content, and a long name
  // scrolling into the window would otherwise widen the table under the reader) — --mono, so the
  // longest string is the widest
  const widest = (a: string, b: string): string => (b.length > a.length ? b : a);
  const blank = (): string[] => ["", "", ""];
  const wide = {
    name: blank(), dpr: blank(), seqcmp: blank(), refcmp: blank(), total: "", pct: "",
    gear: { weapons: blank(), echoes: blank(), mainstats: blank(), substats: blank() } as Record<GearAxis, string[]>,
    cmp: { weapons: blank(), echoes: blank(), mainstats: blank(), substats: blank() } as Record<GearAxis, string[]>,
  };
  sorted.forEach(([, run], i) => {
    run.members.forEach((m, pos) => {
      const combo = run.combo[pos]!;
      wide.name[pos] = widest(wide.name[pos]!, memberLabel(m, combo, weaponCell(run, m, pos)));
      wide.dpr[pos] = widest(wide.dpr[pos]!, fmt(personalFigure(run, m.name)));
      if (cellCompares(m, combo, "sequences", pos)) wide.seqcmp[pos] = widest(wide.seqcmp[pos]!,
        gearCompare(run, pos, "sequences"));
      if (cellCompares(m, combo, "refines", pos)) wide.refcmp[pos] = widest(wide.refcmp[pos]!,
        gearCompare(run, pos, "refines"));
      for (const axis of GEAR_AXES) {
        if (!(axis === "weapons" ? weaponCell(run, m, pos) : showsRow(m, axis, combo))) continue;
        const text = axis === "weapons" ? [combo.weapon.name] : axis === "echoes" ? echoLines(m.loadout, combo.echo)
          : axis === "mainstats" ? [combo.mainstat.name] : [subsLabel(combo)];
        for (const line of text) wide.gear[axis][pos] = widest(wide.gear[axis][pos]!, line);
        if (cellCompares(m, combo, axis, pos))
          wide.cmp[axis][pos] = widest(wide.cmp[axis][pos]!, gearCompare(run, pos, axis));
      }
    });
    wide.total = widest(wide.total, teamText(run));
    wide.pct = widest(wide.pct, ranks[i]!.pct);
  });
  // a zero-height ghost row (index.css `.tghost`) sizing every track to its final width
  const ghostPos = (i: number) =>
    `<div class="c name res">${ICON_SLOT}<span class="res-label">${esc(wide.name[i]!)}</span></div>`
    + (cmpShown("sequences", i) ? `<div class="c num slotcompare">${esc(wide.seqcmp[i]!)}</div>` : "")
    + (cmpShown("refines", i) ? `<div class="c num slotcompare">${esc(wide.refcmp[i]!)}</div>` : "")
    + GEAR_AXES.map((axis) => (openAt[axis][i]
      ? `<div class="c option">`
        + `${axis === "weapons" || axis === "echoes" ? ICON_SLOT : ""}${esc(wide.gear[axis][i]!)}</div>`
          + `${cmpShown(axis, i) ? `<div class="c num slotcompare">${esc(wide.cmp[axis][i]!)}</div>` : ""}` : ""))
      .join("")
    + (dprAt(i) ? `<div class="c num slotdpr">${esc(wide.dpr[i]!)}</div>` : "");
  // no `.teamdpr` on the ghost's Total cell: `drawWindow()` measures the row pitch off it
  // the heading is as wide as the figures under it can be too
  const ghost = (): string => `<div class="trow tghost" aria-hidden="true">`
    + ghostPos(0) + ghostPos(1) + ghostPos(2)
    + `<div class="c num total">${esc(widest(wide.total, TEAM_HEAD[teamMode]))}</div>`
    + `<div class="c num total baseline">${esc(wide.pct)}</div>`
    + `<div class="c gotodetail">view details<span class="arrow">›</span></div>`
    + `<div class="c pin">${PIN_MARK}</div>`
    + `</div>`;
  tableView = { sorted, ranks, head, ghost, rowHtml, lines, extra };
  return `<main><div class="tclayout">`
    + `<aside class="tcside">${comparisonFilters()}</aside>`
    + `<div class="tcbody"><div class="errorspot"></div>`
    + `<h2 class="summary-label" id="teamCount"></h2>`
    + `<div class="tcwrap"><div `
      + `class="tgrid${hueShown ? " hued" : ""}" style="${gridStyle}">${head}${ghost()}</div></div>`
    + `</div></div></main>`;
}
/** A banner shows its resonator's teams, in every role they field; a sub-banner shows each of its resonators'
 *  and compares the banner's on its axis. Each only adds what is missing. */
document.addEventListener("click", (e) => {
  const el = (e.target as Element).closest<HTMLElement>(".banner");
  const banner = BANNERS.find((b) => b.id === +(el?.dataset.banner ?? NaN));
  const m = banner && memberOfId(banner.id);
  if (!el || !banner || !m) return;
  const sub = el.dataset.sub === undefined ? undefined : banner.subs?.[+el.dataset.sub];
  withRowCap(() => {
    const kept = [...resonatorFilters], before = sub ? [...filters[sub.compare]] : [];
    for (const id of sub?.show ?? [banner.id]) {
      for (const who of rolesOfId(id)) if (!included(memberBare(who))) resonatorFilters.set(memberBare(who), "include");
    }
    if (sub && !filters[sub.compare].includes(m.name)) filters[sub.compare].push(m.name);
    return () => {
      resonatorFilters.clear();
      for (const [n, mode] of kept) resonatorFilters.set(n, mode);
      if (sub) filters[sub.compare] = before;
    };
  });
});
/* ------------------------------------------------------------------------ scroll window */
export let rowHeight = 32;
export let lineHeight = 19;
export let measured = false;
const OVERSCAN = 40;
let drawnFrom = -1, drawnTo = -1;
/** Forget the drawn window and its measured row height: the table was built again. */
export const resetWindow = (): void => {
  measured = false;
  drawnFrom = drawnTo = -1;
};
/** The team every row is measured against — null for the weakest on screen. Survives redraws. */
export let baselineTeam: string | null = null;
/** One monotonic hue ramp: red at the best, green at the baseline, purple at the worst. */
const BEST_HUE = 0, BASELINE_HUE = 120, WORST_HUE = 280;
export function setBaseline(team: string | null): void {
  baselineTeam = baselineTeam === team ? null : team;
  if (tableView) {
    tableView.ranks = rankAll(tableView.sorted);
    drawWindow(true);
  }
}
/** Ranked over the sorted rows as data (only a window is in the DOM); the ratio spreads straight. */
function rankAll(sorted: TableView["sorted"]): RowRank[] {
  const totals = sorted.map(([, run]) => teamFigure(run));
  const pinned = baselineTeam == null ? -1 : sorted.findIndex(([key]) => key === baselineTeam);
  const base = pinned >= 0 ? totals[pinned]! : Math.min(...totals);
  const maxRatio = Math.max(...totals.map((t) => (base ? t / base : 1)), 1);
  const minRatio = Math.min(...totals.map((t) => (base ? t / base : 1)), 1);
  return totals.map((t, i) => {
    const ratio = base ? t / base : 1;
    const away = ratio >= 1
      ? (maxRatio > 1 ? (ratio - 1) / (maxRatio - 1) : 0)
      : (minRatio < 1 ? (1 - ratio) / (1 - minRatio) : 0);
    const hue = ratio >= 1
      ? BASELINE_HUE - away * (BASELINE_HUE - BEST_HUE)
      : BASELINE_HUE + away * (WORST_HUE - BASELINE_HUE);
    return { hue, pct: pctTrunc(ratio), pinned: i === pinned };
  });
}
/** Draw the rows around the scroll position: head, a spacer, ~100 rows, a spacer. Redraws only
 *  once the viewport eats into the overscan. `scrollTop`: the position a render is about to restore. */
export function drawWindow(force = false, scrollTop?: number): void {
  const view = tableView;
  const main = app.querySelector("main");
  const grid = main?.querySelector<HTMLElement>(".tgrid");
  if (!view || !main || !grid) return;
  const n = view.sorted.length;
  const top = scrollTop ?? main.scrollTop;
  const headCell = grid.querySelector(".thead .c");
  const headH = headCell ? rect(headCell).height : 0;
  const rowsTop = rect(grid).top - rect(main).top + main.scrollTop + headH;
  const rowTop = (i: number): number => i * rowHeight + view.extra[i]! * lineHeight;
  const rowAt = (y: number): number => {
    let lo = 0, hi = n;
    while (lo < hi) { const mid = (lo + hi) >> 1; if (rowTop(mid + 1) <= y) lo = mid + 1; else hi = mid; }
    return lo;
  };
  const seenFrom = Math.max(0, rowAt(top - rowsTop));
  const seenTo = Math.min(n, rowAt(top + main.clientHeight - rowsTop) + 1);
  const inside = seenFrom >= drawnFrom + (drawnFrom > 0 ? OVERSCAN / 2 : 0)
    && seenTo <= drawnTo - (drawnTo < n ? OVERSCAN / 2 : 0);
  if (!force && inside) return;
  const from = Math.max(0, seenFrom - OVERSCAN), to = Math.min(n, seenTo + OVERSCAN);

  const spacer = (a: number, b: number): string => (b > a
    ? `<div class="vspace" style="height:${rowTop(b) - rowTop(a)}px"></div>` : "");
  let body = "";
  for (let i = from; i < to; i++) {
    const [key, run] = view.sorted[i]!;
    body += view.rowHtml(key, run, view.ranks[i]!);
  }
  grid.innerHTML = view.head + view.ghost() + spacer(0, from) + body + spacer(to, n);
  drawnFrom = from; drawnTo = to;

  // measure the real pitch off the rows just drawn, and redo the spacers once if the guess was off
  if (!measured && to - from >= 2) {
    measured = true;
    const cells = [...grid.querySelectorAll<HTMLElement>(".trow:not(.thead) > .c.teamdpr")];
    const heights = cells.slice(0, -1).map((c, j): [number, number] => [rect(cells[j + 1]!).top - rect(c).top,
      view.lines[from + j]!]);
    const single = heights.find(([, k]) => k === 1), stacked = heights.find(([, k]) => k > 1);
    const base = single ? single[0] : stacked ? stacked[0] - lineHeight * (stacked[1] - 1) : rowHeight;
    const perLine = stacked ? (stacked[0] - base) / (stacked[1] - 1) : lineHeight;
    if (Math.abs(base - rowHeight) > 0.25 || Math.abs(perLine - lineHeight) > 0.25) {
      rowHeight = base; lineHeight = perLine;
      drawWindow(true, scrollTop);
    }
  }
}
