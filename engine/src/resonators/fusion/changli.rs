use crate::buffs;
use crate::buffs::B1205;
use crate::cooldowns::K1205;
use crate::echoes::jinzhou::{MOLTEN_RIFT, NM_INFERNO_RIDER_MAINSLOT};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::matrix_stats;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::standard::EMERALD_OF_GENESIS;
use crate::weapons::sword::BLAZING_BRILLIANCE;

const BASIC_ATTACK: Action = Action { input_priority: 1, ..ACTION };

static TRUE_SIGHT: Effect =
    Effect { name: "Changli: True Sight", rows: rows(&[buff(1205000001)]), duration: B1205.lasts(1205000001), ..BUFF };
const GIVES_TRUE_SIGHT: Bullet =
    Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[own(&TRUE_SIGHT)], ..CHANGE }], ..BULLET };

static BA1: Action = Action {
    label: "Blazing Enlightenment 1",
    plays: &[play(M1205, "1205001 AM_Attack01")],
    cast_position: Grounded,
    lacks: &[&TRUE_SIGHT],
    input_priority: 0,
    ..BASIC_ATTACK
};
static BA2: Action = Action {
    label: "Blazing Enlightenment 2",
    plays: &[play(M1205, "1205002 AM_Attack02")],
    after: &[&BA1],
    ..BASIC_ATTACK
};
static BA2_SWAP_IN: Action = Action { cast_position: Grounded, ..on_input(&BA2, Input::SwapIn) };
static BA3: Action = Action {
    label: "Blazing Enlightenment 3",
    plays: &[play(M1205, "1205003 AM_Attack03")],
    after: &[&BA2, &MHA],
    ..BASIC_ATTACK
};
static BA4: Action = Action {
    label: "Blazing Enlightenment 4",
    plays: &[play(M1205, "1205004 AM_Attack04")],
    after: &[&BA3, &DC],
    bullets: &[Bullet { at: At::Frame(23), element: NONE, kind: NONE, ..GIVES_TRUE_SIGHT }],
    ..BASIC_ATTACK
};
static DC: Action =
    Action { label: "Blazing Enlightenment 3", plays: &[play(M1205, "1205013 AM_Attack03_LimitDodge")], ..ACTION };
static HA: Action = Action {
    label: "Blazing Enlightenment",
    plays: &[play(M1205, "1205006 AM_AttackL")],
    cast_position: Grounded,
    in_window: true,
    end_position: Midair,
    ..ACTION
};

static MA1: Action = Action {
    label: "Blazing Enlightenment 1",
    plays: &[play(M1205, "1205101 AM_AirAttack01")],
    cast_position: Midair,
    lacks: &[&TRUE_SIGHT],
    input_priority: 0,
    ..BASIC_ATTACK
};
static MA1_SWAP_IN: Action = Action { cast_position: Midair, lacks: &[&TRUE_SIGHT], ..on_input(&MA1, Input::SwapIn) };
static MA2: Action = Action {
    label: "Blazing Enlightenment 2",
    plays: &[play(M1205, "1205102 AM_AirAttack02")],
    after: &[&MA1],
    cast_position: Midair,
    ..BASIC_ATTACK
};
static MA3: Action = Action {
    label: "Blazing Enlightenment 3",
    plays: &[play(M1205, "1205103 AM_AirAttack03")],
    after: &[&MA2, &HA],
    cast_position: Midair,
    ..BASIC_ATTACK
};
static MA4: Action = Action {
    label: "Blazing Enlightenment 4",
    plays: &[play(M1205, "1205104 AM_AirAttack04")],
    after: &[&MA3],
    cast_position: Midair,
    bullets: &[GIVES_TRUE_SIGHT],
    ..BASIC_ATTACK
};
static MHA: Action = Action {
    label: "Blazing Enlightenment (Mid-Air)",
    input: Input::BasicHold,
    plays: &[play(M1205, "1205105 AM_AirAttack_End midair")],
    cast_position: Midair,
    end_position: Grounded,
    in_window: true,
    ..ACTION
};
static MHA_TAP: Action = Action {
    input_priority: 3,
    after: &[&CHARGE, &MIDAIR_CHARGE],
    cast_position: Midair,
    in_window: true,
    ..on_input(&MHA, Input::Basic)
};

