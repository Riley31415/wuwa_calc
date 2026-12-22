import { Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { pressCut, casting, currentFrame, currentMember, reduceCooldown, isActive, runningAction, runningAnyOf, cancelHits, queueEvent, applyCurrent, applyTeam, isHeld, revokeCurrent, revokeTeam, stacksOf, stacksOfTeam, addGain, forte2, addStat, frozenStacks, getStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { Action, ActionGroup, Cooldown, SUCCESSFUL_DODGE } from "../../engine/def/action.js";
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

const PHANTASM_MODE = new Buff({ name: "Lily: Woven Phantasm" });
const ETERNAL_READY = new Buff({ name: "Lily: Eternal Bloom Ready" });
const SLUMBERLAND_STATE = new Buff({ name: "Lily: Slumberland", duration: 60 * 50 });

function lilyAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Spectro, scaling: Scaling.Atk, ...def });
}

const BA1 = lilyAction("Basic - Mend and Cleanse 1", { input: Input.Basic, castPosition: Position.Grounded,
  lacks: SLUMBERLAND_STATE, animFrames: 24, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [
    { hitFrame: 16, mv: 6362, energy: 100, concerto: 260, offtune: 3200, forte1: 49 },
  ]});
const BA2 = lilyAction("Basic - Mend and Cleanse 2", { input: Input.Basic, inputPriority: 1, after: [BA1],
  animFrames: 44, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets:
    [6, 16, 22, 28].map((hitFrame) => ({ hitFrame, mv: 2915, energy: 46, concerto: 120, offtune: 1466, forte1: 22 })),
  });
const MA = lilyAction("Mid-air - Plunging Attack", { castStamina: -3000, input: Input.Basic,
  castPosition: Position.Midair,
  lacks: SLUMBERLAND_STATE, endPosition: Position.Grounded, animFrames: 56, animPriority: { 0: 6, 36: 2 },
  castPriority: 6, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 43, commitFrame: 37, mv: 11452, energy: 180, concerto: 468, offtune: 5760, forte1: 81 },
  ]});
const DC = lilyAction("Dodge Counter - Mend and Cleanse", { inputPriority: 10, input: Input.Basic,
  after: [SUCCESSFUL_DODGE],
  animFrames: 60, animPriority: { 0: 7, 60: 2 }, castPriority: 7, node: Node.Normal, cast: Cast.DodgeCounter,
  type: Type.Basic, bullets: [
    { hitFrame: 29, commitFrame: 14, mv: 23858, energy: 300, concerto: 780, offtune: 9600, forte1: 133 },
  ]});

const BLEND_CD = new Cooldown({ frames: 60 * 13 });
const BLEND = { animFrames: 40, animPriority: { 0: 5, 32: 2 }, castPriority: 5, cooldown: BLEND_CD,
  node: Node.Skill, cast: Cast.Skill, type: Type.Skill, castEnergy: 250, castConcerto: 800 };
const BLEND_HIT = { hitFrame: 30, mv: 15905, offtune: 7736, forte1: 130 };
const SkillPhantasm = lilyAction("Skill - Nightmare Blend", { ...BLEND, input: Input.Skill,
  bullets: [{ ...BLEND_HIT, updateDebuffs: () => applyCurrent(PHANTASM_MODE, 1) }],
});
const SkillFairytale = lilyAction("Skill - Reverie Blend", { ...BLEND, input: Input.Skill, inputPriority: 1,
  holds: PHANTASM_MODE,
  bullets: [{ ...BLEND_HIT, updateDebuffs: () => revokeCurrent(PHANTASM_MODE) }],
});

const event = (hitFrame: number, extra: object) => ({ hitFrame, mv: 0, element: null, type: null, subtype: null,
  ...extra });
const wovenHeal = (hitFrame: number) => event(hitFrame, { updateDebuffs: () => applyCurrent(HEALS, 1) });

