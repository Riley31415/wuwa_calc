use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};

const WAYBREAKER_ACTION: Action = Action { element: ELECTRO, scaling: Scaling::Atk, ..ACTION };
const ARCFLASH_FULL: f64 = 10000.0;
const DODGE_HOLD: i32 = 12;
const FULL_CHARGE: i32 = 72;
const CHARGED_ROUND_LAST_SHOT: i32 = 81;

static ANNIHILATION: Gear = Gear { name: "Waybreaker: Annihilation Mode", ..BUFF };
static IMPETUS_SURGE: Gear = Gear {
    name: "Waybreaker: Impetus Surge",
    max_stacks: 2,
    lost_on_swap: true,
    duration: Duration::By(|_, stacks| 60 * if stacks > 1 { 15 } else { 10 }),
    lost_with_it: &[&HELIX_COUNT, &HEAVY_BOOM_READY],
    ..BUFF
};
static HELIX_COUNT: Gear = Gear { name: "Waybreaker: Helix Turbine", max_stacks: 4, ..BUFF };
static HEAVY_BOOM_READY: Gear = Gear { name: "Waybreaker: Heavy Boom (ready)", ..BUFF };

const FLOATING_DODGE: Play = play(M7101, "71011102 AM_FloatingMode_Dodge_B");
static DODGED: Action = Action { input_priority: Some(0), plays: &[FLOATING_DODGE], ..GROUND };
static DODGED_PERFECT: Action =
    Action { input_priority: Some(0), plays: &[play(M7101, "71011110 AM_FloatingMode_LimiteDodge_B")], ..PERFECT };

const EXPLORE_BASIC: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..WAYBREAKER_ACTION };
static EBA1: Action = Action {
    label: "Kinetic Fusion 1",
    plays: &[play(M7101, "71013101 AM_ExploreMode_Attack01")],
    input_priority: None,
    ..EXPLORE_BASIC
};
static EBA2: Action = Action {
    label: "Kinetic Fusion 2",
    plays: &[play(M7101, "71013102 AM_ExploreMode_Attack02")],
    after: &[&EBA1],
    ..EXPLORE_BASIC
};
static EBA3: Action = Action {
    label: "Kinetic Fusion 3",
    plays: &[play(M7101, "71013103 AM_ExploreMode_Attack03")],
    after: &[&EBA2],
    ..EXPLORE_BASIC
};
const HELD_FIRE: Play = play(M7101, "71013301 AM_ExploreMode_Attack04_Start");
const HELD_SHOT: Bullet = Bullet {
    mv: Some(654.0),
    gives: &[(Kind::Energy, 24.0), (Kind::Concerto, 48.0), (Kind::Offtune, 960.0)],
    ..BULLET
};
static EHA: Action = Action {
    label: "Kinetic Fusion",
    cast: Cast::Heavy,
    plays: &[HELD_FIRE, play(M7101, "71013303 AM_ExploreMode_Attack04_SuperShoot").later(HELD_FIRE.end_skill)],
    lacks: &[&ANNIHILATION],
    stamina_gains: &[(HELD_FIRE.end_skill, -2800.0)],
    bullets: &[
        Bullet { at: At::Frame(30), commit: Some(29), ..HELD_SHOT },
        Bullet { at: At::Frame(38), commit: Some(37), ..HELD_SHOT },
        Bullet { at: At::Frame(46), commit: Some(45), ..HELD_SHOT },
    ],
    ..WAYBREAKER_ACTION
};
static EDC: Action = Action {
    label: "Kinetic Fusion",
    cast: Cast::DodgeCounter,
    plays: &[play(M7101, "71013501 AM_ExploreMode_Attack03_LimitDodge")],
    ..WAYBREAKER_ACTION
};
static TRACER_FLARE: Action = Action {
    label: "Tracer Flare",
    cast: Cast::Skill,
    plays: TRACER_FLARE_PLAYS,
    lacks: &[&ANNIHILATION],
    ..WAYBREAKER_ACTION
};
const TRACER_FLARE_PLAYS: &[Play] = &[
    play(M7101, "71013401 AM_ExploreMode_Attack05_Fire_Start"),
    play(M7101, "71013401 AM_ExploreMode_Attack05_Fire_Loop"),
    play(M7101, "71013401 AM_ExploreMode_Attack05_Fire_End"),
];
const CHARGED_START: Play = play(M7101, "71013403 AM_ExploreMode_Attack05_Fire_Start");
static CHARGED_ROUND: Action = Action {
    label: "Charged Round",
    cast: Cast::Skill,
    plays: &[
        play(M7101, "71013402 AM_ExploreMode_Attack05_LockOn_Start"),
        CHARGED_START.later(FULL_CHARGE),
        play(M7101, "71013403 AM_ExploreMode_Attack05_Fire_Loop_02 eaf73d7b").later(FULL_CHARGE),
        play(M7101, "71013403 AM_ExploreMode_Attack05_Fire_End").later(FULL_CHARGE + CHARGED_ROUND_LAST_SHOT),
    ],
    input: Some(Input::SkillHold),
    lacks: &[&ANNIHILATION],
    cooldown: CHARGED_START.cooldown,
    ..WAYBREAKER_ACTION
};
static RESONANCE_DEPLOY: Action = Action {
    label: "Resonance Deploy",
    cast: Cast::Basic,
    node: Node::Liberation,
    plays: RESONANCE_DEPLOY_PLAYS,
    input: Some(Input::Liberation),
    gear: Gear { at_cast: &[Change { gives: &[own(&ANNIHILATION)], ..CHANGE }], ..BUFF },
    ..WAYBREAKER_ACTION
};
const RESONANCE_DEPLOY_PLAYS: &[Play] = &[
    play(M7101, "71013201 AM_ExploreMode_Attack06_Start01"),
    play(M7101, "71013201 AM_ExploreMode_Attack06_Loop"),
    play(M7101, "71013201 AM_ExploreMode_Attack06_End"),
];

