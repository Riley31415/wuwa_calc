use super::fight::Fight;
use super::frames::Kind;
use super::gear::*;
use super::stats::*;

// Spent by its holder's Outro, for the next resonator's Intro to pay out.
pub static UNISON: Gear = Gear {
    name: "Unison",
    on_cast: Some(|f| {
        if f.casting(Cast::Outro) {
            f.revoke(&UNISON);
            f.to_next(&UNISON_INTRO);
        }
    }),
    ..BUFF
};
pub static UNISON_INTRO: Gear = UNTIL_INTRO;
pub static UNISON_RESPONSE: Gear = UNTIL_INTRO;
const UNTIL_INTRO: Gear = Gear {
    on_dealt: Some(|f| {
        if f.casting(Cast::Intro) && f.last_hit() {
            f.revoke(f.gear);
        }
    }),
    on_end: Some(|f| {
        if f.casting(Cast::Intro) && f.press.shots.is_empty() {
            f.revoke(f.gear);
        }
    }),
    ..BUFF
};
pub const GAINED_UNISON: Trigger = Trigger::Applied(&[&UNISON]);
pub const UNISON_RESPONDED: Trigger = Trigger::Applied(&[&UNISON_RESPONSE]);
pub fn respond_to_unison(f: &mut Fight) {
    if f.is_held(&UNISON_INTRO) {
        f.apply(&UNISON_RESPONSE, 1);
    }
}
// Asked on a cast.
pub fn consumed_concerto(f: &Fight) -> bool {
    f.press.gives[Kind::Concerto] + f.gained[Kind::Concerto] < 0.0 && !f.casting(Cast::Outro)
}

// Whoever wears this takes part in Unison Boon.
pub static BOON_REACTOR: Gear = BUFF;
pub static UNISON_BOON: Gear = Gear {
    name: "Unison Boon",
    max_stacks: 4,
    duration: Duration::Frames(60 * 30),
    stats: &[(Stat::UniqueAmp2, 3.0, ANY)],
    per_stack: true,
    ..BUFF
};
fn reactors(f: &Fight) -> Vec<usize> {
    (0..f.team()).filter(|&who| f.stacks_on(who, &BOON_REACTOR) > 0).collect()
}
// A stack for everybody the first time under each marker, and a fresh timer after.
pub fn grant_boon(f: &mut Fight, marker: G) {
    let standing = (0..f.team()).any(|who| f.stacks_on(who, &UNISON_BOON) > 0);
    let known = standing && f.is_held(marker);
    let hook: Hook = if known { |f| f.apply(&UNISON_BOON, 0) } else { |f| f.apply(&UNISON_BOON, 1) };
    for who in reactors(f) {
        f.do_as(who, hook);
    }
    if !known {
        f.apply(marker, 1);
    }
}
pub fn take_boon(f: &mut Fight) {
    for who in reactors(f) {
        f.do_as(who, |f| f.remove(&UNISON_BOON, 1));
    }
}
