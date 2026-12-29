use crate::buffs::{B1209, buff, line};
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

const BASIC_ATTACK: Action = Action { input_priority: 1, ..ACTION };

static WIDE_FIELD: Gear = Gear {
    name: "Mornye: Wide Field Observation Mode",
    rows: rows(&["120900001"]),
    duration: Duration::Frames(60 * 30),
    lost_on_swap: true,
    ..BUFF
};
const ENTERS_WIDE_FIELD: Gear = Gear { at_cast: &[Change { gives: &[own(&WIDE_FIELD)], ..CHANGE }], ..BUFF };
static PARRY: Gear = Gear {
    name: "Mornye: Parry",
    rows: rows(&["12090000407", "120900007"]),
    lost_on: Trigger::Action(&[&OPTIMAL_SOLUTION, &BA2]),
    lost_on_swap: true,
    ..BUFF
};

static BA1: Action = Action {
    label: "Ground State Calibration 1",
    plays: &[play(M1209, "1209001 AM_Attack01")],
    cast_position: Grounded,
    input_priority: 0,
    ..BASIC_ATTACK
};
static BA1_SWAP_IN: Action = Action { cast_position: Grounded, ..on_input(&BA1, Input::SwapIn) };
static BA2: Action = Action {
    label: "Ground State Calibration 2",
    plays: &[play(M1209, "1209002 AM_Attack02")],
    after: &[&BA1, &DC, &EXPECTATION_ERROR],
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
    plays: &[play(M1209, "1209024 AM_H_Attack")],
    cast_position: Grounded,
    ..ACTION
};
static MA: Action = Action {
    label: "Ground State Calibration Plunge",
    plays: &[play(M1209, "1209025 AM_AirAttack_End midair")],
    cast_position: Midair,
    lacks: &[&WIDE_FIELD],
    end_position: Grounded,
    input_priority: 0,
    ..BASIC_ATTACK
};
static MA_SWAP_IN: Action = Action { cast_position: Midair, lacks: &[&WIDE_FIELD], ..on_input(&MA, Input::SwapIn) };
static DC: Action =
    Action { label: "Ground State Calibration", plays: &[play(M1209, "1209014 AM_Move_Limit_Attack01")], ..ACTION };
static DODGE_BACK: Action = Action { input_priority: 0, end_skill: Some(20), anim_priority: &[(0, 6)], ..GROUND };
static DODGE_FORWARD: Action = Action {
    label: "Forward",
    form_of: Some(&DODGE_BACK),
    input_priority: 0,
    chain_frame: Some(10),
    end_skill: Some(21),
    anim_priority: &[(0, 6), (9, 0)],
    ..GROUND
};

const IN_WIDE_FIELD: Action =
    Action { cast_position: Midair, holds: &[&WIDE_FIELD], stamina_rate: NO_REGEN, ..BASIC_ATTACK };
