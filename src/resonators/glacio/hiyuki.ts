import { Stat, Attribute, WeaponType, Type, Subtype, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Debuff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { applied, appliedByMe, appliedByMember, onAction, runningAction, currentTeam, isActive, currentMember, runningAnyOf, runningBullet, chainAs, previousPress, queue, queueOn, queueQTE, applyCurrent, applyEnemy, applyTeam, removeStack, consume, revokeEnemy, revokeCurrent, revokeTeam, stacksOf, stacksOfEnemy, isHeld, addGain, forte2, addStatAs, addStat, frozenStacks } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { DODGE, JUMP, ActionGroup, Action, Cooldown } from "../../engine/def/action.js";
import { SWAPIN_OPENER, SWAPIN } from "../../engine/def/markers.js";
import { DODGE_GRANTS, DODGE_LACKS } from "../../engine/def/dodge.js";
import { ActionField } from "../../engine/def/field.js";
import { TUNE_BREAK } from "../../engine/def/tunebreak.js";
import { GLACIO_CHAFE, GLACIO_CHAFE_ACTIONS, HAVOC_BANE, HEALS, OWN_CHAFE_RUNGS, inflictedBy } from "../../engine/def/status.js";
import { FROSTBURN } from "../../weapons/sword.js";
import { EMERALD_OF_GENESIS } from "../../weapons/standard.js";
import { FEATHER_EDGE } from "../../weapons/battlepass.js";
import { QUIET_SNOWFALL_5PC, VOIDBORNE_CONSTRUCT_MAINSLOT, VOIDBORNE_CONSTRUCT } from "../../echoes/lahairoi.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { timed } from "../timed.js";
import FRAMES from "../../../import/1108.json" with { type: "json" };

const GLACIO_BITE_FIELD = new ActionField("Hiyuki: Glacio Bite");
const FINE_SNOW = new ActionField("Hiyuki: Fine Snow");
const BITE_RUNGS: (Action | null)[] = GLACIO_CHAFE_ACTIONS.map((a) => a?.variant(a.label,
  { field: GLACIO_BITE_FIELD }) ?? null);
const GLACIO_BITE_WINDOW = new Buff({ field: GLACIO_BITE_FIELD });
const FINE_SNOW_WINDOW = new Buff({ field: FINE_SNOW });

const GLACIO_BITE = new Debuff({ name: "Glacio Bite", maxStacks: 10 });

function hiyukiAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Glacio, scaling: Scaling.Atk, ...def });
}

const CHAFE = { updateDebuffs: () => applyEnemy(GLACIO_CHAFE, 1) };
const FROSTBIND = {
  updateDebuffs: () => { if (stacksOfEnemy(GLACIO_BITE) >= 10) consume(GLACIO_BITE, 10); },
};

const PRESENT_SELF = new Buff({ name: "Hiyuki: Present Self" });
const FORECLAIMED_SELF = new Buff({ name: "Hiyuki: Foreclaimed Self" });
const INWARD_VISION_READY = new Buff({ name: "Hiyuki: Inward Vision Ready", lostWith: PRESENT_SELF });
const IAI_STANCE: Buff = new Buff({
  name: "Hiyuki: Iai Stance",
  lostOnSwap: true, lostWith: FORECLAIMED_SELF,
  afterAction: () => {
    if (runningAction(Iai) && forte2() < 100) revokeCurrent(IAI_STANCE);
  },
});

const IAI_PLAYING: Buff = new Buff({
  afterAction: () => {
    if (runningAction(Iai)) revokeCurrent(IAI_PLAYING);
  },
});

