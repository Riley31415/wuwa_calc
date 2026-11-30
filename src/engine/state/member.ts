/** `TeamMember`: one slot's pools, bars, cooldowns, position and per-fight scratch. */
import type { Gear, GlobalHook } from "../def/gear.js";
import type { Resonator, Mainslot } from "../def/resonator.js";
import { Pool } from "./pool.js";
import type { PoolSnapshot } from "./pool.js";
import type { Cooldown, Action } from "../def/action.js";
import { statRow } from "./row.js";
import type { StatRow, StatEntry } from "./row.js";
import { noteMutation, ctx, recordApplied, dryLog } from "./runtime.js";
import type { GainAdd } from "./runtime.js";
import type { Position, StatKey } from "../def/stats.js";
import type { Delays } from "../def/actiondef.js";

/** A piece a variant wears (`to`) in place of one the build wears (`from`). */
export type PieceSwap = readonly [from: Gear, to: Gear];
/** A slot's main-stat variants' constant bases for one action tag word, and per variant the
 *  indices where that base differs from the real build's — the only stats a variant's row can
 *  differ in (see `evaluate()`). */
export interface VariantBases {
  bases: StatRow[]; diffs: number[][];
  /** Every index any variant's diff holds, and per variant whether its diff moves `Stat.AddMv`. */
  union: number[]; addMv: boolean[];
}
export interface VariantAt extends VariantBases {
  /** What the last part scored under this tag word read, and each variant's damage factors there —
   *  and the one before it, for parts that take turns. */
  memo: VariantMemo | null;
  memo2: VariantMemo | null;
}
/** Each variant's damage factors (the real build's last) and whether it deals otherwise, with every
 *  input they were read off; `out` is their scores at motion value `mv`, the last one scored. */
export interface VariantMemo {
  scaling: number | null; eff: StatRow; pre: StatRow; index: number[]; value: number[]; length: number;
    factors: Float64Array; dealt: boolean[];
  mv: number; out: number[] | null;
  /** The constant base the finished row was built on, and whether nothing was written ahead of it. */
  base: StatRow | null; zeroPre: boolean;
  /** The variants it found banking a resource otherwise — flagged unsafe again on every run reusing it. */
  unsafe: number[];
  /** The real build's own average at `mv`, beside `out`. */
  primary: number;
}
/** A cooldown-gated press of a visit, and how many frames after the handoff it comes up. */
export interface VisitGate { cd: Cooldown; offset: number; press: string; use?: number; }

export interface MemberSnapshot { pool: PoolSnapshot; castHooks: Set<GlobalHook>; hitHooks: Set<GlobalHook>;
  forte: number[]; concerto: number; }
