use crate::echoes::echo::INSTA_SUMMON;
use crate::echoes::jinzhou::{CELESTIAL_LIGHT, LINGERING_TUNES, MOONLIT_CLOUDS};
use crate::echoes::lahairoi::{ADAM_SMASHER_MAINSLOT, NEONLIGHT_LEAP, REEL, SHATTERED_DREAMS};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, mixed};
use crate::weapons::battlepass::SOLAR_FLAME;
use crate::weapons::pistol::SPECTRAL_TRIGGER;
use crate::weapons::standard::{PHASIC_HOMOGENIZER, STATIC_MIST};

const FULL_BAR: f64 = 10000.0;
const LUCY_ACTION: Action =
    Action { element: SPECTRO, scaling: Scaling::Atk, renames: &[(Kind::Forte2, None)], ..ACTION };
const LOCKED_THREAD: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..LUCY_ACTION };
const IN_COMPACTION: Action = Action {
    renames: &[(Kind::Forte1, Some(Kind::Forte2)), (Kind::Forte2, None)],
    holds: &[&ALGORITHM_COMPACTION],
    ..LUCY_ACTION
};
const THREAD_SHREDDING: Action =
    Action { cast: Cast::Basic, kind: Some(HEAVY), input_priority: Some(1), ..IN_COMPACTION };
const GROUNDED: Option<Position> = Some(Position::Grounded);
const MIDAIR: Option<Position> = Some(Position::Midair);
const HACKS: Bullet = Bullet { on_hit: Some(|f| lay_shifting(f, &HACK_SHIFTING)), ..BULLET };

static ALGORITHM_COMPACTION: Gear = Gear {
    name: "Lucy: Algorithm Compaction",
    duration: Duration::Frames(60 * 8),
    stats: &[(DmgBonus, 65.0, SPECTRO)],
    lost_after: Some(Trigger::Action(&[&CRIPPLE_MOVEMENT])),
    lost_with_it: &[&OLD_NET_READY],
    ..BUFF
};
static PULSE_READY: Gear = Gear { name: "Lucy: Pulse Interference Ready", ..BUFF };
static MULTI_THREADING_READY: Gear = Gear { name: "Lucy: Multi-threading Ready", ..BUFF };
static OLD_NET_READY: Gear = Gear { name: "Lucy: Old Net Deep Dive Ready", ..BUFF };
static SQL: Gear = Gear {
    name: "Lucy: SQL",
    lost_after: Some(Trigger::Action(&[&MULTI_THREADING_SQL, &MULTI_THREADING_SQL_S2])),
    ..BUFF
};

static BA1: Action = Action {
    label: "Locked Thread 1",
    plays: &[
        play(M1511, "1511001 AM_Attack01_Start").during(0, 12),
        play(M1511, "1511001 AM_Attack01_End").alone().later(12),
    ],
    cast_position: GROUNDED,
    lacks: &[&ALGORITHM_COMPACTION],
    input_priority: None,
    ..LOCKED_THREAD
};
static BA1_SWAP_IN: Action =
    Action { cast_position: GROUNDED, lacks: &[&ALGORITHM_COMPACTION], ..on_input(&BA1, Input::SwapIn) };
static BA2: Action = Action {
    label: "Locked Thread 2",
    plays: &[play(M1511, "1511002 AM_Attack02")],
    after: &[&BA1, &MA, &PAYLOAD, &PULSE_INTERFERENCE, &OUTDATED_HALLUCINATION_INTRO],
    ..LOCKED_THREAD
};
static BA3: Action = Action {
    label: "Locked Thread 3",
    plays: &[play(M1511, "1511003 AM_Attack03")],
    after: &[&BA2, &HA1],
    ..LOCKED_THREAD
};
static BA4: Action = Action {
    label: "Locked Thread 4",
    plays: &[play(M1511, "1511004 AM_Attack04")],
    after: &[&BA3, &DC],
    ..LOCKED_THREAD
};
static MA: Action = Action {
    label: "Locked Thread Plunge",
    plays: &[play(M1511, "1511005 AM_AirAttack_End midair")],
    cast_position: MIDAIR,
    end_position: GROUNDED,
    lacks: &[&ALGORITHM_COMPACTION],
    input_priority: None,
    ..LOCKED_THREAD
};
static MA_SWAP_IN: Action =
    Action { cast_position: MIDAIR, lacks: &[&ALGORITHM_COMPACTION], ..on_input(&MA, Input::SwapIn) };
