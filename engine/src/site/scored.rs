use crate::echoes::substats::{ALL, Sub};
use crate::engine::fight::Fight;
use crate::engine::stats::{self, Cast, Landed, Row as Stats, StatLine};
use crate::solve::filters::Filters;
use crate::solve::loadout::Pick;
use crate::solve::rows::{Row, Solved};
use crate::solve::search::{Picks, Search, Short, Team};
use crate::solve::team::{Build, Run};

// Each of these builds as it is, nothing about it searched for.
pub fn scored(team: &Team, builds: Vec<Picks>) -> Solved {
    let mut search = Search::new(team, &Filters::default());
    builds.iter().for_each(|picks| search.expect(picks));
    let row = |picks: Picks| {
        let run = search.played(&picks);
        row(&search, run, picks)
    };
    Solved { rows: builds.into_iter().map(row).collect(), ..Solved::default() }
}
pub fn row(search: &Search, run: Result<Run, String>, picks: Picks) -> Row {
    let warning = run.as_ref().ok().and_then(|run| warning(search, &picks, run));
    Row { picks, run, warning }
}
fn warning(search: &Search, picks: &[Pick], run: &Run) -> Option<String> {
    picks.iter().enumerate().find_map(|(i, &p)| {
        let of = search.team[i].of;
        let on = format!("{} on {}", of.resonator.name, of.mainstat_name(p.mainstat));
        search.short(i, p, run.er[i].1).map(|short| match short {
            Short::CritRate => format!("{on} shows under their {}% Crit Rate", of.min_crit_rate),
            Short::Energy => format!("{on} cannot fill their Energy bar using {} ER rolls.", p.spread(of).most()),
        })
    })
}
// A build on every mainstat one of its members may take, the best first.
pub fn on_mainstats(team: &Team, picks: &[Pick], who: usize) -> Result<Vec<Picks>, String> {
    let mut search = Search::new(team, &Filters::default());
    let fought = search.fought(picks).map_err(|failed| failed.why)?;
    let on = |mainstat: usize| {
        let mut picks = picks.to_vec();
        picks[who].mainstat = mainstat;
        picks
    };
    Ok(search.ranked(who, picks[who], &fought).into_iter().map(on).collect())
}

// What the fight loses with one roll less of a substat, for each a member could have.
pub fn substat_values(f: &Fight, run: &Run, team: &[Build]) -> Vec<Vec<(Sub, f64, f64)>> {
    let end = (run.seconds * 60.0).round() as i32;
    let counts = |hit: &&Landed| hit.at < end || hit.at == end && f.rows[hit.row].press.cast != Cast::Outro;
    let of_member = |(who, &(of, pick)): (usize, &Build)| {
        let own = pick.echoes(of, pick.spread(of).tier(pick.er_rolls(of, run.er[who].1)));
        let hits: Vec<_> = f.hits.iter().filter(|hit| hit.who == who).filter(counts).collect();
        let dealt = |lines: &[StatLine]| -> f64 {
            let one = |hit: &&Landed| {
                let paid = f.paid(hit);
                let row = paid.on(&paid.turned(), &Stats::paid(paid.row.word, lines));
                stats::dealt(hit.scaling, hit.mv, &row).average()
            };
            hits.iter().map(one).sum()
        };
        let all = dealt(&own);
        let less = |sub: Sub| {
            let (stat, value, tag) = sub.line(pick.high_subs);
            (sub, value, all - dealt(&[&own[..], &[(stat, -value, tag)]].concat()))
        };
        ALL.into_iter().map(less).collect()
    };
    team.iter().enumerate().map(of_member).collect()
}