/** `planned` brought `bank` frames sooner, none before the handoff. */
function sooner(planned: readonly VisitGate[], bank: number): VisitGate[] {
  return planned.map((g) => ({ ...g, offset: g.offset - Math.min(bank, g.offset) }));
}
/** `learned`, then each planned gate on a cooldown it never used. */
function withUnlearned(learned: readonly VisitGate[], planned: readonly VisitGate[]): VisitGate[] {
  const out = [...learned];
  for (const g of planned) if (!learned.some((l) => l.cd === g.cd)) out.push(g);
  return out;
}
/** The gate of `list` for `press`'s `use`th reach of it, if any. */
function gateOf(list: readonly VisitGate[], press: string, use: number): VisitGate | undefined {
  for (const g of list) if (g.press === press && g.use === use) return g;
  return undefined;
}
/** Where every Gear's mutable facts actually live — never on the Gear itself. */
export class TeamMember {
  name: string;
  /** The delays their rotation plays at (`Rotation.withDelays()`), null for the defaults. */
  delays: Delays | null = null;
  /** Position on the team — the enemy is last (`MEMBERS - 1`). What the grant records credit by. */
  index = 0;
  /** Whichever Resonator is actually equipped here — set once, by Resonator's own combatStart,
   *  the moment it's equip()-ped. Attribute/energy/name all live on it, not duplicated here; null
   *  only in the brief window between constructing a State (from bare names) and equip()ping
   *  each member's own Resonator. */
  resonator: Resonator | null = null;
  /** Whichever Mainslot echo is equipped here — cached by `equip()` rather than re-found by
   *  scanning this member's whole held set every time an echo's cast resolves. Set once at team
   *  setup, like `resonator` above. */
  mainslot: Mainslot | null = null;
  /** Gauges moved outside any row of this member's (a tick, a teammate's energy share), carried to
   *  their next one. Trace-only. */
  background: GainAdd[] = [];
  /** Generic forte gauges — a resonator assigns its own meaning onto whichever fits its kit
   *  (Jingran's Qi is forte 1, his Mingfire is forte 2). Real numeric bars, not stacking Buffs:
   *  nothing here caps at a Buff's own maxStacks, and there's no revoke-at-0 — a kit clamps its
   *  own ceiling itself (see `setForte()`/`addForte()`). Five slots, matching stats.ts's own
   *  Resource.Forte1-5. */
  forte: [number, number, number, number, number] = [0, 0, 0, 0, 0];
  /** Running totals, banked automatically by evaluate() itself off each press and whatever its
   *  hooks added (`addGain()`) — no kit ever writes to these directly, the same way none writes
   *  `forte`. Energy starts the fight full (Resonator's own combatStart). */
  energy = 0;
  concerto = 0;
  /** Per cooldown this member has drawn on: the charges standing, and the frame the next one comes
   *  back (Infinity while full). Written only between actions and by kit hooks outside dry runs,
   *  so no fight snapshot carries it. */
  cooldowns = new Map<Cooldown, { charges: number; next: number; }>();
  /** The rotation chain this member is playing now (rotation.ts's `runChain`), null outside one. */
  visitChain: object | null = null;
  /** What this member's next press follows (`after()`/`notAfter()`): their last press of the visit (OFF_FIELD
   *  ones aside), or what an effect stood in for it (`chainAs()`, a summon echo's press before) — null on arriving. */
  lastPress: Action | null = null;
  /** Their last press as cast, whatever the chain follows in its place (`previousCast()`). */
  lastCast: Action | null = null;
  /** What the press being cast hands its place in the chain to (`chainAs()`), null where it keeps it. */
  chainKept: Action | null = null;
  /** Where they stand (`grounded()`/`midair()`), null while despawned; and the real frame their
   *  last press (OFF_FIELD ones aside) ends, `DESPAWN_TIME` past which they despawn. */
  position: Position | null = null;
  endsAt = -Infinity;
  /** The frame the field was last handed to this member, and the visit that handed it — a repeating
   *  schedule always follows one visit with the same next one, so that visit names this one. */
  handoffAt = -1;
  /** Game frame this member's transform window ends (`transformFrames`): nobody swaps or intros into them before it. */
  transformUntil = -Infinity;
  /** Real frame (the timer runs through time stop) before which nobody swaps back into this member: 60f
   *  from leaving the field, unless they left during their Intro; an Intro into them clears it. */
  swapReadyAt = -Infinity;
  private handoffKey: object | null = null;
  /** Per handing visit, how long after the handoff each cooldown-gated press of this member's
   *  visit came up — first reached, before any wait — read at the next handoff from that visit to
   *  hold it until the press would land ready (`handoffShortfall`). */
  private gates = new Map<object, VisitGate[]>();
  private gateSeen = new Set<object>();
  /** How many times this visit has reached each gated press so far. */
  private gateUses = new Map<string, number>();
  private gatePrev: VisitGate[] = [];
  /** The running record the ER requirement is solved off (gauges.ts's `erWindow`): the open
   *  window's gains — what the constant ER scales (`erA`: the hits' own and teammates' halves, at
   *  100%) and the rest (`erB`: the ER buffs' share, flat gains) — and each closed one as `[erA, erB, a, b]`,
   *  `a`/`b` the same split of the step that may have spent the bar. Solved for rather than measured
   *  off the bar, so the requirement does not move with the spread's own ER rolls. */
  erA = 0;
  erB = 0;
  erWindows: number[] = [];
  /** The same windows as the Energy Regen label breaks them down: this member's own hits at 100%
   *  (`erHit`), their flat gains (`erFlat`), and each teammate's half by team position (`erGot`) —
   *  the open one here, and each closed one in `erParts` beside its `erWindows` entry, the spending
   *  step's own gains in and its spend apart. */
  erHit = 0;
  erFlat = 0;
  erGot: number[] = [];
  erParts: { hit: number; flat: number; got: number[]; spend: number; }[] = [];
  /** The constant ER this build actually wears, stamped after equipping. A Liberation that needs
   *  more than this is one the bar never filled, and `runTeam` re-equips rather than finish a run
   *  on a build that cannot cast what its rotation lists. */
  constEr = 0;
  /** The constant ER a traced run's Energy column reads at — the requirement exactly, set by
   *  teamrun.ts's `runTeamInner` — and that bar, banked beside `energy` the same way with only the
   *  constant ER's share differing. -1: the column reads `energy` itself. */
  shownEr = -1;
  shownEnergy = 0;
  /** The largest requirement any of this member's energy spends has asked for so far — the
   *  opener's included, since a cast the build cannot pay for is wrong wherever in the fight it falls. */
  erWorst = 0;
  /** The requirement as each energy spend left it, in order (`erWorst` is their largest):
   *  what `deriveRun` checks another constant ER against, which a constant shift leaves unmoved. */
  erWants: number[] = [];
  /** Whether a Liberation short of its bar should abandon the run for this member — set only while
   *  they have a higher ER tier left to wear. At the top there is nothing to re-equip, so the run
   *  finishes and `shortOf` (teamrun.ts) reports the shortfall instead. */
  erGuard = false;

