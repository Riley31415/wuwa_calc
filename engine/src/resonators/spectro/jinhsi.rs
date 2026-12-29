use crate::buffs;
use crate::buffs::{B1304, buff};
use crate::echoes::jinzhou::{CELESTIAL_LIGHT, JUE, JUE_MAINSLOT};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::mengzhou::{SUHSIN, SUHSIN_MAINSLOT, SWORN_VIGIL};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::matrix_stats;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::broadblade::AGES_OF_HARVEST;
use crate::weapons::standard::{LUSTROUS_RAZOR, RADIANCE_CLEAVER};

const BASIC_ATTACK: Action = Action { input_priority: 1, ..ACTION };

static RADIANCE_WINDOW: Gear = Gear {
    name: "Jinhsi: Overflowing Radiance",
    rows: rows(&["1304001001"]),
    duration: Duration::Frames(60 * 5),
    lost_on: Trigger::Action(&[&OVERFLOWING_RADIANCE]),
    ..BUFF
};
static INCARNATION: Gear = Gear {
    name: "Jinhsi: Incarnation",
    rows: rows(&["1304001002", "1304110001"]),
    duration: Duration::Frames(60 * 10),
    lost_with_it: &[&INCARNATION_NEXT[0], &INCARNATION_NEXT[1], &INCARNATION_NEXT[2]],
    ..BUFF
};
static ORDINATION_GLOW: Gear = Gear {
    name: "Jinhsi: Ordination Glow",
    rows: rows(&["1304001004"]),
    duration: Duration::Frames(60 * 5),
    lost_on: EPIPHANY,
    ..BUFF
};

static BA1: Action = Action {
    label: "Slash of Breaking Dawn 1",
    plays: &[play(M1304, "1304001 AM_Attack01")],
    cast_position: Grounded,
    lacks: &[&ORDINATION_GLOW],
    input_priority: 0,
    ..BASIC_ATTACK
};
static BA2: Action = Action {
    label: "Slash of Breaking Dawn 2",
    plays: &[play(M1304, "1304002 AM_Attack02")],
    after: &[&BA1],
    cast_position: Grounded,
    lacks: &[&ORDINATION_GLOW],
    ..BASIC_ATTACK
};
static BA2_SWAP_IN: Action = Action { cast_position: Grounded, ..on_input(&BA2, Input::SwapIn) };
static BA3: Action = Action {
    label: "Slash of Breaking Dawn 3",
    plays: &[play(M1304, "1304003 AM_Attack03")],
    after: &[&BA2],
    ..BASIC_ATTACK
};
static BA4: Action = Action {
    label: "Slash of Breaking Dawn 4",
    plays: &[play(M1304, "1304004 AM_Attack04")],
    after: &[&BA3],
    gear: Gear { at_cast: &[Change { gives: &[own(&RADIANCE_WINDOW)], ..CHANGE }], ..BUFF },
    ..BASIC_ATTACK
};
static HA: Action = Action { label: "Slash of Breaking Dawn", plays: &[play(M1304, "1304100 AM_Attack06")], ..ACTION };
static MA: Action = Action {
    label: "Slash of Breaking Dawn Plunge",
    plays: &[play(M1304, "1304006 AM_AirAttack_Start"), play(M1304, "1304006 AM_AirAttack_End midair")],
    cast_position: Midair,
    lacks: &[&ORDINATION_GLOW],
    end_position: Grounded,
    also: &[Input::SwapIn],
    input_priority: 0,
    ..BASIC_ATTACK
};
static DC: Action = Action {
    label: "Slash of Breaking Dawn",
    plays: &[play(M1304, "1304600 AM_Attack03_LimitDodge")],
    input_priority: 11,
    ..ACTION
};

static SKILL_CD: Cooldown = Cooldown { frames: 60 * 3, ..COOLDOWN };
static TRAILING_LIGHTS_OF_EONS: Action = Action {
    label: "Trailing Lights of Eons",
    plays: &[play(M1304, "1304200 AM_Skill01_1")],
    shared_cooldown: Some(&SKILL_CD),
    ..ACTION
};
static OVERFLOWING_RADIANCE: Action = Action {
    label: "Overflowing Radiance",
    plays: &[play(M1304, "1304210 AM_Skill01_2")],
    input_priority: 1,
    holds: &[&RADIANCE_WINDOW],
    gear: Gear { at_cast: &[Change { gives: &[own(&INCARNATION)], ..CHANGE }], ..BUFF },
    ..ACTION
};

