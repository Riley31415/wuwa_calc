use crate::echoes::jinzhou::{HAVOC_ECLIPSE, NM_CROWNLESS, NM_CROWNLESS_MAINSLOT};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::matrix_stats;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::LUMINGLOSS;
use crate::weapons::standard::EMERALD_OF_GENESIS;
use crate::weapons::sword::RED_SPRING;

const HAVOC_ACTION: Action = Action { element: HAVOC, scaling: Scaling::Atk, ..ACTION };
const KIT_ACTION: Action = Action { renames: &[(Kind::Forte2, None), (Kind::Forte3, None)], ..HAVOC_ACTION };
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..KIT_ACTION };
const BLOSSOM: Action = Action { node: Node::Skill, holds: &[&BLOSSOM_MODE], ..KIT_ACTION };
const WALTZ: Action = Action { cast: Cast::Basic, input_priority: Some(3), ..BLOSSOM };
const GROUNDED: Option<Position> = Some(Position::Grounded);
const MIDAIR: Option<Position> = Some(Position::Midair);
const CONCERTO_FILLED: &[Need] = &[Need::Least(Bar::Concerto, FULL_CONCERTO)];

static BLOSSOM_MODE: Gear = Gear {
    name: "Camellya: Blossom Mode",
    lost_after: Some(Trigger::Action(&[&FLORAL_RAVAGE, &VINING_RONDE])),
    ..BUFF
};
static TWINING: Gear = Gear { name: "Camellya: Twining", ..BUFF };
static PERENNIAL_WINDOW: Gear =
    Gear { name: "Camellya S6: Perennial Window", duration: Duration::Frames(60 * 15), ..BUFF };

static BA1: Action = Action {
    label: "Burgeoning 1",
    plays: &[play(M1603, "1603001 AM_Attack01_1")],
    cast_position: GROUNDED,
    lacks: &[&BLOSSOM_MODE],
    input_priority: None,
    ..BASIC_ATTACK
};
static BA2: Action =
    Action { label: "Burgeoning 2", plays: &[play(M1603, "1603002 AM_Attack02")], after: &[&BA1], ..BASIC_ATTACK };
static BA2_SWAP_IN: Action = Action { cast_position: GROUNDED, ..on_input(&BA2, Input::SwapIn) };
static BA3: Action =
    Action { label: "Burgeoning 3", plays: &[play(M1603, "1603003 AM_Attack03")], after: &[&BA2], ..BASIC_ATTACK };
static BA4: Action = Action {
    label: "Burgeoning 4 (Hold)",
    plays: &[play(M1603, "1603004 AM_Attack04")],
    input: Some(Input::BasicHold),
    after: &[&BA3, &PRUNING],
    ..BASIC_ATTACK
};
static BA5: Action =
    Action { label: "Burgeoning 5", plays: &[play(M1603, "1603005 AM_Attack05")], after: &[&BA4], ..BASIC_ATTACK };
const MA_DEF: Action = Action {
    label: "Plunging Attack",
    plays: &[play(M1603, "1603100 AM_AirAttack_Start"), play(M1603, "1603100 AM_AirAttack_End midair")],
    cast_position: MIDAIR,
    end_position: GROUNDED,
    lacks: &[&BLOSSOM_MODE],
    input_priority: None,
    ..BASIC_ATTACK
};
static MA: Action = MA_DEF;
static MA_SWAP_IN: Action = Action { input: Some(Input::SwapIn), form_of: Some(&MA), ..MA_DEF };
static DC: Action = Action {
    label: "Burgeoning",
    cast: Cast::DodgeCounter,
    plays: &[play(M1603, "1603500 AM_Attack03_LimitDodge")],
    ..KIT_ACTION
};
static PRUNING: Action = Action {
    label: "Pruning",
    cast: Cast::Heavy,
    kind: Some(BASIC),
    plays: &[play(M1603, "1603200 AM_Attack06")],
    ..KIT_ACTION
};

// In the game this dodge is outside the dodge lockout.
const BLOSSOM_DODGE_DEF: Action = Action {
    label: "Blossom Mode",
    casts: &[(Kind::Stamina, -2000.0)],
    holds: &[&BLOSSOM_MODE],
    end_skill: Some(21),
    anim_priority: Some(&[(0, 6), (20, 5)]),
    cast_priority: Some(6),
    blocks: Blocks { swap: Some(12), ..BLOCKS },
    ..ACTION
};
static BLOSSOM_DODGE: Action =
    Action { cast: Cast::GroundDodge, cast_position: GROUNDED, form_of: Some(&GROUND_DODGE), ..BLOSSOM_DODGE_DEF };
