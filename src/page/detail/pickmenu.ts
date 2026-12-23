import { comboOf, compares, echoPicks, gateOf, loadoutName, scopedOpen, sequenceLevels } from "../game/picks.js";
import type { Axis, Filters, Gate, Member, Pick } from "../game/picks.js";
import { spreadOf } from "../game/catalog.js";
import { mainstatsOf, runOf } from "../game/run.js";
import type { TeamRun } from "../game/run.js";
import { Rarity } from "../game/stats.js";
import { fightIn } from "./traced.js";
import { showError } from "../ui/errors.js";
import { iconOf, echoLabelHtml, loadoutIcon } from "../ui/icons.js";
import { filters, results, picksOfKey, prospectiveRows, snapshotFilters, admitTeam, admitBuild, pruneGearFilters, solvedRows, ROW_CAP, weaponHue } from "../model.js";
import type { TeamRow } from "../model.js";
import { routeTeam } from "../state/hash.js";
import { dropPanel, holdPanels } from "../ui/panels.js";
import type { PickKind } from "../ui/panels.js";
import { esc } from "../ui/dom.js";
import { teamFigure, personalFigure, pctTrunc } from "../table/tableview.js";
import { showMenu } from "../table/tablemenus.js";
import type { MenuItem } from "../table/tablemenus.js";
import { rowCapWarning } from "../table/tableactions.js";

interface Choice { label: string; axis: Axis; pick: Pick; is: (p: Pick) => boolean; free: (keyof Pick)[];
  current: boolean; run?: TeamRun }

const FIELDS = ["weapon", "echo", "mainstat", "sequence", "refine", "highSubs"] as const;

export interface Attempt { setUp: () => boolean; choose: (rows: TeamRow[]) => TeamRow | null }

let switchTo: (teamKey: string, attempts: Attempt[], undo: () => void) => Promise<void> = async () => {};
export const onSwitch = (fn: typeof switchTo): void => {
  switchTo = fn;
};
let solveQuiet: (teamKey: string, f: Filters) => Promise<void> = async () => {};
export const onSolve = (fn: typeof solveQuiet): void => {
  solveQuiet = fn;
};

function choices(run: TeamRun, i: number, kind: PickKind, ranked: TeamRun[] = []): Choice[] {
  const m = run.members[i]!, l = m.loadout;
  const cur = run.picks[i]!;
  const choice = (label: string, axis: Axis, pick: Pick, is: (p: Pick) => boolean, free: (keyof Pick)[]): Choice =>
    ({ label, axis, pick, is, free, current: is(cur) });
  const regear: (keyof Pick)[] = ["echo", "mainstat"];
  if (kind === "sequences") {
    return sequenceLevels(m, { ...filters, sequences: [...filters.sequences, m.name] })
      .map((n) => choice(loadoutName(l, n), "sequences", { ...cur, sequence: n }, (p) => p.sequence === n, regear));
  }
  if (kind === "weapons") {
    const ranks = l.refinements[cur.weapon]!;
    return [
      ...l.weapons.map((_, k) => {
        const refine = Math.min(cur.refine, l.refinements[k]!.length - 1);
        return choice(l.refinements[k]![refine]!.name, "weapons", { ...cur, weapon: k, refine },
          (p) => p.weapon === k, regear);
      }),
      ...(ranks.length > 1 ? ranks.map((w, r) => choice(w.name, "refines", { ...cur, refine: r },
        (p) => p.weapon === cur.weapon && p.refine === r, regear)) : []),
    ];
  }
  if (kind === "sonata" || kind === "mainslot") {
    const setsOf = (e: number): string => l.echoLoadouts[e]!.sets.map((g) => g.name).join(" + ");
    const slotOf = (e: number): string => l.echoLoadouts[e]!.mainslot.name;
    const [labelOf, otherOf] = kind === "sonata" ? [setsOf, slotOf] : [slotOf, setsOf];
    const echoes = echoPicks(m, run.members);
    return [...new Set(echoes.map(labelOf))].map((label) => {
      const wearing = echoes.filter((e) => labelOf(e) === label);
      const held = wearing.find((e) => otherOf(e) === otherOf(cur.echo));
      return choice(label, "echoes", { ...cur, echo: held ?? wearing[0]! }, (p) => labelOf(p.echo) === label,
        held === undefined ? regear : ["mainstat"]);
    });
  }
  if (kind === "mainstats") {
    return ranked.map((scored) => {
      const { mainstat: k } = scored.picks[i]!;
      return { ...choice(l.mainstats[k]!.name, "mainstats", { ...cur, mainstat: k }, (p) => p.mainstat === k, []),
        run: scored };
    });
  }
  return [false, true].map((h) => {
    const { name } = spreadOf(l, h, fightIn(run).erRolls[i]?.[h ? 1 : 0] ?? 0);
    return choice(name, "substats", { ...cur, highSubs: h }, (p) => p.highSubs === h, regear);
  });
}

