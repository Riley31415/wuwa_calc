use crate::buffs::B1309;
use crate::echoes::jinzhou::{HERON, HERON_MAINSLOT, MOONLIT_CLOUDS};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::mengzhou::{
    ELECTRIC_REFLECTION, SOULFRAYER, SOULFRAYER_MAINSLOT, SUHSIN, SUHSIN_MAINSLOT, SWORN_VIGIL,
};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::resonators::electro::hsin::HSIN_RESONATOR;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::FEATHER_EDGE;
use crate::weapons::standard::EMERALD_OF_GENESIS;
use crate::weapons::sword::{BLAZING_BRILLIANCE, RED_SPRING, UNSPOKEN_RUE};

presses!(1310, tag(-1180891051): APEX_RESONANCE, tag(1660679685): never);
pieces!(1309);
use self::{
    AERO_MID_AIR as THRUM_AERO_PLUNGE, MA4 as BA4, REPEL_1310005 as REPEL, SPECTRO1 as THRUM_SPECTRO1,
    SPECTRO2 as THRUM_SPECTRO2, SPECTRO3 as THRUM_SPECTRO3, THRUM_OF_ALL_SOUNDS_HAVOC1 as THRUM_HAVOC1,
    THRUM_OF_ALL_SOUNDS_HAVOC2 as THRUM_HAVOC2, THRUM_OF_ALL_SOUNDS_HAVOC3 as THRUM_HAVOC3,
};

static PARRY_STANCE: Action = Action {
    name: named("Parry Stance"),
    plays: &[],
    input: Input::BasicHold,
    cast: Cast::Heavy,
    casts: &[(Stamina, -2000.0)],
    stamina_rate: play(M1310, "1310100 AM_Skill01_S").stamina_rate,
    end_skill: Some(10),
    cast_priority: 2,
    ..presses::HA
};
static RIPOSTE_STRIKE: Action = Action {
    name: named("Riposte Strike"),
    input: Input::Basic,
    plays: &[play(M1310, "1310101 AM_Skill01_E")],
    after: &[&PARRY_STANCE],
    input_priority: 1,
    ..ACTION
};

fn leave_apex(f: &mut Fight) {
    f.revoke(&APEX_RESONANCE);
    f.revoke(&RAGE_DRAIN);
    f.set_forte(1, 0.0);
}
static APEX_RESONANCE: Effect = Effect {
    name: "Electro Rover: Apex Resonance",
    rows: rows(&[buff(1309600005)]),
    on_cast: Some(|f| {
        if f.casting(Cast::Outro) {
            leave_apex(f);
        }
    }),
    ..BUFF
};
static RAGE_DRAIN: Effect = Effect {
    name: "Electro Rover: Thunder Rage Drain",
    rows: rows(&[buff(1309600006)]),
    tick: Some(Tick {
        fire: Fire::Now(|f| {
            let left = (f.forte(2).min(10000.0) - 500.0).max(0.0);
            f.set_forte(2, left);
            if left == 0.0 {
                leave_apex(f);
            }
        }),
        ..B1309.ticks(1309600006)
    }),
    ..BUFF
};
static OVERSHOCK_ATK: Effect = Effect { name: "Electro Rover: Overshock ATK", ..B1309.buff(1309800005) };

const OVERSHOCK_HIT: Bullet = Bullet { at: At::Hit(9), on_hit: Some(|f| inflict_flare(f, 10)), ..BULLET };
const SPENDS_FORTE: Bullet = Bullet { at: At::Effect(Forte1), ..BULLET };
static OVERSHOCK: Action = Action {
    bullets: &[OVERSHOCK_HIT, SPENDS_FORTE],
    effect: Effect { at_cast: &[Change { gives: &[team(&OVERSHOCK_ATK)], ..CHANGE }], ..BUFF },
    ..presses::OVERSHOCK
};
static OVERSHOCK_HOLD: Action = Action {
    name: noted("Hold"),
    needs: &[Need::Least(Concerto, 6000.0), Need::Least(Forte1, 12000.0)],
    bullets: &[
        OVERSHOCK_HIT,
        SPENDS_FORTE,
        Bullet {
            at: At::Effect(Forte2),
            at_hit: &[Change { gives: &[own(&APEX_RESONANCE), own(&RAGE_DRAIN)], ..CHANGE }],
            ..BULLET
        },
    ],
    ..presses::OVERSHOCK_1310112
};

