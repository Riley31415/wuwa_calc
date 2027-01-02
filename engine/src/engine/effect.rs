use super::action::Action;
use super::facts::Changes;
use super::fight::Fight;
use super::frames::Kind;
use super::layers::{FIGHT, Layers};
use super::resonator::Resonator;
use super::room::keeps_room;
use super::sleep::{mark, marks};
use super::stats::*;
use super::time::Time;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

pub type E = &'static Effect;
pub type Hook = fn(&mut Fight);
pub type StatHook = fn(&Fight, &mut Payment);

#[derive(Clone, Copy)]
pub enum Trigger {
    Always,
    Never,
    Cast(&'static [Cast]),
    Action(&'static [&'static Action]),
    // Its nth bullet, 0 the first and -1 the last.
    Bullet(&'static Action, i32),
    Type(&'static [Tag]),
    // A hit whose damage is by one of these rows of the game's.
    Deals(&'static [u64]),
    // Its own holder put one of these on somebody in this action, or anybody did.
    Inflicts(&'static [E]),
    Applied(&'static [E]),
    Held(E),
    Team(E),
    Enemy(E),
    // Its own stacks as the phase started: one that revoked itself still pays its full count.
    Stacks(i32),
    Active,
    // A row's own rule, for what an effect pays by it beside what it pays by others: `Sleeps` is of the whole effect.
    Works(&'static [Ask]),
    SwapOut,
    Not(&'static Trigger),
    All(&'static [Trigger]),
    Any(&'static [Trigger]),
    If(fn(&Fight) -> bool),
    // The same, asked once the hit or cast has put up all it does.
    Inflicting(fn(&Fight) -> bool),
}
impl Trigger {
    pub const fn inflicts(&self) -> bool {
        match self {
            Trigger::Inflicts(_) | Trigger::Applied(_) | Trigger::Inflicting(_) => true,
            Trigger::All(parts) | Trigger::Any(parts) => {
                let mut i = 0;
                while i < parts.len() {
                    if parts[i].inflicts() {
                        return true;
                    }
                    i += 1;
                }
                false
            }
            _ => false,
        }
    }
    const fn is_steady(&self) -> bool {
        match self {
            Trigger::Always | Trigger::Never | Trigger::Stacks(_) => true,
            Trigger::Cast(_) | Trigger::Action(_) | Trigger::Bullet(..) | Trigger::Type(_) | Trigger::SwapOut => false,
            Trigger::Deals(_) => false,
            Trigger::Inflicts(_) | Trigger::Applied(_) | Trigger::Inflicting(_) | Trigger::If(_) => false,
            Trigger::Held(_) | Trigger::Team(_) | Trigger::Enemy(_) | Trigger::Active | Trigger::Works(_) => false,
            Trigger::Not(_) | Trigger::All(_) | Trigger::Any(_) => false,
        }
    }
    // The plain ones are answered in place: a call for those costs more than the answer.
    #[inline]
    pub fn met(&self, f: &Fight) -> bool {
        match *self {
            Trigger::Always => true,
            Trigger::Never => false,
            Trigger::Stacks(n) => f.stacks >= n,
            _ => self.met_by(f),
        }
    }
    #[inline(never)]
    fn met_by(&self, f: &Fight) -> bool {
        match *self {
            Trigger::Always | Trigger::Never | Trigger::Stacks(_) => unreachable!(),
            Trigger::Cast(casts) => casts.iter().any(|&c| f.casting(c)),
            Trigger::Action(actions) => actions.iter().any(|a| f.runs(a)),
            Trigger::Bullet(action, n) => f.runs(action) && f.on_bullet(n),
            Trigger::Type(tags) => tags.iter().any(|&t| f.is_type(t)),
            Trigger::Deals(rows) => f.hit().is_some_and(|hit| rows.contains(&hit.damage)),
            Trigger::Inflicts(effects) => effects.iter().any(|g| f.applied_by(g, f.who) > 0),
            Trigger::Applied(effects) => effects.iter().any(|g| f.applied(g) > 0),
            Trigger::Held(g) => f.is_held(g),
            Trigger::Team(g) => f.works_on(f.team(), g),
            Trigger::Enemy(g) => f.works_on(f.enemy(), g),
            Trigger::Active => f.is_active(),
            Trigger::Works(needs) => f.has_all(needs, f.effect, f.layer, f.who),
            Trigger::SwapOut => f.press.swap_out,
            Trigger::Not(t) => !t.met(f),
            Trigger::All(parts) => parts.iter().all(|t| t.met(f)),
            Trigger::Any(parts) => parts.iter().any(|t| t.met(f)),
            Trigger::If(test) | Trigger::Inflicting(test) => test(f),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Holder {
    Own,
    Team,
    // One each to all of the team, which each loses alone.
    Each,
    Enemy,
    // Whoever is on the field, for a change on anybody's cast or hit.
    Actor,
    // The resonator whose Intro comes next: as they press it, or as their Intro's QTE lands, which can be the team's.
    Next,
    Qte,
    QteTeam,
}
const EACH: i32 = -1;
// `n` stacks; 0 is one to give, all to take.
#[derive(Clone, Copy)]
pub struct Stacks {
    pub effect: E,
    pub n: i32,
    pub on: Holder,
}
impl Stacks {
    pub const fn n(self, n: i32) -> Stacks {
        Stacks { n, ..self }
    }
    // One for every stack of what its trigger asks was put up, or else of what the change takes.
    pub const fn each(self) -> Stacks {
        self.n(EACH)
    }
    pub(super) const fn is_each(&self) -> bool {
        self.n == EACH
    }
    #[inline]
    pub(super) fn given(&self, when: &Trigger, taken: i32, f: &Fight) -> i32 {
        if self.is_each() { Self::counted(when, taken, f) } else { self.n.max(1) }
    }
    #[inline(never)]
    fn counted(when: &Trigger, taken: i32, f: &Fight) -> i32 {
        match *when {
            Trigger::Applied(effects) => effects.iter().map(|g| f.applied(g)).sum(),
            _ => taken,
        }
    }
}
macro_rules! holders {
    ($($name:ident = $holder:ident),*) => {
        $(pub const fn $name(effect: E) -> Stacks { Stacks { effect, n: 0, on: Holder::$holder } })*
    };
}
holders! { own = Own, team = Team, each = Each, enemy = Enemy, actor = Actor, next = Next, qte = Qte, qte_team = QteTeam }

#[derive(Clone, Copy)]
pub enum BarMove {
    // So much of the first for each of the second they have.
    Each(Kind, f64, Kind),
    Set(Kind, f64),
}

// Runs in this order: taken, given, gained, moved, played.
#[derive(Clone, Copy)]
pub struct Change {
    pub when: Trigger,
    // So many frames into the press it answers, asked as it answers: lost where the press is cut before. Or `HANDOFF`.
    pub at: i32,
    // What is asked on that frame.
    pub then: Trigger,
    pub takes: &'static [Stacks],
    // What it takes is only counted.
    pub keeps: bool,
    pub gives: &'static [Stacks],
    pub gains: &'static [(Kind, f64)],
    pub moves: &'static [BarMove],
    pub plays: &'static [&'static Action],
}
// Where the next Intro takes over from the Outro it answers, as whoever leaves.
pub const HANDOFF: i32 = i32::MAX;
pub const CHANGE: Change = Change {
    when: Trigger::Always,
    at: 0,
    then: Trigger::Always,
    takes: &[],
    keeps: false,
    gives: &[],
    gains: &[],
    moves: &[],
    plays: &[],
};

#[derive(Clone, Copy)]
pub struct Pay {
    pub when: Trigger,
    pub stats: &'static [StatLine],
    pub per_stack: bool,
    // Whose doing it is, where not the effect's own.
    pub by: Option<E>,
}
pub const PAY: Pay = Pay { when: Trigger::Always, stats: &[], per_stack: false, by: None };

// What one stat gives another: `per` for every `step` it is past `over`, any part of one where that is 0.
pub struct Convert {
    pub when: Trigger,
    // A base stat stands for its bonus and flat too.
    pub from: Stat,
    pub over: f64,
    pub step: f64,
    pub per: f64,
    pub most: f64,
    pub to: (Stat, Tag),
    // For each stack of this they, the team and the enemy hold.
    pub each: Option<E>,
    // Reads what the others gave.
    pub late: bool,
    pub by: Option<E>,
}
pub const CONVERT: Convert = Convert {
    when: Trigger::Always,
    from: Stat::ER,
    over: 0.0,
    step: 0.0,
    per: 0.0,
    most: f64::INFINITY,
    to: (Stat::DmgBonus, ANY),
    each: None,
    late: false,
    by: None,
};
impl Convert {
    pub fn pay(&self, stacks: f64, row: &mut Row) {
        row.add(self.to.0, self.given(row.read(self.from)) * stacks, self.to.1);
    }
    // What one stack makes of so much of its stat.
    pub fn given(&self, from: f64) -> f64 {
        self.made(self.steps(from))
    }
    #[inline]
    pub fn steps(&self, from: f64) -> f64 {
        let past = (from - self.over).max(0.0);
        if self.step > 0.0 { floored(past / self.step) } else { past }
    }
    #[inline]
    pub fn made(&self, steps: f64) -> f64 {
        (self.per * steps).min(self.most)
    }
}

#[derive(Clone, Copy)]
pub enum Fire {
    Play(&'static Action),
    // In the middle of the tick, as its holder.
    Change(&'static [Change]),
    // As a moment of its own, or in the middle of the tick.
    Do(Hook),
    Now(Hook),
}
#[derive(Clone, Copy)]
pub enum Every {
    Frames(i32),
    Time(Time),
    // None while it gives none.
    By(fn(&Fight) -> Time),
}
#[derive(Clone, Copy)]
pub struct Tick {
    pub every: Every,
    pub first: Option<Time>,
    pub fire: Fire,
    pub hits: usize,
    // After what it fires.
    pub then: Option<Hook>,
    // Whose press or hook it is; none: whoever holds the ticking buff.
    pub owner: Option<&'static Resonator>,
    pub spends: bool,
    // Its clock stands still while the presser holds the field in a motion stop.
    pub field: bool,
}
pub const TICK: Tick = Tick {
    every: Every::Frames(0),
    first: None,
    fire: Fire::Now(|_| ()),
    hits: 1,
    then: None,
    owner: None,
    spends: false,
    field: false,
};
// The 0.02 s the game waits with a tick that comes as its buff is put up.
pub const AT_ONCE: Time = Time::units(120);

#[derive(Clone, Copy)]
pub enum Duration {
    Frames(i32),
    Time(Time),
    // A buff row's own, where given again while held it runs on with the time it had.
    Kept(Time),
    // One that `pauses`.
    Pausing(Time),
    // By the stacks it is put up to; none where it gives none.
    By(fn(&Fight, i32) -> Time),
}

// What a list of what is held writes for it.
#[derive(Clone, Copy)]
pub enum Shows {
    // Its name, and its stacks where it can have more than one.
    Count,
    Name,
    // Its stacks are a bit set: how many are set, up to a most.
    Bits(u32),
    // They are a row of so many 2-bit slots, oldest first: a letter for each value.
    Slots(&'static str, i32),
    By(fn(&Fight, i32) -> String),
}

// The game's rows an effect stands for, each by its kind and id, packed into one number. No fight reads them:
// `tests/rows.rs` and whoever shows the effect do.
pub type Rows = &'static [u64];
pub const fn rows(of: Rows) -> Rows {
    of
}
const KIND_AT: u32 = 60;
const NTH_AT: u32 = 56;
const fn row_of(kind: u64, nth: u8, id: u64) -> u64 {
    assert!(id >> NTH_AT == 0 && nth < 16);
    kind << KIND_AT | (nth as u64) << NTH_AT | id
}
pub const fn buff(id: u64) -> u64 {
    row_of(0, 0, id)
}
pub const fn passive(id: u64) -> u64 {
    row_of(1, 0, id)
}
pub const fn skill(id: u64) -> u64 {
    row_of(2, 0, id)
}
pub const fn bullet(id: u64) -> u64 {
    row_of(3, 0, id)
}
// A state no buff row holds, by the game's id of its tag: the hash of its name, signed as the game's code has it.
pub const fn tag(id: i32) -> u64 {
    row_of(4, 0, id as u32 as u64)
}
// What a sequence multiplies the rates of its moves by: every move's, one skill's, one bullet's.
pub const fn sequence(nth: u8) -> u64 {
    row_of(5, nth, 0)
}
pub const fn sequence_skill(nth: u8, id: u64) -> u64 {
    row_of(6, nth, id)
}
pub const fn sequence_bullet(nth: u8, id: u64) -> u64 {
    row_of(7, nth, id)
}
pub fn row_text(row: u64) -> String {
    let (nth, id) = (row >> NTH_AT & 15, row & ((1 << NTH_AT) - 1));
    match row >> KIND_AT {
        0 => id.to_string(),
        1 => format!("passive {id}"),
        2 => format!("skill {id}"),
        3 => format!("bullet {id}"),
        4 => format!("tag {}", id as u32 as i32),
        5 => format!("S{nth}"),
        6 => format!("S{nth} {id}"),
        _ => format!("S{nth} bullet {id}"),
    }
}

// Where a holder stands, or which of the game's rows it holds: by an effect that works and names any of them.
#[derive(Clone, Copy)]
pub enum Asks {
    OnField,
    OffField,
    Any(Rows),
    Every(Rows),
    NoneOf(Rows),
    NotEvery(Rows),
}
#[derive(Clone, Copy)]
pub struct Ask {
    pub what: Asks,
    // Of whoever gave it, not of its holder.
    pub of_giver: bool,
}
// What waking does to a tick: nothing, as its rhythm ran on; a period from then; at once.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Waking {
    RunsOn,
    Restarts,
    AtOnce,
}
// All an effect needs to work. Without, it is held and asleep: only its time runs, and what ends it still does.
#[derive(Clone, Copy)]
pub struct Sleeps {
    pub needs: &'static [Ask],
    pub waking: Waking,
}
pub const SLEEPLESS: Sleeps = Sleeps { needs: &[], waking: Waking::RunsOn };
pub const fn sleeps(needs: &'static [Ask]) -> Sleeps {
    Sleeps { needs, ..SLEEPLESS }
}
pub const ON_FIELD: Ask = ask(Asks::OnField);
pub const OFF_FIELD: Ask = ask(Asks::OffField);
pub const GIVER_ON_FIELD: Ask = Ask { of_giver: true, ..ON_FIELD };
pub const fn ask(what: Asks) -> Ask {
    Ask { what, of_giver: false }
}

#[derive(Clone)]
pub struct Effect {
    pub name: &'static str,
    pub rows: Rows,
    pub shows: Shows,
    pub max_stacks: i32,
    pub duration: Duration,
    // How many stacks go as its time runs out, which starts again for the rest; 0: all of them.
    pub expires_by: i32,
    // Its time stands still while a motion stop holds its holder, as the row's `BDurationAffectedByBulletTime` says. One
    // that lasts as its row says has it from there.
    pub pauses: bool,
    // Read on every hit; a worn one's are constant unless `when` or `per_stack` says otherwise.
    pub stats: &'static [StatLine],
    pub when: Trigger,
    pub per_stack: bool,
    pub worn: bool,
    pub pays: &'static [Pay],
    // The type its holder's hits take where that is met.
    pub retypes: Option<(Trigger, Tag)>,
    // Each a hook's data; the `on_*` function beside it runs first.
    pub at_start: &'static [Change],
    pub at_cast: &'static [Change],
    // Asked after `at_cast`, and one that asks what was inflicted, on every hit too.
    pub grants: &'static [Change],
    pub at_hit: &'static [Change],
    pub after_hit: &'static [Change],
    pub at_end: &'static [Change],
    // As it is given with all its stacks up already, once however many: asleep too.
    pub at_full: &'static [Change],
    // As its time runs out, and as anything else ends it: once the last stack goes.
    pub at_lapse: &'static [Change],
    pub at_loss: &'static [Change],
    // On anybody's cast or hit, as `every_cast` and `every_hit` are.
    pub at_every_cast: &'static [Change],
    pub at_every_hit: &'static [Change],
    pub on_start: Option<Hook>,
    pub on_cast: Option<Hook>,
    pub on_hit: Option<Hook>,
    pub on_after_hit: Option<Hook>,
    pub on_end: Option<Hook>,
    pub every_cast: Option<Hook>,
    pub every_hit: Option<Hook>,
    // Its `on_hit` and `every_hit` ask what was put up: they run where anything is between hits too.
    pub asks_given: bool,
    pub apply: Option<StatHook>,
    pub converts: &'static [Convert],
    pub lost_at_cast: Trigger,
    pub lost_at_end: Trigger,
    pub lost_on_swap: bool,
    pub lost_with_it: &'static [E],
    pub barred_by: Option<E>,
    // What the enemy has of these is gone as it is given.
    pub replaces: &'static [E],
    // What is given past its most is put there, where it is up already.
    pub spills: Option<E>,
    pub sleeps: Sleeps,
    // All that has to be so for it to stay: without, it goes, and is not put up either.
    pub stays: &'static [Ask],
    pub tick: Option<Tick>,
    pub id: Id,
}
impl Eq for Effect {}
impl std::hash::Hash for Effect {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        std::ptr::hash(self, state);
    }
}
impl PartialEq for Effect {
    fn eq(&self, other: &Effect) -> bool {
        std::ptr::eq(self, other)
    }
}
pub const BUFF: Effect = Effect {
    name: "",
    rows: rows(&[]),
    shows: Shows::Count,
    max_stacks: 1,
    duration: Duration::Frames(0),
    expires_by: 0,
    pauses: false,
    stats: &[],
    when: Trigger::Always,
    per_stack: false,
    worn: false,
    pays: &[],
    retypes: None,
    at_start: &[],
    at_cast: &[],
    grants: &[],
    at_hit: &[],
    after_hit: &[],
    at_end: &[],
    at_full: &[],
    at_lapse: &[],
    at_loss: &[],
    at_every_cast: &[],
    at_every_hit: &[],
    on_start: None,
    on_cast: None,
    on_hit: None,
    on_after_hit: None,
    on_end: None,
    every_cast: None,
    every_hit: None,
    asks_given: false,
    apply: None,
    converts: &[],
    lost_at_cast: Trigger::Never,
    lost_at_end: Trigger::Never,
    lost_on_swap: false,
    lost_with_it: &[],
    barred_by: None,
    replaces: &[],
    spills: None,
    sleeps: SLEEPLESS,
    stays: &[],
    tick: None,
    id: Id(AtomicU32::new(0)),
};
// Stands for a number of seconds, one stack each, playing `fire` as each runs out.
pub const fn coordinated(name: &'static str, stacks: i32, every: i32, owner: &'static Resonator, fire: Fire) -> Effect {
    let tick = Tick { every: Every::Frames(every), fire, owner: Some(owner), spends: true, ..TICK };
    Effect { name, max_stacks: stacks, tick: Some(tick), ..BUFF }
}
pub const PIECE: Effect = BUFF.worn();
// What a cast part or a bullet's own hooks run as.
pub static NOTHING: Effect = BUFF;
impl Default for E {
    fn default() -> E {
        &NOTHING
    }
}

// The phases an effect has something to run in, one bit each.
pub mod phase {
    pub const EVERY_CAST: u32 = 1 << 0;
    pub const CAST: u32 = 1 << 1;
    pub const HIT: u32 = 1 << 2;
    pub const EVERY_HIT: u32 = 1 << 3;
    pub const INFLICT: u32 = 1 << 4;
    pub const CONSTANT: u32 = 1 << 5;
    pub const APPLY: u32 = 1 << 6;
    pub const CONVERT: u32 = 1 << 7;
    pub const DEALT: u32 = 1 << 8;
    pub const END: u32 = 1 << 9;
    pub const TICK: u32 = 1 << 10;
    pub const TYPE: u32 = 1 << 11;
    pub const STEADY: u32 = 1 << 12;
    pub const UNEVEN: u32 = 1 << 13;
    pub const PAUSES: u32 = 1 << 14;
    pub const SLEEPS: u32 = 1 << 15;
    // What is put up outside a hit, asked of by what asks on a hit.
    pub const GIVEN: u32 = 1 << 16;
    // Of what is held, not of its effect: asleep; the team's, a bit for each it works for; `BY_WHO`, not for all.
    pub const ASLEEP: u32 = 1 << 17;
    pub const BY_WHO: u32 = 1 << 18;
    pub const FOR_FIRST: u32 = 1 << 19;
}

// A dense number given on first use, for O(1) lookups; 0 is one nobody ever held. Phases sit in its high bits.
pub struct Id(AtomicU32);
impl Clone for Id {
    fn clone(&self) -> Id {
        Id(AtomicU32::new(0))
    }
}
static NEXT_ID: AtomicU32 = AtomicU32::new(1);
const ID_BITS: u32 = 15;

impl Effect {
    // For good, whatever its row lasts where a play holds it.
    pub const fn worn(self) -> Effect {
        Effect { worn: true, duration: BUFF.duration, stays: &[], ..self }
    }
    // Ticks off a field its owner has down, which a motion stop holds with them.
    pub const fn in_field(self) -> Effect {
        let Some(tick) = self.tick else { panic!("it doesn't tick") };
        Effect { tick: Some(Tick { field: true, ..tick }), ..self }
    }
    pub fn index(&self) -> usize {
        (self.id.0.load(Relaxed) & ((1 << ID_BITS) - 1)) as usize
    }
    pub fn phases(&self) -> u32 {
        self.id.0.load(Relaxed) >> ID_BITS
    }
    pub fn register(&self) {
        if self.index() != 0 {
            return;
        }
        let id = NEXT_ID.fetch_add(1, Relaxed);
        assert!(id < 1 << ID_BITS, "{}: more effects than an id can number", self.name);
        let _ = self.id.0.compare_exchange(0, id | self.phases_used() << ID_BITS, Relaxed, Relaxed);
    }
    #[inline]
    pub(super) fn asks_any(&self, is_it: impl Fn(&Ask) -> bool) -> bool {
        self.sleeps.needs.iter().any(&is_it) || self.stays.iter().any(&is_it)
    }
    // The marks of the damage rows whose hits it does something on: all, where it asks for more than a row.
    fn answers(&self) -> u64 {
        fn of(when: &Trigger) -> u64 {
            match when {
                Trigger::Deals(rows) => marks(rows),
                Trigger::All(all) => all.iter().fold(!0, |left, when| left & of(when)),
                _ => !0,
            }
        }
        if self.on_hit.is_some() { !0 } else { self.at_hit.iter().fold(0, |all, change| all | of(&change.when)) }
    }
    pub fn constant(&self) -> bool {
        self.worn && !self.per_stack && matches!(self.when, Trigger::Always) && self.sleeps.needs.is_empty()
    }
    pub(super) fn phases_used(&self) -> u32 {
        let own_stats = !self.stats.is_empty();
        let pays = own_stats && !self.constant() || !self.pays.is_empty() || self.apply.is_some();
        let is_steady = self.apply.is_none()
            && (!own_stats || self.when.is_steady())
            && self.pays.iter().all(|pay| pay.when.is_steady());
        let bits = [
            (phase::EVERY_CAST, self.every_cast.is_some() || !self.at_every_cast.is_empty()),
            (
                phase::CAST,
                self.on_cast.is_some()
                    || !matches!(self.lost_at_cast, Trigger::Never)
                    || self.lost_on_swap
                    || !self.at_cast.is_empty()
                    || self.grants.iter().any(|g| !g.when.inflicts()),
            ),
            (phase::HIT, self.on_hit.is_some() || !self.at_hit.is_empty()),
            (phase::EVERY_HIT, self.every_hit.is_some() || !self.at_every_hit.is_empty()),
            (phase::INFLICT, self.grants.iter().any(|g| g.when.inflicts())),
            (phase::CONSTANT, own_stats && self.constant()),
            (phase::APPLY, pays && !is_steady),
            (phase::STEADY, pays && is_steady),
            (phase::CONVERT, !self.converts.is_empty()),
            (phase::DEALT, self.on_after_hit.is_some() || !self.after_hit.is_empty()),
            (
                phase::END,
                self.on_end.is_some() || !matches!(self.lost_at_end, Trigger::Never) || !self.at_end.is_empty(),
            ),
            (phase::TICK, self.tick.is_some()),
            (phase::UNEVEN, self.tick.is_some_and(|tick| matches!(tick.every, Every::By(_) | Every::Frames(0)))),
            (phase::TYPE, self.retypes.is_some()),
            (phase::PAUSES, self.pauses || matches!(self.duration, Duration::Pausing(_))),
            (phase::SLEEPS, !self.sleeps.needs.is_empty() || !self.stays.is_empty()),
            (phase::GIVEN, self.asks_given || [self.at_hit, self.at_every_hit].iter().any(|all| asks_given(all))),
        ];
        bits.iter().filter(|(_, used)| *used).fold(0, |all, (bit, _)| all | bit)
    }

    // `f.stacks` holds its stacks as the phase started.
    pub fn pay(&self, f: &Fight, row: &mut Row) {
        // Inside the loops: most of what a hit is paid comes through here.
        #[inline(always)]
        fn pay(f: &Fight, row: &mut Row, stats: &[StatLine], when: &Trigger, per_stack: bool) {
            if when.met(f) {
                row.pay(stats, if per_stack { f.stacks as f64 } else { 1.0 });
            }
        }
        if !self.constant() {
            pay(f, row, self.stats, &self.when, self.per_stack);
        }
        for p in self.pays {
            match p.by {
                Some(by) => row.credit(by, |row| pay(f, row, p.stats, &p.when, p.per_stack)),
                None => pay(f, row, p.stats, &p.when, p.per_stack),
            }
        }
        if let Some(apply) = self.apply {
            apply(f, &mut Payment(row));
        }
    }
    pub fn start(&'static self, f: &mut Fight) {
        if let Some(hook) = self.on_start {
            hook(f);
        }
        f.change(self.at_start);
    }
    pub fn run(&'static self, f: &mut Fight, at: u32) {
        let act = |f: &mut Fight, hook: Option<fn(&mut Fight)>, changes| {
            if let Some(hook) = hook {
                hook(f);
            }
            f.change(changes);
        };
        match at {
            phase::EVERY_CAST => act(f, self.every_cast, self.at_every_cast),
            phase::CAST => {
                self.end(f, at);
                act(f, self.on_cast, self.at_cast);
                self.grant(f, false);
            }
            phase::HIT => act(f, self.on_hit, self.at_hit),
            phase::EVERY_HIT => act(f, self.every_hit, self.at_every_hit),
            phase::DEALT => act(f, self.on_after_hit, self.after_hit),
            phase::INFLICT => self.grant(f, true),
            phase::GIVEN => {
                let asks = |hook: Option<Hook>| hook.filter(|_| self.asks_given);
                // Only whoever gives it asks as on a hit of their own.
                if f.who == f.active {
                    asks(self.on_hit).into_iter().for_each(|hook| hook(f));
                    f.change_given(self.at_hit);
                }
                asks(self.every_hit).into_iter().for_each(|hook| hook(f));
                f.change_given(self.at_every_hit);
            }
            phase::END => {
                act(f, self.on_end, self.at_end);
                self.end(f, at);
            }
            _ => (),
        }
    }
    // All of it that still runs asleep.
    pub fn end(&'static self, f: &mut Fight, at: u32) {
        let is_lost = match at {
            phase::CAST => self.lost_on_swap && f.press.swap_out || self.lost_at_cast.met(f),
            phase::END => self.lost_at_end.met(f),
            _ => false,
        };
        if is_lost {
            f.revoke(self);
        }
    }
    pub fn grant(&self, f: &mut Fight, inflicting: bool) {
        for g in self.grants {
            if g.when.inflicts() == inflicting {
                f.change(std::slice::from_ref(g));
            }
        }
    }
}

fn asks_given(changes: &[Change]) -> bool {
    changes.iter().any(|c| c.when.inflicts())
}

#[derive(Clone, Copy)]
pub struct Held {
    pub effect: E,
    pub stacks: i32,
    pub expires: Time,
    pub(super) clock_from: Time,
    pub ticks: i32,
    pub phases: u32,
    // Which put-up of the pool's it was.
    pub nth: u32,
    pub layer: usize,
}

impl Held {
    pub fn new(effect: E, stacks: i32) -> Held {
        Held {
            effect,
            stacks,
            expires: Time::NEVER,
            clock_from: Time::NONE,
            ticks: 0,
            phases: effect.phases(),
            nth: 0,
            layer: FIGHT,
        }
    }
    // What of it runs awake: the constants a member has worked out are the fight's alone.
    fn awake(&self) -> u32 {
        let mut phases = self.effect.phases();
        if self.layer != FIGHT && phases & phase::CONSTANT != 0 {
            let pays = if phases & phase::APPLY != 0 { phase::APPLY } else { phase::STEADY };
            phases = phases & !phase::CONSTANT | pays;
        }
        phases
    }
    // Whether it works for this one, who holds it themselves or with the team.
    #[inline]
    pub(super) fn works(&self, who: usize) -> bool {
        self.phases & (phase::ASLEEP | phase::BY_WHO) == 0
            || self.phases & phase::BY_WHO != 0 && self.phases & phase::FOR_FIRST << who != 0
    }
    pub(super) fn asleep(&self) -> u32 {
        self.phases & (phase::SLEEPS | phase::PAUSES | phase::CAST | phase::END) | phase::ASLEEP
    }
}

#[derive(Clone, Copy, Default)]
struct Place {
    // Position in `held` plus one; 0 where the fight itself doesn't hold it.
    at: u16,
    // How many other layers do.
    beside: u16,
}
// What one member, the team or the enemy holds, in the order it was put up.
#[derive(Clone, Default)]
pub struct Pool {
    held: Vec<Held>,
    // Of the rows of each that is held.
    marks: Vec<u64>,
    // By the effect's index.
    places: Vec<Place>,
    // Every phase something held runs in.
    phases: u32,
    // Of the damage rows that something put up so far does something on a hit of.
    answers: u64,
    puts: u32,
    constant_changes: u32,
    steady_changes: u32,
    known_tick: Option<i32>,
    // When the first of all it holds runs out, and of what the fight itself does; none where that has to be looked up.
    first_out: Option<[Time; 2]>,
}
keeps_room!(Pool: held, marks, places);
impl Pool {
    pub(super) fn constant_as_of(&self) -> u32 {
        self.constant_changes
    }
    pub(super) fn steady_as_of(&self) -> u32 {
        self.steady_changes
    }
    fn changes(&mut self, phases: u32) {
        self.constant_changes += u32::from(phases & phase::CONSTANT != 0);
        self.steady_changes += u32::from(phases & (phase::CONSTANT | phase::STEADY) != 0);
        if phases & phase::TICK != 0 {
            self.known_tick = None;
        }
    }
    pub(super) fn known_tick(&self) -> Option<i32> {
        self.known_tick
    }
    // Whether it may lose something before that frame.
    pub(super) fn may_lose_by(&self, at: i32) -> bool {
        self.first_out.is_none_or(|first| first[0].due() < at)
    }
    // The place of the first from there on that ticks.
    pub(super) fn next_ticking(&self, from: usize) -> Option<usize> {
        Some(from + self.held[from..].iter().position(|h| h.phases & phase::TICK != 0)?)
    }
    pub(super) fn note_tick(&mut self, at: i32) {
        self.known_tick = Some(at).filter(|_| self.phases & phase::UNEVEN == 0);
    }
    // Tells of what has run out by then, and when the first of the rest does: of all, and of the fight's own.
    pub(super) fn run_out(&mut self, by: Time, mut gone: impl FnMut(&Held)) -> [Time; 2] {
        if let Some(first) = self.first_out.filter(|first| first[0] > by) {
            debug_assert_eq!(first, self.first_past(by, |_| panic!("it ran out unseen")));
            return first;
        }
        let first = self.first_past(by, &mut gone);
        self.first_out = Some(first);
        first
    }
    fn first_past(&self, by: Time, mut gone: impl FnMut(&Held)) -> [Time; 2] {
        let mut first = [Time::NEVER; 2];
        for h in self.held.iter().filter(|h| h.expires < Time::NEVER) {
            if h.expires <= by {
                gone(h);
                continue;
            }
            first[0] = first[0].min(h.expires);
            if h.layer == FIGHT {
                first[1] = first[1].min(h.expires);
            }
        }
        first
    }
    // One that ran out may not be this layer's to take: it is asked for again the next time anything runs out.
    pub(super) fn look_again_for(&mut self, effect: E, layer: usize) {
        if self.place(effect, layer).is_some() {
            self.first_out = None;
        }
    }
    fn no_longer_out(&mut self, at: Time) {
        self.first_out = self.first_out.filter(|first| at == Time::NEVER || !first.contains(&at));
    }
    fn set_expires(&mut self, at: usize, expires: Time, changed: &mut Changes) {
        let was = std::mem::replace(&mut self.held[at].expires, expires);
        if was == expires {
            return;
        }
        // Only sooner is told of: whoever goes by it looks again on the frame it was to run out.
        if expires < was {
            changed.tell(self.held[at].effect);
        }
        self.no_longer_out(was);
        if let Some(first) = &mut self.first_out {
            first[0] = first[0].min(expires);
            if self.held[at].layer == FIGHT {
                first[1] = first[1].min(expires);
            }
        }
    }
    pub fn held(&self) -> &[Held] {
        &self.held
    }
    // Those that may hold one of the rows with these marks.
    #[inline]
    pub(super) fn marked(&self, by: u64) -> impl Iterator<Item = &Held> {
        self.marks.iter().zip(&self.held).filter(move |(marks, _)| **marks & by != 0).map(|(_, h)| h)
    }
    pub fn phases(&self) -> u32 {
        self.phases
    }
    pub(super) fn answers(&self, damage: u64) -> bool {
        self.answers & mark(damage) != 0
    }
    pub(super) fn set_clock(&mut self, at: usize, Held { clock_from, ticks, .. }: Held) {
        (self.held[at].clock_from, self.held[at].ticks) = (clock_from, ticks);
    }
    #[inline]
    fn place_of(&self, effect: E) -> Place {
        self.places.get(effect.index()).copied().unwrap_or_default()
    }
    // The fight's own, and whether a layer holds it too.
    #[inline]
    pub(super) fn own(&self, effect: E) -> (Option<&Held>, bool) {
        let Place { at, beside } = self.place_of(effect);
        (self.held.get((at as usize).wrapping_sub(1)), beside > 0)
    }
    fn place(&self, effect: E, layer: usize) -> Option<usize> {
        if layer == FIGHT {
            return (self.place_of(effect).at as usize).checked_sub(1);
        }
        let here = |h: &Held| h.layer == layer && std::ptr::eq(h.effect, effect);
        if self.is_beside(effect) { self.held.iter().position(here) } else { None }
    }
    // As a layer sees it: the fight's, or its own.
    pub fn find(&self, effect: E, layer: usize) -> Option<&Held> {
        let own = || if layer == FIGHT { None } else { self.place(effect, layer) };
        self.place(effect, FIGHT).or_else(own).map(|at| &self.held[at])
    }
    // As it would be with all of these layers in the fight.
    pub fn find_with(&self, effect: E, layers: &[usize]) -> Option<&Held> {
        let own = || layers.iter().find_map(|&l| self.place(effect, l));
        self.place(effect, FIGHT).or_else(own).map(|at| &self.held[at])
    }
    pub fn has(&self, effect: E) -> bool {
        self.place(effect, FIGHT).is_some()
    }
    pub fn is_beside(&self, effect: E) -> bool {
        self.place_of(effect).beside > 0
    }
    // The layers past the fight's own that hold it.
    pub fn beside(&self, effect: E) -> impl Iterator<Item = usize> {
        self.held.iter().filter(move |h| h.layer != FIGHT && std::ptr::eq(h.effect, effect)).map(|h| h.layer)
    }
    // The first put up after the `nth` that runs in one of these phases, and the place past it. `from`: the place past that
    // `nth` when it was found, which only what was lost since has moved, and down.
    pub fn next_in(&self, (nth, from): (u32, usize), phases: u32) -> Option<(Held, usize)> {
        if self.phases & phases == 0 {
            return None;
        }
        let mut from = from.min(self.held.len());
        while from > 0 && self.held[from - 1].nth > nth {
            from -= 1;
        }
        let at = from + self.held[from..].iter().position(|h| h.phases & phases != 0)?;
        Some((self.held[at], at + 1))
    }

    // `expires`: none leaves its time as it was. Whether it is new here.
    pub(super) fn set(
        &mut self,
        effect: E,
        stacks: i32,
        expires: Option<Time>,
        clock_from: Time,
        layer: usize,
        changed: &mut Changes,
    ) -> bool {
        effect.register();
        let known = self.place(effect, layer);
        let at = known.unwrap_or_else(|| {
            let k = effect.index();
            if k >= self.places.len() {
                self.places.resize(k + 128, Place::default());
            }
            if layer == FIGHT {
                self.places[k].at = self.held.len() as u16 + 1;
            } else {
                self.places[k].beside += 1;
            }
            self.puts += 1;
            let mut held = Held { nth: self.puts, layer, clock_from, ..Held::new(effect, stacks) };
            held.phases = held.awake();
            self.phases |= held.phases;
            if held.phases & phase::HIT != 0 {
                self.answers |= effect.answers();
            }
            self.held.push(held);
            self.marks.push(marks(effect.rows));
            self.held.len() - 1
        });
        let held = &mut self.held[at];
        let (was, phases) = (std::mem::replace(&mut held.stacks, stacks), held.phases);
        if let Some(expires) = expires {
            self.set_expires(at, expires, changed);
        }
        if known.is_none() || was != stacks {
            changed.tell(effect);
            self.changes(phases);
        }
        known.is_none()
    }
    // What of it runs in these phases for one of the team, where some of it is asleep for some of them.
    #[inline(never)]
    pub(super) fn collect_for(&self, who: usize, phases: u32, layers: &Layers, hooks: &mut Vec<Held>) {
        for h in self.held.iter().filter(|h| h.phases & phases != 0 && !layers.is_out(h.layer)) {
            if h.works(who) {
                hooks.push(*h);
            } else if h.asleep() & phases != 0 {
                hooks.push(Held { phases: h.asleep(), ..*h });
            }
        }
    }
    pub(super) fn put_to_sleep(&mut self, at: usize, changed: &mut Changes) {
        changed.tell(self.held[at].effect);
        self.changes(self.held[at].phases);
        self.held[at].phases = self.held[at].asleep();
        self.sum_phases();
    }
    // `whose`: the phases that say who it works for, of the team's.
    pub(super) fn wake(&mut self, at: usize, whose: u32, changed: &mut Changes) {
        changed.tell(self.held[at].effect);
        self.held[at].phases = self.held[at].awake() | whose;
        self.changes(self.held[at].phases);
        self.sum_phases();
    }
    fn sum_phases(&mut self) {
        self.phases = self.held.iter().fold(0, |all, h| all | h.phases);
    }
    pub(super) fn extend(&mut self, effect: E, by: Time, layer: usize, changed: &mut Changes) {
        if let Some(at) = self.place(effect, layer).filter(|&at| self.held[at].expires < Time::NEVER) {
            self.set_expires(at, self.held[at].expires + by, changed);
        }
    }
    pub(super) fn pause(&mut self, by: Time) {
        if self.phases & phase::PAUSES == 0 {
            return;
        }
        self.first_out = None;
        for h in self.held.iter_mut().filter(|h| h.phases & phase::PAUSES != 0 && h.expires < Time::NEVER) {
            h.expires += by;
        }
    }
    pub(super) fn remove(&mut self, effect: E, layer: usize, changed: &mut Changes) {
        let Some(at) = self.place(effect, layer) else { return };
        changed.tell(effect);
        let k = effect.index();
        if layer == FIGHT {
            self.places[k].at = 0;
        } else {
            self.places[k].beside -= 1;
        }
        let gone = self.held.remove(at);
        self.marks.remove(at);
        self.no_longer_out(gone.expires);
        self.changes(gone.phases);
        for h in self.held[at..].iter().filter(|h| h.layer == FIGHT) {
            self.places[h.effect.index()].at -= 1;
        }
        self.sum_phases();
    }
    pub fn ticking(&self) -> bool {
        self.phases & phase::TICK != 0
    }
}
