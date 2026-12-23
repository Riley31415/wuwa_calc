import { Attribute, EnemyStat, Scaling, Stat, Type, Subtype } from "./stats.js";
import { Buff, Debuff } from "./gear.js";
import type { Resonator } from "./resonator.js";
import { applied, appliedByMe, appliedByMember, currentHit, currentTeam, isType, tickInEnemy, currentMember, currentFrame, queue, queueOn, withMoment, fireHeldGrants, applyEnemy, applyCurrent, removeStackEnemy, revokeEnemy, consume, stacksOfEnemy, setStacksSelf, stacksOf, addStatAs, addEnemyStat, frozenStacks } from "../hooks/context.js";
import { Action } from "./action.js";
import type { TeamMember } from "../state/member.js";

export const SHIELD = new Buff({ name: "Shield", maxStacks: 9999 });

// Holds a frame as its stack count, so a variant replay restores it with the other stacks.
const SHIELD_READY = new Buff({ maxStacks: 1e9 });

export function gainShield(): void {
  const now = currentFrame();
  if (now < stacksOf(SHIELD_READY)) return;
  applyCurrent(SHIELD, 1);
  setStacksSelf(SHIELD_READY, now + 30);
}

export const HEALS = new Buff({ name: "Healed", maxStacks: 9999 });

export const HP_LOSS = new Buff({ name: "Lost HP", maxStacks: 9999 });

const HP_LOSS_MOMENT = new Action("Lose HP");

export function loseHp(): void {
  withMoment(HP_LOSS_MOMENT, () => {
    applyCurrent(HP_LOSS, 1);
    fireHeldGrants();
  });
}

const HEAL_MOMENT = new Action("Heal");

export function heal(): void {
  withMoment(HEAL_MOMENT, () => {
    applyCurrent(HEALS, 1);
    fireHeldGrants();
  });
}

const negativeStatusActions = (name: string, element: Attribute, subtype: Subtype, mvs: number[]): (Action | null)[] =>
  [null, ...mvs.map((mv, i) => new Action(`${name} - ${i + 1} Stack${(i+1)>1 ? "s" : ""}`, {
    element, type: Type.Status, subtype, scaling: Scaling.Dot, bullets: [{ hitFrame: 0, mv: mv }],
  }))];

// `held` can fall outside the ladder: 0 when this cast just spent the last stack, past the top
// when a kit raised the cap.
export const negativeStatusRung = (ladder: (Action | null)[], held: number): Action | null =>
  held < 1 ? null : ladder[Math.min(held, ladder.length - 1)]!;

export const HAVOC_BANE = new Debuff({
    name: "Havoc Bane", maxStacks: 3, duration: 60 * 25,
    applyStats: ()=> {
        addEnemyStat(EnemyStat.DefReduce, 2*frozenStacks());
    }
});

export const GLACIO_CHAFE_ACTIONS = negativeStatusActions("Glacio Chafe", Attribute.Glacio, Subtype.GlacioChafe, [
  2450, 4442, 6434, 8426, 10417,
  12409, 14401, 16393, 18385, 20377,
  27169, 33961, 40753,
  47546, 54338, 61130,
]);

export const OWN_CHAFE_RUNGS = new Map<Resonator, (Action | null)[]>();

const FREEZE_SECONDS = [4, 4.5, 5, 5.5];
const FROZEN = new Debuff({
  name: "Frozen",
  duration: () => 60 * FREEZE_SECONDS[Math.min(currentTeam().enemyMax(GLACIO_CHAFE) - 10, FREEZE_SECONDS.length - 1)]!,
});

export const GLACIO_CHAFE: Debuff = new Debuff({
    name: "Glacio Chafe", maxStacks: 10, duration: 60 * 15, barredBy: FROZEN,
    hitGlobal: () => {
        const held = stacksOfEnemy(GLACIO_CHAFE);
        const team = currentTeam();
        const applier = memberNamed(team.sourceOf.get(GLACIO_CHAFE)) ?? currentMember();
        const own = team.slots[team.onField] === applier && applier.resonator ? OWN_CHAFE_RUNGS.get(applier.resonator)
          : undefined;
        const rungs = own ?? GLACIO_CHAFE_ACTIONS;
        for (let n = Math.max(1, held - applied(GLACIO_CHAFE) + 1); n <= held; n++) {
            queueOnApplier(GLACIO_CHAFE, rungs[n]!);
        }
        if (held < team.enemyMax(GLACIO_CHAFE)) return;
        revokeEnemy(GLACIO_CHAFE);
        applyEnemy(FROZEN, 1);
    },
});