const IN_INCARNATION: Action = Action { node: Node::Forte, input_priority: 3, holds: &[&INCARNATION], ..ACTION };
static INCARNATION1: Action = Action {
    label: "Incarnation 1",
    plays: &[play(M1304, "1304101 AM_Skill_Attack01")],
    input_priority: 2,
    lacks: &[&ORDINATION_GLOW],
    also: &[Input::SwapIn],
    ..IN_INCARNATION
};
static INCARNATION2: Action = Action {
    label: "Incarnation 2",
    plays: &[play(M1304, "1304102 AM_Skill_Attack02")],
    after: &[&INCARNATION1],
    ..IN_INCARNATION
};
static INCARNATION3: Action = Action {
    label: "Incarnation 3",
    plays: &[play(M1304, "1304103 AM_Skill_Attack03")],
    after: &[&INCARNATION2],
    ..IN_INCARNATION
};
static INCARNATION4: Action = Action {
    label: "Incarnation 4",
    plays: &[play(M1304, "1304104 AM_Skill_Attack04")],
    after: &[&INCARNATION3],
    gear: Gear {
        at_cast: &[Change { takes: &[own(&INCARNATION)], gives: &[own(&ORDINATION_GLOW)], ..CHANGE }],
        ..BUFF
    },
    ..IN_INCARNATION
};
static INCARNATION_STAGES: [&Action; 4] = [&INCARNATION1, &INCARNATION2, &INCARNATION3, &INCARNATION4];
static INCARNATION_NEXT: [Gear; 3] = [
    Gear { rows: rows(&["1304001008"]), ..BUFF },
    Gear { rows: rows(&["1304001009"]), ..BUFF },
    Gear { rows: rows(&["1304001010"]), ..BUFF },
];
static INCARNATION2_SWAP_IN: Action = Action {
    holds: &[&INCARNATION, &INCARNATION_NEXT[0]],
    lacks: &[&ORDINATION_GLOW],
    ..on_input(&INCARNATION2, Input::SwapIn)
};
static INCARNATION3_SWAP_IN: Action = Action {
    holds: &[&INCARNATION, &INCARNATION_NEXT[1]],
    lacks: &[&ORDINATION_GLOW],
    ..on_input(&INCARNATION3, Input::SwapIn)
};
static INCARNATION4_SWAP_IN: Action = Action {
    holds: &[&INCARNATION, &INCARNATION_NEXT[2]],
    lacks: &[&ORDINATION_GLOW],
    ..on_input(&INCARNATION4, Input::SwapIn)
};
static INCARNATION_HEAVY: Action = Action {
    label: "Incarnation",
    node: Node::Forte,
    plays: &[play(M1304, "1304106 AM_SkillAirAttack_Start"), play(M1304, "1304106 AM_SkillAirAttack_End")],
    holds: &[&ORDINATION_GLOW],
    ..ACTION
};
static INCARNATION_HEAVY_SWAP_IN: Action =
    Action { cast_position: Midair, holds: &[&ORDINATION_GLOW], ..on_input(&INCARNATION_HEAVY, Input::SwapIn) };
static INCARNATION_COUNTER: Action = Action {
    label: "Incarnation",
    node: Node::Forte,
    plays: &[play(M1304, "1304601 AM_Skill03_LimitDodge")],
    input_priority: 14,
    holds: &[&INCARNATION],
    ..ACTION
};
static CRESCENT_DIVINITY: Action = Action {
    label: "Crescent Divinity",
    node: Node::Forte,
    plays: &[play(M1304, "1304110 AM_Skill03")],
    input_priority: 1,
    holds: &[&INCARNATION],
    cooldown: Some(60 * 10),
    shared_cooldown: Some(&SKILL_CD),
    ..ACTION
};

const ILLUMINOUS_EPIPHANY_DEF: Action = Action {
    label: "Illuminous Epiphany",
    node: Node::Forte,
    plays: &[play(M1304, "1304310 AM_Skill02")],
    input_priority: 1,
    holds: &[&ORDINATION_GLOW],
    gear: Gear { on_cast: Some(release_incandescence), ..BUFF },
    ..ACTION
};
static ILLUMINOUS_EPIPHANY: Action = ILLUMINOUS_EPIPHANY_DEF;
static ILLUMINOUS_EPIPHANY_UNISON: Action = Action {
    input_priority: 2,
    cooldown: Some(60 * 25),
    gear: Gear {
        on_cast: Some(release_incandescence),
        at_cast: &[Change { gives: &[own(&UNISON)], ..CHANGE }],
        ..BUFF
    },
    ..ILLUMINOUS_EPIPHANY_DEF
};
const EPIPHANY: Trigger = Trigger::Action(&[&ILLUMINOUS_EPIPHANY, &ILLUMINOUS_EPIPHANY_UNISON]);

