import { Stat, Attribute, WeaponType, Type, Cast, Input, Node, Scaling, Position, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { applied, casting, currentCast, triggeredAction, runningAction, currentTeam, isActive, runningAnyOf, both, onInflict, onApplied, chainAs, previousPress, queue, queueOn, applyCurrent, applyEnemy, applyTeam, consume, isHeld, maxStackIncrease, removeStack, revokeCurrent, stacksOfEnemy, leftOnTeam, forte1, setForte1, setForte2, addStat, frozenStacks, dodging } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { SWAP, ActionGroup, Action } from "../../engine/def/action.js";
import { START, START_LAST } from "../../engine/def/markers.js";
import { tuneBreak, SWORD_BREAK } from "../../engine/def/tunebreak.js";
import { HAVOC_BANE, anyNegativeStatusInflicted } from "../../engine/def/status.js";
import { AZURE_OATH, EMERALD_SENTENCE } from "../../weapons/sword.js";
import { EMERALD_OF_GENESIS } from "../../weapons/standard.js";
import { LUMINGLOSS } from "../../weapons/battlepass.js";
import { THOUSAND_PUPPET_PAVILION_MAINSLOT, FEATHERED_TRACE_5PC, THOUSAND_PUPPET_PAVILION } from "../../echoes/mengzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { timedAs } from "../timed.js";
import FRAMES from "../../../import/1610.json" with { type: "json" };

const timed = timedAs({ forte2: null });

function yangyangAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Havoc, scaling: Scaling.Atk, ...def });
}

const AZURE_STANCE = new Buff({ name: "Xuanling: Azure Sword Stance" });
const FEATHER_STANCE = new Buff({ name: "Xuanling: Feather Sword Stance" });
const HARK_THE_WIND = new Buff({ name: "Xuanling: Hark the Wind", duration: 60 * 12 });

const FLOW = {
  updateDebuffs: () => {
    if (!isHeld(ONE_WITH_THE_WIND)) return;
    applyEnemy(HAVOC_BANE, 6);
    revokeCurrent(ONE_WITH_THE_WIND);
  },
  updateBuffs: () => {
    if (!isHeld(VOICE_UPON_VOICE)) return;
    queue(ShadowOfXuanling);
    revokeCurrent(VOICE_UPON_VOICE);
  },
};
const FLOW_CONSUME = { updateDebuffs: () => consume(HAVOC_BANE, 1) };

const BA_A1 = yangyangAction("Azure Sword Stance 1", timed(FRAMES["1610001 AM_Attack01_01"],
  { cast: Cast.Basic, castPosition: Position.Grounded, holds: AZURE_STANCE }));
const MA_A = yangyangAction("Azure Sword Stance Plunge", timed(FRAMES["1610031 AM_AirAttack_End01 midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, holds: AZURE_STANCE, endPosition: Position.Grounded }));
const BA_A2 = yangyangAction("Azure Sword Stance 2", timed(FRAMES["1610002 AM_Attack01_02"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA_A1, MA_A], holds: AZURE_STANCE }));
const DC_A = yangyangAction("Azure Sword Stance 2", timed(FRAMES["1610041 AM_Attack01_02_LimitDodge"],
  { cast: Cast.DodgeCounter, holds: AZURE_STANCE }));
const BA_A3 = yangyangAction("Azure Sword Stance 3", timed(FRAMES["1610003 AM_Attack01_03"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA_A2, DC_A], holds: AZURE_STANCE }));
const BA_A4 = yangyangAction("Azure Sword Stance 4", timed(FRAMES["1610004 AM_Attack01_04"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA_A3], holds: AZURE_STANCE,
  bullets: [{ hit: 3, updateDebuffs: () => applyEnemy(HAVOC_BANE, isHeld(XL_S3) ? 2 : 1) }] }));

const BA_F1 = yangyangAction("Feather Sword Stance 1", timed(FRAMES["1610101 AM_Attack02_01"],
  { cast: Cast.Basic, castPosition: Position.Grounded, holds: FEATHER_STANCE, lacks: [AZURE_STANCE, HARK_THE_WIND] }));
