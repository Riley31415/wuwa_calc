import { Rarity, Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { coordinatedBuff } from "../../engine/hooks/buffs.js";
import { casting, runningAction, runningAnyOf, currentHit, isActive, currentTeam, queue, cancelHits, applyTeam, applyCurrent, stacksOfTeam, isHeld, revokeCurrent, revokeTeam, setStacksSelf, stacksOf, addGain, addStatAs, addStat, frozenStacks } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { Action, Cooldown, ActionGroup, SUCCESSFUL_DODGE } from "../../engine/def/action.js";
import { SWAPIN } from "../../engine/def/markers.js";
import { ActionField } from "../../engine/def/field.js";
import type { BulletDef } from "../../engine/def/actiondef.js";
import { HEALS, heal, inflictElectroFlare } from "../../engine/def/status.js";
import { VARIATION } from "../../weapons/standard.js";
import { REJUV_5PC, FALLACY, FALLACY_MAINSLOT } from "../../echoes/jinzhou.js";
import { FORMRENDER_MAINSLOT, TINGED_YEARNING_5PC, FORMRENDER } from "../../echoes/mengzhou.js";
import { JINHSI_RESONATOR } from "../spectro/jinhsi.js";
import { SUOMING_RESONATOR } from "./suoming.js";
import { HSIN_RESONATOR } from "./hsin.js";
import { mainstats, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";

function bulingAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Electro, scaling: Scaling.Atk, ...def });
}

const MINOR_YANG = new Buff({ name: "Buling: Minor Yang" });
const MINOR_YIN = new Buff({ name: "Buling: Minor Yin" });

const YIN_YANG_BALANCE = new Buff({ name: "Buling: Yin-Yang Balance" });

const MOUNTAIN = { updateDebuffs: () => gainTrigram(1) };
const THUNDER = { updateDebuffs: () => gainTrigram(2) };

const BA1 = bulingAction("Basic - Hexagram Calls, Lightning Falls 1", { input: Input.Basic,
  castPosition: Position.Grounded, animFrames: 28, castPriority: 2, node: Node.Normal, cast: Cast.Basic,
  type: Type.Basic, bullets: [
    { hitFrame: 14, commitFrame: 8, mv: 2073, energy: 53, concerto: 167, offtune: 1668 },
    { hitFrame: 20, commitFrame: 8, mv: 2073, energy: 53, concerto: 167, offtune: 1668 },
  ]});
const BA2 = bulingAction("Basic - Hexagram Calls, Lightning Falls 2", { input: Input.Basic, inputPriority: 1,
  after: [BA1], animFrames: 45, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 8, commitFrame: 2, mv: 3345, energy: 85, concerto: 270, offtune: 2692,
      ...MOUNTAIN },
    { hitFrame: 15, commitFrame: 2, mv: 3345, energy: 85, concerto: 270, offtune: 2692 },
  ]});
const BA3 = bulingAction("Basic - Hexagram Calls, Lightning Falls 3", { input: Input.Basic, inputPriority: 1,
  after: [BA2], animFrames: 31, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 1, mv: 2351, energy: 60, concerto: 190, offtune: 1892 },
    { hitFrame: 10, commitFrame: 1, mv: 2351, energy: 60, concerto: 190, offtune: 1892 },
  ]});
const MA = bulingAction("Mid-air - Hexagram Calls, Lightning Falls Plunge", { castStamina: -3000, input: Input.Basic,
  castPosition: Position.Midair, endPosition: Position.Grounded, animFrames: 46, animPriority: { 41: 3 },
  castPriority: 6, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 39, mv: 7396, energy: 124, concerto: 496, offtune: 4960 }], ...THUNDER });
const DC = bulingAction("Dodge Counter - Hexagram Calls, Lightning Falls 3", { inputPriority: 10, input: Input.Basic,
  after: [SUCCESSFUL_DODGE], animFrames: 31, castPriority: 2, node: Node.Normal, cast: Cast.DodgeCounter,
  type: Type.Basic, bullets: [
    { hitFrame: 1, mv: 2351, energy: 60, concerto: 190, offtune: 1892 },
    { hitFrame: 10, commitFrame: 1, mv: 2351, energy: 60, concerto: 190, offtune: 1892 },
  ]});

