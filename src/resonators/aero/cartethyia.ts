import { Rarity, Stat, Attribute, WeaponType, Type, Subtype, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence, matrix } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { appliedByMember, casting, currentCast, runningAction, runningAnyOf, currentMember, currentTeam, isActive, reduceCooldown, queue, applyCurrent, applyEnemy, applyOthers, applyTeam, isHeld, maxStackIncrease, consume, revokeCurrent, revokeEnemy, revokeTeam, setStacksSelf, stacksOf, stacksOfEnemy, forte2, addGain, addStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { Action, ActionGroup } from "../../engine/def/action.js";
import { tuneBreak, SWORD_BREAK, BROADBLADE_BREAK, breakWhen } from "../../engine/def/tunebreak.js";
import { AERO_EROSION, AERO_EROSION_ACTIONS, hasNegativeStatus, inflictedNegativeStatusBy, negativeStatusRung, EROSION_HASTE, HEALS } from "../../engine/def/status.js";
import { DEFIERS_THORN, RED_SPRING } from "../../weapons/sword.js";
import { EMERALD_OF_GENESIS } from "../../weapons/standard.js";
import { LUMINGLOSS, FEATHER_EDGE } from "../../weapons/battlepass.js";
import { FLEURDELYS_MAINSLOT, WINDWARD_5PC, FLEURDELYS } from "../../echoes/rinascita.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { timed } from "../timed.js";
import FRAMES from "../../../import/1409.json" with { type: "json" };

function cartethyiaAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Aero, scaling: Scaling.Hp, ...def });
}

const SWORD_OF_DIVINITY = new Buff({ name: "Cartethyia: Sword of Divinity's Shadow", duration: 60 * 20 });
const SWORD_OF_DISCORD = new Buff({ name: "Cartethyia: Sword of Discord's Shadow", duration: 60 * 20 });
const SWORD_OF_VIRTUE = new Buff({ name: "Cartethyia: Sword of Virtue's Shadow", duration: 60 * 20 });
const SHADOWS = [new Buff({ /* name: "Cartethyia: 1 Sword Shadow" */ }),
  new Buff({ /* name: "Cartethyia: 2 Sword Shadows" */ }), new Buff({ /* name: "Cartethyia: 3 Sword Shadows" */ })];
function syncSwords(): void {
  const n = [SWORD_OF_VIRTUE, SWORD_OF_DIVINITY, SWORD_OF_DISCORD].filter((g) => isHeld(g)).length;
  SHADOWS.forEach((b, i) => {
    if (isHeld(b) !== (n === i + 1)) { if (n === i + 1) applyCurrent(b, 1); else revokeCurrent(b); }
  });
}

const MANIFEST = new Buff({ name: "Cartethyia: Manifest", duration: 60 * 12 });

const MAY_TEMPEST_READY = new Buff({ name: "Fleurdelys: May Tempest Break the Tides Ready", lostOnSwap: true,
  lostWith: MANIFEST });

const EROSION_BURST = {
  updateDebuffs: () => {
    const rung = negativeStatusRung(AERO_EROSION_ACTIONS, stacksOfEnemy(AERO_EROSION));
    if (!rung) return;
    queue(rung);
    consume(AERO_EROSION, 1);
  },
};