export const FUSION_BURST_ACTIONS = negativeStatusActions("Fusion Burst", Attribute.Fusion, Subtype.FusionBurst, [
  8400, 15229, 22058, 28888, 35717,
  42546, 49375, 56204, 63034, 69863,
  93150, 116438, 139726,
  163013, 186301, 209588,
]);
export const FUSION_BURST = new Debuff({
  name: "Fusion Burst", maxStacks: 10, duration: 60 * 15,
  // A kit's own burst has no mv: it is worth the rung at the fight's cap, not the current count.
  applyStats: () => {
    if (!isType(Subtype.FusionBurst) || currentHit().mv !== 0) return;
    const rung = FUSION_BURST_ACTIONS[currentTeam().enemyMax(FUSION_BURST)];
    if (rung) addStatAs(rung, Stat.AddMv, rung.mv);
  },
  updateDebuffs: () => {
    if (frozenStacks() < currentTeam().enemyMax(FUSION_BURST)) return;
    queueOnApplier(FUSION_BURST, FUSION_BURST_ACTIONS[frozenStacks()]!);
    consume(FUSION_BURST, stacksOfEnemy(FUSION_BURST));
  },
});

export const AERO_EROSION_ACTIONS = negativeStatusActions("Aero Erosion", Attribute.Aero, Subtype.AeroErosion, [
  4500, 11250, 22500,
  33750, 45000, 56250,
  67500, 78750, 90000,
  101250, 112500, 123750,
  135000, 146250, 157500,
]);
export const AERO_EROSION: Debuff = new Debuff({
  name: "Aero Erosion", maxStacks: 3, duration: 60 * 14.8,
  display: () => `Aero Erosion x${frozenStacks()} (tick in ${Math.round(tickInEnemy(AERO_EROSION) / 6) / 10}s)`,
  tick: {
    every: () => (stacksOfEnemy(EROSION_HASTE) ? 90 : 180),
    first: 60 * 0.02,
    fire: () => {
      const rung = negativeStatusRung(AERO_EROSION_ACTIONS, stacksOfEnemy(AERO_EROSION));
      if (rung) queueOnApplier(AERO_EROSION, rung);
    },
  },
});
export const EROSION_HASTE = new Debuff({});

const SPECTRO_FRAZZLE_MVS = [
  3000, 5439, 7878, 10317, 12756,
  15195, 17634, 20073, 22512, 24951,
  33268, 41585, 49902,
  58219, 66536, 74853,
];
export const SPECTRO_FRAZZLE_ACTIONS = negativeStatusActions("Spectro Frazzle", Attribute.Spectro,
  Subtype.SpectroFrazzle, SPECTRO_FRAZZLE_MVS);
export const FRAZZLE_SLOWED = new Debuff({});

export const SHIMMER = new Debuff({ name: "Shimmer", duration: 60 * 9 });

export const SPECTRO_FRAZZLE: Debuff = new Debuff({
  name: "Spectro Frazzle", maxStacks: 10,
  display: () => `Spectro Frazzle x${frozenStacks()} (tick in ${Math.round(tickInEnemy(SPECTRO_FRAZZLE) / 6) / 10}s)`,
  tick: {
    every: () => (stacksOfEnemy(FRAZZLE_SLOWED) ? 270 : 180),
    fire: () => {
      const rung = negativeStatusRung(SPECTRO_FRAZZLE_ACTIONS, stacksOfEnemy(SPECTRO_FRAZZLE));
      if (!rung) return;
      queueOnApplier(SPECTRO_FRAZZLE, rung);
      if (!stacksOfEnemy(SHIMMER)) removeStackEnemy(SPECTRO_FRAZZLE, 1);
    },
  },
});

// Not one of NEGATIVE_STATUSES on purpose: an Ember is what a Spectro Frazzle turned into.
export const HELIACAL_EMBER: Debuff = new Debuff({
  name: "Heliacal Ember", maxStacks: 60,
  // Not frozenStacks(): this is also a stat source outside the enemy pool walk, where that reads 0.
  display: () => `Heliacal Ember x${stacksOfEnemy(HELIACAL_EMBER)} (next expires in `
    + `${Math.round(tickInEnemy(HELIACAL_EMBER) / 6) / 10}s)`,
  tick: { every: 360, fire: () => removeStackEnemy(HELIACAL_EMBER, 1) },
});

