use crate::buffs;
use crate::buffs::B1511;
use crate::cooldowns::K1511;
use crate::echoes::echo::INSTA_SUMMON;
use crate::echoes::jinzhou::{CELESTIAL_LIGHT, LINGERING_TUNES, MOONLIT_CLOUDS};
use crate::echoes::lahairoi::{ADAM_SMASHER_MAINSLOT, NEONLIGHT_LEAP, REEL, SHATTERED_DREAMS};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::gear::{Loaded, keep};
use crate::solve::loadout::{LOADOUT, Loadout, mixed};
use crate::weapons::battlepass::SOLAR_FLAME;
use crate::weapons::pistol::SPECTRAL_TRIGGER;
use crate::weapons::standard::{PHASIC_HOMOGENIZER, STATIC_MIST};

const FULL_BAR: f64 = 10000.0;
const LUCY_ACTION: Action = Action { renames: &[(Forte2, Kind::None)], ..ACTION };
const LOCKED_THREAD: Action = Action { input_priority: 1, ..LUCY_ACTION };
const IN_COMPACTION: Action =
    Action { renames: &[(Forte1, Forte2), (Forte2, Kind::None)], holds: &[&ALGORITHM_COMPACTION], ..LUCY_ACTION };
const THREAD_SHREDDING: Action = Action { input_priority: 1, ..IN_COMPACTION };
const HACKS: Bullet = Bullet { on_hit: Some(|f| lay_shifting(f, &HACK_SHIFTING)), ..BULLET };

static ALGORITHM_COMPACTION: Effect = Effect {
    rows: rows(&[buff(1511200100)]),
    duration: Duration::Frames(60 * 8),
    lost_at_cast: Trigger::Cast(&[Cast::Liberation]),
    lost_with_it: &[&OLD_NET_READY],
    ..BUFF
};
static COMPACTION_SPECTRO: Effect = Effect { name: "Lucy: Algorithm Compaction", ..B1511.buff(1511200008) };
static PULSE_READY: Effect = Effect {
    name: "Lucy: Pulse Interference Ready",
    rows: rows(&[buff(1511100300)]),
    lost_at_cast: Trigger::Action(&[&PULSE_INTERFERENCE]),
    ..BUFF
};
static MULTI_THREADING_READY: Effect = Effect {
    name: "Lucy: Multi-threading Ready",
    rows: rows(&[skill(1511305)]),
    lost_at_cast: MULTI_THREADINGS,
    ..BUFF
};
static OLD_NET_READY: Effect =
    Effect { name: "Lucy: Old Net Deep Dive Ready", rows: rows(&[buff(1511200302)]), ..BUFF };
static SQL: Effect = Effect {
    name: "Lucy: SQL",
    rows: rows(&[buff(1511200009)]),
    lost_at_end: Trigger::Action(&[&MULTI_THREADING_SQL, &MULTI_THREADING_SQL_S2]),
    ..BUFF
};

static BA1: Action = Action {
    label: "Locked Thread 1",
    plays: &[
        play(M1511, "1511001 AM_Attack01_Start").during(0, 12),
        play(M1511, "1511001 AM_Attack01_End").alone().later(12),
    ],
    cast_position: Grounded,
    lacks: &[&ALGORITHM_COMPACTION],
    input_priority: 0,
    ..LOCKED_THREAD
};
static BA1_SWAP_IN: Action =
    Action { cast_position: Grounded, lacks: &[&ALGORITHM_COMPACTION], ..on_input(&BA1, Input::SwapIn) };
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
    cast_position: Midair,
    end_position: Grounded,
    lacks: &[&ALGORITHM_COMPACTION],
    input_priority: 0,
    ..LOCKED_THREAD
};
static MA_SWAP_IN: Action =
    Action { cast_position: Midair, lacks: &[&ALGORITHM_COMPACTION], ..on_input(&MA, Input::SwapIn) };
