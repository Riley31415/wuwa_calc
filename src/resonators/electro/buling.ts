import { Input, Rarity, Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, Position, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { coordinatedBuff } from "../../engine/hooks/buffs.js";
import { currentCast, runningAction, runningAnyOf, currentHit, isActive, currentTeam, queue, cancelHits, applyTeam, applyCurrent, stacksOfTeam, isHeld, revokeCurrent, revokeTeam, setStacksSelf, stacksOf, addGain, addStatAs, addStat, frozenStacks } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { JUMP, Action, Cooldown, ActionGroup } from "../../engine/def/action.js";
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
import { timed } from "../timed.js";
import FRAMES from "../../../import/1307.json" with { type: "json" };

function bulingAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Electro, scaling: Scaling.Atk, ...def });
}

const MINOR_YANG = new Buff({ name: "Buling: Minor Yang" });
const MINOR_YIN = new Buff({ name: "Buling: Minor Yin" });

const YIN_YANG_BALANCE = new Buff({ name: "Buling: Yin-Yang Balance" });

const MOUNTAIN = { updateDebuffs: () => gainTrigram(1) };
const THUNDER = { updateDebuffs: () => gainTrigram(2) };

const BA1 = bulingAction("Hexagram Calls, Lightning Falls 1", timed(FRAMES["1307001 AM_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded }));
const BA2 = bulingAction("Hexagram Calls, Lightning Falls 2", timed(FRAMES["1307002 AM_Attack02"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA1], bullets: [{ hit: 1, ...MOUNTAIN }] }));
const BA3 = bulingAction("Hexagram Calls, Lightning Falls 3", timed(FRAMES["1307003 AM_Attack03"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA2] }));
const MA = bulingAction("Hexagram Calls, Lightning Falls Plunge", timed(FRAMES["1307022 AM_AirSkill01_End midair"],
  { castPosition: Position.Midair, endPosition: Position.Grounded, cast: Cast.Basic, ...THUNDER }));
const DC = bulingAction("Hexagram Calls, Lightning Falls 3", timed(FRAMES["1307003 AM_Attack03"],
  { cast: Cast.DodgeCounter }));

const BA12 = new ActionGroup([BA1, BA2])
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
const HA_MOUNTAIN_OVER_THUNDER = bulingAction("Mountain Over Thunder", timed(FRAMES["1307011 AM_Attack_Hold01AB"],
  { cast: Cast.Heavy, inputPriority: 1, minForte1: 2, holds: MOUNTAIN_OVER_THUNDER_READY, bullets: [YANG] }));
const HA_THUNDER_OVER_MOUNTAIN = bulingAction("Thunder Over Mountain", timed(FRAMES["1307012 AM_Attack_Hold01BA"],
  { cast: Cast.Heavy, inputPriority: 1, minForte1: 2, holds: THUNDER_OVER_MOUNTAIN_READY, bullets: [YANG] }));
const HA_TWIN_MOUNTAINS = bulingAction("Twin Mountains", timed(FRAMES["1307013 AM_Attack_Hold02AA"],
    { cast: Cast.Heavy, type: null, inputPriority: 1, minForte1: 2, holds: TWIN_MOUNTAINS_READY,
    bullets: [ consume(() => {
  banksMinor(MINOR_YIN, MINOR_YANG);
  applyCurrent(HEALS, 1);
}), ] }));
const HA_TWIN_THUNDERS = bulingAction("Twin Thunders", timed(FRAMES["1307014 AM_Attack_Hold02BB"],
    { cast: Cast.Heavy, type: null, inputPriority: 1, minForte1: 2, holds: TWIN_THUNDERS_READY,
    bullets: [ consume(() => {
  banksMinor(MINOR_YIN, MINOR_YANG);
  applyCurrent(HEALS, 1);
  applyTeam(TWIN_THUNDERS_HEALS, 7);
}), ] }));
const TWIN_THUNDERS_HEALS = coordinatedBuff("Buling: Twin Thunders (heals)", 7, () => BULING_RESONATOR, heal);
const GhostGateOmen = bulingAction("Ghost Gate Omen", { cast: Cast.Heavy, castStamina: -2000,
  castPriority: 2, resetForte1: true, updateBuffs: () => setTrigrams(1 << 8)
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

const Skill = bulingAction("In Shadow Thunder Stirs", timed(FRAMES["1307041 AM_Skill01"],
  { cast: Cast.Skill, cooldown: 60 * 15, updateBuffs: () => gainTrigram(2) }));
const BA4 = bulingAction("Hexagram Calls, Lightning Falls 4", timed(FRAMES["1307004 AM_Attack04"],
  { inputPriority: 1, after: [BA3, Skill, DC], cast: Cast.Basic, ...THUNDER }));

const LIB_CD = new Cooldown({ frames: 60 * 24 });
const Harmony = bulingAction("Flashing Thunder Spell - Harmony", timed({ ...FRAMES["1307051 AM_Burst01 c01fa921"],
    hits: FRAMES["1307051 AM_Burst01 c01fa921"].hits.slice(0, 1) }, { cast: Cast.Liberation, inputPriority: 1,
    holds: YIN_YANG_BALANCE, cooldown: LIB_CD, bullets: [{ hitFrame: 0, element: null, type: null, subtype: null,
    updateDebuffs: () => {
  if (isHeld(BL_S5)) inflictElectroFlare(6);
} }], updateBuffs: () => {
  for (const stage of THUNDER_SPELL_STAGES) revokeTeam(stage);
  applyTeam(PRIMORDIAL_QI, 1);
  revokeCurrent(YIN_YANG_BALANCE);
  cancelHits(ARRAYS);
  applyTeam(FIVE_THUNDERS_ARRAY, 1);
  queue(FiveThundersArray);
} }));
const FlashingThunderSpell = bulingAction("Flashing Thunder Spell", timed(FRAMES["1307051 AM_Burst01"],
  { cast: Cast.Liberation, cooldown: LIB_CD }));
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

const Intro = bulingAction("Summon and Smite", timed(FRAMES["1307061 AM_SkillQte"],
  { cast: Cast.Intro, bullets: [{ hit: 1, updateDebuffs: () => inflictElectroFlare(4) }, { hitFrame: 0, element: null,
  type: null, subtype: null, updateDebuffs: () => applyCurrent(HEALS, 1) }] }));
const Outro = bulingAction("Exorcism Spell", { cast: Cast.Outro, totalFrames: 0,
  updateBuffs: () => {
    applyTeam(BULING_OUTRO, 1);
    applyTeam(EXORCISM_HEALS, 16);
  }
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
      if (next && currentCast().input === Input.Intro) {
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
  Skill, BA4.commit(0, JUMP), MA, BA12, HA, HA, FALLACY, FORMRENDER,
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
