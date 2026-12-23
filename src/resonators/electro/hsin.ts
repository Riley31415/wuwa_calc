import { Rarity, Stat, Attribute, WeaponType, Type, Subtype, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Debuff, Talent, Inherent, ResonanceMode, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { coordinatedBuff } from "../../engine/hooks/buffs.js";
import { applied, appliedByMember, casting, currentHit, runningAnyOf, runningAction, currentTeam, isActive, queue, addBuff, applyCurrent, applyEnemy, applyTeam, consume, isHeld, removeStack, revokeCurrent, revokeEnemy, revokeTeam, setStacksSelf, stacksOf, stacksOfEnemy, stacksOfTeam, addForte1, addGain, addStatAs, addStat, frozenStacks } from "../../engine/hooks/context.js";
import { DODGE, Action, ActionGroup } from "../../engine/def/action.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { Rotation } from "../../engine/def/rotation.js";
import { ActionField } from "../../engine/def/field.js";
import { UNISON, UNISON_BOON, UNISON_RESPONSE, BOON_REACTOR, grantBoon, respondToUnison, unisonOutro, unisonResponse, UNISON_INTRO } from "../../engine/def/unison.js";
import { ELECTRO_FLARE, ELECTRO_RAGE, FLARE_RETAINED, inflictElectroFlare } from "../../engine/def/status.js";
import { SummonEcho } from "../../echoes/echo.js";
import { Echoes } from "../../echoes/echoes.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { SUHSIN_MAINSLOT, SWORN_VIGIL_5PC } from "../../echoes/mengzhou.js";
import { substats, Substat, highSubs } from "../../echoes/substats.js";
import { AUGMENT } from "../../weapons/battlepass.js";
import { BLOOMING_JADEHAVEN, STRINGMASTER, LETHEAN_ELEGY, FREEZE_FRAME } from "../../weapons/rectifier.js";
import { COSMIC_RIPPLES } from "../../weapons/standard.js";
import { timed } from "../timed.js";
import FRAMES from "../../../import/1311.json" with { type: "json" };

function hsinAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Electro, scaling: Scaling.Atk, ...def });
}

const ANSWERING_FORM = new Buff({ name: "Hsin: Answering Form" });
const ILLUMINING_FORM = new Buff({ name: "Hsin: Illumining Form" });
const FORMSHIFT_UNLOCKED = new Buff({ name: "Hsin: Formshift Unlocked" });
const PILLARS_UNLOCKED = new Buff({ name: "Hsin: Pillars Across Heaven Unlocked" });
const HEART_MANIFEST = new Buff({ name: "Hsin: Heart Manifest", duration: 60 * 45 });
const MECHANISM_DOMINION = new Buff({
  name: "Hsin: Mechanism Dominion",
  duration: 60 * 13, lostWith: ILLUMINING_FORM,
  updateDebuffs: () => { if (DOMINION_GATED.some((a) => runningAction(a))) addGain({ forte2: -currentHit().forte2 }); },
});

const flareHit = (name: string, mul: () => number, def: object = {}, source: (() => Buff) | null = null): Action =>
  new Action(name, {
    element: Attribute.Electro, type: Type.Status, subtype: Subtype.ElectroFlare, scaling: Scaling.Dot,
    bullets: [{ hitFrame: 0 }],
    applyStats: () => {
      if (source) addStatAs(source(), Stat.MulMv, mul());
      else addStat(Stat.MulMv, mul());
    },
    ...def,
  });

const FLARE_1 = { updateDebuffs: () => { if (isHeld(MODE_FLARE)) inflictElectroFlare(1); } };
const FLARE_5 = { updateDebuffs: () => { if (isHeld(MODE_FLARE)) inflictElectroFlare(5); } };
export const BA1 = hsinAction("Answering Form 1", timed(FRAMES["13111001 AM_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded, holds: ANSWERING_FORM, lacks: [MECHANISM_DOMINION,
  ILLUMINING_FORM] }));
const HA = hsinAction("Answering Form", timed(FRAMES["13111101 AM_Hold"], { cast: Cast.Heavy, holds: ANSWERING_FORM }));
const MA = hsinAction("Answering Form Plunge", timed(FRAMES["13111005 AM_AirAttack_End midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, holds: ANSWERING_FORM, lacks: [MECHANISM_DOMINION,
  ILLUMINING_FORM], endPosition: Position.Grounded }));
const ReignHold = hsinAction("Answering Form: Reign at Ease (Mid-Air)", timed(FRAMES["13111007 AM_Attack03_InAir"],
  { cast: Cast.Heavy, staminaRate: -500, castPosition: Position.Midair, holds: ANSWERING_FORM }));
const ReignPlunge = hsinAction("Answering Form: Reign at Ease Plunge", timed(FRAMES["13112403 AM_AirAttack_End midair"],
  { cast: Cast.Basic, cooldown: 60 * 1.5, after: [ReignHold], castPosition: Position.Midair, holds: ANSWERING_FORM,
  endPosition: Position.Grounded }));
