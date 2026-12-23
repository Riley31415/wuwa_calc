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

const QINGXIAO_ACTION: Action = Action { element: AERO, scaling: Scaling::Atk, ..ACTION };
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..QINGXIAO_ACTION };
const GROUNDED: Option<Position> = Some(Position::Grounded);
const MIDAIR: Option<Position> = Some(Position::Midair);

static EPHEMERAL_TRANSCENDENCE: Gear = Gear { name: "Qingxiao: Ephemeral Transcendence", ..BUFF };
static ASCENDANT_READY: Gear = Gear {
    name: "Qingxiao: Severing Note: Ascendant Ready",
    lost_on: Some(Trigger::Not(&Trigger::Action(&[&BA2, &BA3, &DC]))),
    ..BUFF
};
const READIES_ASCENDANT: Gear = Gear { at_cast: &[Change { gives: &[own(&ASCENDANT_READY)], ..CHANGE }], ..BUFF };

static BA1: Action = Action {
    label: "Stringblade 1",
    plays: &[play(M1413, "1413010 AM_Attack01")],
    cast_position: GROUNDED,
    lacks: &[&EPHEMERAL_TRANSCENDENCE],
    also: &[Input::SwapIn],
    input_priority: None,
    ..BASIC_ATTACK
};
static BA2: Action = Action {
    label: "Stringblade 2",
    plays: &[play(M1413, "1413020 AM_Attack02")],
    after: &[&BA1],
    gear: READIES_ASCENDANT,
    ..BASIC_ATTACK
};
static MA1: Action = Action {
    label: "Stringblade 1",
    plays: &[play(M1413, "14130111 AM_AirAttack01")],
    cast_position: MIDAIR,
    input_priority: None,
    ..BASIC_ATTACK
};
static MA2: Action = Action {
    label: "Stringblade 2",
    plays: &[play(M1413, "14130112 AM_AttackEX01")],
    after: &[&MA1],
    cast_position: MIDAIR,
    ..BASIC_ATTACK
};
static MA3: Action = Action {
    label: "Stringblade 3",
    plays: &[play(M1413, "14130113 AM_AirAttack02_2"), play(M1413, "14130113 AM_AirAttack02_End midair")],
    after: &[&MA2],
    cast_position: MIDAIR,
    end_position: GROUNDED,
    ..BASIC_ATTACK
};
static MA3_SKILL: Action = Action {
    label: "Stringblade 3 (Skill)",
    plays: &[play(M1413, "14130114 AM_AirAttack02_2"), play(M1413, "14130114 AM_AirAttack02_End midair")],
    input: Some(Input::Skill),
    input_priority: Some(0),
    cast_position: MIDAIR,
    end_position: GROUNDED,
    ..BASIC_ATTACK
};
static PLUNGE: Action = Action {
    label: "Plunging Attack",
    plays: &[play(M1413, "14130110 AM_AirAttack_End midair")],
    input: Some(Input::Jump),
    also: &[Input::SwapIn],
    input_priority: None,
    cast_position: MIDAIR,
    end_position: GROUNDED,
    ..BASIC_ATTACK
};
static BA3: Action = Action {
    label: "Stringblade 3",
    plays: &[play(M1413, "1413030 AM_Attack03")],
    after: &[&BA2, &MA3, &MA3_SKILL, &PLUNGE, &TUNE_BREAK],
    gear: READIES_ASCENDANT,
    ..BASIC_ATTACK
};
static DC: Action = Action {
    label: "Stringblade",
    cast: Cast::DodgeCounter,
    plays: &[play(M1413, "1413030 AM_Attack03 极限闪避反击")],
    gear: READIES_ASCENDANT,
    ..QINGXIAO_ACTION
};

static STRINGBLADE_HEAVY: Action = Action {
    label: "Stringblade",
    cast: Cast::Heavy,
    plays: &[play(M1413, "1413070 AM_Skill01")],
    end_position: MIDAIR,
    needs: &[Need::Least(Bar::Forte1, 10000.0), Need::Least(Bar::Forte2, 10000.0)],
    casts: &[(Kind::Forte1, -10000.0), (Kind::Forte2, -10000.0)],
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
    gear: Gear { at_cast: &[Change { gives: &[own(&EPHEMERAL_TRANSCENDENCE)], ..CHANGE }], ..BUFF },
    ..QINGXIAO_ACTION
};

