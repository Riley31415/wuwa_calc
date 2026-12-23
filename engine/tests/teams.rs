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
fn every_damaging_hit_has_a_type() {
    for a in LOADOUTS.iter().flat_map(|l| l.resonator.actions) {
        for shot in a.press().shots.iter().filter(|shot| shot.mv > 0.0) {
            assert!(shot.word >> 6 & 0x3f != 0, "{} at {}: its kit gives no `kind`", a.press().name, shot.at);
        }
    }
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
    element: HAVOC,
    kind: BASIC,
    plays: &[play(M1607, "1607013 AM_Sp_Attack03")],
    bullets: &[Bullet { at: At::Hit(1), element: AERO, kind: SKILL, subtype: COORDINATED, ..BULLET }],
    ..ACTION
};
#[test]
fn a_tag_written_on_a_hit_of_the_data_counts() {
    let shots = &TAGGED.press().shots;
    assert_eq!(shots[0].word, Tag::word(AERO, SKILL, COORDINATED));
    assert_eq!(shots[1].word, Tag::word(HAVOC, BASIC, ANY));
}
