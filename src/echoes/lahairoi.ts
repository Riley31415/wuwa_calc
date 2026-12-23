import { Stat, Attribute, Type, Cast, Scaling, BuffTarget, Position } from "../engine/def/stats.js";
import { Buff, Sonata, Sonata2pc, Sonata1pc } from "../engine/def/gear.js";
import { Mainslot } from "../engine/def/resonator.js";
import { isType, casting, currentMember, onType, onCast, onApplied, onInflict, both, queueOutro, applyCurrent, revokeCurrent, isHeld, wears, extendCurrent, stacksOf, applyTeam, addStat, getStat, frozenStacks } from "../engine/hooks/context.js";
import { Cooldown } from "../engine/def/action.js";
import { FUSION_BURST, HEALS, HP_LOSS, GLACIO_CHAFE, gainShield } from "../engine/def/status.js";
import { TUNE_CONCORD_SHIFTING, TUNE_HACK_SHIFTING, TUNE_RUPTURE_SHIFTING, TUNE_STRAIN_SHIFTING } from "../engine/def/tunebreak.js";
import { InstaSummonEcho, SummonEcho, TransformEcho } from "./echo.js";

export const NAMELESS_EXPLORER_MAINSLOT = new Mainslot({
  id: 6000192,
  name: "Nameless Explorer",
  cost: 4,
  stats: [[Stat.DmgBonus, 12, Attribute.Aero], [Stat.DmgBonus, 20, Type.Echo]],
});
export const NAMELESS_EXPLORER = new SummonEcho("Nameless Explorer", {
  mainslot: NAMELESS_EXPLORER_MAINSLOT, cooldown: 60 * 20,
  element: Attribute.Aero, scaling: Scaling.Atk, type: Type.Echo, bullets: [{ hitFrame: 70, commitFrame: 0, mv: 27360,
    energy: 380 }],
});

export const SOUND_OF_TRUE_NAME_2PC = new Sonata2pc({ id: 29, name: "Sound of True Name 2pc",
  echoes: () => [NAMELESS_EXPLORER_MAINSLOT, SPACETREK_EXPLORER_MAINSLOT, COLLAPSAR_BLADE_MAINSLOT],
  stats: [[Stat.DmgBonus, 10, Attribute.Aero]] });
export const SOUND_OF_TRUE_NAME_BUFF = new Buff({
  name: "Sound of True Name 5pc",
  duration: 60 * 5,
  stats: [[Stat.CritRate, 20, Type.Echo], [Stat.DmgBonus, 15, Attribute.Aero]],
});
export const SOUND_OF_TRUE_NAME_5PC = new Sonata({
  id: 29,
  name: "Sound of True Name 5pc",
  sonata2pc: SOUND_OF_TRUE_NAME_2PC,
  grants: [{ on: onType(Type.Echo), buff: SOUND_OF_TRUE_NAME_BUFF, onHit: true }],
});

export const HYVATIA_MAINSLOT = new Mainslot({
  id: 6000189,
  name: "Hyvatia",
  cost: 4,
});
export const HYVATIA = new SummonEcho("Hyvatia", {
  mainslot: HYVATIA_MAINSLOT, cooldown: 60 * 20,
  element: Attribute.Spectro, scaling: Scaling.Atk, type: Type.Echo,
  bullets: [227, 234, 240, 246, 251, 258, 263, 276, 282, 287].map((f) => ({ hitFrame: f, commitFrame: 0, mv: 2736,
    energy: 3 })),
  updateBuffs: () => queueOutro(HYVATIA_HANDOFF),
});

export const HYVATIA_HANDOFF = new Buff({ name: "Hyvatia: Outro", duration: 60 * 15,
  stats: [[Stat.DmgBonus, 10]] });

export const REACTOR_HUSK_MAINSLOT = new Mainslot({
  id: 6000190,
  name: "Reactor Husk",
  cost: 4,
  stats: [[Stat.ER, 10]],
});
export const REACTOR_HUSK = new TransformEcho("Reactor Husk", {
  mainslot: REACTOR_HUSK_MAINSLOT, endPosition: Position.Grounded, endSkill: 76, blocks: { morph: 66 },
  bullets: [{ hitFrame: 49, commitFrame: 30, mv: 35100, energy: 487 }],
  cooldown: 60 * 20,
  element: Attribute.Fusion, scaling: Scaling.Atk, type: Type.Echo,
});

