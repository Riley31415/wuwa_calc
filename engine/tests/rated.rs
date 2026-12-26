use phrololab::resonators::LOADOUTS;
use phrololab::solve::fought::Fought;
use phrololab::solve::loadout::Pick;
use phrololab::solve::team::{Build, Run, run_team};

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
// On another mainstat, weapon, Matrix and sonatas, and at another sequence: each that goes with the same main echo and
// rotation.
fn worn_otherwise(dice: &mut Dice, team: &[Build]) -> Vec<Build> {
    let mut other = |&(of, pick): &Build| {
        let same_echo = |&set: &usize| std::ptr::eq(of.sets[set].mainslot, of.sets[pick.set].mainslot);
        let sets: Vec<usize> = (0..of.sets.len()).filter(same_echo).collect();
        let (set, weapon) = (sets[dice.below(sets.len())], dice.below(of.weapons.len()));
        let mains: Vec<usize> = of.fitting(set).collect();
        let (refinement, mainstat) = (dice.below(of.weapons[weapon].len()), mains[dice.below(mains.len())]);
        let written = &of.kit().written;
        let number = written[pick.sequence][pick.rotation];
        let same_rotation = |sequence: usize| {
            let rotation = written[sequence].iter().position(|&other| other == number);
            rotation.map(|rotation| (sequence, rotation))
        };
        let levels: Vec<(usize, usize)> = (0..written.len()).filter_map(same_rotation).collect();
        let (sequence, rotation) = levels[dice.below(levels.len())];
        let matrix = of.resonator.matrix.is_some() && dice.below(2) == 0;
        (of, Pick { weapon, refinement, set, mainstat, sequence, rotation, matrix, ..pick })
    };
    team.iter().map(&mut other).collect()
}
fn assert_alike(shared: &Run, own: &Run, build: &[Build]) {
    let told = |run: &Run| (run.by_source(), run.sections.iter().map(|s| s.damage).collect::<Vec<_>>());
    let build = || build.iter().map(|(of, pick)| (of.id, pick)).collect::<Vec<_>>();
    assert_eq!(told(shared), told(own), "{:?}", build());
    let near = shared.er.iter().zip(&own.er).all(|(a, b)| (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9);
    assert!(near, "{:?} against {:?}: {:?}", shared.er, own.er, build());
}
#[test]
fn a_build_deals_in_a_shared_fight_what_it_does_in_its_own() {
    let mut dice = Dice(0x9e3779b97f4a7c15);
    let mut alike = 0;
    for _ in 0..500 {
        let team = any_team(&mut dice);
        let builds: Vec<Vec<Build>> = (0..4).map(|_| worn_otherwise(&mut dice, &team)).collect();
        let mut fought = Fought::default();
        builds.iter().for_each(|build| fought.expect(build));
        for build in &builds {
            let picks: Vec<Pick> = build.iter().map(|&(_, pick)| pick).collect();
            match (fought.score(build), run_team(build, false)) {
                (Ok(shared), Ok(own)) => {
                    assert_alike(&shared.on(&picks), &own, build);
                    alike += 1;
                }
                (shared, own) => assert_eq!(shared.err(), own.err()),
            }
        }
    }
    assert!(alike > 50, "{alike} builds");
}
