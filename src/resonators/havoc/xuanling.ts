import { Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { applied, casting, currentCast, triggeredAction, runningAction, currentTeam, isActive, runningAnyOf, both, onInflict, onApplied, chainAs, previousPress, queue, queueOn, applyCurrent, applyEnemy, applyTeam, consume, isHeld, maxStackIncrease, removeStack, revokeCurrent, stacksOfEnemy, leftOnTeam, forte1, setForte1, setForte2, addStat, frozenStacks } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { SWAP, ActionGroup, Action, SUCCESSFUL_DODGE } from "../../engine/def/action.js";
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

const BA_A1 = yangyangAction("Basic - Azure Sword Stance 1", { input: Input.Basic, castPosition: Position.Grounded,
  holds: AZURE_STANCE, animFrames: 19, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 14, mv: 4772, energy: 75, concerto: 150, offtune: 2400, forte1: -1200 }]});
const MA_A = yangyangAction("Mid-air - Azure Sword Stance Plunge", { castStamina: -3000, input: Input.Basic,
  castPosition: Position.Midair,
  holds: AZURE_STANCE, endPosition: Position.Grounded, animFrames: 53, animPriority: { 53: 2 }, castPriority: 6,
  node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [{ hitFrame: 34, mv: 9861, energy: 155,
    concerto: 310,
  offtune: 4960, forte1: -1200 }]});
const BA_A2 = yangyangAction("Basic - Azure Sword Stance 2", { input: Input.Basic, inputPriority: 1,
  after: [BA_A1, MA_A], holds: AZURE_STANCE, animFrames: 44, castPriority: 2, node: Node.Normal, cast: Cast.Basic,
  type: Type.Basic, bullets: [
    { hitFrame: 6, mv: 2014, energy: 32, concerto: 64, offtune: 1013, forte1: -480 },
    { hitFrame: 15, mv: 2014, energy: 32, concerto: 64, offtune: 1013, forte1: -480 },
    { hitFrame: 37, mv: 6041, energy: 95, concerto: 190, offtune: 3039, forte1: -1440 },
  ]});
const DC_A = yangyangAction("Dodge Counter - Azure Sword Stance 2", { inputPriority: 10, input: Input.Basic,
  after: [SUCCESSFUL_DODGE],
  holds: AZURE_STANCE, animFrames: 44, animPriority: { 0: 2 }, castPriority: 8, node: Node.Normal,
  cast: Cast.DodgeCounter, type: Type.Basic, bullets: [
    { hitFrame: 6, mv: 3923, energy: 62, concerto: 124, offtune: 1973, forte1: -480 },
    { hitFrame: 15, mv: 3923, energy: 62, concerto: 124, offtune: 1973, forte1: -480 },
    { hitFrame: 37, mv: 11767, energy: 185, concerto: 370, offtune: 5919, forte1: -1440 },
  ]});
const BA_A3 = yangyangAction("Basic - Azure Sword Stance 3", { input: Input.Basic, inputPriority: 1,
  after: [BA_A2, DC_A], holds: AZURE_STANCE, animFrames: 43, castPriority: 2, node: Node.Normal, cast: Cast.Basic,
  type: Type.Basic, bullets: [
    { hitFrame: 14, mv: 3021, energy: 48, concerto: 95, offtune: 1520, forte1: -780 },
    { hitFrame: 35, mv: 7048, energy: 111, concerto: 222, offtune: 3545, forte1: -1820 },
  ]});
const BA_A4 = yangyangAction("Basic - Azure Sword Stance 4", { input: Input.Basic, inputPriority: 1, after: [BA_A3],
  holds: AZURE_STANCE,
  animFrames: 76, castPriority: 2,
  node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 12, mv: 1857, energy: 30, concerto: 59, offtune: 934, forte1: -480 },
    { hitFrame: 21, mv: 1857, energy: 30, concerto: 59, offtune: 934, forte1: -480 },
    { hitFrame: 41, mv: 14849, energy: 234, concerto: 467, offtune: 7469, forte1: -3840,
      updateDebuffs: () => applyEnemy(HAVOC_BANE, isHeld(XL_S3) ? 2 : 1) },
  ],
});

const BA_F1 = yangyangAction("Basic - Feather Sword Stance 1", { input: Input.Basic, castPosition: Position.Grounded,
  holds: FEATHER_STANCE, lacks: [AZURE_STANCE, HARK_THE_WIND], animFrames: 33, castPriority: 2, node: Node.Normal,
  cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 16, mv: 3977, energy: 63, concerto: 125, offtune: 2000, forte1: -600 },
    { hitFrame: 27, mv: 3977, energy: 63, concerto: 125, offtune: 2000, forte1: -600 },
  ]});