export const SPACETREK_EXPLORER_MAINSLOT = new Mainslot({
  id: 6000184,
  name: "Spacetrek Explorer",
  cost: 3,
});
export const SPACETREK_EXPLORER = new SummonEcho("Spacetrek Explorer", {
  mainslot: SPACETREK_EXPLORER_MAINSLOT, cooldown: 60 * 20,
  bullets: [{ hitFrame: 154, commitFrame: 0, element: null, type: null, subtype: null,
    updateDebuffs: () => gainShield() }],
});

export const VOIDBORNE_CONSTRUCT_MAINSLOT = new Mainslot({
  id: 6000199,
  name: "Reminiscence: Threnodian - Voidborne",
  cost: 4,
  stats: [[Stat.DmgBonus, 12, Attribute.Glacio], [Stat.DmgBonus, 12, Type.Liberation]],
});
export const VOIDBORNE_CONSTRUCT = new SummonEcho("Reminiscence: Voidborne Construct", {
  mainslot: VOIDBORNE_CONSTRUCT_MAINSLOT, cooldown: 60 * 20,
  element: Attribute.Glacio, scaling: Scaling.Atk, type: Type.Echo,
  bullets: [...[77, 86, 95, 104, 113].map((f) => ({ hitFrame: f, commitFrame: 0, mv: 2188, energy: 12 })),
    { hitFrame: 133, commitFrame: 0, mv: 16416, energy: 136 }],
});

export const GLOMMOTH_MAINSLOT = new Mainslot({
  id: 6000195,
  name: "Glommoth",
  cost: 3,
});
export const GLOMMOTH = new SummonEcho("Glommoth", {
  mainslot: GLOMMOTH_MAINSLOT, castPosition: Position.Grounded, cooldown: 60 * 20,
  element: Attribute.Glacio, scaling: Scaling.Atk, type: Type.Echo, bullets: [{ hitFrame: 99, commitFrame: 0, mv: 27360,
    energy: 380 }],
  updateBuffs: () => queueOutro(GLOMMOTH_HANDOFF),
});
export const GLOMMOTH_HANDOFF = new Buff({ name: "Glommoth: Outro", duration: 60 * 15,
  stats: [[Stat.DmgBonus, 12, Attribute.Glacio]] });

export const QUIET_SNOWFALL_2PC = new Sonata2pc({ id: 30, name: "Wishes of Quiet Snowfall 2pc",
  echoes: [VOIDBORNE_CONSTRUCT_MAINSLOT, GLOMMOTH_MAINSLOT], stats: [[Stat.DmgBonus, 10, Attribute.Glacio]] });
export const QUIET_SNOWFALL_5PC = new Sonata({
  id: 30,
  name: "Wishes of Quiet Snowfall 5pc",
  sonata2pc: QUIET_SNOWFALL_2PC,
  grants: [
    { on: onInflict(GLACIO_CHAFE), buff: () => QUIET_SNOWFALL_GLACIO },
    { on: both(onInflict(GLACIO_CHAFE), () => !isHeld(SNOWFALL_COOLDOWN)), buff: () => SNOWFALL },
    { on: both(onInflict(GLACIO_CHAFE), () => !isHeld(SNOWFALL_COOLDOWN)), buff: () => SNOWFALL_COOLDOWN },
  ],
});

const SNOWFALL_COOLDOWN = new Buff({ duration: 60 * 25 });

export const QUIET_SNOWFALL_GLACIO = new Buff({
  name: "Wishes of Quiet Snowfall 5pc (chafe)",
  duration: 60 * 15,
  stats: [[Stat.DmgBonus, 10, Attribute.Glacio]],
});

export const SNOWFALL = new Buff({
  name: "Wishes of Quiet Snowfall 5pc: Snowfall",
  duration: 60 * 15,
  updateBuffs: () => {
    if (casting(Cast.Outro)) {
      revokeCurrent(SNOWFALL);
      queueOutro(SNOWFALL_OUTRO);
    }
  },
  afterHit: () => {
    if (isType(Type.Liberation)) {
      revokeCurrent(SNOWFALL);
      revokeCurrent(SNOWFALL_EXTENDS);
      applyCurrent(SNOWFALL_CRIT, 1);
    }
  },
});

