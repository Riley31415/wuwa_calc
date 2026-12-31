use super::action::{Action, NEVER, P};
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
    // So many of `Buttons::kept`, by its place there.
    Kept(usize, i32),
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
    pub counts: bool,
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
// The buffs behind a tag, and what the plays do to them.
pub struct Kept {
    pub buffs: &'static [Buff],
    // By the skill and its montage.
    pub steps: &'static [(&'static str, &'static [Step])],
}
// From and to a frame of the play, these bits.
pub type Span = (i32, i32, Word);
pub struct Buttons {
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
    Buttons { asks: &[], lists: &[], kept: &[], plays: &[], charges: &[], holds_after: [200; 3] };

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

// What a list has for a play: by all of its key, or by as many of its first words as the list goes by.
fn of_key<T>(list: &'static [(&'static str, &'static [T])], key: &str) -> Option<&'static [T]> {
    let is = |name: &str| list.iter().find(|(of, _)| *of == name).map(|(_, has)| *has);
    is(key).or_else(|| key.rmatch_indices(' ').find_map(|(at, _)| is(&key[..at])))
}
// How many of each buff of a `Kept` are up, and until when.
pub struct Standing {
    of: &'static Kept,
    up: Vec<(i32, i32)>,
}
impl Standing {
    pub fn new(of: &'static Kept) -> Standing {
        Standing { of, up: of.buffs.iter().map(|buff| (i32::from(buff.born), i32::MAX)).collect() }
    }
    fn is_met(&self, met: &Met, skills: &[u32]) -> bool {
        met.is == (met.skills.iter().any(|of| skills.contains(of)) || met.buffs.iter().any(|&of| self.up[of].0 > 0))
    }
    fn give(&mut self, nth: usize, at: i32, skills: &[u32], deep: usize) {
        let buff = &self.of.buffs[nth];
        let is_refused = self.of.buffs.iter().zip(&self.up).any(|(of, up)| up.0 > 0 && of.refuses.contains(&nth));
        if deep > self.up.len() || is_refused || !buff.needs.iter().all(|met| self.is_met(met, skills)) {
            return;
        }
        let had = self.up[nth].0;
        let is_past = had >= buff.most;
        let has = if is_past && buff.empties { 0 } else { buff.most.min(had + buff.adds[usize::from(had > 0)]) };
        self.up[nth] = (has, at.saturating_add(buff.lasts));
        buff.clears.iter().for_each(|&of| self.take(of, at, skills, deep + 1));
        let spills = if is_past { buff.spills } else { &[] };
        buff.with.iter().chain(spills).for_each(|&of| self.give(of, at, skills, deep + 1));
    }
    fn take(&mut self, nth: usize, at: i32, skills: &[u32], deep: usize) {
        if std::mem::take(&mut self.up[nth].0) > 0 {
            self.of.buffs[nth].cut.iter().for_each(|&of| self.give(of, at, skills, deep + 1));
        }
    }
    // Those whose time is over by a frame, the first to end first.
    fn runs_to(&mut self, at: i32, skills: &[u32]) {
        let next = |up: &[(i32, i32)]| {
            let due = up.iter().enumerate().filter(|(_, of)| of.0 > 0 && of.1 <= at && of.1 < i32::MAX);
            due.min_by_key(|(_, of)| of.1).map(|(nth, of)| (nth, of.1))
        };
        while let Some((nth, ended)) = next(&self.up) {
            self.up[nth].0 = 0;
            self.of.buffs[nth].over.iter().for_each(|&of| self.give(of, ended, skills, 0));
        }
    }
    // Ends what does not outlast what plays now.
    pub fn stands_by(&mut self, at: i32, skills: &[u32]) {
        self.runs_to(at, skills);
        for (nth, buff) in self.of.buffs.iter().enumerate() {
            if self.up[nth].0 > 0 && buff.ends.iter().any(|all| all.iter().all(|met| self.is_met(met, skills))) {
                self.take(nth, at, skills, 0);
            }
        }
    }
    // A press cast at `at`, by a frame of it, with the skills it stands for.
    pub fn plays(&mut self, p: P, at: i32, by: i32, skills: &[u32]) {
        self.stands_by(at, skills);
        let mut steps: Vec<(i32, Step)> = Vec::new();
        let end = if p.end_skill > 0 { p.end_skill } else { NEVER };
        let mut take = |key: &str, begins: i32, until: i32| {
            for &step in of_key(self.of.steps, key).unwrap_or(&[]) {
                let is_end = step.at == i32::MAX;
                let frame = if is_end { until.min(end).min(by) } else { step.at + begins };
                if frame >= 0 && frame <= by && (is_end || frame < until) {
                    steps.push((frame, step));
                }
            }
        };
        for (play, until) in sequence(p) {
            take(play.key, play.begins(), until);
        }
        if p.action.plays.is_empty()
            && let Some(key) = stands_for(p)
        {
            take(key, 0, NEVER);
        }
        steps.sort_by_key(|of| of.0);
        for (frame, Step { buff, adds, when, .. }) in steps {
            self.runs_to(at + frame, skills);
            if when.iter().any(|met| !self.is_met(met, skills)) {
                continue;
            }
            if adds { self.give(buff, at + frame, skills, 0) } else { self.take(buff, at + frame, skills, 0) }
        }
        self.runs_to(at + by, skills);
    }
    // How many of the tag stand, by what each bar has.
    pub fn count(&self, skills: &[u32], bar: impl Fn(Kind) -> f64) -> i32 {
        let of = self.of.buffs.iter().zip(&self.up).filter(|(buff, _)| buff.counts);
        let works = of.filter(|(buff, _)| buff.works.iter().all(|met| self.is_met(met, skills)));
        let by_bar = |buff: &Buff| buff.bars.iter().all(|&(of, least, is)| (bar(of) >= least) == is);
        works.map(|(buff, up)| if buff.bars.is_empty() { up.0 } else { i32::from(by_bar(buff)) }).sum()
    }
}
// The montages of a press, each with the frame the next takes over on.
fn sequence(p: P) -> impl Iterator<Item = (&'static Play, i32)> {
    let plays = p.action.plays;
    let starts = |play: &Play| play.anim_priority.first().map_or(0, |of| of.0) + play.begins();
    plays.iter().enumerate().filter(|(_, play)| !play.is_apart()).map(move |(nth, play)| {
        let next = plays[nth + 1..].iter().find(|next| !next.is_apart() && starts(next) > starts(play));
        (play, next.map_or(NEVER, starts))
    })
}
impl Buttons {
    pub fn on(&self, event: Event) -> &'static [Row] {
        self.lists.iter().find(|(of, _)| *of == event).map_or(&[], |(_, rows)| rows)
    }
    // What a skill has up, by its first montage.
    pub fn of_skill(&self, skill: u32) -> Option<&'static [Span]> {
        let is = |key: &str| key.split(' ').next().and_then(|of| of.parse().ok()) == Some(skill);
        self.plays.iter().find(|(key, _)| is(key)).map(|(_, spans)| *spans)
    }
    // The bits a press puts up, by its own frames.
    pub fn spans(&self, p: P) -> Vec<Span> {
        let mut out = Vec::new();
        let mut take = |spans: &[Span], by: i32, until: i32| {
            let on = |frame: i32| if frame == i32::MAX { until } else { (frame + by).min(until) };
            out.extend(spans.iter().map(|&(from, to, bits)| (on(from), on(to), bits)));
        };
        for (play, until) in sequence(p) {
            if let Some(spans) = of_key(self.plays, play.key) {
                take(spans, play.begins(), until);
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
    let is = |of: &'static Action| std::ptr::eq(p.action.root(), of);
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
