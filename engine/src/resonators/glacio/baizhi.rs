use crate::buffs;
use crate::buffs::B1103;
use crate::bullets::F1103;
use crate::echoes::jinzhou::{FALLACY, FALLACY_MAINSLOT, REJUVENATING_GLOW};
use crate::echoes::lahairoi::{SPACETREK_EXPLORER, SPACETREK_EXPLORER_MAINSLOT, STARRY_RADIANCE};
use crate::echoes::mainstats::Main;
use crate::echoes::mengzhou::{FORMRENDER, FORMRENDER_MAINSLOT, TINGED_YEARNING};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::resonators::electro::hsin::HSIN_RESONATOR;
use crate::resonators::electro::suoming::SUOMING_RESONATOR;
use crate::resonators::fusion::jingran::JINGRAN_RESONATOR;
use crate::resonators::spectro::jinhsi::JINHSI_RESONATOR;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::rectifier::STELLAR_SYMPHONY;
use crate::weapons::standard::VARIATION;

const BASIC_ATTACK: Action = Action { input_priority: 1, ..ACTION };
const HEALS_SELF: &[Change] = &[Change { gives: &[own(&HEALS)], ..CHANGE }];
const ONE_CONCENTRATION: &[(Kind, f64)] = &[(Forte1, 1.0)];

static BA1: Action = Action {
    label: "Destined Promise 1",
    plays: &[play(M1103, "1103005 AM_Attack01")],
    bullets: &[Bullet { at: At::Hit(1), gives: ONE_CONCENTRATION, ..BULLET }],
    cast_position: Grounded,
    input_priority: 0,
    ..BASIC_ATTACK
};
static BA2: Action = Action {
    label: "Destined Promise 2",
    plays: &[play(M1103, "1103006 AM_Attack02")],
    bullets: &[Bullet { at: At::Hit(1), gives: ONE_CONCENTRATION, ..BULLET }],
    after: &[&BA1],
    ..BASIC_ATTACK
};
static BA3: Action = Action {
    label: "Destined Promise 3",
    plays: &[play(M1103, "1103007 AM_Attack03")],
    bullets: &[Bullet { at: At::Hit(7), gives: ONE_CONCENTRATION, ..BULLET }],
    after: &[&BA2],
    ..BASIC_ATTACK
};
static BA4: Action = Action {
    label: "Destined Promise 4",
    plays: &[play(M1103, "1103008 AM_Attack04")],
    bullets: &[Bullet { at: At::Hit(1), gives: ONE_CONCENTRATION, ..BULLET }],
    after: &[&BA3],
    ..BASIC_ATTACK
};
static BASIC_SWAP_IN: Action = Action {
    label: "Destined Promise (Swap-In)",
    plays: &[play(M1103, "1103803 AM_ChangeCharacterAttack02")],
    input: Input::SwapIn,
    cast_position: Grounded,
    input_priority: 0,
    ..BASIC_ATTACK
};
const MA_DEF: Action = Action {
    label: "Destined Promise",
    plays: &[play(M1103, "1103100 AM_AirAttack")],
    cast_position: Midair,
    end_position: Grounded,
    input_priority: 0,
    ..BASIC_ATTACK
};
static MA: Action = MA_DEF;
static MA_SWAP_IN: Action = Action {
    label: "Destined Promise (Swap-In)",
    plays: &[play(M1103, "1103802 AM_Skill01_End")],
    input: Input::SwapIn,
    form_of: Some(&MA),
    ..MA_DEF
};
const DODGE_BACK: Action = Action {
    input_priority: 0,
    end_skill: Some(15),
    anim_priority: &[(0, 9)],
    blocks: Blocks { dodge: Some(39), ..BLOCKS },
    ..PERFECT
};
static SUCCESSFUL_DODGE: Action = Action { cast_priority: 9, ..DODGE_BACK };
static SUCCESSFUL_DODGE_FORWARD: Action =
    Action { label: "Forward", cast_priority: 9, end_skill: Some(13), form_of: Some(&SUCCESSFUL_DODGE), ..DODGE_BACK };
