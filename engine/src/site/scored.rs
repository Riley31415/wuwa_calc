use crate::echoes::substats::{ALL, Sub};
use crate::engine::fight::Fight;
use crate::engine::stats::{self, Landed, Row as Stats, StatLine};
use crate::solve::loadout::Pick;
use crate::solve::rows::{Row, Solved};
use crate::solve::search::{Picks, Search};
use crate::solve::team::{Build, Run};

// Each of these builds as it is, nothing about it searched for.
pub fn scored(search: &mut Search, builds: Vec<Picks>) -> Solved {
    builds.iter().for_each(|picks| search.expect(picks));
    let row = |picks: Picks| {
        let run = search.played(&picks);
        Row::new(search, picks, run)
    };
    Solved { rows: builds.into_iter().map(row).collect(), ..Solved::default() }
}
// A build on every mainstat one of its members may take, the best first.
pub fn on_mainstats(search: &mut Search, picks: &[Pick], who: usize) -> Result<Vec<Picks>, String> {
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
    let of_member = |(who, &(of, pick)): (usize, &Build)| {
        let own = pick.echoes(of, pick.spread(of).tier(pick.er_rolls(of, run.er[who].1))).collect::<Vec<_>>();
        let hits: Vec<_> = f.hits.iter().filter(|hit| f.alike[hit.alike].who == who && f.counts(hit, end)).collect();
        let dealt = |lines: &[StatLine]| -> f64 {
            let one = |hit: &&Landed| {
                let alike = &f.alike[hit.alike];
                let paid = f.paid(alike);
                let row = paid.on(&paid.turned(), &Stats::paid(paid.row.word, lines));
                stats::dealt(alike.scaling, hit.mv, &row).average()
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
