use super::gear::Gear;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Stat {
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
    HitEnergyMult,
    OfftuneMult,
    AddMv,
    MulMv,
    DmgBonus,
    Amp,
    UniqueAmp1,
    DamageReduce,
    UniqueAmp2,
    MatrixEqualizer,
    ResIgnore,
    DefIgnore,
    DefPen,
    HealingBonus,
    HealingReceived,
    ResReduce,
    DefReduce,
    // The share of a stat that came in scoped to a subtype (or Basic): the total above has it summed in.
    SubtypeAmp,
    BasicDmgBonus,
    SubtypeCritRate,
    SubtypeCritDmg,
    SubtypeUniqueAmp1,
    SubtypeUniqueAmp2,
    SubtypeDamageReduce,
}
impl Stat {
    // Whether main stats and substats leave it as it is.
    pub const fn off_echoes(self) -> bool {
        matches!(self, Stat::TBB | Stat::OfftuneBuildup)
    }
}
pub const STATS: usize = Stat::SubtypeDamageReduce as usize + 1;

// One word holds a hit's tags: Attribute in bits 0-5, Type in 6-11, Subtype in 12-17.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Tag(pub u32);

const TYPE: u32 = 6;
const SUBTYPE: u32 = 12;
macro_rules! tags {
    ($($name:ident = $n:literal << $band:expr),* $(,)?) => { $(pub const $name: Tag = Tag($n << $band);)* };
}
tags! {
    ANY = 0 << 0,
    AERO = 1 << 0, ELECTRO = 2 << 0, FUSION = 3 << 0, GLACIO = 4 << 0, SPECTRO = 5 << 0, HAVOC = 6 << 0,
    PHYSICAL = 7 << 0,
    BASIC = 1 << TYPE, HEAVY = 2 << TYPE, SKILL = 3 << TYPE, LIBERATION = 4 << TYPE, INTRO = 5 << TYPE,
    OUTRO = 6 << TYPE, ECHO = 7 << TYPE, STATUS = 8 << TYPE, BREAK = 9 << TYPE, RUPTURE = 10 << TYPE,
    CONCORD = 11 << TYPE, HACK = 12 << TYPE, UTILITY = 13 << TYPE,
    COORDINATED = 1 << SUBTYPE, SPECTRO_FRAZZLE = 2 << SUBTYPE, AERO_EROSION = 3 << SUBTYPE,
    FUSION_BURST = 4 << SUBTYPE, GLACIO_CHAFE = 5 << SUBTYPE, ELECTRO_FLARE = 6 << SUBTYPE,
}
// Of no element, type or subtype, where ANY on a bullet takes its action's, and on an action its cast's.
pub const NONE: Tag = Tag(1 << 18);
impl Tag {
    pub const fn or(self, other: Tag) -> Tag {
        if self.0 == ANY.0 { other } else { self }
    }
    pub const fn word(element: Tag, kind: Tag, subtype: Tag) -> u32 {
        (element.0 | kind.0 | subtype.0) & !NONE.0
    }
    pub const fn is_subtype(self) -> bool {
        self.0 >> SUBTYPE != 0
    }
    const fn band(self) -> u32 {
        0x3f << if self.0 >> SUBTYPE != 0 {
            SUBTYPE
        } else if self.0 >> TYPE != 0 {
            TYPE
        } else {
            0
        }
    }
    // The word with this in its own band.
    pub const fn over(self, word: u32) -> u32 {
        word & !self.band() | self.0
    }
    pub const fn tags(self, word: u32) -> bool {
        self.0 == 0 || word & self.band() == self.0
    }
}

pub type StatLine = (Stat, f64, Tag);