// Not wuwalab's early commits: a cut channel stops building in the game, so every step commits on
// its own frame.
const WOVEN = { resetForte1: true, castPriority: 2, animPriority: { 0: 3 }, node: Node.Forte, cast: Cast.Heavy,
  type: Type.Heavy,
  updateBuffs: () => {
    if (!isHeld(DEEP_DREAM)) return;
    revokeCurrent(DEEP_DREAM);
    addGain({ forte2: 100 });
  },
  afterAction: () => {
    if (!pressCut()) {
      queueEvent(runningAnyOf(PHANTASMS) ? PhantasmsEnd : FairytalesFinale);
      return;
    }
    const left = forte2();
    if (left > 0 && left < 300) addGain({ forte1: left, forte2: -left });
  },
};
const wovenFairytale = (s3: boolean): Action => lilyAction("Forte Heavy - Woven Fairytale",
  { ...WOVEN, input: Input.BasicHold, minForte1: 300, ...(s3 ? { holds: SL_S3 } : { lacks: SL_S3 }), animFrames: 312,
  timestop: [1, 57], motionStop: [1, 57],
  bullets: [
    { hitFrame: 70, mv: 2486, energy: 45, offtune: 1000 },
    ...[88, 100, 112, 124, 136, 148, 160, 172, 184, 196, 208, 220, 232, 244, 256, 268, 280, 292, 304].map((hitFrame) =>
      ({ hitFrame, mv: 2486, energy: 78, offtune: 1727 })),
    wovenHeal(90), wovenHeal(150),
    ...(s3
      ? [...[89, 149].map((f) => event(f, { concerto: 1500 })),
        ...[104, 116, 128, 140, 152, 164, 176, 188, 200, 212, 224, 236, 248, 260, 272, 284, 296].map((f) => event(f,
          { forte2: 60 }))]
      : [...[89, 149, 209].map((f) => event(f, { concerto: 1000 })),
        ...[110, 128, 146, 165, 182, 200, 218, 236, 254, 273, 290, 306].map((f) => event(f, { forte2: 38 }))]),
  ] });
const wovenPhantasm = (s3: boolean): Action => lilyAction("Forte Heavy - Woven Phantasm",
  { ...WOVEN, input: Input.BasicHold, inputPriority: 1, minForte1: 300, ...(s3 ? { holds: [PHANTASM_MODE, SL_S3] }
  : { holds: PHANTASM_MODE, lacks: SL_S3 }), animFrames: 264,
  bullets: [
    ...Array.from({ length: 23 }, (_, k) => ({ hitFrame: 30 + 10 * k, mv: 2161, energy: 60, offtune: 1333 })),
    wovenHeal(2), wovenHeal(62),
    ...(s3 ? [1, 61].map((f) => event(f, { concerto: 1500 })) : [1, 61, 121].map((f) => event(f, { concerto: 1000 }))),
    ...Array.from({ length: 15 }, (_, k) => event(45 + 15 * k, { forte2: s3 ? 50 : 24 })),
  ] });
const WovenFairytale = new Action("Woven Fairytale Resolver", { cast: Cast.Heavy, resolve: () => (isHeld(SL_S3)
  ? WovenFairytaleS3 : WovenFairytaleBase) });
const WovenPhantasm = new Action("Woven Phantasm Resolver", { cast: Cast.Heavy, resolve: () => (isHeld(SL_S3)
  ? WovenPhantasmS3 : WovenPhantasmBase) });

// PhantasmsEnd casts at 4, not wuwalab's 3, which could never cut its own channel (3).
const SILVERED_CD = new Cooldown({ frames: 60 * 20 });
const FINALE = { resetForte2: true, cooldown: SILVERED_CD, node: Node.Forte, cast: Cast.Heavy, type: Type.Heavy,
  scaling: Scaling.Hp };
const FINALE_HIT = { mv: 3579, energy: 2000, concerto: 1000, offtune: 4000, updateDebuffs: () => applyCurrent(SILLAGE,
  1) };