export const SNOWFALL_CRIT = new Buff({
  name: "Wishes of Quiet Snowfall 5pc (liberation)",
  duration: 60 * 6,
  stats: [[Stat.CritRate, 25]],
  afterHit: () => {
    if (!isType(Type.Liberation)) return;
    if (isHeld(SNOWFALL_EXTEND_GAP) || stacksOf(SNOWFALL_EXTENDS) >= 6) return;
    extendCurrent(SNOWFALL_CRIT, 60 * 4);
    applyCurrent(SNOWFALL_EXTENDS, 1);
    applyCurrent(SNOWFALL_EXTEND_GAP, 1);
  },
});
const SNOWFALL_EXTENDS = new Buff({ maxStacks: 6 });
const SNOWFALL_EXTEND_GAP = new Buff({ duration: 30 });

export const SNOWFALL_OUTRO = new Buff({ name: "Wishes of Quiet Snowfall 5pc (outro)", duration: 60 * 15,
  stats: [[Stat.DmgBonus, 25, Attribute.Glacio]] });

export const NEONLIGHT_LEAP_2PC = new Sonata2pc({ id: 24, name: "Pact of Neonlight Leap 2pc",
  echoes: [HYVATIA_MAINSLOT], stats: [[Stat.DmgBonus, 10, Attribute.Spectro]] });
export const NEONLIGHT_LEAP_5PC = new Sonata({
  id: 24,
  name: "Pact of Neonlight Leap 5pc",
  sonata2pc: NEONLIGHT_LEAP_2PC,
  grants: [{ on: onCast(Cast.Outro), buff: () => NEONLIGHT_LEAP_HANDOFF, to: BuffTarget.Next }],
});
export const NEONLIGHT_LEAP_HANDOFF = new Buff({
  name: "Pact of Neonlight Leap 5pc (outro)", lostOnSwap: true,
  duration: 60 * 15,
  stats: [[Stat.BonusAtk, 15]],
  // late: Denia grants Tune Break Boost from her own convertStats(), which this would race
  readsStats: [Stat.TBB],
  lateConvertStats: () => {
    addStat(Stat.BonusAtk, Math.min(15, 0.3 * getStat(Stat.TBB)));
  },
});

export const STARRY_RADIANCE_2PC = new Sonata2pc({ id: 25, name: "Halo of Starry Radiance 2pc",
  echoes: [REACTOR_HUSK_MAINSLOT, SPACETREK_EXPLORER_MAINSLOT], stats: [[Stat.HealingBonus, 10]] });
export const STARRY_RADIANCE_5PC = new Sonata({
  id: 25,
  name: "Halo of Starry Radiance 5pc",
  sonata2pc: STARRY_RADIANCE_2PC,
  grants: [{ on: onApplied(HEALS), buff: () => STARRY_RADIANCE_TEAM, to: BuffTarget.Team }],
});
export const STARRY_RADIANCE_TEAM = new Buff({
  name: "Halo of Starry Radiance 5pc",
  duration: 60 * 4,
  readsStats: [Stat.OfftuneBuildup],
  convertStats: () => {
    addStat(Stat.BonusAtk, Math.min(25, 0.2 * getStat(Stat.OfftuneBuildup)));
  }
});

export const CHROMATIC_FOAM_2PC = new Sonata2pc({ id: 28, name: "Chromatic Foam 2pc",
  echoes: () => [REACTOR_HUSK_MAINSLOT, TRICKSTER_MAINSLOT, NEBULOUS_CANNON_MAINSLOT, SPACETREK_EXPLORER_MAINSLOT],
  stats: [[Stat.DmgBonus, 10, Attribute.Fusion]] });
export const CHROMATIC_FOAM_5PC = new Sonata({
  id: 28,
  name: "Chromatic Foam 5pc",
  sonata2pc: CHROMATIC_FOAM_2PC,
  grants: [{ on: onInflict(FUSION_BURST), buff: () => CHROMATIC_FOAM_BUFF }],
});
export const CHROMATIC_FOAM_BUFF = new Buff({
  name: "Chromatic Foam 5pc",
  duration: 60 * 15,
  stats: [[Stat.DmgBonus, 10, Attribute.Fusion]],
  grants: [{ on: onCast(Cast.Outro), buff: () => CHROMATIC_FOAM_HANDOFF, to: BuffTarget.Next }],
});
export const CHROMATIC_FOAM_HANDOFF = new Buff({
  name: "Chromatic Foam 5pc (outro)",
  duration: 60 * 15,
  stats: [[Stat.DmgBonus, 25, Attribute.Fusion]],
});

export const TRAILBLAZING_STAR_2PC = new Sonata2pc({ id: 27, name: "Trailblazing Star 2pc",
  echoes: () => [SIGILLUM_MAINSLOT, GLOMMOTH_MAINSLOT, COLLAPSAR_BLADE_MAINSLOT],
  stats: [[Stat.DmgBonus, 10, Attribute.Fusion]] });
