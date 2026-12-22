import { fight, visits } from "./skbench.js";
import { SHOREKEEPER } from "../../src/resonators/spectro/shorekeeper.js";

const shown = visits(fight(SHOREKEEPER.rotationsAt(0)[0]!, 3, true));
console.log(shown.map((v) =>
  `${v.first.name.replace(/^.* - /, "")}: ${(v.frames / 60).toFixed(2)}s ${v.energy.toFixed(1)}E`).join(" | "));
