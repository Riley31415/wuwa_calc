import { Stat, Attribute, WeaponType, Subtype, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Debuff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { coordinatedBuff } from "../../engine/hooks/buffs.js";
import { applied, appliedByMember, consumedAny, consumedByMember, onAction, runningAction, currentTeam, isType, isActive, casting, currentCast, currentMember, ticksOfTeam, runningAnyOf, chainAs, previousPress, queueOn, queueOutro, addBuff, applyCurrent, applyEnemy, applyTeam, maxStackIncrease, dropMaxStackIncrease, removeStackTeam, revokeCurrent, revokeTeam, stacksOfTeam, stacksOfEnemy, isHeld, addGain, addStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { ActionGroup, Action, Cooldown, SUCCESSFUL_DODGE } from "../../engine/def/action.js";
import { SWAPIN } from "../../engine/def/markers.js";
import { AERO_EROSION, ELECTRO_FLARE, ELECTRO_RAGE, FUSION_BURST, GLACIO_CHAFE, HAVOC_BANE, HEALS, SPECTRO_FRAZZLE, inflictedNegativeStatusBy, heal } from "../../engine/def/status.js";
import { FIRSTLIGHTS_HERALD } from "../../weapons/rectifier.js";
import { VARIATION } from "../../weapons/standard.js";
import { FORBIDDEN_BASTION_MAINSLOT, FEATHERED_TRACE_5PC, FORBIDDEN_BASTION } from "../../echoes/mengzhou.js";
import { mainstats, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { SPACETREK_EXPLORER_MAINSLOT, STARRY_RADIANCE_5PC } from "../../echoes/lahairoi.js";
import { JINGRAN_RESONATOR } from "../fusion/jingran.js";
import { timed } from "../timed.js";
import FRAMES from "../../../import/1110.json" with { type: "json" };

function suisuiAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Glacio, scaling: Scaling.Atk, ...def });
}

const DRIZZLE_STANCE = new Buff({ name: "Suisui: Drizzle Stance", duration: 60 * 15 });

const BA1 = suisuiAction("Zephyr Stance 1", timed(FRAMES["1110001 AM_Attack01_1"],
  { cast: Cast.Basic, castPosition: Position.Grounded, lacks: DRIZZLE_STANCE }));
