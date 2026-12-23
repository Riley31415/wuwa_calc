import { Stat, Attribute, Type, Cast, Scaling, BuffTarget, Position } from "../engine/def/stats.js";
import { Buff, Sonata, Sonata2pc } from "../engine/def/gear.js";
import { Mainslot } from "../engine/def/resonator.js";
import { casting, isActive, currentMember, both, onCast, onApplied, lastHit, cancelHits, queueOutro, queue, applyCurrent, applyTeam, stacksOfTeam, revokeTeam, isHeld, lostOnSwap, addGain, addStat, frozenStacks } from "../engine/hooks/context.js";
import { Action, CAN_GLIDE, Cooldown } from "../engine/def/action.js";
import { HEALS, gainShield } from "../engine/def/status.js";
import { PseudoTransformEcho, SummonEcho, TransformEcho } from "./echo.js";

export const BELL_BORNE_GEOCHELONE_MAINSLOT = new Mainslot({
  id: 390080005,
  name: "Bell-Borne Geochelone",
  cost: 4,
});
export const BELL_BORNE_GEOCHELONE = new PseudoTransformEcho("Bell-Borne Geochelone", {
  mainslot: BELL_BORNE_GEOCHELONE_MAINSLOT, castPosition: Position.Grounded, cooldown: 60 * 20,
  element: Attribute.Glacio, scaling: Scaling.Def, type: Type.Echo, bullets: [{ hitFrame: 21, commitFrame: 0, mv: 14592,
    energy: 455 }],
  updateBuffs: () => applyTeam(BELL_BORNE_SHIELD),
});

export const BELL_BORNE_SHIELD = new Buff({
  name: "Bell-Borne Geochelone: Bell-Borne Shield", duration: 60 * 15,
  stats: [[Stat.DmgBonus, 10]],
});

export const HERON_MAINSLOT = new Mainslot({
  id: 6000052,
  name: "Impermanence Heron",
  cost: 4,
});
export const HERON = new TransformEcho("Impermanence Heron", {
  mainslot: HERON_MAINSLOT, castPosition: Position.Grounded, endSkill: 102, blocks: { morph: 92 },
  bullets: [{ hitFrame: 78, commitFrame: 59, mv: 31056, energy: 485, updateDebuffs: () => addGain({ energy: 1000 }) }],
  cooldown: 60 * 20,
  element: Attribute.Havoc, scaling: Scaling.Atk, type: Type.Echo,
  updateBuffs: () => queueOutro(HERON_HANDOFF),
});

export const HERON_HANDOFF = new Buff({ name: "Impermanence Heron: Outro", duration: 60 * 15,
  stats: [[Stat.DmgBonus, 12]] });

export const STONEWALL_BRACER_MAINSLOT = new Mainslot({
  id: 390077021,
  name: "Stonewall Bracer",
  cost: 3,
});
export const STONEWALL_BRACER_1 = new TransformEcho("Stonewall Bracer 1", {
  mainslot: STONEWALL_BRACER_MAINSLOT, castPosition: Position.Grounded, endSkill: 61, blocks: { morph: 51 },
  cooldown: 60 * 15,
  bullets: [{ hitFrame: 3, commitFrame: 0, mv: 11264, energy: 176 },
    { hitFrame: 32, commitFrame: 13, mv: 16896, energy: 264 }],
  element: Attribute.Physical, scaling: Scaling.Atk, type: Type.Echo,
  updateBuffs: () => gainShield(),
});

export const MOONLIT_CLOUDS_2PC = new Sonata2pc({ id: 8, name: "Moonlit Clouds 2pc", echoes: [HERON_MAINSLOT,
  BELL_BORNE_GEOCHELONE_MAINSLOT, STONEWALL_BRACER_MAINSLOT], stats: [[Stat.ER, 10]] });

export const MOONLIT_CLOUDS_5PC = new Sonata({
  id: 8,
  name: "Moonlit Clouds 5pc",
  sonata2pc: MOONLIT_CLOUDS_2PC,
  grants: [{ on: onCast(Cast.Outro), buff: () => MOONLIT_CLOUDS_HANDOFF, to: BuffTarget.Next }],
});

export const MOONLIT_CLOUDS_HANDOFF = new Buff({ name: "Moonlit Clouds 5pc (outro)", duration: 60 * 15,
  stats: [[Stat.BonusAtk, 22.5]] });

export const REJUV_2PC = new Sonata2pc({ id: 7, name: "Rejuvenating Glow 2pc", echoes: () => [FALLACY_MAINSLOT,
  BELL_BORNE_GEOCHELONE_MAINSLOT, STONEWALL_BRACER_MAINSLOT], stats: [[Stat.HealingBonus, 10]] });