const MA_F = yangyangAction("Feather Sword Stance Plunge", timed(FRAMES["1610031 AM_AirAttack_End01 midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, holds: FEATHER_STANCE, lacks: AZURE_STANCE,
  endPosition: Position.Grounded }));
const BA_F2 = yangyangAction("Feather Sword Stance 2", timed(FRAMES["1610102 AM_Attack02_02"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA_F1, MA_F], holds: FEATHER_STANCE }));
const DC_F = yangyangAction("Feather Sword Stance 2", timed(FRAMES["1610141 AM_Attack02_02_LimitDodge"],
  { cast: Cast.DodgeCounter, holds: FEATHER_STANCE }));
const BA_F3 = yangyangAction("Feather Sword Stance 3", timed(FRAMES["1610103 AM_Attack02_03"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA_F2, DC_F], holds: FEATHER_STANCE }));
const BA_F4 = yangyangAction("Feather Sword Stance 4", timed(FRAMES["1610104 AM_Attack02_04"],
  { cast: Cast.Basic, inputPriority: 1, after: [BA_F3], holds: FEATHER_STANCE,
  bullets: [{ hit: 3, updateDebuffs: () => applyEnemy(HAVOC_BANE, isHeld(XL_S3) ? 2 : 1) }] }));

const SwitchAzure = yangyangAction("Sword Stance Switch: Azure", timed(FRAMES["1610151 AM_Skill01"],
  { cast: Cast.Skill, after: [BA_F1, BA_F2,
  BA_F3, BA_F4, DC_F], minForte1: 1, holds: FEATHER_STANCE, type: Type.Heavy, updateBuffs: () => {
    revokeCurrent(FEATHER_STANCE);
    applyCurrent(AZURE_STANCE, 1);
  } }));
const SwitchFeather = yangyangAction("Sword Stance Switch: Feather", timed(FRAMES["1610051 AM_Skill02"],
  { cast: Cast.Skill, after: [BA_A1, BA_A2,
  BA_A3, BA_A4, DC_A], minForte1: 1, holds: AZURE_STANCE, type: Type.Heavy, updateBuffs: () => {
    revokeCurrent(AZURE_STANCE);
    applyCurrent(FEATHER_STANCE, 1);
  } }));

const FlowAzure = yangyangAction("Sword Stance Flow: Azure", timed(FRAMES["1610152 AM_Skill01_Sp"],
    { maxForte1: 0, holds: FEATHER_STANCE, node: Node.Forte, cast: Cast.Skill, type: Type.Heavy, castForte2: 1, ...FLOW,
    updateBuffs: () => {
    revokeCurrent(FEATHER_STANCE);
    applyCurrent(AZURE_STANCE, 1);
    FLOW.updateBuffs();
  }, bullets: [{ hit: 1, ...FLOW_CONSUME }] }));
const FlowFeather = yangyangAction("Sword Stance Flow: Feather", timed(FRAMES["1610052 AM_Skill02_Sp"],
    { maxForte1: 0, holds: AZURE_STANCE, node: Node.Forte, cast: Cast.Skill, type: Type.Heavy, castForte2: 1, ...FLOW,
    updateBuffs: () => {
    revokeCurrent(AZURE_STANCE);
    applyCurrent(FEATHER_STANCE, 1);
    FLOW.updateBuffs();
  }, bullets: [{ hit: 1, ...FLOW_CONSUME }] }));

const HeavyAzure = yangyangAction("Azure Sword Stance", timed(FRAMES["1610021 AM_Hold01_Sp"],
    { cast: Cast.Heavy, minForte2: 2, holds: AZURE_STANCE, node: Node.Forte, updateBuffs: () => {
    if (isHeld(BATED_BREATH_CD)) return;
    applyCurrent(BATED_BREATH, 1);
    applyCurrent(BATED_BREATH_CD, 1);
  }, castForte2: -2, bullets: [{ hitFrame: 50, element: null, type: null, subtype: null,
    updateDebuffs: () => applyEnemy(HAVOC_BANE, isHeld(XL_S3) ? 3 : 2) }] }));
