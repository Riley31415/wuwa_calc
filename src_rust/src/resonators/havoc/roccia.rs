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

const ROCCIA_ACTION: Action = Action { element: HAVOC, scaling: Scaling::Atk, ..ACTION };
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..ROCCIA_ACTION };
const MARK: Bullet = Bullet { element: Some(ANY), kind: Some(ANY), ..BULLET };
const GROUNDED: Option<Position> = Some(Position::Grounded);
const MIDAIR: Option<Position> = Some(Position::Midair);

static BEYOND_IMAGINATION: Gear = Gear { name: "Roccia: Beyond Imagination", lost_on_swap: true, ..BUFF };

static BA1: Action = Action {
    label: "Pero, Easy 1",
    plays: &[play(M1606, "1606001 AM_Attack01")],
    cast_position: GROUNDED,
    input_priority: None,
    ..BASIC_ATTACK
};
static BA2: Action =
    Action { label: "Pero, Easy 2", plays: &[play(M1606, "1606002 AM_Attack02")], after: &[&BA1], ..BASIC_ATTACK };
static BA2_SWAP_IN: Action = Action { cast_position: GROUNDED, ..on_input(&BA2, Input::SwapIn) };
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
    cast_position: MIDAIR,
    lacks: &[&BEYOND_IMAGINATION],
    end_position: GROUNDED,
    input_priority: None,
    ..BASIC_ATTACK
};
static MA_SWAP_IN: Action =
    Action { cast_position: MIDAIR, lacks: &[&BEYOND_IMAGINATION], ..on_input(&MA, Input::SwapIn) };
static DC: Action = Action {
    label: "Pero, Easy",
    cast: Cast::DodgeCounter,
    plays: &[play(M1606, "1606022 AM_Attack02_LimitDodge")],
    ..ROCCIA_ACTION
};

static HA: Action = Action {
    label: "Pero, Easy",
    cast: Cast::Heavy,
    casts: &[(Kind::Stamina, -1000.0)],
    end_skill: Some(18),
    cast_priority: Some(2),
    ..ROCCIA_ACTION
};
static HA_LOOP: Action = Action {
    label: "Pero, Easy (Loop)",
    cast: Cast::Heavy,
    kind: Some(ANY),
    stamina_rate: &[Rate { from: 0, to: NEVER, per_second: -1500.0, midair: false }],
    end_skill: Some(12),
    cast_priority: Some(2),
    bullets: &[Bullet { at: At::Frame(1), gives: &[(Kind::Forte1, 19.0)], ..MARK }],
    after: &[&HA, &HA_LOOP],
    ..ROCCIA_ACTION
};
static HA_END: Action = Action {
    label: "Pero, Easy (End)",
    cast: Cast::Heavy,
    plays: &[play(M1606, "1606014 AM_Attack05_01_End_02")],
    after: &[&HA, &HA_LOOP],
    bullets: &[Bullet {
        at: At::Frame(30),
        // The release's own +100 is banked by now, so 100 at release reads 200 here.
        at_hit: &[Change { when: Trigger::If(|f| f.forte(1) >= 200.0), gives: &[own(&BEYOND_IMAGINATION)], ..CHANGE }],
        ..MARK
    }],
    ..ROCCIA_ACTION
};

static ACROBATIC_TRICK: Action = Action {
    label: "Acrobatic Trick",
    cast: Cast::Skill,
    plays: &[play(M1606, "1606009 AM_Skill01")],
    end_position: MIDAIR,
    casts: &[(Kind::Forte1, 100.0)],
    gear: Gear { at_cast: &[Change { gives: &[own(&BEYOND_IMAGINATION)], ..CHANGE }], ..BUFF },
    ..ROCCIA_ACTION
};

