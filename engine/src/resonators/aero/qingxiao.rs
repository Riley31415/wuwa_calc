use crate::buffs::B1413;
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::mengzhou::{CALAMITY_EFFIGY, CALAMITY_EFFIGY_MAINSLOT, HEART_OF_EVILS_PURGE};
use crate::echoes::rinascita::{NM_KELPIE_MAINSLOT, WINDWARD};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::resonators::aero::cartethyia::CARTETHYIA_RESONATOR;
use crate::resonators::aero::ciaccona::CIACCONA_RESONATOR;
use crate::resonators::aero::rover_aero::ROVER_AERO_RESONATOR;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::{FEATHER_EDGE, LUMINGLOSS};
use crate::weapons::standard::{EMERALD_OF_GENESIS, LASER_SHEARER};
use crate::weapons::sword::{GLINT_OF_CLOUDS, RED_SPRING};

const BASIC_ATTACK: Action = Action { input_priority: 1, ..ACTION };

static EPHEMERAL_TRANSCENDENCE: Effect = Effect {
    name: "Qingxiao: Ephemeral Transcendence",
    rows: rows(&[buff(14130010)]),
    lost_at_end: RUNS_RECKONING,
    ..BUFF
};
static ASCENDANT_READY: Effect = Effect {
    name: "Qingxiao: Severing Note: Ascendant Ready",
    rows: rows(&[tag(1325097422)]),
    lost_at_cast: Trigger::Not(&Trigger::Action(&[&BA2, &BA3, &DC])),
    ..BUFF
};
const READIES_ASCENDANT: Effect = Effect { at_cast: &[Change { gives: &[own(&ASCENDANT_READY)], ..CHANGE }], ..BUFF };

static BA1: Action = Action {
    plays: &[play(M1413, "1413010 AM_Attack01")],
    cast_position: Grounded,
    lacks: &[&EPHEMERAL_TRANSCENDENCE],
    also: &[Input::SwapIn],
    input_priority: 0,
    ..BASIC_ATTACK
};
static BA2: Action =
    Action { plays: &[play(M1413, "1413020 AM_Attack02")], after: &[&BA1], effect: READIES_ASCENDANT, ..BASIC_ATTACK };
static MA1: Action = Action {
    plays: &[play(M1413, "14130111 AM_AirAttack01")],
    cast_position: Midair,
    input_priority: 0,
    ..BASIC_ATTACK
};
static MA2: Action =
    Action { plays: &[play(M1413, "14130112 AM_AttackEX01")], after: &[&MA1], cast_position: Midair, ..BASIC_ATTACK };
static MA3: Action = Action {
    plays: &[play(M1413, "14130113 AM_AirAttack02_2"), play(M1413, "14130113 AM_AirAttack02_End midair")],
    after: &[&MA2],
    cast_position: Midair,
    end_position: Grounded,
    ..BASIC_ATTACK
};
static MA3_SKILL: Action = Action {
    name: noted("Skill"),
    plays: &[play(M1413, "14130114 AM_AirAttack02_2"), play(M1413, "14130114 AM_AirAttack02_End midair")],
    input_priority: 0,
    cast_position: Midair,
    end_position: Grounded,
    ..BASIC_ATTACK
};
// From her Intro, or `GA_AttackDash_QingXiao`: an air dodge or an attack begun in the air.
static SWORD_FLIGHT: Effect = Effect {
    rows: rows(&[buff(14130020)]),
    lost_at_cast: Trigger::If(|f| f.me().position != Midair),
    lost_on_swap: true,
    ..BUFF
};
static PLUNGE: Action = Action {
    plays: &[play(M1413, "14130110 AM_AirAttack_End midair")],
    input_priority: 0,
    cast_position: Midair,
    holds: &[&SWORD_FLIGHT],
    end_position: Grounded,
    ..BASIC_ATTACK
};
static PLUNGE_SWAP_IN: Action = Action { cast_position: Midair, ..on_input(&PLUNGE, Input::SwapIn) };
static BA3: Action = Action {
    plays: &[play(M1413, "1413030 AM_Attack03")],
    after: &[&BA2, &MA3, &MA3_SKILL, &PLUNGE, &TUNE_BREAK],
    effect: READIES_ASCENDANT,
    ..BASIC_ATTACK
};
static DC: Action = Action { plays: &[play(M1413, "14130130 AM_Attack03")], effect: READIES_ASCENDANT, ..ACTION };

