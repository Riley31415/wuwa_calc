use crate::buffs;
use crate::buffs::B1601;
use crate::echoes::jinzhou::{HERON, HERON_MAINSLOT, MOONLIT_CLOUDS};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::standard::DISCORD;

presses!(1601, skill(1601062): never);

const CONVERTS_SHIELDS: &[Bullet] = &[Bullet { at: At::Hit(1), on_hit: Some(convert_shields), ..BULLET }];
static BA4: Action = Action { bullets: CONVERTS_SHIELDS, ..presses::BA4 };
static HA: Action = Action {
    name: named("Concealed Edge"),
    plays: &[play(M1601, "1601011 AM_Skill01_End")],
    cast_position: Grounded,
    casts: &[(Stamina, -3000.0)],
    ..ACTION
};
// Never valid: it answers an enemy attack, and none is modelled.
// static PARRY: Action = Action {
//     name: named("Heavy - Strategic Parry"),
//     input: Input::BasicHold,
//     end_skill: Some(61),
//     anim_priority: &[(0, 5), (30, 2)],
//     cast_priority: 5,
//     node: Node::Normal,
//     cast: Cast::Heavy,
//     kind: BASIC,
//     bullets: &[Bullet {
//         at: At::Frame(4),
//         mv: Some(7870.0),
//         gives: &[(Energy, 346.0), (Concerto, 500.0)],
//         at_hit: &[Change {
//             when: Trigger::All(&[Trigger::Held(&S4), Trigger::Not(&Trigger::Held(&HEAVYLIFTING_COOLDOWN))]),
//             gives: &[own(&HEAVYLIFTING), own(&HEAVYLIFTING_COOLDOWN)],
//             ..CHANGE
//         }],
//         ..BULLET
//     }],
//     ..ACTION
// };
// static HEAVYLIFTING: Effect = Effect {
//     name: "Taoqi S4: Heavylifting Duty",
//     duration: Duration::Frames(60 * 5),
//     stats: &[(BonusDef, 50.0, ANY)],
//     ..BUFF
// };
// static HEAVYLIFTING_COOLDOWN: Effect = Effect { duration: Duration::Frames(60 * 15), ..BUFF };

static HA4_AFTER_INTRO: Action = Action { name: noted("After Intro"), bullets: CONVERTS_SHIELDS, ..presses::HA4 };
const fn timed_counter(of: Action) -> Action {
    Action { node: Node::Forte, bullets: &[Bullet { at: At::Hit(1), on_hit: Some(gain_shield), ..BULLET }], ..of }
}
static TIMED_COUNTERS1: Action = timed_counter(presses::TIMED_COUNTERS1);
static TIMED_COUNTERS2: Action = timed_counter(presses::TIMED_COUNTERS2);
static TIMED_COUNTERS3: Action = timed_counter(presses::TIMED_COUNTERS3);