const RESONANCE_SMITE: Action = Action { cast: Cast::Basic, input_priority: Some(2), ..WAYBREAKER_ACTION };
static BA1: Action = Action {
    label: "Resonance Smite 1",
    plays: &[play(M7101, "71012101 AM_WipeoutMode_Attack01")],
    input_priority: Some(1),
    holds: &[&ANNIHILATION],
    ..RESONANCE_SMITE
};
static DC: Action = Action {
    label: "Resonance Smite",
    cast: Cast::DodgeCounter,
    plays: &[play(M7101, "71012901 AM_WipeoutMode_Attack01_LimitDodge")],
    input_priority: Some(11),
    holds: &[&ANNIHILATION],
    ..WAYBREAKER_ACTION
};
static BA2: Action = Action {
    label: "Resonance Smite 2",
    plays: &[play(M7101, "71012102 AM_WipeoutMode_Attack02")],
    after: &[&BA1, &DC],
    ..RESONANCE_SMITE
};
static BA2_SWAP_IN: Action = on_input(&BA2, Input::SwapIn);
static BA3: Action = Action {
    label: "Resonance Smite 3",
    plays: &[play(M7101, "71012103 AM_WipeoutMode_Attack03")],
    after: &[&BA2],
    ..RESONANCE_SMITE
};
static BA4: Action = Action {
    label: "Resonance Smite 4",
    plays: &[play(M7101, "71012104 AM_WipeoutMode_Attack04")],
    after: &[&BA3],
    bullets: &[Bullet {
        at: At::Hit(2),
        at_hit: &[Change {
            when: Trigger::If(|f| f.stacks_of(&IMPETUS_SURGE) <= 1),
            takes: &[own(&IMPETUS_SURGE)],
            gives: &[own(&IMPETUS_SURGE)],
            ..CHANGE
        }],
        ..BULLET
    }],
    ..RESONANCE_SMITE
};
static BLADE_QUAKE: Action = Action {
    label: "Blade Quake",
    cast: Cast::Skill,
    plays: &[play(M7101, "71012403 AM_WipeoutMode_Attack05")],
    input: Some(Input::SkillHold),
    holds: &[&ANNIHILATION],
    cooldown: Some(60 * 5),
    ..WAYBREAKER_ACTION
};
static KINETIC_RESET: Action = Action {
    label: "Kinetic Reset",
    cast: Cast::Basic,
    kind: Some(SKILL),
    node: Node::Liberation,
    plays: &[play(M7101, "71012701 AM_Switch_ExploreMode")],
    input: Some(Input::Liberation),
    input_priority: Some(1),
    holds: &[&ANNIHILATION],
    gear: Gear { at_cast: &[Change { takes: &[own(&ANNIHILATION)], ..CHANGE }], ..BUFF },
    ..WAYBREAKER_ACTION
};

