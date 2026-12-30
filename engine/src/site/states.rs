use std::ptr;

use super::json::Say;
use super::pack;
use crate::solve::cost::{COSTS, Cost, DEFAULT_COST};
use crate::solve::filters::{Compared, Filters};
use crate::solve::fought::Fought;
use crate::solve::rows::{self, Solved};
use crate::solve::search::{Member, Search, Team};

// One cost, with everybody's Matrix or without: how the site first shows a team at it.
pub struct State {
    pub cost: &'static Cost,
    pub matrix: bool,
}
// What a state's file has of a team, as JSON.
pub struct Part {
    pub rows: usize,
    pub best: String,
    pub solve: String,
    pub error: Option<String>,
}

pub fn states() -> Vec<State> {
    COSTS.iter().flat_map(|cost| [false, true].map(|matrix| State { cost, matrix })).collect()
}
// Those of the names, whatever the order they are named in.
pub fn named(names: &[String]) -> Result<Vec<State>, String> {
    let all: Vec<String> = states().iter().map(State::name).collect();
    if names.is_empty() || names.iter().any(|name| !all.contains(name)) {
        return Err(format!("no state \"{}\": they are {}", names.join(" "), all.join(", ")));
    }
    Ok(states().into_iter().filter(|state| names.contains(&state.name())).collect())
}
fn has_matrix(m: &Member) -> bool {
    m.of.resonator.matrix.is_some()
}

impl State {
    pub fn name(&self) -> String {
        let cost = if ptr::eq(self.cost, DEFAULT_COST) { "default" } else { self.cost.name };
        format!("{cost}{}", if self.matrix { "_mx" } else { "" })
    }
    // Who it has the Matrix of.
    pub fn matrices<'a>(&self, of: impl Iterator<Item = &'a Member>) -> Vec<&'static str> {
        let mut names: Vec<_> = of.filter(|m| self.matrix && has_matrix(m)).map(|m| m.of.resonator.name).collect();
        names.sort();
        names.dedup();
        names
    }
    fn filters(&self, team: &Team) -> Filters {
        let on = |name: &str| (name.to_string(), Compared { matrix: true, ..Compared::default() });
        Filters { cost: self.cost, compared: self.matrices(team.iter()).into_iter().map(on).collect() }
    }
    // The keys the site looks up a solve and its best build by, but for the team's place in the list.
    pub fn keys(&self, team: &Team) -> [String; 2] {
        let on = |axes: &str| {
            let one = |m: &Member| format!("{}{axes}", if self.matrix && has_matrix(m) { "m" } else { "" });
            team.iter().map(one).collect::<Vec<_>>()
        };
        let cost = self.cost.name;
        [format!("{cost}|{}", on("000000").join(",")), format!("{cost}|{}", on("0").concat())]
    }
}

fn part(team: &Team, solved: &Solved) -> Part {
    let (packed, best) = (pack::packed(team, solved), pack::packed_picks(&solved.best).json().text());
    let error = solved.rows.iter().find_map(|row| row.run.as_ref().err());
    Part { rows: solved.rows.len(), best, solve: packed.text(), error: error.cloned() }
}
// A team in each of the states it differs in, by the state's place: one nobody has a Matrix in is solved without it alone.
pub fn solved(team: &Team, shown: bool, states: &[State]) -> Vec<(usize, Part)> {
    let own = states.iter().enumerate().filter(|(_, state)| !state.matrix || team.iter().any(has_matrix));
    let own: Vec<(usize, Filters)> = own.map(|(at, state)| (at, state.filters(team))).collect();
    let mut fights = Fought::default();
    for (_, filters) in &own {
        let mut search = Search::after(team, filters, fights);
        search.expect_best();
        fights = search.fights;
    }
    let mut parts = Vec::new();
    for (at, filters) in &own {
        let mut search = Search::after(team, filters, fights);
        parts.push((*at, part(team, &rows::solve(&mut search, None, shown, &mut |_| ()))));
        fights = search.fights;
    }
    parts
}

// How a team's parts are kept: one a line, none of them with an error.
pub fn written(parts: &[(usize, Part)]) -> String {
    parts.iter().map(|(state, p)| format!("{state}\t{}\t{}\t{}\n", p.rows, p.best, p.solve)).collect()
}
pub fn read(kept: &str) -> Option<Vec<(usize, Part)>> {
    let part = |line: &str| {
        let [state, rows, best, solve] = line.split('\t').collect::<Vec<_>>()[..] else { return None };
        let (state, rows) = (state.parse().ok()?, rows.parse().ok()?);
        Some((state, Part { rows, best: best.into(), solve: solve.into(), error: None }))
    };
    kept.lines().map(part).collect::<Option<Vec<_>>>().filter(|parts| !parts.is_empty())
}
