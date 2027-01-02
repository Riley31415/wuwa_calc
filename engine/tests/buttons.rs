use std::cell::RefCell;
use std::collections::BTreeSet;

use phrololab::engine::action::{ACTION, Action, INPUT_PRECISION, TAP};
use phrololab::engine::buttons::{
    Bit, Buff, Buttons, Event, Giver, Gives, Kept, Known, Met, Row, Standing, Step, Word, events, first, skills,
};
use phrololab::engine::clock::Clock;
use phrololab::engine::frames::{M1206, Play, play};
use phrololab::engine::resonator::Resonator;
use phrololab::engine::rotation::{Does, Word as Written};
use phrololab::resonators::LOADOUTS;

const GROUND: Word = 1;
const WINDOW: Word = 2;
const FORTE: Word = 4;
const FORM: Word = 8;

const fn row(need: Word, not: Word, skill: u32) -> Row {
    Row { need, not, gives: Gives::Skill(skill), at: 0 }
}
static STRING: [Row; 4] =
    [row(GROUND | FORTE, FORM, 30), row(GROUND | WINDOW, 0, 2), row(GROUND, 0, 1), row(0, GROUND, 9)];

// The skill given with these bits up, and the bits it had to ask for.
fn pick(known: Word, up: Word) -> (Option<u32>, Vec<usize>) {
    let asked = RefCell::new(Vec::new());
    let mut at = Known::default();
    at.set(known, up);
    let row = first(&STRING, &mut at, |bit| {
        asked.borrow_mut().push(bit);
        up & 1 << bit != 0
    });
    let skill = row.map(|row| match row.gives {
        Gives::Skill(skill) => skill,
        _ => 0,
    });
    (skill, asked.into_inner())
}

#[test]
fn the_first_row_that_fits_is_given() {
    let all = GROUND | WINDOW | FORTE | FORM;
    assert_eq!(pick(all, GROUND).0, Some(1));
    assert_eq!(pick(all, GROUND | WINDOW).0, Some(2));
    assert_eq!(pick(all, GROUND | WINDOW | FORTE).0, Some(30), "Forte stands above the string");
    assert_eq!(pick(all, GROUND | WINDOW | FORTE | FORM).0, Some(2), "but not in the form");
    assert_eq!(pick(all, WINDOW | FORTE).0, Some(9), "none of the ground's in the air");
    assert!(first(&STRING[..1], &mut Known::default(), |_| false).is_none());
}

#[test]
fn a_bit_is_asked_once_and_only_where_a_row_hangs_on_it() {
    let free = GROUND | WINDOW;
    assert_eq!(pick(free, FORTE), (Some(9), vec![]), "the ground alone shuts the row that asks for Forte");
    assert_eq!(pick(free, GROUND), (Some(1), vec![2]), "the form is left where Forte lacks");
    assert_eq!(pick(free, GROUND | FORTE), (Some(30), vec![2, 3]));
    assert_eq!(pick(0, GROUND), (Some(1), vec![0, 2, 1]), "none twice");
}

const FLIP: Play =
    Play { key: "12 AM_Flip midair 6", anim_priority: &[(51, 3)], ..play(M1206, "1206020 AM_SwAttack02_F") };
static ONCE: [Play; 1] = [FLIP];
static ALONE: [Play; 1] = [FLIP.alone()];

const fn step(at: i32, buff: usize, adds: bool) -> Step {
    Step { at, buff, adds, when: &[] }
}
const BUFF: Buff = Buff {
    born: false,
    lasts: i32::MAX,
    most: 2,
    adds: [1, 1],
    empties: false,
    bars: &[],
    needs: &[],
    works: &[],
    ends: &[],
    over: &[],
    cut: &[],
    spills: &[],
    with: &[],
    clears: &[],
    refuses: &[],
};
static WHOLE: Action = Action { plays: &ONCE, ..ACTION };
static PART: Action = Action { plays: &ALONE, ..ACTION };
fn count(of: &Standing) -> i32 {
    of.count(1, &[], |_| 0.0)
}
#[test]
fn a_kept_tag_adds_up_until_a_play_takes_it() {
    static ADDS: Kept = Kept { buffs: &[BUFF], steps: &[("12 AM_Flip", &[step(54, 0, true)])] };
    static TAKES: Kept =
        Kept { buffs: &[Buff { born: true, ..BUFF }], steps: &[("12 AM_Flip midair", &[step(54, 0, false)])] };
    let after = |of: &'static Kept, times: i32, p, by: i32| {
        let mut standing = Standing::new(of);
        (0..times).for_each(|nth| standing.plays(&Clock::default(), p, nth * 100, by, &[]));
        count(&standing)
    };
    let (whole, part) = (WHOLE.press(), PART.press());
    assert_eq!([53, 54].map(|by| after(&ADDS, 1, whole, by)), [0, 1]);
    assert_eq!([2, 3].map(|by| after(&ADDS, 1, part, by)), [0, 1], "a part of the skill has its own frames");
    assert_eq!(after(&ADDS, 3, whole, 60), 2, "no more than it holds");
    assert_eq!(after(&TAKES, 1, whole, 60), 0);
}
#[test]
fn a_tag_comes_from_a_buff_that_runs_out_and_ends_by_what_plays() {
    static LINKED: Kept = Kept {
        buffs: &[
            Buff { lasts: 30, ends: &[&[Met { is: false, skills: &[12], buffs: &[] }]], ..BUFF },
            Buff { lasts: 6, over: &[0], ..BUFF },
        ],
        steps: &[("12 AM_Flip", &[step(54, 1, true)])],
    };
    let by = |frame: i32| {
        let mut standing = Standing::new(&LINKED);
        standing.plays(&Clock::default(), WHOLE.press(), 100, frame, &[12]);
        standing
    };
    assert_eq!([59, 60, 89, 90].map(|frame| count(&by(frame))), [0, 1, 1, 0]);
    let mut other = by(60);
    other.stands_by(&Clock::default(), 160, &[13]);
    assert_eq!(count(&other), 0, "another skill ends it");
}