export const BA2 = hsinAction("Answering Form 2", timed(FRAMES["13111002 AM_Attack02"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA1, HA, MA,
  ReignPlunge], holds: ANSWERING_FORM }));
const DC = hsinAction("Answering Form", timed(FRAMES["13111501 AM_Attack02_Child_LimitDodge"],
  { cast: Cast.DodgeCounter, holds: ANSWERING_FORM }));
export const Skill = hsinAction("Answering Form", { cast: Cast.Skill, holds: ANSWERING_FORM, totalFrames: 95,
  animPriority: { 45: 6, 95: 2 }, castPriority: 4, cooldown: 60 * 12, bullets: [
    { hitFrame: 14, mv: 2506, energy: 45, concerto: 36, offtune: 1440, forte1: 128 },
    { hitFrame: 26, mv: 2506, energy: 45, concerto: 36, offtune: 1440, forte1: 128 },
    { hitFrame: 45, mv: 2506, energy: 45, concerto: 36, offtune: 1440, forte1: 128 },
    { hitFrame: 59, mv: 1671, energy: 30, concerto: 24, offtune: 960, forte1: 85 },
    { hitFrame: 67, commitFrame: 59, mv: 1671, energy: 30, concerto: 24, offtune: 960, forte1: 85 },
    { hitFrame: 69, mv: 5846, energy: 105, concerto: 84, offtune: 3360, forte1: 298,
      updateDebuffs: () => detonateHeart(AnsweringThunderHit) },
  ]
});

const REALM = {
  node: Node.Forte, cast: Cast.Heavy, type: Type.Skill, castForte1: -10000,
  updateBuffs: () => applyCurrent(FORMSHIFT_UNLOCKED, 1),
};
const RealmWanderer = hsinAction("Answering Form: Realm Wanderer", timed(FRAMES["13111102 AM_Skill02"],
  { inputPriority: 1, minForte1: 10000, holds: ANSWERING_FORM, ...REALM }));
export const RealmProtector = hsinAction("Answering Form: Realm Protector",
  timed(FRAMES["13111102 AM_Skill02 1655ef6e"], { inputPriority: 2, minForte1: 10000, holds: ANSWERING_FORM,
  cooldown: 60 * 24, ...REALM, bullets: [{ hit: 1, ...FLARE_1 }] }));

const collapseHeartlock = (): void => {
  if (!isHeld(HEARTLOCK)) return;
  revokeCurrent(HEARTLOCK);
  queue(Heartlock);
};
export const IBA1 = hsinAction("Illumining Form 1", timed(FRAMES["13112001 AM_Attack01"],
  { cast: Cast.Basic, holds: ILLUMINING_FORM, updateBuffs: () => applyCurrent(HEARTLOCK, 1) }));
const Heartlock = hsinAction("Basic - Illumining Form: Modular Heartlock", { totalFrames: 7, node: Node.Normal,
  type: Type.Basic, bullets: [
    { hitFrame: 0, mv: 2092, energy: 38, concerto: 61, offtune: 1203, forte2: 952 },
    { hitFrame: 7, commitFrame: 0, mv: 2092, energy: 38, concerto: 61, offtune: 1203, forte2: 952 },
  ]});
const UpwardCut = hsinAction("Illumining Form: Upward Cut", timed(FRAMES["13112012 AM_JumpAttack"],
  { cast: Cast.Basic, input: Input.Jump, castPosition: Position.Grounded, holds: ILLUMINING_FORM }));
const IMA = hsinAction("Illumining Form Plunge", timed(FRAMES["13111403 AM_AirAttack_End midair"],
  { cast: Cast.Basic, input: Input.Skill, castPosition: Position.Midair, holds: ILLUMINING_FORM,
  endPosition: Position.Grounded, cooldown: 60 * 1.5 }));

const thunderHit = (form: string, s1Rate: boolean): Action => flareHit(`Skill - ${form}: Heart of Thunder`,
  () => (s1Rate && isHeld(HS_S1) && isHeld(MODE_FLARE) ? 42 : 35) * stacksOfTeam(HEART_OF_THUNDER) - 100,
  { afterAction: () => revokeTeam(HEART_OF_THUNDER) }, () => HEART_OF_THUNDER);
const ThunderHit = thunderHit("Illumining Form", true);
const AnsweringThunderHit = thunderHit("Answering Form", false);

const pillarFlare = (): void => {
  if (!isHeld(MODE_FLARE) || !stacksOf(PILLAR_CHARGES)) return;
  inflictElectroFlare(1);
  removeStack(PILLAR_CHARGES, 1);
};
export const PillarsAligned = hsinAction("Illumining Form: Pillars Aligned", timed(FRAMES["13112200 AM_HoldEx"],
  { cast: Cast.Skill, inputPriority: 1, castPosition: Position.Grounded, minForte2: 30000, holds: ILLUMINING_FORM,
  cooldown: 60 * 12, node: Node.Forte, castConcerto: 2000, updateBuffs: () => applyCurrent(MECHANISM_DOMINION, 1),
  bullets: [{ hit: 1, ...FLARE_5, concerto: 263 }, { hit: 2, concerto: 263 }, { hit: 3, concerto: 263 },
  { hit: 4, concerto: 263 }, { hit: 5, concerto: 27 }, { hit: 6, concerto: 53 }, { hit: 7, concerto: 53 },
  { hit: 8, concerto: 66 }, { hit: 9, concerto: 66 }] }));

