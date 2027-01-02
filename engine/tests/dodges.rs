use phrololab::engine::fight::Member;
use phrololab::engine::prelude::*;
use phrololab::resonators::LOADOUTS;

#[test]
fn one_dodge_in_the_air_until_a_landing() {
    let of = LOADOUTS.iter().find(|of| of.resonator.name == "Yangyang").unwrap();
    let echo = of.sets[0].mainslot;
    let moves: &'static Moves = Box::leak(Box::new(Moves::new(of.resonator, echo)));
    let basic = *of.resonator.actions.iter().find(|of| of.press().cast == Cast::Basic).unwrap();
    let comes_in = moves.on(Input::SwapIn).iter().find(|p| p.action.cast_position != Midair).unwrap().action;
    let written = [
        rotation![START, *basic, *basic, JUMP, DODGE, DODGE, JUMP, DODGE, DODGE, SWAP],
        rotation![START, *comes_in, DODGE, *basic, SWAP],
    ];
    let rotations = written.map(|words| &*Box::leak(Box::new(Rotation::new(&words, &echo.effect))));
    let member = |_| Member::new(of.resonator, moves, Vec::new());
    let mut f = Fight::new((0..2).map(member).collect(), 0, Fight::default());
    f.play_rotations(&rotations, 1);
    let dodges = f.rows.iter().filter(|row| row.press.cast.is_dodge());
    let dodges: Vec<(usize, Cast)> = dodges.map(|row| (row.who, row.press.cast)).collect();
    let [air, ground] = [Cast::AirDodge, Cast::GroundDodge];
    // The second of each jump waits for the ground, and who comes in there has lost the one she got by then.
    assert_eq!(dodges, [(0, air), (0, ground), (0, air), (0, ground), (1, ground)], "{:?}", f.stop);
}