const BA1 = cartethyiaAction("Sword to Carve My Forms 1", timed(FRAMES["1409001 AM_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded, lacks: MANIFEST }));
const DC = cartethyiaAction("Sword to Carve My Forms", timed(FRAMES["1409013 AM_Attack03_limitdodge"],
  { cast: Cast.DodgeCounter }));
const HA = cartethyiaAction("Sword to Carve My Forms", timed(FRAMES["1409041 AM_Hattack"],
    { cast: Cast.Heavy, castPosition: Position.Grounded, type: Type.Basic, bullets: [{ hit: 1, updateDebuffs: () => {
      revokeCurrent(SWORD_OF_DISCORD);
      syncSwords();
    } }, { hit: 4, updateDebuffs: () => {
      applyCurrent(SWORD_OF_DISCORD, 1);
      syncSwords();
    } }] }));

const RECALL = {
  updateBuffs: () => {
    const recalled = [SWORD_OF_VIRTUE, SWORD_OF_DIVINITY, SWORD_OF_DISCORD].filter((s) => isHeld(s)).length;
    if (isHeld(CT_S2) && recalled) reduceCooldown(Skill, 60 * recalled);
    if (isHeld(SWORD_OF_VIRTUE)) { revokeCurrent(SWORD_OF_VIRTUE); applyCurrent(HEART_OF_VIRTUE, 1); }
    if (isHeld(SWORD_OF_DIVINITY)) { revokeCurrent(SWORD_OF_DIVINITY); applyCurrent(MANDATE_OF_DIVINITY, 1); }
    if (isHeld(SWORD_OF_DISCORD)) { revokeCurrent(SWORD_OF_DISCORD); applyCurrent(POWER_OF_DISCORD, 1); }
    syncSwords();
  },
};
const PLUNGE = { endPosition: Position.Grounded, cast: Cast.Basic, subtype: Subtype.AeroErosion, ...RECALL };
const Plunge = cartethyiaAction("Plunging Attack", { castStamina: -3000, castPosition: Position.Midair,
  lacks: MANIFEST, totalFrames: 45, castPriority: 5, ...PLUNGE, bullets: [{ hitFrame: 32, mv: 565, energy: 133,
  concerto: 186, offtune: 4248 }]});
const Plunge1 = cartethyiaAction("Plunging Attack (1 Sword Shadow)", { castStamina: -3000,
  castPosition: Position.Midair, inputPriority: 1, holds: SHADOWS[0]!, lacks: MANIFEST, totalFrames: 45,
    castPriority: 5,
  ...PLUNGE, bullets: [{ hitFrame: 32, mv: 565, energy: 133, concerto: 186, offtune: 4248 }]});
const Plunge2 = cartethyiaAction("Plunging Attack (2 Sword Shadows)", { castStamina: -3000,
  castPosition: Position.Midair, inputPriority: 1, holds: SHADOWS[1]!, lacks: MANIFEST, totalFrames: 51,
    castPriority: 5,
  ...PLUNGE, bullets: [
    { hitFrame: 33, mv: 330, energy: 45, concerto: 62, offtune: 1416 },
    { hitFrame: 41, commitFrame: 33, mv: 330, energy: 45, concerto: 62, offtune: 1416 },
    { hitFrame: 48, commitFrame: 33, mv: 330, energy: 45, concerto: 62, offtune: 1416 },
  ]});
const Plunge3 = cartethyiaAction("Plunging Attack (3 Sword Shadows)", { castStamina: -3000,
  castPosition: Position.Midair, inputPriority: 1, holds: SHADOWS[2]!, lacks: MANIFEST, totalFrames: 51,
    castPriority: 5,
  ...PLUNGE, bullets: [
    { hitFrame: 32, mv: 1129, energy: 45, concerto: 62, offtune: 1416 },
    { hitFrame: 42, commitFrame: 32, mv: 1129, energy: 45, concerto: 62, offtune: 1416 },
    { hitFrame: 52, commitFrame: 32, mv: 1129, energy: 45, concerto: 62, offtune: 1416 },
  ]});

const Skill = cartethyiaAction("Sword to Bear Their Names", timed(FRAMES["1409012 AM_Skill1"],
    { cast: Cast.Skill, endPosition: Position.Midair, cooldown: 60 * 14, type: Type.Basic,
    bullets: [{ hit: 4, updateDebuffs: () => {
      applyEnemy(AERO_EROSION, 2);
      revokeCurrent(SWORD_OF_VIRTUE);
      syncSwords();
    } }, { hitFrame: 45, commitFrame: 4, element: null, type: null, subtype: null, updateDebuffs: () => {
      applyCurrent(SWORD_OF_VIRTUE, 1);
      syncSwords();
    } }] }));
const Intro = cartethyiaAction("Sword to Mark Tide's Trace", timed(FRAMES["1409061 AM_QTE"],
  { cast: Cast.Intro, lacks: MANIFEST, updateBuffs: () => revokeTeam(WINDS_DIVINE_BLESSING),
  bullets: [{ hit: 4, updateDebuffs: () => applyEnemy(AERO_EROSION,
      2) }, { hitFrame: 6, element: null, type: null, subtype: null, updateDebuffs: () => {
      applyCurrent(SWORD_OF_DISCORD, 1);
      syncSwords();
    } }, { hitFrame: 60, commitFrame: 35, element: null, type: null, subtype: null, updateDebuffs: () => {
      revokeCurrent(SWORD_OF_DISCORD);
      syncSwords();
    } }, { hitFrame: 67, commitFrame: 35, element: null, type: null, subtype: null, updateDebuffs: () => {
      applyCurrent(SWORD_OF_DISCORD, 1);
      syncSwords();
    } }] }));
const BA2 = cartethyiaAction("Sword to Carve My Forms 2", timed(FRAMES["1409002 AM_Attack02"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA1, Plunge, Plunge1, Plunge2, Plunge3, Intro] }));
const BA3 = cartethyiaAction("Sword to Carve My Forms 3", timed(FRAMES["1409003 AM_Attack03"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA2] }));
const BA4 = cartethyiaAction("Sword to Carve My Forms 4", timed(FRAMES["1409004 AM_Attack04"],
    { cast: Cast.Basic, inputPriority: 1, after: [BA3], bullets: [{ hit: 4, updateDebuffs: () => {
      applyEnemy(AERO_EROSION, 1);
      revokeCurrent(SWORD_OF_DIVINITY);
      syncSwords();
    } }, { hitFrame: 47, commitFrame: 11, element: null, type: null, subtype: null, updateDebuffs: () => {
      applyCurrent(SWORD_OF_DIVINITY, 1);
      syncSwords();
    } }] }));
const BA234 = new ActionGroup([BA2, BA3, BA4]);

const FBA1 = cartethyiaAction("Tempest 1", timed(FRAMES["1409201 AM_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded, holds: MANIFEST, node: Node.Forte }));
const FDC = cartethyiaAction("Tempest", timed(FRAMES["1409208 AM_Attack03_limitdodge"], { cast: Cast.DodgeCounter,
  holds: MANIFEST, node: Node.Forte }));
const UpwardCut = cartethyiaAction("Tempest Upward Cut", timed(FRAMES["1409260 AM_Jump_Start"],
  { cast: Cast.Basic, input: Input.Jump, castPosition: Position.Grounded, holds: MANIFEST, endPosition: Position.Midair,
  node: Node.Forte }));
const FMA1 = cartethyiaAction("Tempest 1", timed(FRAMES["1409275 AM_AirAttack03_new"],
  { cast: Cast.Basic, castPosition: Position.Midair, holds: MANIFEST, node: Node.Forte, bullets: [{ hit: 1, forte2: 3 },
  { hit: 2, forte2: 3 }] }));
const FMA2 = cartethyiaAction("Tempest 2", timed(FRAMES["1409279 AM_AirAttack04_new"],
  { cast: Cast.Basic, inputPriority: 1, after: [FMA1], castPosition: Position.Midair, holds: MANIFEST, node: Node.Forte,
  bullets: [{ hit: 1, updateDebuffs: () => fleurdelysErosion() }, { hit: 3, ...EROSION_BURST }] }));
const FMA3 = cartethyiaAction("Tempest 3", timed(FRAMES["1409272 AM_AirAttack02_End midair"],
  { cast: Cast.Basic, input: Input.BasicHold, castPosition: Position.Midair, holds: MANIFEST,
  endPosition: Position.Grounded, node: Node.Forte }));
const FHA = cartethyiaAction("Tempest", timed(FRAMES["1409211 AM_HAtt01"], { cast: Cast.Heavy, inputPriority: 1,
  holds: MANIFEST, castPosition: Position.Grounded, node: Node.Forte, type: Type.Basic }));
const FEHA = cartethyiaAction("Tempest (Enhanced)", timed(FRAMES["1409212 AM_AttackH_chracter"],
  { cast: Cast.Heavy, input: Input.Basic, inputPriority: 1, after: [FHA], holds: MANIFEST, node: Node.Forte,
  type: Type.Basic, bullets: [{ hit: 1, updateDebuffs: () => fleurdelysErosion() }] }));
const UpwardCutAfterHeavy = UpwardCut.onInput(Input.Basic, timed(FRAMES["1409260 AM_Jump_Start"],
  { inputPriority: 1, after: [FEHA], castPosition: Position.Grounded, holds: MANIFEST }));

// Lowered from 69: her mid-air chain and second Skill already outrank it there
const FSkill1 = cartethyiaAction("Sword to Answer Waves' Call", timed(FRAMES["1409253 AM_DAttack02"],
  { cast: Cast.Skill, inputPriority: 1, holds: MANIFEST, endPosition: Position.Midair, cooldown: 60 * 14,
  node: Node.Forte, updateBuffs: () => applyCurrent(MAY_TEMPEST_READY, 1) }));
const FSkill2 = cartethyiaAction("May Tempest Break the Tides", timed(FRAMES["1409252 AM_DAttack03_End"],
  { cast: Cast.Skill, inputPriority: 2, holds: MAY_TEMPEST_READY, node: Node.Forte,
  updateBuffs: () => revokeCurrent(MAY_TEMPEST_READY), bullets: [{ hit: 1, updateDebuffs: () => fleurdelysErosion() },
  { hit: 5, ...EROSION_BURST }] }));
const FIntro = cartethyiaAction("Sword to Call for Freedom", timed(FRAMES["1409061 AM_SkillQTE"],
  { cast: Cast.Intro, holds: MANIFEST, updateBuffs: () => revokeTeam(WINDS_DIVINE_BLESSING) }));
const FBA2 = cartethyiaAction("Tempest 2", timed(FRAMES["1409202 AM_Attack02"], { cast: Cast.Basic, inputPriority: 1,
  after: [FBA1, FIntro], holds: MANIFEST, node: Node.Forte }));
const FBA3 = cartethyiaAction("Tempest 3", timed(FRAMES["1409203 AM_Attack03"], { cast: Cast.Basic, inputPriority: 1,
  after: [FBA2, FMA3, FSkill2], holds: MANIFEST, node: Node.Forte }));
const FBA4 = cartethyiaAction("Tempest 4", timed(FRAMES["1409204 AM_Attack04"], { cast: Cast.Basic, inputPriority: 1,
  after: [FBA3, FDC], holds: MANIFEST, node: Node.Forte }));
const FBA5 = cartethyiaAction("Tempest 5", timed(FRAMES["1409225 AM_Attack05_plus"],
  { cast: Cast.Basic, inputPriority: 1, after: [FBA4], holds: MANIFEST, node: Node.Forte,
  bullets: [{ hit: 1, updateDebuffs: () => fleurdelysErosion() }, { hit: 2, ...EROSION_BURST }] }));

const FBA345 = new ActionGroup([FBA3, FBA4, FBA5]);

const Liberation = cartethyiaAction("A Knight's Heartfelt Prayers", timed(FRAMES["1409052 AM_Bust01_Air"],
  { cast: Cast.Liberation, bullets: [ { hitFrame: 154, element: null, type: null, subtype: null,
  updateDebuffs: () => applyCurrent(MANIFEST, 1) }, { hitFrame: 198, mv: 0 }, ] }));
const Lib2 = cartethyiaAction("Blade of Howling Squall", timed(FRAMES["1409281 AM_Burst02"], { cast: Cast.Liberation,
    inputPriority: 1, minForte2: 120, holds: MANIFEST, cooldown: 60 * 25, castForte2: -120,
    applyStats: () => addStat(Stat.Amp, 20 * Math.min(5, stacksOfEnemy(AERO_EROSION))),
    bullets: [{ hitFrame: 0, element: null, type: null, subtype: null, updateDebuffs: () => applyCurrent(HEALS, 1) },
    { hitFrame: 200, element: null, type: null, subtype: null, updateDebuffs: () => {
      revokeCurrent(MANIFEST);
      revokeCurrent(HEART_OF_VIRTUE);
      revokeCurrent(MANDATE_OF_DIVINITY);
      revokeCurrent(POWER_OF_DISCORD);
      revokeEnemy(EROSION_HASTE);
    } }, { hitFrame: 316, commitFrame: 253, element: null, type: null, subtype: null, updateDebuffs: () => {
      if (isHeld(CT_S6)) applyEnemy(AERO_EROSION, currentTeam().enemyMax(AERO_EROSION));
      else consume(AERO_EROSION, stacksOfEnemy(AERO_EROSION));
      revokeCurrent(CROWN_OF_FATE);
    } }] }));
const Outro = cartethyiaAction("Wind's Divine Blessing", { cast: Cast.Outro, totalFrames: 0,
  updateBuffs: () => applyTeam(WINDS_DIVINE_BLESSING, 1)
});

const HEART_OF_VIRTUE = new Buff({ name: "Cartethyia: Heart of Virtue" });

const MANDATE_OF_DIVINITY = new Buff({
  name: "Cartethyia: Mandate of Divinity",
  stats: [[Stat.Amp, 50, Subtype.AeroErosion]],
  updateBuffs: () => {
    if (currentCast().swapOut) revokeEnemy(EROSION_HASTE);
    else applyEnemy(EROSION_HASTE, 1);
  },
});

const POWER_OF_DISCORD = new Buff({ name: "Cartethyia: Power of Discord" });

const TRUEST_WISHES = new Buff({
  name: "Inherent: A Heart's Truest Wishes",
  stats: [[Stat.HealingReceived, 20]],
  updateBuffs: () => {
    if (casting(Cast.Liberation) && currentMember().resonator?.name === "Aero Rover") addGain({ forte2: 25 });
  },
});
const CT_INHERENT_1 = new Inherent({
  name: "Inherent: A Heart's Truest Wishes",
  updateGlobal: () => applyOthers(TRUEST_WISHES, 1),
});

const CT_INHERENT_2 = new Inherent({
  name: "Inherent: Wind's Indelible Imprint",
  applyStats: () => {
    const held = stacksOfEnemy(AERO_EROSION);
    if (held < 1) return;
    addStat(Stat.DmgBonus, 30 + 10 * Math.min(3, Math.max(0, held - 3)));
  },
});

const WINDS_DIVINE_BLESSING = new Buff({
  name: "Cartethyia: Outro",
  duration: 60 * 20,
  applyStats: () => {
    if (!isActive() || isHeld(CARTETHYIA_RESONATOR) || !hasNegativeStatus()) return;
    addStat(Stat.Amp, 17.5, Attribute.Aero);
  },
});

const CROWN_OF_FATE = new Buff({
  name: "Cartethyia S1: Crown Destined by Fate", maxStacks: 4, duration: 60 * 15,
  applyStats: () => addStat(Stat.CritDmg, 25 * stacksOf(CROWN_OF_FATE)),
});
const CT_S1 = new Sequence({
  name: "Cartethyia S1: Crown Destined by Fate",
  afterAction: () => {
    if (runningAction(Lib2)) return;
    const rungs = Math.min(4, Math.floor(forte2() / 30));
    if (rungs > stacksOf(CROWN_OF_FATE)) setStacksSelf(CROWN_OF_FATE, rungs);
  },
});

const BROKEN_BLADE = new Buff({
  name: "Cartethyia S2: Blade Broken by Tempest",
  updateDebuffs: () => {
    applyEnemy(AERO_EROSION, 3);
    const rung = negativeStatusRung(AERO_EROSION_ACTIONS, stacksOfEnemy(AERO_EROSION));
    if (rung) queue(rung);
    revokeCurrent(BROKEN_BLADE);
  },
});
const CT_S2 = new Sequence({
  name: "Cartethyia S2: Blade Broken by Tempest",
  updateBuffs: () => {
    if (!runningAction(Liberation)) return;
    maxStackIncrease(AERO_EROSION, 3);
    applyCurrent(BROKEN_BLADE, 1);
  },
  applyStats: () => {
    if (currentCast().node === Node.Forte) return;
    if (runningAction(Plunge) || runningAction(Plunge1) || runningAction(Plunge2) || runningAction(Plunge3))
      addStat(Stat.MulMv, 200);
    else if (casting(Cast.Basic) || casting(Cast.Heavy) || casting(Cast.DodgeCounter) || casting(Cast.Intro))
      addStat(Stat.MulMv, 50);
  },
});

const CT_S3 = new Sequence({
  name: "Cartethyia S3: Prisoner Hanged in the Tower",
  applyStats: () => { if (runningAction(Lib2)) addStat(Stat.MulMv, 100); },
});
function fleurdelysErosion(): void {
  if (isHeld(CT_S3)) applyEnemy(AERO_EROSION, 2);
}

const SACRIFICE = new Buff({
  name: "Cartethyia S4: Sacrifice Made for Salvation",
  duration: 60 * 20,
  stats: [[Stat.DmgBonus, 20]],
});
const CT_S4 = new Sequence({
  name: "Cartethyia S4: Sacrifice Made for Salvation",
  hitGlobal: () => { if (inflictedNegativeStatusBy(currentTeam().slot)) applyTeam(SACRIFICE, 1); },
});

const CT_S5 = new Sequence({ name: "Cartethyia S5: Hope Reshaped in Storms" });

const FLEURDELYS_ATTACKS = new Set<Action>([FIntro, FBA1, FBA2, FBA3, FBA4, FBA5, FDC, FMA1, FMA2, FMA3, FHA, FEHA,
  FSkill1, FSkill2, Lib2]);
const CT_S6 = new Sequence({
  name: "Cartethyia S6: Freedom Found in Storm's Wake",
  hitGlobal: () => {
    if (!appliedByMember(AERO_EROSION, currentTeam().slot)) return;
    if (stacksOfEnemy(AERO_EROSION) < currentTeam().enemyMax(AERO_EROSION)) return;
    const rung = negativeStatusRung(AERO_EROSION_ACTIONS, stacksOfEnemy(AERO_EROSION));
    if (rung) queue(rung);
  },
  applyStats: () => { if (runningAnyOf(FLEURDELYS_ATTACKS)) addStat(Stat.DamageReduce, -40); },
});

const CARTETHYIA_TALENTS = new Talent({
  name: "Cartethyia: Talents",
  stats: [[Stat.CritRate, 8], [Stat.BonusHp, 11.9999997]],
});

const TB_BASE = breakWhen(tuneBreak(91, 91, [0, 91], [0, 70], SWORD_BREAK), { lacks: MANIFEST });
const TB_FORM = breakWhen(tuneBreak(94, 94, [0, 94], [0, 64], BROADBLADE_BREAK), { holds: MANIFEST });

export const CARTETHYIA_RESONATOR = new Resonator({
  id: 1409,
  body: Body.FemaleMS,
  forms: [{ buff: MANIFEST, body: Body.FemaleZ }],
  release: 2.4,
  name: "Cartethyia",
  // matrix: matrix("Cartethyia", 25),
  talent: CARTETHYIA_TALENTS,
  inherent1: CT_INHERENT_1,
  inherent2: CT_INHERENT_2,
  tier: Rarity.Limited,
  element: Attribute.Aero,
  weapon: WeaponType.Sword,
  color: "#5770fc",
  actions: [BA1, BA2, BA2.onInput(Input.SwapIn, timed(FRAMES["1409002 AM_Attack02"], { castPosition: Position.Grounded,
    lacks: MANIFEST })), BA3, BA4, DC, HA,
    Plunge, Plunge.swapIn(), Plunge1, Plunge1.swapIn(), Plunge2,
    Plunge2.swapIn(), Plunge3, Plunge3.swapIn(), Skill, Intro, FBA1, FBA2, FBA3, FBA3.onInput(Input.SwapIn,
      timed(FRAMES["1409203 AM_Attack03"], { castPosition: Position.Grounded, holds: MANIFEST })), FBA4, FBA5, FDC,
    UpwardCut, UpwardCutAfterHeavy, FMA1, FMA1.swapIn(), FMA2, FMA3, FHA, FEHA, FSkill1, FSkill2, FIntro, Liberation,
      Lib2, Outro, TB_BASE,
    TB_FORM],
  maxEnergy: 12500,
  maxForte2: 120,
  updateBuffs: () => syncSwords(),

  stats: [[Stat.BaseHp, 14800], [Stat.BaseAtk, 312.5], [Stat.BaseDef, 611.11]],
});

const CT_ROTATION = new Rotation([
  Intro, BA234,
  Skill, Plunge3, FLEURDELYS,
  Liberation, FSkill1, FMA3, FBA345,
  FSkill2, FBA345,
  Lib2, Outro,
]);

export const CARTETHYIA = new Loadout({
  id: 14091,
  resonator: CARTETHYIA_RESONATOR,
  sequences: [CT_S1, CT_S2, CT_S3, CT_S4, CT_S5, CT_S6],
  weapons: [DEFIERS_THORN, EMERALD_OF_GENESIS, RED_SPRING, LUMINGLOSS, FEATHER_EDGE],
  echoes: new Echoes({
    sets: [new EchoLoadout(FLEURDELYS_MAINSLOT, WINDWARD_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.HP4, Mainstat.Aero3, Mainstat.HP1),
    substats: substats(Substat.CritRate, Substat.CritDmg, Substat.HpPct, Substat.Basic, Substat.FlatHp,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.HpPct, Substat.Basic, Substat.FlatHp,
      Substat.Liberation, Substat.Skill),
  }),
  rotation: CT_ROTATION,
});