const HORIZONS = {
  node: Node.Forte, cast: Cast.Heavy, type: Type.Skill, resetForte2: true, castConcerto: 2000,
  updateBuffs: () => {
    revokeCurrent(MECHANISM_DOMINION);
    applyCurrent(PILLARS_UNLOCKED, 1);
  },
};
const Beholding = hsinAction("Illumining Form: Beholding All Horizons", timed(FRAMES["13112205 AM_Skill02"],
  { inputPriority: 1, maxForte2: 0, holds: MECHANISM_DOMINION, ...HORIZONS }));
export const FHA = hsinAction("Illumining Form: Stilling All Horizons", timed(FRAMES["13112205 AM_Skill02 9cf65cdd"],
  { inputPriority: 2, maxForte2: 0, holds: MECHANISM_DOMINION, cooldown: 60 * 24, ...HORIZONS,
  bullets: [{ hit: 5, ...FLARE_5 }] }));

export const Lib1 = hsinAction("Formshift", timed(FRAMES["13111401 AM_Burst01"], { cast: Cast.Liberation,
    holds: FORMSHIFT_UNLOCKED, bullets: [{
    hitFrame: 206, mv: 0,
    // The target is filled to its cap first, so all 5 overflow into Electro Rage
    updateDebuffs: () => {
      if (!isHeld(MODE_FLARE)) return;
      const room = currentTeam().enemyMax(ELECTRO_FLARE) - stacksOfEnemy(ELECTRO_FLARE);
      if (room > 0) applyEnemy(ELECTRO_FLARE, room);
      inflictElectroFlare(5);
    },
  }], updateBuffs: () => {
    if (isHeld(FORMSHIFT_UNISON)) {
      applyCurrent(UNISON, 1);
      revokeCurrent(FORMSHIFT_UNISON);
    }
    revokeCurrent(FORMSHIFT_UNLOCKED);
    revokeCurrent(ANSWERING_FORM);
    applyCurrent(ILLUMINING_FORM, 1);
    applyCurrent(HEART_MANIFEST, 1);
    revokeTeam(EDICT);
    applyTeam(EDICT, 21);
    if (isHeld(MODE_FLARE)) {
      applyCurrent(HEARTLOCK_PRIMED, 1);
      setStacksSelf(PILLAR_CHARGES, 5);
    }
  } }));
export const Lib2 = hsinAction("Pillars Across Heaven", timed(FRAMES["13112401 AM_Burst02"], { cast: Cast.Liberation,
    holds: PILLARS_UNLOCKED, type: Type.Skill, updateBuffs: () => {
    revokeCurrent(PILLARS_UNLOCKED);
    revokeCurrent(ILLUMINING_FORM);
    revokeCurrent(HEART_MANIFEST);
    applyCurrent(ANSWERING_FORM, 1);
    revokeTeam(THUNDERGLOW);
    revokeCurrent(PILLAR_CHARGES);
    revokeEnemy(FLEETING_THUNDER);
    applyCurrent(NIGHTGLOW, 1);
  }, bullets: [{ hit: 6, updateDebuffs: () => {
      if (isHeld(HS_S3) && isHeld(MODE_FLARE) && stacksOfEnemy(ELECTRO_FLARE) > 0) queue(PillarsFlare);
    } }] }));

const SANCTUM = new ActionField("Hsin: Manifold Sanctum");
const SoaringPillar = hsinAction("Liberation - Soaring Pillar", {
  type: Type.Liberation, subtype: Subtype.Coordinated, bullets: [{ hitFrame: 24, commitFrame: 0, mv: 1137 }],
  field: SANCTUM,
});

const SOURCE_INTENT = new Buff({ name: "Hsin: Source Intent" });
const MANIFOLD = {
  updateBuffs: () => {
    respondToUnison();
    if (unisonResponse()) applyCurrent(SOURCE_INTENT, 1);
    else revokeCurrent(SOURCE_INTENT);
  },
};
export const Outro = hsinAction("Herself a Thousand Lanterns", { cast: Cast.Outro, totalFrames: 0, type: Type.Outro,

  bullets: [{ hitFrame: 0, mv: 5000 }, { hitFrame: 5, commitFrame: 0, mv: 5000 }], updateBuffs: () => {
    if (!isHeld(NIGHTGLOW)) return;
    revokeCurrent(NIGHTGLOW);
    if (isHeld(MODE_FLARE)) applyTeam(OUTRO_FLARE, 1);
    if (isHeld(MODE_UNISON)) applyTeam(OUTRO_UNISON, 1);
  }
});
export const OutroUnison = unisonOutro(Outro);