export const TRAILBLAZING_STAR_5PC = new Sonata({
  id: 27,
  name: "Trailblazing Star 5pc",
  sonata2pc: TRAILBLAZING_STAR_2PC,
  grants: [{ on: onInflict(FUSION_BURST, TUNE_RUPTURE_SHIFTING), buff: () => TRAILBLAZING_STAR_BUFF }],
});
export const TRAILBLAZING_STAR_BUFF = new Buff({
  name: "Trailblazing Star 5pc",
  duration: 60 * 8,
  stats: [[Stat.CritRate, 20], [Stat.DmgBonus, 20, Attribute.Fusion]],
});

export const GILDED_REVELATION_2PC = new Sonata2pc({ id: 26, name: "Rite of Gilded Revelation 2pc",
  echoes: () => [HYVATIA_MAINSLOT, NEBULOUS_CANNON_MAINSLOT, COLLAPSAR_BLADE_MAINSLOT],
  stats: [[Stat.DmgBonus, 10, Attribute.Spectro]] });
export const GILDED_REVELATION_5PC = new Sonata({
  id: 26,
  name: "Rite of Gilded Revelation 5pc",
  sonata2pc: GILDED_REVELATION_2PC,
  grants: [{ on: onType(Type.Basic), buff: () => GILDED_REVELATION_STACKS, onHit: true }],
});
export const GILDED_REVELATION_STACKS = new Buff({
  name: "Rite of Gilded Revelation 5pc", maxStacks: 3, duration: 60 * 5,
  stats: [[Stat.DmgBonus, 10, Attribute.Spectro]], perStack: true,
  applyStats: () => { if (frozenStacks() >= 3 && casting(Cast.Liberation)) addStat(Stat.DmgBonus, 40, Type.Basic); },
});

export const NEBULOUS_CANNON_MAINSLOT = new Mainslot({
  id: 6000179,
  name: "Twin Nova: Nebulous Cannon",
  cost: 3,
  stats: [[Stat.DmgBonus, 12, Attribute.Spectro], [Stat.DmgBonus, 12, Type.Basic]],
});
export const NEBULOUS_CANNON = new TransformEcho("Twin Nova: Nebulous Cannon", {
  mainslot: NEBULOUS_CANNON_MAINSLOT, endPosition: Position.Grounded, endSkill: 34,
  blocks: { arrival: 40 },
  bullets: [{ hitFrame: 11, commitFrame: 0, mv: 8051, energy: 55 }, { hitFrame: 32, commitFrame: 13, mv: 8051,
    energy: 55 }],
  cooldown: new Cooldown({ frames: 60 * 8, charges: 2 }),
  element: Attribute.Spectro, scaling: Scaling.Atk, type: Type.Echo,
});

export const COLLAPSAR_BLADE_MAINSLOT = new Mainslot({
  id: 6000180,
  name: "Twin Nova: Collapsar Blade",
  cost: 3,
  stats: [[Stat.DmgBonus, 12, Attribute.Electro], [Stat.DmgBonus, 12, Type.Basic]],
});
const COLLAPSAR_SHOTS = Array.from({ length: 61 }, (_, i) => Math.floor(i / 8) * 40 +
  [0, 5, 11, 16, 22, 27, 32, 38][i % 8]!);
export const COLLAPSAR_BLADE = new TransformEcho("Twin Nova: Collapsar Blade", {
  mainslot: COLLAPSAR_BLADE_MAINSLOT, endSkill: 310, animPriority: { 0: 0, 300: 5 }, blocks: { morph: 0 },
  bullets: COLLAPSAR_SHOTS.map((f) => ({ hitFrame: f + 2, commitFrame: Math.max(0, f - 18), mv: 201 })),
  cooldown: 60 * 8,
  element: Attribute.Electro, scaling: Scaling.Atk, type: Type.Echo,
});

export const TRICKSTER_MAINSLOT = new Mainslot({
  id: 6000200,
  name: "Reminiscence: Denia",
  cost: 4,
});
export const TRICKSTER = new SummonEcho("Trickster", {
  mainslot: TRICKSTER_MAINSLOT, cooldown: 60 * 20,
  element: Attribute.Fusion, scaling: Scaling.Atk, type: Type.Echo, bullets: [{ hitFrame: 79, commitFrame: 0, mv: 27360,
    energy: 380 }],
  updateBuffs: () => queueOutro(TRICKSTER_HANDOFF),
});
export const TRICKSTER_HANDOFF = new Buff({
  name: "Trickster: Outro",
  duration: 60 * 15,
  stats: [[Stat.DmgBonus, 12, Attribute.Fusion]],
});

