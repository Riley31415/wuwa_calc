import { Stat, Attribute, WeaponType, Type, Subtype, Cast, Input, Node, Scaling, BuffTarget, Position, Body } from "../../engine/def/stats.js";
import { Buff, Debuff, Talent, Inherent, Sequence, matrix } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { coordinatedBuff } from "../../engine/hooks/buffs.js";
import { isType, currentCast, currentHit, onAction, runningAction, runningAnyOf, casting, currentTeam, currentMember, onCast, queue, queueQTE, stacksOfEnemy, applyEnemy, revokeEnemy, isHeld, applyCurrent, applyTeam, removeStack, revokeCurrent, forte1, concerto, setConcerto, addGain, addStatAs, addStat, frozenStacks, addStamina } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { DODGE, ActionGroup, Action, Cooldown } from "../../engine/def/action.js";
import { ActionField } from "../../engine/def/field.js";
import { HEALS } from "../../engine/def/status.js";
import { HECATE_ACTIONS } from "./phrolova.js";
import { LETHEAN_ELEGY, RIME_DRAPED_SPROUTS, STRINGMASTER, WHISPERS_OF_SIRENS } from "../../weapons/rectifier.js";
import { NEW_STD_RECTIFIER, COSMIC_RIPPLES } from "../../weapons/standard.js";
import { AUGMENT, RADIANT_DAWN } from "../../weapons/battlepass.js";
import { HERON_MAINSLOT, MOONLIT_CLOUDS_5PC, REJUV_5PC, FALLACY, HERON, NM_CROWNLESS, FALLACY_MAINSLOT } from "../../echoes/jinzhou.js";
import { MIDNIGHT_VEIL_5PC, EMPYREAN_ANTHEM_5PC, HECATE_MAINSLOT, HECATE, LORELEI, LORELEI_MAINSLOT } from "../../echoes/rinascita.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { EchoRecord } from "../../echoes/record.js";
import { timedAs } from "../timed.js";
import FRAMES from "../../../import/1607.json" with { type: "json" };

const timed = timedAs({ forte2: null });

function cantaAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Havoc, scaling: Scaling.Atk, ...def });
}

const MIRAGE: Buff = new Buff({
  name: "Cantarella: Mirage",
  duration: 60 * 8,
  applyStats: () => { if (isHeld(CA_S4)) addStatAs(CA_S4, Stat.HealingBonus, 25); },
  afterAction: () => { if (forte1() <= 0) revokeCurrent(MIRAGE); },
});

