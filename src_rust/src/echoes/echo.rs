use crate::engine::prelude::*;

const STAND_UP: i32 = 10;
const ECHO_CAST: Action = Action { cast: Cast::Echo, kind: Some(ECHO), cast_priority: Some(5), ..ACTION };

// The resonator turns into it. `morph`: the first frame anything but a dodge comes out, where not its end.
pub const fn transform(end: i32, morph: Option<i32>) -> Action {
    let arrival = match morph {
        Some(at) => at,
        None if end > STAND_UP => end - STAND_UP,
        None => 0,
    };
    let field = if end > arrival + STAND_UP { end } else { arrival + STAND_UP };
    let morph = if morph.is_some() { morph } else { Some(end) };
    Action {
        end_skill: Some(end),
        field_frames: Some(field),
        blocks: Blocks { morph, arrival: Some(arrival), ..BLOCKS },
        ..ECHO_CAST
    }
}
pub const PSEUDO_TRANSFORM: Action = Action { end_skill: Some(33), anim_priority: Some(&[(0, 5)]), ..ECHO_CAST };
pub const SUMMON: Action = Action {
    end_skill: Some(12),
    anim_priority: Some(&[(0, 8)]),
    cast_priority: Some(1),
    keeps_chain: true,
    pace: Some(Pace::Summon),
    ..ECHO_CAST
};
pub const INSTA_SUMMON: Action = Action { end_skill: Some(0), ..SUMMON };
// An echo's bullet: when it lands, when it is sure to, its motion value and its energy.
pub const fn blow(at: i32, commit: i32, mv: f64, energy: &'static [(Kind, f64)]) -> Bullet {
    Bullet { at: At::Frame(at), commit: Some(commit), mv: Some(mv), gives: energy, ..BULLET }
}
