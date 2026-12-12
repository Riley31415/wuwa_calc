/**
 * The filter aside: the option/help boxes, the chips, and the search bar with its own UI state.
 * Filter *actions* (what a search hit or chip does) live in table.ts beside the table's handlers.
 */
import { iconNamed, loadoutIcon, weaponIconByName, echoLabelHtml } from "../ui/icons.js";
import { README } from "../ui/readme.js";
import { settingsBox, closedHelp, toggleHelp } from "../ui/options.js";
import { TUNE_BREAK_ENEMY } from "../../resonators/tunebreak.js";
import { scopedKey, weaponBase, echoLabel, echoPicks, axisOpen, AXES } from "../../solve/solver.js";
import type { Axis, ScopedCompare } from "../../solve/solver.js";
import { TEAMS, RESONATOR_HUE, filters, resonatorFilters, OPTION_FILTER_MAPS, tagOwner, parseTag, joinTag, roleWord, tagText, memberBare, bareTag, rankTag, comparable, pinnedRows, rowFromKey } from "../model.js";
import type { ResonatorFilter, OptionKind } from "../model.js";
import { esc, CLICK } from "../ui/dom.js";
import { BANNERS, bannerFocus, bannerUrl, memberOfId } from "../ui/banners.js";

const app = document.getElementById("app")!;

/* ---------------------------------------------------------------------------------- search */

let searchText = "";
/** Which hit the keys have walked to, an index into `searchHits()` — -1 while the bar itself holds
 *  the highlight, where the first hit is what Enter takes anyway. Reset by every keystroke, since
 *  the list is rebuilt. */
let searchAt = -1;
export type SearchKind = "resonator" | OptionKind | "compare";
/** One offer in the list. `axis`/`resonator` are the compares' own — what `setCompare` needs, since
 *  their `value` is the chip's wording ("Qingxiao Sequences") rather than anything to filter on. */
export interface SearchHit { kind: SearchKind; value: string; axis?: Axis; resonator?: string }

export function focusSearch(): void {
  const search = document.querySelector<HTMLInputElement>("#optionSearch");
  if (!search) return;
  search.focus({ preventScroll: true });
  search.setSelectionRange(search.value.length, search.value.length);
}

export function clearSearch(): void {
  searchText = "";
  searchAt = -1;
  const input = document.querySelector<HTMLInputElement>("#optionSearch");
  if (input) input.value = "";
  const box = document.getElementById("searchResults");
  if (box) box.innerHTML = "";
}

/** Every name the search can offer — picks a table cell could also set, plus the compares a name
 *  menu would open for whoever is already shown. */
function searchCandidates(): SearchHit[] {
  const seen = new Set<string>();
  const out: SearchHit[] = [];
  const add = (kind: SearchKind, value: string, rest: Partial<SearchHit> = {}): void => {
    // a filter already set (either mode) is its chip's to change, never offered again
    const pool = kind === "resonator" ? resonatorFilters : kind === "compare" ? null : OPTION_FILTER_MAPS[kind];
    if (!value || seen.has(`${kind}|${value}`) || pool?.has(value)) return;
    seen.add(`${kind}|${value}`);
    out.push({ kind, value, ...rest });
  };
  for (const members of Object.values(TEAMS)) {
    for (const m of members) {
      // their resonator chip, in the role this team fields them
      add("resonator", memberBare(m));
      if (axisOpen(m, filters, "echoes")) for (const e of echoPicks(m, members)) add("echo", echoLabel(m.loadout,
        m.loadout.echoLoadouts[e]!));
    }
  }
  // a shown resonator also offers every compare their own name menu would, worded as the chip it
  // makes ("Qingxiao Sequences") — one already open is left to that chip to close
  for (const name of new Set([...resonatorFilters].filter(([, mode]) => mode === "include")
      .map(([key]) => tagOwner(key)))) {
    for (const axis of AXES) {
      // refines are the Weapon column's own, opened from a weapon cell rather than by name
      if (axis === "refines" || filters[axis].includes(name) || !comparable(name, axis)) continue;
      add("compare", `${name} ${AXIS_LABEL[axis]}`, { axis, resonator: name });
    }
  }
  return out;
}

/** How well a name answers what has been typed, as the key the hits sort on — lower is better,
 *  null for no match at all. A run of the text outright is the close match, ranked by where the
 *  run starts. Failing that the letters are taken one at a time, in order but anywhere in the
 *  name and with the ones it hasn't got skipped over: two that land is a match ("qy" for Qiuyuan,
 *  "sk" for Shorekeeper, "fro" for Phrolova on its r and o), ranked after every close one, by how
 *  many landed and then how tightly they sit. Two is the floor because one letter alone would
 *  name half the roster. */