static DC: Action = Action {
    label: "Locked Thread",
    cast: Cast::DodgeCounter,
    plays: &[play(M1511, "1511003 AM_Attack03 极限闪避反击")],
    ..LUCY_ACTION
};
static HA1: Action = Action {
    label: "Locked Thread 1",
    cast: Cast::Heavy,
    plays: &[play(M1511, "1511011 AM_H_Attack01")],
    ..LUCY_ACTION
};
static HA2: Action = Action {
    label: "Locked Thread 2",
    cast: Cast::Heavy,
    plays: &[play(M1511, "1511012 AM_H_Attack02")],
    input_priority: Some(1),
    after: &[&HA1, &BA3, &DC, &PAYLOAD],
    ..LUCY_ACTION
};

static EBA1: Action = Action {
    label: "Thread Shredding 1",
    plays: &[play(M1511, "1511301 AM_Sp_Attack01")],
    cast_position: GROUNDED,
    input_priority: None,
    ..THREAD_SHREDDING
};
static EBA1_SWAP_IN: Action =
    Action { cast_position: GROUNDED, holds: &[&ALGORITHM_COMPACTION], ..on_input(&EBA1, Input::SwapIn) };
static EBA2: Action = Action {
    label: "Thread Shredding 2",
    plays: &[play(M1511, "1511302 AM_Sp_Attack02")],
    input_priority: Some(10),
    after: &[
        &EBA1,
        &SINGLE_THREADING,
        &MULTI_THREADING,
        &MULTI_THREADING_SQL,
        &MULTI_THREADING_SQL_S2,
        &DEADLOCK,
        &EMA,
        &OUTDATED_HALLUCINATION_INTRO,
        &DUAL_THREADING,
    ],
    ..THREAD_SHREDDING
};
static EBA3: Action = Action {
    label: "Thread Shredding 3",
    plays: &[play(M1511, "1511303 AM_Sp_Attack03")],
    after: &[&EBA2, &EDC],
    ..THREAD_SHREDDING
};
static EBA4: Action = Action {
    label: "Thread Shredding 4",
    plays: &[play(M1511, "1511304 AM_Sp_Attack04")],
    after: &[&EBA3],
    ..THREAD_SHREDDING
};
static EMA: Action = Action {
    label: "Algorithm Compaction Plunge",
    cast: Cast::Basic,
    plays: &[play(M1511, "1511316 AM_Sp_AirAttack_End midair")],
    cast_position: MIDAIR,
    end_position: GROUNDED,
    ..IN_COMPACTION
};
static EMA_SWAP_IN: Action =
    Action { cast_position: MIDAIR, holds: &[&ALGORITHM_COMPACTION], ..on_input(&EMA, Input::SwapIn) };