const NIGHTGLOW = new Buff({ name: "Hsin: Nightglow" });

const OUTRO_FLARE = new Buff({
  name: "Hsin: Outro (flare)",
  duration: 60 * 20,
  applyStats: () => { if (isActive() && !isHeld(HSIN_RESONATOR)) addStat(Stat.Amp, 20, Attribute.Electro); },
});

const SHARED_LIGHT = new Buff({ name: "Hsin: Shared Light" });
const OUTRO_UNISON = new Buff({
  name: "Hsin: Outro (unison)", duration: 60 * 30,
  applyStats: () => { if (isHeld(SHARED_LIGHT)) addStat(Stat.Amp, 20); },
});

export const MODE_FLARE = new ResonanceMode({ name: "Resonance Mode - Electro Flare",
  combatStart: () => {
    applyEnemy(FLARE_RETAINED, 1);
    const held = stacksOfTeam(HEART_OF_THUNDER);
    if (isHeld(HS_S1) && held < 50) applyTeam(HEART_OF_THUNDER, 50 - held);
  },
  hitGlobal: () => {
    const rage = applied(ELECTRO_RAGE);
    if (rage > 0) applyTeam(HEART_OF_THUNDER, rage);
    if (stacksOfEnemy(ELECTRO_RAGE) > 0) consume(ELECTRO_RAGE, stacksOfEnemy(ELECTRO_RAGE));
  },
});

export const MODE_UNISON = new ResonanceMode({
  name: "Resonance Mode - Unison",
  combatStart: () => { applyCurrent(BOON_REACTOR, 1); },
  updateBuffs: () => {
    if (unisonResponse()) grantBoon(HS_BOON_RESPONSE);
    if (casting(Cast.Intro)) applyCurrent(FORMSHIFT_UNISON, 1);
  },
  updateGlobal: () => {
    const actor = currentTeam().slot;
    // `isHeld`, not `applied`: this runs ahead of the hook that grants the Unison
    if (actor.resonator && !actor.isHeld(HSIN_RESONATOR) && actor.isHeld(UNISON))
      addBuff(actor.resonator, SHARED_LIGHT, 1);
  },
});
export const UIntro = hsinAction("Answering Form", timed(FRAMES["13111302 AM_SkillQTE 8b3e624b"],
  { cast: Cast.Intro, holds: MODE_UNISON, lacks: ILLUMINING_FORM, castForte2: 0 }));
export const ManifoldAnswering = hsinAction("Answering Form: Manifold Unison",
  timed(FRAMES["13111302 AM_SkillQTE fc2ce244"], { inputPriority: 1, holds: [MODE_UNISON, UNISON_INTRO],
  lacks: ILLUMINING_FORM, cast: Cast.Intro, type: Type.Skill, ...MANIFOLD, castForte2: 0 }));
export const ManifoldAnsweringSI = ManifoldAnswering.variant(ManifoldAnswering.label,
  timed(FRAMES["13111302 AM_SkillQTE fc2ce244"], { holds: [MODE_UNISON, SOURCE_INTENT], lacks: ILLUMINING_FORM,
    castForte2: 0 }));
ManifoldAnsweringSI.formOf = ManifoldAnswering;
export const BA3 = hsinAction("Answering Form 3", timed(FRAMES["13111003 AM_Attack03"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA2, DC, UIntro, ManifoldAnswering], holds: ANSWERING_FORM }));
const UIIntro = hsinAction("Illumining Form", timed(FRAMES["13111302 AM_SkillQTE_Ex_Child"],
  { cast: Cast.Intro, holds: [MODE_UNISON, ILLUMINING_FORM], updateBuffs: () => applyCurrent(MECHANISM_DOMINION, 1),
  castForte1: 0 }));
export const ManifoldIllumining = hsinAction("Illumining Form: Manifold Unison",
    timed(FRAMES["13111302 AM_SkillQTE_Ex_Child fc2ce244"], { cast: Cast.Intro, inputPriority: 1, holds: [MODE_UNISON,
    ILLUMINING_FORM, UNISON_INTRO], type: Type.Skill, updateBuffs: () => {
    MANIFOLD.updateBuffs();
    applyCurrent(MECHANISM_DOMINION, 1);
  }, castForte1: 0 }));
export const ManifoldIlluminingSI = ManifoldIllumining.variant(ManifoldIllumining.label,
  timed(FRAMES["13111302 AM_SkillQTE_Ex_Child fc2ce244"], { holds: [MODE_UNISON, ILLUMINING_FORM, SOURCE_INTENT],
    castForte1: 0 }));
ManifoldIlluminingSI.formOf = ManifoldIllumining;
export const FlareIntro = hsinAction("Answering Form (Flare)", timed(FRAMES["13111301 AM_Attack03_Child_QTE"],
  { cast: Cast.Intro, lacks: [MODE_UNISON, ILLUMINING_FORM], bullets: [{ hit: 1, ...FLARE_1 }] }));
