use std::cell::{Cell, RefCell};
use std::ops::Range;
use std::sync::LazyLock;

use phrololab::buffs::{B1308, B1403};
use phrololab::engine::action::Made;
use phrololab::engine::fight::Part;
use phrololab::engine::fight::Played;
use phrololab::engine::prelude::*;
use phrololab::engine::rules;
use phrololab::engine::trace::{Moment, Trace};
use phrololab::engine::valid::Verdict;
use phrololab::gear::{Weapons, weapon};
use phrololab::resonators::LOADOUTS;
use phrololab::resonators::glacio::sanhua::SANHUA;
use phrololab::resonators::havoc::phrolova::PHROLOVA;
use phrololab::resonators::teams::TEAMS;
use phrololab::solve::fought::{Fought, Trial};
use phrololab::solve::loadout::{Loadout, Pick};
use phrololab::solve::team::{Build, Fights, Run, averages, run_team};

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
        team.push(any_build(dice, of));
    }
    team
}
fn any_listed(dice: &mut Dice) -> Vec<Build> {
    TEAMS[dice.below(TEAMS.len())].members.iter().map(|member| any_build(dice, member.of)).collect()
}
fn any_build(dice: &mut Dice, of: &'static Loadout) -> Build {
    let set = dice.below(of.sets.len());
    let mains: Vec<usize> = of.fitting(set).collect();
    let weapon = dice.below(of.weapons.len());
    let sequence = 6 - dice.below(7 - of.min_sequence());
    let rotations = of.kit().sets[set].rotations[sequence].len();
    let pick = Pick {
        weapon,
        refinement: dice.below(of.weapons[weapon].len()),
        set,
        mainstat: mains[dice.below(mains.len())],
        sequence,
        rotation: dice.below(rotations),
        matrix: false,
        high_subs: dice.below(5) == 0,
    };
    (of, pick)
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

const LAPSES: Effect =
    Effect { max_stacks: 3, duration: Duration::Frames(100), stats: &[(CritDmg, 60.0, ANY)], ..BUFF };
static CONSTANT: Effect = Effect { worn: true, ..LAPSES };
static STEADY: Effect = LAPSES;
static ASKED: Effect = Effect { when: Trigger::If(|_| true), ..LAPSES };
static STEADY_STACKS: Effect = Effect { per_stack: true, ..LAPSES };
static ASKED_STACKS: Effect = Effect { per_stack: true, when: Trigger::If(|_| true), ..LAPSES };
macro_rules! puts_up {
    ($effect:expr) => {
        LazyLock::new(|| {
            const WORN: Effect = Effect { at_hit: &[Change { gives: &[own(&$effect)], ..CHANGE }], ..PIECE };
            weapon(Rarity::Limited, 21010074, [WORN; 5])
        })
    };
}
static LATER: Effect = LAPSES;
static MADE_UP: [Weapons; 7] = [
    LazyLock::new(|| weapon(Rarity::Limited, 21010074, [PIECE; 5])),
    puts_up!(CONSTANT),
    puts_up!(STEADY),
    puts_up!(ASKED),
    puts_up!(STEADY_STACKS),
    puts_up!(ASKED_STACKS),
    LazyLock::new(|| {
        const WORN: Effect = Effect { at_cast: &[Change { at: 20, gives: &[own(&LATER)], ..CHANGE }], ..PIECE };
        weapon(Rarity::Limited, 21010074, [WORN; 5])
    }),
];
static WEAPONS: [&Weapons; 7] =
    [&MADE_UP[0], &MADE_UP[1], &MADE_UP[2], &MADE_UP[3], &MADE_UP[4], &MADE_UP[5], &MADE_UP[6]];
fn armed(team: &[Build], weapons: &'static [&'static Weapons], weapon: usize, refinement: usize) -> Vec<Build> {
    let (of, pick) = team[0];
    let of: &Loadout = Box::leak(Box::new(Loadout { weapons, made: Made::new(), ..*of }));
    let first = (of, Pick { weapon, refinement, ..pick });
    [first].into_iter().chain(team[1..].iter().copied()).collect()
}
#[test]
fn gear_that_comes_and_goes_pays_the_same_however_it_is_summed() {
    let mut dice = Dice(0x2545f4914f6cdd1d);
    let mut played = 0;
    for _ in 0..400 {
        let team = any_team(&mut dice);
        let of = team[0].0;
        let builds: Vec<Vec<Build>> = (0..WEAPONS.len()).map(|weapon| armed(&team, &WEAPONS, weapon, 0)).collect();
        let Ok(runs) = builds.iter().map(|build| Fights::default().run(build)).collect::<Result<Vec<_>, _>>() else {
            continue;
        };
        let [none, constant, steady, asked, steady_stacks, asked_stacks, later] =
            std::array::from_fn(|at| runs[at].damage());
        let near = |a: f64, b: f64| assert!((a / b - 1.0).abs() < 1e-6, "{a} against {b}: {}", of.id);
        near(constant, asked);
        near(steady, asked);
        near(steady_stacks, asked_stacks);
        assert!(none < asked && asked <= asked_stacks && none < later);
        played += 1;
        let mut fought = Fought::default();
        builds.iter().for_each(|build| fought.expect(build));
        for (build, own) in builds.iter().zip(&runs) {
            let picks: Vec<Pick> = build.iter().map(|&(_, pick)| pick).collect();
            assert_alike(&fought.score(build).unwrap().on(&picks), own, build);
        }
    }
    assert!(played > 20, "{played} teams");
}

static TICKED: Effect = Effect { max_stacks: 9999, stats: &[(CritDmg, 10.0, ANY)], per_stack: true, ..BUFF };
const TICKS: Tick = Tick { every: Every::Frames(10), fire: Fire::Now(|f| f.apply(&TICKED, 1)), ..TICK };
macro_rules! ticks_for {
    ($($frames:literal),+) => {
        [$({
            static GATE: Effect = Effect { duration: Duration::Frames($frames), ..BUFF };
            static GATED: Effect =
                Effect { tick: Some(Tick { every: Every::By(|f| Time::frames(10 * f.stacks_of(&GATE))), ..TICKS }), ..BUFF };
            static LASTING: Effect = Effect { duration: Duration::Frames($frames), tick: Some(TICKS), ..BUFF };
            const PUTS_UP: [Effect; 2] = [
                Effect { at_start: &[Change { gives: &[own(&LASTING)], ..CHANGE }], ..PIECE },
                Effect { at_start: &[Change { gives: &[own(&GATE), own(&GATED)], ..CHANGE }], ..PIECE },
            ];
            PUTS_UP
        }),+]
    };
}
fn ticking() -> [[Effect; 2]; 5] {
    ticks_for!(397, 597, 797, 997, 1197)
}
static LASTING: Weapons = LazyLock::new(|| weapon(Rarity::Limited, 21010074, ticking().map(|[lasting, _]| lasting)));
static GATED: Weapons = LazyLock::new(|| weapon(Rarity::Limited, 21010074, ticking().map(|[_, gated]| gated)));
static TICKING: [&Weapons; 2] = [&LASTING, &GATED];
#[test]
fn a_timer_stands_still_from_the_frame_what_it_goes_by_runs_out() {
    let mut dice = Dice(0x9e6c63d0876a9a47);
    let mut played = 0;
    for _ in 0..400 {
        let team = any_team(&mut dice);
        for refinement in 0..5 {
            let [lasting, gated] = [0, 1].map(|weapon| armed(&team, &TICKING, weapon, refinement));
            let Ok(own) = Fights::default().run(&lasting) else { continue };
            assert_alike(&Fights::default().run(&gated).unwrap(), &own, &gated);
            played += 1;
        }
    }
    assert!(played > 100, "{played} fights");
}

