export const STAMINA_MAX = 14000;
const REGEN = 40, SKILL_HOLD = 60, EMPTY_HOLD = 120;
// A press needs only this much of its cost: it spends what is there, down to 0.
export const STAMINA_TO_SPEND = 2;
export const STAMINA_TO_GLIDE = 11;

const clamp = (n: number): number => Math.max(0, Math.min(STAMINA_MAX, n));

export class Stamina {
  private value = STAMINA_MAX;
  private read = 0;
  private skillUntil = 0;
  private emptyUntil = 0;
  private rate: number | null = null;

  at(frame: number): number {
    if (frame <= this.read) return this.value;
    if (this.rate !== null) return clamp(this.value + this.rate * (frame - this.read));
    return clamp(this.value + REGEN * Math.max(0, frame - Math.max(this.read, this.skillUntil, this.emptyUntil)));
  }
  // Whether nothing can take the bar across `floor` before the next press or gain.
  steadyAbove(floor: number, frame: number): boolean {
    return this.at(frame) >= floor && !(this.rate !== null && this.rate < 0);
  }
  add(frame: number, n: number): void {
    this.move(frame, n);
  }
  press(frame: number, cost: number, totalFrames: number, ratePerSecond: number | null): void {
    this.move(frame, cost);
    this.rate = ratePerSecond === null ? null : ratePerSecond / 60;
    this.skillUntil = cost < 0 ? frame + Math.min(SKILL_HOLD, totalFrames) : 0;
  }
  leave(frame: number): void {
    this.move(frame, 0);
    this.rate = null;
    this.skillUntil = this.emptyUntil = 0;
  }
  private move(frame: number, n: number): void {
    const was = this.value;
    this.value = clamp(this.at(frame) + n);
    this.read = Math.max(this.read, frame);
    if (was > 0 && this.value === 0) this.emptyUntil = this.read + EMPTY_HOLD;
  }
}