const HELIX: Play = play(M7101, "71012605 AM_WipeoutMode_Attack07_Loop_01");
const HELIX_ACTION: Action = Action {
    cast: Cast::Heavy,
    node: Node::Forte,
    input: Some(Input::Dodge),
    holds: &[&IMPETUS_SURGE],
    gear: Gear {
        at_cast: &[
            Change { when: Trigger::If(|f| f.stacks_of(&IMPETUS_SURGE) < 2), gives: &[own(&IMPETUS_SURGE)], ..CHANGE },
            Change { gives: &[own(&HELIX_COUNT)], ..CHANGE },
            Change {
                when: Trigger::If(|f| f.stacks_of(&HELIX_COUNT) >= 4),
                gives: &[own(&HEAVY_BOOM_READY)],
                ..CHANGE
            },
        ],
        ..BUFF
    },
    ..WAYBREAKER_ACTION
};
// The press dodges first: Dodge counts as held from 12 frames on, and stays held through the Helix Turbines after it.
static HELIX_START: Action = Action {
    label: "Helix Turbine (Start)",
    plays: &[FLOATING_DODGE.during(0, DODGE_HOLD), HELIX.later(DODGE_HOLD)],
    input_priority: Some(1),
    casts: &[(Kind::Forte1, 250.0)],
    stamina_gains: &[(DODGE_HOLD, -1501.0)],
    ..HELIX_ACTION
};
static HELIX_TURBINE: Action = Action {
    label: "Helix Turbine",
    plays: &[HELIX],
    input_priority: Some(2),
    after: &[&HELIX_START, &HELIX_TURBINE],
    ..HELIX_ACTION
};
static HEAVY_BOOM: Action = Action {
    label: "Heavy Boom",
    cast: Cast::Heavy,
    node: Node::Forte,
    plays: &[play(M7101, "71012603 AM_WipeoutMode_Attack07_SuperAttack")],
    holds: &[&HEAVY_BOOM_READY],
    gear: Gear { at_cast: &[Change { takes: &[own(&IMPETUS_SURGE)], ..CHANGE }], ..BUFF },
    ..WAYBREAKER_ACTION
};
const FULL_ARCFLASH: &[Need] = &[Need::Least(Bar::Forte1, ARCFLASH_FULL)];
static THRESHOLD_EXECUTION: Action = Action {
    label: "Threshold Execution",
    cast: Cast::Skill,
    node: Node::Forte,
    plays: &[play(M7101, "71012404 AM_WipeoutMode_Attack05_SuperAttack")],
    input_priority: Some(1),
    holds: &[&ANNIHILATION],
    needs: FULL_ARCFLASH,
    cooldown: Some(60 * 25),
    ..WAYBREAKER_ACTION
};
static THRESHOLD_FOLLOW_UP: Action = Action {
    input_priority: Some(10),
    after: &[&HEAVY_BOOM],
    needs: FULL_ARCFLASH,
    ..on_input(&THRESHOLD_EXECUTION, Input::Basic)
};

static RESONANCE_OVERRUN: Gear = Gear {
    name: "Waybreaker: Resonance Overrun",
    duration: Duration::Frames(60 * 25),
    lost_on_swap: true,
    stats: &[(Amp, 80.0, ANY)],
    ..BUFF
};
static RESONANCE_BARRAGE: Action = Action {
    label: "Resonance Barrage",
    cast: Cast::Liberation,
    plays: &[play(M7101, "71012801 AM_Burst01")],
    renames: &[(Kind::Forte2, None)],
    input: Some(Input::LiberationHold),
    gear: Gear { at_cast: &[Change { gives: &[own(&RESONANCE_OVERRUN)], ..CHANGE }], ..BUFF },
    ..WAYBREAKER_ACTION
};

