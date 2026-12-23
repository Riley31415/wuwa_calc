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

const ROVER_ACTION: Action = Action { element: ELECTRO, scaling: Scaling::Atk, ..ACTION };
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..ROVER_ACTION };
const GROUNDED: Option<Position> = Some(Position::Grounded);
const MIDAIR: Option<Position> = Some(Position::Midair);

static BA1: Action = Action {
    label: "Deterrence 1",
    plays: &[play(M1310, "1310001 AM_Attack01")],
    cast_position: GROUNDED,
    input_priority: None,
    ..BASIC_ATTACK
};
static BA1_SWAP_IN: Action = Action { cast_position: GROUNDED, ..on_input(&BA1, Input::SwapIn) };
static PARRY_STANCE: Action = Action {
    label: "Parry Stance",
    cast: Cast::Heavy,
    casts: &[(Kind::Stamina, -2000.0)],
    stamina_rate: play(M1310, "1310100 AM_Skill01_S").stamina_rate,
    end_skill: Some(10),
    cast_priority: Some(2),
    ..ROVER_ACTION
};
static RIPOSTE_STRIKE: Action = Action {
    label: "Riposte Strike",
    plays: &[play(M1310, "1310101 AM_Skill01_E")],
    after: &[&PARRY_STANCE],
    ..BASIC_ATTACK
};
static BA2: Action = Action {
    label: "Deterrence 2",
    plays: &[play(M1310, "1310002 AM_Attack02")],
    after: &[&BA1, &RIPOSTE_STRIKE],
    ..BASIC_ATTACK
};
static DC: Action = Action {
    label: "Deterrence",
    cast: Cast::DodgeCounter,
    plays: &[play(M1310, "1310030 AM_Attack02_LimitDodge")],
    cast_position: GROUNDED,
    ..ROVER_ACTION
};
static BA3: Action =
    Action { label: "Deterrence 3", plays: &[play(M1310, "1310003 AM_Attack03")], after: &[&BA2, &DC], ..BASIC_ATTACK };
static BA4: Action = Action {
    label: "Deterrence 4",
    plays: &[play(M1310, "1310004 AM_Attack04_End")],
    after: &[&BA3, &OVERSHOCK, &OVERSHOCK_HOLD],
    ..BASIC_ATTACK
};
static MA: Action = Action {
    label: "Deterrence Plunge",
    plays: &[play(M1310, "1310020 AM_AirAttack_End midair")],
    cast_position: MIDAIR,
    end_position: GROUNDED,
    input_priority: None,
    ..BASIC_ATTACK
};
static MA_SWAP_IN: Action = Action { cast_position: MIDAIR, ..on_input(&MA, Input::SwapIn) };

static THUNDERCLAP: Action =
    Action { label: "Thunderclap", cast: Cast::Skill, plays: &[play(M1310, "1310011 AM_Attack11_2")], ..ROVER_ACTION };