export const HELIACAL_EMBER_ACTIONS: (Action | null)[] = [null, ...SPECTRO_FRAZZLE_MVS.map((_, i) =>
  new Action(`Heliacal Ember - ${i + 1} Stack${i ? "s" : ""}`, {
    element: Attribute.Spectro, type: Type.Status, subtype: Subtype.SpectroFrazzle, scaling: Scaling.Dot,
    bullets: [{ hitFrame: 0 }],
    applyStats: () => {
      for (let n = i; n >= 0; n--) {
        const rung = SPECTRO_FRAZZLE_ACTIONS[n + 1]!;
        addStatAs(rung, Stat.AddMv, rung.mv);
      }
    },
  }))];

export const ELECTRO_FLARE_DMG = negativeStatusActions("Electro Flare", Attribute.Electro, Subtype.ElectroFlare, [
  5000, 9065, 13130, 17195, 21260,
  25325, 29390, 33455, 37520, 41585,
  55447, 69308, 83170, 97032, 110893, 124755,
]);

export const ELECTRO_RAGE_ACTIONS = negativeStatusActions("Electro Rage", Attribute.Electro, Subtype.ElectroFlare, [
  5000, 9065, 13130, 17195, 21260,
  25325, 29390, 33455, 37520, 41585,
  55447, 69308, 83170, 97032, 110893, 124755,
]);
export const ELECTRO_RAGE = new Debuff({ name: "Electro Rage", maxStacks: 10 });

export const FLARE_RETAINED = new Debuff({});

export const ELECTRO_FLARE: Debuff = new Debuff({
  name: "Electro Flare", maxStacks: 10, duration: 60 * 15,
  display: () => `Electro Flare x${frozenStacks()} (tick in ${Math.round(tickInEnemy(ELECTRO_FLARE) / 6) / 10}s)`,
  applyStats: () => {
    if (!isType(Subtype.ElectroFlare) || currentHit().mv !== 0) return;
    const rung = negativeStatusRung(ELECTRO_FLARE_DMG, frozenStacks());
    if (rung) addStatAs(rung, Stat.AddMv, rung.mv);
  },
  tick: {
    every: 300,
    fire: () => {
      const held = stacksOfEnemy(ELECTRO_FLARE);
      const rung = negativeStatusRung(ELECTRO_FLARE_DMG, held);
      if (!rung) return;
      queueOnApplier(ELECTRO_FLARE, rung);
      const rage = negativeStatusRung(ELECTRO_RAGE_ACTIONS, stacksOfEnemy(ELECTRO_RAGE));
      if (rage) {
        queueOnApplier(ELECTRO_FLARE, rage);
        revokeEnemy(ELECTRO_RAGE);
      }
      if (!stacksOfEnemy(FLARE_RETAINED)) removeStackEnemy(ELECTRO_FLARE, held - Math.floor(held / 2));
    },
  },
});

export function inflictElectroFlare(n: number): void {
  const before = stacksOfEnemy(ELECTRO_FLARE);
  const over = n - (applyEnemy(ELECTRO_FLARE, n) - before);
  if (over > 0) applyEnemy(ELECTRO_RAGE, over);
}

export const NEGATIVE_STATUSES: Debuff[] = [HAVOC_BANE, GLACIO_CHAFE, ELECTRO_FLARE, FUSION_BURST, AERO_EROSION,
  SPECTRO_FRAZZLE];

function memberNamed(name: string | undefined): TeamMember | undefined {
  for (const s of currentTeam().slots) if (s.name === name) return s;
  return undefined;
}

export function queueOnApplier(status: Debuff, rung: Action): void {
  const applier = memberNamed(currentTeam().sourceOf.get(status))?.resonator;
  if (applier) queueOn(applier, rung);
  else queue(rung);
}

export const inflictedNegativeStatus = (): boolean => {
  for (const d of NEGATIVE_STATUSES) if (appliedByMe(d) > 0) return true;
  return false;
};

export const anyNegativeStatusInflicted = (): boolean => {
  for (const d of NEGATIVE_STATUSES) if (applied(d) > 0) return true;
  return false;
};

export const hasNegativeStatus = (): boolean => {
  for (const d of NEGATIVE_STATUSES) if (stacksOfEnemy(d) > 0) return true;
  return false;
};

export const inflictedNegativeStatusBy = (member: TeamMember): boolean => {
  for (const d of NEGATIVE_STATUSES) if (appliedByMember(d, member) > 0) return true;
  return false;
};

export const inflictedBy = (d: Debuff, member: TeamMember): boolean => appliedByMember(d, member) > 0;