const BA1 = cantaAction("Illusion Collapse 1", timed(FRAMES["1607001 AM_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded }));
const BA2 = cantaAction("Illusion Collapse 2", timed(FRAMES["1607002 AM_Attack02"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA1] }));

const MA = cantaAction("Illusion Collapse Plunge", timed([FRAMES["1607111 AM_AirAttack_Start"],
  FRAMES["1607111 AM_AirAttack_End midair"]], { cast: Cast.Basic, castPosition: Position.Midair,
  endPosition: Position.Grounded }));

const EHA = cantaAction("Delusive Dive", timed(FRAMES["1607101 AM_H_Attack03"], { cast: Cast.Heavy, castStamina: -2000,
  endPosition: Position.Midair, minForte1: 1, updateBuffs: () => applyCurrent(MIRAGE, 1) }));

const payMidair = (): void => { if (currentMember().position === Position.Midair) addStamina(-500); };
const FBA1 = cantaAction("Phantom Sting 1", timed(FRAMES["1607011 AM_Sp_Attack01"],
  { cast: Cast.Basic, inputPriority: 2, minForte1: 1, holds: MIRAGE, node: Node.Forte,
  updateBuffs: payMidair,
  bullets: [{ hit: 1, updateDebuffs: () => applyCurrent(HEALS, 1), forte1: -1, forte2: 1 }] }));
const FBA2 = cantaAction("Phantom Sting 2", timed(FRAMES["1607012 AM_Sp_Attack02"],
  { cast: Cast.Basic, inputPriority: 3, after: [FBA1], minForte1: 1, holds: MIRAGE, node: Node.Forte,
  updateBuffs: payMidair,
  bullets: [{ hit: 1, updateDebuffs: () => applyCurrent(HEALS, 1), forte1: -1, forte2: 1 }] }));
const FBA3 = cantaAction("Phantom Sting 3", timed(FRAMES["1607013 AM_Sp_Attack03"],
  { cast: Cast.Basic, inputPriority: 3, after: [FBA2], minForte1: 1, holds: MIRAGE, node: Node.Forte,
  updateBuffs: () => {
    payMidair();
    dreamweavers(StingDreamweaver);
  }, bullets: [{ hit: 1, subtype: Subtype.Coordinated,
  updateDebuffs: () => applyCurrent(HEALS, 1), forte1: -1, forte2: 1 }, { hit: 2, subtype: Subtype.Coordinated },
  { hit: 3, subtype: Subtype.Coordinated }, { hit: 4, subtype: null }] }));

const STING_NEXT = [new Buff({ lostWith: MIRAGE }), new Buff({ lostWith: MIRAGE })];

const Skill = cantaAction("Graceful Step", timed(FRAMES["1607201 AM_Skill01"], { cast: Cast.Skill,
  castConcerto: 1000 }));
const ESkill = cantaAction("Flickering Reverie", timed(FRAMES["1607210 AM_Skill02"],
  { cast: Cast.Skill, inputPriority: 1, holds: MIRAGE, subcast: Cast.Echo, castConcerto: 1000,
  afterAction: () => applyEnemy(HAZY_DREAM, 1), castForte1: 0 }));
const FSkill = cantaAction("Perception Drain", timed(FRAMES["1607220 AM_Sp_Attack04"],
  { cast: Cast.Skill, inputPriority: 2, minForte2: 3, holds: MIRAGE, node: Node.Forte,
  subcast: Cast.Echo, type: Type.Basic, castConcerto: 1200, castForte2: -3, updateBuffs: () => applyCurrent(HEALS, 1),
  afterAction: () => applyEnemy(HAZY_DREAM, 1), castForte1: 0 }));

const Liberation = cantaAction("Beneath the Sea", timed(FRAMES["1607301 AM_Burst01"], { cast: Cast.Liberation,
  subcast: Cast.Echo, type: Type.Basic, updateBuffs: () => applyTeam(DIFFUSION_WINDOW, isHeld(CA_S5)
  ? 26 : 21) }));
const DIFFUSION_FIELD = new ActionField("Cantarella: Diffusion");
const ACTION_DIFFUSION = cantaAction("Liberation - Diffusion", { node: Node.Liberation, type: Type.Basic,
  subtype: Subtype.Coordinated, bullets: [{ hitFrame: 0, mv: 1454 }], field: DIFFUSION_FIELD });

const DREAMWEAVER = { type: Type.Basic, subtype: Subtype.Coordinated };
const IntroDreamweaver = cantaAction("Intro - Dreamweaver", { endSkill: 4, node: Node.Liberation, ...DREAMWEAVER,
  bullets: [{ hitFrame: 4, commitFrame: 0, mv: 1454 }] });
const StingDreamweaver = cantaAction("Basic - Dreamweaver", { endSkill: 4, node: Node.Liberation, ...DREAMWEAVER,
  bullets: [{ hitFrame: 4, commitFrame: 0, mv: 1454 }] });
function dreamweavers(tick: Action): void { for (let i = 0; i < 3; i++) queue(tick); }

const Intro = cantaAction("Ripple", timed(FRAMES["1607401 AM_SkillQTE"], { cast: Cast.Intro, lacks: MIRAGE }));
const REBIRTH_CD = new Cooldown({ frames: 60 * 25 });
const IntroRebirth = Intro.variant("Ripple (Abyssal Rebirth)", timed(FRAMES["1607401 AM_SkillQTE"],
  { inputPriority: 1, cooldown: REBIRTH_CD, updateBuffs: () => applyCurrent(ABYSSAL_REBIRTH, 6) }));
const BA3 = cantaAction("Illusion Collapse 3", timed(FRAMES["1607003 AM_Attack03"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA2, Intro, IntroRebirth], bullets: [{ hit: 1, forte1: 1 }] }));
const EIntro = cantaAction("Tidal Surge", timed(FRAMES["1607401 AM_Sp_SkillQTE"], { cast: Cast.Intro, holds: MIRAGE,
  bullets: [1, 2, 3].map((hit) => ({ hit, subtype: Subtype.Coordinated })),
  updateBuffs: () => dreamweavers(IntroDreamweaver) }));
const EIntroRebirth = EIntro.variant("Tidal Surge (Abyssal Rebirth)", { inputPriority: 1, cooldown: REBIRTH_CD,
  updateBuffs: () => { applyCurrent(ABYSSAL_REBIRTH, 6); dreamweavers(IntroDreamweaver); } });
const Outro = cantaAction("Gentle Tentacles", { cast: Cast.Outro, endSkill: 0,
  updateBuffs: () => queueQTE(CANTARELLA_OUTRO)
});

const ESKILL_JOLT = new Action("Jolt", { endSkill: 0, node: Node.Skill, element: Attribute.Havoc,
  scaling: Scaling.Atk, type: Type.Basic, bullets: [{ hitFrame: 0, mv: 19881 }]});

const DIFFUSION_WINDOW = coordinatedBuff("Cantarella: Diffusion", 26, () => CANTARELLA_RESONATOR, ACTION_DIFFUSION);

const POISON = new Buff({
  name: "Inherent: Poison", maxStacks: 2, duration: 60 * 10,
  stats: [[Stat.DmgBonus, 6, Attribute.Havoc]], perStack: true,
});

const ABYSSAL_REBIRTH: Buff = new Buff({
  name: "Cantarella: Abyssal Rebirth", maxStacks: 6, duration: 60 * 25,
  updateGlobal: () => {
    if (!casting(Cast.Echo) || frozenStacks() <= 0 || !REBIRTH_ECHOES.claim()) return;
    removeStack(ABYSSAL_REBIRTH, 1);
    if (currentTeam().slot === currentMember()) addGain({ concerto: 600 });
    else setConcerto(concerto() + 600);
  },
});
const REBIRTH_ECHOES = new EchoRecord({ lostWith: ABYSSAL_REBIRTH });

const HAZY_DREAM = new Debuff({
  name: "Cantarella: Hazy Dream",
  duration: 60 * 6.5,
  hitGlobal: () => {
    if (stacksOfEnemy(HAZY_DREAM) <= 0) return;
    if (runningAction(ESKILL_JOLT) || currentCast().field || isType(Subtype.Coordinated) || isType(Type.Utility) ||
      !currentHit().mv) return;
    if (runningAnyOf(HECATE_ACTIONS)) return;
    revokeEnemy(HAZY_DREAM);
    if (currentTeam().slot.resonator === CANTARELLA_RESONATOR) queue(ESKILL_JOLT);
  },
});

const CANTARELLA_OUTRO = new Buff({
  name: "Cantarella: Outro",
  duration: 60 * 14,
  stats: [[Stat.Amp, 20, Attribute.Havoc], [Stat.Amp, 25, Type.Skill]],
  lostOnSwap: true,
});

const CA_INHERENT_1 = new Inherent({
  name: "Inherent: \"Cure\"",
  stats: [[Stat.HealingBonus, 20]],
});
const CA_INHERENT_2 = new Inherent({
  name: "Inherent: \"Poison\"",
  grants: [{ on: onCast(Cast.Echo), buff: POISON }],
});

const CANTARELLA_TALENTS = new Talent({
  name: "Cantarella: Talents",
  stats: [[Stat.CritRate, 8], [Stat.BonusAtk, 11.9999997]],
});

const CANTARELLA_RESONATOR = new Resonator({
  id: 1607,
  body: Body.FemaleXL,
  release: 2.2,
  name: "Cantarella",
  stats: [[Stat.BaseHp, 11600], [Stat.BaseAtk, 400], [Stat.BaseDef, 1099.998]],
  matrix: matrix("Cantarella", 25),
  talent: CANTARELLA_TALENTS,
  inherent1: CA_INHERENT_1,
  inherent2: CA_INHERENT_2,
  element: Attribute.Havoc,
  weapon: WeaponType.Rectifier,
  color: "#896fd6",
  actions: [BA1, BA1.swapIn(), BA2, BA3, MA, MA.swapIn(), EHA, FBA1, FBA1.swapIn(), FBA2,
    FBA2.onInput(Input.SwapIn, { holds: [MIRAGE, STING_NEXT[0]!] }), FBA3,
    FBA3.onInput(Input.SwapIn, { holds: [MIRAGE, STING_NEXT[1]!] }), Skill, ESkill, FSkill, Liberation, Intro,
    IntroRebirth, EIntro, EIntroRebirth, Outro],
  maxEnergy: 12500,
  maxForte1: 5,
  maxForte2: 3,

  updateBuffs: () => {
    const sting = [FBA1, FBA2, FBA3].findIndex((a) => runningAction(a));
    if (sting >= 0) STING_NEXT.forEach((b, i) => (i === sting ? applyCurrent(b, 1) : revokeCurrent(b)));
  },

});

const CA_S1 = new Sequence({
  name: "Cantarella S1: Embrace the Endless Waves",
  updateBuffs: () => {
    if (runningAction(Skill) || runningAction(ESkill) || runningAction(FSkill)) addGain({ forte1: 1 });
  },
  applyStats: () => {
    if (runningAction(Skill) || runningAction(ESkill) || runningAction(FSkill)) addStat(Stat.MulMv, 50);
  },
});

const CA_S2 = new Sequence({
  name: "Cantarella S2: Surrender to the Illusive Reverie",
  grants: [{ on: onAction(Liberation), buff: HAZY_DREAM, to: BuffTarget.Enemy, onHit: true }],
  applyStats: () => { if (runningAction(ESKILL_JOLT)) addStat(Stat.MulMv, 245); },
});

const CA_S3 = new Sequence({
  name: "Cantarella S3: Gaze into the Abyss",
  applyStats: () => { if (runningAction(Liberation)) addStat(Stat.MulMv, 370); },
  grants: [{ on: onAction(Liberation), buff: MIRAGE }],
});

const CA_S4 = new Sequence({ name: "Cantarella S4: Behold Your Own Soul" });

const CA_S5 = new Sequence({ name: "Cantarella S5: Rest in Your Reflection" });

const FALL_DEEPER = new Buff({
  name: "Cantarella S6: Fall, Fall... and Fall Deeper into the Dream",
  duration: 60 * 10,
  stats: [[Stat.DefIgnore, 30]],
});
const CA_S6 = new Sequence({
  name: "Cantarella S6: Fall, Fall... and Fall Deeper into the Dream",
  applyStats: () => { if (runningAction(FBA1) || runningAction(FBA2) || runningAction(FBA3)) addStat(Stat.MulMv, 80); },
  grants: [{ on: onAction(Liberation), buff: FALL_DEEPER }],
});

const CA_SEQUENCES = [CA_S1, CA_S2, CA_S3, CA_S4, CA_S5, CA_S6];

const FBA123 = new ActionGroup([FBA1, FBA2, FBA3]);
const BA123 = new ActionGroup([BA1, BA2, BA3]);

const CA_ROTATION = new Rotation([
  IntroRebirth, BA3, Skill.insta(), LORELEI.commit(0, DODGE), 
  FALLACY, HERON.insta(DODGE), NM_CROWNLESS.insta(DODGE), HECATE, Liberation,
  EHA, FBA1, ESkill, FBA1, FBA2, FSkill, Outro,
]);

export const CANTARELLA = new Loadout({
  id: 16071,
  resonator: CANTARELLA_RESONATOR,
  weapons: [WHISPERS_OF_SIRENS, COSMIC_RIPPLES, NEW_STD_RECTIFIER, STRINGMASTER, LETHEAN_ELEGY, RIME_DRAPED_SPROUTS,
    AUGMENT, RADIANT_DAWN],
  echoes: new Echoes({
    sets: [
    new EchoLoadout(LORELEI_MAINSLOT, MIDNIGHT_VEIL_5PC),
    new EchoLoadout(FALLACY_MAINSLOT, REJUV_5PC),
    new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC),
    new EchoLoadout(HECATE_MAINSLOT, EMPYREAN_ANTHEM_5PC),
  ],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Havoc3, Mainstat.ATK1),
    substats: substats(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Skill),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
      Substat.Skill, Substat.Heavy),
  }),
  rotation: CA_ROTATION,
  sequences: CA_SEQUENCES,
});

// her real 43311 build: resonator + talents + both Inherent Skills, viable weapons, and three real
// echo choices sharing Impermanence Heron as mainslot — Midnight Veil, Rejuvenating Glow, Moonlit
// Clouds — all automatically iterated (see gear.ts's own EchoLoadout)
// export const CANTARELLA_MDPS = new Loadout({
//   id: 16072,
//   resonator: CANTARELLA_RESONATOR,
//   weapons: [WHISPERS_OF_SIRENS, COSMIC_RIPPLES, NEW_STD_RECTIFIER, STRINGMASTER, LETHEAN_ELEGY, RIME_DRAPED_SPROUTS,
//   AUGMENT, RADIANT_DAWN],
//   echoes: new Echoes({
//     sets: [
//     new EchoLoadout(NM_CROWNLESS_MAINSLOT, HAVOC_ECLIPSE_5PC),
//   ],
//     mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Havoc3,
//     Mainstat.ATK1),
//     substats: substats(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
//     Substat.Skill),
//     highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Basic, Substat.FlatAtk,
//     Substat.Skill, Substat.Heavy),
//   }),
//   // same ER 3-cost her support build carries: her own bar wants more than a spread holds
//   rotation: {},
//   sequences: CA_SEQUENCES,
// });