static PURGE_OF_LIGHT: Action = Action {
    label: "Purge of Light",
    plays: &[play(M1304, "1304300 AM_Burst01")],
    casts: &[(Energy, -15000.0)],
    ..ACTION
};
static LOONGS_HALO: Action = Action {
    label: "Loong's Halo",
    plays: &[play(M1304, "1304402 AM_SkillQte")],
    gear: Gear {
        at_cast: &[Change {
            when: Trigger::Not(&Trigger::Held(&INCARNATION)),
            gives: &[own(&RADIANCE_WINDOW)],
            ..CHANGE
        }],
        ..BUFF
    },
    ..ACTION
};
const OUTRO_DEF: Action = Action {
    label: "Temporal Bender",
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    gear: Gear { at_cast: &[Change { gives: &[own(&TEMPORAL_BENDER)], ..CHANGE }], ..BUFF },
    ..ACTION
};
static TEMPORAL_BENDER_CAST: Action = OUTRO_DEF;
static TEMPORAL_BENDER_UNISON: Action = Action {
    label: "Temporal Bender (Unison)",
    form_of: Some(&TEMPORAL_BENDER_CAST),
    casts: &[(Concerto, 0.0)],
    holds: &[&UNISON],
    input_priority: 1,
    ..OUTRO_DEF
};
static TEMPORAL_BENDER: Gear =
    Gear { name: "Jinhsi: Temporal Bender", rows: rows(&["1304710003"]), duration: Duration::Frames(60 * 20), ..BUFF };

const ERAS_ELEMENTS: [Tag; 6] = [AERO, ELECTRO, FUSION, GLACIO, SPECTRO, HAVOC];
// By element; a stack count is the fight frame it reopens at.
const ERAS_CHANNEL: Gear = Gear { max_stacks: 1_000_000_000, ..MARKER };
static ERAS_ANY: [Gear; 6] = [ERAS_CHANNEL; 6];
static ERAS_COORDINATED: [Gear; 6] = [ERAS_CHANNEL; 6];
static ERAS_IN_UNITY: Gear = Gear {
    name: "Jinhsi: Eras in Unity",
    rows: rows(&[
        "1304701001",
        "1304701002",
        "1304701003",
        "1304701004",
        "1304702001",
        "1304702002",
        "1304702003",
        "1304702004",
        "1304703001",
        "1304703002",
        "1304703003",
        "1304703004",
        "1304704001",
        "1304704002",
        "1304704003",
        "1304704004",
        "1304705001",
        "1304705002",
        "1304705003",
        "1304705004",
        "1304706001",
        "1304706002",
        "1304706003",
        "1304706004",
    ]),
    every_hit: Some(|f| {
        let element = ERAS_ELEMENTS.iter().position(|&element| f.is_type(element));
        let Some(element) = element.filter(|_| f.scaling() != Scaling::Dot && !f.is_type(ECHO)) else {
            return;
        };
        let now = f.clock.game;
        let shut = now + if f.is_held(&TEMPORAL_BENDER) { 60 } else { 180 };
        if f.stacks_of(&ERAS_ANY[element]) <= now {
            f.hold(&ERAS_ANY[element], shut);
            f.apply_on(f.team(), &INCANDESCENCE, 1);
        }
        if f.is_type(COORDINATED) && f.stacks_of(&ERAS_COORDINATED[element]) <= now {
            f.hold(&ERAS_COORDINATED[element], shut);
            f.apply_on(f.team(), &INCANDESCENCE, 2);
        }
    }),
    ..BUFF
};
static INCANDESCENCE: Gear = Gear {
    name: "Jinhsi: Incandescence",
    rows: rows(&["1304700001", "1304700002", "1304001006"]),
    max_stacks: 50,
    ..BUFF
};
static RELEASED_INCANDESCENCE: Gear = Gear {
    name: "Jinhsi: Incandescence (Released)",
    rows: rows(&["1304720001", "1304720002", "1304720003"]),
    max_stacks: 50,
    stats: &[(AddMv, 4454.0, ANY)],
    per_stack: true,
    when: Trigger::Any(&[Trigger::Bullet(&ILLUMINOUS_EPIPHANY, -1), Trigger::Bullet(&ILLUMINOUS_EPIPHANY_UNISON, -1)]),
    lost_after: EPIPHANY,
    ..BUFF
};
fn release_incandescence(f: &mut Fight) {
    let gathered = f.team_stacks(&INCANDESCENCE);
    if gathered > 0 {
        f.remove_on(f.team(), &INCANDESCENCE, gathered);
        f.apply(&RELEASED_INCANDESCENCE, gathered);
    }
}