static HA: Action = Action {
    plays: &[play(M1413, "1413070 AM_Skill01")],
    end_position: Midair,
    needs: &[Need::Least(Forte1, 10000.0), Need::Least(Forte2, 10000.0)],
    casts: &[(Forte1, -10000.0), (Forte2, -10000.0)],
    bullets: &[Bullet {
        at: At::Hit(10),
        on_hit: Some(|f| {
            if f.is_held(&HEAVENS_CLARITY) {
                f.apply_on(f.enemy(), &MINDLOCK, if f.is_held(&S2) { 6 } else { 3 });
            }
        }),
        every_hit: Some(|f| {
            let mindlock = f.enemy_stacks(&MINDLOCK);
            if f.is_held(&S3) {
                f.apply(&WORLD_IN_CHORUS, mindlock);
            }
            if f.is_held(&S6) {
                f.apply(&EXORCISING_SEAL, mindlock);
            }
        }),
        ..BULLET
    }],
    effect: Effect { at_cast: &[Change { gives: &[own(&EPHEMERAL_TRANSCENDENCE)], ..CHANGE }], ..BUFF },
    ..ACTION
};

static JUDGEMENT: Action = Action {
    plays: &[play(M1413, "1413060 AM_AttackSpecial02")],
    cast_position: Grounded,
    casts: &[(Forte1, 0.0)],
    bullets: &[Bullet {
        at: At::Frame(80),
        element: NONE,
        kind: NONE,
        subtype: NONE,
        at_hit: &[Change {
            when: Trigger::Not(&Trigger::Held(&EPHEMERAL_TRANSCENDENCE)),
            gains: &[(Forte1, 4500.0)],
            ..CHANGE
        }],
        ..BULLET
    }],
    ..ACTION
};
static BA4: Action =
    Action { plays: &[play(M1413, "1413040 AM_Attack04")], after: &[&BA3, &DC, &JUDGEMENT], ..BASIC_ATTACK };
static ASCENDANT: Action = Action {
    plays: &[play(M1413, "1413050 AM_AttackSpecial01")],
    input_priority: 1,
    after: &[&BA2, &BA3, &DC],
    cast_position: Grounded,
    holds: &[&ASCENDANT_READY],
    end_position: Midair,
    ..ACTION
};

