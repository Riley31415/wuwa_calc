use crate::buffs;
use crate::buffs::B1606;
use crate::echoes::jinzhou::{
    BELL_BORNE_GEOCHELONE, BELL_BORNE_GEOCHELONE_MAINSLOT, HAVOC_ECLIPSE, HERON, HERON_MAINSLOT, MOONLIT_CLOUDS,
    NM_CROWNLESS, NM_CROWNLESS_MAINSLOT,
};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::rinascita::{MIDNIGHT_VEIL, NM_HERON, NM_HERON_MAINSLOT};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::matrix_stats;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::gauntlet::TRAGICOMEDY;
use crate::weapons::standard::{ABYSS_SURGES, PULSATION_BRACER};

presses!(
    1606,
    tag(-2001937917): never,
    tag(673140718): never,
    skill(1606005): never,
    skill(1606027): never,
);
pieces!(1606);

const MARK: Bullet = Bullet { element: NONE, kind: NONE, ..BULLET };

static BEYOND_IMAGINATION: Effect = Effect {
    name: "Roccia: Beyond Imagination",
    rows: rows(&[buff(1606009901), buff(1606009902), buff(1606009903), buff(1606009908), buff(1606009910)]),
    lost_on_swap: true,
    ..BUFF
};

static HA: Action = Action {
    name: named("Pero, Easy"),
    input: Input::BasicHold,
    cast: Cast::Heavy,
    casts: &[(Stamina, -1000.0)],
    end_skill: Some(18),
    cast_priority: 2,
    cast_position: Grounded,
    ..ACTION
};
static HA_LOOP: Action = Action {
    name: named("Pero, Easy").note("Loop"),
    input: Input::BasicHold,
    cast: Cast::Heavy,
    stamina_rate: &[Rate { from: 0, to: NEVER, per_second: -1500.0, midair: false }],
    end_skill: Some(12),
    cast_priority: 2,
    bullets: &[Bullet { at: At::Frame(1), gives: &[(Forte1, 19.0)], ..MARK }],
    after: &[&HA, &HA_LOOP],
    ..ACTION
};
static HA_END: Action = Action {
    name: noted("End"),
    input: Input::BasicHold,
    cast: Cast::Heavy,
    plays: &[play(M1606, "1606014 AM_Attack05_01_End_02")],
    after: &[&HA, &HA_LOOP],
    needs: &[Need::Most(Forte1, 99.0)],
    ..ACTION
};
static HA_END_UP: Action = Action {
    name: noted("End, Up"),
    input: Input::BasicHold,
    cast: Cast::Heavy,
    plays: &[play(M1606, "1606013 AM_Attack05_01_End_01")],
    after: &[&HA, &HA_LOOP],
    needs: &[Need::Least(Forte1, 100.0)],
    bullets: &[Bullet {
        at: At::Frame(21),
        at_hit: &[Change { gives: &[own(&BEYOND_IMAGINATION)], ..CHANGE }],
        ..MARK
    }],
    ..ACTION
};

static PLUNGE: Action = Action { lacks: &[], ..presses::PLUNGE };

static ACROBATIC_TRICK: Action = Action {
    casts: &[(Forte1, 100.0)],
    effect: Effect { at_cast: &[Change { gives: &[own(&BEYOND_IMAGINATION)], ..CHANGE }], ..BUFF },
    ..presses::ACROBATIC_TRICK
};

const LANDING: Bullet = Bullet { at: At::Hit(1), on_hit: Some(|f| f.revoke(&BEYOND_IMAGINATION)), ..BULLET };
const GOLDEN_RELAUNCH: Bullet =
    Bullet { at: At::Frame(24), at_hit: &[Change { gives: &[own(&BEYOND_IMAGINATION)], ..CHANGE }], ..MARK };