const WIDE_FIELD_BASIC: Action = Action { needs: &[Need::Most(Forte2, 9999.0)], ..IN_WIDE_FIELD };
const fn gives_forte2(hit: i32, gives: &'static [(Kind, f64)]) -> Bullet {
    Bullet { at: At::Hit(hit), gives, ..BULLET }
}
const WBA1_MASS: &[(Kind, f64)] = &[(Forte1, 0.0), (Forte2, 250.0)];
static WBA1: Action = Action {
    label: "Wide Field Observation 1",
    plays: &[play(M1209, "1209007 AM_AirAttack01")],
    input_priority: 0,
    bullets: &[
        gives_forte2(1, WBA1_MASS),
        gives_forte2(2, WBA1_MASS),
        gives_forte2(3, WBA1_MASS),
        gives_forte2(4, WBA1_MASS),
    ],
    ..WIDE_FIELD_BASIC
};
const WBA2_MASS: &[(Kind, f64)] = &[(Forte1, 0.0), (Forte2, 300.0)];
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
        gives_forte2(1, &[(Forte1, 0.0), (Forte2, 900.0)]),
        gives_forte2(2, &[(Forte2, 450.0)]),
        gives_forte2(3, &[(Forte1, 0.0), (Forte2, 450.0)]),
    ],
    ..WIDE_FIELD_BASIC
};
static WDC: Action = Action {
    label: "Wide Field Observation",
    plays: &[play(M1209, "1209015 AM_Move_Limit_AirAttack")],
    input_priority: 0,
    bullets: &[gives_forte2(4, &[(Forte2, 1200.0)])],
    ..IN_WIDE_FIELD
};
static GEOPOTENTIAL_SHIFT: Action = Action {
    label: "Geopotential Shift",
    plays: &[Play { hits: &[SHIFT_PLAY.hits[0], SHIFT_PLAY.hits[2]], ..SHIFT_PLAY }],
    cast_position: Grounded,
    end_position: Midair,
    input_priority: 1,
    needs: &[Need::Least(Forte1, 10000.0)],
    node: Node::Forte,
    bullets: &[Bullet { at: At::Frame(58), gives: &[(Forte1, -10000.0)], ..RAISES_FIELD }],
    gear: ENTERS_WIDE_FIELD,
    ..ACTION
};
static INVERSION: Action = Action {
    label: "Inversion",
    plays: &[play(M1209, "1209006 AM_AttackL_ex")],
    renames: &[(Forte1, Kind::None)],
    needs: &[Need::Least(Forte2, 10000.0)],
    node: Node::Forte,
    casts: &[(Forte2, -10000.0)],
    gear: Gear { at_hit: &[Change { gives: &[enemy(&OBSERVATION_MARKER)], ..CHANGE }], ..BUFF },
    ..IN_WIDE_FIELD
};

const FIELD_BLAST: Bullet = Bullet { commit: Some(0), mv: Some(SHIFT_PLAY.hits[1].mv), ..BULLET };
static SYNTONY_FIELD_HIT: Action = Action {
    label: "Forte - Syntony Field",
    element: FUSION,
    scaling: Scaling::Atk,
    end_skill: Some(0),
    node: Node::Forte,
    kind: LIBERATION,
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
            heal(f);
            f.revoke_on(team, &SYNTONY_HEALS);
            f.apply_on(team, &SYNTONY_HEALS, HEALS_IN_FIELD);
        }),
        ..BUFF
    },
    ..ACTION
};
const EVENT: Bullet = Bullet { element: NONE, kind: NONE, subtype: NONE, ..BULLET };
const RAISES_FIELD: Bullet = Bullet {
    on_hit: Some(|f| {
        f.cancel(&[&SYNTONY_FIELD_HIT]);
        f.queue(&SYNTONY_FIELD_HIT);
    }),
    ..EVENT
};
const HEALS_IN_FIELD: i32 = 8;
static SYNTONY_HEALS: Gear = Gear {
    rows: rows(&["bullet 120900508", "bullet 120920003", "1209200004"]),
    ..coordinated("Mornye: Syntony Field (heals)", HEALS_IN_FIELD, 180, &MORNYE_RESONATOR, Fire::Do(heal))
};

// The data has the field's own blasts among its hits.
const SHIFT_PLAY: Play = play(M1209, "1209005 AM_AttackL");

