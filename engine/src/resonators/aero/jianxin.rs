use crate::echoes::jinzhou::{HERON, HERON_MAINSLOT, MOONLIT_CLOUDS};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::standard::MARCATO_R5;

const JIANXIN_ACTION: Action = Action { element: AERO, scaling: Scaling::Atk, ..ACTION };
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, input_priority: 1, ..JIANXIN_ACTION };

static BA1: Action = Action {
    label: "Fengyiquan 1",
    plays: &[play(M1405, "1405001 AM_Attack01")],
    cast_position: Grounded,
    input_priority: 0,
    ..BASIC_ATTACK
};
static BA2: Action =
    Action { label: "Fengyiquan 2", plays: &[play(M1405, "1405002 AM_Attack02")], after: &[&BA1], ..BASIC_ATTACK };
static BA2_SWAP_IN: Action = Action {
    label: "Fengyiquan 2",
    plays: &[play(M1405, "1405021 AM_Switch_Skill")],
    cast_position: Grounded,
    input: Input::SwapIn,
    form_of: Some(&BA2),
    input_priority: 0,
    ..BASIC_ATTACK
};
static BA3: Action =
    Action { label: "Fengyiquan 3", plays: &[play(M1405, "1405003 AM_Attack03")], after: &[&BA2, &DC], ..BASIC_ATTACK };
static BA4: Action =
    Action { label: "Fengyiquan 4", plays: &[play(M1405, "1405004 AM_Attack04")], after: &[&BA3], ..BASIC_ATTACK };
static HA: Action =
    Action { label: "Fengyiquan", cast: Cast::Heavy, plays: &[play(M1405, "1405005 AM_Attack06")], ..JIANXIN_ACTION };
const MA_DEF: Action = Action {
    label: "Fengyiquan Plunge",
    cast: Cast::Basic,
    plays: &[play(M1405, "1405014 AM_AirAttack_End midair")],
    cast_position: Midair,
    end_position: Grounded,
    ..JIANXIN_ACTION
};
static MA: Action = MA_DEF;
static MA_SWAP_IN: Action = Action { input: Input::SwapIn, form_of: Some(&MA), ..MA_DEF };
static DC: Action = Action {
    label: "Fengyiquan",
    cast: Cast::DodgeCounter,
    plays: &[play(M1405, "1405017 AM_Limit_Attack")],
    ..JIANXIN_ACTION
};

static CALMING_AIR_CD: Cooldown = Cooldown { frames: 60 * 12, charges: 1, upgrade: Some((&S2, 60 * 12, 2)) };
const ON_CONCERTO: &[Bullet] = &[Bullet { at: At::Effect(Concerto), ..BULLET }];
static CHI_PARRY: Action = Action {
    label: "Calming Air: Chi Parry",
    cast: Cast::Skill,
    plays: &[play(M1405, "1405011 AM_Skill01_4")],
    bullets: ON_CONCERTO,
    shared_cooldown: Some(&CALMING_AIR_CD),
    ..JIANXIN_ACTION
};
// static CHI_COUNTER: Action = Action {
//     label: "Calming Air: Chi Counter",
//     cast: Cast::Skill,
//     node: Node::Skill,
//     kind: SKILL,
//     cast_priority: 4,
//     bullets: &[Bullet {
//         at: At::Frame(0),
//         mv: Some(33460.0),
//         gives: &[(Energy, 400.0), (Offtune, 5200.0), (Forte1, 40.0)],
//         ..BULLET
//     }],
//     casts: &[(Concerto, 2200.0)],
//     shared_cooldown: Some(&CALMING_AIR_CD),
//     ..JIANXIN_ACTION
// };
static SPECIAL_CHI_COUNTER: Action = Action {
    label: "Special Chi Counter",
    cast: Cast::Skill,
    plays: &[play(M1405, "1405020 AM_Skill01_3")],
    holds: &[&SPECIAL_CHI_COUNTER_READY],
    gear: Gear {
        at_cast: &[Change { takes: &[own(&SPECIAL_CHI_COUNTER_READY)], ..CHANGE }],
        on_hit: Some(gain_shield),
        ..BUFF
    },
    ..JIANXIN_ACTION
};
static SPECIAL_CHI_COUNTER_READY: Gear =
    Gear { name: "Jianxin S6: Special Chi Counter Ready", duration: Duration::Frames(60 * 5), ..BUFF };
static PURIFICATION_FORCE_FIELD: Action = Action {
    label: "Purification Force Field",
    cast: Cast::Liberation,
    plays: &[play(M1405, "1405015 AM_Burst01")],
    ..JIANXIN_ACTION
};

