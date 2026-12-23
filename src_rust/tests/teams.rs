use std::collections::HashSet;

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
fn every_listed_team_has_rotations_that_go_together() {
    for team in TEAMS.iter() {
        let names: Vec<&str> = team.members.iter().map(|m| m.of.resonator.name).collect();
        let search = Search::new(&team.members, &Filters::default());
        let goes = team.members.iter().any(|m| m.of.min_sequence() > 0)
            || !search.rotations(&[Default::default(); 3]).is_empty();
        assert!(goes, "{names:?} are listed, but no rotations of theirs go together");
    }
}
