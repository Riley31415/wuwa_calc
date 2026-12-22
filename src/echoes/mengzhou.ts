import { Stat, Attribute, Type, Cast, Scaling, BuffTarget, Position } from "../engine/def/stats.js";
import { Buff, Sonata, Sonata2pc } from "../engine/def/gear.js";
import { Mainslot } from "../engine/def/resonator.js";
import { handoff } from "../engine/hooks/buffs.js";
import { applied, onApplied, onInflict, onCast, either, cancelHits, queue, queueOutro, addStat, frozenStacks } from "../engine/hooks/context.js";
import { Action } from "../engine/def/action.js";
import { SHIELD, HAVOC_BANE, GLACIO_CHAFE, ELECTRO_FLARE, HEALS } from "../engine/def/status.js";
import { gainedUnison, unisonResponse } from "../engine/def/unison.js";
import { TUNE_STRAIN_SHIFTING } from "../engine/def/tunebreak.js";
import { PseudoTransformEcho, InstaSummonEcho, SummonEcho, TransformEcho } from "./echo.js";

export const MYRIAD_SNARE_MAINSLOT = new Mainslot({
  id: 6000217,
  name: "Myriad Snare: Rustfire Chassis",
  cost: 4,
  stats: [[Stat.DmgBonus, 12, Attribute.Fusion], [Stat.DmgBonus, 12, Type.Heavy]],
});
export const MYRIAD_SNARE = new SummonEcho("Echo - Myriad Snare", {
  mainslot: MYRIAD_SNARE_MAINSLOT, cooldown: 60 * 20,
  element: Attribute.Fusion, scaling: Scaling.Hp, type: Type.Echo,
  bullets: [{ hitFrame: 24, commitFrame: 0, mv: 1020, energy: 380 },
    ...[24, 30, 36, 65, 67].map((f) => ({ hitFrame: f, commitFrame: 0, mv: 37 }))],
});

export const LAMP_STACKS = new Buff({
  name: "Lamp of Nether Road 5pc", maxStacks: 4, duration: 60 * 5,
  stats: [[Stat.CritRate, 5]], perStack: true,
  applyStats: () => { if (frozenStacks() >= 4) addStat(Stat.DmgBonus, 15, Attribute.Fusion); },
});
export const LAMP_2PC = new Sonata2pc({ id: 35, name: "Lamp of Nether Road 2pc", echoes: () => [MYRIAD_SNARE_MAINSLOT,
  CALAMITY_EFFIGY_MAINSLOT, FORBIDDEN_BASTION_MAINSLOT], stats: [[Stat.BonusHp, 10]] });
export const LAMP_5PC = new Sonata({
  id: 35,
  name: "Lamp of Nether Road 5pc",
  sonata2pc: LAMP_2PC,
  grants: [{ on: onApplied(SHIELD), buff: LAMP_STACKS, stacks: () => applied(SHIELD) }],
});

export const CALAMITY_EFFIGY_STRAIN = new Buff({
  name: "Calamity Effigy (strain)",
  duration: 60 * 15,
  stats: [[Stat.DmgBonus, 10, Attribute.Aero]],
});
export const CALAMITY_EFFIGY_MAINSLOT = new Mainslot({
  id: 6000221,
  name: "Calamity Effigy",
  cost: 4,
  stats: [[Stat.DmgBonus, 10, Attribute.Aero]],
  grants: [{ on: onInflict(TUNE_STRAIN_SHIFTING), buff: CALAMITY_EFFIGY_STRAIN }],
});
export const CALAMITY_EFFIGY = new TransformEcho("Echo - Calamity Effigy", {
  mainslot: CALAMITY_EFFIGY_MAINSLOT, endPosition: Position.Grounded, animFrames: 106, blocks: { morph: 96 },
  bullets: [{ hitFrame: 80, commitFrame: 61, mv: 40500, energy: 562 }],
  cooldown: 60 * 25,
  element: Attribute.Aero, scaling: Scaling.Atk, type: Type.Echo,
});

export const HEART_OF_EVILS_PURGE_2PC = new Sonata2pc({ id: 34, name: "Heart of Evil's Purge 2pc",
  echoes: () => [MYRIAD_SNARE_MAINSLOT, CALAMITY_EFFIGY_MAINSLOT, FORBIDDEN_BASTION_MAINSLOT],
  stats: [[Stat.DmgBonus, 10, Attribute.Aero]] });
export const HEART_OF_EVILS_PURGE_5PC = new Sonata({
  id: 34,
  name: "Heart of Evil's Purge 5pc",
  sonata2pc: HEART_OF_EVILS_PURGE_2PC,
  grants: [{ on: onInflict(TUNE_STRAIN_SHIFTING), buff: () => HEART_OF_EVILS_PURGE_BUFF }],
});
export const HEART_OF_EVILS_PURGE_BUFF = new Buff({
  name: "Heart of Evil's Purge 5pc",
  duration: 60 * 15,
  stats: [[Stat.CritDmg, 20], [Stat.DmgBonus, 30, Attribute.Aero]],
});