function searchRank(value: string, text: string): [number, number, number] | null {
  const name = value.toLowerCase();
  const at = name.indexOf(text);
  if (at !== -1) return [0, 0, at];
  let hit = 0, i = -1, from = -1, to = -1;
  for (const ch of text) {
    const found = name.indexOf(ch, i + 1);
    if (found < 0) continue;
    [i, to, hit] = [found, found, hit + 1];
    if (from < 0) from = found;
  }
  return hit < 2 ? null : [1, text.length - hit, to - from];
}

/** Each resonator by their name, for the search's `altName` and `release`. */
const RESONATORS = new Map(Object.values(TEAMS).flat().map((m) => [m.name, m.loadout.resonator] as const));

/** How many teams field each resonator in each role, by `memberBare` ("Phrolova (main)", "Phrolova"). */
const ROLE_TEAMS = new Map<string, number>();
for (const m of Object.values(TEAMS).flat()) {
  const bare = memberBare(m);
  ROLE_TEAMS.set(bare, (ROLE_TEAMS.get(bare) ?? 0) + 1);
}
/** The teams a resonator hit's role has, 0 for any other hit. */
const roleTeams = (c: SearchHit): number => (c.kind === "resonator" ? ROLE_TEAMS.get(bareTag(c.value)) ?? 0 : 0);

/** Two search ranks in the order they sort, the better first. */
function byRank(a: readonly number[], b: readonly number[]): number {
  for (let i = 0; i < a.length; i++) if (a[i] !== b[i]) return a[i]! - b[i]!;
  return 0;
}

export function searchHits(): SearchHit[] {
  const text = searchText.trim().toLowerCase();
  if (!text) return [];
  return searchCandidates()
    .map((c) => {
      // a resonator's hits are matched on their alternate name too (never shown); equal matches go newest release
      // first, then their own name before an alternate. A tag matches as it reads ("(main)", `tagText`)
      const owner = c.kind === "compare" ? c.resonator! : c.kind === "resonator" ? tagOwner(c.value) : "";
      const res = RESONATORS.get(owner), alt = res?.altName;
      const shown = c.kind === "resonator" ? tagText(c.value) : c.value;
      const ranks = [searchRank(shown, text), alt ? searchRank(alt + shown.slice(owner.length), text) : null]
        .flatMap((r, viaAlt) => (r ? [[...r, -(res?.release ?? 0), viaAlt]] : [])).sort(byRank);
      return { ...c, rank: ranks[0] };
    })
    .filter((c): c is typeof c & { rank: number[] } => c.rank !== undefined)
    // equal matches put the role with more teams first (Phrolova's mdps, Anna's subdps)
    .sort((a, b) => byRank(a.rank, b.rank) || roleTeams(b) - roleTeams(a) || a.value.localeCompare(b.value))
    .slice(0, 10);
}

/** Walk the highlight `step` places and redraw. The bar itself is the place before the first hit,
 *  so walking past either end lands back on it with nothing highlighted, and one more step on
 *  comes round to the other end of the list. */
export function cycleSearch(step: number): void {
  const n = searchHits().length;
  if (!n) return;
  searchAt = (searchAt + 1 + step + n + 1) % (n + 1) - 1;
  drawSearch();
  document.querySelector(".sresult.sel")?.scrollIntoView({ block: "nearest" });
}

/** The hit Enter acts on: whichever Tab walked to, else the first. */
export const searchChoice = (): SearchHit | undefined =>
  searchHits()[searchAt < 0 ? 0 : searchAt];

export function drawSearch(): void {
  const box = document.getElementById("searchResults");
  if (box) box.innerHTML = searchResults();
}

