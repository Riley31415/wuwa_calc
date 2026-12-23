import { Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { pressCut, currentCast, currentFrame, currentMember, reduceCooldown, isActive, runningAction, runningAnyOf, cancelHits, queueEvent, applyCurrent, applyTeam, isHeld, revokeCurrent, revokeTeam, stacksOf, stacksOfTeam, addGain, forte2, addStat, frozenStacks, getStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { Action, ActionGroup, Cooldown } from "../../engine/def/action.js";
import { SWAPIN } from "../../engine/def/markers.js";
import { HEALS } from "../../engine/def/status.js";
import { BOON_REACTOR, UNISON_BOON } from "../../engine/def/unison.js";
import { LULLABY } from "../../weapons/pistol.js";
import { CADENZA, STATIC_MIST } from "../../weapons/standard.js";
import { FALLACY_MAINSLOT, REJUV_5PC, FALLACY } from "../../echoes/jinzhou.js";
import { FORMRENDER_MAINSLOT, TINGED_YEARNING_5PC, FORMRENDER } from "../../echoes/mengzhou.js";
import { JINHSI_RESONATOR } from "./jinhsi.js";
import { SUOMING_RESONATOR } from "../electro/suoming.js";
import { HSIN_RESONATOR } from "../electro/hsin.js";
import { mainstats, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { JINGRAN_RESONATOR } from "../fusion/jingran.js";
import { SPACETREK_EXPLORER, SPACETREK_EXPLORER_MAINSLOT, STARRY_RADIANCE_5PC } from "../../echoes/lahairoi.js";
import { timedAs } from "../timed.js";
import FRAMES from "../../../import/1512.json" with { type: "json" };

const timed = timedAs({}), woven = timedAs({ forte1: "forte2" });

const PHANTASM_MODE = new Buff({ name: "Lily: Woven Phantasm" });
const ETERNAL_READY = new Buff({ name: "Lily: Eternal Bloom Ready" });
const SLUMBERLAND_STATE = new Buff({ name: "Lily: Slumberland", duration: 60 * 50 });

function lilyAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Spectro, scaling: Scaling.Atk, ...def });
}