fn resonators() -> Vec<&'static Resonator> {
    let mut all: Vec<&Resonator> = LOADOUTS.iter().map(|of| of.resonator).collect();
    all.dedup_by_key(|r| r.id);
    all
}
fn rows(of: &Buttons) -> impl Iterator<Item = (Event, &'static Row)> {
    of.lists.iter().flat_map(|(event, rows)| rows.iter().map(move |row| (*event, row)))
}

#[test]
fn every_table_holds_together() {
    for r in resonators() {
        let of = r.buttons;
        let all = if of.asks.len() < 64 { (1 << of.asks.len()) - 1 } else { Word::MAX };
        assert_eq!([0, 1, 2].map(|n| of.asks[n].bit), [Bit::Ground, Bit::Window, Bit::Over], "{}", r.name);
        for (event, row) in rows(of) {
            assert_eq!(row.need & row.not, 0, "{} {event:?} {} is never met", r.name, row.at);
            assert_eq!((row.need | row.not) & !all, 0, "{} {event:?} {}", r.name, row.at);
        }
        for &(key, spans) in of.plays {
            for &(from, to, bits) in spans {
                assert!(
                    (from < to || bits & 2 != 0) && bits & !all == 0,
                    "{} {key}: {from} to {to}, {bits:#x}",
                    r.name
                );
            }
        }
        for ask in of.asks.iter().skip(3) {
            let kept = ask.by.iter().filter_map(|by| if let Giver::Kept(nth, ..) = by { Some(*nth) } else { None });
            kept.for_each(|nth| assert!(nth < of.kept.len(), "{} {}", r.name, ask.name));
        }
    }
}

// One with a longer tap than a hold's or a release's split would play another press than the one written.
#[test]
fn a_tap_is_shorter_than_every_split_of_a_button() {
    assert_eq!(TAP * 2, INPUT_PRECISION);
    let tap = TAP * 1000 / 60;
    for r in resonators() {
        let splits = r.buttons.asks.iter().filter_map(|ask| if let Bit::Held(n) = ask.bit { Some(n) } else { None });
        // At none the hold is asked at once, however long the button is down.
        for split in splits.chain(r.buttons.holds_after).filter(|n| *n > 0) {
            assert!(split > tap, "{}: {split} ms", r.name);
        }
    }
}

// Nothing can say in a fight whether such a press is there: it is refused here, and not left to a fight.
#[test]
fn no_written_press_hangs_on_a_condition_the_export_could_not_read() {
    let mut hangs: BTreeSet<String> = BTreeSet::new();
    for of in LOADOUTS {
        let buttons = of.resonator.buttons;
        let unread = |bits: Word| {
            let mut asks = buttons.asks.iter().enumerate().filter(move |(nth, _)| bits & 1 << nth != 0);
            asks.find(|(_, ask)| ask.name.starts_with("unread")).map(|(_, ask)| ask.name)
        };
        let words = (0..=6).flat_map(|sequence| (of.rotations)(sequence)).flatten();
        let steps = words.flat_map(|word| if let Written::Steps(steps) = word { steps } else { Vec::new() });
        for p in steps.filter_map(|step| if let Does::Press(a) = step.does { Some(a.press()) } else { None }) {
            let wanted = skills(p);
            let gives = |row: &&Row| matches!(row.gives, Gives::Skill(skill) if wanted.contains(&skill));
            let mut ways = events(p.input).iter().flat_map(|event| buttons.on(*event)).filter(gives).peekable();
            if ways.peek().is_some()
                && let Some(why) = ways.map(|row| unread(row.need | row.not)).collect::<Option<Vec<_>>>()
            {
                hangs.insert(format!("{} {}: {}", of.resonator.name, p.name, why[0]));
            }
        }
    }
    assert!(hangs.is_empty(), "{hangs:#?}");
}
