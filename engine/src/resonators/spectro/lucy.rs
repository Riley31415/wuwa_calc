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

presses!(
    1511,
    tag(482561010): Need::Least(Forte1, FULL_BAR),
    tag(-1616920373): never,
    tag(-649994902): Need::Least(Forte2, FULL_BAR),
    tag(-1197573474): own,
    tag(-138649852): own,
    above(1000): never,
);
pieces!(1511);

const FULL_BAR: f64 = 10000.0;
const LUCY_ACTION: Action = Action { renames: &[(Forte2, Kind::None)], ..ACTION };
// In Algorithm Compaction the first bar's gains go to the second.
const TO_ROOT_ACCESS: &[(Kind, Kind)] = &[(Forte1, Forte2), (Forte2, Kind::None)];
const IN_COMPACTION: Action = Action { renames: TO_ROOT_ACCESS, holds: &[&ALGORITHM_COMPACTION], ..LUCY_ACTION };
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

// A tap: the spin lets go as soon as it may.
static BA1: Action = Action {
    plays: &[play(M1511, "1511001 AM_Attack01_Start").during(0, 12), play(M1511, "1511001 AM_Attack01_End").later(-48)],
    ..presses::BA1
};
static HA2: Action =
    Action { after: &[&HA1, &BA3, &DC, &PAYLOAD], after_casts: &[], input_priority: 5, ..presses::HA2 };

static THREAD_SHREDDING1: Action = Action { renames: TO_ROOT_ACCESS, ..presses::THREAD_SHREDDING1 };
static THREAD_SHREDDING2: Action = Action { renames: TO_ROOT_ACCESS, ..presses::THREAD_SHREDDING2 };
static THREAD_SHREDDING3: Action = Action { renames: TO_ROOT_ACCESS, ..presses::THREAD_SHREDDING3 };
static THREAD_SHREDDING4: Action = Action { renames: TO_ROOT_ACCESS, ..presses::THREAD_SHREDDING4 };
static ALGORITHM_COMPACTION_PLUNGE: Action = Action { renames: TO_ROOT_ACCESS, ..presses::ALGORITHM_COMPACTION_PLUNGE };
static ALGORITHM_COMPACTION_PLUNGE_AFTER_SINGLE_THREADING: Action = Action {
    plays: &[
        play(M1511, "1511326 AM_Sp_AirAttack_StandStart midair"),
        play(M1511, "1511326 AM_Sp_AirAttack_Loop midair"),
        play(M1511, "1511326 AM_Sp_AirAttack_End midair"),
    ],
    input_priority: 11,
    after: &[&SINGLE_THREADING],
    cast_position: Midair,
    form_of: Some(&ALGORITHM_COMPACTION_PLUNGE),
    ..IN_COMPACTION
};
static ALGORITHM_COMPACTION_DC: Action = Action { renames: TO_ROOT_ACCESS, ..presses::ALGORITHM_COMPACTION_DC };
static SINGLE_THREADING: Action =
    Action { plays: &[play(M1511, "1511315 AM_Sp_H_Attack01")], renames: TO_ROOT_ACCESS, ..presses::SINGLE_THREADING };