static EXPECTATION_ERROR: Action = Action {
    label: "Expectation Error",
    plays: &[play(M1209, "1209021 AM_Skill01")],
    gear: Gear { at_cast: &[Change { gives: &[own(&PARRY), own(&HEALS)], ..CHANGE }], ..BUFF },
    ..ACTION
};
static OPTIMAL_SOLUTION: Action = Action {
    label: "Optimal Solution",
    input: Input::Auto,
    plays: &[play(M1209, "1209022 AM_Skill01_1")],
    holds: &[&PARRY],
    gear: Gear { on_cast: Some(|f| f.reduce_cooldown(&EXPECTATION_ERROR, 60 * 2)), ..BUFF },
    ..ACTION
};
static DISTRIBUTED_ARRAY: Action = Action {
    label: "Distributed Array",
    plays: &[play(M1209, "1209023 AM_Skill02")],
    bullets: &[
        gives_forte2(1, &[(Forte1, 0.0), (Forte2, 1500.0)]),
        gives_forte2(2, &[(Forte2, 1500.0)]),
        gives_forte2(3, &[(Forte1, 0.0), (Forte2, 1500.0)]),
        gives_forte2(4, &[(Forte2, 1500.0)]),
        Bullet { at_hit: &[Change { gives: &[own(&HEALS)], ..CHANGE }], ..EVENT },
    ],
    ..IN_WIDE_FIELD
};
const IN_FIELD: Trigger = Trigger::Any(&[Trigger::Team(&SYNTONY_FIELD), Trigger::Team(&HIGH_SYNTONY_FIELD)]);
static CRITICAL_PROTOCOL: Action = Action {
    label: "Critical Protocol",
    plays: &[play(M1209, "1209200 AM_Burst")],
    gear: Gear {
        at_cast: &[Change {
            when: IN_FIELD,
            takes: &[team(&SYNTONY_FIELD), team(&SYNTONY_HEALS)],
            gives: &[own(&HEALS), team(&HIGH_SYNTONY_FIELD), team(&SYNTONY_HEALS).n(HEALS_IN_FIELD)],
            ..CHANGE
        }],
        ..BUFF
    },
    ..ACTION
};
static CONVERGENCE: Action = Action {
    label: "Convergence",
    plays: &[play(M1209, "1209400 AM_SkillQTE").first_hits(1)],
    end_position: Midair,
    bullets: &[Bullet { at: At::Frame(70), commit: Some(38), ..RAISES_FIELD }],
    empties: &[Forte1],
    gear: ENTERS_WIDE_FIELD,
    ..ACTION
};
static RECURSION: Action = Action {
    label: "Recursion",
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    gear: Gear { at_cast: &[Change { gives: &[team(&RECURSION_BUFF)], ..CHANGE }], ..BUFF },
    ..ACTION
};
static PARTICLE_JET: Action = Action {
    label: "Particle Jet",
    input: Input::None,
    end_skill: Some(0),
    node: Node::Forte,
    cast: Cast::RuptureResponse,
    scaling: Scaling::Tune,
    plays: &[play(M1209, "damage 120999005").apart()],
    ..ACTION
};
static MORNYE_BREAK: Action = Action { end_position: Midair, ..tune_break(94, 64, BROADBLADE_BREAK) };

