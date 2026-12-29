use crate::buffs;
use crate::buffs::B1404;
use crate::cooldowns::K1404;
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

const JIYAN_ACTION: Action = Action { renames: &[(Forte1, Kind::None), (Forte2, Forte1)], ..ACTION };
const NEXT_BASIC: Action = Action { input_priority: 1, ..JIYAN_ACTION };

static HA: Action = Action {
    label: "Lone Lance",
    plays: &[play(M1404, "1404100 AM_attack6")],
    cast_position: Grounded,
    ..JIYAN_ACTION
};
static ABYSSAL_SLASH: Action = Action {
    label: "Abyssal Slash",
    plays: &[play(M1404, "1404100 AM_attack6_1").alone()],
    input: Input::Auto,
    after: &[&HA],
    ..JIYAN_ACTION
};
static WINDBORNE_STRIKE: Action = Action {
    label: "Windborne Strike",
    plays: &[play(M1404, "1404100 AM_attack6_2").alone()],
    input_priority: 1,
    after: &[&HA],
    end_position: Midair,
    ..JIYAN_ACTION
};
static MA: Action = Action {
    label: "Lone Lance Plunge",
    plays: &[play(M1404, "1404007 AM_AirAttack02_End01 midair")],
    cast_position: Midair,
    end_position: Grounded,
    ..JIYAN_ACTION
};
static BA1: Action = Action {
    label: "Lone Lance 1",
    plays: &[play(M1404, "1404001 AM_attack1")],
    cast_position: Grounded,
    lacks: &[&QINGLOONG_MODE],
    ..JIYAN_ACTION
};
static MA2: Action = Action {
    label: "Lone Lance Plunge (Follow-Up)",
    plays: &[play(M1404, "1404008 AM_AirAttack02_End02")],
    after: &[&MA],
    cast_position: Grounded,
    lacks: &[&QINGLOONG_MODE],
    ..NEXT_BASIC
};
static DC: Action = Action {
    label: "Lone Lance",
    plays: &[play(M1404, "1404407 AM_attack4_LimitDodge")],
    cast_position: Grounded,
    ..JIYAN_ACTION
};

static QINGLOONG_MODE: Effect = Effect { rows: rows(&[buff(1404300001)]), duration: B1404.lasts(1404300001), ..BUFF };

static BA2: Action = Action {
    label: "Lone Lance 2",
    plays: &[play(M1404, "1404002 AM_attack2")],
    after: &[&BA1, &ABYSSAL_SLASH],
    ..NEXT_BASIC
};
static BA2_SWAP_IN: Action = Action {
    label: "Lone Lance 2 (Swap-In)",
    plays: &[play(M1404, "1404901 AM_SwitchSkill")],
    cast_position: Grounded,
    input: Input::SwapIn,
    form_of: Some(&BA2),
    ..JIYAN_ACTION
};
static BA3: Action =
    Action { label: "Lone Lance 3", plays: &[play(M1404, "1404003 AM_attack3")], after: &[&BA2, &MA2], ..NEXT_BASIC };
static BA4: Action =
    Action { label: "Lone Lance 4", plays: &[play(M1404, "1404004 AM_attack4")], after: &[&BA3], ..NEXT_BASIC };
static BA5: Action = Action {
    label: "Lone Lance 5",
    plays: &[play(M1404, "1404005 AM_attack5")],
    after: &[&BA4, &DC, &LANCE1, &LANCE2, &LANCE3],
    ..NEXT_BASIC
};

static WINDQUELLER_BONUS: Effect = Effect {
    name: "Jiyan: Windqueller",
    rows: rows(&[buff(1404900062), buff(1404900065)]),
    stats: &[B1404.line(1404900065)],
    ..B1404.buff(1404900062)
};
static WINDQUELLER_CD: Cooldown = Cooldown { upgrade: K1404.upgrade(&S1, 1404201), ..K1404.cooldown(1404200) };
static WINDQUELLER: Action = Action {
    label: "Windqueller",
    plays: &[play(M1404, "1404200 AM_Skill01")],
    shared_cooldown: Some(&WINDQUELLER_CD),
    effect: Effect {
        on_cast: Some(|f| {
            let cost = if f.is_held(&S1) { 15.0 } else { 30.0 };
            if !f.is_held(&QINGLOONG_MODE) {
                if f.forte(1) < cost {
                    return;
                }
                f.gain(&[(Forte1, -cost)]);
            }
            f.apply(&WINDQUELLER_BONUS, 1);
        }),
        ..BUFF
    },
    ..JIYAN_ACTION
};
static BANNER_OF_TRIUMPH: Action = Action {
    label: "Banner of Triumph",
    plays: &[play(M1404, "1404006 AM_AirAttack01_Start")],
    after: &[&WINDBORNE_STRIKE, &WINDQUELLER],
    cast_position: Midair,
    ..NEXT_BASIC
};
static BANNER_OF_TRIUMPH_SWAP_IN: Action = Action {
    label: "Banner of Triumph (Swap-In)",
    plays: &[play(M1404, "1404902 AM_AirAttack01_Start")],
    cast_position: Midair,
    input: Input::SwapIn,
    form_of: Some(&BANNER_OF_TRIUMPH),
    ..JIYAN_ACTION
};

