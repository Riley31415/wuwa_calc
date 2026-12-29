use crate::buffs;
use crate::buffs::B1601;
use crate::echoes::jinzhou::{HERON, HERON_MAINSLOT, MOONLIT_CLOUDS};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::standard::DISCORD;

const BASIC_ATTACK: Action = Action { input_priority: 1, ..ACTION };

static BA1: Action = Action {
    label: "Concealed Edge 1",
    plays: &[play(M1601, "1601001 AM_Attack01")],
    cast_position: Grounded,
    input_priority: 0,
    ..BASIC_ATTACK
};
static BA2: Action =
    Action { label: "Concealed Edge 2", plays: &[play(M1601, "1601002 AM_Attack02")], after: &[&BA1], ..BASIC_ATTACK };
static BA2_SWAP_IN: Action = Action { cast_position: Grounded, ..on_input(&BA2, Input::SwapIn) };
static BA3: Action =
    Action { label: "Concealed Edge 3", plays: &[play(M1601, "1601003 AM_Attack03")], after: &[&BA2], ..BASIC_ATTACK };
const BA4_DEF: Action = Action {
    label: "Concealed Edge 4",
    plays: &[play(M1601, "1601004 AM_Attack04")],
    after: &[&BA3],
    bullets: &[Bullet { at: At::Hit(1), on_hit: Some(convert_shields), ..BULLET }],
    ..BASIC_ATTACK
};
static BA4: Action = BA4_DEF;
static MA: Action = Action {
    label: "Concealed Edge",
    plays: &[play(M1601, "1601005 AM_AirAttack_End midair")],
    cast_position: Midair,
    end_position: Grounded,
    also: &[Input::SwapIn],
    ..ACTION
};
static DC: Action = Action { label: "Concealed Edge", plays: &[play(M1601, "1601022 AM_LimitAttack")], ..ACTION };
static HA: Action = Action {
    label: "Concealed Edge",
    plays: &[play(M1601, "1601011 AM_Skill01_End")],
    cast_position: Grounded,
    casts: &[(Stamina, -3000.0)],
    ..ACTION
};
// Never valid: it answers an enemy attack, and none is modelled.
// static PARRY: Action = Action {
//     label: "Heavy - Strategic Parry",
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

static BA4_AFTER_INTRO: Action = Action {
    label: "Concealed Edge 4 (After Intro)",
    plays: &[play(M1601, "1601028 AM_Attack05")],
    after: &[&DEFENSE_FORMATION],
    needs: &[Need::Most(Forte1, 0.0)],
    in_window: true,
    ..BA4_DEF
};
const TIMED_COUNTER: Action = Action {
    cast: Cast::Basic,
    scaling: Scaling::Atk,
    node: Node::Forte,
    needs: &[Need::Least(Forte1, 1.0)],
    bullets: &[Bullet { at: At::Hit(1), on_hit: Some(gain_shield), ..BULLET }],
    ..BASIC_ATTACK
};
static TC1: Action = Action {
    label: "Timed Counters 1",
    plays: &[play(M1601, "1601025 AM_Skill04_1")],
    after: &[&DEFENSE_FORMATION],
    ..TIMED_COUNTER
};
static TC2: Action = Action {
    label: "Timed Counters 2",
    plays: &[play(M1601, "1601026 AM_Skill04_2")],
    after: &[&TC1],
    ..TIMED_COUNTER
};
static TC3: Action = Action {
    label: "Timed Counters 3",
    plays: &[play(M1601, "1601027 AM_Skill04_3")],
    after: &[&TC2],
    ..TIMED_COUNTER
};

static FORTIFIED_DEFENSE: Action = Action {
    label: "Fortified Defense",
    scaling: Scaling::Atk,
    plays: &[play(M1601, "1601030 AM_Skill02")],
    bullets: &[Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[own(&HEALS)], ..CHANGE }], ..BULLET }],
    effect: Effect { at_cast: &[Change { gives: &[own(&ROCKSTEADY).n(3)], ..CHANGE }], ..BUFF },
    cast_position: Grounded,
    ..ACTION
};
static UNMOVABLE: Action =
    Action { label: "Unmovable", plays: &[play(M1601, "1601040 AM_Burst01")], cast_position: Grounded, ..ACTION };
static DEFENSE_FORMATION: Action =
    Action { label: "Defense Formation", plays: &[play(M1601, "1601061 AM_SkillQte")], ..ACTION };
static IRON_WILL: Action = Action {
    label: "Iron Will",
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
const TIMED_COUNTERS: Trigger = Trigger::Action(&[&TC1, &TC2, &TC3]);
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
    when: Trigger::Held(&ROCKSTEADY),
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
            TC1,
            TC2,
            TC3,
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