static ASSAULT_VENT: Action = Action {
    label: "Assault Vent",
    cast: Cast::Intro,
    plays: &[
        play(M7101, "71011115 AM_ExploreMode_Attack06_Start01_QTE"),
        play(M7101, "71011115 AM_ExploreMode_Attack06_Loop_QTE"),
        play(M7101, "71011115 AM_ExploreMode_Attack06_End_QTE_02"),
    ],
    ..WAYBREAKER_ACTION
};
static ASSAULT_SURGE_BUFF: Gear = Gear {
    name: "Waybreaker: Outro - Assault Surge",
    duration: Duration::Frames(60 * 14),
    lost_on_swap: true,
    stats: &[(Amp, 38.0, ECHO)],
    ..BUFF
};
static ASSAULT_SURGE: Action = Action {
    label: "Assault Surge",
    cast: Cast::Outro,
    end_skill: Some(0),
    gear: Gear { at_cast: &[Change { gives: &[qte(&ASSAULT_SURGE_BUFF)], ..CHANGE }], ..BUFF },
    ..WAYBREAKER_ACTION
};
static FREQUENCY_SHOCK: Action = Action {
    blocks: Blocks { swap: Some(92), ..BLOCKS },
    timestop: Some((0, 92)),
    ..tune_break(
        121,
        75,
        &[
            break_hit(41, 41, 10000.0),
            break_hit(41, 41, 10000.0),
            break_hit(48, 48, 10000.0),
            break_hit(52, 52, 10000.0),
            break_hit(77, 77, 120000.0),
        ],
    )
};

const SUPPORT: Action = Action {
    renames: &[(Kind::Energy, None), (Kind::Concerto, None), (Kind::Offtune, None)],
    casts: &[(Kind::Stamina, 0.0)],
    end_skill: Some(0),
    cooldown: Some(0),
    gear: Gear { stats: &[(DamageReduce, 50.0, ANY)], ..BUFF },
    ..WAYBREAKER_ACTION
};
static SUPPORT_EBA1: Action = Action {
    label: "Fire Support - Kinetic Fusion 1",
    kind: Some(BASIC),
    plays: &[play(M7101, "71013101 AM_ExploreMode_Attack01")],
    ..SUPPORT
};
static SUPPORT_EBA2: Action = Action {
    label: "Fire Support - Kinetic Fusion 2",
    kind: Some(BASIC),
    plays: &[play(M7101, "71013102 AM_ExploreMode_Attack02")],
    ..SUPPORT
};
static SUPPORT_EBA3: Action = Action {
    label: "Fire Support - Kinetic Fusion 3",
    kind: Some(BASIC),
    plays: &[play(M7101, "71013103 AM_ExploreMode_Attack03")],
    ..SUPPORT
};
static SUPPORT_TRACER_FLARE: Action =
    Action { label: "Fire Support - Tracer Flare", kind: Some(SKILL), plays: TRACER_FLARE_PLAYS, ..SUPPORT };
static SUPPORT_RESONANCE_DEPLOY: Action = Action {
    label: "Fire Support - Resonance Deploy",
    kind: Some(BASIC),
    node: Node::Liberation,
    plays: RESONANCE_DEPLOY_PLAYS,
    ..SUPPORT
};
static SUPPORT_BA1: Action = Action {
    label: "Fire Support - Resonance Smite 1",
    kind: Some(BASIC),
    plays: &[play(M7101, "71012101 AM_WipeoutMode_Attack01")],
    ..SUPPORT
};
static SUPPORT_BA2: Action = Action {
    label: "Fire Support - Resonance Smite 2",
    kind: Some(BASIC),
    plays: &[play(M7101, "71012102 AM_WipeoutMode_Attack02").first_hits(4)],
    bullets: &[Bullet {
        at: At::Frame(71),
        commit: Some(51),
        mv: Some(1009.0),
        gives: &[(Kind::Forte1, 131.0)],
        ..BULLET
    }],
    ..SUPPORT
};
static SUPPORT_BA3: Action = Action {
    label: "Fire Support - Resonance Smite 3",
    kind: Some(BASIC),
    plays: &[play(M7101, "71012103 AM_WipeoutMode_Attack03")],
    ..SUPPORT
};
static SUPPORT_BA4: Action = Action {
    label: "Fire Support - Resonance Smite 4",
    kind: Some(BASIC),
    plays: &[play(M7101, "71012104 AM_WipeoutMode_Attack04")],
    ..SUPPORT
};
static SUPPORT_BLADE_QUAKE: Action = Action {
    label: "Fire Support - Blade Quake",
    kind: Some(SKILL),
    plays: &[play(M7101, "71012403 AM_WipeoutMode_Attack05")],
    ..SUPPORT
};
static SUPPORT_HELIX: Action =
    Action { label: "Fire Support - Helix Turbine", kind: Some(HEAVY), node: Node::Forte, plays: &[HELIX], ..SUPPORT };
