use crate::echoes::lahairoi::{
    REACTOR_HUSK, REACTOR_HUSK_MAINSLOT, SPACETREK_EXPLORER, SPACETREK_EXPLORER_MAINSLOT, STARRY_RADIANCE,
};
use crate::echoes::mainstats::Main;
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::resonators::fusion::jingran::JINGRAN_RESONATOR;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::broadblade::STARFIELD_CALIBRATOR;
use crate::weapons::standard::DISCORD;

const MORNYE_ACTION: Action = Action { element: FUSION, scaling: Scaling::Atk, ..ACTION };
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..MORNYE_ACTION };
const GROUNDED: Option<Position> = Some(Position::Grounded);
const MIDAIR: Option<Position> = Some(Position::Midair);

static WIDE_FIELD: Gear = Gear {
    name: "Mornye: Wide Field Observation Mode",
    duration: Duration::Frames(60 * 30),
    lost_on_swap: true,
    ..BUFF
};
const ENTERS_WIDE_FIELD: Gear = Gear { at_cast: &[Change { gives: &[own(&WIDE_FIELD)], ..CHANGE }], ..BUFF };
static PARRY: Gear = Gear { name: "Mornye: Parry", lost_on_swap: true, ..BUFF };

static BA1: Action = Action {
    label: "Ground State Calibration 1",
    plays: &[play(M1209, "1209001 AM_Attack01")],
    cast_position: GROUNDED,
    input_priority: None,
    ..BASIC_ATTACK
};
static BA1_SWAP_IN: Action = Action { cast_position: GROUNDED, ..on_input(&BA1, Input::SwapIn) };
static BA2: Action = Action {
    label: "Ground State Calibration 2",
    plays: &[play(M1209, "1209002 AM_Attack02")],
    after: &[&BA1, &DC, &EXPECTATION_ERROR],
    gear: Gear { at_cast: &[Change { takes: &[own(&PARRY)], ..CHANGE }], ..BUFF },
    ..BASIC_ATTACK
};
static BA3: Action = Action {
    label: "Ground State Calibration 3",
    plays: &[play(M1209, "1209003 AM_Attack03")],
    after: &[&BA2, &MA],
    ..BASIC_ATTACK
};
static BA4: Action = Action {
    label: "Ground State Calibration 4",
    plays: &[play(M1209, "1209004 AM_Attack04")],
    after: &[&BA3],
    ..BASIC_ATTACK
};
static HA: Action = Action {
    label: "Ground State Calibration",
    cast: Cast::Heavy,
    plays: &[play(M1209, "1209024 AM_H_Attack")],
    ..MORNYE_ACTION
};
static MA: Action = Action {
    label: "Ground State Calibration Plunge",
    plays: &[play(M1209, "1209025 AM_AirAttack_End midair")],
    cast_position: MIDAIR,
    lacks: &[&WIDE_FIELD],
    end_position: GROUNDED,
    input_priority: None,
    ..BASIC_ATTACK
};
static MA_SWAP_IN: Action = Action { cast_position: MIDAIR, lacks: &[&WIDE_FIELD], ..on_input(&MA, Input::SwapIn) };
static DC: Action = Action {
    label: "Ground State Calibration",
    cast: Cast::DodgeCounter,
    plays: &[play(M1209, "1209014 AM_Move_Limit_Attack01")],
    ..MORNYE_ACTION
};
static DODGE_BACK: Action =
    Action { input_priority: Some(0), end_skill: Some(20), anim_priority: Some(&[(0, 6)]), ..GROUND };
static DODGE_FORWARD: Action = Action {
    label: "Forward",
    form_of: Some(&DODGE_BACK),
    input_priority: Some(0),
    chain_frame: Some(10),
    end_skill: Some(21),
    anim_priority: Some(&[(0, 6), (9, 0)]),
    ..GROUND
};

const IN_WIDE_FIELD: Action =
    Action { cast_position: MIDAIR, holds: &[&WIDE_FIELD], stamina_rate: NO_REGEN, ..BASIC_ATTACK };
