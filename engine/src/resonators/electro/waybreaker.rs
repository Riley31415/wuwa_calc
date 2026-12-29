use crate::buffs::B7101;
use crate::engine::prelude::*;
use crate::gear::{Loaded, Weapons, keep, only};
use crate::solve::loadout::{LOADOUT, Loadout, five};

const ARCFLASH_FULL: f64 = 10000.0;
const DODGE_HOLD: i32 = 12;
const FULL_CHARGE: i32 = 72;
const CHARGED_ROUND_LAST_SHOT: i32 = 81;

static ANNIHILATION: Effect =
    Effect { name: "Waybreaker: Annihilation Mode", rows: rows(&[buff(71010048), buff(7101003004)]), ..BUFF };
static IMPETUS_SURGE: Effect = Effect {
    name: "Waybreaker: Impetus Surge",
    rows: rows(&[buff(7101360001), buff(7101360002)]),
    max_stacks: 2,
    lost_on_swap: true,
    duration: Duration::By(|_, stacks| Time::frames(60 * if stacks > 1 { 15 } else { 10 })),
    lost_with_it: &[&HELIX_COUNT, &HEAVY_BOOM_READY],
    ..BUFF
};
static HELIX_COUNT: Effect =
    Effect { name: "Waybreaker: Helix Turbine", rows: rows(&[buff(7101360008)]), max_stacks: 4, ..BUFF };
static HEAVY_BOOM_READY: Effect =
    Effect { name: "Waybreaker: Heavy Boom (ready)", rows: rows(&[buff(7101360003), passive(7101001013)]), ..BUFF };

const FLOATING_DODGE: Play = play(M7101, "71011102 AM_FloatingMode_Dodge_B");
static DODGED: Action = Action { input_priority: 0, plays: &[FLOATING_DODGE], ..GROUND };
static DODGED_PERFECT: Action =
    Action { input_priority: 0, plays: &[play(M7101, "71011110 AM_FloatingMode_LimiteDodge_B")], ..PERFECT };