const MA_F = yangyangAction("Mid-air - Feather Sword Stance Plunge", { castStamina: -3000, input: Input.Basic,
  castPosition: Position.Midair, holds: FEATHER_STANCE, lacks: AZURE_STANCE, endPosition: Position.Grounded,
  animFrames: 53, animPriority: { 53: 2 }, castPriority: 6, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 34, mv: 9861, energy: 155, concerto: 310, offtune: 4960, forte1: -1200 }]});
const BA_F2 = yangyangAction("Basic - Feather Sword Stance 2", { input: Input.Basic, inputPriority: 1,
  after: [BA_F1, MA_F], holds: FEATHER_STANCE, animFrames: 42, castPriority: 2, node: Node.Normal, cast: Cast.Basic,
  type: Type.Basic, bullets: [
    { hitFrame: 12, mv: 3356, energy: 53, concerto: 106, offtune: 1688, forte1: -800 },
    { hitFrame: 20, commitFrame: 12, mv: 3356, energy: 53, concerto: 106, offtune: 1688, forte1: -800 },
    { hitFrame: 29, commitFrame: 12, mv: 3356, energy: 53, concerto: 106, offtune: 1688, forte1: -800 },
  ]});
const DC_F = yangyangAction("Dodge Counter - Feather Sword Stance 2", { inputPriority: 10, input: Input.Basic,
  after: [SUCCESSFUL_DODGE],
  holds: FEATHER_STANCE, animFrames: 42, animPriority: { 0: 2 }, castPriority: 8, node: Node.Normal,
  cast: Cast.DodgeCounter, type: Type.Basic, bullets: [
    { hitFrame: 12, mv: 6537, energy: 103, concerto: 206, offtune: 3288, forte1: -800 },
    { hitFrame: 20, commitFrame: 12, mv: 6537, energy: 103, concerto: 206, offtune: 3288, forte1: -800 },
    { hitFrame: 29, commitFrame: 12, mv: 6537, energy: 103, concerto: 206, offtune: 3288, forte1: -800 },
  ]});
const BA_F3 = yangyangAction("Basic - Feather Sword Stance 3", { input: Input.Basic, inputPriority: 1,
  after: [BA_F2, DC_F], holds: FEATHER_STANCE, animFrames: 33, castPriority: 2, node: Node.Normal, cast: Cast.Basic,
  type: Type.Basic, bullets: [
    { hitFrame: 16, mv: 1486, energy: 24, concerto: 47, offtune: 748, forte1: -2600 },
    { hitFrame: 16, mv: 743, energy: 12, concerto: 24, offtune: 374 },
    { hitFrame: 25, commitFrame: 16, mv: 743, energy: 12, concerto: 24, offtune: 374 },
    { hitFrame: 34, commitFrame: 16, mv: 743, energy: 12, concerto: 24, offtune: 374 },
    { hitFrame: 54, commitFrame: 16, mv: 3714, energy: 59, concerto: 117, offtune: 1868 },
  ]});
const BA_F4 = yangyangAction("Basic - Feather Sword Stance 4", { input: Input.Basic, inputPriority: 1, after: [BA_F3],
  holds: FEATHER_STANCE,
  animFrames: 93, castPriority: 2,
  node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 50, mv: 7158, energy: 113, concerto: 225, offtune: 3600, forte1: -1440 },
    { hitFrame: 52, mv: 7158, energy: 113, concerto: 225, offtune: 3600, forte1: -1440 },
    { hitFrame: 54, mv: 9543, energy: 150, concerto: 300, offtune: 4800, forte1: -1920,
      updateDebuffs: () => applyEnemy(HAVOC_BANE, isHeld(XL_S3) ? 2 : 1) },
  ],
});