  /** How many `everyOther()` presses (rotation.ts) this member has reached — the count that decides
   *  whether the next one plays or is skipped. One running count, not one per row, and the State
   *  is new each run, so a fight always starts on a play. */
  everyOther = 0;
  stacks = new Pool();
  /** Exactly the gear in `stacks` that declares an `updateGlobal` (`castHooks`) or a `hitGlobal`
   *  (`hitHooks`), kept in lockstep by the four mutators below. `evaluate()` walks every slot's own
   *  global hooks on *every* cast and hit, and only about one gear in twenty-five has one. Insertion
   *  order matches `stacks`' own (all are written in the same call, and neither a re-`set` nor a
   *  re-`add` moves an existing entry), so the hooks still run in the order they always did. */
  castHooks = new Set<GlobalHook>();
  hitHooks = new Set<GlobalHook>();
  /** Whatever was `equip()`-ped onto this member at team setup — their resonator and its talents,
   *  weapon, mainslot echo, sonata pieces, mainstat/substat rolls. Held in `stacks` like anything
   *  else (that's how their applyStats() runs), but it's gear, not a buff their kit put up, so the
   *  report's own "what's on this resonator" panel leaves it out (see `heldLocal` in evaluate()).
   *  `equip()` is the only thing that writes here, and it's the only way gear is ever granted. */
  equipped = new Set<Gear>();
  entries: StatEntry[] = [];
  /** Running sum per *scoped* stat key ("Dmg Bonus:Fusion" kept apart from "Dmg Bonus"), kept in
   *  lockstep with `entries` (same push site in `addStat()`, same reset in `evaluate()`). Only the
   *  report's own trace panels read this, so it's filled on the traced path only — `get()` and the
   *  damage formula both read `effective` below instead. */
  totals = new Map<StatKey, number>();
  /** Running sum per stat with every scope *that matches the action being evaluated* already
   *  folded in — so `get(Stat.DmgBonus)` on a Fusion Basic Attack is one read, not a re-sum of
   *  "Dmg Bonus" + "Dmg Bonus:Fusion" + "Dmg Bonus:Basic" behind three freshly-built key strings.
   *  Written by `pushStat()`, which knows the tag before it's been concatenated into a key and can
   *  test it against the action's own tags directly. Indexed by `STAT_INDEX`, not keyed by the
   *  stat string. Replaced (not cleared) each action, so a snapshot can keep the one it was built
   *  with at zero copying cost. */
  effective: StatRow = statRow();
  /** What every held Gear's `constantStats` adds up to for this slot, per action tag word (the
   *  scopes that match), in `effective`'s own shape — built the first time each tag word is seen
   *  and added into `effective` in one pass every action after (see `evaluate()`). Cleared when
   *  `ctx.constVersion` moves on. */
  constBase = new Map<number, StatRow>();
  constBaseVersion = -1;
  /** The last tag word's `constBase` and `variantAt` entries, read ahead of the maps (-1: none). */
  lastBaseTag = -1;
  lastBase: StatRow | null = null;
  lastAtTag = -1;
  lastAt: VariantAt | null = null;
  /** Builds re-scored on every action alongside this member's own (`evaluate()`), each as the
   *  constant-stat pieces it wears in place of the build's: a main stat, a set's 2pc, the substat tier
   *  its ER puts it on. Nothing else in the fight changes, such a piece only ever feeding its wearer. */
  variants: PieceSwap[][] = [];
  /** Per variant, the ER rolls its tier was chosen for — checked after the run against what the
   *  requirement the run measured asks of it (teamrun.ts's `runTeam`). */
  variantRolls: number[] = [];
  variantAt = new Map<number, VariantAt>();
  /** The pieces the variants swap, by id (`variantBasesOf()`); null until read. */
  variantKey: string | null = null;
  /** The roster cache's table of this slot's variants by tag word (`variantBasesOf()`), and whose. */
  variantRoster: object | null = null;
  variantTable: Map<number, VariantAt> | null = null;
  /** Set per variant when its dry re-run would have changed the fight — a mutation the real build
   *  didn't make, or a resource stat that banks differently — so its scores can't be trusted and
   *  the solver runs it for real instead. */
  variantUnsafe: boolean[] = [];
  /** Scratch for a varied action, reused rather than allocated per action: the stats as the phases
   *  before the constant base left them, and each variant's own working copy. */
  pre: StatRow = statRow();
  post2: StatRow = statRow();
  post4: StatRow = statRow();
  variantEff: StatRow[] = [];
  /** Per variant, whether the action being evaluated re-ran its conversions dry (see `evaluate()`). */
  variantDry: boolean[] = [];