export function canPick(run: TeamRun, i: number, kind: PickKind): boolean {
  if (kind === "mainstats") return run.members[i]!.loadout.mainstats.length > 1;
  return choices(run, i, kind).length > 1;
}

function closest(rows: TeamRow[], cur: Pick[], i: number, c: Choice): TeamRow | null {
  let best: TeamRow | null = null;
  let score: number[] = [];
  for (const row of rows) {
    const picks = picksOfKey(row.key)!;
    const off = picks.reduce((n, p, j) => n + FIELDS.filter((f) => (j === i
      ? !c.free.includes(f) && p[f] !== c.pick[f] : p[f] !== cur[j]![f])).length, 0);
    const s = [Number(!c.is(picks[i]!)), off, -teamFigure(results.get(row.key)!)];
    const at = s.findIndex((v, k) => v !== score[k]);
    if (!best || (at >= 0 && s[at]! < score[at]!)) {
      best = row;
      score = s;
    }
  }
  return best;
}

function opened(m: Member, axis: Axis, gate: Gate, from: Filters = filters): Filters {
  const f = structuredClone(from);
  if (compares(m, f, axis, gate)) return f;
  if (axis === "refines") f.scoped.push({ resonator: m.name, on: "weapon", value: gate.weapon.base,
    axis: "refines" });
  else f[axis].push(m.name);
  return f;
}

function shutCompare(m: Member, axis: Axis, gate: Gate): void {
  for (const a of axis === "weapons" ? ["weapons", "refines"] as const
    : [axis]) filters[a] = filters[a].filter((n) => n !== m.name);
  filters.scoped = filters.scoped.filter((s) => s.resonator !== m.name || s.axis !== axis ||
    !scopedOpen(m, { ...filters, scoped: [s] }, axis, gate));
  pruneGearFilters();
}

function take(run: TeamRun, i: number, c: Choice): void {
  const m = run.members[i]!;
  const cur = run.picks;
  const gate = gateOf(m.loadout, c.pick);
  const undo = snapshotFilters();
  const admit = (): number => {
    admitTeam(run.teamKey);
    admitBuild(run.members, cur.map((p, j) => comboOf(run.members[j]!.loadout, j === i ? c.pick : p)));
    return prospectiveRows();
  };
  const shut: Attempt = {
    setUp: () => {
      undo();
      shutCompare(m, c.axis, gate);
      return admit() <= ROW_CAP;
    },
    choose: (rows) => {
      const row = closest(rows, cur, i, c);
      return row && c.is(picksOfKey(row.key)![i]!) ? row : null;
    },
  };
  const open: Attempt = {
    setUp: () => {
      undo();
      Object.assign(filters, opened(m, c.axis, gate));
      const total = admit();
      rowCapWarning(total > ROW_CAP ? total : null);
      return total <= ROW_CAP;
    },
    choose: (rows) => closest(rows, cur, i, c),
  };
  void switchTo(run.teamKey, [shut, open], undo);
}

function ratios(m: Member, owns: [Choice, number][]): [Choice, number][] {
  const l = m.loadout, axis = owns[0]?.[0].axis;
  const low = Math.min(...owns.map(([c]) => c.pick.sequence));
  const ranked = owns.some(([c]) => c.axis === "refines");
  const keep = axis === "weapons" ? (c: Choice) => l.weapons[c.pick.weapon]!.tier !== Rarity.Limited &&
    (!ranked || c.pick.refine === 0)
    : axis === "refines" ? (c: Choice) => c.pick.refine === 0
    : axis === "sequences" ? (c: Choice) => c.pick.sequence === low
    : axis === "substats" ? (c: Choice) => !c.pick.highSubs
    : () => true;
  const pool = owns.filter(([c]) => keep(c)).map(([, v]) => v);
  const base = pool.length ? Math.max(...pool) : Math.min(...owns.map(([, v]) => v));
  return base > 0 ? owns.map(([c, v]) => [c, v / base]) : [];
}