const EPHEMERAL: Action = Action {
    input_priority: 3,
    holds: &[&EPHEMERAL_TRANSCENDENCE],
    end_position: Midair,
    node: Node::Forte,
    effect: Effect { stats: &[(MulMv, 100.0, ANY)], when: Trigger::If(|f| f.forte(1) < 10000.0), ..BUFF },
    ..BASIC_ATTACK
};
macro_rules! hits {
    ($(($at:literal, $mv:literal, $energy:literal, $concerto:literal, $offtune:literal, $forte1:literal)),* $(,)?) => {
        &[$(Bullet {
            at: At::Frame($at),
            mv: Some($mv),
            gives: &[
                (Energy, $energy),
                (Concerto, $concerto),
                (Offtune, $offtune),
                (Forte1, $forte1),
            ],
            ..BULLET
        }),*]
    };
}
static EPHEMERAL_TRANSCENDENCE1: Action = Action {
    element: AERO,
    kind: BASIC,
    scaling: Scaling::Atk,
    plays: &[play(M1413, "1413080 AM_AttackEX01")],
    also: &[Input::SwapIn],
    input_priority: 2,
    bullets: hits![
        (12, 4489.0, 81.0, 162.0, 2580.0, 1022.0),
        (16, 2245.0, 41.0, 81.0, 1290.0, 511.0),
        (19, 2245.0, 41.0, 81.0, 1290.0, 511.0),
    ],
    ..EPHEMERAL
};
static EPHEMERAL_TRANSCENDENCE2: Action = Action {
    element: AERO,
    kind: BASIC,
    scaling: Scaling::Atk,
    plays: &[play(M1413, "1413081 AM_AttackEX02")],
    after: &[&EPHEMERAL_TRANSCENDENCE1],
    bullets: hits![
        (14, 2311.0, 42.0, 83.0, 1328.0, 527.0),
        (17, 2311.0, 42.0, 83.0, 1328.0, 527.0),
        (20, 2311.0, 42.0, 83.0, 1328.0, 527.0),
        (26, 2311.0, 42.0, 83.0, 1328.0, 527.0),
        (29, 2311.0, 42.0, 83.0, 1328.0, 527.0),
    ],
    ..EPHEMERAL
};
static EPHEMERAL_TRANSCENDENCE3: Action = Action {
    element: AERO,
    kind: BASIC,
    scaling: Scaling::Atk,
    plays: &[play(M1413, "1413082 AM_AttackEX03")],
    after: &[&EPHEMERAL_TRANSCENDENCE2],
    bullets: hits![
        (10, 2088.0, 38.0, 75.0, 1200.0, 476.0),
        (20, 3132.0, 57.0, 113.0, 1800.0, 714.0),
        (30, 2088.0, 38.0, 75.0, 1200.0, 476.0),
        (40, 3132.0, 57.0, 113.0, 1800.0, 714.0),
        (50, 2088.0, 38.0, 75.0, 1200.0, 476.0),
    ],
    ..EPHEMERAL
};
static EPHEMERAL_TRANSCENDENCE4: Action = Action {
    element: AERO,
    kind: BASIC,
    scaling: Scaling::Atk,
    plays: &[play(M1413, "1413083 AM_AttackEX04")],
    after: &[&EPHEMERAL_TRANSCENDENCE3],
    bullets: hits![
        (10, 1810.0, 33.0, 65.0, 1040.0, 412.0),
        (23, 1810.0, 33.0, 65.0, 1040.0, 412.0),
        (32, 1810.0, 33.0, 65.0, 1040.0, 412.0),
        (43, 1810.0, 33.0, 65.0, 1040.0, 412.0),
        (61, 10856.0, 195.0, 390.0, 6240.0, 2472.0),
    ],
    ..EPHEMERAL
};
static EPHEMERAL_TRANSCENDENCE_DC: Action = Action {
    element: AERO,
    kind: BASIC,
    scaling: Scaling::Atk,
    plays: &[play(M1413, "14130131 AM_AttackEX04")],
    input_priority: 11,
    bullets: hits![
        (10, 2645.0, 48.0, 95.0, 1520.0, 603.0),
        (23, 2645.0, 48.0, 95.0, 1520.0, 603.0),
        (32, 2645.0, 48.0, 95.0, 1520.0, 603.0),
        (43, 2645.0, 48.0, 95.0, 1520.0, 603.0),
        (61, 15866.0, 285.0, 570.0, 9120.0, 3614.0),
    ],
    ..EPHEMERAL
};
static HEAVENS_RECKONING_EPHEMERAL_TRANSCENDENCE: Action = Action {
    node: Node::Forte,
    plays: &[play(M1413, "14130100 AM_Skill02")],
    input_priority: 1,
    end_position: Midair,
    needs: &[Need::Least(Forte1, 10000.0)],
    holds: &[&EPHEMERAL_TRANSCENDENCE],
    casts: &[(Forte1, -10000.0)],
    empties: &[Forte2],
    ..ACTION
};

