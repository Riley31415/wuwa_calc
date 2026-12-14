/** Buff builders shared by kits: an Outro `handoff()` and a `coordinatedBuff()` window. */
import type { Action } from "../def/action.js";
import { currentTeam, currentMember, casting } from "./reads.js";
import { applyOn, queue, queueOn } from "./queue.js";
import { applyCurrent, revokeCurrent, stacksOf, removeStack, stacksOfTeam, removeStackTeam, removeStackEnemy } from "./stacks.js";
import { frozenStacks } from "./statwrite.js";
import { Buff } from "../def/gear.js";
import type { Debuff } from "../def/gear.js";
import type { Resonator } from "../def/resonator.js";
import { Genre } from "../def/stats.js";

/* ------------------------------------------------------------------------------ buff shapes */
/**
 * The 15s Outro→Intro handoffs that carry no "lost on switching out" clause — Impermanence Heron,
 * Moonlit Clouds, Hyvatia, Glommoth, Trickster, Voidwing Moth, and Wishes of Quiet Snowfall's own
 * outro branch.
 *
 * Fifteen seconds of real time outlast the receiver's own visit, so one of these does not stop at
 * their Outro the way a "lost on swap" handoff does (Pact of Neonlight Leap, which keeps plain
 * `lostOnSwap()`): it also covers everything that Outro triggers, the incoming resonator's Intro,
 * and everything *that* triggers — Phrolova's two Unfinished Piece notes, drawn on the incoming
 * Intro, land inside it. Only from the first ordinary press of the next visit is it gone.
 */

/** The window, as a two-state count: one stack is the ordinary visit, the second is "the holder
 *  has swapped out and the handoff is closing". Watched from updateGlobal() because the holder is
 *  off field for most of it — their local hooks only run on their own queued follow-ups, which
 *  are the rows to keep, never the row that ends it. */
function handoffWindow(buff: Buff): void {
  // `mine`: is the row being evaluated this holder's own? True on their presses, and true again
  // on a follow-up queued back onto their slot, which run() makes the active slot for it.
  const mine = currentTeam().slot === currentMember();
  // their own Outro opens the closing window; every row before it is an ordinary visit — and the
  // stack gate is what keeps a *teammate's* off-field follow-up mid-visit from ending it early
  if (frozenStacks() < 2) {
    if (mine && casting(Genre.Outro)) applyCurrent(buff, 1);
    return;
  }
  // inside it: the follow-ups that Outro queues back onto the holder's slot, the incoming Intro,
  // and the follow-ups that Intro queues back onto it too (queued from updateGlobal, so they
  // splice in ahead of anything the Intro's own hooks queue). The first row belonging to somebody
  // else is the next visit proper — the handoff is over.
  if (!mine && !casting(Genre.Intro)) revokeCurrent(buff);
}
/** One of those handoffs: a name and whatever it grants, with the window above wired on. The
 *  seconds are the text's own ("for 15s", every one of them so far); the window still closes it
 *  at the next visit's first press where that comes sooner. */
export function handoff(name: string, applyStats: () => void, seconds = 15): Buff {
  const buff: Buff = new Buff({
    name, maxStacks: 2, applyStats, duration: 60 * seconds,
    // the second stack is bookkeeping, not a doubled payout — no "x2" in the report
    display: () => name,
    updateGlobal: () => handoffWindow(buff),
  });
  return buff;
}
/**
 * A Coordinated-Attack window as the clock it is: whatever opens it (a Liberation, a mark on the
 * target, an echo press) banks the summons it has left as its stacks — `seconds / every` of them
 * for a full window (`maxStacks`), fewer where a kit grants a shorter one (Zhezhi's 21 of 27
 * spirits) — and every `every` seconds of the fight clock it summons one `tick` and spends a
 * stack, always on the slot the window belongs to, however far the field has moved on, until the
 * last. A grant on a standing window adds to what it has left (up to `maxStacks`); the cadence
 * runs on from where it was. The kits' own "damage dealt by the summon does not
 * trigger this" comes free: a summon is a queued follow-up, and the clock reads only the frames
 * a press takes.
 *
 * Three places the window can live:
 * - team-held (the default — Zhezhi's Inklit Spirits, Cantarella's Diffusion): granted with
 *   `applyTeam`, ticks onto `owner`'s slot. `owner` is a thunk purely for declaration order —
 *   these sit in a kit's buffs section, above the Resonator const they name.
 * - on the target (Verina's Photosynthesis Mark, Yinlin's Punishment Mark): granted with
 *   `applyEnemy`, nothing else about it differs.
 * - `owner: null` — held by the wearer themselves (Jué's Blessing of Time, granted with
 *   `applyCurrent` by an echo any build can carry, so there is no resonator to name): the ticks
 *   fire with the "current" pointers on the holder, so a plain queue() lands them on them.
 *
 * `applyStats` rides along for a window that is also a buff while it stands — held means it has
 * time left, so it needs no gate of its own (Blessing of Time's own +16% Resonance Skill DMG).
 *
 * `tick` may be a function rather than a summon: then nothing is queued and nothing gets a row —
 * each tick runs it on the owner at its own frame (`applyOn()`), a heal window's heal.
 *
 * `hits` is how many rows one summon fires — for a summon whose single volley is several real
 * hits (Rebecca's turret, 5 shots), fired individually so the detail table's field grouping
 * counts them right.
 *
 * `every` is the summon's own cadence in seconds, fractional where it is (Ciaccona's Tonics, one
 * per 1.65s across thirty-three; Suoming's crests at 4/3s). `onTick` runs after each summon with
 * its ordinal, for a node that counts them (Zhezhi's S5, every third spirit).
 */
export function coordinatedBuff(name: string, seconds: number, owner: (() => Resonator) | null, tick: Action
    | (() => void), { hits = 1, every = 1, applyStats, onTick }: { hits?: number; every?: number;
    applyStats?: () => void; onTick?: (n: number) => void; } = {}): Buff {
  // Its stacks are the summons it has left: granted at `maxStacks` (a full window), one spent a
  // tick, and gone with the last. The cadence is the pool's own per-buff tick clock.
  const window: Buff = new Buff({
    name, maxStacks: Math.floor(seconds / every + 1e-9), applyStats,
    // the window *is* the field standing, so granting it is what the report files the summons
    // under — named off the tick's own declaration rather than asked for twice
    field: typeof tick === "function" ? null : tick.field,
    tickOwner: owner ?? undefined,
    tick: {
      every: Math.round(60 * every),
      fire: (n) => {
        for (let k = 0; k < hits; k++) {
          // a function tick is no summon: it runs on the owner, at the tick's own frame (a heal)
          if (typeof tick === "function") applyOn(owner?.() ?? null, tick);
          else if (owner === null) queue(tick);
          else queueOn(owner(), tick);
        }
        onTick?.(n);
        // spent from wherever it is held: its wearer, the team, or the target
        if (stacksOf(window)) removeStack(window, 1);
        else if (stacksOfTeam(window)) removeStackTeam(window, 1);
        else removeStackEnemy(window as Debuff, 1);
      },
    },
  });
  return window;
}