const BA2 = suisuiAction("Zephyr Stance 2", timed(FRAMES["1110002 AM_Attack01_2"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA1] }));
const BA3 = suisuiAction("Zephyr Stance 3", timed(FRAMES["1110003 AM_Attack01_3"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA2] }));
const MA = suisuiAction("Zephyr Stance Plunge", timed(FRAMES["1110011 AM_Airattack_End midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, lacks: DRIZZLE_STANCE, endPosition: Position.Grounded }));
const DC = suisuiAction("Zephyr Stance 3", timed(FRAMES["1110200 AM_SpDodge_2"], { cast: Cast.DodgeCounter }));
const BA4 = suisuiAction("Zephyr Stance 4", timed(FRAMES["1110004 AM_Attack01_4_Lower"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA3, DC] }));
const SKILL_CD = new Cooldown({ frames: 60 * 6 });
const Skill = suisuiAction("Vernal Screen: Zephyr Stance", timed(FRAMES["1110005 AM_Skill01_Lower"],
  { cast: Cast.Skill, cooldown: SKILL_CD, bullets: [{ at: "forte1" }] }));

const SKY_CD = new Cooldown({ frames: 60 * 25 });

const SPRING = { cast: Cast.Skill, endPosition: Position.Midair, scaling: Scaling.Hp,
    updateBuffs: () => applyCurrent(DRIZZLE_STANCE, 1), updateDebuffs: () => {
  applyEnemy(GLACIO_CHAFE, 1);
  applyTeam(ENRICHMENT, 2);
} };
const ESkill = suisuiAction("Awakening Spring", timed(FRAMES["1110010 AM_Skill02"], { inputPriority: 1, minForte1: 120,
  ...SPRING, cooldown: 60 * 15 }));
const ESkillSky = suisuiAction("Awakening Spring (Sky Over Water)", timed(FRAMES["1110010 AM_Skill02 ceaf58f4"],
  { inputPriority: 2, minForte1: 120, ...SPRING, cooldown: SKY_CD }));

const FBA1 = suisuiAction("Drizzle Stance 1", timed(FRAMES["1110006 Attack2_1_Montage"],
  { cast: Cast.Basic, inputPriority: 1, castPosition: Position.Grounded, holds: DRIZZLE_STANCE, node: Node.Forte }));
const FBA2 = suisuiAction("Drizzle Stance 2", timed(FRAMES["1110007 Attack2_2_Montage"],
  { cast: Cast.Basic, inputPriority: 2, after: [FBA1], holds: DRIZZLE_STANCE, node: Node.Forte }));
const FBA3 = suisuiAction("Drizzle Stance 3", timed(FRAMES["1110008 AM_Attack2_3"],
  { cast: Cast.Basic, inputPriority: 2, after: [FBA2], holds: DRIZZLE_STANCE, node: Node.Forte }));
const FBA4 = suisuiAction("Drizzle Stance 4", timed(FRAMES["1110009 Attack2_4_Montage"],
  { cast: Cast.Basic, inputPriority: 2, after: [FBA3], holds: DRIZZLE_STANCE, node: Node.Forte,
  updateDebuffs: () => applyEnemy(GLACIO_CHAFE, 1) }));
const FHA = suisuiAction("Drizzle Stance", timed(FRAMES["1110014 AM_HAttack2_3"],
  { cast: Cast.Heavy, endPosition: Position.Midair, holds: DRIZZLE_STANCE, node: Node.Forte }));
const FHA2 = suisuiAction("Illuminating Dew", timed(FRAMES["1110015 AM_Airattack_2_End"],
  { cast: Cast.Basic, input: Input.BasicHold, inputPriority: 1, after: [FHA], holds: DRIZZLE_STANCE,
  endPosition: Position.Grounded, node: Node.Forte }));
const FMA = suisuiAction("Swallow's Cut", timed(FRAMES["1110111 AM_Airattack_2_End_Lower midair"],
  { cast: Cast.Basic, inputPriority: 1, castPosition: Position.Midair, holds: DRIZZLE_STANCE,
  endPosition: Position.Grounded, node: Node.Forte }));
const FSkill = suisuiAction("Vernal Screen: Drizzle Stance", timed(FRAMES["1110105 AM_Skill01"],
  { cast: Cast.Skill, endPosition: Position.Grounded, inputPriority: 3, holds: DRIZZLE_STANCE, cooldown: SKILL_CD }));

const Liberation = suisuiAction("Song of Thoroughfare", timed(FRAMES["1110016 AM_Burst01"], { cast: Cast.Liberation,
  cooldown: 60 * 25, endPosition: Position.Midair, updateBuffs: () => applyTeam(CEASELESS_LANDSCAPE, 1) }));

const JADE = { cast: Cast.Intro, endPosition: Position.Midair, scaling: Scaling.Hp,
    updateBuffs: () => applyCurrent(DRIZZLE_STANCE, 1), updateDebuffs: () => {
  applyEnemy(GLACIO_CHAFE, 1);
  applyTeam(ENRICHMENT, 2);
} };
const Intro = suisuiAction("Tinkling Jade", timed(FRAMES["1110022 AM_QTE"], { ...JADE }));
const IntroSky = suisuiAction("Tinkling Jade (Sky Over Water)", timed(FRAMES["1110022 AM_QTE ceaf58f4"],
  { inputPriority: 1, ...JADE, cooldown: SKY_CD }));

const ENRICHMENT = new Buff({
  name: "Suisui: Enrichment", maxStacks: 2,
  updateGlobal: () => {
    if (currentCast().input !== Input.Intro || currentMember().resonator === SUISUI_RESONATOR) return;
    removeStackTeam(ENRICHMENT, 1);
    applyTeam(SPRINGS_BIRTH, SPRINGS_BIRTH.maxStacks);
  },
});
const SKY_FORMS = new Set([ESkillSky, IntroSky]);
const SPRINGS_BIRTH = coordinatedBuff("Suisui: Spring's Birth", 20, () => SUISUI_RESONATOR, heal, { every: 2 });

const Outro = suisuiAction("Rippling Waters", { cast: Cast.Outro, totalFrames: 0,
  resetForte2: true, updateBuffs: () => {
    revokeCurrent(DRIZZLE_STANCE);
    applyTeam(RIPPLING_WATERS, 1);
    applyTeam(ROAMING_TRANSCENDENT, 1);
    revokeTeam(TRANSCENDENT_DANCE);
    applyTeam(TRANSCENDENT_DANCE, 1);
  }
});

const LANDSCAPE_CAPS: [Debuff, Subtype, Debuff[], Debuff][] = [
  [SPECTRO_FRAZZLE, Subtype.SpectroFrazzle, [SPECTRO_FRAZZLE],
    new Debuff({ name: "Suisui: Ceaseless Landscape (Spectro Frazzle cap)", duration: 60 * 15 })],
  [FUSION_BURST, Subtype.FusionBurst, [FUSION_BURST],
    new Debuff({ name: "Suisui: Ceaseless Landscape (Fusion Burst cap)", duration: 60 * 15 })],
  [GLACIO_CHAFE, Subtype.GlacioChafe, [GLACIO_CHAFE],
    new Debuff({ name: "Suisui: Ceaseless Landscape (Glacio Chafe cap)", duration: 60 * 15 })],
  [AERO_EROSION, Subtype.AeroErosion, [AERO_EROSION],
    new Debuff({ name: "Suisui: Ceaseless Landscape (Aero Erosion cap)", duration: 60 * 15 })],
  [ELECTRO_FLARE, Subtype.ElectroFlare, [ELECTRO_FLARE, ELECTRO_RAGE],
    new Debuff({ name: "Suisui: Ceaseless Landscape (Electro Flare cap)", duration: 60 * 15 })],
];

const CEASELESS_LANDSCAPE = new Buff({
  name: "Suisui: Ceaseless Landscape",
  duration: 60 * 30,
  hitGlobal: () => voidTide(),
  afterAction: () => voidTide(),
});
function landscapeCaps(): void {
  const landscape = stacksOfTeam(CEASELESS_LANDSCAPE) > 0;
  for (const [status, tag, raised, window] of LANDSCAPE_CAPS) {
    if (landscape && (applied(status) || isType(tag))) {
      applyEnemy(window, 1);
      for (const d of raised) maxStackIncrease(d, 3);
    } else if (!stacksOfEnemy(window)) {
      for (const d of raised) dropMaxStackIncrease(d);
    }
  }
}
function voidTide(): void {
  const me = currentTeam().slot;
  if (me.resonator && consumedByMember(HAVOC_BANE, me)) addBuff(me.resonator, VOID_TIDE, 1);
}

const VOID_TIDE = new Buff({
  name: "Suisui: Ceaseless Landscape (bane)",
  duration: 60 * 30,
  stats: [[Stat.DefIgnore, 6, Attribute.Havoc], [Stat.ResIgnore, 12, Attribute.Havoc]],
});

const RIPPLING_WATERS = new Buff({
  name: "Suisui: Outro",
  duration: 60 * 30,
  stats: [[Stat.Amp, 25]],
});

const REFLECTING_SHADOWS = new Buff({ name: "Suisui: Reflecting Shadows", duration: 60 * 6 });

const ROAMING_TRANSCENDENT = new Buff({
  name: "Suisui: Roaming Transcendent",
  duration: 60 * 30,
  applyStats: () => {
    if (isActive()) addStat(Stat.DmgBonus, 12);
  },
});

const PlumeStep = suisuiAction("Outro - Plume Step", {
  totalFrames: 0,
  bullets: [{ hitFrame: 0, element: null, type: null, subtype: null, updateDebuffs: () => {
    applyEnemy(GLACIO_CHAFE, 1);
    applyCurrent(HEALS, 1);
  } }],
});

const TRANSCENDENT_DANCE = new Buff({
  name: "Suisui: Transcendent Dance", duration: 60 * 30,
  tick: {
    every: () => (currentTeam().slots[currentTeam().onField]!.resonator === SUISUI_RESONATOR ? 0 : 60 * 6),
    fire: (n) => { if (n <= 3) queueOn(SUISUI_RESONATOR, PlumeStep); },
  },
  updateBuffs: () => {
    if (currentTeam().slot.resonator === SUISUI_RESONATOR) return;
    if (ticksOfTeam(TRANSCENDENT_DANCE) > 0 && casting(Cast.Outro)) queueOutro(UNDULATING_MIST);
  },
});

// Checked from two hooks: `afterAction` catches a spend made as the press ends.
function mistEarned(): boolean {
  const me = currentTeam().slot;
  return consumedAny() > 0
    || (stacksOfTeam(MOUNTAINS_WASHED) > 0 && (inflictedNegativeStatusBy(me) || NEGATIVE_STATUS_TAGS.some(isType)));
}
const UNDULATING_MIST: Buff = new Buff({
  name: "Suisui: Undulating Mist", duration: 60 * 14,
  updateBuffs: () => { if (isHeld(MIST_CONSUMED)) consumeMist(); },
  hitGlobal: () => { if (currentTeam().slot === currentMember() && mistEarned()) consumeMist(); },
  afterAction: () => { if (mistEarned()) consumeMist(); },
  lostOnSwap: true,
});
const MIST_CONSUMED: Buff = new Buff({
  name: "Suisui: Undulating Mist (consumed)", duration: 60 * 14,
  stats: [[Stat.BonusAtk, 50]],
  hitGlobal: () => { if (currentTeam().slot === currentMember() && mistEarned()) applyCurrent(MIST_CONSUMED, 1); },
  afterAction: () => { if (mistEarned()) applyCurrent(MIST_CONSUMED, 1); },
  lostOnSwap: true,
});
function consumeMist(): void {
  revokeCurrent(UNDULATING_MIST);
  applyCurrent(MIST_CONSUMED, 1);
}

const TAGGED_STATUSES: [Debuff, Subtype][] = LANDSCAPE_CAPS.map(([status, tag]) => [status, tag]);
const NEGATIVE_STATUS_TAGS: Subtype[] = TAGGED_STATUSES.map(([, tag]) => tag);

const MOUNTAINS_WASHED = new Buff({ name: "Suisui S1: Mountains Washed Into Paintings" });
const SS_S1 = new Sequence({
  name: "Suisui S1: Mountains Washed Into Paintings",
  combatStart: () => applyTeam(MOUNTAINS_WASHED, 1),
});

const CLOUDS_POUR = new Buff({
  name: "Suisui S2: Clouds Pour Like Molten Gold",
  duration: 60 * 30,
  stats: [[Stat.CritDmg, 50]],
});
const CLOUDS_POUR_WATCH = new Buff({
  hitGlobal: () => {
    if (!stacksOfTeam(CEASELESS_LANDSCAPE)) return;
    const actor = currentTeam().slot;
    if (!actor.resonator) return;
    // a loop, not `.some()`: its callback would allocate a closure scope on every hit
    let tagged = false;
    for (const [status, tag] of TAGGED_STATUSES) {
      if (!appliedByMember(status, actor) && !isType(tag)) continue;
      tagged = true;
      break;
    }
    if (tagged || consumedByMember(HAVOC_BANE, actor)) addBuff(actor.resonator, CLOUDS_POUR, 1);
  },
  afterAction: () => {
    const actor = currentTeam().slot;
    if (stacksOfTeam(CEASELESS_LANDSCAPE) && actor.resonator && consumedByMember(HAVOC_BANE, actor))
      addBuff(actor.resonator, CLOUDS_POUR, 1);
  },
});
const SS_S2 = new Sequence({
  name: "Suisui S2: Clouds Pour Like Molten Gold",
  combatStart: () => applyTeam(CLOUDS_POUR_WATCH, 1),
});

const KINGFISHER = new Buff({
  name: "Suisui S3: Kingfisher",
  lostOnSwap: true,
  updateDebuffs: () => { if (runningAction(FBA4)) addGain({ concerto: 2000, forte2: 350 }); },
  afterAction: () => { if (runningAction(FBA4)) revokeCurrent(KINGFISHER); },
});
const SS_S3 = new Sequence({
  name: "Suisui S3: Sparse Curtains Invite Evening Glow",
  updateBuffs: () => {
    if (runningAction(FSkill)) chainAs(FBA3);
  },
  grants: [{ on: onAction(FSkill), buff: KINGFISHER }],
});

const SS_S4 = new Sequence({ name: "Suisui S4: Autumn Mountains in Choir Sing" });

const SS_S5 = new Sequence({
  name: "Suisui S5: I Long To Ride The Eastern Wind",
  applyStats: () => {
    if (runningAction(FBA1) || runningAction(FBA2) || runningAction(FBA3) || runningAction(FBA4) || runningAction(FHA))
      addStat(Stat.MulMv, 100);
  },
});

const SS_S6 = new Sequence({
  name: "Suisui S6: Staying True To This Splendid Realm",
  applyStats: () => { if (runningAnyOf(SKY_FORMS) || runningAction(ESkill)) addStat(Stat.CritDmg, 500); },
});

const SS_SEQUENCES = [SS_S1, SS_S2, SS_S3, SS_S4, SS_S5, SS_S6];

const SS_INHERENT_1 = new Inherent({
  name: "Inherent: Sky Over Water",
  applyStats: () => {
    if (!runningAnyOf(SKY_FORMS)) return;
    addStat(Stat.CritRate, 80);
    addStat(Stat.DmgBonus, 240, Attribute.Glacio);
  },
});

const SS_INHERENT_2 = new Inherent({ name: "Inherent: Glimmering Gold" });

const SUISUI_TALENTS = new Talent({
  name: "Suisui: Talents",
  stats: [
    [Stat.BonusHp, 11.9999997],
    [Stat.HealingBonus, 12],
  ],
});

const SUISUI_RESONATOR = new Resonator({
  id: 1110,
  body: Body.FemaleM,
  release: 3.55,
  name: "Suisui",
  talent: SUISUI_TALENTS,
  inherent1: SS_INHERENT_1,
  inherent2: SS_INHERENT_2,
  element: Attribute.Glacio,
  weapon: WeaponType.Rectifier,
  color: "#e8e6a6",
  actions: [BA1, BA2, BA2.onInput(Input.SwapIn, timed(FRAMES["1110002 AM_Attack01_2"],
    { castPosition: Position.Grounded, lacks: DRIZZLE_STANCE })), BA3, BA4,
    MA, MA.swapIn(), DC, Skill, ESkill, ESkillSky, FBA1, FBA1.swapIn(), FBA2,
    FBA3, FBA4, FHA, FHA2, FMA, FMA.swapIn(), FSkill, Liberation, Intro, IntroSky, Outro],
  maxEnergy: 17500,
  maxForte1: 120,
  maxForte2: 600,

  stats: [[Stat.BaseHp, 16712.5], [Stat.BaseAtk, 287.5], [Stat.BaseDef, 1099.998]],
  updateBuffs: () => {
    if (runningAction(SUCCESSFUL_DODGE) && isHeld(DRIZZLE_STANCE)) chainAs(previousPress());
  },
  hitGlobal: landscapeCaps,
});

const FBA1234 = new ActionGroup([FBA1, FBA2, FBA3, FBA4]);
const BA234 = new ActionGroup([BA2, BA3, BA4]);
const FBA12 = new ActionGroup([FBA1, FBA2]);
const FBA123 = new ActionGroup([FBA1, FBA2, FBA3]);

const SS_ROTATION = new Rotation([
  SWAPIN, BA234, ESkillSky, FHA.hit(1),
  FSkill,
  FBA12,
  FHA.hit(1),
  Liberation, FORBIDDEN_BASTION, Outro,
  //FHA.hitCancel(), FSkill, FBA12.commit(), FHA.hitCancel(), // needs r3 weapon, 4.33s loop

  IntroSky,
  FHA.hit(1), FSkill, FBA12, FHA.hit(1), FMA,
  Liberation, FORBIDDEN_BASTION, Outro,
]);

const SS_ROTATION_S3 = new Rotation([
  SWAPIN, BA234, ESkillSky,
  IntroSky,
  //FSkill, FBA4.cancel(),
  FSkill, FBA4, FHA.hit(1),
  FORBIDDEN_BASTION, Liberation, Outro,
]);

const SS_ROTATION_S3_LONG = new Rotation([
  SWAPIN, BA234, ESkillSky,
  IntroSky,
  FSkill, FBA4, FBA123,
  FORBIDDEN_BASTION, Liberation, Outro,
]);

export const SUISUI = new Loadout({
  id: 11101,
  resonator: SUISUI_RESONATOR,
  weapons: [FIRSTLIGHTS_HERALD, VARIATION],
  echoes: new Echoes({
    sets: [
      new EchoLoadout(FORBIDDEN_BASTION_MAINSLOT, FEATHERED_TRACE_5PC),
      new EchoLoadout(SPACETREK_EXPLORER_MAINSLOT, STARRY_RADIANCE_5PC).requires(JINGRAN_RESONATOR),
  ],
    mainstats: [mainstats(Mainstat.HP4, Mainstat.ER3, Mainstat.ER3, Mainstat.HP1, Mainstat.HP1)],
    substats: substats(Substat.Er, Substat.CritDmg, Substat.CritRate, Substat.Skill, Substat.HpPct, Substat.FlatHp),
    highSubstats: highSubs(Substat.CritDmg, Substat.CritRate, Substat.Er, Substat.Skill, Substat.HpPct, Substat.FlatHp,
      Substat.Basic),
  }),
  rotation: { 0: SS_ROTATION, 3: [SS_ROTATION_S3, SS_ROTATION_S3_LONG] },
  sequences: SS_SEQUENCES,
});
