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

export const STAT_COUNT = EnemyStat.DefReduce + 1;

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
export const SUBTYPE_BITS = 0x3f << 18;
const TAG_BITS = ATTRIBUTE_BITS | TYPE_BITS | SUBTYPE_BITS;
if (STAT_COUNT > STAT_BITS + 1) throw new Error("stats.ts: more stats than fit in the six-bit stat field");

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

export const tagBand = (tag: Tag): number =>
  (tag & SUBTYPE_BITS ? SUBTYPE_BITS : tag & TYPE_BITS ? TYPE_BITS : ATTRIBUTE_BITS);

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

export const enum BuffTarget { Self, Team, Enemy, Next }

export const DESPAWN_TIME = 18;

export const enum Position { Grounded, Midair }
export const POSITION_NAME: Record<Position, string> = { [Position.Grounded]: "GROUNDED", [Position.Midair]: "MIDAIR" };

export const ENERGY_UNIT = 100, CONCERTO_UNIT = 100, MV_UNIT = 100;
export const FULL_CONCERTO = 100 * CONCERTO_UNIT;
export const statDisplayScale = (stat: Stat | EnemyStat): number => (stat === Stat.AddMv ? MV_UNIT : 1);

export const enum Cast {
  Basic, // genre 0, 普攻 (normal attack)
  Heavy, // genre 1, 蓄力 (charged attack)
  Skill, // genre 2, E技能 (E skill)
  Liberation, // genre 3, 大招 (ultimate)
  Intro, // genre 4, QTE
  DodgeCounter, // genre 5, 极限闪避反击 (perfect dodge counter)
  GroundDodge, // genre 6, 地面闪避 (ground dodge)
  PerfectDodge, // genre 7, 极限闪避 (perfect dodge)
  Echo, // genre 9, 战斗幻象技 (combat echo skill)
  AirDodge, // genre 11, 空中闪避 (air dodge)
  Outro, // genre 12, 退场技 (exit skill)
  TuneBreak, // genre 13, 破弱技能 (break skill)
  None, // genre 14, 无类别 (no category)
  Jump, // no genre: movement, not a skill
  ConcordResponse, // no genre known
  RuptureResponse, // no genre known
  HackResponse, // no genre known
}
export const isDodge = (cast: Cast): boolean => cast === Cast.GroundDodge || cast === Cast.PerfectDodge
  || cast === Cast.AirDodge;

export const enum Body {
  FemaleS,
  FemaleM,
  FemaleMS,
  FemaleXL,
  // Fleurdelys (Cartethyia's Manifest form)
  FemaleZ,
  // Aemeath's Mech
  FemaleZ2,
  MaleS,
  MaleM,
  MaleXL,
}

export const enum Input {
  Basic,
  BasicHold,
  Skill,
  SkillHold,
  Liberation,
  LiberationHold,
  Echo,
  Dodge,
  Jump,
  TuneBreak,
  Intro,
  SwapOut,
  SwapIn,
  // Plays itself as the press before it ends (Brant's flips).
  Auto,
  // Nobody's press: a summon, a field's hit, a wait.
  None,
}
export const INPUT_NAME: Record<Input, string> = {
  [Input.Basic]: "Basic Attack", [Input.BasicHold]: "Hold Basic Attack", [Input.Skill]: "Skill",
  [Input.SkillHold]: "Hold Skill", [Input.Liberation]: "Liberation", [Input.LiberationHold]: "Hold Liberation",
  [Input.Echo]: "Echo", [Input.Dodge]: "Dodge", [Input.Jump]: "Jump",
  [Input.TuneBreak]: "Tune Break", [Input.Intro]: "Intro", [Input.SwapOut]: "Outro",
  [Input.SwapIn]: "Swap In", [Input.Auto]: "Auto", [Input.None]: "None",
};
// Which presses one is picked against: those on its input, a perfect dodge only against others.
export type Contest = Input | "perfectDodge";
export const isHeldInput = (input: Input): boolean =>
  input === Input.BasicHold || input === Input.SkillHold || input === Input.LiberationHold;

export const GENRE_NAME: Record<Cast, string> = {
  [Cast.Basic]: "Basic", [Cast.Heavy]: "Heavy", [Cast.Skill]: "Skill", [Cast.Liberation]: "Liberation",
  [Cast.Intro]: "Intro", [Cast.DodgeCounter]: "Dodge Counter", [Cast.GroundDodge]: "Ground Dodge",
  [Cast.PerfectDodge]: "Perfect Dodge", [Cast.Echo]: "Echo", [Cast.AirDodge]: "Air Dodge", [Cast.Outro]: "Outro",
  [Cast.TuneBreak]: "Tune Break", [Cast.None]: "None", [Cast.Jump]: "Jump",
  [Cast.ConcordResponse]: "Tune Concord Response", [Cast.RuptureResponse]: "Tune Rupture Response",
  [Cast.HackResponse]: "Tune Hack Response",
};

export const enum Node {
  Normal,
  Skill,
  Forte,
  Liberation,
  Intro,
}

export const NODE_NAME: Record<Node, string> = {
  [Node.Normal]: "Normal", [Node.Skill]: "Skill", [Node.Forte]: "Forte", [Node.Liberation]: "Liberation",
  [Node.Intro]: "Intro",
};

export const enum Scaling {
  Fixed,
  Atk,
  Hp,
  Def,
  Dot,
  Tune,
  // Tune with the enemy's DEF left out.
  Concord,
}

export const SCALING_NAME: Record<Scaling, string> = {
  [Scaling.Atk]: "ATK", [Scaling.Hp]: "HP", [Scaling.Def]: "DEF", [Scaling.Dot]: "DOT", [Scaling.Tune]: "TUNE",
  [Scaling.Fixed]: "FIXED", [Scaling.Concord]: "CONCORD",
};

// TBB is left out on purpose: it is a count of points, not a percent.
export const PERCENT_STATS: Set<Stat | EnemyStat> = new Set<Stat | EnemyStat>([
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

export const enum Resource {
  Offtune,

  Energy,
  Concerto,

  Forte1,
  Forte2,
  Forte3,
}

export const RESOURCE_NAME: Record<Resource, string> = {
  [Resource.Offtune]: "offtune", [Resource.Energy]: "energy", [Resource.Concerto]: "concerto",
  [Resource.Forte1]: "forte1", [Resource.Forte2]: "forte2", [Resource.Forte3]: "forte3",
};