function searchResults(): string {
  if (!searchText.trim()) return "";
  const KIND_LABEL: Record<SearchKind, string> = {
    resonator: "Resonator", echo: "Echo", build: "Build", compare: "Compare",
  };
  const hits = searchHits();
  if (!hits.length) return `<div class="sresult none">no matches</div>`;
  return hits.map(({ kind, value, axis, resonator }, i) => {
    const hue = (kind === "resonator" ? RESONATOR_HUE.get(tagOwner(value))
      : kind === "compare" ? RESONATOR_HUE.get(resonator ?? "") : undefined) ?? TUNE_BREAK_ENEMY.color;
    // one target, not two halves: a result is only ever added to the pool, and the chip it makes
    // is where it is taken back off
    return `<button type="button" `
      + `class="sresult${i === searchAt ? " sel" : ""}" data-kind="${kind}" data-value="${esc(value)}"`
      + (axis ? ` data-axis="${axis}"` : "")
      + (resonator ? ` data-resonator="${esc(resonator)}"` : "")
      + ` style="--mem:${hue}"`
      + ` title="${kind === "compare" ? `Compare ${esc(resonator ?? "")}'s `
        + `${esc(AXIS_LABEL[axis!].toLowerCase())}` : `Add ${esc(kind === "resonator" ? tagText(value) : value)} `
          + `to the filters`}. The chip it makes is where `
          + `it comes back off.">`
      + `<span class="sact inc"><span `
        + `class="sname">${filterHtml(kind, value, resonator)}<span class="skind">`
          + `${KIND_LABEL[kind]}</span></span></span></button>`;
  }).join("");
}

/* ---------------------------------------------------------------------------- filter aside */

/* ---------------------------------------------------------------------------- filter aside */

export function comparisonFilters(): string {
  // the tip is a `lead` line, left out of the README's measured width (`fitSide()`)
  const note = (id: string, label: string, lines: string[], lead: string[]) => {
    const open = !closedHelp.has(id);
    return `<div class="tcopt note${open ? " open" : ""}" data-note="${id}"><div class="tcopt-head">`
      + `<button type="button" class="tcopt-name" data-help="${id}" aria-expanded="${open}">`
      + `${esc(label)}<span class="arrow">›</span></button></div>`
      + `<div class="tcopt-desc"${open ? "" : " hidden"}>`
      + `<ul>${lead.map((l) => `<li class="lead">${l}</li>`).join("")}`
      + `${lines.map((l) => `<li>${l}</li>`).join("")}</ul></div></div>`;
  };
  return `<div class="tcfilters">
    <div class="tcfilter-row note">
      ${note("readme", "README", README,
        [`<span class="readme-tip">${CLICK} on a Resonator Cell to compare and filter!</span>`])}
      ${settingsBox({ cost: filters.cost, open: !closedHelp.has("settings"), mode: true,
        matrix: filters.matrix.length > 0 })}
      <div class="tcsearchrow">
        <div class="tcsearch">
          <input id="optionSearch" type="search" placeholder="Search resonator or comparison..."
            autocomplete="off" spellcheck="false" value="${esc(searchText)}">
          <div class="tcsearch-results" id="searchResults">${searchResults()}</div>
        </div>
        ${resonatorChips()}
        ${bannersHtml()}
      </div>
    </div>
  </div>`;
}

/** The banner tabs under the search bar while no filter is set: each resonator's art from its top edge, the title in
 *  their colour. A click shows their teams under the cost (table.ts, `costTag`). */
function bannersHtml(): string {
  const unfiltered = [...Object.values(OPTION_FILTER_MAPS), resonatorFilters].every((m) => m.size === 0) &&
    filters.scoped.length === 0 && AXES.every((a) => !filters[a].length);
  if (!unfiltered) return "";
  const tabs = BANNERS.flatMap(({ id, title, subs = [] }) => {
    const m = memberOfId(id);
    const url = m && bannerUrl(m.loadout.resonator);
    if (!m || !url) return [];
    const arrow = `<span class="arrow">›</span>`;
    // one piece of art under every box, each cutting out its own strip (index.css `.bannerset`), framed on its subject
    // (`--fx`); absolute, as a url() in a custom property resolves against the sheet that uses it, not the page
    const art = new URL(url, document.baseURI).href;
    return [`<div class="bannerset" style="--mem:${m.color};--art:url('${art}');--fx:${bannerFocus(id)}">`
      + `<button type="button" class="banner" data-banner="${id}">`
      + `<span class="banner-title">${esc(title)}${arrow}</span></button>`
      + subs.map((s, k) => `<button type="button" class="banner sub" data-banner="${id}" data-sub="${k}">`
        + `<span class="banner-title">`
            + `${esc(s.title)}${arrow}</span></button>`).join("")
      + `</div>`];
  });
  return tabs.length ? `<div class="banners">${tabs.join("")}</div>` : "";
}

export const AXIS_LABEL: Record<Axis, string> = {
  weapons: "Weapons", echoes: "Sonatas", mainstats: "Mainstats", substats: "Substat Investment",
  sequences: "Sequences", refines: "Weapon Refines",
};

export const scopedLabel = (s: ScopedCompare): string =>
  s.on === "sequence" ? `${s.resonator} S${s.value}` : s.on === "refine" ? `${s.resonator} R${s.value}` : s.value;