static DUAL_THREADING: Action = Action {
    plays: &[play(M1511, "1511305 AM_Sp_H_Attack01_Ult")],
    renames: TO_ROOT_ACCESS,

    effect: Effect { at_cast: &[Change { gives: &[own(&MULTI_THREADING_READY)], ..CHANGE }], ..BUFF },
    ..presses::DUAL_THREADING
};
const MULTI_THREADING_DEF: Action = Action {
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
    name: noted("SQL"),
    holds: &[&MULTI_THREADING_READY, &SQL],
    lacks: &[&S2],
    bullets: &sql_hits(22068.0),
    ..WITH_SQL
};
static MULTI_THREADING_SQL_S2: Action = Action {
    name: noted("SQL S2"),
    holds: &[&MULTI_THREADING_READY, &SQL, &S2],
    bullets: &sql_hits(39365.0),
    ..WITH_SQL
};
const MULTI_THREADINGS: Trigger = Trigger::Action(&[&MULTI_THREADING, &MULTI_THREADING_SQL, &MULTI_THREADING_SQL_S2]);
static MULTI_THREADING_RESOLVER: Action = Action {
    name: named("Multi-threading Resolver"),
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
    ..presses::PAYLOAD
};
static OVERRIDE_COOLDOWN: Cooldown = K1511.cooldown(1511400);
// Up while Deadlock would bring Old Net Deep Dive on before the Liberation's cooldown is over, less the frames the
// player takes to see it gone.
const DEADLOCK_TO_OLD_NET: i32 = 315;
static TOO_EARLY_FOR_OLD_NET: Effect = Effect {
    rows: rows(&[skill(1511400)]),
    duration: Duration::Time(Time::units(
        OVERRIDE_COOLDOWN.time.in_units() - Time::frames(DEADLOCK_TO_OLD_NET + INPUT_PRECISION).in_units(),
    )),
    ..BUFF
};
static PULSE_INTERFERENCE: Action = Action {
    casts: &[(Forte1, 0.0)],
    bullets: &[Bullet {
        at: At::Frame(98),
        element: NONE,
        kind: NONE,
        subtype: NONE,
        at_hit: &[Change { gives: &[own(&DIGITAL_HANDSHAKE)], ..CHANGE }],
        ..BULLET
    }],
    ..presses::PULSE_INTERFERENCE
};
static DEADLOCK: Action = Action {
    plays: &[play(M1511, "1511200 AM_Skill05")],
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
    ..presses::DEADLOCK
};