static DC: Action = Action { label: "Destined Promise", plays: &[play(M1103, "1103004 AM_Attack05")], ..ACTION };

static CONCENTRATION_HEALS: Effect = Effect {
    rows: rows(&[buff(1103200014), buff(1103200015), buff(1103200016), buff(1103200017)]),
    ..coordinated("Baizhi: Concentration (heals)", 4, 120, &BAIZHI_RESONATOR, Fire::Do(heal))
};
fn spend_concentration(f: &mut Fight, concerto: f64, energy: f64) {
    let n = f.forte(1).min(4.0);
    if n <= 0.0 {
        return;
    }
    f.gain(&[(Forte1, -n), (Concerto, concerto * n), (Energy, energy * n)]);
    f.revoke_on(f.team(), &CONCENTRATION_HEALS);
    f.apply_on(f.team(), &CONCENTRATION_HEALS, n as i32);
}
static HA: Action = Action {
    label: "Destined Promise",
    plays: &[
        play(M1103, "1103002 AM_Attack_Hold_Start"),
        play(M1103, "1103002 AM_Attack_Hold_Loop").during(0, 65),
        play(M1103, "1103002 AM_Attack_Hold_End").later(64),
    ],
    chain_frame: Some(64),
    bullets: &[Bullet { at: At::Hit(1), at_hit: HEALS_SELF, ..BULLET }],
    effect: Effect { on_cast: Some(|f| spend_concentration(f, 400.0, 250.0)), ..BUFF },
    cast_position: Grounded,
    ..ACTION
};
// static HA_LOOP: Action = Action {
//     label: "Destined Promise (Loop)",
//     cast: Cast::Heavy,
//     node: Node::Normal,
//     kind: HEAVY,
//     input: Input::BasicHold,
//     end_skill: Some(18),
//     anim_priority: &[(0, 3)],
//     cast_priority: 3,
//     bullets: &[Bullet {
//         at: At::Frame(18),
//         mv: Some(4886.0),
//         gives: &[(Energy, 60.0), (Concerto, 249.0), (Offtune, 5808.0)],
//         at_hit: HEALS_SELF,
//         ..BULLET
//     }],
//     ..ACTION
// };
// static HA_END: Action = Action {
//     label: "Destined Promise (End)",
//     cast: Cast::Heavy,
//     node: Node::Normal,
//     input: Input::BasicHold,
//     end_skill: Some(50),
//     anim_priority: &[(0, 3)],
//     cast_priority: 3,
//     ..ACTION
// };
static EMERGENCY_PLAN: Action = Action {
    label: "Emergency Plan",
    plays: &[play(M1103, "1103101 AM_Skill02")],
    bullets: &[
        Bullet { at: At::Frame(18), element: NONE, kind: NONE, at_hit: HEALS_SELF, ..BULLET },
        Bullet {
            at: At::Hit(1),
            on_hit: Some(|f| spend_concentration(f, 800.0, if f.is_held(&S1) { 250.0 } else { 0.0 })),
            ..BULLET
        },
    ],
    effect: Effect {
        at_cast: &[
            // Too hard to pick up in practice.
            // Change { gives: &[team(&EUPHONIA_FIELD)], ..CHANGE },
            // Change { when: Trigger::Held(&S6), gives: &[team(&EUPHONIA_FIELD)], ..CHANGE },
            Change {
                when: Trigger::All(&[Trigger::Held(&S2), Trigger::If(|f| f.forte(1) >= 4.0)]),
                gives: &[own(&S2_TUNDRA)],
                ..CHANGE
            },
        ],
        ..BUFF
    },
    cast_position: Grounded,
    ..ACTION
};

