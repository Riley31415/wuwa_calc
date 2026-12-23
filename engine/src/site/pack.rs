use serde_json::{Value, json};

use crate::engine::mechanics::TUNE_BREAK_ENEMY;
use crate::solve::loadout::Pick;
use crate::solve::rows::{Row, Solved};
use crate::solve::search::Team;
use crate::solve::team::Run;

pub const VERSION: i32 = 4;

pub fn number(n: f64) -> Value {
    if n.fract() == 0.0 && n.abs() < 1e15 { json!(n as i64) } else { json!(n) }
}
// In tenths, cut and never rounded up, once float noise is out of the way.
fn tenths(n: f64) -> i64 {
    ((n * 1e7).round() / 1e6).trunc() as i64
}

fn packed_picks(picks: &[Pick]) -> Vec<usize> {
    let one = |p: &Pick| {
        let flags = usize::from(p.matrix) | usize::from(p.high_subs) << 1 | p.rotation << 2;
        [p.weapon, p.set, p.mainstat, p.sequence, p.refinement, flags]
    };
    picks.iter().flat_map(one).collect()
}

// Names, then damage: the fight's, by member, by section and both, seconds and DPS in tenths, section lengths in
// frames; an error or a warning last.
pub fn packed_row(team: &Team, row: &Row) -> Value {
    let run = match &row.run {
        Err(why) => return json!([[], 0, 0, [], [], [], [], 0, why]),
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
            [json!(at), number(damage)]
        };
        Value::Array(by.iter().flat_map(pair).collect())
    };
    let fight = by_name(&run.by_source());
    let sections: Vec<Value> = run.sections.iter().map(|s| by_name(&s.by_source)).collect();
    let totals: Vec<Value> = run.sections.iter().map(|s| number(s.damage)).collect();
    let frames: Vec<i64> = run.sections.iter().map(|s| (s.seconds * 60.0).round() as i64).collect();
    let mut out = json!([
        names,
        number(run.damage()),
        tenths(run.seconds),
        fight,
        totals,
        sections,
        frames,
        tenths(Run::dps(run))
    ]);
    if let Some(warning) = &row.warning {
        out.as_array_mut().unwrap().extend([Value::Null, json!(warning)]);
    }
    out
}

pub fn packed(team: &Team, solved: &Solved) -> Value {
    let best = packed_picks(&solved.best);
    let picks = |row: &Row| packed_picks(&row.picks);
    let listed = |row: &Row| if picks(row) == best { json!(0) } else { json!(picks(row)) };
    json!([
        best,
        solved.rows.iter().map(listed).collect::<Vec<_>>(),
        solved.rows.iter().map(|row| packed_row(team, row)).collect::<Vec<_>>(),
        solved.hidden.iter().map(picks).collect::<Vec<_>>(),
        solved.hidden.iter().map(|row| packed_row(team, row)).collect::<Vec<_>>(),
    ])
}
