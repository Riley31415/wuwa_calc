use phrololab::engine::frames::{M1108, M1509, M1608, Play, play};
use phrololab::engine::height::{Build, FALLING, Flight, Knot, LEVEL, STANDING, Stance, at};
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
fn a_play_cut_short_leaves_her_as_high_as_it_had_her() {
    const CLIMBS: [Knot; 3] = [knot(0, 0.0), knot(20, 100.0), Knot { speed: Some(-3000.0), ..knot(30, 90.0) }];
    const LEAPS: Flight = Flight { fall: &CLIMBS, ..LEVEL };
    let cut = LEAPS.until(25);
    assert!(LEAPS.lands(aloft(100.0, 0.0), NEVER) < 40);
    assert_eq!(cut.lands(aloft(100.0, 0.0), NEVER), NEVER);
    assert_eq!(at(cut.fall, 0.0, 200), (95.0, 0.0));
}
#[test]
fn a_height_of_its_own_lands_as_the_data_has_it() {
    const BOUND: Flight = Flight { bound: 5, ..FALLING };
    assert_eq!(BOUND.lands(aloft(1000.0, 0.0), 40), 40);
    assert_eq!(LEVEL.lands(STANDING, NEVER), NEVER);
}
#[test]
fn who_comes_in_beside_one_in_the_air_falls_from_below_them() {
    let (tall, short) = (Build { half: 80.0, step: 50.0 }, Build { half: 70.0, step: 40.0 });
    assert_eq!(aloft(400.0, 900.0).beside(tall, short), aloft(310.0, 0.0));
    assert_eq!(aloft(60.0, 0.0).beside(tall, short), aloft(22.85, 0.0));
    assert_eq!(STANDING.beside(tall, short), STANDING);
}
#[test]
fn she_goes_over_to_another_play_as_she_lands_while_it_is_let() {
    const LAND: Play = play(M1108, "1108107 AM_AttackBurst06Pro_Air_End");
    const DOWN: Play = play(M1509, "1509045 AM_AttackL05_Start");
    static EARLY: Action = Action { plays: &[DOWN, LAND.on_landing(0, NEVER)], ..ACTION };
    static LATE: Action = Action { plays: &[DOWN, LAND.on_landing(140, 150)], ..ACTION };
    let data = DOWN.lands.unwrap();
    assert_eq!(EARLY.press().end_skill, data + LAND.end_skill);
    assert_eq!(EARLY.press().touching(data - 9).end_skill, data - 9 + LAND.end_skill);
    assert_eq!(LATE.press().end_skill, 140 + LAND.end_skill);
    assert_eq!(LATE.press().touching(151).end_skill, DOWN.end_skill);
}
#[test]
fn a_skill_tagged_so_grounds_who_comes_in_beside_it() {
    assert!(play(M1608, "1608301 AM_Burst01").grounds_arriver);
    assert!(!play(M1608, "1608001 AM_Attack01").grounds_arriver);
}
#[test]
fn who_leaves_within_a_step_of_the_ground_walks_again() {
    let (tall, short) = (Build { half: 80.0, step: 50.0 }, Build { half: 70.0, step: 40.0 });
    assert_eq!(aloft(50.0, 900.0).beside(tall, short), STANDING);
    assert_ne!(aloft(50.0, 900.0).beside(short, tall), STANDING);
}
#[test]
fn who_takes_the_place_of_one_in_the_air_has_her_middle_where_theirs_was() {
    let (tall, short) = (Build { half: 80.0, step: 50.0 }, Build { half: 70.0, step: 40.0 });
    assert_eq!(aloft(20.0, 900.0).handed(short, tall), aloft(10.0, 900.0));
    assert_eq!(aloft(20.0, -1700.0).handed(tall, tall), aloft(20.0, -1000.0));
}