static REMNANT: Action = Action {
    label: "Liberation - Remnant Entities",
    field: true,
    node: Node::Liberation,
    plays: &[play(M1103, "bullet 110360200").apart()],
    bullets: &[Bullet { at: At::Hit(1), at_hit: HEALS_SELF, ..BULLET }],
    ..ACTION
};
const UNION: Play = play(M1103, "1103300 AM_Burst01");
// Her own time stop, in which a tick's clock stands still, does not hold the bullets.
const FIRST_REMNANT: i32 =
    F1103.after(110360401, 110360110) + F1103.after(110360110, 110360200) - UNION.timestop.unwrap().1;
static REMNANT_ENTITIES: Effect = Effect {
    name: "Baizhi: Remnant Entities",
    rows: rows(&[buff(1103100008), bullet(110360200)]),
    max_stacks: 6,
    tick: Some(Tick {
        every: Every::Frames(F1103.frames(110360402) - F1103.frames(110360401)),
        first: Some(Time::frames(FIRST_REMNANT)),
        fire: Fire::Play(&REMNANT),
        owner: Some(&BAIZHI_RESONATOR),
        spends: true,
        field: true,
        ..TICK
    }),
    ..BUFF
};
static MOMENTARY_UNION: Action = Action {
    label: "Momentary Union",
    plays: &[UNION],
    cast_position: Grounded,
    bullets: &[Bullet { at: At::Effect(Heal), at_hit: HEALS_SELF, ..BULLET }],
    effect: Effect {
        at_cast: &[
            Change { when: Trigger::Held(&S4), gives: &[team(&REMNANT_ENTITIES).n(6)], ..CHANGE },
            Change { when: Trigger::Not(&Trigger::Held(&S4)), gives: &[team(&REMNANT_ENTITIES).n(4)], ..CHANGE },
        ],
        ..BUFF
    },
    ..ACTION
};

static OVERFLOWING_FROST: Action = Action {
    label: "Overflowing Frost",
    plays: &[play(M1103, "1103601 AM_SkillQte")],
    effect: Effect {
        at_cast: &[HEALS_SELF[0], Change { when: Trigger::Held(&S3), gives: &[own(&S3_VERITAS)], ..CHANGE }],
        ..BUFF
    },
    ..ACTION
};
static REJUVENATING_FLOW: Action = Action {
    label: "Rejuvenating Flow",
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    effect: Effect {
        at_cast: &[Change {
            takes: &[team(&FLOW_HEALS), team(&FLOW_FIELD)],
            gives: &[team(&FLOW_HEALS).n(9), team(&FLOW_FIELD)],
            ..CHANGE
        }],
        ..BUFF
    },
    ..ACTION
};
static FLOW_HEALS: Effect = Effect {
    rows: rows(&[buff(2002200412)]),
    ..coordinated("Baizhi: Rejuvenating Flow (heals)", 9, 180, &BAIZHI_RESONATOR, Fire::Do(heal))
};
static FLOW_AMP: Effect = Effect { name: "Baizhi: Rejuvenating Flow", ..B1103.buff(2002200414) };
static FLOW_FIELD: Effect = Effect {
    rows: rows(&[buff(2002200413)]),
    duration: B1103.lasts(2002200413),
    tick: Some(Tick {
        fire: Fire::Now(|f| {
            if let Some(on) = f.on_field
                && f.tick_nth <= 9
            {
                f.apply_on(on, &FLOW_AMP, 1);
            }
        }),
        ..B1103.ticks(2002200413)
    }),
    ..BUFF
};

// static HARMONIC_RANGE: Effect = Effect {
//     name: "Inherent: Harmonic Range",
//     duration: Duration::Frames(60 * 20),
//     stats: &[(BonusAtk, 15.0, ANY)],
//     ..BUFF
// };
// static EUPHONIA_FIELD: Effect = Effect {
//     name: "Baizhi: Euphonia",
//     max_stacks: 2,
//     duration: Duration::Frames(60 * 15),
//     at_cast: &[
//         Change { when: Trigger::Cast(&[Cast::Intro]), gives: &[own(&HARMONIC_RANGE)], ..CHANGE },
//         Change {
//             when: Trigger::All(&[Trigger::Cast(&[Cast::Intro]), Trigger::Stacks(2)]),
//             gives: &[team(&S6_DEVOTION)],
//             ..CHANGE
//         },
//     ],
//     ..BUFF
// };
static INHERENT_1: Effect = Effect { name: "Inherent: Harmonic Range", ..PIECE };
static INHERENT_2: Effect = Effect { name: "Inherent: Stimulus Feedback", ..PIECE };

