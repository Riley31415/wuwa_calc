use crate::echoes::jinzhou::{NM_FEILIAN_BERINGAL, NM_FEILIAN_BERINGAL_MAINSLOT, SIERRA_GALE};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::rinascita::{NM_KELPIE_MAINSLOT, WINDWARD};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::matrix_stats;
use crate::resonators::aero::cartethyia::CARTETHYIA_RESONATOR;
use crate::resonators::aero::ciaccona::CIACCONA_RESONATOR;
use crate::resonators::aero::rover_aero::ROVER_AERO_RESONATOR;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::{AUREATE_ZENITH, AUTUMNTRACE};
use crate::weapons::broadblade::VERDANT_SUMMIT;
use crate::weapons::standard::{LUSTROUS_RAZOR, RADIANCE_CLEAVER};

const JIYAN_ACTION: Action = Action {
    element: AERO,
    scaling: Scaling::Atk,
    renames: &[(Kind::Forte1, None), (Kind::Forte2, Some(Kind::Forte1))],
    ..ACTION
};
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, ..JIYAN_ACTION };
const NEXT_BASIC: Action = Action { input_priority: Some(1), ..BASIC_ATTACK };
const HEAVY_ATTACK: Action = Action { cast: Cast::Heavy, ..JIYAN_ACTION };
const GROUNDED: Option<Position> = Some(Position::Grounded);
const MIDAIR: Option<Position> = Some(Position::Midair);

static HA: Action = Action { label: "Lone Lance", plays: &[play(M1404, "1404100 AM_attack6")], ..HEAVY_ATTACK };
static ABYSSAL_SLASH: Action = Action {
    label: "Abyssal Slash",
    plays: &[play(M1404, "1404100 AM_attack6_1").alone()],
    after: &[&HA],
    ..HEAVY_ATTACK
};
static MA: Action = Action {
    label: "Lone Lance Plunge",
    plays: &[play(M1404, "1404007 AM_AirAttack02_End01 midair")],
    cast_position: MIDAIR,
    end_position: GROUNDED,
    ..BASIC_ATTACK
};
static MA2: Action = Action {
    label: "Lone Lance Plunge (Follow-Up)",
    plays: &[play(M1404, "1404008 AM_AirAttack02_End02")],
    after: &[&MA],
    ..BASIC_ATTACK
};
static DC: Action = Action {
    label: "Lone Lance",
    cast: Cast::DodgeCounter,
    plays: &[play(M1404, "1404407 AM_attack4_LimitDodge")],
    ..JIYAN_ACTION
};

static QINGLOONG_MODE: Gear = Gear { duration: Duration::Frames(60 * 10), ..BUFF };

static BA1: Action = Action {
    label: "Lone Lance 1",
    plays: &[play(M1404, "1404001 AM_attack1")],
    cast_position: GROUNDED,
    lacks: &[&QINGLOONG_MODE],
    ..BASIC_ATTACK
};
static BA2: Action =
    Action { label: "Lone Lance 2", plays: &[play(M1404, "1404002 AM_attack2")], after: &[&BA1], ..NEXT_BASIC };
static BA2_SWAP_IN: Action = Action {
    label: "Lone Lance 2",
    plays: &[play(M1404, "1404901 AM_SwitchSkill")],
    cast_position: GROUNDED,
    input: Some(Input::SwapIn),
    form_of: Some(&BA2),
    ..BASIC_ATTACK
};
static BA3: Action =
    Action { label: "Lone Lance 3", plays: &[play(M1404, "1404003 AM_attack3")], after: &[&BA2], ..NEXT_BASIC };
static BA4: Action =
    Action { label: "Lone Lance 4", plays: &[play(M1404, "1404004 AM_attack4")], after: &[&BA3], ..NEXT_BASIC };
static BA5: Action =
    Action { label: "Lone Lance 5", plays: &[play(M1404, "1404005 AM_attack5")], after: &[&BA4, &DC], ..NEXT_BASIC };

