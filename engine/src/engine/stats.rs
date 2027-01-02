use super::effect::{Convert, Effect};
use super::fight::Fight;
use super::levels::{DOT, ENEMY_DEF, OWN_DEF, TUNE};
use super::totals::Together;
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
    // What the game amplifies by with no key. The rest are by theirs, a factor each.
    Amp,
    Amp2,
    Amp3,
    Amp6,
    Amp7,
    Amp8,
    Amp9,
    Amp1002,
    Amp1311,
    Amp3203,
    AmpStrain,
    DamageReduce,
    MatrixEqualizer,
    ResIgnore,
    DefIgnore,
    DefPen,
    HealingBonus,
    HealingReceived,
    ResReduce,
    DefReduce,
    // The share of `DmgBonus` that came in scoped to Basic: the total above has it summed in.
    BasicDmgBonus,
}
const KEYED: [Stat; 10] = {
    use Stat::*;
    [Amp2, Amp3, Amp6, Amp7, Amp8, Amp9, Amp1002, Amp1311, Amp3203, AmpStrain]
};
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
pub const STATS: usize = Stat::BasicDmgBonus as usize + 1;

// One word holds a hit's tags: Attribute in bits 0-5, Type in 6-11, Subtype in 12-17. Above them is what of its stats
// counts only where it names the hit's own subtype.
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
const DOT_HIT: u32 = 1 << 19;
const TUNE_HIT: u32 = 1 << 20;
const TUNE_OWN: u64 = bits(&[Stat::CritRate, Stat::CritDmg]);
const DOT_OWN: u64 = TUNE_OWN | bits(&[Stat::Amp, Stat::DamageReduce, Stat::MatrixEqualizer]) | bits(&KEYED);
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
    const fn is_tune(self) -> bool {
        self.0 >> TYPE & 0x3f >= BREAK.0 >> TYPE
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
    // Whether a stat under this tag counts for a hit.
    pub const fn pays(self, stat: Stat, word: u32) -> bool {
        let own = if word & DOT_HIT != 0 {
            DOT_OWN
        } else if word & TUNE_HIT != 0 {
            TUNE_OWN
        } else {
            0
        };
        self.tags(word) && (self.is_subtype() || self.is_tune() && word & TUNE_HIT != 0 || own & 1 << stat as u64 == 0)
    }
}

pub type StatLine = (Stat, f64, Tag);
// What lines come to on hits of one word: a place in `Row::of` and what goes there, in order.
pub type Adds = Vec<(usize, f64)>;
pub fn adds(word: u32, lines: &[StatLine]) -> impl Iterator<Item = (usize, f64)> {
    let tagged = lines.iter().filter(move |(stat, _, tag)| tag.pays(*stat, word));
    tagged.flat_map(|&(stat, value, tag)| {
        [Some(stat), split(stat, tag)].into_iter().flatten().map(move |stat| (stat as usize, value))
    })
}
// Where a line is counted a second time, for the hits that take only what names them.
pub fn split(stat: Stat, tag: Tag) -> Option<Stat> {
    (tag == BASIC && stat == Stat::DmgBonus).then_some(Stat::BasicDmgBonus)
}

