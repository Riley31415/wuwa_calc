use phrololab::engine::fight::Member;
use phrololab::engine::mechanics::{FLARE, FRAZZLE, RAGE, SHIMMER};
use phrololab::engine::prelude::*;
use phrololab::resonators::LOADOUTS;

fn fight() -> Fight {
    let of = LOADOUTS[0].resonator;
    let moves: &'static Moves = Box::leak(Box::new(Moves::new(of, LOADOUTS[0].sets[0].mainslot)));
    let mut f = Fight::new((0..3).map(|_| Member::new(of, moves, Vec::new())).collect(), 0, Fight::default());
    f.set_field(Some(0));
    f
}

#[test]
fn flare_past_its_cap_is_rage_where_flare_is_up_already() {
    let mut f = fight();
    f.apply_on(f.enemy(), &FLARE, 12);
    assert_eq!([&FLARE, &RAGE].map(|of| f.enemy_stacks(of)), [10, 0]);
    f.apply_on(f.enemy(), &FLARE, 2);
    assert_eq!([&FLARE, &RAGE].map(|of| f.enemy_stacks(of)), [10, 2]);
}
#[test]
fn flare_past_a_raised_cap_that_ends_is_rage() {
    let mut f = fight();
    f.raise_max(&FLARE, 3);
    f.apply_on(f.enemy(), &FLARE, 13);
    assert_eq!([&FLARE, &RAGE].map(|of| f.enemy_stacks(of)), [13, 0]);
    f.drop_max(&FLARE);
    assert_eq!([&FLARE, &RAGE].map(|of| f.enemy_stacks(of)), [10, 3]);
    f.drop_max(&FLARE);
    assert_eq!([&FLARE, &RAGE].map(|of| f.enemy_stacks(of)), [10, 3]);
}
#[test]
fn shimmer_keeps_all_of_frazzle_but_its_last() {
    let left = |stacks| {
        let mut f = fight();
        f.apply_on(f.enemy(), &FRAZZLE, stacks);
        f.apply_on(f.enemy(), &SHIMMER, 1);
        f.run_ticks(0, 180, 0, 0);
        f.enemy_stacks(&FRAZZLE)
    };
    assert_eq!([1, 2].map(left), [0, 2]);
}

static AFTER: Effect = Effect { max_stacks: 9, ..BUFF };
static STAYS_FULL: Effect = Effect { max_stacks: 2, at_full: &[Change { gives: &[own(&AFTER)], ..CHANGE }], ..BUFF };
static EMPTIED: Effect = Effect {
    max_stacks: 2,
    at_full: &[Change { takes: &[own(&EMPTIED)], gives: &[own(&AFTER)], ..CHANGE }],
    sleeps: sleeps(&[ON_FIELD]),
    ..BUFF
};

#[test]
fn a_full_one_given_again_does_what_it_does_once() {
    let mut f = fight();
    f.apply(&STAYS_FULL, 5);
    assert_eq!([f.stacks_of(&STAYS_FULL), f.stacks_of(&AFTER)], [2, 0]);
    f.apply(&STAYS_FULL, 5);
    f.apply(&STAYS_FULL, 1);
    assert_eq!([f.stacks_of(&STAYS_FULL), f.stacks_of(&AFTER)], [2, 2]);
}
#[test]
fn it_is_its_holders_and_asks_nothing_of_whether_it_is_awake() {
    let mut f = fight();
    let given = |f: &mut Fight| {
        f.apply_on(1, &EMPTIED, 1);
        [f.stacks_on(1, &EMPTIED), f.stacks_on(1, &AFTER), f.stacks_on(0, &AFTER)]
    };
    assert_eq!([(); 4].map(|()| given(&mut f)), [[1, 0, 0], [2, 0, 0], [0, 1, 0], [1, 1, 0]]);
}

static LAPSED: Effect = Effect { max_stacks: 9, duration: Duration::Frames(60), ..BUFF };
static LOST: Effect = Effect { max_stacks: 9, ..BUFF };
static BRIEF: Effect = Effect {
    max_stacks: 3,
    duration: Duration::Frames(60),
    at_lapse: &[Change { gives: &[own(&LAPSED)], ..CHANGE }],
    at_loss: &[Change { gives: &[own(&LOST)], ..CHANGE }],
    ..BUFF
};

#[test]
fn what_runs_out_and_what_is_lost_each_do_their_own_once() {
    let mut f = fight();
    let held = |f: &Fight| [&BRIEF, &LAPSED, &LOST].map(|of| f.stacks_on(1, of));
    f.apply_on(1, &BRIEF, 3);
    f.remove_on(1, &BRIEF, 1);
    assert_eq!(held(&f), [2, 0, 0]);
    f.remove_on(1, &BRIEF, 5);
    f.revoke_on(1, &BRIEF);
    assert_eq!(held(&f), [0, 0, 1]);
    f.apply_on(1, &BRIEF, 3);
    // What it gives counts from its own end, not from where the clock was looked at.
    f.run_ticks(0, 90, 0, 0);
    f.run_ticks(90, 119, 0, 90);
    assert_eq!(held(&f), [0, 1, 1]);
    f.run_ticks(119, 122, 0, 119);
    f.run_ticks(122, 125, 0, 122);
    assert_eq!(held(&f), [0, 0, 1]);
}

#[test]
fn one_of_each_goes_from_one_of_them_alone() {
    let mut f = fight();
    f.change(const { &[Change { gives: &[each(&AFTER)], ..CHANGE }] });
    f.revoke_on(1, &AFTER);
    assert_eq!([0, 1, 2].map(|on| f.stacks_on(on, &AFTER)), [1, 0, 1]);
}
#[test]
fn a_glide_is_from_over_its_height_or_by_what_stands_in_for_it() {
    let mut f = fight();
    let glides = |f: &Fight, position, height| {
        f.valid(GLIDE.press(), 0, View { position, height: Some(height), ..View::default() })
    };
    assert!(glides(&f, Position::Midair, 251));
    assert!(!glides(&f, Position::Midair, 250) && !glides(&f, Position::Grounded, 251));
    f.apply(&CAN_GLIDE, 1);
    assert!(glides(&f, Position::Midair, 10));
}
