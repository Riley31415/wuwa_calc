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

const BASIC_ATTACK: Action = Action { input_priority: 1, ..ACTION };
const MARK: Bullet = Bullet { element: NONE, kind: NONE, ..BULLET };

static BEYOND_IMAGINATION: Effect = Effect {
    name: "Roccia: Beyond Imagination",
    rows: rows(&[buff(1606009901), buff(1606009902), buff(1606009903), buff(1606009908), buff(1606009910)]),
    lost_on_swap: true,
    ..BUFF
};

static BA1: Action = Action {
    label: "Pero, Easy 1",
    plays: &[play(M1606, "1606001 AM_Attack01")],
    cast_position: Grounded,
    input_priority: 0,
    ..BASIC_ATTACK
};
static BA2: Action =
    Action { label: "Pero, Easy 2", plays: &[play(M1606, "1606002 AM_Attack02")], after: &[&BA1], ..BASIC_ATTACK };
static BA2_SWAP_IN: Action = Action { cast_position: Grounded, ..on_input(&BA2, Input::SwapIn) };
static BA3: Action =
    Action { label: "Pero, Easy 3", plays: &[play(M1606, "1606003 AM_Attack03")], after: &[&BA2], ..BASIC_ATTACK };
static BA4: Action = Action {
    label: "Pero, Easy 4",
    plays: &[play(M1606, "1606004 AM_Attack04_NoWeapon")],
    after: &[&BA3, &PERO_HELP],
    ..BASIC_ATTACK
};
static MA: Action = Action {
    label: "Pero, Easy Plunge",
    plays: &[play(M1606, "1606015 AM_AirAttack01_End midair")],
    cast_position: Midair,
    lacks: &[&BEYOND_IMAGINATION],
    end_position: Grounded,
    input_priority: 0,
    ..BASIC_ATTACK
};
static MA_SWAP_IN: Action =
    Action { cast_position: Midair, lacks: &[&BEYOND_IMAGINATION], ..on_input(&MA, Input::SwapIn) };
static DC: Action = Action { label: "Pero, Easy", plays: &[play(M1606, "1606022 AM_Attack02_LimitDodge")], ..ACTION };

static HA: Action = Action {
    label: "Pero, Easy",
    input: Input::BasicHold,
    cast: Cast::Heavy,
    casts: &[(Stamina, -1000.0)],
    end_skill: Some(18),
    cast_priority: 2,
    cast_position: Grounded,
    ..ACTION
};
static HA_LOOP: Action = Action {
    label: "Pero, Easy (Loop)",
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
    label: "Pero, Easy (End)",
    input: Input::BasicHold,
    cast: Cast::Heavy,
    plays: &[play(M1606, "1606014 AM_Attack05_01_End_02")],
    after: &[&HA, &HA_LOOP],
    needs: &[Need::Most(Forte1, 99.0)],
    ..ACTION
};
static HA_END_UP: Action = Action {
    label: "Pero, Easy (End, Up)",
    input: Input::BasicHold,
    cast: Cast::Heavy,
    plays: &[play(M1606, "1606013 AM_Attack05_01_End_01")],
    after: &[&HA, &HA_LOOP],
    needs: &[Need::Least(Forte1, 100.0)],
    end_position: Midair,
    bullets: &[Bullet {
        at: At::Frame(21),
        at_hit: &[Change { gives: &[own(&BEYOND_IMAGINATION)], ..CHANGE }],
        ..MARK
    }],
    ..ACTION
};

