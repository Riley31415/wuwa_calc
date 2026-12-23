use phrololab::resonators::LOADOUTS;
use phrololab::solve::breakplan::break_plan;
use phrololab::solve::loadout::Pick;
use phrololab::solve::team::{Build, Fights, Run, run_team};

// A xorshift, so that a run repeats.
struct Dice(u64);
impl Dice {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}
fn any_team(dice: &mut Dice) -> Vec<Build> {
    let mut team: Vec<Build> = Vec::new();
    while team.len() < 3 {
        let of = LOADOUTS[dice.below(LOADOUTS.len())];
        if team.iter().any(|(other, _)| std::ptr::eq(other.resonator, of.resonator)) {
            continue;
        }
        let set = dice.below(of.sets.len());
        let mains: Vec<usize> = of.fitting(set).collect();
        let weapon = dice.below(of.weapons.len());
        let sequence = 6 - dice.below(7 - of.min_sequence());
        let rotations = of.kit().sets[set].rotations[sequence].len();
        team.push((
            of,
            Pick {
                weapon,
                refinement: dice.below(of.weapons[weapon].len()),
                set,
                mainstat: mains[dice.below(mains.len())],
                sequence,
                rotation: dice.below(rotations),
                matrix: false,
                high_subs: dice.below(5) == 0,
            },
        ));
    }
    team
}
#[test]
fn a_rated_mainstat_deals_what_its_own_fight_does() {
    let mut dice = Dice(0x9e3779b97f4a7c15);
    let mut fought = 0;
    for _ in 0..500 {
        let team = any_team(&mut dice);
        let holds = break_plan(&team);
        let Ok(run) = Fights { holds: holds.as_deref(), rated: true, ..Fights::default() }.run(&team) else { continue };
        let who = dice.below(3);
        let mut other = team.clone();
        other[who].1.mainstat = dice.below(team[who].0.kit().mainstats.len());
        let played = run_team(&other, false).expect("the same fight");
        let picks: Vec<Pick> = other.iter().map(|&(_, pick)| pick).collect();
        let rated = run.on(&picks);
        let told =
            |run: &Run| (run.by_source(), run.sections.iter().map(|s| s.damage).collect::<Vec<_>>(), run.er.clone());
        assert_eq!(
            told(&rated),
            told(&played),
            "{:?}",
            other.iter().map(|(of, pick)| (of.id, pick)).collect::<Vec<_>>()
        );
        fought += 1;
    }
    assert!(fought > 50, "{fought} fights");
}