static INHERENT_1: Gear = Gear { name: "Inherent: Radiant Surge", ..buff(B1304, "1304800100").worn() };
static INHERENT_2: Gear = Gear {
    name: "Inherent: Converged Flash",
    rows: rows(&["1304800200"]),
    stats: &[(MulMv, 50.0, ANY)],
    when: Trigger::Action(&[&LOONGS_HALO]),
    ..PIECE
};

static HERALD_OF_REVIVAL: Gear = Gear {
    name: "Jinhsi S1: Herald of Revival",
    rows: rows(&["1304900101", "1304900102"]),
    duration: Duration::Frames(60 * 6),
    when: EPIPHANY,
    lost_after: EPIPHANY,
    ..buff(B1304, "1304900102")
};
static S1: Gear = Gear {
    name: "Jinhsi S1: Abyssal Ascension",
    rows: rows(&["1304900100"]),
    at_cast: &[Change {
        when: Trigger::Action(&[&INCARNATION1, &INCARNATION2, &INCARNATION3, &INCARNATION4, &CRESCENT_DIVINITY]),
        gives: &[own(&HERALD_OF_REVIVAL)],
        ..CHANGE
    }],
    ..PIECE
};
static S2: Gear = Gear {
    name: "Jinhsi S2: Chronofrost Repose",
    rows: rows(&["1304900200", "1304900201", "1304900202"]),
    at_start: &[Change { gives: &[team(&INCANDESCENCE).n(50)], ..CHANGE }],
    ..PIECE
};
static IMMORTALS_DESCENDANCY: Gear =
    Gear { name: "Jinhsi S3: Immortal's Descendancy", expires_by: 0, ..buff(B1304, "1304900302") };
static S3: Gear = Gear {
    name: "Jinhsi S3: Celestial Incarnate",
    rows: rows(&["1304900300"]),
    at_cast: &[Change { when: Trigger::Action(&[&LOONGS_HALO]), gives: &[own(&IMMORTALS_DESCENDANCY)], ..CHANGE }],
    ..PIECE
};
static S4_TEAM: Gear = Gear {
    name: "Jinhsi S4: Benevolent Grace",
    ..buffs!(B1304, "1304900401", "1304900402", "1304900403", "1304900404", "1304900405", "1304900406")
};
static S4: Gear = Gear {
    name: "Jinhsi S4: Benevolent Grace",
    rows: rows(&["1304900400", "1304900410"]),
    at_cast: &[Change {
        when: Trigger::Any(&[Trigger::Action(&[&PURGE_OF_LIGHT]), EPIPHANY]),
        gives: &[team(&S4_TEAM)],
        ..CHANGE
    }],
    ..PIECE
};
static S5: Gear = Gear {
    name: "Jinhsi S5: Frostfire Illumination",
    when: Trigger::Action(&[&PURGE_OF_LIGHT]),
    ..buff(B1304, "S5").worn()
};
static S6: Gear = Gear { name: "Jinhsi S6: Thawing Triumph", when: EPIPHANY, ..buff(B1304, "S6").worn() };

static MATRIX: Gear =
    Gear { name: "Jinhsi: Matrix Buff", rows: rows(&["9102000101"]), stats: matrix_stats!(25.0), ..PIECE };
pub static JINHSI_RESONATOR: Resonator = Resonator {
    gear: Gear {
        name: "Jinhsi",
        at_start: &[Change { gives: &[own(&ERAS_IN_UNITY)], ..CHANGE }],
        on_cast: Some(|f| {
            if let Some(stage) = INCARNATION_STAGES.iter().position(|a| f.runs(a)) {
                for (i, next) in INCARNATION_NEXT.iter().enumerate() {
                    f.hold(next, i32::from(i == stage));
                }
            } else if !f.runs(&PERFECT_DODGE)
                && let Some(stage) = INCARNATION_NEXT.iter().position(|next| f.is_held(next))
            {
                f.chain_as(INCARNATION_STAGES[stage].press());
            }
        }),
        ..PIECE
    },
    matrix: Some(&MATRIX),
    ..resonator!(1304, "Jinhsi")
};

fn incarnation() -> Vec<Word> {
    rotation![INCARNATION1, INCARNATION2, CRESCENT_DIVINITY, INCARNATION3, INCARNATION4]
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
        INCARNATION1,
        INCARNATION2.insta(),
        JUMP,
        INCARNATION3.insta(),
        JUMP,
        INCARNATION4,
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