const LANDING: Bullet = Bullet { at: At::Hit(1), on_hit: Some(|f| f.revoke(&BEYOND_IMAGINATION)), ..BULLET };
const RELAUNCH: Bullet = Bullet {
    on_hit: Some(|f| {
        if f.forte(1) >= 100.0 {
            f.apply(&BEYOND_IMAGINATION, 1);
        }
    }),
    ..MARK
};
const GOLDEN_RELAUNCH: Bullet = Bullet {
    on_hit: Some(|f| {
        if f.is_held(&GOLDEN_WINGS) {
            f.apply(&BEYOND_IMAGINATION, 1);
        }
    }),
    ..MARK
};
const FANTASY: Action = Action {
    node: Node::Forte,
    kind: Some(HEAVY),
    cast_position: MIDAIR,
    needs: &[Need::Least(Bar::Forte1, 100.0)],
    holds: &[&BEYOND_IMAGINATION],
    ..BASIC_ATTACK
};
static REAL_FANTASY1: Action = Action {
    label: "Real Fantasy 1",
    plays: &[play(M1606, "1606007 AM_AirAttack01Pro_End_LV1 midair")],
    input_priority: None,
    bullets: &[LANDING, Bullet { at: At::Frame(54), ..RELAUNCH }],
    ..FANTASY
};
static REAL_FANTASY2: Action = Action {
    label: "Real Fantasy 2",
    plays: &[play(M1606, "1606020 AM_AirAttack01Pro_End_LV2 midair")],
    after: &[&REAL_FANTASY1],
    bullets: &[LANDING, Bullet { at: At::Frame(52), ..RELAUNCH }],
    ..FANTASY
};
const REAL_FANTASY3_DEF: Action =
    Action { plays: &[play(M1606, "1606021 AM_AirAttack01Pro_End_LV3 midair")], after: &[&REAL_FANTASY2], ..FANTASY };
static REAL_FANTASY3: Action =
    Action { label: "Real Fantasy 3", end_position: GROUNDED, bullets: &[LANDING], ..REAL_FANTASY3_DEF };
static REAL_FANTASY3_SUCCESS: Action = Action {
    label: "Real Fantasy 3 (Success)",
    input_priority: Some(2),
    holds: &[&BEYOND_IMAGINATION, &GOLDEN_WINGS],
    chain_frame: Some(NEVER),
    end_skill: Some(66),
    anim_priority: Some(&[(72, 5)]),
    cast_priority: Some(6),
    bullets: &[LANDING, Bullet { at: At::Frame(56), ..GOLDEN_RELAUNCH }],
    ..REAL_FANTASY3_DEF
};
const RECREATION: Action = Action {
    node: Node::Forte,
    kind: Some(HEAVY),
    plays: &[play(M1606, "1606027 AM_AirAttack01Pro_End_GM6 midair")],
    after: &[&REAL_FANTASY3_SUCCESS, &REALITY_RECREATION],
    cast_position: MIDAIR,
    ..BASIC_ATTACK
};
static REALITY_RECREATION: Action = Action {
    label: "Reality Recreation (S6)",
    holds: &[&GOLDEN_WINGS_RELAUNCH],
    bullets: &[LANDING, Bullet { at: At::Frame(55), ..GOLDEN_RELAUNCH }],
    ..RECREATION
};
static REALITY_RECREATION_FAIL: Action = Action {
    label: "Reality Recreation (S6 Fail)",
    holds: &[&GOLDEN_WINGS],
    lacks: &[&GOLDEN_WINGS_RELAUNCH],
    end_position: GROUNDED,
    chain_frame: Some(86),
    end_skill: Some(94),
    anim_priority: Some(&[(43, 2)]),
    cast_priority: Some(6),
    bullets: &[LANDING],
    ..RECREATION
};
const ANY_REAL_FANTASY: Trigger =
    Trigger::Action(&[&REAL_FANTASY1, &REAL_FANTASY2, &REAL_FANTASY3, &REAL_FANTASY3_SUCCESS]);

static COMMEDIA_IMPROVVISO: Action = Action {
    label: "Commedia Improvviso!",
    cast: Cast::Liberation,
    kind: Some(HEAVY),
    plays: &[play(M1606, "1606010 AM_Burst01")],
    gear: Gear { at_cast: &[Change { gives: &[team(&COMMEDIA_ATK)], ..CHANGE }], ..BUFF },
    ..ROCCIA_ACTION
};
static COMMEDIA_ATK: Gear = Gear {
    name: "Roccia: Commedia Improvviso!",
    duration: Duration::Frames(60 * 30),
    stats: &[(FlatAtk, 200.0, ANY)],
    ..BUFF
};
static PERO_HELP: Action =
    Action { label: "Pero, Help", cast: Cast::Intro, plays: &[play(M1606, "1606024 AM_SkillQte")], ..ROCCIA_ACTION };