fn she_holds(f: &Fight, gear: G) -> bool {
    f.holds(f.member_of(&MORNYE_RESONATOR), gear)
}
const SYNTONY: Gear = Gear {
    rows: rows(&["120900201", "1209005002", "1209200005", "1209200006"]),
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
    rows: rows(&["bullet 120920002", "1209005004", "1209200005", "1209200006", "1209200008"]),
    stats: &[(OfftuneBuildup, 50.0, ANY), line(B1209, "1209200008")],
    ..SYNTONY
};
static RECURSION_BUFF: Gear = Gear { name: "Mornye: Outro", ..buff(B1209, "2002203902") };
const PROTOCOL: Trigger = Trigger::Action(&[&CRITICAL_PROTOCOL]);
static OBSERVATION_MARKER: Gear = Gear {
    name: "Mornye: Observation Marker",
    rows: rows(&["1209300003", "1209300001"]),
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
    rows: rows(&["1209300002", "1209300004", "1209300008", "passive 1209300007"]),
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

static ANALYSIS_COOLDOWN: Gear = Gear { rows: rows(&["1209600001"]), duration: Duration::Frames(60 * 20), ..BUFF };
static CONVERGENCE_COOLDOWN: Gear = Gear { rows: rows(&["1209600002"]), duration: Duration::Frames(60 * 20), ..BUFF };
static INHERENT_1: Gear = Gear {
    name: "Inherent: Blueprint",
    rows: rows(&["1209600010", "1209600001", "1209600002", "1209600003"]),
    stats: &[line(B1209, "1209600010")],
    at_cast: &[
        Change {
            when: Trigger::All(&[Trigger::Action(&[&WBA3]), Trigger::Not(&Trigger::Held(&ANALYSIS_COOLDOWN))]),
            gives: &[own(&ANALYSIS_COOLDOWN)],
            gains: &[(Concerto, 2000.0)],
            ..CHANGE
        },
        Change {
            when: Trigger::All(&[
                Trigger::Action(&[&CONVERGENCE]),
                Trigger::Not(&Trigger::Held(&CONVERGENCE_COOLDOWN)),
            ]),
            gives: &[own(&CONVERGENCE_COOLDOWN)],
            gains: &[(Concerto, 2000.0)],
            ..CHANGE
        },
    ],
    ..PIECE
};
static INHERENT_2: Gear = Gear { name: "Inherent: Boundedness", ..PIECE };

static S1: Gear = Gear {
    name: "Mornye S1: The Silent Observer",
    rows: rows(&["1209700010", "1209300001"]),
    at_hit: &[Change {
        when: Trigger::Action(&[&INVERSION]),
        takes: &[enemy(&INTERFERED_MARKER)],
        gives: &[enemy(&INTERFERED_MARKER)],
        ..CHANGE
    }],
    ..PIECE
};
static S2: Gear = Gear { name: "Mornye S2: Morning Star of Entropy", ..PIECE };
static S3_COOLDOWN: Gear = Gear { rows: rows(&["1209700033"]), duration: Duration::Frames(60 * 25), ..BUFF };
static S3: Gear = Gear {
    name: "Mornye S3: Blueprint of Recursion",
    rows: rows(&["1209700034", "passive 1209700034", "1209700031", "1209700032"]),
    at_cast: &[Change {
        when: Trigger::All(&[Trigger::Action(&[&DISTRIBUTED_ARRAY]), Trigger::Not(&Trigger::Held(&S3_COOLDOWN))]),
        gives: &[own(&S3_COOLDOWN)],
        gains: &[(Concerto, 2500.0), (Forte2, 10000.0)],
        ..CHANGE
    }],
    ..PIECE
};
static S4: Gear = Gear { name: "Mornye S4: Latent Variables of the Cosmos", ..PIECE };
static S5: Gear = Gear {
    name: "Mornye S5: Time Dilation Effect",
    rows: rows(&["S5"]),
    pays: &[
        Pay { when: PROTOCOL, stats: &[line(B1209, "S5 1209200")], ..PAY },
        Pay { when: Trigger::Action(&[&PARTICLE_JET]), stats: &[line(B1209, "S5 bullet 120999004")], ..PAY },
    ],
    ..PIECE
};
static S6: Gear =
    Gear { name: "Mornye S6: To the Far Shores of the Stars", when: PROTOCOL, ..buff(B1209, "1209700066").worn() };

static MORNYE_STRAIN_PAYOUT: Gear = Gear { rows: rows(&["1209800003"]), ..STRAIN_PAYOUT };
pub static MORNYE_RESONATOR: Resonator = Resonator {
    gear: Gear {
        name: "Mornye",
        converts: &[
            Convert { when: PROTOCOL, over: 100.0, per: 0.5, most: 80.0, to: (CritRate, ANY), ..CONVERT },
            Convert { when: PROTOCOL, over: 100.0, per: 1.0, most: 160.0, to: (CritDmg, ANY), ..CONVERT },
        ],
        on_start: Some(|f| f.raise_max(&STRAIN_INTERFERED, 1)),
        at_start: &[Change { gives: &[own(&MORNYE_STRAIN_PAYOUT)], ..CHANGE }],
        every_hit: Some(|f| {
            if broke_into(f, &RUPTURE_INTERFERED) {
                f.queue(&PARTICLE_JET);
            }
        }),
        ..PIECE
    },
    max_forte: Some([10000.0, 10000.0, 0.0]),
    ..resonator!(1209, "Mornye")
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
    min_er: 260.0,
    times_breaks_below: 1,
    ..LOADOUT
};