static BLOSSOM_AIR_DODGE: Action =
    Action { cast: Cast::AirDodge, cast_position: MIDAIR, form_of: Some(&AIR_DODGE), ..BLOSSOM_DODGE_DEF };

static CRIMSON_BLOSSOM: Action = Action {
    label: "Crimson Blossom",
    cast: Cast::Skill,
    kind: Some(BASIC),
    plays: &[play(M1603, "1603010 AM_Skill01")],
    gear: Gear { at_cast: &[Change { gives: &[own(&BLOSSOM_MODE)], ..CHANGE }], ..BUFF },
    ..KIT_ACTION
};
const VW1_DEF: Action = Action {
    label: "Vining Waltz 1",
    plays: &[play(M1603, "1603111 AM_Attack01_Ex")],
    input_priority: Some(2),
    ..WALTZ
};
static VW1: Action = VW1_DEF;
static VW1_SWAP_IN: Action = Action { input: Some(Input::SwapIn), form_of: Some(&VW1), ..VW1_DEF };
static VW2: Action =
    Action { label: "Vining Waltz 2", plays: &[play(M1603, "1603112 AM_Attack02_Ex")], after: &[&VW1], ..WALTZ };
static VW3: Action =
    Action { label: "Vining Waltz 3", plays: &[play(M1603, "1603113 AM_Attack03_Ex")], after: &[&VW2], ..WALTZ };
static BLAZING_WALTZ: Action = Action {
    label: "Blazing Waltz",
    plays: &[play(M1603, "1603114 AM_Attack03_Ex_Loop")],
    input: Some(Input::BasicHold),
    input_priority: Some(2),
    after: &[&VW3],
    ..WALTZ
};
static VW4: Action = Action {
    label: "Vining Waltz 4",
    plays: &[play(M1603, "1603115 AM_Attack04_Ex")],
    after: &[&VW3, &BLAZING_WALTZ],
    ..WALTZ
};
static VINING_RONDE: Action = Action {
    label: "Vining Ronde",
    cast: Cast::Basic,
    plays: &[play(M1603, "1603012 AM_Attack05_Ex_Long")],
    input: Some(Input::Jump),
    ..BLOSSOM
};
static ATONEMENT: Action = Action {
    label: "Atonement",
    cast: Cast::DodgeCounter,
    plays: &[play(M1603, "1603500 AM_Attack02_Ex_LimitDodge")],
    input_priority: Some(11),
    ..BLOSSOM
};
static FLORAL_RAVAGE: Action = Action {
    label: "Floral Ravage",
    cast: Cast::Skill,
    kind: Some(BASIC),
    plays: &[play(M1603, "1603011 AM_Skill02"), play(M1603, "1603011 AM_Skill02_End")],
    input_priority: Some(1),
    holds: &[&BLOSSOM_MODE],
    ..KIT_ACTION
};

const EPHEMERAL_DEF: Action = Action {
    cast: Cast::Skill,
    kind: Some(BASIC),
    node: Node::Forte,
    plays: &[play(M1603, "1603014 AM_Skill03")],
    needs: CONCERTO_FILLED,
    ..KIT_ACTION
};
static EPHEMERAL: Action = Action {
    label: "Ephemeral",
    input_priority: Some(2),
    empties: [true, false, false],
    casts: &[(Kind::Forte1, 10000.0)],
    gear: Gear {
        on_cast: Some(|f| {
            let buds = f.stacks_of(&CRIMSON_BUD);
            f.revoke(&SWEET_DREAM);
            f.apply(&SWEET_DREAM, 1 + buds);
            f.revoke(&CRIMSON_BUD);
            f.apply(&TWINING, 1);
            if f.is_held(&S6) {
                f.apply(&PERENNIAL_WINDOW, 1);
            }
        }),
        ..BUFF
    },
    ..EPHEMERAL_DEF
};
static PERENNIAL: Action = Action {
    label: "Perennial (S6)",
    input_priority: Some(3),
    holds: &[&PERENNIAL_WINDOW],
    casts: &[(Kind::Concerto, -5000.0), (Kind::Forte1, 5000.0)],
    gear: Gear {
        at_cast: &[Change {
            takes: &[own(&SWEET_DREAM), own(&CRIMSON_BUD), own(&PERENNIAL_WINDOW)],
            gives: &[own(&SWEET_DREAM).n(11)],
            ..CHANGE
        }],
        ..BUFF
    },
    ..EPHEMERAL_DEF
};
static FERVOR_EFFLORESCENT: Action = Action {
    label: "Fervor Efflorescent",
    cast: Cast::Liberation,
    plays: &[play(M1603, "1603300 AM_Burst01")],
    ..KIT_ACTION
};
static EVERBLOOMING: Action = Action {
    label: "Everblooming",
    cast: Cast::Intro,
    plays: &[play(M1603, "1603600 AM_SkillQte")],
    empties: [true, false, false],
    casts: &[(Kind::Forte1, 10000.0)],
    ..KIT_ACTION
};
const TWINING_HIT: Bullet = Bullet { mv: Some(32924.0), ..BULLET };
const OUTRO_DEF: Action =
    Action { label: "Twining", cast: Cast::Outro, kind: Some(OUTRO), bullets: &[TWINING_HIT], ..HAVOC_ACTION };
