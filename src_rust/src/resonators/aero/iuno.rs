use crate::echoes::jinzhou::{
    FALLACY, FALLACY_MAINSLOT, HERON, HERON_MAINSLOT, MOONLIT_CLOUDS, REJUVENATING_GLOW, SIERRA_GALE,
};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::rinascita::{NM_KELPIE, NM_KELPIE_MAINSLOT, WINDWARD};
use crate::echoes::septimont::{COV, MYA, MYA_MAINSLOT};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::resonators::aero::cartethyia::CARTETHYIA_RESONATOR;
use crate::resonators::aero::ciaccona::CIACCONA_RESONATOR;
use crate::resonators::aero::rover_aero::ROVER_AERO_RESONATOR;
use crate::solve::loadout::{EchoSet, LOADOUT, Loadout, NO_SET, five, mixed};
use crate::weapons::battlepass::{AETHER_STRIKE, STONARD};
use crate::weapons::gauntlet::{IUNO_SIG, VERITYS_HANDLE};
use crate::weapons::standard::{ABYSS_SURGES, MARCATO, PULSATION_BRACER};

const IUNO_ACTION: Action = Action { element: AERO, scaling: Scaling::Atk, ..ACTION };
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..IUNO_ACTION };
const GROUNDED: Option<Position> = Some(Position::Grounded);
const MIDAIR: Option<Position> = Some(Position::Midair);

static LUNAR_CYCLE: Gear =
    Gear { name: "Iuno: Lunar Cycle", duration: Duration::Frames(60 * 15), lost_with_it: &[&NEW_MOON], ..BUFF };
static NEW_MOON: Gear = Gear { name: "Iuno: New Moon", ..BUFF };
static CLOSING_REFRAIN_READY: Gear =
    Gear { name: "Iuno: Closing Refrain Ready", duration: Duration::Frames(60 * 5), ..BUFF };
const OUT_OF_CYCLE: Trigger = Trigger::Not(&Trigger::Held(&LUNAR_CYCLE));
const READIES_REFRAIN: Gear =
    Gear { at_cast: &[Change { when: OUT_OF_CYCLE, gives: &[own(&CLOSING_REFRAIN_READY)], ..CHANGE }], ..BUFF };
const STARTS_CYCLE: &[Change] = &[
    Change { when: OUT_OF_CYCLE, takes: &[own(&NEW_MOON)], ..CHANGE },
    Change { gives: &[own(&LUNAR_CYCLE)], ..CHANGE },
];

const BA1_DEF: Action = Action {
    label: "Moonring 1",
    plays: &[play(M1410, "1410001 AM_Attack01")],
    cast_position: GROUNDED,
    lacks: &[&NEW_MOON],
    input_priority: None,
    ..BASIC_ATTACK
};
static BA1: Action = BA1_DEF;
static BA1_SWAP_IN: Action = Action { input: Some(Input::SwapIn), form_of: Some(&BA1), ..BA1_DEF };
static BA2: Action =
    Action { label: "Moonring 2", plays: &[play(M1410, "1410002 AM_Attack02")], after: &[&BA1], ..BASIC_ATTACK };
static BA3: Action = Action {
    label: "Moonring 3",
    plays: &[play(M1410, "1410003 AM_Attack03")],
    after: &[&BA2, &DC],
    gear: READIES_REFRAIN,
    ..BASIC_ATTACK
};
const NO_FORTE: Bullet = Bullet { gives: &[(Kind::Forte1, 0.0)], ..BULLET };
const MA_DEF: Action = Action {
    label: "Moonring Plunge",
    plays: &[play(M1410, "1410100 AM_AirAttack_Start"), play(M1410, "1410100 AM_AirAttack_End midair")],
    cast_position: MIDAIR,
    lacks: &[&NEW_MOON],
    end_position: GROUNDED,
    input_priority: None,
    bullets: &[Bullet { at: At::Hit(1), ..NO_FORTE }, Bullet { at: At::Hit(2), ..NO_FORTE }],
    ..BASIC_ATTACK
};
static MA: Action = MA_DEF;
static MA_SWAP_IN: Action = Action { input: Some(Input::SwapIn), form_of: Some(&MA), ..MA_DEF };
const PAYS_NOTHING: &[(Kind, f64)] = &[(Kind::Concerto, 0.0), (Kind::Forte1, 0.0)];
static DC: Action = Action {
    label: "Moonring",
    cast: Cast::DodgeCounter,
    plays: &[play(M1410, "1410500 AM_Attack02_LimitDodge")],
    casts: PAYS_NOTHING,
    bullets: &[
        Bullet { at: At::Hit(1), ..NO_FORTE },
        Bullet { at: At::Hit(2), ..NO_FORTE },
        Bullet { at: At::Hit(3), gives: &[(Kind::Forte1, 10.0)], ..BULLET },
    ],
    ..IUNO_ACTION
};