export const REJUV_5PC = new Sonata({
  id: 7,
  name: "Rejuvenating Glow 5pc",
  sonata2pc: REJUV_2PC,
  grants: [{ on: onApplied(HEALS), buff: () => REJUV_TEAM, to: BuffTarget.Team }],
});
export const REJUV_TEAM = new Buff({ name: "Rejuvenating Glow 5pc", duration: 60 * 30, stats: [[Stat.BonusAtk, 15]] });

export const MOLTEN_RIFT_2PC = new Sonata2pc({ id: 2, name: "Molten Rift 2pc", echoes: () => [NM_INFERNO_RIDER_MAINSLOT,
  INFERNO_RIDER_MAINSLOT], stats: [[Stat.DmgBonus, 10, Attribute.Fusion]] });
export const MOLTEN_RIFT_5PC = new Sonata({
  id: 2,
  name: "Molten Rift 5pc",
  sonata2pc: MOLTEN_RIFT_2PC,
  grants: [{ on: onCast(Cast.Skill), buff: () => MOLTEN_RIFT_BUFF }],
});
export const MOLTEN_RIFT_BUFF = new Buff({
  name: "Molten Rift 5pc",
  duration: 60 * 15,
  stats: [[Stat.DmgBonus, 30, Attribute.Fusion]],
});

export const NM_INFERNO_RIDER_MAINSLOT = new Mainslot({
  id: 6000091,
  name: "Nightmare: Inferno Rider",
  cost: 4,
  stats: [[Stat.DmgBonus, 12, Attribute.Fusion], [Stat.DmgBonus, 12, Type.Skill]],
});
export const NM_INFERNO_RIDER = new TransformEcho("Nightmare: Inferno Rider", {
  mainslot: NM_INFERNO_RIDER_MAINSLOT, endPosition: Position.Grounded, endSkill: 120, blocks: { morph: 110 },
  bullets: [{ hitFrame: 64, commitFrame: 45, mv: 40500, energy: 562 }],
  cooldown: 60 * 25,
  element: Attribute.Fusion, scaling: Scaling.Atk, type: Type.Echo,
});

export const INFERNO_RIDER_MAINSLOT = new Mainslot({
  id: 390080007,
  name: "Inferno Rider",
  cost: 4,
});
export const INFERNO_RIDER_1 = new TransformEcho("Inferno Rider 1", {
  mainslot: INFERNO_RIDER_MAINSLOT, castPosition: Position.Grounded, endSkill: 69, blocks: { morph: 59 },
    animPriority: { 0: 5, 19: 4, 59: 5 },
  cooldown: 60 * 20,
  bullets: [{ hitFrame: 15, commitFrame: 0, mv: 24240, energy: 378 }],
  element: Attribute.Fusion, scaling: Scaling.Atk, type: Type.Echo,
});
export const INFERNO_RIDER_2 = new TransformEcho("Inferno Rider 2", {
  mainslot: INFERNO_RIDER_MAINSLOT, after: [INFERNO_RIDER_1.press], castPosition: Position.Grounded, endSkill: 97,
    blocks: { morph: 87 }, animPriority: { 0: 5, 33: 4, 87: 5 },
  bullets: [{ hitFrame: 24, commitFrame: 5, mv: 28280, energy: 441 }],
  element: Attribute.Fusion, scaling: Scaling.Atk, type: Type.Echo,
});
export const INFERNO_RIDER_3 = new TransformEcho("Inferno Rider 3", {
  mainslot: INFERNO_RIDER_MAINSLOT, after: [INFERNO_RIDER_2.press], castPosition: Position.Grounded, endSkill: 110,
    blocks: { morph: 100 },
  bullets: [{ hitFrame: 59, commitFrame: 40, mv: 28280, energy: 441 }],
  element: Attribute.Fusion, scaling: Scaling.Atk, type: Type.Echo,
  afterAction: () => applyCurrent(INFERNO_RIDER_WINDOW, 1),
});
export const INFERNO_RIDER_WINDOW = new Buff({
  name: "Inferno Rider",
  duration: 60 * 15,
  stats: [[Stat.DmgBonus, 12, Attribute.Fusion], [Stat.DmgBonus, 12, Type.Basic]],
});

