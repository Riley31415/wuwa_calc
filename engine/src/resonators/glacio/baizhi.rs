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

presses!(
    1103,
    companion(1): always,
    distance(to, companion, 1, >=, 1500): never,
    tag(-995517649): never,
    skill(1103003): never,
);
pieces!(1103);

const HEALS_SELF: &[Change] = &[Change { gives: &[own(&HEALS)], ..CHANGE }];
const ONE_CONCENTRATION: &[(Kind, f64)] = &[(Forte1, 1.0)];

static BA1: Action =
    Action { bullets: &[Bullet { at: At::Hit(1), gives: ONE_CONCENTRATION, ..BULLET }], ..presses::BA1 };
static BA2: Action =
    Action { bullets: &[Bullet { at: At::Hit(1), gives: ONE_CONCENTRATION, ..BULLET }], ..presses::BA2 };
static BA3: Action =
    Action { bullets: &[Bullet { at: At::Hit(7), gives: ONE_CONCENTRATION, ..BULLET }], ..presses::BA3 };
static BA4: Action =
    Action { bullets: &[Bullet { at: At::Hit(1), gives: ONE_CONCENTRATION, ..BULLET }], ..presses::BA4 };

const DODGE_BACK: Action = Action {
    input_priority: 0,
    end_skill: Some(15),
    anim_priority: &[(0, 9)],
    blocks: Blocks { dodge: Some(39), ..BLOCKS },
    ..PERFECT
};
static SUCCESSFUL_DODGE: Action = Action { cast_priority: 9, ..DODGE_BACK };
static SUCCESSFUL_DODGE_FORWARD: Action = Action {
    name: named("Forward"),
    cast_priority: 9,
    end_skill: Some(13),
    form_of: Some(&SUCCESSFUL_DODGE),
    ..DODGE_BACK
};

static CONCENTRATION_HEALS: Effect = Effect {
    rows: rows(&[buff(1103200014), buff(1103200015), buff(1103200016), buff(1103200017)]),
    ..coordinated("Baizhi: Concentration (heals)", 4, 120, &BAIZHI_RESONATOR, Fire::Do(heal))
};
fn heal_by_concentration(f: &mut Fight) {
    let held = f.forte(1) as i32;
    if held > 0 {
        f.revoke_on(f.team(), &CONCENTRATION_HEALS);
        f.apply_on(f.team(), &CONCENTRATION_HEALS, held);
    }
}
const ONE_LOOP: &[Play] = &[
    play(M1103, "1103002 AM_Attack_Hold_Start"),
    play(M1103, "1103002 AM_Attack_Hold_Loop").during(0, 65),
    play(M1103, "1103002 AM_Attack_Hold_End").later(64),
];
static HA: Action = Action {
    plays: ONE_LOOP,
    chain_frame: Some(64),
    bullets: &[Bullet { at: At::Hit(1), at_hit: HEALS_SELF, ..BULLET }],
    effect: Effect {
        on_cast: Some(heal_by_concentration),
        at_cast: &[Change {
            moves: &[
                BarMove::Each(Concerto, 400.0, Forte1),
                BarMove::Each(Energy, 250.0, Forte1),
                BarMove::Set(Forte1, 0.0),
            ],
            ..CHANGE
        }],
        ..BUFF
    },
    ..presses::HA
};
// static HA_LOOP: Action = Action {
//     name: named("Destined Promise").note("Loop"),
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
//     name: named("Destined Promise").note("End"),
//     cast: Cast::Heavy,
//     node: Node::Normal,
//     input: Input::BasicHold,
//     end_skill: Some(50),
//     anim_priority: &[(0, 3)],
//     cast_priority: 3,
//     ..ACTION
// };
const HEALS_BEFORE: &[Stacks] = &[team(&CONCENTRATION_HEALS)];
const fn heals_by_plan(held: Trigger, gives: &'static [Stacks]) -> Change {
    Change { at: 18, then: held, takes: HEALS_BEFORE, gives, ..CHANGE }
}
static EMERGENCY_PLAN: Action = Action {
    bullets: &[
        Bullet { at: At::Frame(18), element: NONE, kind: NONE, at_hit: HEALS_SELF, ..BULLET },
        Bullet { at: At::Hit(1), ..BULLET },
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
            heals_by_plan(Trigger::If(|f| f.forte(1) == 1.0), &[team(&CONCENTRATION_HEALS).n(1)]),
            heals_by_plan(Trigger::If(|f| f.forte(1) == 2.0), &[team(&CONCENTRATION_HEALS).n(2)]),
            heals_by_plan(Trigger::If(|f| f.forte(1) == 3.0), &[team(&CONCENTRATION_HEALS).n(3)]),
            heals_by_plan(Trigger::If(|f| f.forte(1) == 4.0), &[team(&CONCENTRATION_HEALS).n(4)]),
        ],
        ..BUFF
    },
    ..presses::EMERGENCY_PLAN
};