const BA1 = hiyukiAction("Present Self 1", timed(FRAMES["1108001 AM_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded, holds: PRESENT_SELF, lacks: FORECLAIMED_SELF }));
const BA2 = hiyukiAction("Present Self 2", timed(FRAMES["1108002 AM_Attack02"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA1], holds: PRESENT_SELF }));
const MA = hiyukiAction("Present Self Plunge", timed(FRAMES["1108006 AM_AirAttack_End_Common"],
  { cast: Cast.Basic, castPosition: Position.Midair, holds: PRESENT_SELF, lacks: FORECLAIMED_SELF,
  endPosition: Position.Grounded }));
const DC = hiyukiAction("Present Self 2", timed(FRAMES["1108007 AM_Attack02_LimitDodge"], { cast: Cast.DodgeCounter,
  holds: PRESENT_SELF }));
const FrostSplinter = hiyukiAction("Frost Splinter: Present Self", timed(FRAMES["1108005 AM_Attack04Pro"],
    { cast: Cast.Heavy, minForte1: 300, holds: PRESENT_SELF, type: Type.Liberation, castForte1: -300,
    bullets: [{ hit: 3, updateDebuffs: () => {
        CHAFE.updateDebuffs();
        applyCurrent(INWARD_VISION_READY, 1);
      } }] }));

const UBA1 = hiyukiAction("Foreclaimed Self 1", timed(FRAMES["1108101 AM_AttackBurst01"],
    { cast: Cast.Basic, castPosition: Position.Grounded, holds: FORECLAIMED_SELF, lacks: IAI_STANCE,
    type: Type.Liberation, bullets: [{ hit: 1, updateDebuffs: () => {
  if (isHeld(SPRINGLESS_1)) applyEnemy(GLACIO_CHAFE, 1);
} }] }));
const FDC = hiyukiAction("Foreclaimed Self 2", timed(FRAMES["1108109 AM_AttackBurst02_LimitDodge"],
  { cast: Cast.DodgeCounter, holds: FORECLAIMED_SELF, type: Type.Liberation }));
const UMA1 = hiyukiAction("Foreclaimed Self 1", timed(FRAMES["1108141 AM_AirAttack_Burst01"],
  { cast: Cast.Basic, castPosition: Position.Midair, holds: FORECLAIMED_SELF, lacks: IAI_STANCE,
  type: Type.Liberation }));
const UMA2 = hiyukiAction("Foreclaimed Self 2", timed(FRAMES["1108142 AM_AirAttack_Burst02"],
  { cast: Cast.Basic, inputPriority: 1, after: [UMA1], castPosition: Position.Midair, holds: FORECLAIMED_SELF,
  type: Type.Liberation, bullets: [{ hit: 4, ...CHAFE }] }));
const UMA3 = hiyukiAction("Foreclaimed Self 3", timed(FRAMES["1108143 AM_AirAttack_End midair"],
  { cast: Cast.Basic, inputPriority: 1, after: [UMA2], castPosition: Position.Midair, holds: FORECLAIMED_SELF,
  endPosition: Position.Grounded, type: Type.Liberation, bullets: [{ hit: 1, ...CHAFE }] }));
const UMA3Hold = UMA3.onInput(Input.BasicHold, { inputPriority: 2, castPosition: Position.Midair,
  holds: FORECLAIMED_SELF });
const UHA = hiyukiAction("Foreclaimed Self", timed(FRAMES["1108106 AM_AttackBurst06_End"],
  { cast: Cast.Heavy, holds: FORECLAIMED_SELF, type: Type.Liberation }));
const FHA = hiyukiAction("Bitterfrost: Foreclaimed Self", timed(FRAMES["1108107 AM_AttackBurst06Pro"],
  { cast: Cast.Heavy, endPosition: Position.Grounded, inputPriority: 1, minForte3: 3, holds: FORECLAIMED_SELF,
  type: Type.Liberation, castForte3: -3, updateBuffs: () => applyCurrent(SNOWFORGED_BLADE, 1),
  bullets: [{ hit: 9, ...CHAFE }] }));

const Skill = hiyukiAction("Frostblight: Present Self", timed(FRAMES["1108011 AM_Skill01"],
  { cast: Cast.Skill, holds: PRESENT_SELF, cooldown: 60 * 20, updateBuffs: () => applyCurrent(FROSTBLIGHT_ENHANCED,
  1) }));
const USKILL_CD = new Cooldown({ frames: 60 * 12, charges: 2 });
const USkill1 = hiyukiAction("Frostblight: Jade Cleave", timed(FRAMES["1108111 AM_SkillBurst01"],
  { cast: Cast.Skill, castPosition: Position.Grounded, holds: FORECLAIMED_SELF, cooldown: USKILL_CD }));
const USkill2 = hiyukiAction("Frostblight: Petalfall", timed([FRAMES["1108112 AM_SkillBurst02_Start"],
  FRAMES["1108112 AM_SkillBurst02_End"]], { cast: Cast.Skill, castPosition: Position.Midair,
  endPosition: Position.Grounded, holds: FORECLAIMED_SELF, cooldown: USKILL_CD }));

const Lib1 = hiyukiAction("Foreclaiming: Inward Vision", timed(FRAMES["1108031 AM_Burst01"], { cast: Cast.Liberation,
    holds: INWARD_VISION_READY, cooldown: 60 * 25, castForte2: 50, resetForte2: true, updateBuffs: () => {
    applyCurrent(FROSTHARDEN_IAI, 3);
    revokeCurrent(PRESENT_SELF);
    applyCurrent(FORECLAIMED_SELF, 1);
  }, resetForte3: true, bullets: [{ hit: 1, updateDebuffs: () => {
        applyEnemy(GLACIO_CHAFE, 4);
        FROSTBIND.updateDebuffs();
      } }] }));
const LIB2_CD = new Cooldown({ frames: 60 * 25 });
const Lib2Tap = hiyukiAction("Foreclaiming: Blade Liberation", timed(FRAMES["1108131 AM_Burst02"],
    { cast: Cast.Liberation, holds: FORECLAIMED_SELF, cooldown: LIB2_CD, bullets: [{ hitFrame: 216, mv: 19881 },
    { hitFrame: 270, mv: 79524 }], resetForte1: true, resetForte2: true, resetForte3: true, updateBuffs: () => {
  revokeCurrent(FORECLAIMED_SELF);
  applyCurrent(PRESENT_SELF, 1);
} }));
const Lib2Hold = hiyukiAction("Foreclaiming: Blade Liberation", timed(FRAMES["1108131 AM_Burst02"],
    { cast: Cast.Liberation, input: Input.LiberationHold, holds: FORECLAIMED_SELF, cooldown: LIB2_CD,
    bullets: [{ hitFrame: 216, mv: 19881 }, { hitFrame: 270, mv: 79524 }], resetForte1: true, resetForte2: true,
    resetForte3: true, updateBuffs: () => {
  revokeCurrent(FORECLAIMED_SELF);
  applyCurrent(PRESENT_SELF, 1);
} }));

const FROSTEDGE = {
  updateBuffs: () => {
    revokeTeam(SNOWLIGHT_BLESSING);
    applyCurrent(GLACIO_BITE_WINDOW, 1);
    applyCurrent(FINE_SNOW_WINDOW, 1);
  },
};
const Intro = hiyukiAction("Frostedge: Present Self", timed(FRAMES["1108201 AM_SkillQte"], { lacks: FORECLAIMED_SELF,
  cast: Cast.Intro, type: Type.Liberation, ...FROSTEDGE, bullets: [{ hit: 1, ...CHAFE }] }));
const BA3 = hiyukiAction("Present Self 3", timed(FRAMES["1108003 AM_Attack03"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA2, DC, Skill,
  Intro, TUNE_BREAK], holds: PRESENT_SELF, bullets: [{ hit: 6, ...CHAFE }] }));
const UIntro = hiyukiAction("Frostedge: Foreclaimed Self", timed(FRAMES["1108201 AM_SkillQte"],
  { holds: FORECLAIMED_SELF, cast: Cast.Intro, type: Type.Liberation, ...FROSTEDGE, castForte1: 0,
  bullets: [{ hit: 1, ...CHAFE }] }));
const UBA2 = hiyukiAction("Foreclaimed Self 2", timed(FRAMES["1108102 AM_AttackBurst02"],
    { cast: Cast.Basic, inputPriority: 1, after: [UBA1, UHA, UIntro], holds: FORECLAIMED_SELF, type: Type.Liberation,
    bullets: [{ hit: 1, updateDebuffs: () => {
      if (isHeld(SPRINGLESS_2)) applyEnemy(GLACIO_CHAFE, 1);
    } }] }));
const UBA3 = hiyukiAction("Foreclaimed Self 3", timed(FRAMES["1108103 AM_AttackBurst03"],
  { cast: Cast.Basic, inputPriority: 1, after: [UBA2, FDC, TUNE_BREAK], holds: FORECLAIMED_SELF, type: Type.Liberation,
  bullets: [{ hit: 5, ...CHAFE }] }));
const FBA4 = hiyukiAction("Foreclaimed Self 4", timed(FRAMES["1108104 AM_AttackBurst04"],
  { cast: Cast.Basic, inputPriority: 1, after: [UBA3], holds: FORECLAIMED_SELF, type: Type.Liberation,
  bullets: [{ hit: 5, ...CHAFE }] }));
const FBA5 = hiyukiAction("Foreclaimed Self 5", timed(FRAMES["1108105 AM_AttackBurst05"],
  { cast: Cast.Basic, inputPriority: 1, after: [FBA4], holds: FORECLAIMED_SELF, type: Type.Liberation,
  bullets: [{ hit: 1, ...CHAFE }] }));
const Outro = hiyukiAction("Snowlight Blessing", { cast: Cast.Outro, totalFrames: 0,
  updateBuffs: () => queueQTE(SNOWLIGHT_BLESSING, true)
});

const FineSnowBite = new Action("Glacio Bite - Fine Snow", {
  element: Attribute.Glacio, type: Type.Status, subtype: Subtype.GlacioChafe, scaling: Scaling.Dot,
  bullets: [{ hitFrame: 0, mv: 10200 }], field: FINE_SNOW,
});

const FROSTHARDEN_IAI = new Buff({ name: "Hiyuki: Frostharden Iai", maxStacks: 3 ,
  updateBuffs: () => {
    if (runningAction(Iai)) addGain({ forte3: 1 });
  },
  afterAction: () => { if (runningAction(Iai)) removeStack(FROSTHARDEN_IAI, 1); },
});

const SNOWFORGED_BLADE = new Buff({ name: "Hiyuki: Snowforged Blade", maxStacks: 3 ,
  applyStats: () => {
    if (runningBullet(Lib2Hold, -1) || (runningBullet(Lib2Tap, -1) && frozenStacks() >= 3))
      addStat(Stat.AddMv, 79524 * frozenStacks());
  },
  afterAction: () => {
    if (runningAction(Lib2Hold) || (runningAction(Lib2Tap) && stacksOf(SNOWFORGED_BLADE) >= 3))
      revokeCurrent(SNOWFORGED_BLADE);
  },
});

const FROSTBLIGHT_ENHANCED = new Buff({
  name: "Hiyuki: Frostblight (Stage 3)",
  lostOnSwap: true,
  updateBuffs: () => {
    if (runningAction(BA3)) addGain({ forte1: 100 });
  },
  afterAction: () => { if (runningAction(BA3)) revokeCurrent(FROSTBLIGHT_ENHANCED); },
});

// The stacks are a bit set, not a count: 1, 2, 4 for each team slot that has paid, 8 for S3's free
// one. The tier is how many bits are set, capped at 3.
const snowRust = (slots = frozenStacks()): number => {
  return Math.min(3, (slots & 1) + ((slots >> 1) & 1) + ((slots >> 2) & 1) + ((slots >> 3) & 1));
};

const SNOW_RUST = new Buff({
  name: "Hiyuki: Snow Rust", maxStacks: 1 + 2 + 4 + 8,
  display: () => `Hiyuki: Snow Rust x${snowRust()}`,
  hitGlobal: () => {
    if (currentTeam().slot !== currentMember() || snowRust() < 2) return;
    for (let i = isHeld(HY_S6) ? applied(GLACIO_CHAFE) : appliedByMe(GLACIO_CHAFE); i > 0; i--) queue(FineSnowBite);
  },
  applyStats: () => {
    addStat(Stat.CritDmg, 40);
    if (isHeld(HY_S6) && snowRust() >= 2) addStatAs(HY_S6, Stat.CritDmg, 40);
    if (isHeld(HY_S3) && runningAction(FineSnowBite)) addStatAs(HY_S3, Stat.MulMv, 488);
    if (!isActive()) return;
    addStat(Stat.Amp, snowRust() >= 3 ? 60 : 30, Subtype.GlacioChafe);
  },
});
const SNOWLIGHT_BLESSING = new Buff({
  name: "Hiyuki: Outro",
  duration: 60 * 20,
  applyStats: () => {
    if (currentTeam().slot.resonator === HIYUKI_RESONATOR || stacksOfEnemy(GLACIO_BITE) === 0) return;
    addStat(Stat.Amp, 20, Attribute.Glacio);
  },
});

const HY_INHERENT_1 = new Inherent({
  name: "Inherent: Fine Snow",
  hitGlobal: () => {
    currentTeam().slots.forEach((m, i) => {
      if (!inflictedBy(GLACIO_CHAFE, m) && !inflictedBy(HAVOC_BANE, m)) return;
      const slot = 1 << i;
      if ((stacksOf(SNOW_RUST) & slot) === 0) applyCurrent(SNOW_RUST, slot);
    });
    if (isHeld(HY_S6) && snowRust(stacksOf(SNOW_RUST)) >= 3) applyEnemy(HY_S6_BITE, 1);
  },
});

const HY_S6_BITE = new Debuff({ name: "Hiyuki S6: Into a Night Without End (Glacio Bite)",
  stats: [[Stat.UniqueAmp1, 25, Subtype.GlacioChafe]] });

const HY_INHERENT_2 = new Inherent({
  name: "Inherent: Ephemeral Realm",
  combatStart: () => applyCurrent(SNOWFORGED_BLADE, 1),
});

const HIYUKI_TALENTS = new Talent({
  name: "Hiyuki: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.CritRate, 8]],
});

const converted = [0, 0, 0];
// Catches Chafe laid in `afterAction` (Suisui's Plume Steps), after the resonator's `hitGlobal`
// has converted. An enemy Debuff so it runs last in that phase.
const LATE_BITE = new Debuff({
  afterAction: () => {
    const late = stacksOfEnemy(GLACIO_CHAFE);
    if (late === 0) return;
    revokeEnemy(GLACIO_CHAFE);
    applyEnemy(GLACIO_BITE, late);
    const team = currentTeam();
    const cap = team.enemyMax(GLACIO_CHAFE);
    const hers = team.slots[team.onField]!.resonator === HIYUKI_RESONATOR;
    if (hers) {
      for (let i = 0; i < late; i++) queueOn(HIYUKI_RESONATOR, BITE_RUNGS[cap]!);
      // read by name: `frozenStacks()` here is this Debuff's own count
      if (snowRust(stacksOf(SNOW_RUST)) >= 2) for (let i = 0; i < late; i++) queueOn(HIYUKI_RESONATOR, FineSnowBite);
      return;
    }
    const rung = GLACIO_CHAFE_ACTIONS[cap]!;
    let rest = late;
    for (const s of team.slots) {
      const n = Math.min(rest, appliedByMember(GLACIO_CHAFE, s) - converted[s.index]!);
      for (let i = 0; i < n; i++) queueOn(s.resonator!, rung);
      rest -= Math.max(0, n);
    }
    for (let i = 0; i < rest; i++) queueOn(team.slot.resonator!, rung);
  },
});

const FORECLAIMED_HITS = new Set<Action>([UBA1, UBA2, UBA3, FBA4, FBA5, UHA, UMA1, UMA2, UMA3, FDC]);
const SPRINGLESS_1 = new Buff({
  name: "Hiyuki S1: Springless (Stage 1)",
  afterAction: () => { if (runningAction(UBA1)) revokeCurrent(SPRINGLESS_1); },
});
const SPRINGLESS_2 = new Buff({
  name: "Hiyuki S1: Springless (Stage 2)",
  afterAction: () => { if (runningAction(UBA2)) revokeCurrent(SPRINGLESS_2); },
});
const HY_S1 = new Sequence({
  name: "Hiyuki S1: Springless",
  applyStats: () => { if (runningAnyOf(FORECLAIMED_HITS)) addStat(Stat.MulMv, 120); },
  grants: [{ on: onAction(Lib1), buff: SPRINGLESS_1 }, { on: onAction(Lib1), buff: SPRINGLESS_2 }],
});

const FROSTHEART_SURGE = new Buff({
  name: "Hiyuki S2: To Burn Cold in Silence", maxStacks: 2,
  updateBuffs: () => {
    if (runningAction(USkill1) || runningAction(USkill2)) addGain({ forte2: 50 });
  },
  afterAction: () => { if (runningAction(USkill1) || runningAction(USkill2)) removeStack(FROSTHEART_SURGE, 1); },
});
const HY_S2 = new Sequence({
  name: "Hiyuki S2: To Burn Cold in Silence",
  combatStart: () => { applyCurrent(SNOWFORGED_BLADE, 3); applyCurrent(FROSTHEART_SURGE, 2); },
  applyStats: () => { if (runningAction(Iai)) addStat(Stat.MulMv, 125); },
});

const HY_S3 = new Sequence({
  name: "Hiyuki S3: No Self, No Bound",
  combatStart: () => applyCurrent(SNOW_RUST, 8),
  applyStats: () => { if (runningAction(FrostSplinter) || runningAction(FHA)) addStat(Stat.MulMv, 160); },
});

const LIKE_REEDS_ON_TIDES = new Buff({ name: "Hiyuki S4: Like Reeds on Tides", duration: 60 * 30,
  stats: [[Stat.DmgBonus, 20]] });
const HY_S4 = new Sequence({
  name: "Hiyuki S4: Like Reeds on Tides",
  updateBuffs: () => {
    if (runningAction(Skill) || runningAction(USkill1) || runningAction(USkill2)) {
      applyTeam(LIKE_REEDS_ON_TIDES, 1);
      applyCurrent(HEALS, 1);
    }
  },
});

const HY_S5 = new Sequence({
  name: "Hiyuki S5: Vessel of Thousand Wishes",
  applyStats: () => {
    if (runningAction(Skill) || runningAction(USkill1) || runningAction(USkill2)) addStat(Stat.MulMv, 80);
  },
});

const HY_S6 = new Sequence({
  name: "Hiyuki S6: Into a Night Without End",
  applyStats: () => {
    if (runningAction(Lib1) || runningAction(Lib2Tap) || runningAction(Lib2Hold)) addStat(Stat.CritDmg, 500);
  },
});

const HY_SEQUENCES = [HY_S1, HY_S2, HY_S3, HY_S4, HY_S5, HY_S6];

const Iai = hiyukiAction("Iai", timed(FRAMES["1108122 AM_AttackSp03"], { cast: Cast.Basic, inputPriority: 1,
    minForte2: 100, holds: IAI_STANCE, lacks: IAI_PLAYING, node: Node.Forte, type: Type.Liberation,
    updateBuffs: () => applyCurrent(IAI_PLAYING, 1), bullets: [{ hit: 1, updateDebuffs: () => {
        if (isHeld(FROSTHARDEN_IAI)) applyEnemy(GLACIO_CHAFE, 3);
        FROSTBIND.updateDebuffs();
      } }] }));

const IAI_FLASH = { castStamina: -2000, minForte2: 100, totalFrames: 30, castPriority: 6, animPriority: { 0: 9 },
  after: [UBA1, UBA2, UBA3, FBA4, FBA5, UHA, UMA1, UMA2, UMA3, FDC, USkill1, USkill2, Iai, Intro, UIntro],
  updateBuffs: () => applyCurrent(IAI_STANCE, 1) };
const IaiFlash = hiyukiAction("Iai Stance", { cast: Cast.GroundDodge, castPosition: Position.Grounded, ...IAI_FLASH,
  lacks: DODGE_LACKS, grants: DODGE_GRANTS });
const IaiAirFlash = hiyukiAction("Iai Stance", { cast: Cast.AirDodge, castPosition: Position.Midair, ...IAI_FLASH });
const IaiHold = IaiFlash.onInput(Input.SkillHold, { castPosition: Position.Grounded, after: [USkill1, USkill2],
  minForte2: 100, grants: undefined });
const IaiAirHold = IaiAirFlash.onInput(Input.SkillHold, { castPosition: Position.Midair, after: [USkill1, USkill2],
  minForte2: 100 });
Iai.setAfter([IaiFlash, IaiAirFlash, Iai]);

export const HIYUKI_RESONATOR = new Resonator({
  id: 1108,
  body: Body.FemaleXL,
  release: 3.3,
  name: "Hiyuki",
  stats: [[Stat.BaseHp, 10300], [Stat.BaseAtk, 462.5], [Stat.BaseDef, 1112.2202]],
  talent: HIYUKI_TALENTS,
  inherent1: HY_INHERENT_1,
  inherent2: HY_INHERENT_2,
  element: Attribute.Glacio,
  weapon: WeaponType.Sword,
  color: "#a2d0ff",
  actions: [BA1, BA2, BA2.onInput(Input.SwapIn, timed(FRAMES["1108002 AM_Attack02"], { castPosition: Position.Grounded,
    lacks: FORECLAIMED_SELF })), BA3, MA,
    MA.swapIn(), DC, FrostSplinter, UBA1, UBA2, UBA2.onInput(Input.SwapIn, { castPosition: Position.Grounded,
    holds: FORECLAIMED_SELF }), UBA3, FBA4,
    FBA5, FDC, UMA1, UMA1.swapIn(), UMA2, UMA3, UMA3Hold, UHA, FHA, Skill, USkill1, USkill2, Lib1, Lib2Tap, Lib2Hold,
    Iai, Intro, UIntro, Outro, IaiFlash, IaiAirFlash, IaiHold, IaiAirHold],
  maxEnergy: 12500,
  maxForte1: 300,
  maxForte2: 300,
  maxForte3: 3,
  combatStart: () => {
    applyEnemy(LATE_BITE, 1);
    applyCurrent(PRESENT_SELF, 1);
  },
  updateBuffs: () => {
    const prev = previousPress();
    if (!prev || runningAction(Iai) || runningAction(IaiFlash) || runningAction(IaiAirFlash)) return;
    if (runningAction(UMA1) || runningAction(UMA2) || runningAction(UMA3)) return;
    if (UMA2.follows(currentMember(), prev) || UMA3.follows(currentMember(), prev)) chainAs(prev);
  },

  // `hitGlobal` runs after every infliction and before the stats, so Chafe's own damage never fires.
  // `queueOn` the applier: a plain `queue` would credit every teammate's stack to her.
  hitGlobal: () => {
    for (const s of currentTeam().slots) converted[s.index] = appliedByMember(GLACIO_CHAFE, s);
    const inflicted = applied(GLACIO_CHAFE);
    if (inflicted === 0) return;
    revokeEnemy(GLACIO_CHAFE);
    applyEnemy(GLACIO_BITE, inflicted);
    const cap = currentTeam().enemyMax(GLACIO_CHAFE);
    const hers = currentTeam().slots[currentTeam().onField] === currentMember();
    const applier = currentTeam().slot.resonator!;
    const theirs = currentTeam().slots[currentTeam().onField]?.resonator === applier ? OWN_CHAFE_RUNGS.get(applier)
      : undefined;
    const rung = (hers ? BITE_RUNGS[cap] : (theirs ?? GLACIO_CHAFE_ACTIONS)[cap])!;
    for (let i = 0; i < inflicted; i++) queueOn(applier, rung);
  },

});


const UBA123 = new ActionGroup([UBA1, UBA2, UBA3]);
const UHAUBA23 = new ActionGroup([UHA, UBA2, UBA3], "Foreclaimed Self + Basic 23");
const BA23 = new ActionGroup([BA2, BA3]);

const HY_ECHOES = [
  new EchoLoadout(VOIDBORNE_CONSTRUCT_MAINSLOT, QUIET_SNOWFALL_5PC),
]

const HY_ROTATION = new Rotation([
  SWAPIN_OPENER, BA23.hit(1), Skill, BA3, FrostSplinter, Lib1,
  UHAUBA23, UHAUBA23.commit(0, DODGE), Iai.commit(0, JUMP), USkill2.commit(0, DODGE), Iai.commit(0, JUMP),
  USkill2.commit(0, DODGE), Iai.commit(0, JUMP), UMA3Hold,
  FHA, VOIDBORNE_CONSTRUCT, Lib2Tap, Outro,

  Intro.firstIntro(), BA3, FrostSplinter, Lib1,
  //UHAUBA23, UHAUBA23, UHAUBA23.commit(0, DODGE), Iai.commit(0, JUMP), USkill2.commit(0, DODGE), Iai,
  //Iai.commit(0, JUMP), USkill2.commit(0, DODGE), Iai, // 4 iai
  UHAUBA23, UHAUBA23.commit(0, DODGE), Iai.commit(0, JUMP), USkill2.commit(0, DODGE), Iai.commit(0, JUMP),
  USkill2.commit(0, DODGE), Iai.commit(0, JUMP), UMA3Hold,
  FHA, VOIDBORNE_CONSTRUCT, Lib2Tap, Skill.insta(), Outro,

  SWAPIN, BA23.hit(1), Skill,
  Intro, BA3, FrostSplinter, Lib1,
  //UHAUBA23, UHAUBA23, UHAUBA23.commit(0, DODGE), Iai.commit(0, JUMP), USkill2.commit(0, DODGE), Iai,
  //Iai.commit(0, JUMP), USkill2.commit(0, DODGE), Iai, // 4 iai
  UHAUBA23, UHAUBA23.commit(0, DODGE), Iai.commit(0, JUMP), USkill2.commit(0, DODGE), Iai.commit(0, JUMP),
  USkill2.commit(0, DODGE), Iai.commit(0, JUMP), UMA3Hold,
  FHA, VOIDBORNE_CONSTRUCT, Lib2Hold, Skill.insta(), Outro,
]);

const HY_ROTATION_S2 = new Rotation([
  SWAPIN_OPENER, BA23.hit(1), Skill, BA3, FrostSplinter, Lib1,
  UHAUBA23,UHAUBA23.commit(0, DODGE), Iai.commit(0, JUMP), USkill2.commit(0, DODGE), Iai.commit(0, JUMP),
  USkill2.commit(0, DODGE), Iai,Iai.commit(0, JUMP), UMA3Hold,
  FHA, VOIDBORNE_CONSTRUCT, Lib2Tap, Outro,

  Intro.firstIntro(), BA3, FrostSplinter, Lib1,
  UHAUBA23,UHAUBA23.commit(0, DODGE), Iai.commit(0, JUMP), USkill2.commit(0, DODGE), Iai.commit(0, JUMP),
  USkill2.commit(0, DODGE), Iai,Iai.commit(0, JUMP), UMA3Hold,
  FHA, VOIDBORNE_CONSTRUCT, Lib2Tap, Skill.insta(), Outro,

  SWAPIN, BA23.hit(1), Skill,
  Intro, BA3, FrostSplinter, Lib1,
  UHAUBA23,UHAUBA23.commit(0, DODGE), Iai.commit(0, JUMP), USkill2.commit(0, DODGE), Iai.commit(0, JUMP),
  USkill2.commit(0, DODGE), Iai,
  FHA, VOIDBORNE_CONSTRUCT, Lib2Hold, Skill.insta(), Outro,
]);

export const HIYUKI = new Loadout({
  id: 11081,
  resonator: HIYUKI_RESONATOR,
  weapons: [FROSTBURN, EMERALD_OF_GENESIS, FEATHER_EDGE],
  echoes: new Echoes({
    sets: HY_ECHOES,
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.ATK4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Glacio3,
      Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.Liberation, Substat.AtkPct, Substat.FlatAtk,
      Substat.Skill),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.Liberation, Substat.AtkPct, Substat.FlatAtk,
      Substat.Skill, Substat.Basic),
  }),
  rotation: { 0: HY_ROTATION, 2: HY_ROTATION_S2 },
  sequences: HY_SEQUENCES,
});