static ACROBATIC_TRICK: Action = Action {
    label: "Acrobatic Trick",
    plays: &[play(M1606, "1606009 AM_Skill01")],
    end_position: Midair,
    casts: &[(Forte1, 100.0)],
    effect: Effect { at_cast: &[Change { gives: &[own(&BEYOND_IMAGINATION)], ..CHANGE }], ..BUFF },
    cast_position: Grounded,
    ..ACTION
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
    ..BASIC_ATTACK
};
const LANDS: i32 = 31;
const BOUNCES: &[Need] = &[Need::Least(Forte1, 200.0)];
static REAL_FANTASY1: Action = Action {
    label: "Real Fantasy 1",
    plays: &[
        play(M1606, "1606007 AM_AirAttack01Pro_End_LV1 midair").during(0, LANDS),
        play(M1606, "1606007 AM_AirAttack01Pro_End_02_LV1").later(LANDS),
    ],
    input_priority: 3,
    needs: BOUNCES,
    bullets: &[LANDING, RELAUNCH],
    ..FANTASY
};
static REAL_FANTASY2: Action = Action {
    label: "Real Fantasy 2",
    plays: &[
        play(M1606, "1606020 AM_AirAttack01Pro_End_LV2 midair").during(0, LANDS),
        play(M1606, "1606020 AM_AirAttack01Pro_End_02_LV2").later(LANDS),
    ],
    input_priority: 4,
    after: &[&REAL_FANTASY1],
    needs: BOUNCES,
    bullets: &[LANDING, RELAUNCH],
    ..FANTASY
};
static REAL_FANTASY3: Action = Action {
    label: "Real Fantasy 3",
    plays: &[play(M1606, "1606021 AM_AirAttack01Pro_End_LV3 midair")],
    after: &[&REAL_FANTASY2],
    end_position: Grounded,
    bullets: &[LANDING],
    input_priority: 4,
    ..FANTASY
};
static REAL_FANTASY3_DIVE: Action = Action {
    label: "Real Fantasy 3 (Dive)",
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
    label: "Forte Mid-air - Real Fantasy 3 (Bounce)",
    plays: &[play(M1606, "1606021 AM_AirAttack01Pro_End_02_LV3")],
    after: &[&REAL_FANTASY3_DIVE],
    holds: &[&GOLDEN_WINGS],
    bullets: &[LANDING, GOLDEN_RELAUNCH],
    ..TOUCHDOWN
};
static REAL_FANTASY1_FAIL: Action = Action {
    label: "Real Fantasy 1 (Fail)",
    plays: &[play(M1606, "1606007 AM_AirAttack01Pro_End_LV1 midair")],
    input_priority: 2,
    end_position: Grounded,
    bullets: &[LANDING],
    ..FANTASY
};
static REAL_FANTASY2_FAIL: Action = Action {
    label: "Real Fantasy 2 (Fail)",
    plays: &[play(M1606, "1606020 AM_AirAttack01Pro_End_LV2 midair")],
    after: &[&REAL_FANTASY1],
    end_position: Grounded,
    bullets: &[LANDING],
    input_priority: 3,
    ..FANTASY
};
static REALITY_RECREATION: Action = Action {
    label: "Reality Recreation (S6)",
    node: Node::Forte,
    plays: &[
        play(M1606, "1606027 AM_AirAttack01Pro_Start_GM6"),
        play(M1606, "1606027 AM_AirAttack01Pro_Loop_GM6 midair"),
    ],
    after: &[&REAL_FANTASY3_BOUNCE, &RECREATION_BOUNCE],
    cast_position: Midair,
    holds: &[&BEYOND_IMAGINATION],
    ..BASIC_ATTACK
};
static RECREATION_BOUNCE: Action = Action {
    label: "Forte Mid-air - Reality Recreation (S6 Bounce)",
    plays: &[play(M1606, "1606027 AM_AirAttack01Pro_End_02_GM6")],
    after: &[&REALITY_RECREATION],
    holds: &[&GOLDEN_WINGS],
    bullets: &[LANDING, GOLDEN_RELAUNCH],
    ..TOUCHDOWN
};
static RECREATION_LANDING: Action = Action {
    label: "Forte Mid-air - Reality Recreation (S6 Landing)",
    plays: &[play(M1606, "1606027 AM_AirAttack01Pro_End_GM6 midair").alone()],
    after: &[&REALITY_RECREATION],
    lacks: &[&GOLDEN_WINGS],
    end_position: Grounded,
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
    label: "Commedia Improvviso!",
    plays: &[play(M1606, "1606010 AM_Burst01")],
    effect: Effect { at_cast: &[Change { gives: &[team(&COMMEDIA_ATK)], ..CHANGE }], ..BUFF },
    cast_position: Grounded,
    ..ACTION
};
static COMMEDIA_ATK: Effect = Effect {
    name: "Roccia: Commedia Improvviso!",
    rows: rows(&[buff(1606009907)]),
    duration: B1606.lasts(1606009907),
    stats: &[(FlatAtk, 200.0, ANY)],
    ..BUFF
};
static PERO_HELP: Action = Action { label: "Pero, Help", plays: &[play(M1606, "1606024 AM_SkillQte")], ..ACTION };
static APPLAUSE_PLEASE: Action = Action {
    label: "Applause, Please!",
    input: Input::SwapOut,
    cast: Cast::Outro,
    effect: Effect { at_cast: &[Change { gives: &[qte(&APPLAUSE_HANDOFF)], ..CHANGE }], ..BUFF },
    ..ACTION
};
static APPLAUSE_HANDOFF: Effect = Effect { name: "Roccia: Outro", ..buffs!(B1606, 2002202611, 2002202612) };
static TUNE_BREAK: Action = tune_break(94, 70, &[break_hit(72, 72, 160000.0)]);

