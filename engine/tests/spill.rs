use phrololab::engine::fight::Member;
use phrololab::engine::mechanics::{FLARE, RAGE};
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
