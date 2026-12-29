use std::collections::BTreeMap;
use std::fs;

use phrololab::engine::prelude::{PIECE, Rarity};
use phrololab::gear::{echo_with, sonata, weapon};
use serde_json::Value;

fn ids(file: &str) -> impl Iterator<Item = u32> {
    let path = format!("{}/../extract/data/gear/{file}.json", env!("CARGO_MANIFEST_DIR"));
    let entries: BTreeMap<u32, Value> = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    entries.into_keys()
}

#[test]
fn every_entry_reads() {
    for id in ids("echoes") {
        echo_with(id, |_, _| ());
    }
    for id in ids("sonatas") {
        sonata(id, PIECE);
    }
    for id in ids("weapons") {
        weapon(Rarity::Limited, id, [PIECE; 5]);
    }
}