static SUPPORT_HEAVY_BOOM: Action = Action {
    label: "Fire Support - Heavy Boom",
    kind: Some(HEAVY),
    node: Node::Forte,
    plays: &[play(M7101, "71012603 AM_WipeoutMode_Attack07_SuperAttack")],
    ..SUPPORT
};
static SUPPORT_THRESHOLD: Action = Action {
    label: "Fire Support - Threshold Execution",
    kind: Some(SKILL),
    node: Node::Forte,
    plays: &[play(M7101, "71012404 AM_WipeoutMode_Attack05_SuperAttack")],
    ..SUPPORT
};
// Frames since the last one, and the press.
static SUPPORT_CASTS: [(i32, &Action); 17] = [
    (61, &SUPPORT_BA1),
    (42, &SUPPORT_BA2),
    (92, &SUPPORT_EBA3),
    (206, &SUPPORT_RESONANCE_DEPLOY),
    (102, &SUPPORT_TRACER_FLARE),
    (200, &SUPPORT_BA3),
    (79, &SUPPORT_BA4),
    (226, &SUPPORT_HELIX),
    (72, &SUPPORT_HELIX),
    (72, &SUPPORT_HELIX),
    (72, &SUPPORT_HELIX),
    (40, &SUPPORT_HEAVY_BOOM),
    (67, &SUPPORT_THRESHOLD),
    (89, &SUPPORT_EBA1),
    (31, &SUPPORT_EBA2),
    (222, &SUPPORT_BA1),
    (42, &SUPPORT_BA2),
];

static INTRO_LINK_CD: Gear = Gear { duration: Duration::Frames(60 * 8), ..BUFF };
static COUNTER_LINK_CD: Gear = Gear { duration: Duration::Frames(60 * 3), ..BUFF };
static HARMONIC_RESPONSE: Gear = Gear {
    name: "Waybreaker: Harmonic Response",
    duration: Duration::Frames(60 * 30),
    tick: Some(Tick {
        every: Every::By(|f| {
            let ticks = f.held(f.who, &HARMONIC_RESPONSE).map_or(0, |h| h.ticks);
            SUPPORT_CASTS.get(ticks as usize).map_or(0, |(wait, _)| *wait)
        }),
        fire: Fire::Now(|f| {
            let (_, cast) = SUPPORT_CASTS[f.tick_nth as usize - 1];
            if !std::ptr::eq(cast, &SUPPORT_THRESHOLD) || f.forte(1) >= ARCFLASH_FULL {
                f.queue(cast);
            }
        }),
        ..TICK
    }),
    every_cast: Some(|f| {
        if f.casting(Cast::Intro) && !f.runs(&ASSAULT_VENT) && !f.is_held(&INTRO_LINK_CD) {
            f.queue(&SUPPORT_BA4);
            f.apply(&INTRO_LINK_CD, 1);
        } else if f.casting(Cast::DodgeCounter) && !f.is_held(&COUNTER_LINK_CD) {
            f.queue(&SUPPORT_BLADE_QUAKE);
            f.apply(&COUNTER_LINK_CD, 1);
        }
    }),
    ..BUFF
};
static FIRE_SUPPORT: Gear = Gear {
    name: "Waybreaker: Fire Support",
    duration: Duration::Frames(60 * 30),
    stats: &[(DmgBonus, 30.0, ANY)],
    ..BUFF
};
// Stack 2 stands from its start to 25s past its full 30s; a return cuts it to the 25s of stack 1.
static HARMONIC_CD: Gear =
    Gear { max_stacks: 2, duration: Duration::By(|_, stacks| 60 * if stacks > 1 { 55 } else { 25 }), ..BUFF };