static APPLAUSE_PLEASE: Action = Action {
    label: "Applause, Please!",
    cast: Cast::Outro,
    gear: Gear { at_cast: &[Change { gives: &[qte(&APPLAUSE_HANDOFF)], ..CHANGE }], ..BUFF },
    ..ROCCIA_ACTION
};
static APPLAUSE_HANDOFF: Gear = Gear {
    name: "Roccia: Outro",
    duration: Duration::Frames(60 * 14),
    stats: &[(Amp, 20.0, HAVOC), (Amp, 25.0, BASIC)],
    lost_on_swap: true,
    ..BUFF
};
static TUNE_BREAK: Action = tune_break(94, 70, &[break_hit(72, 72, 160000.0)]);

static IMMERSIVE_PERFORMANCE: Gear = Gear {
    name: "Inherent: Immersive Performance",
    duration: Duration::Frames(60 * 12),
    stats: &[(BonusAtk, 20.0, ANY)],
    ..BUFF
};
static INHERENT_1: Gear = Gear {
    name: "Inherent: Immersive Performance",
    at_cast: &[Change {
        when: Trigger::Cast(&[Cast::Skill, Cast::Heavy]),
        gives: &[own(&IMMERSIVE_PERFORMANCE)],
        ..CHANGE
    }],
    ..PIECE
};
static SUPER_ATTRACTIVE_MAGIC_BOX: Action = Action {
    label: "Super Attractive Magic Box",
    cast: Cast::Echo,
    cast_priority: Some(6),
    kind: Some(UTILITY),
    scaling: Scaling::Fixed,
    bullets: &[Bullet { mv: Some(10000.0), ..BULLET }],
    ..ROCCIA_ACTION
};
static INHERENT_2: Gear = Gear {
    name: "Inherent: Super Attractive Magic Box",
    every_cast: Some(|f| {
        let handed = f.stacks_on(f.active, &APPLAUSE_HANDOFF) > 0
            || f.qte_queue.iter().any(|&g| std::ptr::eq(g, &APPLAUSE_HANDOFF));
        if f.press.input == Input::Intro && handed {
            f.queue_on(f.active, &SUPER_ATTRACTIVE_MAGIC_BOX);
        }
    }),
    ..PIECE
};

static S1: Gear = Gear {
    name: "Roccia S1: When Shadows Engulf the Hull",
    at_cast: &[Change {
        when: Trigger::Action(&[&ACROBATIC_TRICK]),
        gains: Some(Gain { concerto: 1000.0, forte: [100.0, 0.0, 0.0], ..GAIN }),
        ..CHANGE
    }],
    ..PIECE
};
static LUCEANITE_GLEAMS: Gear = Gear {
    name: "Roccia S2: When the Luceanite Gleams",
    max_stacks: 3,
    duration: Duration::Frames(60 * 30),
    apply: Some(|f, row| {
        let full = if f.stacks >= 3 { 10.0 } else { 0.0 };
        row.add(DmgBonus, 10.0 * f.stacks as f64 + full, HAVOC);
    }),
    ..BUFF
};
static S2: Gear = Gear {
    name: "Roccia S2: When the Luceanite Gleams",
    grants: &[Change { when: ANY_REAL_FANTASY, gives: &[team(&LUCEANITE_GLEAMS)], ..CHANGE }],
    ..PIECE
};
static HEART_SEES: Gear = Gear {
    name: "Roccia S3: When the Heart Sees and Hands Feel",
    duration: Duration::Frames(60 * 15),
    stats: &[(CritRate, 10.0, ANY), (CritDmg, 30.0, ANY)],
    ..BUFF
};
static S3: Gear = Gear {
    name: "Roccia S3: When the Heart Sees and Hands Feel",
    grants: &[Change { when: Trigger::Action(&[&PERO_HELP]), gives: &[own(&HEART_SEES)], ..CHANGE }],
    ..PIECE
};
static WONDERS_GATHER: Gear = Gear {
    name: "Roccia S4: When Wonders Gather in the Box",
    duration: Duration::Frames(60 * 12),
    stats: &[(MulMv, 60.0, ANY)],
    when: Trigger::Any(&[ANY_REAL_FANTASY, Trigger::Action(&[&REALITY_RECREATION, &REALITY_RECREATION_FAIL])]),
    ..BUFF
};
static S4: Gear = Gear {
    name: "Roccia S4: When Wonders Gather in the Box",
    grants: &[Change { when: Trigger::Action(&[&ACROBATIC_TRICK]), gives: &[own(&WONDERS_GATHER)], ..CHANGE }],
    ..PIECE
};
static S5: Gear = Gear {
    name: "Roccia S5: When Dreams Are Reborn on Stage",
    pays: &[
        Pay { when: Trigger::Action(&[&COMMEDIA_IMPROVVISO]), stats: &[(MulMv, 20.0, ANY)], ..PAY },
        Pay { when: Trigger::Action(&[&HA_END]), stats: &[(MulMv, 80.0, ANY)], ..PAY },
    ],
    ..PIECE
};
static GOLDEN_WINGS: Gear = Gear {
    name: "Roccia S6: When the Golden Wings Fly",
    duration: Duration::Frames(60 * 12),
    stats: &[(DefIgnore, 60.0, ANY)],
    when: ANY_REAL_FANTASY,
    ..BUFF
};
// Golden Wings less 55 frames: held at the cast, the wings still stand on its frame-55 relaunch.
static GOLDEN_WINGS_RELAUNCH: Gear =
    Gear { name: "Roccia S6: Golden Wings (relaunch)", duration: Duration::Frames(60 * 12 - 55), ..BUFF };