export const DREAMLESS_ABYSS = new Buff({ name: "Dreamless (Deadening Abyss)", duration: 60 * 5 });
export const DREAMLESS_MAINSLOT = new Mainslot({
  id: 6000053,
  name: "Dreamless",
  cost: 4,
  grants: [{ on: both(onCast(Cast.Liberation), () => currentMember().resonator?.name === "Havoc Rover"),
    buff: DREAMLESS_ABYSS }],
});
export const DREAMLESS = new TransformEcho("Dreamless", {
  mainslot: DREAMLESS_MAINSLOT, endPosition: Position.Grounded, cooldown: 60 * 20, endSkill: 138,
    blocks: { morph: 128 },
  element: Attribute.Havoc, scaling: Scaling.Atk, type: Type.Echo,
  bullets: [...[31, 39, 48, 54, 62].map((f) => ({ hitFrame: f, commitFrame: f - 19, mv: 5408, energy: 84 })),
    { hitFrame: 129, commitFrame: 110, mv: 27040, energy: 422 }],
  applyStats: () => { if (isHeld(DREAMLESS_ABYSS)) addStat(Stat.DmgBonus, 50); },
});

export const NM_CROWNLESS_MAINSLOT = new Mainslot({
  id: 6000090,
  name: "Nightmare: Crownless",
  cost: 4,
  stats: [[Stat.DmgBonus, 12, Attribute.Havoc], [Stat.DmgBonus, 12, Type.Basic]],
});
const NM_CROWNLESS_FOLLOW_UP = new Buff({ name: "Nightmare: Crownless", duration: 60 * 2 });
export const NM_CROWNLESS = new TransformEcho("Nightmare: Crownless", {
  mainslot: NM_CROWNLESS_MAINSLOT, endPosition: Position.Grounded, endSkill: 52, blocks: { morph: 42 },
  bullets: [{ hitFrame: 11, commitFrame: 0, mv: 26460, energy: 367 }],
  cooldown: new Cooldown({ frames: 60 * 12, charges: 3 }),
  element: Attribute.Havoc, scaling: Scaling.Atk, type: Type.Echo,
  applyStats: () => { if (isHeld(NM_CROWNLESS_FOLLOW_UP)) addStat(Stat.DmgBonus, 20); },
  afterHit: () => applyCurrent(NM_CROWNLESS_FOLLOW_UP, 1),
});

export const CROWNLESS_MAINSLOT = new Mainslot({
  id: 6000042,
  name: "Crownless",
  cost: 4,
});
export const CROWNLESS_1 = new TransformEcho("Crownless 1", {
  mainslot: CROWNLESS_MAINSLOT, castPosition: Position.Grounded, endSkill: 86, blocks: { morph: 76 },
    animPriority: { 0: 5, 30: 4, 76: 5 },
  cooldown: 60 * 20,
  bullets: [{ hitFrame: 10, commitFrame: 0, mv: 13408, energy: 209 }],
  element: Attribute.Havoc, scaling: Scaling.Atk, type: Type.Echo,
  updateBuffs: () => applyCurrent(CROWNLESS_WINDOW, 1),
});
export const CROWNLESS_2 = new TransformEcho("Crownless 2", {
  mainslot: CROWNLESS_MAINSLOT, after: [CROWNLESS_1.press], castPosition: Position.Grounded, endSkill: 107,
    blocks: { morph: 97 }, animPriority: { 0: 5, 30: 4, 97: 5 },
  bullets: [{ hitFrame: 21, commitFrame: 2, mv: 13408, energy: 209 }],
  element: Attribute.Havoc, scaling: Scaling.Atk, type: Type.Echo,
});
export const CROWNLESS_3 = new TransformEcho("Crownless 3", {
  mainslot: CROWNLESS_MAINSLOT, after: [CROWNLESS_2.press], castPosition: Position.Grounded, endSkill: 74,
    blocks: { morph: 64 }, animPriority: { 0: 5, 27: 4, 64: 5 },
  bullets: [{ hitFrame: 8, commitFrame: 0, mv: 10056, energy: 157 }, { hitFrame: 20, commitFrame: 1, mv: 10056,
    energy: 157 }],
  element: Attribute.Havoc, scaling: Scaling.Atk, type: Type.Echo,
});
export const CROWNLESS_4 = new TransformEcho("Crownless 4", {
  mainslot: CROWNLESS_MAINSLOT, after: [CROWNLESS_3.press], castPosition: Position.Grounded, endSkill: 105,
    blocks: { morph: 95 },
  bullets: [42, 49, 73].map((f) => ({ hitFrame: f, commitFrame: f - 19, mv: 6704, energy: 104 })),
  element: Attribute.Havoc, scaling: Scaling.Atk, type: Type.Echo,
});
export const CROWNLESS_WINDOW = new Buff({
  name: "Crownless",
  duration: 60 * 15,
  stats: [[Stat.DmgBonus, 12, Attribute.Havoc], [Stat.DmgBonus, 12, Type.Skill]],
});