async function showRatios(run: TeamRun, i: number, list: Choice[], pcts: Map<Choice, HTMLElement>,
    menu: HTMLElement): Promise<void> {
  const m = run.members[i]!;
  const cur = run.picks;
  const gate = gateOf(m.loadout, cur[i]!);
  const axes = [...new Set(list.map((c) => c.axis))];
  const groups = axes.includes("refines") ? [axes] : axes.map((a) => [a]);
  for (const group of groups) {
    const axis = group[0]!;
    const own = list.filter((c) => group.includes(c.axis));
    let owns: [Choice, number][];
    if (axis === "mainstats") owns = own.map((c) => [c, personalFigure(c.run!, m.name)]);
    else {
      const f = group.reduce((at, a) => opened(m, a, gate, at), filters);
      await solveQuiet(run.teamKey, f);
      const rows = solvedRows(run.teamKey, f);
      owns = own.flatMap((c): [Choice, number][] => {
        const row = closest(rows, cur, i, c);
        return row && c.is(picksOfKey(row.key)![i]!) ? [[c, personalFigure(results.get(row.key)!, m.name)]] : [];
      });
    }
    if (!menu.isConnected) return;
    for (const [c, ratio] of ratios(m, owns)) {
      const pct = pcts.get(c);
      if (pct) pct.textContent = pctTrunc(ratio);
    }
  }
}

async function ranking(run: TeamRun, i: number): Promise<TeamRun[]> {
  const { rows, scores } = await mainstatsOf(run, i);
  return rows.map((picks, r) => runOf(run.teamKey, run.members, picks.map((p, j) =>
    comboOf(run.members[j]!.loadout, p)), picks, scores[r]!));
}
const openPickMenu = async (e: MouseEvent): Promise<void> => {
  const el = (e.target as Element).closest<HTMLElement>(".rtable.loadout .c[data-pick]");
  const key = el ? routeTeam() : null;
  const run = key ? results.get(key) : undefined;
  if (!el || !run) return;
  e.preventDefault();
  if (reopened === el) return;
  openCell = el;
  const i = Number(el.dataset.slot), kind = el.dataset.pick as PickKind;
  const ranked = kind === "mainstats" ? await ranking(run, i) : [];
  if (openCell !== el || !el.isConnected) return;
  const list = choices(run, i, kind, ranked);
  const lines = list.filter((c, n) => !c.current || !list.slice(n + 1).some((d) => d.current));
  const shown = [...lines.filter((c) => c.current), ...lines.filter((c) => !c.current)];
  const items = shown.map((c): MenuItem => ({ label: c.label, run: c.current ? () => {} : () => take(run, i, c) }));
  dropPanel();
  holdPanels(true);
  const menu = showMenu(e.clientX, e.clientY, items, () => {
    holdPanels(false);
    openCell = null;
  });
  menu.classList.add("pickmenu");
  const l = run.members[i]!.loadout;
  const pcts = new Map<Choice, HTMLElement>();
  menu.querySelectorAll<HTMLElement>(".ctxitem").forEach((b, n) => {
    const c = shown[n]!;
    let label = esc(c.label);
    if (c.axis === "echoes") label = echoLabelHtml(c.label, esc);
    if (c.axis === "sequences") label = loadoutIcon(l) + label;
    if (c.axis === "weapons" || c.axis === "refines") {
      const w = l.refinements[c.pick.weapon]![c.pick.refine]!;
      b.classList.add("wpn");
      b.style.setProperty("--mem", weaponHue(w));
      label = iconOf(w) + label;
    }
    b.classList.toggle("current", c.current);
    b.innerHTML = `<span class="picklabel">${label}</span><span class="pickpct"></span>`;
    pcts.set(c, b.querySelector<HTMLElement>(".pickpct")!);
  });
  menu.style.left = `${Math.max(6, Math.min(e.clientX, innerWidth - menu.getBoundingClientRect().width - 6))}px`;
  void showRatios(run, i, list, pcts, menu);
};
// `reopened` is read in the capture phase, before the menu's own outside click clears `openCell`
let openCell: HTMLElement | null = null;
let reopened: HTMLElement | null = null;
for (const type of ["click", "contextmenu"]) {
  addEventListener(type, (e) => {
    reopened = openCell?.contains(e.target as Node) ? openCell : null;
  }, true);
}
for (const type of ["click", "contextmenu"] as const) {
  document.addEventListener(type, (e) => {
    openPickMenu(e).catch(showError);
  });
}