const WIDE_FIELD_BASIC: Action = Action { needs: &[Need::Most(Bar::Forte2, 9999.0)], ..IN_WIDE_FIELD };
const fn gives_forte2(hit: i32, gives: &'static [(Kind, f64)]) -> Bullet {
    Bullet { at: At::Hit(hit), gives, ..BULLET }
}
const WBA1_MASS: &[(Kind, f64)] = &[(Kind::Forte1, 0.0), (Kind::Forte2, 250.0)];
static WBA1: Action = Action {
    label: "Wide Field Observation 1",
    plays: &[play(M1209, "1209007 AM_AirAttack01")],
    input_priority: None,
    bullets: &[
        gives_forte2(1, WBA1_MASS),
        gives_forte2(2, WBA1_MASS),
        gives_forte2(3, WBA1_MASS),
        gives_forte2(4, WBA1_MASS),
    ],
    ..WIDE_FIELD_BASIC
};
const WBA2_MASS: &[(Kind, f64)] = &[(Kind::Forte1, 0.0), (Kind::Forte2, 300.0)];
static WBA2: Action = Action {
    label: "Wide Field Observation 2",
    plays: &[play(M1209, "1209008 AM_AirAttack02")],
    after: &[&WBA1],
    bullets: &[
        gives_forte2(1, WBA2_MASS),
        gives_forte2(2, WBA2_MASS),
        gives_forte2(3, WBA2_MASS),
        gives_forte2(4, WBA2_MASS),
    ],
    ..WIDE_FIELD_BASIC
};
static WBA3: Action = Action {
    label: "Wide Field Observation 3",
    plays: &[play(M1209, "1209009 AM_AirAttack03")],
    after: &[&WBA2, &WDC],
    bullets: &[
        gives_forte2(1, &[(Kind::Forte1, 0.0), (Kind::Forte2, 900.0)]),
        gives_forte2(2, &[(Kind::Forte2, 450.0)]),
        gives_forte2(3, &[(Kind::Forte1, 0.0), (Kind::Forte2, 450.0)]),
    ],
    ..WIDE_FIELD_BASIC
};
static WDC: Action = Action {
    label: "Wide Field Observation",
    cast: Cast::DodgeCounter,
    plays: &[play(M1209, "1209015 AM_Move_Limit_AirAttack")],
    input_priority: None,
    bullets: &[gives_forte2(4, &[(Kind::Forte2, 1200.0)])],
    ..IN_WIDE_FIELD
};
static INVERSION: Action = Action {
    label: "Inversion",
    cast: Cast::Heavy,
    plays: &[play(M1209, "1209006 AM_AttackL_ex")],
    renames: &[(Kind::Forte1, None)],
    needs: &[Need::Least(Bar::Forte2, 10000.0)],
    node: Node::Forte,
    casts: &[(Kind::Forte2, -10000.0)],
    gear: Gear { at_hit: &[Change { gives: &[enemy(&OBSERVATION_MARKER)], ..CHANGE }], ..BUFF },
    ..IN_WIDE_FIELD
};

const FIELD_BLAST: Bullet = Bullet { commit: Some(0), mv: Some(3977.0), ..BULLET };
static SYNTONY_FIELD_HIT: Action = Action {
    label: "Forte - Syntony Field",
    end_skill: Some(0),
    node: Node::Forte,
    kind: Some(LIBERATION),
    bullets: &[
        FIELD_BLAST,
        Bullet { at: At::Frame(27), ..FIELD_BLAST },
        Bullet { at: At::Frame(54), ..FIELD_BLAST },
        Bullet { at: At::Frame(81), ..FIELD_BLAST },
        Bullet { at: At::Frame(108), ..FIELD_BLAST },
    ],
    gear: Gear {
        on_cast: Some(|f| {
            let (team, high) = (f.team(), f.team_stacks(&HIGH_SYNTONY_FIELD) > 0);
            f.apply_on(team, if high { &HIGH_SYNTONY_FIELD } else { &SYNTONY_FIELD }, 1);
            f.apply_on(team, &SYNTONY_HEALS, HEALS_IN_FIELD);
        }),
        ..BUFF
    },
    ..MORNYE_ACTION
};
const EVENT: Bullet = Bullet { element: Some(ANY), kind: Some(ANY), subtype: Some(ANY), ..BULLET };
const RAISES_FIELD: Bullet = Bullet {
    on_hit: Some(|f| {
        f.cancel(&[&SYNTONY_FIELD_HIT]);
        f.queue(&SYNTONY_FIELD_HIT);
    }),
    ..EVENT
};
const HEALS_IN_FIELD: i32 = 8;
static SYNTONY_HEALS: Gear =
    coordinated("Mornye: Syntony Field (heals)", HEALS_IN_FIELD, 180, &MORNYE_RESONATOR, Fire::Do(heal));