static S6: Gear = Gear {
    name: "Roccia S6: When the Golden Wings Fly",
    grants: &[Change {
        when: Trigger::Action(&[&COMMEDIA_IMPROVVISO]),
        gives: &[own(&GOLDEN_WINGS), own(&GOLDEN_WINGS_RELAUNCH)],
        ..CHANGE
    }],
    ..PIECE
};

static MATRIX: Gear = Gear {
    name: "Roccia: Matrix Buff",
    stats: matrix_stats!(20.0),
    at_cast: &[Change { when: Trigger::Cast(&[Cast::Liberation]), gives: &[team(&MATRIX_TEAM)], ..CHANGE }],
    ..PIECE
};
static MATRIX_TEAM: Gear = Gear {
    name: "Roccia: Matrix Buff",
    duration: Duration::Frames(60 * 30),
    stats: &[(DmgBonus, 20.0, HAVOC)],
    ..BUFF
};
static TALENTS: Gear =
    Gear { name: "Roccia: Talents", stats: &[(BonusAtk, 11.9999997, ANY), (CritDmg, 16.0, ANY)], ..PIECE };
pub static ROCCIA_RESONATOR: Resonator = Resonator {
    id: 1606,
    name: "Roccia",
    element: HAVOC,
    weapon: WeaponType::Gauntlets,
    body: Body::FemaleS,
    stats: &[(BaseHp, 12250.0, ANY), (BaseAtk, 375.0, ANY), (BaseDef, 1197.7756, ANY)],
    gear: Gear { name: "Roccia", ..PIECE },
    talent: &TALENTS,
    matrix: Some(&MATRIX),
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 12500.0,
    max_forte: [300.0, 0.0, 0.0],
    actions: &[
        &BA1,
        &BA2,
        &BA2_SWAP_IN,
        &BA3,
        &BA4,
        &MA,
        &MA_SWAP_IN,
        &DC,
        &HA,
        &HA_LOOP,
        &HA_END,
        &ACROBATIC_TRICK,
        &REAL_FANTASY1,
        &REAL_FANTASY2,
        &REAL_FANTASY3,
        &REALITY_RECREATION,
        &COMMEDIA_IMPROVVISO,
        &PERO_HELP,
        &APPLAUSE_PLEASE,
        &REAL_FANTASY3_SUCCESS,
        &REALITY_RECREATION_FAIL,
        &TUNE_BREAK,
    ],
    ..RESONATOR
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
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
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
        vec![rotation![
            PERO_HELP,
            BA4,
            COMMEDIA_IMPROVVISO,
            ACROBATIC_TRICK.insta(),
            DODGE,
            JUMP,
            REAL_FANTASY1,
            REAL_FANTASY2,
            REAL_FANTASY3_SUCCESS,
            REALITY_RECREATION,
            REALITY_RECREATION,
            REALITY_RECREATION,
            REALITY_RECREATION,
            REALITY_RECREATION,
            REALITY_RECREATION,
            REALITY_RECREATION,
            REALITY_RECREATION_FAIL,
            APPLAUSE_PLEASE,
        ]]
    },
    ..ROCCIA_LOADOUT
};
