use super::action::{Action, NEVER, P};
use super::clock::Clock;
use super::effect::E;
use super::frames::{Kind, Play};
use super::resonator::{AIR_DODGE, GROUND_DODGE, PERFECT_DODGE};
use super::stats::{Cast, Input};

// A bit for each condition a resonator's branches ask. The build fails where one asks more than it holds.
pub type Word = u64;

// What a button does, as the game's input blueprints take it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Event {
    BasicPress,
    BasicHold,
    BasicRelease,
    SkillPress,
    SkillHold,
    SkillRelease,
    LiberationPress,
    LiberationHold,
    LiberationRelease,
    JumpPress,
    DodgePress,
    DodgeHold,
    DodgeRelease,
    SwapIn,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Gives {
    Skill(u32),
    Nothing,
    // A command that is no skill: a jump, a climb.
    Command,
    // What the export could not read.
    Unread,
}
// Met where the word has all of `need` and none of `not`.
#[derive(Clone, Copy, Debug)]
pub struct Row {
    pub need: Word,
    pub not: Word,
    pub gives: Gives,
    // The branch of the data it is made from, `u16::MAX` where a form's list ends.
    pub at: u16,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Bit {
    Ground,
    Window,
    Over,
    // The button was down so many milliseconds or more.
    Held(i32),
    // Put up by a play, or by any of its givers.
    Up,
}
// Who puts a bit up beside the plays.
#[derive(Clone, Copy)]
pub enum Giver {
    Held(E, i32),
    Bar(Kind, f64),
    // So long after this skill's cast, from and to, until this next stage of it is cast.
    Stage(u32, u32, i32, i32),
    Spent(&'static Action),
    // So many of these buffs of `Buttons::kept`, by its place there.
    Kept(usize, Word, i32),
    // Where the player has the stick, or whether they aim: whichever the press wants.
    Player,
    // Neither the data nor the kit says.
    Unknown(&'static str),
}
#[derive(Clone, Copy)]
pub struct Ask {
    pub bit: Bit,
    pub name: &'static str,
    pub by: &'static [Giver],
}
// What stands beside a buff, or does not: one of these skills plays, or one of these others of `Kept::buffs` is up.
pub struct Met {
    pub is: bool,
    pub skills: &'static [u32],
    pub buffs: &'static [usize],
}
// The skills of a `Met` that are only where she stands.
pub const ON_GROUND: u32 = 1;
pub const IN_AIR: u32 = 2;
// A buff that gives a tag, or that one of those comes from or ends by.
pub struct Buff {
    pub born: bool,
    // In frames, `i32::MAX` for one without an end.
    pub lasts: i32,
    pub most: i32,
    // So many as it comes, and each time after.
    pub adds: [i32; 2],
    // One past the most takes all of it.
    pub empties: bool,
    // It stands while this bar is at least so much, or is not.
    pub bars: &'static [(Kind, f64, bool)],
    pub needs: &'static [Met],
    pub works: &'static [Met],
    // It ends where all of one of these is so.
    pub ends: &'static [&'static [Met]],
    // What it gives as it runs out, as it is taken, past the most of it, and beside itself.
    pub over: &'static [usize],
    pub cut: &'static [usize],
    pub spills: &'static [usize],
    pub with: &'static [usize],
    pub clears: &'static [usize],
    // None of these comes while it stands.
    pub refuses: &'static [usize],
}
// A buff given or taken on a frame of a play, or as it ends at `i32::MAX`, where all of `when` is so.
#[derive(Clone, Copy)]
pub struct Step {
    pub at: i32,
    pub buff: usize,
    pub adds: bool,
    pub when: &'static [Met],
}
// The buffs behind the tags that hang together, and what the plays do to them.
pub struct Kept {
    pub buffs: &'static [Buff],
    // By the skill and its montage.
    pub steps: &'static [(&'static str, &'static [Step])],
}
// From and to a frame of the play, these bits.
pub type Span = (i32, i32, Word);
pub struct Buttons {
    // Its resonator's place among them all.
    pub nth: usize,
    // By their place in the word, the dearest to ask last.
    pub asks: &'static [Ask],
    pub lists: &'static [(Event, &'static [Row])],
    pub kept: &'static [Kept],
    // By the skill and its montage, or what the engine has in its place.
    pub plays: &'static [(&'static str, &'static [Span])],
    // The skills a hold plays while its button is down, which deal nothing: letting go gives the press.
    pub charges: &'static [u32],
    // How long Basic, Skill and Liberation are down before they are held, in milliseconds.
    pub holds_after: [i32; 3],
}
pub const NO_BUTTONS: Buttons =
    Buttons { nth: 0, asks: &[], lists: &[], kept: &[], plays: &[], charges: &[], holds_after: [200; 3] };

