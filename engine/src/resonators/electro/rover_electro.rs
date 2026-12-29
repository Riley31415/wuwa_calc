use crate::buffs::B1309;
use crate::cooldowns::K1310;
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

const THUNDER_BANE_MV: f64 = 3977.0;
// The data counts the Thunder Bane behind each hit, which the kit queues itself.
const fn blades<const N: usize>(all: &[Hit]) -> [Hit; N] {
    let mut out = [all[0]; N];
    let mut i = 0;
    while i < N {
        assert!(all[2 * i + 1].mv == THUNDER_BANE_MV);
        out[i] = all[2 * i];
        i += 1;
    }
    out
}
macro_rules! thrum {
    ($name:literal) => {{
        const MOVE: Play = play(M1310, $name);
        const BLADES: &[Hit] = &blades::<{ MOVE.hits.len() / 2 }>(MOVE.hits);
        Play { hits: BLADES, ..MOVE }
    }};
}

const BASIC_ATTACK: Action = Action { input_priority: 1, ..ACTION };

static BA1: Action = Action {
    name: named("Deterrence").stage(1),
    plays: &[play(M1310, "1310001 AM_Attack01")],
    cast_position: Grounded,
    input_priority: 0,
    ..BASIC_ATTACK
};
static BA1_SWAP_IN: Action = Action { cast_position: Grounded, ..on_input(&BA1, Input::SwapIn) };
static PARRY_STANCE: Action = Action {
    name: named("Parry Stance"),
    input: Input::BasicHold,
    cast: Cast::Heavy,
    cast_position: Grounded,
    casts: &[(Stamina, -2000.0)],
    stamina_rate: play(M1310, "1310100 AM_Skill01_S").stamina_rate,
    end_skill: Some(10),
    cast_priority: 2,
    ..ACTION
};
static RIPOSTE_STRIKE: Action = Action {
    name: named("Riposte Strike"),
    input: Input::Basic,
    plays: &[play(M1310, "1310101 AM_Skill01_E")],
    after: &[&PARRY_STANCE],
    ..BASIC_ATTACK
};
static BA2: Action = Action {
    name: named("Deterrence").stage(2),
    plays: &[play(M1310, "1310002 AM_Attack02")],
    after: &[&BA1, &RIPOSTE_STRIKE],
    ..BASIC_ATTACK
};
static DC: Action = Action {
    name: named("Deterrence"),
    plays: &[play(M1310, "1310030 AM_Attack02_LimitDodge")],
    cast_position: Grounded,
    ..ACTION
};
static BA3: Action = Action {
    name: named("Deterrence").stage(3),
    plays: &[play(M1310, "1310003 AM_Attack03")],
    after: &[&BA2, &DC, &THRUM_HAVOC1],
    ..BASIC_ATTACK
};
static BA4: Action = Action {
    name: named("Deterrence").stage(4),
    plays: &[play(M1310, "1310004 AM_Attack04_End")],
    after: &[&BA3, &OVERSHOCK, &OVERSHOCK_HOLD, &THRUM_HAVOC2],
    ..BASIC_ATTACK
};
static MA: Action = Action {
    name: named("Deterrence Plunge"),
    plays: &[play(M1310, "1310020 AM_AirAttack_End midair")],
    cast_position: Midair,
    end_position: Grounded,
    input_priority: 0,
    ..BASIC_ATTACK
};
static MA_SWAP_IN: Action = Action { cast_position: Midair, ..on_input(&MA, Input::SwapIn) };

static THUNDERCLAP: Action =
    Action { name: named("Thunderclap"), plays: &[play(M1310, "1310011 AM_Attack11_2")], ..ACTION };
