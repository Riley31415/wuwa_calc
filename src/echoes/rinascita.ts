import { Stat, Attribute, Type, Subtype, Cast, Scaling, BuffTarget, Position } from "../engine/def/stats.js";
import { Buff, Sonata, Sonata2pc } from "../engine/def/gear.js";
import { Mainslot } from "../engine/def/resonator.js";
import { NM_TEMPEST_MEPHIS_MAINSLOT } from "./jinzhou.js";
import { casting, hitting, currentMember, isActive, onApplied, onCast, onType, onInflict, inflicting, queue, queueOutro, stacksOfEnemy, addStat, getStat } from "../engine/hooks/context.js";
import { Action } from "../engine/def/action.js";
import { AERO_EROSION, HELIACAL_EMBER, SPECTRO_FRAZZLE } from "../engine/def/status.js";
import { InstaSummonEcho, SummonEcho, TransformEcho } from "./echo.js";

export const SENTRY_CONSTRUCT_MAINSLOT = new Mainslot({
  id: 6000083,
  name: "Sentry Construct",
  cost: 4,
  stats: [[Stat.DmgBonus, 12, Attribute.Glacio], [Stat.DmgBonus, 12, Type.Skill]],
});
export const SENTRY_CONSTRUCT = new TransformEcho("Sentry Construct", {
  mainslot: SENTRY_CONSTRUCT_MAINSLOT, endPosition: Position.Grounded, endSkill: 94, blocks: { morph: 84 },
  bullets: [{ hitFrame: 50, commitFrame: 31, mv: 40500, energy: 562 }],
  cooldown: 60 * 25,
  element: Attribute.Glacio, scaling: Scaling.Atk, type: Type.Echo,
});

export const FROSTY_RESOLVE_2PC = new Sonata2pc({ id: 10, name: "Frosty Resolve 2pc",
  echoes: () => [SENTRY_CONSTRUCT_MAINSLOT, NM_LAMPY_MAINSLOT], stats: [[Stat.DmgBonus, 12, Type.Skill]] });
export const FROSTY_RESOLVE_GLACIO = new Buff({
  name: "Frosty Resolve 5pc: Glacio",
  duration: 60 * 15,
  stats: [[Stat.DmgBonus, 22.5, Attribute.Glacio]],
});
export const FROSTY_RESOLVE_SKILL_DMG = new Buff({
  name: "Frosty Resolve 5pc: Resonance Skill", maxStacks: 2, duration: 60 * 5,
  stats: [[Stat.DmgBonus, 18, Type.Skill]], perStack: true,
});
export const FROSTY_RESOLVE_5PC = new Sonata({
  id: 10,
  name: "Frosty Resolve 5pc",
  sonata2pc: FROSTY_RESOLVE_2PC,
  grants: [
    { on: onCast(Cast.Skill), buff: FROSTY_RESOLVE_GLACIO },
    { on: onCast(Cast.Liberation), buff: FROSTY_RESOLVE_SKILL_DMG },
  ],
});

export const NM_HERON_MAINSLOT = new Mainslot({
  id: 6000087,
  name: "Nightmare: Impermanence Heron",
  cost: 4,
  stats: [[Stat.DmgBonus, 12, Attribute.Havoc], [Stat.DmgBonus, 12, Type.Heavy]],
});
export const NM_HERON = new TransformEcho("Nightmare: Impermanence Heron", {
  mainslot: NM_HERON_MAINSLOT, castPosition: Position.Grounded, endSkill: 123, blocks: { morph: 113 },
  bullets: [11, 17, 23, 29, 35, 41, 47, 53, 59, 65].map((f) => ({ hitFrame: f, commitFrame: Math.max(0, f - 19),
    mv: 4050, energy: 56 })),
  cooldown: 60 * 25,
  element: Attribute.Havoc, scaling: Scaling.Atk, type: Type.Echo,
});

export const LORELEI_MAINSLOT = new Mainslot({
  id: 6000082,
  name: "Lorelei",
  cost: 4,
  stats: [[Stat.DmgBonus, 12, Attribute.Havoc], [Stat.DmgBonus, 12, Type.Basic]],
});
export const LORELEI = new TransformEcho("Lorelei", {
  mainslot: LORELEI_MAINSLOT, endPosition: Position.Grounded, endSkill: 122, blocks: { morph: 112 },
  bullets: [{ hitFrame: 49, commitFrame: 30, mv: 40500, energy: 562 }],
  cooldown: 60 * 25,
  element: Attribute.Havoc, scaling: Scaling.Atk, type: Type.Echo,
});