// The data has the field's own blasts among its hits.
const SHIFT_PLAY: Play = play(M1209, "1209005 AM_AttackL");
static GEOPOTENTIAL_SHIFT: Action = Action {
    label: "Geopotential Shift",
    cast: Cast::Heavy,
    plays: &[Play { hits: &[SHIFT_PLAY.hits[0], SHIFT_PLAY.hits[2]], ..SHIFT_PLAY }],
    end_position: MIDAIR,
    input_priority: Some(1),
    needs: &[Need::Least(Bar::Forte1, 10000.0)],
    node: Node::Forte,
    bullets: &[Bullet { at: At::Frame(58), gives: &[(Kind::Forte1, -10000.0)], ..RAISES_FIELD }],
    gear: ENTERS_WIDE_FIELD,
    ..MORNYE_ACTION
};

static EXPECTATION_ERROR: Action = Action {
    label: "Expectation Error",
    cast: Cast::Skill,
    plays: &[play(M1209, "1209021 AM_Skill01")],
    gear: Gear { at_cast: &[Change { gives: &[own(&PARRY), own(&HEALS)], ..CHANGE }], ..BUFF },
    ..MORNYE_ACTION
};
static OPTIMAL_SOLUTION: Action = Action {
    label: "Optimal Solution",
    cast: Cast::Skill,
    plays: &[play(M1209, "1209022 AM_Skill01_1")],
    holds: &[&PARRY],
    gear: Gear {
        on_cast: Some(|f| {
            f.revoke(&PARRY);
            f.reduce_cooldown(&EXPECTATION_ERROR, 60 * 2);
        }),
        ..BUFF
    },
    ..MORNYE_ACTION
};
static DISTRIBUTED_ARRAY: Action = Action {
    label: "Distributed Array",
    cast: Cast::Skill,
    plays: &[play(M1209, "1209023 AM_Skill02")],
    bullets: &[
        gives_forte2(1, &[(Kind::Forte1, 0.0), (Kind::Forte2, 1500.0)]),
        gives_forte2(2, &[(Kind::Forte2, 1500.0)]),
        gives_forte2(3, &[(Kind::Forte1, 0.0), (Kind::Forte2, 1500.0)]),
        gives_forte2(4, &[(Kind::Forte2, 1500.0)]),
        Bullet { at_hit: &[Change { gives: &[own(&HEALS)], ..CHANGE }], ..EVENT },
    ],
    ..IN_WIDE_FIELD
};
const IN_FIELD: Trigger = Trigger::Any(&[Trigger::Team(&SYNTONY_FIELD), Trigger::Team(&HIGH_SYNTONY_FIELD)]);
static CRITICAL_PROTOCOL: Action = Action {
    label: "Critical Protocol",
    cast: Cast::Liberation,
    scaling: Scaling::Def,
    plays: &[play(M1209, "1209200 AM_Burst")],
    gear: Gear {
        at_cast: &[
            Change { gives: &[own(&CRITICAL_PROTOCOL_BUFF)], ..CHANGE },
            Change {
                when: IN_FIELD,
                takes: &[team(&SYNTONY_FIELD)],
                gives: &[team(&HIGH_SYNTONY_FIELD), team(&SYNTONY_HEALS).n(HEALS_IN_FIELD)],
                ..CHANGE
            },
        ],
        ..BUFF
    },
    ..MORNYE_ACTION
};
static CONVERGENCE: Action = Action {
    label: "Convergence",
    cast: Cast::Intro,
    plays: &[play(M1209, "1209400 AM_SkillQTE").first_hits(1)],
    end_position: MIDAIR,
    bullets: &[Bullet { at: At::Frame(70), commit: Some(38), ..RAISES_FIELD }],
    empties: [true, false, false],
    gear: ENTERS_WIDE_FIELD,
    ..MORNYE_ACTION
};
static RECURSION: Action = Action {
    label: "Recursion",
    cast: Cast::Outro,
    end_skill: Some(0),
    gear: Gear { at_cast: &[Change { gives: &[team(&RECURSION_BUFF)], ..CHANGE }], ..BUFF },
    ..MORNYE_ACTION
};
static PARTICLE_JET: Action = Action {
    label: "Particle Jet",
    end_skill: Some(0),
    node: Node::Forte,
    cast: Cast::RuptureResponse,
    kind: Some(RUPTURE),
    scaling: Scaling::Tune,
    bullets: &[Bullet { mv: Some(29822.0), ..BULLET }],
    ..MORNYE_ACTION
};
static MORNYE_BREAK: Action = Action { end_position: MIDAIR, ..tune_break(94, 64, BROADBLADE_BREAK) };