static JUDGEMENT: Action = Action {
    label: "Severing Note: Judgement",
    cast: Cast::Skill,
    plays: &[play(M1413, "1413060 AM_AttackSpecial02")],
    cast_position: GROUNDED,
    casts: &[(Kind::Forte1, 0.0)],
    bullets: &[Bullet {
        at: At::Frame(80),
        element: Some(ANY),
        kind: Some(ANY),
        subtype: Some(ANY),
        gives: &[(Kind::Forte1, 4500.0)],
        ..BULLET
    }],
    ..QINGXIAO_ACTION
};
static BA4: Action = Action {
    label: "Stringblade 4",
    plays: &[play(M1413, "1413040 AM_Attack04")],
    after: &[&BA3, &DC, &JUDGEMENT],
    ..BASIC_ATTACK
};
static ASCENDANT: Action = Action {
    label: "Severing Note: Ascendant",
    cast: Cast::Skill,
    plays: &[play(M1413, "1413050 AM_AttackSpecial01")],
    input_priority: Some(1),
    after: &[&BA2, &BA3, &DC],
    cast_position: GROUNDED,
    holds: &[&ASCENDANT_READY],
    end_position: MIDAIR,
    ..QINGXIAO_ACTION
};

const EPHEMERAL: Action = Action {
    input_priority: Some(3),
    holds: &[&EPHEMERAL_TRANSCENDENCE],
    end_position: MIDAIR,
    node: Node::Forte,
    gear: Gear { stats: &[(MulMv, 100.0, ANY)], when: Trigger::If(|f| f.forte(1) < 10000.0), ..BUFF },
    ..BASIC_ATTACK
};
macro_rules! hits {
    ($(($at:literal, $mv:literal, $energy:literal, $concerto:literal, $offtune:literal, $forte1:literal)),* $(,)?) => {
        &[$(Bullet {
            at: At::Frame($at),
            mv: Some($mv),
            gives: &[
                (Kind::Energy, $energy),
                (Kind::Concerto, $concerto),
                (Kind::Offtune, $offtune),
                (Kind::Forte1, $forte1),
            ],
            ..BULLET
        }),*]
    };
}
static EPHEMERAL1: Action = Action {
    label: "Ephemeral Transcendence 1",
    plays: &[play(M1413, "1413080 AM_AttackEX01")],
    also: &[Input::SwapIn],
    input_priority: Some(2),
    bullets: hits![
        (12, 4489.0, 81.0, 162.0, 2580.0, 1022.0),
        (16, 2245.0, 41.0, 81.0, 1290.0, 511.0),
        (19, 2245.0, 41.0, 81.0, 1290.0, 511.0),
    ],
    ..EPHEMERAL
};
static EPHEMERAL2: Action = Action {
    label: "Ephemeral Transcendence 2",
    plays: &[play(M1413, "1413081 AM_AttackEX02")],
    after: &[&EPHEMERAL1],
    bullets: hits![
        (14, 2311.0, 42.0, 83.0, 1328.0, 527.0),
        (17, 2311.0, 42.0, 83.0, 1328.0, 527.0),
        (20, 2311.0, 42.0, 83.0, 1328.0, 527.0),
        (26, 2311.0, 42.0, 83.0, 1328.0, 527.0),
        (29, 2311.0, 42.0, 83.0, 1328.0, 527.0),
    ],
    ..EPHEMERAL
};
static EPHEMERAL3: Action = Action {
    label: "Ephemeral Transcendence 3",
    plays: &[play(M1413, "1413082 AM_AttackEX03")],
    after: &[&EPHEMERAL2],
    bullets: hits![
        (10, 2088.0, 38.0, 75.0, 1200.0, 476.0),
        (20, 3132.0, 57.0, 113.0, 1800.0, 714.0),
        (30, 2088.0, 38.0, 75.0, 1200.0, 476.0),
        (40, 3132.0, 57.0, 113.0, 1800.0, 714.0),
        (50, 2088.0, 38.0, 75.0, 1200.0, 476.0),
    ],
    ..EPHEMERAL
};
static EPHEMERAL4: Action = Action {
    label: "Ephemeral Transcendence 4",
    plays: &[play(M1413, "1413083 AM_AttackEX04")],
    after: &[&EPHEMERAL3],
    bullets: hits![
        (10, 1810.0, 33.0, 65.0, 1040.0, 412.0),
        (23, 1810.0, 33.0, 65.0, 1040.0, 412.0),
        (32, 1810.0, 33.0, 65.0, 1040.0, 412.0),
        (43, 1810.0, 33.0, 65.0, 1040.0, 412.0),
        (61, 10856.0, 195.0, 390.0, 6240.0, 2472.0),
    ],
    ..EPHEMERAL
};
static EPHEMERAL_DODGE_COUNTER: Action = Action {
    label: "Ephemeral Transcendence",
    cast: Cast::DodgeCounter,
    plays: &[play(M1413, "1413083 AM_AttackEX04")],
    input_priority: Some(11),
    bullets: hits![
        (10, 2645.0, 48.0, 95.0, 1520.0, 603.0),
        (23, 2645.0, 48.0, 95.0, 1520.0, 603.0),
        (32, 2645.0, 48.0, 95.0, 1520.0, 603.0),
        (43, 2645.0, 48.0, 95.0, 1520.0, 603.0),
        (61, 15866.0, 285.0, 570.0, 9120.0, 3614.0),
    ],
    ..EPHEMERAL
};
static HEAVENS_RECKONING: Action = Action {
    label: "Heaven's Reckoning",
    cast: Cast::Heavy,
    node: Node::Forte,
    plays: &[play(M1413, "14130100 AM_Skill02")],
    end_position: MIDAIR,
    needs: &[Need::Least(Bar::Forte1, 10000.0)],
    holds: &[&EPHEMERAL_TRANSCENDENCE],
    casts: &[(Kind::Forte1, -10000.0)],
    empties: [false, true, false],
    gear: Gear {
        at_cast: &[Change { takes: &[own(&HEAVENS_CLARITY), own(&EPHEMERAL_TRANSCENDENCE)], ..CHANGE }],
        ..BUFF
    },
    ..QINGXIAO_ACTION
};