const HeavyFeather = yangyangAction("Feather Sword Stance", timed(FRAMES["1610121 AM_Hold02_Sp"],
    { cast: Cast.Heavy, castPosition: Position.Grounded, minForte2: 2, holds: FEATHER_STANCE,
    endPosition: Position.Midair, node: Node.Forte, updateBuffs: () => {
    if (isHeld(STREAMING_STORM_CD)) return;
    applyCurrent(STREAMING_STORM, 1);
    applyCurrent(STREAMING_STORM_CD, 1);
  }, bullets: [{ hitFrame: 34, element: null, type: null, subtype: null, updateDebuffs: () => applyEnemy(HAVOC_BANE,
    isHeld(XL_S3) ? 3 : 2) }] }));
const FeatherFall = yangyangAction("Feather Fall", timed([FRAMES["1610132 AM_AirAttack_Start_Sp"],
  FRAMES["1610132 AM_AirAttack_End_Sp midair"]], { cast: Cast.Basic, inputPriority: 1, castPosition: Position.Midair,
  minForte2: 2, holds: FEATHER_STANCE, lacks: AZURE_STANCE, endPosition: Position.Grounded, node: Node.Forte,
  type: Type.Heavy, castForte2: -2, updateBuffs: () => applyCurrent(HARK_THE_WIND, 1) }));
const HiB1 = yangyangAction("Havoc in Bloom 1", timed(FRAMES["1610133 AM_Attack02_Sp01"],
  { cast: Cast.Basic, castPosition: Position.Grounded, holds: HARK_THE_WIND, lacks: AZURE_STANCE, node: Node.Forte,
  type: Type.Heavy }));
const HiB2 = yangyangAction("Havoc in Bloom 2", timed(FRAMES["1610134 AM_Attack02_Sp02"],
  { cast: Cast.Basic, inputPriority: 1, after: [HiB1], holds: HARK_THE_WIND, node: Node.Forte, type: Type.Heavy }));
const HiB3 = yangyangAction("Havoc in Bloom 3", timed(FRAMES["1610135 AM_Attack02_Sp03"],
  { cast: Cast.Basic, inputPriority: 1, after: [HiB2], holds: HARK_THE_WIND, node: Node.Forte, type: Type.Heavy,
  updateBuffs: () => revokeCurrent(HARK_THE_WIND) }));

const Lib = yangyangAction("Hush of a Thousand Voices", timed(FRAMES["1610299 AM_Burst01"], { cast: Cast.Liberation,
  cooldown: 60 * 25, type: Type.Heavy, castForte2: 1, updateBuffs: () => applyCurrent(VOICE_UPON_VOICE, 1),
  bullets: [{ hit: 1, updateDebuffs: () => applyEnemy(HAVOC_BANE, currentTeam()
      .enemyMax(HAVOC_BANE)) }] }));
const ShadowOfXuanling = yangyangAction("Liberation - Shadow of Xuanling", { totalFrames: 12, node: Node.Liberation,
  type: Type.Heavy, bullets: [{ hitFrame: 12, commitFrame: 0, mv: 33798 }]});
const ShadowUnfaltering = yangyangAction("Liberation - Shadow of Xuanling: Unfaltering (S1)",
  { type: Type.Heavy, bullets: [{ hitFrame: 0, mv: 33798 }] });
const ShadowStrungNotes = yangyangAction("Liberation - Shadow of Xuanling: Strung Notes (S2)",
  { type: Type.Heavy, bullets: [{ hitFrame: 0, mv: 33798 }] });
const ShadowWitheredWood = yangyangAction("Liberation - Shadow of Xuanling: Still as Withered Wood (S6)",
  { type: Type.Heavy, bullets: [{ hitFrame: 0, mv: 33798 }] });

const INTRO = timed(FRAMES["1610201 AM_SkillQte01"],
  { cast: Cast.Intro, bullets: [{ hit: 1, updateDebuffs: () => applyEnemy(HAVOC_BANE, 1) }], castForte2: 1 });
