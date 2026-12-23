import { Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, ResonanceMode, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { appliedByMe, currentCast, currentHit, currentTeam, isCast, lastHit, runningAction, runningAnyOf, queueQTE, applyCurrent, applyEnemy, isHeld, removeStack, revokeCurrent, setStacksSelf, stacksOf, addGain, forte1, addStatAs, addStat, frozenStacks, getStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { DODGE, Action, ActionGroup, SWAP } from "../../engine/def/action.js";
import { SWAPIN } from "../../engine/def/markers.js";
import type { TeamMember } from "../../engine/state/member.js";
import { HEALS } from "../../engine/def/status.js";
import { applyConcord, applyRupture, tuneBreak, tuneConcordResponse, tuneRuptureResponse, concordResponseField, TUNE_CONCORD_RESPONDER, TUNE_CONCORD_SHIFTING, TUNE_RUPTURE_SHIFTING, TUNE_SHIFTABLE } from "../../engine/def/tunebreak.js";
import { NIGHTMARES_DESIRE, STRINGMASTER, WHISPERS_OF_SIRENS } from "../../weapons/rectifier.js";
import { NEW_STD_RECTIFIER, COSMIC_RIPPLES } from "../../weapons/standard.js";
import { AUGMENT, RADIANT_DAWN } from "../../weapons/battlepass.js";
import { POLEMOS, POLEMOS_MAINSLOT, THORNS_OF_AMBITION_5PC, COLLAPSAR_BLADE_MAINSLOT, TRAILBLAZING_STAR_5PC, NEONLIGHT_LEAP_5PC, HYVATIA_MAINSLOT, REEL_5PC, VOIDWING_MOTH_MAINSLOT, HYVATIA, VOIDWING_MOTH } from "../../echoes/lahairoi.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { HERON, HERON_MAINSLOT, MOLTEN_RIFT_5PC, MOONLIT_CLOUDS_5PC, NM_INFERNO_RIDER, NM_INFERNO_RIDER_MAINSLOT, STONEWALL_BRACER_1, STONEWALL_BRACER_MAINSLOT } from "../../echoes/jinzhou.js";
import { AEMEATH_RESONATOR } from "./aemeath.js";
import { LUUK_RESONATOR } from "../spectro/luuk.js";
import { QINGXIAO_RESONATOR } from "../aero/qingxiao.js";
import { JINGRAN_RESONATOR } from "./jingran.js";
import { timed } from "../timed.js";
import FRAMES from "../../../import/1213.json" with { type: "json" };

const ECLIPSE = new Buff({ name: "Anna: Eclipse Phantom" });
const BUD = new Buff({ name: "Anna: Bud of Desire" });
const BLOODTHIRST = new Buff({ name: "Anna: Bloodthirst", maxStacks: 100 });

function annaAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Fusion, scaling: Scaling.Atk, ...def });
}

// `n` is what a hit devours while Gluttony lasts; the data's own Blood Frenzy is what it gives without
const devour = (n: number, own = 0): void => { if (forte1() > 0) addGain({ forte1: -n, forte2: n - own }); };
const devours = (held: number[]) => held.map((n, i) => ({ hit: i + 1,
  updateDebuffs: () => devour(n, currentHit().forte2) }));

const DC = annaAction("Rosed Silverthorn", timed(FRAMES["1213009 AM_Attack02_LimitDodge"],
  { cast: Cast.DodgeCounter, lacks: ECLIPSE }));
