use crate::buffs;
use crate::buffs::B1304;
use crate::echoes::jinzhou::{CELESTIAL_LIGHT, JUE, JUE_MAINSLOT};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::mengzhou::{SUHSIN, SUHSIN_MAINSLOT, SWORN_VIGIL};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::matrix_stats;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::broadblade::AGES_OF_HARVEST;
use crate::weapons::standard::{LUSTROUS_RAZOR, RADIANCE_CLEAVER};

presses!(
    1304,
    tag(1595552653): INCARNATION_NEXT[0],
    tag(1545219796): INCARNATION_NEXT[1],
    tag(1561997415): INCARNATION_NEXT[2],
    tag(94688172): never,
    tag(145021029): never,
);

static RADIANCE_WINDOW: Effect = Effect {
    name: "Jinhsi: Overflowing Radiance",
    rows: rows(&[buff(1304001001)]),
    duration: B1304.lasts(1304001001),
    lost_at_cast: Trigger::Action(&[&OVERFLOWING_RADIANCE]),
    ..BUFF
};
static INCARNATION: Effect = Effect {
    name: "Jinhsi: Incarnation",
    rows: rows(&[buff(1304001002), buff(1304110001)]),
    duration: B1304.lasts(1304001002),
    lost_with_it: &[&INCARNATION_NEXT[0], &INCARNATION_NEXT[1], &INCARNATION_NEXT[2]],
    ..BUFF
};
static ORDINATION_GLOW: Effect = Effect {
    name: "Jinhsi: Ordination Glow",
    rows: rows(&[buff(1304001004)]),
    duration: B1304.lasts(1304001004),
    lost_at_cast: EPIPHANY,
    ..BUFF
};

static BA4: Action = Action {
    effect: Effect { at_cast: &[Change { gives: &[own(&RADIANCE_WINDOW)], ..CHANGE }], ..BUFF },
    ..presses::BA4
};
static OVERFLOWING_RADIANCE: Action = Action {
    end_position: Position::Any,
    effect: Effect { at_cast: &[Change { gives: &[own(&INCARNATION)], ..CHANGE }], ..BUFF },
    ..presses::OVERFLOWING_RADIANCE
};
static FIRST_INCARNATION_DODGE: Effect =
    Effect { rows: rows(&[buff(1304800001)]), duration: B1304.lasts(1304800001), ..BUFF };
static NO_INCARNATION_DODGE: Effect =
    Effect { rows: rows(&[buff(1304800002)]), duration: B1304.lasts(1304800002), ..BUFF };
static INCARNATION_DODGE: Action = Action {
    name: named("Incarnation"),
    plays: &[play(M1304, "1304801 AM_MoveB_Special")],
    form_of: Some(&AIR_DODGE),
    cast_position: Midair,
    holds: &[&INCARNATION],
    lacks: &[&NO_INCARNATION_DODGE],
    effect: Effect {
        at_cast: &[
            Change {
                when: Trigger::Held(&FIRST_INCARNATION_DODGE),
                takes: &[own(&FIRST_INCARNATION_DODGE)],
                gives: &[own(&NO_INCARNATION_DODGE)],
                ..CHANGE
            },
            Change {
                when: Trigger::Not(&Trigger::Held(&NO_INCARNATION_DODGE)),
                gives: &[own(&FIRST_INCARNATION_DODGE)],
                ..CHANGE
            },
        ],
        ..BUFF
    },
    ..ACTION
};
static INCARNATION_MA4: Action = Action {
    effect: Effect {
        at_cast: &[Change { takes: &[own(&INCARNATION)], gives: &[own(&ORDINATION_GLOW)], ..CHANGE }],
        ..BUFF
    },
    ..presses::INCARNATION_MA4
};
static INCARNATION_STAGES: [&Action; 4] = [&INCARNATION_MA1, &INCARNATION_MA2, &INCARNATION_MA3, &INCARNATION_MA4];
static INCARNATION_NEXT: [Effect; 3] = [
    Effect { rows: rows(&[buff(1304001008)]), ..BUFF },
    Effect { rows: rows(&[buff(1304001009)]), ..BUFF },
    Effect { rows: rows(&[buff(1304001010)]), ..BUFF },
];

static ILLUMINOUS_EPIPHANY: Action =
    Action { effect: Effect { on_cast: Some(release_incandescence), ..BUFF }, ..presses::STELLA_GLAMOR };
