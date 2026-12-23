import type { TeamCost } from "../game/picks.js";
import { COST_CODE } from "../ui/options.js";

export const params = new URLSearchParams(location.hash.slice(1));
export const chosenCost = (): TeamCost =>
  (Object.keys(COST_CODE) as TeamCost[]).find((cost) => COST_CODE[cost] === params.get("tc")) ?? "s0r1";

export function carry(settings: Record<string, string | undefined>): void {
  for (const [key, value] of Object.entries(settings)) {
    if (value) params.set(key, value);
    else params.delete(key);
  }
  const hash = params.size ? `#${params}` : "";
  history.replaceState(null, "", location.pathname + hash);
  for (const link of document.querySelectorAll<HTMLAnchorElement>(".pagetoggle a[href]")) {
    link.setAttribute("href", link.getAttribute("href")!.replace(/#.*$/, "") + hash);
  }
}
addEventListener("hashchange", () => location.reload());
