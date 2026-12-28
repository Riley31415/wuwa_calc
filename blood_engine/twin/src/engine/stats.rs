use super::gear::Convert;
use super::totals::Together;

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
    // A base stat, its bonus and its flat: what it stands for.
    pub const fn folds(self) -> Option<[Stat; 3]> {
        match self {
            Stat::BaseAtk => Some([Stat::BaseAtk, Stat::BonusAtk, Stat::FlatAtk]),
            Stat::BaseHp => Some([Stat::BaseHp, Stat::BonusHp, Stat::FlatHp]),
            Stat::BaseDef => Some([Stat::BaseDef, Stat::BonusDef, Stat::FlatDef]),
            _ => None,
        }
    }
    // A bit for each stat it stands for.
    pub fn bits(self) -> u64 {
        self.folds().map_or(1 << self as u64, |parts| bits(&parts))
    }
    // Whether a fight goes by it, and not its damage alone.
    pub const fn steers(self) -> bool {
        use Stat::*;
        matches!(self, OfftuneBuildup | OfftuneMult | HitEnergyMult)
    }
}
const fn bits(stats: &[Stat]) -> u64 {
    let (mut bits, mut at) = (0, 0);
    while at < stats.len() {
        bits |= 1 << stats[at] as u64;
        at += 1;
    }
    bits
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
// What lines come to on hits of one word: a place in `Row::of` and what goes there, in order.
pub type Adds = Vec<(usize, f64)>;
pub fn adds(word: u32, lines: &[StatLine]) -> Adds {
    let tagged = lines.iter().filter(|(.., tag)| tag.tags(word));
    let both = |&(stat, value, tag): &StatLine| {
        [Some(stat), split(stat, tag)].into_iter().flatten().map(move |stat| (stat as usize, value))
    };
    tagged.flat_map(both).collect()
}
// Where a line is counted a second time, for the hits that take only what names them.
pub fn split(stat: Stat, tag: Tag) -> Option<Stat> {
    if !tag.is_subtype() {
        return (tag == BASIC && stat == Stat::DmgBonus).then_some(Stat::BasicDmgBonus);
    }
    match stat {
        Stat::Amp => Some(Stat::SubtypeAmp),
        Stat::CritRate => Some(Stat::SubtypeCritRate),
        Stat::CritDmg => Some(Stat::SubtypeCritDmg),
        Stat::UniqueAmp1 => Some(Stat::SubtypeUniqueAmp1),
        Stat::UniqueAmp2 => Some(Stat::SubtypeUniqueAmp2),
        Stat::DamageReduce => Some(Stat::SubtypeDamageReduce),
        _ => None,
    }
}

#[derive(Clone)]
pub struct Row {
    pub of: [f64; STATS],
    pub word: u32,
}
// Percents summed in another order land a hair under the whole number they make.
#[inline]
pub fn floored(value: f64) -> f64 {
    whole(value + 1e-7)
}
// `f64::floor` for anything under 2^51, without the call that is on most processors: this far up only whole numbers are.
#[inline]
pub fn whole(value: f64) -> f64 {
    const UP: f64 = 6_755_399_441_055_744.0;
    let nearest = (value + UP) - UP;
    nearest - if nearest > value { 1.0 } else { 0.0 }
}
#[inline]
pub fn fold(base: f64, bonus: f64, flat: f64) -> f64 {
    let base = whole(base);
    base + floored(base * bonus / 100.0) + flat
}
impl Row {
    pub const fn new(word: u32) -> Row {
        Row { of: [0.0; STATS], word }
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
    pub fn read(&self, stat: Stat) -> f64 {
        match stat.folds() {
            Some([base, bonus, flat]) => fold(self.get(base), self.get(bonus), self.get(flat)),
            None => self.get(stat),
        }
    }
    pub fn add(&mut self, stat: Stat, value: f64, tag: Tag) {
        if !tag.tags(self.word) {
            return;
        }
        self.of[stat as usize] += value;
        if let Some(split) = split(stat, tag) {
            self.of[split as usize] += value;
        }
    }
    // Lines already told apart by its word.
    pub fn take(&mut self, adds: &Adds) {
        adds.iter().for_each(|&(stat, value)| self.of[stat] += value);
    }
    pub fn adds(&self) -> Adds {
        self.of.iter().copied().enumerate().filter(|(_, value)| *value != 0.0).collect()
    }
    pub fn plus(&self, other: &Row) -> Row {
        Row { of: std::array::from_fn(|k| self.of[k] + other.of[k]), word: self.word }
    }
    pub fn pay(&mut self, lines: &[StatLine], stacks: f64) {
        for &(stat, value, tag) in lines {
            self.add(stat, value * stacks, tag);
        }
    }
}

impl Scaling {
    // The stat a hit scales with, which main stats and substats raise.
    pub const fn echoed(self) -> Option<Stat> {
        match self {
            Scaling::Atk => Some(Stat::BaseAtk),
            Scaling::Hp => Some(Stat::BaseHp),
            Scaling::Def => Some(Stat::BaseDef),
            _ => None,
        }
    }
    pub fn or(self, other: Scaling) -> Scaling {
        if self == Scaling::None { other } else { self }
    }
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

pub fn motion_value(mv: f64, row: &Row) -> f64 {
    raised(mv, row.get(Stat::AddMv), row.pct(Stat::MulMv))
}
#[inline]
pub fn raised(mv: f64, add: f64, mul: f64) -> f64 {
    (mv + add) * (1.0 + mul)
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
        average(self.plain, self.rate, self.crit)
    }
    pub fn plain(&self) -> f64 {
        whole(self.plain)
    }
    pub fn crit(&self) -> f64 {
        whole(self.plain * self.crit)
    }
}
fn average(plain: f64, rate: f64, crit: f64) -> f64 {
    whole(plain * on_average(rate, crit))
}
// What a Crit is worth on average.
pub fn on_average(rate: f64, crit: f64) -> f64 {
    if rate >= 1.0 { crit } else { (1.0 - rate) + crit * rate }
}
pub fn dealt(scaling: Scaling, mv: f64, row: &Row) -> Dealt {
    Factors::new(scaling, row).dealt(mv)
}
// What a hit's stats do to it, whatever its motion value.
#[derive(Clone, Copy)]
pub struct Factors {
    scaling: Scaling,
    // What is added to its motion value, and then multiplied.
    mv: (f64, f64),
    by: [f64; 10],
    rate: f64,
    crit: f64,
}
impl Factors {
    pub fn new(scaling: Scaling, row: &Row) -> Factors {
        let dot = scaling == Scaling::Dot;
        let tune = matches!(scaling, Scaling::Tune | Scaling::Concord);
        let pierce = if dot { 0.0 } else { 1.0 };
        let own = |whole: Stat, subtype: Stat| row.pct(if dot { subtype } else { whole });

        let amp = if tune { 1.0 } else { 1.0 + own(Stat::Amp, Stat::SubtypeAmp) };
        let boost = if tune { 1.0 + row.pct(Stat::TBB) } else { 1.0 };
        let res = (0.0 - row.pct(Stat::ResIgnore) * pierce - row.pct(Stat::ResReduce)) * 100.0;
        let def = if scaling == Scaling::Concord {
            1.0
        } else {
            // The game floors the reduced DEF, then takes the pen (off base) unfloored.
            let left = whole(ENEMY_DEF * (1.0 - row.pct(Stat::DefReduce)))
                - ENEMY_DEF * pierce * row.get(Stat::DefPen) / 100.0;
            let shred = 1.0 - ((1.0 - pierce * row.get(Stat::DefIgnore) / 100.0) * left) / ENEMY_DEF;
            OWN_DEF / (OWN_DEF + (1.0 - shred) * ENEMY_DEF)
        };
        let unique1 = 1.0 + own(Stat::UniqueAmp1, Stat::SubtypeUniqueAmp1);
        let unique2 = 1.0 + own(Stat::UniqueAmp2, Stat::SubtypeUniqueAmp2);
        let reduce = (1.0 - own(Stat::DamageReduce, Stat::SubtypeDamageReduce)).max(0.0);
        let matrix = 1.0 / (1.0 + pierce * row.get(Stat::MatrixEqualizer) / 100.0);
        Factors {
            scaling,
            mv: (row.get(Stat::AddMv), row.pct(Stat::MulMv)),
            by: [1.0, amp, 1.0, boost, res_factor(res / 100.0), def, unique1, unique2, reduce, matrix],
            rate: 0.0,
            crit: 1.0,
        }
        .on(row)
    }
    fn on(mut self, row: &Row) -> Factors {
        let stat = match self.scaling {
            Scaling::None | Scaling::Fixed => return self,
            Scaling::Atk | Scaling::Hp | Scaling::Def => self.scaling.echoed().map_or(0.0, |stat| row.read(stat)),
            Scaling::Dot => DOT,
            Scaling::Tune | Scaling::Concord => TUNE,
        };
        self.by[0] = floored(stat);
        if self.scaling.echoed().is_none() {
            let crit = row.pct(Stat::SubtypeCritDmg);
            (self.rate, self.crit) = (row.pct(Stat::SubtypeCritRate), if crit == 0.0 { 1.0 } else { crit });
        } else {
            self.by[2] = 1.0 + row.pct(Stat::DmgBonus);
            (self.rate, self.crit) = (row.pct(Stat::CritRate), row.pct(Stat::CritDmg));
        }
        self
    }
    // A bit for each stat but those a hit has a stat, its bonus and its Crits from.
    pub const HELD: u64 = bits(&[
        Stat::TBB,
        Stat::Amp,
        Stat::UniqueAmp1,
        Stat::UniqueAmp2,
        Stat::DamageReduce,
        Stat::MatrixEqualizer,
        Stat::ResIgnore,
        Stat::ResReduce,
        Stat::DefIgnore,
        Stat::DefReduce,
        Stat::DefPen,
        Stat::SubtypeAmp,
        Stat::SubtypeUniqueAmp1,
        Stat::SubtypeUniqueAmp2,
        Stat::SubtypeDamageReduce,
    ]);
    pub const OWN_MV: u64 = bits(&[Stat::AddMv, Stat::MulMv]);
    // What else counts for a hit that scales with none of its member's stats, and for one that does.
    pub const OFF_STAT: u64 = Factors::OWN_MV | bits(&[Stat::SubtypeCritRate, Stat::SubtypeCritDmg]);
    const ON_STAT: u64 = Factors::OWN_MV | bits(&[Stat::DmgBonus, Stat::CritRate, Stat::CritDmg]);
    // A bit for each stat that counts for a hit.
    pub fn reads(scaling: Scaling) -> u64 {
        Factors::HELD | scaling.echoed().map_or(Factors::OFF_STAT, |stat| Factors::ON_STAT | stat.bits())
    }
    pub fn scaling(&self) -> Scaling {
        self.scaling
    }
    pub fn raised(&self, mv: f64) -> f64 {
        raised(mv, self.mv.0, self.mv.1)
    }
    // What several hits deal on average, each taken to lose half a point to its floor.
    pub fn total(&self, Together { mv, hits }: Together) -> f64 {
        let plain = match self.scaling {
            Scaling::None => return 0.0,
            Scaling::Fixed => mv / 100.0,
            _ => (mv + self.mv.0 * hits) * (1.0 + self.mv.1) / 10000.0 * self.by.iter().product::<f64>(),
        };
        plain * on_average(self.rate, self.crit) - hits / 2.0
    }
    // All but the stat, its bonus and the Crits.
    pub fn held(&self) -> f64 {
        self.by[1] * self.by[3..].iter().product::<f64>()
    }
    // What a hit deals on average on a stat, floored already, where that, its bonus and what a Crit is worth are others.
    #[inline]
    pub fn average(&self, raised: f64, stat: f64, bonus: f64, crit: f64) -> f64 {
        let held = self.by[3..].iter().fold(raised / 10000.0 * stat * self.by[1] * bonus, |plain, by| plain * by);
        whole(held * crit)
    }
    // The order of every product is the TypeScript engine's, so both round alike.
    pub fn dealt(&self, mv: f64) -> Dealt {
        let plain = match self.scaling {
            Scaling::None => 0.0,
            Scaling::Fixed => mv / 100.0,
            _ => self.by.iter().fold(self.raised(mv) / 10000.0, |plain, by| plain * by),
        };
        Dealt { plain, rate: self.rate, crit: self.crit }
    }
}
