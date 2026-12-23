export const STAMINA_MAX = 14000;
const REGEN = 40, SKILL_HOLD = 60, EMPTY_HOLD = 120;
// A press needs only this much of its cost: it spends what is there, down to 0.
export const STAMINA_TO_SPEND = 2;
export const STAMINA_TO_GLIDE = 11;

export type StaminaGain = readonly [frame: number, amount: number];
export type StaminaRate = readonly [from: number, to: number, perSecond: number, midair?: boolean];
export const NO_REGEN: readonly StaminaRate[] = [[0, Infinity, 0]];

interface Pressed {
  endSkill: number; castStamina: number; stamina: readonly StaminaGain[]; staminaRate: readonly StaminaRate[];
}

const clamp = (n: number): number => Math.max(0, Math.min(STAMINA_MAX, n));

export class Stamina {
  private value = STAMINA_MAX;
  private read = 0;
  private skillUntil = 0;
  private emptyUntil = 0;
  private pressedAt = 0;
  private gains: readonly StaminaGain[] = [];
  private rates: readonly StaminaRate[] = [];

  at(frame: number): number { return this.playedTo(frame).value; }
  // Whether nothing can take the bar across `floor` before the next press or gain.
  steadyAbove(floor: number, frame: number): boolean {
    const f = frame - this.pressedAt;
    return this.at(frame) >= floor && !this.rates.some(([, to, perSecond]) => perSecond < 0 && to > f)
      && !this.gains.some(([on, amount]) => amount < 0 && on > f);
  }
  add(frame: number, n: number): void {
    this.move(frame, n);
  }
  press(frame: number, press: Pressed, midair: boolean): void {
    this.move(frame, press.castStamina);
    this.pressedAt = frame;
    this.gains = press.stamina;
    this.rates = press.staminaRate.some(([, , , inAir]) => inAir) && !midair
      ? press.staminaRate.filter(([, , , inAir]) => !inAir) : press.staminaRate;
    this.skillUntil = press.castStamina < 0 ? frame + Math.min(SKILL_HOLD, press.endSkill) : 0;
  }
  leave(frame: number): void {
    this.move(frame, 0);
    this.gains = this.rates = [];
    this.skillUntil = this.emptyUntil = 0;
  }
  // The bar in stretches of one rate each: the lowest of those on, over the regen, which a hold stops.
  private playedTo(frame: number): { value: number; emptyUntil: number } {
    let { value, emptyUntil } = this;
    for (let at = this.read, next: number; at < frame; at = next) {
      const held = Math.max(this.skillUntil, emptyUntil);
      let rate = held > at ? 0 : REGEN, gained = 0;
      next = held > at ? Math.min(frame, held) : frame;
      for (const [from, to, perSecond] of this.rates) {
        const starts = this.pressedAt + from, ends = this.pressedAt + to;
        if (starts > at) next = Math.min(next, starts);
        else if (ends > at) {
          next = Math.min(next, ends);
          rate = Math.min(rate, perSecond / 60);
        }
      }
      for (const [on] of this.gains) if (this.pressedAt + on > at) next = Math.min(next, this.pressedAt + on);
      for (const [on, amount] of this.gains) if (this.pressedAt + on === next) gained += amount;
      const was = value, dry = rate < 0 ? at - was / rate : Infinity;
      value = clamp(clamp(was + rate * (next - at)) + gained);
      if (was > 0 && (dry <= next || value === 0)) emptyUntil = Math.min(dry, next) + EMPTY_HOLD;
    }
    return { value, emptyUntil };
  }
  private move(frame: number, n: number): void {
    const { value, emptyUntil } = this.playedTo(frame);
    this.value = clamp(value + n);
    this.read = Math.max(this.read, frame);
    this.emptyUntil = value > 0 && this.value === 0 ? this.read + EMPTY_HOLD : emptyUntil;
  }
}