const SwitchAzure = yangyangAction("Skill - Sword Stance Switch: Azure", { input: Input.Skill, after: [BA_F1, BA_F2,
  BA_F3, BA_F4, DC_F], minForte1: 1, holds: FEATHER_STANCE, animFrames: 59, animPriority: { 46: 2 }, castPriority: 4,
  node: Node.Skill, cast: Cast.Skill, type: Type.Heavy, bullets: [
    { hitFrame: 22, mv: 6995, energy: 110, concerto: 220, offtune: 3519 },
    { hitFrame: 41, mv: 1555, energy: 25, concerto: 49, offtune: 782 },
    { hitFrame: 50, commitFrame: 41, mv: 1555, energy: 25, concerto: 49, offtune: 782 },
    { hitFrame: 59, commitFrame: 41, mv: 1555, energy: 25, concerto: 49, offtune: 782 },
  ],
  updateBuffs: () => {
    revokeCurrent(FEATHER_STANCE);
    applyCurrent(AZURE_STANCE, 1);
  },
});
const SwitchFeather = yangyangAction("Skill - Sword Stance Switch: Feather", { input: Input.Skill, after: [BA_A1, BA_A2,
  BA_A3, BA_A4, DC_A], minForte1: 1, holds: AZURE_STANCE, animFrames: 44, animPriority: { 44: 2 }, castPriority: 4,
  node: Node.Skill, cast: Cast.Skill, type: Type.Heavy, bullets: [
    { hitFrame: 28, mv: 3356, energy: 53, concerto: 106, offtune: 1688 },
    { hitFrame: 36, commitFrame: 28, mv: 3356, energy: 53, concerto: 106, offtune: 1688 },
    { hitFrame: 44, commitFrame: 28, mv: 3356, energy: 53, concerto: 106, offtune: 1688 },
  ],
  updateBuffs: () => {
    revokeCurrent(AZURE_STANCE);
    applyCurrent(FEATHER_STANCE, 1);
  },
});

const FlowAzure = yangyangAction("Skill - Sword Stance Flow: Azure", { input: Input.Skill, maxForte1: 0,
  holds: FEATHER_STANCE,
  animFrames: 59, animPriority: { 46: 2 }, castPriority: 4,
  node: Node.Forte, cast: Cast.Skill, type: Type.Heavy, bullets: [
    { hitFrame: 22, mv: 6995, energy: 696, concerto: 600, offtune: 3519, ...FLOW_CONSUME },
    { hitFrame: 41, mv: 1555, energy: 155, concerto: 134, offtune: 782 },
    { hitFrame: 50, commitFrame: 41, mv: 1555, energy: 155, concerto: 134, offtune: 782 },
    { hitFrame: 59, commitFrame: 41, mv: 1555, energy: 155, concerto: 134, offtune: 782 },
  ], castForte2: 1,castForte1: 10000,
  ...FLOW,
  updateBuffs: () => {
    revokeCurrent(FEATHER_STANCE);
    applyCurrent(AZURE_STANCE, 1);
    FLOW.updateBuffs();
  },
});
const FlowFeather = yangyangAction("Skill - Sword Stance Flow: Feather", { input: Input.Skill, maxForte1: 0,
  holds: AZURE_STANCE,
  animFrames: 44, animPriority: { 44: 2 }, castPriority: 4,
  node: Node.Forte, cast: Cast.Skill, type: Type.Heavy, bullets: [
    { hitFrame: 28, mv: 3356, energy: 387, concerto: 334, offtune: 1688, ...FLOW_CONSUME },
    { hitFrame: 36, commitFrame: 28, mv: 3356, energy: 387, concerto: 334, offtune: 1688 },
    { hitFrame: 44, commitFrame: 28, mv: 3356, energy: 387, concerto: 334, offtune: 1688 },
  ], castForte2: 1, castForte1: 10000,
  ...FLOW,
  updateBuffs: () => {
    revokeCurrent(AZURE_STANCE);
    applyCurrent(FEATHER_STANCE, 1);
    FLOW.updateBuffs();
  },
});