static WINDQUELLER_BOUGHT: Gear = BUFF;
static WINDQUELLER_CD: Cooldown = Cooldown { frames: 60 * 7, charges: 1, upgrade: Some((&S1, 60 * 7, 2)) };
static WINDQUELLER: Action = Action {
    label: "Windqueller",
    cast: Cast::Skill,
    plays: &[play(M1404, "1404200 AM_Skill01")],
    shared_cooldown: Some(&WINDQUELLER_CD),
    gear: Gear {
        on_cast: Some(|f| {
            let cost = if f.is_held(&S1) { 15.0 } else { 30.0 };
            if !f.is_held(&QINGLOONG_MODE) && f.forte(1) >= cost {
                f.add_gain(&Gain { forte: [-cost, 0.0, 0.0], ..GAIN });
                f.apply(&WINDQUELLER_BOUGHT, 1);
            }
        }),
        stats: &[(DmgBonus, 20.0, ANY)],
        when: Trigger::Any(&[Trigger::Held(&QINGLOONG_MODE), Trigger::Held(&WINDQUELLER_BOUGHT)]),
        at_end: &[Change { takes: &[own(&WINDQUELLER_BOUGHT)], ..CHANGE }],
        ..BUFF
    },
    ..JIYAN_ACTION
};
static BANNER_OF_TRIUMPH: Action = Action {
    label: "Banner of Triumph",
    plays: &[play(M1404, "1404006 AM_AirAttack01_Start")],
    after: &[&WINDQUELLER],
    cast_position: MIDAIR,
    ..BASIC_ATTACK
};
static BANNER_OF_TRIUMPH_SWAP_IN: Action = Action {
    label: "Banner of Triumph",
    plays: &[play(M1404, "1404902 AM_AirAttack01_Start")],
    cast_position: MIDAIR,
    input: Some(Input::SwapIn),
    form_of: Some(&BANNER_OF_TRIUMPH),
    ..BASIC_ATTACK
};

static EMERALD_STORM_CD: Cooldown = Cooldown { frames: 60 * 16, ..COOLDOWN };
const EMERALD_STORM: Action = Action {
    cast: Cast::Liberation,
    shared_cooldown: Some(&EMERALD_STORM_CD),
    gear: Gear { at_cast: &[Change { gives: &[own(&QINGLOONG_MODE)], ..CHANGE }], ..BUFF },
    ..JIYAN_ACTION
};
static PRELUDE: Action =
    Action { label: "Emerald Storm: Prelude", plays: &[play(M1404, "1404300 AM_BurstStart")], ..EMERALD_STORM };
static FINALE: Action = Action {
    label: "Emerald Storm: Finale",
    kind: Some(HEAVY),
    plays: &[play(M1404, "1404304 AM_Burst_Attack04")],
    input_priority: Some(1),
    needs: &[Need::Least(Bar::Forte1, 30.0)],
    bullets: &[Bullet { at: At::Effect(Kind::Forte2), ..BULLET }],
    ..EMERALD_STORM
};

const LANCE_OF_QINGLOONG: Action =
    Action { node: Node::Liberation, input_priority: Some(2), holds: &[&QINGLOONG_MODE], ..HEAVY_ATTACK };
static LANCE1: Action = Action {
    label: "Lance of Qingloong 1",
    plays: &[play(M1404, "1404301 AM_Burst_NewAttack03")],
    input_priority: Some(1),
    cast_position: GROUNDED,
    ..LANCE_OF_QINGLOONG
};
static LANCE2: Action = Action {
    label: "Lance of Qingloong 2",
    plays: &[play(M1404, "1404302 AM_Burst_NewAttack01")],
    after: &[&LANCE1],
    ..LANCE_OF_QINGLOONG
};
static LANCE3: Action = Action {
    label: "Lance of Qingloong 3",
    plays: &[play(M1404, "1404303 AM_Burst_NewAttack02")],
    after: &[&LANCE2],
    ..LANCE_OF_QINGLOONG
};