// One hold, split where each ring closes; the kit takes its Forte at once and gives its shield itself
const SPIRAL: Play = play(M1405, "1405007 AM_Attack07_Shield");
const FORTE_HEAVY: Action = Action { cast: Cast::Heavy, node: Node::Forte, ..JIANXIN_ACTION };
const RING: Action = Action { renames: &[(Forte1, Kind::None), (Heal, Kind::None)], ..FORTE_HEAVY };
const SHIELDS: Gear = Gear { on_hit: Some(gain_shield), at_hit: &[Change { gives: &[own(&HEALS)], ..CHANGE }], ..BUFF };
static ZHOUTIAN_PROGRESS: Gear =
    Gear { name: "Jianxin: Zhoutian Progress", lost_with_it: &[&MINOR_ZHOUTIAN, &MAJOR_INNER_ZHOUTIAN], ..BUFF };
static MINOR_ZHOUTIAN: Gear = Gear { name: "Jianxin: Minor Zhoutian", ..BUFF };
static MAJOR_INNER_ZHOUTIAN: Gear = Gear { name: "Jianxin: Major Zhoutian (Inner)", ..BUFF };
static PRIMORDIAL_CHI_SPIRAL: Action = Action {
    label: "Primordial Chi Spiral",
    plays: &[SPIRAL.during(0, 99)],
    input_priority: 1,
    needs: &[Need::Least(Forte1, 120.0)],
    casts: &[(Forte1, -120.0)],
    gear: Gear {
        at_cast: &[Change { takes: &[own(&ZHOUTIAN_PROGRESS)], gives: &[own(&ZHOUTIAN_PROGRESS)], ..CHANGE }],
        ..BUFF
    },
    ..RING
};
// The release before Minor Zhoutian, on its own as Yielding Pull is; no rotation plays it.
// static PUSHING_PUNCH: Action = Action {
//     label: "Pushing Punch",
//     input: Input::Auto,
//     after: &[&PRIMORDIAL_CHI_SPIRAL],
//     holds: &[&ZHOUTIAN_PROGRESS],
//     end_skill: Some(40),
//     cast_priority: 3,
//     kind: HEAVY,
//     bullets: &[Bullet {
//         at: At::Frame(17),
//         mv: Some(24852.0),
//         gives: &[(Energy, 800.0), (Offtune, 5280.0)],
//         ..BULLET
//     }],
//     casts: &[(Concerto, 1000.0)],
//     gear: Gear {
//         at_cast: &[
//             Change { takes: &[own(&ZHOUTIAN_PROGRESS)], ..CHANGE },
//             Change { when: Trigger::Held(&S6), gives: &[own(&SPECIAL_CHI_COUNTER_READY)], ..CHANGE },
//         ],
//         ..SHIELDS
//     },
//     ..FORTE_HEAVY
// };
static MINOR_SHOCK: Action = Action {
    label: "Minor Zhoutian: Shock",
    plays: &[SPIRAL.during(99, 113)],
    bullets: ON_CONCERTO,
    input_priority: 2,
    after: &[&PRIMORDIAL_CHI_SPIRAL],
    holds: &[&ZHOUTIAN_PROGRESS],
    gear: Gear { at_cast: &[Change { gives: &[own(&MINOR_ZHOUTIAN)], ..CHANGE }], ..BUFF },
    ..RING
};
static INNER_SHOCK: Action = Action {
    label: "Major Zhoutian (Inner): Shock",
    plays: &[SPIRAL.during(113, 241)],
    input_priority: 4,
    after: &[&MINOR_SHOCK],
    holds: &[&MINOR_ZHOUTIAN],
    gear: Gear { at_cast: &[Change { gives: &[own(&MAJOR_INNER_ZHOUTIAN)], ..CHANGE }], ..BUFF },
    ..RING
};
const ENDS_ZHOUTIAN: Gear = Gear { at_cast: &[Change { takes: &[own(&ZHOUTIAN_PROGRESS)], ..CHANGE }], ..SHIELDS };
static OUTER_SHOCK: Action = Action {
    label: "Major Zhoutian (Outer): Shock",
    plays: &[SPIRAL.from(241)],
    chain_frame: Some(62),
    input_priority: 5,
    after: &[&INNER_SHOCK],
    holds: &[&MAJOR_INNER_ZHOUTIAN],
    gear: ENDS_ZHOUTIAN,
    ..RING
};
static YIELDING_PULL: Action = Action {
    label: "Yielding Pull",
    plays: &[play(M1405, "1405009 AM_Attack08_2")],
    input: Input::Auto,
    after: &[&MINOR_SHOCK, &INNER_SHOCK],
    holds: &[&MINOR_ZHOUTIAN],
    gear: ENDS_ZHOUTIAN,
    ..FORTE_HEAVY
};

