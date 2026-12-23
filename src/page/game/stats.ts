export const enum Stat {
  BaseAtk,
  BaseHp,
  BaseDef,

  FlatAtk,
  FlatHp,
  FlatDef,

  BonusAtk,
  BonusHp,
  BonusDef,

  CritRate,
  CritDmg,
  ER,
  TBB,
  OfftuneBuildup,
  // Multiplies apart from ER: 0 is x1.
  HitEnergyMult,
  // Multiplies apart from OfftuneBuildup: 0 is x1, where Buildup's 100 is x1.
  OfftuneMult,

  // (base mv + AddMv) x (1 + MulMv)
  AddMv,
  MulMv,

  DmgBonus,
  Amp,

  // Amplify buckets with a key of their own: each its own (1 + x), apart from Amp and each other.
  UniqueAmp1,
  // The target's, as (1 - x): negative is vulnerability.
  DamageReduce,
  UniqueAmp2,
  MatrixEqualizer,

  ResIgnore, // this, DefIgnore and DefPen do nothing on dot hits
  DefIgnore, // multiplies the DEF left after DefReduce and DefPen
  DefPen, // taken off base DEF, after DefReduce is floored

  // Tracked for kit completeness only: no damage reads these two.
  HealingBonus,
  HealingReceived,
}

export const enum EnemyStat {
  ResReduce = Stat.HealingReceived + 1,
  DefReduce,
}

export const STAT_NAME: Record<Stat | EnemyStat, string> = {
  [Stat.BaseAtk]: "Base ATK", [Stat.BaseHp]: "Base HP", [Stat.BaseDef]: "Base DEF",
  [Stat.FlatAtk]: "Flat ATK", [Stat.FlatHp]: "Flat HP", [Stat.FlatDef]: "Flat DEF",
  [Stat.BonusAtk]: "ATK%", [Stat.BonusHp]: "HP%", [Stat.BonusDef]: "DEF%",
  [Stat.CritRate]: "Crit Rate", [Stat.CritDmg]: "Crit Dmg", [Stat.ER]: "Energy Regen",
  [Stat.TBB]: "Tune Break Boost", [Stat.OfftuneBuildup]: "Offtune Buildup",
  [Stat.HitEnergyMult]: "Hit Energy Multiplier", [Stat.OfftuneMult]: "Offtune Multiplier",
  [Stat.AddMv]: "MV increase", [Stat.MulMv]: "MV multiplier",
  [Stat.DmgBonus]: "Dmg Bonus", [Stat.Amp]: "Amplification",
  [Stat.UniqueAmp1]: "Unique Amplification 1", [Stat.UniqueAmp2]: "Unique Amplification 2",
  [Stat.DamageReduce]: "Damage Reduce", [Stat.MatrixEqualizer]: "Matrix Equalizer",
  [Stat.ResIgnore]: "Res Ignore", [Stat.DefIgnore]: "Def Ignore", [Stat.DefPen]: "Def Pen",
  [Stat.HealingBonus]: "Healing Bonus", [Stat.HealingReceived]: "Healing Received",
  [EnemyStat.ResReduce]: "Res Reduce", [EnemyStat.DefReduce]: "Def Reduce",
};

// One word holds a stat and its tags: stat bits 0-5, Attribute 6-11, Type 12-17, Subtype 18-23.
// Tag enums are numbered in place, so `stat | tag` is a scoped stat; 0 in a band means no tag.

const STAT_BITS = 0x3f;
const ATTRIBUTE_BITS = 0x3f << 6;
const TYPE_BITS = 0x3f << 12;
const SUBTYPE_BITS = 0x3f << 18;
const TAG_BITS = ATTRIBUTE_BITS | TYPE_BITS | SUBTYPE_BITS;
export const enum Attribute {
  Aero = 1 << 6,
  Electro = 2 << 6,
  Fusion = 3 << 6,
  Glacio = 4 << 6,
  Spectro = 5 << 6,
  Havoc = 6 << 6,
  Physical = 7 << 6,
}

export const enum Type {
  Basic = 1 << 12,
  Heavy = 2 << 12,
  Skill = 3 << 12,
  Liberation = 4 << 12,
  Intro = 5 << 12,
  Outro = 6 << 12,
  Echo = 7 << 12,
  Status = 8 << 12,
  Break = 9 << 12,
  Rupture = 10 << 12,
  Concord = 11 << 12,
  Hack = 12 << 12,
  Utility = 13 << 12,
}

export const enum Subtype {
  Coordinated = 1 << 18,
  SpectroFrazzle = 2 << 18,
  AeroErosion = 3 << 18,
  FusionBurst = 4 << 18,
  GlacioChafe = 5 << 18,
  ElectroFlare = 6 << 18,
}
export type Tag = Attribute | Type | Subtype;

export const tagKind = (tag: Tag): 1 | 2 | 3 =>
  (tag & SUBTYPE_BITS ? 3 : tag & TYPE_BITS ? 2 : 1);