static DC: Action = Action {
    label: "Locked Thread",
    cast: Cast::DodgeCounter,
    plays: &[play(M1511, "1511003 AM_Attack03 极限闪避反击")],
    ..LUCY_ACTION
};
static HA1: Action = Action {
    label: "Locked Thread 1",
    plays: &[play(M1511, "1511011 AM_H_Attack01")],
    cast_position: Grounded,
    ..LUCY_ACTION
};
static HA2: Action = Action {
    label: "Locked Thread 2",
    plays: &[play(M1511, "1511012 AM_H_Attack02")],
    cast_position: Grounded,
    input_priority: 1,
    after: &[&HA1, &BA3, &DC, &PAYLOAD],
    ..LUCY_ACTION
};

static EBA1: Action = Action {
    label: "Thread Shredding 1",
    plays: &[play(M1511, "1511301 AM_Sp_Attack01")],
    cast_position: Grounded,
    input_priority: 0,
    ..THREAD_SHREDDING
};
static EBA1_SWAP_IN: Action =
    Action { cast_position: Grounded, holds: &[&ALGORITHM_COMPACTION], ..on_input(&EBA1, Input::SwapIn) };
static EBA2: Action = Action {
    label: "Thread Shredding 2",
    plays: &[play(M1511, "1511302 AM_Sp_Attack02")],
    input_priority: 10,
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
    plays: &[play(M1511, "1511316 AM_Sp_AirAttack_End midair")],
    cast_position: Midair,
    end_position: Grounded,
    ..IN_COMPACTION
};
static EMA_AFTER_HEAVY: Action = Action {
    label: "Algorithm Compaction Plunge (After Single Threading)",
    plays: &[play(M1511, "1511326 AM_Sp_AirAttack_End midair")],
    input_priority: 11,
    after: &[&SINGLE_THREADING],
    cast_position: Midair,
    end_position: Grounded,
    form_of: Some(&EMA),
    ..IN_COMPACTION
};
static EMA_SWAP_IN: Action =
    Action { cast_position: Midair, holds: &[&ALGORITHM_COMPACTION], ..on_input(&EMA, Input::SwapIn) };