const MOONBOW: Action = Action {
    kind: Some(LIBERATION),
    holds: &[&NEW_MOON],
    stamina_rate: NO_REGEN,
    needs: &[Need::Most(Bar::Forte1, 0.0)],
    casts: PAYS_NOTHING,
    ..BASIC_ATTACK
};
const MA1_DEF: Action =
    Action { label: "Moonbow 1", plays: &[play(M1410, "1410101 AM_Attack01_Ex")], input_priority: None, ..MOONBOW };
static MA1: Action = MA1_DEF;
static MA1_SWAP_IN: Action = Action { input: Some(Input::SwapIn), form_of: Some(&MA1), ..MA1_DEF };
static MA2: Action =
    Action { label: "Moonbow 2", plays: &[play(M1410, "1410102 AM_Attack02_Ex")], after: &[&MA1, &FMA1], ..MOONBOW };
static MA3: Action = Action {
    label: "Moonbow 3",
    plays: &[play(M1410, "1410103 AM_Attack03_Ex")],
    after: &[&MA2, &FMA2, &MDC],
    ..MOONBOW
};
static MDC: Action = Action {
    label: "Moonbow",
    cast: Cast::DodgeCounter,
    plays: &[play(M1410, "1410500 AM_Attack02_Ex_LimitDodge")],
    input_priority: None,
    needs: &[],
    ..MOONBOW
};
const ENHANCED_MOONBOW: Action =
    Action { node: Node::Forte, needs: &[Need::Least(Bar::Forte1, 1.0)], casts: &[], ..MOONBOW };
const FMA1_DEF: Action = Action {
    label: "Enhanced Moonbow 1",
    plays: &[play(M1410, "1410101 AM_Attack01_Ex 2ae167bf")],
    input_priority: None,
    ..ENHANCED_MOONBOW
};
static FMA1: Action = FMA1_DEF;
static FMA1_SWAP_IN: Action = Action { input: Some(Input::SwapIn), form_of: Some(&FMA1), ..FMA1_DEF };
static FMA2: Action = Action {
    label: "Enhanced Moonbow 2",
    plays: &[play(M1410, "1410102 AM_Attack02_Ex 2ae167bf")],
    after: &[&FMA1, &MA1],
    ..ENHANCED_MOONBOW
};
static FMA3: Action = Action {
    label: "Enhanced Moonbow 3",
    plays: &[play(M1410, "1410103 AM_Attack03_Ex 2ae167bf")],
    after: &[&FMA2, &MA2, &MDC],
    ..ENHANCED_MOONBOW
};

static PULSE_OF_ORIGINS: Action = Action {
    label: "Pulse of Origins",
    cast: Cast::Skill,
    plays: &[play(M1410, "1410201 AM_Skill01")],
    gear: READIES_REFRAIN,
    ..IUNO_ACTION
};
static CLOSING_REFRAIN: Action = Action {
    label: "Closing Refrain",
    cast: Cast::Skill,
    plays: &[play(M1410, "1410202 AM_Skill02")],
    input_priority: Some(1),
    holds: &[&CLOSING_REFRAIN_READY],
    gear: Gear { at_cast: &[Change { takes: &[own(&CLOSING_REFRAIN_READY)], ..CHANGE }], at_end: STARTS_CYCLE, ..BUFF },
    ..IUNO_ACTION
};
static ARC_COOLDOWN: Cooldown = Cooldown { frames: 60 * 10, charges: 2, ..COOLDOWN };
static ARC_BEYOND_THE_EDGE: Action = Action {
    label: "Arc Beyond the Edge",
    cast: Cast::Skill,
    plays: &[play(M1410, "1410204 AM_Skill03")],
    input_priority: Some(2),
    shared_cooldown: Some(&ARC_COOLDOWN),
    casts: &[(Kind::Forte1, 0.0)],
    ..MOONBOW
};
static ENHANCED_ARC: Action = Action {
    label: "Enhanced Arc Beyond the Edge",
    cast: Cast::Skill,
    plays: &[play(M1410, "1410204 AM_Skill03 2ae167bf")],
    input_priority: Some(2),
    shared_cooldown: Some(&ARC_COOLDOWN),
    casts: &[(Kind::Concerto, 1800.0)],
    ..ENHANCED_MOONBOW
};

