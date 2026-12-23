export interface Fielded { names: string[]; dps: number }
interface Entry<P> { plan: P; who: number[]; dps: number; worth: number }
export const TWO_VIGOR = new Set(["Shorekeeper", "Mornye", "Suisui", "Lily", "Verina", "Buling", "Baizhi", "Lucielle"]);
// the first pass is rough: it only drops the teams that cannot beat the record
const COOLING = [0.9, 0.97], COLDEST = 0.002;
const formless = (name: string): string => name.replace(/^.* (?=Rover$)/, "");

const sum = (of: number[]): number => of.reduce((a, b) => a + b, 0);
const worthOf = ({ who, dps }: Entry<unknown>, prices: number[]): number =>
  who.reduce((rest, i) => rest - prices[i]!, dps);
// A price per point of Vigor. No lineup totals more than all the Vigor at its price plus what each team makes above its
// members' prices, so the prices that make this sum least tell the search what to skip
function pricesOf(entries: Entry<unknown>[], vigor: number[], cooling: number): { prices: number[]; bound: number } {
  let prices = vigor.map(() => 0), best = prices, least = Infinity;
  const top = entries.reduce((most, { dps }) => Math.max(most, dps), 0);
  for (let heat = 0.5; heat > COLDEST; heat *= cooling) {
    const worth = entries.map((entry) => worthOf(entry, prices)), over = vigor.map((points) => -points);
    for (const i of entries.filter((_, at) => worth[at]! > 0).flatMap(({ who }) => who)) over[i]!++;
    const bound = sum(prices.map((price, i) => price * vigor[i]!)) + sum(worth.filter((each) => each > 0));
    if (bound < least) [best, least] = [prices, bound];
    const length = Math.hypot(...over.filter((each, i) => each > 0 || prices[i])) || 1;
    prices = prices.map((price, i) => Math.max(0, price + top * heat * over[i]! / length));
  }
  return { prices: best, bound: least };
}

export function lineupOf<P extends Fielded>(plans: P[], record = 0): P[] {
  const names = [...new Set(plans.flatMap((plan) => plan.names.map(formless)))];
  const at = new Map(names.map((name, i) => [name, i])), vigor = names.map((name) => (TWO_VIGOR.has(name) ? 2 : 1));
  let entries = plans.map((plan): Entry<P> =>
    ({ plan, dps: plan.dps, who: plan.names.map((name) => at.get(formless(name))!), worth: 0 }));
  let prices: number[] = [];
  const seen = new Map<string, number>(), lineup: P[] = [];
  let best: P[] = [];
  for (const cooling of COOLING) {
    const priced = pricesOf(entries, vigor, cooling);
    ({ prices } = priced);
    for (const entry of entries) entry.worth = worthOf(entry, prices);
    entries = entries.filter(({ worth }) => priced.bound + Math.min(0, worth) > record);
  }

  function survey(open: Entry<P>[]): { bound: number; roster: string; scarce: number } {
    const teams = names.map(() => 0);
    let bound = 0, roster = "", scarce = -1, fewest = Infinity;
    for (const { who, worth } of open) {
      bound += Math.max(0, worth);
      for (const i of who) teams[i]!++;
    }
    for (const [i, count] of teams.entries()) {
      if (!count) continue;
      bound += prices[i]! * vigor[i]!;
      roster += `${i}:${vigor[i]!} `;
      const rank = count / (prices[i]! + 1);
      if (rank < fewest) [scarce, fewest] = [i, rank];
    }
    return { bound, roster, scarce };
  }
  function search(open: Entry<P>[], held: number): void {
    if (held > record) [best, record] = [[...lineup], held];
    const { bound, roster, scarce } = survey(open);
    if (held + bound <= record || (seen.get(roster) ?? -1) >= held) return;
    seen.set(roster, held);
    const rest = open.filter(({ worth }) => held + bound + Math.min(0, worth) > record);
    for (const entry of rest.filter(({ who }) => who.includes(scarce))) {
      for (const i of entry.who) vigor[i]!--;
      lineup.push(entry.plan);
      search(rest.filter(({ who }) => who.every((i) => vigor[i]! > 0)), held + entry.dps);
      lineup.pop();
      for (const i of entry.who) vigor[i]!++;
    }
    search(rest.filter(({ who }) => !who.includes(scarce)), held);
  }
  search(entries.sort((a, b) => b.worth - a.worth), 0);
  return best;
}