static EDC: Action = Action {
    label: "Algorithm Compaction",
    cast: Cast::DodgeCounter,
    plays: &[play(M1511, "1511302 AM_Sp_Attack02 极限闪避反击")],
    ..IN_COMPACTION
};
static SINGLE_THREADING: Action = Action {
    label: "Single Threading",
    cast: Cast::Heavy,
    plays: &[play(M1511, "1511315 AM_Sp_H_Attack01")],
    input_priority: Some(1),
    ..IN_COMPACTION
};
static DUAL_THREADING: Action = Action {
    label: "Dual Threading",
    cast: Cast::Heavy,
    plays: &[play(M1511, "1511305 AM_Sp_H_Attack01_Ult")],
    input_priority: Some(2),
    needs: &[Need::Least(Bar::Forte2, FULL_BAR)],
    gear: Gear { at_cast: &[Change { gives: &[own(&MULTI_THREADING_READY)], ..CHANGE }], ..BUFF },
    ..IN_COMPACTION
};
const MULTI_THREADING_DEF: Action = Action {
    label: "Multi-threading",
    cast: Cast::Heavy,
    plays: &[play(M1511, "1511306 AM_Sp_H_Attack02_End_2")],
    input_priority: Some(3),
    after: &[&DUAL_THREADING],
    holds: &[&MULTI_THREADING_READY],
    bullets: &[
        Bullet { at: At::Hit(1), ..HACKS },
        Bullet { at: At::Hit(2), ..HACKS },
        Bullet { at: At::Hit(3), ..HACKS },
        Bullet { at: At::Hit(4), ..HACKS },
    ],
    gear: Gear {
        at_cast: &[
            Change { takes: &[own(&MULTI_THREADING_READY)], ..CHANGE },
            Change { when: Trigger::Held(&ALGORITHM_COMPACTION), gives: &[own(&OLD_NET_READY)], ..CHANGE },
        ],
        ..BUFF
    },
    ..LUCY_ACTION
};
static MULTI_THREADING: Action = MULTI_THREADING_DEF;
const WITH_SQL: Action = Action {
    plays: &[play(M1511, "1511306 AM_Sp_H_Attack02_End_2").first_hits(0)],
    casts: &[(Kind::Stamina, -2000.0)],
    input_priority: Some(4),
    ..MULTI_THREADING_DEF
};
const fn sql_hits(mv: f64) -> [Bullet; 4] {
    let hit = Bullet { mv: Some(mv), gives: &[(Kind::Energy, 250.0), (Kind::Offtune, 16920.0)], ..HACKS };
    [
        Bullet { at: At::Frame(38), ..hit },
        Bullet { at: At::Frame(43), ..hit },
        Bullet { at: At::Frame(49), ..hit },
        Bullet { at: At::Frame(55), ..hit },
    ]
}
static MULTI_THREADING_SQL: Action = Action {
    label: "Multi-threading (SQL)",
    holds: &[&MULTI_THREADING_READY, &SQL],
    lacks: &[&S2],
    bullets: &sql_hits(22068.0),
    ..WITH_SQL
};
static MULTI_THREADING_SQL_S2: Action = Action {
    label: "Multi-threading (SQL S2)",
    holds: &[&MULTI_THREADING_READY, &SQL, &S2],
    bullets: &sql_hits(39365.0),
    ..WITH_SQL
};
static MULTI_THREADING_RESOLVER: Action = Action {
    label: "Multi-threading Resolver",
    resolve: Some(|f, _| {
        Some(match (f.is_held(&SQL), f.is_held(&S2)) {
            (false, _) => &MULTI_THREADING,
            (true, false) => &MULTI_THREADING_SQL,
            (true, true) => &MULTI_THREADING_SQL_S2,
        })
    }),
    ..ACTION
};