static S1: Effect = Effect { name: "Baizhi S1: Complex Simplicity", ..PIECE };
static S2: Effect = Effect { name: "Baizhi S2: Silent Tundra", ..PIECE };
static S2_TUNDRA: Effect = Effect { name: "Baizhi S2: Silent Tundra", ..buffs!(B1103, 1103422001, 1103422000) };
static S3: Effect = Effect { name: "Baizhi S3: Veritas Lux Mea", ..PIECE };
static S3_VERITAS: Effect = Effect {
    name: "Baizhi S3: Veritas Lux Mea",
    rows: rows(&[buff(1103423000)]),
    duration: B1103.lasts(1103423000),
    stats: &[B1103.line(1103423000)],
    ..BUFF
};
static S4: Effect = Effect {
    name: "Baizhi S4: Eternal Verity",
    rows: rows(&[sequence(4)]),
    stats: &[(AddMv, 120.0, ANY)],
    when: Trigger::Action(&[&REMNANT]),
    ..PIECE
};
static S5: Effect = Effect { name: "Baizhi S5: A Wish Answered", ..PIECE };
static S6: Effect = Effect { name: "Baizhi S6: Seeker's Devotion", ..PIECE };
// static S6_DEVOTION: Effect = Effect {
//     name: "Baizhi S6: Seeker's Devotion",
//     duration: Duration::Frames(60 * 20),
//     stats: &[(DmgBonus, 12.0, GLACIO)],
//     ..BUFF
// };

pub static BAIZHI_RESONATOR: Resonator =
    Resonator { tier: Rarity::FreeS6, max_forte: Some([4.0, 0.0, 0.0]), ..resonator!(1103, "Baizhi") };

pub static BAIZHI: Loadout = Loadout {
    id: 11031,
    resonator: &BAIZHI_RESONATOR,
    weapons: &[&VARIATION, &STELLAR_SYMPHONY],
    sets: &[
        five(&FALLACY_MAINSLOT, &REJUVENATING_GLOW),
        five(&SPACETREK_EXPLORER_MAINSLOT, &STARRY_RADIANCE).requires(&[&JINGRAN_RESONATOR]),
        five(&FORMRENDER_MAINSLOT, &TINGED_YEARNING).requires(&[
            &JINHSI_RESONATOR,
            &SUOMING_RESONATOR,
            &HSIN_RESONATOR,
        ]),
    ],
    mainstats: || vec![vec![Main::ATK4, Main::ER3, Main::ER3, Main::ATK1, Main::ATK1]],
    substats: || substats([Sub::Er, Sub::CritRate, Sub::CritDmg, Sub::Liberation, Sub::AtkPct, Sub::Basic]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::Er, Sub::Liberation, Sub::AtkPct, Sub::Basic, Sub::Heavy])
    },
    rotations: |_| {
        vec![rotation![
            SWAP_IN,
            BASIC_SWAP_IN,
            BA1,
            BA2,
            MOMENTARY_UNION,
            BA1,
            BA2,
            EMERGENCY_PLAN,
            BA1,
            BA2,
            HA.insta(),
            FALLACY,
            SPACETREK_EXPLORER,
            FORMRENDER,
            REJUVENATING_FLOW,
            OVERFLOWING_FROST,
            BA1,
            BA2,
            MOMENTARY_UNION,
            BA1,
            BA2,
            BA3,
            EMERGENCY_PLAN,
            REJUVENATING_FLOW,
        ]]
    },
    ..LOADOUT
};