static REMNANT: Action = Action {
    name: named("Liberation - Remnant Entities"),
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
    bullets: &[Bullet { at: At::Effect(Heal), at_hit: HEALS_SELF, ..BULLET }],
    effect: Effect {
        at_cast: &[
            Change { when: Trigger::Held(&S4), gives: &[team(&REMNANT_ENTITIES).n(6)], ..CHANGE },
            Change { when: Trigger::Not(&Trigger::Held(&S4)), gives: &[team(&REMNANT_ENTITIES).n(4)], ..CHANGE },
        ],
        ..BUFF
    },
    ..presses::MOMENTARY_UNION
};

static OVERFLOWING_FROST: Action =
    Action { effect: Effect { at_cast: HEALS_SELF, ..BUFF }, ..presses::OVERFLOWING_FROST };
static REJUVINATING_FLOW: Action = Action {
    effect: Effect {
        at_cast: &[Change {
            at: HANDOFF,
            takes: &[team(&FLOW_HEALS), team(&FLOW_FIELD)],
            gives: &[team(&FLOW_HEALS).n(9), team(&FLOW_FIELD)],
            ..CHANGE
        }],
        ..BUFF
    },
    ..presses::REJUVINATING_FLOW
};
static FLOW_HEALS: Effect = Effect {
    rows: rows(&[buff(2002200412)]),
    sleeps: B1103.sleeps(2002200412),
    ..coordinated("Baizhi: Rejuvenating Flow (heals)", 9, 180, &BAIZHI_RESONATOR, Fire::Do(heal))
};
static FLOW_AMP: Effect = Effect { name: "Baizhi: Rejuvenating Flow", ..B1103.buff(2002200414) };
static FLOW_FIELD: Effect = Effect {
    rows: rows(&[buff(2002200413)]),
    duration: B1103.lasts(2002200413),
    sleeps: B1103.sleeps(2002200413),
    tick: Some(Tick {
        fire: Fire::Now(|f| {
            if f.tick_nth <= 9 {
                f.apply(&FLOW_AMP, 1);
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
static INHERENT_1: Effect = pieces::INHERENT_1;
static INHERENT_2: Effect = pieces::INHERENT_2;

static S1: Effect = pieces::S1;
static S2: Effect = pieces::S2;
static S2_TUNDRA: Effect = Effect { name: "Baizhi S2: Silent Tundra", ..buffs!(B1103, 1103422001, 1103422000) };
static S3: Effect = pieces::S3;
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
static S5: Effect = pieces::S5;
static S6: Effect = pieces::S6;
// static S6_DEVOTION: Effect = Effect {
//     name: "Baizhi S6: Seeker's Devotion",
//     duration: Duration::Frames(60 * 20),
//     stats: &[(DmgBonus, 12.0, GLACIO)],
//     ..BUFF
// };

pub static BAIZHI_RESONATOR: Resonator =
    Resonator { tier: Rarity::FreeS6, max_forte: Some([4.0, 0.0, 0.0]), by_table: true, ..resonator!(1103, "Baizhi") };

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
        let visit = rotation![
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
            REJUVINATING_FLOW,
        ];
        let looped =
            rotation![OVERFLOWING_FROST, BA1, BA2, MOMENTARY_UNION, BA1, BA2, BA3, EMERGENCY_PLAN, REJUVINATING_FLOW,];
        let in_mid_air = rotation![SWAP_IN, BA_SWAP_IN_1103802];
        vec![[in_mid_air, visit.clone(), rotation![SWAP_IN, BA_SWAP_IN], visit, looped].concat()]
    },
    ..LOADOUT
};