static PAYLOAD: Action = Action {
    label: "Payload",
    cast: Cast::Skill,
    plays: &[play(M1511, "1511100 AM_Skill01"), play(M1511, "1511100 AM_Skill01_Ex")],
    bullets: &[
        Bullet { at: At::Hit(1), ..HACKS },
        Bullet { at: At::Hit(2), ..HACKS },
        Bullet {
            at: At::Frame(26),
            element: Some(ANY),
            kind: Some(ANY),
            at_hit: &[Change { gives: &[own(&PULSE_READY)], ..CHANGE }],
            ..BULLET
        },
    ],
    ..LUCY_ACTION
};
static OVERRIDE_COOLDOWN: Cooldown = Cooldown { frames: 60 * 25, ..COOLDOWN };
// The Liberation's cooldown is waited out before Deadlock, not inside the Algorithm Compaction it starts.
static OLD_NET_HOLD: Gear = Gear { name: "Lucy: Old Net Deep Dive (hold)", max_stacks: 60 * 25, ..BUFF };
const PULSE_INTERFERENCE_TO_OLD_NET: i32 = 429;
const PULSE_INTERFERENCE_TAIL: i32 = 8;
static OLD_NET_WAIT: Action = Action {
    label: "Old Net Deep Dive Hold",
    waits: Some(|f| Wait::real(f.stacks_of(&OLD_NET_HOLD), Reason::Named("Old Net Deep Dive"))),
    ..ACTION
};
static OLD_NET_WAIT_RESOLVER: Action = Action {
    label: "Old Net Deep Dive Hold Resolver",
    resolve: Some(|f, _| f.is_held(&OLD_NET_HOLD).then_some(&OLD_NET_WAIT)),
    ..ACTION
};
static PULSE_INTERFERENCE: Action = Action {
    label: "Pulse Interference",
    cast: Cast::Skill,
    plays: &[play(M1511, "1511101 AM_Skill02"), play(M1511, "1511101 AM_Skill03_End")],
    casts: &[(Kind::Forte1, 0.0)],
    holds: &[&PULSE_READY],
    gear: Gear {
        on_cast: Some(|f| {
            f.revoke(&OLD_NET_HOLD);
            let spent = f.spent(f.who, OVERRIDE.press(), f.clock.game).filter(|cd| cd.charges == 0);
            let left = spent.map_or(0, |cd| cd.next - f.clock.game - PULSE_INTERFERENCE_TO_OLD_NET);
            if left > 0 {
                f.apply(&OLD_NET_HOLD, left + PULSE_INTERFERENCE_TAIL);
            }
        }),
        at_cast: &[Change { takes: &[own(&PULSE_READY)], gives: &[own(&DIGITAL_HANDSHAKE)], ..CHANGE }],
        ..BUFF
    },
    ..LUCY_ACTION
};
static DEADLOCK: Action = Action {
    label: "Deadlock",
    cast: Cast::Skill,
    kind: Some(HEAVY),
    plays: &[play(M1511, "1511200 AM_Skill05")],
    input_priority: Some(1),
    needs: &[Need::Least(Bar::Forte1, FULL_BAR)],
    bullets: &[Bullet { at: At::Hit(1), ..HACKS }, Bullet { at: At::Hit(2), ..HACKS }],
    gear: Gear {
        at_cast: &[Change {
            when: Trigger::Not(&Trigger::Held(&ALGORITHM_COMPACTION)),
            gives: &[own(&ALGORITHM_COMPACTION), own(&SQL)],
            ..CHANGE
        }],
        ..BUFF
    },
    ..LUCY_ACTION
};

const OVERRIDE_DEF: Action = Action {
    cast: Cast::Liberation,
    kind: Some(HEAVY),
    empties: [true, false, false],
    shared_cooldown: Some(&OVERRIDE_COOLDOWN),
    gear: Gear {
        on_cast: Some(|f| f.reset_cooldown(&DEADLOCK, i32::MAX / 2)),
        at_cast: &[Change { takes: &[own(&OLD_NET_READY)], ..CHANGE }],
        at_hit: &[Change {
            gives: &[enemy(&CYBERWARE_MALFUNCTION), enemy(&BREACH_PROTOCOL)],
            plays: &[&PING, &SYNAPSE_BURNOUT, &CRIPPLE_MOVEMENT],
            ..CHANGE
        }],
        ..BUFF
    },
    ..LUCY_ACTION
};
static OVERRIDE: Action = Action {
    label: "Netrunner: Override",
    plays: &[play(M1511, "1511400 AM_Burst01"), play(M1511, "1511400 AM_Burst01_Ex")],
    ..OVERRIDE_DEF
};
static OLD_NET_OVERRIDE: Action = Action {
    label: "Old Net Deep Dive: Override",
    plays: &[play(M1511, "1511400 AM_Burst01"), play(M1511, "1511400 AM_Burst01_Ex 54ed058a")],
    input_priority: Some(1),
    holds: &[&OLD_NET_READY],
    ..OVERRIDE_DEF
};
const SPOOFING_PROGRAM: Action = Action {
    end_skill: Some(0),
    node: Node::Liberation,
    kind: Some(HEAVY),
    bullets: &[Bullet { mv: Some(7953.0), ..BULLET }],
    ..LUCY_ACTION
};
static PING: Action = Action { label: "Liberation - Spoofing Program: Ping", ..SPOOFING_PROGRAM };
static SYNAPSE_BURNOUT: Action = Action { label: "Liberation - Spoofing Program: Synapse Burnout", ..SPOOFING_PROGRAM };
static CRIPPLE_MOVEMENT: Action = Action {
    label: "Liberation - Spoofing Program: Cripple Movement",
    kind: Some(HACK),
    scaling: Scaling::Tune,
    bullets: &[Bullet { mv: Some(91183.0), ..BULLET }],
    ..SPOOFING_PROGRAM
};
static CYBERWARE_MALFUNCTION: Gear = Gear {
    name: "Spoofing Program: Cyberware Malfunction",
    duration: Duration::Frames(60 * 30),
    stats: &[(DamageReduce, -5.0, ANY)],
    ..BUFF
};
static BREACH_PROTOCOL: Gear = Gear {
    name: "Spoofing Program: Breach Protocol",
    duration: Duration::Frames(60 * 30),
    stats: &[(DefReduce, 5.0, ANY)],
    ..BUFF
};