export const HAVOC_ECLIPSE_2PC = new Sonata2pc({ id: 6, name: "Havoc Eclipse 2pc", echoes: [CROWNLESS_MAINSLOT,
  DREAMLESS_MAINSLOT, NM_CROWNLESS_MAINSLOT], stats: [[Stat.DmgBonus, 10, Attribute.Havoc]] });
export const HAVOC_ECLIPSE_5PC = new Sonata({
  id: 6,
  name: "Havoc Eclipse 5pc",
  sonata2pc: HAVOC_ECLIPSE_2PC,
  grants: [{ on: onCast(Cast.Basic, Cast.Heavy), buff: () => HAVOC_ECLIPSE_STACKS }],
});
export const HAVOC_ECLIPSE_STACKS = new Buff({
  name: "Havoc Eclipse 5pc", maxStacks: 4, duration: 60 * 15,
  stats: [[Stat.DmgBonus, 7.5, Attribute.Havoc]], perStack: true,
});

export const LAMPYLUMEN_MYRIAD_MAINSLOT = new Mainslot({
  id: 6000044,
  name: "Lampylumen Myriad",
  cost: 4,
});
export const LAMPYLUMEN_MYRIAD_1 = new TransformEcho("Lampylumen Myriad 1", {
  mainslot: LAMPYLUMEN_MYRIAD_MAINSLOT, castPosition: Position.Grounded, endSkill: 83, blocks: { morph: 73 },
    animPriority: { 0: 5, 36: 4, 73: 5 },
  cooldown: 60 * 20,
  bullets: [{ hitFrame: 32, commitFrame: 13, mv: 20016, energy: 312 }],
  element: Attribute.Glacio, scaling: Scaling.Atk, type: Type.Echo,
  updateDebuffs: () => applyCurrent(LAMPYLUMEN_MYRIAD_STACKS, 1),
});
export const LAMPYLUMEN_MYRIAD_2 = new TransformEcho("Lampylumen Myriad 2", {
  mainslot: LAMPYLUMEN_MYRIAD_MAINSLOT, after: [LAMPYLUMEN_MYRIAD_1.press], castPosition: Position.Grounded,
    endSkill: 104, blocks: { morph: 94 }, animPriority: { 0: 5, 48: 4, 94: 5 },
  bullets: [{ hitFrame: 46, commitFrame: 27, mv: 20016, energy: 312 }],
  element: Attribute.Glacio, scaling: Scaling.Atk, type: Type.Echo,
  updateDebuffs: () => applyCurrent(LAMPYLUMEN_MYRIAD_STACKS, 1),
});
export const LAMPYLUMEN_MYRIAD_3 = new TransformEcho("Lampylumen Myriad 3", {
  mainslot: LAMPYLUMEN_MYRIAD_MAINSLOT, after: [LAMPYLUMEN_MYRIAD_2.press], castPosition: Position.Grounded,
    endSkill: 89, blocks: { morph: 79 },
  bullets: [{ hitFrame: 48, commitFrame: 29, mv: 26688, energy: 417 }],
  element: Attribute.Glacio, scaling: Scaling.Atk, type: Type.Echo,
  updateDebuffs: () => applyCurrent(LAMPYLUMEN_MYRIAD_STACKS, 1),
});
export const LAMPYLUMEN_MYRIAD_STACKS = new Buff({
  name: "Lampylumen Myriad", maxStacks: 3, duration: 60 * 15,
  stats: [[Stat.DmgBonus, 4, Attribute.Glacio], [Stat.DmgBonus, 4, Type.Skill]], perStack: true,
});

export const FREEZING_FROST_2PC = new Sonata2pc({ id: 1, name: "Freezing Frost 2pc",
  echoes: [LAMPYLUMEN_MYRIAD_MAINSLOT], stats: [[Stat.DmgBonus, 10, Attribute.Glacio]] });
export const FREEZING_FROST_5PC = new Sonata({
  id: 1,
  name: "Freezing Frost 5pc",
  sonata2pc: FREEZING_FROST_2PC,
  grants: [{ on: onCast(Cast.Basic, Cast.Heavy), buff: () => FREEZING_FROST_STACKS }],
});
export const FREEZING_FROST_STACKS = new Buff({
  name: "Freezing Frost 5pc", maxStacks: 3, duration: 60 * 15,
  stats: [[Stat.DmgBonus, 10, Attribute.Glacio]], perStack: true,
});