/** A hidden cost chip's key (`buildFilters`, a rank show's `scopedKey`) as its tag: "Denia S0R1". */
const buildText = (key: string): string => {
  const [resonator, , value] = key.split("~");
  return rankTag(resonator!, value!);
};
/** A filter as the table shows it: the resonator behind their portrait at their level and rank
 *  ("Qiuyuan S2R1 (main)"), and any other weapon they wear behind its art at its rank. `roles` false leaves off
 *  the role word (`roleWord`), for a rank show, which stands in every role. */
function filterHtml(kind: SearchKind, value: string, resonator = "", roles = true): string {
  if (kind === "echo") return echoLabelHtml(value, esc);
  if (kind === "build") return filterHtml("resonator", buildText(value), "", false);
  if (kind === "compare") return iconNamed(resonator) + esc(value);
  const t = parseTag(value), word = roles ? roleWord(value) : "";
  // the role word greyed after the rest, in one span so it sits a space off rather than a flex gap
  const role = (text: string): string => (word ? `<span>${esc(text)} <span class="tagrole">(${word})</span></span>`
    : esc(text));
  if (!t.part || /^R\d$/.test(t.part)) {
    return iconNamed(t.owner) + role(value.slice(0, t.mdps ? -" (main)".length : undefined));
  }
  return `${iconNamed(t.owner)}${esc(joinTag(t.owner, t.sequence, ""))}${weaponIconByName(t.part)}${role(t.part)}`;
}

/** One chip per filter set and per compare, in Shown/Hidden sections, plus Clear Filters — then
 *  the pinned rows under it, with a Clear Pins of their own. */
function resonatorChips(): string {
  const inc: string[] = [], exc: string[] = [];
  const bucket = (mode: ResonatorFilter): string[] => (mode === "include" ? inc : exc);
  const MODE_TITLE: Record<ResonatorFilter, string> = { include: "these", exclude: "none of these" };
  for (const [name, mode] of resonatorFilters) {
    bucket(mode).push(`<button type="button" class="rchip" data-resonator="${esc(name)}"`
      + ` style="--mem:${RESONATOR_HUE.get(tagOwner(name)) ?? TUNE_BREAK_ENEMY.color}"`
      + ` title="${esc(tagText(name))} — teams fielding ${MODE_TITLE[mode]}. ${CLICK} to remove.">`
      + `${filterHtml("resonator", name)}</button>`);
  }
  for (const [kind, map] of Object.entries(OPTION_FILTER_MAPS) as [OptionKind, Map<string, ResonatorFilter>][]) {
    for (const [name, mode] of map) {
      const text = kind === "build" ? buildText(name) : name;
      bucket(mode).push(`<button type="button" class="rchip" data-kind="${kind}" data-value="${esc(name)}"`
        + (kind === "build" ? ` style="--mem:${RESONATOR_HUE.get(tagOwner(text)) ?? TUNE_BREAK_ENEMY.color}"` : "")
        + ` title="${esc(text)} — rows using ${MODE_TITLE[mode]}. ${CLICK} to remove.">`
        + `${filterHtml(kind, name)}</button>`);
    }
  }
  for (const s of filters.scoped) {
    // a cost chip: that build beside the cost's own, on the teams the resonator chips show
    if (s.on === "rank") {
      inc.push(`<button type="button" class="rchip" data-scoped="${esc(scopedKey(s))}"`
        + ` style="--mem:${RESONATOR_HUE.get(s.resonator) ?? TUNE_BREAK_ENEMY.color}"`
        + ` title="Showing ${esc(rankTag(s.resonator, s.value))} beside the cost's own build. ${CLICK} to remove.">`
        + `${filterHtml("resonator", rankTag(s.resonator, s.value), "", false)}</button>`);
      continue;
    }
    // a weapon's refines compare reads as whose and which: "[icon] Phrolova [art] Lethean Elegy Refinements"
    const weaponRefines = s.on === "weapon" && s.axis === "refines";
    inc.push(`<button type="button" class="rchip" data-scoped="${esc(scopedKey(s))}"`
      + ` style="--mem:${RESONATOR_HUE.get(s.resonator) ?? TUNE_BREAK_ENEMY.color}"`
      + ` title="Comparing ${esc(weaponRefines ? `${s.resonator}'s ${s.value}` : scopedLabel(s))}'s `
        + `${AXIS_LABEL[s.axis].toLowerCase()}. ${CLICK} to remove.">`
      + (weaponRefines
        ? `${iconNamed(s.resonator)}${esc(s.resonator)} ${weaponIconByName(s.value)}${esc(s.value)} `
          + `Refinements</button>`
        : `${iconNamed(s.resonator)}${esc(scopedLabel(s))} ${AXIS_LABEL[s.axis]}</button>`));
  }
  for (const axis of AXES) {
    for (const name of filters[axis]) {
      inc.push(`<button type="button" class="rchip" data-axis="${axis}" data-resonator="${esc(name)}"`
        + ` style="--mem:${RESONATOR_HUE.get(name) ?? TUNE_BREAK_ENEMY.color}"`
        + ` title="Comparing ${esc(name)}'s ${AXIS_LABEL[axis].toLowerCase()}. ${CLICK} to remove.">`
        + `${iconNamed(name)}${esc(name)} ${AXIS_LABEL[axis]}</button>`);
    }
  }
  // a pin is one exact row, worded by its members and built out in full on the hover
  const pins: string[] = [];
  for (const key of pinnedRows) {
    const row = rowFromKey(key);
    if (!row) continue;
    const lead = row.members.find((m) => m.mainDps) ?? row.members[0]!;
    const builds = row.members.map((m, i) => {
      const c = row.combo[i]!;
      return `${m.name} S${c.sequence}: ${weaponBase(c.weapon)} R${c.weapon.refinement}, `
        + `${echoLabel(m.loadout, c.echo)}`;
    });
    pins.push(`<button type="button" class="rchip" data-pin="${esc(key)}" style="--mem:${lead.color}"`
      + ` title="${esc(builds.join("\n"))}\nShown whatever the other filters say. ${CLICK} to unpin.">`
      + `${row.members.map((m) => loadoutIcon(m.loadout) + esc(m.name)).join(" / ")}</button>`);
  }
  const section = (label: string, chips: string[]): string =>
    (chips.length
      ? `<div class="chipsec"><span class="chiplabel">${label}</span><div class="chiprow">${chips.join("")}</div></div>`
      : "");
  const chips = section("Shown", inc) + section("Hidden", exc);
  return (chips
    ? `<div class="tcchips">${chips}<button type="button" class="clearall"><span>Clear Filters</span></button></div>`
    : "")
    + (pins.length ? `<div class="tcpins">${section("Pinned", pins)}<button type="button" `
        + `class="clearpins"><span>Clear Pins</span></button></div>` : "");
}