const THRUM: Action = Action {
    node: Node::Forte,
    input_priority: 3,
    cast_position: Grounded,
    needs: &[Need::Least(Forte2, 1.0)],
    holds: &[&APEX_RESONANCE],
    ..ACTION
};
static THRUM_AERO_LEAP: Action = Action {
    name: noted("Hold"),
    plays: &[play(M1310, "1310116 AM_Skill02_Wind_G_Long")],
    end_skill: Some(31),
    ..presses::AERO
};
static THRUM_AERO_PLUNGE_STAGE: Action = Action {
    after: &[&THRUM_MIDAIR_AERO2],
    input_priority: 3,
    cast_position: Midair,
    holds: &[&APEX_RESONANCE],
    ..form_on(&THRUM_AERO_PLUNGE, Input::Skill)
};
static THRUM_MIDAIR_HAVOC1: Action = Action { name: noted("Mid-Air"), ..presses::THRUM_OF_ALL_SOUNDS_HAVOC1_1310122 };
static THRUM_MIDAIR_HAVOC2: Action = Action {
    name: named("Thrum of All Sounds: Havoc").stage(2).note("Mid-Air"),
    plays: &[play(M1310, "1310123 AM_Skill02_Dark_Air2")],
    after: &[&THRUM_MIDAIR_HAVOC1],
    cast_position: Midair,
    ..THRUM
};
static THRUM_MIDAIR_HAVOC3: Action = Action {
    name: named("Thrum of All Sounds: Havoc").stage(3).note("Mid-Air"),
    plays: &[play(M1310, "1310124 AM_Skill02_Dark_Air3")],
    after: &[&THRUM_MIDAIR_HAVOC2],
    cast_position: Midair,
    ..THRUM
};
static THRUM_MIDAIR_AERO1: Action = Action {
    name: named("Thrum of All Sounds: Aero").stage(1).note("Mid-Air"),
    plays: &[play(M1310, "1310114 AM_Skill02_Wind_A1")],
    after: &[&THRUM_MIDAIR_HAVOC3],
    cast_position: Midair,
    ..THRUM
};
static THRUM_MIDAIR_AERO2: Action = Action {
    name: named("Thrum of All Sounds: Aero").stage(2).note("Mid-Air"),
    plays: &[play(M1310, "1310115 AM_Skill02_Wind_A2")],
    after: &[&THRUM_MIDAIR_AERO1],
    cast_position: Midair,
    ..THRUM
};