const HeavyAzure = yangyangAction("Forte Heavy - Azure Sword Stance", { castStamina: -1000, input: Input.BasicHold,
  minForte2: 2,
  holds: AZURE_STANCE,
  animFrames: 105, animPriority: { 105: 2 }, castPriority: 4,
  node: Node.Forte, cast: Cast.Heavy, type: Type.Heavy, bullets: [
    { hitFrame: 50, element: null, type: null, subtype: null,
      updateDebuffs: () => applyEnemy(HAVOC_BANE, isHeld(XL_S3) ? 3 : 2) },
    { hitFrame: 52, mv: 13516, energy: 280, concerto: 450, offtune: 3200 },
    { hitFrame: 60, mv: 13516, energy: 280, concerto: 450, offtune: 3200 },
    { hitFrame: 70, mv: 18021, energy: 374, concerto: 600, offtune: 4266 },
  ],
  updateBuffs: () => {
    if (isHeld(BATED_BREATH_CD)) return;
    applyCurrent(BATED_BREATH, 1);
    applyCurrent(BATED_BREATH_CD, 1);
  },
  castForte2: -2,
});
const HeavyFeather = yangyangAction("Forte Heavy - Feather Sword Stance", { castStamina: -1000, input: Input.BasicHold,
  castPosition: Position.Grounded, minForte2: 2, holds: FEATHER_STANCE, endPosition: Position.Midair,
  animFrames: 45, castPriority: 4,
  node: Node.Forte, cast: Cast.Heavy, type: Type.Heavy, bullets: [
    { hitFrame: 34, element: null, type: null, subtype: null,
      updateDebuffs: () => applyEnemy(HAVOC_BANE, isHeld(XL_S3) ? 3 : 2) },
    { hitFrame: 36, mv: 2171, energy: 19, concerto: 47, offtune: 747 },
    { hitFrame: 45, mv: 19534, energy: 168, concerto: 420, offtune: 6718 },
  ],
  updateBuffs: () => {
    if (isHeld(STREAMING_STORM_CD)) return;
    applyCurrent(STREAMING_STORM, 1);
    applyCurrent(STREAMING_STORM_CD, 1);
  },
});
const FeatherFall = yangyangAction("Forte Mid-air - Feather Fall", { castStamina: -2000, input: Input.Basic,
  inputPriority: 1,
  castPosition: Position.Midair, minForte2: 2, holds: FEATHER_STANCE, lacks: AZURE_STANCE,
  endPosition: Position.Grounded,
  animFrames: 76, animPriority: { 76: 2 }, castPriority: 6,
  node: Node.Forte, cast: Cast.Basic, type: Type.Heavy, bullets: [
    { hitFrame: 10, mv: 1480, energy: 17, concerto: 42, offtune: 662 },
    { hitFrame: 19, commitFrame: 10, mv: 1480, energy: 17, concerto: 42, offtune: 662 },
    { hitFrame: 28, commitFrame: 10, mv: 1480, energy: 17, concerto: 42, offtune: 662 },
    { hitFrame: 58, mv: 6657, energy: 75, concerto: 186, offtune: 2976 },
  ],
  castForte2: -2,
  updateBuffs: () => applyCurrent(HARK_THE_WIND, 1),
});
const HiB1 = yangyangAction("Basic - Havoc in Bloom 1", { input: Input.Basic, castPosition: Position.Grounded,
  holds: HARK_THE_WIND, lacks: AZURE_STANCE, animFrames: 38, animPriority: { 44: 2 }, castPriority: 6, node: Node.Forte,
  cast: Cast.Basic, type: Type.Heavy, bullets: [
    { hitFrame: 14, mv: 3979, energy: 45, concerto: 112, offtune: 1779 },
    { hitFrame: 20, commitFrame: 14, mv: 3979, energy: 45, concerto: 112, offtune: 1779 },
    { hitFrame: 26, commitFrame: 14, mv: 3979, energy: 45, concerto: 112, offtune: 1779 },
  ]});
const HiB2 = yangyangAction("Basic - Havoc in Bloom 2", { input: Input.Basic, inputPriority: 1, after: [HiB1],
  holds: HARK_THE_WIND, animFrames: 69, animPriority: { 79: 2 }, castPriority: 6, node: Node.Forte, cast: Cast.Basic,
  type: Type.Heavy, bullets: [
    { hitFrame: 36, mv: 8925, energy: 100, concerto: 250, offtune: 3991 },
    { hitFrame: 48, mv: 6694, energy: 75, concerto: 188, offtune: 2993 },
    { hitFrame: 60, mv: 6694, energy: 75, concerto: 188, offtune: 2993 },
  ]});
const HiB3 = yangyangAction("Basic - Havoc in Bloom 3", { input: Input.Basic, inputPriority: 1, after: [HiB2],
  holds: HARK_THE_WIND, animFrames: 108, animPriority: { 108: 2 }, castPriority: 6, node: Node.Forte,
    cast: Cast.Basic,
  type: Type.Heavy, bullets: [
    { hitFrame: 6, mv: 2398, energy: 16, concerto: 76, offtune: 640 },
    { hitFrame: 15, commitFrame: 6, mv: 2398, energy: 16, concerto: 76, offtune: 640 },
    { hitFrame: 24, commitFrame: 6, mv: 2398, energy: 16, concerto: 76, offtune: 640 },
    { hitFrame: 33, commitFrame: 6, mv: 2398, energy: 16, concerto: 76, offtune: 640 },
    { hitFrame: 42, commitFrame: 6, mv: 2398, energy: 16, concerto: 76, offtune: 640 },
    { hitFrame: 72, mv: 27969, energy: 187, concerto: 887, offtune: 7465 },
  ],
  updateBuffs: () => revokeCurrent(HARK_THE_WIND),
});