static REPEL: Action = Action {
    name: named("Repel"),
    node: Node::Skill,
    plays: &[play(M1310, "1310005 AM_Attack04_End")],
    after: &[&THUNDERCLAP],
    ..BASIC_ATTACK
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

static OVERSHOCK_COOLDOWN: Cooldown = K1310.cooldown(1310111);
const OVERSHOCK_HIT: Bullet =
    Bullet { at: At::Hit(9), gives: &[(Forte1, -12000.0)], on_hit: Some(|f| inflict_flare(f, 10)), ..BULLET };
const OVERSHOCK_SKILL: Action = Action { node: Node::Forte, shared_cooldown: Some(&OVERSHOCK_COOLDOWN), ..ACTION };
static OVERSHOCK: Action = Action {
    name: named("Overshock"),
    plays: &[play(M1310, "1310111 AM_Skill02_Air")],
    input_priority: 1,
    needs: &[Need::Least(Forte1, 12000.0)],
    bullets: &[OVERSHOCK_HIT],
    effect: Effect { at_cast: &[Change { gives: &[team(&OVERSHOCK_ATK)], ..CHANGE }], ..BUFF },
    ..OVERSHOCK_SKILL
};
static OVERSHOCK_HOLD: Action = Action {
    name: named("Overshock").note("Hold"),
    plays: &[play(M1310, "1310112 AM_Skill02_Air")],
    needs: &[Need::Least(Concerto, 6000.0), Need::Least(Forte1, 12000.0)],
    empties: &[Forte2],
    casts: &[(Forte2, 10000.0)],
    bullets: &[
        OVERSHOCK_HIT,
        Bullet {
            at: At::Frame(107),
            element: NONE,
            kind: NONE,
            at_hit: &[Change { gives: &[own(&RAGE_DRAIN)], ..CHANGE }],
            ..BULLET
        },
    ],
    effect: Effect { at_cast: &[Change { gives: &[own(&APEX_RESONANCE)], ..CHANGE }], ..BUFF },
    ..OVERSHOCK_SKILL
};

static THUNDER_BANE: Action = Action {
    name: named("Forte Skill - Thunder Bane"),
    element: ELECTRO,
    scaling: Scaling::Atk,
    node: Node::Forte,
    kind: SKILL,
    bullets: &[Bullet { at: At::Frame(2), mv: Some(THUNDER_BANE_MV), ..BULLET }],
    ..ACTION
};
const THRUM: Action = Action {
    node: Node::Forte,
    input_priority: 3,
    cast_position: Grounded,
    needs: &[Need::Least(Forte2, 1.0)],
    holds: &[&APEX_RESONANCE],
    effect: Effect { every_hit: Some(|f| f.queue(&THUNDER_BANE)), ..BUFF },
    ..ACTION
};
static THRUM_SPECTRO1: Action = Action {
    name: named("Thrum of All Sounds: Spectro").stage(1),
    plays: &[thrum!("1310125 AM_Skill02_Light_A3")],
    input_priority: 2,
    ..THRUM
};
static THRUM_SPECTRO2: Action = Action {
    name: named("Thrum of All Sounds: Spectro").stage(2),
    plays: &[thrum!("1310117 AM_Skill02_Light_A1")],
    after: &[&THRUM_SPECTRO1, &BA1],
    ..THRUM
};
static THRUM_SPECTRO3: Action = Action {
    name: named("Thrum of All Sounds: Spectro").stage(3),
    plays: &[thrum!("1310118 AM_Skill02_Light_A2")],
    after: &[&THRUM_SPECTRO2, &BA2],
    ..THRUM
};
static THRUM_HAVOC1: Action = Action {
    name: named("Thrum of All Sounds: Havoc").stage(1),
    plays: &[thrum!("1310119 AM_Skill02_Dark_A1")],
    after: &[&THRUM_SPECTRO3, &BA3],
    ..THRUM
};
static THRUM_HAVOC2: Action = Action {
    name: named("Thrum of All Sounds: Havoc").stage(2),
    plays: &[thrum!("1310120 AM_Skill02_Dark_A2")],
    after: &[&THRUM_HAVOC1],
    ..THRUM
};
static THRUM_HAVOC3: Action = Action {
    name: named("Thrum of All Sounds: Havoc").stage(3),
    plays: &[thrum!("1310121 AM_Skill02_Dark_A3")],
    after: &[&THRUM_HAVOC2, &BA4, &REPEL],
    ..THRUM
};
static THRUM_AERO_LEAP: Action = Action {
    name: named("Thrum of All Sounds: Aero").note("Hold"),
    plays: &[thrum!("1310116 AM_Skill02_Wind_G_Long")],
    input_priority: 1,
    end_position: Midair,
    end_skill: Some(31),
    ..THRUM
};
const THRUM_AERO_PLUNGE_DEF: Action = Action {
    name: named("Thrum of All Sounds: Aero").note("Plunge"),
    plays: &[play(M1310, "1310113 AM_Skill02_Wind_A_Start"), thrum!("1310113 AM_Skill02_Wind_A_End midair")],
    cast_position: Midair,
    end_position: Grounded,
    ..THRUM
};
static THRUM_AERO_PLUNGE: Action = Action { input: Input::SkillHold, input_priority: 1, ..THRUM_AERO_PLUNGE_DEF };
static THRUM_AERO_PLUNGE_STAGE: Action =
    Action { form_of: Some(&THRUM_AERO_PLUNGE), after: &[&THRUM_MIDAIR_AERO2], ..THRUM_AERO_PLUNGE_DEF };
static SILENCING_BLADE: Action = Action {
    name: named("Thrum of All Sounds: Silencing Blade"),
    plays: &[thrum!("1310126 AM_Skill02_Wind_A3"), thrum!("1310126 AM_Skill02_Wind_A4")],
    after: &[&THRUM_HAVOC3, &THRUM_AERO_PLUNGE],
    ..THRUM
};
static THRUM_MIDAIR_HAVOC1: Action = Action {
    name: named("Thrum of All Sounds: Havoc").stage(1).note("Mid-Air"),
    plays: &[thrum!("1310122 AM_Skill02_Dark_Air1")],
    input_priority: 2,
    cast_position: Midair,
    ..THRUM
};
static THRUM_MIDAIR_HAVOC2: Action = Action {
    name: named("Thrum of All Sounds: Havoc").stage(2).note("Mid-Air"),
    plays: &[thrum!("1310123 AM_Skill02_Dark_Air2")],
    after: &[&THRUM_MIDAIR_HAVOC1],
    cast_position: Midair,
    ..THRUM
};
static THRUM_MIDAIR_HAVOC3: Action = Action {
    name: named("Thrum of All Sounds: Havoc").stage(3).note("Mid-Air"),
    plays: &[thrum!("1310124 AM_Skill02_Dark_Air3")],
    after: &[&THRUM_MIDAIR_HAVOC2],
    cast_position: Midair,
    ..THRUM
};
static THRUM_MIDAIR_AERO1: Action = Action {
    name: named("Thrum of All Sounds: Aero").stage(1).note("Mid-Air"),
    plays: &[thrum!("1310114 AM_Skill02_Wind_A1")],
    after: &[&THRUM_MIDAIR_HAVOC3],
    cast_position: Midair,
    ..THRUM
};
static THRUM_MIDAIR_AERO2: Action = Action {
    name: named("Thrum of All Sounds: Aero").stage(2).note("Mid-Air"),
    plays: &[thrum!("1310115 AM_Skill02_Wind_A2")],
    after: &[&THRUM_MIDAIR_AERO1],
    cast_position: Midair,
    ..THRUM
};

static ULTIMATE_TACTICS: Action = Action {
    name: named("Ultimate Tactics"),
    plays: &[play(M1310, "1310200 AM_Burst01")],
    cast_position: Grounded,
    ..ACTION
};
static THUNDEROUS_FURY: Action = Action {
    name: named("Thunderous Fury"),
    plays: &[play(M1310, "1310300 AM_SkillQte")],
    effect: Effect { at_cast: &[Change { takes: &[team(&OVERSHOCK_ATK)], ..CHANGE }], ..BUFF },
    ..ACTION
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

static INHERENT_1: Effect = Effect { name: "Inherent: Decipher", ..PIECE };
static REGRESSION: Effect = Effect { name: "Inherent: Regression", ..B1309.buff(1309800009) };
static INHERENT_2: Effect = Effect {
    name: "Inherent: Regression",
    rows: rows(&[skill(1310112)]),
    at_cast: &[Change { when: Trigger::Action(&[&OVERSHOCK_HOLD]), gives: &[own(&REGRESSION)], ..CHANGE }],
    ..PIECE
};

static S1: Effect = Effect { name: "Electro Rover S1: Celestial Ingenuity", ..PIECE };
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
static S5: Effect = Effect {
    name: "Electro Rover S5: Principle of Change",
    when: Trigger::Held(&APEX_RESONANCE),
    ..B1309.buff(1309860001).worn()
};
static S6: Effect = Effect {
    name: "Electro Rover S6: Mind's Depths in a Casket",
    rows: rows(&[sequence(6)]),
    stats: &[B1309.line(sequence(6))],
    when: Trigger::Action(&[
        &THUNDER_BANE,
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
            SILENCING_BLADE.hit(-1),
            JUMP,
            THRUM_AERO_PLUNGE,
            SILENCING_BLADE.hit(-1),
            JUMP,
            THRUM_AERO_PLUNGE,
            SILENCING_BLADE.hit(-1),
            JUMP,
            THRUM_AERO_PLUNGE,
            SILENCING_BLADE.insta(),
            SUHSIN,
            RUMBLING_THUNDERS,
        ]]
    },
    ..ROVER_LOADOUT
};