const TRUE_SIGHT_ATTACK: Action = Action {
    node: Node::Skill,
    holds: &[&TRUE_SIGHT],
    bullets: &[Bullet {
        at: At::Effect(Forte1),
        at_hit: &[Change { when: Trigger::Held(&S2), gives: &[own(&PURSUIT_OF_DESIRES)], ..CHANGE }],
        ..BULLET
    }],
    ..ACTION
};
static CONQUEST: Action = Action {
    label: "True Sight: Conquest",
    plays: &[play(M1205, "1205005 AM_Attack04_1")],
    input_priority: 2,
    cast_position: Grounded,
    ..TRUE_SIGHT_ATTACK
};
static CONQUEST_COUNTER: Action = Action {
    label: "True Sight: Conquest",
    plays: &[play(M1205, "1205015 AM_Attack04_LimitDodge")],
    input_priority: 11,
    form_of: Some(&CONQUEST),
    ..TRUE_SIGHT_ATTACK
};
static CONQUEST_SWAP_IN: Action =
    Action { cast_position: Grounded, holds: &[&TRUE_SIGHT], ..on_input(&CONQUEST, Input::SwapIn) };
static CHARGE: Action = Action {
    label: "True Sight: Charge",
    plays: &[play(M1205, "1205106 AM_AirAttack05")],
    input: Input::Jump,
    end_position: Midair,
    ..TRUE_SIGHT_ATTACK
};
static CHARGE_COUNTER: Action = Action {
    label: "True Sight: Charge",
    plays: &[play(M1205, "1205116 AM_AirAttack05_branch")],
    end_position: Midair,
    form_of: Some(&CHARGE),
    ..TRUE_SIGHT_ATTACK
};
static MIDAIR_CHARGE: Action = Action {
    label: "True Sight: Charge",
    plays: &[play(M1205, "1205106 AM_AirAttack05")],
    input_priority: 2,
    cast_position: Midair,
    ..TRUE_SIGHT_ATTACK
};
static MIDAIR_CHARGE_SWAP_IN: Action =
    Action { cast_position: Midair, holds: &[&TRUE_SIGHT], ..on_input(&MIDAIR_CHARGE, Input::SwapIn) };

static TRIPARTITE_FLAMES: Action = Action {
    label: "Tripartite Flames",
    plays: &[play(M1205, "1205201 AM_Skill01_Start"), play(M1205, "1205201 AM_Skill01_End")],
    charges: K1205.cooldown(1205201).charges,
    bullets: &[Bullet { at: At::Frame(47), element: NONE, kind: NONE, ..GIVES_TRUE_SIGHT }],
    ..ACTION
};
static FLAMING_SACRIFICE: Action = Action {
    label: "Flaming Sacrifice",
    input: Input::BasicHold,
    node: Node::Forte,
    plays: &[play(M1205, "1205402 AM_Burst02")],
    in_window: true,
    input_priority: 1,
    cast_position: Grounded,
    needs: &[Need::Least(Forte1, 4.0)],
    casts: &[(Forte1, -4.0)],
    ..ACTION
};
static RADIANCE_OF_FEALTY: Action = Action {
    label: "Radiance of Fealty",
    plays: &[play(M1205, "1205401 AM_Burst01")],
    bullets: &[Bullet { at: At::Effect(Forte1), ..BULLET }],
    effect: Effect { at_cast: &[Change { gives: &[own(&FIERY_FEATHER)], ..CHANGE }], ..BUFF },
    ..ACTION
};
static OBEDIENCE_OF_RULES: Action = Action {
    label: "Obedience of Rules",
    plays: &[play(M1205, "1205301 AM_QTE")],
    end_position: Midair,
    bullets: &[GIVES_TRUE_SIGHT],
    ..ACTION
};
static STRATEGY_OF_DUALITY: Action = Action {
    label: "Strategy of Duality",
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    effect: Effect { at_cast: &[Change { gives: &[qte(&CHANGLI_OUTRO)], ..CHANGE }], ..BUFF },
    ..ACTION
};

