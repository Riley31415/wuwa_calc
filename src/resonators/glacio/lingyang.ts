import { Rarity, Input, Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, Position, BuffTarget, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { runningAction, currentHit, casting, onAction, previousPress, chainAs, queue, applyCurrent, isHeld, revokeCurrent, addGain, forte1, setForte1, addStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { DODGE, Action, ActionGroup } from "../../engine/def/action.js";
import { tuneBreak } from "../../engine/def/tunebreak.js";
import { ABYSS_SURGES, NEW_STD_GAUNTLET } from "../../weapons/standard.js";
import { LAMPYLUMEN_MYRIAD_MAINSLOT, FREEZING_FROST_5PC, LAMPYLUMEN_MYRIAD_1, MECH_ABOMINATION_MAINSLOT, LINGERING_TUNES_5PC, MECH_ABOMINATION, LAMPYLUMEN_MYRIAD_3, LAMPYLUMEN_MYRIAD_2 } from "../../echoes/jinzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { BLAZING_JUSTICE } from "../../weapons/gauntlet.js";
import { FROSTY_RESOLVE_5PC, SENTRY_CONSTRUCT, SENTRY_CONSTRUCT_MAINSLOT } from "../../echoes/rinascita.js";
import { timedAs } from "../timed.js";
import FRAMES from "../../../import/1104.json" with { type: "json" };

const timed = timedAs({ forte1: null });

const LIONS_SPIRIT_DRAIN: Buff = new Buff({
  name: "Lingyang: Lion's Spirit (drain)",
  tick: {
    every: 6,
    fire: () => {
      const n = Math.min(forte1(), isHeld(LIONS_VIGOR) ? 1 : 2);
      if (n > 0) addGain({ forte1: -n, concerto: 35 * n });
      if (forte1() <= 0) revokeCurrent(LIONS_SPIRIT_DRAIN);
    },
  },
});
const STRIDING_LION = new Buff({ name: "Lingyang: Striding Lion", lostWith: LIONS_SPIRIT_DRAIN });
const DILIGENT_WINDOW = new Buff({ name: "Inherent: Diligent Practice (window)", duration: 60 * 3,
  lostWith: STRIDING_LION });
const FURIOUS_READY = new Buff({ name: "Lingyang: Furious Punches Ready" });
const ROARS_READY = new Buff({ name: "Lingyang: Feral Roars Ready" });

const LIONS_VIGOR = new Buff({
  name: "Lingyang: Lion's Vigor",
  duration: 60 * 14,
  stats: [[Stat.DmgBonus, 50, Attribute.Glacio]],
});

function lingyangAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Glacio, scaling: Scaling.Atk, ...def });
}

const startDrain = (): void => {
  if (forte1() > 100) setForte1(100);
  applyCurrent(LIONS_SPIRIT_DRAIN, 1);
};
const furiousReady = (): void => { applyCurrent(FURIOUS_READY, 1); };

const Intro = lingyangAction("Lion Awakens", timed(FRAMES["1104091 AM_SkillQTE"], { cast: Cast.Intro, castForte1: 0,
  bullets: [{ hit: 1, mv: 6627 }, { hit: 2, mv: 6627 }], updateBuffs: () => {
    if (!isHeld(LIONS_SPIRIT_DRAIN)) addGain({ forte1: 40 });
    if (isHeld(LY_S2) && !isHeld(S2_COOLDOWN)) {
      addGain({ energy: 1000 });
      applyCurrent(S2_COOLDOWN, 1);
    }
  }, applyStats: () => { if (isHeld(LY_INHERENT_1)) addStat(Stat.MulMv, 50); }
}));
const Outro = lingyangAction("Frosty Marks", { cast: Cast.Outro, endSkill: 0, type: Type.Outro,
  bullets: [{ hitFrame: 0, mv: 58794 }]
});

const BA1 = lingyangAction("Majestic Fists 1", timed(FRAMES["1104001 AM_AttAck01"],
  { cast: Cast.Basic, castPosition: Position.Grounded }));