static ILLUMINOUS_EPIPHANY_UNISON: Action = Action {
    input_priority: 4,
    cooldown: Some(B1304.cooldown_time(1304310001)),
    effect: Effect {
        on_cast: Some(release_incandescence),
        at_cast: &[Change { gives: &[own(&UNISON)], ..CHANGE }],
        ..BUFF
    },
    ..presses::STELLA_GLAMOR
};
const EPIPHANY: Trigger = Trigger::Action(&[&ILLUMINOUS_EPIPHANY, &ILLUMINOUS_EPIPHANY_UNISON]);

static LOONGS_HALO: Action = Action {
    effect: Effect {
        at_cast: &[Change {
            when: Trigger::Not(&Trigger::Held(&INCARNATION)),
            gives: &[own(&RADIANCE_WINDOW)],
            ..CHANGE
        }],
        ..BUFF
    },
    ..presses::LOONGS_HALO
};
const OUTRO_DEF: Action = Action {
    name: named("Temporal Bender"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    effect: Effect { at_cast: &[Change { gives: &[own(&TEMPORAL_BENDER)], ..CHANGE }], ..BUFF },
    ..ACTION
};
static TEMPORAL_BENDER_CAST: Action = OUTRO_DEF;
static TEMPORAL_BENDER_UNISON: Action = Action {
    name: named("Temporal Bender").note("Unison"),
    form_of: Some(&TEMPORAL_BENDER_CAST),
    casts: &[(Concerto, 0.0)],
    holds: &[&UNISON],
    input_priority: 1,
    ..OUTRO_DEF
};
static TEMPORAL_BENDER: Effect = Effect {
    name: "Jinhsi: Temporal Bender",
    rows: rows(&[buff(1304710003)]),
    duration: B1304.lasts(1304710003),
    ..BUFF
};

const ERAS_ELEMENTS: [Tag; 6] = [AERO, ELECTRO, FUSION, GLACIO, SPECTRO, HAVOC];
// By element; a stack count is the fight frame it reopens at.
const ERAS_CHANNEL: Effect = Effect {
    rows: rows(&[
        passive(1304701001),
        passive(1304701002),
        passive(1304701003),
        passive(1304701004),
        passive(1304702001),
        passive(1304702002),
        passive(1304702003),
        passive(1304702004),
        passive(1304703001),
        passive(1304703002),
        passive(1304703003),
        passive(1304703004),
        passive(1304704001),
        passive(1304704002),
        passive(1304704003),
        passive(1304704004),
        passive(1304705001),
        passive(1304705002),
        passive(1304705003),
        passive(1304705004),
        passive(1304706001),
        passive(1304706002),
        passive(1304706003),
        passive(1304706004),
    ]),
    max_stacks: 1_000_000_000,
    ..BUFF
};
// The 3s passives, then Temporal Bender's 1s ones.
static ERAS_ANY: [[Effect; 6]; 2] = [const { [ERAS_CHANNEL; 6] }; 2];
static ERAS_COORDINATED: [[Effect; 6]; 2] = [const { [ERAS_CHANNEL; 6] }; 2];
static ERAS_IN_UNITY: Effect = Effect {
    name: "Jinhsi: Eras in Unity",
    rows: rows(&[
        buff(1304701001),
        buff(1304701002),
        buff(1304701003),
        buff(1304701004),
        buff(1304702001),
        buff(1304702002),
        buff(1304702003),
        buff(1304702004),
        buff(1304703001),
        buff(1304703002),
        buff(1304703003),
        buff(1304703004),
        buff(1304704001),
        buff(1304704002),
        buff(1304704003),
        buff(1304704004),
        buff(1304705001),
        buff(1304705002),
        buff(1304705003),
        buff(1304705004),
        buff(1304706001),
        buff(1304706002),
        buff(1304706003),
        buff(1304706004),
    ]),
    every_hit: Some(|f| {
        let element = ERAS_ELEMENTS.iter().position(|&element| f.is_type(element));
        let Some(element) = element.filter(|_| f.scaling() != Scaling::Dot && !f.is_type(ECHO)) else {
            return;
        };
        let now = f.clock.game;
        let bent = f.is_held(&TEMPORAL_BENDER);
        let shut = now + if bent { 60 } else { 180 };
        let (any, coordinated) = (&ERAS_ANY[usize::from(bent)][element], &ERAS_COORDINATED[usize::from(bent)][element]);
        if f.stacks_of(any) <= now {
            f.hold(any, shut);
            f.apply_on(f.team(), &INCANDESCENCE, 1);
        }
        if f.is_type(COORDINATED) && f.stacks_of(coordinated) <= now {
            f.hold(coordinated, shut);
            f.apply_on(f.team(), &INCANDESCENCE, 2);
        }
    }),
    ..BUFF
};
static INCANDESCENCE: Effect = Effect {
    name: "Jinhsi: Incandescence",
    rows: rows(&[buff(1304700001), buff(1304700002), buff(1304001006)]),
    max_stacks: 50,
    ..BUFF
};
static RELEASED_INCANDESCENCE: Effect = Effect {
    name: "Jinhsi: Incandescence (Released)",
    rows: rows(&[buff(1304720001), buff(1304720002), buff(1304720003)]),
    max_stacks: 50,
    stats: &[(AddMv, 4454.0, ANY)],
    per_stack: true,
    when: Trigger::Any(&[Trigger::Bullet(&ILLUMINOUS_EPIPHANY, -1), Trigger::Bullet(&ILLUMINOUS_EPIPHANY_UNISON, -1)]),
    lost_at_end: EPIPHANY,
    ..BUFF
};
fn release_incandescence(f: &mut Fight) {
    let gathered = f.team_stacks(&INCANDESCENCE);
    if gathered > 0 {
        f.remove_on(f.team(), &INCANDESCENCE, gathered);
        f.apply(&RELEASED_INCANDESCENCE, gathered);
    }
}

static INHERENT_1: Effect = Effect { name: "Inherent: Radiant Surge", ..B1304.buff(1304800100).worn() };
static INHERENT_2: Effect = Effect {
    name: "Inherent: Converged Flash",
    rows: rows(&[buff(1304800200)]),
    stats: &[(MulMv, 50.0, ANY)],
    when: Trigger::Action(&[&LOONGS_HALO]),
    ..PIECE
};

static HERALD_OF_REVIVAL: Effect = Effect {
    name: "Jinhsi S1: Herald of Revival",
    rows: rows(&[buff(1304900101), buff(1304900102)]),
    duration: B1304.lasts(1304900101),
    when: EPIPHANY,
    lost_at_end: EPIPHANY,
    ..B1304.buff(1304900102)
};
static S1: Effect = Effect {
    name: "Jinhsi S1: Abyssal Ascension",
    rows: rows(&[buff(1304900100)]),
    at_cast: &[Change {
        when: Trigger::Action(&[
            &INCARNATION_MA1,
            &INCARNATION_MA2,
            &INCARNATION_MA3,
            &INCARNATION_MA4,
            &CRESCENT_DIVINITY,
        ]),
        gives: &[own(&HERALD_OF_REVIVAL)],
        ..CHANGE
    }],
    ..PIECE
};
static S2: Effect = Effect {
    name: "Jinhsi S2: Chronofrost Repose",
    rows: rows(&[buff(1304900200), buff(1304900201), buff(1304900202)]),
    at_start: &[Change { gives: &[team(&INCANDESCENCE).n(50)], ..CHANGE }],
    ..PIECE
};
static IMMORTALS_DESCENDANCY: Effect = Effect { name: "Jinhsi S3: Immortal's Descendancy", ..B1304.buff(1304900302) };
static S3: Effect = Effect {
    name: "Jinhsi S3: Celestial Incarnate",
    rows: rows(&[buff(1304900300)]),
    at_cast: &[Change { when: Trigger::Action(&[&LOONGS_HALO]), gives: &[own(&IMMORTALS_DESCENDANCY)], ..CHANGE }],
    ..PIECE
};
static S4_TEAM: Effect = Effect {
    name: "Jinhsi S4: Benevolent Grace",
    ..buffs!(B1304, 1304900401, 1304900402, 1304900403, 1304900404, 1304900405, 1304900406)
};
static S4: Effect = Effect {
    name: "Jinhsi S4: Benevolent Grace",
    rows: rows(&[buff(1304900400), buff(1304900410)]),
    at_cast: &[Change {
        when: Trigger::Any(&[Trigger::Action(&[&PURGE_OF_LIGHT]), EPIPHANY]),
        gives: &[team(&S4_TEAM)],
        ..CHANGE
    }],
    ..PIECE
};
static S5: Effect = Effect {
    name: "Jinhsi S5: Frostfire Illumination",
    when: Trigger::Action(&[&PURGE_OF_LIGHT]),
    ..B1304.buff(sequence(5)).worn()
};
static S6: Effect = Effect { name: "Jinhsi S6: Thawing Triumph", when: EPIPHANY, ..B1304.buff(sequence(6)).worn() };

static MATRIX: Effect =
    Effect { name: "Jinhsi: Matrix Buff", rows: rows(&[buff(9102000101)]), stats: matrix_stats!(25.0), ..PIECE };
pub static JINHSI_RESONATOR: Resonator = Resonator {
    effect: Effect {
        name: "Jinhsi",
        at_start: &[Change { gives: &[own(&ERAS_IN_UNITY)], ..CHANGE }],
        on_cast: Some(|f| {
            if let Some(stage) = INCARNATION_STAGES.iter().position(|a| f.runs(a)) {
                for (i, next) in INCARNATION_NEXT.iter().enumerate() {
                    f.hold(next, i32::from(i == stage));
                }
            }
        }),
        ..PIECE
    },
    matrix: Some(&MATRIX),
    ..resonator!(1304, "Jinhsi")
};

fn incarnation() -> Vec<Word> {
    rotation![INCARNATION_MA1, INCARNATION_MA2, CRESCENT_DIVINITY, INCARNATION_MA3, INCARNATION_MA4]
}
fn swap_in_opening() -> Vec<Word> {
    rotation![
        START_LAST,
        BA2.insta(),
        PURGE_OF_LIGHT.every_other(),
        TRAILING_LIGHTS_OF_EONS.insta(),
        SWAP,
        SWAP_IN,
        BA2,
        BA3,
        BA4.insta(),
        OVERFLOWING_RADIANCE.insta(),
        JUE,
        SUHSIN,
        PURGE_OF_LIGHT.every_other(),
        INCARNATION_MA1,
        INCARNATION_MA2.insta(),
        JUMP,
        INCARNATION_MA3.insta(),
        JUMP,
        INCARNATION_MA4,
        ILLUMINOUS_EPIPHANY_UNISON,
        TEMPORAL_BENDER_UNISON,
    ]
}

const JINHSI_LOADOUT: Loadout = Loadout {
    resonator: &JINHSI_RESONATOR,
    weapons: &[&AGES_OF_HARVEST, &RADIANCE_CLEAVER, &LUSTROUS_RAZOR],
    sets: &[five(&JUE_MAINSLOT, &CELESTIAL_LIGHT), five(&SUHSIN_MAINSLOT, &SWORN_VIGIL)],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Spectro3, Main::ATK1]),
    substats: || substats([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Skill, Sub::FlatAtk, Sub::Liberation]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Skill, Sub::FlatAtk, Sub::Liberation, Sub::Basic])
    },
    ..LOADOUT
};
pub static JINHSI: Loadout = Loadout {
    id: 13041,
    rotations: |_| {
        let every_other = [
            swap_in_opening(),
            rotation![LOONGS_HALO.previsit(), OVERFLOWING_RADIANCE.insta(), DODGE],
            incarnation(),
            rotation![
                JUE,
                SUHSIN,
                ILLUMINOUS_EPIPHANY_UNISON,
                PURGE_OF_LIGHT.every_other(),
                TEMPORAL_BENDER_UNISON,
                LOONGS_HALO,
                OVERFLOWING_RADIANCE.insta(),
                DODGE,
            ],
            incarnation(),
            rotation![ILLUMINOUS_EPIPHANY, TEMPORAL_BENDER_CAST],
        ];
        let support = [
            swap_in_opening(),
            rotation![LOONGS_HALO, OVERFLOWING_RADIANCE.insta(), DODGE, JUE, SUHSIN],
            incarnation(),
            rotation![ILLUMINOUS_EPIPHANY_UNISON, PURGE_OF_LIGHT.every_other(), TEMPORAL_BENDER_UNISON],
        ];
        vec![every_other.concat(), support.concat()]
    },
    ..JINHSI_LOADOUT
};
pub static JINHSI_FULL: Loadout = Loadout {
    id: 13042,
    rotations: |_| {
        let full = [
            rotation![
                START_LAST,
                BA1.insta(),
                PURGE_OF_LIGHT,
                TRAILING_LIGHTS_OF_EONS.insta(),
                SWAP,
                LOONGS_HALO.previsit(),
                OVERFLOWING_RADIANCE,
            ],
            incarnation(),
            rotation![
                JUE,
                SUHSIN,
                ILLUMINOUS_EPIPHANY_UNISON,
                TEMPORAL_BENDER_UNISON,
                LOONGS_HALO,
                OVERFLOWING_RADIANCE,
            ],
            incarnation(),
            rotation![ILLUMINOUS_EPIPHANY, PURGE_OF_LIGHT, TEMPORAL_BENDER_CAST],
        ];
        vec![full.concat()]
    },
    ..JINHSI_LOADOUT
};