export const VOIDWING_MOTH_MAINSLOT = new Mainslot({
  id: 6000198,
  name: "Voidwing Moth",
  cost: 3,
});
export const VOIDWING_MOTH = new TransformEcho("Voidwing Moth", {
  mainslot: VOIDWING_MOTH_MAINSLOT, endPosition: Position.Grounded, endSkill: 67, blocks: { morph: 57 },
  bullets: [{ hitFrame: 39, commitFrame: 20, mv: 40500, energy: 562 }],
  cooldown: 60 * 25,
  element: Attribute.Spectro, scaling: Scaling.Atk, type: Type.Echo,
  updateBuffs: () => queueOutro(VOIDWING_HANDOFF),
});
export const VOIDWING_HANDOFF = new Buff({ name: "Voidwing Moth: Outro", duration: 60 * 15,
  stats: [[Stat.BonusAtk, 12]] });

export const REEL_2PC = new Sonata2pc({ id: 31, name: "Reel of Spliced Memories 2pc",
  echoes: [NAMELESS_EXPLORER_MAINSLOT, VOIDWING_MOTH_MAINSLOT], stats: [[Stat.BonusAtk, 10]] });
export const REEL_5PC = new Sonata({
  id: 31,
  name: "Reel of Spliced Memories 5pc",
  sonata2pc: REEL_2PC,
  grants: [{ on: onInflict(TUNE_RUPTURE_SHIFTING, TUNE_STRAIN_SHIFTING), buff: () => REEL_TEAM, to: BuffTarget.Team }],
});
export const REEL_TEAM = new Buff({ name: "Reel of Spliced Memories 5pc", duration: 60 * 30, stats: [[Stat.TBB, 20]] });

export const SHATTERED_DREAMS = new Buff({
  name: "Shadow of Shattered Dreams",
  duration: 60 * 15,
  stats: [[Stat.DmgBonus, 35, Type.Basic], [Stat.DmgBonus, 35, Type.Heavy]],
});
export const SHATTERED_DREAMS_1PC = new Sonata1pc({
  id: 32,
  name: "Shadow of Shattered Dreams 1pc",
  echoes: () => [ADAM_SMASHER_MAINSLOT], grants: [{ on: onInflict(TUNE_HACK_SHIFTING), buff: SHATTERED_DREAMS }],
});

export const ADAM_SMASHER_MAINSLOT = new Mainslot({
  id: 6000201,
  name: "Nightmare: Adam Smasher",
  cost: 4,
  constantStats: () => { if (wears("Lucy") || wears("Rebecca")) addStat(Stat.CritRate, 15); },
});
export const ADAM_SMASHER = new InstaSummonEcho("Adam Smasher", {
  mainslot: ADAM_SMASHER_MAINSLOT, cooldown: 60 * 20,
  element: Attribute.Physical, scaling: Scaling.Atk, type: Type.Echo,
  bullets: [85, 92, 97, 104, 110, 116, 122, 128].flatMap((f) => [0, 1].map(() => ({ hitFrame: f, commitFrame: 0,
    mv: 1026, energy: 14 }))),
});

export const SIGILLUM_MAINSLOT = new Mainslot({
  id: 6000191,
  name: "Sigillum",
  cost: 4,
  constantStats: () => {
    if (currentMember().resonator?.name === "Aemeath") addStat(Stat.DmgBonus, 25, Type.Liberation);
  },
});
export const SIGILLUM = new SummonEcho("Sigillum", {
  mainslot: SIGILLUM_MAINSLOT, cooldown: 60 * 20,
  element: Attribute.Fusion, scaling: Scaling.Atk, type: Type.Echo,
  bullets: [{ hitFrame: 45, commitFrame: 0, mv: 6840, energy: 23 }, { hitFrame: 75, commitFrame: 0, mv: 20520,
    energy: 213 }],
});

