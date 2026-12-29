use std::collections::HashSet;

use phrololab::engine::prelude::*;
use phrololab::resonators::LOADOUTS;
use phrololab::resonators::teams::TEAMS;
use phrololab::solve::filters::Filters;
use phrololab::solve::search::Search;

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