const BA2 = lingyangAction("Majestic Fists 2", timed(FRAMES["1104002 AM_AttAck02"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA1] }));
const BA3 = lingyangAction("Majestic Fists 3", timed(FRAMES["1104003 AM_AttAck03"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA2], bullets: [{ hit: 2, updateDebuffs: furiousReady }] }));
const BA4 = lingyangAction("Majestic Fists 4", timed(FRAMES["1104004 AM_AttAck04"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA3], bullets: [{ hit: 6, updateDebuffs: furiousReady }] }));
const BA5 = lingyangAction("Majestic Fists 5", timed(FRAMES["1104005 AM_AttAck05"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA4], bullets: [{ hit: 1, updateDebuffs: furiousReady }] }));
const FeralRoars = lingyangAction("Feral Roars", timed(FRAMES["1104000 AM_AttAck05_Pro"],
  { cast: Cast.Basic, inputPriority: 2, after: [BA4], holds: ROARS_READY, updateBuffs: () => revokeCurrent(ROARS_READY),
  bullets: [{ hit: 2, updateDebuffs: furiousReady }] }));

const HA = lingyangAction("Majestic Fists", timed(FRAMES["1104011 AM_AttAck11"], { cast: Cast.Heavy }));
const MA = lingyangAction("Majestic Fists Plunge", timed(FRAMES["1104015 AM_AirAttack_End midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, endPosition: Position.Grounded }));
const DC = lingyangAction("Majestic Fists", timed(FRAMES["1104080 AM_LimitAtt"], { cast: Cast.DodgeCounter }));

const AncientArts = lingyangAction("Ancient Arts", timed(FRAMES["1104040 AM_Skill01"],
  { cast: Cast.Skill, updateBuffs: () => chainAs(previousPress()) }));
const FuriousPunches = lingyangAction("Furious Punches", timed(FRAMES["1104045 AM_Skill01_Spec2"],
    { cast: Cast.Skill, inputPriority: 1, holds: FURIOUS_READY, updateBuffs: () => {
    const prev = previousPress();
    chainAs((prev?.formOf ?? prev) === FeralRoars ? BA2 : prev);
    revokeCurrent(FURIOUS_READY);
    applyCurrent(ROARS_READY, 1);
  }, bullets: [{ hit: 1, updateDebuffs: () => {
      if (!isHeld(LIONS_SPIRIT_DRAIN)) addGain({ forte1: 20 });
    } }] }));

const Liberation = lingyangAction("Strive: Lion's Vigor", timed(FRAMES["1104060 AM_Burst01"], { cast: Cast.Liberation,
    updateBuffs: () => {
    if (!isHeld(LIONS_SPIRIT_DRAIN)) addGain({ forte1: 60 });
    applyCurrent(LIONS_VIGOR, 1);
    if (isHeld(LY_S5)) queue(LiberationS5, 150);
  } }));
const LiberationS5 = lingyangAction("Liberation - Strive: Lion's Vigor (S5)", { node: Node.Liberation,
  type: Type.Liberation, bullets: [{ hitFrame: 0, mv: 20000, offtune: 42000 }] });

const PoleHop = lingyangAction("Pole Hop", { cast: Cast.Basic, input: Input.None, endSkill: 0, type: null,
  node: Node.Forte, updateBuffs: () => { if (isHeld(LY_INHERENT_2)) applyCurrent(DILIGENT_WINDOW, 1); } });
// a direction held hops him to the next pole, whatever the priority, unless a press cut the move before
const hopAt = (hitFrame: number) => ({ hitFrame, element: null, type: null, updateDebuffs: () => queue(PoleHop) });

const ENTRY = [{ hit: 1, updateDebuffs: startDrain }, hopAt(57)];
// opens no DILIGENT_WINDOW: wuwalab says it does, and is wrong
const GloriousPlunge = lingyangAction("Glorious Plunge", timed(FRAMES["1104010 AM_AttAck10"], { cast: Cast.Heavy,
  inputPriority: 1, minForte1: 100, endPosition: Position.Midair, node: Node.Forte, bullets: ENTRY, updateBuffs: () => {
    applyCurrent(STRIDING_LION, 1);
    // if (isHeld(LY_INHERENT_2)) applyCurrent(DILIGENT_WINDOW, 1); // wuwalab is wrong, it shouldnt open the window
  }
}));
const StridingLionEntry = lingyangAction("Striding Lion", timed(FRAMES["1104007 AM_AttAck09"], { cast: Cast.Basic,
  inputPriority: 2, after: [Intro, Liberation], minForte1: 100, endPosition: Position.Midair, node: Node.Forte,
  type: Type.Heavy, bullets: ENTRY, updateBuffs: () => applyCurrent(STRIDING_LION, 1) }));

const FMA1 = lingyangAction("Feral Gyrate 1", timed(FRAMES["1104021 AM_AirAttack01"],
    { cast: Cast.Basic, inputPriority: 2, castPosition: Position.Midair, minForte1: 10, holds: STRIDING_LION,
    node: Node.Forte, updateBuffs: () => {
  if (isHeld(LY_INHERENT_2)) applyCurrent(DILIGENT_WINDOW, 1);
} }));
const FMA2 = lingyangAction("Feral Gyrate 2", timed(FRAMES["1104022 AM_AirAttack02"],
    { cast: Cast.Basic, inputPriority: 3, after: [FMA1], castPosition: Position.Midair, minForte1: 10,
    holds: STRIDING_LION, node: Node.Forte, updateBuffs: () => {
  if (isHeld(LY_INHERENT_2)) applyCurrent(DILIGENT_WINDOW, 1);
} }));
const StormyKicks = lingyangAction("Stormy Kicks", timed(FRAMES["1104026 AM_AirAttack03"],
  { cast: Cast.Basic, inputPriority: 1, castPosition: Position.Midair, holds: STRIDING_LION, maxForte1: 9,
  node: Node.Forte, updateBuffs: () => revokeCurrent(STRIDING_LION) }));
const Dismount = lingyangAction("Dismount", { cast: Cast.Jump, holds: STRIDING_LION, endPosition: Position.Grounded,
  endSkill: 20, animPriority: { 0: 9 }, castPriority: 8, node: Node.Forte,
  updateBuffs: () => revokeCurrent(STRIDING_LION)
});
const TailStrike = lingyangAction("Tail Strike", timed(FRAMES["1104016 AM_AirAttck_End_Pro"],
  { cast: Cast.Basic, inputPriority: 1, after: [HA, StormyKicks], endPosition: Position.Grounded, node: Node.Forte,
  updateBuffs: () => revokeCurrent(STRIDING_LION) }));

const ROAMER_HIT = { mv: 8288, energy: 166, concerto: 166, offtune: 2680 };
const roamerCast = (): void => {
  let p = previousPress();
  for (let n = 0; n < 2; n++) {
    while (p && p.formOf) p = p.formOf;
    if (p instanceof ActionGroup) p = p.actions[p.actions.length - 1]!;
  }
  if (p === FMA1) chainAs(FMA1);
  revokeCurrent(DILIGENT_WINDOW);
};
const s6Grant = (): void => { if (isHeld(LY_S6)) applyCurrent(DEMONS_TREMBLE, 1); };
const MountainRoamer = new Action("Mountain Roamer Resolver",
  { cast: Cast.Skill, resolve: () => (isHeld(DILIGENT_WINDOW) ? RoamerDiligent : Roamer) });

const LY_INHERENT_1 = new Inherent({ name: "Inherent: Lion's Pride" });
const LY_INHERENT_2 = new Inherent({ name: "Inherent: Diligent Practice" });

const LY_S1 = new Sequence({ name: "Lingyang S1: Lion of Light, Blessings Abound" });

const S2_COOLDOWN = new Buff({ name: "Lingyang S2: cooldown", duration: 60 * 20 });
const LY_S2 = new Sequence({ name: "Lingyang S2: Dominant and Fierce, Power Unbound" });

const LY_S3 = new Sequence({
  name: "Lingyang S3: Jaw-Dropping Feats, Loud and Wide",
  applyStats: () => {
    if (!isHeld(LIONS_VIGOR)) return;
    addStat(Stat.DmgBonus, 20, Type.Basic);
    addStat(Stat.DmgBonus, 10, Type.Skill);
  },
});

const IMMORTALS_BOW = new Buff({
  name: "Lingyang S4: Immortals Bow, in Reverence Flawed",
  duration: 60 * 30,
  stats: [[Stat.DmgBonus, 20, Attribute.Glacio]],
});
const LY_S4 = new Sequence({
  name: "Lingyang S4: Immortals Bow, in Reverence Flawed",
  grants: [{ on: onAction(Outro), buff: IMMORTALS_BOW, to: BuffTarget.Team }],
});

const LY_S5 = new Sequence({ name: "Lingyang S5: Seven Stars Shine, Stepped upon High" });

const DEMONS_TREMBLE: Buff = new Buff({
  name: "Lingyang S6: Demons Tremble, Divine Power Nigh",
  duration: 60 * 3,
  applyStats: () => {
    const spent = runningAction(FMA1) ? 53 : runningAction(FMA2) ? 48 : runningAction(StormyKicks) ? 90 : Infinity;
    if (currentHit().hitFrame < spent) addStat(Stat.DmgBonus, 100, Type.Basic);
  },
  afterAction: () => { if (casting(Cast.Basic) && !runningAction(PoleHop)) revokeCurrent(DEMONS_TREMBLE); },
});
const LY_S6 = new Sequence({ name: "Lingyang S6: Demons Tremble, Divine Power Nigh" });
const Roamer = lingyangAction("Mountain Roamer", timed(FRAMES["1104033 AM_AirSkill05"],
  { cast: Cast.Skill, inputPriority: 1, castPosition: Position.Midair, minForte1: 10, holds: STRIDING_LION,
  node: Node.Forte, updateBuffs: roamerCast,
  bullets: [{ hit: 1, ...ROAMER_HIT, updateDebuffs: s6Grant }, { hit: 2, ...ROAMER_HIT }, hopAt(56)] }));
const RoamerDiligent = lingyangAction("Mountain Roamer (Diligent Practice)",
  timed(FRAMES["1104033 AM_AirSkill05 被动充能激活"], { cast: Cast.Skill, inputPriority: 2, castPosition: Position.Midair,
  minForte1: 10, holds: DILIGENT_WINDOW, node: Node.Forte, updateBuffs: roamerCast,
  bullets: [{ hit: 1, ...ROAMER_HIT, updateDebuffs: s6Grant }, { hit: 3, ...ROAMER_HIT }, hopAt(56)] }));

const LY_TB_BASE = tuneBreak(94, 94, [0, 94], [0, 70], [[72, 160000]]);
const LY_TUNE_BREAK = LY_TB_BASE.variant(LY_TB_BASE.label, { updateBuffs: () => revokeCurrent(STRIDING_LION) });
LY_TUNE_BREAK.formOf = LY_TB_BASE.formOf;

const LINGYANG_TALENTS = new Talent({
  name: "Lingyang: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.DmgBonus, 12, Attribute.Glacio]],
});

const LINGYANG_RESONATOR = new Resonator({
  id: 1104,
  body: Body.MaleS,
  release: 1.0,
  name: "Lingyang",
  talent: LINGYANG_TALENTS,
  inherent1: LY_INHERENT_1,
  inherent2: LY_INHERENT_2,
  element: Attribute.Glacio,
  weapon: WeaponType.Gauntlets,
  color: "#a89a8e",
  actions: [Intro, Outro, BA1, BA1.swapIn(), BA2, BA3, BA4, BA5, FeralRoars, HA, MA, MA.swapIn(), DC, AncientArts,
    FuriousPunches, Liberation, GloriousPlunge, StridingLionEntry, FMA1, FMA2, StormyKicks,
    Dismount, TailStrike, Roamer, RoamerDiligent, LY_TUNE_BREAK],
  maxEnergy: 12500,
  maxForte1: 100,
  tier: Rarity.FreeS0,

  stats: [[Stat.BaseHp, 10387.5], [Stat.BaseAtk, 437.5], [Stat.BaseDef, 1209.9978]],
});

const FMA12 = new ActionGroup([FMA1, FMA2]);

const LY_ROTATION_BASIC = new Rotation([
  Intro, MECH_ABOMINATION, SENTRY_CONSTRUCT.commit(0, DODGE), LAMPYLUMEN_MYRIAD_1, LAMPYLUMEN_MYRIAD_2,
    LAMPYLUMEN_MYRIAD_3.commit(0, DODGE),
  Liberation, StridingLionEntry,
  MountainRoamer, MountainRoamer, MountainRoamer, MountainRoamer,
  MountainRoamer, MountainRoamer, MountainRoamer, MountainRoamer,
  //FMA2.instant(), MountainRoamer, // best is 9 skill in practice?
  StormyKicks.insta(),
  Outro,
]);

// need to check better s6 rot

export const LINGYANG = new Loadout({
  id: 11041,
  resonator: LINGYANG_RESONATOR,
  weapons: [BLAZING_JUSTICE, NEW_STD_GAUNTLET, ABYSS_SURGES],
  echoes: new Echoes({
    sets: [
      new EchoLoadout(LAMPYLUMEN_MYRIAD_MAINSLOT, FREEZING_FROST_5PC),
      new EchoLoadout(SENTRY_CONSTRUCT_MAINSLOT, FROSTY_RESOLVE_5PC),
      new EchoLoadout(MECH_ABOMINATION_MAINSLOT, LINGERING_TUNES_5PC),
    ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.Glacio3, Mainstat.ATK3, 
      Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Basic, Substat.Skill,
      Substat.FlatAtk),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Basic, Substat.Skill,
      Substat.FlatAtk, Substat.Liberation),
  }),
  rotation: { 0: LY_ROTATION_BASIC },
  sequences: [LY_S1, LY_S2, LY_S3, LY_S4, LY_S5, LY_S6],
});
