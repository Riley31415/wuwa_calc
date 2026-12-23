use serde_json::{Value, json};

use crate::echoes::mainstats::Main;
use crate::engine::gear::{G, Gear};
use crate::engine::resonator::Weapon;
use crate::engine::stats::StatLine;
use crate::resonators::LOADOUTS;
use crate::resonators::teams::{TEAMS, Team};
use crate::solve::cost::{COSTS, DEFAULT_COST};
use crate::solve::loadout::{EchoSet, Loadout};

fn lines(stats: &[StatLine]) -> Value {
    stats.iter().map(|(stat, value, tag)| json!([*stat as u8, value, tag.0])).collect()
}
// Its name and what it always gives.
fn worn(gear: &Gear) -> Value {
    json!({ "name": gear.name, "stats": if gear.constant() { lines(gear.stats) } else { json!([]) } })
}
fn all<'a>(gear: impl IntoIterator<Item = &'a G>) -> Value {
    gear.into_iter().filter(|g| !g.name.is_empty()).map(|g| worn(g)).collect()
}

fn loadout(of: &'static Loadout) -> Value {
    let (r, kit) = (of.resonator, of.kit());
    let weapon = |(k, ranks): (usize, &&[Weapon])| {
        let rank = |j: usize| json!({ "label": of.weapon_name(k, j), "stats": lines(ranks[j].gear.stats) });
        json!({
            "id": ranks[0].id, "name": ranks[0].gear.name, "tier": ranks[0].tier as u8,
            "ranks": (0..ranks.len()).map(rank).collect::<Value>(),
        })
    };
    let set = |(k, set): (usize, &EchoSet)| {
        json!({
            "label": of.set_name(k),
            "mainslot": set.mainslot.gear.name,
            "stats": lines(set.mainslot.stats),
            "pieces": all(&set.pieces().collect::<Vec<_>>()),
            "requires": set.requires.iter().map(|r| r.id).collect::<Vec<_>>(),
            "mainstats": of.fitting(k).collect::<Vec<_>>(),
        })
    };
    let mainstat = |(k, mains): (usize, &Vec<Main>)| {
        let stats: Vec<StatLine> = mains.iter().flat_map(|m| m.lines()).collect();
        json!({ "label": of.mainstat_name(k), "stats": lines(&stats) })
    };
    json!({
        "id": of.id,
        "resonator": {
            "id": r.id, "name": r.name, "element": r.element.0, "weapon": r.weapon as u8, "tier": r.tier as u8,
            "maxEnergy": r.max_energy, "stats": lines(r.stats),
        },
        "mode": of.mode.map(|g| g.name),
        "gear": all([&r.talent].into_iter().chain(&r.inherents).chain(&r.matrix)),
        "sequences": all(of.sequences),
        "weapons": of.weapons.iter().enumerate().map(weapon).collect::<Value>(),
        "sets": of.sets.iter().enumerate().map(set).collect::<Value>(),
        "mainstats": kit.mainstats.iter().enumerate().map(mainstat).collect::<Value>(),
        // How many there are at each sequence.
        "rotations": kit.sets[0].rotations.iter().map(Vec::len).collect::<Vec<_>>(),
        "minEr": of.min_er,
        "minCritRate": of.min_crit_rate,
    })
}

// All there is to pick from.
pub fn catalog() -> Value {
    let team = |t: &Team| -> Value {
        let members: Value = t.members.iter().map(|m| json!([m.of.id, m.main_dps])).collect();
        json!({ "members": members, "shown": t.shown })
    };
    json!({
        "loadouts": LOADOUTS.iter().map(|l| loadout(l)).collect::<Value>(),
        "teams": TEAMS.iter().map(team).collect::<Value>(),
        "costs": COSTS.iter().map(|c| json!({ "name": c.name, "mainOnly": c.main_only })).collect::<Value>(),
        "defaultCost": DEFAULT_COST.name,
    })
}