static OUTDATED_HALLUCINATION_INTRO: Action = Action {
    label: "Outdated Hallucination",
    cast: Cast::Intro,
    plays: &[play(M1511, "1511800 AM_SkillQte")],
    gear: Gear { at_cast: &[Change { gives: &[own(&OUTDATED_HALLUCINATION)], ..CHANGE }], ..BUFF },
    ..LUCY_ACTION
};
static OUTDATED_HALLUCINATION: Gear = Gear {
    name: "Lucy: Outdated Hallucination",
    at_cast: &[Change {
        when: Trigger::Action(&[&PULSE_INTERFERENCE]),
        takes: &[own(&OUTDATED_HALLUCINATION)],
        gains: Some(Gain { forte: [2000.0, 0.0, 0.0], ..GAIN }),
        ..CHANGE
    }],
    ..BUFF
};
static DIGITAL_HANDSHAKE: Gear = Gear {
    name: "Lucy: Digital Handshake",
    tick: Some(Tick {
        every: Every::By(|f| if f.is_active() && !f.is_held(&ALGORITHM_COMPACTION) { 60 } else { 0 }),
        fire: Fire::Now(|f| {
            f.set_forte(1, f.forte(1) + 60.0);
            shake_hands(f);
        }),
        ..TICK
    }),
    lost_on: Some(Trigger::Cast(&[Cast::Liberation])),
    on_dealt: Some(shake_hands),
    ..BUFF
};
fn shake_hands(f: &mut Fight) {
    if f.forte(1) >= FULL_BAR {
        f.revoke(&DIGITAL_HANDSHAKE);
    }
}

static COUNTERMEASURE_PROGRAM: Action = Action {
    label: "Countermeasure Program",
    cast: Cast::Outro,
    end_skill: Some(0),
    gear: Gear {
        at_cast: &[Change { gives: &[qte(&COUNTERMEASURE_HANDOFF), team(&COUNTERMEASURE_MARKER)], ..CHANGE }],
        ..BUFF
    },
    ..LUCY_ACTION
};
static COUNTERMEASURE_HANDOFF: Gear = Gear {
    name: "Lucy: Outro",
    duration: Duration::Frames(60 * 14),
    lost_on_swap: true,
    stats: &[(Amp, 25.0, BASIC)],
    ..BUFF
};
static COUNTERMEASURE_MARKER: Gear = Gear {
    name: "Lucy: Countermeasure Program (team)",
    duration: Duration::Frames(60 * 25),
    at_hit: &[Change {
        when: Trigger::All(&[Trigger::Applied(&[&HACK_SHIFTING]), Trigger::Not(&Trigger::Held(&LUCY_RESONATOR.gear))]),
        takes: &[team(&COUNTERMEASURE_MARKER)],
        gives: &[own(&COUNTERMEASURE_AMP)],
        ..CHANGE
    }],
    ..BUFF
};
static COUNTERMEASURE_AMP: Gear =
    Gear { name: "Lucy: Countermeasure Program", lost_on_swap: true, stats: &[(Amp, 20.0, ANY)], ..BUFF };

const CRASH: Bullet = Bullet { mv: Some(6839.0), ..BULLET };
static DATA_CRASH: Action = Action {
    label: "Data Crash",
    cast: Cast::HackResponse,
    kind: Some(HACK),
    node: Node::Forte,
    scaling: Scaling::Tune,
    end_skill: Some(0),
    bullets: &[Bullet { mv: Some(109419.0), ..BULLET }, CRASH, CRASH, CRASH, CRASH],
    ..LUCY_ACTION
};