static TWINING_OUTRO: Action = OUTRO_DEF;
static TWINING_EPHEMERAL: Action = Action {
    label: "Twining (Ephemeral)",
    input_priority: Some(1),
    bullets: &[TWINING_HIT, Bullet { at: At::Frame(37), commit: Some(0), mv: Some(45902.0), ..BULLET }],
    needs: CONCERTO_FILLED,
    holds: &[&TWINING],
    gear: Gear { at_cast: &[Change { takes: &[own(&TWINING)], ..CHANGE }], ..BUFF },
    ..OUTRO_DEF
};

const SWEETENED: &[&Action] = &[
    &BA1,
    &BA2,
    &BA3,
    &BA4,
    &BA5,
    &VW1,
    &VW2,
    &VW3,
    &VW4,
    &BLAZING_WALTZ,
    &VINING_RONDE,
    &ATONEMENT,
    &CRIMSON_BLOSSOM,
    &FLORAL_RAVAGE,
];
static SWEET_DREAM: Gear = Gear {
    name: "Camellya: Sweet Dream",
    shows: Shows::By(|_, stacks| format!("Camellya: Sweet Dream +{} Buds", stacks - 1)),
    max_stacks: 11,
    duration: Duration::Frames(60 * 15),
    apply: Some(|f, row| {
        if f.is_held(&S3) {
            row.credit(&S3, |row| row.add(BonusAtk, 58.0, ANY));
        }
        if !f.runs_any(SWEETENED) {
            return;
        }
        row.add(MulMv, 45.0 + 5.0 * f.stacks as f64, ANY);
        if f.is_held(&S6) {
            row.credit(&S6, |row| row.add(MulMv, 150.0, ANY));
        }
    }),
    lost_on_swap: true,
    lost_after: Some(Trigger::All(&[
        Trigger::Not(&Trigger::Action(&[&EPHEMERAL, &PERENNIAL])),
        Trigger::If(|f| f.forte(1) <= 0.0),
    ])),
    ..BUFF
};
static CRIMSON_BUD: Gear =
    Gear { name: "Camellya: Crimson Bud", max_stacks: 10, duration: Duration::Frames(60 * 15), ..BUFF };
static CONSUME_CRIMSON_PISTIL: Gear = Gear {
    name: "Camellya: Consume Crimson Pistil",
    max_stacks: 11,
    apply: Some(|f, row| row.add(HitEnergyMult, if f.is_held(&SWEET_DREAM) { -100.0 } else { 150.0 }, ANY)),
    at_end: &[Change { takes: &[own(&CONSUME_CRIMSON_PISTIL)], ..CHANGE }],
    ..BUFF
};

static SEEDBED: Gear = Gear { name: "Inherent: Seedbed", stats: &[(DmgBonus, 15.0, HAVOC)], ..PIECE };
static EPIPHYTE: Gear = Gear { name: "Inherent: Epiphyte", stats: &[(DmgBonus, 15.0, BASIC)], ..PIECE };
static TALENTS: Gear =
    Gear { name: "Camellya: Talents", stats: &[(BonusAtk, 11.9999997, ANY), (CritDmg, 16.0, ANY)], ..PIECE };
static MATRIX: Gear = Gear { name: "Camellya: Matrix Buff", stats: matrix_stats!(25.0), ..PIECE };