static TACTICAL_STRIKE: Action = Action {
    label: "Tactical Strike",
    cast: Cast::Intro,
    plays: &[play(M1404, "1404601 AM_SkillQTE")],
    ..JIYAN_ACTION
};
static DISCIPLINE: Action = Action {
    label: "Discipline",
    cast: Cast::Outro,
    gear: Gear { at_cast: &[Change { gives: &[qte(&JIYAN_OUTRO).n(2)], ..CHANGE }], ..BUFF },
    ..JIYAN_ACTION
};
static DISCIPLINE_LANCE: Action = Action {
    label: "Outro - Discipline (Coordinated Lance)",
    kind: Some(OUTRO),
    subtype: COORDINATED,
    field: true,
    bullets: &[Bullet { mv: Some(31340.0), ..BULLET }],
    ..JIYAN_ACTION
};
static JIYAN_OUTRO: Gear = Gear {
    name: "Jiyan: Outro",
    max_stacks: 2,
    duration: Duration::Frames(60 * 8),
    on_cast: Some(|f| {
        if f.casting(Cast::Heavy) {
            f.queue_on(f.member_of(&JIYAN_RESONATOR), &DISCIPLINE_LANCE);
            f.remove(&JIYAN_OUTRO, 1);
        }
    }),
    ..BUFF
};

static HEAVENLY_BALANCE: Gear = Gear {
    name: "Inherent: Heavenly Balance",
    duration: Duration::Frames(60 * 15),
    stats: &[(BonusAtk, 10.0, ANY)],
    ..BUFF
};
static INHERENT_1: Gear = Gear {
    name: "Inherent: Heavenly Balance",
    grants: &[Change { when: Trigger::Cast(&[Cast::Intro]), gives: &[own(&HEAVENLY_BALANCE)], ..CHANGE }],
    ..PIECE
};
static TEMPEST_TAMING: Gear = Gear {
    name: "Inherent: Tempest Taming",
    duration: Duration::Frames(60 * 8),
    stats: &[(CritDmg, 12.0, ANY)],
    ..BUFF
};
const PRESSED: Trigger = Trigger::If(|f| !f.triggered && f.is_active());
static INHERENT_2: Gear = Gear {
    name: "Inherent: Tempest Taming",
    at_end: &[Change { when: PRESSED, gives: &[own(&TEMPEST_TAMING)], ..CHANGE }],
    ..PIECE
};

static S1: Gear = Gear { name: "Jiyan S1: Benevolence", ..PIECE };
const ON_INTRO: Trigger = Trigger::Action(&[&TACTICAL_STRIKE]);
static S2: Gear = Gear {
    name: "Jiyan S2: Versatility",
    at_cast: &[Change { when: ON_INTRO, gains: Some(Gain { forte: [30.0, 0.0, 0.0], ..GAIN }), ..CHANGE }],
    grants: &[Change { when: ON_INTRO, gives: &[own(&VERSATILITY)], ..CHANGE }],
    ..PIECE
};
static VERSATILITY: Gear = Gear {
    name: "Jiyan S2: Versatility",
    duration: Duration::Frames(60 * 15),
    stats: &[(BonusAtk, 28.0, ANY)],
    ..BUFF
};
static S3: Gear = Gear {
    name: "Jiyan S3: Spectation",
    at_cast: &[Change {
        when: Trigger::Action(&[&WINDQUELLER, &PRELUDE, &FINALE, &TACTICAL_STRIKE]),
        gives: &[own(&SPECTATION)],
        ..CHANGE
    }],
    ..PIECE
};
static SPECTATION: Gear = Gear {
    name: "Jiyan S3: Spectation",
    duration: Duration::Frames(60 * 8),
    stats: &[(CritRate, 16.0, ANY), (CritDmg, 32.0, ANY)],
    ..BUFF
};
static S4: Gear = Gear {
    name: "Jiyan S4: Prudence",
    at_cast: &[Change { when: Trigger::Action(&[&PRELUDE, &FINALE]), gives: &[team(&PRUDENCE)], ..CHANGE }],
    ..PIECE
};
static PRUDENCE: Gear =
    Gear { name: "Jiyan S4: Prudence", duration: Duration::Frames(60 * 30), stats: &[(DmgBonus, 25.0, HEAVY)], ..BUFF };