const IntroAzure = yangyangAction("Skybound Feather (Azure)", { qteFrames: 32, ...INTRO, lacks: FEATHER_STANCE,  });
const IntroFeather = yangyangAction("Skybound Feather (Feather)", { qteFrames: 32, ...INTRO, holds: FEATHER_STANCE,  });
const INTROS = new Set<Action>([IntroAzure, IntroFeather]);
const Outro = yangyangAction("As the Wind Wills", { cast: Cast.Outro, totalFrames: 0, type: Type.Outro,
  bullets: [{ hitFrame: 0, mv: 30000 }],
  updateBuffs: () => applyTeam(TONAL_SWITCH, 1)
});

const FEATHER_HEAVIES: Action[] = [HeavyFeather, FeatherFall, HiB1, HiB2, HiB3];
const OATH_ACTIONS = new Set<Action>([HeavyAzure, ...FEATHER_HEAVIES]);
const STORM_ACTIONS = new Set<Action>(FEATHER_HEAVIES);

const FEATHERED_OATH = new Buff({
  name: "Xuanling: Feathered Oath", maxStacks: 6, duration: 60 * 4,
  applyStats: () => { if (runningAnyOf(OATH_ACTIONS)) addStat(Stat.CritDmg, 25 * frozenStacks()); },
});

const BATED_BREATH_CD = new Buff({ duration: 60 * 25 });
const STREAMING_STORM_CD = new Buff({ duration: 60 * 25 });

const BATED_BREATH = new Buff({
  name: "Xuanling: Bated Breath",
  stats: [[Stat.CritDmg, 160]], when: () => runningAction(HeavyAzure),
  afterAction: () => {
    if (runningAction(HeavyAzure)) revokeCurrent(BATED_BREATH);
  },
});

const STREAMING_STORM = new Buff({
  name: "Xuanling: Streaming Storm",
  duration: 60 * 15,
  stats: [[Stat.CritDmg, 160]], when: () => runningAnyOf(STORM_ACTIONS),
  afterAction: () => {
    if (runningAction(HiB3)) revokeCurrent(STREAMING_STORM);
  },
});

const WINDBOUND = new Buff({ name: "Xuanling: Windbound", maxStacks: 6 });
const WINDBOUND_ICD = new Buff({ duration: 60 });
const OATH_ICD = new Buff({ duration: 60 });
const ONE_WITH_THE_WIND = new Buff({ name: "Xuanling: One with the Wind" });

const VOICE_UPON_VOICE = new Buff({ 
  name: "Xuanling: Voice upon Voice" 
});

const TONAL_SWITCH = new Buff({
  name: "Xuanling: Tonal Switch",
  duration: 60 * 20,
  grants: [{
    on: both(onInflict(HAVOC_BANE), () => currentTeam().slot.resonator !== XUANLING_RESONATOR),
    buff: (): Buff => TONAL_SWITCH_AMP,
  }],
});
const TONAL_SWITCH_AMP = new Buff({
  name: "Xuanling: Outro",
  duration: () => leftOnTeam(TONAL_SWITCH) || 60 * 20,
  stats: [[Stat.Amp, 20, Attribute.Havoc]],
});

const isFlow = (): boolean => runningAction(FlowAzure) || runningAction(FlowFeather);

const XL_S1 = new Sequence({
  name: "Xuanling S1: At the Wind's Breath, the Blossoms Wake",
  updateBuffs: () => { if (isFlow()) queue(ShadowUnfaltering); },
});

const STRUNG_NOTES = new Buff({
  name: "Xuanling S2: Strung Notes",
  updateBuffs: () => {
    if (!casting(Cast.Basic) || currentCast().node !== Node.Normal) return;
    revokeCurrent(STRUNG_NOTES);
    queue(ShadowStrungNotes);
  },
});
const XL_S2 = new Sequence({
  name: "Xuanling S2: River Carries Her Song Away",
  combatStart: () => { applyCurrent(STRUNG_NOTES, 1); setForte2(2); },
  applyStats: () => { if (runningAnyOf(OATH_ACTIONS)) addStat(Stat.DmgBonus, 100); },
});

