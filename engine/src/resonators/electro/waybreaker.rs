use crate::buffs::B7101;
use crate::engine::prelude::*;
use crate::gear::{Loaded, Weapons, keep, only};
use crate::solve::loadout::{LOADOUT, Loadout, five};

const ARCFLASH_FULL: f64 = 10000.0;
const DODGE_HOLD: i32 = 12;
const FULL_CHARGE: i32 = 72;

presses!(
    7101,
    tag(-236482044): never,
    tag(211516544): never,
    tag(696718150): never,
    tag(-1325929750): never,
    tag(2134494786): never,
    tag(1726713505): Need::Least(Forte1, 10000.0),
    tag(868948779): THRESHOLD_SPENT,
    above(400): never,
    skill(71013402): never,
    skill(71012605): never,
);

static EXPLORATION: Effect = Effect { name: "Waybreaker: Exploration Mode", ..B7101.buff(71010047) };
static ANNIHILATION: Effect = Effect {
    name: "Waybreaker: Annihilation Mode",
    rows: rows(&[buff(71010048), buff(7101003004)]),
    ..B7101.buff(71010048)
};
static IMPETUS_SURGE: Effect = Effect {
    name: "Waybreaker: Impetus Surge",
    rows: rows(&[buff(7101360001), buff(7101360002)]),
    max_stacks: 2,
    duration: Duration::By(|_, stacks| {
        if stacks > 1 { const { B7101.time(7101360002) } } else { const { B7101.time(7101360001) } }
    }),
    sleeps: B7101.sleeps(7101360001),
    lost_with_it: &[&HELIX_COUNT, &HEAVY_BOOM_READY],
    ..BUFF
};
static HELIX_COUNT: Effect = Effect { name: "Waybreaker: Helix Turbine", ..B7101.buff(7101360008) };
static HEAVY_BOOM_READY: Effect = Effect {
    name: "Waybreaker: Heavy Boom (ready)",
    rows: rows(&[buff(7101360003), passive(7101001013)]),
    ..B7101.buff(7101360003)
};

const FLOATING_DODGE: Play = play(M7101, "71011102 AM_FloatingMode_Dodge_B");
static DODGED: Action = Action { input_priority: 0, plays: &[FLOATING_DODGE], ..GROUND };
static DODGED_PERFECT: Action =
    Action { input_priority: 0, plays: &[play(M7101, "71011110 AM_FloatingMode_LimiteDodge_B")], ..PERFECT };

const HELD_FIRE: Play = play(M7101, "71013301 AM_ExploreMode_Attack04_Start");
const HELD_HIT: Hit = play(M7101, "damage 71013301162").hits[0];
const HELD_SHOT: Bullet = Bullet { mv: Some(HELD_HIT.mv), gives: HELD_HIT.gives, ..BULLET };
static EHA: Action = Action {
    name: named("Kinetic Fusion"),
    element: ELECTRO,
    scaling: Scaling::Atk,
    kind: HEAVY,
    plays: &[HELD_FIRE, play(M7101, "71013303 AM_ExploreMode_Attack04_SuperShoot").later(HELD_FIRE.end_skill)],
    stamina_gains: &[(HELD_FIRE.end_skill, -2800.0)],
    bullets: &[
        Bullet { at: At::Frame(30), commit: Some(29), ..HELD_SHOT },
        Bullet { at: At::Frame(38), commit: Some(37), ..HELD_SHOT },
        Bullet { at: At::Frame(46), commit: Some(45), ..HELD_SHOT },
    ],
    ..presses::ROUND
};
static TRACER_FLARE: Action = Action {
    name: named("Tracer Flare"),
    input: Input::Skill,
    plays: TRACER_FLARE_PLAYS,
    holds: &[&EXPLORATION],
    ..ACTION
};
const TRACER_FLARE_PLAYS: &[Play] = &[
    play(M7101, "71013401 AM_ExploreMode_Attack05_Fire_Start"),
    play(M7101, "71013401 AM_ExploreMode_Attack05_Fire_Loop"),
    play(M7101, "71013401 AM_ExploreMode_Attack05_Fire_End"),
];
const CHARGED_START: Play = play(M7101, "71013403 AM_ExploreMode_Attack05_Fire_Start");
const CHARGED_VOLLEY: Play = play(M7101, "71013403 AM_ExploreMode_Attack05_Fire_Loop_02 7101000019>=3");
// One missile's wait behind the last of them.
const VOLLEY_ENDS: i32 = {
    let shots = CHARGED_VOLLEY.hits;
    2 * shots[shots.len() - 1].commit - shots[shots.len() - 2].commit
};
static CHARGED_ROUND: Action = Action {
    name: named("Charged Round"),
    plays: &[
        play(M7101, "71013402 AM_ExploreMode_Attack05_LockOn_Start"),
        CHARGED_START.later(FULL_CHARGE),
        CHARGED_VOLLEY.later(FULL_CHARGE),
        play(M7101, "71013403 AM_ExploreMode_Attack05_Fire_End").later(FULL_CHARGE + VOLLEY_ENDS),
    ],
    input: Input::SkillHold,
    holds: &[&EXPLORATION],
    cooldown: CHARGED_START.cooldown,
    ..ACTION
};
static RESONANCE_DEPLOY: Action = Action {
    name: named("Resonance Deploy"),
    plays: RESONANCE_DEPLOY_PLAYS,
    effect: Effect { at_cast: &[Change { gives: &[own(&ANNIHILATION)], ..CHANGE }], ..BUFF },
    ..presses::RESONANCE_OVERRUN
};
const RESONANCE_DEPLOY_PLAYS: &[Play] = &[
    play(M7101, "71013201 AM_ExploreMode_Attack06_Start01"),
    play(M7101, "71013201 AM_ExploreMode_Attack06_Loop"),
    play(M7101, "71013201 AM_ExploreMode_Attack06_End"),
];

