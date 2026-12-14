import { teamMode } from "./options.js";

const MODE_LINE = {
  dpr: "DPR measures the average team damage of 4 rotations.",
  dps: "DPS measures the team damage per second over 4 rotations",
};

/** The README box both pages open on, its first line the Settings' DPR or DPS. Markup, not text: a line with a
 *  style wears it as its own class (index.css `.readme-*`). */
export const readme = (): string[] => [
  MODE_LINE[teamMode],
  "Calculations use 123 or double intro rotations, 25-28s.",
  "Calculations use 10 frame input/cancel delays on 60 fps.",
  `Feedback: ping @rileyy._. in <a href="https://discord.gg/fracturedshores" target="_blank"`
    + `rel="noopener">discord.gg/fracturedshores</a>, `,
  `Frame data via <a href="https://wuwalab.com/" target="_blank" rel="noopener">wuwalab.com</a>`
  +` and <a href="https://iriscalcs.moe/" target="_blank" rel="noopener">iriscalcs.moe</a>`,
  `<span class="readme-beta">Beta calculations are subject to change!</span>`,
];