export const THOUSAND_PUPPET_PAVILION_MAINSLOT = new Mainslot({
  id: 6000218,
  name: "Thousand-Puppet Pavilion",
  cost: 4,
  stats: [[Stat.DmgBonus, 12, Attribute.Havoc], [Stat.DmgBonus, 12, Type.Heavy]],
});
export const THOUSAND_PUPPET_PAVILION = new PseudoTransformEcho("Echo - Thousand-Puppet Pavilion", {
  mainslot: THOUSAND_PUPPET_PAVILION_MAINSLOT, castPosition: Position.Grounded, cooldown: 60 * 20, animFrames: 12,
  element: Attribute.Havoc, scaling: Scaling.Atk, type: Type.Echo, bullets: [{ hitFrame: 47, commitFrame: 0, mv: 10944,
    energy: 152 }],
  updateBuffs: () => {
    cancelHits(BLADES_OF_THOUSAND_MEMORIES);
    queue(BLADE_OF_THOUSAND_MEMORIES);
  },
});
export const BLADE_OF_THOUSAND_MEMORIES = new Action("Echo - Blade of Thousand Memories", {
  element: Attribute.Havoc, scaling: Scaling.Atk, type: Type.Echo,
  bullets: Array.from({ length: 4 }, (_, k) => ({ hitFrame: 60 * (k + 1), mv: 4104, energy: 57 })),
});
const BLADES_OF_THOUSAND_MEMORIES = new Set<Action>([BLADE_OF_THOUSAND_MEMORIES]);

export const FEATHERED_TRACE_2PC = new Sonata2pc({ id: 33, name: "Song of Feathered Trace 2pc",
  echoes: () => [THOUSAND_PUPPET_PAVILION_MAINSLOT, FORBIDDEN_BASTION_MAINSLOT], stats: [[Stat.ER, 10]] });
export const FEATHERED_TRACE_5PC = new Sonata({
  id: 33,
  name: "Song of Feathered Trace 5pc",
  sonata2pc: FEATHERED_TRACE_2PC,
  grants: [
    { on: onInflict(HAVOC_BANE), buff: () => XUANLINGS_FEATHER },
    { on: onInflict(GLACIO_CHAFE), buff: () => CHONGMINGS_FEATHER, to: BuffTarget.Team },
  ],
});
export const XUANLINGS_FEATHER = new Buff({
  name: "Song of Feathered Trace 5pc: Xuanling's Feather",
  duration: 60 * 15,
  stats: [[Stat.CritRate, 20], [Stat.DmgBonus, 35, Type.Heavy]],
});
export const CHONGMINGS_FEATHER = new Buff({
  name: "Song of Feathered Trace 5pc: Chongming's Feather",
  duration: 60 * 10,
  stats: [[Stat.BonusAtk, 25]],
});

export const FORBIDDEN_BASTION_MAINSLOT = new Mainslot({
  id: 6000216,
  name: "Forbidden Bastion",
  cost: 3,
  stats: [[Stat.HealingBonus, 10]],
});
export const FORBIDDEN_BASTION = new SummonEcho("Echo - Forbidden Bastion", {
  mainslot: FORBIDDEN_BASTION_MAINSLOT, cooldown: 60 * 20,
  element: Attribute.Glacio, scaling: Scaling.Atk, type: Type.Echo, bullets: [{ hitFrame: 34, commitFrame: 0, mv: 23760,
    energy: 330 }],
});

export const SUHSIN_BUFF = new Buff({
  name: "Reminiscence: Suhsin (flare/unison)",
  duration: 60 * 30,
  stats: [[Stat.DmgBonus, 10, Attribute.Electro]],
});
const SUHSIN_BUFF_GRANTS = [{ on: either(onInflict(ELECTRO_FLARE), gainedUnison, unisonResponse), buff: SUHSIN_BUFF }];
export const SUHSIN_MAINSLOT = new Mainslot({
  id: 6000225,
  name: "Reminiscence: Suhsin",
  cost: 4,
  stats: [[Stat.DmgBonus, 10, Attribute.Electro]],
  grants: SUHSIN_BUFF_GRANTS,
});
export const SUHSIN = new SummonEcho("Echo - Reminiscence: Suhsin", {
  mainslot: SUHSIN_MAINSLOT, cooldown: 60 * 20,
  element: Attribute.Electro, scaling: Scaling.Atk, type: Type.Echo,
  bullets: [...[14, 19, 23, 29].map((f) => ({ hitFrame: f, commitFrame: 0, mv: 2736, energy: 38 })),
    { hitFrame: 48, commitFrame: 0, mv: 16416, energy: 228 }],
});