static DC: Action = Action { input_priority: 11, ..presses::DC };
static SMITE2: Action = Action { name: named("Resonance Smite").stage(2), ..presses::ALTERED_OVERDRIVE2 };
static SMITE2_SWAP_IN: Action = Action {
    name: named("Resonance Smite").stage(2),
    cast: Cast::Basic,
    input: Input::SwapIn,
    plays: &[play(M7101, "71011116 AM_WipeoutMode_Attack02")],
    form_of: Some(&SMITE2),
    ..ACTION
};
static SMITE4: Action = Action {
    name: named("Resonance Smite").stage(4),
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
    ..presses::ALTERED_OVERDRIVE4
};
static BLADE_QUAKE: Action = Action { name: named("Blade Quake"), cast: Cast::Skill, ..presses::BLADE_QUAKE };
static KINETIC_RESET: Action = Action {
    name: named("Kinetic Reset"),
    effect: Effect { at_cast: &[Change { takes: &[own(&ANNIHILATION)], ..CHANGE }], ..BUFF },
    ..presses::PREDATOR_MISSILE
};

const HELIX: Play = play(M7101, "71012605 AM_WipeoutMode_Attack07_Loop_03");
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
    input: Input::Dodge,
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
    effect: Effect { at_cast: &[Change { takes: &[own(&IMPETUS_SURGE)], ..CHANGE }], ..BUFF },
    ..presses::HEAVY_BOOM
};
static THRESHOLD_SPENT: Effect = Effect {
    name: "Waybreaker: Threshold Execution Cooldown",
    rows: rows(&[buff(7101360007)]),
    duration: B7101.lasts(7101360007),
    ..BUFF
};
static THRESHOLD_EXECUTION: Action = Action {
    name: named("Threshold Execution"),
    lacks: &[&THRESHOLD_SPENT],
    effect: Effect { at_cast: &[Change { gives: &[own(&THRESHOLD_SPENT)], ..CHANGE }], ..BUFF },
    ..presses::THRESHOLD_EXECUTION
};