const ON_INTRO: Trigger = Trigger::Action(&[&EVERBLOOMING]);
static SOMEWHERE_NO_ONE_TRAVELLED: Gear = Gear {
    name: "Camellya S1: Somewhere No One Travelled",
    duration: Duration::Frames(60 * 18),
    stats: &[(CritDmg, 28.0, ANY)],
    ..BUFF
};
static S1: Gear = Gear {
    name: "Camellya S1: Somewhere No One Travelled",
    grants: &[Change { when: ON_INTRO, gives: &[own(&SOMEWHERE_NO_ONE_TRAVELLED)], ..CHANGE }],
    ..PIECE
};
static S2: Gear = Gear {
    name: "Camellya S2: Calling Upon the Silent Rose",
    stats: &[(MulMv, 120.0, ANY)],
    when: Trigger::Action(&[&EPHEMERAL, &PERENNIAL]),
    ..PIECE
};
static S3: Gear = Gear {
    name: "Camellya S3: A Bud Adorned by Thorns",
    stats: &[(MulMv, 50.0, ANY)],
    when: Trigger::Action(&[&FERVOR_EFFLORESCENT]),
    ..PIECE
};
static ROOTS_SET_DEEP: Gear = Gear {
    name: "Camellya S4: Roots Set Deep In Eternity",
    duration: Duration::Frames(60 * 30),
    stats: &[(DmgBonus, 25.0, BASIC)],
    ..BUFF
};
static S4: Gear = Gear {
    name: "Camellya S4: Roots Set Deep In Eternity",
    grants: &[Change { when: ON_INTRO, gives: &[team(&ROOTS_SET_DEEP)], ..CHANGE }],
    ..PIECE
};
static S5: Gear = Gear {
    name: "Camellya S5: Infinity Held in Your Palm",
    pays: &[
        Pay { when: ON_INTRO, stats: &[(MulMv, 303.0, ANY)], ..PAY },
        Pay { when: Trigger::Action(&[&TWINING_OUTRO, &TWINING_EPHEMERAL]), stats: &[(MulMv, 68.0, ANY)], ..PAY },
    ],
    ..PIECE
};
static S6: Gear = Gear { name: "Camellya S6: Bloom For You Thousand Times Over", ..PIECE };

static CAMELLYA_BREAK: Action = Action { end_skill: Some(89), ..tune_break(91, 70, SWORD_BREAK) };
static CAMELLYA_RESONATOR: Resonator = Resonator {
    id: 1603,
    name: "Camellya",
    element: HAVOC,
    weapon: WeaponType::Sword,
    body: Body::FemaleM,
    stats: &[(BaseHp, 10325.0, ANY), (BaseAtk, 450.0, ANY), (BaseDef, 1161.109, ANY)],
    gear: Gear {
        name: "Camellya",
        on_cast: Some(|f| {
            let forte1 = Kind::Forte1.bank().unwrap();
            let spent = f.press.gives[forte1] + f.press.shots.iter().map(|s| s.gives[forte1]).sum::<f64>();
            if spent >= 0.0 {
                return;
            }
            let before = f.forte(1);
            // Counted down from the full bar: 100 to 95 gives none, where flooring the bar itself would give one.
            let thousands_spent = |left: f64| ((10000.0 - left) / 1000.0).floor();
            let buds = (thousands_spent((before + spent).max(0.0)) - thousands_spent(before)).max(0.0);
            if buds > 0.0 && !f.is_held(&SWEET_DREAM) {
                f.apply(&CRIMSON_BUD, buds as i32);
            }
            f.apply(&CONSUME_CRIMSON_PISTIL, 1 + buds as i32);
            if buds > 0.0 {
                f.add_gain(&Gain { concerto: 400.0 * buds, ..GAIN });
            }
        }),
        ..PIECE
    },
    talent: &TALENTS,
    matrix: Some(&MATRIX),
    inherents: [&SEEDBED, &EPIPHYTE],
    max_energy: 12500.0,
    max_forte: [10000.0, 0.0, 0.0],
    actions: &[
        &BA1,
        &BA2,
        &BA2_SWAP_IN,
        &BA3,
        &BA4,
        &BA5,
        &MA,
        &MA_SWAP_IN,
        &DC,
        &PRUNING,
        &CRIMSON_BLOSSOM,
        &VW1,
        &VW1_SWAP_IN,
        &VW2,
        &VW3,
        &BLAZING_WALTZ,
        &VW4,
        &VINING_RONDE,
        &ATONEMENT,
        &FLORAL_RAVAGE,
        &EPHEMERAL,
        &PERENNIAL,
        &FERVOR_EFFLORESCENT,
        &EVERBLOOMING,
        &TWINING_OUTRO,
        &TWINING_EPHEMERAL,
        &BLOSSOM_DODGE,
        &BLOSSOM_AIR_DODGE,
        &CAMELLYA_BREAK,
    ],
    ..RESONATOR
};

