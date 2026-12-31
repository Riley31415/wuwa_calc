use crate::buffs::B1209;
use crate::bullets::F1209;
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

presses!(
    1209,
    above(355): always,
    tag(262865373): never,
    tag(-1476752271): never,
    tag(-1273752856): Need::Least(Forte1, 10000.0),
    tag(-653403950): Need::Least(Forte1, 10000.0),
    tag(502657563): never,
    tag(1243526558): never,
);
pieces!(1209);

static WIDE_FIELD: Effect = Effect {
    name: "Mornye: Wide Field Observation Mode",
    rows: rows(&[buff(120900001), buff(12090000203)]),
    duration: B1209.lasts(120900001),
    lost_on_swap: true,
    on_cast: Some(|f| {
        if f.press.swap_out {
            f.set_forte(1, 0.0);
        }
    }),
    ..BUFF
};
const ENTERS_WIDE_FIELD: Effect = Effect { at_cast: &[Change { gives: &[own(&WIDE_FIELD)], ..CHANGE }], ..BUFF };
static PARRY: Effect = Effect {
    name: "Mornye: Parry",
    rows: rows(&[buff(12090000407), buff(120900007)]),
    lost_at_cast: Trigger::Action(&[&OPTIMAL_SOLUTION, &BA2]),
    lost_on_swap: true,
    ..BUFF
};

static DODGE_BACK: Action = Action { input_priority: 0, end_skill: Some(20), anim_priority: &[(0, 6)], ..GROUND };
static DODGE_FORWARD: Action = Action {
    name: named("Forward"),
    form_of: Some(&DODGE_BACK),
    input_priority: 0,
    chain_frame: Some(10),
    end_skill: Some(21),
    anim_priority: &[(0, 6), (9, 0)],
    ..GROUND
};

static WIDE_FIELD_OBSERVATION_MODE_MA1: Action =
    Action { stamina_rate: NO_REGEN, ..presses::WIDE_FIELD_OBSERVATION_MODE_MA1 };
static WIDE_FIELD_OBSERVATION_MODE_MA2: Action =
    Action { stamina_rate: NO_REGEN, ..presses::WIDE_FIELD_OBSERVATION_MODE_MA2 };
static WIDE_FIELD_OBSERVATION_MODE_MA3: Action =
    Action { stamina_rate: NO_REGEN, ..presses::WIDE_FIELD_OBSERVATION_MODE_MA3 };
static WIDE_FIELD_OBSERVATION_MODE_DC: Action =
    Action { stamina_rate: NO_REGEN, ..presses::WIDE_FIELD_OBSERVATION_MODE_DC };
static GEOPOTENTIAL_SHIFT: Action = Action {
    name: named("Geopotential Shift"),
    plays: &[Play { hits: &[SHIFT_PLAY.hits[0], SHIFT_PLAY.hits[2]], ..SHIFT_PLAY }],
    bullets: &[Bullet { at: At::Frame(58), gives: &[(Forte1, -10000.0)], ..RAISES_FIELD }],
    effect: ENTERS_WIDE_FIELD,
    ..presses::SYNTONY_FIELD
};
static INVERSION: Action = Action {
    stamina_rate: NO_REGEN,
    effect: Effect { at_hit: &[Change { gives: &[enemy(&OBSERVATION_MARKER)], ..CHANGE }], ..BUFF },
    ..presses::INVERSION
};