export const BA4 = hsinAction("Answering Form 4", timed(FRAMES["13111004 AM_Attack04"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA3, Skill, FlareIntro], holds: ANSWERING_FORM }));
const FlareIIntro = hsinAction("Illumining Form (Flare)", timed(FRAMES["13111301 AM_Attack03_QTE_Tag2"],
  { cast: Cast.Intro, lacks: MODE_UNISON, holds: ILLUMINING_FORM, castForte1: 0, bullets: [{ hit: 1, ...FLARE_1 }] }));

const FORMSHIFT_UNISON = new Buff({});

const HS_BOON_RESPONSE = new Buff({});
const HS_BOON_GLEANING = new Buff({});

const HEARTLOCK = new Buff({ name: "Hsin: Modular Heartlock" });
const COLLAPSE = { updateDebuffs: collapseHeartlock };
export const IBA2 = hsinAction("Illumining Form 2", timed(FRAMES["13112002 AM_Attack02"],
  { cast: Cast.Basic, inputPriority: 1, after: [IBA1], holds: ILLUMINING_FORM,
  bullets: [ { hitFrame: 18, mv: 3480, energy: 63, concerto: 100, offtune: 2000, forte2: 1583, ...COLLAPSE },
  { hitFrame: 25, commitFrame: 18, mv: 3480, energy: 63, concerto: 100, offtune: 2000, forte2: 1583 }, ] }));
const IHA = hsinAction("Illumining Form", timed(FRAMES["13112004 AM_HoldAttack"],
  { cast: Cast.Heavy, holds: ILLUMINING_FORM, bullets: [{ hit: 1, ...COLLAPSE }] }));
const IDC = hsinAction("Illumining Form", timed(FRAMES["13112005 AM_HoldAttack_Child"], { cast: Cast.DodgeCounter,
  holds: ILLUMINING_FORM, bullets: [{ hit: 1, ...COLLAPSE }] }));
export const IBA3 = hsinAction("Illumining Form 3", timed(FRAMES["13112003 AM_Attack03"],
  { cast: Cast.Basic, inputPriority: 1, after: [IBA2, IHA, IDC], holds: ILLUMINING_FORM }));

export const ISkill = hsinAction("Illumining Form", timed(FRAMES["13112101 AM_Skill01"],
  { cast: Cast.Skill, castPosition: Position.Grounded, holds: ILLUMINING_FORM, cooldown: 60 * 20,
  bullets: [{ hit: 1, ...COLLAPSE }, { hit: 5, updateDebuffs: () => detonateHeart(ThunderHit) }] }));

const DOMINION_GATED = [IBA1, IBA2, IBA3, Heartlock, IHA, UpwardCut, IMA, IDC, ISkill];
const HEARTLOCK_PRIMED = new Buff({
  name: "Hsin: Formshift Extra Modular Heartlock",
  updateBuffs: () => {
    if (!runningAction(Heartlock)) return;
    addGain({ forte2: 15000 });
    revokeCurrent(HEARTLOCK_PRIMED);
  },
});

const EDICT = coordinatedBuff("Hsin: Edict", 21, () => HSIN_RESONATOR, SoaringPillar);

const PILLAR_CHARGES = new Buff({ name: "Hsin: Pillars Aligned Flare Charges", maxStacks: 5 });
const PILLAR_FLARE = { updateDebuffs: pillarFlare };
export const FBA1 = hsinAction("Illumining Form: Pillars Aligned 1", timed(FRAMES["13112201 AM_Skill_Attack01"],
  { cast: Cast.Basic, inputPriority: 1, holds: MECHANISM_DOMINION, node: Node.Forte,
  bullets: [{ hit: 1, ...PILLAR_FLARE }] }));
export const FBA2 = hsinAction("Illumining Form: Pillars Aligned 2", timed(FRAMES["13112202 AM_Skill_Attack02"],
  { cast: Cast.Basic, inputPriority: 2, after: [FBA1], holds: MECHANISM_DOMINION, node: Node.Forte,
  bullets: [{ hit: 1, ...PILLAR_FLARE }] }));
const FADC = hsinAction("Illumining Form: Pillars Aligned", timed(FRAMES["13112006 AM_Skill_Attack02_Child"],
  { cast: Cast.DodgeCounter, inputPriority: 11, holds: MECHANISM_DOMINION, node: Node.Forte,
  bullets: [{ hit: 1, ...PILLAR_FLARE }] }));
export const FBA3 = hsinAction("Illumining Form: Pillars Aligned 3", timed(FRAMES["13112203 AM_Skill_Attack03"],
  { cast: Cast.Basic, inputPriority: 2, after: [FBA2, FADC], holds: MECHANISM_DOMINION, node: Node.Forte,
  bullets: [{ hit: 1, ...PILLAR_FLARE }] }));
