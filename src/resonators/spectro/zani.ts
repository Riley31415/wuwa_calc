import { Stat, Attribute, WeaponType, Type, Subtype, Cast, Node, Scaling, BuffTarget, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence, matrix } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { applied, onAction, runningAction, currentHit, hitting, runningAnyOf, runningBullet, previousPress, chainAs, applyCurrent, applyEnemy, applyTeam, isHeld, revokeCurrent, revokeEnemy, removeStackTeam, revokeTeam, stacksOfEnemy, stacksOfTeam, addForte2, addGain, addStatAs, addStat, frozenStacks, dodging } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { Action, ActionGroup, SWAP } from "../../engine/def/action.js";
import type { ActionDef } from "../../engine/def/actiondef.js";
import { tuneBreak } from "../../engine/def/tunebreak.js";
import { HELIACAL_EMBER, HELIACAL_EMBER_ACTIONS, SPECTRO_FRAZZLE, negativeStatusRung, queueOnApplier } from "../../engine/def/status.js";
import { BLAZING_JUSTICE, TRAGICOMEDY } from "../../weapons/gauntlet.js";
import { ABYSS_SURGES, NEW_STD_GAUNTLET } from "../../weapons/standard.js";
import { CAPITANEUS_MAINSLOT, NM_MOURNING_AIX_MAINSLOT, ETERNAL_RADIANCE_5PC, CAPITANEUS, NM_MOURNING_AIX } from "../../echoes/rinascita.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { START, SWAPIN } from "../../engine/def/markers.js";
import { timedAs } from "../timed.js";
import FRAMES from "../../../import/1507.json" with { type: "json" };

const timed = timedAs({ forte2: null });

function zaniAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Spectro, scaling: Scaling.Atk, ...def });
}

const INFERNO_MODE = new Buff({
  name: "Zani: Inferno Mode", duration: 60 * 20,
  stats: [[Stat.MulMv, 25, Type.Basic]],
});

