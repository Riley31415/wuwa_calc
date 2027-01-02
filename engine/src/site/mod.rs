pub mod catalog;
#[cfg(not(target_arch = "wasm32"))]
pub mod effects;
pub mod json;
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

use std::cell::RefCell;

use serde_json::Value;

use self::json::{Json, Say, json};
use crate::solve::breakplan::break_plan;
use crate::solve::filters::Filters;
use crate::solve::fought::Fought;
use crate::solve::rows;
use crate::solve::search::{Member, Picks, Search};
use crate::solve::team::Fights;

const MOST_KEPT: usize = 200;

struct Latest {
    team: Vec<Member>,
    fights: Fought,
}
thread_local! {
    static LATEST: RefCell<Option<Latest>> = const { RefCell::new(None) };
}

// One JSON request, one JSON answer, `{"error": why}` where it can't be met. The fights of the team last asked for are
// kept for its next request, up to `MOST_KEPT` of them: an answer never turns on what was asked before.
pub fn solve(asked: &str, progress: &mut dyn FnMut(f64)) -> String {
    let reply = || -> request::Asked<Json> {
        let asked: Value = serde_json::from_str(asked).map_err(|e| e.to_string())?;
        if asked["catalog"] == true {
            return Ok(catalog::catalog().json());
        }
        let team = request::team(&asked["team"])?;
        let latest = LATEST.take().filter(|latest| latest.team == team);
        let fights = latest.map(|latest| latest.fights).unwrap_or_default();
        let mut search = Search::after(&team, &Filters::default(), fights);
        let answer = answered(&asked, &mut search, progress);
        let fights = search.fights;
        if fights.played_fights() <= MOST_KEPT {
            LATEST.set(Some(Latest { team, fights }));
        }
        answer
    };
    let answer = { reply }().unwrap_or_else(|why| json!({ "error": why }).json());
    answer.text()
}
fn answered(asked: &Value, search: &mut Search, progress: &mut dyn FnMut(f64)) -> request::Asked<Json> {
    let team = search.team;
    let picks = |of: &Value| request::picks(of, team);
    if asked["trace"] == true {
        return traced(search, picks(&asked["picks"])?);
    }
    let solved = if let Some(builds) = asked["builds"].as_array() {
        scored::scored(search, builds.iter().map(picks).collect::<request::Asked<_>>()?)
    } else if let Some(who) = asked["mainstatsOf"].as_u64() {
        let who = request::place("mainstatsOf", who as usize, team.len(), "the team")?;
        let builds = scored::on_mainstats(search, &picks(&asked["picks"])?, who)?;
        scored::scored(search, builds)
    } else {
        let filters = request::filters(&asked["filters"])?;
        let known = if asked["picks"].is_null() { None } else { Some(picks(&asked["picks"])?) };
        *search = Search::after(team, &filters, std::mem::take(&mut search.fights));
        rows::solve(search, known, asked["listed"] != false, progress)
    };
    Ok(pack::packed(team, &solved))
}

// A fight press by press, with its score as a row has it.
fn traced(search: &mut Search, picks: Picks) -> request::Asked<Json> {
    let builds = search.builds(&picks);
    let scored = search.fought(&picks).map_err(|failed| failed.why)?;
    let holds = break_plan(&builds, &mut search.fights);
    let run = Fights { holds: &holds, traced: true, ..Fights::default() }.replayed(&builds, &scored)?;
    let row = rows::Row::new(search, picks, Ok(run));
    let score = pack::packed_row(search.team, &row);
    row.run.map(|run| report::report(&run, &builds, score))
}
