/** The rotation markers that are never cast (START sections, SWAPIN, the entries the compiler compares) and the
 *  free-dash and free-Intro switches. */
import { Action } from "./action.js";

/** A free dash a watch found (`AUTO_DASH`), or a DASH a rotation wrote (`written`): `press` cut `dashAt` frames in for
 *  `dash`, `next` out `outAt` frames after the dash, no later than without it. `at`: the press's real cast frame. */
export interface DashFinding {
  member: string; press: string; next: string; at: number; dashAt: number; outAt: number;
  dash: string; written: boolean; inserted: boolean;
}
/** Free dashes: `on` watches for a dash that fits between a watched press and the next without the next coming out
 *  later, `insert` plays the ones found (both off: watching doubles a solve's time, so the dodges it found are written
 *  in the
 *  rotations), `log` keeps each in `found`, `strip` leaves out every DASH written in a rotation
 *  built after it is set (or, as a test on the entry before it and every one after, those it passes). */
export const AUTO_DASH: {
  on: boolean; insert: boolean; log: boolean; strip: boolean |
    ((before: Action, after: readonly Action[]) => boolean); found: DashFinding[];
} = {
  on: false, insert: false, log: false,
  strip: false, found: []
};
/** `on`: the fight opens on the leader's Intro chain, cast as though an Outro had brought them in, so a leader
 *  needs no SWAPIN chain. Off for every listed team; the clones tool (tools/clones) turns it on. */
export const FREE_INTRO = { on: false };
/* ------------------------------------------------------------------------------- the markers */
/** Opens the fight's own first seconds — the opening scramble, where a support fires their
 *  baseline skill purely to get their heals and buffs up, or somebody spends the bar they walked
 *  in holding, well before anyone has the concerto for an Intro. Every member who declares a
 *  section gets a visit, in team order, each swapping straight out into the next.
 *
 *  One marker per team position, and a section only ever plays for the position it names (see
 *  `slotPosition()`): START_FIRST for the member standing first, START_LAST for the one standing
 *  last *and* playing last — no double Intro bringing anyone's visit round after theirs. What a
 *  resonator does in the fight's first seconds depends on where they stand — the leader opens the
 *  fight, the last member is usually banking something for a visit that is still two swaps away —
 *  and the same loadout sits in different positions in different teams, so one section that fired
 *  wherever they stood could only ever describe one of those. START is the section for wherever
 *  they stand, played where no position's own section is written; a member standing in neither
 *  position with no START plays no section at all.
 *
 *  The three ignore each other: a marker opens a section alongside whatever is already open rather
 *  than closing it, so markers written back to back share one body — `START_FIRST, START_LAST,
 *  Skill, SWAP` is one section that reads the same from either position — and one written
 *  part-way through takes only the casts after it.
 *
 *  A section closes on a written SWAP, and sits on its own ahead of the chains — never inside
 *  one. */
export const START_FIRST = new Action("Start of Combat (First)");
export const START_LAST = new Action("Start of Combat (Last)");
export const START = new Action("Start of Combat");
/** The three above by the position each names (START last, standing for any), and the reverse
 *  lookup — which position a marker opens a section for, or -1 for anything that isn't one. */
export const STARTS = [START_FIRST, START_LAST, START];
export const startPosition = (action: Action): number => STARTS.indexOf(action);
/** Chain entry: on field with no Intro to cast, because nobody has outro'd yet — the visit that
 *  starts the rotation cycle. Only the team's own leader can ever use one (everyone else always
 *  arrives on somebody's Outro), so slot 1 must declare it and for slots 2 and 3 it is dead. */
export const SWAPIN = new Action("Swap In");
/** The double-Intro pre-visit's entry, as the scheduler reads it. Opened by an Intro's
 *  `.previsit()`: a second Intro this resonator needs *before* their real one — usually a main DPS
 *  banking Intro effects twice. It takes the outro that would have opened the previous
 *  resonator's visit: the owner's Intro is cast, the section's casts play, and it leaves on its
 *  written SWAP back — the previous resonator's visit is then their SWAPIN chain, whose outro
 *  hands forward for the main Intro chain. Closed by an Outro of its own instead, the handback
 *  is that real outro, the previous resonator plays their whole normal visit in between, and no
 *  SWAPIN chain is needed. */
export const DOUBLE_ENTRY = new Action("Double Intro");
/** The no-Intro chain's own first-arrival form: played in place of SWAPIN the one time a
 *  resonator arrives having never played, and only then — a leader's opening visit, or the first
 *  time a swap-out hands them the field. Every arrival after takes the ordinary SWAPIN chain. It
 *  is what `.firstIntro()` is for the other entry: a kit whose opening visit has something the loop
 *  hasn't (Hiyuki's fourth Iai, bought by being out of combat) writes it once here. Closed by an
 *  Outro of its own, or run into a `.firstIntro()` chain to share that chain's tail, exactly as
 *  SWAPIN may run into an Intro. */
export const SWAPIN_OPENER = new Action("Swap In (Opener)");
/** A chain's exit when it leaves on a written SWAP rather than an Outro — never
 *  written or played, only compared: SWAP plays in its place, and the next slot plays their
 *  SWAPIN chain, which they must declare. */
export const SWAP_EXIT = new Action("Swap Exit");
