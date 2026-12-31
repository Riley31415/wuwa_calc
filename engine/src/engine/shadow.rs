use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt::Write;
use std::sync::{Arc, Mutex};

use super::action::{NEVER, Need, P, Pace, StackNeed, TAP};
use super::buttons::{
    Bit, Event, Giver, Gives, IN_AIR, Kept, Known, ON_GROUND, Row, Span, Standing, Word, events, first, skills,
};
use super::fight::Fight;
use super::stats::{Cast, Input, Position};
use super::valid::{Verdict, View};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Key {
    who: usize,
    press: usize,
    // It was cast, or only asked for.
    cast: bool,
    // The engine lets it out, and the table does not, or the other way about.
    engine: bool,
    gives: (u32, i32, u16),
    why: Why,
}
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Why {
    // The row's press is on cooldown: the pick of the engine leaves those out.
    Cooldown,
    // The button's press gives it before the hold is asked.
    PressFirst,
    // No play of the data's: a press of the kit's own.
    NoSkill,
    // No branch of this input names its skill.
    NoRow,
    // A bit of the first row that names it is not as it asks.
    Bit(usize),
    // That row fits, behind another.
    Above,
    // What the engine asks of it and the table does not.
    After,
    Position,
    Holds,
    Lacks,
    Needs,
    Stacks,
    Over(usize),
}
#[derive(Default)]
struct Counts {
    asked: u64,
    shut: u64,
    ahead: u64,
    agreed: [u64; 2],
    // Where the answer hangs on what nobody says, by the resonator, the bit and the press.
    unknown: HashMap<(usize, usize, usize, bool), u64>,
    differs: HashMap<Key, (u64, String)>,
}
static ALL: Mutex<Vec<Arc<Mutex<Counts>>>> = Mutex::new(Vec::new());
thread_local! {
    static OWN: Arc<Mutex<Counts>> = {
        let own = Arc::new(Mutex::new(Counts::default()));
        ALL.lock().unwrap().push(own.clone());
        own
    };
    static SPANS: RefCell<HashMap<(usize, usize), Arc<Vec<Span>>>> = RefCell::default();
    static SKILLS: RefCell<HashMap<usize, Arc<Vec<u32>>>> = RefCell::default();
}
fn address<T>(of: &T) -> usize {
    std::ptr::from_ref(of) as usize
}
fn skills_of(p: P) -> Arc<Vec<u32>> {
    SKILLS.with(|of| of.borrow_mut().entry(address(p)).or_insert_with(|| Arc::new(skills(p))).clone())
}

// What a table gives there, and the bits it went by.
struct Found {
    row: Option<&'static Row>,
    event: Event,
    known: Known,
    unknown: Word,
}