const OVERRIDE_EFFECT: Effect = Effect {
    on_cast: Some(|f| f.reset_cooldown(&DEADLOCK, i32::MAX / 2)),
    at_cast: &[Change { gives: &[own(&TOO_EARLY_FOR_OLD_NET)], ..CHANGE }],
    at_hit: &[Change {
        gives: &[enemy(&CYBERWARE_MALFUNCTION), enemy(&BREACH_PROTOCOL)],
        plays: &[&PING, &SYNAPSE_BURNOUT, &CRIPPLE_MOVEMENT],
        ..CHANGE
    }],
    ..BUFF
};
static NETRUNNER_OVERRIDE: Action = Action {
    empties: &[Forte1, Forte2],
    bullets: &[],
    shared_cooldown: Some(&OVERRIDE_COOLDOWN),
    effect: OVERRIDE_EFFECT,
    ..presses::NETRUNNER_OVERRIDE
};
static OLD_NET_DEEP_DIVE_OVERRIDE: Action = Action {
    form_of: None,
    empties: &[Forte1, Forte2],
    bullets: &[],
    shared_cooldown: Some(&OVERRIDE_COOLDOWN),
    effect: OVERRIDE_EFFECT,
    ..presses::NETRUNNER_OVERRIDE_WITH_OLD_NET_READY
};
const SPOOFING_PROGRAM: Action = Action {
    end_skill: Some(0),
    node: Node::Liberation,
    plays: &[play(M1511, "bullet 1511500002").apart()],
    ..LUCY_ACTION
};
static PING: Action = Action {
    name: named("Liberation - Spoofing Program: Ping"),
    kind: HEAVY,
    scaling: Scaling::Atk,
    ..SPOOFING_PROGRAM
};
static SYNAPSE_BURNOUT: Action = Action {
    name: named("Liberation - Spoofing Program: Synapse Burnout"),
    kind: HEAVY,
    scaling: Scaling::Atk,
    ..SPOOFING_PROGRAM
};
static CRIPPLE_MOVEMENT: Action = Action {
    name: named("Liberation - Spoofing Program: Cripple Movement"),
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

static OUTDATED_HALLUCINATION: Action = Action {
    effect: Effect { at_cast: &[Change { gives: &[own(&HALLUCINATION)], ..CHANGE }], ..BUFF },
    ..presses::OUTDATED_HALLUCINATION
};
static HALLUCINATION: Effect = Effect {
    name: "Lucy: Outdated Hallucination",
    rows: rows(&[buff(1511000010), buff(1511000020)]),
    at_cast: &[Change {
        when: Trigger::Action(&[&PULSE_INTERFERENCE]),
        takes: &[own(&HALLUCINATION)],
        gains: &[(Forte1, 2000.0)],
        ..CHANGE
    }],
    ..BUFF
};
static DIGITAL_HANDSHAKE: Effect = Effect {
    name: "Lucy: Digital Handshake",
    rows: rows(&[buff(1511102000)]),
    sleeps: B1511.sleeps(1511102000),
    tick: Some(Tick {
        fire: Fire::Now(|f| {
            if !f.is_held(&ALGORITHM_COMPACTION) {
                f.set_forte(1, f.forte(1) + 60.0);
                shake_hands(f);
            }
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
    name: named("Countermeasure Program"),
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
    name: named("Data Crash"),
    input: Input::None,
    cast: Cast::HackResponse,
    node: Node::Forte,
    scaling: Scaling::Tune,
    end_skill: Some(0),
    plays: &[play(M1511, "damage 151107101").apart(), CRASH, CRASH, CRASH, CRASH],
    ..LUCY_ACTION
};

static S1: Effect = pieces::S1;
static S2: Effect = Effect {
    name: "Lucy S2: The Blackwall, the Past, the Escape",
    rows: rows(&[buff(1511900002)]),
    at_cast: &[Change { when: Trigger::Action(&[&PULSE_INTERFERENCE]), plays: &[&S2_PULSE], ..CHANGE }],
    ..PIECE
};
static S2_PULSE: Action = Action {
    name: named("Skill - Pulse Interference").note("S2 Additional"),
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
            when: Trigger::Action(&[&NETRUNNER_OVERRIDE, &OLD_NET_DEEP_DIVE_OVERRIDE]),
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
static S5: Effect = pieces::S5;
static S6: Effect = Effect {
    name: "Lucy S6: I Really Want to Stay At Your House",
    rows: rows(&[buff(1511960002), buff(1511960003)]),
    stats: &[B1511.line(1511960002), B1511.line(1511960003)],
    when: Trigger::Any(&[Trigger::Enemy(&HACK_SHIFTING), Trigger::Enemy(&HACK_INTERFERED)]),
    ..PIECE
};

static INHERENT_1: Effect = pieces::INHERENT_1;
static INHERENT_2: Effect = pieces::INHERENT_2;
static MATRIX: Effect = Effect {
    name: "Lucy: Matrix Buff",
    rows: rows(&[passive(1511710007)]),
    at_cast: &[Change { when: Trigger::Action(&[&NETRUNNER_OVERRIDE]), gives: &[team(&NETWORK_BACKDOOR)], ..CHANGE }],
    ..PIECE
};
static NETWORK_BACKDOOR: Effect = Effect {
    name: "Lucy: Network Backdoor",
    rows: rows(&[buff(1511710003), buff(1511710004), buff(1511710005), buff(1511710006)]),
    max_stacks: 2,
    duration: B1511.lasts(1511710003),
    stats: &[B1511.line(1511710003), B1511.line(1511710004)],
    per_stack: true,
    pays: &[Pay { when: Trigger::Stacks(2), stats: &[B1511.line(1511710005), B1511.line(1511710006)], ..PAY }],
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
        name: named("Adam Smasher"),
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
            NETRUNNER_OVERRIDE,
            ADAM_SMASHER_LUCY,
            HA1.insta(),
            SWAP,
            OUTDATED_HALLUCINATION.in_last_slot(),
            BA2,
            BA3,
            BA4,
            PAYLOAD,
            PULSE_INTERFERENCE,
            DEADLOCK.wait_for(gone(&TOO_EARLY_FOR_OLD_NET).named("Old Net Deep Dive")),
            THREAD_SHREDDING2,
            THREAD_SHREDDING3,
            THREAD_SHREDDING4,
            DUAL_THREADING,
            MULTI_THREADING_RESOLVER,
            ADAM_SMASHER_LUCY,
            OLD_NET_DEEP_DIVE_OVERRIDE,
            HA1,
            HA2.hit(1),
            COUNTERMEASURE_PROGRAM,
        ]]
    },
    ..LOADOUT
};
