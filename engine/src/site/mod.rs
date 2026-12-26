pub mod catalog;
#[cfg(not(target_arch = "wasm32"))]
pub mod kept;
#[cfg(not(target_arch = "wasm32"))]
pub mod kits;
pub mod pack;
#[cfg(not(target_arch = "wasm32"))]
pub mod precompute;
#[cfg(not(target_arch = "wasm32"))]
pub mod reach;
pub mod report;
pub mod request;
pub mod scored;
#[cfg(not(target_arch = "wasm32"))]
pub mod states;

use serde_json::{Value, json};

use crate::solve::breakplan::break_plan;
use crate::solve::filters::Filters;
use crate::solve::fought::Fought;
use crate::solve::rows;
use crate::solve::search::{Picks, Search, Team};
use crate::solve::team::Fights;

// Every request is in docs/rust.md # what a page asks.
pub fn solve(asked: &str, progress: &mut dyn FnMut(f64)) -> String {
    let answered = || -> request::Asked<Value> {
        let asked: Value = serde_json::from_str(asked).map_err(|e| e.to_string())?;
        if asked["catalog"] == true {
            return Ok(catalog::catalog());
        }
        let team = request::team(&asked["team"])?;
        if asked["trace"] == true {
            return traced(&team, request::picks(&asked["picks"])?);
        }
        if let Some(builds) = asked["builds"].as_array() {
            let builds = builds.iter().map(request::picks).collect::<request::Asked<Vec<_>>>()?;
            return Ok(pack::packed(&team, &scored::scored(&team, builds)));
        }
        if let Some(who) = asked["mainstatsOf"].as_u64() {
            let builds = scored::on_mainstats(&team, &request::picks(&asked["picks"])?, who as usize)?;
            return Ok(pack::packed(&team, &scored::scored(&team, builds)));
        }
        let filters = request::filters(&asked["filters"])?;
        let known = if asked["picks"].is_null() { None } else { Some(request::picks(&asked["picks"])?) };
        let solved = rows::solve(&mut Search::new(&team, &filters), known, asked["listed"] != false, progress);
        Ok(pack::packed(&team, &solved))
    };
    let answer = { answered }().unwrap_or_else(|why| json!({ "error": why }));
    answer.to_string()
}

// A fight press by press, with its score as a row has it.
fn traced(team: &Team, picks: Picks) -> request::Asked<Value> {
    let search = Search::new(team, &Filters::default());
    let builds = search.builds(&picks);
    let holds = break_plan(&builds, &mut Fought::default());
    let run = Fights { holds: holds.as_deref(), traced: true, ..Fights::default() }.run(&builds)?;
    let mut answer = report::report(&run, &builds);
    answer["score"] = pack::packed_row(team, &scored::row(&search, Ok(run), picks));
    Ok(answer)
}
