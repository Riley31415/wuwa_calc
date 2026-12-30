use std::cmp::Reverse;
use std::collections::HashSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use serde_json::{Value, json};

use super::kept::Kept;
use super::pack;
use super::reach::Reach;
use super::states::{Part, State, read, solved, written};
use crate::resonators::teams::TEAMS;
use crate::solve::search::{Member, Team};

pub struct File {
    pub name: String,
    // The filters it answers.
    pub signature: String,
    pub needs: Vec<String>,
    pub solves: String,
    pub teams: usize,
    pub rows: usize,
    pub errors: Vec<(String, String)>,
}
pub struct Precomputed {
    pub files: Vec<File>,
    // How many teams an earlier run had solved.
    pub reused: usize,
}

fn file(state: &State, parts: &[(usize, Part)]) -> File {
    let names = state.matrices(TEAMS.iter().flat_map(|t| &t.members));
    let plain = State { matrix: false, ..*state };
    let mut needs = vec![plain.name()];
    needs.extend(state.matrix.then(|| state.name()));
    let [mut solves, mut picks] = [Vec::new(), Vec::new()];
    for (at, part) in parts {
        let [solve, best] = state.keys(&TEAMS[*at].members);
        solves.push(format!("[\"t{at}|{solve}\",{}]", part.solve));
        picks.push(format!("[\"t{at}|{best}\",{}]", part.best));
    }
    let errors = parts.iter().filter_map(|(at, part)| {
        let names: Vec<&str> = TEAMS[*at].members.iter().map(|m| m.of.resonator.name).collect();
        Some((names.join(" / "), part.error.clone()?))
    });
    File {
        name: state.name(),
        signature: format!("{},{},,,,,,,", names.join("+"), state.cost.name),
        needs,
        solves: format!(
            "{{\"picks\":[{}],\"solves\":[{}],\"v\":{}}}",
            picks.join(","),
            solves.join(","),
            pack::VERSION
        ),
        teams: parts.len(),
        rows: parts.iter().map(|(_, part)| part.rows).sum(),
        errors: errors.collect(),
    }
}

fn much_to_search(team: &Team) -> usize {
    let rotations = |m: &Member| m.of.kit().sets[0].rotations.iter().map(Vec::len).max().unwrap_or(0);
    team.iter().map(|m| m.of.sets.len() * rotations(m)).product()
}

// Every listed team in the states, a team to a thread at a time, the largest first. With `kept`, only those an earlier
// run did not solve from the same kits, gear and engine: what it keeps doesn't say which states it is of, so every run
// with it is given the same.
pub fn precompute(
    threads: usize,
    states: &[State],
    kept: Option<&Kept>,
    progress: &(dyn Fn(usize, usize) + Sync),
) -> Precomputed {
    let teams = || TEAMS.iter().map(|team| (&team.members[..], team.shown));
    let keys = kept.map_or(Vec::new(), |_| Reach::new().keys(teams()));
    let (next, reused) = (AtomicUsize::new(0), AtomicUsize::new(0));
    let mut order: Vec<usize> = (0..TEAMS.len()).collect();
    order.sort_by_cached_key(|&at| Reverse(much_to_search(&TEAMS[at].members)));
    let work = || {
        let mut done: Vec<(usize, usize, Part)> = Vec::new();
        loop {
            let turn = next.fetch_add(1, Ordering::Relaxed);
            let Some(&at) = order.get(turn) else { return done };
            let team = &TEAMS[at];
            let known = kept.and_then(|kept| read(&kept.of(&keys[at])?));
            reused.fetch_add(usize::from(known.is_some()), Ordering::Relaxed);
            let parts = known.unwrap_or_else(|| {
                let parts = solved(&team.members, team.shown, states);
                let whole = parts.iter().all(|(_, part)| part.error.is_none());
                if let Some(kept) = kept.filter(|_| whole) {
                    kept.keep(&keys[at], &written(&parts));
                }
                parts
            });
            done.extend(parts.into_iter().map(|(state, part)| (state, at, part)));
            progress(turn + 1, TEAMS.len());
        }
    };
    let mut done: Vec<_> = thread::scope(|s| {
        let workers: Vec<_> = (0..threads).map(|_| s.spawn(work)).collect();
        workers.into_iter().flat_map(|w| w.join().expect("a solve")).collect()
    });
    if let Some(kept) = kept {
        kept.forget_all_but(&keys.into_iter().collect::<HashSet<_>>());
    }
    done.sort_by_key(|&(state, at, _)| (state, at));
    let mut by_state: Vec<Vec<(usize, Part)>> = states.iter().map(|_| Vec::new()).collect();
    done.into_iter().for_each(|(state, at, part)| by_state[state].push((at, part)));
    let files = states.iter().zip(&by_state).map(|(state, parts)| file(state, parts)).collect();
    Precomputed { files, reused: reused.into_inner() }
}
// What tells the site which files answer which filters.
pub fn index(files: &[File], stamp: &str) -> Value {
    let needs =
        |f: &File| (f.signature.clone(), json!(f.needs.iter().map(|n| format!("{n}.json")).collect::<Vec<_>>()));
    json!({ "stamp": stamp, "states": files.iter().map(needs).collect::<serde_json::Map<_, _>>() })
}
