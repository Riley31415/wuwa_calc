use std::collections::HashSet;
use std::fs;
use std::path::Path;

use phrololab::engine::height::{LEVEL, Moving, STANDING, Stance};
use phrololab::engine::prelude::*;
use phrololab::resonators::LOADOUTS;
use phrololab::resonators::teams::TEAMS;
use phrololab::solve::filters::Filters;
use phrololab::solve::search::Search;
use serde_json::Value;

#[test]
fn every_loadout_has_its_own_id() {
    let ids: HashSet<u32> = LOADOUTS.iter().map(|l| l.id).collect();
    assert_eq!(ids.len(), LOADOUTS.len());
}

#[test]
fn every_press_has_what_the_data_lacks_from_its_kit() {
    LOADOUTS.iter().flat_map(|l| l.resonator.actions).for_each(|a| _ = a.press());
}
#[test]
fn a_press_is_what_the_data_has() {
    static BARE: Action = Action { plays: &[play(M1607, "1607013 AM_Sp_Attack03")], ..ACTION };
    let p = BARE.press();
    assert_eq!((p.cast, p.input, p.cast_priority), (Cast::Basic, Input::Basic, 2));
    let last = p.shots.last().unwrap();
    assert_eq!((last.word, last.scaling), (Tag::word(HAVOC, BASIC, ANY), Scaling::Atk));
}

#[test]
fn every_listed_team_has_rotations_that_go_together() {
    for team in TEAMS.iter() {
        let names: Vec<&str> = team.members.iter().map(|m| m.of.resonator.name).collect();
        let search = Search::new(&team.members, &Filters::default());
        let goes = team.members.iter().any(|m| m.of.min_sequence() > 0)
            || !search.rotations(&[Default::default(); 3]).is_empty();
        assert!(goes, "{names:?} are listed, but no rotations of theirs go together");
    }
}

static TAGGED: Action = Action {
    plays: &[play(M1607, "1607013 AM_Sp_Attack03")],
    bullets: &[Bullet { at: At::Hit(1), element: AERO, kind: SKILL, subtype: COORDINATED, ..BULLET }],
    ..ACTION
};
#[test]
fn a_tag_written_on_a_hit_of_the_data_counts() {
    let shots = &TAGGED.press().shots;
    assert_eq!(shots[0].word, Tag::word(AERO, SKILL, COORDINATED));
    assert_eq!(shots[1].word, Tag::word(HAVOC, BASIC, COORDINATED));
}

#[test]
fn a_press_leaves_her_where_its_play_has_her_on_the_frame_it_is_cut() {
    const OF: Play = play(M1607, "1607013 AM_Sp_Attack03");
    const CLIMB: Action = Action {
        plays: &[Play { air: &[(5, 20), (40, 60)], lands: Some(50), end_skill: 60, flight: LEVEL, ..OF }],
        ..ACTION
    };
    static CLIMBS: Action = CLIMB;
    static ENDS_LOW: Action = Action { end_position: Grounded, ..CLIMB };
    let stands = |of: &'static Action, position| {
        let by = Moving::new(of.press(), 0, Stance { position, ..STANDING }, &LEVEL);
        [4, 5, 20, 21, 40, 49, 50, 60, 99].map(|frame| by.stance(frame).position)
    };
    let (up, down) = (Midair, Grounded);
    assert_eq!(stands(&CLIMBS, Grounded), [down, up, up, down, up, up, up, up, up]);
    assert_eq!(stands(&CLIMBS, Midair), [up, up, up, up, up, up, down, down, down]);
    assert_eq!(stands(&ENDS_LOW, Midair), [down; 9]);
}

const STRIKE: Action = Action {
    input: Input::Basic,
    cast_priority: 7,
    anim_priority: &[(0, 7), (8, 3)],
    chain_frame: Some(41),
    end_skill: Some(62),
    ..ACTION
};
static PLAIN: Action = STRIKE;
static WINDOWED: Action = Action { in_window: true, ..STRIKE };
#[test]
fn a_press_taken_in_the_window_waits_for_it_whatever_its_priority() {
    let (plain, windowed) = (PLAIN.press(), WINDOWED.press());
    let first = |next| (0..99).find(|&f| plain.gives_way_to(next, f));
    assert_eq!((first(plain), first(windowed)), (Some(8), Some(41)));
}

#[test]
fn a_press_of_a_genre_what_plays_forbids_waits_for_its_tag() {
    const LIBERATION: Action = Action { plays: &[play(M1310, "1310200 AM_Burst01")], ..ACTION };
    const PRESSED: Action = Action { input: Input::Skill, cast: Cast::Skill, cast_priority: 11, ..ACTION };
    static OF_THE_DATA: Action = LIBERATION;
    static BY_HAND: Action = Action { blocks: Blocks { casts: &[(Cast::Skill, 30)], ..BLOCKS }, ..LIBERATION };
    static SKILLED: Action = PRESSED;
    static HEAVY: Action = Action { cast: Cast::Heavy, ..PRESSED };
    let first = |of: &'static Action, next: &'static Action| (0..999).find(|&f| of.press().opens_to(next.press(), f));
    assert_eq!((first(&OF_THE_DATA, &SKILLED), first(&OF_THE_DATA, &HEAVY)), (Some(224), Some(0)));
    assert_eq!(first(&BY_HAND, &SKILLED), Some(30));
}

// `InputController` adds each tick's time before `ShouldTriggerHoldEvent` is asked, which weighs what was there before it.
fn first_hold(from: f32, repeats: bool) -> i32 {
    const TICK: f32 = 1.0 / 60.0;
    let mut time = 0.0;
    let gives = |_: &i32| {
        time += TICK;
        time >= from && (repeats || f64::from(time) - f64::from(TICK) > f64::from(from))
    };
    (0..).find(gives).unwrap()
}
#[test]
fn a_held_press_comes_out_as_its_resonators_own_blueprint_times_it() {
    let buttons = [(Input::BasicHold, "Basic"), (Input::SkillHold, "Skill"), (Input::LiberationHold, "Liberation")];
    let mut lengths = HashSet::new();
    for of in LOADOUTS.iter().map(|l| l.resonator) {
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../data/inputs/{}.json", of.id));
        let Ok(text) = fs::read_to_string(file) else { continue };
        let inputs: Value = serde_json::from_str(&text).unwrap();
        let blueprints: Vec<&Value> = inputs.as_object().unwrap().values().collect();
        for a in of.actions.iter().filter(|a| a.hold == OWN_HOLD && !a.plays.is_empty()) {
            let Some((_, button)) = buttons.iter().find(|(input, _)| *input == a.press().input) else { continue };
            let asked = |of: &&Value| {
                let from = of["holdAfter"][button].as_f64().unwrap_or(0.0);
                first_hold(from as f32, of["holdRepeats"][button] == true)
            };
            let own: Vec<i32> = blueprints.iter().map(asked).collect();
            assert!(own.contains(&a.press().hold), "{}: {} is none of {own:?}", a.press().title, a.press().hold);
            lengths.insert(a.press().hold);
        }
    }
    assert!(lengths.len() > 3, "{lengths:?}");
}
