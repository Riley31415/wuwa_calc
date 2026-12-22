import type { Resonator, Weapon } from "../../engine/def/resonator.js";
import type { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { Mainstat } from "../../echoes/mainstats.js";
import type { MainstatBuild } from "../../echoes/mainstats.js";

const TAG_DIGITS = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

// Resonator id `1ESS` (element, serial) or a mech's `710N`, in serial 21 of row N; loadout id = that * 10 + 1-4;
// weapon id `210T0SSQ` (type, serial, last digit 4-7). Changing a width breaks every saved link
const ELEMENTS = 6n, SERIALS = 21n, LOADOUTS = 4n, SEQUENCES = 7n;
const WEAPON_TYPES = 5n, WEAPON_SERIALS = 16n, WEAPON_DIGITS = 4n, REFINES = 5n;
const LOADOUT_SPAN = ELEMENTS * SERIALS * LOADOUTS;
const WEAPON_SPAN = WEAPON_TYPES * WEAPON_SERIALS * WEAPON_DIGITS;
const MEMBER_SPAN = LOADOUT_SPAN * SEQUENCES * WEAPON_SPAN * REFINES;
const TEAM_SPAN = MEMBER_SPAN ** 3n * 16n, TEAM_BITS = 72n;

// Set ids are 1-64. A gear chunk is (mainslot, 1-3 sets, main-stat build) * 3 + member slot
const SETS = 64n;
// [first id, length] of each run of echo ids; the last two are the 1.0 echoes' own ids
const MAINSLOT_SERIES = [[6000000, 512], [390077000, 64], [390080000, 64]] as const;
const MAINSLOTS = BigInt(MAINSLOT_SERIES.reduce((n, [, size]) => n + size, 0));
const SONATA_SPAN = SETS + SETS ** 2n + SETS ** 3n;
const COSTS = [{ from: Mainstat.CR4, n: 5 }, { from: Mainstat.ER3, n: 10 }, { from: Mainstat.ATK1, n: 3 }];
const LAYOUTS = [[1, 2, 2], [2, 0, 3], [1, 0, 4]];
const choose = (n: number, k: number): number => {
  let r = 1;
  for (let i = 1; i <= k; i++) r = (r * (n - k + i)) / i;
  return k > n ? 0 : Math.round(r);
};
const multisets = (c: number, k: number): number => choose(COSTS[c]!.n + k - 1, k);
const LAYOUT_SPANS = LAYOUTS.map((l) => l.reduce((n, k, c) => n * multisets(c, k), 1));
const MAINSTAT_SPAN = BigInt(LAYOUT_SPANS.reduce((a, b) => a + b, 0));
const GEAR_SPAN = MAINSLOTS * SONATA_SPAN * MAINSTAT_SPAN;
const CHUNK_SPAN = GEAR_SPAN * 3n;

const LENGTHS = [0, 1, 2, 3].map((k) => {
  let d = 0;
  while (64n ** BigInt(d) < CHUNK_SPAN ** BigInt(k)) d++;
  return Number(TEAM_BITS / 6n) + d;
});

// A code may end on two more digits, the team's rotation picks
const ROTATIONS = 16n, ROTATION_DIGITS = 2;

const MECHS = 7101, MECH_SERIAL = SERIALS - 1n;

interface CodeMember {
  loadout: Loadout;
  sequence: number;
  weapon: Weapon;
  highSubs: boolean;
  gear?: { echo: EchoLoadout; mainstat: MainstatBuild } | null;
}

interface DecodedMember {
  resonator: number;
  loadout: number;
  sequence: number;
  weapon: number;
  refinement: number;
  highSubs: boolean;
  gear: DecodedGear | null;
}
interface DecodedGear { mainslot: number; sets: number[]; mainstats: Mainstat[] }

const digits = (n: bigint, count: number): string => {
  let out = "";
  for (let i = 0; i < count; i++) {
    out = TAG_DIGITS[Number(n & 63n)] + out;
    n >>= 6n;
  }
  return out;
};

const fits = (what: string, v: number, lo: number, hi: number): bigint => {
  if (!Number.isInteger(v) || v < lo || v > hi) throw new Error(`team code: ${what} ${v} is outside ${lo}-${hi}`);
  return BigInt(v - lo);
};

// Combinatorial number system: `v + i` makes the sorted multiset strictly increasing
const rankOf = (vs: number[]): number => vs.reduce((r, v, i) => r + choose(v + i, i + 1), 0);
const unrank = (r: number, k: number): number[] => {
  const out: number[] = [];
  for (let i = k - 1; i >= 0; i--) {
    let w = i;
    while (choose(w + 1, i + 1) <= r) w++;
    r -= choose(w, i + 1);
    out.unshift(w - i);
  }
  return out;
};

function resonatorSlot({ id, name }: Resonator): bigint {
  if (id >= 7000) return fits(`${name}'s id`, id, MECHS, MECHS + Number(ELEMENTS) - 1) * SERIALS + MECH_SERIAL;
  return fits(`${name}'s element`, Math.floor(id / 100) % 10, 1, Number(ELEMENTS)) * SERIALS
    + fits(`${name}'s serial`, id % 100, 1, Number(MECH_SERIAL));
}
function resonatorAt(slot: bigint): number {
  const row = Number(slot / SERIALS), serial = slot % SERIALS;
  return serial === MECH_SERIAL ? MECHS + row : 1101 + row * 100 + Number(serial);
}

function gearOf(echo: EchoLoadout, build: MainstatBuild): bigint {
  const id = echo.mainslot.id;
  let mainslot = 0n, series = 0;
  for (; series < MAINSLOT_SERIES.length; series++) {
    const [base, size] = MAINSLOT_SERIES[series]!;
    if (id >= base && id < base + size) break;
    mainslot += BigInt(size);
  }
  if (series === MAINSLOT_SERIES.length)
    throw new Error(`team code: ${echo.mainslot.name}'s id ${id} is in no echo series`);
  mainslot += BigInt(id - MAINSLOT_SERIES[series]![0]);
  const [a, b, c] = echo.sets.map((s) => fits(`${s.name}'s set`, s.id, 1, 64));
  const sonata = c !== undefined ? SETS + SETS ** 2n + (a! * SETS + b!) * SETS + c
    : b !== undefined ? SETS + a! * SETS + b : a!;
  const byCost = COSTS.map((cost) => build.slots.filter((s) => s >= cost.from && s < cost.from + cost.n)
    .map((s) => s - cost.from).sort((x, y) => x - y));
  const layout = LAYOUTS.findIndex((l) => l.every((k, i) => k === byCost[i]!.length));
  if (layout < 0) throw new Error(`team code: ${build.name} is no 43311, 44111 or 41111 build`);
  const inLayout = byCost.reduce((r, vs, i) => r * multisets(i, vs.length) + rankOf(vs), 0);
  const mainstat = LAYOUT_SPANS.slice(0, layout).reduce((a, b) => a + b, 0) + inLayout;
  return (mainslot * SONATA_SPAN + sonata) * MAINSTAT_SPAN + BigInt(mainstat);
}

function readGear(g: bigint): DecodedGear {
  let mainstat = Number(g % MAINSTAT_SPAN);
  g /= MAINSTAT_SPAN;
  let sonata = g % SONATA_SPAN;
  let mainslot = Number(g / SONATA_SPAN), series = 0;
  while (mainslot >= MAINSLOT_SERIES[series]![1]) mainslot -= MAINSLOT_SERIES[series++]![1];
  mainslot += MAINSLOT_SERIES[series]![0];
  let sets: bigint[];
  if (sonata < SETS) sets = [sonata];
  else if (sonata < SETS + SETS ** 2n) {
    sonata -= SETS;
    sets = [sonata / SETS, sonata % SETS];
  } else {
    sonata -= SETS + SETS ** 2n;
    sets = [sonata / SETS ** 2n, (sonata / SETS) % SETS, sonata % SETS];
  }
  let layout = 0;
  while (mainstat >= LAYOUT_SPANS[layout]!) mainstat -= LAYOUT_SPANS[layout++]!;
  const mainstats: Mainstat[] = [];
  for (let i = COSTS.length - 1; i >= 0; i--) {
    const k = LAYOUTS[layout]![i]!, span = multisets(i, k);
    mainstats.unshift(...unrank(mainstat % span, k).map((v) => (v + COSTS[i]!.from) as Mainstat));
    mainstat = Math.floor(mainstat / span);
  }
  return { mainslot, sets: sets.map((s) => Number(s) + 1), mainstats };
}

export function teamCode(members: readonly CodeMember[], matrix: boolean, rotations: number[] | null = null): string {
  if (members.length !== 3) throw new Error(`team code: ${members.length} members, expected 3`);
  let team = 0n, flags = matrix ? 1n : 0n;
  members.forEach(({ loadout, sequence, weapon, highSubs }, i) => {
    const r = loadout.resonator.id, w = weapon.id;
    const place = fits(`loadout ${loadout.id}'s place`, loadout.id - r * 10, 1, 4);
    const slot = resonatorSlot(loadout.resonator) * LOADOUTS + place;
    const type = fits(`${weapon.name}'s type`, Math.floor(w / 10000) % 10, 1, 5);
    const wSerial = fits(`${weapon.name}'s serial`, Math.floor(w / 10) % 100, 1, 16);
    const digit = fits(`${weapon.name}'s last digit`, w % 10, 4, 7);
    const wSlot = (type * WEAPON_SERIALS + wSerial) * WEAPON_DIGITS + digit;
    const member = ((slot * SEQUENCES + fits("sequence", sequence, 0, 6)) * WEAPON_SPAN + wSlot) * REFINES
      + fits(`${weapon.name}'s rank`, weapon.refinement, 1, 5);
    team = team * MEMBER_SPAN + member;
    if (highSubs) flags |= 2n << BigInt(i);
  });
  const chunks = members.flatMap(({ gear }, slot) => (gear ? [gearOf(gear.echo, gear.mainstat) * 3n + BigInt(slot)]
    : []));
  const gear = chunks.reduceRight((rest, chunk) => rest * CHUNK_SPAN + chunk, 0n);
  const played = rotations?.reduce((n, r) => n * ROTATIONS + fits("rotation", r, 0, Number(ROTATIONS) - 1), 0n);
  return digits(team * 16n + flags, Number(TEAM_BITS / 6n)) + digits(gear,
    LENGTHS[chunks.length]! - Number(TEAM_BITS / 6n)) + (played === undefined ? "" : digits(played, ROTATION_DIGITS));
}

interface DecodedTeam { members: DecodedMember[]; matrix: boolean; rotations: number[] | null }

export function readTeamCode(text: string): DecodedTeam | null {
  const teamDigits = Number(TEAM_BITS / 6n), valid = /^[A-Za-z0-9_-]*$/;
  if (text.length < teamDigits || !valid.test(text.slice(0, teamDigits))) return null;
  const read = (part: string): bigint => [...part].reduce((n, c) => (n << 6n) | BigInt(TAG_DIGITS.indexOf(c)), 0n);
  let rotations: number[] | null = null;
  if (LENGTHS.includes(text.length - ROTATION_DIGITS) && valid.test(text)) {
    const played = read(text.slice(-ROTATION_DIGITS));
    rotations = [2n, 1n, 0n].map((i) => Number((played / ROTATIONS ** i) % ROTATIONS));
    text = text.slice(0, -ROTATION_DIGITS);
  }
  const found = LENGTHS.indexOf(text.length);
  const chunks = found < 0 || !valid.test(text.slice(teamDigits)) ? 0 : found;
  let team = read(text.slice(0, teamDigits)), rest = chunks ? read(text.slice(teamDigits)) : 0n;
  if (team >= TEAM_SPAN) return null;
  const flags = team % 16n;
  team /= 16n;
  const members: DecodedMember[] = [];
  for (let i = 2; i >= 0; i--) {
    let m = team % MEMBER_SPAN;
    team /= MEMBER_SPAN;
    const refinement = Number(m % REFINES) + 1;
    m /= REFINES;
    const wSlot = m % WEAPON_SPAN;
    m /= WEAPON_SPAN;
    const sequence = Number(m % SEQUENCES);
    const slot = m / SEQUENCES;
    const place = Number(slot % LOADOUTS) + 1, resonator = resonatorAt(slot / LOADOUTS);
    const weapon = 21000000 + Number(wSlot / (WEAPON_SERIALS * WEAPON_DIGITS) + 1n) * 10000
      + Number((wSlot / WEAPON_DIGITS) % WEAPON_SERIALS + 1n) * 10 + Number(wSlot % WEAPON_DIGITS + 4n);
    members.unshift({ resonator, loadout: place, sequence, weapon, refinement,
      highSubs: (flags & (2n << BigInt(i))) !== 0n, gear: null });
  }
  const gear: (DecodedGear | null)[] = [null, null, null];
  for (let k = 0; k < chunks; k++) {
    const chunk = rest % CHUNK_SPAN;
    rest /= CHUNK_SPAN;
    const slot = Number(chunk % 3n);
    if (gear[slot]) return { members, matrix: (flags & 1n) !== 0n, rotations };
    gear[slot] = readGear(chunk / 3n);
  }
  if (rest !== 0n) return { members, matrix: (flags & 1n) !== 0n, rotations };
  for (let i = 0; i < 3; i++) members[i]!.gear = gear[i]!;
  return { members, matrix: (flags & 1n) !== 0n, rotations };
}