const RELAUNCH: Bullet = Bullet { at: At::Frame(52), ..GOLDEN_RELAUNCH };
const FANTASY: Action = Action {
    node: Node::Forte,
    cast_position: Midair,
    needs: &[Need::Least(Forte1, 100.0)],
    holds: &[&BEYOND_IMAGINATION],
    input_priority: 1,
    ..ACTION
};
const LANDS: i32 = 31;
// She lands with the one montage's hit and gains, and goes on in the other.
const fn relaunched([start, falls, lands]: [Play; 3], up: Play) -> [Play; 4] {
    [start, falls, lands.during(0, LANDS + 1), up.first_hits(0).later(LANDS)]
}
const BOUNCES: &[Need] = &[Need::Least(Forte1, 200.0)];
const LANDS1: [Play; 3] = [
    play(M1606, "1606007 AM_AirAttack01Pro_Start_LV1_NoBox midair"),
    play(M1606, "1606007 AM_AirAttack01Pro_Loop_LV1 midair"),
    play(M1606, "1606007 AM_AirAttack01Pro_End_LV1 midair"),
];
const LANDS2: [Play; 3] = [
    play(M1606, "1606020 AM_AirAttack01Pro_Start_LV2 midair"),
    play(M1606, "1606020 AM_AirAttack01Pro_Loop_LV2 midair"),
    play(M1606, "1606020 AM_AirAttack01Pro_End_LV2 midair"),
];
const BOUNCES1: &[Play] = &relaunched(LANDS1, play(M1606, "1606007 AM_AirAttack01Pro_End_02_LV1"));
static REAL_FANTASY1: Action = Action {
    plays: BOUNCES1,
    input_priority: 3,
    needs: BOUNCES,
    bullets: &[LANDING, RELAUNCH],
    ..presses::REAL_FANTASY1
};
static REAL_FANTASY1_HOLD: Action = Action { needs: BOUNCES, ..presses::REAL_FANTASY1_HOLD };
static REAL_FANTASY2: Action = Action {
    plays: &relaunched(LANDS2, play(M1606, "1606020 AM_AirAttack01Pro_End_02_LV2")),
    input_priority: 4,
    after: &[&REAL_FANTASY1],
    needs: BOUNCES,
    bullets: &[LANDING, RELAUNCH],
    ..FANTASY
};
static REAL_FANTASY3: Action = Action {
    plays: &[
        play(M1606, "1606021 AM_AirAttack01Pro_Start_LV3 midair"),
        play(M1606, "1606021 AM_AirAttack01Pro_Loop_LV3 midair"),
        play(M1606, "1606021 AM_AirAttack01Pro_End_LV3 midair"),
    ],
    after: &[&REAL_FANTASY2],
    bullets: &[LANDING],
    input_priority: 4,
    ..FANTASY
};
static REAL_FANTASY3_DIVE: Action = Action {
    name: noted("Dive"),
    plays: &[
        play(M1606, "1606021 AM_AirAttack01Pro_Start_LV3"),
        play(M1606, "1606021 AM_AirAttack01Pro_Loop_LV3 midair"),
    ],
    after: &[&REAL_FANTASY2],
    input_priority: 5,
    holds: &[&BEYOND_IMAGINATION, &GOLDEN_WINGS],
    ..FANTASY
};
const TOUCHDOWN: Action =
    Action { cast: Cast::None, node: Node::Forte, input: Input::Auto, cast_position: Midair, ..ACTION };
static REAL_FANTASY3_BOUNCE: Action = Action {
    name: named("Forte Mid-air - Real Fantasy").stage(3).note("Bounce"),
    plays: &[play(M1606, "1606021 AM_AirAttack01Pro_End_02_LV3")],
    after: &[&REAL_FANTASY3_DIVE],
    holds: &[&GOLDEN_WINGS],
    bullets: &[LANDING, GOLDEN_RELAUNCH],
    ..TOUCHDOWN
};
const FAILS1: &[Play] = &LANDS1;
static REAL_FANTASY1_FAIL: Action =
    Action { name: noted("Fail"), plays: FAILS1, input_priority: 2, bullets: &[LANDING], ..presses::REAL_FANTASY1 };
static REAL_FANTASY2_FAIL: Action = Action {
    name: noted("Fail"),
    plays: &LANDS2,
    after: &[&REAL_FANTASY1],
    bullets: &[LANDING],
    input_priority: 3,
    ..FANTASY
};
static REALITY_RECREATION: Action = Action {
    node: Node::Forte,
    plays: &[
        play(M1606, "1606027 AM_AirAttack01Pro_Start_GM6"),
        play(M1606, "1606027 AM_AirAttack01Pro_Loop_GM6 midair"),
    ],
    after: &[&REAL_FANTASY3_BOUNCE, &RECREATION_BOUNCE],
    cast_position: Midair,
    holds: &[&BEYOND_IMAGINATION],
    input_priority: 1,
    ..ACTION
};
static RECREATION_BOUNCE: Action = Action {
    name: named("Forte Mid-air - Reality Recreation").note("S6 Bounce"),
    plays: &[play(M1606, "1606027 AM_AirAttack01Pro_End_02_GM6")],
    after: &[&REALITY_RECREATION],
    holds: &[&GOLDEN_WINGS],
    bullets: &[LANDING, GOLDEN_RELAUNCH],
    ..TOUCHDOWN
};
static RECREATION_LANDING: Action = Action {
    name: named("Forte Mid-air - Reality Recreation").note("S6 Landing"),
    plays: &[play(M1606, "1606027 AM_AirAttack01Pro_End_GM6 midair").alone()],
    after: &[&REALITY_RECREATION],
    lacks: &[&GOLDEN_WINGS],
    bullets: &[LANDING],
    ..TOUCHDOWN
};
const ANY_REAL_FANTASY: Trigger = Trigger::Action(&[
    &REAL_FANTASY1,
    &REAL_FANTASY1_FAIL,
    &REAL_FANTASY2,
    &REAL_FANTASY2_FAIL,
    &REAL_FANTASY3,
    &REAL_FANTASY3_DIVE,
    &REAL_FANTASY3_BOUNCE,
]);