export const POLEMOS_MAINSLOT = new Mainslot({
  id: 6000244,
  name: "Polemos",
  cost: 4,
});
export const POLEMOS = new SummonEcho("Polemos", {
  mainslot: POLEMOS_MAINSLOT, cooldown: 60 * 20,
  element: Attribute.Fusion, scaling: Scaling.Atk, type: Type.Echo, bullets: [
    { hitFrame: 50, commitFrame: 0, mv: 4104, energy: 57 },
    ...[75, 81, 87, 93, 99, 105].map((f) => ({ hitFrame: f, commitFrame: 0, mv: 1094, energy: 15 })),
    { hitFrame: 134, commitFrame: 0, mv: 17784, energy: 247 },
  ],
  updateBuffs: () => queueOutro(POLEMOS_HANDOFF),
});
export const POLEMOS_HANDOFF = new Buff({ name: "Polemos: Outro", duration: 60 * 15,
  stats: [[Stat.BonusAtk, 10]] });

export const THORNS_OF_AMBITION_2PC = new Sonata2pc({ id: 39, name: "Thorns of Ambition 2pc",
  echoes: () => [POLEMOS_MAINSLOT], stats: [[Stat.DmgBonus, 10, Attribute.Fusion]] });
const THORNS_TRUCE = new Buff({ name: "Thorns of Ambition: Truce", duration: 60 * 10 });
const THORNS_GREED = new Buff({ name: "Thorns of Ambition: Greed", duration: 60 * 10 });
export const THORNS_OF_AMBITION_5PC = new Sonata({
  id: 39,
  name: "Thorns of Ambition 5pc",
  sonata2pc: THORNS_OF_AMBITION_2PC,
  grants: [{ on: onApplied(HEALS), buff: THORNS_TRUCE }, { on: onInflict(TUNE_CONCORD_SHIFTING), buff: THORNS_GREED }],
  updateBuffs: () => {
    if (!casting(Cast.Outro) || !isHeld(THORNS_TRUCE) || !isHeld(THORNS_GREED)) return;
    revokeCurrent(THORNS_TRUCE);
    revokeCurrent(THORNS_GREED);
    queueOutro(THORNS_OF_AMBITION_HANDOFF);
  },
});
export const THORNS_OF_AMBITION_HANDOFF = new Buff({
  name: "Thorns of Ambition 5pc (outro)", lostOnSwap: true,
  duration: 60 * 15,
  stats: [[Stat.BonusAtk, 40]],
});

export const VOW_FOR_TOMORROW_ECHO_MAINSLOT = new Mainslot({
  id: 6000245,
  name: "Vow for Tomorrow Echo",
  cost: 4,
  stats: [[Stat.ER, 10]],
});
export const VOW_FOR_TOMORROW_ECHO = new InstaSummonEcho("Vow for Tomorrow Echo", {
  mainslot: VOW_FOR_TOMORROW_ECHO_MAINSLOT, cooldown: 60 * 20,
  element: Attribute.Spectro, scaling: Scaling.Hp, type: Type.Echo, bullets: [
    { hitFrame: 0, mv: 940, energy: 209 },
    ...[15, 29, 40, 54, 62, 69].map((f) => ({ hitFrame: f, commitFrame: 0, mv: 128, energy: 28 })),
  ],
});

export const VOW_FOR_TOMORROW_2PC = new Sonata2pc({ id: 40, name: "Vow for Tomorrow 2pc",
  echoes: () => [VOW_FOR_TOMORROW_ECHO_MAINSLOT], stats: [[Stat.HealingBonus, 10]] });
const VOW_DUSK = new Buff({ name: "Vow for Tomorrow: Dusk", duration: 60 * 3 });
const VOW_DAWN = new Buff({ name: "Vow for Tomorrow: Dawn", duration: 60 * 3 });
export const VOW_FOR_TOMORROW_TEAM = new Buff({ name: "Vow for Tomorrow 5pc", duration: 60 * 30,
  stats: [[Stat.DmgBonus, 25]] });
function vowDawnAndDusk(): void {
  if (!isHeld(VOW_DUSK) || !isHeld(VOW_DAWN)) return;
  revokeCurrent(VOW_DUSK);
  revokeCurrent(VOW_DAWN);
  applyTeam(VOW_FOR_TOMORROW_TEAM, 1);
}
export const VOW_FOR_TOMORROW_5PC = new Sonata({
  id: 40,
  name: "Vow for Tomorrow 5pc",
  sonata2pc: VOW_FOR_TOMORROW_2PC,
  grants: [{ on: onApplied(HEALS), buff: VOW_DUSK }, { on: onApplied(HP_LOSS), buff: VOW_DAWN }],
  afterHit: vowDawnAndDusk,
  afterAction: vowDawnAndDusk,
});