const XL_S3 = new Sequence({
  name: "Xuanling S3: My Grief Follows You into the Clouds",
  updateDebuffs: () => { if (runningAnyOf(INTROS) || isFlow()) maxStackIncrease(HAVOC_BANE, 3); },
  applyStats: () => { if (runningAction(Lib)) addStat(Stat.Amp, 175); },
});

const A_LETTER_AND_MY_LONGING = new Buff({
  name: "Xuanling S4: Across the Miles, a Letter and My Longing",
  duration: 60 * 20,
  stats: [[Stat.BonusAtk, 20]],
});
const XL_S4 = new Sequence({
  name: "Xuanling S4: Across the Miles, a Letter and My Longing",
  updateBuffs: () => {
    if (runningAnyOf(INTROS) || runningAction(SwitchAzure) || runningAction(SwitchFeather) || isFlow())
      applyTeam(A_LETTER_AND_MY_LONGING, 1);
  },
});

const XL_S5 = new Sequence({ name: "Xuanling S5: Take Wing. Take Wing." });

const VOICE_FLUX = new Buff({
  name: "Xuanling S6: Voice Flux",
  duration: 60 * 30,
  stats: [[Stat.DamageReduce, -40, Type.Heavy]],
});
const WITHERED_WOOD = new Buff({
  name: "Xuanling S6: Still as Withered Wood", maxStacks: 5, duration: 60 * 30,
  hitGlobal: () => {
    // never off its own Shadow: a marker that inflicts on any hit (Chisa's Snare) would chain them
    if (!isActive() || isHeld(WITHERED_WOOD_ICD) || runningAction(ShadowWitheredWood) ||
      !anyNegativeStatusInflicted() || triggeredAction()) return;
    applyCurrent(WITHERED_WOOD_ICD, 1);
    removeStack(WITHERED_WOOD, 1);
    queueOn(XUANLING_RESONATOR, ShadowWitheredWood);
  },
});
const WITHERED_WOOD_CD = new Buff({ duration: 60 * 25 });
const WITHERED_WOOD_ICD = new Buff({ duration: 60 });
const XL_S6 = new Sequence({
  name: "Xuanling S6: Let the Azure Keep Its Light",
  // `onApplied`, not `onInflict`: Chisa's marker takes the credit for the Bane laid on her hits
  grants: [{ on: onApplied(HAVOC_BANE), buff: VOICE_FLUX }],
  // in `afterAction`, so the Flow that opens it doesn't spend a charge on its own Bane
  afterAction: () => {
    if (isFlow() && !isHeld(WITHERED_WOOD_CD)) {
      applyCurrent(WITHERED_WOOD, 5);
      applyCurrent(WITHERED_WOOD_CD, 1);
    }
  },
  applyStats: () => { if (runningAction(ShadowWitheredWood)) addStat(Stat.CritRate, 100); },
});

const XL_SEQUENCES = [XL_S1, XL_S2, XL_S3, XL_S4, XL_S5, XL_S6];

const XUANLING_INHERENT_1 = new Inherent({
  name: "Inherent: Unbroken Vow",
  applyStats: () => {
    const bane = stacksOfEnemy(HAVOC_BANE);
    if (bane === 0) return;
    addStat(Stat.Amp, bane <= 3 ? 10 * bane : 30 + 12 * Math.min(6, bane - 3));
  },
});

const XUANLING_INHERENT_2 = new Inherent({
  name: "Inherent: One Life, One Blade",
  hitGlobal: () => {
    if (isHeld(WINDBOUND_ICD) || !applied(HAVOC_BANE) || isHeld(ONE_WITH_THE_WIND)) return;
    applyCurrent(WINDBOUND_ICD, 1);
    if (applyCurrent(WINDBOUND, 1) < 6) return;
    revokeCurrent(WINDBOUND);
    applyCurrent(ONE_WITH_THE_WIND, 1);
  },
});

const XUANLING_TALENTS = new Talent({
  name: "Xuanling: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.CritRate, 8]],
});

