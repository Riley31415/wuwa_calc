use std::time::Instant;
use std::{env, fs, process};

use phrololab::resonators::loadout;
use phrololab::solve::loadout::{Loadout, Pick};
use phrololab::solve::team::run_team;

// After a `#`, a remark. `loadout:weapon.set.mainstat.sequence.refinement.rotation.high.matrix`, one per member.
fn build(line: &str) -> Option<Vec<(&'static Loadout, Pick)>> {
    let pick = |spec: &str| {
        let (id, places) = spec.split_once(':').expect("a loadout's id");
        let n: Vec<usize> = places.split('.').map(|n| n.parse().expect("a number")).collect();
        let [weapon, set, mainstat, sequence, refinement, rotation, high, matrix] = n[..] else {
            panic!("{spec}: 8 numbers")
        };
        let (high_subs, matrix) = (high != 0, matrix != 0);
        let of = loadout(id.parse().expect("a number"))?;
        Some((of, Pick { weapon, refinement, set, mainstat, sequence, rotation, matrix, high_subs }))
    };
    line.split('#').next()?.split_whitespace().map(pick).collect()
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let [_, mode, builds, rest @ ..] = &args[..] else {
        eprintln!("phrololab trace <builds>\nphrololab bench <builds> [rounds]");
        process::exit(2);
    };
    let text = fs::read_to_string(builds).expect("a file of builds");
    let lines: Vec<&str> = text.lines().filter_map(|l| l.strip_prefix("F ")).collect();
    let teams: Vec<_> = lines.iter().map(|l| build(l).unwrap_or_else(|| panic!("{l}: a loadout not ported yet"))).collect();
    if mode == "bench" {
        let rounds: usize = rest.first().map_or(10, |n| n.parse().expect("a number"));
        let round = |_| {
            let start = Instant::now();
            teams.iter().for_each(|t| drop(std::hint::black_box(run_team(t, false))));
            start.elapsed().as_secs_f64() * 1e6 / teams.len() as f64
        };
        let mut each: Vec<f64> = (0..=rounds).map(round).collect();
        each.sort_by(f64::total_cmp);
        println!("{:.1} us a team in the best round, {:.1} in the middle one", each[0], each[rounds / 2]);
        return;
    }
    for (line, team) in lines.iter().zip(&teams) {
        println!("F {line}");
        match run_team(team, true) {
            Err(why) => println!("E {why}"),
            Ok(run) => {
                run.log.iter().for_each(|l| println!("{l}"));
                let sections: Vec<String> = run.sections.iter().map(f64::to_string).collect();
                let er: Vec<String> = run.er.iter().map(|(worn, need)| format!("{worn:.6}/{need:.6}")).collect();
                let (dps, seconds) = (run.dps, run.seconds);
                println!("T {dps} {seconds} {} er {} n {}", sections.join(","), er.join(" "), run.hits);
                println!("S {}", run.by_source.iter().map(f64::to_string).collect::<Vec<_>>().join(" "));
            }
        }
    }
}