const TRUE_SIGHT_ATTACKS: Trigger = Trigger::Action(&[&CONQUEST, &CHARGE, &MIDAIR_CHARGE]);
static INHERENT_1: Effect = Effect {
    name: "Inherent: Secret Strategist",
    rows: rows(&[buff(1205301004), buff(1205301005), buff(1205301006), buff(1205301007)]),
    pays: &[
        Pay {
            when: Trigger::All(&[TRUE_SIGHT_ATTACKS, Trigger::If(|f| f.forte(1) >= 1.0)]),
            stats: &[B1205.line(1205301004)],
            ..PAY
        },
        Pay {
            when: Trigger::All(&[TRUE_SIGHT_ATTACKS, Trigger::If(|f| f.forte(1) >= 2.0)]),
            stats: &[B1205.line(1205301005)],
            ..PAY
        },
        Pay {
            when: Trigger::All(&[TRUE_SIGHT_ATTACKS, Trigger::If(|f| f.forte(1) >= 3.0)]),
            stats: &[B1205.line(1205301006)],
            ..PAY
        },
        Pay {
            when: Trigger::All(&[TRUE_SIGHT_ATTACKS, Trigger::If(|f| f.forte(1) >= 4.0)]),
            stats: &[B1205.line(1205301007)],
            ..PAY
        },
    ],
    ..PIECE
};
static INHERENT_2: Effect = Effect {
    name: "Inherent: Sweeping Force",
    when: Trigger::Action(&[&FLAMING_SACRIFICE, &RADIANCE_OF_FEALTY]),
    ..buffs!(B1205, 1205301002, 1205301003).worn()
};
static FIERY_FEATHER: Effect = Effect {
    name: "Changli: Fiery Feather",
    when: Trigger::Action(&[&FLAMING_SACRIFICE]),
    lost_at_end: Trigger::Action(&[&FLAMING_SACRIFICE]),
    ..B1205.buff(1205301001)
};
static CHANGLI_OUTRO: Effect = Effect { name: "Changli: Outro", ..buffs!(B1205, 2002202011, 2002202012) };

static S1: Effect = Effect {
    name: "Changli S1: Hidden Thoughts",
    rows: rows(&[buff(1205900102)]),
    stats: &[B1205.line(1205900102)],
    when: Trigger::Action(&[&TRIPARTITE_FLAMES, &CONQUEST, &CHARGE, &MIDAIR_CHARGE, &FLAMING_SACRIFICE]),
    ..PIECE
};
static PURSUIT_OF_DESIRES: Effect = Effect { name: "Changli S2: Pursuit of Desires", ..B1205.buff(1205900201) };
static S2: Effect = Effect {
    name: "Changli S2: Pursuit of Desires",
    rows: rows(&[buff(1205900210)]),
    at_cast: &[Change { when: Trigger::Action(&[&RADIANCE_OF_FEALTY]), gives: &[own(&PURSUIT_OF_DESIRES)], ..CHANGE }],
    ..PIECE
};
static S3: Effect = Effect {
    name: "Changli S3: Learned Secrets",
    rows: rows(&[buff(1205900301)]),
    stats: &[B1205.line(1205900301)],
    when: Trigger::Action(&[&RADIANCE_OF_FEALTY]),
    ..PIECE
};
static POLISHED_WORDS: Effect = Effect { name: "Changli S4: Polished Words", ..B1205.buff(1205900401) };
static S4: Effect = Effect {
    name: "Changli S4: Polished Words",
    rows: rows(&[buff(1205900410)]),
    at_cast: &[Change { when: Trigger::Action(&[&OBEDIENCE_OF_RULES]), gives: &[team(&POLISHED_WORDS)], ..CHANGE }],
    ..PIECE
};
static S5: Effect = Effect {
    name: "Changli S5: Sacrificed Gains",
    rows: rows(&[sequence(5), buff(1205900501)]),
    stats: &[B1205.line(sequence(5)), B1205.line(1205900501)],
    when: Trigger::Action(&[&FLAMING_SACRIFICE]),
    ..PIECE
};
static S6: Effect = Effect {
    name: "Changli S6: Realized Plans",
    when: Trigger::Action(&[
        &TRIPARTITE_FLAMES,
        &CONQUEST,
        &CHARGE,
        &MIDAIR_CHARGE,
        &FLAMING_SACRIFICE,
        &RADIANCE_OF_FEALTY,
    ]),
    ..B1205.buff(1205900601).worn()
};

static MATRIX: Effect =
    Effect { name: "Changli: Matrix Buff", rows: rows(&[buff(9102000101)]), stats: matrix_stats!(25.0), ..PIECE };
pub static CHANGLI_RESONATOR: Resonator = Resonator {
    effect: Effect {
        name: "Changli",
        on_cast: Some(|f| {
            if f.press.cast == Cast::AirDodge
                && let Some(stage) = [&HA, &MA1, &MA2, &MA3].into_iter().find(|stage| f.after(stage))
            {
                f.chain_as(stage.press());
            }
        }),
        at_cast: &[Change {
            when: Trigger::Action(&[&CONQUEST, &CHARGE, &MIDAIR_CHARGE]),
            takes: &[own(&TRUE_SIGHT)],
            ..CHANGE
        }],
        ..PIECE
    },
    matrix: Some(&MATRIX),
    ..resonator!(1205, "Changli")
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
    ..LOADOUT
};