static SUPPORT_MODULE: Gear = Gear {
    name: "Support Module: Fire Support",
    on_cast: Some(|f| {
        if f.press.swap_out {
            if f.is_held(&HARMONIC_CD) {
                return;
            }
            f.apply(&HARMONIC_RESPONSE, 1);
            f.apply_on(f.team(), &FIRE_SUPPORT, 1);
            f.apply(&HARMONIC_CD, 2);
        } else if f.casting(Cast::Intro) || f.runs(&BA2_SWAP_IN) {
            f.apply(&ANNIHILATION, 1);
            if !f.is_held(&HARMONIC_RESPONSE) {
                return;
            }
            f.revoke(&HARMONIC_RESPONSE);
            f.revoke_on(f.team(), &FIRE_SUPPORT);
            f.revoke(&HARMONIC_CD);
            f.apply(&HARMONIC_CD, 1);
        }
    }),
    ..PIECE
};
static OVERCLOCK: Gear = Gear { name: "Resonance Circuit: Overclock Charge (unimplemented)", ..PIECE };

static TALENTS: Gear = Gear {
    name: "Waybreaker: Mechsuit Lv. 20",
    stats: &[
        (FlatHp, 7000.0, ANY),
        (BonusAtk, 130.0, ANY),
        (CritRate, 65.0, ANY),
        (CritDmg, 120.0, ANY),
        (ER, 20.0, ANY),
        (DmgBonus, 120.0, ELECTRO),
    ],
    ..PIECE
};
pub static WAYBREAKER_RESONATOR: Resonator = Resonator {
    id: 7101,
    name: "Waybreaker",
    element: ELECTRO,
    weapon: WeaponType::Sword,
    body: Body::MaleXL,
    tier: Rarity::FreeS0,
    stats: &[(BaseHp, 10775.0, ANY), (BaseAtk, 1024.0, ANY), (BaseDef, 1137.0, ANY)],
    gear: Gear { name: "Waybreaker", ..PIECE },
    talent: &TALENTS,
    inherents: [&SUPPORT_MODULE, &OVERCLOCK],
    max_energy: 12500.0,
    max_forte: [ARCFLASH_FULL, 0.0, 0.0],
    actions: &[
        &EBA1,
        &EBA2,
        &EBA3,
        &EHA,
        &EDC,
        &TRACER_FLARE,
        &CHARGED_ROUND,
        &RESONANCE_DEPLOY,
        &BA1,
        &BA2,
        &BA2_SWAP_IN,
        &BA3,
        &BA4,
        &DC,
        &BLADE_QUAKE,
        &KINETIC_RESET,
        &HELIX_START,
        &HELIX_TURBINE,
        &HEAVY_BOOM,
        &THRESHOLD_EXECUTION,
        &THRESHOLD_FOLLOW_UP,
        &RESONANCE_BARRAGE,
        &ASSAULT_VENT,
        &ASSAULT_SURGE,
        &DODGED,
        &DODGED_PERFECT,
        &FREQUENCY_SHOCK,
    ],
    ..RESONATOR
};

static NO_WEAPON: [Weapon; 1] = [Weapon {
    rank: 1,
    id: 21020164,
    kind: WeaponType::Sword,
    tier: Rarity::FreeS0,
    gear: Gear { name: "No Weapon", ..PIECE },
}];
static NO_ECHO: Mainslot = Mainslot { gear: Gear { name: "No Echo", ..PIECE }, cost: 4, stats: &[], actions: &[] };
static NO_SONATA: Sonata = Sonata { echoes: &[&NO_ECHO], ..SONATA };

pub static WAYBREAKER: Loadout = Loadout {
    id: 71011,
    resonator: &WAYBREAKER_RESONATOR,
    weapons: &[&NO_WEAPON],
    sets: &[five(&NO_ECHO, &NO_SONATA)],
    mainstats: || vec![vec![]],
    rotations: |_| {
        vec![rotation![
            ASSAULT_VENT.no_break(),
            RESONANCE_BARRAGE.every_other(),
            BA1,
            BA2,
            BA3,
            BA4,
            HELIX_START,
            HELIX_TURBINE,
            HELIX_TURBINE,
            HELIX_TURBINE,
            HEAVY_BOOM,
            THRESHOLD_EXECUTION.insta(),
            ASSAULT_SURGE,
        ]]
    },
    ..LOADOUT
};