static EDC: Action = Action {
    label: "Algorithm Compaction",
    cast: Cast::DodgeCounter,
    plays: &[play(M1511, "1511302 AM_Sp_Attack02 极限闪避反击")],
    input_priority: 11,
    ..IN_COMPACTION
};
static SINGLE_THREADING: Action = Action {
    label: "Single Threading",
    plays: &[play(M1511, "1511315 AM_Sp_H_Attack01")],
    cast_position: Grounded,
    end_position: Midair,
    input_priority: 2,
    ..IN_COMPACTION
};
static DUAL_THREADING: Action = Action {
    label: "Dual Threading",
    plays: &[play(M1511, "1511305 AM_Sp_H_Attack01_Ult")],
    cast_position: Grounded,
    input_priority: 3,
    needs: &[Need::Least(Forte2, FULL_BAR)],
    effect: Effect { at_cast: &[Change { gives: &[own(&MULTI_THREADING_READY)], ..CHANGE }], ..BUFF },
    ..IN_COMPACTION
};
const MULTI_THREADING_DEF: Action = Action {
    label: "Multi-threading",
    input: Input::BasicHold,
    plays: &[play(M1511, "1511306 AM_Sp_H_Attack02_End_2")],
    also: &[Input::Basic],
    input_priority: 12,
    after: &[&DUAL_THREADING],
    holds: &[&MULTI_THREADING_READY],
    bullets: &[
        Bullet { at: At::Hit(1), ..HACKS },
        Bullet { at: At::Hit(2), ..HACKS },
        Bullet { at: At::Hit(3), ..HACKS },
        Bullet { at: At::Hit(4), ..HACKS },
    ],
    effect: Effect {
        at_cast: &[Change { when: Trigger::Held(&ALGORITHM_COMPACTION), gives: &[own(&OLD_NET_READY)], ..CHANGE }],
        ..BUFF
    },
    ..LUCY_ACTION
};
static MULTI_THREADING: Action = MULTI_THREADING_DEF;
const WITH_SQL: Action = Action {
    element: SPECTRO,
    scaling: Scaling::Atk,
    kind: HEAVY,
    plays: &[play(M1511, "1511306 AM_Sp_H_Attack02_End_2").first_hits(0)],
    casts: &[(Stamina, -2000.0)],
    input_priority: 13,
    ..MULTI_THREADING_DEF
};
const fn sql_hits(mv: f64) -> [Bullet; 4] {
    let hit = Bullet { mv: Some(mv), gives: &[(Energy, 250.0), (Offtune, 16920.0)], ..HACKS };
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
const MULTI_THREADINGS: Trigger = Trigger::Action(&[&MULTI_THREADING, &MULTI_THREADING_SQL, &MULTI_THREADING_SQL_S2]);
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
    plays: &[play(M1511, "1511100 AM_Skill01"), play(M1511, "1511100 AM_Skill01_Ex")],
    lacks: &[&ALGORITHM_COMPACTION],
    bullets: &[
        Bullet { at: At::Hit(1), ..HACKS },
        Bullet { at: At::Hit(2), ..HACKS },
        Bullet {
            at: At::Frame(26),
            element: NONE,
            kind: NONE,
            at_hit: &[Change { gives: &[own(&PULSE_READY)], ..CHANGE }],
            ..BULLET
        },
    ],
    cast_position: Grounded,
    ..LUCY_ACTION
};
static OVERRIDE_COOLDOWN: Cooldown = K1511.cooldown(1511400);
// The Liberation's cooldown is waited out before Deadlock, not inside the Algorithm Compaction it starts.
const DEADLOCK_TO_OLD_NET: i32 = 315;
fn too_early_for_old_net(f: &Fight) -> i32 {
    let spent = f.spent(f.who, OVERRIDE.press(), f.clock.game).filter(|cd| cd.charges == 0);
    spent.map_or(0, |cd| cd.next_at - f.clock.game - DEADLOCK_TO_OLD_NET)
}
static OLD_NET_WAIT: Action = Action {
    label: "Old Net Deep Dive Wait",
    waits: Some(|f| Wait::game(too_early_for_old_net(f), Reason::Named("Old Net Deep Dive"))),
    ..ACTION
};
static OLD_NET_WAIT_RESOLVER: Action = Action {
    label: "Old Net Deep Dive Wait Resolver",
    // Asked too as Pulse Interference starts, where what it gives way to is Deadlock.
    resolve: Some(|f, _| (f.after(&PULSE_INTERFERENCE) && too_early_for_old_net(f) > 0).then_some(&OLD_NET_WAIT)),
    ..ACTION
};
static PULSE_INTERFERENCE: Action = Action {
    label: "Pulse Interference",
    plays: &[play(M1511, "1511101 AM_Skill02"), play(M1511, "1511101 AM_Skill03_End")],
    casts: &[(Forte1, 0.0)],
    holds: &[&PULSE_READY],
    bullets: &[Bullet {
        at: At::Frame(98),
        element: NONE,
        kind: NONE,
        subtype: NONE,
        at_hit: &[Change { gives: &[own(&DIGITAL_HANDSHAKE)], ..CHANGE }],
        ..BULLET
    }],
    cast_position: Grounded,
    input_priority: 1,
    ..LUCY_ACTION
};
const DEADLOCK_DEF: Action = Action {
    label: "Deadlock",
    plays: &[play(M1511, "1511200 AM_Skill05")],
    input_priority: 2,
    bullets: &[Bullet { at: At::Hit(1), ..HACKS }, Bullet { at: At::Hit(2), ..HACKS }],
    effect: Effect {
        at_cast: &[Change {
            when: Trigger::Not(&Trigger::Held(&ALGORITHM_COMPACTION)),
            takes: &[own(&PULSE_READY)],
            gives: &[own(&ALGORITHM_COMPACTION), own(&COMPACTION_SPECTRO), own(&SQL)],
            ..CHANGE
        }],
        ..BUFF
    },
    cast_position: Grounded,
    ..LUCY_ACTION
};
static DEADLOCK: Action = Action { needs: &[Need::Least(Forte1, FULL_BAR)], ..DEADLOCK_DEF };
static DEADLOCK_IN_COMPACTION: Action =
    Action { holds: &[&ALGORITHM_COMPACTION], form_of: Some(&DEADLOCK), ..DEADLOCK_DEF };