impl Fight {
    fn spans_of(&self, who: usize, p: P) -> Arc<Vec<Span>> {
        let buttons = self.members[who].resonator.buttons;
        let made = || Arc::new(buttons.spans(p));
        SPANS.with(|of| of.borrow_mut().entry((address(buttons), address(p))).or_insert_with(made).clone())
    }
    // The press playing, if any, and which of its frames this is.
    fn plays_now(&self, who: usize) -> Option<(P, i32)> {
        let m = &self.members[who];
        m.last_press?;
        // A summon plays beside the skill it is cast in.
        // Nor is a Tune Break the engine puts in noted as what she plays.
        let is_break = |row: &&super::fight::Played| row.who == who && row.press.cast == Cast::TuneBreak;
        if let Some(row) = self.rows[m.playing? + 1..].iter().rev().find(is_break) {
            return Some((row.press, self.clock.real - row.at));
        }
        let own = |row: &&super::fight::Played| row.who == who && !row.triggered && row.press.pace != Pace::Summon;
        let playing = &self.rows[..=m.playing?];
        let row = playing.iter().rev().take_while(|row| row.triggered || row.who == who).find(own)?;
        Some((row.press, self.clock.real - row.at))
    }
    // How many of a tag its presses since it came in have left.
    fn left_behind(&self, who: usize, of: &'static Kept, stands: Position) -> i32 {
        let of_visit = self.rows.iter().rev().filter(|row| !row.triggered).take_while(|row| row.who == who);
        let mut rows: Vec<_> = of_visit.filter(|row| row.press.pace != Pace::Summon).collect();
        rows.reverse();
        let mut standing = Standing::new(of);
        let mut air = false;
        let place = |air: bool| if air { IN_AIR } else { ON_GROUND };
        let mut now = Vec::new();
        for (nth, row) in rows.iter().enumerate() {
            let p = row.press;
            air |= p.action.cast_position == Position::Midair;
            now = skills_of(p).to_vec();
            now.push(place(air));
            let until = rows.get(nth + 1).map_or(self.clock.real, |next| next.at);
            standing.plays(p, row.at, until - row.at, &now);
            air = p.end_position.or(if air { Position::Midair } else { Position::Grounded }) == Position::Midair;
            if p.end_skill > 0 && until - row.at >= p.end_skill {
                now.clear();
            }
        }
        now.retain(|of| ![ON_GROUND, IN_AIR].contains(of));
        now.push(place(stands == Position::Midair));
        standing.stands_by(self.clock.real, &now);
        standing.count(&now, |bar| self.bar(who, bar))
    }
    fn found(&self, who: usize, input: Input, view: View, held: i32, guess: Word, casts: Option<usize>) -> Vec<Found> {
        let buttons = self.members[who].resonator.buttons;
        let millis = |frames: i32| frames * 1000 / 60;
        let mut out: Vec<Found> = Vec::new();
        let now = self.plays_now(who).filter(|_| !view.opening);
        let spans = now.map(|(p, _)| self.spans_of(who, p));
        let put_up = |event: Event, spans: &[Span], frame: i32, window: bool, over: bool, held: i32| {
            let mut at = Known::default();
            let mut played: Word = 0;
            let (mut opened, mut shut) = (false, false);
            for &(from, to, bits) in spans {
                if bits & 2 != 0 {
                    opened |= from > 0 && frame >= from;
                    shut |= frame >= to;
                }
                if (from..to).contains(&frame) {
                    played |= bits;
                }
            }
            let mut fixed: Word = 0;
            let mut up: Word = 0;
            for (nth, ask) in buttons.asks.iter().enumerate() {
                let is = match ask.bit {
                    Bit::Ground => view.position != Position::Midair,
                    Bit::Window => (window || opened) && !shut,
                    Bit::Over => over,
                    Bit::Held(n) => millis(held) >= n,
                    Bit::Up if ask.by.is_empty() || played & 1 << nth != 0 => played & 1 << nth != 0,
                    Bit::Up => continue,
                };
                fixed |= 1 << nth;
                up |= Word::from(is) << nth;
            }
            at.set(fixed, up);
            let mut unknown = 0;
            let row = first(buttons.on(event), &mut at, |nth| {
                let by = buttons.asks[nth].by;
                // What another giver says does not hold where one of them is not known.
                if by.iter().any(|giver| matches!(giver, Giver::Unknown(_))) {
                    unknown |= 1 << nth;
                    return guess & 1 << nth != 0;
                }
                by.iter().any(|giver| match *giver {
                    Giver::Held(effect, n) => self.stacks_meet(who, StackNeed::Least(effect, n)),
                    Giver::Bar(bar, n) => self.bar(who, bar) >= n,
                    Giver::Stage(skill, next, from, to) => self.stage_opens(who, (skill, next), from, to),
                    Giver::Kept(nth, n) => self.left_behind(who, &buttons.kept[nth], view.position) >= n,
                    // The press cast has already paid for itself.
                    Giver::Spent(action) => {
                        let key = action.press().cooldown.map(|of| of.key);
                        (casts.is_none() || key != casts) && !self.ready(action.press(), who)
                    }
                    Giver::Player | Giver::Unknown(_) => guess & 1 << nth != 0,
                })
            });
            Found { row, event, known: at, unknown }
        };
        let (window, over) =
            now.map_or((false, true), |(p, f)| (f >= p.chain_frame && f < NEVER, p.end_skill == 0 || f >= p.end_skill));
        let frame = now.map_or(0, |(_, f)| f);
        let none = Arc::default();
        let spans = spans.as_ref().unwrap_or(&none);
        for &event in events(input) {
            let found = put_up(event, spans, frame, window, over, held);
            let gives = found.row.map(|row| row.gives);
            out.push(found);
            match gives {
                // The button is let go of while the hold's own skill plays, at any frame of it.
                Some(Gives::Skill(skill)) if matches!(event, Event::BasicHold | Event::SkillHold) => {
                    let own = buttons.of_skill(skill).unwrap_or(&[]);
                    let mut frames: Vec<i32> =
                        own.iter().flat_map(|&(from, to, _)| [from.max(1), to.min(9999) - 1]).collect();
                    frames.push(1);
                    frames.sort_unstable();
                    frames.dedup();
                    for frame in frames.into_iter().filter(|frame| (1..600).contains(frame)) {
                        out.push(put_up(events(input)[1], own, frame, true, false, held + frame));
                    }
                    break;
                }
                None | Some(Gives::Nothing) => (),
                Some(_) => break,
            }
        }
        out
    }
    fn stage_opens(&self, who: usize, (skill, next): (u32, u32), from: i32, to: i32) -> bool {
        for row in self.rows.iter().rev().filter(|row| row.who == who && !row.triggered) {
            let of = skills_of(row.press);
            if of.contains(&next) {
                return false;
            }
            if of.contains(&skill) {
                return (from..to).contains(&(self.clock.real - row.at));
            }
        }
        false
    }
    pub(super) fn shadow_ask(&self, p: P, who: usize, view: View, met: bool) {
        if !view.opening {
            self.shadow(p, who, view, met, false);
        }
    }
    pub(super) fn shadow_cast(&self, p: P, who: usize, view: View) {
        // One it refuses stops the fight.
        if self.verdict_of(p, who, view) == Verdict::Met {
            self.shadow(p, who, view, true, true);
        }
    }
    fn shadow(&self, p: P, who: usize, view: View, met: bool, cast: bool) {
        // What the game casts on the arrival, for the press written there.
        let p = if view.opening { self.swap_in(who, view.position).unwrap_or(p) } else { p };
        let input = if view.opening { Input::SwapIn } else { p.input };
        if events(input).is_empty() {
            return;
        }
        OWN.with(|own| {
            let own = &mut *own.lock().unwrap();
            own.asked += 1;
            let m = &self.members[who];
            let same = |a: Option<P>, b: Option<P>| a.map(address) == b.map(address);
            // Of a moment to come: the table goes by what plays now.
            if !view.opening
                && (view.position == Position::Any || !same(view.after, m.last_press) || view.position != m.position)
            {
                own.ahead += 1;
                return;
            }
            let now = self.plays_now(who).filter(|_| !view.opening);
            if !cast && now.is_some_and(|(x, f)| !x.opens_to(p, f)) {
                own.shut += 1;
                return;
            }
            let held = match input {
                Input::BasicHold | Input::SkillHold | Input::LiberationHold => p.hold,
                _ => TAP,
            };
            let casts = p.cooldown.filter(|_| cast).map(|of| of.key);
            let wanted = skills_of(p);
            let gives = |of: &Found| {
                of.row.is_some_and(|row| match row.gives {
                    Gives::Skill(skill) => wanted.contains(&skill),
                    Gives::Command => input == Input::Jump && wanted.is_empty(),
                    _ => false,
                })
            };
            // What letting go of a hold gives counts for the press it is, not against it.
            let any = |of: &[Found]| {
                let first = of.iter().find(|of| of.row.is_some_and(|row| row.gives != Gives::Nothing));
                if met { of.iter().any(&gives) } else { first.is_some_and(&gives) }
            };
            let mut tried = self.found(who, input, view, held, 0, casts);
            if any(&tried) != met {
                let rows = events(input).iter().flat_map(|&event| m.resonator.buttons.on(event));
                let names = rows.filter(|row| matches!(row.gives, Gives::Skill(skill) if wanted.contains(&skill)));
                let guesses = std::iter::once(Word::MAX).chain(names.map(|row| row.need));
                let mut others = guesses.map(|guess| self.found(who, input, view, held, guess, casts));
                tried = others.find(|other| any(other) == met).unwrap_or(tried);
            }
            let Some(last) = tried.last() else { return };
            let buttons = m.resonator.buttons;
            let mut unknown = tried.iter().fold(0, |all, of| all | of.unknown);
            while unknown != 0 {
                let nth = unknown.trailing_zeros() as usize;
                unknown &= unknown - 1;
                *own.unknown.entry((address(m.resonator), nth, address(p), cast)).or_default() += 1;
            }
            // One skill can be several presses of a kit, by the stand or a node: one of them open is the skill open.
            let is_by_another = || {
                let same_skill = |r: &&P| skills_of(r).iter().any(|skill| wanted.contains(skill));
                let mut others = m.moves.on(p.input).iter().filter(same_skill);
                others.any(|r| self.verdict_of(r, who, view) == Verdict::Met)
            };
            if any(&tried) == met || !met && is_by_another() {
                own.agreed[usize::from(cast)] += 1;
                return;
            }
            let given = last.row.map(|row| match row.gives {
                Gives::Skill(skill) => skill,
                Gives::Nothing => 0,
                Gives::Command => 1,
                Gives::Unread => 2,
            });
            let place = last.row.map_or(u16::MAX, |row| row.at);
            let on = m.moves.on(p.input);
            let press_first = || match input {
                Input::BasicHold => any(&self.found(who, Input::Basic, view, TAP, 0, casts)),
                Input::SkillHold => any(&self.found(who, Input::Skill, view, TAP, 0, casts)),
                Input::LiberationHold => any(&self.found(who, Input::Liberation, view, TAP, 0, casts)),
                _ => false,
            };
            let why = if wanted.is_empty() {
                Why::NoSkill
            } else if met && press_first() {
                Why::PressFirst
            } else if met {
                let is_spent = |r: &&P| {
                    given.is_some_and(|skill| skill > 9 && skills_of(r).contains(&skill)) && !self.ready(r, who)
                };
                let named = tried.iter().find_map(|of| {
                    let rows = buttons.on(of.event).iter();
                    let mut rows = rows.filter(|row| matches!(row.gives, Gives::Skill(s) if wanted.contains(&s)));
                    rows.next().map(|row| (row, of))
                });
                if on.iter().any(|r| is_spent(&r)) {
                    Why::Cooldown
                } else if let Some((row, of)) = named {
                    let missing = row.need & of.known.known & !of.known.word | row.not & of.known.word;
                    if missing == 0 { Why::Above } else { Why::Bit(missing.trailing_zeros() as usize) }
                } else {
                    Why::NoRow
                }
            } else {
                let a = p.action;
                let after = a.after.is_empty() && p.after_casts.is_empty() || Fight::follows(view.after, p);
                if !after {
                    Why::After
                } else if a.cast_position != Position::Any && a.cast_position != view.position {
                    Why::Position
                } else if !a.holds.iter().all(|g| self.holds(who, g)) {
                    Why::Holds
                } else if a.lacks.iter().any(|g| self.holds(who, g)) {
                    Why::Lacks
                } else if !p.needs.iter().all(|&need: &Need| need.is_met(self.bar(who, need.bar()))) {
                    Why::Needs
                } else if !a.stacks.iter().all(|&of| self.stacks_meet(who, of)) {
                    Why::Stacks
                } else {
                    let above = on.iter().take_while(|r| r.input_priority > p.input_priority);
                    let by =
                        above.copied().find(|r| self.conditions(r, who, view) == Verdict::Met && self.ready(r, who));
                    Why::Over(by.map_or(0, address))
                }
            };
            let gives = (last.event as u32, given.map_or(-1, |of| of as i32), place);
            let key = Key { who: address(m.resonator), press: address(p), cast, engine: met, gives, why };
            let of = own.differs.entry(key).or_insert_with(|| {
                let team: Vec<&str> = self.members.iter().map(|m| m.resonator.name).collect();
                let before = now.map_or("nothing".into(), |(x, f)| {
                    format!("{} ({}) at {f}", x.name, skills_of(x).first().unwrap_or(&0))
                });
                let stands = match why {
                    Why::Bit(nth) => now.map_or(String::new(), |(x, _)| {
                        let spans = self.spans_of(who, x);
                        let of = spans.iter().filter(|span| span.2 & 1 << nth != 0);
                        of.map(|(from, to, _)| format!(" [{from}, {to}]")).collect()
                    }),
                    _ => String::new(),
                };
                let up: Vec<&str> = (0..buttons.asks.len())
                    .filter(|nth| last.known.word & 1 << nth != 0)
                    .map(|nth| buttons.asks[nth].name)
                    .collect();
                (
                    0,
                    format!(
                        "{} at {}, {:?}, after {before}, chained to {}; stands{stands}; up: {}",
                        team.join("/"),
                        self.clock.real,
                        view.position,
                        view.after.map_or("nothing", |p| &p.name),
                        up.join(", ")
                    ),
                )
            });
            of.0 += 1;
        });
    }
}

