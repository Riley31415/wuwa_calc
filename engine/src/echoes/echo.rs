use crate::engine::prelude::*;

pub const STAND_UP: i32 = 10;
const ECHO_CAST: Action = Action { cast: Cast::Echo, input: Input::Echo, kind: ECHO, cast_priority: 5, ..ACTION };

// The resonator turns into it. `morph`: the first frame anything but a dodge comes out, where not its end.
pub const fn transform(end: i32, morph: Option<i32>) -> Action {
    let arrival = match morph {
        Some(at) => at,
        None if end > STAND_UP => end - STAND_UP,
        None => 0,
    };
    let field = if end > arrival + STAND_UP { end } else { arrival + STAND_UP };
    let morph = if let Some(at) = morph { at } else { end };
    Action {
        end_skill: Some(end),
        field_frames: Some(field),
        blocks: [(Block::Morph, morph), (Block::Arrival, arrival), BLOCKS[2]],
        ..ECHO_CAST
    }
}
pub const PSEUDO_TRANSFORM: Action = Action { end_skill: Some(33), anim_priority: &[(0, 5)], ..ECHO_CAST };
pub const SUMMON: Action = Action {
    end_skill: Some(12),
    anim_priority: &[(0, 8)],
    cast_priority: 1,
    keeps_chain: true,
    pace: Pace::Summon,
    ..ECHO_CAST
};
pub const INSTA_SUMMON: Action = Action { end_skill: Some(0), ..SUMMON };
// An echo's bullet: when it lands, when it is sure to, its motion value and its energy.
pub const fn blow(at: i32, commit: i32, mv: f64, energy: &'static [(Kind, f64)]) -> Bullet {
    Bullet { at: At::Frame(at), commit: Some(commit), mv: Some(mv), gives: energy, ..BULLET }
}
// What it gives that many frames into its cast.
pub fn gives_at(cast: &mut Action, at: i32, gives: &'static [Change]) {
    let mark = Bullet { at: At::Frame(at), commit: Some(0), element: NONE, kind: NONE, at_hit: gives, ..BULLET };
    cast.bullets = [&[mark], cast.bullets].concat().leak();
}
// Its cast readies `$ready`: on each Outro while it lasts, whoever comes in is handed the rows after it.
macro_rules! readies_outro {
    ($edit:ident, $name:literal, $of:ident, $ready:literal => $given:literal $(, $also:literal)*; $stat:expr) => {
        fn $edit(_: &mut Mainslot, casts: &mut Vec<Action>) {
            static OUTRO: Effect = Effect {
                name: concat!($name, " (outro)"),
                rows: rows(&[buff($given) $(, buff($also))*]),
                duration: $of.lasts($given),
                stats: &[$stat],
                ..BUFF
            };
            static READY: Effect = Effect {
                name: $name,
                rows: rows(&[buff($ready)]),
                duration: $of.lasts($ready),
                grants: &[Change { when: Trigger::Cast(&[Cast::Outro]), gives: &[next(&OUTRO)], ..CHANGE }],
                ..BUFF
            };
            casts[0].effect.at_cast = const { &[Change { gives: &[own(&READY)], ..CHANGE }] };
        }
    };
}
pub(super) use readies_outro;
