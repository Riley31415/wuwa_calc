use std::cell::{Cell, OnceCell, RefCell};
use std::sync::{Mutex, OnceLock};

use super::action::{NEVER, P, Pace, StackNeed, TAP};
use super::buttons::{
    Ask, Bit, Buttons, Event, Giver, Gives, IN_AIR, Kept, Known, ON_GROUND, Plan, Row, Standing, Word, events, first,
    planned, skills,
};
use super::effect::E;
use super::fight::{Fight, Played};
use super::rules;
use super::stats::{Cast, Input, Position};
use super::valid::{Verdict, View};

// What a play has up from this frame on, until the next stretch.
struct Stretch {
    from: i32,
    // The skill, where it is of a hold's own.
    of: u32,
    word: Word,
    known: Word,
    // What each button comes down to there, in the air and on the ground.
    left: Box<[OnceLock<Box<Rest>>]>,
}
const SLOTS: usize = 24;
// A row of a button by the bits still to ask, with the skill it gives as a bit of `mark`.
#[derive(PartialEq)]
struct Branch {
    need: Word,
    not: Word,
    gives: Word,
    is_nothing: bool,
    // It gives nothing, and shuts what stands below it.
    refuses: bool,
}
// The first skill of one of these cast so long ago, and none of the others since.
type Stage = (Word, Word, i32, i32);
// What a button comes down to over a stretch.
struct Rest {
    rows: [Vec<Branch>; 2],
    pressed: Vec<Branch>,
    // The frame of the play on which what the button asks is next another, that on which it comes down to something else, and
    // what else can turn before.
    turns: i32,
    changes: i32,
    stages: Vec<Stage>,
    kept: Vec<usize>,
}
// An input, held so long.
struct Button {
    // Its place among those of the resonator.
    slot: usize,
    lists: Vec<(Event, &'static [Row])>,
    // What the button of a hold gives as it goes down.
    pressed: &'static [Row],
    // Which holds it is down long enough for.
    down: Word,
    ground: Word,
    // All that it asks.
    turning: Word,
    // It is asked for all of that at any time, not for what a stretch leaves open.
    asks_all: bool,
    // The skills of each `Giver::Stage`, and the same as bits of `mark`.
    stages: Vec<([u32; 2], [Word; 2])>,
    // The hold's own skills that stand for letting go, over their frames.
    charges: Vec<(Word, Vec<Stretch>)>,
    // Bits its branches ask of the player, and those nobody says.
    players: Word,
    unknown: Word,
    // Those of all the resonator's that nobody says.
    unsaid: Word,
}
struct Asked {
    button: &'static Button,
    skills: &'static [u32],
    // The same as bits of `mark`.
    marks: Word,
    // A branch of its input names a skill of it. Else its own fields say when it comes.
    is_there: bool,
    // Another press of the kit's on that input is the same skill: its own fields say which it is, and that none of these is.
    has_twin: bool,
    over: Vec<P>,
    // Its button asks that its own cooldown is back.
    waits: bool,
    // What it does to each of the buffs that presses leave behind.
    kept: Vec<Plan>,
}
// The first row of a button that fits and gives something, and what it gives as it goes down.
struct Walk {
    button: &'static Button,
    guess: Word,
    gives: Word,
    charge: Option<&'static Vec<Stretch>>,
    // A branch that gives nothing fits before it.
    is_refused: bool,
    pressed: Word,
    // What it does not give is not given, whoever asks.
    is_plain: bool,
}
// What the buttons were seen to give while nothing of the fight changes.
#[derive(Default)]
pub struct Walks([OnceCell<Walk>; 2]);
impl Walks {
    // What a button gives, or where to keep it.
    fn of(&self, button: &Button, guess: Word) -> Result<&Walk, Option<&OnceCell<Walk>>> {
        for slot in &self.0 {
            match slot.get() {
                Some(walk) if std::ptr::eq(walk.button, button) && walk.guess == guess => return Ok(walk),
                Some(_) => (),
                None => return Err(Some(slot)),
            }
        }
        Err(None)
    }
}
impl Walk {
    fn says(&self, asked: &'static Asked) -> Option<bool> {
        if self.is_refused && !rules::REFUSING_BRANCHES && self.gives & asked.marks == 0 {
            return None;
        }
        self.gives_plainly(asked)
    }
    // Let go of while the hold's own skill plays, on any frame of it.
    #[inline(never)]
    fn lets_go(charge: &[Stretch], asked: &'static Asked, asker: &Asker) -> bool {
        charge.iter().any(|stretch| {
            let asker = Asker { holds: Some((stretch.of, stretch.from)), ..*asker };
            let at = &mut stretch.on(asked.button, asker.position == Position::Midair);
            let row = first(asked.button.lists[1].1, at, |nth| asker.is_up(1 << nth));
            matches!(row, Some(row) if matches!(row.gives, Gives::Skill(skill) if asked.skills.contains(&skill)))
        })
    }
    // The game plays first what the button gives as it goes down, which is not modelled: its own fields say.
    fn gives_plainly(&self, asked: &Asked) -> Option<bool> {
        let is = self.gives & asked.marks != 0;
        (is || self.pressed & asked.marks == 0).then_some(is)
    }
}
// Who asks for a bit, and as of what.
struct Asker<'a> {
    f: &'a Fight,
    who: usize,
    asks: &'static [Ask],
    button: &'static Button,
    position: Position,
    // The cooldown the press being cast has just spent.
    paid: Option<usize>,
    guess: Word,
    holds: Option<(u32, i32)>,
}
// What a member plays, as of so many presses.
#[derive(Clone, Copy)]
struct Now {
    as_of: (usize, usize),
    at: i32,
    plays: &'static [Stretch],
    // The stretch it is in, up to that frame.
    nth: usize,
    until: i32,
}
// What is made once for each resonator, by `Buttons::nth`: most presses are of one alone.
struct ByKit<T: 'static> {
    first: OnceLock<(usize, T)>,
    others: OnceLock<Box<[OnceLock<T>]>>,
}
impl<T> ByKit<T> {
    const fn new() -> ByKit<T> {
        ByKit { first: OnceLock::new(), others: OnceLock::new() }
    }
    fn of(&self, of: &Buttons, make: impl Fn() -> T) -> &T {
        match self.first.get() {
            Some((nth, has)) if *nth == of.nth => has,
            _ => self.of_other(of, make),
        }
    }
    #[cold]
    fn of_other(&self, of: &Buttons, make: impl Fn() -> T) -> &T {
        let (nth, has) = self.first.get_or_init(|| (of.nth, make()));
        if *nth == of.nth {
            return has;
        }
        let others = self.others.get_or_init(|| (0..RESONATORS).map(|_| OnceLock::new()).collect());
        others[of.nth].get_or_init(make)
    }
}
const RESONATORS: usize = 96;
// What a press is by a resonator's tables.
pub struct Near {
    skills: OnceLock<Vec<u32>>,
    playing: ByKit<Vec<Stretch>>,
    asked: ByKit<Asked>,
}
impl Default for Near {
    fn default() -> Near {
        Near { skills: OnceLock::new(), playing: ByKit::new(), asked: ByKit::new() }
    }
}
static NOTHING: ByKit<Vec<Stretch>> = ByKit::new();
#[derive(Clone, Copy)]
struct Open {
    press: P,
    at: i32,
}
// What one member's visit has left of the buffs behind some tags: `standing` before its last press, `current` as of when it was asked.
struct Left {
    done: usize,
    standing: Standing,
    // And whether it was cast in the air.
    open: Option<(Open, bool)>,
    asked: (usize, bool),
    current: Standing,
    now: Vec<u32>,
    // The frame that can change it, and that which can change how many stand, and when one of either runs out on the game's clock.
    turns: i32,
    counts: i32,
    over: i32,
    counts_over: i32,
}
impl Left {
    fn new(of: &'static Kept) -> Left {
        let (standing, current) = (Standing::none(of), Standing::none(of));
        Left {
            done: 0,
            standing,
            open: None,
            asked: (0, false),
            current,
            now: Vec::new(),
            turns: 0,
            counts: 0,
            over: 0,
            counts_over: 0,
        }
    }
}
// Worked out again from the fight's rows where it is not there, so a copy of the fight goes without.
#[derive(Default)]
pub struct LeftBehind {
    all: RefCell<Vec<Vec<Left>>>,
    now: [Cell<Option<Now>>; 3],
    // The frame that next turns by itself something the running question of a watch asked here.
    pub(super) turns_at: Cell<i32>,
    // Of so many rows, up to the last that is a press of somebody's.
    pressed: Cell<(usize, usize)>,
    every: [Cell<Option<&'static Button>>; 3],
}
impl Clone for LeftBehind {
    fn clone(&self) -> LeftBehind {
        LeftBehind::default()
    }
}
fn place(air: bool) -> u32 {
    if air { IN_AIR } else { ON_GROUND }
}
// A resonator's skills that its branches name, and its buttons.
struct Table {
    names: OnceLock<Vec<u32>>,
    buttons: Mutex<Vec<(Option<Input>, &'static Button)>>,
}
static TABLES: [Table; RESONATORS] =
    [const { Table { names: OnceLock::new(), buttons: Mutex::new(Vec::new()) } }; RESONATORS];
fn address<T>(of: &T) -> usize {
    std::ptr::from_ref(of) as usize
}
fn stretches(of: &'static Buttons, p: Option<P>) -> Vec<Stretch> {
    let spans = p.map_or(Vec::new(), |p| of.spans(p));
    let mut turns: Vec<i32> = spans.iter().flat_map(|&(from, to, _)| [from.max(0), to]).chain([0]).collect();
    turns.extend(p.map(|p| p.chain_frame).filter(|n| *n < NEVER));
    turns.extend(p.map(|p| p.end_skill));
    turns.retain(|n| *n < NEVER);
    turns.sort_unstable();
    turns.dedup();
    let plain = of.asks.iter().enumerate().filter(|(_, ask)| ask.by.is_empty());
    let plain = plain.fold(0, |all, (nth, _)| all | 1 << nth);
    let at = |bit: Bit| of.asks.iter().position(|ask| ask.bit == bit).map_or(0, |nth| 1 << nth);
    let (window, over): (Word, Word) = (at(Bit::Window), at(Bit::Over));
    let stretch = |from| {
        let on = spans.iter().filter(|(a, b, _)| *a <= from && from < *b).fold(0, |all, of| all | of.2);
        let is_shut = spans.iter().any(|&(_, to, bits)| bits & window != 0 && from >= to);
        let opened = spans.iter().any(|&(a, _, bits)| bits & window != 0 && a > 0 && from >= a);
        let is_open = (opened || p.is_some_and(|p| from >= p.chain_frame)) && !is_shut;
        let is_over = p.is_none_or(|p| p.end_skill == 0 || from >= p.end_skill);
        let stands = if is_open { window } else { 0 } | if is_over { over } else { 0 };
        Stretch::new(from, on & !window & !over | stands, plain | on)
    };
    turns.into_iter().map(stretch).collect()
}
fn playing(of: &'static Buttons, p: Option<P>) -> &'static [Stretch] {
    p.map_or(&NOTHING, |p| &p.near.playing).of(of, || stretches(of, p))
}
// The bit of a skill among those that a resonator's branches name.
fn mark(of: &Buttons, skill: u32) -> Word {
    let names = TABLES[of.nth].names.get_or_init(|| {
        let given = of.lists.iter().flat_map(|(_, rows)| rows.iter()).filter_map(|row| match row.gives {
            Gives::Skill(skill) => Some(vec![skill]),
            _ => None,
        });
        let staged = of.asks.iter().flat_map(|ask| ask.by).filter_map(|giver| match *giver {
            Giver::Stage(skill, next, ..) => Some(vec![skill, next]),
            _ => None,
        });
        let mut names: Vec<u32> = given.chain(staged).flatten().collect();
        names.sort_unstable();
        names.dedup();
        assert!(names.len() <= Word::BITS as usize, "a resonator's branches name more skills than there are bits");
        names
    });
    names.binary_search(&skill).map_or(0, |nth| 1 << nth)
}
// The button of an input held so long, or what stands for all of them.
fn button(of: &'static Buttons, input: Option<Input>, hold: i32) -> &'static Button {
    let is_held = input.is_some_and(Input::held);
    // The frame it comes out on is one its button is down for too.
    let millis = if is_held { hold + 1 } else { TAP } * 1000 / 60;
    let up = |is: &dyn Fn(Bit) -> bool| {
        let of = of.asks.iter().enumerate().filter(|(_, ask)| is(ask.bit));
        of.fold(0, |all, (nth, _)| all | 1 << nth)
    };
    let down = up(&|bit| matches!(bit, Bit::Held(n) if millis >= n));
    let mut own = TABLES[of.nth].buttons.lock().unwrap();
    if let Some((_, there)) = own.iter().find(|(by, there)| *by == input && there.down == down) {
        return there;
    }
    assert!(own.len() < SLOTS, "a resonator has more buttons than there is room for");
    let lists: Vec<_> = input.map_or(&[][..], events).iter().map(|&event| (event, of.on(event))).collect();
    let pressed = match input {
        Some(Input::BasicHold) => of.on(Event::BasicPress),
        Some(Input::SkillHold) => of.on(Event::SkillPress),
        Some(Input::LiberationHold) => of.on(Event::LiberationPress),
        _ => &[],
    };
    let bits = |rows: &[Row]| rows.iter().fold(0, |all, row| all | row.need | row.not);
    let asked = lists.iter().fold(0, |all, (_, rows)| all | bits(rows));
    let turning = if input.is_some() { asked | bits(pressed) } else { (1 << of.asks.len()) - 1 };
    let up_by = |is: &dyn Fn(&Giver) -> bool| {
        let of = of.asks.iter().enumerate().filter(|(_, ask)| ask.by.iter().any(is));
        of.fold(0, |all, (nth, _)| all | 1 << nth)
    };
    let unknown = up_by(&|giver| matches!(giver, Giver::Unknown(_))) & asked;
    let staged = |giver: &Giver| match *giver {
        Giver::Stage(skill, next, ..) => Some(([skill, next], [mark(of, skill), mark(of, next)])),
        _ => None,
    };
    let charges = if is_held { of.charges } else { &[] };
    let made = &*Box::leak(Box::new(Button {
        slot: own.len(),
        lists,
        pressed,
        down,
        ground: up(&|bit| bit == Bit::Ground),
        turning,
        stages: of.asks.iter().flat_map(|ask| ask.by).filter_map(staged).collect(),
        asks_all: input.is_none() || !charges.is_empty(),
        charges: charges.iter().map(|&skill| (mark(of, skill), charging(of, skill))).collect(),
        players: up_by(&|giver| matches!(giver, Giver::Player)) & asked & !unknown,
        unknown,
        unsaid: up_by(&|giver| matches!(giver, Giver::Unknown(_))),
    }));
    own.push((input, made));
    made
}
fn skills_of(p: P) -> &'static [u32] {
    p.near.skills.get_or_init(|| skills(p))
}
fn asks(of: &'static Buttons, p: P, on: &[P]) -> Asked {
    let own = skills_of(p);
    let button = button(of, Some(p.input), p.hold);
    let is_own = |row: &Row| matches!(row.gives, Gives::Skill(skill) if own.contains(&skill));
    let is_twin = |r: &&P| !std::ptr::eq(**r, p) && skills_of(r).iter().any(|skill| own.contains(skill));
    let is_over = |r: &&P| r.input_priority > p.input_priority && !std::ptr::eq(r.root, p.root);
    let over: Vec<P> = on.iter().filter(is_twin).filter(is_over).copied().collect();
    Asked {
        button,
        is_there: button.lists.iter().any(|(_, rows)| rows.iter().any(is_own)),
        has_twin: on.iter().any(|r| is_twin(&r)) && (p.conditions || !over.is_empty()),
        over,
        waits: p.cooldown.is_some_and(|own| {
            let is_own = |giver: &Giver| matches!(giver, Giver::Spent(by) if by.press().cooldown.is_some_and(|of| of.key == own.key));
            let asks = of.asks.iter().enumerate().filter(|(nth, _)| button.turning & 1 << nth != 0);
            asks.flat_map(|(_, ask)| ask.by).any(is_own)
        }),
        kept: of.kept.iter().map(|kept| planned(kept, p)).collect(),
        marks: own.iter().fold(0, |all, &skill| all | mark(of, skill)),
        skills: own,
    }
}
// The rows that can fit where these bits are known, by the others alone, up to one that surely does.
fn rest(of: &Buttons, rows: &'static [Row], at: Known) -> Vec<Branch> {
    let mut left = Vec::new();
    for row in rows.iter().filter(|row| row.need & at.known & !at.word == 0 && row.not & at.word == 0) {
        let is_nothing = row.gives == Gives::Nothing;
        left.push(Branch {
            need: row.need & !at.known,
            not: row.not & !at.known,
            gives: if let Gives::Skill(skill) = row.gives { mark(of, skill) } else { 0 },
            is_nothing,
            refuses: is_nothing && row.at != u16::MAX,
        });
        if (row.need | row.not) & !at.known == 0 {
            break;
        }
    }
    left
}
impl Stretch {
    fn new(from: i32, word: Word, known: Word) -> Stretch {
        Stretch { from, of: 0, word, known, left: (0..2 * SLOTS).map(|_| OnceLock::new()).collect() }
    }
    fn on(&self, button: &Button, in_air: bool) -> Known {
        Known { word: self.word | if in_air { 0 } else { button.ground } | button.down, known: self.known }
    }
}
fn rest_at(
    of: &'static Buttons,
    plays: &'static [Stretch],
    nth: usize,
    button: &Button,
    in_air: bool,
) -> &'static Rest {
    let now = &plays[nth];
    now.left[2 * button.slot + usize::from(in_air)].get_or_init(|| {
        let at = now.on(button, in_air);
        let rows = |nth: usize| button.lists.get(nth).map_or(Vec::new(), |(_, rows)| rest(of, rows, at));
        let rows = [rows(0), rows(1)];
        let pressed = rest(of, button.pressed, at);
        let open = rows.iter().flatten().chain(&pressed).fold(0, |all, row| all | row.need | row.not);
        let open = if button.asks_all { button.turning } else { open };
        let (mut stages, mut kept) = (Vec::new(), Vec::new());
        for (_, ask) in of.asks.iter().enumerate().filter(|(nth, _)| open & 1 << nth != 0) {
            for giver in ask.by {
                match *giver {
                    Giver::Stage(skill, next, from, to) => stages.push((mark(of, skill), mark(of, next), from, to)),
                    Giver::Kept(nth, ..) if !kept.contains(&nth) => kept.push(nth),
                    _ => (),
                }
            }
        }
        let is_other = |of: &&Stretch| ((of.word ^ now.word) | (of.known ^ now.known)) & button.turning != 0;
        let turns = plays[nth + 1..].iter().find(is_other).map_or(i32::MAX, |next| next.from);
        let changes = if button.asks_all || turns == i32::MAX {
            turns
        } else {
            let then = rest_at(of, plays, nth + 1, button, in_air);
            if then.rows == rows && then.pressed == pressed { then.changes } else { plays[nth + 1].from }
        };
        Box::new(Rest { rows, pressed, turns, changes, stages, kept })
    })
}
impl Asker<'_> {
    fn is_up(&self, bit: Word) -> bool {
        // What another giver says does not hold where one of them is not known.
        if self.button.unsaid & bit != 0 {
            return self.guess & bit != 0;
        }
        let (f, who) = (self.f, self.who);
        self.asks[bit.trailing_zeros() as usize].by.iter().any(|giver| match *giver {
            Giver::Held(effect, n) => f.stacks_meet(who, StackNeed::Least(effect, n)),
            Giver::Bar(bar, n) => f.bar(who, bar) >= n,
            Giver::Stage(skill, next, from, to) => {
                let of = self.button.stages.iter().find(|(of, _)| *of == [skill, next]);
                let since = of.and_then(|&(_, [skill, next])| f.stage_since(who, (skill, next), to));
                let real = f.clock.real;
                since
                    .into_iter()
                    .flat_map(|at| [at + from, at + to])
                    .filter(|&at| at > real)
                    .for_each(|at| f.turns_at(at));
                since.is_some_and(|at| real - at >= from)
            }
            Giver::Kept(nth, of, n) => f.left_behind(who, (nth, of), self.position, self.holds) >= n,
            Giver::Spent(action) => {
                let key = action.press().cooldown.map(|of| of.key);
                (self.paid.is_none() || key != self.paid) && !f.ready(action.press(), who)
            }
            Giver::Player | Giver::Unknown(_) => self.guess & bit != 0,
        })
    }
    // The first branch that fits, asking for each bit once.
    fn first<'b>(&self, rows: &'b [Branch], at: &mut Known) -> Option<&'b Branch> {
        rows.iter().find(|row| {
            if row.need & at.known & !at.word != 0 || row.not & at.word != 0 {
                return false;
            }
            let mut left = (row.need | row.not) & !at.known;
            while left != 0 {
                let bit = left & left.wrapping_neg();
                left ^= bit;
                let is_up = self.is_up(bit);
                at.set(bit, if is_up { bit } else { 0 });
                if is_up != (row.need & bit != 0) {
                    return false;
                }
            }
            true
        })
    }
    fn walk(&self) -> Walk {
        let (f, button) = (self.f, self.button);
        let (plays, nth, began) = f.stretch_now(self.who);
        let of = f.members[self.who].resonator.buttons;
        let rest = rest_at(of, plays, nth, button, self.position == Position::Midair);
        f.turns_at(began.saturating_add(rest.changes));
        let mut at = Known::default();
        let (mut gives, mut charge, mut is_refused) = (0, None, false);
        for (nth, rows) in rest.rows.iter().enumerate() {
            match self.first(rows, &mut at) {
                Some(row) if row.is_nothing => is_refused |= row.refuses,
                Some(row) => {
                    gives = row.gives;
                    let own = button.charges.iter().find(|(of, _)| nth == 0 && of & gives != 0);
                    charge = own.map(|(_, charge)| charge);
                    break;
                }
                None => (),
            }
        }
        let pressed = self.first(&rest.pressed, &mut at).map_or(0, |row| row.gives);
        let is_plain =
            self.guess == 0 && charge.is_none() && button.players == 0 && (rules::REFUSING_BRANCHES || !is_refused);
        Walk { button, guess: self.guess, gives, charge, is_refused, pressed, is_plain }
    }
}