static BENEATH_LUNAR_TIDES: Action = Action {
    label: "Beneath Lunar Tides",
    cast: Cast::Liberation,
    plays: &[play(M1410, "1410300 AM_Burst01")],
    gear: Gear { at_end: STARTS_CYCLE, ..BUFF },
    ..IUNO_ACTION
};
static ILLUMINATED_MANIFESTATION: Action = Action {
    label: "Illuminated Manifestation",
    cast: Cast::Intro,
    plays: &[play(M1410, "1410600 AM_SkillQte")],
    gear: READIES_REFRAIN,
    ..IUNO_ACTION
};
static FROM_GLOOM_TO_GLEAM: Action = Action {
    label: "From Gloom to Gleam",
    cast: Cast::Outro,
    kind: Some(OUTRO),
    end_skill: Some(0),
    bullets: &[Bullet { mv: Some(10000.0), ..BULLET }],
    gear: Gear { at_cast: &[Change { gives: &[qte(&IUNO_OUTRO)], ..CHANGE }], ..BUFF },
    ..IUNO_ACTION
};

const FLUX: Action =
    Action { cast: Cast::Heavy, kind: Some(LIBERATION), node: Node::Forte, input: Some(Input::Jump), ..IUNO_ACTION };
static FLUX_MOONBOW: Action = Action {
    label: "Flux: Moonbow",
    plays: &[play(M1410, "1410004 AM_Attack04_Ex")],
    holds: &[&LUNAR_CYCLE],
    stamina_rate: NO_REGEN,
    end_position: MIDAIR,
    gear: Gear { at_cast: &[Change { gives: &[own(&NEW_MOON)], ..CHANGE }], ..BUFF },
    ..FLUX
};
static FLUX_MOONRING: Action = Action {
    label: "Flux: Moonring",
    plays: &[play(M1410, "1410005 AM_Attack04")],
    input_priority: Some(1),
    holds: &[&NEW_MOON],
    gear: Gear { at_cast: &[Change { takes: &[own(&NEW_MOON)], ..CHANGE }], ..BUFF },
    ..FLUX
};
static ABSOLUTE_FULLNESS: Action = Action {
    label: "Absolute Fullness",
    cast: Cast::Heavy,
    kind: Some(LIBERATION),
    node: Node::Forte,
    plays: &[play(M1410, "1410205 AM_Skill04")],
    cooldown: Some(60 * 25),
    input_priority: Some(2),
    needs: &[Need::Least(Bar::Concerto, 10000.0)],
    gear: Gear {
        at_cast: &[
            Change { gives: &[team(&FULL_MOON_DOMAIN)], ..CHANGE },
            Change { takes: &[own(&LUNAR_CYCLE), own(&NEW_MOON)], ..CHANGE },
            Change { when: Trigger::Held(&S6), gives: &[own(&LUNAR_CYCLE), own(&NEW_MOON)], ..CHANGE },
        ],
        ..BUFF
    },
    ..IUNO_ACTION
};

static BLESSING_OF_THE_WAN_LIGHT: Gear = Gear {
    name: "Iuno: Blessing of the Wan Light",
    max_stacks: 10,
    duration: Duration::Frames(60 * 10),
    stats: &[(Amp, 4.0, ANY)],
    per_stack: true,
    apply: Some(|f, row| {
        if f.stacks >= 10 && f.stacks_on(f.member_of(&IUNO_RESONATOR), &S2) > 0 {
            row.credit(&S2, |row| row.add(Amp, 40.0, ANY));
        }
    }),
    lost_on_swap: true,
    ..BUFF
};
static FULL_MOON_DOMAIN: Gear = Gear {
    name: "Iuno: Full Moon Domain",
    duration: Duration::Frames(60 * 30),
    tick: Some(Tick {
        every: Every::Frames(60 * 5),
        fire: Fire::Now(|f| {
            if f.is_active() {
                f.add_stamina(2000.0);
            }
        }),
        ..TICK
    }),
    grants: &[Change {
        when: Trigger::Applied(&[&SHIELD]),
        gives: &[own(&BLESSING_OF_THE_WAN_LIGHT).each()],
        ..CHANGE
    }],
    ..BUFF
};
static IUNO_OUTRO: Gear = Gear {
    name: "Iuno: Outro",
    duration: Duration::Frames(60 * 14),
    stats: &[(Amp, 50.0, HEAVY)],
    lost_on_swap: true,
    ..BUFF
};

