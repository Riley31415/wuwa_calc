use serde_json::Value;

use crate::resonators::loadout;
use crate::solve::cost::{COSTS, Cost};
use crate::solve::filters::{Axis, Compared, Filters, Where};
use crate::solve::loadout::{Loadout, Pick};
use crate::solve::search::{Member, Picks, Team};

pub type Asked<T> = Result<T, String>;

const AXES: [(&str, Axis); 6] = [
    ("weapons", Axis::Weapons),
    ("echoes", Axis::Echoes),
    ("mainstats", Axis::Mainstats),
    ("sequences", Axis::Sequences),
    ("refines", Axis::Refinements),
    ("substats", Axis::Substats),
];

pub fn text<'a>(of: &'a Value, key: &str) -> Asked<&'a str> {
    of[key].as_str().ok_or_else(|| format!("{key}: no text in {of}"))
}
pub fn number(of: &Value, key: &str) -> Asked<usize> {
    of[key].as_u64().map(|n| n as usize).ok_or_else(|| format!("{key}: no number in {of}"))
}
fn each(of: &Value) -> impl Iterator<Item = &Value> {
    of.as_array().into_iter().flatten()
}

// `[[loadout id, main DPS], ...]`
pub fn team(of: &Value) -> Asked<Vec<Member>> {
    let member = |m: &Value| {
        let id = m[0].as_u64().ok_or_else(|| format!("no loadout's id in {m}"))?;
        let of = loadout(id as u32).ok_or_else(|| format!("no loadout {id}"))?;
        Ok(Member { of, main_dps: m[1].as_bool() == Some(true) })
    };
    let team = each(of).map(member).collect::<Asked<Vec<_>>>()?;
    if team.is_empty() { Err("team: nobody in it".into()) } else { Ok(team) }
}
pub fn place(key: &str, place: usize, all: usize, of: &str) -> Asked<usize> {
    if place < all { Ok(place) } else { Err(format!("{key}: {place} is past the {all} of {of}")) }
}
fn in_places(of: &'static Loadout, pick: Pick) -> Asked<Pick> {
    let among = |key, at, all| place(key, at, all, of.resonator.name);
    among("weapon", pick.weapon, of.weapons.len())?;
    among("refine", pick.refinement, of.weapons[pick.weapon].len())?;
    among("echo", pick.set, of.sets.len())?;
    among("mainstat", pick.mainstat, of.kit().mainstats.len())?;
    let rotations = &of.kit().sets[pick.set].rotations;
    among("sequence", pick.sequence, rotations.len())?;
    among("rotation", pick.rotation, rotations[pick.sequence].len())?;
    Ok(pick)
}
pub fn picks(of: &Value, team: &Team) -> Asked<Picks> {
    let on = |p: &Value, key: &str| p[key].as_bool() == Some(true);
    let pick = |(p, m): (&Value, &Member)| {
        let pick = Pick {
            weapon: number(p, "weapon")?,
            refinement: number(p, "refine")?,
            set: number(p, "echo")?,
            mainstat: number(p, "mainstat")?,
            sequence: number(p, "sequence")?,
            rotation: number(p, "rotation")?,
            matrix: on(p, "matrix"),
            high_subs: on(p, "highSubs"),
        };
        in_places(m.of, pick)
    };
    match each(of).count() {
        given if given == team.len() => each(of).zip(team).map(pick).collect(),
        given => Err(format!("picks: {given} for a team of {}", team.len())),
    }
}

fn compared<'a>(all: &'a mut Vec<(String, Compared)>, name: &str) -> &'a mut Compared {
    let at = all.iter().position(|(n, _)| n == name).unwrap_or_else(|| {
        all.push((name.to_string(), Compared::default()));
        all.len() - 1
    });
    &mut all[at].1
}
pub fn filters(of: &Value) -> Asked<Filters> {
    let cost = text(of, "cost")?;
    let cost = Cost::named(cost).ok_or_else(|| {
        format!("no cost {cost}, only {}", COSTS.iter().map(|c| c.name).collect::<Vec<_>>().join(", "))
    })?;
    let mut all = Vec::new();
    for name in each(&of["matrix"]).filter_map(Value::as_str) {
        compared(&mut all, name).matrix = true;
    }
    for (key, axis) in AXES {
        for name in each(&of[key]).filter_map(Value::as_str) {
            compared(&mut all, name).axes.push((axis, Where::Everywhere));
        }
    }
    for scoped in each(&of["scoped"]) {
        let (who, on, value) = (text(scoped, "resonator")?, text(scoped, "on")?, text(scoped, "value")?);
        let count = || value.parse().map_err(|_| format!("{on}: no number in {scoped}"));
        let on = match on {
            "rank" => {
                compared(&mut all, who).shown.push(ranked(value));
                continue;
            }
            "sequence" => Where::Sequence(count()?),
            "refine" => Where::Refinement(count()?),
            "weapon" => Where::Weapon(value.into()),
            "weaponRank" => Where::Ranked(value.into()),
            "echo" => Where::Echoes(value.into()),
            _ => return Err(format!("nothing is compared on {on}")),
        };
        let axis = text(scoped, "axis")?;
        let axis = AXES.iter().find(|(key, _)| *key == axis).ok_or_else(|| format!("no axis {axis}"))?.1;
        compared(&mut all, who).axes.push((axis, on));
    }
    Ok(Filters { cost, compared: all })
}
// `S2 Stringmaster R1`, the sequence left out at 0.
fn ranked(value: &str) -> (String, usize) {
    let sequence = value.strip_prefix('S').and_then(|rest| rest.split_once(' '));
    let sequence = sequence.and_then(|(n, weapon)| Some((weapon, n.parse().ok().filter(|n| *n < 10)?)));
    let (weapon, sequence) = sequence.unwrap_or((value, 0));
    (weapon.to_string(), sequence)
}