static IMMERSIVE_PERFORMANCE: Effect = Effect { name: "Inherent: Immersive Performance", ..B1606.buff(1606010002) };
static INHERENT_1: Effect = Effect {
    name: "Inherent: Immersive Performance",
    rows: rows(&[buff(1606010001)]),
    at_cast: &[Change {
        when: Trigger::Cast(&[Cast::Skill, Cast::Heavy]),
        gives: &[own(&IMMERSIVE_PERFORMANCE)],
        ..CHANGE
    }],
    ..PIECE
};
static SUPER_ATTRACTIVE_MAGIC_BOX: Action = Action {
    label: "Super Attractive Magic Box",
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

static S1: Effect = Effect {
    name: "Roccia S1: When Shadows Engulf the Hull",
    rows: rows(&[buff(1606010101), buff(1606010110), buff(1606010120)]),
    at_cast: &[Change {
        when: Trigger::Action(&[&ACROBATIC_TRICK]),
        gains: &[(Concerto, 1000.0), (Forte1, 100.0)],
        ..CHANGE
    }],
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
static HEART_SEES: Effect =
    Effect { name: "Roccia S3: When the Heart Sees and Hands Feel", ..buffs!(B1606, 1606010310, 1606010320) };
static S3: Effect = Effect {
    name: "Roccia S3: When the Heart Sees and Hands Feel",
    rows: rows(&[buff(1606010301)]),
    at_cast: &[Change { when: Trigger::Action(&[&PERO_HELP]), gives: &[own(&HEART_SEES)], ..CHANGE }],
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
static S5: Effect = Effect {
    name: "Roccia S5: When Dreams Are Reborn on Stage",
    rows: rows(&[sequence(5)]),
    pays: &[
        Pay { when: Trigger::Action(&[&COMMEDIA_IMPROVVISO]), stats: &[B1606.line(sequence_skill(5, 1606010))], ..PAY },
        Pay { when: Trigger::Action(&[&HA_END]), stats: &[B1606.line(sequence_skill(5, 1606014))], ..PAY },
        Pay { when: Trigger::Action(&[&HA_END_UP]), stats: &[B1606.line(sequence_skill(5, 1606013))], ..PAY },
    ],
    ..PIECE
};
static GOLDEN_WINGS: Effect =
    Effect { name: "Roccia S6: When the Golden Wings Fly", when: ANY_REAL_FANTASY, ..B1606.buff(1606010610) };
static S6: Effect = Effect {
    name: "Roccia S6: When the Golden Wings Fly",
    rows: rows(&[buff(1606010601)]),
    at_cast: &[Change { when: Trigger::Action(&[&COMMEDIA_IMPROVVISO]), gives: &[own(&GOLDEN_WINGS)], ..CHANGE }],
    ..PIECE
};

static MATRIX: Effect = Effect {
    name: "Roccia: Matrix Buff",
    rows: rows(&[buff(9102000102), buff(9102000303)]),
    stats: matrix_stats!(20.0),
    at_cast: &[Change { when: Trigger::Cast(&[Cast::Liberation]), gives: &[team(&MATRIX_TEAM)], ..CHANGE }],
    ..PIECE
};
static MATRIX_TEAM: Effect = Effect {
    name: "Roccia: Matrix Buff",
    rows: rows(&[buff(9102000304)]),
    duration: Duration::Frames(60 * 30),
    stats: &[(DmgBonus, 20.0, HAVOC)],
    ..BUFF
};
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
        let openers = [
            rotation![PERO_HELP, BA4, COMMEDIA_IMPROVVISO, ACROBATIC_TRICK.insta(), DODGE, JUMP],
            rotation![PERO_HELP, BA4, COMMEDIA_IMPROVVISO, ACROBATIC_TRICK.insta(), JUMP],
            rotation![PERO_HELP, BA4, ACROBATIC_TRICK.insta(), COMMEDIA_IMPROVVISO, JUMP],
            rotation![PERO_HELP, BA4, ACROBATIC_TRICK.insta(), COMMEDIA_IMPROVVISO, DODGE, JUMP],
            rotation![PERO_HELP, ACROBATIC_TRICK.insta(), COMMEDIA_IMPROVVISO, JUMP],
        ];
        let fantasy = rotation![REAL_FANTASY1, REAL_FANTASY2, REAL_FANTASY3_DIVE, REAL_FANTASY3_BOUNCE];
        let bounces = (0..7).flat_map(|_| rotation![REALITY_RECREATION, RECREATION_BOUNCE]).collect();
        let bounces: Vec<Word> = bounces;
        openers.map(|o| [o, fantasy.clone(), bounces.clone(), rotation![REALITY_RECREATION, RECREATION_LANDING, APPLAUSE_PLEASE]].concat()).to_vec()
    },
    ..ROCCIA_LOADOUT
};