const BLOCK_STANCE = new Buff({ name: "Zani: Block Stance", lostOnSwap: true });
const MA = zaniAction("Routine Negotiation", timed(FRAMES["1507601 AM_AirAttack_End midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, endPosition: Position.Grounded }));
const HA = zaniAction("Routine Negotiation", timed(FRAMES["1507201 AM_Attack_Hard"],
  { cast: Cast.Heavy }));
const DC = zaniAction("Routine Negotiation", timed(FRAMES["1507013 AM_Attack03_2"], { cast: Cast.DodgeCounter }));

const Skill = zaniAction("Standard Defense Protocol", timed(FRAMES["1507701 AM_SkillE_1"],
  { cast: Cast.Skill, updateBuffs: () => applyCurrent(BLOCK_STANCE, 1) }));
const BA3Follow = zaniAction("Routine Negotiation 3 (Follow-Up)", timed(FRAMES["1507003 AM_Attack03"],
  { cast: Cast.Basic, inputPriority: 1, after: [Skill], holds: BLOCK_STANCE,
    updateBuffs: () => revokeCurrent(BLOCK_STANCE), bullets: [{ hit: 3, forte1: 20 }] }));
const TargetedAction = zaniAction("Targeted Action", timed(FRAMES["1507301 AM_AttackSP2"],
  { cast: Cast.Skill, inputPriority: 1, lacks: INFERNO_MODE, blocks: { swap: 29 }, minForte1: 100, node: Node.Forte,
      subtype: Subtype.SpectroFrazzle, bullets: [{ hit: 1, updateDebuffs: () => applyEnemy(HELIACAL_EMBER, 1) }],
      resetForte1: true, updateBuffs: () => {
    applyCurrent(SUNBURST, 1);
    const before = stacksOfTeam(BLAZE);
    addGain({ forte2: applyTeam(BLAZE, Math.max(0, Math.min(10, 100 - before))) - before });
  } }));

const BA1 = zaniAction("Routine Negotiation 1", timed(FRAMES["1507001 AM_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded }));
const BA2 = zaniAction("Routine Negotiation 2", timed(FRAMES["1507002 AM_Attack02"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA1] }));
const BA3 = zaniAction("Routine Negotiation 3", timed(FRAMES["1507003 AM_Attack03"],
  { cast: Cast.Basic, inputPriority: 1 }));
const Breakthrough = zaniAction("Breakthrough", timed(FRAMES["1507101 AM_AttackSP1_1_1"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA3, BA3Follow,
  DC] }));
const BA4 = zaniAction("Routine Negotiation 4", timed(FRAMES["1507004 AM_Attack04"],
  { cast: Cast.Basic, inputPriority: 1, after: [Breakthrough] }));
BA3.setAfter([BA2, HA, MA]);

const HEAVY_SLASH = { node: Node.Forte, cast: Cast.Basic, type: Type.Heavy, subtype: Subtype.SpectroFrazzle };

const blazeSlash = (name: string, def: ActionDef): Action =>
  zaniAction(name, { ...HEAVY_SLASH, ...def, holds: INFERNO_MODE });

const Daybreak = blazeSlash("Heavy Slash: Daybreak", timed(FRAMES["1507401 AM_AttackSP1_Burst"], { input: Input.Basic,
  inputPriority: 2, minForte2: 30, castPosition: Position.Grounded, bullets: [{ hit: 2, forte2: -10 }] }));
const Dawning = blazeSlash("Heavy Slash: Dawning", timed(FRAMES["1507403 AM_AttackSP15_Burst"],
  { inputPriority: 3, after: [Daybreak], bullets: [{ hit: 1, forte2: -10 }, { hit: 3, forte2: -10 }] }));
const Lightsmash = blazeSlash("Heavy Slash: Lightsmash", timed(FRAMES["1507423 AM_AttackSP15_Burst_CarryOn"],
  { cast: Cast.DodgeCounter, minForte2: 30, bullets: [{ hit: 1, forte2: -10 }, { hit: 3, forte2: -10 }] }));
const Nightfall = blazeSlash("Heavy Slash: Nightfall", timed(FRAMES["1507402 AM_AttackSP1_2_Burst"],
  { inputPriority: 3, after: [Dawning, Lightsmash], bullets: [{ hit: 1, forte2: -5 }, { hit: 3, forte2: -5 },
    { hit: 5, forte2: -10 }, { hit: 9, forte2: -20 }] }));
const ScorchTap = zaniAction("Scorching Light", { cast: Cast.Skill, inputPriority: 1, holds: INFERNO_MODE,
  minForte2: 30, totalFrames: 30, castPriority: 2, node: Node.Forte });
const ScorchHold = zaniAction("Scorching Light (Hold)", { cast: Cast.Skill, input: [Input.SkillHold, Input.BasicHold],
  inputPriority: 1,
  holds: INFERNO_MODE, minForte2: 30, totalFrames: 78, castPriority: 2, node: Node.Forte });
const DaybreakTap = Daybreak.onInput(Input.Auto, { after: [ScorchTap], holds: INFERNO_MODE });
const NightfallHold = Nightfall.onInput(Input.Auto, { after: [ScorchHold], holds: INFERNO_MODE });
const UBA123 = new ActionGroup([Daybreak, Dawning, Nightfall], "Daybreak + Dawning + Nightfall");
const SLASHES = new Set([Daybreak, Dawning, Nightfall, Lightsmash]);
function slashSpend(): number {
  return hitting() && runningAnyOf(SLASHES) ? -currentHit().forte2 : 0;
}

const Lib1 = zaniAction("Rekindle", timed(FRAMES["1507501 AM_Burst01"], { cast: Cast.Liberation, castForte2: 50,
    updateBuffs: () => {
    applyCurrent(INFERNO_MODE, 1);
    applyTeam(BLAZE, 50);
  } }));
const Lib2 = zaniAction("The Last Stand", timed(FRAMES["1507502 AM_Burst02_1"], { cast: Cast.Liberation,
    holds: INFERNO_MODE, updateBuffs: () => {
    revokeCurrent(INFERNO_MODE);
    revokeCurrent(CLOCK_OUT_REFILL);
    const over = Math.max(0, stacksOfTeam(BLAZE) - 100);
    removeStackTeam(BLAZE, over);
    addGain({ forte2: -over });
  } }));

const Intro = zaniAction("Immediate Execution", timed(FRAMES["1507901 AM_AttackSP1_2"],
  { cast: Cast.Intro, updateBuffs: () => revokeTeam(BEACON) }));

const Outro = zaniAction("Beacon For the Future", { cast: Cast.Outro, totalFrames: 0, type: Type.Outro,
  subtype: Subtype.SpectroFrazzle, bullets: [{ hitFrame: 0, mv: 15000 }],
  applyStats: () => addStatAs(HELIACAL_EMBER, Stat.DamageReduce, -10 * stacksOfEnemy(HELIACAL_EMBER)),
  updateBuffs: () => applyTeam(BEACON, 1), afterAction: () => revokeEnemy(HELIACAL_EMBER)
});

const SUNBURST = new Buff({
  name: "Zani: Sunburst", duration: 60 * 14,
  stats: [[Stat.Amp, 20, Subtype.SpectroFrazzle]],
});

const QUICK_RESPONSE = new Buff({
  name: "Inherent: Quick Response", duration: 60 * 14,
  stats: [[Stat.DmgBonus, 12, Attribute.Spectro]],
});
const ZANI_INHERENT_1 = new Inherent({
  name: "Inherent: Quick Response",
  grants: [{ on: onAction(Intro), buff: QUICK_RESPONSE }],
});

const ZANI_INHERENT_2 = new Inherent({ name: "Inherent: Fear No Pain" });

// The real count is this team buff; forte2 only mirrors it, so every grant and spend writes both.
// The Heavy Slashes' spend is on their bullets and comes off here after each hit.
const BLAZE = new Buff({
  name: "Zani: Blaze", maxStacks: 150,
  applyStats: () => {
    if (runningAction(Nightfall)) addStat(Stat.AddMv, 995 * Math.min(slashSpend(), frozenStacks()));
  },
  afterHit: () => {
    const spend = Math.min(slashSpend(), stacksOfTeam(BLAZE));
    if (!spend) return;
    removeStackTeam(BLAZE, spend);
    if (isHeld(ZANI_S3) && isHeld(INFERNO_MODE)) applyCurrent(BLAZE_SPENT, spend);
  },
});

const BEACON = new Buff({
  name: "Zani: Outro",
  applyStats: () => {
    if (isHeld(ZANI_RESONATOR) || stacksOfEnemy(HELIACAL_EMBER) === 0) return;
    addStat(Stat.Amp, 20, Attribute.Spectro);
  },
});

const S1_SPECTRO = new Buff({
  name: "Zani S1: When the Alarm Clock Rings", duration: 60 * 14,
  stats: [[Stat.DmgBonus, 50, Attribute.Spectro]],
});
const ZANI_S1 = new Sequence({
  name: "Zani S1: When the Alarm Clock Rings",
  grants: [{ on: onAction(TargetedAction), buff: S1_SPECTRO }],
});

const ZANI_S2 = new Sequence({
  name: "Zani S2: Stale Bread With Energy Drink",
  stats: [[Stat.CritRate, 20]],
  applyStats: () => { if (runningAction(TargetedAction)) addStat(Stat.UniqueAmp1, 80); },
});

const BLAZE_SPENT = new Buff({
  name: "Zani S3: Each Day A New Commute", maxStacks: 150,
  display: () => `Zani S3: Each Day A New Commute (${frozenStacks()} Blaze)`,
  applyStats: () => {
    if (runningBullet(Lib2, -1)) addStat(Stat.AddMv, Math.min(120000, 800 * frozenStacks()));
  },
});
const ZANI_S3 = new Sequence({
  name: "Zani S3: Each Day A New Commute",
  afterAction: () => { if (runningAction(Lib2)) revokeCurrent(BLAZE_SPENT); },
});

const S4_ATK = new Buff({ name: "Zani S4: More Efficiency, Less Drama", stats: [[Stat.BonusAtk, 20]] });
const ZANI_S4 = new Sequence({
  name: "Zani S4: More Efficiency, Less Drama",
  grants: [{ on: onAction(Intro), buff: S4_ATK, to: BuffTarget.Team }],
});

const ZANI_S5 = new Sequence({
  name: "Zani S5: Delivered In Full On Time",
  applyStats: () => { if (runningAction(Lib1)) addStat(Stat.UniqueAmp1, 120); },
});

const CLOCK_OUT_REFILL = new Buff({ });

const ZANI_S6 = new Sequence({
  name: "Zani S6: First Things First? Clock Out!",
  updateBuffs: () => { if (runningAction(Lib1)) applyCurrent(CLOCK_OUT_REFILL, 1); },
  applyStats: () => {
    if (runningAction(Daybreak) || runningAction(Dawning) || runningAction(Nightfall) || runningAction(Lightsmash)) {
      addStat(Stat.UniqueAmp1, 40);
    }
  },
  afterAction: () => {
    if (!isHeld(INFERNO_MODE) || !isHeld(CLOCK_OUT_REFILL) || stacksOfTeam(BLAZE) >= 70) return;
    const before = stacksOfTeam(BLAZE);
    addGain({ forte2: applyTeam(BLAZE, 70) - before });
    revokeCurrent(CLOCK_OUT_REFILL);
  },
});

const ZANI_TALENTS = new Talent({
  name: "Zani: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.CritRate, 8]],
});

const ZANI_RESONATOR = new Resonator({
  id: 1507,
  body: Body.FemaleXL,
  release: 2.3,
  name: "Zani",
  // matrix: matrix("Zani", 25),
  talent: ZANI_TALENTS,
  inherent1: ZANI_INHERENT_1,
  inherent2: ZANI_INHERENT_2,
  element: Attribute.Spectro,
  weapon: WeaponType.Gauntlets,
  color: "#b8a897",
  actions: [BA1, BA2, BA2.onInput(Input.SwapIn, { castPosition: Position.Grounded }), BA3, BA3Follow, Breakthrough, BA4,
    MA, MA.swapIn(), HA, DC, Skill, TargetedAction,
    ScorchTap, ScorchHold, DaybreakTap, NightfallHold,
    Daybreak, Dawning, Nightfall, Lightsmash, Lib1, Lib2, Intro, Outro, tuneBreak(94, 94, [0, 94],
    [0, 70], [[72, 160000]])],
  maxEnergy: 12500,
  maxForte1: 100,
  maxForte2: 150,

  stats: [[Stat.BaseHp, 10775], [Stat.BaseAtk, 437.5], [Stat.BaseDef, 1136.6646]],
  updateBuffs: () => {
    if (!dodging()) return;
    for (let p = previousPress(); p; p = p.formOf) {
      if (p === Dawning || p === Lightsmash) chainAs(p);
    }
  },
  hitGlobal: () => {
    if (applied(SPECTRO_FRAZZLE) > 0) {
      const held = stacksOfEnemy(SPECTRO_FRAZZLE);
      const rung = negativeStatusRung(HELIACAL_EMBER_ACTIONS, held);
      if (rung) queueOnApplier(SPECTRO_FRAZZLE, rung);
      revokeEnemy(SPECTRO_FRAZZLE);
      const before = stacksOfEnemy(HELIACAL_EMBER);
      const room = (isHeld(INFERNO_MODE) ? 150 : 100) - stacksOfTeam(BLAZE);
      const blaze = Math.max(0, Math.min(5 * (applyEnemy(HELIACAL_EMBER, held) - before), room));
      applyTeam(BLAZE, blaze);
      addForte2(blaze);
    }
  },
});

const ZANI_ROTATION = new Rotation([
  Intro, Skill, BA3Follow, TargetedAction,
  Lib1,
  UBA123, UBA123,
  Lib2, CAPITANEUS, Outro,
]);
const ZANI_ROTATION_SWAP = new Rotation([
  START, BA2.insta(), Skill, BA3Follow.insta(SWAP),

  Intro.previsit(), TargetedAction,
  Lib1,
  UBA123, UBA123, Outro,
  
  SWAPIN, BA2.insta(), UBA123, Lib2, Skill, BA3Follow.insta(), CAPITANEUS, SWAP,
  Intro, UBA123, Lib2, CAPITANEUS, SWAP,
]);
const ZANI_ROTATION_S6 = new Rotation([
  Intro, Skill, BA3Follow, TargetedAction,
  Lib1,
  UBA123, UBA123, UBA123,
  Lib2, CAPITANEUS, Outro,
]);

export const ZANI = new Loadout({
  id: 15071,
  retired: [15072],
  resonator: ZANI_RESONATOR,
  weapons: [BLAZING_JUSTICE, NEW_STD_GAUNTLET, ABYSS_SURGES, TRAGICOMEDY],
  echoes: new Echoes({
    sets: [
    new EchoLoadout(CAPITANEUS_MAINSLOT, ETERNAL_RADIANCE_5PC),
  ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Spectro3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.Heavy, Substat.AtkPct, Substat.Liberation,
      Substat.FlatAtk),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.Heavy, Substat.AtkPct, Substat.FlatAtk,
      Substat.Liberation, Substat.Skill),
  }),
  rotation: { 0: [ZANI_ROTATION, ZANI_ROTATION_SWAP], 6: [ZANI_ROTATION_S6, ZANI_ROTATION_SWAP] },
  sequences: [ZANI_S1, ZANI_S2, ZANI_S3, ZANI_S4, ZANI_S5, ZANI_S6],
});
