use std::collections::BTreeMap;
use std::fs;

use phrololab::engine::prelude::{PIECE, Rarity};
use phrololab::gear::{echo_with, sonata, weapon};
use serde_json::Value;

fn names(file: &str) -> impl Iterator<Item = String> {
    let path = format!("{}/../import/gear/{file}.json", env!("CARGO_MANIFEST_DIR"));
    let entries: BTreeMap<String, Value> = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    entries.into_keys()
}

#[test]
fn every_entry_reads() {
    for name in names("echoes") {
        echo_with(&name, |_, _| ());
    }
    for name in names("sonatas") {
        sonata(&name, PIECE);
    }
    for name in names("weapons") {
        weapon(Rarity::Limited, &name, [PIECE; 5]);
    }
}