const BA1 = annaAction("Thornrose Prelude 1", timed(FRAMES["1213001 AM_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded, lacks: ECLIPSE }));
const BA2 = annaAction("Thornrose Prelude 2", timed(FRAMES["1213002 AM_Attack02"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA1], lacks: ECLIPSE }));
const BA3 = annaAction("Thornrose Prelude 3", timed(FRAMES["1213003 AM_Attack03"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA2, DC], lacks: ECLIPSE, updateBuffs: () => applyCurrent(BUD, 1) }));
const Efflorescent = annaAction("Thornrose Prelude: Efflorescent", timed(FRAMES["1213004 AM_Attack04"],
  { cast: Cast.Basic, inputPriority: 2, castPosition: Position.Grounded, holds: BUD,
    updateBuffs: () => revokeCurrent(BUD) }));
const EfflorescentHold = annaAction("Thornrose Prelude: Efflorescent (Liberation)",
  timed(FRAMES["1213191 AM_Attack04_Return"], { cast: Cast.Basic, input: Input.LiberationHold, holds: ECLIPSE,
    updateBuffs: () => revokeCurrent(ECLIPSE) }));
const MA = annaAction("Rosed Silverthorn Plunge", timed(FRAMES["1213005 AM_AirAttack_End midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, endPosition: Position.Grounded, lacks: ECLIPSE }));
const RosetteVoracity = annaAction("Rosette Voracity", timed(FRAMES["1213011 AM_Skill01"],
  { cast: Cast.Skill, lacks: ECLIPSE, maxForte1: 99, cooldown: 60 * 12, updateBuffs: () => applyCurrent(BUD, 1) }));

const EDC = annaAction("Eclipse Phantom", timed(FRAMES["1213109 AM_AttackAlter02_LimitDodge"],
  { cast: Cast.DodgeCounter, holds: ECLIPSE, bullets: devours([3, 3, 2, 2]) }));
const Thorncage = annaAction("Voracity: Thorncage", timed(FRAMES["1213111 AM_SkillAlter01"],
  { cast: Cast.Skill, holds: ECLIPSE, cooldown: 60 * 12, updateBuffs: () => devour(30, currentCast().castForte[1]) }));
const CBA1 = annaAction("Crescent Moon Waltz 1", timed(FRAMES["1213101 AM_AttackAlter01"],
  { cast: Cast.Basic, castPosition: Position.Grounded, holds: ECLIPSE, bullets: devours([5]) }));
const CBA2 = annaAction("Crescent Moon Waltz 2", timed(FRAMES["1213102 AM_AttackAlter02"],
  { cast: Cast.Basic, inputPriority: 1, after: [CBA1, Thorncage], holds: ECLIPSE, bullets: devours([3, 3, 2, 2]) }));
const Overture = annaAction("Crescent Moon Waltz: Overture", timed(FRAMES["1213103 AM_AttackAlter03"],
  { cast: Cast.Basic, inputPriority: 1, after: [CBA2, EDC], holds: ECLIPSE }));
const CBA3 = annaAction("Crescent Moon Waltz 3",
  timed([FRAMES["1213104 AM_AttackAlter04_1"], FRAMES["1213104 AM_AttackAlter04_End"]], { cast: Cast.Basic,
    input: Input.BasicHold, inputPriority: 1, after: [CBA2, Overture, EDC], holds: ECLIPSE,
    bullets: devours([2, 2, 2, 2, 12]) }));
const CBA3AfterOverture = CBA3.onInput(Input.Basic, { inputPriority: 1, after: [Overture], holds: ECLIPSE });
const CBA4 = annaAction("Crescent Moon Waltz 4", timed(FRAMES["1213105 AM_AttackAlter05"], { cast: Cast.Basic,
  input: Input.BasicHold, inputPriority: 1, after: [CBA3], holds: ECLIPSE, bullets: devours([3, 3, 3, 3, 28]),
  updateBuffs: () => {
    const n = Math.min(40, stacksOf(BLOODTHIRST));
    if (!n) return;
    removeStack(BLOODTHIRST, n);
    revokeCurrent(BLOODBATHED_READY);
    applyCurrent(BLOODBATHED_READY, n);
  }
}));
const Finale = annaAction("Crescent Moon Waltz: Finale", timed(FRAMES["1213106 AM_AttackAlter05_EX"],
  { cast: Cast.Basic, inputPriority: 1, after: [CBA3], holds: ECLIPSE, bullets: devours([12, 12, 16]) }));
const EMA = annaAction("Eclipse Phantom Plunge", timed(FRAMES["1213107 AM_AirAttack01_End midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, endPosition: Position.Grounded, holds: ECLIPSE }));

const Pyre = annaAction("Pyre of Desire", timed(FRAMES["1213012 AM_Skill01Pro"], { cast: Cast.Skill, inputPriority: 1,
    lacks: ECLIPSE, minForte1: 100, node: Node.Forte, updateBuffs: () => {
    revokeCurrent(BUD);
    applyCurrent(ECLIPSE, 1);
  } }));
const Eclipse = annaAction("Voracity: Eclipse", timed(FRAMES["1213112 AM_AttackAlter06pro"], { cast: Cast.Skill,
  inputPriority: 2, holds: ECLIPSE, minForte2: 100, cooldown: 60 * 25, node: Node.Forte, type: Type.Basic,
  updateBuffs: () => {
    const n = Math.min(100, stacksOf(BLOODTHIRST));
    if (!n) return;
    removeStack(BLOODTHIRST, n);
    applyCurrent(ECLIPSE_FEAST, n);
  }
}));
const Evernight = annaAction("Voracity: Evernight", timed(FRAMES["1213113 AM_AttackAlter06pro_Low"],
  { cast: Cast.Skill, inputPriority: 1, holds: ECLIPSE, minForte2: 100, node: Node.Forte, type: Type.Basic }));

const Liberation = annaAction("Moonlit Kiss", timed(FRAMES["1213031 AM_Burst01"], { cast: Cast.Liberation,
  cooldown: 60 * 25, updateBuffs: () => applyCurrent(BLOODTHIRST, 40) }));

const Intro = annaAction("Thornrose Bloodrite", timed(FRAMES["1213201 AM_SkillQte"],
  { cast: Cast.Intro, resetForte1: true, castForte1: 70, updateBuffs: () => revokeCurrent(ECLIPSE) }));

const TuneBreak = tuneBreak(91, 90, [0, 90], [0, 54], [[76, 160000]]);

const Outro = annaAction("Lingering Scent", { cast: Cast.Outro, totalFrames: 0,
  updateBuffs: () => {
    queueQTE(isHeld(MODE_CONCORD) ? LINGERING_CONCORD : LINGERING_RUPTURE);
    if (!isHeld(BLOODBATHED_READY)) return;
    setStacksSelf(BLOODBATHED_SOURCE, stacksOf(BLOODBATHED_READY));
    revokeCurrent(BLOODBATHED_READY);
    queueQTE(BLOODBATHED);
    if (isHeld(AN_S2) && isHeld(MODE_RUPTURE)) queueQTE(BLOODBATHED_S2);
    if (isHeld(AN_S6)) queueQTE(EVERNIGHT_REVELRY_AMP);
  }
});

const BloomConcord = annaAction("Bloom of Voracity", {
  totalFrames: 0, field: concordResponseField("Anna: Bloom of Voracity"),
  node: Node.Forte, cast: Cast.ConcordResponse, type: Type.Concord, scaling: Scaling.Concord,
    bullets: [{ hitFrame: 0, mv: 19881 }],
});
const BloomRupture = annaAction("Bloom of Voracity", {
  totalFrames: 0,
  node: Node.Forte, cast: Cast.RuptureResponse, type: Type.Rupture, scaling: Scaling.Tune,
    bullets: [{ hitFrame: 0, mv: 225894 }],
});

const SHIFTERS = new Set<Action>([Intro, CBA3, CBA4, Pyre, Thorncage, Eclipse, Evernight, Liberation]);
const shifts = (): boolean => runningAnyOf(SHIFTERS) && currentHit().mv > 0;

const responding = (cast: Cast): boolean => isCast(currentCast(), cast) && currentHit().index === 0;

const MODE_CONCORD = new ResonanceMode({
  name: "Resonance Mode - Tune Concord",
  combatStart: () => {
    applyEnemy(TUNE_SHIFTABLE, 1);
    applyCurrent(TUNE_CONCORD_RESPONDER, 1);
  },
  updateDebuffs: () => { if (shifts()) applyConcord(); },
  hitGlobal: () => {
    tuneConcordResponse(BloomConcord);
    if (responding(Cast.ConcordResponse)) applyCurrent(BLOODTHIRST, 2);
  },
});
const MODE_RUPTURE = new ResonanceMode({
  name: "Resonance Mode - Tune Rupture",
  combatStart: () => applyEnemy(TUNE_SHIFTABLE, 1),
  updateDebuffs: () => { if (shifts()) applyRupture(); },
  hitGlobal: () => {
    tuneRuptureResponse(BloomRupture);
    if (responding(Cast.RuptureResponse)) applyCurrent(BLOODTHIRST, 10);
  },
});

const her = (): TeamMember | undefined => currentTeam().slots.find((m) => m.resonator === ANNA_RESONATOR);

const ECLIPSE_FEAST: Buff = new Buff({
  name: "Anna: Voracity: Eclipse (Bloodthirst)", maxStacks: 100,
  applyStats: () => {
    if (!runningAction(Eclipse)) return;
    addStat(Stat.DmgBonus, 2 * frozenStacks());
    if (isHeld(AN_S6)) addStatAs(AN_S6, Stat.DmgBonus, 2 * frozenStacks());
  },
  afterHit: () => { if (runningAction(Eclipse) && lastHit()) revokeCurrent(ECLIPSE_FEAST); },
});

const BLOODBATHED_READY = new Buff({ name: "Anna: Bloodbathed Ready", maxStacks: 40, duration: 60 * 8 });
const BLOODBATHED_SOURCE = new Buff({ maxStacks: 40, duration: 60 * 16 });

const BLOODBATHED: Buff = new Buff({
  name: "Anna: Bloodbathed",
  duration: 60 * 16,
  lostOnSwap: true,
  applyStats: () => {
    addStat(Stat.DmgBonus, Math.min(40, her()?.stacksOf(BLOODBATHED_SOURCE) ?? 0));
  },
  updateDebuffs: () => {
    if (isHeld(BLOODBATHED_SHIFTED)) return;
    const shifting = her()?.isHeld(MODE_CONCORD) ? TUNE_CONCORD_SHIFTING : TUNE_RUPTURE_SHIFTING;
    if (!appliedByMe(shifting)) return;
    applyCurrent(BLOODBATHED_SHIFTED, 1);
    applyCurrent(BLOODBATHED_TBB, 1);
  },
});
const BLOODBATHED_SHIFTED = new Buff({ lostWith: BLOODBATHED });
// In convertStats: after every Buildup Rate source, ahead of what reads Tune Break Boost late
const BLOODBATHED_TBB = new Buff({
  name: "Anna: Bloodbathed (Tune Break Boost)",
  duration: 60 * 30,
  convertStats: () => {
    const tens = Math.floor((getStat(Stat.OfftuneBuildup) - 100) / 10);
    if (tens <= 0) return;
    addStat(Stat.TBB, Math.min(40, 8 * tens));
    const anna = her();
    if (anna?.isHeld(AN_S2) && anna.isHeld(MODE_CONCORD)) addStatAs(AN_S2, Stat.TBB, Math.min(60, 12 * tens));
  },
});

const LINGERING_CONCORD = new Buff({
  name: "Anna: Outro",
  duration: 60 * 16,
  lostOnSwap: true,
  stats: [[Stat.Amp, 15], [Stat.Amp, 25, Type.Basic]],
});
const LINGERING_RUPTURE: Buff = new Buff({
  name: "Anna: Outro",
  duration: 60 * 16,
  lostOnSwap: true,
  updateDebuffs: () => { if (appliedByMe(TUNE_RUPTURE_SHIFTING)) applyCurrent(LINGERING_SHIFTED, 1); },
  applyStats: () => addStat(Stat.Amp, isHeld(LINGERING_SHIFTED) ? 40 : 15),
});
const LINGERING_SHIFTED = new Buff({ lostWith: LINGERING_RUPTURE });

const ABLOOM_TBB = new Buff({ name: "Inherent: Abloom (Tune Break Boost)", duration: 60 * 30,
  stats: [[Stat.TBB, 40]] });
const ABLOOM_BASIC = new Buff({ name: "Inherent: Abloom", duration: 60 * 8, lostOnSwap: true,
  stats: [[Stat.DmgBonus, 40, Type.Basic]] });
const ABLOOM_WINDOW = new Buff({ name: "Inherent: Abloom (window)", duration: 60 * 8 });
function bloom(): void {
  applyCurrent(ABLOOM_TBB, 1);
  applyCurrent(ABLOOM_BASIC, 1);
}
const ABLOOM = new Inherent({
  name: "Inherent: Abloom",
  updateBuffs: () => {
    if (runningAction(Liberation)) {
      if (isHeld(ECLIPSE)) bloom();
      else applyCurrent(ABLOOM_WINDOW, 1);
    } else if (runningAction(Pyre) && isHeld(ABLOOM_WINDOW)) {
      revokeCurrent(ABLOOM_WINDOW);
      bloom();
    }
  },
});
const FIRST_EMBRACE_LOCK = new Buff({ duration: 60 * 25 });
const FIRST_EMBRACE = new Inherent({
  name: "Inherent: First Embrace",
  updateBuffs: () => {
    if (runningAction(Liberation)) applyCurrent(HEALS, 1);
    else if (runningAction(Pyre) && !isHeld(FIRST_EMBRACE_LOCK)) {
      applyCurrent(FIRST_EMBRACE_LOCK, 1);
      applyCurrent(HEALS, 1);
    }
  },
});

const WALTZ = new Set<Action>([CBA1, CBA2, CBA3, CBA4, Overture, Finale]);

const AN_S1 = new Sequence({
  name: "Anna S1: Scarlet Verdict",
  applyStats: () => { if (runningAnyOf(WALTZ)) addStat(Stat.MulMv, 100); },
});
const AN_S2 = new Sequence({ name: "Anna S2: New Moon Eclipsed" });
const BLOODBATHED_S2 = new Buff({
  name: "Anna S2: New Moon Eclipsed",
  duration: 60 * 16,
  applyStats: () => addStat(Stat.DmgBonus, Math.min(40, her()?.stacksOf(BLOODBATHED_SOURCE) ?? 0)),
});
const AN_S3 = new Sequence({
  name: "Anna S3: Full Moon Crowned",
  updateBuffs: () => { if (runningAction(Finale)) applyCurrent(BLOODTHIRST, 20); },
  applyStats: () => { if (runningAction(Eclipse) || runningAction(Evernight)) addStat(Stat.MulMv, 80); },
});
const AN_S4 = new Sequence({ name: "Anna S4: Beyond the Sun, Within the Shade", stats: [[Stat.BonusAtk, 20]] });
const AN_S5 = new Sequence({
  name: "Anna S5: Flawed Justice",
  applyStats: () => { if (runningAction(Liberation)) addStat(Stat.MulMv, 50); },
});

const EVERNIGHT_REVELRY = new Buff({
  name: "Anna S6: Evernight Revelry",
  duration: 60 * 8,
  applyStats: () => { if (runningAnyOf(WALTZ) || runningAction(Eclipse)) addStat(Stat.CritDmg, 300); },
});
const EVERNIGHT_REVELRY_LOCK = new Buff({ duration: 60 * 25 });
const EVERNIGHT_REVELRY_AMP = new Buff({
  name: "Anna S6: Evernight Revelry (Bloodbathed)",
  duration: 60 * 16,
  lostOnSwap: true,
  stats: [[Stat.Amp, 25]],
});
const AN_S6 = new Sequence({
  name: "Anna S6: Evernight Revelry",
  updateBuffs: () => {
    if (!runningAction(Pyre) || isHeld(EVERNIGHT_REVELRY_LOCK)) return;
    applyCurrent(EVERNIGHT_REVELRY, 1);
    applyCurrent(EVERNIGHT_REVELRY_LOCK, 1);
  },
});

const AN_SEQUENCES = [AN_S1, AN_S2, AN_S3, AN_S4, AN_S5, AN_S6];

const ANNA_TALENTS = new Talent({
  name: "Anna: Talents",
  stats: [[Stat.BonusAtk, 12], [Stat.CritRate, 8]],
});

export const ANNA_RESONATOR = new Resonator({
  id: 1213,
  body: Body.FemaleXL,
  release: 4.0,
  name: "Anna",
  talent: ANNA_TALENTS,
  inherent1: ABLOOM,
  inherent2: FIRST_EMBRACE,
  element: Attribute.Fusion,
  weapon: WeaponType.Rectifier,
  color: "#e26b77",
  actions: [BA1, BA2, BA2.onInput(Input.SwapIn, timed(FRAMES["1213002 AM_Attack02"], { castPosition: Position.Grounded,
    lacks: ECLIPSE })), BA3, Efflorescent,
    EfflorescentHold, MA, MA.swapIn(), DC, RosetteVoracity, Pyre,
    CBA1, CBA2, CBA2.onInput(Input.SwapIn, { castPosition: Position.Grounded, holds: ECLIPSE }), Overture, CBA3,
      CBA3AfterOverture, CBA4, Finale, EMA, EMA.swapIn(), EDC, Thorncage,
      Eclipse, Evernight,
    Liberation, Intro, Outro, TuneBreak],
  maxEnergy: 12500,
  maxForte1: 100,
  maxForte2: 100,
  stats: [
    [Stat.BaseHp, 12237.5], [Stat.BaseAtk, 375], [Stat.BaseDef, 1197.7756],
    [Stat.TBB, 10],
  ],
});

const CBA12 = new ActionGroup([CBA1, CBA2]);
const CBA123 = new ActionGroup([CBA1, CBA2, CBA3]);
const CBA234 = new ActionGroup([CBA2, CBA3, CBA4]);
const CBA1234 = new ActionGroup([CBA1, CBA2, CBA3, CBA4]);
const CBA123finale = new ActionGroup([CBA1, CBA2, CBA3, Finale], "Crescent Moon Waltz 123 Finale");
const CBA23finale = new ActionGroup([CBA2, CBA3, Finale], "Crescent Moon Waltz 23 Finale");
const CBA12Overture34 = new ActionGroup([CBA1, CBA2, Overture, CBA3, CBA4], "Crescent Moon Waltz 12 Overture 34");
const CBA12Overture3 = new ActionGroup([CBA1, CBA2, Overture, CBA3], "Crescent Moon Waltz 12 Overture 3");
const CBA2Overture34 = new ActionGroup([CBA2, Overture, CBA3, CBA4], "Crescent Moon Waltz 2 Overture 34");
const CBA2Overture3 = new ActionGroup([CBA2, Overture, CBA3], "Crescent Moon Waltz 2 Overture 3");
const CBA23 = new ActionGroup([CBA2, CBA3]);
const CBA2Overture3finale = new ActionGroup([CBA2, Overture, CBA3, Finale], "Crescent Moon Waltz 2 Overture 3 Finale");
const CBA12Overture3finale = new ActionGroup([CBA1, CBA2, Overture, CBA3, Finale],
  "Crescent Moon Waltz 12 Overture 3 Finale");

const BA23 = new ActionGroup([BA2, BA3]);

const ANNA_ROT_SUBDPS = new Rotation([
  SWAPIN, BA23, 
  Intro, RosetteVoracity.hit(1), 
  POLEMOS, HYVATIA, HERON.insta(DODGE), STONEWALL_BRACER_1.insta(DODGE), VOIDWING_MOTH.insta(DODGE),
  Liberation, Pyre,
  Thorncage, CBA234, 
  Eclipse,
   Outro,
]);

const ANNA_ROT_MDPS = new Rotation([
  Intro, RosetteVoracity.hit(1), 
  Liberation, Pyre, 
  Thorncage, CBA23finale, 
  Eclipse, 
  CBA12Overture3finale,
  Outro,
]);

export const ANNA_RUPTURE = new Loadout({
  id: 12131,
  resonator: ANNA_RESONATOR,
  weapons: [NIGHTMARES_DESIRE, COSMIC_RIPPLES, NEW_STD_RECTIFIER, WHISPERS_OF_SIRENS, STRINGMASTER, AUGMENT,
    RADIANT_DAWN],
  echoes: new Echoes({
  sets: [
    new EchoLoadout(COLLAPSAR_BLADE_MAINSLOT, TRAILBLAZING_STAR_5PC),
    new EchoLoadout(VOIDWING_MOTH_MAINSLOT, REEL_5PC).requires(AEMEATH_RESONATOR, LUUK_RESONATOR, QINGXIAO_RESONATOR),
    new EchoLoadout(HYVATIA_MAINSLOT, NEONLIGHT_LEAP_5PC),
    new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC),
          new EchoLoadout(STONEWALL_BRACER_MAINSLOT, MOONLIT_CLOUDS_5PC).requires(JINGRAN_RESONATOR),
  ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Fusion3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Liberation, Substat.Skill),
  }),
  rotation: ANNA_ROT_SUBDPS,
  sequences: AN_SEQUENCES,
  mode: MODE_RUPTURE,
});

export const ANNA_CONCORD = new Loadout({
  id: 12132,
  resonator: ANNA_RESONATOR,
  weapons: [NIGHTMARES_DESIRE, COSMIC_RIPPLES, NEW_STD_RECTIFIER, WHISPERS_OF_SIRENS, STRINGMASTER, AUGMENT,
    RADIANT_DAWN],
  echoes: new Echoes({
  sets: [
      new EchoLoadout(NM_INFERNO_RIDER_MAINSLOT, MOLTEN_RIFT_5PC),
    new EchoLoadout(POLEMOS_MAINSLOT, THORNS_OF_AMBITION_5PC),
    new EchoLoadout(HYVATIA_MAINSLOT, NEONLIGHT_LEAP_5PC),
    new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC),
  ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Fusion3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Liberation, Substat.Skill),
  }),
  rotation: ANNA_ROT_SUBDPS,
  sequences: AN_SEQUENCES,
  mode: MODE_CONCORD,
});

export const ANNA_RUPTURE_MDPS = new Loadout({
  id: 12133,
  resonator: ANNA_RESONATOR,
  weapons: [NIGHTMARES_DESIRE, COSMIC_RIPPLES, WHISPERS_OF_SIRENS, STRINGMASTER, AUGMENT, RADIANT_DAWN],
  echoes: new Echoes({
  sets: [
    new EchoLoadout(COLLAPSAR_BLADE_MAINSLOT, TRAILBLAZING_STAR_5PC),
    
  ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Fusion3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Liberation, Substat.Skill),
  }),
  rotation: ANNA_ROT_MDPS,
  sequences: AN_SEQUENCES,
  mode: MODE_RUPTURE,
});