static RESONANCE_OVERRUN: Effect = Effect { name: "Waybreaker: Resonance Overrun", ..B7101.buff(710130001) };
static RESONANCE_BARRAGE: Action = Action {
    name: named("Resonance Barrage"),
    renames: &[(Forte2, Kind::None)],
    effect: Effect { at_cast: &[Change { gives: &[own(&RESONANCE_OVERRUN)], ..CHANGE }], ..BUFF },
    ..presses::RESONANCE_OVERRUN_LIBERATION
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
const SHOCK: Play = play(M7101, "71011117 AM_Mecha_Execute01");
static FREQUENCY_SHOCK: Action = Action {
    blocks: Blocks {
        swap: Some(SHOCK.swap),
        dodge: Some(SHOCK.dodge),
        jump: Some(SHOCK.jump),
        echo: Some(SHOCK.echo),
        ..BLOCKS
    },
    timestop: SHOCK.timestop,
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
    plays: BA1_71013101.plays,
    ..SUPPORT
};
static SUPPORT_EBA2: Action = Action {
    name: named("Fire Support - Kinetic Fusion").stage(2),
    cast: Cast::None,
    input: Input::None,
    plays: BA2.plays,
    ..SUPPORT
};
static SUPPORT_EBA3: Action = Action {
    name: named("Fire Support - Kinetic Fusion").stage(3),
    cast: Cast::None,
    input: Input::None,
    plays: BA3_71013103.plays,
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
    plays: BA1.plays,
    ..SUPPORT
};
const SMITE2_PLAY: Play = play(M7101, "71012102 AM_WipeoutMode_Attack02");
const SMITE2_HITS: &[Hit] = SMITE2_PLAY.hits;
static SUPPORT_BA2: Action = Action {
    name: named("Fire Support - Resonance Smite").stage(2),
    cast: Cast::None,
    input: Input::None,
    plays: &[Play {
        hits: &[SMITE2_HITS[0], SMITE2_HITS[1], SMITE2_HITS[2], SMITE2_HITS[3], SMITE2_HITS[5]],
        ..SMITE2_PLAY
    }],
    ..SUPPORT
};
static SUPPORT_BA3: Action = Action {
    name: named("Fire Support - Resonance Smite").stage(3),
    cast: Cast::None,
    input: Input::None,
    plays: BA3.plays,
    ..SUPPORT
};
static SUPPORT_BA4: Action = Action {
    name: named("Fire Support - Resonance Smite").stage(4),
    cast: Cast::None,
    input: Input::None,
    plays: SMITE4.plays,
    ..SUPPORT
};
static SUPPORT_BLADE_QUAKE: Action =
    Action { name: named("Fire Support - Blade Quake"), input: Input::None, plays: BLADE_QUAKE.plays, ..SUPPORT };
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
    plays: HEAVY_BOOM.plays,
    ..SUPPORT
};
static SUPPORT_THRESHOLD: Action = Action {
    name: named("Fire Support - Threshold Execution"),
    cast: Cast::None,
    input: Input::None,
    node: Node::Forte,
    plays: THRESHOLD_EXECUTION.plays,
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

static INTRO_LINK_CD: Effect = B7101.buff(7101010004);
static COUNTER_LINK_CD: Effect = B7101.buff(7101010006);
static HARMONIC_RESPONSE: Effect = Effect {
    name: "Waybreaker: Harmonic Response",
    rows: rows(&[buff(7101010001), passive(7101004301)]),
    duration: B7101.lasts(7101010001),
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
    duration: B7101.lasts(7101010001),
    stats: &[B7101.line(710130004)],
    ..BUFF
};
// Stack 2 stands from its start to 25s past its full 25s; a return cuts it to the 25s of stack 1.
static HARMONIC_CD: Effect = Effect {
    rows: rows(&[buff(7101010003)]),
    max_stacks: 2,
    duration: Duration::By(|_, stacks| {
        let once = const { B7101.time(7101010003) };
        if stacks > 1 { once.plus(once) } else { once }
    }),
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
        } else if f.casting(Cast::Intro) || f.runs(&SMITE2_SWAP_IN) {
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

pub static WAYBREAKER_RESONATOR: Resonator = Resonator {
    tier: Rarity::FreeS0,
    max_forte: Some([ARCFLASH_FULL, 0.0, 0.0]),
    effect: Effect { name: "Waybreaker", at_start: &[Change { gives: &[own(&EXPLORATION)], ..CHANGE }], ..PIECE },
    ..resonator!(7101, "Waybreaker")
};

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
            BA1_BASIC,
            SMITE2,
            BA3,
            SMITE4,
            HELIX_START,
            HELIX_TURBINE,
            HELIX_TURBINE,
            HELIX_TURBINE,
            HEAVY_BOOM,
            THRESHOLD_EXECUTION_SKILL.insta().wait_for(gone(&THRESHOLD_SPENT)),
            ASSAULT_SURGE,
        ]]
    },
    ..LOADOUT
};