const BA12 = new ActionGroup("Basic - Hexagram Calls, Lightning Falls 12", [BA1, BA2])
const banksMinor = (minor: Buff, other: Buff): void => {
  spendTrigrams();
  applyCurrent(minor, 1);
  if (isHeld(other)) {
    revokeCurrent(MINOR_YANG);
    revokeCurrent(MINOR_YIN);
    applyCurrent(YIN_YANG_BALANCE, 1);
  }
};
const consume = (effect: () => void) => ({ hitFrame: 40, concerto: 1500, forte1: -2, element: null, type: null,
  subtype: null, updateDebuffs: effect });
const YANG = consume(() => banksMinor(MINOR_YANG, MINOR_YIN));
const MOUNTAIN_OVER_THUNDER_READY = new Buff({ /* name: "Buling: Mountain Over Thunder Ready" */ });
const THUNDER_OVER_MOUNTAIN_READY = new Buff({ /* name: "Buling: Thunder Over Mountain Ready" */ });
const TWIN_MOUNTAINS_READY = new Buff({ /* name: "Buling: Twin Mountains Ready" */ });
const TWIN_THUNDERS_READY = new Buff({ /* name: "Buling: Twin Thunders Ready" */ });
// Keyed by the two leftmost slots of TRIGRAMS: first | second << 2
const PAIR_READY = new Map<number, Buff>([[1 | (2 << 2), MOUNTAIN_OVER_THUNDER_READY],
  [2 | (1 << 2), THUNDER_OVER_MOUNTAIN_READY],
  [1 | (1 << 2), TWIN_MOUNTAINS_READY], [2 | (2 << 2), TWIN_THUNDERS_READY]]);
const HA_MOUNTAIN_OVER_THUNDER = bulingAction("Heavy - Mountain Over Thunder", { castStamina: -2000,
  input: Input.BasicHold,
  inputPriority: 1, minForte1: 2, holds: MOUNTAIN_OVER_THUNDER_READY, animFrames: 70, animPriority: { 70: 2 },
  castPriority: 3, node: Node.Normal, cast: Cast.Heavy, type: Type.Heavy,
  bullets: [YANG, { hitFrame: 46, commitFrame: 40, mv: 17893, energy: 300, offtune: 8000 }] });
const HA_THUNDER_OVER_MOUNTAIN = bulingAction("Heavy - Thunder Over Mountain", { castStamina: -2000,
  input: Input.BasicHold,
  inputPriority: 1, minForte1: 2, holds: THUNDER_OVER_MOUNTAIN_READY, animFrames: 70, animPriority: { 70: 2 },
  castPriority: 3, node: Node.Normal, cast: Cast.Heavy, type: Type.Heavy,
  bullets: [YANG, { hitFrame: 46, commitFrame: 40, mv: 8947, energy: 300, offtune: 8000 }] });
const HA_TWIN_MOUNTAINS = bulingAction("Heavy - Twin Mountains", { castStamina: -2000, input: Input.BasicHold,
  inputPriority: 1,
  minForte1: 2, holds: TWIN_MOUNTAINS_READY, animFrames: 60, animPriority: { 60: 2 }, castPriority: 3,
  node: Node.Normal, cast: Cast.Heavy, bullets: [
    consume(() => {
      banksMinor(MINOR_YIN, MINOR_YANG);
      applyCurrent(HEALS, 1);
    }),
  ]});
const HA_TWIN_THUNDERS = bulingAction("Heavy - Twin Thunders", { castStamina: -2000, input: Input.BasicHold,
  inputPriority: 1, minForte1: 2,
  holds: TWIN_THUNDERS_READY, animFrames: 60, animPriority: { 60: 2 }, castPriority: 3, node: Node.Normal,
  cast: Cast.Heavy, bullets: [
    consume(() => {
      banksMinor(MINOR_YIN, MINOR_YANG);
      applyCurrent(HEALS, 1);
      applyTeam(TWIN_THUNDERS_HEALS, 7);
    }),
  ]});
const TWIN_THUNDERS_HEALS = coordinatedBuff("Buling: Twin Thunders (heals)", 7, () => BULING_RESONATOR, heal);
const GhostGateOmen = bulingAction("Heavy - Ghost Gate Omen", { castStamina: -2000, castPriority: 2,
  input: Input.BasicHold, node: Node.Normal, cast: Cast.Heavy, resetForte1: true,
  updateBuffs: () => setTrigrams(1 << 8),
});
const HEAVY_FORMS = new Set<Action>([HA_MOUNTAIN_OVER_THUNDER, HA_THUNDER_OVER_MOUNTAIN, HA_TWIN_MOUNTAINS,
  HA_TWIN_THUNDERS]);