static EMERALD_STORM_CD: Cooldown = K1404.cooldown(1404300);
const EMERALD_STORM: Action = Action {
    shared_cooldown: Some(&EMERALD_STORM_CD),
    effect: Effect { at_cast: &[Change { gives: &[own(&QINGLOONG_MODE)], ..CHANGE }], ..BUFF },
    ..JIYAN_ACTION
};
static PRELUDE: Action = Action {
    label: "Emerald Storm: Prelude",
    plays: &[play(M1404, "1404300 AM_BurstStart")],
    cast_position: Grounded,
    ..EMERALD_STORM
};
static FINALE: Action = Action {
    label: "Emerald Storm: Finale",
    plays: &[play(M1404, "1404304 AM_Burst_Attack04")],
    input_priority: 1,
    needs: &[Need::Least(Forte1, 30.0)],
    bullets: &[Bullet { at: At::Effect(Forte2), ..BULLET }],
    ..EMERALD_STORM
};

const LANCE_OF_QINGLOONG: Action =
    Action { node: Node::Liberation, input_priority: 3, holds: &[&QINGLOONG_MODE], ..JIYAN_ACTION };
static LANCE1: Action = Action {
    label: "Lance of Qingloong 1",
    plays: &[play(M1404, "1404301 AM_Burst_NewAttack03")],
    input_priority: 2,
    cast_position: Grounded,
    ..LANCE_OF_QINGLOONG
};
static LANCE1_HOLD: Action =
    Action { cast_position: Grounded, holds: &[&QINGLOONG_MODE], ..on_input(&LANCE1, Input::BasicHold) };
static LANCE_DC: Action = Action {
    label: "Lance of Qingloong",
    cast: Cast::DodgeCounter,
    subcast: Cast::Heavy,
    plays: &[play(M1404, "1404408 AM_Burst_NewAttack03_LimitDodge")],
    input_priority: 11,
    cast_position: Grounded,
    ..LANCE_OF_QINGLOONG
};
static LANCE2: Action = Action {
    label: "Lance of Qingloong 2",
    also: &[Input::BasicHold],
    plays: &[play(M1404, "1404302 AM_Burst_NewAttack01")],
    after: &[&LANCE1, &LANCE_DC],
    ..LANCE_OF_QINGLOONG
};
static LANCE3: Action = Action {
    label: "Lance of Qingloong 3",
    also: &[Input::BasicHold],
    plays: &[play(M1404, "1404303 AM_Burst_NewAttack02")],
    after: &[&LANCE2],
    ..LANCE_OF_QINGLOONG
};

static TACTICAL_STRIKE: Action =
    Action { label: "Tactical Strike", plays: &[play(M1404, "1404601 AM_SkillQTE")], ..JIYAN_ACTION };
static DISCIPLINE: Action = Action {
    label: "Discipline",
    input: Input::SwapOut,
    cast: Cast::Outro,
    effect: Effect { at_cast: &[Change { gives: &[qte(&JIYAN_OUTRO).n(2)], ..CHANGE }], ..BUFF },
    ..JIYAN_ACTION
};
const COORDINATED_LANCE: Action =
    Action { label: "Outro - Discipline (Coordinated Lance)", field: true, ..JIYAN_ACTION };
static DISCIPLINE_LANCE: Action = Action { plays: &[play(M1404, "bullet 1404009014").apart()], ..COORDINATED_LANCE };
static DISCIPLINE_LANCE_S5: Action = Action { plays: &[play(M1404, "bullet 1404009015").apart()], ..COORDINATED_LANCE };
static LANCE_GAP: Effect = Effect { rows: rows(&[buff(2002201211)]), duration: B1404.cooldown(2002201211), ..BUFF };
static JIYAN_OUTRO: Effect = Effect {
    name: "Jiyan: Outro",
    rows: rows(&[buff(2002201211)]),
    max_stacks: 2,
    duration: B1404.lasts(2002201211),
    on_after_hit: Some(|f| {
        if f.is_type(HEAVY) && !f.is_held(&LANCE_GAP) {
            let jiyan = f.member_of(&JIYAN_RESONATOR);
            f.queue_on(jiyan, if f.holds(jiyan, &S5) { &DISCIPLINE_LANCE_S5 } else { &DISCIPLINE_LANCE });
            f.apply(&LANCE_GAP, 1);
            f.remove(&JIYAN_OUTRO, 1);
        }
    }),
    ..BUFF
};