fn she_holds(f: &Fight, gear: G) -> bool {
    f.holds(f.member_of(&MORNYE_RESONATOR), gear)
}
const SYNTONY: Gear = Gear {
    duration: Duration::Frames(60 * 25),
    stats: &[(OfftuneBuildup, 50.0, ANY)],
    pays: &[Pay {
        when: Trigger::If(|f| she_holds(f, &S2)),
        stats: &[(OfftuneBuildup, 20.0, ANY)],
        by: Some(&S2),
        ..PAY
    }],
    ..BUFF
};
static SYNTONY_FIELD: Gear = Gear { name: "Mornye: Syntony Field", ..SYNTONY };
static HIGH_SYNTONY_FIELD: Gear = Gear {
    name: "Mornye: High Syntony Field",
    stats: &[(OfftuneBuildup, 50.0, ANY), (BonusDef, 20.0, ANY)],
    ..SYNTONY
};
static RECURSION_BUFF: Gear =
    Gear { name: "Mornye: Outro", duration: Duration::Frames(60 * 30), stats: &[(Amp, 25.0, ANY)], ..BUFF };
static CRITICAL_PROTOCOL_BUFF: Gear = Gear {
    name: "Mornye: Critical Protocol",
    convert: Some(|f, row| {
        if f.runs(&CRITICAL_PROTOCOL) {
            let converted = row.get(ER) - 100.0;
            row.add(CritRate, (0.5 * converted).min(80.0), ANY);
            row.add(CritDmg, converted.min(160.0), ANY);
        }
    }),
    lost_after: Some(Trigger::Action(&[&CRITICAL_PROTOCOL])),
    ..BUFF
};
static OBSERVATION_MARKER: Gear = Gear {
    name: "Mornye: Observation Marker",
    duration: Duration::Frames(60 * 30),
    every_hit: Some(|f| {
        if f.runs(&TUNE_BREAK) {
            f.revoke_on(f.enemy(), &INTERFERED_MARKER);
            f.apply_on(f.enemy(), &INTERFERED_MARKER, 1);
        }
    }),
    ..BUFF
};
const INTERFERED: Trigger = Trigger::Any(&[Trigger::Enemy(&RUPTURE_INTERFERED), Trigger::Enemy(&STRAIN_INTERFERED)]);
static INTERFERED_MARKER: Gear = Gear {
    name: "Mornye: Interfered Marker",
    duration: Duration::By(|f, _| if she_holds(f, &S1) { 60 * 20 } else { 60 * 8 }),
    pays: &[
        Pay { when: INTERFERED, stats: &[(DmgBonus, 40.0, ANY)], ..PAY },
        Pay {
            when: Trigger::All(&[Trigger::Not(&INTERFERED), Trigger::If(|f| she_holds(f, &S1))]),
            stats: &[(DmgBonus, 40.0, ANY)],
            by: Some(&S1),
            ..PAY
        },
        Pay { when: Trigger::If(|f| she_holds(f, &S2)), stats: &[(CritDmg, 32.0, ANY)], by: Some(&S2), ..PAY },
    ],
    ..BUFF
};

static INHERENT_1: Gear = Gear {
    name: "Inherent: Blueprint",
    stats: &[(ER, 10.0, ANY)],
    at_cast: &[Change { when: Trigger::Action(&[&CONVERGENCE, &WBA3]), gains: concerto(2000.0), ..CHANGE }],
    ..PIECE
};
static INHERENT_2: Gear = Gear { name: "Inherent: Boundedness", ..PIECE };

static S1: Gear = Gear {
    name: "Mornye S1: The Silent Observer",
    at_hit: &[Change {
        when: Trigger::Action(&[&INVERSION]),
        takes: &[enemy(&INTERFERED_MARKER)],
        gives: &[enemy(&INTERFERED_MARKER)],
        ..CHANGE
    }],
    ..PIECE
};
static S2: Gear = Gear { name: "Mornye S2: Morning Star of Entropy", ..PIECE };
static S3: Gear = Gear {
    name: "Mornye S3: Blueprint of Recursion",
    at_cast: &[Change {
        when: Trigger::Action(&[&DISTRIBUTED_ARRAY]),
        gains: Some(Gain { concerto: 2500.0, forte: [0.0, 10000.0, 0.0], ..GAIN }),
        ..CHANGE
    }],
    ..PIECE
};
static S4: Gear = Gear { name: "Mornye S4: Latent Variables of the Cosmos", ..PIECE };
static S5: Gear = Gear {
    name: "Mornye S5: Time Dilation Effect",
    pays: &[
        Pay { when: Trigger::Action(&[&CRITICAL_PROTOCOL]), stats: &[(MulMv, 40.0, ANY)], ..PAY },
        Pay { when: Trigger::Action(&[&PARTICLE_JET]), stats: &[(MulMv, 160.0, ANY)], ..PAY },
    ],
    ..PIECE
};
static S6: Gear = Gear {
    name: "Mornye S6: To the Far Shores of the Stars",
    stats: &[(DmgBonus, 400.0, ANY)],
    when: Trigger::Action(&[&CRITICAL_PROTOCOL]),
    ..PIECE
};