static WHILE_IT_HITS: Effect = Effect {
    duration: Duration::By(|f, _| f.left(f.who, &WHILE_IT_HITS).max(Time::frames(f.press.last_hit + 1))),
    pauses: true,
    ..BUFF
};
thread_local!(static HELD_BACK: Cell<usize> = const { Cell::new(0) });
fn finds_what_its_cast_put_up(f: &mut Fight) {
    let (now, me) = (f.clock.real, f.me());
    if me.playing == Some(f.row) && me.stands_at(now) {
        assert!(f.is_held(&WHILE_IT_HITS), "{}: {} at {now}", f.name(f.who), f.press.name);
        let lands_at = f.hit().unwrap().at;
        HELD_BACK.set(HELD_BACK.get() + usize::from(now > f.cast_at + lands_at));
    }
}
static PROBE: Weapons = LazyLock::new(|| {
    const PROBES: Effect = Effect {
        at_cast: &[Change { gives: &[own(&WHILE_IT_HITS)], ..CHANGE }],
        on_hit: Some(finds_what_its_cast_put_up),
        ..PIECE
    };
    weapon(Rarity::Limited, 21010074, [PROBES; 5])
});
static PROBED: [&Weapons; 1] = [&PROBE];
#[test]
fn a_motion_stop_holds_a_buff_that_pauses_as_long_as_the_bullets_shot_under_it() {
    let mut dice = Dice(0xc2b2ae3d27d4eb4f);
    for _ in 0..400 {
        let _ = run_team(&armed(&any_team(&mut dice), &PROBED, 0, 0), false);
    }
    assert!(HELD_BACK.get() > 50, "{} bullets", HELD_BACK.get());
}

static KEPT: Effect = Effect { stays: &[], ..B1308.buff(2002204606) };
static PAUSED: Effect = B1403.buff(1403080001);
static UNPAUSED: Effect = Effect { duration: Duration::Time(B1403.time(1403080001)), ..BUFF };
// Given again while held, and held longer than one that runs on.
thread_local!(static CLOCKS: Cell<[usize; 2]> = const { Cell::new([0; 2]) });
fn tell(nth: usize) {
    let mut seen = CLOCKS.get();
    seen[nth] += 1;
    CLOCKS.set(seen);
}
static CLOCKED: Weapons = LazyLock::new(|| {
    const CLOCKS_BOTH: Effect = Effect {
        on_cast: Some(|f| {
            let (was, left) = (f.is_held(&KEPT), f.left(f.who, &KEPT));
            f.apply(&KEPT, 1);
            if was {
                assert!(f.left(f.who, &KEPT) == left, "{}: its time starts over", f.press.name);
                tell(0);
            }
            if !f.is_held(&PAUSED) && !f.is_held(&UNPAUSED) {
                f.apply(&PAUSED, 1);
                f.apply(&UNPAUSED, 1);
            }
        }),
        on_hit: Some(|f| {
            if f.is_held(&PAUSED) && f.left(f.who, &PAUSED) > f.left(f.who, &UNPAUSED) {
                tell(1);
            }
            assert!(f.is_held(&PAUSED) || !f.is_held(&UNPAUSED), "{}: it ran out first", f.press.name);
        }),
        ..PIECE
    };
    weapon(Rarity::Limited, 21010074, [CLOCKS_BOTH; 5])
});
static CLOCKEDS: [&Weapons; 1] = [&CLOCKED];
#[test]
fn a_rows_time_runs_as_its_row_says() {
    let mut dice = Dice(0x510e527fade682d1);
    for _ in 0..400 {
        let _ = run_team(&armed(&any_team(&mut dice), &CLOCKEDS, 0, 0), false);
    }
    assert!(CLOCKS.get().iter().all(|&n| n > 50), "{:?}", CLOCKS.get());
}

static ON_ITS_FRAME: Effect = BUFF;
// Of each side: made on its frame, and lost to a cut before it.
thread_local!(static AT_ITS_END: Cell<[usize; 2]> = const { Cell::new([0; 2]) });
thread_local!(static LAST_CAST: Cell<usize> = const { Cell::new(0) });
fn finds_what_its_frame_made(f: &mut Fight) {
    let ran = f.clock.real - f.cast_at;
    if LAST_CAST.get() != f.row || ran == 20 {
        return;
    }
    let is_made = f.stacks_of(&ON_ITS_FRAME) > 0;
    assert_eq!(is_made, ran > 20, "{}: {} ran {ran}", f.name(f.who), f.press.name);
    let mut seen = AT_ITS_END.get();
    seen[usize::from(!is_made)] += 1;
    AT_ITS_END.set(seen);
}
static MAKER: Weapons = LazyLock::new(|| {
    const MAKES: Effect = Effect {
        on_cast: Some(|f| {
            f.revoke(&ON_ITS_FRAME);
            // One that ended by itself still makes it, in the middle of this one.
            let is_alone = f.rows[..f.row].iter().all(|last| last.cut || f.cast_at - last.at > 20);
            LAST_CAST.set(if is_alone { f.row } else { usize::MAX });
        }),
        at_cast: &[Change { at: 20, gives: &[own(&ON_ITS_FRAME)], ..CHANGE }],
        on_end: Some(finds_what_its_frame_made),
        ..PIECE
    };
    weapon(Rarity::Limited, 21010074, [MAKES; 5])
});
static MAKERS: [&Weapons; 1] = [&MAKER];
#[test]
fn a_change_on_a_frame_of_its_press_is_made_there_or_lost_to_the_cut() {
    let mut dice = Dice(0x8e9d5a1f3c7b2461);
    for _ in 0..200 {
        let _ = run_team(&armed(&any_team(&mut dice), &MAKERS, 0, 0), false);
    }
    assert!(AT_ITS_END.get().iter().all(|&n| n > 50), "{:?} presses", AT_ITS_END.get());
}