const OVERRIDE_DEF: Action = Action {
    empties: &[Forte1],
    shared_cooldown: Some(&OVERRIDE_COOLDOWN),
    effect: Effect {
        on_cast: Some(|f| f.reset_cooldown(&DEADLOCK, i32::MAX / 2)),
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
    input_priority: 1,
    holds: &[&OLD_NET_READY],
    ..OVERRIDE_DEF
};
const SPOOFING_PROGRAM: Action = Action {
    end_skill: Some(0),
    node: Node::Liberation,
    plays: &[play(M1511, "bullet 1511500002").apart()],
    ..LUCY_ACTION
};
static PING: Action =
    Action { label: "Liberation - Spoofing Program: Ping", kind: HEAVY, scaling: Scaling::Atk, ..SPOOFING_PROGRAM };
static SYNAPSE_BURNOUT: Action = Action {
    label: "Liberation - Spoofing Program: Synapse Burnout",
    kind: HEAVY,
    scaling: Scaling::Atk,
    ..SPOOFING_PROGRAM
};
static CRIPPLE_MOVEMENT: Action = Action {
    label: "Liberation - Spoofing Program: Cripple Movement",
    scaling: Scaling::Tune,
    plays: &[play(M1511, "damage 151102003").apart()],
    ..SPOOFING_PROGRAM
};
static CYBERWARE_MALFUNCTION: Effect = Effect {
    name: "Spoofing Program: Cyberware Malfunction",
    rows: rows(&[buff(1511500102)]),
    duration: B1511.lasts(1511500102),
    stats: &[B1511.line(1511500102)],
    ..BUFF
};
static BREACH_PROTOCOL: Effect =
    Effect { name: "Spoofing Program: Breach Protocol", stats: &[(DefReduce, 5.0, ANY)], ..B1511.buff(1511500103) };

static OUTDATED_HALLUCINATION_INTRO: Action = Action {
    label: "Outdated Hallucination",
    plays: &[play(M1511, "1511800 AM_SkillQte")],
    effect: Effect { at_cast: &[Change { gives: &[own(&OUTDATED_HALLUCINATION)], ..CHANGE }], ..BUFF },
    ..LUCY_ACTION
};
static OUTDATED_HALLUCINATION: Effect = Effect {
    name: "Lucy: Outdated Hallucination",
    rows: rows(&[buff(1511000010), buff(1511000020)]),
    at_cast: &[Change {
        when: Trigger::Action(&[&PULSE_INTERFERENCE]),
        takes: &[own(&OUTDATED_HALLUCINATION)],
        gains: &[(Forte1, 2000.0)],
        ..CHANGE
    }],
    ..BUFF
};
static DIGITAL_HANDSHAKE: Effect = Effect {
    name: "Lucy: Digital Handshake",
    rows: rows(&[buff(1511102000)]),
    tick: Some(Tick {
        every: Every::By(|f| {
            if f.is_active() && !f.is_held(&ALGORITHM_COMPACTION) {
                const { B1511.period(1511102000) }
            } else {
                Time::NONE
            }
        }),
        fire: Fire::Now(|f| {
            f.set_forte(1, f.forte(1) + 60.0);
            shake_hands(f);
        }),
        ..B1511.ticks(1511102000)
    }),
    lost_at_cast: Trigger::Cast(&[Cast::Liberation]),
    on_after_hit: Some(shake_hands),
    ..BUFF
};
fn shake_hands(f: &mut Fight) {
    if f.forte(1) >= FULL_BAR {
        f.revoke(&DIGITAL_HANDSHAKE);
    }
}

static COUNTERMEASURE_PROGRAM: Action = Action {
    label: "Countermeasure Program",
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    effect: Effect {
        at_cast: &[Change { gives: &[qte(&COUNTERMEASURE_HANDOFF), team(&COUNTERMEASURE_MARKER)], ..CHANGE }],
        ..BUFF
    },
    ..LUCY_ACTION
};
static COUNTERMEASURE_HANDOFF: Effect = Effect { name: "Lucy: Outro", ..B1511.buff(2002204502) };
static COUNTERMEASURE_MARKER: Effect = Effect {
    name: "Lucy: Countermeasure Program (team)",
    rows: rows(&[buff(1511910100)]),
    duration: B1511.lasts(1511910100),
    grants: &[Change {
        when: Trigger::All(&[
            Trigger::Applied(&[&HACK_SHIFTING]),
            Trigger::Not(&Trigger::Held(&LUCY_RESONATOR.effect)),
        ]),
        takes: &[team(&COUNTERMEASURE_MARKER)],
        gives: &[own(&COUNTERMEASURE_AMP)],
        ..CHANGE
    }],
    ..BUFF
};
static COUNTERMEASURE_AMP: Effect = Effect { name: "Lucy: Countermeasure Program", ..B1511.buff(1511910101) };

const CRASH: Play = play(M1511, "damage 151107111").apart();
static DATA_CRASH_COOLDOWN: Effect =
    Effect { rows: rows(&[buff(1511600102)]), duration: B1511.lasts(1511600102), ..BUFF };
static DATA_CRASH: Action = Action {
    label: "Data Crash",
    input: Input::None,
    cast: Cast::HackResponse,
    node: Node::Forte,
    scaling: Scaling::Tune,
    end_skill: Some(0),
    plays: &[play(M1511, "damage 151107101").apart(), CRASH, CRASH, CRASH, CRASH],
    ..LUCY_ACTION
};

static S1: Effect = Effect {
    name: "Lucy S1: The Moon, a Ticket, and a Dream",
    rows: rows(&[buff(1511900001)]),
    at_cast: &[Change { when: Trigger::Action(&[&OUTDATED_HALLUCINATION_INTRO]), gives: &[own(&S1_ATK)], ..CHANGE }],
    ..PIECE
};
static S1_ATK: Effect = Effect { name: "Lucy S1: The Moon, a Ticket, and a Dream", ..B1511.buff(1511730002) };
static S2: Effect = Effect {
    name: "Lucy S2: The Blackwall, the Past, the Escape",
    rows: rows(&[buff(1511900002)]),
    at_cast: &[Change { when: Trigger::Action(&[&PULSE_INTERFERENCE]), plays: &[&S2_PULSE], ..CHANGE }],
    ..PIECE
};
static S2_PULSE: Action = Action {
    label: "Skill - Pulse Interference (S2 Additional)",
    node: Node::Skill,
    plays: &[play(M1511, "damage 151103601").apart()],
    bullets: &[Bullet {
        at: At::Hit(1),
        at_hit: &[Change { gives: &[enemy(&CYBERWARE_MALFUNCTION), enemy(&BREACH_PROTOCOL)], ..CHANGE }],
        ..BULLET
    }],
    ..LUCY_ACTION
};
static S3: Effect = Effect {
    name: "Lucy S3: Cyberpunk",
    rows: rows(&[sequence(3), buff(1511930004)]),
    pays: &[
        Pay {
            when: Trigger::Action(&[&OVERRIDE, &OLD_NET_OVERRIDE]),
            stats: &[B1511.line(sequence(3)), B1511.line(1511930004)],
            ..PAY
        },
        Pay { when: Trigger::Action(&[&CRIPPLE_MOVEMENT, &DATA_CRASH]), stats: &[(MulMv, 65.0, ANY)], ..PAY },
    ],
    ..PIECE
};
static S4: Effect = Effect {
    name: "Lucy S4: No Living Legends in Night City",
    rows: rows(&[buff(1511940001)]),
    every_hit: Some(|f| {
        if f.applied(&HACK_SHIFTING) > 0 {
            f.apply_on(f.team(), &S4_TEAM, 1);
        }
    }),
    ..PIECE
};
static S4_TEAM: Effect = Effect {
    name: "Lucy S4: No Living Legends in Night City",
    ..buffs!(B1511, 1511940002, 1511940003, 1511940004, 1511940005, 1511940006, 1511940007)
};
static S5: Effect = Effect { name: "Lucy S5: A Broken Path to Hell", ..PIECE };
static S6: Effect = Effect {
    name: "Lucy S6: I Really Want to Stay At Your House",
    rows: rows(&[buff(1511960002), buff(1511960003)]),
    stats: &[B1511.line(1511960002), (DamageReduce, B1511.line(1511960003).1, HACK)],
    when: Trigger::Any(&[Trigger::Enemy(&HACK_SHIFTING), Trigger::Enemy(&HACK_INTERFERED)]),
    ..PIECE
};

static INHERENT_1: Effect = Effect { name: "Inherent: Ghost Cyberware", ..PIECE };
static INHERENT_2: Effect = Effect { name: "Inherent: Function Cracking", ..PIECE };
static MATRIX: Effect = Effect {
    name: "Lucy: Matrix Buff",
    rows: rows(&[passive(1511710007)]),
    at_cast: &[Change { when: Trigger::Action(&[&OVERRIDE]), gives: &[team(&NETWORK_BACKDOOR)], ..CHANGE }],
    ..PIECE
};
static NETWORK_BACKDOOR: Effect = Effect {
    name: "Lucy: Network Backdoor",
    rows: rows(&[buff(1511710003), buff(1511710004), buff(1511710005), buff(1511710006)]),
    max_stacks: 2,
    duration: B1511.lasts(1511710003),
    stats: &[B1511.line(1511710003), (MulMv, 10.0, HACK)],
    per_stack: true,
    pays: &[Pay { when: Trigger::Stacks(2), stats: &[B1511.line(1511710005), (MulMv, 5.0, HACK)], ..PAY }],
    ..BUFF
};

pub static LUCY_RESONATOR: Resonator = Resonator {
    effect: Effect {
        name: "Lucy",
        at_start: &[Change { gives: &[enemy(&TUNE_SHIFTABLE)], ..CHANGE }],
        every_hit: Some(|f| {
            if broke_into(f, &HACK_INTERFERED) && f.stacks_on(f.enemy(), &DATA_CRASH_COOLDOWN) == 0 {
                f.apply_on(f.enemy(), &DATA_CRASH_COOLDOWN, 1);
                f.queue(&DATA_CRASH);
            }
        }),
        ..PIECE
    },
    matrix: Some(&MATRIX),
    ..resonator!(1511, "Lucy")
};

static ADAM_SMASHER_LUCY: Loaded<Action> = Loaded::new(|| {
    keep(Action {
        label: "Adam Smasher",
        mainslot: Some(&ADAM_SMASHER_MAINSLOT.effect),
        cooldown: Some(Time::frames(60 * 20)),
        input_priority: 1,
        holds: const { &[&LUCY_RESONATOR.effect] },
        element: SPECTRO,
        scaling: Scaling::Atk,
        bullets: const { &[Bullet { mv: Some(27360.0), gives: &[(Energy, 380.0)], ..BULLET }] },
        ..INSTA_SUMMON
    })
});

const SMASHER: (&Loaded<Sonata>, i32) = (&SHATTERED_DREAMS, 1);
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
    ..LOADOUT
};