const HA = new Action("Heavy - Trigram", {
  resolve: () => {
    const word = stacksOf(TRIGRAMS), a = word & 3, b = (word >> 2) & 3;
    if (!a || !b) return GhostGateOmen;
    if (a === b) return a === 1 ? HA_TWIN_MOUNTAINS : HA_TWIN_THUNDERS;
    return a === 1 ? HA_MOUNTAIN_OVER_THUNDER : HA_THUNDER_OVER_MOUNTAIN;
  },
});

const Skill = bulingAction("Skill - In Shadow Thunder Stirs", { input: Input.Skill, animFrames: 53,
  animPriority: { 47: 2 }, castPriority: 4, cooldown: 60 * 15, node: Node.Skill, cast: Cast.Skill, type: Type.Skill,
  bullets: [
    { hitFrame: 9, commitFrame: 0, mv: 5840, energy: 750, offtune: 3916 },
    { hitFrame: 60, commitFrame: 0, mv: 584, energy: 75, offtune: 392 },
    { hitFrame: 84, commitFrame: 0, mv: 584, energy: 75, offtune: 392 },
    { hitFrame: 108, commitFrame: 0, mv: 584, energy: 75, offtune: 392 },
    { hitFrame: 132, commitFrame: 0, mv: 584, energy: 75, offtune: 392 },
    { hitFrame: 156, commitFrame: 0, mv: 584, energy: 75, offtune: 392 },
    { hitFrame: 180, commitFrame: 0, mv: 584, energy: 75, offtune: 392 },
    { hitFrame: 204, commitFrame: 0, mv: 584, energy: 75, offtune: 392 },
    { hitFrame: 228, commitFrame: 0, mv: 584, energy: 75, offtune: 392 },
    { hitFrame: 252, commitFrame: 0, mv: 584, energy: 75, offtune: 392 },
    { hitFrame: 276, commitFrame: 0, mv: 584, energy: 75, offtune: 392 },
  ], castConcerto: 2300, updateBuffs: () => gainTrigram(2) });
const BA4 = bulingAction("Basic - Hexagram Calls, Lightning Falls 4", { input: Input.Basic, inputPriority: 1,
  after: [BA3, Skill, DC], animFrames: 60, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 23, mv: 9364, energy: 236, concerto: 754, offtune: 7536 }], ...THUNDER });

const LIB_CD = new Cooldown({ frames: 60 * 24 });
const Harmony = bulingAction("Liberation - Flashing Thunder Spell - Harmony", {
  input: Input.Liberation, inputPriority: 1, holds: YIN_YANG_BALANCE, animFrames: 244, animPriority: { 238: 2 },
    castPriority: 10, timestop: [0, 231], motionStop: [0, 187],
  cooldown: LIB_CD,
  node: Node.Liberation, cast: Cast.Liberation, type: Type.Liberation, bullets: [
    { hitFrame: 0, element: null, type: null, subtype: null, updateDebuffs: () => {
      if (isHeld(BL_S5)) inflictElectroFlare(6);
    } },
    { hitFrame: 187, mv: 53679, offtune: 72000 },
  ], castEnergy: -15000,
  updateBuffs: () => {
    for (const stage of THUNDER_SPELL_STAGES) revokeTeam(stage);
    applyTeam(PRIMORDIAL_QI, 1);
    revokeCurrent(YIN_YANG_BALANCE);
    cancelHits(ARRAYS);
    applyTeam(FIVE_THUNDERS_ARRAY, 1);
    queue(FiveThundersArray);
  },
});
const FlashingThunderSpell = bulingAction("Liberation - Flashing Thunder Spell", {
  input: Input.Liberation, animFrames: 244, animPriority: { 238: 2 }, castPriority: 10, timestop: [0, 231],
    motionStop: [0, 187],
  cooldown: LIB_CD,
  node: Node.Liberation, cast: Cast.Liberation, type: Type.Liberation,
    bullets: [{ hitFrame: 187, mv: 35786, offtune: 36000 }], castEnergy: -15000,
});
const LIB = new Action("Lib", {
  resolve: () => (isHeld(YIN_YANG_BALANCE) ? Harmony : FlashingThunderSpell),
});

