use std::collections::HashSet;

use phrololab::gear::{echo_id, sonata_id};
use phrololab::resonators::LOADOUTS;
use phrololab::site::reach::Reach;
use phrololab::solve::loadout::Loadout;

// What the gear itself says it was made from, as `Reach` writes it.
fn worn(of: &'static Loadout) -> Vec<String> {
    let r = of.resonator;
    let weapons = of.weapons.iter().flat_map(|ranks| ranks.iter()).map(|weapon| weapon.id.to_string());
    let echoes = of.sets.iter().filter_map(|set| echo_id(set.mainslot.effect.name));
    let pieces = of.sets.iter().flat_map(|set| set.pieces());
    let sonatas = pieces.filter_map(|piece| sonata_id(piece.name.rsplit_once(' ')?.0));
    let named = r.sequences.iter().chain(&r.inherents).chain(&r.matrix).map(|effect| effect.name);
    // One made from the data is named there by its node alone.
    let named = named.map(|name| name.rsplit_once(": ").map_or(name, |(_, node)| node));
    weapons
        .chain([format!("resonators.json {} ", r.id)])
        .chain(echoes.map(|id| format!("gear/echoes.json {id} ")))
        .chain(sonatas.map(|id| format!("gear/sonatas.json {id} ")))
        .chain(named.map(|name| name.replace('"', "\\\"")))
        .collect()
}

#[test]
fn a_loadout_reaches_all_it_has() {
    let reach = Reach::new();
    for of in LOADOUTS {
        let texts = reach.texts(of.id);
        let lacks = |one: &String| !texts.iter().any(|(text, _)| text.contains(one.as_str()));
        let lacking: Vec<String> = worn(of).into_iter().filter(lacks).collect();
        assert!(lacking.is_empty(), "{} {}: {lacking:?}", of.resonator.name, of.id);
    }
}

#[test]
fn no_two_loadouts_come_from_the_same() {
    let reach = Reach::new();
    let texts: HashSet<_> = LOADOUTS.iter().map(|of| reach.texts(of.id)).collect();
    assert_eq!(texts.len(), LOADOUTS.len());
}
