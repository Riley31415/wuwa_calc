use std::thread;

use phrololab::resonators::teams::TEAMS;
use phrololab::site::solve;
use phrololab::solve::search::Member;
use serde_json::json;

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
