use phrololab::engine::height::{FALLING, Flight, Knot, LEVEL, STANDING, Stance};
use phrololab::engine::prelude::*;

const NEVER: i32 = i32::MAX / 4;
fn aloft(height: f64, speed: f64) -> Stance {
    Stance { position: Position::Midair, height, speed }
}
const fn knot(at: i32, height: f64) -> Knot {
    Knot { at, height, speed: None, flies: false }
}

#[test]
fn a_fall_lasts_as_long_as_its_height_and_speed_say() {
    let falls = |height, speed| FALLING.lands(aloft(height, speed), NEVER);
    assert_eq!(falls(240.0, 0.0), 30);
    assert_eq!(falls(240.0, 980.0), 73);
    assert!(falls(120.0, 0.0) < 30);
}
#[test]
fn a_climb_carries_into_what_comes_after_it() {
    const CLIMB: Flight = Flight { fall: &[knot(0, 0.0), knot(10, 100.0)], ..LEVEL };
    const DIVE: Flight = Flight { fall: &[knot(0, 0.0), knot(10, -200.0)], ..LEVEL };
    assert_eq!(CLIMB.lands(aloft(100.0, 0.0), NEVER), NEVER);
    assert_eq!(DIVE.lands(aloft(100.0, 0.0), NEVER), 6);
    assert_eq!(DIVE.lands(aloft(200.0, 0.0), NEVER), 11);
}
#[test]
fn who_flies_into_the_ground_does_not_land() {
    const DIPS: [Knot; 3] =
        [Knot { flies: true, ..knot(0, 0.0) }, Knot { flies: true, ..knot(10, -200.0) }, knot(20, 0.0)];
    const FLIES: Flight = Flight { fall: &DIPS, ..LEVEL };
    assert_eq!(FLIES.lands(aloft(100.0, 0.0), NEVER), NEVER);
}
#[test]
fn a_height_of_its_own_lands_as_the_data_has_it() {
    const BOUND: Flight = Flight { bound: 5, ..FALLING };
    assert_eq!(BOUND.lands(aloft(1000.0, 0.0), 40), 40);
    assert_eq!(LEVEL.lands(STANDING, NEVER), NEVER);
}