// A word asked as its rows need it: the bits that are known, and those of them that are up.
#[derive(Clone, Copy, Default, Debug)]
pub struct Known {
    pub word: Word,
    pub known: Word,
}
impl Known {
    pub fn set(&mut self, bits: Word, up: Word) {
        self.known |= bits;
        self.word = self.word & !bits | up & bits;
    }
}
// The first row that fits, asking for each bit not known yet once.
pub fn first(rows: &'static [Row], at: &mut Known, mut ask: impl FnMut(usize) -> bool) -> Option<&'static Row> {
    rows.iter().find(|row| {
        if row.need & at.known & !at.word != 0 || row.not & at.word != 0 {
            return false;
        }
        let mut left = (row.need | row.not) & !at.known;
        while left != 0 {
            let bit = left & left.wrapping_neg();
            left ^= bit;
            let up = ask(bit.trailing_zeros() as usize);
            at.set(bit, if up { bit } else { 0 });
            if up != (row.need & bit != 0) {
                return false;
            }
        }
        true
    })
}

// What a list has for a play, sorted as the build writes it: by all of its key, or by as many of its first words as the list goes by.
fn of_key<T>(list: &'static [(&'static str, &'static [T])], key: &str) -> Option<&'static [T]> {
    let is = |name: &str| list.binary_search_by_key(&name, |(of, _)| *of).ok().map(|nth| list[nth].1);
    is(key).or_else(|| key.rmatch_indices(' ').find_map(|(at, _)| is(&key[..at])))
}
fn of_skill<T>(list: &'static [(&'static str, &'static [T])], skill: u32) -> Option<&'static [T]> {
    let is = |key: &str| key.split(' ').next().and_then(|of| of.parse().ok()) == Some(skill);
    list.iter().find(|(key, _)| is(key)).map(|(_, has)| *has)
}
// How many of each buff of a `Kept` are up, and until when: on the game's clock, as a play's frames are on the real one.
#[derive(Clone)]
pub struct Standing {
    of: &'static Kept,
    up: Vec<(i32, i32)>,
    // Those of them that are, a bit for each.
    on: Word,
    // Those that stand by a bar.
    by_bar: Word,
    // None that stands runs out before.
    lasts: i32,
    // One of them can run out at all: else no time is asked for.
    timed: bool,
}
impl Standing {
    pub fn new(of: &'static Kept) -> Standing {
        let mut standing = Standing::none(of);
        standing.is_new();
        standing
    }
    // Before `is_new`.
    pub fn none(of: &'static Kept) -> Standing {
        let timed = of.buffs.iter().any(|buff| buff.lasts < i32::MAX);
        Standing { of, up: Vec::new(), on: 0, by_bar: 0, lasts: i32::MAX, timed }
    }
    // As before any press.
    pub fn is_new(&mut self) {
        self.lasts = i32::MAX;
        assert!(self.of.buffs.len() <= Word::BITS as usize, "more buffs behind tags than there are bits");
        let of =
            |is: fn(&Buff) -> bool| self.of.buffs.iter().rev().fold(0, |all, buff| all << 1 | Word::from(is(buff)));
        (self.on, self.by_bar) = (of(|buff| buff.born), of(|buff| !buff.bars.is_empty()));
        self.up.clear();
        self.up.extend(self.of.buffs.iter().map(|buff| (i32::from(buff.born), i32::MAX)));
    }
    fn is_met(&self, met: &Met, skills: &[u32]) -> bool {
        met.is
            == (met.skills.iter().any(|of| skills.contains(of)) || met.buffs.iter().any(|&of| self.on & 1 << of != 0))
    }
    // The first of those that are up of which something is so.
    fn find_on(&self, mut is: impl FnMut(usize) -> bool) -> Option<usize> {
        let mut left = self.on;
        while left != 0 {
            let nth = left.trailing_zeros() as usize;
            if is(nth) {
                return Some(nth);
            }
            left &= left - 1;
        }
        None
    }
    fn give(&mut self, nth: usize, at: i32, skills: &[u32], deep: usize) {
        let buff = &self.of.buffs[nth];
        let is_refused = || self.find_on(|of| self.of.buffs[of].refuses.contains(&nth)).is_some();
        if deep > self.up.len() || is_refused() || !buff.needs.iter().all(|met| self.is_met(met, skills)) {
            return;
        }
        let had = self.up[nth].0;
        let is_past = had >= buff.most;
        let has = if is_past && buff.empties { 0 } else { buff.most.min(had + buff.adds[usize::from(had > 0)]) };
        self.up[nth] = (has, at.saturating_add(buff.lasts));
        self.on = self.on & !(1 << nth) | Word::from(has > 0) << nth;
        self.lasts = self.lasts.min(self.up[nth].1);
        buff.clears.iter().for_each(|&of| self.take(of, at, skills, deep + 1));
        let spills = if is_past { buff.spills } else { &[] };
        buff.with.iter().chain(spills).for_each(|&of| self.give(of, at, skills, deep + 1));
    }
    fn take(&mut self, nth: usize, at: i32, skills: &[u32], deep: usize) {
        self.on &= !(1 << nth);
        if std::mem::take(&mut self.up[nth].0) > 0 {
            self.of.buffs[nth].cut.iter().for_each(|&of| self.give(of, at, skills, deep + 1));
        }
    }
    // Those whose time is over by a frame, the first to end first.
    fn runs_to(&mut self, at: i32, skills: &[u32]) {
        if at < self.lasts {
            return;
        }
        let next = |of: &Standing| {
            let mut due: Option<(usize, i32)> = None;
            of.find_on(|nth| {
                let ends = of.up[nth].1;
                if ends <= at && ends < due.map_or(i32::MAX, |(_, first)| first) {
                    due = Some((nth, ends));
                }
                false
            });
            due
        };
        while let Some((nth, ended)) = next(self) {
            self.up[nth].0 = 0;
            self.on &= !(1 << nth);
            self.of.buffs[nth].over.iter().for_each(|&of| self.give(of, ended, skills, 0));
        }
        self.lasts = self.next_over();
    }
    fn time(&self, clock: &Clock, at: i32) -> i32 {
        if self.timed { clock.game_of(at) } else { at }
    }
    // Ends what does not outlast what plays now.
    pub fn stands_by(&mut self, clock: &Clock, at: i32, skills: &[u32]) {
        let at = self.time(clock, at);
        self.runs_to(at, skills);
        let mut from = 0;
        let ends = |of: &Standing, nth: usize| {
            of.of.buffs[nth].ends.iter().any(|all| all.iter().all(|met| of.is_met(met, skills)))
        };
        while let Some(nth) = self.find_on(|nth| nth >= from && ends(self, nth)) {
            self.take(nth, at, skills, 0);
            from = nth + 1;
        }
    }
    // A press cast at `at`, by a frame of it, with the skills it stands for.
    pub fn plays(&mut self, clock: &Clock, p: P, at: i32, by: i32, skills: &[u32]) {
        self.plays_on(clock, &planned(self.of, p), at, by, skills);
    }
    // The frame on which what stands turns, were it to go on, and when what stands runs out: what comes only by its end there
    // comes by any later one too.
    pub fn plays_on(&mut self, clock: &Clock, planned: &Plan, at: i32, by: i32, skills: &[u32]) -> (i32, i32) {
        self.stands_by(clock, at, skills);
        let now = self.time(clock, at + by);
        planned.0.iter().take_while(|of| of.frame < by).for_each(|of| {
            self.goes(of.step, self.time(clock, at + of.frame), skills);
        });
        self.runs_to(now, skills);
        let turns = self.next_over();
        if planned.0.last().is_none_or(|of| of.frame < by) {
            return (i32::MAX, turns);
        }
        // As it stands on its last frame: what comes then, and what comes as it ends.
        planned.1.iter().filter(|of| of.comes_on(by)).for_each(|of| self.goes(of.step, now, skills));
        self.runs_to(now, skills);
        let is_now = planned.0.iter().any(|of| of.frame == by);
        let next = planned.0.iter().find(|of| of.frame > by).map_or(i32::MAX, |of| at.saturating_add(of.frame));
        (next, if is_now { self.next_over() } else { turns })
    }
    // When the next that stands runs out.
    pub fn next_over(&self) -> i32 {
        let mut next = i32::MAX;
        if !self.timed {
            return next;
        }
        self.find_on(|nth| {
            next = next.min(self.up[nth].1);
            false
        });
        next
    }
    pub fn takes_after(&mut self, other: &Standing) {
        self.up.clone_from(&other.up);
        (self.on, self.by_bar, self.lasts) = (other.on, other.by_bar, other.lasts);
    }
    // A skill begun at `at`, by a frame of it.
    pub fn plays_skill(&mut self, clock: &Clock, skill: u32, at: i32, by: i32, skills: &[u32]) {
        self.stands_by(clock, at, skills);
        let steps = of_skill(self.of.steps, skill).unwrap_or(&[]).iter().filter(|step| step.at <= by);
        let mut steps: Vec<Step> = steps.copied().collect();
        steps.sort_by_key(|step| step.at);
        steps.into_iter().for_each(|step| self.goes(step, self.time(clock, at + step.at), skills));
        self.runs_to(self.time(clock, at + by), skills);
    }
    fn goes(&mut self, Step { buff, adds, when, .. }: Step, at: i32, skills: &[u32]) {
        self.runs_to(at, skills);
        if when.iter().any(|met| !self.is_met(met, skills)) {
            return;
        }
        if adds { self.give(buff, at, skills, 0) } else { self.take(buff, at, skills, 0) }
    }
    // How many of these stand, by what each bar has.
    pub fn count(&self, of: Word, skills: &[u32], bar: impl Fn(Kind) -> f64) -> i32 {
        let (mut left, mut all) = ((self.on | self.by_bar) & of, 0);
        while left != 0 {
            let nth = left.trailing_zeros() as usize;
            left &= left - 1;
            let buff = &self.of.buffs[nth];
            if buff.works.iter().all(|met| self.is_met(met, skills)) {
                let stands = || buff.bars.iter().all(|&(of, least, is)| (bar(of) >= least) == is);
                all += if buff.bars.is_empty() { self.up[nth].0 } else { i32::from(stands()) };
            }
        }
        all
    }
}
// A step of a press, on its frame of it: one that comes as it ends, no later than there.
#[derive(Clone, Copy)]
pub struct Planned {
    frame: i32,
    is_end: bool,
    step: Step,
}
impl Planned {
    // Cut on that frame, or going on through it.
    fn comes_on(&self, by: i32) -> bool {
        self.frame == by || self.is_end && self.frame > by
    }
}
// The steps of a press by their frame, and in the order of the data.
pub struct Plan(Vec<Planned>, Vec<Planned>);
impl Plan {
    // Those on a frame of its own.
    pub fn frames(&self) -> impl Iterator<Item = i32> {
        self.0.iter().filter(|of| !of.is_end).map(|of| of.frame)
    }
}
pub fn planned(of: &'static Kept, p: P) -> Plan {
    let end = if p.end_skill > 0 { p.end_skill } else { NEVER };
    let mut out = Vec::new();
    let mut take = |key: &str, begins: i32, until: i32| {
        for &step in of_key(of.steps, key).unwrap_or(&[]) {
            let is_end = step.at == i32::MAX;
            let frame = if is_end { until.min(end) } else { step.at + begins };
            if frame >= 0 && (is_end || frame < until) {
                out.push(Planned { frame, is_end, step });
            }
        }
    };
    for (play, begins, until) in sequence(p) {
        take(play.key, begins, until);
    }
    if p.action.plays.is_empty()
        && let Some(key) = stands_for(p)
    {
        take(key, 0, NEVER);
    }
    let mut by_frame = out.clone();
    by_frame.sort_by_key(|of| of.frame);
    Plan(by_frame, out)
}
// The montages of a press, each with the frame the next takes over on.
fn sequence(p: P) -> impl Iterator<Item = (&'static Play, i32, i32)> {
    let plays = p.action.plays;
    let begins = move |play: &Play| match play.goes_over() {
        true => p.flight.touches.unwrap_or(NEVER),
        false => play.begins(),
    };
    let starts = move |play: &Play| play.anim_priority.first().map_or(0, |of| of.0) + begins(play);
    let is_played = move |play: &Play| !play.is_apart() && begins(play) < NEVER;
    plays.iter().enumerate().filter(move |(_, play)| is_played(play)).map(move |(nth, play)| {
        let next = plays[nth + 1..].iter().find(|next| is_played(next) && starts(next) > starts(play));
        (play, begins(play), next.map_or(NEVER, starts))
    })
}
impl Buttons {
    pub fn on(&self, event: Event) -> &'static [Row] {
        self.lists.iter().find(|(of, _)| *of == event).map_or(&[], |(_, rows)| rows)
    }
    // What a skill has up, by its first montage.
    pub fn of_skill(&self, skill: u32) -> Option<&'static [Span]> {
        of_skill(self.plays, skill)
    }
    // The bits a press puts up, by its own frames.
    pub fn spans(&self, p: P) -> Vec<Span> {
        let mut out = Vec::new();
        let mut take = |spans: &[Span], by: i32, until: i32| {
            let on = |frame: i32| if frame == i32::MAX { until } else { (frame + by).min(until) };
            out.extend(spans.iter().map(|&(from, to, bits)| (on(from), on(to), bits)));
        };
        for (play, begins, until) in sequence(p) {
            if let Some(spans) = of_key(self.plays, play.key) {
                take(spans, begins, until);
            }
        }
        if p.action.plays.is_empty()
            && let Some(spans) = stands_for(p).and_then(|key| of_key(self.plays, key))
        {
            take(spans, 0, NEVER);
        }
        out
    }
}
// What the data calls a press the engine makes itself.
fn stands_for(p: P) -> Option<&'static str> {
    let is = |of: &'static Action| std::ptr::eq(p.root, of);
    match p.cast {
        Cast::TuneBreak => Some("break"),
        _ if is(&GROUND_DODGE) => Some("100001"),
        _ if is(&AIR_DODGE) => Some("100003"),
        _ if is(&PERFECT_DODGE) => Some("100005"),
        _ => None,
    }
}
// The skills a press plays, or stands for.
pub fn skills(p: P) -> Vec<u32> {
    let mut out = Vec::new();
    let mut of = Some(p.action);
    while let Some(action) = of {
        let keys = action.plays.iter().filter(|play| !play.is_apart()).map(|play| play.key);
        out.extend(keys.chain(stands_for(p)).filter_map(|key| key.split(' ').next()?.parse::<u32>().ok()));
        of = action.form_of;
    }
    if let Some(&dodge) = out.iter().find(|of| matches!(of, 100001 | 100003)) {
        out.push(dodge + 1);
    }
    out
}
// The events an input is, in the order they are asked: the next where one gives nothing.
pub fn events(input: Input) -> &'static [Event] {
    match input {
        Input::Basic => &[Event::BasicPress, Event::BasicRelease],
        Input::BasicHold => &[Event::BasicHold, Event::BasicRelease],
        Input::Skill => &[Event::SkillPress, Event::SkillRelease],
        Input::SkillHold => &[Event::SkillHold, Event::SkillRelease],
        Input::Liberation => &[Event::LiberationPress, Event::LiberationRelease],
        Input::LiberationHold => &[Event::LiberationHold, Event::LiberationRelease],
        Input::Jump => &[Event::JumpPress],
        Input::Dodge => &[Event::DodgePress, Event::DodgeRelease],
        Input::SwapIn => &[Event::SwapIn],
        _ => &[],
    }
}