export const FBA4 = hsinAction("Illumining Form: Pillars Aligned 4", timed(FRAMES["13112204 AM_Skill_Attack04"],
  { cast: Cast.Basic, inputPriority: 2, after: [FBA3], holds: MECHANISM_DOMINION, node: Node.Forte,
  bullets: [{ hit: 1, ...PILLAR_FLARE }, { hit: 8, ...PILLAR_FLARE }] }));

const HEART_OF_THUNDER: Buff = new Buff({
  name: "Hsin: Heart of Thunder", maxStacks: 100,
  display: () => `Hsin: Heart of Thunder x${stacksOfTeam(HEART_OF_THUNDER)}`,
});
function detonateHeart(hit: Action): void {
  if (!stacksOfTeam(HEART_OF_THUNDER)) return;
  if (isActive()) queue(hit);
  else revokeTeam(HEART_OF_THUNDER);
}

const THUNDERGLOW = new Buff({ name: "Hsin: Thunderglow", maxStacks: 10 });

const FLEETING_THUNDER = new Debuff({ name: "Hsin: Fleeting Thunder" });

// The stacks are a bitmask: one bit per team slot that has inflicted Electro Flare
const tidesPayers = (): number => {
  const slots = frozenStacks();
  return (slots & 1) + ((slots >> 1) & 1) + ((slots >> 2) & 1);
};
const TIDES_UNISON = new Buff({
  name: "Inherent: Tides of Succession (Manifold Unison)",
  duration: 60 * 8,
  lostOnSwap: true,
  stats: [[Stat.BonusAtk, 50]],
});
const TIDES_OF_SUCCESSION = new Buff({
  name: "Inherent: Tides of Succession", maxStacks: 1 + 2 + 4,
  display: () => `Inherent: Tides of Succession x${Math.min(2, tidesPayers())}`,
  applyStats: () => addStat(Stat.DmgBonus, 25 * Math.min(2, tidesPayers()), Attribute.Electro),
});
// 30s is right: the kit text's 7s is wrong, so a re-sync must not put it back
const THUNDEROUS_BOND = new Buff({
  name: "Inherent: Tides of Succession (Electro Rover)",
  duration: 60 * 30,
  stats: [[Stat.DmgBonus, 20, Attribute.Electro]],
});
const HS_INHERENT_1 = new Inherent({
  name: "Inherent: Tides of Succession",
  updateBuffs: () => {
    if (runningAction(ManifoldAnswering) || runningAction(ManifoldIllumining)) applyCurrent(TIDES_UNISON, 1);
  },
  updateGlobal: () => {
    if (!isHeld(MODE_FLARE)) return;
    const actor = currentTeam().slot;
    if (casting(Cast.Intro) && actor.resonator?.name === "Electro Rover") {
      applyCurrent(THUNDEROUS_BOND, 1);
      addBuff(actor.resonator, THUNDEROUS_BOND, 1);
    }
  },
  hitGlobal: () => {
    if (!isHeld(MODE_FLARE)) return;
    const slot = 1 << currentTeam().active;
    if (appliedByMember(ELECTRO_FLARE, currentTeam().slot) && (stacksOf(TIDES_OF_SUCCESSION) & slot) === 0) {
      applyCurrent(TIDES_OF_SUCCESSION, slot);
    }
  },
});

const HS_INHERENT_2 = new Inherent({
  name: "Inherent: Gleaning Simple Joys",
  hitGlobal: () => {
    const actor = currentTeam().slot;
    if (isHeld(MODE_UNISON)) {
      if (actor.isHeld(UNISON_RESPONSE)) grantBoon(HS_BOON_GLEANING);
      return;
    }
    if (!isHeld(MODE_FLARE)) return;
    if (!isHeld(HEART_MANIFEST)) {
      const inflicted = actor.isHeld(HSIN_RESONATOR) ? 0 : appliedByMember(ELECTRO_FLARE, actor);
      // A 0-stack grant would still put an empty entry in the pool
      if (inflicted > 0) applyTeam(THUNDERGLOW, inflicted);
      return;
    }
    if (stacksOfEnemy(ELECTRO_FLARE) === 0) inflictElectroFlare(1);
    if (stacksOfTeam(THUNDERGLOW) < 10) return;
    applyEnemy(FLEETING_THUNDER, 1);
    // Not `inflictElectroFlare`: this top-up is no Flare she inflicts, so none may bank as Rage
    const cap = Math.min(16, currentTeam().enemyMax(ELECTRO_FLARE));
    if (stacksOfEnemy(ELECTRO_FLARE) < cap) applyEnemy(ELECTRO_FLARE, cap - stacksOfEnemy(ELECTRO_FLARE));
  },
});

const HS_S1 = new Sequence({
  name: "Hsin S1: A Boat to Cross the Rising Tide",
  applyStats: () => {
    if (runningAction(ManifoldAnswering) || runningAction(ManifoldIllumining))
      addStat(Stat.UniqueAmp1, 15 + 10 * Math.min(4, stacksOf(UNISON_BOON)));
  },
});

