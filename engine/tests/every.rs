use phrololab::resonators::teams::{TEAMS, Team};
use phrololab::solve::every::{Every, Price, every};
use phrololab::solve::filters::Filters;
use phrololab::solve::fought::Fought;
use phrololab::solve::loadout::Pick;
use phrololab::solve::search::{Bare, Search, fitted, product, standard_weapon};
use phrololab::solve::team::{Build, run_team};

fn named(names: [&str; 3]) -> &'static Team {
    let is_it = |team: &&Team| team.members.iter().map(|m| m.of.resonator.name).eq(names);
    TEAMS.iter().find(is_it).unwrap_or_else(|| panic!("no team of {names:?}"))
}
// Every way to dress a team at these prices, each tried by itself: the best that leaves nobody short, or of all.
fn best_by_hand(search: &Search, prices: &[&Price]) -> Option<(bool, f64)> {
    let ways = |(who, price): (usize, &&Price)| -> Vec<Build> {
        let of = search.team[who].of;
        let weapon = if price.rank > 0 { 0 } else { standard_weapon(of) };
        let (sequence, matrix, refinement) = (price.sequence, price.matrix, price.rank.max(1) - 1);
        let sets = search.sets(who).into_iter();
        let rotations = 0..of.kit().sets[0].rotations[sequence].len();
        let pick = |set, rotation| Pick { weapon, refinement, set, sequence, rotation, matrix, ..Pick::default() };
        sets.flat_map(|set| rotations.clone().map(move |on| (of, fitted(of, pick(set, on))))).collect()
    };
    let teams = product(&prices.iter().enumerate().map(ways).collect::<Vec<_>>());
    let mut fought = Fought::default();
    teams.iter().for_each(|team| fought.expect(team));
    let mut best = None;
    for team in teams.iter().filter(|team| search.goes_together(team)) {
        let Ok(scored) = fought.score(team) else { continue };
        let mut all = (true, 0.0);
        for (who, &(of, pick)) in team.iter().enumerate() {
            let offered = Bare::new(of, pick).offered(of, pick, scored.needs[who]);
            let (mainstat, fills) = Bare::best(&offered, |mainstat| scored.dealt(who, mainstat)).unwrap();
            all = (all.0 && fills, all.1 + scored.dealt(who, mainstat));
        }
        let found = (all.0, all.1 / scored.seconds);
        best = best.filter(|best| *best >= found).or(Some(found));
    }
    best
}
// A price's hits are summed before they are rounded, which moves a team's damage by less than this share.
const ROUNDING: f64 = 1e-4;

fn assert_near(found: f64, exact: f64, of: f64, what: &str) {
    assert!((found - exact).abs() <= of * ROUNDING, "{what}: {found} for {exact}");
}
fn assert_best(names: [&str; 3]) {
    let team = named(names);
    let filters = Filters::default();
    let search = Search::new(&team.members, &filters);
    let Every { prices, best } = every(&search);
    // A step with no factor in common with the count goes through all kinds of them.
    for at in (0..best.len()).step_by(best.len() / 12 | 1) {
        let mut rest = at;
        let mut own: Vec<&Price> = Vec::new();
        for all in prices.iter().rev() {
            own.push(&all[rest % all.len()]);
            rest /= all.len();
        }
        own.reverse();
        let (found, by_hand) = (best[at].as_ref(), best_by_hand(&search, &own));
        let what = format!("{names:?} at {own:?}");
        assert_eq!(found.map(|best| best.fills), by_hand.map(|(fills, _)| fills), "{what}");
        let (Some(found), Some((_, dps))) = (found, by_hand) else { continue };
        assert_near(found.dps, dps, dps, &what);
        let worn: Vec<Build> = team.members.iter().zip(&found.picks).map(|(m, &pick)| (m.of, pick)).collect();
        let own = run_team(&worn, false).unwrap();
        assert_near(found.dps, own.dps(), own.dps(), &what);
        let sources = own.by_source();
        let total = sources.iter().map(|(_, dealt)| dealt).sum();
        for (source, &dealt) in found.dealt.iter().chain([&found.breaks]).enumerate() {
            let own = sources.iter().find(|(of, _)| *of == source).map_or(0.0, |(_, dealt)| *dealt);
            assert_near(dealt, own, total, &what);
        }
    }
}
#[test]
fn every_price_has_its_best_build() {
    assert_best(["Baizhi", "Aalto", "Cartethyia"]);
    assert_best(["Lily", "Jianxin", "Xiangli Yao"]);
}
#[test]
fn every_price_has_its_best_build_where_weapons_give_concerto() {
    assert_best(["Lucielle", "Sanhua", "Anna"]);
}
#[test]
fn every_price_has_its_best_build_where_tune_breaks_are_planned() {
    assert_best(["Mornye", "Lynae", "Electro Rover"]);
}
