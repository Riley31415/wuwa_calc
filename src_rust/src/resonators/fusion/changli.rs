use crate::echoes::jinzhou::{MOLTEN_RIFT, NM_INFERNO_RIDER_MAINSLOT};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::matrix_stats;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::standard::EMERALD_OF_GENESIS;
use crate::weapons::sword::BLAZING_BRILLIANCE;

const CHANGLI_ACTION: Action = Action { element: FUSION, scaling: Scaling::Atk, ..ACTION };
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..CHANGLI_ACTION };
const GROUNDED: Option<Position> = Some(Position::Grounded);
const MIDAIR: Option<Position> = Some(Position::Midair);

static TRUE_SIGHT: Gear = Gear { name: "Changli: True Sight", duration: Duration::Frames(60 * 12), ..BUFF };
const GIVES_TRUE_SIGHT: Bullet =
    Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[own(&TRUE_SIGHT)], ..CHANGE }], ..BULLET };

static BA1: Action = Action {
    label: "Blazing Enlightenment 1",
    plays: &[play(M1205, "1205001 AM_Attack01")],
    cast_position: GROUNDED,
    lacks: &[&TRUE_SIGHT],
    input_priority: None,
    ..BASIC_ATTACK
};
static BA2: Action = Action {
    label: "Blazing Enlightenment 2",
    plays: &[play(M1205, "1205002 AM_Attack02")],
    after: &[&BA1],
    ..BASIC_ATTACK
};
static BA2_SWAP_IN: Action = Action { cast_position: GROUNDED, ..on_input(&BA2, Input::SwapIn) };
static BA3: Action = Action {
    label: "Blazing Enlightenment 3",
    plays: &[play(M1205, "1205003 AM_Attack03")],
    after: &[&BA2, &MHA],
    ..BASIC_ATTACK
};
static BA4: Action = Action {
    label: "Blazing Enlightenment 4",
    plays: &[play(M1205, "1205004 AM_Attack04")],
    after: &[&BA3],
    bullets: &[Bullet { at: At::Frame(23), element: Some(ANY), kind: Some(ANY), ..GIVES_TRUE_SIGHT }],
    ..BASIC_ATTACK
};
static DC: Action = Action {
    label: "Blazing Enlightenment 3",
    cast: Cast::DodgeCounter,
    plays: &[play(M1205, "1205013 AM_Attack03_LimitDodge")],
    ..CHANGLI_ACTION
};
static HA: Action = Action {
    label: "Blazing Enlightenment",
    cast: Cast::Heavy,
    plays: &[play(M1205, "1205006 AM_AttackL")],
    cast_position: GROUNDED,
    end_position: MIDAIR,
    ..CHANGLI_ACTION
};

static MA1: Action = Action {
    label: "Blazing Enlightenment 1",
    plays: &[play(M1205, "1205101 AM_AirAttack01")],
    cast_position: MIDAIR,
    lacks: &[&TRUE_SIGHT],
    input_priority: None,
    ..BASIC_ATTACK
};
static MA1_SWAP_IN: Action = Action { cast_position: MIDAIR, lacks: &[&TRUE_SIGHT], ..on_input(&MA1, Input::SwapIn) };
static MA2: Action = Action {
    label: "Blazing Enlightenment 2",
    plays: &[play(M1205, "1205102 AM_AirAttack02")],
    after: &[&MA1],
    cast_position: MIDAIR,
    ..BASIC_ATTACK
};
static MA3: Action = Action {
    label: "Blazing Enlightenment 3",
    plays: &[play(M1205, "1205103 AM_AirAttack03")],
    after: &[&MA2, &HA],
    cast_position: MIDAIR,
    ..BASIC_ATTACK
};
static MA4: Action = Action {
    label: "Blazing Enlightenment 4",
    plays: &[play(M1205, "1205104 AM_AirAttack04")],
    after: &[&MA3],
    cast_position: MIDAIR,
    bullets: &[GIVES_TRUE_SIGHT],
    ..BASIC_ATTACK
};
static MHA: Action = Action {
    label: "Blazing Enlightenment (Mid-Air)",
    cast: Cast::Heavy,
    plays: &[play(M1205, "1205105 AM_AirAttack_End midair")],
    cast_position: MIDAIR,
    end_position: GROUNDED,
    ..CHANGLI_ACTION
};

const TRUE_SIGHT_ATTACK: Action = Action {
    cast: Cast::Basic,
    kind: Some(SKILL),
    node: Node::Skill,
    holds: &[&TRUE_SIGHT],
    bullets: &[Bullet { at: At::Effect(Kind::Forte1), ..BULLET }],
    ..CHANGLI_ACTION
};
static CONQUEST: Action = Action {
    label: "True Sight: Conquest",
    plays: &[play(M1205, "1205005 AM_Attack04_1")],
    input_priority: Some(2),
    cast_position: GROUNDED,
    ..TRUE_SIGHT_ATTACK
};
static CONQUEST_SWAP_IN: Action =
    Action { cast_position: GROUNDED, holds: &[&TRUE_SIGHT], ..on_input(&CONQUEST, Input::SwapIn) };