const EXPLORE_BASIC: Action = Action { input_priority: 1, ..ACTION };
static EBA1: Action = Action {
    name: named("Kinetic Fusion").stage(1),
    plays: &[play(M7101, "71013101 AM_ExploreMode_Attack01")],
    input_priority: 0,
    ..EXPLORE_BASIC
};
static EBA2: Action = Action {
    name: named("Kinetic Fusion").stage(2),
    plays: &[play(M7101, "71013102 AM_ExploreMode_Attack02")],
    after: &[&EBA1],
    ..EXPLORE_BASIC
};
static EBA3: Action = Action {
    name: named("Kinetic Fusion").stage(3),
    plays: &[play(M7101, "71013103 AM_ExploreMode_Attack03")],
    after: &[&EBA2],
    ..EXPLORE_BASIC
};
const HELD_FIRE: Play = play(M7101, "71013301 AM_ExploreMode_Attack04_Start");
const HELD_HIT: Hit = play(M7101, "damage 71013301162").hits[0];
const HELD_SHOT: Bullet = Bullet { mv: Some(HELD_HIT.mv), gives: HELD_HIT.gives, ..BULLET };
static EHA: Action = Action {
    name: named("Kinetic Fusion"),
    element: ELECTRO,
    scaling: Scaling::Atk,
    kind: HEAVY,
    plays: &[HELD_FIRE, play(M7101, "71013303 AM_ExploreMode_Attack04_SuperShoot").later(HELD_FIRE.end_skill)],
    lacks: &[&ANNIHILATION],
    stamina_gains: &[(HELD_FIRE.end_skill, -2800.0)],
    bullets: &[
        Bullet { at: At::Frame(30), commit: Some(29), ..HELD_SHOT },
        Bullet { at: At::Frame(38), commit: Some(37), ..HELD_SHOT },
        Bullet { at: At::Frame(46), commit: Some(45), ..HELD_SHOT },
    ],
    ..ACTION
};
static EDC: Action = Action {
    name: named("Kinetic Fusion"),
    plays: &[play(M7101, "71013501 AM_ExploreMode_Attack03_LimitDodge")],
    ..ACTION
};
static TRACER_FLARE: Action = Action {
    name: named("Tracer Flare"),
    input: Input::Skill,
    plays: TRACER_FLARE_PLAYS,
    lacks: &[&ANNIHILATION],
    ..ACTION
};
const TRACER_FLARE_PLAYS: &[Play] = &[
    play(M7101, "71013401 AM_ExploreMode_Attack05_Fire_Start"),
    play(M7101, "71013401 AM_ExploreMode_Attack05_Fire_Loop"),
    play(M7101, "71013401 AM_ExploreMode_Attack05_Fire_End"),
];
const CHARGED_START: Play = play(M7101, "71013403 AM_ExploreMode_Attack05_Fire_Start");
static CHARGED_ROUND: Action = Action {
    name: named("Charged Round"),
    plays: &[
        play(M7101, "71013402 AM_ExploreMode_Attack05_LockOn_Start"),
        CHARGED_START.later(FULL_CHARGE),
        play(M7101, "71013403 AM_ExploreMode_Attack05_Fire_Loop_02 eaf73d7b").later(FULL_CHARGE),
        play(M7101, "71013403 AM_ExploreMode_Attack05_Fire_End").later(FULL_CHARGE + CHARGED_ROUND_LAST_SHOT),
    ],
    input: Input::SkillHold,
    lacks: &[&ANNIHILATION],
    cooldown: CHARGED_START.cooldown,
    ..ACTION
};
static RESONANCE_DEPLOY: Action = Action {
    name: named("Resonance Deploy"),
    node: Node::Liberation,
    plays: RESONANCE_DEPLOY_PLAYS,
    effect: Effect { at_cast: &[Change { gives: &[own(&ANNIHILATION)], ..CHANGE }], ..BUFF },
    ..ACTION
};
const RESONANCE_DEPLOY_PLAYS: &[Play] = &[
    play(M7101, "71013201 AM_ExploreMode_Attack06_Start01"),
    play(M7101, "71013201 AM_ExploreMode_Attack06_Loop"),
    play(M7101, "71013201 AM_ExploreMode_Attack06_End"),
];

const RESONANCE_SMITE: Action = Action { input_priority: 2, ..ACTION };
static BA1: Action = Action {
    name: named("Resonance Smite").stage(1),
    plays: &[play(M7101, "71012101 AM_WipeoutMode_Attack01")],
    input_priority: 1,
    holds: &[&ANNIHILATION],
    ..RESONANCE_SMITE
};
static DC: Action = Action {
    name: named("Resonance Smite"),
    plays: &[play(M7101, "71012901 AM_WipeoutMode_Attack01_LimitDodge")],
    input_priority: 11,
    holds: &[&ANNIHILATION],
    ..ACTION
};
static BA2: Action = Action {
    name: named("Resonance Smite").stage(2),
    plays: &[play(M7101, "71012102 AM_WipeoutMode_Attack02")],
    after: &[&BA1, &DC],
    ..RESONANCE_SMITE
};
static BA2_SWAP_IN: Action = on_input(&BA2, Input::SwapIn);
static BA3: Action = Action {
    name: named("Resonance Smite").stage(3),
    plays: &[play(M7101, "71012103 AM_WipeoutMode_Attack03")],
    after: &[&BA2],
    ..RESONANCE_SMITE
};
static BA4: Action = Action {
    name: named("Resonance Smite").stage(4),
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
    name: named("Blade Quake"),
    cast: Cast::Skill,
    plays: &[play(M7101, "71012403 AM_WipeoutMode_Attack05")],
    input: Input::SkillHold,
    holds: &[&ANNIHILATION],
    cooldown: Some(Time::frames(60 * 5)),
    ..ACTION
};
static KINETIC_RESET: Action = Action {
    name: named("Kinetic Reset"),
    node: Node::Liberation,
    plays: &[play(M7101, "71012701 AM_Switch_ExploreMode")],
    input_priority: 1,
    holds: &[&ANNIHILATION],
    effect: Effect { at_cast: &[Change { takes: &[own(&ANNIHILATION)], ..CHANGE }], ..BUFF },
    ..ACTION
};