static COMMEDIA_IMPROVVISO: Action = Action {
    effect: Effect { at_cast: &[Change { gives: &[team(&COMMEDIA_ATK)], ..CHANGE }], ..BUFF },
    ..presses::COMMEDIA_IMPROVVISO
};
static COMMEDIA_ATK: Effect = Effect {
    name: "Roccia: Commedia Improvviso!",
    rows: rows(&[buff(1606009907)]),
    duration: B1606.lasts(1606009907),
    stats: &[(FlatAtk, 200.0, ANY)],
    ..BUFF
};
static APPLAUSE_PLEASE: Action = Action {
    name: named("Applause, Please!"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    effect: Effect { at_cast: &[Change { gives: &[qte(&APPLAUSE_HANDOFF)], ..CHANGE }], ..BUFF },
    ..ACTION
};
static APPLAUSE_HANDOFF: Effect = Effect { name: "Roccia: Outro", ..buffs!(B1606, 2002202611, 2002202612) };
static TUNE_BREAK: Action = tune_break(94, 70, &[break_hit(72, 72, 160000.0)]);

static SUPER_ATTRACTIVE_MAGIC_BOX: Action = Action {
    name: named("Super Attractive Magic Box"),
    input: Input::None,
    element: HAVOC,
    cast: Cast::Echo,
    cast_priority: 6,
    kind: UTILITY,
    scaling: Scaling::Fixed,
    bullets: &[Bullet { mv: Some(10000.0), ..BULLET }],
    ..ACTION
};
static INHERENT_2: Effect = Effect {
    name: "Inherent: Super Attractive Magic Box",
    rows: rows(&[buff(1606010003), buff(2002202613), buff(2002202614)]),
    every_cast: Some(|f| {
        let handed = f.stacks_on(f.active, &APPLAUSE_HANDOFF) > 0 || f.is_handed(Holder::Qte, &APPLAUSE_HANDOFF);
        if f.press.input == Input::Intro && handed {
            f.queue_on(f.active, &SUPER_ATTRACTIVE_MAGIC_BOX);
        }
    }),
    ..PIECE
};

static LUCEANITE_GLEAMS: Effect = Effect {
    name: "Roccia S2: When the Luceanite Gleams",
    rows: rows(&[buff(1606010210), buff(1606010220)]),
    pays: &[Pay { when: Trigger::Stacks(3), stats: &[B1606.line(1606010220)], ..PAY }],
    ..B1606.buff(1606010210)
};
static S2: Effect = Effect {
    name: "Roccia S2: When the Luceanite Gleams",
    rows: rows(&[buff(1606010201), buff(1606010202)]),
    at_cast: &[Change {
        when: Trigger::All(&[ANY_REAL_FANTASY, Trigger::Cast(&[Cast::Basic])]),
        gives: &[team(&LUCEANITE_GLEAMS)],
        ..CHANGE
    }],
    ..PIECE
};
static WONDERS_GATHER: Effect = Effect {
    name: "Roccia S4: When Wonders Gather in the Box",
    rows: rows(&[buff(1606010410), sequence(4)]),
    duration: B1606.lasts(1606010410),
    stats: &[B1606.line(sequence(4))],
    when: Trigger::Any(&[ANY_REAL_FANTASY, Trigger::Action(&[&RECREATION_BOUNCE, &RECREATION_LANDING])]),
    ..BUFF
};
static S4: Effect = Effect {
    name: "Roccia S4: When Wonders Gather in the Box",
    rows: rows(&[buff(1606010401)]),
    at_cast: &[Change { when: Trigger::Action(&[&ACROBATIC_TRICK]), gives: &[own(&WONDERS_GATHER)], ..CHANGE }],
    ..PIECE
};
static GOLDEN_WINGS: Effect =
    Effect { name: "Roccia S6: When the Golden Wings Fly", when: ANY_REAL_FANTASY, ..B1606.buff(1606010610) };

static MATRIX: Effect = Effect {
    name: "Roccia: Matrix Buff",
    rows: rows(&[buff(9102000102), buff(9102000303)]),
    stats: matrix_stats!(B1606.line(9102000102).1),
    at_cast: &[Change { when: Trigger::Cast(&[Cast::Liberation]), gives: &[team(&MATRIX_TEAM)], ..CHANGE }],
    ..PIECE
};
static MATRIX_TEAM: Effect = Effect { name: "Roccia: Matrix Buff", ..B1606.buff(9102000304) };
pub static ROCCIA_RESONATOR: Resonator = Resonator {
    effect: Effect {
        name: "Roccia",
        on_cast: Some(|f| {
            let stages = [&REAL_FANTASY1, &REAL_FANTASY2, &REAL_FANTASY3_BOUNCE, &RECREATION_BOUNCE];
            if f.press.cast == Cast::AirDodge
                && let Some(stage) = stages.into_iter().find(|stage| f.after(stage))
            {
                f.chain_as(stage.press());
            }
        }),
        ..PIECE
    },
    matrix: Some(&MATRIX),
    ..resonator!(1606, "Roccia")
};

const ROCCIA_LOADOUT: Loadout = Loadout {
    resonator: &ROCCIA_RESONATOR,
    min_crit_rate: 70.0,
    weapons: &[&TRAGICOMEDY, &PULSATION_BRACER, &ABYSS_SURGES],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Havoc3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::AtkPct, Sub::Heavy, Sub::FlatAtk, Sub::Skill]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Heavy, Sub::FlatAtk, Sub::Skill, Sub::Basic])
    },
    ..LOADOUT
};
pub static ROCCIA: Loadout = Loadout {
    id: 16061,
    sets: &[
        five(&NM_HERON_MAINSLOT, &MIDNIGHT_VEIL),
        five(&HERON_MAINSLOT, &MOONLIT_CLOUDS),
        five(&BELL_BORNE_GEOCHELONE_MAINSLOT, &MOONLIT_CLOUDS),
    ],
    rotations: |sequence| {
        let fantasy = || rotation![ACROBATIC_TRICK.insta(), DODGE, JUMP, REAL_FANTASY1, REAL_FANTASY2, REAL_FANTASY3];
        let finish =
            || rotation![NM_HERON.insta(), HERON.insta(), BELL_BORNE_GEOCHELONE, NM_CROWNLESS, APPLAUSE_PLEASE];
        if sequence == 0 {
            return vec![
                [
                    rotation![SWAP_IN, BA2, BA3, BA4, COMMEDIA_IMPROVVISO],
                    fantasy(),
                    finish(),
                    rotation![PERO_HELP, BA4, COMMEDIA_IMPROVVISO],
                    fantasy(),
                    finish(),
                ]
                .concat(),
            ];
        }
        vec![
            [
                rotation![SWAP_IN, BA2, BA3],
                fantasy(),
                rotation![COMMEDIA_IMPROVVISO],
                finish(),
                rotation![PERO_HELP],
                fantasy(),
                rotation![COMMEDIA_IMPROVVISO],
                finish(),
            ]
            .concat(),
        ]
    },
    ..ROCCIA_LOADOUT
};
pub static ROCCIA_MDPS: Loadout = Loadout {
    id: 16062,
    sets: &[five(&NM_CROWNLESS_MAINSLOT, &HAVOC_ECLIPSE)],
    rotations: |sequence| {
        if sequence < 6 {
            return vec![];
        }
        let opener = rotation![PERO_HELP, BA4, COMMEDIA_IMPROVVISO, ACROBATIC_TRICK.insta(), DODGE, JUMP];
        let fantasy = rotation![REAL_FANTASY1, REAL_FANTASY2, REAL_FANTASY3_DIVE, REAL_FANTASY3_BOUNCE];
        let bounces = (0..7).flat_map(|_| rotation![REALITY_RECREATION, RECREATION_BOUNCE]).collect();
        vec![[opener, fantasy, bounces, rotation![REALITY_RECREATION, RECREATION_LANDING, APPLAUSE_PLEASE]].concat()]
    },
    ..ROCCIA_LOADOUT
};
