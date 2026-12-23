pub mod catalog;
pub mod pack;
#[cfg(not(target_arch = "wasm32"))]
pub mod precompute;
pub mod report;
pub mod request;

use serde_json::{Value, json};

use crate::solve::breakplan::break_plan;
use crate::solve::rows;
use crate::solve::search::Search;
use crate::solve::team::Fights;

// For `"catalog": true` all there is to pick from, for `"trace": true` a fight, its picks the build. Else
// `{"team": [[loadout id, main DPS], ...], "filters": {...}, "picks": null, "listed": true}`, answered as packed rows.
pub fn solve(asked: &str, progress: &mut dyn FnMut(f64)) -> String {
    let answered = || -> request::Asked<Value> {
        let asked: Value = serde_json::from_str(asked).map_err(|e| e.to_string())?;
        if asked["catalog"] == true {
            return Ok(catalog::catalog());
        }
        if asked["trace"] == true {
            let builds = request::builds(&asked)?;
            let holds = break_plan(&builds);
            let run = Fights { holds: holds.as_deref(), traced: true, ..Fights::default() }.run(&builds)?;
            return Ok(report::report(run.traced.as_ref().unwrap()));
        }
        let (team, filters) = (request::team(&asked["team"])?, request::filters(&asked["filters"])?);
        let known = if asked["picks"].is_null() { None } else { Some(request::picks(&asked["picks"])?) };
        let solved = rows::solve(&mut Search::new(&team, &filters), known, asked["listed"] != false, progress);
        Ok(pack::packed(&team, &solved))
    };
    let answer = { answered }().unwrap_or_else(|why| json!({ "error": why }));
    answer.to_string()
}