function arrayPulls(): BulletDef[] {
  const out: BulletDef[] = [];
  for (let k = 0; k < 11; k++) out.push({ hitFrame: 271 + 120 * k, mv: 1989,
    updateDebuffs: () => inflictElectroFlare(2) });
  out.push({
    hitFrame: 1591, mv: 1989,
    updateDebuffs: () => {
      inflictElectroFlare(2);
      revokeTeam(FIVE_THUNDERS_ARRAY);
    },
  });
  return out;
}
const FIVE_THUNDERS = new ActionField("Buling: Five Thunders Spell Array");
const FiveThundersArray = bulingAction("Liberation - Five Thunders Spell Array", {
  node: Node.Forte, type: Type.Liberation, bullets: arrayPulls(), field: FIVE_THUNDERS,
});
const ARRAYS = new Set<Action>([FiveThundersArray]);

const Intro = bulingAction("Intro - Summon and Smite", {
  input: Input.Intro, endPosition: Position.Grounded, qteFrames: 7, animFrames: 80, blocks: { swap: 59 },
    animPriority: { 70: 2 }, castPriority: 11, motionStop: [7, 60],
  node: Node.Intro, cast: Cast.Intro, type: Type.Intro, bullets: [
    { hitFrame: 0, element: null, type: null, subtype: null, updateDebuffs: () => applyCurrent(HEALS, 1) },
    { hitFrame: 61, commitFrame: 7, mv: 13110, offtune: 8792, updateDebuffs: () => inflictElectroFlare(4) },
  ],
});
const Outro = bulingAction("Outro - Exorcism Spell", {
  animFrames: 0,
  cast: Cast.Outro, input: Input.SwapOut, minConcerto: 10000, castConcerto: -10000,
  updateBuffs: () => {
    applyTeam(BULING_OUTRO, 1);
    applyTeam(EXORCISM_HEALS, 16);
  },
});
const EXORCISM_HEALS = coordinatedBuff("Buling: Outro (heals)", 16, () => BULING_RESONATOR, heal);

function thunderSpell(stage: string, next: (() => Buff) | null, pay: () => void): Buff {
  const self: Buff = new Buff({
    name: `Buling: Thunder Spell - ${stage}`,
    updateGlobal: () => {
      if (!stacksOfTeam(FIVE_THUNDERS_ARRAY)) {
        revokeTeam(self);
        return;
      }
      if (next && casting(Cast.Intro)) {
        revokeTeam(self);
        applyTeam(next(), 1);
      }
    },
    applyStats: () => {
      if (isActive()) pay();
    },
  });
  return self;
}
const HEAVEN_EARTH_MIND = thunderSpell("Heaven, Earth, Mind", null, () => {
  addStat(Stat.DmgBonus, 25, Type.Skill);
  if (currentTeam().slots.find((m) => m.resonator === BULING_RESONATOR)?.isHeld(BL_S6)) {
    addStatAs(BL_S6, Stat.DmgBonus, 25, Type.Skill);
  }
});
const YIN_AND_YANG = thunderSpell("Yin and Yang", () => HEAVEN_EARTH_MIND, () => addStat(Stat.DmgBonus, 10,
  Type.Skill));
const PRIMORDIAL_QI = thunderSpell("Primordial Qi", () => YIN_AND_YANG, () => 0);
const THUNDER_SPELL_STAGES = [PRIMORDIAL_QI, YIN_AND_YANG, HEAVEN_EARTH_MIND];

const FIVE_THUNDERS_ARRAY = new Buff({ name: "Buling: Five Thunders Spell Array", field: FIVE_THUNDERS });

// A packed word: bits 0-7 are four 2-bit slots, oldest first (1 Mountain, 2 Thunder);
// bit 8 is always set, so an empty store is still a held buff
const TRIGRAMS = new Buff({
  name: "Buling: Trigrams", maxStacks: 0x1ff,
  display: (): string => {
    let slots = "";
    for (let shift = 0; shift < 8; shift += 2) slots += "-MT"[(frozenStacks() >> shift) & 3]!;
    return `Buling: Trigrams [${slots}]`;
  },
});

function gainTrigram(kind: number): void {
  const word = stacksOf(TRIGRAMS);
  let trigrams = word & 0xff, n = 0;
  while (n < 4 && (trigrams >> (2 * n)) & 3) n++;
  if (n === 4) { trigrams >>= 2; n = 3; } else addGain({ forte1: 1 });
  setTrigrams((word & ~0xff) | trigrams | (kind << (2 * n)));
}