export const NM_FEILIAN_BERINGAL_MAINSLOT = new Mainslot({
  id: 6000086,
  name: "Nightmare: Feilian Beringal",
  cost: 4,
  stats: [[Stat.DmgBonus, 12, Attribute.Aero], [Stat.DmgBonus, 12, Type.Heavy]],
});
export const NM_FEILIAN_BERINGAL = new SummonEcho("Nightmare: Feilian Beringal", {
  mainslot: NM_FEILIAN_BERINGAL_MAINSLOT, cooldown: 60 * 20,
  element: Attribute.Aero, scaling: Scaling.Atk, type: Type.Echo,
  bullets: [{ hitFrame: 93, commitFrame: 0, mv: 16416, energy: 228 }, ...[115, 145, 175, 205,
    235].map((f) => ({ hitFrame: f, commitFrame: 0, mv: 2188, energy: 30 }))],
});

export const FEILIAN_BERINGAL_MAINSLOT = new Mainslot({
  id: 6000043,
  name: "Feilian Beringal",
  cost: 4,
});
export const FEILIAN_BERINGAL_1 = new TransformEcho("Feilian Beringal 1", {
  mainslot: FEILIAN_BERINGAL_MAINSLOT, castPosition: Position.Grounded, endSkill: 24, blocks: { morph: 24 },
  cooldown: 60 * 20,
  bullets: [{ hitFrame: 24, commitFrame: 5, mv: 23184, energy: 362 }],
  element: Attribute.Aero, scaling: Scaling.Atk, type: Type.Echo,
});
export const FEILIAN_BERINGAL_2 = new TransformEcho("Feilian Beringal 2", {
  mainslot: FEILIAN_BERINGAL_MAINSLOT, after: [FEILIAN_BERINGAL_1.press], castPosition: Position.Grounded,
    endSkill: 136, blocks: { morph: 126 },
  bullets: [{ hitFrame: 84, commitFrame: 65, mv: 28336, energy: 442 }],
  element: Attribute.Aero, scaling: Scaling.Atk, type: Type.Echo,
  afterHit: () => applyCurrent(FEILIAN_BERINGAL_WINDOW, 1),
});
export const FEILIAN_BERINGAL_WINDOW = new Buff({
  name: "Feilian Beringal", duration: 60 * 15,
  stats: [[Stat.DmgBonus, 12, Attribute.Aero], [Stat.DmgBonus, 12, Type.Heavy]],
});

export const SIERRA_GALE_2PC = new Sonata2pc({ id: 4, name: "Sierra Gale 2pc", echoes: [FEILIAN_BERINGAL_MAINSLOT,
  NM_FEILIAN_BERINGAL_MAINSLOT], stats: [[Stat.DmgBonus, 10, Attribute.Aero]] });
export const SIERRA_GALE_5PC = new Sonata({
  id: 4,
  name: "Sierra Gale 5pc",
  sonata2pc: SIERRA_GALE_2PC,
  grants: [{ on: onCast(Cast.Intro), buff: () => SIERRA_GALE_INTRO }],
});
export const SIERRA_GALE_INTRO = new Buff({
  name: "Sierra Gale 5pc",
  duration: 60 * 15,
  stats: [[Stat.DmgBonus, 30, Attribute.Aero]],
});

export const JUE_MAINSLOT = new Mainslot({
  id: 6000059,
  name: "Jué",
  cost: 4,
});
export const JUE = new SummonEcho("Jué", {
  mainslot: JUE_MAINSLOT, cooldown: 60 * 20,
  element: Attribute.Spectro, scaling: Scaling.Atk, type: Type.Echo,
  bullets: [
    { hitFrame: 58, commitFrame: 0, mv: 4864, energy: 76 },
    ...[108, 121, 130, 143, 153].map((f) => ({ hitFrame: f, commitFrame: 0, mv: 1946, energy: 30 })),
    { hitFrame: 192, commitFrame: 0, mv: 4864, energy: 76 }, { hitFrame: 221, commitFrame: 0, mv: 4864, energy: 76 },
  ],
  updateBuffs: () => {
    applyCurrent(JUE_BLESSING, 1);
    applyCurrent(CAN_GLIDE);
    cancelHits(JUE_TICKS);
    queue(JUE_TICK);
  },
});
export const JUE_TICK = new Action("Echo - Jué: Blessing of Time", {
  element: Attribute.Spectro, scaling: Scaling.Atk, type: Type.Skill,
  bullets: Array.from({ length: 15 }, (_, k) => ({ hitFrame: 60 * (k + 1), mv: 1600 })),
});
const JUE_TICKS = new Set<Action>([JUE_TICK]);
export const JUE_BLESSING = new Buff({
  name: "Jué: Blessing of Time", duration: 60 * 15,
  stats: [[Stat.DmgBonus, 16, Type.Skill]],
});