const BA1 = lilyAction("Mend and Cleanse 1", timed(FRAMES["15124001 AM_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded, lacks: SLUMBERLAND_STATE }));
const BA2 = lilyAction("Mend and Cleanse 2", { cast: Cast.Basic, inputPriority: 1, after: [BA1], chainFrames: 44,
  totalFrames: 120,
  bullets:
    [6, 16, 22, 28].map((hitFrame) => ({ hitFrame, mv: 2915, energy: 46, concerto: 120, offtune: 1466, forte1: 22 }))
});
const MA = lilyAction("Plunging Attack", timed(FRAMES["15124201 AM_AirAttack_End midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, lacks: SLUMBERLAND_STATE, endPosition: Position.Grounded }));
const DC = lilyAction("Mend and Cleanse", timed(FRAMES["151240032 AM_Attack03_Counter"], { cast: Cast.DodgeCounter }));

const BLEND_CD = new Cooldown({ frames: 60 * 13 });
const BLEND = { cast: Cast.Skill, cooldown: BLEND_CD };
const SkillPhantasm = lilyAction("Nightmare Blend",
  timed(FRAMES["15126001 AM_Skill01_1"],
    { ...BLEND, bullets: [{ hit: 1, updateDebuffs: () => applyCurrent(PHANTASM_MODE, 1) }] }));
const SkillFairytale = lilyAction("Reverie Blend", timed(FRAMES["15126001 AM_Skill01_1"], { ...BLEND, inputPriority: 1,
  holds: PHANTASM_MODE, bullets: [{ hit: 1, updateDebuffs: () => revokeCurrent(PHANTASM_MODE) }] }));

const event = (hitFrame: number, extra: object) => ({ hitFrame, mv: 0, element: null, type: null, subtype: null,
  ...extra });
const HEAL = { at: "heal", updateDebuffs: () => applyCurrent(HEALS, 1) };

const WOVEN = { cast: Cast.Heavy, resetForte1: true, node: Node.Forte,
  updateBuffs: () => {
    if (!isHeld(DEEP_DREAM)) return;
    revokeCurrent(DEEP_DREAM);
    addGain({ forte2: 100 });
  }, afterAction: () => {
    if (!pressCut()) {
      queueEvent(runningAnyOf(PHANTASMS) ? PhantasmsEnd : FairytalesFinale);
      return;
    }
    const left = forte2();
    if (left > 0 && left < 300) addGain({ forte1: left, forte2: -left });
  }
};
const wovenFairytale = (s3: boolean): Action => lilyAction("Woven Fairytale",
  woven(FRAMES[s3 ? "15124101 AM_ChargeAttack01 022009ce" : "15124101 AM_ChargeAttack01"], {
  ...WOVEN, input: Input.BasicHold, minForte1: 300, ...(s3 ? { holds: SL_S3 } : { lacks: SL_S3 }),
  bullets: [
    HEAL, HEAL,
    ...Array.from({ length: s3 ? 2 : 3 }, () => ({ at: "concerto" })),
    ...Array.from({ length: s3 ? 18 : 12 }, () => ({ at: "forte1" })),
  ] }));
const wovenPhantasm = (s3: boolean): Action => lilyAction("Woven Phantasm",
  woven(FRAMES[s3 ? "15124103 AM_ChargeAttack02 022009ce" : "15124103 AM_ChargeAttack02"], {
  ...WOVEN, input: Input.BasicHold, inputPriority: 1, minForte1: 300, ...(s3 ? { holds: [PHANTASM_MODE, SL_S3] }
  : { holds: PHANTASM_MODE, lacks: SL_S3 }),
  bullets: [
    HEAL, HEAL,
    ...Array.from({ length: s3 ? 2 : 3 }, () => ({ at: "concerto" })),
    ...Array.from({ length: 15 }, () => ({ at: "forte1" })),
  ] }));
const WovenFairytale = new Action("Woven Fairytale Resolver", { cast: Cast.Heavy, resolve: () => (isHeld(SL_S3)
  ? WovenFairytaleS3 : WovenFairytaleBase) });
const WovenPhantasm = new Action("Woven Phantasm Resolver", { cast: Cast.Heavy, resolve: () => (isHeld(SL_S3)
  ? WovenPhantasmS3 : WovenPhantasmBase) });

const SILVERED_CD = new Cooldown({ frames: 60 * 20 });
const FINALE = { cast: Cast.Heavy, resetForte2: true, cooldown: SILVERED_CD, node: Node.Forte, scaling: Scaling.Hp };
const FINALE_HIT = { hit: 1, updateDebuffs: () => applyCurrent(SILLAGE, 1) };

const Liberation = lilyAction("Into the Dream Cradle", timed(FRAMES["15128001 AM_Burst01"], { cast: Cast.Liberation,
  type: null, lacks: SLUMBERLAND_STATE, totalFrames: 3302, blocks: { swap: 302 }, animPriority: { 0: 10, 302: 2 },
    updateBuffs: () => {
    applyTeam(CRADLE_LULLABY, 1);
    applyCurrent(ETERNAL_READY, 1);
    applyCurrent(SLUMBERLAND_STATE, 1);
  },
  bullets: Array.from({ length: 17 }, () => HEAL),
}));
const SLUMBERLAND = new Set<Action>([Liberation]);
const WAKE_UP = { input: Input.Liberation, inputPriority: 1, totalFrames: 30, animPriority: { 0: 4 }, castPriority: 10,
  cast: Cast.None,
  bullets: [event(0, { updateDebuffs: () => {
    revokeCurrent(SLUMBERLAND_STATE);
    cancelHits(SLUMBERLAND);
  } })],
};
const WakeUpPhantasm = lilyAction("Liberation - Wake Up", { ...WAKE_UP, holds: [SLUMBERLAND_STATE, PHANTASM_MODE] });
const WakeUpFairytale = lilyAction("Liberation - Wake Up", { ...WAKE_UP, holds: SLUMBERLAND_STATE,
  lacks: PHANTASM_MODE });

const IntroBase = lilyAction("First Bloom", { lacks: ETERNAL_READY, cast: Cast.Intro,
  chainFrames: 44, totalFrames: 120, blocks: { swap: 44 }, motionStop: [3, 44], animPriority: { 0: 11, 44: 2 },
  bullets: [6, 16, 22, 28].map((hitFrame) => ({ hitFrame, mv: 5436, energy: 86, offtune: 2734 })) });
const ETERNAL = timed(FRAMES["15129002 AM_Burst01_QTE"], { cast: Cast.Intro, scaling: Scaling.Hp,
    bullets: [{ at: "forte1" }], updateBuffs: () => {
    revokeCurrent(ETERNAL_READY);
    applyCurrent(DEEP_DREAM, 1);
    revokeCurrent(SLUMBERLAND_STATE);
    cancelHits(SLUMBERLAND);
  } });
const IntroEternalPhantasm = lilyAction("Eternal Bloom", { ...ETERNAL, holds: [ETERNAL_READY, PHANTASM_MODE]});
const IntroEternalFairytale = lilyAction("Eternal Bloom", { ...ETERNAL, holds: ETERNAL_READY, lacks: PHANTASM_MODE});
const BA3 = lilyAction("Mend and Cleanse 3", timed(FRAMES["15124003 AM_Attack03"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA2, IntroBase,
  IntroEternalPhantasm, IntroEternalFairytale] }));
const BA4 = lilyAction("Mend and Cleanse 4", timed(FRAMES["15124004 AM_Attack04"], {
  cast: Cast.Basic, inputPriority: 1, after: [BA3, DC],
}));
const ETERNALS = new Set<Action>([IntroEternalPhantasm, IntroEternalFairytale]);

const Outro = lilyAction("Blooming Fragrance", { cast: Cast.Outro, totalFrames: 0,
  updateBuffs: () => {
    applyTeam(BLOOMING_FRAGRANCE, 1);
    if (!isHeld(SILLAGE)) return;
    revokeCurrent(SILLAGE);
    // a negative reduction: restarts the 20s from this frame
    const cd = currentMember().cooldownAt(SILVERED_CD, currentFrame());
    reduceCooldown(SILVERED_CD, cd.next - 60 * 20 - currentFrame());
    applyTeam(SILVERED_DREAM, 1);
  }
});

const CRADLE_LULLABY: Buff = new Buff({
  name: "Lily: Cradle Lullaby", duration: 60 * 25,
  updateGlobal: () => {
    if (currentCast().input !== Input.Intro) return;
    if (currentMember().resonator !== LILY_RESONATOR) {
      applyTeam(DREAM_AROMA, stacksOfTeam(WHITE_FLOWERS) ? 2 : 1);
      return;
    }
    revokeTeam(DREAM_AROMA);
    revokeTeam(CRADLE_LULLABY);
  },
});
const DREAM_AROMA: Buff = new Buff({
  name: "Lily: Dream Aroma", maxStacks: 4, lostWith: CRADLE_LULLABY,
  applyStats: () => {
    const n = frozenStacks();
    addStat(Stat.BonusAtk, 7 * n);
    if (!stacksOfTeam(REQUIEM)) return;
    addStat(Stat.CritRate, 2 * n);
    addStat(Stat.CritDmg, 6 * n);
  },
});

const BLOOMING_FRAGRANCE = new Buff({
  name: "Lily: Outro",
  duration: 60 * 30,
  stats: [[Stat.Amp, 25]],
});

const SILLAGE = new Buff({ name: "Lily: Sillage", duration: 60 * 6 });
const SILVERED_DREAM = new Buff({
  name: "Lily: Silvered Dream",
  duration: 60 * 30,
  applyStats: () => {
    if (!isActive()) return;
    addStat(Stat.CritRate, 10, Type.Echo);
    addStat(Stat.CritDmg, 20, Type.Echo);
    if (isHeld(BOON_REACTOR)) addStat(Stat.BonusAtk, 7 * Math.min(4, stacksOf(UNISON_BOON)));
  },
});

const ETERNAL_SCENT_ICD = new Buff({ duration: 60 * 20 });
const FINALE_SCENT_ICD = new Buff({ duration: 60 * 20 });

const DEEP_DREAM = new Buff({ name: "Lily: Deep Dream Fragrance", duration: 60 * 8 });

const WHITE_FLOWERS = new Buff({ name: "Lily S1: Look, White Flowers from the Ruins of Dreams" });
const SL_S1 = new Sequence({
  name: "Lily S1: Look, White Flowers from the Ruins of Dreams",
  combatStart: () => applyTeam(WHITE_FLOWERS, 1),
});

const REQUIEM = new Buff({ name: "Lily S2: Listen, a Requiem from the Dream Cradle" });
const SL_S2 = new Sequence({
  name: "Lily S2: Listen, a Requiem from the Dream Cradle",
  combatStart: () => applyTeam(REQUIEM, 1),
});

const SL_S3: Sequence = new Sequence({
  name: "Lily S3: May Your Soul Wander No More",
  combatStart: () => addGain({ forte1: 170 }),
  updateBuffs: () => {
    if (runningAnyOf(ETERNALS)) addGain({ forte1: 170 });
    if (runningAction(Liberation)) addGain({ concerto: 1000 });
  },
  updateDebuffs: () => {
    if (runningAnyOf(FINALES)) addGain({ energy: 1000 });
  },
});
const WovenFairytaleBase = wovenFairytale(false), WovenFairytaleS3 = wovenFairytale(true);
const WovenPhantasmBase = wovenPhantasm(false), WovenPhantasmS3 = wovenPhantasm(true);
const PHANTASMS = new Set<Action>([WovenPhantasmBase, WovenPhantasmS3]);
const FairytalesFinale = lilyAction("Fairytale's Finale", timed(
  [FRAMES["15124202 AM_AirAttack_Start_2"], FRAMES["15124202 AM_AirAttack_End_2"]],
  { ...FINALE, after: [WovenFairytaleBase, WovenFairytaleS3], minForte2: 300, bullets: [FINALE_HIT] }));
const PhantasmsEnd = lilyAction("Phantasm's End", timed(FRAMES["15124104 AM_ChargeAttack02_End"], {
  ...FINALE, inputPriority: 1, after: [...PHANTASMS], minForte2: 300, holds: PHANTASM_MODE, bullets: [FINALE_HIT],
}));

const ER_CRIT_HITS = new Set<Action>([FairytalesFinale, PhantasmsEnd]);
const FINALES = new Set<Action>([FairytalesFinale, PhantasmsEnd]);
ER_CRIT_HITS.add(IntroEternalPhantasm);
ER_CRIT_HITS.add(IntroEternalFairytale);

const SL_S4 = new Sequence({ name: "Lily S4: May Your Past Sink into Silence" });

const SL_S5 = new Sequence({ name: "Lily S5: May You Find Peace in Endless Light" });

const SL_S6 = new Sequence({
  name: "Lily S6: May My Reverie Never End",
  applyStats: () => {
    if (runningAnyOf(FINALES)) addStat(Stat.DmgBonus, 100, Attribute.Spectro);
    if (runningAnyOf(ETERNALS)) addStat(Stat.DmgBonus, 700, Attribute.Spectro);
  },
});

const SL_SEQUENCES = [SL_S1, SL_S2, SL_S3, SL_S4, SL_S5, SL_S6];

const SL_INHERENT_1 = new Inherent({
  name: "Inherent: Woven Scent",
  updateBuffs: () => {
    if (runningAnyOf(ETERNALS) && !isHeld(ETERNAL_SCENT_ICD)) {
      applyCurrent(ETERNAL_SCENT_ICD, 1);
      addGain({ concerto: 1000 });
    }
    if (runningAnyOf(FINALES) && !isHeld(FINALE_SCENT_ICD)) {
      applyCurrent(FINALE_SCENT_ICD, 1);
      addGain({ concerto: 1500 });
    }
  },
});

const SL_INHERENT_2 = new Inherent({ name: "Inherent: Flowers for You" });

const LILY_TALENTS = new Talent({
  name: "Lily: Talents",
  stats: [
    [Stat.BonusHp, 11.9999997],
    [Stat.HealingBonus, 12],
  ],
});

export const LILY_RESONATOR = new Resonator({
  id: 1512,
  body: Body.FemaleMS,
  release: 3.8,
  name: "Lily",
  talent: LILY_TALENTS,
  inherent1: SL_INHERENT_1,
  inherent2: SL_INHERENT_2,
  element: Attribute.Spectro,
  weapon: WeaponType.Pistols,
  color: "#d9b8e8",
  actions: [BA1, BA1.swapIn(), BA2, BA3, BA4, MA, MA.swapIn(), DC, SkillPhantasm, SkillFairytale, WovenFairytaleBase,
    WovenFairytaleS3, WovenPhantasmBase, WovenPhantasmS3, FairytalesFinale, PhantasmsEnd, Liberation, IntroBase, Outro,
    IntroEternalPhantasm, IntroEternalFairytale, WakeUpPhantasm, WakeUpFairytale],
  maxEnergy: 17500,
  maxForte1: 300,
  maxForte2: 300,
  stats: [[Stat.BaseHp, 16712.5], [Stat.BaseAtk, 287.5], [Stat.BaseDef, 1099.998]],
  convertStats: () => {
    if (!runningAnyOf(ER_CRIT_HITS)) return;
    const converted = getStat(Stat.ER) - 100;
    addStat(Stat.CritRate, Math.min(80, 0.5 * converted));
    addStat(Stat.CritDmg, Math.min(160, converted));
  },
});

const BA12 = new ActionGroup([BA1, BA2]);
const BA123 = new ActionGroup([BA1, BA2, BA3]);

const WAKE_UPS = [
  // swapped back in during Slumberland (no Outro handed her the field): Wake Up, then the opener's string, untested
  SWAPIN, WakeUpPhantasm, BA12, SkillFairytale, BA1, WovenFairytale.hit(1), FairytalesFinale,
  FALLACY, FORMRENDER, SPACETREK_EXPLORER, Liberation.insta(), Outro,

  SWAPIN, WakeUpFairytale, BA12, SkillPhantasm, BA1, WovenPhantasm.hit(1), PhantasmsEnd,
  FALLACY, FORMRENDER, SPACETREK_EXPLORER, Liberation.insta(), Outro,
];

const SL_ROTATION = new Rotation([
  SWAPIN, BA12, SkillPhantasm, BA1, WovenPhantasm.hit(1), PhantasmsEnd,
  FALLACY, FORMRENDER, SPACETREK_EXPLORER, Liberation.insta(), Outro,

  IntroEternalPhantasm, BA3, SkillFairytale, WovenFairytale.hit(1), FairytalesFinale,
  FALLACY, FORMRENDER, SPACETREK_EXPLORER, Liberation.insta(), Outro,

  IntroEternalFairytale, BA3, SkillPhantasm, WovenPhantasm.hit(1), PhantasmsEnd,
  FALLACY, FORMRENDER, SPACETREK_EXPLORER, Liberation.insta(), Outro,

  // unenhanced intro, untested
  IntroBase, BA3, BA4, SkillPhantasm, WovenPhantasm.hit(1), PhantasmsEnd,
  FALLACY, FORMRENDER, SPACETREK_EXPLORER, Liberation.insta(), Outro,

  ...WAKE_UPS,
]);

const SL_ROTATION_S3 = new Rotation([
  SWAPIN, BA1, SkillPhantasm, WovenPhantasm.hit(1), PhantasmsEnd,
  FALLACY, FORMRENDER, SPACETREK_EXPLORER, Liberation.insta(), Outro,

  IntroEternalPhantasm, WovenPhantasm.hit(1), PhantasmsEnd,
  FALLACY, FORMRENDER, SPACETREK_EXPLORER, Liberation.insta(), Outro,

  IntroEternalFairytale, SkillPhantasm, WovenPhantasm.hit(1), PhantasmsEnd,
  FALLACY, FORMRENDER, SPACETREK_EXPLORER, Liberation.insta(), Outro,

  IntroBase, SkillPhantasm, WovenPhantasm.hit(1), PhantasmsEnd,
  FALLACY, FORMRENDER, SPACETREK_EXPLORER, Liberation.insta(), Outro,

  ...WAKE_UPS,
]);

export const LILY_PRESSES = { IntroBase, Outro };

export const LILY = new Loadout({
  id: 15121,
  minEr: 260,
  resonator: LILY_RESONATOR,
  weapons: [LULLABY, CADENZA],
  echoes: new Echoes({
    sets: [
      new EchoLoadout(FALLACY_MAINSLOT, REJUV_5PC),
      new EchoLoadout(SPACETREK_EXPLORER_MAINSLOT, STARRY_RADIANCE_5PC).requires(JINGRAN_RESONATOR),
      new EchoLoadout(FORMRENDER_MAINSLOT, TINGED_YEARNING_5PC).requires(JINHSI_RESONATOR, SUOMING_RESONATOR,
        HSIN_RESONATOR),
    ],
    mainstats: [mainstats(Mainstat.HP4, Mainstat.ER3, Mainstat.ER3, Mainstat.HP1, Mainstat.HP1)],
    substats: substats(Substat.Er, Substat.CritDmg, Substat.CritRate, Substat.Heavy, Substat.HpPct, Substat.FlatHp),
    highSubstats: highSubs(Substat.CritDmg, Substat.CritRate, Substat.Er, Substat.Heavy, Substat.HpPct, Substat.FlatHp,
      Substat.Skill),
  }),
  rotation: { 0: SL_ROTATION, 3: [SL_ROTATION_S3, SL_ROTATION] },
  sequences: SL_SEQUENCES,
});
