import { Cast, Stat } from "./stats.js";
import { Buff } from "./gear.js";
import type { Action } from "./action.js";
import { applied, casting, currentCast, currentTeam, hitting, inflicting, lastHit, applyOn, queueOutro, applyCurrent, isHeld, removeStack, revokeCurrent, gained, addStat, frozenStacks } from "../hooks/context.js";

export const UNISON = new Buff({
  name: "Unison",
  updateBuffs: () => {
    if (!casting(Cast.Outro)) return;
    revokeCurrent(UNISON);
    queueOutro(UNISON_INTRO);
  },
});

export const unisonOutro = (outro: Action): Action => {
  const out = outro.variant(`${outro.name} (Unison)`, { castConcerto: 0, holds: UNISON,
    inputPriority: outro.inputPriority + 1 });
  out.formOf = outro;
  return out;
};

export const gainedUnison = inflicting(() => applied(UNISON) > 0);

export const UNISON_INTRO = new Buff({
  //name: "Unison Intro",
  afterHit: () => { if (introPaid()) revokeCurrent(UNISON_INTRO); },
  afterAction: () => { if (introPaid()) revokeCurrent(UNISON_INTRO); },
});

export function unisonIntro(): boolean {
  return isHeld(UNISON_INTRO) || currentTeam().outroQueue.includes(UNISON_INTRO);
}

export const UNISON_RESPONSE = new Buff({
  //name: "Unison Response",
  afterHit: () => { if (introPaid()) revokeCurrent(UNISON_RESPONSE); },
  afterAction: () => { if (introPaid()) revokeCurrent(UNISON_RESPONSE); },
});

function introPaid(): boolean {
  return casting(Cast.Intro) && (hitting() ? lastHit() : !currentCast().bullets.length);
}

export function respondToUnison(): void {
  if (isHeld(UNISON_INTRO)) applyCurrent(UNISON_RESPONSE, 1);
}

export const unisonResponse = inflicting(() => applied(UNISON_RESPONSE) > 0);

export const consumedConcerto = (): boolean =>
  currentCast().castConcerto + gained("concerto") < 0 && !casting(Cast.Outro);

export const BOON_REACTOR = new Buff({});

export const UNISON_BOON = new Buff({
  name: "Unison Boon", maxStacks: 4, duration: 60 * 30,
  applyStats: () => addStat(Stat.UniqueAmp2, 3 * frozenStacks()),
});

const reactors = () => currentTeam().slots.filter((m) => m.isHeld(BOON_REACTOR) && m.resonator)
  .map((m) => m.resonator!);

export function grantBoon(marker: Buff): void {
  const standing = currentTeam().slots.some((m) => m.stacksOf(UNISON_BOON) > 0);
  const n = standing && isHeld(marker) ? 0 : 1;
  for (const r of reactors()) applyOn(r, () => applyCurrent(UNISON_BOON, n));
  if (n) applyCurrent(marker, 1);
}

export function takeBoon(): void {
  for (const r of reactors()) applyOn(r, () => removeStack(UNISON_BOON, 1));
}