static REPEL: Action = Action {
    label: "Repel",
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
static APEX_RESONANCE: Gear = Gear {
    name: "Electro Rover: Apex Resonance",
    on_cast: Some(|f| {
        if f.casting(Cast::Outro) {
            leave_apex(f);
        }
    }),
    ..BUFF
};
static RAGE_DRAIN: Gear = Gear {
    name: "Electro Rover: Thunder Rage Drain",
    tick: Some(Tick {
        every: Every::Frames(30),
        fire: Fire::Now(|f| {
            let left = (f.forte(2).min(10000.0) - 500.0).max(0.0);
            f.set_forte(2, left);
            if left == 0.0 {
                leave_apex(f);
            }
        }),
        ..TICK
    }),
    ..BUFF
};
static OVERSHOCK_ATK: Gear = Gear {
    name: "Electro Rover: Overshock ATK",
    duration: Duration::Frames(60 * 20),
    stats: &[(BonusAtk, 10.0, ANY)],
    ..BUFF
};

static OVERSHOCK_COOLDOWN: Cooldown = Cooldown { frames: 60 * 25, ..COOLDOWN };
const OVERSHOCK_HIT: Bullet =
    Bullet { at: At::Hit(9), gives: &[(Kind::Forte1, -12000.0)], on_hit: Some(|f| inflict_flare(f, 10)), ..BULLET };
const OVERSHOCK_SKILL: Action =
    Action { cast: Cast::Skill, node: Node::Forte, shared_cooldown: Some(&OVERSHOCK_COOLDOWN), ..ROVER_ACTION };
static OVERSHOCK: Action = Action {
    label: "Overshock",
    plays: &[play(M1310, "1310111 AM_Skill02_Air")],
    input_priority: Some(1),
    needs: &[Need::Least(Bar::Forte1, 12000.0)],
    bullets: &[OVERSHOCK_HIT],
    gear: Gear { at_cast: &[Change { gives: &[team(&OVERSHOCK_ATK)], ..CHANGE }], ..BUFF },
    ..OVERSHOCK_SKILL
};
static OVERSHOCK_HOLD: Action = Action {
    label: "Overshock (Hold)",
    plays: &[play(M1310, "1310112 AM_Skill02_Air")],
    input: Some(Input::SkillHold),
    needs: &[Need::Least(Bar::Concerto, 6000.0), Need::Least(Bar::Forte1, 12000.0)],
    empties: [false, true, false],
    casts: &[(Kind::Forte2, 10000.0)],
    bullets: &[
        OVERSHOCK_HIT,
        Bullet {
            at: At::Frame(107),
            element: Some(ANY),
            kind: Some(ANY),
            at_hit: &[Change { gives: &[own(&RAGE_DRAIN)], ..CHANGE }],
            ..BULLET
        },
    ],
    gear: Gear { at_cast: &[Change { gives: &[own(&APEX_RESONANCE)], ..CHANGE }], ..BUFF },
    ..OVERSHOCK_SKILL
};

static THUNDER_BANE: Action = Action {
    label: "Forte Skill - Thunder Bane",
    node: Node::Forte,
    kind: Some(SKILL),
    bullets: &[Bullet { at: At::Frame(2), mv: Some(THUNDER_BANE_MV), ..BULLET }],
    ..ROVER_ACTION
};
const THRUM: Action = Action {
    cast: Cast::Skill,
    node: Node::Forte,
    input_priority: Some(2),
    cast_position: GROUNDED,
    needs: &[Need::Least(Bar::Forte2, 1.0)],
    holds: &[&APEX_RESONANCE],
    gear: Gear { every_hit: Some(|f| f.queue(&THUNDER_BANE)), ..BUFF },
    ..ROVER_ACTION
};
static THRUM_SPECTRO1: Action = Action {
    label: "Thrum of All Sounds: Spectro 1",
    element: SPECTRO,
    plays: &[thrum!("1310125 AM_Skill02_Light_A3")],
    input_priority: Some(1),
    ..THRUM
};
static THRUM_SPECTRO2: Action = Action {
    label: "Thrum of All Sounds: Spectro 2",
    element: SPECTRO,
    plays: &[thrum!("1310117 AM_Skill02_Light_A1")],
    after: &[&THRUM_SPECTRO1],
    ..THRUM
};
static THRUM_SPECTRO3: Action = Action {
    label: "Thrum of All Sounds: Spectro 3",
    element: SPECTRO,
    plays: &[thrum!("1310118 AM_Skill02_Light_A2")],
    after: &[&THRUM_SPECTRO2],
    ..THRUM
};
static THRUM_HAVOC1: Action = Action {
    label: "Thrum of All Sounds: Havoc 1",
    element: HAVOC,
    plays: &[thrum!("1310119 AM_Skill02_Dark_A1")],
    after: &[&THRUM_SPECTRO3],
    ..THRUM
};
static THRUM_HAVOC2: Action = Action {
    label: "Thrum of All Sounds: Havoc 2",
    element: HAVOC,
    plays: &[thrum!("1310120 AM_Skill02_Dark_A2")],
    after: &[&THRUM_HAVOC1],
    ..THRUM
};
static THRUM_HAVOC3: Action = Action {
    label: "Thrum of All Sounds: Havoc 3",
    element: HAVOC,
    plays: &[thrum!("1310121 AM_Skill02_Dark_A3")],
    after: &[&THRUM_HAVOC2],
    ..THRUM
};
static THRUM_AERO_LEAP: Action = Action {
    label: "Thrum of All Sounds: Aero (Hold)",
    element: AERO,
    plays: &[thrum!("1310116 AM_Skill02_Wind_G_Long")],
    input: Some(Input::SkillHold),
    input_priority: None,
    end_position: MIDAIR,
    end_skill: Some(31),
    ..THRUM
};
const THRUM_AERO_PLUNGE_DEF: Action = Action {
    label: "Thrum of All Sounds: Aero (Plunge)",
    element: AERO,
    plays: &[play(M1310, "1310113 AM_Skill02_Wind_A_Start"), thrum!("1310113 AM_Skill02_Wind_A_End midair")],
    cast_position: MIDAIR,
    end_position: GROUNDED,
    ..THRUM
};
static THRUM_AERO_PLUNGE: Action =
    Action { input: Some(Input::SkillHold), input_priority: None, ..THRUM_AERO_PLUNGE_DEF };
static THRUM_AERO_PLUNGE_STAGE: Action =
    Action { form_of: Some(&THRUM_AERO_PLUNGE), after: &[&THRUM_MIDAIR_AERO2], ..THRUM_AERO_PLUNGE_DEF };
static SILENCING_BLADE: Action = Action {
    label: "Thrum of All Sounds: Silencing Blade",
    element: AERO,
    plays: &[thrum!("1310126 AM_Skill02_Wind_A3"), thrum!("1310126 AM_Skill02_Wind_A4")],
    after: &[&THRUM_HAVOC3, &THRUM_AERO_PLUNGE],
    ..THRUM
};
static THRUM_MIDAIR_HAVOC1: Action = Action {
    label: "Thrum of All Sounds: Havoc 1 (Mid-Air)",
    element: HAVOC,
    plays: &[thrum!("1310122 AM_Skill02_Dark_Air1")],
    input_priority: Some(1),
    cast_position: MIDAIR,
    ..THRUM
};
static THRUM_MIDAIR_HAVOC2: Action = Action {
    label: "Thrum of All Sounds: Havoc 2 (Mid-Air)",
    element: HAVOC,
    plays: &[thrum!("1310123 AM_Skill02_Dark_Air2")],
    after: &[&THRUM_MIDAIR_HAVOC1],
    cast_position: MIDAIR,
    ..THRUM
};
static THRUM_MIDAIR_HAVOC3: Action = Action {
    label: "Thrum of All Sounds: Havoc 3 (Mid-Air)",
    element: HAVOC,
    plays: &[thrum!("1310124 AM_Skill02_Dark_Air3")],
    after: &[&THRUM_MIDAIR_HAVOC2],
    cast_position: MIDAIR,
    ..THRUM
};
static THRUM_MIDAIR_AERO1: Action = Action {
    label: "Thrum of All Sounds: Aero 1 (Mid-Air)",
    element: AERO,
    plays: &[thrum!("1310114 AM_Skill02_Wind_A1")],
    after: &[&THRUM_MIDAIR_HAVOC3],
    cast_position: MIDAIR,
    ..THRUM
};
static THRUM_MIDAIR_AERO2: Action = Action {
    label: "Thrum of All Sounds: Aero 2 (Mid-Air)",
    element: AERO,
    plays: &[thrum!("1310115 AM_Skill02_Wind_A2")],
    after: &[&THRUM_MIDAIR_AERO1],
    cast_position: MIDAIR,
    ..THRUM
};

static ULTIMATE_TACTICS: Action = Action {
    label: "Ultimate Tactics",
    cast: Cast::Liberation,
    plays: &[play(M1310, "1310200 AM_Burst01")],
    ..ROVER_ACTION
};
static THUNDEROUS_FURY: Action = Action {
    label: "Thunderous Fury",
    cast: Cast::Intro,
    plays: &[play(M1310, "1310300 AM_SkillQte")],
    gear: Gear { at_cast: &[Change { takes: &[team(&OVERSHOCK_ATK)], ..CHANGE }], ..BUFF },
    ..ROVER_ACTION
};
static RUMBLING_THUNDERS: Action = Action {
    label: "Rumbling Thunders",
    cast: Cast::Outro,
    end_skill: Some(0),
    empties: [false, true, false],
    gear: Gear { at_cast: &[Change { gives: &[qte(&ELECTRO_CORE)], ..CHANGE }], ..BUFF },
    ..ROVER_ACTION
};
static TUNE_BREAK: Action = Action { timestop: Some((0, 91)), ..tune_break(90, 70, SWORD_BREAK) };

static ELECTRO_CORE: Gear = Gear {
    name: "Electro Rover: Electro Core",
    duration: Duration::Frames(60 * 20),
    at_hit: &[Change {
        when: Trigger::Inflicts(&NEGATIVE_STATUSES),
        takes: &[own(&ELECTRO_CORE)],
        gives: &[own(&ELECTRO_CORE_AMP)],
        ..CHANGE
    }],
    lost_on_swap: true,
    ..BUFF
};
static ELECTRO_CORE_AMP: Gear = Gear {
    name: "Electro Rover: Outro",
    duration: Duration::Frames(60 * 14),
    stats: &[(Amp, 25.0, ANY)],
    lost_on_swap: true,
    ..BUFF
};

static INHERENT_1: Gear = Gear { name: "Inherent: Decipher", ..PIECE };
static REGRESSION: Gear = Gear {
    name: "Inherent: Regression",
    duration: Duration::Frames(60 * 20),
    stats: &[(DmgBonus, 20.0, SKILL)],
    lost_on_swap: true,
    ..BUFF
};
static INHERENT_2: Gear = Gear {
    name: "Inherent: Regression",
    grants: &[Change { when: Trigger::Action(&[&OVERSHOCK_HOLD]), gives: &[own(&REGRESSION)], ..CHANGE }],
    ..PIECE
};

static S1: Gear = Gear { name: "Electro Rover S1: Celestial Ingenuity", ..PIECE };
static S2: Gear = Gear {
    name: "Electro Rover S2: Thousandfold Artifice",
    on_hit: Some(|f| {
        if f.runs(&ULTIMATE_TACTICS) {
            inflict_flare(f, 5);
        }
    }),
    ..PIECE
};
static S3: Gear = Gear {
    name: "Electro Rover S3: Alchemy of Wonders",
    stats: &[(MulMv, 20.0, ANY)],
    when: Trigger::Action(&[&OVERSHOCK, &OVERSHOCK_HOLD]),
    ..PIECE
};
static S4: Gear = Gear {
    name: "Electro Rover S4: Earthquaking Rumble",
    stats: &[(MulMv, 20.0, ANY)],
    when: Trigger::Action(&[&ULTIMATE_TACTICS]),
    ..PIECE
};
static S5: Gear = Gear {
    name: "Electro Rover S5: Principle of Change",
    stats: &[(CritDmg, 20.0, ANY)],
    when: Trigger::Held(&APEX_RESONANCE),
    ..PIECE
};
static S6: Gear = Gear {
    name: "Electro Rover S6: Mind's Depths in a Casket",
    stats: &[(MulMv, 20.0, ANY)],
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

static TALENTS: Gear =
    Gear { name: "Electro Rover: Talents", stats: &[(BonusAtk, 11.9999997, ANY), (CritRate, 8.0, ANY)], ..PIECE };
pub static ROVER_ELECTRO_RESONATOR: Resonator = Resonator {
    id: 1309,
    name: "Electro Rover",
    element: ELECTRO,
    weapon: WeaponType::Sword,
    body: Body::MaleM,
    tier: Rarity::FreeS6,
    stats: &[(BaseHp, 10775.0, ANY), (BaseAtk, 437.5, ANY), (BaseDef, 1136.6646, ANY)],
    gear: Gear {
        name: "Electro Rover",
        at_hit: &[Change {
            when: Trigger::Action(&[&THRUM_MIDAIR_AERO1, &THRUM_MIDAIR_AERO2]),
            gives: &[own(&HEALS)],
            ..CHANGE
        }],
        ..PIECE
    },
    talent: &TALENTS,
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 12500.0,
    max_forte: [12000.0, 10000.0, 0.0],
    actions: &[
        &BA1,
        &BA1_SWAP_IN,
        &BA2,
        &BA3,
        &BA4,
        &PARRY_STANCE,
        &RIPOSTE_STRIKE,
        &DC,
        &THUNDERCLAP,
        &REPEL,
        &MA,
        &MA_SWAP_IN,
        &OVERSHOCK,
        &OVERSHOCK_HOLD,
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
        &THRUM_AERO_PLUNGE_STAGE,
        &ULTIMATE_TACTICS,
        &THUNDEROUS_FURY,
        &RUMBLING_THUNDERS,
        &TUNE_BREAK,
    ],
    ..RESONATOR
};

const ROVER_LOADOUT: Loadout = Loadout {
    resonator: &ROVER_ELECTRO_RESONATOR,
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Electro3, Main::ATK1]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Skill, Sub::FlatAtk, Sub::Liberation, Sub::Basic])
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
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