const FIELD_BLAST: Bullet = Bullet { commit: Some(0), mv: Some(SHIFT_PLAY.hits[1].mv), ..BULLET };
const BLASTS_APART: i32 = F1209.interval(120900503);
static SYNTONY_FIELD_HIT: Action = Action {
    name: named("Forte - Syntony Field"),
    element: FUSION,
    scaling: Scaling::Atk,
    end_skill: Some(0),
    node: Node::Forte,
    kind: LIBERATION,
    bullets: &[
        FIELD_BLAST,
        Bullet { at: At::Frame(BLASTS_APART), ..FIELD_BLAST },
        Bullet { at: At::Frame(2 * BLASTS_APART), ..FIELD_BLAST },
        Bullet { at: At::Frame(3 * BLASTS_APART), ..FIELD_BLAST },
        Bullet { at: At::Frame(4 * BLASTS_APART), ..FIELD_BLAST },
    ],
    effect: Effect {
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
const HEALS_APART: i32 = F1209.interval(120900508);
const HEALS_IN_FIELD: i32 = F1209.frames(120900508) / HEALS_APART;
static SYNTONY_HEALS: Effect = Effect {
    rows: rows(&[bullet(120900508), bullet(120920003), buff(1209200004)]),
    ..coordinated("Mornye: Syntony Field (heals)", HEALS_IN_FIELD, HEALS_APART, &MORNYE_RESONATOR, Fire::Do(heal))
};

// The data has the field's own blasts among its hits.
const SHIFT_PLAY: Play = play(M1209, "1209005 AM_AttackL");
const ARRIVAL: Play = play(M1209, "1209400 AM_SkillQTE");

static EXPECTATION_ERROR: Action = Action {
    name: named("Expectation Error"),
    effect: Effect { at_cast: &[Change { gives: &[own(&PARRY), own(&HEALS)], ..CHANGE }], ..BUFF },
    ..presses::RESOLUTION
};
// It takes an enemy attack to parry, so it comes only where a rotation names it.
static OPTIMAL_SOLUTION: Action = Action {
    effect: Effect { on_cast: Some(|f| f.reduce_cooldown(&EXPECTATION_ERROR, Time::frames(60 * 2))), ..BUFF },
    begun: Begun::No,
    ..presses::OPTIMAL_SOLUTION
};
static DISTRIBUTED_ARRAY: Action = Action {
    stamina_rate: NO_REGEN,
    bullets: &[Bullet { at_hit: &[Change { gives: &[own(&HEALS)], ..CHANGE }], ..EVENT }],
    ..presses::DISTRIBUTED_ARRAY
};
const IN_FIELD: Trigger = Trigger::Any(&[Trigger::Team(&SYNTONY_FIELD), Trigger::Team(&HIGH_SYNTONY_FIELD)]);
static CRITICAL_PROTOCOL: Action = Action {
    effect: Effect {
        at_cast: &[Change {
            when: IN_FIELD,
            takes: &[team(&SYNTONY_FIELD), team(&SYNTONY_HEALS)],
            gives: &[own(&HEALS), team(&HIGH_SYNTONY_FIELD), team(&SYNTONY_HEALS).n(HEALS_IN_FIELD)],
            ..CHANGE
        }],
        ..BUFF
    },
    ..presses::CRITICAL_PROTOCOL
};
static CONVERGENCE: Action = Action {
    plays: &[ARRIVAL.first_hits(1)],
    bullets: &[Bullet { at: At::Frame(70), commit: Some(38), ..RAISES_FIELD }],
    empties: &[Forte1],
    effect: ENTERS_WIDE_FIELD,
    ..presses::CONVERGENCE
};
static RECURSION: Action = Action {
    name: named("Recursion"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    effect: Effect { at_cast: &[Change { gives: &[team(&RECURSION_BUFF)], ..CHANGE }], ..BUFF },
    ..ACTION
};
static PARTICLE_JET: Action = Action {
    name: named("Particle Jet"),
    input: Input::None,
    end_skill: Some(0),
    node: Node::Forte,
    cast: Cast::RuptureResponse,
    scaling: Scaling::Tune,
    plays: &[play(M1209, "damage 120999005").apart()],
    ..ACTION
};
static MORNYE_BREAK: Action = Action { end_position: Midair, ..tune_break(94, 64, BROADBLADE_BREAK) };

fn she_holds(f: &Fight, effect: E) -> bool {
    f.holds(f.member_of(&MORNYE_RESONATOR), effect)
}
const SYNTONY: Effect = Effect {
    rows: rows(&[buff(120900201), buff(1209005002), buff(1209200005), buff(1209200006)]),
    duration: B1209.lasts(120900201),
    stats: &[B1209.line(1209200005)],
    pays: &[Pay { when: Trigger::If(|f| she_holds(f, &S2)), stats: &[B1209.line(1209200006)], by: Some(&S2), ..PAY }],
    ..BUFF
};
static SYNTONY_FIELD: Effect = Effect { name: "Mornye: Syntony Field", ..SYNTONY };
static HIGH_SYNTONY_FIELD: Effect = Effect {
    name: "Mornye: High Syntony Field",
    rows: rows(&[bullet(120920002), buff(1209005004), buff(1209200005), buff(1209200006), buff(1209200008)]),
    stats: &[B1209.line(1209200005), B1209.line(1209200008)],
    ..SYNTONY
};
static RECURSION_BUFF: Effect = Effect { name: "Mornye: Outro", ..B1209.buff(2002203902) };
const PROTOCOL: Trigger = Trigger::Action(&[&CRITICAL_PROTOCOL]);
static OBSERVATION_MARKER: Effect = Effect {
    name: "Mornye: Observation Marker",
    rows: rows(&[buff(1209300003), buff(1209300001)]),
    duration: B1209.lasts(1209300003),
    every_hit: Some(|f| {
        if f.runs(&TUNE_BREAK) {
            f.revoke_on(f.enemy(), &INTERFERED_MARKER);
            f.apply_on(f.enemy(), &INTERFERED_MARKER, 1);
        }
    }),
    ..BUFF
};
const INTERFERED: Trigger = Trigger::Any(&[Trigger::Enemy(&RUPTURE_INTERFERED), Trigger::Enemy(&STRAIN_INTERFERED)]);
static INTERFERED_MARKER: Effect = Effect {
    name: "Mornye: Interfered Marker",
    rows: rows(&[buff(1209300002), buff(1209300004), buff(1209300008), passive(1209300007)]),
    duration: Duration::By(|f, _| {
        if she_holds(f, &S1) { const { B1209.time(1209300004) } } else { const { B1209.time(1209300002) } }
    }),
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

static ANALYSIS_COOLDOWN: Effect =
    Effect { rows: rows(&[buff(1209600001)]), duration: B1209.cooldown(1209600001), ..BUFF };
static CONVERGENCE_COOLDOWN: Effect =
    Effect { rows: rows(&[buff(1209600002)]), duration: B1209.cooldown(1209600002), ..BUFF };
static INHERENT_1: Effect = Effect {
    name: "Inherent: Blueprint",
    rows: rows(&[buff(1209600010), buff(1209600001), buff(1209600002), buff(1209600003)]),
    stats: &[B1209.line(1209600010)],
    at_cast: &[
        Change {
            when: Trigger::All(&[
                Trigger::Action(&[&WIDE_FIELD_OBSERVATION_MODE_MA3]),
                Trigger::Not(&Trigger::Held(&ANALYSIS_COOLDOWN)),
            ]),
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
static INHERENT_2: Effect = Effect { name: "Inherent: Boundedness", ..PIECE };

static S1: Effect = Effect {
    name: "Mornye S1: The Silent Observer",
    rows: rows(&[buff(1209700010), buff(1209300001)]),
    at_hit: &[Change {
        when: Trigger::Action(&[&INVERSION]),
        takes: &[enemy(&INTERFERED_MARKER)],
        gives: &[enemy(&INTERFERED_MARKER)],
        ..CHANGE
    }],
    ..PIECE
};
static S2: Effect = pieces::S2;
static S3: Effect = pieces::S3;
static S4: Effect = pieces::S4;
static S6: Effect =
    Effect { name: "Mornye S6: To the Far Shores of the Stars", when: PROTOCOL, ..B1209.buff(1209700066).worn() };

static MORNYE_STRAIN_PAYOUT: Effect = Effect { rows: rows(&[buff(1209800003)]), ..STRAIN_PAYOUT };
pub static MORNYE_RESONATOR: Resonator = Resonator {
    effect: Effect {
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
    by_table: true,
    ..resonator!(1209, "Mornye")
};

fn visits(wide_field: Vec<Word>) -> Vec<Word> {
    let ending = || [wide_field.clone(), rotation![REACTOR_HUSK.insta(), SPACETREK_EXPLORER, RECURSION]].concat();
    [
        rotation![START_LAST, BA1.hit(1), EXPECTATION_ERROR, SWAP],
        rotation![SWAP_IN, PLUNGE, BA3, BA4, GEOPOTENTIAL_SHIFT],
        ending(),
        rotation![SWAP_IN, BA1, BA2, BA3, GEOPOTENTIAL_SHIFT, CONVERGENCE],
        ending(),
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
            return vec![visits(rotation![
                CRITICAL_PROTOCOL,
                DISTRIBUTED_ARRAY,
                WIDE_FIELD_OBSERVATION_MODE_MA1,
                WIDE_FIELD_OBSERVATION_MODE_MA2,
                WIDE_FIELD_OBSERVATION_MODE_MA3,
                INVERSION
            ])];
        }
        vec![
            visits(rotation![
                CRITICAL_PROTOCOL,
                WIDE_FIELD_OBSERVATION_MODE_MA1,
                WIDE_FIELD_OBSERVATION_MODE_MA2,
                DISTRIBUTED_ARRAY,
                INVERSION
            ]),
            visits(rotation![
                DISTRIBUTED_ARRAY,
                INVERSION,
                WIDE_FIELD_OBSERVATION_MODE_MA1,
                WIDE_FIELD_OBSERVATION_MODE_MA2,
                CRITICAL_PROTOCOL
            ]),
            visits(rotation![
                WIDE_FIELD_OBSERVATION_MODE_MA1,
                WIDE_FIELD_OBSERVATION_MODE_MA2,
                WIDE_FIELD_OBSERVATION_MODE_MA3,
                DISTRIBUTED_ARRAY,
                INVERSION,
                CRITICAL_PROTOCOL
            ]),
        ]
    },
    min_er: 260.0,
    times_breaks_below: 1,
    ..LOADOUT
};