#[derive(Clone)]
pub struct Row {
    pub of: [f64; STATS],
    pub word: u32,
    // Each line as it is paid, where asked for, and by whom if not by the effect running.
    pub log: Option<Vec<(Option<&'static Effect>, StatLine)>>,
}
pub struct Payment<'a>(pub(super) &'a mut Row);
impl Payment<'_> {
    pub fn add(&mut self, stat: Stat, value: f64, tag: Tag) {
        self.0.add(stat, value, tag);
    }
    pub fn pay(&mut self, lines: &[StatLine], stacks: f64) {
        self.0.pay(lines, stacks);
    }
    #[inline(always)]
    pub fn credit(&mut self, effect: &'static Effect, lines: impl FnOnce(&mut Payment)) {
        self.0.credit(effect, |row| lines(&mut Payment(row)));
    }
}
// Percents summed in another order land a hair under the whole number they make.
#[inline]
pub fn floored(value: f64) -> f64 {
    whole(value + 1e-7)
}
// The nearest whole number of anything under 2^51: this far up only whole numbers are. A floor or a ceiling by the
// processor's own instruction is a call on most.
#[inline]
fn nearest(value: f64) -> f64 {
    const UP: f64 = 6_755_399_441_055_744.0;
    (value + UP) - UP
}
#[inline]
pub fn whole(value: f64) -> f64 {
    let nearest = nearest(value);
    nearest - if nearest > value { 1.0 } else { 0.0 }
}
// As the game rounds a hit, but that one a hair over a whole number is that number: the game's own rates, of single
// precision, land under it.
#[inline]
pub fn ceiled(value: f64) -> f64 {
    let nearest = nearest(value);
    nearest + if nearest < value - 1e-7 { 1.0 } else { 0.0 }
}
#[inline]
pub fn fold(base: f64, bonus: f64, flat: f64) -> f64 {
    let base = whole(base);
    floored(base + base * bonus / 100.0 + flat)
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
    // Two rows that are equal have the same: all of it summed, four at a time.
    pub(super) fn mark(&self) -> f64 {
        let mut lanes = [0.0; 4];
        for four in self.of.chunks(4) {
            lanes.iter_mut().zip(four).for_each(|(sum, n)| *sum += n);
        }
        lanes.iter().sum()
    }
    // Every number looked at, as that is a few instructions for all of them.
    pub(super) fn is_same(&self, other: &Row) -> bool {
        self.word == other.word && self.of.iter().zip(&other.of).fold(true, |same, (a, b)| same & (a == b))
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
        if !tag.pays(stat, self.word) {
            return;
        }
        self.put(stat, value, tag);
        if let Some(log) = &mut self.log {
            log.push((None, (stat, value, tag)));
        }
    }
    #[inline]
    fn put(&mut self, stat: Stat, value: f64, tag: Tag) {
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
    // All that `lines` adds is another effect's doing.
    #[inline(always)]
    pub fn credit(&mut self, effect: &'static Effect, lines: impl FnOnce(&mut Row)) {
        let from = self.log.as_ref().map_or(0, Vec::len);
        lines(self);
        self.log.iter_mut().flatten().skip(from).for_each(|(by, _)| *by = Some(effect));
    }
    // Its log goes on there.
    pub fn shown_with(&mut self, lines: &[StatLine]) -> Row {
        Row { log: self.log.take(), ..self.plus(&Row::paid(self.word, lines)) }
    }
    pub fn plus(&self, other: &Row) -> Row {
        Row { of: std::array::from_fn(|k| self.of[k] + other.of[k]), word: self.word, log: None }
    }
    // Most of what a hit is paid comes through here: where nothing is left out but by tag, the loop calls nothing.
    pub fn pay(&mut self, lines: &[StatLine], stacks: f64) {
        let word = self.word;
        if word & (DOT_HIT | TUNE_HIT) != 0 || self.log.is_some() {
            return self.pay_each(lines, stacks);
        }
        for &(stat, value, tag) in lines.iter().filter(|(.., tag)| tag.tags(word)) {
            self.put(stat, value * stacks, tag);
        }
    }
    #[cold]
    fn pay_each(&mut self, lines: &[StatLine], stacks: f64) {
        lines.iter().for_each(|&(stat, value, tag)| self.add(stat, value * stacks, tag));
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
    // What a word says of it.
    pub const fn hit(self) -> u32 {
        match self {
            Scaling::Dot => DOT_HIT,
            Scaling::Tune | Scaling::Concord => TUNE_HIT,
            _ => 0,
        }
    }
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
impl Input {
    pub fn or(self, other: Input) -> Input {
        if self == Input::Any { other } else { self }
    }
    pub const fn held(self) -> bool {
        matches!(self, Input::BasicHold | Input::SkillHold | Input::LiberationHold)
    }
    // The button it is a press of.
    pub const fn button(self) -> Input {
        match self {
            Input::BasicHold => Input::Basic,
            Input::SkillHold => Input::Skill,
            Input::LiberationHold => Input::Liberation,
            Input::PerfectDodge => Input::Dodge,
            input => input,
        }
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
#[derive(Clone)]
pub struct Alike {
    pub who: usize,
    pub scaling: Scaling,
    // In their member's `paid`.
    pub paid: usize,
    // The one that it paid before these.
    pub(super) before: Option<usize>,
    // What the effect they were played beside pays them, in `Layers::hits`.
    pub beside: Range<usize>,
}
#[derive(Clone)]
pub struct Landed {
    // On the game clock.
    pub at: i32,
    pub row: usize,
    pub mv: f64,
    pub alike: usize,
}
impl Fight {
    pub fn paid(&self, alike: &Alike) -> &Paid {
        &self.members[alike.who].paid[alike.paid]
    }
}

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

// Before the game rounds it up.
#[derive(Clone)]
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
        ceiled(self.plain)
    }
    pub fn crit(&self) -> f64 {
        ceiled(self.plain * self.crit)
    }
}
// A hit crits or it doesn't, and is rounded up as either. The rate is taken to the nearest 2^-20: a whole number's share by
// it is exact, and so is any sum of those, in whatever order.
#[inline]
fn average(plain: f64, rate: f64, crit: f64) -> f64 {
    const STEPS: f64 = 6_442_450_944.0;
    let rate = if rate < 1.0 { rate } else { 1.0 };
    let rate = (rate + STEPS) - STEPS;
    ceiled(plain) * (1.0 - rate) + ceiled(plain * crit) * rate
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
    by: [f64; 9],
    rate: f64,
    crit: f64,
}
impl Factors {
    pub fn new(scaling: Scaling, row: &Row) -> Factors {
        let dot = scaling == Scaling::Dot;
        let tune = matches!(scaling, Scaling::Tune | Scaling::Concord);
        let pierce = if dot { 0.0 } else { 1.0 };

        let amp = if tune { 1.0 } else { 1.0 + row.pct(Stat::Amp) };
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
        let keyed = KEYED.iter().fold(1.0, |all, &stat| all * (1.0 + row.pct(stat)));
        let reduce = (1.0 - row.pct(Stat::DamageReduce)).max(0.0);
        let matrix = 1.0 / (1.0 + row.get(Stat::MatrixEqualizer) / 100.0);
        Factors {
            scaling,
            mv: (row.get(Stat::AddMv), row.pct(Stat::MulMv)),
            by: [1.0, amp, 1.0, boost, res_factor(res / 100.0), def, keyed, reduce, matrix],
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
        self.by[0] = stat;
        (self.rate, self.crit) = (row.pct(Stat::CritRate), row.pct(Stat::CritDmg));
        if self.scaling.echoed().is_some() {
            self.by[2] = 1.0 + row.pct(Stat::DmgBonus);
        } else if self.crit == 0.0 {
            self.crit = 1.0;
        }
        self
    }
    // A bit for each stat but those a hit has a stat, its bonus and its Crits from.
    pub const HELD: u64 = bits(&[
        Stat::TBB,
        Stat::Amp,
        Stat::DamageReduce,
        Stat::MatrixEqualizer,
        Stat::ResIgnore,
        Stat::ResReduce,
        Stat::DefIgnore,
        Stat::DefReduce,
        Stat::DefPen,
    ]) | bits(&KEYED);
    pub const OWN_MV: u64 = bits(&[Stat::AddMv, Stat::MulMv]);
    // What else counts for a hit that scales with none of its member's stats, and for one that does.
    pub const OFF_STAT: u64 = Factors::OWN_MV | bits(&[Stat::CritRate, Stat::CritDmg]);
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
    // What several hits deal on average, each taken to gain half a point as it is rounded up.
    pub fn total(&self, Together { mv, hits }: Together) -> f64 {
        let plain = match self.scaling {
            Scaling::None => return 0.0,
            Scaling::Fixed => mv / 100.0,
            _ => (mv + self.mv.0 * hits) * (1.0 + self.mv.1) / 10000.0 * self.by.iter().product::<f64>(),
        };
        let rate = self.rate.min(1.0);
        plain * (1.0 - rate + self.crit * rate) + hits / 2.0
    }
    // All but the stat, its bonus and the Crits.
    pub fn held(&self) -> f64 {
        self.by[1] * self.by[3..].iter().product::<f64>()
    }
    // What a hit deals on average on another stat, bonus, Crit Rate and Crit DMG.
    #[inline]
    pub fn average(&self, raised: f64, stat: f64, bonus: f64, rate: f64, crit: f64) -> f64 {
        let held = self.by[3..].iter().fold(raised / 10000.0 * stat * self.by[1] * bonus, |plain, by| plain * by);
        average(held, rate, crit)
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
