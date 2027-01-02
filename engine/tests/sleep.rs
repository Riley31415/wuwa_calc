use phrololab::engine::fight::Member;
use phrololab::engine::prelude::*;
use phrololab::resonators::LOADOUTS;

const FORM: Rows = rows(&[buff(1)]);
static FIRED: Effect = Effect { max_stacks: 99, ..BUFF };
static GIVES_FORM: Effect = Effect { rows: FORM, ..BUFF };
const STEADY: Effect = Effect { stats: &[(BonusAtk, 10.0, ANY)], ..BUFF };

const EVERY_SECOND: Tick = Tick { every: Every::Frames(60), fire: Fire::Now(|f| f.apply(&FIRED, 1)), ..TICK };
const ON_FIELD_ALONE: Effect = Effect { sleeps: sleeps(&[ON_FIELD]), tick: Some(EVERY_SECOND), ..STEADY };
static RUNS_ON: Effect = Effect { duration: Duration::Frames(600), ..ON_FIELD_ALONE };
static RESTARTS: Effect =
    Effect { sleeps: Sleeps { waking: Waking::Restarts, ..ON_FIELD_ALONE.sleeps }, ..ON_FIELD_ALONE };
static AT_ONCE_AWAKE: Effect =
    Effect { sleeps: Sleeps { waking: Waking::AtOnce, ..ON_FIELD_ALONE.sleeps }, ..ON_FIELD_ALONE };
static FIRST_AT_ONCE: Effect = Effect { tick: Some(Tick { first: Some(AT_ONCE), ..EVERY_SECOND }), ..ON_FIELD_ALONE };
static OUT_OF_FORM: Effect = Effect { sleeps: sleeps(&[ask(Asks::NoneOf(FORM))]), rows: rows(&[buff(2)]), ..STEADY };
static AFTER_THAT: Effect = Effect { sleeps: sleeps(&[ask(Asks::Any(rows(&[buff(2)])))]), ..STEADY };
static LEFT_ON_SWAP: Effect = Effect { lost_at_cast: Trigger::Always, ..ON_FIELD_ALONE };

fn fight() -> Fight {
    let of = LOADOUTS[0].resonator;
    let moves: &'static Moves = Box::leak(Box::new(Moves::new(of, LOADOUTS[0].sets[0].mainslot)));
    let mut f = Fight::new((0..3).map(|_| Member::new(of, moves, Vec::new())).collect(), 0, Fight::default());
    f.set_field(Some(0));
    f
}
fn play(f: &mut Fight, frames: i32) {
    let from = f.clock.game;
    f.run_ticks(from, from + frames, 0, from);
    f.clock.set(from + frames);
}
fn fired_of(effect: E) -> [i32; 3] {
    let mut f = fight();
    f.apply(effect, 1);
    [(0, 90), (1, 60), (0, 90)].map(|(on, frames)| {
        f.set_field(Some(on));
        play(&mut f, frames);
        f.stacks_on(0, &FIRED)
    })
}