static TALENTS: Gear =
    Gear { name: "Mornye: Talents", stats: &[(BonusDef, 15.1999999, ANY), (HealingBonus, 12.0, ANY)], ..PIECE };
static MORNYE_STRAIN_PAYOUT: Gear = STRAIN_PAYOUT;
pub static MORNYE_RESONATOR: Resonator = Resonator {
    id: 1209,
    name: "Mornye",
    element: FUSION,
    weapon: WeaponType::Broadblade,
    body: Body::FemaleMS,
    stats: &[(BaseHp, 15375.0, ANY), (BaseAtk, 287.5, ANY), (BaseDef, 1356.6642, ANY), (TBB, 10.0, ANY)],
    gear: Gear {
        name: "Mornye",
        on_start: Some(|f| f.raise_max(&STRAIN_INTERFERED, 1)),
        at_start: &[Change { gives: &[own(&MORNYE_STRAIN_PAYOUT)], ..CHANGE }],
        every_hit: Some(|f| {
            if broke_into(f, &RUPTURE_INTERFERED) {
                f.queue(&PARTICLE_JET);
            }
        }),
        ..PIECE
    },
    talent: &TALENTS,
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 17500.0,
    max_forte: [10000.0, 10000.0, 0.0],
    actions: &[
        &BA1,
        &BA1_SWAP_IN,
        &BA2,
        &BA3,
        &BA4,
        &HA,
        &MA,
        &MA_SWAP_IN,
        &DC,
        &WBA1,
        &WBA2,
        &WBA3,
        &WDC,
        &GEOPOTENTIAL_SHIFT,
        &INVERSION,
        &EXPECTATION_ERROR,
        &OPTIMAL_SOLUTION,
        &DISTRIBUTED_ARRAY,
        &CRITICAL_PROTOCOL,
        &CONVERGENCE,
        &RECURSION,
        &DODGE_BACK,
        &DODGE_FORWARD,
        &MORNYE_BREAK,
    ],
    ..RESONATOR
};

fn visits(wide_field: Vec<Word>) -> Vec<Word> {
    [
        rotation![START_LAST, BA1.hit(1), EXPECTATION_ERROR, SWAP],
        rotation![SWAP_IN, BA1, BA2, BA3, GEOPOTENTIAL_SHIFT, CONVERGENCE],
        wide_field,
        rotation![REACTOR_HUSK.insta(), SPACETREK_EXPLORER, RECURSION],
    ]
    .concat()
}
pub static MORNYE: Loadout = Loadout {
    id: 12091,
    resonator: &MORNYE_RESONATOR,
    weapons: &[&STARFIELD_CALIBRATOR, &DISCORD],
    sets: &[
        five(&REACTOR_HUSK_MAINSLOT, &STARRY_RADIANCE),
        five(&SPACETREK_EXPLORER_MAINSLOT, &STARRY_RADIANCE).requires(&[&JINGRAN_RESONATOR]),
    ],
    mainstats: || vec![vec![Main::DEF4, Main::ER3, Main::ER3, Main::DEF1, Main::DEF1]],
    substats: || substats([Sub::Er, Sub::CritDmg, Sub::CritRate, Sub::Liberation, Sub::DefPct, Sub::Basic]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::Er, Sub::Liberation, Sub::DefPct, Sub::Basic, Sub::Heavy])
    },
    rotations: |sequence| {
        if sequence < 3 {
            return vec![visits(rotation![CRITICAL_PROTOCOL, DISTRIBUTED_ARRAY, WBA1, WBA2, WBA3, INVERSION])];
        }
        vec![
            visits(rotation![CRITICAL_PROTOCOL, WBA1, WBA2, DISTRIBUTED_ARRAY, INVERSION]),
            visits(rotation![DISTRIBUTED_ARRAY, INVERSION, WBA1, WBA2, CRITICAL_PROTOCOL]),
            visits(rotation![WBA1, WBA2, WBA3, DISTRIBUTED_ARRAY, INVERSION, CRITICAL_PROTOCOL]),
        ]
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    min_er: 260.0,
    times_breaks_below: 1,
    ..LOADOUT
};