#[test]
fn what_an_outro_shoots_at_the_handoff_is_the_leavers_and_waits_for_the_next_intro() {
    let mut dice = Dice(0x3c6ef372fe94f82b);
    let mut shot = 0;
    for _ in 0..400 {
        let Ok(run) = (Fights { traced: true, ..Fights::default() }).run(&any_listed(&mut dice)) else { continue };
        let rows = &run.traced.as_ref().unwrap().rows;
        for (nth, outro) in rows.iter().enumerate().filter(|(_, row)| row.press.cast == Cast::Outro) {
            let mut laid = outro
                .press
                .action
                .effect
                .at_cast
                .iter()
                .filter(|change| change.at == HANDOFF && !change.plays.is_empty());
            let Some(shoots) = laid.next().map(|change| change.plays[0]) else { continue };
            let Some(intro) = rows[nth..].iter().find(|row| row.press.cast == Cast::Intro) else { continue };
            let hits = rows[nth + 1..].iter().find(|row| row.press.is(shoots)).unwrap();
            assert_eq!((hits.who, hits.at), (outro.who, intro.at + intro.press.qte_frames), "{}", outro.press.name);
            shot += 1;
        }
    }
    assert!(shot > 20, "{shot} Outros");
}

// 8.4 frames, for 100.8: the 13th tick would come 8.4 past the 12th, which is the last.
const UNEVEN: Time = Time::units(840);
static UNEVEN_TICKS: Effect = Effect {
    duration: Duration::Time(Time::units(12 * 840)),
    tick: Some(Tick {
        every: Every::Time(UNEVEN),
        fire: Fire::Now(|f| {
            let exact = f64::from(f.tick_nth) * 8.4;
            assert_eq!(f.clock.game, exact.ceil() as i32, "tick {}", f.tick_nth);
            assert!(f.tick_nth <= 12);
            LANDED.set(LANDED.get() + 1);
        }),
        ..TICK
    }),
    ..BUFF
};
thread_local!(static LANDED: Cell<usize> = const { Cell::new(0) });
static UNEVENLY: Weapons = LazyLock::new(|| {
    const PUTS_UP: Effect = Effect { at_start: &[Change { gives: &[own(&UNEVEN_TICKS)], ..CHANGE }], ..PIECE };
    weapon(Rarity::Limited, 21010074, [PUTS_UP; 5])
});
static UNEVEN_WEAPON: [&Weapons; 1] = [&UNEVENLY];
#[test]
fn a_tick_lands_on_the_first_frame_past_its_time_and_keeps_the_rest() {
    let mut dice = Dice(0x517cc1b727220a95);
    for _ in 0..100 {
        LANDED.set(0);
        if run_team(&armed(&any_team(&mut dice), &UNEVEN_WEAPON, 0, 0), false).is_ok() {
            assert_eq!(LANDED.get(), 12);
        }
    }
}