/* ------------------------------------------------------------------------------- handlers */

// a box's description toggles in place — a redraw would drop the scroll and every open panel
document.addEventListener("click", (e) => {
  const btn = (e.target as Element).closest<HTMLElement>(".tcopt-name");
  const id = btn?.dataset.help;
  if (!btn || !id) return;
  const box = btn.closest<HTMLElement>(".tcopt")!;
  const open = toggleHelp(id);
  box.classList.toggle("open", open);
  btn.setAttribute("aria-expanded", String(open));
  box.querySelector<HTMLElement>(".tcopt-desc")!.hidden = !open;
});
// the search bar: typing redraws only its results
document.addEventListener("input", (e) => {
  const input = e.target as HTMLInputElement;
  if (input.id !== "optionSearch") return;
  searchText = input.value;
  searchAt = -1;
  drawSearch();
});
// the results list hides on focus/click outside `.tcsearch`; a pointer press leaves it to the click
// (not every browser focuses a pressed button, and a hidden list would swallow the release)
document.addEventListener("focusin", (e) => {
  if (!(e.target as Element).closest?.(".tcsearch")) return;
  const box = document.getElementById("searchResults");
  if (box) box.hidden = false;
});
let pressing = false;
document.addEventListener("pointerdown", () => { pressing = true; }, true);
document.addEventListener("pointerup", () => { pressing = false; }, true);
document.addEventListener("click", (e) => {
  if ((e.target as Element).closest?.(".tcsearch")) return;
  const box = document.getElementById("searchResults");
  if (box) box.hidden = true;
}, true);
app.addEventListener("scroll", (e) => {
  if (!(e.target as Element).classList?.contains("tcside")) return;
  const box = document.getElementById("searchResults");
  if (box) box.hidden = true;
}, true);
document.addEventListener("focusout", (e) => {
  if (!(e.target as Element).closest?.(".tcsearch")) return;
  if ((e.relatedTarget as Element | null)?.closest?.(".tcsearch")) return;
  if (pressing) return;
  const box = document.getElementById("searchResults");
  if (box) box.hidden = true;
});