export const MOURNING_AIX_MAINSLOT = new Mainslot({
  id: 6000045,
  name: "Mourning Aix",
  cost: 4,
});
export const MOURNING_AIX = new TransformEcho("Mourning Aix", {
  mainslot: MOURNING_AIX_MAINSLOT, castPosition: Position.Grounded, cooldown: 60 * 20, endSkill: 95,
    blocks: { morph: 85 },
  element: Attribute.Spectro, scaling: Scaling.Atk, type: Type.Echo,
  bullets: [{ hitFrame: 23, commitFrame: 4, mv: 15744, energy: 246 }, { hitFrame: 68, commitFrame: 49, mv: 23616,
    energy: 369 }],
  updateBuffs: () => applyCurrent(MOURNING_AIX_WINDOW, 1),
});
export const MOURNING_AIX_WINDOW = new Buff({
  name: "Mourning Aix", duration: 60 * 15,
  stats: [[Stat.DmgBonus, 12, Attribute.Spectro], [Stat.DmgBonus, 12, Type.Liberation]],
});

export const CELESTIAL_LIGHT_2PC = new Sonata2pc({ id: 5, name: "Celestial Light 2pc", echoes: [MOURNING_AIX_MAINSLOT,
  JUE_MAINSLOT], stats: [[Stat.DmgBonus, 10, Attribute.Spectro]] });
export const CELESTIAL_LIGHT_5PC = new Sonata({
  id: 5,
  name: "Celestial Light 5pc",
  sonata2pc: CELESTIAL_LIGHT_2PC,
  grants: [{ on: onCast(Cast.Intro), buff: () => CELESTIAL_LIGHT_INTRO }],
});
export const CELESTIAL_LIGHT_INTRO = new Buff({
  name: "Celestial Light 5pc",
  duration: 60 * 15,
  stats: [[Stat.DmgBonus, 30, Attribute.Spectro]],
});

export const MECH_ABOMINATION_MAINSLOT = new Mainslot({
  id: 6000048,
  name: "Mech Abomination",
  cost: 4,
});
export const MECH_ABOMINATION = new PseudoTransformEcho("Mech Abomination", {
  mainslot: MECH_ABOMINATION_MAINSLOT, castPosition: Position.Grounded,
    bullets: [{ hitFrame: 0, mv: 4864, energy: 76 }],
  cooldown: 60 * 20,
  element: Attribute.Electro, scaling: Scaling.Atk, type: Type.Echo,
  updateDebuffs: () => {
    applyCurrent(MECH_ABOMINATION_ATK, 1);
    queue(MECH_WASTE);
  },
});
export const MECH_WASTE = new Action("Mech Abomination: Mech Waste", {
  cast: Cast.Echo, element: Attribute.Electro, scaling: Scaling.Atk, type: Type.Outro,
  bullets: [{ hitFrame: 53, mv: 32000, energy: 152 }, { hitFrame: 121, mv: 16000 }],
});
export const MECH_ABOMINATION_ATK = new Buff({
  name: "Mech Abomination",
  duration: 60 * 15,
  stats: [[Stat.BonusAtk, 12]],
});

export const LINGERING_TUNES_2PC = new Sonata2pc({ id: 9, name: "Lingering Tunes 2pc",
  echoes: [MECH_ABOMINATION_MAINSLOT], stats: [[Stat.BonusAtk, 10]] });
export const LINGERING_TUNES_5PC = new Sonata({
  id: 9,
  name: "Lingering Tunes 5pc",
  sonata2pc: LINGERING_TUNES_2PC,
  stats: [[Stat.DmgBonus, 60, Type.Outro]],
  grants: [{ on: isActive, buff: () => LINGERING_TUNES_CLOCK }],
});
const LINGERING_TUNES_CLOCK: Buff = new Buff({
  tick: { every: 90, fire: () => applyCurrent(LINGERING_TUNES_STACKS, 1) },
  updateBuffs: () => lostOnSwap(),
});
export const LINGERING_TUNES_STACKS = new Buff({
  name: "Lingering Tunes 5pc", maxStacks: 4,
  stats: [[Stat.BonusAtk, 5]], perStack: true,
  updateBuffs: () => lostOnSwap(),
  display: () => `Lingering Tunes x${frozenStacks()}`,
});

