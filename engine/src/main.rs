use std::path::Path;
use std::time::Instant;
use std::{env, fs, process, thread};

use phrololab::resonators::loadout;
use phrololab::resonators::teams::TEAMS;
use phrololab::site::kept::Kept;
use phrololab::site::precompute::{self, Precomputed};
use phrololab::site::states::{self, State};
use phrololab::site::{self, kits};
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

// Writes the folder the site reads its solves from; 1 where some team has no build.
fn precomputed(folder: &Path, states: &[State], stamp: &str, kept: Option<&String>) -> i32 {
    let started = Instant::now();
    let kept = kept.map(|folder| Kept::new(folder.into()));
    let threads = thread::available_parallelism().map_or(1, |n| n.get());
    let Precomputed { files, reused } = precompute::precompute(threads, states, kept.as_ref(), &|done, all| {
        if done % 50 == 0 || done == all {
            eprintln!("{done}/{all} teams  {:.0}s", started.elapsed().as_secs_f64());
        }
    });
    println!("{reused} teams kept from earlier runs, {} solved", TEAMS.len() - reused);
    if !env!("FEATURES").is_empty() {
        println!("features: {}", env!("FEATURES"));
    }
    fs::create_dir_all(folder).expect("a folder to write to");
    let write = |name: &str, of: &str| fs::write(folder.join(name), of).expect("a file to write");
    write("index.json", &precompute::index(&files, stamp).to_string());
    for f in &files {
        write(&format!("{}.json", f.name), &f.solves);
        println!("{:16} {:4} solves {:6} rows", f.name, f.teams, f.rows);
    }
    let errors: Vec<_> = files.iter().flat_map(|f| f.errors.iter().map(|(team, why)| (&f.name, team, why))).collect();
    errors.iter().for_each(|(state, team, why)| println!("{team} ({state}): {why}"));
    println!("{} errors", errors.len());
    i32::from(!errors.is_empty())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.get(1).is_some_and(|mode| mode == "kits") {
        println!("{}", kits::kits());
        return;
    }
    let code = run(&args);
    #[cfg(feature = "shadow")]
    phrololab::engine::shadow::write();
    process::exit(code);
}
fn run(args: &[String]) -> i32 {
    let [_, mode, builds, rest @ ..] = args else {
        eprintln!(
            "phrololab trace <builds>\nphrololab bench <builds> [rounds]\nphrololab solve <requests>\n\
             phrololab precompute <folder> [stamp] [kept solves]\n\
             phrololab precompute <folder> --states <state> ...\nphrololab kits"
        );
        return 2;
    };
    if mode == "precompute" {
        let folder = Path::new(builds);
        return match rest {
            [flag, names @ ..] if flag == "--states" => match states::named(names) {
                Ok(states) => precomputed(folder, &states, "", None),
                Err(why) => {
                    eprintln!("{why}");
                    2
                }
            },
            _ => precomputed(folder, &states::states(), rest.first().map_or("", String::as_str), rest.get(1)),
        };
    }
    let text = fs::read_to_string(builds).expect("a file of builds");
    let lines: Vec<&str> = text.lines().filter_map(|l| l.strip_prefix("F ")).collect();
    if mode == "solve" {
        text.lines().for_each(|l| println!("{}", site::solve(l, &mut |_| ())));
        return 0;
    }
    let teams: Vec<_> = lines.iter().map(|l| build(l).unwrap_or_else(|| panic!("{l}: no such loadout"))).collect();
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
        return 0;
    }
    for (line, team) in lines.iter().zip(&teams) {
        println!("F {line}");
        match run_team(team, true) {
            Err(why) => println!("E {why}"),
            Ok(run) => {
                run.log.iter().for_each(|l| println!("{l}"));
                let sections: Vec<String> = run.sections.iter().map(|s| s.damage.to_string()).collect();
                let er: Vec<String> = run.er.iter().map(|(worn, need)| format!("{worn:.6}/{need:.6}")).collect();
                let (dps, seconds) = (run.dps(), run.seconds);
                println!("T {dps} {seconds} {} er {} n {}", sections.join(","), er.join(" "), run.hits);
            }
        }
    }
    0
}