// Where the counts of every thread go: the file `SHADOW` names.
pub fn write() {
    let Ok(to) = std::env::var("SHADOW") else { return };
    let mut all = Counts::default();
    for of in ALL.lock().unwrap().iter() {
        let of = std::mem::take(&mut *of.lock().unwrap());
        all.asked += of.asked;
        all.shut += of.shut;
        all.ahead += of.ahead;
        (0..2).for_each(|n| all.agreed[n] += of.agreed[n]);
        of.unknown.into_iter().for_each(|(key, n)| *all.unknown.entry(key).or_default() += n);
        for (key, (n, example)) in of.differs {
            all.differs.entry(key).or_insert((0, example)).0 += n;
        }
    }
    let resonator = |at: usize| unsafe { &*(at as *const super::resonator::Resonator) };
    let press = |at: usize| unsafe { &*(at as *const super::action::Press) };
    let mut out = format!("asked\t{}\nshut\t{}\nahead\t{}\n", all.asked, all.shut, all.ahead);
    writeln!(out, "agreed asks\t{}\nagreed casts\t{}", all.agreed[0], all.agreed[1]).unwrap();
    for ((who, nth, p, cast), n) in all.unknown {
        let who = resonator(who);
        writeln!(
            out,
            "U\t{}\t{}\t{}\t{:?}\t{cast}\t{n}",
            who.name,
            who.buttons.asks[nth].name,
            press(p).name,
            press(p).input
        )
        .unwrap();
    }
    for (key, (n, example)) in all.differs {
        let (who, p) = (resonator(key.who), press(key.press));
        let why = match key.why {
            Why::Bit(nth) => format!("bit {}", who.buttons.asks[nth].name),
            Why::Over(at) if at != 0 => format!("over {}", press(at).name),
            why => format!("{why:?}"),
        };
        let skill = skills(p).first().copied().unwrap_or(0);
        let (event, given, row) = key.gives;
        let side = if key.engine { "engine" } else { "table" };
        let form = p.action.root() as *const _ != p.action as *const _;
        let kind = if key.cast { "cast" } else { "ask" };
        writeln!(
            out,
            "D\t{n}\t{kind}\t{side}\t{}\t{:?}\t{}{}\t{skill}\t{event}:{row}\t{given}\t{why}\t{example}",
            who.name,
            p.input,
            p.name,
            if form { "*" } else { "" },
        )
        .unwrap();
    }
    std::fs::write(to, out).unwrap();
}