const HS_S2 = new Sequence({
  name: "Hsin S2: To Wake Is to Wonder What I Am",
  combatStart: () => addForte1(10000),
  applyStats: () => {
    if (runningAction(RealmWanderer) || runningAction(RealmProtector) || runningAction(Beholding) || runningAction(FHA))
      addStat(Stat.MulMv, 60);
  },
});

const PillarsFlare = flareHit("Liberation - Pillars Across Heaven: Electro Flare", () => 1400);
const HS_S3 = new Sequence({
  name: "Hsin S3: A Dream of Return Among the Hills",
  applyStats: () => {
    if (!runningAction(Lib2)) return;
    addStat(Stat.MulMv, 70);
    if (isHeld(MODE_UNISON)) addStat(Stat.CritDmg, 20 + 15 * Math.min(4, stacksOf(UNISON_BOON)));
  },
});

const RIVER_OF_LANTERNS = new Buff({
  name: "Hsin S4: A River of Lanterns, a River of Wishes",
  duration: 60 * 30,
  stats: [[Stat.DmgBonus, 20]],
});
const HS_S4 = new Sequence({
  name: "Hsin S4: A River of Lanterns, a River of Wishes",
  hitGlobal: () => {
    const actor = currentTeam().slot;
    if (appliedByMember(ELECTRO_FLARE, actor) || appliedByMember(ELECTRO_RAGE, actor) || actor.isHeld(UNISON) ||
      actor.isHeld(UNISON_RESPONSE)) applyTeam(RIVER_OF_LANTERNS, 1);
  },
});

const HS_S5 = new Sequence({ name: "Hsin S5: Forms Turn as the Heart Wills" });

const HS_BOON_S6 = new Buff({});
const HS_S6 = new Sequence({
  name: "Hsin S6: The Moon Owes Its Light to the Living",
  hitGlobal: () => {
    if (!isHeld(MODE_UNISON)) return;
    if (currentTeam().slot.isHeld(UNISON_RESPONSE)) grantBoon(HS_BOON_S6);
  },
  applyStats: () => {
    addStat(Stat.DamageReduce, -40, Type.Skill);
    addStat(Stat.DefIgnore, 20, Type.Skill);
    if (isHeld(MODE_FLARE)) {
      addStat(Stat.CritRate, 80, Subtype.ElectroFlare);
      addStat(Stat.CritDmg, 230, Subtype.ElectroFlare);
    }
  },
});

export const HS_SEQUENCES = [HS_S1, HS_S2, HS_S3, HS_S4, HS_S5, HS_S6];

const HSIN_TALENTS = new Talent({
  name: "Hsin: Talents",
  stats: [[Stat.CritRate, 8], [Stat.BonusAtk, 11.9999997]],
});

const ANSWERING_HEART_HITS = new Set<Action>([BA1, BA2, BA3, BA4, HA, MA, ReignHold, ReignPlunge, DC, Skill, UIntro,
  ManifoldAnswering, FlareIntro]);

export const HSIN_RESONATOR = new Resonator({
  id: 1311,
  body: Body.FemaleXL,
  release: 3.7,
  name: "Hsin",
  talent: HSIN_TALENTS,
  inherent1: HS_INHERENT_1,
  inherent2: HS_INHERENT_2,
  tier: Rarity.Limited,
  element: Attribute.Electro,
  weapon: WeaponType.Rectifier,
  combatStart: () => {
    applyCurrent(NIGHTGLOW, 1);
    applyCurrent(ANSWERING_FORM, 1);
  },
  updateDebuffs: () => {
    if (!isActive() && runningAnyOf(ANSWERING_HEART_HITS)) addGain({ forte1: -currentHit().forte1 });
  },
  color: "#f1cf8a",
  actions: [BA1, BA1.swapIn(), BA2, BA3, BA4, HA, MA, MA.swapIn(), ReignHold, ReignPlunge, DC, Skill, RealmWanderer,
    RealmProtector, IBA1, IBA1.swapIn(), IBA2, IBA3, IHA, UpwardCut, IMA, IDC, ISkill, PillarsAligned, FBA1,
    FBA1.swapIn(), FBA2, FBA3, FBA4, FADC, Beholding, FHA, Lib1, Lib2, UIntro, ManifoldAnswering, ManifoldAnsweringSI,
    UIIntro, ManifoldIllumining, ManifoldIlluminingSI, FlareIntro, FlareIIntro, Outro, OutroUnison],
  maxEnergy: 12500,
  forteScale: [0.01, 0.01, 1],
  maxForte1: 10000,
  maxForte2: 30000,
  stats: [[Stat.BaseHp, 10300], [Stat.BaseAtk, 462.5], [Stat.BaseDef, 1112.2202]],
});