static CHARGE: Action = Action {
    label: "True Sight: Charge",
    plays: &[play(M1205, "1205106 AM_AirAttack05")],
    input: Some(Input::Jump),
    end_position: MIDAIR,
    ..TRUE_SIGHT_ATTACK
};
static MIDAIR_CHARGE: Action = Action {
    label: "True Sight: Charge",
    plays: &[play(M1205, "1205106 AM_AirAttack05")],
    input: Some(Input::Basic),
    input_priority: Some(2),
    cast_position: MIDAIR,
    ..TRUE_SIGHT_ATTACK
};
static MIDAIR_CHARGE_SWAP_IN: Action =
    Action { cast_position: MIDAIR, holds: &[&TRUE_SIGHT], ..on_input(&MIDAIR_CHARGE, Input::SwapIn) };

static TRIPARTITE_FLAMES: Action = Action {
    label: "Tripartite Flames",
    cast: Cast::Skill,
    plays: &[play(M1205, "1205201 AM_Skill01_Start"), play(M1205, "1205201 AM_Skill01_End")],
    cooldown: Some(60 * 12),
    charges: 2,
    bullets: &[Bullet { at: At::Frame(47), element: Some(ANY), kind: Some(ANY), ..GIVES_TRUE_SIGHT }],
    ..CHANGLI_ACTION
};
static FLAMING_SACRIFICE: Action = Action {
    label: "Flaming Sacrifice",
    cast: Cast::Heavy,
    kind: Some(SKILL),
    node: Node::Forte,
    plays: &[play(M1205, "1205402 AM_Burst02")],
    input_priority: Some(1),
    cast_position: GROUNDED,
    needs: &[Need::Least(Bar::Forte1, 4.0)],
    casts: &[(Kind::Forte1, -4.0)],
    ..CHANGLI_ACTION
};
static RADIANCE_OF_FEALTY: Action = Action {
    label: "Radiance of Fealty",
    cast: Cast::Liberation,
    plays: &[play(M1205, "1205401 AM_Burst01")],
    bullets: &[Bullet { at: At::Effect(Kind::Forte1), ..BULLET }],
    gear: Gear { at_cast: &[Change { gives: &[own(&FIERY_FEATHER)], ..CHANGE }], ..BUFF },
    ..CHANGLI_ACTION
};
static OBEDIENCE_OF_RULES: Action = Action {
    label: "Obedience of Rules",
    cast: Cast::Intro,
    plays: &[play(M1205, "1205301 AM_QTE")],
    end_position: MIDAIR,
    bullets: &[GIVES_TRUE_SIGHT],
    ..CHANGLI_ACTION
};
static STRATEGY_OF_DUALITY: Action = Action {
    label: "Strategy of Duality",
    cast: Cast::Outro,
    end_skill: Some(0),
    gear: Gear { at_cast: &[Change { gives: &[qte(&CHANGLI_OUTRO)], ..CHANGE }], ..BUFF },
    ..CHANGLI_ACTION
};

static INHERENT_1: Gear = Gear {
    name: "Inherent: Secret Strategist",
    apply: Some(|f, row| {
        if f.runs_any(&[&CONQUEST, &CHARGE, &MIDAIR_CHARGE]) {
            row.add(DmgBonus, 5.0 * f.forte(1), FUSION);
        }
    }),
    ..PIECE
};
static INHERENT_2: Gear = Gear {
    name: "Inherent: Sweeping Force",
    stats: &[(DmgBonus, 20.0, FUSION), (DefPen, 15.0, ANY)],
    when: Trigger::Action(&[&FLAMING_SACRIFICE, &RADIANCE_OF_FEALTY]),
    ..PIECE
};
static FIERY_FEATHER: Gear = Gear {
    name: "Changli: Fiery Feather",
    duration: Duration::Frames(60 * 10),
    stats: &[(BonusAtk, 25.0, ANY)],
    when: Trigger::Action(&[&FLAMING_SACRIFICE]),
    lost_after: Some(Trigger::Action(&[&FLAMING_SACRIFICE])),
    ..BUFF
};
static CHANGLI_OUTRO: Gear = Gear {
    name: "Changli: Outro",
    duration: Duration::Frames(60 * 10),
    stats: &[(Amp, 20.0, FUSION), (Amp, 25.0, LIBERATION)],
    lost_on_swap: true,
    ..BUFF
};

