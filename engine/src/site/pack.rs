use serde_json::Value;

use super::json::{self, Each, Json, Number, Say, json};
use crate::engine::mechanics::TUNE_BREAK_ENEMY;
use crate::solve::loadout::Pick;
use crate::solve::rows::{Row, Solved};
use crate::solve::search::Team;

pub const VERSION: i32 = 4;
const NONE: [i32; 0] = [];
// What few rows are longer than, with their picks.
const ROW_BYTES: usize = 640;

// In tenths, cut and never rounded up, once float noise is out of the way.
fn tenths(n: f64) -> i64 {
    ((n * 1e7).round() / 1e6).trunc() as i64
}

pub fn packed_picks(picks: &[Pick]) -> Vec<usize> {
    let one = |p: &Pick| {
        let flags = usize::from(p.matrix) | usize::from(p.high_subs) << 1 | p.rotation << 2;
        [p.weapon, p.set, p.mainstat, p.sequence, p.refinement, flags]
    };
    picks.iter().flat_map(one).collect()
}

// Names, then damage: the fight's, by member, by section and both, seconds and DPS in tenths, section lengths in
// frames; an error or a warning last.
pub fn packed_row(team: &Team, row: &Row) -> Json {
    let run = match &row.run {
        Err(why) => return json!([NONE, 0, 0, NONE, NONE, NONE, NONE, 0, why]).json(),
        Ok(run) => run,
    };
    let mut names: Vec<&str> = Vec::new();
    let mut by_name = |by: &[(usize, f64)]| {
        let pair = |&(source, damage): &(usize, f64)| {
            let name = team.get(source).map_or(TUNE_BREAK_ENEMY.name, |m| m.of.resonator.name);
            let at = names.iter().position(|n| *n == name).unwrap_or_else(|| {
                names.push(name);
                names.len() - 1
            });
            [Number(at as f64), Number(damage)]
        };
        by.iter().flat_map(pair).collect::<Vec<_>>()
    };
    let fight = by_name(&run.by_source());
    let sections: Vec<_> = run.sections.iter().map(|s| by_name(&s.by_source)).collect();
    let totals = Each(run.sections.iter().map(|s| Number(s.damage)));
    let frames = Each(run.sections.iter().map(|s| (s.seconds * 60.0).round() as i64));
    let (damage, seconds, dps) = (Number(run.damage()), tenths(run.seconds), tenths(run.dps()));
    match &row.warning {
        None => json!([names, damage, seconds, fight, totals, sections, frames, dps]).json(),
        Some(warning) => {
            json!([names, damage, seconds, fight, totals, sections, frames, dps, Value::Null, warning]).json()
        }
    }
}

pub fn packed(team: &Team, solved: &Solved) -> Json {
    let best = packed_picks(&solved.best);
    let picks = |row: &Row| packed_picks(&row.picks);
    let listed = |row: &Row| if picks(row) == best { 0.json() } else { picks(row).json() };
    let rows = Each(solved.rows.iter().map(listed)).json();
    let room = (solved.rows.len() + solved.hidden.len()) * ROW_BYTES;
    json!([
        best,
        rows,
        Each(solved.rows.iter().map(|row| packed_row(team, row))),
        Each(solved.hidden.iter().map(picks)),
        Each(solved.hidden.iter().map(|row| packed_row(team, row))),
    ])
    .json_in(room)
}
