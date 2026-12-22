import { Action } from "./action.js";

export interface DashFinding {
  member: string; press: string; next: string; at: number; dashAt: number; outAt: number;
  dash: string; written: boolean; inserted: boolean;
}
export const AUTO_DASH: {
  on: boolean; insert: boolean; log: boolean; strip: boolean |
    ((before: Action, after: readonly Action[]) => boolean); found: DashFinding[];
} = {
  on: false, insert: false, log: false,
  strip: false, found: []
};
export const FREE_INTRO = { on: false };
export const START_FIRST = new Action("Start of Combat (First)");
export const START_LAST = new Action("Start of Combat (Last)");
export const START = new Action("Start of Combat");
export const STARTS = [START_FIRST, START_LAST, START];
export const startPosition = (action: Action): number => STARTS.indexOf(action);
export const SWAPIN = new Action("Swap In");
export const DOUBLE_ENTRY = new Action("Double Intro");
export const SWAPIN_OPENER = new Action("Swap In (Opener)");
export const SWAP_EXIT = new Action("Swap Exit");
