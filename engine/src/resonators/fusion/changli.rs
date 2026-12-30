use crate::buffs;
use crate::buffs::B1205;
use crate::echoes::jinzhou::{MOLTEN_RIFT, NM_INFERNO_RIDER_MAINSLOT};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::matrix_stats;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::standard::EMERALD_OF_GENESIS;
use crate::weapons::sword::BLAZING_BRILLIANCE;

presses!(
    1205,
    above(1000): never,
    tag(1591436093): never,
    tag(477546164): never,
    tag(-1818958111): Need::Least(Forte1, 4.0),
);

static TRUE_SIGHT: Effect =
    Effect { name: "Changli: True Sight", rows: rows(&[buff(1205000001)]), duration: B1205.lasts(1205000001), ..BUFF };
const GIVES_TRUE_SIGHT: Bullet =
    Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[own(&TRUE_SIGHT)], ..CHANGE }], ..BULLET };

static BA4: Action =
    Action { bullets: &[Bullet { at: At::Frame(23), element: NONE, kind: NONE, ..GIVES_TRUE_SIGHT }], ..presses::BA4 };
static HA: Action = Action { in_window: true, ..presses::HA };
static MA4: Action = Action { bullets: &[GIVES_TRUE_SIGHT], ..presses::MA4 };

const PURSUES: &[Bullet] = &[Bullet {
    at: At::Effect(Forte1),
    at_hit: &[Change { when: Trigger::Held(&S2), gives: &[own(&PURSUIT_OF_DESIRES)], ..CHANGE }],
    ..BULLET
}];
static CONQUEST: Action = Action { bullets: PURSUES, ..presses::CONQUEST };
static CONQUEST_DC: Action = Action { bullets: PURSUES, form_of: Some(&CONQUEST), ..presses::CONQUEST_DC };
static CHARGE: Action = Action { end_position: Midair, bullets: PURSUES, ..presses::CHARGE };
static CHARGE_JUMP: Action = Action { holds: &[&TRUE_SIGHT], ..on_input(&CHARGE, Input::Jump) };
static CHARGE_DC: Action =
    Action { holds: &[&TRUE_SIGHT], bullets: PURSUES, form_of: Some(&CHARGE), ..presses::CHARGE_DC };
static HA_MID_AIR_HOLD: Action = Action {
    input: Input::BasicHold,
    after: &[],
    after_casts: &[],
    input_priority: 0,
    in_window: true,
    ..presses::HA_MID_AIR
};

static CAPTURE: Action = Action {
    bullets: &[Bullet { at: At::Frame(47), element: NONE, kind: NONE, ..GIVES_TRUE_SIGHT }],
    ..presses::CAPTURE
};
static FLAMING_SACRIFICE_HOLD: Action = Action {
    input: Input::BasicHold,
    after: &[],
    needs: &[Need::Least(Forte1, 4.0)],
    bullets: &[Bullet { at: At::Effect(Forte1), gives: &[(Forte1, -4.0)], ..BULLET }],
    ..presses::FLAMING_SACRIFICE
};
static RADIANCE_OF_FEALTY: Action = Action {
    bullets: &[Bullet { at: At::Effect(Forte1), ..BULLET }],
    effect: Effect { at_cast: &[Change { gives: &[own(&FIERY_FEATHER)], ..CHANGE }], ..BUFF },
    ..presses::RADIANCE_OF_FEALTY
};
static OBEDIENCE_OF_RULES: Action = Action { bullets: &[GIVES_TRUE_SIGHT], ..presses::OBEDIENCE_OF_RULES_1205301 };
static STRATEGY_OF_DUALITY: Action = Action {
    name: named("Strategy of Duality"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    effect: Effect { at_cast: &[Change { gives: &[qte(&CHANGLI_OUTRO)], ..CHANGE }], ..BUFF },
    ..ACTION
};

const TRUE_SIGHT_ATTACKS: Trigger = Trigger::Action(&[&CONQUEST, &CHARGE]);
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
    when: Trigger::Action(&[&FLAMING_SACRIFICE_HOLD, &RADIANCE_OF_FEALTY]),
    ..buffs!(B1205, 1205301002, 1205301003).worn()
};
static FIERY_FEATHER: Effect = Effect {
    name: "Changli: Fiery Feather",
    when: Trigger::Action(&[&FLAMING_SACRIFICE_HOLD]),
    lost_at_end: Trigger::Action(&[&FLAMING_SACRIFICE_HOLD]),
    ..B1205.buff(1205301001)
};
static CHANGLI_OUTRO: Effect = Effect { name: "Changli: Outro", ..buffs!(B1205, 2002202011, 2002202012) };

static S1: Effect = Effect {
    name: "Changli S1: Hidden Thoughts",
    rows: rows(&[buff(1205900102)]),
    stats: &[B1205.line(1205900102)],
    when: Trigger::Action(&[&CAPTURE, &CONQUEST, &CHARGE, &FLAMING_SACRIFICE_HOLD]),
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
    when: Trigger::Action(&[&FLAMING_SACRIFICE_HOLD]),
    ..PIECE
};
static S6: Effect = Effect {
    name: "Changli S6: Realized Plans",
    when: Trigger::Action(&[&CAPTURE, &CONQUEST, &CHARGE, &FLAMING_SACRIFICE_HOLD, &RADIANCE_OF_FEALTY]),
    ..B1205.buff(1205900601).worn()
};

static MATRIX: Effect =
    Effect { name: "Changli: Matrix Buff", rows: rows(&[buff(9102000101)]), stats: matrix_stats!(25.0), ..PIECE };
pub static CHANGLI_RESONATOR: Resonator = Resonator {
    effect: Effect {
        name: "Changli",
        on_cast: Some(|f| {
            if f.press.cast == Cast::AirDodge
                && let Some(stage) = [&HA, &BA1_1205101, &MA2, &MA3].into_iter().find(|stage| f.after(stage))
            {
                f.chain_as(stage.press());
            }
        }),
        at_cast: &[Change { when: Trigger::Action(&[&CONQUEST, &CHARGE]), takes: &[own(&TRUE_SIGHT)], ..CHANGE }],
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
            CAPTURE.hit(1),
            RADIANCE_OF_FEALTY,
            FLAMING_SACRIFICE_HOLD.hit(1),
            SWAP,
            OBEDIENCE_OF_RULES,
            CHARGE,
            HA_MID_AIR_HOLD,
            BA3,
            BA4,
            CONQUEST,
            CAPTURE,
            CONQUEST,
            CAPTURE,
            CONQUEST,
            FLAMING_SACRIFICE_HOLD,
            RADIANCE_OF_FEALTY,
            FLAMING_SACRIFICE_HOLD,
            STRATEGY_OF_DUALITY,
        ]]
    },
    ..LOADOUT
};