export const MIDNIGHT_VEIL_2PC = new Sonata2pc({ id: 12, name: "Midnight Veil 2pc", echoes: [LORELEI_MAINSLOT,
  NM_HERON_MAINSLOT], stats: [[Stat.DmgBonus, 10, Attribute.Havoc]] });
export const MIDNIGHT_VEIL_BURST = new Action("Outro - Midnight Veil", {
  element: Attribute.Havoc, scaling: Scaling.Atk, type: Type.Outro, bullets: [{ hitFrame: 0, mv: 48000 }],
});
export const MIDNIGHT_VEIL_HANDOFF = new Buff({
  name: "Midnight Veil 5pc (outro)",
  duration: 60 * 15,
  stats: [[Stat.DmgBonus, 15, Attribute.Havoc]],
});
export const MIDNIGHT_VEIL_5PC = new Sonata({
  id: 12,
  name: "Midnight Veil 5pc",
  sonata2pc: MIDNIGHT_VEIL_2PC,
  updateBuffs: () => {
    if (casting(Cast.Outro)) { queue(MIDNIGHT_VEIL_BURST); queueOutro(MIDNIGHT_VEIL_HANDOFF); }
  },
});

export const DRAGON_OF_DIRGE_MAINSLOT = new Mainslot({
  id: 6000084,
  name: "Dragon of Dirge",
  cost: 4,
  stats: [[Stat.DmgBonus, 12, Attribute.Fusion], [Stat.DmgBonus, 12, Type.Basic]],
});
export const DRAGON_OF_DIRGE = new TransformEcho("Dragon of Dirge", {
  mainslot: DRAGON_OF_DIRGE_MAINSLOT, endPosition: Position.Midair, endSkill: 108, blocks: { morph: 108 },
  bullets: [46, 76, 106, 137, 167, 197, 226, 256, 287, 317, 346].map((f) => ({ hitFrame: f, commitFrame: 27, mv: 3681,
    energy: 51 })),
  cooldown: 60 * 25,
  element: Attribute.Fusion, scaling: Scaling.Atk, type: Type.Echo,
});

export const TIDEBREAKING_2PC = new Sonata2pc({ id: 14, name: "Tidebreaking Courage 2pc",
  echoes: [DRAGON_OF_DIRGE_MAINSLOT], stats: [[Stat.ER, 10]] });

export const TIDEBREAKING_5PC = new Sonata({
  id: 14,
  name: "Tidebreaking Courage 5pc",
  sonata2pc: TIDEBREAKING_2PC,
  stats: [[Stat.BonusAtk, 15]],
  readsStats: [Stat.ER],
  convertStats: () => { if (getStat(Stat.ER) >= 250) addStat(Stat.DmgBonus, 30); },
});

export const NM_HECATE_MAINSLOT = new Mainslot({
  id: 6000115,
  name: "Nightmare: Hecate",
  cost: 4,
  stats: [[Stat.DmgBonus, 12, Attribute.Havoc], [Stat.DmgBonus, 20, Type.Echo]],
});
export const NM_HECATE = new TransformEcho("Nightmare: Hecate", {
  mainslot: NM_HECATE_MAINSLOT, castPosition: Position.Grounded, endSkill: 43, blocks: { arrival: 59 },
  cooldown: 60 * 25,
  bullets: [7, 35, 40].map((f) => ({ hitFrame: f, commitFrame: Math.max(0, f - 19), mv: 15239, energy: 105 })),
  element: Attribute.Havoc, scaling: Scaling.Atk, type: Type.Echo,
});

export const NM_LAMPY_MAINSLOT = new Mainslot({
  id: 6000105,
  name: "Nightmare: Lampylumen Myriad",
  cost: 4,
  stats: [[Stat.DmgBonus, 12, Attribute.Glacio], [Stat.DmgBonus, 30, Subtype.Coordinated]],
});
export const NM_LAMPY = new SummonEcho("Nightmare: Lampylumen Myriad", {
  mainslot: NM_LAMPY_MAINSLOT, cooldown: 60 * 20,
  element: Attribute.Glacio, scaling: Scaling.Atk, type: Type.Echo, bullets: [{ hitFrame: 110, commitFrame: 0,
    mv: 27360,
    energy: 380 }],
});