export const THUNDERING_MEPHIS_MAINSLOT = new Mainslot({
  id: 390080003,
  name: "Thundering Mephis",
  cost: 4,
});
export const THUNDERING_MEPHIS_1 = new TransformEcho("Thundering Mephis 1", {
  mainslot: THUNDERING_MEPHIS_MAINSLOT, castPosition: Position.Grounded, endSkill: 65, blocks: { morph: 55 },
    animPriority: { 0: 5, 21: 4, 55: 5 },
  cooldown: 60 * 20,
  bullets: [{ hitFrame: 6, commitFrame: 0, mv: 13261, energy: 207 }],
  element: Attribute.Electro, scaling: Scaling.Atk, type: Type.Echo,
});
export const THUNDERING_MEPHIS_2 = new TransformEcho("Thundering Mephis 2", {
  mainslot: THUNDERING_MEPHIS_MAINSLOT, after: [THUNDERING_MEPHIS_1.press], castPosition: Position.Grounded,
    endSkill: 64, blocks: { morph: 54 }, animPriority: { 0: 5, 27: 4, 54: 5 },
  bullets: [{ hitFrame: 11, commitFrame: 0, mv: 13261, energy: 207 }],
  element: Attribute.Electro, scaling: Scaling.Atk, type: Type.Echo,
});
export const THUNDERING_MEPHIS_3 = new TransformEcho("Thundering Mephis 3", {
  mainslot: THUNDERING_MEPHIS_MAINSLOT, after: [THUNDERING_MEPHIS_2.press], castPosition: Position.Grounded,
    endSkill: 65, blocks: { morph: 55 }, animPriority: { 0: 5, 27: 4, 55: 5 },
  bullets: [{ hitFrame: 8, commitFrame: 0, mv: 13261, energy: 207 }],
  element: Attribute.Electro, scaling: Scaling.Atk, type: Type.Echo,
});
export const THUNDERING_MEPHIS_4 = new TransformEcho("Thundering Mephis 4", {
  mainslot: THUNDERING_MEPHIS_MAINSLOT, after: [THUNDERING_MEPHIS_3.press], castPosition: Position.Grounded,
    endSkill: 66, blocks: { morph: 56 }, animPriority: { 0: 5, 33: 4, 56: 5 },
  bullets: [{ hitFrame: 16, commitFrame: 0, mv: 13261, energy: 207 }],
  element: Attribute.Electro, scaling: Scaling.Atk, type: Type.Echo,
});
export const THUNDERING_MEPHIS_5 = new TransformEcho("Thundering Mephis 5", {
  mainslot: THUNDERING_MEPHIS_MAINSLOT, after: [THUNDERING_MEPHIS_4.press], castPosition: Position.Grounded,
    endSkill: 60, blocks: { morph: 50 }, animPriority: { 0: 5, 27: 4, 50: 5 },
  bullets: [{ hitFrame: 11, commitFrame: 0, mv: 13261, energy: 207 }],
  element: Attribute.Electro, scaling: Scaling.Atk, type: Type.Echo,
});
export const THUNDERING_MEPHIS_6 = new TransformEcho("Thundering Mephis 6", {
  mainslot: THUNDERING_MEPHIS_MAINSLOT, after: [THUNDERING_MEPHIS_5.press], castPosition: Position.Grounded,
    endSkill: 104, blocks: { morph: 94 },
  bullets: [{ hitFrame: 42, commitFrame: 23, mv: 18944, energy: 296 },
    ...[55, 59, 65].map((f) => ({ hitFrame: f, commitFrame: f - 19, mv: 3156, energy: 49 }))],
  element: Attribute.Electro, scaling: Scaling.Atk, type: Type.Echo,
  afterHit: () => { if (lastHit()) applyCurrent(THUNDERING_MEPHIS_WINDOW, 1); },
});
export const THUNDERING_MEPHIS_WINDOW = new Buff({
  name: "Thundering Mephis", duration: 60 * 15,
  stats: [[Stat.DmgBonus, 12, Attribute.Electro], [Stat.DmgBonus, 12, Type.Liberation]],
});

export const TEMPEST_MEPHIS_MAINSLOT = new Mainslot({
  id: 6000039,
  name: "Tempest Mephis",
  cost: 4,
});
export const TEMPEST_MEPHIS_1 = new TransformEcho("Tempest Mephis 1", {
  mainslot: TEMPEST_MEPHIS_MAINSLOT, castPosition: Position.Grounded, endSkill: 117, blocks: { morph: 107 },
    animPriority: { 0: 5, 60: 4, 107: 5 },
  cooldown: 60 * 20,
  bullets: [44, 64, 83, 102].map((f) => ({ hitFrame: f, commitFrame: Math.min(f - 19, 60), mv: 10248, energy: 160 })),
  element: Attribute.Electro, scaling: Scaling.Atk, type: Type.Echo,
});
export const TEMPEST_MEPHIS_2 = new TransformEcho("Tempest Mephis 2", {
  mainslot: TEMPEST_MEPHIS_MAINSLOT, after: [TEMPEST_MEPHIS_1.press], castPosition: Position.Grounded, endSkill: 60,
    blocks: { morph: 50 },
  bullets: [{ hitFrame: 28, commitFrame: 9, mv: 17568, energy: 274 }],
  element: Attribute.Electro, scaling: Scaling.Atk, type: Type.Echo,
  afterHit: () => applyCurrent(TEMPEST_MEPHIS_WINDOW, 1),
});
export const TEMPEST_MEPHIS_WINDOW = new Buff({
  name: "Tempest Mephis", duration: 60 * 15,
  stats: [[Stat.DmgBonus, 12, Attribute.Electro], [Stat.DmgBonus, 12, Type.Heavy]],
});