const Liberation = lilyAction("Liberation - Into the Dream Cradle", {
  input: Input.Liberation, lacks: SLUMBERLAND_STATE, animFrames: 3302, blocks: { swap: 302 }, animPriority: { 0: 10,
    302: 2 }, castPriority: 10, timestop: [0, 302], motionStop: [0, 302], cooldown: 60 * 25,
  node: Node.Liberation, cast: Cast.Liberation, castEnergy: -17500,
  updateBuffs: () => {
    applyTeam(CRADLE_LULLABY, 1);
    applyCurrent(ETERNAL_READY, 1);
    applyCurrent(SLUMBERLAND_STATE, 1);
  },
  bullets: Array.from({ length: 17 }, (_, k) => event(290 + 180 * k, { updateDebuffs: () => applyCurrent(HEALS, 1) })),
});
const SLUMBERLAND = new Set<Action>([Liberation]);
const WAKE_UP = { input: Input.Liberation, inputPriority: 1, animFrames: 30, animPriority: { 0: 4 }, castPriority: 10,
  cast: Cast.None,
  bullets: [event(0, { updateDebuffs: () => {
    revokeCurrent(SLUMBERLAND_STATE);
    cancelHits(SLUMBERLAND);
  } })],
};
const WakeUpPhantasm = lilyAction("Liberation - Wake Up", { ...WAKE_UP, holds: [SLUMBERLAND_STATE, PHANTASM_MODE] });
const WakeUpFairytale = lilyAction("Liberation - Wake Up", { ...WAKE_UP, holds: SLUMBERLAND_STATE,
  lacks: PHANTASM_MODE });

const INTRO = { endPosition: Position.Grounded, castPriority: 11, node: Node.Intro, cast: Cast.Intro,
  type: Type.Intro,
  castConcerto: 1000 };
const IntroBase = lilyAction("Intro - First Bloom", { input: Input.Intro, lacks: ETERNAL_READY, ...INTRO,
  animFrames: 44, blocks: { swap: 44 }, motionStop: [3, 44], animPriority: { 0: 11, 44: 2 },
  bullets: [6, 16, 22, 28].map((hitFrame) => ({ hitFrame, mv: 5436, energy: 86, offtune: 2734 })) });
const ETERNAL = { ...INTRO, scaling: Scaling.Hp,
  animFrames: 82, blocks: { swap: 81 }, qteFrames: 76, motionStop: [4, 82], animPriority: { 0: 11, 81: 2 },
  bullets: [event(80, { forte1: 130 }), { hitFrame: 87, commitFrame: 80, mv: 3610, energy: 342, offtune: 82936 }],
  updateBuffs: () => {
    revokeCurrent(ETERNAL_READY);
    applyCurrent(DEEP_DREAM, 1);
    revokeCurrent(SLUMBERLAND_STATE);
    cancelHits(SLUMBERLAND);
  },
};
const IntroEternalPhantasm = lilyAction("Intro - Eternal Bloom", { ...ETERNAL, input: Input.Intro,
  holds: [ETERNAL_READY, PHANTASM_MODE]});
const IntroEternalFairytale = lilyAction("Intro - Eternal Bloom", { ...ETERNAL, input: Input.Intro,
  holds: ETERNAL_READY, lacks: PHANTASM_MODE});
const BA3 = lilyAction("Basic - Mend and Cleanse 3", { input: Input.Basic, inputPriority: 1, after: [BA2, IntroBase,
  IntroEternalPhantasm, IntroEternalFairytale], animFrames: 36, castPriority: 2, node: Node.Normal, cast: Cast.Basic,
  type: Type.Basic, bullets: [
    { hitFrame: 29, commitFrame: 14, mv: 9543, energy: 150, concerto: 390, offtune: 4800, forte1: 72 },
  ]});
const BA4 = lilyAction("Basic - Mend and Cleanse 4", { input: Input.Basic, inputPriority: 1, after: [BA3, DC],
  animFrames: 72, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets:
    [26, 39, 48, 57].map((hitFrame) => ({ hitFrame, commitFrame: 26, mv: 3845, energy: 61, concerto: 158, offtune: 1934,
      forte1: 28 })),
  });