static BILLOWS_BENEATH_HEAVEN: Action = Action {
    plays: &[play(M1413, "14130140 AM_Burst01")],
    end_position: Grounded,
    effect: Effect { at_cast: &[Change { gives: &[own(&HEAVENS_CLARITY)], ..CHANGE }], ..BUFF },
    ..ACTION
};
static TONALITY_SHIFT: Action = Action {
    plays: &[play(M1413, "14130150 AM_QTE")],
    end_position: Midair,
    effect: Effect { at_cast: &[Change { gives: &[own(&RESONANT_CHIME), own(&SWORD_FLIGHT)], ..CHANGE }], ..BUFF },
    ..ACTION
};
static JUQUE_PERDITION: Action = Action {
    name: named("Basic - Juque Perdition").note("S1"),
    node: Node::Normal,
    plays: &[play(M1413, "bullet 1413019001").apart()],
    ..ACTION
};
static LINGERING_SONG: Action = Action {
    name: named("Lingering Song"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    plays: &[play(M1413, "bullet 1413018001").apart()],
    ..ACTION
};
static STRINGBLADE_BREAK: Action = tune_break(
    120,
    100,
    &[
        break_hit(64, 64, 10000.0),
        break_hit(70, 64, 10000.0),
        break_hit(76, 64, 10000.0),
        break_hit(82, 64, 10000.0),
        break_hit(101, 101, 120000.0),
    ],
);

static MINDLOCK: Effect = Effect {
    name: "Qingxiao: Mindlock",
    rows: rows(&[buff(1413700407), buff(1413700408), buff(1413700409)]),
    max_stacks: 15,
    apply: Some(|f, row| row.add(Amp, mindlock_bonus(f), ANY)),
    ..BUFF
};
fn mindlock_bonus(f: &Fight) -> f64 {
    let pays = f.runs_any(&[
        &HA,
        &EPHEMERAL_TRANSCENDENCE1,
        &EPHEMERAL_TRANSCENDENCE2,
        &EPHEMERAL_TRANSCENDENCE3,
        &EPHEMERAL_TRANSCENDENCE4,
        &EPHEMERAL_TRANSCENDENCE_DC,
        &HEAVENS_RECKONING_EPHEMERAL_TRANSCENDENCE,
        &BILLOWS_BENEATH_HEAVEN,
    ]) || f.runs(&JUQUE_PERDITION) && f.is_held(&S6);
    let stacks = f.enemy_stacks(&MINDLOCK);
    let first = stacks.min(const { B1413.buff(1413700408).max_stacks });
    let (each, past) = const { (B1413.line(1413700408).1, B1413.line(1413700409).1) };
    if pays { each * first as f64 + past * (stacks - first) as f64 } else { 0.0 }
}
const INTERFERED_TO_MINDLOCK: Hook = |f| {
    let interfered = f.applied(&STRAIN_INTERFERED);
    if interfered > 0 {
        f.apply_on(f.enemy(), &MINDLOCK, interfered);
    }
};

static GATHERED_MIND: Effect = Effect {
    name: "Qingxiao: Gathered Mind",
    rows: rows(&[buff(1413700502), passive(1413700504), passive(1413700514)]),
    max_stacks: 15,
    duration: B1413.lasts(1413700502),
    on_hit: Some(|f| {
        if !f.runs(&TUNE_BREAK) || f.enemy_stacks(&STRAIN_SHIFTING) == 0 {
            return;
        }
        let s3 = f.stacks_on(f.member_of(&QINGXIAO_RESONATOR), &S3) > 0;
        f.apply_on(f.enemy(), &STRAIN_INTERFERED, if s3 { 2 } else { 1 });
        f.revoke_on(f.team(), &GATHERED_MIND);
    }),
    ..BUFF
};
static RESONANT_CHIME: Effect = Effect {
    name: "Qingxiao: Resonant Chime",
    rows: rows(&[buff(1413700602), buff(1413700010)]),
    at_cast: &[Change {
        when: Trigger::All(&[Trigger::Action(&[&JUDGEMENT]), Trigger::Not(&Trigger::Held(&EPHEMERAL_TRANSCENDENCE))]),
        gains: &[(Forte1, 3000.0)],
        ..CHANGE
    }],
    lost_at_cast: Trigger::Action(&[&JUDGEMENT]),
    ..BUFF
};
static HEAVENS_CLARITY: Effect = Effect {
    name: "Qingxiao: Heaven's Clarity",
    rows: rows(&[buff(1413700412)]),
    lost_at_end: RUNS_RECKONING,
    at_cast: &[Change { when: Trigger::Action(&[&HA]), gives: &[own(&RECKONING_ENHANCED)], ..CHANGE }],
    on_hit: Some(|f| {
        if f.runs_any(&[&BA1, &BA2, &BA3, &BA4, &MA1, &MA2, &MA3, &MA3_SKILL, &DC, &ASCENDANT])
            && let Some(hit) = f.hit()
        {
            f.gain(&[(Forte1, hit.gives[Forte1].max(0.0)), (Forte2, hit.gives[Forte2].max(0.0))]);
        }
    }),
    ..BUFF
};
const RUNS_RECKONING: Trigger = Trigger::Action(&[&HEAVENS_RECKONING_EPHEMERAL_TRANSCENDENCE]);
static RECKONING_ENHANCED: Effect = Effect {
    name: "Qingxiao: Heaven's Reckoning Enhancement",
    rows: rows(&[buff(1413700413)]),
    lost_on_swap: true,
    stats: &[(MulMv, 100.0, ANY)],
    when: RUNS_RECKONING,
    on_hit: Some(|f| {
        if f.runs(&HEAVENS_RECKONING_EPHEMERAL_TRANSCENDENCE)
            && let Some(hit) = f.hit()
        {
            f.gain(&[(Offtune, 19.0 * hit.gives[Offtune])]);
        }
    }),
    lost_at_end: RUNS_RECKONING,
    ..BUFF
};

static INHERENT_1: Effect = Effect {
    name: "Inherent: Sea of Thought, World of Dust",
    rows: rows(&[passive(1413700421), passive(1413700507)]),
    at_start: &[Change { gives: &[team(&GATHERED_MIND), enemy(&MINDLOCK)], ..CHANGE }],
    ..PIECE
};
static INHERENT_2: Effect = Effect {
    name: "Inherent: To Know, To Banish",
    rows: rows(&[buff(1413700551), buff(1413700552), buff(1413700405)]),
    every_hit: Some(INTERFERED_TO_MINDLOCK),
    apply: Some(|f, row| row.add(DmgBonus, mindlock_bonus(f), ANY)),
    ..PIECE
};

const SPENDS_SEALS: &[&Action] = &[
    &BA1,
    &BA2,
    &BA3,
    &BA4,
    &MA1,
    &MA2,
    &MA3,
    &MA3_SKILL,
    &EPHEMERAL_TRANSCENDENCE1,
    &EPHEMERAL_TRANSCENDENCE2,
    &EPHEMERAL_TRANSCENDENCE3,
    &EPHEMERAL_TRANSCENDENCE4,
];
static S1: Effect = Effect {
    name: "Qingxiao S1: Like Clouds That Meet and Drift Apart",
    rows: rows(&[buff(1413701102), buff(1413701605), buff(1413701606), buff(1413701607), buff(1413701610)]),
    at_start: &[Change { gives: &[own(&EXORCISING_SEAL).n(25)], ..CHANGE }],
    on_after_hit: Some(|f| {
        let seals = f.stacks_of(&EXORCISING_SEAL);
        if seals > 0 && f.runs_any(SPENDS_SEALS) {
            f.queue(&JUQUE_PERDITION);
            f.remove(&EXORCISING_SEAL, seals);
            f.apply(&SPENT_SEAL, seals);
        }
    }),
    ..B1413.buff(1413701102).worn()
};
static EXORCISING_SEAL: Effect =
    Effect { name: "Qingxiao S1: Exorcising Seal", rows: rows(&[buff(1413701604)]), max_stacks: 25, ..BUFF };
static SPENT_SEAL: Effect = Effect {
    name: "Qingxiao S1: Exorcising Seal (spent)",
    rows: rows(&[buff(1413701614)]),
    max_stacks: 25,
    duration: B1413.lasts(1413701614),
    stats: &[B1413.line(1413701614)],
    per_stack: true,
    when: Trigger::Action(&[&JUQUE_PERDITION]),
    ..BUFF
};
static S2: Effect = Effect {
    name: "Qingxiao S2: Like Petals That Fall Without a Sound",
    rows: rows(&[sequence(2), buff(1413701202), buff(1413701303)]),
    on_start: Some(|f| f.raise_max(&MINDLOCK, 10)),
    when: Trigger::Action(&[&HA]),
    ..B1413.buff(sequence(2)).worn()
};
static S3: Effect = Effect {
    name: "Qingxiao S3: Dreams Fade, Sword Abides",
    when: Trigger::Action(&[&BILLOWS_BENEATH_HEAVEN]),
    ..B1413.buff(1413701301).worn()
};
static WORLD_IN_CHORUS: Effect = Effect {
    name: "Qingxiao S3: World in Chorus",
    rows: rows(&[buff(1413701204)]),
    lost_at_cast: Trigger::Action(&[&HA]),
    max_stacks: 25,
    apply: Some(|f, row| {
        if f.runs(&HEAVENS_RECKONING_EPHEMERAL_TRANSCENDENCE)
            && let Some(hit) = f.hit()
        {
            row.add(AddMv, 0.03 * hit.mv * f.stacks as f64, ANY);
        }
    }),
    lost_at_end: RUNS_RECKONING,
    ..BUFF
};
static S4: Effect = Effect {
    name: "Qingxiao S4: Wherever the Road Leads, Side by Side",
    rows: rows(&[buff(1413701401)]),
    every_hit: Some(|f| {
        if f.applied_by(&STRAIN_SHIFTING, f.active) > 0 {
            f.apply_on(f.active, &SIDE_BY_SIDE, 1);
        }
    }),
    ..PIECE
};
static SIDE_BY_SIDE: Effect =
    Effect { name: "Qingxiao S4: Wherever the Road Leads, Side by Side", ..B1413.buff(1413701402) };
static S5: Effect = Effect {
    name: "Qingxiao S5: Cold Steel That Longs to Warm the Snow",
    when: Trigger::Action(&[&JUDGEMENT]),
    ..B1413.buff(sequence(5)).worn()
};
static S6: Effect = Effect {
    name: "Qingxiao S6: Cleanse This Tarnished Age, Till All Runs Clear",
    rows: rows(&[buff(1413701601), buff(1413701602)]),
    stats: &[B1413.line(1413701601)],
    when: Trigger::Action(&[
        &HA,
        &HEAVENS_RECKONING_EPHEMERAL_TRANSCENDENCE,
        &BILLOWS_BENEATH_HEAVEN,
        &JUQUE_PERDITION,
    ]),
    converts: &[Convert { per: 0.2 * STRAIN_CONVERT.per, ..STRAIN_CONVERT }],
    ..PIECE
};

static QINGXIAO_STRAIN_PAYOUT: Effect = Effect { rows: rows(&[buff(1413700101)]), ..STRAIN_PAYOUT };
pub static QINGXIAO_RESONATOR: Resonator = Resonator {
    effect: Effect {
        name: "Qingxiao",
        on_start: Some(|f| f.raise_max(&STRAIN_INTERFERED, 1)),
        at_start: &[Change {
            gives: &[own(&QINGXIAO_STRAIN_PAYOUT), own(&HEAVENS_CLARITY), enemy(&TUNE_SHIFTABLE)],
            ..CHANGE
        }],
        on_hit: Some(|f| {
            if !matches!(f.press.cast, Cast::None | Cast::Echo) {
                lay_shifting(f, &STRAIN_SHIFTING);
            }
        }),
        every_hit: Some(INTERFERED_TO_MINDLOCK),
        at_cast: &[Change {
            when: Trigger::All(&[
                Trigger::If(|f| f.me().position == Midair),
                Trigger::Any(&[
                    Trigger::Cast(&[Cast::AirDodge]),
                    Trigger::Action(&[
                        &MA1,
                        &MA2,
                        &EPHEMERAL_TRANSCENDENCE1,
                        &EPHEMERAL_TRANSCENDENCE2,
                        &EPHEMERAL_TRANSCENDENCE3,
                        &EPHEMERAL_TRANSCENDENCE4,
                    ]),
                    Trigger::Action(&[&EPHEMERAL_TRANSCENDENCE_DC, &HA, &HEAVENS_RECKONING_EPHEMERAL_TRANSCENDENCE]),
                ]),
            ]),
            gives: &[own(&SWORD_FLIGHT)],
            ..CHANGE
        }],
        ..PIECE
    },
    ..resonator!(1413, "Qingxiao")
};

pub static QINGXIAO: Loadout = Loadout {
    id: 14131,
    resonator: &QINGXIAO_RESONATOR,
    weapons: &[&GLINT_OF_CLOUDS, &EMERALD_OF_GENESIS, &LASER_SHEARER, &RED_SPRING, &LUMINGLOSS, &FEATHER_EDGE],
    sets: &[
        five(&CALAMITY_EFFIGY_MAINSLOT, &HEART_OF_EVILS_PURGE),
        five(&NM_KELPIE_MAINSLOT, &WINDWARD).requires(&[
            &CARTETHYIA_RESONATOR,
            &CIACCONA_RESONATOR,
            &ROVER_AERO_RESONATOR,
        ]),
    ],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Aero3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::AtkPct, Sub::FlatAtk, Sub::Heavy, Sub::Liberation]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::FlatAtk, Sub::Heavy, Sub::Liberation, Sub::Basic])
    },
    rotations: |_| {
        let extended_by = |more: Vec<Word>| {
            let to_reckoning = rotation![
                START_LAST,
                BA1.no_skip(),
                BILLOWS_BENEATH_HEAVEN,
                BA1,
                BA2,
                BA3,
                CALAMITY_EFFIGY.insta(),
                SWAP,
                TONALITY_SHIFT,
                MA1,
                MA3_SKILL,
                JUDGEMENT,
                HA,
                EPHEMERAL_TRANSCENDENCE1,
                EPHEMERAL_TRANSCENDENCE2,
                EPHEMERAL_TRANSCENDENCE3,
                EPHEMERAL_TRANSCENDENCE4,
            ];
            let from_reckoning = rotation![
                HEAVENS_RECKONING_EPHEMERAL_TRANSCENDENCE,
                BILLOWS_BENEATH_HEAVEN,
                BA1,
                BA2,
                BA3,
                BA4.hit(1),
                CALAMITY_EFFIGY.insta(),
                LINGERING_SONG,
            ];
            [to_reckoning, more, from_reckoning].concat()
        };
        vec![
            extended_by(vec![]),
            extended_by(rotation![EPHEMERAL_TRANSCENDENCE1, EPHEMERAL_TRANSCENDENCE2]),
            // rotation![
            //     START_LAST,
            //     BA1,
            //     BILLOWS_BENEATH_HEAVEN,
            //     CALAMITY_EFFIGY.insta(),
            //     SWAP,
            //     TONALITY_SHIFT,
            //     MA1,
            //     MA2,
            //     MA3,
            //     BA3,
            //     BA4,
            //     JUDGEMENT,
            //     HA,
            //     EPHEMERAL_TRANSCENDENCE1,
            //     EPHEMERAL_TRANSCENDENCE2,
            //     EPHEMERAL_TRANSCENDENCE3,
            //     EPHEMERAL_TRANSCENDENCE4,
            //     EPHEMERAL_TRANSCENDENCE1,
            //     EPHEMERAL_TRANSCENDENCE2,
            //     HEAVENS_RECKONING_EPHEMERAL_TRANSCENDENCE,
            //     BILLOWS_BENEATH_HEAVEN,
            //     BA1,
            //     BA2,
            //     BA3.hit(1),
            //     CALAMITY_EFFIGY.insta(),
            //     LINGERING_SONG,
            // ],
        ]
    },
    ..LOADOUT
};