type Rewrite = dyn Fn(usize, &mut Step);
thread_local! {
    static WRITTEN: RefCell<(fn(usize) -> Vec<Vec<Word>>, Box<Rewrite>)> =
        RefCell::new((|_| Vec::new(), Box::new(|_, _| ())));
}
fn rewritten(of: &Loadout, rewrite: impl Fn(usize, &mut Step) + 'static) -> &'static Loadout {
    WRITTEN.set((of.rotations, Box::new(rewrite)));
    let rotations = |sequence| {
        WRITTEN.with_borrow(|(written, rewrite)| {
            let mut all = written(sequence);
            all.iter_mut().for_each(|words| rewrite_words(words, rewrite));
            all
        })
    };
    let of: &Loadout = Box::leak(Box::new(Loadout { rotations, made: Made::new(), ..*of }));
    of.kit();
    of
}
fn rewrite_words(words: &mut Vec<Word>, rewrite: &Rewrite) {
    let mut into_chain = 0;
    for word in words.iter_mut() {
        let Word::Steps(steps) = word else {
            into_chain = 0;
            continue;
        };
        for step in steps.iter_mut() {
            if matches!(step.does, Does::Press(a) if a.press().cast == Cast::Intro) {
                into_chain = 0;
            }
            rewrite(into_chain, step);
            into_chain += 1;
        }
        steps.retain(|step| step.does != Does::Press(&NO_PRESS));
    }
    words.retain(|word| !matches!(word, Word::Steps(steps) if steps.is_empty()));
}
// How long something has left is told to no question, so what rides on this is asked wherever the clock stops.
static ASKED_ALWAYS: Action = Action {
    resolve: Some(|f, _| {
        f.left(f.who, &NOTHING);
        Some(&WAIT)
    }),
    ..ACTION
};
// What it stands for may then change as it waits, though it never does. A fight from rest may leave out a chain's first
// step, and what rides on it.
fn vary(into_chain: usize, step: &mut Step) {
    if into_chain > 2 {
        step.rides = step.rides.or(Some(&ASKED_ALWAYS));
    }
}
macro_rules! flickering {
    ($bar:expr) => {
        LazyLock::new(|| weapon(Rarity::Limited, 21010074, flickering!($bar; 7, 11, 13, 17, 23)))
    };
    ($bar:expr; $($frames:literal),+) => {
        [$({
            static FLICKER: Effect = Effect {
                tick: Some(Tick {
                    every: Every::Frames($frames),
                    fire: Fire::Now(|f| {
                        let is_full = f.tick_nth % 2 == 0;
                        let cap = f.members[f.who].caps[$bar];
                        f.set_bar($bar, if is_full { cap } else { 0.0 });
                    }),
                    ..TICK
                }),
                ..BUFF
            };
            const PUTS_UP: Effect = Effect { at_start: &[Change { gives: &[own(&FLICKER)], ..CHANGE }], ..PIECE };
            PUTS_UP
        }),+]
    };
}
static FLICKERING: [Weapons; 4] =
    [flickering!(Concerto), flickering!(Forte1), flickering!(Forte2), flickering!(Forte3)];
static FLICKERS: [&Weapons; 4] = [&FLICKERING[0], &FLICKERING[1], &FLICKERING[2], &FLICKERING[3]];
#[test]
fn a_press_comes_out_the_same_asked_on_every_frame_or_where_it_counts() {
    let mut dice = Dice(0xd1342543de82ef95);
    let mut played = 0;
    for _ in 0..3000 {
        let mut team = any_listed(&mut dice);
        if dice.below(2) == 0 {
            team = armed(&team, &FLICKERS, dice.below(FLICKERS.len()), dice.below(5));
        }
        let seed = dice.0;
        let other_timings = move |into_chain: usize, step: &mut Step| {
            let mut dice = Dice(seed ^ (into_chain as u64 + 1).wrapping_mul(0x9e3779b97f4a7c15));
            let n = dice.below(4) as i32;
            step.timing = match dice.below(6) {
                0 => Timing::Commit(n),
                1 => Timing::Hit(n),
                _ => step.timing,
            };
        };
        let varying = move |into_chain: usize, step: &mut Step| {
            other_timings(into_chain, step);
            vary(into_chain, step);
        };
        let own: Vec<Build> = team.iter().map(|&(of, pick)| (rewritten(of, other_timings), pick)).collect();
        let always: Vec<Build> = team.iter().map(|&(of, pick)| (rewritten(of, varying), pick)).collect();
        match (Fights::default().run(&own), Fights::default().run(&always)) {
            (Ok(own), Ok(always)) => {
                assert_alike(&own, &always, &team);
                played += 1;
            }
            (own, always) => assert_eq!(own.err(), always.err()),
        }
    }
    assert!(played > 100, "{played} teams");
}

static ALWAYS_FULL: Effect = Effect {
    tick: Some(Tick {
        every: Every::Frames(5),
        fire: Fire::Now(|f| {
            let by = f.who;
            for (who, bar) in (0..3).flat_map(|who| [(who, Concerto), (who, Energy)]) {
                f.who = who;
                f.set_bar(bar, f.members[who].caps[bar]);
            }
            f.who = by;
        }),
        ..TICK
    }),
    ..BUFF
};
static FILLS: Weapons = LazyLock::new(|| {
    const PUTS_UP: Effect = Effect { at_start: &[Change { gives: &[own(&ALWAYS_FULL)], ..CHANGE }], ..PIECE };
    weapon(Rarity::Limited, 21010074, [PUTS_UP; 5])
});
static FULL: [&Weapons; 1] = [&FILLS];
// Cut by its owner's next press, left behind by a swap, and held there by the motion stop of who came in.
fn motion_stop_end(rows: &[Played], n: usize) -> i32 {
    let row = &rows[n];
    let until = row.at + row.press.motion_stop.0 + row.press.motion_stop.1;
    let is_ready = |next: &Played| next.at >= row.at + row.press.field_frames;
    let is_pressed = |next: &Played| next.press.input != Input::None && next.press.pace == Pace::Pressed;
    let ends_it = |next: &&Played| {
        let is_over = if next.press.swap_out { is_ready(next) } else { !next.triggered && is_pressed(next) };
        next.who == row.who && is_over
    };
    rows[n + 1..].iter().find(ends_it).map_or(until, |next| next.at.min(until))
}

#[test]
fn a_time_stop_stands_as_long_as_the_play_that_put_it_up() {
    let mut dice = Dice(0x3c79ac492ba7b653);
    let [mut cut, mut gone, mut left, mut held] = [0; 4];
    for _ in 0..600 {
        // The one Liberation that can be swapped out of long before its time stop is over.
        let is_his = |(of, _): &Build| of.resonator.name == "Xiangli Yao";
        let listed = std::iter::repeat_with(|| any_listed(&mut dice)).find(|team| team.iter().any(is_his)).unwrap();
        let mut team = armed(&listed, &FULL, 0, 0);
        let leaves_early = team.iter().position(is_his).filter(|_| dice.below(3) > 0).unwrap_or(3);
        for (who, (of, _)) in team.iter_mut().enumerate() {
            let is_leaving = who == leaves_early;
            let is_out = Cell::new(false);
            *of = rewritten(of, move |into_chain, step| {
                let press = if let Does::Press(a) = step.does { Some(a.press()) } else { None };
                if into_chain == 0 || press.is_some_and(|p| p.swap_out) {
                    is_out.set(false);
                } else if is_out.get() {
                    step.does = Does::Press(&NO_PRESS);
                } else if is_leaving && press.is_some_and(|p| p.cast == Cast::Liberation) {
                    step.timing = Timing::Instant;
                    is_out.set(true);
                }
            });
        }
        let Ok(run) = (Fights { traced: true, ..Fights::default() }).run(&team) else { continue };
        let fight = run.traced.unwrap();
        for (n, row) in fight.rows.iter().enumerate().filter(|(_, row)| !row.triggered && row.press.timestop.1 > 0) {
            let until = row.at + row.press.timestop.0 + row.press.timestop.1;
            let behind = || fight.rows[n + 1..].iter().take_while(|next| next.at < until);
            if behind().any(|next| next.press.timestop.1 > 0) {
                continue;
            }
            let leaves = |next: &&Played| next.who == row.who && next.press.swap_out && next.press.end_skill == 0;
            let own = |next: &&Played| {
                let is_pressed =
                    next.press.pace == Pace::Pressed && next.press.input != Input::None && !next.press.swap_out;
                next.who == row.who && !next.triggered && is_pressed
            };
            let stands = |real: i32| fight.clock.frozen_within(real, real + 1) == 1;
            let next = behind().find(own);
            let swap = behind().find(leaves).filter(|swap| next.is_none_or(|next| swap.at < next.at));
            if let Some(swap) = swap {
                let is_ready = swap.at >= row.at + row.press.field_frames;
                let others = (n + 1..fight.rows.len())
                    .filter(|&k| fight.rows[k].who != row.who && fight.rows[k].press.motion_stop.1 > 0);
                let mut end = if is_ready { swap.at } else { until };
                for other in others.filter(|_| !is_ready) {
                    let from = fight.rows[other].at + fight.rows[other].press.motion_stop.0;
                    if from < end {
                        end += motion_stop_end(&fight.rows, other) - from;
                        held += 1;
                    }
                }
                assert!(stands(end - 1) && !stands(end), "{} left at {}", row.press.name, swap.at - row.at);
                *(if is_ready { &mut gone } else { &mut left }) += 1;
            } else if let Some(next) = next {
                assert!(stands(next.at - 1) && !stands(next.at), "{} into {}", row.press.name, next.press.name);
                cut += 1;
            }
        }
    }
    assert!(
        cut > 100 && gone > 0 && left > 100 && held > 100,
        "{cut} cut, {gone} gone, {left} left behind, {held} held"
    );
}

// Those of a press, and of what is played beside the fight, but for whoever has a motion stop of their own up.
#[test]
fn a_motion_stop_holds_the_others_bullets_until_its_play_is_cut() {
    let mut dice = Dice(0x5851f42d4c957f2d);
    let [mut let_go, mut beside] = [0; 2];
    for _ in 0..1000 {
        let team = any_listed(&mut dice);
        let Ok(run) = (Fights { traced: true, ..Fights::default() }).run(&team) else { continue };
        let fight = run.traced.unwrap();
        let stops = || fight.rows.iter().enumerate().filter(|(_, row)| !row.triggered && row.press.motion_stop.1 > 0);
        let stands = |row: &Played| {
            let from = row.at + row.press.motion_stop.0;
            from..from + row.press.motion_stop.1
        };
        for (n, row) in stops() {
            let Range { start: from, end: until } = stands(row);
            let end = motion_stop_end(&fight.rows, n);
            let is_out = |of: &Played| of.at < from && (of.triggered || of.at < row.at);
            for hit in &fight.trace.as_ref().unwrap().moments {
                let of = &fight.rows[hit.row];
                let lands = matches!(hit.part, Part::Hit(_)) && (from + 1..until).contains(&hit.real);
                let has_own = || stops().any(|(_, own)| own.who == of.who && stands(own).contains(&hit.real));
                if of.who != row.who && is_out(of) && lands && !has_own() {
                    assert!(hit.real >= end, "{} {} into {}", of.press.name, hit.real - from, row.press.name);
                    let_go += 1;
                    beside += usize::from(of.triggered);
                }
            }
        }
    }
    assert!(let_go > 100 && beside > 100, "{let_go} bullets let go, {beside} of side plays");
}

#[test]
fn a_trial_gone_on_with_ends_as_one_from_the_start() {
    let mut dice = Dice(0xaf251af3b0f025b5);
    let mut gone_on = 0;
    for _ in 0..1000 {
        let team = any_team(&mut dice);
        let mut fought = Fought::default();
        let Some(first) = fought.trial(&team, &[], None) else { continue };
        for (k, placed) in first.placed.breaks.iter().enumerate() {
            let Some(fork) = first.fork(k) else { continue };
            let mut holds = vec![0; k];
            holds.push(placed.out_of);
            let told = |trial: Option<Trial>| {
                trial.map(|t| (t.dps, t.placed.breaks.iter().map(|b| (b.at, b.out_of)).collect::<Vec<_>>()))
            };
            let from_start = told(Fought::default().trial(&team, &holds, None));
            assert_eq!(told(fought.trial(&team, &holds, Some(&fork))), from_start, "{holds:?}");
            gone_on += usize::from(from_start.is_some());
        }
    }
    assert!(gone_on > 100, "{gone_on} trials");
}

#[test]
fn a_fight_goes_the_same_in_the_room_of_one_like_it() {
    let mut dice = Dice(0x94d049bb133111eb);
    let mut played = 0;
    for _ in 0..500 {
        let team = any_listed(&mut dice);
        let picks: Vec<Pick> = team.iter().map(|&(_, pick)| pick).collect();
        let mut last = Fight::default();
        let mut run = || {
            let scored = Fights::default().play(&team, &[], &mut last).scored(&team, &[], &mut averages(&team));
            scored.map(|scored| scored.on(&picks))
        };
        match (run(), run()) {
            (Ok(first), Ok(second)) => {
                assert_alike(&second, &first, &team);
                played += 1;
            }
            (first, second) => assert_eq!(second.err(), first.err()),
        }
    }
    assert!(played > 100, "{played} teams");
}

struct Struck {
    at: i32,
    row: usize,
    stats: Row,
    damage: f64,
}
fn as_summed(fight: &Fight, traced: &Fight) -> Vec<Struck> {
    let struck = |hit: &Landed| {
        let alike = &fight.alike[hit.alike];
        let paid = fight.paid(alike);
        let echoes = Row::paid(paid.row.word, &traced.members[alike.who].echoes);
        let stats = paid.on(&paid.turned(), &echoes);
        Struck { at: hit.at, row: hit.row, damage: dealt(alike.scaling, hit.mv, &stats).average(), stats }
    };
    fight.hits.iter().map(struck).filter(|hit| hit.damage > 0.0).collect()
}
fn as_listed(trace: &Trace) -> Vec<Struck> {
    let struck = |m: &Moment| {
        let lines: Vec<StatLine> = m.paid.iter().map(|paid| paid.line).collect();
        let damage = m.dealt.as_ref().map_or(0.0, Dealt::average);
        Struck { at: m.game, row: m.row, stats: Row::paid(m.stats.word, &lines), damage }
    };
    trace.moments.iter().map(struck).filter(|hit| hit.damage > 0.0).collect()
}
fn any_team_with(dice: &mut Dice, of: &'static Loadout, weapon: usize, set: usize) -> Vec<Build> {
    let mut team = if dice.below(2) == 0 { any_team(dice) } else { any_listed(dice) };
    let own = team.iter().position(|(other, _)| std::ptr::eq(other.resonator, of.resonator));
    let is_it = |(_, pick): &Build| (pick.weapon, pick.set) == (weapon, set);
    team[own.unwrap_or(dice.below(3))] = std::iter::repeat_with(|| any_build(dice, of)).find(is_it).unwrap();
    for (of, pick) in &mut team {
        pick.matrix = of.resonator.matrix.is_some() && dice.below(2) == 0;
    }
    team
}
#[test]
fn a_fight_pays_every_hit_all_that_its_trace_lists() {
    let mut dice = Dice(0x5851f42d4c957f2d);
    let mut played = 0;
    for of in LOADOUTS {
        for nth in 0..of.weapons.len().max(of.sets.len()) {
            let play = |_| {
                let team = any_team_with(&mut dice, of, nth % of.weapons.len(), nth % of.sets.len());
                let mut fight = Fight::default();
                let scored = Fights::default().play(&team, &[], &mut fight).scored(&team, &[], &mut averages(&team));
                scored.ok().map(|scored| (team, fight, scored))
            };
            let Some((team, fight, scored)) = (0..200).find_map(play) else { continue };
            let traced = Fights { traced: true, ..Fights::default() }.replayed(&team, &scored).unwrap().traced.unwrap();
            let (summed, listed) = (as_summed(&fight, &traced), as_listed(traced.trace.as_ref().unwrap()));
            let build = || team.iter().map(|(of, pick)| (of.id, pick)).collect::<Vec<_>>();
            assert_eq!(summed.len(), listed.len(), "{:?}", build());
            for (a, b) in summed.iter().zip(&listed) {
                let stats = a.stats.of.iter().zip(&b.stats.of).enumerate();
                let apart: Vec<_> = stats.filter(|(_, (a, b))| (*a - *b).abs() > 1e-6).collect();
                let same_hit = (a.at, a.row, a.stats.word) == (b.at, b.row, b.stats.word);
                let is_alike = same_hit && apart.is_empty() && (a.damage - b.damage).abs() <= 1.0;
                let press = &fight.rows[a.row].press.name;
                assert!(
                    is_alike,
                    "{press} at {}: {} against {}, stats {apart:?}, {:?}",
                    a.at,
                    a.damage,
                    b.damage,
                    build()
                );
            }
            played += 1;
        }
    }
    assert!(played > 200, "{played} fights");
}

static SIGN: Effect = BUFF;
thread_local!(static SHOWN_AT: RefCell<Vec<i32>> = const { RefCell::new(Vec::new()) });
macro_rules! signs {
    ($($frames:literal),+) => {
        [$({
            static SIGNS: Effect = Effect {
                tick: Some(Tick {
                    every: Every::Frames($frames),
                    fire: Fire::Now(|f| {
                        if f.tick_nth % 2 == 0 {
                            f.revoke_on(f.team(), &SIGN);
                        } else {
                            f.apply_on(f.team(), &SIGN, 1);
                            SHOWN_AT.with_borrow_mut(|all| all.push(f.tick_at.unwrap()));
                        }
                    }),
                    ..TICK
                }),
                ..BUFF
            };
            const PUTS_UP: Effect = Effect { at_start: &[Change { gives: &[own(&SIGNS)], ..CHANGE }], ..PIECE };
            PUTS_UP
        }),+]
    };
}
static SIGNING: Weapons = LazyLock::new(|| weapon(Rarity::Limited, 21010074, signs!(31, 43, 59, 83, 127)));
static SIGNS: [&Weapons; 1] = [&SIGNING];
#[test]
fn a_press_that_waits_comes_out_once_what_it_waits_for_was_seen() {
    let mut dice = Dice(0x2127599bf4325c37);
    let mut waits = [0; 3];
    for _ in 0..1500 {
        let mut team = armed(&any_listed(&mut dice), &SIGNS, 0, dice.below(5));
        let seed = dice.0;
        for (of, _) in &mut team {
            *of = rewritten(of, move |into_chain, step| {
                let mut dice = Dice(seed ^ (into_chain as u64 + 1).wrapping_mul(0x9e3779b97f4a7c15));
                if dice.below(6) == 0 {
                    step.wait_for = Some(held(&SIGN).named("a sign"));
                }
            });
        }
        SHOWN_AT.take();
        let Ok(run) = (Fights { traced: true, ..Fights::default() }).run(&team) else { continue };
        let (fight, shown) = (run.traced.unwrap(), SHOWN_AT.take());
        let presses = &fight.trace.as_ref().unwrap().presses;
        for (row, press) in presses.iter().enumerate() {
            let Some(wait) = press.wait.filter(|wait| wait.why == Reason::Named("a sign")) else { continue };
            let (from, to) = (fight.rows[row].at, fight.rows[row].at + wait.frames);
            let Some(seen) = shown.iter().copied().filter(|&at| at <= to).max().filter(|&at| at > from) else {
                panic!("a wait from {from} to {to} with no sign in it")
            };
            let mut own = fight.rows[row + 1..].iter().filter(|r| r.who == fight.rows[row].who);
            let next = own.find(|r| !matches!(r.press.input, Input::None | Input::Auto));
            let held = next.map_or(0, |next| next.press.held_for());
            let delays = [0, INPUT_PRECISION, INPUT_PRECISION + held];
            let delay = delays.iter().position(|&delay| to - seen == delay);
            waits[delay.unwrap_or_else(|| panic!("{} frames past the sign", to - seen))] += 1;
            assert_eq!(press.frames, wait.frames);
        }
    }
    assert!(waits[1] > 200 && waits[2] > 5, "{waits:?}");
}
#[test]
fn a_press_that_waits_for_its_own_cooldown_goes_as_one_that_is_not_told_to() {
    let mut dice = Dice(0x9fb21c651e98df25);
    let mut played = 0;
    for _ in 0..1000 {
        let team = any_listed(&mut dice);
        let told: Vec<Build> = team
            .iter()
            .map(|&(of, pick)| {
                let waits = |_: usize, step: &mut Step| {
                    if let Does::Press(a) = step.does
                        && step.wait_for.is_none()
                        && a.resolve.is_none()
                        && !a.press().input.held()
                        && a.press().cast != Cast::Intro
                    {
                        step.wait_for = Some(back(a));
                    }
                };
                (rewritten(of, waits), pick)
            })
            .collect();
        match (Fights::default().run(&team), Fights::default().run(&told)) {
            (Ok(own), Ok(told)) => {
                assert_alike(&told, &own, &team);
                played += 1;
            }
            (own, told) => assert_eq!(own.err(), told.err()),
        }
    }
    assert!(played > 100, "{played} teams");
}

static PILED: Effect = Effect { max_stacks: 4, ..BUFF };
static WITH_TWO: Action = Action {
    input: Input::Skill,
    input_priority: 99,
    stacks: &[StackNeed::Least(&PILED, 2), StackNeed::Most(&PILED, 2)],
    ..ACTION
};
thread_local!(static HITS_ASKED: Cell<usize> = const { Cell::new(0) });
static ASKER: Weapons = LazyLock::new(|| {
    const ASKS: Effect = Effect {
        on_hit: Some(|f| {
            for n in 0..=4 {
                f.revoke(&PILED);
                f.apply(&PILED, n);
                assert_eq!(f.open(&WITH_TWO, f.view(f.who)), n == 2, "{n} stacks");
            }
            f.revoke(&PILED);
            HITS_ASKED.set(HITS_ASKED.get() + 1);
        }),
        ..PIECE
    };
    weapon(Rarity::Limited, 21010074, [ASKS; 5])
});
static ASKERS: [&Weapons; 1] = [&ASKER];
#[test]
fn a_press_comes_out_at_the_stacks_it_asks_alone() {
    let mut dice = Dice(0x2545f4914f6cdd1d);
    for _ in 0..20 {
        let _ = run_team(&armed(&any_team(&mut dice), &ASKERS, 0, 0), false);
    }
    assert!(HITS_ASKED.get() > 100, "{} hits", HITS_ASKED.get());
}

// Of the hits a bar picks as they land: those that were the press's own, and its others.
thread_local!(static HITS_PICKED: Cell<[usize; 2]> = const { Cell::new([0; 2]) });
static PICKED: Weapons = LazyLock::new(|| {
    const SEES: Effect = Effect {
        on_hit: Some(|f| {
            let own = f.press.action.press();
            let (Some(of), Some(hit)) = (&own.picked, f.hit()) else { return };
            let Some(nth) = f.press.shots.iter().position(|shot| std::ptr::eq(shot, hit)) else { return };
            let Some((at, _)) = of.asks.iter().find(|(_, hits)| hits >> nth & 1 != 0) else { return };
            let is_other = std::ptr::eq(f.press, of.other);
            let before = own.shots.iter().filter(|shot| shot.at <= hit.at).count();
            if *at == hit.at && before == nth + 1 && own.shots.iter().filter(|shot| shot.at == hit.at).count() == 1 {
                let Need::Least(Kind::Forte1, n) = of.need else { return };
                let held = f.forte(1);
                assert_eq!(is_other, held >= n, "{} hit {nth} at {held}", own.name);
                let mut seen = HITS_PICKED.get();
                seen[usize::from(is_other)] += 1;
                HITS_PICKED.set(seen);
            }
        }),
        ..PIECE
    };
    weapon(Rarity::Limited, 21010074, [SEES; 5])
});
static PICKERS: [&Weapons; 1] = [&PICKED];
#[test]
fn a_bar_picks_each_hit_as_it_is_let_go() {
    let mut dice = Dice(0x9e3779b97f4a7c15);
    for _ in 0..400 {
        let _ = run_team(&armed(&any_listed(&mut dice), &PICKERS, 0, 0), false);
    }
    let [own, other] = HITS_PICKED.get();
    assert!(own > 20 && other > 20, "{own} of the press, {other} others");
}

thread_local!(static BARS_EMPTIED: Cell<usize> = const { Cell::new(0) });
fn emptied(p: &'static Press) -> impl Iterator<Item = (i32, Kind)> {
    let bars = p.shots.iter().filter(|shot| shot.is_bar);
    bars.flat_map(|shot| shot.empties.iter().map(|of| (shot.at, of.0)))
}
static EMPTIED: Weapons = LazyLock::new(|| {
    const SEES: Effect = Effect {
        on_cast: Some(|f| emptied(f.press).for_each(|(_, bar)| f.set_bar(bar, 1.0))),
        on_hit: Some(|f| assert!(!f.hit().unwrap().is_bar, "{}: a bar hits", f.press.name)),
        on_end: Some(|f| {
            for (_, bar) in emptied(f.press).filter(|(at, _)| f.clock.real - f.cast_at > *at) {
                let Some(nth) = [Forte1, Forte2, Forte3].iter().position(|&of| of == bar) else { continue };
                let left = f.forte(nth + 1);
                assert!(left >= 0.0, "{}: {left} left of {bar:?}", f.press.name);
                BARS_EMPTIED.set(BARS_EMPTIED.get() + 1);
            }
        }),
        ..PIECE
    };
    weapon(Rarity::Limited, 21010074, [SEES; 5])
});
static EMPTIERS: [&Weapons; 1] = [&EMPTIED];
#[test]
fn a_frame_that_empties_a_bar_leaves_nothing_owed_and_is_no_hit() {
    let mut dice = Dice(0xa0761d6478bd642f);
    for _ in 0..200 {
        let team: Vec<Build> = any_listed(&mut dice).iter().flat_map(|&one| armed(&[one], &EMPTIERS, 0, 0)).collect();
        let _ = run_team(&team, false);
    }
    assert!(BARS_EMPTIED.get() > 20, "{} bars", BARS_EMPTIED.get());
}

thread_local!(static ON_COOLDOWN: Cell<[usize; 2]> = const { Cell::new([0; 2]) });
static COOLED: Weapons = LazyLock::new(|| {
    const ASKS: Effect = Effect {
        on_hit: Some(|f| {
            let (who, view) = (f.who, f.view(f.who));
            for input in [Input::Skill, Input::SkillHold, Input::Liberation, Input::BasicHold] {
                let given = |p: &&P| f.verdict(p, who, view) == Verdict::Met;
                let presses = || f.members[who].moves.on(input).iter();
                let Some(spent) = presses().filter(given).find(|p| !f.ready(p, who)) else { continue };
                let is_below = |p: &&P| p.input_priority < spent.input_priority;
                let others = presses().filter(given).filter(is_below);
                let others = others.filter(|p| !std::ptr::eq(p.action.root(), spent.action.root())).count();
                assert_eq!(others, 0, "a press below {}, on its cooldown", spent.name);
                let [asked, over] = ON_COOLDOWN.get();
                ON_COOLDOWN.set([asked + 1, over + usize::from(presses().any(|p| is_below(&p)))]);
            }
        }),
        ..PIECE
    };
    weapon(Rarity::Limited, 21010074, [ASKS; 5])
});
static COOLERS: [&Weapons; 1] = [&COOLED];
#[test]
fn a_press_on_its_cooldown_takes_the_input_from_those_below_it() {
    let mut dice = Dice(0x5851f42d4c957f2d);
    for _ in 0..200 {
        let _ = run_team(&armed(&any_listed(&mut dice), &COOLERS, 0, 0), false);
    }
    let [asked, over] = ON_COOLDOWN.get();
    assert!(asked > 1000 && over > 100, "{asked} asked, {over} with one below");
}

#[test]
fn a_held_input_comes_out_once_its_button_was_down_as_long_as_it_asks() {
    // Longer than any press before one holds it back, for a kit whose button gives the same however long it is held.
    const HOLDS: [i32; 2] = [100, 130];
    let mut dice = Dice(0x369dea0f31a53f85);
    let mut compared = 0;
    for _ in 0..200 {
        let mut team = any_listed(&mut dice);
        let Some(at) = team.iter().position(|(of, _)| of.id == PHROLOVA.id) else { continue };
        let of = team[at].0;
        let starts = HOLDS.map(|hold| {
            team[at].0 = rewritten(of, move |_, step| {
                if let Does::Press(a) = step.does
                    && a.press().input == Input::BasicHold
                {
                    step.does = Does::Press(Box::leak(Box::new(Action { hold, ..on_input(a, Input::BasicHold) })));
                }
            });
            let fight = Fights { traced: true, ..Fights::default() }.run(&team).ok()?.traced.unwrap();
            let nth = fight.rows.iter().position(|p| p.press.hold == hold).unwrap();
            Some(fight.rows[nth].at - fight.rows[nth - 1].at)
        });
        let [Some(shorter), Some(longer)] = starts else { continue };
        assert_eq!(longer - shorter, HOLDS[1] - HOLDS[0], "{shorter}, {longer}");
        compared += 1;
    }
    assert!(compared > 10, "{compared} fights");
}
#[test]
fn a_held_input_shut_out_until_then_comes_out_on_the_first_frame_that_takes_it() {
    let mut dice = Dice(0x51a7c3e90b6d2f48);
    let mut compared = 0;
    for _ in 0..300 {
        let team = any_listed(&mut dice);
        let Some(fight) = Fights { traced: true, ..Fights::default() }.run(&team).ok().and_then(|run| run.traced)
        else {
            continue;
        };
        for pair in fight.rows.windows(2) {
            let (held, next) = (&pair[0], pair[1].press);
            let same = held.who == pair[1].who && held.cut && !held.queued && !held.triggered;
            if !same || !next.input.held() || next.cooldown.is_some() || held.press.splits() == next.swap_out {
                continue;
            }
            let opens = (0..held.press.end_skill)
                .find(|&f| f >= held.press.blocked_until(next) && held.press.gives_way_to(next, f));
            let down_in_time = INPUT_PRECISION + next.hold + INPUT_PRECISION;
            let Some(opens) = opens.filter(|&f| f >= held.press.cut_frame.max(down_in_time)) else { continue };
            let late = pair[1].at - held.at - opens;
            assert!(late <= 0, "{} into {}: {late} late", held.press.name, next.name);
            compared += i32::from(late == 0);
        }
    }
    assert!(compared > 500, "{compared} holds");
}

static GATE: Effect = Effect { duration: Duration::Frames(60), ..BUFF };
const STOPS: Action = Action {
    input: Input::Basic,
    input_priority: 99,
    keeps_chain: true,
    end_skill: Some(200),
    timestop: Some((0, 60)),
    effect: Effect { at_cast: &[Change { gives: &[own(&GATE)], ..CHANGE }], ..BUFF },
    ..ACTION
};
static STOPS_IN_FULL: Action = STOPS;
static STOPS_ON: Action =
    Action { effect: Effect { on_cast: Some(|f| f.queue_after(&LATER_STOP, 20)), ..STOPS.effect }, ..STOPS };
static LATER_STOP: Action = Action { pace: Pace::Background, timestop: Some((0, 90)), ..ACTION };
static PAST_THE_GATE: Action = Action {
    input: Input::Skill,
    input_priority: 99,
    keeps_chain: true,
    end_skill: Some(10),
    lacks: &[&GATE],
    ..ACTION
};
fn before_each_outro(presses: &[&'static Action], sequence: usize) -> Vec<Vec<Word>> {
    let put_in: Vec<_> = presses.iter().map(|a| Step { timing: Timing::Instant, ..a.step() }).collect();
    let mut all = (SANHUA.rotations)(sequence);
    for word in all.iter_mut().flatten() {
        let Word::Steps(steps) = word else { continue };
        let is_outro = |step: &Step| matches!(step.does, Does::Press(a) if a.press().cast == Cast::Outro);
        let with = |step: Step| if is_outro(&step) { [&put_in[..], &[step]].concat() } else { vec![step] };
        *steps = steps.drain(..).flat_map(with).collect();
    }
    all
}
static IN_FULL: Loadout = Loadout {
    rotations: |sequence| before_each_outro(&[&STOPS_IN_FULL, &PAST_THE_GATE], sequence),
    made: Made::new(),
    ..SANHUA
};
static DRAWN_OUT: Loadout = Loadout {
    rotations: |sequence| before_each_outro(&[&STOPS_ON, &PAST_THE_GATE], sequence),
    made: Made::new(),
    ..SANHUA
};
static STANDS_ON: Action = Action { timestop: None, motion_stop: Some((0, 150)), effect: BUFF, ..STOPS };
static LEFT_UNDER: Loadout =
    Loadout { rotations: |sequence| before_each_outro(&[&STANDS_ON], sequence), made: Made::new(), ..SANHUA };
// An Intro has its first frame, or as many as its own stop stands for.
#[test]
fn whoever_comes_in_under_anothers_motion_stop_is_held_by_it_where_that_rule_is_on() {
    let mut dice = Dice(0x14057b7ef767814f);
    let [mut hits, mut presses] = [0; 2];
    for _ in 0..1000 {
        let mut team = any_listed(&mut dice);
        let Some(at) = team.iter().position(|(of, _)| of.id == SANHUA.id) else { continue };
        team[at].0 = &LEFT_UNDER;
        let Ok(run) = (Fights { traced: true, ..Fights::default() }).run(&team) else { continue };
        let fight = run.traced.unwrap();
        let moments = &fight.trace.as_ref().unwrap().moments;
        let first = |n: usize| moments.iter().find(|m| m.row == n).unwrap().real;
        let stops = fight.rows.iter().enumerate().filter(|(_, row)| std::ptr::eq(row.press.action, &STANDS_ON));
        for (nth, stop) in stops {
            let until = stop.at + 150;
            let mut own = fight.rows.iter().enumerate().skip(nth).filter(|(_, p)| p.who != stop.who && !p.triggered);
            let Some((n, intro)) = own.find(|(_, p)| p.press.cast == Cast::Intro) else { continue };
            let (came, runs) = (first(n), intro.press.motion_stop.1.max(1));
            assert!((stop.at..until).contains(&came));
            let held = if rules::HELD_SWAP_IN { (until - came - runs).max(0) } else { 0 };
            for hit in moments.iter().filter(|m| m.row == n) {
                let Part::Hit(shot) = hit.part else { continue };
                let frame = intro.press.shots[shot].at;
                let late = if frame > runs { held } else { 0 };
                assert_eq!(hit.real - came, frame + late, "{} at {frame}, {runs} its own", intro.press.name);
                hits += usize::from(late > 0);
            }
            let Some((next, _)) = own.next() else { continue };
            assert!(first(next) >= came + held, "{} let go of early", intro.press.name);
            presses += 1;
        }
    }
    assert!(presses > 50 && (hits > 50) == rules::HELD_SWAP_IN, "{hits} hits held, {presses} presses");
}
// A watch takes what it looked at to run out once the stop it knows of is over. Another beside it puts that off.
#[test]
fn a_time_stop_that_changes_under_a_press_ends_the_answer_that_went_by_it() {
    let mut dice = Dice(0x369dea0f31a53f85);
    let mut compared = 0;
    for _ in 0..500 {
        let mut team = any_listed(&mut dice);
        let Some(at) = team.iter().position(|(of, _)| of.id == SANHUA.id) else { continue };
        let waited = [&IN_FULL, &DRAWN_OUT].map(|of| {
            team[at].0 = of;
            let fight = Fights { traced: true, ..Fights::default() }.run(&team).ok()?.traced.unwrap();
            let nth = fight.rows.iter().position(|p| std::ptr::eq(p.press.action, &PAST_THE_GATE)).unwrap();
            let stops = fight.rows[..nth].iter().rfind(|p| p.press.action.end_skill == STOPS.end_skill).unwrap();
            Some(fight.rows[nth].at - stops.at)
        });
        let [Some(in_full), Some(drawn_out)] = waited else { continue };
        assert_eq!((in_full, drawn_out), (60 + 60 + INPUT_PRECISION, 20 + 90 + 60 + INPUT_PRECISION));
        compared += 1;
    }
    assert!(compared > 10, "{compared} fights");
}