static INHERENT_1: Gear = Gear { name: "Inherent: Waxing Ascent", ..PIECE };
static INHERENT_2: Gear = Gear {
    name: "Inherent: Derivation",
    at_cast: &[Change {
        when: Trigger::Cast(&[Cast::Intro, Cast::Liberation]),
        gives: &[own(&BLESSING_OF_THE_WAN_LIGHT).n(5)],
        ..CHANGE
    }],
    ..PIECE
};

static S1_REGEN: Gear = Gear {
    name: "Iuno S1: Wax or Wane, All Gild the Bough (Energy)",
    tick: Some(Tick {
        every: Every::By(|f| if f.team_stacks(&FULL_MOON_DOMAIN) > 0 && f.on_field == Some(f.who) { 60 } else { 0 }),
        fire: Fire::Now(|f| f.add_gain(&Gain { energy: 100.0, ..GAIN })),
        ..TICK
    }),
    ..BUFF
};
static S1: Gear = Gear {
    name: "Iuno S1: Wax or Wane, All Gild the Bough",
    at_start: &[Change { gives: &[own(&S1_REGEN)], ..CHANGE }],
    stats: &[(BonusAtk, 40.0, ANY)],
    when: Trigger::Held(&LUNAR_CYCLE),
    ..PIECE
};
static S2: Gear = Gear { name: "Iuno S2: Day or Night, Let This Be Eternal", ..PIECE };
const MOONBOWS: [&Action; 7] = [&MA1, &MA2, &MA3, &MDC, &FMA1, &FMA2, &FMA3];
const ARCS: &[&Action] = &[&ARC_BEYOND_THE_EDGE, &ENHANCED_ARC];
static S3: Gear = Gear {
    name: "Iuno S3: I Drink Deep of Their Forgetting",
    on_cast: Some(|f| {
        if !f.runs_any(ARCS) {
            return;
        }
        if let Some(stage) = MOONBOWS.into_iter().find(|a| f.after(a)) {
            f.chain_as(stage.press());
        }
    }),
    stats: &[(Amp, 65.0, ANY)],
    when: Trigger::All(&[
        Trigger::Any(&[Trigger::Action(&MOONBOWS), Trigger::Action(ARCS)]),
        Trigger::Held(&LUNAR_CYCLE),
    ]),
    ..PIECE
};
static S4: Gear = Gear {
    name: "Iuno S4: Rainy Season Dwell in My Eyes",
    on_hit: Some(|f| {
        if f.runs(&ABSOLUTE_FULLNESS) {
            for other in (0..f.team()).filter(|&i| i != f.who).collect::<Vec<_>>() {
                f.apply_on(other, &BLESSING_OF_THE_WAN_LIGHT, 1);
            }
        }
    }),
    ..PIECE
};
static S5: Gear = Gear { name: "Iuno S5: A Thousand Futile Glimpses", stats: &[(DmgBonus, 20.0, LIBERATION)], ..PIECE };
const FULLNESS: Trigger = Trigger::Action(&[&ABSOLUTE_FULLNESS]);
static S6: Gear = Gear {
    name: "Iuno S6: I Am the Constant in the Chaos",
    stats: &[(AddMv, 160000.0, ANY)],
    when: FULLNESS,
    on_cast: Some(|f| {
        if f.runs(&ABSOLUTE_FULLNESS) {
            f.reset_cooldown(&ENHANCED_ARC, i32::MAX / 2);
        }
    }),
    at_hit: &[Change { when: FULLNESS, gains: Some(Gain { forte: [100.0, 0.0, 0.0], ..GAIN }), ..CHANGE }],
    ..PIECE
};

static TALENTS: Gear =
    Gear { name: "Iuno: Talents", stats: &[(CritRate, 8.0, ANY), (BonusAtk, 11.9999997, ANY)], ..PIECE };