const ETERNALS = new Set<Action>([IntroEternalPhantasm, IntroEternalFairytale]);

const Outro = lilyAction("Outro - Blooming Fragrance", {
  animFrames: 0,
  cast: Cast.Outro, input: Input.SwapOut, minConcerto: 10000, castConcerto: -10000,
  updateBuffs: () => {
    applyTeam(BLOOMING_FRAGRANCE, 1);
    if (!isHeld(SILLAGE)) return;
    revokeCurrent(SILLAGE);
    // a negative reduction: restarts the 20s from this frame
    const cd = currentMember().cooldownAt(SILVERED_CD, currentFrame());
    reduceCooldown(SILVERED_CD, cd.next - 60 * 20 - currentFrame());
    applyTeam(SILVERED_DREAM, 1);
  },
});

const CRADLE_LULLABY: Buff = new Buff({
  name: "Lily: Cradle Lullaby", duration: 60 * 25,
  updateGlobal: () => {
    if (!casting(Cast.Intro)) return;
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
const FairytalesFinale = lilyAction("Heavy - Fairytale's Finale", { ...FINALE, input: Input.BasicHold,
  after: [WovenFairytaleBase, WovenFairytaleS3], minForte2: 300,
  animFrames: 98, blocks: { swap: 46 }, animPriority: { 0: 6, 37: 5, 97: 2 }, castPriority: 6,
  bullets: [{ hitFrame: 46, ...FINALE_HIT }] });
const PhantasmsEnd = lilyAction("Heavy - Phantasm's End", { ...FINALE, input: Input.BasicHold, inputPriority: 1,
  after: [...PHANTASMS], minForte2: 300, holds: PHANTASM_MODE,
  animFrames: 43, blocks: { swap: 16 }, animPriority: { 0: 3 }, castPriority: 4,
  bullets: [{ hitFrame: 16, ...FINALE_HIT }] });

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
    IntroEternalPhantasm, IntroEternalFairytale, WakeUpPhantasm, WakeUpPhantasm.swapIn(), WakeUpFairytale,
    WakeUpFairytale.swapIn()],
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

const BA12 = new ActionGroup("Basic - Mend and Cleanse 12", [BA1, BA2]);
const BA123 = new ActionGroup("Basic - Mend and Cleanse 123", [BA1, BA2, BA3]);

const SL_ROTATION = new Rotation([
  SWAPIN, BA12, SkillPhantasm, BA1, WovenPhantasm.hit(), PhantasmsEnd,
  FALLACY, FORMRENDER, SPACETREK_EXPLORER, Liberation.insta(), Outro,

  IntroEternalPhantasm, BA3, SkillFairytale, WovenFairytale.hit(), FairytalesFinale,
  FALLACY, FORMRENDER, SPACETREK_EXPLORER, Liberation.insta(), Outro,

  IntroEternalFairytale, BA3, SkillPhantasm, WovenPhantasm.hit(), PhantasmsEnd,
  FALLACY, FORMRENDER, SPACETREK_EXPLORER, Liberation.insta(), Outro,

  // unenhanced intro, untested
  IntroBase, BA3, BA4, SkillPhantasm, WovenPhantasm.hit(), PhantasmsEnd,
  FALLACY, FORMRENDER, SPACETREK_EXPLORER, Liberation.insta(), Outro,

  // swapped back in during Slumberland (no Outro handed her the field): Wake Up, then the opener's string, untested
  SWAPIN, WakeUpPhantasm, BA12, SkillFairytale, BA1, WovenFairytale.hit(), FairytalesFinale,
  FALLACY, FORMRENDER, SPACETREK_EXPLORER, Liberation.insta(), Outro,

  SWAPIN, WakeUpFairytale, BA12, SkillPhantasm, BA1, WovenPhantasm.hit(), PhantasmsEnd,
  FALLACY, FORMRENDER, SPACETREK_EXPLORER, Liberation.insta(), Outro,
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
  rotation: SL_ROTATION,
  sequences: SL_SEQUENCES,
});
