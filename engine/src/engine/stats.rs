use super::fight::Fight;
use super::gear::{Convert, Gear};
use std::ops::Range;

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
    // Whether a fight goes by it, and not its damage alone.
    pub const fn steers(self) -> bool {
        use Stat::*;
        matches!(self, OfftuneBuildup | OfftuneMult | HitEnergyMult | AddMv | MulMv)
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
// Of no element, type or subtype, where ANY on a bullet takes its action's, and on an action its type is the data's.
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
    // Whether a word has both an element and a type.
    pub const fn is_whole(word: u32) -> bool {
        word & 0x3f != 0 && word & 0x3f << TYPE != 0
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
    // As the data has it.
    Any,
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
            Cast::None | Cast::Any => "",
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
    // As the data has it.
    Any,
}
pub const INPUTS: usize = Input::None as usize + 1;
impl Position {
    pub fn or(self, other: Position) -> Position {
        if self == Position::Any { other } else { self }
    }
}
impl Cast {
    pub fn or(self, other: Cast) -> Cast {
        if self == Cast::Any { other } else { self }
    }
}
impl Scaling {
    pub fn or(self, other: Scaling) -> Scaling {
        if self == Scaling::None { other } else { self }
    }
}
impl Input {
    pub fn or(self, other: Input) -> Input {
        if self == Input::Any { other } else { self }
    }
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

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Scaling {
    #[default]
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

const DOT: f64 = 3674.0;
const TUNE: f64 = 10027.0;
const OWN_DEF: f64 = 1520.0;
const ENEMY_DEF: f64 = 1592.0;

pub type Converts = Vec<(&'static Convert, f64)>;
pub fn same_converts(a: &[(&Convert, f64)], b: &[(&Convert, f64)]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| std::ptr::eq(x.0, y.0) && x.1 == y.1)
}
// All a hit's damage comes to but for its member's main stats and substats, which change nothing in the fight.
#[derive(Clone)]
pub struct Paid {
    pub row: Row,
    // What turns one of its stats into another, in order.
    pub converts: Converts,
}
impl Paid {
    // With what none of its member's main stats and substats has a part in turned already.
    pub fn turned(&self) -> Row {
        let mut row = self.row.clone();
        let own = self.converts.iter().filter(|(convert, _)| convert.from.off_echoes());
        own.for_each(|(convert, stacks)| convert.pay(*stacks, &mut row));
        row
    }
    // `turned`: that, and those come on top of it.
    pub fn on(&self, turned: &Row, echoes: &Row) -> Row {
        let mut row = turned.plus(echoes);
        let own = self.converts.iter().filter(|(convert, _)| !convert.from.off_echoes());
        own.for_each(|(convert, stacks)| convert.pay(*stacks, &mut row));
        row
    }
}
pub struct Landed {
    // On the game clock.
    pub at: i32,
    pub row: usize,
    pub who: usize,
    pub mv: f64,
    pub scaling: Scaling,
    // In its member's `paid`.
    pub paid: usize,
    // What the gear it was played beside pays it, in `Layers::hits`.
    pub beside: Range<usize>,
}
impl Fight {
    pub fn paid(&self, hit: &Landed) -> &Paid {
        &self.members[hit.who].paid[hit.paid]
    }
}

pub fn motion_value(mv: f64, row: &Row) -> f64 {
    (mv + row.get(Stat::AddMv)) * (1.0 + row.pct(Stat::MulMv))
}

fn res_factor(res: f64) -> f64 {
    if res < 0.0 {
        1.0 - res / 2.0
    } else if res < 0.8 {
        1.0 - res
    } else {
        1.0 / (1.0 + 5.0 * res)
    }
}

// Before the game floors it.
pub struct Dealt {
    plain: f64,
    rate: f64,
    crit: f64,
}
impl Dealt {
    pub fn average(&self) -> f64 {
        let crit = if self.rate >= 1.0 { self.crit } else { (1.0 - self.rate) + self.crit * self.rate };
        (self.plain * crit).floor()
    }
    pub fn plain(&self) -> f64 {
        self.plain.floor()
    }
    pub fn crit(&self) -> f64 {
        (self.plain * self.crit).floor()
    }
}
// The order of every product is the TypeScript engine's, so both round alike.
pub fn dealt(scaling: Scaling, mv: f64, row: &Row) -> Dealt {
    let flat = |plain| Dealt { plain, rate: 0.0, crit: 1.0 };
    let stat = match scaling {
        Scaling::None => return flat(0.0),
        Scaling::Fixed => return flat(mv / 100.0),
        Scaling::Atk => row.fold(Stat::BaseAtk),
        Scaling::Hp => row.fold(Stat::BaseHp),
        Scaling::Def => row.fold(Stat::BaseDef),
        Scaling::Dot => DOT,
        Scaling::Tune | Scaling::Concord => TUNE,
    };
    let dot = scaling == Scaling::Dot;
    let tune = matches!(scaling, Scaling::Tune | Scaling::Concord);
    let pierce = if dot { 0.0 } else { 1.0 };
    let own = |whole: Stat, subtype: Stat| row.pct(if dot { subtype } else { whole });

    let amp = if tune { 1.0 } else { 1.0 + own(Stat::Amp, Stat::SubtypeAmp) };
    let bonus = if dot || tune { 1.0 } else { 1.0 + row.pct(Stat::DmgBonus) };
    let boost = if tune { 1.0 + row.pct(Stat::TBB) } else { 1.0 };
    let res = (0.0 - row.pct(Stat::ResIgnore) * pierce - row.pct(Stat::ResReduce)) * 100.0;
    let def = if scaling == Scaling::Concord {
        1.0
    } else {
        // The game floors the reduced DEF, then takes the pen (off base) unfloored.
        let left =
            (ENEMY_DEF * (1.0 - row.pct(Stat::DefReduce))).floor() - ENEMY_DEF * pierce * row.get(Stat::DefPen) / 100.0;
        let shred = 1.0 - ((1.0 - pierce * row.get(Stat::DefIgnore) / 100.0) * left) / ENEMY_DEF;
        OWN_DEF / (OWN_DEF + (1.0 - shred) * ENEMY_DEF)
    };
    let unique1 = 1.0 + own(Stat::UniqueAmp1, Stat::SubtypeUniqueAmp1);
    let unique2 = 1.0 + own(Stat::UniqueAmp2, Stat::SubtypeUniqueAmp2);
    let reduce = (1.0 - own(Stat::DamageReduce, Stat::SubtypeDamageReduce)).max(0.0);
    let matrix = 1.0 / (1.0 + pierce * row.get(Stat::MatrixEqualizer) / 100.0);
    let (rate, crit) = if dot || tune {
        let crit = row.pct(Stat::SubtypeCritDmg);
        (row.pct(Stat::SubtypeCritRate), if crit == 0.0 { 1.0 } else { crit })
    } else {
        (row.pct(Stat::CritRate), row.pct(Stat::CritDmg))
    };

    let final_mv = motion_value(mv, row) / 10000.0;
    let plain = final_mv
        * floored(stat)
        * amp
        * bonus
        * boost
        * res_factor(res / 100.0)
        * def
        * unique1
        * unique2
        * reduce
        * matrix;
    Dealt { plain, rate, crit }
}