static THUNDEROUS_FURY: Action = Action {
    effect: Effect { at_cast: &[Change { takes: &[team(&OVERSHOCK_ATK)], ..CHANGE }], ..BUFF },
    ..presses::THUNDEROUS_FURY
};
static RUMBLING_THUNDERS: Action = Action {
    name: named("Rumbling Thunders"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    empties: &[Forte2],
    effect: Effect { at_cast: &[Change { gives: &[qte(&ELECTRO_CORE)], ..CHANGE }], ..BUFF },
    ..ACTION
};
static TUNE_BREAK: Action = Action { timestop: Some((0, 91)), ..tune_break(90, 70, SWORD_BREAK) };

static ELECTRO_CORE: Effect = Effect {
    name: "Electro Rover: Electro Core",
    rows: rows(&[buff(1309800010), buff(2002204802)]),
    duration: B1309.lasts(1309800010),
    grants: &[Change {
        when: Trigger::Inflicts(&NEGATIVE_STATUSES),
        takes: &[own(&ELECTRO_CORE)],
        gives: &[own(&ELECTRO_CORE_AMP)],
        ..CHANGE
    }],
    lost_on_swap: true,
    ..BUFF
};
static ELECTRO_CORE_AMP: Effect = Effect { name: "Electro Rover: Outro", ..B1309.buff(2002204805) };

static INHERENT_1: Effect = pieces::INHERENT_1;
static REGRESSION: Effect = Effect { name: "Inherent: Regression", ..B1309.buff(1309800009) };
static INHERENT_2: Effect = Effect {
    name: "Inherent: Regression",
    rows: rows(&[skill(1310112)]),
    at_cast: &[Change { when: Trigger::Action(&[&OVERSHOCK_HOLD]), gives: &[own(&REGRESSION)], ..CHANGE }],
    ..PIECE
};

static S1: Effect = pieces::S1;
static S2: Effect = Effect {
    name: "Electro Rover S2: Thousandfold Artifice",
    rows: rows(&[buff(1309820001)]),
    on_hit: Some(|f| {
        if f.runs(&ULTIMATE_TACTICS) {
            inflict_flare(f, 5);
        }
    }),
    ..PIECE
};
static S3: Effect = Effect {
    name: "Electro Rover S3: Alchemy of Wonders",
    rows: rows(&[sequence(3)]),
    stats: &[B1309.line(sequence(3))],
    when: Trigger::Action(&[&OVERSHOCK, &OVERSHOCK_HOLD]),
    ..PIECE
};
static S4: Effect = Effect {
    name: "Electro Rover S4: Earthquaking Rumble",
    rows: rows(&[sequence(4)]),
    stats: &[B1309.line(sequence(4))],
    when: Trigger::Action(&[&ULTIMATE_TACTICS]),
    ..PIECE
};
static S5: Effect = pieces::S5;
static S6: Effect = Effect {
    name: "Electro Rover S6: Mind's Depths in a Casket",
    rows: rows(&[sequence(6)]),
    stats: &[B1309.line(sequence(6))],
    when: Trigger::Action(&[
        &THRUM_SPECTRO1,
        &THRUM_SPECTRO2,
        &THRUM_SPECTRO3,
        &THRUM_HAVOC1,
        &THRUM_HAVOC2,
        &THRUM_HAVOC3,
        &SILENCING_BLADE,
        &THRUM_AERO_LEAP,
        &THRUM_MIDAIR_HAVOC1,
        &THRUM_MIDAIR_HAVOC2,
        &THRUM_MIDAIR_HAVOC3,
        &THRUM_MIDAIR_AERO1,
        &THRUM_MIDAIR_AERO2,
        &THRUM_AERO_PLUNGE,
    ]),
    ..PIECE
};

pub static ROVER_ELECTRO_RESONATOR: Resonator = Resonator {
    tier: Rarity::FreeS6,
    effect: Effect {
        name: "Electro Rover",
        at_hit: &[Change {
            when: Trigger::Action(&[&THRUM_MIDAIR_AERO1, &THRUM_MIDAIR_AERO2]),
            gives: &[own(&HEALS)],
            ..CHANGE
        }],
        ..PIECE
    },
    ..resonator!(1309, "Electro Rover")
};

const ROVER_LOADOUT: Loadout = Loadout {
    resonator: &ROVER_ELECTRO_RESONATOR,
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Electro3, Main::ATK1]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Skill, Sub::FlatAtk, Sub::Liberation, Sub::Basic])
    },
    ..LOADOUT
};
pub static ROVER_ELECTRO: Loadout = Loadout {
    id: 13091,
    weapons: &[&EMERALD_OF_GENESIS, &BLAZING_BRILLIANCE, &RED_SPRING, &UNSPOKEN_RUE, &FEATHER_EDGE],
    sets: &[
        five(&HERON_MAINSLOT, &MOONLIT_CLOUDS),
        // five(&SUHSIN_MAINSLOT, &ELECTRIC_REFLECTION),
        five(&SOULFRAYER_MAINSLOT, &ELECTRIC_REFLECTION).requires(&[&HSIN_RESONATOR]),
        five(&SUHSIN_MAINSLOT, &SWORN_VIGIL),
        // five(&SOUL_OF_DESPAIR, &SWORN_VIGIL),
    ],
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::Skill, Sub::AtkPct, Sub::FlatAtk, Sub::Liberation]),
    rotations: |_| {
        vec![rotation![
            THUNDEROUS_FURY,
            BA1,
            BA2,
            BA3,
            BA4,
            THUNDERCLAP,
            REPEL,
            ULTIMATE_TACTICS,
            OVERSHOCK,
            HERON.insta(),
            SOULFRAYER,
            SUHSIN,
            RUMBLING_THUNDERS,
        ]]
    },
    ..ROVER_LOADOUT
};
pub static ROVER_ELECTRO_MDPS: Loadout = Loadout {
    id: 13092,
    weapons: &[&BLAZING_BRILLIANCE, &EMERALD_OF_GENESIS, &RED_SPRING, &UNSPOKEN_RUE, &FEATHER_EDGE],
    sets: &[five(&SUHSIN_MAINSLOT, &SWORN_VIGIL)],
    substats: || substats([Sub::CritRate, Sub::CritDmg, Sub::Skill, Sub::AtkPct, Sub::FlatAtk, Sub::Liberation]),
    rotations: |_| {
        vec![rotation![
            THUNDEROUS_FURY,
            BA1,
            BA2,
            BA3,
            BA4,
            THUNDERCLAP,
            REPEL,
            OVERSHOCK_HOLD,
            ULTIMATE_TACTICS,
            JUMP,
            THRUM_AERO_PLUNGE,
            SILENCING_BLADE.hit(-2),
            JUMP,
            THRUM_AERO_PLUNGE,
            SILENCING_BLADE.hit(-2),
            JUMP,
            THRUM_AERO_PLUNGE,
            SILENCING_BLADE.hit(-2),
            JUMP,
            THRUM_AERO_PLUNGE,
            SILENCING_BLADE.insta(),
            SUHSIN,
            RUMBLING_THUNDERS,
        ]]
    },
    ..ROVER_LOADOUT
};