#[derive(Clone)]
pub struct Row {
    pub of: [f64; STATS],
    pub word: u32,
    // Each line as it is paid, where asked for, and by whom if not by the gear running.
    pub log: Option<Vec<(Option<&'static Gear>, StatLine)>>,
}
// Percents summed in another order land a hair under the whole number they make.
pub fn floored(value: f64) -> f64 {
    (value + 1e-7).floor()
}
impl Row {
    pub const fn new(word: u32) -> Row {
        Row { of: [0.0; STATS], word, log: None }
    }
    pub fn paid(word: u32, lines: &[StatLine]) -> Row {
        let mut row = Row::new(word);
        row.pay(lines, 1.0);
        row
    }
    pub fn get(&self, stat: Stat) -> f64 {
        self.of[stat as usize]
    }
    pub fn pct(&self, stat: Stat) -> f64 {
        self.get(stat) / 100.0
    }
    pub fn fold(&self, base: Stat) -> f64 {
        let b = base as usize;
        let (whole, bonus) = (self.of[b].floor(), self.of[b + Stat::BonusAtk as usize]);
        whole + floored(whole * bonus / 100.0) + self.of[b + Stat::FlatAtk as usize]
    }
    pub fn read(&self, stat: Stat) -> f64 {
        if matches!(stat, Stat::BaseAtk | Stat::BaseHp | Stat::BaseDef) { self.fold(stat) } else { self.get(stat) }
    }
    pub fn add(&mut self, stat: Stat, value: f64, tag: Tag) {
        if !tag.tags(self.word) {
            return;
        }
        self.of[stat as usize] += value;
        if let Some(log) = &mut self.log {
            log.push((None, (stat, value, tag)));
        }
        if tag.is_subtype() {
            let split = match stat {
                Stat::Amp => Stat::SubtypeAmp,
                Stat::CritRate => Stat::SubtypeCritRate,
                Stat::CritDmg => Stat::SubtypeCritDmg,
                Stat::UniqueAmp1 => Stat::SubtypeUniqueAmp1,
                Stat::UniqueAmp2 => Stat::SubtypeUniqueAmp2,
                Stat::DamageReduce => Stat::SubtypeDamageReduce,
                _ => return,
            };
            self.of[split as usize] += value;
        } else if tag == BASIC && stat == Stat::DmgBonus {
            self.of[Stat::BasicDmgBonus as usize] += value;
        }
    }
    // All that `lines` adds is another gear's doing.
    pub fn credit(&mut self, gear: &'static Gear, lines: impl FnOnce(&mut Row)) {
        let from = self.log.as_ref().map_or(0, Vec::len);
        lines(self);
        self.log.iter_mut().flatten().skip(from).for_each(|(by, _)| *by = Some(gear));
    }
    // Its log goes on there.
    pub fn shown_with(&mut self, lines: &[StatLine]) -> Row {
        Row { log: self.log.take(), ..self.plus(&Row::paid(self.word, lines)) }
    }
    pub fn plus(&self, other: &Row) -> Row {
        Row { of: std::array::from_fn(|k| self.of[k] + other.of[k]), word: self.word, log: None }
    }
    pub fn pay(&mut self, lines: &[StatLine], stacks: f64) {
        for &(stat, value, tag) in lines {
            self.add(stat, value * stacks, tag);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WeaponType {
    Sword,
    Broadblade,
    Pistols,
    Gauntlets,
    Rectifier,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rarity {
    Limited,
    FreeS6,
    FreeS2,
    FreeS0,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Position {
    // Either, or as it was.
    #[default]
    Any,
    Grounded,
    Midair,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Cast {
    Basic,
    Heavy,
    Skill,
    Liberation,
    Intro,
    DodgeCounter,
    GroundDodge,
    PerfectDodge,
    Echo,
    AirDodge,
    Outro,
    TuneBreak,
    #[default]
    None,
    Jump,
    ConcordResponse,
    RuptureResponse,
    HackResponse,
}
impl Cast {
    pub const fn is_dodge(self) -> bool {
        matches!(self, Cast::GroundDodge | Cast::PerfectDodge | Cast::AirDodge)
    }
    pub const fn name(self) -> &'static str {
        match self {
            Cast::Basic => "Basic",
            Cast::Heavy => "Heavy",
            Cast::Skill => "Skill",
            Cast::Liberation => "Liberation",
            Cast::Intro => "Intro",
            Cast::DodgeCounter => "Dodge Counter",
            Cast::GroundDodge => "Ground Dodge",
            Cast::PerfectDodge => "Perfect Dodge",
            Cast::Echo => "Echo",
            Cast::AirDodge => "Air Dodge",
            Cast::Outro => "Outro",
            Cast::TuneBreak => "Tune Break",
            Cast::None => "",
            Cast::Jump => "Jump",
            Cast::ConcordResponse => "Tune Concord Response",
            Cast::RuptureResponse => "Tune Rupture Response",
            Cast::HackResponse => "Tune Hack Response",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Body {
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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Input {
    Basic,
    BasicHold,
    Skill,
    SkillHold,
    Liberation,
    LiberationHold,
    Echo,
    Dodge,
    // The Dodge button as a hit lands: a perfect dodge is picked only against others.
    PerfectDodge,
    Jump,
    TuneBreak,
    Intro,
    SwapOut,
    SwapIn,
    // Plays itself as the press before it ends (Brant's flips).
    Auto,
    // Nobody's press: a summon, a field's hit, a wait.
    None,
    // Whatever its cast is on.
    Any,
}
pub const INPUTS: usize = Input::None as usize + 1;
impl Position {
    pub fn or(self, other: Position) -> Position {
        if self == Position::Any { other } else { self }
    }
}
impl Input {
    pub const fn held(self) -> bool {
        matches!(self, Input::BasicHold | Input::SkillHold | Input::LiberationHold)
    }
    pub const fn dodges(self) -> bool {
        matches!(self, Input::Dodge | Input::PerfectDodge)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Node {
    None,
    Normal,
    Skill,
    Forte,
    Liberation,
    Intro,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scaling {
    None,
    Fixed,
    Atk,
    Hp,
    Def,
    Dot,
    Tune,
    // Tune with the enemy's DEF left out.
    Concord,
}