export const HECATE_MAINSLOT = new Mainslot({
  id: 6000085,
  name: "Hecate",
  cost: 4,
  stats: [[Stat.DmgBonus, 40, Subtype.Coordinated]],
});
export const HECATE = new InstaSummonEcho("Hecate", {
  mainslot: HECATE_MAINSLOT, cooldown: 60 * 20,
  element: Attribute.Havoc, scaling: Scaling.Atk, type: Type.Echo, bullets: [0, 0, 0, 30, 30, 30, 60, 60,
    60].map((f) => ({ hitFrame: f, commitFrame: 0, mv: 4559, energy: 63 })),
});

export const EMPYREAN_ANTHEM_2PC = new Sonata2pc({ id: 13, name: "Empyrean Anthem 2pc", echoes: [HECATE_MAINSLOT,
  NM_TEMPEST_MEPHIS_MAINSLOT, NM_LAMPY_MAINSLOT], stats: [[Stat.ER, 10]] });
export const EMPYREAN_ANTHEM_5PC = new Sonata({
  id: 13,
  name: "Empyrean Anthem 5pc",
  sonata2pc: EMPYREAN_ANTHEM_2PC,
  stats: [[Stat.DmgBonus, 80, Subtype.Coordinated]],
  // the buff needs a Coordinated crit: full uptime is assumed, so every Coordinated hit grants it
  grants: [{ on: onType(Subtype.Coordinated), buff: () => EMPYREAN_ANTHEM_TEAM, to: BuffTarget.Team, onHit: true }],
});
export const EMPYREAN_ANTHEM_TEAM = new Buff({
  name: "Empyrean Anthem 5pc",
  duration: 60 * 4,
  stats: [[Stat.BonusAtk, 20]], when: isActive,
});

export const NM_KELPIE_MAINSLOT = new Mainslot({
  id: 6000113,
  name: "Nightmare: Kelpie",
  cost: 4,
  stats: [[Stat.DmgBonus, 12, Attribute.Glacio], [Stat.DmgBonus, 12, Attribute.Aero]],
  updateBuffs: () => { if (casting(Cast.Outro)) queue(NM_KELPIE_OUTRO); },
});
export const NM_KELPIE = new TransformEcho("Nightmare: Kelpie", {
  mainslot: NM_KELPIE_MAINSLOT, castPosition: Position.Grounded, endSkill: 139, blocks: { morph: 129 },
  bullets: [{ hitFrame: 91, commitFrame: 72, mv: 40500, energy: 281 }],
  cooldown: 60 * 25,
  element: Attribute.Glacio, scaling: Scaling.Atk, type: Type.Echo,
});
export const NM_KELPIE_OUTRO = new Action("Echo - Nightmare: Kelpie (Outro)", {
  element: Attribute.Aero, scaling: Scaling.Atk, type: Type.Echo, bullets: [{ hitFrame: 0, mv: 40500, energy: 281 }], 
});

export const GUSTS_OF_WELKIN_TEAM = new Buff({
  name: "Gusts of Welkin 5pc (team)",
  duration: 60 * 20,
  stats: [[Stat.DmgBonus, 15, Attribute.Aero]],
});
export const GUSTS_OF_WELKIN_SELF = new Buff({
  name: "Gusts of Welkin 5pc",
  duration: 60 * 20,
  stats: [[Stat.DmgBonus, 15, Attribute.Aero]],
});
export const GUSTS_OF_WELKIN_2PC = new Sonata2pc({ id: 16, name: "Gusts of Welkin 2pc",
  echoes: () => [FLEURDELYS_MAINSLOT, NM_KELPIE_MAINSLOT, CAPITANEUS_MAINSLOT],
  stats: [[Stat.DmgBonus, 10, Attribute.Aero]] });
export const GUSTS_OF_WELKIN_5PC = new Sonata({
  id: 16,
  name: "Gusts of Welkin 5pc",
  sonata2pc: GUSTS_OF_WELKIN_2PC,
  grants: [
    { on: onInflict(AERO_EROSION), buff: GUSTS_OF_WELKIN_TEAM, to: BuffTarget.Team },
    { on: onInflict(AERO_EROSION), buff: GUSTS_OF_WELKIN_SELF },
  ],
});