  constructor(name: string) { this.name = name; }

  stacksOf(gear: Gear): number { return this.stacks.get(gear) ?? 0; }
  isHeld(gear: Gear): boolean { return this.stacks.has(gear); }

  /* The four mutators below write the pool only when it actually ends up different — a Pool
   * write is a copy (see `Pool`), and a kit that re-grants a buff it already holds at full stacks
   * (`applySelf(BUFF, 1)` every action, the commonest shape there is) would otherwise copy the
   * counts for nothing on most actions. */
  addStack(gear: Gear, n = 1): number {
    noteMutation(gear.engineId, n);
    if (!ctx.dryRun) recordApplied(gear, n);
    const next = Math.min(gear.maxStacks, this.stacksOf(gear) + n);
    // held-at-`next` already, so the pool is what it would be written to — the grant still
    // refreshes a timed buff's clock
    if (this.stacks.get(gear) === next) { this.stacks.touch(gear); return next; }
    this.stacks.set(gear, next);
    if (gear.globalEntry) this.addHook(gear.globalEntry);
    return next;
  }
  removeStack(gear: Gear, n = 1): number {
    noteMutation(gear.engineId, -n);
    const next = Math.max(0, this.stacksOf(gear) - n);
    if (next === 0) {
      if (!this.stacks.has(gear)) return 0;
      this.stacks.delete(gear);
      for (const d of gear.lostWithThis) this.revoke(d);
      this.dropHook(gear);
      return 0;
    }
    if (this.stacks.get(gear) === next) return next;
    this.stacks.set(gear, next, false);
    return next;
  }
  setStacks(gear: Gear, n: number): number {
    noteMutation(gear.engineId, 1e6 + n);
    if (!ctx.dryRun) recordApplied(gear, n - this.stacksOf(gear));
    const next = Math.max(0, Math.min(gear.maxStacks, n));
    if (next === 0) {
      if (!this.stacks.has(gear)) return 0;
      this.stacks.delete(gear);
      for (const d of gear.lostWithThis) this.revoke(d);
      this.dropHook(gear);
      return 0;
    }
    if (this.stacks.get(gear) === next) { this.stacks.touch(gear); return next; }
    this.stacks.set(gear, next);
    if (gear.globalEntry) this.addHook(gear.globalEntry);
    return next;
  }
  revoke(gear: Gear): void {
    noteMutation(gear.engineId, -1e6);
    if (!this.stacks.has(gear)) return;
    this.stacks.delete(gear);
    for (const d of gear.lostWithThis) this.revoke(d);
    this.dropHook(gear);
  }
  /** `entry` into each hook set it has a side for. */
  private addHook(entry: GlobalHook): void {
    this.writeHooks(entry);
    if (entry.cast) this.castHooks.add(entry);
    if (entry.hit) this.hitHooks.add(entry);
  }
  /** `gear`'s watchers out of the hook sets, where it had any. */
  private dropHook(gear: Gear): void {
    const entry = gear.globalEntry;
    if (!entry) return;
    this.writeHooks(entry);
    this.castHooks.delete(entry);
    this.hitHooks.delete(entry);
  }