static BILLOWS_BENEATH_HEAVEN: Action = Action {
    label: "Billows Beneath Heaven",
    cast: Cast::Liberation,
    plays: &[play(M1413, "14130140 AM_Burst01")],
    end_position: GROUNDED,
    gear: Gear { at_cast: &[Change { gives: &[own(&HEAVENS_CLARITY)], ..CHANGE }], ..BUFF },
    ..QINGXIAO_ACTION
};
static TONALITY_SHIFT: Action = Action {
    label: "Tonality Shift",
    cast: Cast::Intro,
    plays: &[play(M1413, "14130150 AM_QTE")],
    end_position: MIDAIR,
    gear: Gear { at_cast: &[Change { gives: &[own(&RESONANT_CHIME)], ..CHANGE }], ..BUFF },
    ..QINGXIAO_ACTION
};
static JUQUE_PERDITION: Action = Action {
    label: "Basic - Juque Perdition (S1)",
    kind: Some(BASIC),
    node: Node::Normal,
    bullets: &[Bullet { mv: Some(40000.0), ..BULLET }],
    gear: Gear {
        apply: Some(|f, row| row.add(DamageReduce, -4.0 * f.stacks_of(&EXORCISING_SEAL) as f64, ANY)),
        at_end: &[Change { takes: &[own(&EXORCISING_SEAL)], ..CHANGE }],
        ..BUFF
    },
    ..QINGXIAO_ACTION
};
static LINGERING_SONG: Action = Action {
    label: "Lingering Song",
    cast: Cast::Outro,
    kind: Some(OUTRO),
    end_skill: Some(0),
    bullets: &[Bullet { mv: Some(80000.0), ..BULLET }],
    ..QINGXIAO_ACTION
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

static MINDLOCK: Gear = Gear {
    name: "Qingxiao: Mindlock",
    max_stacks: 15,
    apply: Some(|f, row| row.add(Amp, mindlock_bonus(f), ANY)),
    ..BUFF
};
fn mindlock_bonus(f: &Fight) -> f64 {
    let pays = f.runs_any(&[
        &STRINGBLADE_HEAVY,
        &EPHEMERAL1,
        &EPHEMERAL2,
        &EPHEMERAL3,
        &EPHEMERAL4,
        &EPHEMERAL_DODGE_COUNTER,
        &HEAVENS_RECKONING,
        &BILLOWS_BENEATH_HEAVEN,
    ]) || f.runs(&JUQUE_PERDITION) && f.is_held(&S6);
    let stacks = f.enemy_stacks(&MINDLOCK);
    if pays { (2 * stacks + 5 * stacks.min(7)) as f64 } else { 0.0 }
}
const INTERFERED_TO_MINDLOCK: Hook = |f| {
    let interfered = f.applied(&STRAIN_INTERFERED);
    if interfered > 0 {
        f.apply_on(f.enemy(), &MINDLOCK, interfered);
    }
};

static GATHERED_MIND: Gear = Gear {
    name: "Qingxiao: Gathered Mind",
    max_stacks: 15,
    duration: Duration::Frames(60 * 30),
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
static RESONANT_CHIME: Gear = Gear {
    name: "Qingxiao: Resonant Chime",
    at_cast: &[Change {
        when: Trigger::Action(&[&JUDGEMENT]),
        takes: &[own(&RESONANT_CHIME)],
        gains: Some(Gain { forte: [3000.0, 0.0, 0.0], ..GAIN }),
        ..CHANGE
    }],
    ..BUFF
};
static HEAVENS_CLARITY: Gear = Gear {
    name: "Qingxiao: Heaven's Clarity",
    grants: &[Change { when: Trigger::Action(&[&STRINGBLADE_HEAVY]), gives: &[own(&RECKONING_ENHANCED)], ..CHANGE }],
    on_hit: Some(|f| {
        if f.runs_any(&[&BA1, &BA2, &BA3, &BA4, &MA1, &MA2, &MA3, &MA3_SKILL, &DC, &ASCENDANT])
            && let Some(hit) = f.hit()
        {
            f.add_gain(&Gain { forte: [hit.gives[2].max(0.0), hit.gives[3].max(0.0), 0.0], ..GAIN });
        }
    }),
    ..BUFF
};
const RUNS_RECKONING: Trigger = Trigger::Action(&[&HEAVENS_RECKONING]);
static RECKONING_ENHANCED: Gear = Gear {
    name: "Qingxiao: Heaven's Reckoning Enhancement",
    lost_on_swap: true,
    stats: &[(MulMv, 100.0, ANY)],
    when: RUNS_RECKONING,
    on_hit: Some(|f| {
        if f.runs(&HEAVENS_RECKONING)
            && let Some(hit) = f.hit()
        {
            f.add_gain(&Gain { offtune: 19.0 * hit.gives[5], ..GAIN });
        }
    }),
    lost_after: Some(RUNS_RECKONING),
    ..BUFF
};

static INHERENT_1: Gear = Gear {
    name: "Inherent: Sea of Thought, World of Dust",
    at_start: &[Change { gives: &[team(&GATHERED_MIND), enemy(&MINDLOCK)], ..CHANGE }],
    ..PIECE
};
static INHERENT_2: Gear = Gear {
    name: "Inherent: To Know, To Banish",
    every_hit: Some(INTERFERED_TO_MINDLOCK),
    apply: Some(|f, row| row.add(DmgBonus, mindlock_bonus(f), ANY)),
    ..PIECE
};

static S1: Gear = Gear {
    name: "Qingxiao S1: Like Clouds That Meet and Drift Apart",
    stats: &[(CritRate, 16.0, ANY)],
    at_start: &[Change { gives: &[own(&EXORCISING_SEAL).n(25)], ..CHANGE }],
    at_hit: &[Change {
        when: Trigger::All(&[
            Trigger::Held(&EXORCISING_SEAL),
            Trigger::Action(&[
                &BA1,
                &BA2,
                &BA3,
                &BA4,
                &MA1,
                &MA2,
                &MA3,
                &MA3_SKILL,
                &EPHEMERAL1,
                &EPHEMERAL2,
                &EPHEMERAL3,
                &EPHEMERAL4,
            ]),
        ]),
        plays: &[&JUQUE_PERDITION],
        ..CHANGE
    }],
    ..PIECE
};
static EXORCISING_SEAL: Gear = Gear { name: "Qingxiao S1: Exorcising Seal", max_stacks: 25, ..BUFF };
static S2: Gear = Gear {
    name: "Qingxiao S2: Like Petals That Fall Without a Sound",
    on_start: Some(|f| f.raise_max(&MINDLOCK, 10)),
    stats: &[(MulMv, 40.0, ANY)],
    when: Trigger::Action(&[&STRINGBLADE_HEAVY]),
    ..PIECE
};
static S3: Gear = Gear {
    name: "Qingxiao S3: Dreams Fade, Sword Abides",
    stats: &[(CritDmg, 100.0, ANY)],
    when: Trigger::Action(&[&BILLOWS_BENEATH_HEAVEN]),
    ..PIECE
};
static WORLD_IN_CHORUS: Gear = Gear {
    name: "Qingxiao S3: World in Chorus",
    max_stacks: 25,
    apply: Some(|f, row| {
        if f.runs(&HEAVENS_RECKONING)
            && let Some(hit) = f.hit()
        {
            row.add(AddMv, 0.03 * hit.mv * f.stacks as f64, ANY);
        }
    }),
    lost_after: Some(RUNS_RECKONING),
    ..BUFF
};
static S4: Gear = Gear {
    name: "Qingxiao S4: Wherever the Road Leads, Side by Side",
    every_hit: Some(|f| {
        if f.applied_by(&STRAIN_SHIFTING, f.active) > 0 {
            f.apply_on(f.active, &SIDE_BY_SIDE, 1);
        }
    }),
    ..PIECE
};
static SIDE_BY_SIDE: Gear = Gear {
    name: "Qingxiao S4: Wherever the Road Leads, Side by Side",
    duration: Duration::Frames(60 * 8),
    stats: &[(BonusAtk, 20.0, ANY)],
    ..BUFF
};
static S5: Gear = Gear {
    name: "Qingxiao S5: Cold Steel That Longs to Warm the Snow",
    stats: &[(MulMv, 100.0, ANY)],
    when: Trigger::Action(&[&JUDGEMENT]),
    ..PIECE
};
static S6: Gear = Gear {
    name: "Qingxiao S6: Cleanse This Tarnished Age, Till All Runs Clear",
    stats: &[(DamageReduce, -40.0, ANY)],
    when: Trigger::Action(&[&STRINGBLADE_HEAVY, &HEAVENS_RECKONING, &BILLOWS_BENEATH_HEAVEN, &JUQUE_PERDITION]),
    convert_late: Some(|f, row| {
        if !f.is_type(BREAK) {
            row.add(UniqueAmp2, 0.2 * 0.12 * row.get(TBB) * f.enemy_stacks(&STRAIN_INTERFERED) as f64, ANY);
        }
    }),
    ..PIECE
};

static TALENTS: Gear =
    Gear { name: "Qingxiao: Talents", stats: &[(BonusAtk, 11.9999997, ANY), (CritDmg, 16.0, ANY)], ..PIECE };
static QINGXIAO_STRAIN_PAYOUT: Gear = STRAIN_PAYOUT;
pub static QINGXIAO_RESONATOR: Resonator = Resonator {
    id: 1413,
    name: "Qingxiao",
    element: AERO,
    weapon: WeaponType::Sword,
    body: Body::FemaleXL,
    stats: &[(BaseHp, 10300.0, ANY), (BaseAtk, 462.5, ANY), (BaseDef, 1112.2202, ANY), (TBB, 10.0, ANY)],
    gear: Gear {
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
        ..PIECE
    },
    talent: &TALENTS,
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 12500.0,
    max_forte: [10000.0, 10000.0, 0.0],
    actions: &[
        &BA1,
        &BA2,
        &BA3,
        &BA4,
        &MA1,
        &MA2,
        &MA3,
        &MA3_SKILL,
        &PLUNGE,
        &DC,
        &STRINGBLADE_HEAVY,
        &JUDGEMENT,
        &ASCENDANT,
        &EPHEMERAL1,
        &EPHEMERAL2,
        &EPHEMERAL3,
        &EPHEMERAL4,
        &EPHEMERAL_DODGE_COUNTER,
        &HEAVENS_RECKONING,
        &BILLOWS_BENEATH_HEAVEN,
        &TONALITY_SHIFT,
        &LINGERING_SONG,
        &STRINGBLADE_BREAK,
    ],
    ..RESONATOR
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
                STRINGBLADE_HEAVY,
                EPHEMERAL1,
                EPHEMERAL2,
                EPHEMERAL3,
                EPHEMERAL4,
            ];
            let from_reckoning = rotation![
                HEAVENS_RECKONING,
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
            extended_by(rotation![EPHEMERAL1, EPHEMERAL2]),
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
            //     STRINGBLADE_HEAVY,
            //     EPHEMERAL1,
            //     EPHEMERAL2,
            //     EPHEMERAL3,
            //     EPHEMERAL4,
            //     EPHEMERAL1,
            //     EPHEMERAL2,
            //     HEAVENS_RECKONING,
            //     BILLOWS_BENEATH_HEAVEN,
            //     BA1,
            //     BA2,
            //     BA3.hit(1),
            //     CALAMITY_EFFIGY.insta(),
            //     LINGERING_SONG,
            // ],
        ]
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