export const XUANLING_RESONATOR = new Resonator({
  id: 1610,
  body: Body.FemaleM,
  release: 3.5,
  name: "Xuanling",
  altName: "Yangyang: Xuanling",
  stats: [[Stat.BaseHp, 11025], [Stat.BaseAtk, 425], [Stat.BaseDef, 1148.8868]],
  talent: XUANLING_TALENTS,
  inherent1: XUANLING_INHERENT_1,
  inherent2: XUANLING_INHERENT_2,
  element: Attribute.Havoc,
  weapon: WeaponType.Sword,
  color: "#40b1e5",
  actions: [BA_A1, BA_A1.swapIn(), BA_A2, BA_A3, BA_A4, MA_A, MA_A.swapIn(), DC_A, BA_F1, BA_F1.onInput(Input.SwapIn,
    timed(FRAMES["1610101 AM_Attack02_01"], { castPosition: Position.Grounded, holds: FEATHER_STANCE,
      lacks: AZURE_STANCE })), BA_F2, BA_F3,
    BA_F4, MA_F, MA_F.swapIn(), DC_F, SwitchAzure, SwitchFeather, FlowAzure, FlowFeather, HeavyAzure, HeavyFeather,
    FeatherFall, FeatherFall.swapIn(), HiB1, HiB2, HiB3, Lib, IntroAzure, IntroFeather, Outro,
    tuneBreak(90, 89, [0, 90], [0, 70], SWORD_BREAK)],
  maxEnergy: 12500,
  forteScale: [0.01, 1, 1],
  maxForte1: 10000,
  maxForte2: 2,

  hitGlobal: () => {
    if (isHeld(OATH_ICD) || !applied(HAVOC_BANE)) return;
    applyCurrent(OATH_ICD, 1);
    applyCurrent(FEATHERED_OATH, 1);
  },

  combatStart: () => {
    setForte1(10000);
    applyCurrent(AZURE_STANCE, 1);
  },

  applyStats: () => {
    if (currentCast().node === Node.Normal && forte1() > 0) addStat(Stat.ER, 20);
  },
  updateBuffs: () => {
    if (dodging() && isHeld(HARK_THE_WIND)) chainAs(previousPress());
  },

});

const BA_F1234 = new ActionGroup([BA_F1, BA_F2, BA_F3, BA_F4]);
const BA_A1234 = new ActionGroup([BA_A1, BA_A2, BA_A3, BA_A4]);
const HiB123 = new ActionGroup([HiB1, HiB2, HiB3]);

const XUANLING_ROTATION = new Rotation([
  START, BA_A1.insta(), SwitchFeather.insta(), SWAP,

  IntroFeather, BA_F1234, FlowAzure, HeavyAzure,
  Lib, FlowFeather, THOUSAND_PUPPET_PAVILION, HeavyFeather, FeatherFall, HiB123,
  Outro,
]);

const XUANLING_ROTATION_S2 = new Rotation([
  START, BA_A1.insta(), HeavyAzure, BA_A1.insta(), SwitchFeather.insta(), SWAP,

  IntroFeather, BA_F1234, FlowAzure, HeavyAzure,
  Lib, FlowFeather, THOUSAND_PUPPET_PAVILION, HeavyFeather, FeatherFall, HiB123,
  Outro,
]);

const XUANLING_ECHOES = [
  new EchoLoadout(THOUSAND_PUPPET_PAVILION_MAINSLOT, FEATHERED_TRACE_5PC),
];

export const XUANLING = new Loadout({
  id: 16101,
  resonator: XUANLING_RESONATOR,
  weapons: [AZURE_OATH, EMERALD_OF_GENESIS, EMERALD_SENTENCE, LUMINGLOSS],
  echoes: new Echoes({
    sets: XUANLING_ECHOES,
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Havoc3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.Heavy, Substat.AtkPct, Substat.FlatAtk,
      Substat.Basic),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.Heavy, Substat.AtkPct, Substat.FlatAtk,
      Substat.Basic, Substat.Liberation),
  }),
  rotation: { 0: XUANLING_ROTATION, 2: XUANLING_ROTATION_S2 },
  sequences: XL_SEQUENCES,
});