const SUHSIN_HSIN = new SummonEcho("Reminiscence: Suhsin (Hsin)", {
  mainslot: SUHSIN_MAINSLOT, cooldown: 60 * 20, inputPriority: 1, holds: HSIN_RESONATOR,
  element: Attribute.Electro, scaling: Scaling.Atk, type: Type.Echo,
  bullets: [...[11, 14, 21, 24, 31].map((f) => ({ hitFrame: f, commitFrame: 0, mv: 1368, energy: 19 })),
  { hitFrame: 54, commitFrame: 0, mv: 23256, energy: 323 }],
});
const BA34 = new ActionGroup([BA3, BA4]);
const BA1234 = new ActionGroup([BA1, BA2, BA3, BA4]);
const IBA12 = new ActionGroup([IBA1, IBA2]);
const IBA123 = new ActionGroup([IBA1, IBA2, IBA3]);
const FBA1234 = new ActionGroup([FBA1, FBA2, FBA3, FBA4]);
const FBA123 = new ActionGroup([FBA1, FBA2, FBA3]);
const FBA12 = new ActionGroup([FBA1, FBA2]);
const HS_ROTATION_FLARE = new Rotation([
  FlareIntro, BA4,
  RealmProtector, SUHSIN_HSIN, Lib1,
  IBA1, ISkill,
  //IBA123.instaCancel(), ISkill.holdCancel(),
  PillarsAligned,
  //FBA1234.holdCancel(), FHA,
  //FBA12.dashCancel(), FBA12.dashCancel(), FBA1.holdCancel(),FHA,
  FBA12.commit(0, DODGE), FBA123.hit(1), FHA,
  Lib2, BA1.insta(), Outro,
]);
const HS_ROTATION_FLARE_S2 = new Rotation([
  FlareIntro.firstIntro(),
  RealmProtector, SUHSIN_HSIN, Lib1,
  IBA1, ISkill,
  PillarsAligned,
  FBA12.commit(0, DODGE), FBA123.hit(1), FHA,
  Lib2, BA1.insta(), Outro,

  FlareIntro, BA4,
  RealmProtector, SUHSIN_HSIN, Lib1,
  IBA1, ISkill,
  PillarsAligned,
  FBA12.commit(0, DODGE), FBA123.hit(1), FHA,
  Lib2, BA1.insta(), Outro,
]);
const HS_ROTATION_UNISON = new Rotation([
  UIntro.previsit(), ManifoldAnswering.previsit(), ManifoldAnsweringSI.previsit(), BA34,
  RealmProtector, Lib1,
  IBA1, ISkill.insta(), OutroUnison,

  ManifoldIllumining, ManifoldIlluminingSI,
  FBA12.commit(0, DODGE), FBA123.hit(1), SUHSIN_HSIN, FHA,
  Lib2, Skill.insta(), Outro,
]);
const HS_ROTATION_UNISON_S2 = new Rotation([
  UIntro.firstPrevisit(), ManifoldAnswering.firstPrevisit(), ManifoldAnsweringSI.firstPrevisit(),
  RealmProtector, Lib1,
  IBA1, ISkill.insta(), OutroUnison,

  UIntro.previsit(), ManifoldAnswering.previsit(), ManifoldAnsweringSI.previsit(), BA34,
  RealmProtector, Lib1,
  IBA1, ISkill.insta(), OutroUnison,

  ManifoldIllumining, ManifoldIlluminingSI,
  FBA12.commit(0, DODGE), FBA123.hit(1), SUHSIN_HSIN, FHA,
  Lib2, Skill.insta(), Outro,
]);
export const HSIN_FLARE = new Loadout({
  id: 13111,
  resonator: HSIN_RESONATOR,
  weapons: [BLOOMING_JADEHAVEN, COSMIC_RIPPLES, STRINGMASTER, LETHEAN_ELEGY, FREEZE_FRAME, AUGMENT],
  echoes: new Echoes({
    sets: [new EchoLoadout(SUHSIN_MAINSLOT, SWORN_VIGIL_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Electro3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.Skill, Substat.AtkPct, Substat.FlatAtk,
      Substat.Basic),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.Skill, Substat.AtkPct, Substat.FlatAtk,
      Substat.Basic, Substat.Liberation),
  }),
  rotation: { 0: HS_ROTATION_FLARE, 2: HS_ROTATION_FLARE_S2 },
  mode: MODE_FLARE,
  sequences: HS_SEQUENCES,
});

export const HSIN_UNISON = new Loadout({
  id: 13112,
  resonator: HSIN_RESONATOR,
  weapons: [BLOOMING_JADEHAVEN, COSMIC_RIPPLES, STRINGMASTER, LETHEAN_ELEGY, FREEZE_FRAME, AUGMENT],
  echoes: new Echoes({
    sets: [new EchoLoadout(SUHSIN_MAINSLOT, SWORN_VIGIL_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Electro3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.Skill, Substat.AtkPct, Substat.FlatAtk,
      Substat.Basic),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Skill, Substat.FlatAtk,
      Substat.Basic, Substat.Liberation),
  }),
  rotation: { 0: HS_ROTATION_UNISON, 2: HS_ROTATION_UNISON_S2 },
  mode: MODE_UNISON,
  sequences: HS_SEQUENCES,
});