export const TAG_NAME: Record<Tag, string> = {
  [Attribute.Aero]: "Aero", [Attribute.Electro]: "Electro", [Attribute.Fusion]: "Fusion",
  [Attribute.Glacio]: "Glacio", [Attribute.Spectro]: "Spectro", [Attribute.Havoc]: "Havoc",
  [Attribute.Physical]: "Physical",
  [Type.Basic]: "Basic", [Type.Heavy]: "Heavy", [Type.Skill]: "Skill", [Type.Liberation]: "Liberation",
  [Type.Intro]: "Intro", [Type.Outro]: "Outro", [Type.Echo]: "Echo", [Type.Status]: "Status",
  [Type.Break]: "Tune Break", [Type.Rupture]: "Tune Rupture", [Type.Concord]: "Tune Concord",
  [Type.Hack]: "Tune Hack", [Type.Utility]: "Utility",
  [Subtype.Coordinated]: "Coordinated", [Subtype.SpectroFrazzle]: "Spectro Frazzle",
  [Subtype.AeroErosion]: "Aero Erosion", [Subtype.FusionBurst]: "Fusion Burst",
  [Subtype.GlacioChafe]: "Glacio Chafe", [Subtype.ElectroFlare]: "Electro Flare",
};

export type StatKey = number;
export const scopedStat = (tag: Tag, stat: Stat | EnemyStat): StatKey => stat | tag;

export const splitStat = (key: StatKey): [Stat | EnemyStat, Tag | null] =>
  [(key & STAT_BITS) as Stat, ((key & TAG_BITS) as Tag) || null];

export const splitTags = (key: StatKey): [Attribute | null, Type | null, Subtype | null] =>
  [(key & ATTRIBUTE_BITS) || null, (key & TYPE_BITS) || null, (key & SUBTYPE_BITS) || null];

export const enum WeaponType {
  Sword,
  Broadblade,
  Pistols,
  Gauntlets,
  Rectifier,
}

export const enum Rarity {
  Limited,
  // 4-stars and Rover, easy to own at S6
  FreeS6,
  // standard 5-star costed at S2 (Jianxin)
  FreeS2,
  // standard 5-star costed at S0 (Encore, Lingyang)
  FreeS0,
}

export const ENERGY_UNIT = 100, CONCERTO_UNIT = 100, MV_UNIT = 100;
export const statDisplayScale = (stat: Stat | EnemyStat): number => (stat === Stat.AddMv ? MV_UNIT : 1);

// The rest is named as the engine names it.
export type Position = "Grounded" | "Midair";
export type Cast = "Basic" | "Heavy" | "Skill" | "Liberation" | "Intro" | "DodgeCounter" | "GroundDodge"
  | "PerfectDodge"
  | "Echo" | "AirDodge" | "Outro" | "TuneBreak" | "None" | "Jump" | "ConcordResponse" | "RuptureResponse"
  | "HackResponse";
export type Input = "Basic" | "BasicHold" | "Skill" | "SkillHold" | "Liberation" | "LiberationHold" | "Echo" | "Dodge"
  | "PerfectDodge" | "Jump" | "TuneBreak" | "Intro" | "SwapOut" | "SwapIn" | "Auto" | "None" | "Any";
export type Node = "None" | "Normal" | "Skill" | "Forte" | "Liberation" | "Intro";
export type Scaling = "None" | "Fixed" | "Atk" | "Hp" | "Def" | "Dot" | "Tune" | "Concord";

export const INPUT_NAME: Record<Input, string> = {
  Basic: "Basic Attack", BasicHold: "Hold Basic Attack", Skill: "Skill", SkillHold: "Hold Skill",
  Liberation: "Liberation", LiberationHold: "Hold Liberation", Echo: "Echo", Dodge: "Dodge", PerfectDodge: "Dodge",
  Jump: "Jump", TuneBreak: "Tune Break", Intro: "Intro", SwapOut: "Outro", SwapIn: "Swap In", Auto: "Auto",
  None: "None", Any: "Any",
};
export const CAST_NAME: Record<Cast, string> = {
  Basic: "Basic", Heavy: "Heavy", Skill: "Skill", Liberation: "Liberation", Intro: "Intro",
  DodgeCounter: "Dodge Counter", GroundDodge: "Ground Dodge", PerfectDodge: "Perfect Dodge", Echo: "Echo",
  AirDodge: "Air Dodge", Outro: "Outro", TuneBreak: "Tune Break", None: "None", Jump: "Jump",
  ConcordResponse: "Tune Concord Response", RuptureResponse: "Tune Rupture Response",
  HackResponse: "Tune Hack Response",
};

// TBB is left out on purpose: it is a count of points, not a percent.
const PERCENT_STATS: Set<Stat | EnemyStat> = new Set<Stat | EnemyStat>([
  Stat.BonusAtk, Stat.BonusHp, Stat.BonusDef, Stat.CritRate, Stat.CritDmg, Stat.ER,
  Stat.OfftuneBuildup, Stat.HitEnergyMult, Stat.OfftuneMult,
  Stat.AddMv, Stat.MulMv,
  Stat.DmgBonus, Stat.Amp, Stat.UniqueAmp1, Stat.UniqueAmp2, Stat.DamageReduce, Stat.MatrixEqualizer,
  Stat.ResIgnore, Stat.DefIgnore, Stat.DefPen,
  Stat.HealingBonus, Stat.HealingReceived,
  EnemyStat.ResReduce, EnemyStat.DefReduce,
]);

export const isPercent = (key: StatKey): boolean => PERCENT_STATS.has(splitStat(key)[0]);

export function statLabel(key: StatKey): string {
  const [stat, tag] = splitStat(key);
  return tag === null ? STAT_NAME[stat] : `${TAG_NAME[tag]} ${STAT_NAME[stat]}`;
}