  /** The hook sets are written in place — except while a snapshot is live (`ctx.guarded`), where the
   *  first write swaps in copies so `restore()` can hand the originals back (see `Pool.write()`). */
  private hooksCloned = false;
  private writeHooks(entry: GlobalHook): void {
    if (ctx.dryRun) {
      const was = entry as unknown as Gear;
      dryLog.push(this.castHooks as unknown as Set<Gear>, was, this.castHooks.has(entry));
      dryLog.push(this.hitHooks as unknown as Set<Gear>, was, this.hitHooks.has(entry));
    } else if (ctx.guarded && !this.hooksCloned) {
      this.castHooks = new Set(this.castHooks);
      this.hitHooks = new Set(this.hitHooks);
      this.hooksCloned = true;
    }
  }
  /** `cd` as it stands at frame `now`, every recharge that has run out by then banked. Reads the
   *  cooldown's own frames/charges, so the "current" pointers must be on this member. */
  cooldownAt(cd: Cooldown, now: number): { charges: number; next: number; } {
    const max = cd.charges();
    let s = this.cooldowns.get(cd);
    if (!s) {
      s = { charges: max, next: Infinity };
      this.cooldowns.set(cd, s);
    }
    // a maximum raised since (a sequence) starts recharging the charge it added
    if (s.charges < max && s.next === Infinity) s.next = now + cd.frames();
    while (s.charges < max && s.next <= now) {
      s.charges++;
      s.next = s.charges < max ? s.next + cd.frames() : Infinity;
    }
    if (s.charges > max) s.charges = max;
    return s;
  }
  /** A swap (not an Intro) into this member at real frame `now`: throws inside their swap cooldown. */
  swappedInto(now: number): void {
    if (now < this.swapReadyAt) throw new Error(`${this.name}: swapped back into at frame ${Math.round(now)}, `
        + `${Math.round(this.swapReadyAt - now)}f inside their 60f swap cooldown`);
  }
  /** The field is handed to this member at `now` by the visit `from` (null: none to learn from). */
  arrive(from: object | null, now: number): void {
    if (now < this.transformUntil)
      throw new Error(`${this.name}: swapped or intro'd into at game frame ${Math.round(now)}, `
        + `while their transform holds the field until ${Math.round(this.transformUntil)}`);
    this.handoffAt = now;
    this.handoffKey = from;
    this.gateSeen.clear();
    this.gateUses.clear();
  }
  /** A rotation press gated by `cd` reached at `now` in this visit: its offset from the handoff.
   *  Every gated press of the visit is kept, once each — `step` is the press as the rotation wrote
   *  it, so one reached again after its own wait isn't counted twice. */
  noteGate(cd: Cooldown, now: number, press: string, step: object): void {
    if (this.handoffAt < 0 || !this.handoffKey || this.gateSeen.has(step)) return;
    // each visit's own presses replace the last one's from this handoff (a visit may cast another
    // form than the last), each at the earliest either reached it where the two only drift a few
    // frames apart — which must not leave the next one short — and at its own where they differ
    // outright (an opening visit Hsin's S2 Heart makes shorter), kept per use of the press
    if (!this.gateSeen.size) {
      this.gatePrev = this.gates.get(this.handoffKey) ?? [];
      this.gates.set(this.handoffKey, []);
    }
    this.gateSeen.add(step);
    const use = (this.gateUses.get(press) ?? 0) + 1;
    this.gateUses.set(press, use);
    const offset = now - this.handoffAt;
    const before = gateOf(this.gatePrev, press, use);
    const drift = !!before && Math.abs(offset - before.offset) <= 10;
    this.gates.get(this.handoffKey)!.push({ cd, offset: drift ? Math.min(offset, before!.offset) : offset, press,
      use });
  }
  /** How long a handoff from the visit `from` at `now` has to hold so every cooldown-gated press of
   *  this member's coming visit lands with a charge ready, going by the last visit that one handed
   *  into — every press, each spending its charge for the ones after it on the same cooldown. The
   *  hold, with the press that needed the most of it, or null where none falls short. */
  handoffShortfall(from: object | null, now: number, planned: VisitGate[] | null = null, bank = 0): { cd: Cooldown;
      frames: number; press: string; } | null {
    // time stop still standing into the visit (`bank` real frames) stands the game timer still
    // through its first presses, bringing every planned press that much sooner (a learned one
    // already played through its own)
    if (planned && bank) planned = sooner(planned, bank);
    // a visit not seen from this handoff yet goes by its own presses' frames (`chainGates`), and
    // a cooldown the last one never used goes by them too
    const learned = from ? this.gates.get(from) : undefined;
    const gates = !learned ? planned : !planned ? learned
      : withUnlearned(learned, planned);
    if (!gates?.length) return null;
    const uses = new Map<Cooldown, VisitGate[]>();
    for (const g of gates) {
      const list = uses.get(g.cd);
      if (list) list.push(g);
      else uses.set(g.cd, [g]);
    }
    // read as this member, whose sequences a cooldown's charges and length can depend on
    const was = ctx.slot;
    ctx.slot = this;
    try {
      return this.holdFor(uses, now);
    } finally {
      ctx.slot = was;
    }
  }
  /** The hold `handoffShortfall` asks for: until no press is left short — a longer hold moves every
   *  press, so they are all played again. None where no hold can satisfy them all. */
  private holdFor(uses: Map<Cooldown, VisitGate[]>, now: number): { cd: Cooldown; frames: number; press: string; }
      | null {
    let hold = 0, worst: VisitGate | null = null;
    for (let round = 0; round < 8; round++) {
      let short = 0, by: VisitGate | null = null;
      for (const [cd, list] of uses) {
        const max = cd.charges(), held = this.cooldowns.get(cd);
        let charges = held ? held.charges : max, next = held ? held.next : Infinity;
        for (const g of list) {
          const at = now + hold + g.offset;
          while (charges < max && next <= at) {
            charges++;
            next = charges < max ? next + cd.frames() : Infinity;
          }
          if (charges <= 0) {
            // no schedule waits past a whole recharge: a use that would is one this visit never
            // makes, and holding for it would hold forever
            if (next - at <= cd.frames() && next - at > short) { short = next - at; by = g; }
            break;
          }
          if (next === Infinity) next = at + cd.frames();
          charges--;
        }
      }
      if (!short) return hold > 0 && worst ? { cd: worst.cd, frames: hold, press: worst.press } : null;
      hold += short;
      worst = by;
    }
    return null;
  }
  /** Spend one charge of `cd` at frame `now`, starting its recharge if the count was full — for
   *  `frames` where the cast sets its own length on a shared cooldown. */
  spendCooldown(cd: Cooldown, now: number, frames = cd.frames()): void {
    const s = this.cooldownAt(cd, now);
    if (s.next === Infinity) s.next = now + frames;
    if (s.charges > 0) s.charges--;
  }

  /** Everything of this member's a dry run can move (see `evaluate()`'s variants). */
  snapshotInto(s: MemberSnapshot): void {
    this.stacks.snapshotInto(s.pool);
    s.castHooks = this.castHooks;
    s.hitHooks = this.hitHooks;
    for (let i = 0; i < 5; i++) s.forte[i] = this.forte[i]!;
    s.concerto = this.concerto;
  }
  restore(s: MemberSnapshot): void {
    this.stacks.restore(s.pool);
    this.castHooks = s.castHooks;
    this.hitHooks = s.hitHooks;
    this.hooksCloned = false;
    for (let i = 0; i < 5; i++) this.forte[i] = s.forte[i]!;
    this.concerto = s.concerto;
  }
}