export const NM_MEPHIS_MAINSLOT = new Mainslot({
  id: 6000088,
  name: "Nightmare: Thundering Mephis",
  cost: 4,
  stats: [[Stat.DmgBonus, 12, Attribute.Electro], [Stat.DmgBonus, 12, Type.Liberation]],
});
export const NM_MEPHIS = new TransformEcho("Nightmare: Thundering Mephis", {
  mainslot: NM_MEPHIS_MAINSLOT, castPosition: Position.Grounded, endSkill: 93, blocks: { morph: 83 },
  bullets: [{ hitFrame: 59, commitFrame: 40, mv: 40500, energy: 562 }],
  cooldown: 60 * 25,
  element: Attribute.Electro, scaling: Scaling.Atk, type: Type.Echo,
});

export const NM_TEMPEST_MEPHIS_MAINSLOT = new Mainslot({
  id: 6000089,
  name: "Nightmare: Tempest Mephis",
  cost: 4,
  stats: [[Stat.DmgBonus, 12, Attribute.Electro], [Stat.DmgBonus, 12, Type.Skill]],
});
export const NM_TEMPEST_MEPHIS = new TransformEcho("Nightmare: Tempest Mephis", {
  mainslot: NM_TEMPEST_MEPHIS_MAINSLOT, castPosition: Position.Grounded, endSkill: 212, blocks: { morph: 202 },
  bullets: [{ hitFrame: 138, commitFrame: 119, mv: 40500, energy: 562 }],
  cooldown: 60 * 25,
  element: Attribute.Electro, scaling: Scaling.Atk, type: Type.Echo,
});

export const VOID_THUNDER_2PC = new Sonata2pc({ id: 3, name: "Void Thunder 2pc", echoes: [TEMPEST_MEPHIS_MAINSLOT,
  NM_MEPHIS_MAINSLOT, NM_TEMPEST_MEPHIS_MAINSLOT, THUNDERING_MEPHIS_MAINSLOT],
  stats: [[Stat.DmgBonus, 10, Attribute.Electro]] });
const VOID_THUNDER_HEAVY = new Buff({ name: "Void Thunder 5pc (heavy)", duration: 60 * 15,
  stats: [[Stat.DmgBonus, 15, Attribute.Electro]] });
const VOID_THUNDER_SKILL = new Buff({ name: "Void Thunder 5pc (skill)", duration: 60 * 15,
  stats: [[Stat.DmgBonus, 15, Attribute.Electro]] });
export const VOID_THUNDER_5PC = new Sonata({
  id: 3,
  name: "Void Thunder 5pc",
  sonata2pc: VOID_THUNDER_2PC,
  grants: [{ on: onCast(Cast.Heavy), buff: VOID_THUNDER_HEAVY }, { on: onCast(Cast.Skill), buff: VOID_THUNDER_SKILL }],
});

export const FALLACY_MAINSLOT = new Mainslot({
  id: 6000060,
  name: "Fallacy of No Return",
  cost: 4,
  updateBuffs: () => { if (casting(Cast.Intro)) revokeTeam(FALLACY_TEAM); },
  applyStats: () => { if (stacksOfTeam(FALLACY_TEAM)) addStat(Stat.ER, 10); },
});
export const FALLACY = new SummonEcho("Fallacy of No Return", {
  mainslot: FALLACY_MAINSLOT, cooldown: 60 * 20,
  element: Attribute.Spectro, scaling: Scaling.Hp, type: Type.Echo, bullets: [{ hitFrame: 50, commitFrame: 0, mv: 1585,
    energy: 304 }],
  updateBuffs: () => applyTeam(FALLACY_TEAM, 1),
});

export const FALLACY_TEAM = new Buff({ name: "Fallacy of No Return", duration: 60 * 20, stats: [[Stat.BonusAtk, 10]] });