// The wearer is checked by name: importing either kit here would be an import cycle.
export const FLEURDELYS_MAINSLOT = new Mainslot({
  id: 6000106,
  name: "Reminiscence: Fleurdelys",
  cost: 4,
  constantStats: () => {
    addStat(Stat.DmgBonus, 10, Attribute.Aero);
    const worn = currentMember().resonator?.name;
    if (worn === "Aero Rover" || worn === "Cartethyia") addStat(Stat.DmgBonus, 10, Attribute.Aero);
  },
});
export const FLEURDELYS = new SummonEcho("Reminiscence: Fleurdelys", {
  mainslot: FLEURDELYS_MAINSLOT, cooldown: 60 * 20,
  element: Attribute.Aero, scaling: Scaling.Atk, type: Type.Echo,
  bullets: [...[68, 77, 86, 95, 104, 113, 122, 131].map((f) => ({ hitFrame: f, commitFrame: 0, mv: 2736, energy: 38 })),
    { hitFrame: 152, commitFrame: 0, mv: 13680, energy: 190 }],
});

export const WINDWARD_2PC = new Sonata2pc({ id: 17, name: "Windward Pilgrimage 2pc", echoes: () => [FLEURDELYS_MAINSLOT,
  NM_KELPIE_MAINSLOT, CAPITANEUS_MAINSLOT], stats: [[Stat.DmgBonus, 10, Attribute.Aero]] });
export const WINDWARD_5PC = new Sonata({
  id: 17,
  name: "Windward Pilgrimage 5pc",
  sonata2pc: WINDWARD_2PC,
  grants: [{ on: () => stacksOfEnemy(AERO_EROSION) > 0, buff: () => WINDWARD_BUFF, onHit: true }],
});
export const WINDWARD_BUFF = new Buff({
  name: "Windward Pilgrimage 5pc",
  duration: 60 * 10,
  stats: [[Stat.CritRate, 10], [Stat.DmgBonus, 30, Attribute.Aero]],
});

export const CAPITANEUS_MAINSLOT = new Mainslot({
  id: 6000104,
  name: "Capitaneus",
  cost: 3,
  stats: [[Stat.DmgBonus, 12, Attribute.Spectro], [Stat.DmgBonus, 12, Type.Heavy]],
});
export const CAPITANEUS = new SummonEcho("Capitaneus", {
  mainslot: CAPITANEUS_MAINSLOT, castPosition: Position.Grounded, cooldown: 60 * 20,
  element: Attribute.Spectro, scaling: Scaling.Atk, type: Type.Echo,
  bullets: [{ hitFrame: 86, commitFrame: 0, mv: 11880, energy: 165 },
    ...[0, 1, 2, 3].map(() => ({ hitFrame: 87, commitFrame: 0, mv: 5940, energy: 82 }))],
});

export const NM_MOURNING_AIX_MAINSLOT = new Mainslot({
  id: 6000092,
  name: "Nightmare: Mourning Aix",
  cost: 4,
  stats: [[Stat.DmgBonus, 12, Attribute.Spectro]],
});
export const NM_MOURNING_AIX = new SummonEcho("Nightmare: Mourning Aix", {
  mainslot: NM_MOURNING_AIX_MAINSLOT, cooldown: 60 * 20,
  element: Attribute.Spectro, scaling: Scaling.Atk, type: Type.Echo, bullets: [{ hitFrame: 125, commitFrame: 0,
    mv: 27360, energy: 380 }],
  applyStats: () => { if (stacksOfEnemy(SPECTRO_FRAZZLE) > 0) addStat(Stat.DmgBonus, 100); },
});

export const ETERNAL_RADIANCE_2PC = new Sonata2pc({ id: 11, name: "Eternal Radiance 2pc",
  echoes: [NM_MOURNING_AIX_MAINSLOT, CAPITANEUS_MAINSLOT], stats: [[Stat.DmgBonus, 10, Attribute.Spectro]] });
export const ETERNAL_RADIANCE_CRIT = new Buff({
  name: "Eternal Radiance 5pc (frazzle)", duration: 60 * 15,
  stats: [[Stat.CritRate, 20]],
});
export const ETERNAL_RADIANCE_SPECTRO = new Buff({
  name: "Eternal Radiance 5pc (10 stacks)", duration: 60 * 15,
  stats: [[Stat.DmgBonus, 15, Attribute.Spectro]],
});
export const ETERNAL_RADIANCE_5PC = new Sonata({
  id: 11,
  name: "Eternal Radiance 5pc",
  sonata2pc: ETERNAL_RADIANCE_2PC,
  grants: [
    { on: onApplied(SPECTRO_FRAZZLE, HELIACAL_EMBER), buff: ETERNAL_RADIANCE_CRIT },
    {
      on: inflicting(() => hitting()
        && Math.max(stacksOfEnemy(SPECTRO_FRAZZLE), stacksOfEnemy(HELIACAL_EMBER)) >= 10),
      buff: ETERNAL_RADIANCE_SPECTRO,
    },
  ],
});