const Lib = yangyangAction("Liberation - Hush of a Thousand Voices", {
  input: Input.Liberation, animFrames: 300, animPriority: { 294: 2 }, castPriority: 10, timestop: [0, 300],
    motionStop: [0, 300], cooldown: 60 * 25,
  node: Node.Liberation, cast: Cast.Liberation, type: Type.Heavy, bullets: [
    { hitFrame: 252, mv: 198810, offtune: 136400, updateDebuffs: () => applyEnemy(HAVOC_BANE, currentTeam()
      .enemyMax(HAVOC_BANE)) },
  ], resetForte1: true,
  castForte2: 1, castEnergy: -12500,
  updateBuffs: () => applyCurrent(VOICE_UPON_VOICE, 1),
});
const ShadowOfXuanling = yangyangAction("Liberation - Shadow of Xuanling", { animFrames: 12, node: Node.Liberation,
  type: Type.Heavy, bullets: [{ hitFrame: 12, commitFrame: 0, mv: 33798 }]});
const ShadowUnfaltering = yangyangAction("Liberation - Shadow of Xuanling: Unfaltering (S1)",
  { type: Type.Heavy, bullets: [{ hitFrame: 0, mv: 33798 }] });
const ShadowStrungNotes = yangyangAction("Liberation - Shadow of Xuanling: Strung Notes (S2)",
  { type: Type.Heavy, bullets: [{ hitFrame: 0, mv: 33798 }] });
const ShadowWitheredWood = yangyangAction("Liberation - Shadow of Xuanling: Still as Withered Wood (S6)",
  { type: Type.Heavy, bullets: [{ hitFrame: 0, mv: 33798 }] });

const INTRO = {
  endPosition: Position.Grounded, animFrames: 47, animPriority: { 38: 2 }, castPriority: 11, blocks: { swap: 44 },
    motionStop: [5, 35],
  node: Node.Intro, cast: Cast.Intro, type: Type.Intro, bullets: [
    { hitFrame: 40, mv: 11659, energy: 1000, offtune: 5864, updateDebuffs: () => applyEnemy(HAVOC_BANE, 1) },
  ], castConcerto: 1000,
  castForte2: 1,
};
const IntroAzure = yangyangAction("Intro - Skybound Feather (Azure)", { qteFrames: 32, ...INTRO, input: Input.Intro,
  lacks: FEATHER_STANCE,  });
const IntroFeather = yangyangAction("Intro - Skybound Feather (Feather)", { qteFrames: 32, ...INTRO, input: Input.Intro,
  holds: FEATHER_STANCE,  });
const INTROS = new Set<Action>([IntroAzure, IntroFeather]);
const Outro = yangyangAction("Outro - As the Wind Wills", {
  animFrames: 0,
  cast: Cast.Outro, type: Type.Outro, bullets: [{ hitFrame: 0, mv: 30000 }], input: Input.SwapOut, minConcerto: 10000,
    castConcerto: -10000,
  updateBuffs: () => applyTeam(TONAL_SWITCH, 1),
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
  actions: [BA_A1, BA_A1.swapIn(), BA_A2, BA_A3, BA_A4, MA_A, MA_A.swapIn(), DC_A, BA_F1, BA_F1.swapIn(), BA_F2, BA_F3,
    BA_F4, MA_F, MA_F.swapIn(), DC_F, SwitchAzure, SwitchFeather, FlowAzure, FlowFeather, HeavyAzure, HeavyFeather,
    FeatherFall, FeatherFall.swapIn(), HiB1, HiB1.swapIn(), HiB2, HiB3, Lib, IntroAzure, IntroFeather, Outro,
    tuneBreak(90, 89, [0, 90], [0, 70], SWORD_BREAK)],
  maxEnergy: 12500,
  forteScale: [0.01, 1, 1, 1, 1],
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
    if (casting(Cast.Dash) && isHeld(HARK_THE_WIND)) chainAs(previousPress());
  },

});

const BA_F1234 = new ActionGroup("Basic - Feather Sword Stance 1234", [BA_F1, BA_F2, BA_F3, BA_F4]);
const BA_A1234 = new ActionGroup("Basic - Azure Sword Stance 1234", [BA_A1, BA_A2, BA_A3, BA_A4]);
const HiB123 = new ActionGroup("Forte Basic: Havoc in Bloom 123", [HiB1, HiB2, HiB3]);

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