const HELIX: Play = play(M7101, "71012605 AM_WipeoutMode_Attack07_Loop_01");
const HELIX_ACTION: Action = Action {
    node: Node::Forte,
    holds: &[&IMPETUS_SURGE],
    effect: Effect {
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
    ..ACTION
};
// The press dodges first: Dodge counts as held from 12 frames on, and stays held through the Helix Turbines after it.
static HELIX_START: Action = Action {
    name: named("Helix Turbine").note("Start"),
    cast: Cast::Heavy,
    plays: &[FLOATING_DODGE.during(0, DODGE_HOLD), HELIX.later(DODGE_HOLD)],
    input_priority: 1,
    casts: &[(Forte1, 250.0)],
    stamina_gains: &[(DODGE_HOLD, -1501.0)],
    ..HELIX_ACTION
};
static HELIX_TURBINE: Action = Action {
    name: named("Helix Turbine"),
    input: Input::Dodge,
    plays: &[HELIX],
    input_priority: 2,
    after: &[&HELIX_START, &HELIX_TURBINE],
    ..HELIX_ACTION
};
static HEAVY_BOOM: Action = Action {
    name: named("Heavy Boom"),
    input: Input::BasicHold,
    node: Node::Forte,
    plays: &[play(M7101, "71012603 AM_WipeoutMode_Attack07_SuperAttack")],
    holds: &[&HEAVY_BOOM_READY],
    effect: Effect { at_cast: &[Change { takes: &[own(&IMPETUS_SURGE)], ..CHANGE }], ..BUFF },
    ..ACTION
};
const FULL_ARCFLASH: &[Need] = &[Need::Least(Forte1, ARCFLASH_FULL)];
static THRESHOLD_EXECUTION: Action = Action {
    name: named("Threshold Execution"),
    input: Input::Skill,
    node: Node::Forte,
    plays: &[play(M7101, "71012404 AM_WipeoutMode_Attack05_SuperAttack")],
    input_priority: 1,
    holds: &[&ANNIHILATION],
    needs: FULL_ARCFLASH,
    cooldown: Some(Time::frames(60 * 25)),
    ..ACTION
};
static THRESHOLD_FOLLOW_UP: Action = Action {
    input_priority: 10,
    after: &[&HEAVY_BOOM],
    needs: FULL_ARCFLASH,
    ..on_input(&THRESHOLD_EXECUTION, Input::Basic)
};

static RESONANCE_OVERRUN: Effect = Effect {
    name: "Waybreaker: Resonance Overrun",
    rows: rows(&[buff(710130001)]),
    duration: Duration::Frames(60 * 25),
    lost_on_swap: true,
    stats: &[(Amp, 80.0, ANY)],
    ..BUFF
};
static RESONANCE_BARRAGE: Action = Action {
    name: named("Resonance Barrage"),
    plays: &[play(M7101, "71012801 AM_Burst01")],
    renames: &[(Forte2, Kind::None)],
    effect: Effect { at_cast: &[Change { gives: &[own(&RESONANCE_OVERRUN)], ..CHANGE }], ..BUFF },
    ..ACTION
};

static ASSAULT_VENT: Action = Action {
    name: named("Assault Vent"),
    plays: &[
        play(M7101, "71011115 AM_ExploreMode_Attack06_Start01_QTE"),
        play(M7101, "71011115 AM_ExploreMode_Attack06_Loop_QTE"),
        play(M7101, "71011115 AM_ExploreMode_Attack06_End_QTE_02"),
    ],
    ..ACTION
};
static ASSAULT_SURGE_BUFF: Effect = Effect { name: "Waybreaker: Outro - Assault Surge", ..B7101.buff(2002206302) };
static ASSAULT_SURGE: Action = Action {
    name: named("Assault Surge"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    effect: Effect { at_cast: &[Change { gives: &[qte(&ASSAULT_SURGE_BUFF)], ..CHANGE }], ..BUFF },
    ..ACTION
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
    renames: &[(Energy, Kind::None), (Concerto, Kind::None), (Offtune, Kind::None)],
    casts: &[(Stamina, 0.0)],
    end_skill: Some(0),
    cooldown: Some(Time::NONE),
    effect: Effect { stats: &[(DamageReduce, 50.0, ANY)], ..BUFF },
    ..ACTION
};
static SUPPORT_EBA1: Action = Action {
    name: named("Fire Support - Kinetic Fusion").stage(1),
    cast: Cast::None,
    input: Input::None,
    plays: &[play(M7101, "71013101 AM_ExploreMode_Attack01")],
    ..SUPPORT
};
static SUPPORT_EBA2: Action = Action {
    name: named("Fire Support - Kinetic Fusion").stage(2),
    cast: Cast::None,
    input: Input::None,
    plays: &[play(M7101, "71013102 AM_ExploreMode_Attack02")],
    ..SUPPORT
};
static SUPPORT_EBA3: Action = Action {
    name: named("Fire Support - Kinetic Fusion").stage(3),
    cast: Cast::None,
    input: Input::None,
    plays: &[play(M7101, "71013103 AM_ExploreMode_Attack03")],
    ..SUPPORT
};
static SUPPORT_TRACER_FLARE: Action =
    Action { name: named("Fire Support - Tracer Flare"), cast: Cast::None, plays: TRACER_FLARE_PLAYS, ..SUPPORT };
static SUPPORT_RESONANCE_DEPLOY: Action = Action {
    name: named("Fire Support - Resonance Deploy"),
    cast: Cast::None,
    input: Input::None,
    node: Node::Liberation,
    plays: RESONANCE_DEPLOY_PLAYS,
    ..SUPPORT
};
static SUPPORT_BA1: Action = Action {
    name: named("Fire Support - Resonance Smite").stage(1),
    cast: Cast::None,
    input: Input::None,
    plays: &[play(M7101, "71012101 AM_WipeoutMode_Attack01")],
    ..SUPPORT
};
const SMITE2_PLAY: Play = play(M7101, "71012102 AM_WipeoutMode_Attack02");
const SMITE2: &[Hit] = SMITE2_PLAY.hits;
static SUPPORT_BA2: Action = Action {
    name: named("Fire Support - Resonance Smite").stage(2),
    cast: Cast::None,
    input: Input::None,
    plays: &[Play { hits: &[SMITE2[0], SMITE2[1], SMITE2[2], SMITE2[3], SMITE2[5]], ..SMITE2_PLAY }],
    ..SUPPORT
};
static SUPPORT_BA3: Action = Action {
    name: named("Fire Support - Resonance Smite").stage(3),
    cast: Cast::None,
    input: Input::None,
    plays: &[play(M7101, "71012103 AM_WipeoutMode_Attack03")],
    ..SUPPORT
};
static SUPPORT_BA4: Action = Action {
    name: named("Fire Support - Resonance Smite").stage(4),
    cast: Cast::None,
    input: Input::None,
    plays: &[play(M7101, "71012104 AM_WipeoutMode_Attack04")],
    ..SUPPORT
};
static SUPPORT_BLADE_QUAKE: Action = Action {
    name: named("Fire Support - Blade Quake"),
    input: Input::None,
    plays: &[play(M7101, "71012403 AM_WipeoutMode_Attack05")],
    ..SUPPORT
};
static SUPPORT_HELIX: Action = Action {
    name: named("Fire Support - Helix Turbine"),
    cast: Cast::None,
    input: Input::None,
    node: Node::Forte,
    plays: &[HELIX],
    ..SUPPORT
};
static SUPPORT_HEAVY_BOOM: Action = Action {
    name: named("Fire Support - Heavy Boom"),
    cast: Cast::None,
    input: Input::None,
    node: Node::Forte,
    plays: &[play(M7101, "71012603 AM_WipeoutMode_Attack07_SuperAttack")],
    ..SUPPORT
};
static SUPPORT_THRESHOLD: Action = Action {
    name: named("Fire Support - Threshold Execution"),
    cast: Cast::None,
    input: Input::None,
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

static INTRO_LINK_CD: Effect = Effect { rows: rows(&[buff(7101010004)]), duration: Duration::Frames(60 * 8), ..BUFF };
static COUNTER_LINK_CD: Effect = Effect { rows: rows(&[buff(7101010006)]), duration: Duration::Frames(60 * 3), ..BUFF };
static HARMONIC_RESPONSE: Effect = Effect {
    name: "Waybreaker: Harmonic Response",
    rows: rows(&[buff(7101010001), passive(7101004301)]),
    duration: Duration::Frames(60 * 25),
    tick: Some(Tick {
        every: Every::By(|f| {
            let ticks = f.held(f.who, &HARMONIC_RESPONSE).map_or(0, |h| h.ticks);
            SUPPORT_CASTS.get(ticks as usize).map_or(Time::NONE, |(wait, _)| Time::frames(*wait))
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
static FIRE_SUPPORT: Effect = Effect {
    name: "Waybreaker: Fire Support",
    rows: rows(&[buff(710130004)]),
    duration: Duration::Frames(60 * 25),
    stats: &[(DmgBonus, 20.0, ANY)],
    ..BUFF
};
// Stack 2 stands from its start to 25s past its full 25s; a return cuts it to the 25s of stack 1.
static HARMONIC_CD: Effect = Effect {
    rows: rows(&[buff(7101010003)]),
    max_stacks: 2,
    duration: Duration::By(|_, stacks| Time::frames(60 * if stacks > 1 { 50 } else { 25 })),
    ..BUFF
};
static INHERENT_1: Effect = Effect {
    name: "Support Module: Fire Support",
    rows: rows(&[passive(710101000002)]),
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
static INHERENT_2: Effect = Effect { name: "Resonance Circuit: Overclock Charge (unimplemented)", ..PIECE };

pub static WAYBREAKER_RESONATOR: Resonator =
    Resonator { tier: Rarity::FreeS0, max_forte: Some([ARCFLASH_FULL, 0.0, 0.0]), ..resonator!(7101, "Waybreaker") };

static MECHSUIT: Weapon = Weapon {
    rank: 1,
    id: 21020164,
    kind: WeaponType::Sword,
    tier: Rarity::FreeS0,
    effect: Effect {
        name: "Mechsuit Lv. 20",
        stats: &[
            (FlatHp, 7000.0, ANY),
            (BonusAtk, 130.0, ANY),
            (CritRate, 65.0, ANY),
            (CritDmg, 120.0, ANY),
            (ER, 20.0, ANY),
            (DmgBonus, 120.0, ELECTRO),
        ],
        ..PIECE
    },
};
static MECHSUITS: Weapons = Loaded::new(|| only(&MECHSUIT));
static ECHOLESS: Mainslot = Mainslot { effect: Effect { name: "No Echo", ..PIECE }, cost: 4, stats: &[], actions: &[] };
static NO_ECHO: Loaded<Mainslot> = Loaded::new(|| &ECHOLESS);
static NO_SONATA: Loaded<Sonata> = Loaded::new(|| keep(Sonata { echoes: const { &[&ECHOLESS] }, ..SONATA }));

pub static WAYBREAKER: Loadout = Loadout {
    id: 71011,
    resonator: &WAYBREAKER_RESONATOR,
    weapons: &[&MECHSUITS],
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