static S1: Gear = Gear {
    name: "Lucy S1: The Moon, a Ticket, and a Dream",
    grants: &[Change { when: Trigger::Action(&[&OUTDATED_HALLUCINATION_INTRO]), gives: &[own(&S1_ATK)], ..CHANGE }],
    ..PIECE
};
static S1_ATK: Gear = Gear {
    name: "Lucy S1: The Moon, a Ticket, and a Dream",
    duration: Duration::Frames(60 * 14),
    stats: &[(BonusAtk, 20.0, ANY)],
    ..BUFF
};
static S2: Gear = Gear {
    name: "Lucy S2: The Blackwall, the Past, the Escape",
    at_cast: &[Change { when: Trigger::Action(&[&PULSE_INTERFERENCE]), plays: &[&S2_PULSE], ..CHANGE }],
    ..PIECE
};
static S2_PULSE: Action = Action {
    label: "Skill - Pulse Interference (S2 Additional)",
    node: Node::Skill,
    kind: Some(HEAVY),
    bullets: &[Bullet { mv: Some(45000.0), ..BULLET }],
    gear: Gear {
        at_end: &[Change { gives: &[enemy(&CYBERWARE_MALFUNCTION), enemy(&BREACH_PROTOCOL)], ..CHANGE }],
        ..BUFF
    },
    ..LUCY_ACTION
};
static S3: Gear = Gear {
    name: "Lucy S3: Cyberpunk",
    pays: &[
        Pay {
            when: Trigger::Action(&[&OVERRIDE, &OLD_NET_OVERRIDE]),
            stats: &[(MulMv, 50.0, ANY), (CritDmg, 100.0, ANY)],
            ..PAY
        },
        Pay { when: Trigger::Action(&[&CRIPPLE_MOVEMENT, &DATA_CRASH]), stats: &[(MulMv, 65.0, ANY)], ..PAY },
    ],
    ..PIECE
};
static S4: Gear = Gear {
    name: "Lucy S4: No Living Legends in Night City",
    every_hit: Some(|f| {
        if f.applied(&HACK_SHIFTING) > 0 {
            f.apply_on(f.team(), &S4_TEAM, 1);
        }
    }),
    ..PIECE
};
static S4_TEAM: Gear = Gear {
    name: "Lucy S4: No Living Legends in Night City",
    duration: Duration::Frames(60 * 20),
    stats: &[(DmgBonus, 20.0, ANY)],
    ..BUFF
};
static S5: Gear = Gear { name: "Lucy S5: A Broken Path to Hell", ..PIECE };
static S6: Gear = Gear {
    name: "Lucy S6: I Really Want to Stay At Your House",
    stats: &[(DamageReduce, -40.0, HEAVY), (DamageReduce, -60.0, HACK)],
    when: Trigger::Any(&[Trigger::Enemy(&HACK_SHIFTING), Trigger::Enemy(&HACK_INTERFERED)]),
    ..PIECE
};

static INHERENT_1: Gear = Gear { name: "Inherent: Ghost Cyberware", ..PIECE };
static INHERENT_2: Gear = Gear { name: "Inherent: Function Cracking", ..PIECE };
static TALENTS: Gear =
    Gear { name: "Lucy: Talents", stats: &[(BonusAtk, 11.9999997, ANY), (CritRate, 8.0, ANY)], ..PIECE };
static MATRIX: Gear = Gear {
    name: "Lucy: Matrix Buff",
    at_cast: &[Change { when: Trigger::Action(&[&OVERRIDE]), gives: &[team(&NETWORK_BACKDOOR)], ..CHANGE }],
    ..PIECE
};
static NETWORK_BACKDOOR: Gear = Gear {
    name: "Lucy: Network Backdoor",
    max_stacks: 2,
    duration: Duration::Frames(60 * 120),
    stats: &[(Amp, 10.0, ANY), (MulMv, 10.0, HACK)],
    per_stack: true,
    pays: &[Pay { when: Trigger::Stacks(2), stats: &[(Amp, 5.0, ANY), (MulMv, 5.0, HACK)], ..PAY }],
    ..BUFF
};