static S1: Gear = Gear {
    name: "Changli S1: Hidden Thoughts",
    stats: &[(DmgBonus, 10.0, ANY)],
    when: Trigger::Action(&[&TRIPARTITE_FLAMES, &CONQUEST, &CHARGE, &MIDAIR_CHARGE, &FLAMING_SACRIFICE]),
    ..PIECE
};
static PURSUIT_OF_DESIRES: Gear = Gear {
    name: "Changli S2: Pursuit of Desires",
    duration: Duration::Frames(60 * 8),
    stats: &[(CritRate, 25.0, ANY)],
    ..BUFF
};
static S2: Gear = Gear {
    name: "Changli S2: Pursuit of Desires",
    at_cast: &[Change {
        when: Trigger::Action(&[&CONQUEST, &CHARGE, &MIDAIR_CHARGE, &RADIANCE_OF_FEALTY]),
        gives: &[own(&PURSUIT_OF_DESIRES)],
        ..CHANGE
    }],
    ..PIECE
};
static S3: Gear = Gear {
    name: "Changli S3: Learned Secrets",
    stats: &[(DmgBonus, 80.0, ANY)],
    when: Trigger::Action(&[&RADIANCE_OF_FEALTY]),
    ..PIECE
};
static POLISHED_WORDS: Gear = Gear {
    name: "Changli S4: Polished Words",
    duration: Duration::Frames(60 * 30),
    stats: &[(BonusAtk, 20.0, ANY)],
    ..BUFF
};
static S4: Gear = Gear {
    name: "Changli S4: Polished Words",
    grants: &[Change { when: Trigger::Action(&[&OBEDIENCE_OF_RULES]), gives: &[team(&POLISHED_WORDS)], ..CHANGE }],
    ..PIECE
};
static S5: Gear = Gear {
    name: "Changli S5: Sacrificed Gains",
    stats: &[(MulMv, 50.0, ANY), (DmgBonus, 50.0, ANY)],
    when: Trigger::Action(&[&FLAMING_SACRIFICE]),
    ..PIECE
};
static S6: Gear = Gear {
    name: "Changli S6: Realized Plans",
    stats: &[(DefPen, 40.0, ANY)],
    when: Trigger::Action(&[
        &TRIPARTITE_FLAMES,
        &CONQUEST,
        &CHARGE,
        &MIDAIR_CHARGE,
        &FLAMING_SACRIFICE,
        &RADIANCE_OF_FEALTY,
    ]),
    ..PIECE
};

static TALENTS: Gear =
    Gear { name: "Changli: Talents", stats: &[(CritRate, 8.0, ANY), (BonusAtk, 11.9999997, ANY)], ..PIECE };
static MATRIX: Gear = Gear { name: "Changli: Matrix Buff", stats: matrix_stats!(25.0), ..PIECE };
pub static CHANGLI_RESONATOR: Resonator = Resonator {
    id: 1205,
    name: "Changli",
    element: FUSION,
    weapon: WeaponType::Sword,
    body: Body::FemaleXL,
    stats: &[(BaseHp, 10387.5, ANY), (BaseAtk, 462.5, ANY), (BaseDef, 1099.998, ANY)],
    gear: Gear {
        name: "Changli",
        at_cast: &[Change {
            when: Trigger::Action(&[&CONQUEST, &CHARGE, &MIDAIR_CHARGE]),
            takes: &[own(&TRUE_SIGHT)],
            ..CHANGE
        }],
        ..PIECE
    },
    matrix: Some(&MATRIX),
    talent: &TALENTS,
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 12500.0,
    max_forte: [4.0, 0.0, 0.0],
    actions: &[
        &BA1,
        &BA2,
        &BA2_SWAP_IN,
        &BA3,
        &BA4,
        &DC,
        &HA,
        &MA1,
        &MA1_SWAP_IN,
        &MA2,
        &MA3,
        &MA4,
        &MHA,
        &CONQUEST,
        &CONQUEST_SWAP_IN,
        &CHARGE,
        &MIDAIR_CHARGE,
        &MIDAIR_CHARGE_SWAP_IN,
        &TRIPARTITE_FLAMES,
        &FLAMING_SACRIFICE,
        &RADIANCE_OF_FEALTY,
        &OBEDIENCE_OF_RULES,
        &STRATEGY_OF_DUALITY,
    ],
    ..RESONATOR
};

pub static CHANGLI: Loadout = Loadout {
    id: 12051,
    resonator: &CHANGLI_RESONATOR,
    weapons: &[&BLAZING_BRILLIANCE, &EMERALD_OF_GENESIS],
    sets: &[five(&NM_INFERNO_RIDER_MAINSLOT, &MOLTEN_RIFT)],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Fusion3, Main::ATK1]),
    substats: || substats([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Skill, Sub::FlatAtk, Sub::Liberation]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Skill, Sub::FlatAtk, Sub::Liberation, Sub::Basic])
    },
    rotations: |_| {
        vec![rotation![
            START_LAST,
            BA1.insta(),
            TRIPARTITE_FLAMES.hit(1),
            RADIANCE_OF_FEALTY,
            FLAMING_SACRIFICE.hit(1),
            SWAP,
            OBEDIENCE_OF_RULES,
            CHARGE,
            MHA,
            BA3,
            BA4,
            CONQUEST,
            TRIPARTITE_FLAMES,
            CONQUEST,
            TRIPARTITE_FLAMES,
            CONQUEST,
            FLAMING_SACRIFICE,
            RADIANCE_OF_FEALTY,
            FLAMING_SACRIFICE,
            STRATEGY_OF_DUALITY,
        ]]
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
