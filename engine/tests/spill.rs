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