#[test]
fn asleep_it_pays_nothing_and_its_time_runs_on() {
    let mut f = fight();
    f.apply(&RUNS_ON, 1);
    assert!(f.is_held(&RUNS_ON) && f.pool(0).phases() & phase::STEADY != 0);
    f.set_field(Some(1));
    assert!(!f.is_held(&RUNS_ON) && !f.holds(0, &RUNS_ON) && f.stacks_of(&RUNS_ON) == 1);
    assert!(f.pool(0).phases() & (phase::STEADY | phase::TICK) == 0);
    play(&mut f, 300);
    assert_eq!(f.left(0, &RUNS_ON), Time::frames(300));
    f.set_field(Some(0));
    assert!(f.is_held(&RUNS_ON) && f.pool(0).phases() & phase::STEADY != 0);
    f.set_field(Some(1));
    play(&mut f, 301);
    play(&mut f, 1);
    assert_eq!(f.stacks_of(&RUNS_ON), 0);
}
#[test]
fn waking_does_to_its_ticks_what_the_row_says() {
    // Asleep from 1.5 s to 2.5 s, and played on to 4 s.
    assert_eq!(fired_of(&RUNS_ON), [1, 1, 3]);
    assert_eq!(fired_of(&RESTARTS), [1, 1, 2]);
    assert_eq!(fired_of(&AT_ONCE_AWAKE), [1, 1, 3]);
    let mut f = fight();
    f.apply(&AT_ONCE_AWAKE, 1);
    f.set_field(Some(1));
    play(&mut f, 90);
    f.set_field(Some(0));
    play(&mut f, 2);
    assert_eq!(f.stacks_of(&FIRED), 1);
}
#[test]
fn a_first_tick_at_once_is_only_for_one_awake() {
    let mut f = fight();
    f.apply(&FIRST_AT_ONCE, 1);
    play(&mut f, 30);
    assert_eq!(f.stacks_of(&FIRED), 1);
    let mut f = fight();
    f.set_field(Some(1));
    f.apply(&FIRST_AT_ONCE, 1);
    f.set_field(Some(0));
    play(&mut f, 59);
    assert_eq!(f.stacks_of(&FIRED), 0);
    play(&mut f, 2);
    assert_eq!(f.stacks_of(&FIRED), 1);
}
#[test]
fn one_that_falls_asleep_takes_what_it_gives_along() {
    let mut f = fight();
    f.apply(&OUT_OF_FORM, 1);
    f.apply(&AFTER_THAT, 1);
    assert!(f.is_held(&OUT_OF_FORM) && f.is_held(&AFTER_THAT));
    f.apply_on(f.team(), &GIVES_FORM, 1);
    assert!(!f.is_held(&OUT_OF_FORM) && !f.is_held(&AFTER_THAT));
    f.revoke_on(f.team(), &GIVES_FORM);
    assert!(f.is_held(&OUT_OF_FORM) && f.is_held(&AFTER_THAT));
}
#[test]
fn the_teams_is_awake_for_whoever_has_what_it_asks() {
    let mut f = fight();
    f.apply_on(f.team(), &RUNS_ON, 1);
    let works = |f: &Fight| [0, 1, 2].map(|who| f.holds(who, &RUNS_ON));
    assert_eq!(works(&f), [true, false, false]);
    f.set_field(Some(2));
    assert_eq!(works(&f), [false, false, true]);
}
#[test]
fn a_press_counts_the_stacks_of_what_is_awake_alone() {
    static ONE: Action = Action { input: Input::Skill, stacks: &[StackNeed::Least(&RUNS_ON, 1)], ..ACTION };
    static NONE: Action = Action { input: Input::Skill, stacks: &[StackNeed::Most(&RUNS_ON, 0)], ..ACTION };
    let mut f = fight();
    f.apply(&RUNS_ON, 1);
    let open = |f: &Fight| [&ONE, &NONE].map(|press| f.open(press, f.view(0)));
    assert_eq!(open(&f), [true, false]);
    f.set_field(Some(1));
    assert_eq!(open(&f), [false, true]);
}
#[test]
fn what_ends_it_ends_it_asleep() {
    let mut f = fight();
    f.apply(&LEFT_ON_SWAP, 1);
    f.set_field(Some(1));
    let held = f.pool(0).held()[0];
    assert!(held.phases & phase::CAST != 0 && held.phases & phase::ASLEEP != 0);
    held.effect.end(&mut f, phase::CAST);
    assert_eq!(f.stacks_of(&LEFT_ON_SWAP), 0);
}
#[test]
fn the_enemys_works_while_its_giver_has_what_it_asks() {
    static MARK: Effect = Effect { sleeps: sleeps(&[GIVER_ON_FIELD]), ..STEADY };
    let mut f = fight();
    f.apply_on(f.enemy(), &MARK, 1);
    let works = |f: &Fight| [0, 1, 2].map(|who| f.holds(who, &MARK));
    assert_eq!(works(&f), [true; 3]);
    f.set_field(Some(1));
    assert_eq!(works(&f), [false; 3]);
    f.set_field(Some(0));
    assert_eq!(works(&f), [true; 3]);
}
#[test]
fn what_it_needs_to_stay_takes_it_along_for_good() {
    static IN_FORM: Effect = Effect { stays: &[ask(Asks::Any(FORM))], rows: rows(&[buff(2)]), ..STEADY };
    static WITH_THAT: Effect = Effect { stays: &[ask(Asks::Any(rows(&[buff(2)])))], ..STEADY };
    let mut f = fight();
    let up = |f: &Fight| [&IN_FORM, &WITH_THAT].map(|effect| f.stacks_of(effect));
    f.apply(&IN_FORM, 1);
    assert_eq!(up(&f), [0, 0]);
    f.apply_on(f.team(), &GIVES_FORM, 1);
    assert_eq!(up(&f), [0, 0]);
    f.apply(&IN_FORM, 1);
    f.apply(&WITH_THAT, 1);
    assert_eq!(up(&f), [1, 1]);
    f.revoke_on(f.team(), &GIVES_FORM);
    assert_eq!(up(&f), [0, 0]);
}