fn always_outro(sequence: usize) -> Vec<Word> {
    let s6 = sequence >= 6;
    let opening = rotation![EVERBLOOMING, CRIMSON_BLOSSOM];
    let echo = if s6 { rotation![NM_CROWNLESS] } else { rotation![NM_CROWNLESS.commit(0), DODGE] };
    let middle = rotation![
        VW1,
        VW2,
        VW3,
        BLAZING_WALTZ,
        VW4,
        FERVOR_EFFLORESCENT,
        VW1,
        EPHEMERAL,
        VW1,
        VW2,
        VW3,
        BLAZING_WALTZ,
        VW4.commit(0),
        DODGE,
        VW1,
    ];
    let ending = if s6 {
        rotation![FLORAL_RAVAGE, PERENNIAL.insta(), SWAP]
    } else {
        rotation![FLORAL_RAVAGE.insta(), TWINING_EPHEMERAL]
    };
    [opening, echo, middle, ending].concat()
}

// disabled: the pre-visit casts Heavy and Burgeoning 4 inside Blossom Mode
/*
fn double_opening() -> Vec<Word> {
    rotation![
        EVERBLOOMING.previsit(), CRIMSON_BLOSSOM, NM_CROWNLESS,
        PRUNING, BA4, FLORAL_RAVAGE.insta(), SWAP,

        EVERBLOOMING,
        FERVOR_EFFLORESCENT, EPHEMERAL, CRIMSON_BLOSSOM,
        VW1, VW2, VW3, BLAZING_WALTZ, VW4,
    ]
}
fn double() -> Vec<Word> {
    [double_opening(), rotation![FLORAL_RAVAGE, NM_CROWNLESS, TWINING_EPHEMERAL]].concat()
}
fn double_fast_sup() -> Vec<Word> {
    let ending = rotation![
        NM_CROWNLESS, DODGE, VW1, VW2, VW3, BLAZING_WALTZ, VW4, FLORAL_RAVAGE, NM_CROWNLESS,
        TWINING_EPHEMERAL,
    ];
    [double_opening(), ending].concat()
}
fn double_s6() -> Vec<Word> {
    let ending = rotation![
        NM_CROWNLESS, DODGE, VW1, PERENNIAL, VW1, VW2, VW3, BLAZING_WALTZ, VW4, FLORAL_RAVAGE,
        TWINING_EPHEMERAL,
    ];
    [double_opening(), ending].concat()
}
*/

// disabled with its Double rotations
/*
pub static CAMELLYA_DOUBLE_ALWAYS: Loadout = Loadout {
    id: 16031,
    resonator: &CAMELLYA_RESONATOR,
    weapons: &[&RED_SPRING, &EMERALD_OF_GENESIS, &LUMINGLOSS],
    sets: &[five(&NM_CROWNLESS_MAINSLOT, &HAVOC_ECLIPSE)],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Havoc3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::AtkPct, Sub::Basic, Sub::FlatAtk, Sub::Liberation]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Basic, Sub::FlatAtk, Sub::Liberation, Sub::Skill])
    },
    rotations: |sequence| vec![if sequence >= 6 { double_s6() } else { double_fast_sup() }],
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
*/

// disabled with its Double rotation
/*
pub static CAMELLYA_DOUBLE_123S6: Loadout = Loadout {
    id: 16032,
    resonator: &CAMELLYA_RESONATOR,
    weapons: &[&RED_SPRING, &EMERALD_OF_GENESIS, &LUMINGLOSS],
    sets: &[five(&NM_CROWNLESS_MAINSLOT, &HAVOC_ECLIPSE)],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Havoc3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::AtkPct, Sub::Basic, Sub::FlatAtk, Sub::Liberation]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Basic, Sub::FlatAtk, Sub::Liberation, Sub::Skill])
    },
    rotations: |sequence| vec![if sequence >= 6 { always_outro(6) } else { double() }],
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
*/

pub static CAMELLYA_123_ALWAYS_OUTRO: Loadout = Loadout {
    id: 16033,
    resonator: &CAMELLYA_RESONATOR,
    weapons: &[&RED_SPRING, &EMERALD_OF_GENESIS, &LUMINGLOSS],
    sets: &[five(&NM_CROWNLESS_MAINSLOT, &HAVOC_ECLIPSE)],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Havoc3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::AtkPct, Sub::Basic, Sub::FlatAtk, Sub::Liberation]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Basic, Sub::FlatAtk, Sub::Liberation, Sub::Skill])
    },
    rotations: |sequence| vec![always_outro(sequence)],
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
