use crate::buffs::B1310;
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
pieces!(1310);
use self::{AERO_MID_AIR_HOLD as THRUM_AERO_PLUNGE, MA4 as BA4, REPEL_1310005 as REPEL};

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
        ..B1310.ticks(1309600006)
    }),
    ..BUFF
};
static OVERSHOCK_ATK: Effect = Effect { name: "Electro Rover: Overshock ATK", ..B1310.buff(1309800005) };

const OVERSHOCK_HIT: Bullet =
    Bullet { at: At::Hit(9), at_hit: &[Change { gives: &[enemy(&FLARE).n(10)], ..CHANGE }], ..BULLET };
const SPENDS_FORTE: Bullet = Bullet { at: At::Effect(Forte1), ..BULLET };
static OVERSHOCK: Action = Action { bullets: &[OVERSHOCK_HIT, SPENDS_FORTE], ..presses::OVERSHOCK };
static OVERSHOCK_HOLD: Action = Action {
    name: noted("Hold"),
    needs: &[Need::Least(Concerto, 6000.0), Need::Least(Forte1, 12000.0)],
    bullets: &[OVERSHOCK_HIT, SPENDS_FORTE, Bullet { at: At::Effect(Forte2), ..BULLET }],
    ..presses::OVERSHOCK_1310112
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
static THRUM_MIDAIR_HAVOC2: Action = Action { name: noted("Mid-Air"), ..presses::THRUM_OF_ALL_SOUNDS_HAVOC2_1310123 };
static THRUM_MIDAIR_HAVOC3: Action = Action { name: noted("Mid-Air"), ..presses::THRUM_OF_ALL_SOUNDS_HAVOC3_1310124 };
static THRUM_MIDAIR_AERO1: Action = Action { name: noted("Mid-Air"), ..presses::AERO1 };
static THRUM_MIDAIR_AERO2: Action = Action { name: noted("Mid-Air"), ..presses::AERO2 };

static THUNDEROUS_FURY: Action = Action {
    effect: Effect { at_cast: &[Change { takes: &[team(&OVERSHOCK_ATK)], ..CHANGE }], ..BUFF },
    ..presses::THUNDEROUS_FURY
};
static RUMBLING_THUNDERS: Action = Action { empties: &[Forte2], ..presses::RUMBLING_THUNDERS };
static TUNE_BREAK: Action = Action { timestop: Some((0, 91)), ..tune_break(90, 70, SWORD_BREAK) };

static ELECTRO_CORE: Effect = Effect {
    name: "Electro Rover: Electro Core",
    rows: rows(&[buff(1309800010), buff(2002204802)]),
    duration: B1310.lasts(1309800010),
    grants: &[Change {
        when: Trigger::Inflicts(&NEGATIVE_STATUSES),
        takes: &[own(&ELECTRO_CORE)],
        gives: &[own(&ELECTRO_CORE_AMP)],
        ..CHANGE
    }],
    lost_on_swap: true,
    ..BUFF
};
static ELECTRO_CORE_AMP: Effect = Effect { name: "Electro Rover: Outro", ..B1310.buff(2002204805) };

static INHERENT_1: Effect = pieces::INHERENT_1;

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
    by_table: true,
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
        let on = rotation![THUNDEROUS_FURY, BA1, BA2, BA3, BA4, THUNDERCLAP, REPEL, ULTIMATE_TACTICS];
        vec![
            [&on[..], &rotation![OVERSHOCK, HERON.insta(), SOULFRAYER, SUHSIN, RUMBLING_THUNDERS]].concat(),
            [&on[..], &rotation![SOULFRAYER, SUHSIN, OVERSHOCK, HERON.insta(), RUMBLING_THUNDERS]].concat(),
        ]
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