export const SOULFRAYER_MAINSLOT = new Mainslot({
  id: 6000224,
  name: "Soulfrayer",
  cost: 3,
});
export const SOULFRAYER = new SummonEcho("Echo - Soulfrayer", {
  mainslot: SOULFRAYER_MAINSLOT, castPosition: Position.Grounded, cooldown: 60 * 20,
  element: Attribute.Electro, scaling: Scaling.Atk, type: Type.Echo,
    bullets: [0, 1, 2].map(() => ({ hitFrame: 0, mv: 9118, energy: 126 })),
  updateBuffs: () => queueOutro(SOULFRAYER_OUTRO),
});
export const SOULFRAYER_OUTRO = handoff("Soulfrayer: Outro", () => addStat(Stat.DmgBonus, 12, Attribute.Electro));

export const SWORN_VIGIL_2PC = new Sonata2pc({ id: 36, name: "Heart of Sworn Vigil 2pc", echoes: () => [SUHSIN_MAINSLOT,
  FORMRENDER_MAINSLOT, SOULFRAYER_MAINSLOT], stats: [[Stat.DmgBonus, 10, Attribute.Electro]] });
export const SWORN_VIGIL_5PC = new Sonata({
  id: 36,
  name: "Heart of Sworn Vigil 5pc",
  sonata2pc: SWORN_VIGIL_2PC,
  grants: [{ on: either(onInflict(ELECTRO_FLARE), gainedUnison, unisonResponse), buff: () => SWORN_VIGIL_BUFF }],
});
export const SWORN_VIGIL_BUFF = new Buff({
  name: "Heart of Sworn Vigil 5pc",
  duration: 60 * 30,
  stats: [[Stat.CritRate, 15], [Stat.DmgBonus, 22.5, Attribute.Electro]],
});

export const ELECTRIC_REFLECTION_2PC = new Sonata2pc({ id: 37, name: "Flash of Electric Reflection 2pc",
  echoes: [SUHSIN_MAINSLOT, SOULFRAYER_MAINSLOT], stats: [[Stat.DmgBonus, 10, Attribute.Electro]] });
export const ELECTRIC_REFLECTION_5PC = new Sonata({
  id: 37,
  name: "Flash of Electric Reflection 5pc",
  sonata2pc: ELECTRIC_REFLECTION_2PC,
  grants: [{ on: onInflict(ELECTRO_FLARE), buff: () => ELECTRIC_REFLECTION_BUFF }],
});
export const ELECTRIC_REFLECTION_BUFF = new Buff({
  name: "Flash of Electric Reflection 5pc",
  duration: 60 * 15,
  stats: [[Stat.DmgBonus, 10, Attribute.Electro]],
  grants: [{ on: onCast(Cast.Outro), buff: () => ELECTRIC_REFLECTION_HANDOFF, to: BuffTarget.Next }],
});
export const ELECTRIC_REFLECTION_HANDOFF = handoff("Flash of Electric Reflection 5pc (outro)",
  () => addStat(Stat.DmgBonus, 25, Attribute.Electro));

export const FORMRENDER_MAINSLOT = new Mainslot({
  id: 6000223,
  name: "Formrender",
  cost: 3,
  stats: [[Stat.ER, 10]],
});
export const FORMRENDER = new InstaSummonEcho("Echo - Formrender", {
  mainslot: FORMRENDER_MAINSLOT, cooldown: 60 * 20,
  element: Attribute.Fusion, scaling: Scaling.Atk, type: Type.Echo, bullets: [{ hitFrame: 39, commitFrame: 0, mv: 27360,
    energy: 380 }],
});

export const TINGED_YEARNING_2PC = new Sonata2pc({ id: 38, name: "Flower of Tinged Yearning 2pc",
  echoes: [THOUSAND_PUPPET_PAVILION_MAINSLOT, FORMRENDER_MAINSLOT], stats: [[Stat.HealingBonus, 10]] });
export const TINGED_YEARNING_5PC = new Sonata({
  id: 38,
  name: "Flower of Tinged Yearning 5pc",
  sonata2pc: TINGED_YEARNING_2PC,
  grants: [{ on: onApplied(HEALS), buff: () => TINGED_YEARNING_TEAM, to: BuffTarget.Team }],
});
export const TINGED_YEARNING_TEAM = new Buff({
  name: "Flower of Tinged Yearning 5pc (team)",
  duration: 60 * 30,
  stats: [[Stat.BonusAtk, 10]],
  grants: [{ on: either(gainedUnison, unisonResponse), buff: () => TINGED_YEARNING_UNISON }],
});
export const TINGED_YEARNING_UNISON = new Buff({
  name: "Flower of Tinged Yearning 5pc",
  stats: [[Stat.BonusAtk, 15]],
});
