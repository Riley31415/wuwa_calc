use std::collections::BTreeSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use serde_json::{Value, json};

use super::pack;
use crate::resonators::teams::{TEAMS, Team};
use crate::solve::cost::{COSTS, Cost, DEFAULT_COST};
use crate::solve::filters::{Compared, Filters};
use crate::solve::fought::Fought;
use crate::solve::rows::{self, Solved};
use crate::solve::search::{Member, Search};

// Every team as the site first shows it at one cost, with everybody's Matrix or without.
pub struct State {
    cost: &'static Cost,
    matrix: bool,
}
pub struct File {
    pub name: String,
    // The filters it answers.
    pub signature: String,
    pub needs: Vec<String>,
    pub solves: Value,
    pub teams: usize,
    pub rows: usize,
    pub errors: Vec<(String, String)>,
}

fn has_matrix(team: &Team) -> bool {
    team.members.iter().any(|m| m.of.resonator.matrix.is_some())
}

impl State {
    fn name(&self) -> String {
        let cost = if std::ptr::eq(self.cost, DEFAULT_COST) { "default" } else { self.cost.name };
        format!("{cost}{}", if self.matrix { "_mx" } else { "" })
    }
    fn filters(&self) -> Filters {
        let resonators = TEAMS.iter().flat_map(|t| &t.members).map(|m| m.of.resonator);
        let names: BTreeSet<&str> = resonators.filter(|r| r.matrix.is_some()).map(|r| r.name).collect();
        let compared = names.into_iter().filter(|_| self.matrix);
        let on = |name: &str| (name.to_string(), Compared { matrix: true, ..Compared::default() });
        Filters { cost: self.cost, compared: compared.map(on).collect() }
    }
    // A team nobody has a Matrix in is solved without it alone.
    fn owns(&self, team: &Team) -> bool {
        !self.matrix || has_matrix(team)
    }
    // The keys the site looks a solve and its best build up by.
    fn keys(&self, at: usize, team: &Team) -> [String; 2] {
        let on = |axes: &str| {
            let one =
                |m: &Member| format!("{}{axes}", if self.matrix && m.of.resonator.matrix.is_some() { "m" } else { "" });
            team.members.iter().map(one).collect::<Vec<_>>()
        };
        let cost = self.cost.name;
        [format!("t{at}|{cost}|{}", on("000000").join(",")), format!("t{at}|{cost}|{}", on("0").concat())]
    }
    fn file(&self, solved: &[(usize, Solved)]) -> File {
        let filters = self.filters();
        let names: Vec<&str> = filters.compared.iter().map(|(name, _)| name.as_str()).collect();
        let plain = State { matrix: false, ..*self };
        let mut needs = vec![plain.name()];
        needs.extend(self.matrix.then(|| self.name()));
        let of = |&(at, ref solved): &(usize, Solved)| {
            let team = &TEAMS[at];
            let ([best, picks], packed) = (self.keys(at, team), pack::packed(&team.members, solved));
            (json!([picks, packed[0]]), json!([best, packed]))
        };
        let (picks, solves): (Vec<Value>, Vec<Value>) = solved.iter().map(of).unzip();
        let errors = solved.iter().flat_map(|(at, solved)| {
            let names: Vec<&str> = TEAMS[*at].members.iter().map(|m| m.of.resonator.name).collect();
            let why = solved.rows.iter().find_map(|row| row.run.as_ref().err());
            why.map(|why| (names.join(" / "), why.clone()))
        });
        File {
            name: self.name(),
            signature: format!("{},{},,,,,,,", names.join("+"), self.cost.name),
            needs,
            solves: json!({ "v": pack::VERSION, "solves": solves, "picks": picks }),
            teams: solved.len(),
            rows: solved.iter().map(|(_, s)| s.rows.len()).sum(),
            errors: errors.collect(),
        }
    }
}

// Every listed team at every cost, a team to a thread at a time.
pub fn precompute(threads: usize, progress: &(dyn Fn(usize, usize) + Sync)) -> Vec<File> {
    let states: Vec<State> = COSTS.iter().flat_map(|cost| [false, true].map(|matrix| State { cost, matrix })).collect();
    let filters: Vec<Filters> = states.iter().map(State::filters).collect();
    let next = AtomicUsize::new(0);
    let work = || {
        let mut done: Vec<(usize, usize, Solved)> = Vec::new();
        loop {
            let at = next.fetch_add(1, Ordering::Relaxed);
            let Some(team) = TEAMS.get(at) else { return done };
            let own: Vec<usize> = (0..states.len()).filter(|&s| states[s].owns(team)).collect();
            let mut fights = Fought::default();
            for &state in &own {
                let mut search = Search::after(&team.members, &filters[state], fights);
                search.expect_best();
                fights = search.fights;
            }
            for state in own {
                let mut search = Search::after(&team.members, &filters[state], fights);
                done.push((state, at, rows::solve(&mut search, None, team.shown, &mut |_| ())));
                fights = search.fights;
            }
            progress(at + 1, TEAMS.len());
        }
    };
    let mut done: Vec<_> = thread::scope(|s| {
        let workers: Vec<_> = (0..threads).map(|_| s.spawn(work)).collect();
        workers.into_iter().flat_map(|w| w.join().expect("a solve")).collect()
    });
    done.sort_by_key(|&(state, at, _)| (state, at));
    let mut by_state: Vec<Vec<(usize, Solved)>> = states.iter().map(|_| Vec::new()).collect();
    done.into_iter().for_each(|(state, at, solved)| by_state[state].push((at, solved)));
    states.iter().zip(&by_state).map(|(state, solved)| state.file(solved)).collect()
}
// What tells the site which files answer which filters.
pub fn index(files: &[File], stamp: &str) -> Value {
    let needs =
        |f: &File| (f.signature.clone(), json!(f.needs.iter().map(|n| format!("{n}.json")).collect::<Vec<_>>()));
    json!({ "stamp": stamp, "states": files.iter().map(needs).collect::<serde_json::Map<_, _>>() })
}