static FORTIFIED_DEFENSE: Action = Action {
    bullets: &[Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[own(&HEALS)], ..CHANGE }], ..BULLET }],
    effect: Effect { at_cast: &[Change { gives: &[own(&ROCKSTEADY).n(3)], ..CHANGE }], ..BUFF },
    ..presses::FORTIFIED_DEFENSE
};
static IRON_WILL: Action = Action {
    name: named("Iron Will"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    effect: Effect { at_cast: &[Change { gives: &[qte(&TAOQI_OUTRO)], ..CHANGE }], ..BUFF },
    ..ACTION
};

fn shield_life(f: &Fight) -> Time {
    if f.is_held(&S3) { const { B1601.time(1601030022) } } else { const { B1601.time(1601030002) } }
}
static ROCKSTEADY: Effect = Effect {
    name: "Taoqi: Rocksteady Shield",
    rows: rows(&[buff(1601030002), buff(1601030022)]),
    max_stacks: 3,
    duration: Duration::By(|f, _| shield_life(f)),
    // A frame early: once the duration runs out there are no shields left to convert.
    tick: Some(Tick {
        every: Every::By(|f| shield_life(f) - Time::frames(1)),
        fire: Fire::Now(|f| {
            if f.tick_nth == 1 {
                convert_shields(f);
            }
        }),
        ..TICK
    }),
    ..BUFF
};
fn convert_shields(f: &mut Fight) {
    let shields = f.stacks_of(&ROCKSTEADY);
    if shields > 0 {
        f.gain(&[(Forte1, shields as f64)]);
        f.revoke(&ROCKSTEADY);
    }
}
static TAOQI_OUTRO: Effect = Effect { name: "Taoqi: Outro", ..B1601.buff(2002200711) };

static INHERENT_1: Effect = Effect {
    name: "Inherent: Steadfast Protection",
    rows: rows(&[buff(1601951001), buff(1601030004), buff(1601030025)]),
    stats: &[(BonusDef, 15.0, ANY)],
    when: Trigger::Held(&ROCKSTEADY),
    ..PIECE
};
static INHERENT_2: Effect = Effect { name: "Inherent: Unyielding", ..PIECE };

static S1: Effect = Effect { name: "Taoqi S1: Essense of Tranquility", ..PIECE };
static S2: Effect = Effect {
    name: "Taoqi S2: Silent Strength",
    when: Trigger::Action(&[&UNMOVABLE]),
    ..buffs!(B1601, 1601906011, 1601906012).worn()
};
static S3: Effect = Effect { name: "Taoqi S3: Keen-eyed Observer", ..PIECE };
static S4: Effect = Effect { name: "Taoqi S4: Heavylifting Duty", ..PIECE };
const TIMED_COUNTERS: Trigger = Trigger::Action(&[&TIMED_COUNTERS1, &TIMED_COUNTERS2, &TIMED_COUNTERS3]);
static S5: Effect = Effect {
    name: "Taoqi S5: Benevolent Guardian",
    rows: rows(&[buff(1601905002), buff(1601905003), buff(1601905004)]),
    when: TIMED_COUNTERS,
    after_hit: &[Change { when: TIMED_COUNTERS, gains: &[(Energy, 2000.0)], ..CHANGE }],
    ..B1601.buff(1601905002).worn()
};
static S6: Effect = Effect {
    name: "Taoqi S6: Defender of Peace",
    rows: rows(&[buff(1601030029), buff(1601030028)]),
    stats: &[B1601.line(1601030029), B1601.line(1601030028)],
    sleeps: B1601.sleeps(1601030029),
    ..PIECE
};

pub static TAOQI_RESONATOR: Resonator = Resonator { tier: Rarity::FreeS6, ..resonator!(1601, "Taoqi") };

pub static TAOQI: Loadout = Loadout {
    id: 16011,
    resonator: &TAOQI_RESONATOR,
    weapons: &[&DISCORD],
    sets: &[five(&HERON_MAINSLOT, &MOONLIT_CLOUDS)],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Havoc3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::AtkPct, Sub::Liberation, Sub::Basic, Sub::FlatAtk]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Liberation, Sub::Basic, Sub::FlatAtk, Sub::Skill])
    },
    rotations: |_| {
        vec![rotation![
            SWAP_IN,
            FORTIFIED_DEFENSE,
            BA1,
            BA2,
            BA3,
            BA4,
            BA1,
            BA2,
            BA3,
            UNMOVABLE,
            BA1,
            BA2,
            BA3,
            BA4,
            HERON.insta(),
            IRON_WILL,
            DEFENSE_FORMATION,
            TIMED_COUNTERS1,
            TIMED_COUNTERS2,
            TIMED_COUNTERS3,
            FORTIFIED_DEFENSE,
            BA1,
            BA2,
            BA3,
            BA4,
            UNMOVABLE,
            BA1,
            HERON.insta(),
            IRON_WILL,
        ]]
    },
    ..LOADOUT
};