static ESSENCE_OF_TAO: Action = Action {
    label: "Essence of Tao",
    cast: Cast::Intro,
    plays: &[play(M1405, "1405018 AM_SkillQTE")],
    ..JIANXIN_ACTION
};
static TRANSCENDENCE: Action = Action {
    label: "Transcendence",
    cast: Cast::Outro,
    gear: Gear { at_cast: &[Change { gives: &[qte(&JIANXIN_OUTRO)], ..CHANGE }], ..BUFF },
    ..JIANXIN_ACTION
};
static JIANXIN_OUTRO: Gear = Gear {
    name: "Jianxin: Outro",
    duration: Duration::Frames(60 * 14),
    stats: &[(Amp, 38.0, LIBERATION)],
    lost_on_swap: true,
    ..BUFF
};

static INHERENT_1: Gear = Gear {
    name: "Inherent: Formless Release",
    stats: &[(DmgBonus, 20.0, ANY)],
    when: Trigger::Action(&[&PURIFICATION_FORCE_FIELD]),
    ..PIECE
};
static INHERENT_2: Gear = Gear { name: "Inherent: Reflection", ..PIECE };

static S1: Gear = Gear {
    name: "Jianxin S1: Verdant Branchlet",
    grants: &[Change { when: Trigger::Action(&[&ESSENCE_OF_TAO]), gives: &[own(&S1_BRANCHLET)], ..CHANGE }],
    ..PIECE
};
static S1_BRANCHLET: Gear = Gear {
    name: "Jianxin S1: Verdant Branchlet",
    duration: Duration::Frames(60 * 10),
    on_hit: Some(|f| {
        if let Some(hit) = f.hit()
            && f.casting(Cast::Basic)
        {
            f.gain(&[(Forte1, hit.gives[Forte1])]);
        }
    }),
    ..BUFF
};
static S2: Gear = Gear { name: "Jianxin S2: Tao Seeker's Journey", ..PIECE };
static S3: Gear = Gear { name: "Jianxin S3: Principles of Wuwei", ..PIECE };
static S4: Gear = Gear {
    name: "Jianxin S4",
    grants: &[Change { when: Trigger::Action(&[&PRIMORDIAL_CHI_SPIRAL]), gives: &[own(&S4_REFLECTION)], ..CHANGE }],
    ..PIECE
};
static S4_REFLECTION: Gear = Gear {
    name: "Jianxin S4: Multitide Reflection",
    duration: Duration::Frames(60 * 14),
    stats: &[(DmgBonus, 80.0, ANY)],
    when: Trigger::Action(&[&PURIFICATION_FORCE_FIELD]),
    ..BUFF
};
static S5: Gear = Gear { name: "Jianxin S5", ..PIECE };
static S6: Gear = Gear { name: "Jianxin S6", ..PIECE };

pub static JIANXIN_RESONATOR: Resonator = Resonator {
    id: 1405,
    name: "Jianxin",
    tier: Rarity::FreeS2,
    gear: Gear { name: "Jianxin", ..PIECE },
    inherents: [&INHERENT_1, &INHERENT_2],
    actions: &[
        &BA1,
        &BA2,
        &BA2_SWAP_IN,
        &BA3,
        &BA4,
        &HA,
        &MA,
        &MA_SWAP_IN,
        &DC,
        &CHI_PARRY,
        &PURIFICATION_FORCE_FIELD,
        &PRIMORDIAL_CHI_SPIRAL,
        &MINOR_SHOCK,
        &INNER_SHOCK,
        &OUTER_SHOCK,
        &YIELDING_PULL,
        &ESSENCE_OF_TAO,
        &TRANSCENDENCE,
        &SPECIAL_CHI_COUNTER,
    ],
    ..RESONATOR
};

pub static JIANXIN: Loadout = Loadout {
    id: 14051,
    resonator: &JIANXIN_RESONATOR,
    weapons: &[&MARCATO_R5],
    sets: &[five(&HERON_MAINSLOT, &MOONLIT_CLOUDS)],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::Aero3, Main::ATK3, Main::ATK1]),
    substats: || substats([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Liberation, Sub::FlatAtk, Sub::Skill]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Liberation, Sub::FlatAtk, Sub::Skill, Sub::Heavy])
    },
    rotations: |sequence| {
        if sequence < 2 {
            return vec![];
        }
        vec![rotation![
            ESSENCE_OF_TAO,
            CHI_PARRY,
            CHI_PARRY,
            PURIFICATION_FORCE_FIELD,
            PRIMORDIAL_CHI_SPIRAL,
            MINOR_SHOCK,
            INNER_SHOCK,
            YIELDING_PULL,
            HERON.insta(),
            TRANSCENDENCE,
        ]]
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