function spendTrigrams(): void {
  const word = stacksOf(TRIGRAMS);
  setTrigrams((word & ~0xff) | ((word & 0xff) >> 4));
}

function setTrigrams(word: number): void {
  setStacksSelf(TRIGRAMS, word);
  const ready = PAIR_READY.get(word & 15);
  for (const marker of PAIR_READY.values()) if (marker !== ready && isHeld(marker)) revokeCurrent(marker);
  if (ready && !isHeld(ready)) applyCurrent(ready, 1);
}

const BULING_OUTRO = new Buff({
  name: "Buling: Outro",
  duration: 60 * 30,
  stats: [[Stat.Amp, 15]],
});

const BL_INHERENT_1 = new Inherent({ name: "Inherent: Time Arrives, Evil Declines" });

const BL_INHERENT_2 = new Inherent({ name: "Inherent: Earthly Immortal is Here!" });

const BL_S1 = new Sequence({
  name: "Buling S1",
  applyStats: () => { if (runningAction(Harmony)) addStat(Stat.CritRate, 20); }
});

const BL_S2 = new Sequence({
  name: "Buling S2",
  updateDebuffs: () => {
    if (!runningAnyOf(HEAVY_FORMS) || currentHit().index !== 0) return;
    if (isHeld(YIN_YANG_BALANCE) && !isHeld(MINOR_YANG) && !isHeld(MINOR_YIN)) addGain({ energy: 2500 });
  },
});

const BL_S3 = new Sequence({ name: "Buling S3" });

const BL_S4 = new Sequence({
  name: "Buling S4",
  stats: [[Stat.HealingBonus, 20]],
});

const BL_S5 = new Sequence({ name: "Buling S5" });

const BL_S6 = new Sequence({
  name: "Buling S6",
});

const BULING_TALENTS = new Talent({
  name: "Buling: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.HealingBonus, 12]],
});

const BULING_RESONATOR = new Resonator({
  id: 1307,
  body: Body.FemaleMS,
  release: 2.85,
  name: "Buling",
  talent: BULING_TALENTS,
  inherent1: BL_INHERENT_1,
  inherent2: BL_INHERENT_2,
  tier: Rarity.FreeS6,
  element: Attribute.Electro,
  weapon: WeaponType.Rectifier,
  color: "#7a6ff0",
  actions: [BA1, BA1.swapIn(), BA2, BA3, BA4, MA, MA.swapIn(), DC, HA_MOUNTAIN_OVER_THUNDER, HA_THUNDER_OVER_MOUNTAIN,
    HA_TWIN_MOUNTAINS, HA_TWIN_THUNDERS, GhostGateOmen, Skill, Harmony, FlashingThunderSpell, Intro, Outro],
  maxEnergy: 15000,
  maxForte1: 4,

  combatStart: () => applyCurrent(TRIGRAMS, 1 << 8),

  stats: [[Stat.BaseHp, 10625], [Stat.BaseAtk, 225], [Stat.BaseDef, 1258.8866]],
});

const BL_ROTATION = new Rotation([
  SWAPIN, BA1,
  Intro,
  Skill, BA4.jump(), MA, BA12, HA, HA, FALLACY, FORMRENDER,
  LIB, Outro,
]);

export const BULING = new Loadout({
  id: 13071,
  resonator: BULING_RESONATOR,
  weapons: [VARIATION],
  echoes: new Echoes({
    sets: [
    new EchoLoadout(FALLACY_MAINSLOT, REJUV_5PC),
    new EchoLoadout(FORMRENDER_MAINSLOT, TINGED_YEARNING_5PC).requires(JINHSI_RESONATOR, SUOMING_RESONATOR,
      HSIN_RESONATOR),
  ],
    mainstats: [mainstats(Mainstat.CD4, Mainstat.ER3, Mainstat.ER3, Mainstat.ATK1, Mainstat.ATK1)],
    substats: substats(Substat.Er, Substat.CritRate, Substat.CritDmg, Substat.Liberation, Substat.AtkPct,
      Substat.Basic),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.Er, Substat.Liberation, Substat.AtkPct,
      Substat.Basic, Substat.Heavy),
  }),
  rotation: BL_ROTATION,
  sequences: [BL_S1, BL_S2, BL_S3, BL_S4, BL_S5, BL_S6],
});