static S5: Gear = Gear {
    name: "Jiyan S5: Resolution",
    stats: &[(AddMv, 12000.0, ANY)],
    when: Trigger::Action(&[&DISCIPLINE_LANCE]),
    at_cast: &[Change { when: ON_INTRO, gives: &[own(&RESOLUTION).n(15)], ..CHANGE }],
    at_end: &[Change { when: Trigger::All(&[Trigger::Not(&ON_INTRO), PRESSED]), gives: &[own(&RESOLUTION)], ..CHANGE }],
    ..PIECE
};
static RESOLUTION: Gear = Gear {
    name: "Jiyan S5: Resolution",
    max_stacks: 15,
    duration: Duration::Frames(60 * 8),
    stats: &[(BonusAtk, 3.0, ANY)],
    per_stack: true,
    ..BUFF
};
static S6: Gear = Gear {
    name: "Jiyan S6: Fortitude",
    at_cast: &[Change {
        when: Trigger::Any(&[Trigger::Cast(&[Cast::Heavy]), ON_INTRO, Trigger::Action(&[&WINDQUELLER])]),
        gives: &[own(&MOMENTUM)],
        ..CHANGE
    }],
    ..PIECE
};
static MOMENTUM: Gear = Gear {
    name: "Jiyan S6: Momentum",
    max_stacks: 2,
    stats: &[(MulMv, 120.0, ANY)],
    per_stack: true,
    when: Trigger::Action(&[&FINALE]),
    lost_after: Some(Trigger::Action(&[&FINALE])),
    ..BUFF
};

static MATRIX: Gear = Gear { name: "Jiyan: Matrix Buff", stats: matrix_stats!(25.0), ..PIECE };
static TALENTS: Gear =
    Gear { name: "Jiyan: Talents", stats: &[(CritRate, 8.0, ANY), (BonusAtk, 11.9999997, ANY)], ..PIECE };
pub static JIYAN_RESONATOR: Resonator = Resonator {
    id: 1404,
    name: "Jiyan",
    element: AERO,
    weapon: WeaponType::Broadblade,
    body: Body::MaleXL,
    stats: &[(BaseHp, 10487.5, ANY), (BaseAtk, 437.5, ANY), (BaseDef, 1185.5534, ANY)],
    gear: Gear { name: "Jiyan", ..PIECE },
    talent: &TALENTS,
    matrix: Some(&MATRIX),
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 12500.0,
    max_forte: [60.0, 0.0, 0.0],
    actions: &[
        &BA1,
        &BA2,
        &BA2_SWAP_IN,
        &BA3,
        &BA4,
        &BA5,
        &HA,
        &ABYSSAL_SLASH,
        &MA,
        &MA2,
        &BANNER_OF_TRIUMPH,
        &BANNER_OF_TRIUMPH_SWAP_IN,
        &DC,
        &WINDQUELLER,
        &PRELUDE,
        &FINALE,
        &LANCE1,
        &LANCE2,
        &LANCE3,
        &TACTICAL_STRIKE,
        &DISCIPLINE,
    ],
    ..RESONATOR
};

pub static JIYAN: Loadout = Loadout {
    id: 14041,
    resonator: &JIYAN_RESONATOR,
    weapons: &[&VERDANT_SUMMIT, &RADIANCE_CLEAVER, &LUSTROUS_RAZOR, &AUTUMNTRACE, &AUREATE_ZENITH],
    sets: &[
        five(&NM_FEILIAN_BERINGAL_MAINSLOT, &SIERRA_GALE),
        five(&NM_KELPIE_MAINSLOT, &WINDWARD).requires(&[
            &CARTETHYIA_RESONATOR,
            &CIACCONA_RESONATOR,
            &ROVER_AERO_RESONATOR,
        ]),
    ],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Aero3, Main::ATK1]),
    substats: || substats([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Heavy, Sub::FlatAtk, Sub::Skill]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Heavy, Sub::FlatAtk, Sub::Skill, Sub::Basic])
    },
    rotations: |_| {
        vec![
            [
                rotation![START_LAST, BA1.insta(), WINDQUELLER.insta(), SWAP],
                rotation![TACTICAL_STRIKE, NM_FEILIAN_BERINGAL, FINALE, LANCE1, WINDQUELLER],
                vec![rotation![LANCE1.commit(0), DODGE]; 5].concat(),
                rotation![LANCE1, WINDQUELLER.insta(), DISCIPLINE],
            ]
            .concat(),
        ]
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