pub static LUCY_RESONATOR: Resonator = Resonator {
    id: 1511,
    name: "Lucy",
    element: SPECTRO,
    weapon: WeaponType::Pistols,
    body: Body::FemaleM,
    stats: &[(BaseHp, 11025.0, ANY), (BaseAtk, 425.0, ANY), (BaseDef, 1148.8868, ANY), (TBB, 10.0, ANY)],
    gear: Gear {
        name: "Lucy",
        at_start: &[Change { gives: &[enemy(&TUNE_SHIFTABLE)], ..CHANGE }],
        every_hit: Some(|f| {
            if broke_into(f, &HACK_INTERFERED) {
                f.queue(&DATA_CRASH);
            }
        }),
        ..PIECE
    },
    talent: &TALENTS,
    matrix: Some(&MATRIX),
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 12500.0,
    max_forte: [FULL_BAR, FULL_BAR, 0.0],
    actions: &[
        &BA1,
        &BA1_SWAP_IN,
        &BA2,
        &BA3,
        &BA4,
        &MA,
        &MA_SWAP_IN,
        &DC,
        &HA1,
        &HA2,
        &EBA1,
        &EBA1_SWAP_IN,
        &EBA2,
        &EBA3,
        &EBA4,
        &EMA,
        &EMA_SWAP_IN,
        &EDC,
        &SINGLE_THREADING,
        &DUAL_THREADING,
        &MULTI_THREADING,
        &PAYLOAD,
        &PULSE_INTERFERENCE,
        &DEADLOCK,
        &OVERRIDE,
        &OLD_NET_OVERRIDE,
        &OUTDATED_HALLUCINATION_INTRO,
        &COUNTERMEASURE_PROGRAM,
        &MULTI_THREADING_SQL,
        &MULTI_THREADING_SQL_S2,
    ],
    ..RESONATOR
};

static ADAM_SMASHER_LUCY: Action = Action {
    label: "Adam Smasher",
    mainslot: Some(&ADAM_SMASHER_MAINSLOT.gear),
    cooldown: Some(60 * 20),
    input_priority: Some(1),
    holds: &[&LUCY_RESONATOR.gear],
    element: SPECTRO,
    scaling: Scaling::Atk,
    bullets: &[Bullet { mv: Some(27360.0), gives: &[(Kind::Energy, 380.0)], ..BULLET }],
    ..INSTA_SUMMON
};

const SMASHER: (&Sonata, i32) = (&SHATTERED_DREAMS, 1);
pub static LUCY: Loadout = Loadout {
    id: 15111,
    resonator: &LUCY_RESONATOR,
    weapons: &[&SPECTRAL_TRIGGER, &PHASIC_HOMOGENIZER, &STATIC_MIST, &SOLAR_FLAME],
    sets: &[
        mixed(&ADAM_SMASHER_MAINSLOT, [SMASHER, (&CELESTIAL_LIGHT, 2), (&NEONLIGHT_LEAP, 2)]),
        mixed(&ADAM_SMASHER_MAINSLOT, [SMASHER, (&CELESTIAL_LIGHT, 2), (&LINGERING_TUNES, 2)]),
        mixed(&ADAM_SMASHER_MAINSLOT, [SMASHER, (&LINGERING_TUNES, 2), (&REEL, 2)]),
        mixed(&ADAM_SMASHER_MAINSLOT, [SMASHER, (&CELESTIAL_LIGHT, 2), (&MOONLIT_CLOUDS, 2)]),
        mixed(&ADAM_SMASHER_MAINSLOT, [SMASHER, (&LINGERING_TUNES, 2), (&MOONLIT_CLOUDS, 2)]),
    ],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Spectro3, Main::ATK1]),
    substats: || substats([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Heavy, Sub::FlatAtk, Sub::Skill]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Heavy, Sub::FlatAtk, Sub::Skill, Sub::Basic])
    },
    rotations: |_| {
        vec![rotation![
            START_LAST,
            BA1.insta(),
            OVERRIDE,
            ADAM_SMASHER_LUCY,
            HA1.insta(),
            SWAP,
            OUTDATED_HALLUCINATION_INTRO.in_last_slot(),
            BA2,
            BA3,
            BA4,
            PAYLOAD,
            PULSE_INTERFERENCE,
            OLD_NET_WAIT_RESOLVER,
            DEADLOCK,
            EBA2,
            EBA3,
            EBA4,
            DUAL_THREADING,
            MULTI_THREADING_RESOLVER,
            ADAM_SMASHER_LUCY,
            OLD_NET_OVERRIDE,
            HA1,
            HA2.hit(1),
            COUNTERMEASURE_PROGRAM,
        ]]
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