static HEAVENLY_BALANCE: Effect = Effect { name: "Inherent: Heavenly Balance", ..B1404.buff(1404801002) };
static INHERENT_1: Effect = Effect {
    name: "Inherent: Heavenly Balance",
    rows: rows(&[buff(1404801001)]),
    at_cast: &[Change { when: Trigger::Cast(&[Cast::Intro]), gives: &[own(&HEAVENLY_BALANCE)], ..CHANGE }],
    ..PIECE
};
static TEMPEST_TAMING: Effect = Effect { name: "Inherent: Tempest Taming", ..B1404.buff(1404802002) };
static INHERENT_2: Effect = Effect {
    name: "Inherent: Tempest Taming",
    rows: rows(&[buff(1404802001)]),
    after_hit: &[Change { gives: &[own(&TEMPEST_TAMING)], ..CHANGE }],
    ..PIECE
};

static S1: Effect = Effect { name: "Jiyan S1: Benevolence", ..PIECE };
const ON_INTRO: Trigger = Trigger::Action(&[&TACTICAL_STRIKE]);
static S2: Effect = Effect {
    name: "Jiyan S2: Versatility",
    rows: rows(&[buff(1404902001)]),
    at_cast: &[Change {
        when: Trigger::All(&[ON_INTRO, Trigger::Not(&Trigger::Held(&VERSATILITY))]),
        gives: &[own(&VERSATILITY)],
        gains: &[(Forte1, 30.0)],
        ..CHANGE
    }],
    ..PIECE
};
static VERSATILITY: Effect = Effect { name: "Jiyan S2: Versatility", ..B1404.buff(1404902003) };
static S3: Effect = Effect {
    name: "Jiyan S3: Spectation",
    rows: rows(&[buff(1404903002)]),
    at_cast: &[Change {
        when: Trigger::Action(&[&WINDQUELLER, &PRELUDE, &FINALE, &TACTICAL_STRIKE]),
        gives: &[own(&SPECTATION)],
        ..CHANGE
    }],
    ..PIECE
};
static SPECTATION: Effect = Effect { name: "Jiyan S3: Spectation", ..buffs!(B1404, 1404903003, 1404903004) };
static S4: Effect = Effect {
    name: "Jiyan S4: Prudence",
    rows: rows(&[buff(1404904001)]),
    at_cast: &[Change { when: Trigger::Action(&[&PRELUDE, &FINALE]), gives: &[team(&PRUDENCE)], ..CHANGE }],
    ..PIECE
};
static PRUDENCE: Effect = Effect { name: "Jiyan S4: Prudence", ..B1404.buff(1404904002) };
static S5: Effect = Effect {
    name: "Jiyan S5: Resolution",
    rows: rows(&[buff(1404905001), buff(1404905002)]),
    at_cast: &[Change { when: ON_INTRO, gives: &[own(&RESOLUTION).n(15)], ..CHANGE }],
    after_hit: &[Change { gives: &[own(&RESOLUTION)], ..CHANGE }],
    ..PIECE
};
static RESOLUTION: Effect = Effect { name: "Jiyan S5: Resolution", ..B1404.buff(1404905003) };
static S6: Effect = Effect {
    name: "Jiyan S6: Fortitude",
    rows: rows(&[buff(1404906001)]),
    at_cast: &[Change {
        when: Trigger::Any(&[Trigger::Cast(&[Cast::Heavy]), ON_INTRO, Trigger::Action(&[&WINDQUELLER])]),
        gives: &[own(&MOMENTUM)],
        ..CHANGE
    }],
    ..PIECE
};
static MOMENTUM: Effect = Effect {
    name: "Jiyan S6: Momentum",
    rows: rows(&[buff(1404906002), buff(1404906003)]),
    max_stacks: 2,
    stats: &[(MulMv, 120.0, ANY)],
    per_stack: true,
    when: Trigger::Action(&[&FINALE]),
    lost_at_end: Trigger::Action(&[&FINALE]),
    ..BUFF
};

static MATRIX: Effect =
    Effect { name: "Jiyan: Matrix Buff", rows: rows(&[buff(9102000101)]), stats: matrix_stats!(25.0), ..PIECE };
pub static JIYAN_RESONATOR: Resonator =
    Resonator { matrix: Some(&MATRIX), max_forte: Some([60.0, 0.0, 0.0]), ..resonator!(1404, "Jiyan") };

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
                rotation![TACTICAL_STRIKE, NM_FEILIAN_BERINGAL, FINALE, LANCE1_HOLD, WINDQUELLER],
                rotation![LANCE1_HOLD.commit(0), DODGE],
                vec![rotation![LANCE1.commit(0), DODGE]; 4].concat(),
                rotation![LANCE1, WINDQUELLER.insta(), DISCIPLINE],
            ]
            .concat(),
        ]
    },
    ..LOADOUT
};
