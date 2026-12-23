import { Stat, Attribute, WeaponType, Type, Subtype, Cast, Input, Node, Scaling, Position, Body } from "../../engine/def/stats.js";
import { Buff, Debuff, Talent, Inherent, ResonanceMode, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { applied, appliedByMember, casting, isType, runningAction, currentMember, currentTeam, inflicting, queue, addBuff, revokeBuff, applyCurrent, applyEnemy, isHeld, applyTeam, asActor, maxStackIncrease, removeStack, revokeCurrent, revokeEnemy, stacksOf, stacksOfEnemy, forte3, addGain, addStatAs, addStat, frozenStacks } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { SWAP, ActionGroup, Action } from "../../engine/def/action.js";
import { START } from "../../engine/def/markers.js";
import type { ActionDef, BulletDef } from "../../engine/def/actiondef.js";
import { TUNE_RUPTURE_SHIFTING, TUNE_SHIFTABLE, TUNE_BREAK, applyRupture, tuneRuptureResponse, tuneBreak, SWORD_BREAK, breakWhen } from "../../engine/def/tunebreak.js";
import { FUSION_BURST, FUSION_BURST_ACTIONS, queueOnApplier } from "../../engine/def/status.js";
import { EVERBRIGHT_POLESTAR } from "../../weapons/sword.js";
import { EMERALD_OF_GENESIS } from "../../weapons/standard.js";
import { FEATHER_EDGE } from "../../weapons/battlepass.js";
import { SIGILLUM_MAINSLOT, TRAILBLAZING_STAR_5PC, SIGILLUM } from "../../echoes/lahairoi.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { timedAs } from "../timed.js";
import FRAMES from "../../../import/1210.json" with { type: "json" };

const timed = timedAs({ forte1: null });

function aemeathAction(id: string, def: ActionDef & { lays?: () => void }): Action {
  const { lays, ...rest } = def;
  if (lays && rest.bullets) rest.bullets = laidBehind(rest.bullets, lays);
  return new Action(id, { element: Attribute.Fusion, scaling: Scaling.Atk, ...rest });
}
const event = (frame: number, fn: () => void, commitFrame = frame): BulletDef =>
  ({ hitFrame: frame, commitFrame, element: null, type: null, subtype: null, updateDebuffs: fn });
const laidBehind = (bullets: BulletDef[], lay: () => void): BulletDef[] =>
  bullets.flatMap((b) => [b, event(b.hitFrame + 5, lay, b.commitFrame ?? b.hitFrame)])
    .sort((a, b) => a.hitFrame - b.hitFrame);

const AEMEATH_FORM = new Buff({ name: "Aemeath: Aemeath Form" });
const MECH_FORM = new Buff({ name: "Aemeath: Mech Form" });

const SERAPHIC_DUO = new Buff({
  name: "Aemeath: Seraphic Duo",
  duration: 60 * 5,
});

const UNBOUND = new Buff({
  name: "Aemeath: Heavenfall Edict - Unbound",
  duration: 60 * 60,
  // Instant Response is ended here, not in its own hook, so that can't race the re-entry below
  afterAction: () => {
    if (runningAction(AHA2) || runningAction(MHA2) || runningAction(Lib2)) revokeCurrent(INSTANT_RESPONSE);
    if (runningAction(Lib2)) revokeCurrent(UNBOUND);
    else if (forte3() >= 4) applyCurrent(INSTANT_RESPONSE, 1);
  },
});

function toMech(): void {
  revokeCurrent(AEMEATH_FORM);
  applyCurrent(MECH_FORM, 1);
}
function toAemeath(): void {
  revokeCurrent(MECH_FORM);
  applyCurrent(AEMEATH_FORM, 1);
}
const TO_MECH = { updateBuffs: toMech };
const TO_AEMEATH = { updateBuffs: toAemeath };
const DUO = { updateBuffs: () => applyCurrent(SERAPHIC_DUO, 1) };
const AE = {};
const MECH = {};

const ABA1 = aemeathAction("Aemeath 1", timed(FRAMES["12101001 AM_Attack01"], { castPosition: Position.Grounded,
  holds: AEMEATH_FORM, lacks: MECH_FORM, ...AE, cast: Cast.Basic }));
function laysEvery3s(skill: string): { lays: () => void } {
  const icd = new Buff({ name: `Aemeath: ${skill} (lay cooldown)`, duration: 60 * 3 });
  return {
    lays: () => {
      if (isHeld(icd)) return;
      applyCurrent(icd, 1);
      aemeathLays();
    },
  };
}
const AHA1 = aemeathAction("Aemeath: Charged I", timed(FRAMES["12101009 AM_AttackL01_End1"], { castStamina: -2000,
  holds: AEMEATH_FORM, ...AE, cast: Cast.Heavy, type: Type.Liberation, bullets: [{ hit: 1, updateDebuffs: () => {
    if (isHeld(AE_S3) && isHeld(INSTANT_RESPONSE)) aemeathLays();
  } }] }));
const AMA = aemeathAction("Aemeath Plunge", timed(FRAMES["12101007 AM_AirAttack_End midair"],
  { castPosition: Position.Midair, holds: AEMEATH_FORM, lacks: MECH_FORM, endPosition: Position.Grounded, ...AE,
  cast: Cast.Basic }));
const ADC = aemeathAction("Aemeath", timed(FRAMES["12101006 AM_LmitDodge_A3_New"], { holds: AEMEATH_FORM, ...AE,
  cast: Cast.DodgeCounter }));

const MBA1 = aemeathAction("Mech 1", timed(FRAMES["12102001 AM_Attack01_GD"], { castPosition: Position.Grounded,
  holds: MECH_FORM, ...MECH, cast: Cast.Basic }));
const MHA1 = aemeathAction("Mech: Charged I", timed(FRAMES["12102007 AM_AttackL01_End_GD_Child"], { holds: MECH_FORM,
  ...MECH, cast: Cast.Heavy, type: Type.Liberation, bullets: [{ hit: 1, updateDebuffs: () => {
    if (isHeld(AE_S3) && isHeld(INSTANT_RESPONSE)) aemeathLays();
  } }] }));
const MDC = aemeathAction("Mech", timed(FRAMES["12102005 AM_LimitDoge_A3_GD_New"], { holds: MECH_FORM, ...MECH,
  cast: Cast.DodgeCounter }));

const DUET = { node: Node.Forte, cast: Cast.Skill, type: Type.Liberation, castForte2: -10000 };
const isDuet = (): boolean => runningAction(AmyFSkill) || runningAction(MechFSkill);
const Duet = new Action("Seraphic Duet Resolver", { cast: Cast.Skill, resolve: () => (isHeld(MECH_FORM) ? MechFSkill
  : AmyFSkill) });

const Lib1 = aemeathAction("Heavenfall Edict: Overdrive", timed(FRAMES["12101201 AM_Burst01"], { cast: Cast.Liberation,
    cooldown: 60 * 25, castForte3: 1, updateBuffs: () => {
    toMech();
    applyCurrent(UNBOUND, 1);
    applyCurrent(STARDUST, 2);
  } }));
const Lib2 = aemeathAction("Heavenfall Edict: Finale", timed(FRAMES["12101202 AM_Burst02"], { cast: Cast.Liberation,
    inputPriority: 1, minForte2: 20000, minForte3: 4, holds: UNBOUND, cooldown: 60 * 25, castForte3: -4,
    updateBuffs: () => {
    toAemeath();
    revokeCurrent(SERAPHIC_DUO);
  } }));

const INTRO_DEF = { cast: Cast.Intro, updateBuffs: () => applyCurrent(STARLUME,
  1) };
const Intro = aemeathAction("Songs Across the Universe", timed(FRAMES["12101008 AM_SkillQTE_New"],
  { lacks: MECH_FORM, endPosition: Position.Grounded, ...AE, ...laysEvery3s("Songs Across the Universe"), ...INTRO_DEF,
  castConcerto: 1000 }));
const EIntro = aemeathAction("Debut of Meteoric Radiance", timed(FRAMES["12101008 AM_SkillQTE_GD"],
  { holds: MECH_FORM, endPosition: Position.Grounded, ...MECH, ...laysEvery3s("Debut of Meteoric Radiance"),
  ...INTRO_DEF, castConcerto: 1000 }));

const Outro = aemeathAction("Silent Protection", { cast: Cast.Outro, totalFrames: 0,
  updateBuffs: () => {
    const buff = isHeld(MODE_BURST) ? SILENT_PROTECTION_BURST : SILENT_PROTECTION_RUPTURE;
    for (const m of currentTeam().slots) {
      if (!m.resonator || m.resonator === AEMEATH_RESONATOR) continue;
      revokeBuff(m.resonator, buff);
      addBuff(m.resonator, buff, 1);
    }
  }
});

const STARLUME = new Buff({
  name: "Aemeath: Starlume Acceleration",
  duration: 60 * 15,
  updateBuffs: () => {
    if (runningAction(Lib1)) addGain({ forte3: 1 });
  },
  afterAction: () => { if (runningAction(Lib1)) revokeCurrent(STARLUME); },
});

const STARDUST = new Buff({
  name: "Aemeath: Stardust Resonance", maxStacks: 2, duration: 60 * 30,
  applyStats: () => {
    if (runningAction(Volley)) addStat(Stat.AddMv, 10935 * 5);
    if (!runningAction(DuetBurst)) return;
    addStat(Stat.MulMv, 200);
    if (isHeld(AE_S2)) addStatAs(AE_S2, Stat.MulMv, 200);
  },
  afterAction: () => { if (runningAction(Volley) || runningAction(DuetBurst)) removeStack(STARDUST, 1); },
});

const INSTANT_RESPONSE = new Buff({
  name: "Aemeath: Instant Response",
  updateBuffs: () => {
    if ((runningAction(AHA2) || runningAction(MHA2)) && isHeld(UNBOUND)) addGain({ forte2: 20000 });
  },
  afterAction: () => {
    if (isHeld(UNBOUND) || !isHeld(INSTANT_RESPONSE)) return;
    if (runningAction(AHA2) || runningAction(MHA2) || runningAction(Lib2)) revokeCurrent(INSTANT_RESPONSE);
  },
});
const AHA2 = aemeathAction("Aemeath: Charged II", timed(FRAMES["12101011 AM_AttackL01_End2"], { castStamina: -2000,
    inputPriority: 1, holds: [AEMEATH_FORM, INSTANT_RESPONSE], ...AE, cast: Cast.Heavy, type: Type.Liberation,
    bullets: [{ hit: 1, updateDebuffs: () => {
      if (isHeld(AE_S3) && isHeld(INSTANT_RESPONSE)) aemeathLays();
    } }] }));
const MHA2 = aemeathAction("Mech: Charged II", timed(FRAMES["12102009 AM_AttackL01_End_Ex_GD"],
    { inputPriority: 1, holds: [MECH_FORM, INSTANT_RESPONSE], ...MECH, cast: Cast.Heavy, type: Type.Liberation,
    bullets: [{ hit: 1, updateDebuffs: () => {
  if (isHeld(AE_S3) && isHeld(INSTANT_RESPONSE)) aemeathLays();
} }] }));

const AE_INHERENT_1 = new Inherent({
  name: "Inherent: Before All Sounds",
  applyStats: () => {
    if ((isHeld(INSTANT_RESPONSE) || isHeld(BRILLIANCE)) && casting(Cast.Heavy)) addStat(Stat.Amp, 200);
  },
});

const AEMEATH_TALENTS = new Talent({
  name: "Aemeath: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.CritRate, 8]],
});

const AE_INHERENT_2 = new Inherent({
  name: "Inherent: Between the Stars",
  hitGlobal: () => {
    const actor = currentTeam().slot;
    const slot = 1 << currentTeam().active;
    if (isHeld(MODE_BURST)) {
      if (!appliedByMember(FUSION_BURST, actor) || (stacksOf(BETWEEN_THE_STARS_BURST) & slot) !== 0) return;
      applyCurrent(BETWEEN_THE_STARS_BURST, slot);
      return;
    }
    if (!appliedByMember(TUNE_RUPTURE_SHIFTING, actor) && !isType(Type.Rupture)) return;
    if ((stacksOf(BETWEEN_THE_STARS_RUPTURE) & slot) !== 0) return;
    applyCurrent(BETWEEN_THE_STARS_RUPTURE, slot);
  },
});

const TB_BASE = breakWhen(tuneBreak(90, 90, [0, 89], [0, 68], SWORD_BREAK), { lacks: MECH_FORM });
const TB_FORM = breakWhen(tuneBreak(94, 94, [0, 94], [0, 64], [[4, 17334], [48, 22666], [74, 120000]]),
  { holds: MECH_FORM });

const BRILLIANCE = new Buff({
  name: "Aemeath S1: Instant Response - Brilliance",
  updateBuffs: () => {
    if ((runningAction(AHA2) || runningAction(MHA2)) && !isHeld(UNBOUND)) addGain({ forte2: 10000 });
  },
  afterAction: () => {
    if (runningAction(AHA2) || runningAction(MHA2) || runningAction(Lib2)) revokeCurrent(BRILLIANCE);
  },
});
const AE_S1 = new Sequence({
  name: "Aemeath S1: Gilded Glimmer of the First Dawn",
  combatStart: () => {
    applyCurrent(BRILLIANCE, 1);
    applyCurrent(INSTANT_RESPONSE, 1);
  },
  applyStats: () => {
    if ((isHeld(INSTANT_RESPONSE) || isHeld(BRILLIANCE)) && casting(Cast.Heavy)) addStat(Stat.CritDmg, 300);
  },
});

const AE_S2 = new Sequence({
  name: "Aemeath S2: Downy Notes of Snowfluff",
  applyStats: () => {
    if (isDuet()) addStat(Stat.MulMv, 100);
    if (runningAction(Volley)) addStat(Stat.MulMv, isHeld(STARDUST) ? 70 : 40);
  },
});

const AE_S3 = new Sequence({
  name: "Aemeath S3: Fervor Sightly Burns Bright as New",
  applyStats: () => {
    if (runningAction(Lib2)) addStat(Stat.MulMv, 100);
    if (runningAction(Lib1)) addStat(Stat.MulMv, 40);
  },
});

const ETHEREAL_WALTZ = new Buff({
  name: "Aemeath S4: Ethereal Waltz on Binary Tides",
  duration: 60 * 30,
  stats: [[Stat.DmgBonus, 20]],
});
const AE_S4 = new Sequence({
  name: "Aemeath S4: Ethereal Waltz on Binary Tides",
  updateBuffs: () => {
    if (runningAction(Intro) || runningAction(EIntro) || runningAction(ArmamentMerge) || runningAction(CallOfDawn) ||
      isDuet()) applyTeam(ETHEREAL_WALTZ, 1);
  },
});

const AE_S5 = new Sequence({ name: "Aemeath S5: Voyage to the Astral Shore" });

// The 140 UniqueAmp1 is a fixed 80%/275% crit averaged out (0.2 + 0.8 x 2.75 = 2.4):
// Tune Rupture DMG has no Subtype to scope a crit to
const AE_S6 = new Sequence({
  name: "Aemeath S6: A Zephyr-Kissed Journey to You",
  // Not in combatStart: her Resonance Mode isn't equipped yet there
  updateGlobal: () => {
    if (!isHeld(MODE_BURST)) { maxStackIncrease(RUPTUROUS_TRAIL, 30); return; }
    maxStackIncrease(FUSION_TRAIL, 30);
  },
  hitGlobal: () => {
    if (!isHeld(MODE_BURST)) return;
    asActor(() => {
      addStat(Stat.CritRate, 80, Subtype.FusionBurst);
      addStat(Stat.CritDmg, 275, Subtype.FusionBurst);
    });
  },
  applyStats: () => {
    addStat(Stat.DamageReduce, -40, Type.Liberation);
    if (runningAction(Volley) || runningAction(Starburst)) addStat(Stat.UniqueAmp1, 140);
  },
});

const AE_SEQUENCES = [AE_S1, AE_S2, AE_S3, AE_S4, AE_S5, AE_S6];

const Starburst = aemeathAction("Starburst", { totalFrames: 0, node: Node.Forte,
  cast: Cast.RuptureResponse, type: Type.Rupture, bullets: [{ hitFrame: 0, mv: 59643 }], scaling: Scaling.Tune });

const Volley = aemeathAction("Forte - Seraphic Duet: Tune Rupture", { node: Node.Forte, type: Type.Rupture,
  bullets: [{ hitFrame: 0, mv: 10935 * 5 }], scaling: Scaling.Tune });

const RUPTUROUS_TRAIL = new Debuff({
  name: "Aemeath: Rupturous Trail", maxStacks: 30, duration: 60 * 30,
  applyStats: () => { if (runningAction(Volley)) addStat(Stat.MulMv, 4 * frozenStacks()); },
  afterHit: () => { if (runningAction(Volley) && stacksOf(STARDUST) !== 2) revokeEnemy(RUPTUROUS_TRAIL); },
});

// The stacks are a bitmask: one bit per team slot that has triggered it
const betweenTheStars = (): number => {
  const slots = frozenStacks();
  return (slots & 1) + ((slots >> 1) & 1) + ((slots >> 2) & 1);
};

const BETWEEN_THE_STARS_RUPTURE = new Buff({
  name: "Inherent: Between the Stars (rupture)", maxStacks: 1 + 2 + 4,
  display: () => `Inherent: Between the Stars (rupture) x${betweenTheStars()}`,
  applyStats: () => {
    const tiers = betweenTheStars();
    if (isHeld(AE_S3)) addStatAs(AE_S3, Stat.CritDmg, 60);
    else addStat(Stat.CritDmg, 20 * tiers);
    if (!runningAction(Lib2)) return;
    if (tiers >= 3) addStat(Stat.Amp, 25);
    else if (isHeld(AE_S3)) addStatAs(AE_S3, Stat.Amp, 25);
  },
});

const SILENT_PROTECTION_RUPTURE = new Buff({
  name: "Aemeath: Outro (rupture)", maxStacks: 2, duration: 60 * 20,
  grants: [{ on: inflicting(() => appliedByMember(TUNE_RUPTURE_SHIFTING, currentMember()) > 0) }],
  applyStats: () => addStat(Stat.Amp, frozenStacks() === 2 ? 20 : 10),
});

function aemeathLays(): void {
  if (isHeld(MODE_BURST)) applyEnemy(FUSION_BURST, 1);
  else if (isHeld(MODE_RUPTURE)) applyRupture();
}
function duetLands(): void {
  if (isHeld(AE_S6)) applyEnemy(isHeld(MODE_BURST) ? FUSION_TRAIL : RUPTUROUS_TRAIL, 10);
}
function duetFlumes(): void {
  if (isHeld(MODE_RUPTURE)) queue(Volley);
}
function duetDetonates(): void {
  if (isHeld(MODE_BURST)) queue(DuetBurst);
}

const MODE_RUPTURE = new ResonanceMode({
  name: "Resonance Mode - Tune Rupture",
  combatStart: () => applyEnemy(TUNE_SHIFTABLE, 1),
  hitGlobal: () => {
    tuneRuptureResponse(Starburst);
    if (isType(Type.Rupture) && !runningAction(Volley)) applyEnemy(RUPTUROUS_TRAIL, isHeld(AE_S6) ? 20 : 10);
  },
});

const DuetBurst = new Action("Forte - Seraphic Duet: Fusion Burst", {
  element: Attribute.Fusion, type: Type.Status, subtype: Subtype.FusionBurst, scaling: Scaling.Dot,
    bullets: [{ hitFrame: 0 }],
});

const FUSION_TRAIL = new Debuff({
  name: "Aemeath: Fusion Trail", maxStacks: 30, duration: 60 * 30,
  applyStats: () => {
    if (!runningAction(DuetBurst)) return;
    // Read here: inside `addStatAs` the current gear is the sequence, not this debuff
    const trail = frozenStacks();
    addStat(Stat.MulMv, 10 * trail);
    if (isHeld(AE_S2)) addStatAs(AE_S2, Stat.MulMv, 5 * trail);
  },
  afterHit: () => { if (runningAction(DuetBurst) && stacksOf(STARDUST) !== 2) revokeEnemy(FUSION_TRAIL); },
});

const BETWEEN_THE_STARS_BURST = new Buff({
  name: "Inherent: Between the Stars (burst)", maxStacks: 1 + 2 + 4,
  display: () => `Inherent: Between the Stars (burst) x${Math.min(2, betweenTheStars())}`,
  applyStats: () => {
    const n = Math.min(2, betweenTheStars());
    if (isHeld(AE_S3)) addStatAs(AE_S3, Stat.CritDmg, 60);
    else addStat(Stat.CritDmg, 30 * n);
    if (!runningAction(Lib2)) return;
    if (n >= 2) addStat(Stat.Amp, 25);
    else if (isHeld(AE_S3)) addStatAs(AE_S3, Stat.Amp, 25);
  },
});

const SILENT_PROTECTION_BURST = new Buff({
  name: "Aemeath: Outro (burst)", maxStacks: 2, duration: 60 * 20,
  grants: [{ on: inflicting(() => appliedByMember(FUSION_BURST, currentMember()) > 0) }],
  applyStats: () => addStat(Stat.Amp, frozenStacks() === 2 ? 20 : 10),
});

const BURST_CHECK = new Buff({
  tick: {
    every: 12,
    fire: () => {
      if (stacksOfEnemy(FUSION_BURST) <= 5) return;
      queueOnApplier(FUSION_BURST, FUSION_BURST_ACTIONS[currentTeam().enemyMax(FUSION_BURST)]!);
      revokeEnemy(FUSION_BURST);
      applyEnemy(FUSION_BURST, 1);
      applyEnemy(FUSION_TRAIL, isHeld(AE_S6) ? 2 : 1);
    },
  },
});

const MODE_BURST = new ResonanceMode({
  name: "Resonance Mode - Fusion Burst",
  combatStart: () => applyCurrent(BURST_CHECK, 1),
  hitGlobal: () => {
    if (stacksOfEnemy(FUSION_BURST) === 0) {
      applyEnemy(FUSION_BURST, 1);
    }
    const landed = applied(FUSION_BURST);
    if (landed > 0) applyEnemy(FUSION_TRAIL, isHeld(AE_S6) ? landed * 2 : landed);
  },
});
const AmyFSkill = aemeathAction("Seraphic Duet: Overture", timed(FRAMES["12101103 AM_Skill04_GD"],
    { inputPriority: 1, minForte2: 10000, holds: [SERAPHIC_DUO, AEMEATH_FORM], ...DUET, bullets: [event(160, duetLands),
    { hit: 13, forte3: 1 }, event(165, duetFlumes), event(180, duetDetonates)], updateBuffs: () => {
  toMech();
  revokeCurrent(SERAPHIC_DUO);
} }));
const MechFSkill = aemeathAction("Seraphic Duet: Encore", timed(FRAMES["12102103 AM_Skill03"],
    { inputPriority: 1, minForte2: 10000, holds: [SERAPHIC_DUO, MECH_FORM], ...DUET, bullets: [{ hit: 8, forte3: 1 },
    event(135, duetLands), event(141, duetFlumes), event(145, duetDetonates)], updateBuffs: () => {
  toAemeath();
  revokeCurrent(SERAPHIC_DUO);
} }));
const ABA2 = aemeathAction("Aemeath 2", timed(FRAMES["12101002 AM_Attack02"], { inputPriority: 1, holds: AEMEATH_FORM,
  ...AE, cast: Cast.Basic }));
const ABA3 = aemeathAction("Aemeath 3", timed(FRAMES["12101003 AM_Attack03"],
  { inputPriority: 1, after: [ABA2, AHA2, Intro,
  TUNE_BREAK], holds: AEMEATH_FORM, ...AE, ...laysEvery3s("Aemeath 3"), cast: Cast.Basic }));
const ABA4 = aemeathAction("Aemeath 4", timed(FRAMES["12101004 AM_Attack04"], { inputPriority: 1, after: [ABA3, ADC],
  holds: AEMEATH_FORM, ...AE, ...laysEvery3s("Aemeath 4"), cast: Cast.Basic, ...DUO }));

const ArmamentMerge = aemeathAction("Sync Strike: Armament Merge", timed(FRAMES["12101102 AM_Skill02_GD"],
  { after: [ABA2, ABA3, ABA4, AHA1, AHA2, ADC], holds: AEMEATH_FORM, ...AE,
  ...laysEvery3s("Sync Strike: Armament Merge"), cast: Cast.Skill, ...TO_MECH }));
const MMA = aemeathAction("Mech Plunge", timed(FRAMES["12102008 AM_AirAttack_GD_End"], { castPosition: Position.Midair,
  holds: MECH_FORM, ...MECH, endPosition: Position.Grounded, cast: Cast.Basic }));
const MBA2 = aemeathAction("Mech 2", timed(FRAMES["12102002 AM_Attack02_GD"],
  { inputPriority: 1, after: [MBA1, MMA, MHA1, ArmamentMerge,
  Lib1, AmyFSkill], holds: MECH_FORM, ...MECH, cast: Cast.Basic }));
const MBA3 = aemeathAction("Mech 3", timed(FRAMES["12102003 AM_Attack03_GD"],
  { inputPriority: 1, after: [MBA2, MHA2, EIntro,
  TUNE_BREAK], holds: MECH_FORM, ...MECH, ...laysEvery3s("Mech 3"), cast: Cast.Basic }));
const MBA4 = aemeathAction("Mech 4", timed(FRAMES["12102004 AM_Attack04_GD"], { inputPriority: 1, after: [MBA3, MDC],
  holds: MECH_FORM, ...MECH, ...laysEvery3s("Mech 4"), cast: Cast.Basic, ...DUO }));
const CallOfDawn = aemeathAction("Sync Strike: Call of Dawn", timed(FRAMES["12102102 AM_Skill01"],
  { after: [MBA2, MBA3, MBA4,
  MHA1, MHA2, MDC], holds: MECH_FORM, ...MECH, ...laysEvery3s("Sync Strike: Call of Dawn"), cast: Cast.Skill,
    ...TO_AEMEATH }));
ABA2.setAfter([ABA1, AHA1, AMA, CallOfDawn, MechFSkill]);

export const AEMEATH_RESONATOR = new Resonator({
  id: 1210,
  body: Body.FemaleM,
  forms: [{ buff: MECH_FORM, body: Body.FemaleZ2 }],
  release: 3.1,
  name: "Aemeath",
  talent: AEMEATH_TALENTS,
  inherent1: AE_INHERENT_1,
  inherent2: AE_INHERENT_2,
  element: Attribute.Fusion,
  weapon: WeaponType.Sword,
  color: "#ff4680",
  actions: [ABA1, ABA2, ABA2.onInput(Input.SwapIn, timed(FRAMES["12101002 AM_Attack02"],
    { castPosition: Position.Grounded, holds: AEMEATH_FORM })), ABA3,
    ABA4, AHA1, AHA2, AMA, AMA.swapIn(), ADC, MBA1, MMA, MMA.swapIn(), MBA2, MBA2.onInput(Input.SwapIn,
    timed(FRAMES["12102002 AM_Attack02_GD"], { castPosition: Position.Grounded, holds: MECH_FORM })), MBA3,
    MBA4, MHA1, MHA2, MDC, ArmamentMerge, CallOfDawn, AmyFSkill, MechFSkill, Lib1, Lib2, Intro, EIntro, Outro, TB_BASE,
    TB_FORM],
  maxEnergy: 12500,
  forteScale: [1, 0.01, 1],
  maxForte2: 20000,
  maxForte3: 4,
  combatStart: () => applyCurrent(AEMEATH_FORM, 1),

  stats: [
    [Stat.BaseHp, 11025], [Stat.BaseAtk, 425], [Stat.BaseDef, 1148.8868],
    [Stat.TBB, 10],
  ],
});

const ABA123 = new ActionGroup([ABA1, ABA2, ABA3]);
const ABA234 = new ActionGroup([ABA2, ABA3, ABA4]);
const ABA1234 = new ActionGroup([ABA1, ABA2, ABA3, ABA4]);
const MBA234 = new ActionGroup([MBA2, MBA3, MBA4]);

const ABA34 = new ActionGroup([ABA3, ABA4]);

const AE_ROTATION_BURST = new Rotation([
  Intro, SIGILLUM, ABA34, Lib1,
  MBA234, Duet,
  ABA234, Duet,
  MHA2, Lib2,
  Outro,
]);

const AE_ROTATION_S1_BURST = new Rotation([
  START, ABA1.insta(), AHA2.insta(), SWAP,

  Intro, SIGILLUM, ABA34, Lib1,
  MBA234, Duet,
  ABA234, Duet,
  MHA2, Lib2,
  Outro,
]);

const AE_ROTATION_RUPTURE = new Rotation([
  Intro, SIGILLUM, ABA34, Lib1,
  MBA234, Duet,
  ABA234, Duet,
  MHA2, Lib2, ABA123.insta(),
  Outro,
]);
const AE_ROTATION_S1_RUPTURE = new Rotation([
  START, ABA1.insta(), AHA2.insta(), SWAP,

  Intro, SIGILLUM, ABA34, Lib1,
  MBA234, Duet,
  ABA234, Duet,
  MHA2, Lib2, ABA123.insta(),
  Outro,
]);

export const AEMEATH_RUPTURE = new Loadout({
  id: 12101,
  resonator: AEMEATH_RESONATOR,
  weapons: [EVERBRIGHT_POLESTAR, EMERALD_OF_GENESIS, FEATHER_EDGE],
  echoes: new Echoes({
    sets: [new EchoLoadout(SIGILLUM_MAINSLOT, TRAILBLAZING_STAR_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Fusion3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.Liberation, Substat.AtkPct, Substat.FlatAtk,
      Substat.Basic),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Liberation, Substat.FlatAtk,
      Substat.Basic, Substat.Skill),
  }),
  rotation: { 0: AE_ROTATION_RUPTURE, 1: AE_ROTATION_S1_RUPTURE },
  sequences: AE_SEQUENCES,
  mode: MODE_RUPTURE,
});

export const AEMEATH_BURST = new Loadout({
  id: 12102,
  resonator: AEMEATH_RESONATOR,
  weapons: [EVERBRIGHT_POLESTAR, EMERALD_OF_GENESIS, FEATHER_EDGE],
  echoes: new Echoes({
    sets: [
    new EchoLoadout(SIGILLUM_MAINSLOT, TRAILBLAZING_STAR_5PC),
  ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Fusion3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.Liberation, Substat.AtkPct, Substat.FlatAtk,
      Substat.Basic),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.Liberation, Substat.AtkPct, Substat.FlatAtk,
      Substat.Basic, Substat.Skill),
  }),
  rotation: { 0: AE_ROTATION_BURST, 1: AE_ROTATION_S1_BURST },
  sequences: AE_SEQUENCES,
  mode: MODE_BURST,
});
