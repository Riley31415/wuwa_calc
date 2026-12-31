use std::thread;

use phrololab::resonators::teams::TEAMS;
use phrololab::site::{request, solve};
use phrololab::solve::rows::{self, MOST_BUILDS};
use phrololab::solve::search::{Member, Search};
use serde_json::{Value, json};

fn requests(members: &[Member]) -> Vec<String> {
    let team: Vec<_> = members.iter().map(|m| (m.of.id, m.main_dps)).collect();
    let plain = |is_last: bool| {
        let pick = |m: &Member| {
            let weapon = if is_last { m.of.weapons.len() - 1 } else { 0 };
            let sequence = m.of.min_sequence();
            json!({ "weapon": weapon, "refine": 0, "echo": 0, "mainstat": 0, "sequence": sequence, "rotation": 0 })
        };
        members.iter().map(pick).collect::<Vec<_>>()
    };
    let (one, other) = (plain(false), plain(true));
    vec![
        json!({ "team": team, "filters": { "cost": "s0r1" }, "picks": null, "listed": true }).to_string(),
        json!({ "team": team, "trace": true, "picks": one }).to_string(),
        json!({ "team": team, "filters": { "cost": "s6r5" }, "picks": null, "listed": true }).to_string(),
        json!({ "team": team, "picks": other, "mainstatsOf": 1 }).to_string(),
        json!({ "team": team, "builds": [other, one] }).to_string(),
        json!({ "team": team, "trace": true, "picks": other }).to_string(),
    ]
}
#[test]
fn an_answer_is_the_same_whatever_was_asked_before() {
    let teams: Vec<Vec<String>> = TEAMS.iter().step_by(200).map(|team| requests(&team.members)).collect();
    let in_a_row = teams.iter().flatten().chain(&teams[0]);
    let mut met = 0;
    for asked in in_a_row {
        let after = solve(asked, &mut |_| ());
        let alone = thread::scope(|s| s.spawn(|| solve(asked, &mut |_| ())).join().unwrap());
        assert!(after == alone, "{asked}");
        met += usize::from(!alone.starts_with("{\"error\""));
    }
    assert!(met > 30, "{met} requests met");
}

fn comparing(team: &[Member], axes: &[&str]) -> Value {
    let names: Vec<_> = team.iter().map(|m| m.of.resonator.name).collect();
    let mut filters = json!({ "cost": "s0r1" });
    axes.iter().for_each(|&axis| filters[axis] = json!(names));
    filters
}
fn answered(team: &[Member], filters: &Value) -> Value {
    let of: Vec<_> = team.iter().map(|m| (m.of.id, m.main_dps)).collect();
    serde_json::from_str(&solve(&json!({ "team": of, "filters": filters }).to_string(), &mut |_| ())).unwrap()
}
#[test]
fn a_request_comes_to_no_more_builds_than_it_is_counted_for() {
    let asked: [&[&str]; 6] =
        [&[], &["weapons"], &["weapons", "refines"], &["mainstats"], &["echoes", "substats"], &["sequences"]];
    let mut met = 0;
    for (at, team) in TEAMS.iter().step_by(90).enumerate() {
        let team = &team.members;
        let filters = comparing(team, asked[at % asked.len()]);
        let answer = answered(team, &filters);
        let mut search = Search::new(team, &request::filters(&filters).unwrap());
        let Ok(Some(best)) = search.best() else { continue };
        let counted = rows::at_most(&mut search, best);
        let builds = [1, 3].map(|of| answer[of].as_array().unwrap().len()).iter().sum::<usize>();
        assert!(builds as f64 <= counted, "{builds} builds, counted for {counted}: {filters}");
        met += usize::from(answer[2][0][8].is_null());
    }
    assert!(met > 10, "{met} requests met");
}
#[test]
fn a_request_for_too_many_builds_is_refused() {
    let every = |team: &[Member]| comparing(team, &["weapons", "refines", "echoes", "mainstats", "sequences"]);
    let mut refused = 0;
    for team in TEAMS.iter().step_by(200) {
        let filters = every(&team.members);
        let mut search = Search::new(&team.members, &request::filters(&filters).unwrap());
        let Ok(Some(best)) = search.best() else { continue };
        if rows::at_most(&mut search, best) > MOST_BUILDS {
            let answer = answered(&team.members, &filters);
            assert!(answer[2][0][8].as_str().unwrap().starts_with("comparing all of this takes"), "{filters}");
            refused += 1;
        }
    }
    assert!(refused > 3, "{refused} refused");
}