impl Fight {
    fn asks_of(&self, who: usize, p: P) -> &'static Asked {
        let of = self.members[who].resonator.buttons;
        p.near.asked.of(of, || asks(of, p, self.members[who].moves.on(p.input)))
    }
    // The press playing, if any, and which of its frames this is.
    fn plays_now(&self, who: usize) -> Option<(P, i32)> {
        let m = &self.members[who];
        m.last_press?;
        // A Tune Break the engine puts in is not noted as what she plays, and a summon plays beside the skill it is cast in.
        let is_break = |row: &&Played| row.who == who && row.press.cast == Cast::TuneBreak;
        if let Some(row) = self.rows[m.playing? + 1..].iter().rev().find(is_break) {
            return Some((row.press, self.clock.real - row.at));
        }
        // She has been away since, and came back to no press but a wait.
        if self.rows[m.playing? + 1..].iter().any(|row| row.who != who && !row.triggered) {
            return None;
        }
        let own = |row: &&Played| row.who == who && !row.triggered && row.press.pace != Pace::Summon;
        let playing = &self.rows[..=m.playing?];
        let row = playing.iter().rev().take_while(|row| row.triggered || row.who == who).find(own)?;
        Some((row.press, self.clock.real - row.at))
    }
    // How many rows there are up to the last press: what is triggered beside them changes nothing of what is asked here.
    fn pressed(&self) -> usize {
        let (of, last) = self.left.pressed.get();
        let rows = &self.rows[..];
        if of == rows.len() {
            return last;
        }
        let is_press = |row: &Played| !row.triggered || row.press.cast == Cast::TuneBreak;
        let from = if of < rows.len() { of } else { 0 };
        let last = rows[from..].iter().rposition(is_press).map_or(last.min(from), |at| from + at + 1);
        self.left.pressed.set((rows.len(), last));
        last
    }
    // What tells one press of hers from the next.
    fn as_of(&self, who: usize) -> (usize, usize) {
        let m = &self.members[who];
        (self.pressed(), m.last_press.and(m.playing).unwrap_or(usize::MAX))
    }
    // What she plays, which stretch of it this is, and when it began.
    fn stretch_now(&self, who: usize) -> (&'static [Stretch], usize, i32) {
        let (m, real, as_of) = (&self.members[who], self.clock.real, self.as_of(who));
        if let Some(now) = self.left.now[who].get()
            && now.as_of == as_of
            && real < now.until
        {
            return (now.plays, now.nth, now.at);
        }
        let now = self.plays_now(who);
        let plays = playing(m.resonator.buttons, now.map(|(p, _)| p));
        let frame = now.map_or(0, |(_, frame)| frame);
        let nth = plays.iter().rposition(|stretch| stretch.from <= frame).unwrap_or(0);
        // A play that is not there stands still.
        let (at, until) = match now {
            Some(_) => (real - frame, plays.get(nth + 1).map_or(i32::MAX, |next| real - frame + next.from)),
            None => (0, i32::MAX),
        };
        self.left.now[who].set(Some(Now { as_of, at, plays, nth, until }));
        (plays, nth, at)
    }
    // How many of a tag its presses since it came in have left, and so many frames of a hold begun on top of them.
    pub(super) fn left_behind(
        &self,
        who: usize,
        (nth, of): (usize, Word),
        stands: Position,
        holds: Option<(u32, i32)>,
    ) -> i32 {
        let on = |left: &Left| match holds {
            Some((skill, frame)) => {
                let now = [skill, place(stands == Position::Midair)];
                let mut standing = left.current.clone();
                standing.plays_skill(&self.clock, skill, self.clock.real, frame, &now);
                standing.count(of, &now, |bar| self.bar(who, bar))
            }
            None => left.current.count(of, &left.now, |bar| self.bar(who, bar)),
        };
        self.with_left(who, nth, stands, |left| {
            self.turns_at(if holds.is_some() {
                self.turns_of(left)
            } else {
                left.counts.min(self.due(left.counts_over))
            });
            on(left)
        })
    }
    pub(super) fn turns_at(&self, at: i32) {
        self.left.turns_at.set(self.left.turns_at.get().min(at));
    }
    // The frame that game time is, which a time stop can move.
    fn due(&self, over: i32) -> i32 {
        if over == i32::MAX { over } else { self.clock.real_of(over) }
    }
    fn turns_of(&self, left: &Left) -> i32 {
        left.turns.min(self.due(left.over))
    }
    fn with_left<R>(&self, who: usize, nth: usize, stands: Position, of: impl FnOnce(&Left) -> R) -> R {
        let mut all = self.left.all.borrow_mut();
        if all.len() <= who {
            all.resize_with(who + 1, Vec::new);
        }
        let (all, kept) = (&mut all[who], self.members[who].resonator.buttons.kept);
        if all.len() <= nth {
            all.extend(kept[all.len()..].iter().map(Left::new));
        }
        let left = &mut all[nth];
        let in_air = stands == Position::Midair;
        let real = self.clock.real;
        let asked = (self.pressed(), in_air);
        if left.asked != asked || real >= left.turns || self.clock.game >= left.over {
            self.settle_left(who, nth, left);
            left.asked = asked;
            left.current.takes_after(&left.standing);
            left.now.clear();
            (left.turns, left.counts, left.counts_over) = (i32::MAX, i32::MAX, i32::MAX);
            if let Some((row, air)) = left.open {
                let (p, by) = (row.press, real - row.at);
                let of = self.asks_of(who, p);
                left.now.extend_from_slice(of.skills);
                left.now.push(place(air));
                let (counts, over) = left.current.plays_on(&self.clock, &of.kept[nth], row.at, by, &left.now);
                let end = if p.end_skill > by { p.end_skill } else { NEVER };
                let next = of.kept[nth].frames().find(|&frame| frame > by).map_or(end, |frame| frame.min(end));
                left.turns = if next < NEVER { row.at + next } else { i32::MAX };
                (left.counts, left.counts_over) = (counts.min(left.turns), over);
                left.now.clear();
                if p.end_skill <= 0 || by < p.end_skill {
                    left.now.extend(of.skills);
                }
            }
            left.now.push(place(in_air));
            left.current.stands_by(&self.clock, real, &left.now);
            left.over = left.current.next_over();
        }
        of(left)
    }
    // Plays what was pressed since into it, all but the last, which goes on.
    fn settle_left(&self, who: usize, nth: usize, left: &mut Left) {
        if self.rows.len() < left.done {
            left.done = 0;
        }
        let is_other = |row: &Played| row.who != who && !row.triggered;
        let from = self.rows[left.done..].iter().rposition(is_other).map(|at| left.done + at + 1);
        if from.is_some() || left.done == 0 {
            left.standing.is_new();
            left.open = None;
        }
        let own =
            |row: &&Played| (!row.triggered || row.press.cast == Cast::TuneBreak) && row.press.pace != Pace::Summon;
        for row in self.rows[from.unwrap_or(left.done)..].iter().filter(own) {
            let mut stood = false;
            if let Some((last, air)) = left.open.take() {
                let of = self.asks_of(who, last.press);
                left.now.clear();
                left.now.extend_from_slice(of.skills);
                left.now.push(place(air));
                left.standing.plays_on(&self.clock, &of.kept[nth], last.at, row.at - last.at, &left.now);
                let flies = air && row.at - last.at < last.press.lands;
                stood = last.press.end_position.or(if flies { Position::Midair } else { Position::Grounded })
                    == Position::Midair;
            }
            let air = stood || row.press.action.cast_position == Position::Midair;
            left.open = Some((Open { press: row.press, at: row.at }, air));
        }
        left.done = self.rows.len();
    }
    // When the first of two stages was cast, less than so long ago, where the second has not been since.
    fn stage_since(&self, who: usize, (skill, next): (Word, Word), within: i32) -> Option<i32> {
        let late = self.rows.iter().rev().take_while(|row| self.clock.real - row.at < within);
        for row in late.filter(|row| row.who == who && !row.triggered) {
            let marks = self.asks_of(who, row.press).marks;
            if marks & next != 0 {
                return None;
            }
            if marks & skill != 0 {
                return Some(row.at);
            }
        }
        None
    }
    // Whether her presses on an input come by the button there: none where their own fields say, as of a moment to come.
    pub(super) fn reads(&self, who: usize, input: Input, view: View) -> bool {
        let m = &self.members[who];
        if events(input).is_empty() {
            return false;
        }
        let same = |a: Option<P>, b: Option<P>| a.map(address) == b.map(address);
        let is_now = view.position != Position::Any && view.position == m.position && same(view.after, m.last_press);
        is_now && !view.opening && (input != Input::SwapIn || m.last_press.is_some())
    }
    // Whether the button gives this press there, by the first of the game's branches that fits.
    pub(super) fn given(&self, p: P, who: usize, view: View, seen: &Walks) -> Option<bool> {
        self.given_as(self.asks_of(who, p), p, who, view, seen)
    }
    fn given_as(&self, asked: &'static Asked, p: P, who: usize, view: View, seen: &Walks) -> Option<bool> {
        if !asked.is_there {
            return None;
        }
        let gives = match seen.0[0].get() {
            Some(walk) if walk.is_plain && std::ptr::eq(walk.button, asked.button) && !view.paid => {
                walk.gives_plainly(asked)
            }
            _ => self.gives_with(asked, p, who, view, 0, seen),
        }?;
        let gives = gives || asked.waits && !view.paid && self.waits_alone(asked, p, who, view, seen);
        Some(gives && (!asked.has_twin || self.is_own(asked, p, who, view)))
    }
    // Nothing comes of the button but for its cooldown, which is waited out: an answer of its own, as of one without.
    #[cold]
    #[inline(never)]
    fn waits_alone(&self, asked: &'static Asked, p: P, who: usize, view: View, seen: &Walks) -> bool {
        if self.ready(p, who) {
            return false;
        }
        let gives = match seen.of(asked.button, 0) {
            Ok(walk) => walk.gives,
            Err(_) => self.asker(asked, p, who, view, 0).walk().gives,
        };
        gives == 0 && self.gives_with(asked, p, who, View { paid: true, ..view }, 0, seen) == Some(true)
    }
    // By its own fields, it and no other press of the same skill before it.
    fn is_own(&self, asked: &Asked, p: P, who: usize, view: View) -> bool {
        let fits = |p: P| self.conditions(p, who, view) == Verdict::Met;
        fits(p) && !asked.over.iter().any(|&p| fits(p))
    }
    // What a press hangs on that neither the data nor the kit says.
    pub(super) fn unsaid(&self, p: P, who: usize, view: View) -> Option<&'static str> {
        let asked = self.asks_of(who, p);
        let unknown = asked.button.unknown;
        if unknown == 0 || !self.reads(who, p.input, view) {
            return None;
        }
        let seen = Walks::default();
        let gives = |guess| self.gives_with(asked, p, who, view, guess, &seen);
        let is_unsaid = asked.is_there && Some(gives(0)?) != gives(unknown);
        is_unsaid.then(|| self.members[who].resonator.buttons.asks[unknown.trailing_zeros() as usize].name)
    }
    // The first of what its branches ask that neither the data nor the kit says.
    pub(super) fn hangs_on(&self, p: P, who: usize) -> Option<&'static str> {
        let resonator = self.members[who].resonator;
        let unknown = self.asks_of(who, p).button.unknown;
        (unknown != 0).then(|| resonator.buttons.asks[unknown.trailing_zeros() as usize].name)
    }
    // The player has the stick as the press wants it.
    fn gives_with(
        &self,
        asked: &'static Asked,
        p: P,
        who: usize,
        view: View,
        guess: Word,
        seen: &Walks,
    ) -> Option<bool> {
        let plain = self.gives(asked, p, who, view, guess, seen);
        let players = asked.button.players;
        if players == 0 || plain == Some(true) {
            return plain;
        }
        match self.gives(asked, p, who, view, guess | players, seen) {
            Some(false) => plain,
            of => of,
        }
    }
    fn asker(&self, asked: &'static Asked, p: P, who: usize, view: View, guess: Word) -> Asker<'_> {
        let paid = if view.paid { p.cooldown.map(|of| of.key) } else { None };
        let asks = self.members[who].resonator.buttons.asks;
        Asker { f: self, who, asks, button: asked.button, position: view.position, paid, guess, holds: None }
    }
    // With these bits up of those that no giver answers. None where a rule that is off has the say: a branch that gives
    // nothing, or a held button's own press before its hold.
    fn gives(&self, asked: &'static Asked, p: P, who: usize, view: View, guess: Word, seen: &Walks) -> Option<bool> {
        let own;
        let asks = || self.asker(asked, p, who, view, guess).walk();
        let is_paid = view.paid && p.cooldown.is_some();
        let walk = match if is_paid { Err(None) } else { seen.of(asked.button, guess) } {
            Ok(walk) => walk,
            Err(Some(slot)) => slot.get_or_init(asks),
            Err(None) => {
                own = asks();
                &own
            }
        };
        match walk.charge {
            Some(charge) if walk.gives & asked.marks == 0 => {
                Some(Walk::lets_go(charge, asked, &self.asker(asked, p, who, view, guess)))
            }
            _ => walk.says(asked),
        }
    }
    // The first press of an input that its button gives, off cooldown before one that is not.
    pub(super) fn first_given(&self, who: usize, input: Input, view: View, seen: &Walks) -> Option<P> {
        let mut first = None;
        // A button that was seen, and all it could give.
        let mut last: Option<(&Button, Word)> = None;
        // What the presses in a row that no branch names stand on first, seen not to be held.
        let mut down: Option<E> = None;
        for &p in self.members[who].moves.on(input) {
            let asked = self.asks_of(who, p);
            if !asked.is_there
                && let Some(&on) = p.action.holds.first()
                && (down.is_some_and(|of| std::ptr::eq(of, on)) || !self.holds(who, on))
            {
                down = Some(on);
                continue;
            }
            if last.is_none_or(|(button, _)| !std::ptr::eq(button, asked.button)) {
                let walk = seen.of(asked.button, 0).ok().filter(|walk| walk.is_plain);
                last = walk.map(|walk| (walk.button, walk.gives | walk.pressed));
            }
            if asked.is_there
                && !asked.waits
                && let Some((_, gives)) = last
                && gives & asked.marks == 0
            {
                continue;
            }
            let given = self.given_as(asked, p, who, view, seen);
            if given.unwrap_or_else(|| self.verdict_of(p, who, view) == Verdict::Met) {
                if self.ready(p, who) {
                    return Some(p);
                }
                first = first.or(Some(p));
            }
        }
        first
    }
    // How long what a press's button asks of her presses stays as it is, or what any does.
    pub(super) fn turns_in(&self, who: usize, p: Option<P>) -> i32 {
        let m = &self.members[who];
        let real = self.clock.real;
        let of = m.resonator.buttons;
        let every = || {
            self.left.every[who].get().unwrap_or_else(|| {
                let every = button(of, None, 0);
                self.left.every[who].set(Some(every));
                every
            })
        };
        let button = p.map_or_else(every, |p| self.asks_of(who, p).button);
        let (plays, nth, began) = self.stretch_now(who);
        let rest = rest_at(of, plays, nth, button, m.position == Position::Midair);
        let mut at = began.saturating_add(rest.turns);
        for &(skill, next, from, to) in &rest.stages {
            if let Some(cast) = self.stage_since(who, (skill, next), to) {
                at = [cast + from, cast + to].into_iter().filter(|&turn| turn > real).fold(at, i32::min);
            }
        }
        for &nth in &rest.kept {
            at = at.min(self.with_left(who, nth, m.position, |left| self.turns_of(left)));
        }
        if at == i32::MAX { NEVER } else { at - real }
    }
}
// What a hold's own skill has up over its frames, its window open.
fn charging(of: &'static Buttons, skill: u32) -> Vec<Stretch> {
    let own = of.of_skill(skill).unwrap_or(&[]);
    let mut turns: Vec<i32> = own.iter().map(|&(from, ..)| from.max(1)).chain([1]).collect();
    turns.sort_unstable();
    turns.dedup();
    let plain = of.asks.iter().enumerate().filter(|(_, ask)| ask.by.is_empty());
    let plain = plain.fold(0, |all, (nth, _)| all | 1 << nth);
    let window = of.asks.iter().position(|ask| ask.bit == Bit::Window).map_or(0, |nth| 1 << nth);
    let stretch = |from| {
        let on = own.iter().filter(|(a, b, _)| *a <= from && from < *b).fold(0, |all, of| all | of.2);
        Stretch { of: skill, ..Stretch::new(from, on | window, plain | on) }
    };
    turns.into_iter().map(stretch).collect()
}
