use crate::engine::prelude::*;

static CONCERTO_GAP: Gear = Gear { duration: Duration::Frames(60 * 20), ..BUFF };
pub fn concerto_on(f: &mut Fight, cast: Cast, amount: f64) {
    if f.casting(cast) && !f.is_held(&CONCERTO_GAP) {
        f.add_gain(&Gain { concerto: amount, ..GAIN });
        f.apply(&CONCERTO_GAP, 1);
    }
}

static WINDOW: Gear =
    Gear { duration: Duration::Frames(60 * 10), lost_on_swap: true, lost_with_it: &[&COUNTED, &ECHOES], ..BUFF };
static WINDOW_GAP: Gear = Gear { duration: Duration::Frames(60 * 10), ..BUFF };
static COUNTED: Gear = Gear { max_stacks: 2, ..BUFF };
static ECHOES: Gear = BUFF;
pub fn stack_per_echo(f: &mut Fight, stacks: G) {
    if (f.casting(Cast::Intro) || f.casting(Cast::Basic)) && !f.is_held(&WINDOW_GAP) {
        f.apply(&WINDOW, 1);
        f.apply(&WINDOW_GAP, 1);
    }
    let counts = f.casting(Cast::Echo) && f.is_held(&WINDOW) && f.stacks_of(&COUNTED) < 2;
    if counts && f.first_echo(&ECHOES) {
        f.apply(&COUNTED, 1);
        f.apply(stacks, 1);
    }
}