pub static IUNO_RESONATOR: Resonator = Resonator {
    id: 1410,
    name: "Iuno",
    element: AERO,
    weapon: WeaponType::Gauntlets,
    body: Body::FemaleM,
    stats: &[(BaseHp, 10525.0, ANY), (BaseAtk, 450.0, ANY), (BaseDef, 1124.4424, ANY)],
    gear: Gear {
        name: "Iuno",
        at_cast: &[Change {
            when: Trigger::Action(&[
                &BA1,
                &BA2,
                &BA3,
                &DC,
                &MA1,
                &MA2,
                &MA3,
                &MDC,
                &PULSE_OF_ORIGINS,
                &CLOSING_REFRAIN,
                &ARC_BEYOND_THE_EDGE,
                &BENEATH_LUNAR_TIDES,
                &ILLUMINATED_MANIFESTATION,
                &FLUX_MOONBOW,
                &FLUX_MOONRING,
                &FMA1,
                &FMA2,
                &FMA3,
                &ENHANCED_ARC,
                &ABSOLUTE_FULLNESS,
            ]),
            gives: &[own(&SHIELD)],
            ..CHANGE
        }],
        ..PIECE
    },
    talent: &TALENTS,
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 12500.0,
    max_forte: [100.0, 0.0, 0.0],
    actions: &[
        &BA1,
        &BA1_SWAP_IN,
        &BA2,
        &BA3,
        &MA,
        &MA_SWAP_IN,
        &DC,
        &MA1,
        &MA1_SWAP_IN,
        &MA2,
        &MA3,
        &MDC,
        &PULSE_OF_ORIGINS,
        &CLOSING_REFRAIN,
        &ARC_BEYOND_THE_EDGE,
        &BENEATH_LUNAR_TIDES,
        &ILLUMINATED_MANIFESTATION,
        &FROM_GLOOM_TO_GLEAM,
        &FLUX_MOONBOW,
        &FLUX_MOONRING,
        &FMA1,
        &FMA1_SWAP_IN,
        &FMA2,
        &FMA3,
        &ENHANCED_ARC,
        &ABSOLUTE_FULLNESS,
    ],
    ..RESONATOR
};

const MA123: Group = Group(&[&MA1, &MA2, &MA3]);
const FMA123: Group = Group(&[&FMA1, &FMA2, &FMA3]);
const MYA_SET: EchoSet = mixed(&MYA_MAINSLOT, [(&COV, 3), (&SIERRA_GALE, 2), NO_SET]);
const BUILD: Loadout = Loadout {
    resonator: &IUNO_RESONATOR,
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Aero3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::Liberation, Sub::AtkPct, Sub::FlatAtk, Sub::Skill]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::Liberation, Sub::AtkPct, Sub::FlatAtk, Sub::Skill, Sub::Basic])
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
pub static IUNO: Loadout = Loadout {
    id: 14101,
    weapons: &[&IUNO_SIG, &PULSATION_BRACER, &MARCATO, &ABYSS_SURGES, &VERITYS_HANDLE, &STONARD, &AETHER_STRIKE],
    sets: &[MYA_SET, five(&HERON_MAINSLOT, &MOONLIT_CLOUDS), five(&FALLACY_MAINSLOT, &REJUVENATING_GLOW)],
    rotations: |_| {
        vec![rotation![
            ILLUMINATED_MANIFESTATION,
            MYA,
            HERON.insta().then(DODGE),
            FALLACY,
            NM_KELPIE.insta().then(DODGE),
            BENEATH_LUNAR_TIDES,
            FLUX_MOONBOW,
            FMA123,
            ENHANCED_ARC.commit(0),
            DODGE,
            ENHANCED_ARC,
            ABSOLUTE_FULLNESS.insta(),
            FROM_GLOOM_TO_GLEAM,
        ]]
    },
    ..BUILD
};
pub static IUNO_MDPS: Loadout = Loadout {
    id: 14102,
    weapons: &[&IUNO_SIG, &PULSATION_BRACER, &ABYSS_SURGES, &VERITYS_HANDLE, &STONARD, &AETHER_STRIKE],
    sets: &[
        MYA_SET,
        five(&NM_KELPIE_MAINSLOT, &WINDWARD).requires(&[
            &CARTETHYIA_RESONATOR,
            &CIACCONA_RESONATOR,
            &ROVER_AERO_RESONATOR,
        ]),
    ],
    rotations: |sequence| {
        if sequence < 6 {
            return vec![rotation![
                ILLUMINATED_MANIFESTATION,
                CLOSING_REFRAIN,
                FLUX_MOONBOW,
                ENHANCED_ARC.commit(0),
                DODGE,
                FMA123,
                MYA,
                BENEATH_LUNAR_TIDES,
                FMA123,
                ENHANCED_ARC,
                MA123,
                ABSOLUTE_FULLNESS.insta(),
                FROM_GLOOM_TO_GLEAM,
            ]];
        }
        vec![rotation![
            ILLUMINATED_MANIFESTATION,
            BENEATH_LUNAR_TIDES,
            FLUX_MOONBOW,
            ENHANCED_ARC.commit(0),
            DODGE,
            FMA123,
            ENHANCED_ARC,
            ABSOLUTE_FULLNESS,
            MYA,
            ENHANCED_ARC,
            FMA123,
            ENHANCED_ARC,
            FROM_GLOOM_TO_GLEAM,
        ]]
    },
    ..BUILD
};
