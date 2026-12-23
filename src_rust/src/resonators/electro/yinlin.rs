use crate::echoes::jinzhou::{HERON, HERON_MAINSLOT, MOONLIT_CLOUDS, NM_TEMPEST_MEPHIS, NM_TEMPEST_MEPHIS_MAINSLOT};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::rinascita::EMPYREAN_ANTHEM;
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::matrix_stats;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::AUGMENT;
use crate::weapons::rectifier::{LETHEAN_ELEGY, STRINGMASTER};
use crate::weapons::standard::{BOSON_ASTROLABE, COSMIC_RIPPLES};

const YINLIN_ACTION: Action = Action { element: ELECTRO, scaling: Scaling::Atk, ..ACTION };
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..YINLIN_ACTION };
const GROUNDED: Option<Position> = Some(Position::Grounded);
const MIDAIR: Option<Position> = Some(Position::Midair);

static BA1: Action = Action {
    label: "Zapstring's Dance 1",
    plays: &[play(M1302, "1302001 AM_Attack01")],
    cast_position: GROUNDED,
    input_priority: None,
    ..BASIC_ATTACK
};
static BA2: Action = Action {
    label: "Zapstring's Dance 2",
    plays: &[play(M1302, "1302002 AM_Attack02")],
    after: &[&BA1],
    ..BASIC_ATTACK
};
static BA2_SWAP_IN: Action = Action { cast_position: GROUNDED, ..on_input(&BA2, Input::SwapIn) };
static BA3: Action = Action {
    label: "Zapstring's Dance 3",
    plays: &[play(M1302, "1302003 AM_Attack03")],
    after: &[&BA2],
    ..BASIC_ATTACK
};
static BA4: Action = Action {
    label: "Zapstring's Dance 4",
    plays: &[play(M1302, "1302004 AM_Attack04")],
    after: &[&BA3, &RAGING_STORM],
    ..BASIC_ATTACK
};
static HA: Action = Action {
    label: "Zapstring's Dance",
    cast: Cast::Heavy,
    plays: &[play(M1302, "1302010 AM_XuliAttack01")],
    ..YINLIN_ACTION
};
static MA: Action = Action {
    label: "Zapstring's Dance Plunge",
    cast: Cast::Basic,
    plays: &[play(M1302, "1302060 AM_Airattack_End midair")],
    cast_position: MIDAIR,
    end_position: GROUNDED,
    ..YINLIN_ACTION
};
static MA_SWAP_IN: Action = Action { cast_position: MIDAIR, ..on_input(&MA, Input::SwapIn) };
static DC: Action = Action {
    label: "Zapstring's Dance",
    cast: Cast::DodgeCounter,
    plays: &[play(M1302, "1302070 AM_LimitAttack")],
    ..YINLIN_ACTION
};

static LIGHTNING_EXECUTION_READY: Gear =
    Gear { name: "Yinlin: Lightning Execution Ready", duration: Duration::Frames(60 * 8), lost_on_swap: true, ..BUFF };
static MAGNETIC_ROAR: Action = Action {
    label: "Magnetic Roar",
    cast: Cast::Skill,
    plays: &[play(M1302, "1302020 AM_Skill01")],
    gear: Gear {
        on_cast: Some(|f| f.hold(&EXECUTION_MODE, 4)),
        at_cast: &[Change { gives: &[own(&LIGHTNING_EXECUTION_READY)], ..CHANGE }],
        ..BUFF
    },
    ..YINLIN_ACTION
};
static LIGHTNING_EXECUTION: Action = Action {
    label: "Lightning Execution",
    cast: Cast::Skill,
    plays: &[play(M1302, "1302021 AM_Skill02")],
    input_priority: Some(1),
    holds: &[&LIGHTNING_EXECUTION_READY],
    cooldown: Some(0),
    gear: Gear { at_cast: &[Change { takes: &[own(&LIGHTNING_EXECUTION_READY)], ..CHANGE }], ..BUFF },
    ..YINLIN_ACTION
};
static ELECTROMAGNETIC_BLAST: Action = Action {
    label: "Skill - Electromagnetic Blast",
    node: Node::Skill,
    kind: Some(SKILL),
    bullets: &[Bullet { mv: Some(1989.0), gives: &[(Kind::Concerto, 500.0), (Kind::Forte1, 500.0)], ..BULLET }],
    ..YINLIN_ACTION
};
static THUNDERING_WRATH: Action = Action {
    label: "Thundering Wrath",
    cast: Cast::Liberation,
    plays: &[play(M1302, "1302040 AM_Burst01")],
    ..YINLIN_ACTION
};

const MARKED: Trigger = Trigger::Enemy(&SINNERS_MARK);
static CHAMELEON_CIPHER: Action = Action {
    label: "Chameleon Cipher",
    cast: Cast::Heavy,
    node: Node::Forte,
    plays: &[play(M1302, "1302013 AM_Attack06")],
    input_priority: Some(1),
    needs: &[Need::Least(Bar::Forte1, 10000.0)],
    bullets: &[Bullet {
        at: At::Hit(1),
        at_hit: &[Change {
            when: MARKED,
            takes: &[enemy(&SINNERS_MARK)],
            gives: &[enemy(&PUNISHMENT_MARK).n(18)],
            ..CHANGE
        }],
        ..BULLET
    }],
    ..YINLIN_ACTION
};
static JUDGMENT_STRIKE: Action = Action {
    label: "Forte - Judgment Strike",
    node: Node::Forte,
    kind: Some(SKILL),
    subtype: COORDINATED,
    bullets: &[Bullet { mv: Some(7864.0), ..BULLET }],
    field: true,
    ..YINLIN_ACTION
};
static FURIOUS_THUNDER: Action = Action {
    label: "Skill - Furious Thunder (S6)",
    node: Node::Skill,
    kind: Some(SKILL),
    bullets: &[Bullet { mv: Some(41959.0), ..BULLET }],
    ..YINLIN_ACTION
};

static RAGING_STORM: Action = Action {
    label: "Raging Storm",
    cast: Cast::Intro,
    plays: &[play(M1302, "1302050 AM_SkillQte")],
    casts: &[(Kind::Energy, 800.0)],
    ..YINLIN_ACTION
};
static STRATEGIST: Action = Action {
    label: "Strategist",
    cast: Cast::Outro,
    gear: Gear { at_cast: &[Change { gives: &[qte(&YINLIN_OUTRO)], ..CHANGE }], ..BUFF },
    ..YINLIN_ACTION
};

static SINNERS_MARK: Gear = Gear {
    name: "Yinlin: Sinner's Mark",
    at_cast: &[Change {
        when: Trigger::All(&[Trigger::SwapOut, Trigger::Held(&YINLIN_RESONATOR.gear)]),
        takes: &[enemy(&SINNERS_MARK)],
        ..CHANGE
    }],
    ..BUFF
};
static PUNISHMENT_MARK: Gear =
    coordinated("Yinlin: Punishment Mark", 18, 60, &YINLIN_RESONATOR, Fire::Play(&JUDGMENT_STRIKE)).in_field();
static EXECUTION_MODE: Gear = Gear {
    name: "Yinlin: Execution Mode",
    max_stacks: 4,
    duration: Duration::Frames(60 * 10),
    at_cast: &[Change {
        when: Trigger::All(&[Trigger::Cast(&[Cast::Basic, Cast::DodgeCounter]), MARKED]),
        takes: &[own(&EXECUTION_MODE).n(1)],
        plays: &[&ELECTROMAGNETIC_BLAST],
        ..CHANGE
    }],
    ..BUFF
};

static PAIN_IMMERSION: Gear = Gear {
    name: "Inherent: Pain Immersion",
    duration: Duration::Frames(60 * 5),
    stats: &[(CritRate, 15.0, ANY)],
    ..BUFF
};
static INHERENT_1: Gear = Gear {
    name: "Inherent: Pain Immersion",
    grants: &[Change { when: Trigger::Action(&[&MAGNETIC_ROAR]), gives: &[own(&PAIN_IMMERSION)], ..CHANGE }],
    ..PIECE
};
static DEADLY_FOCUS: Gear = Gear {
    name: "Inherent: Deadly Focus",
    duration: Duration::Frames(60 * 4),
    stats: &[(BonusAtk, 10.0, ANY)],
    ..BUFF
};
const EXECUTES_MARKED: Trigger = Trigger::All(&[Trigger::Action(&[&LIGHTNING_EXECUTION]), MARKED]);
static INHERENT_2: Gear = Gear {
    name: "Inherent: Deadly Focus",
    stats: &[(DmgBonus, 10.0, ANY)],
    when: EXECUTES_MARKED,
    at_end: &[Change { when: EXECUTES_MARKED, gives: &[own(&DEADLY_FOCUS)], ..CHANGE }],
    ..PIECE
};

static YINLIN_OUTRO: Gear = Gear {
    name: "Yinlin: Outro",
    duration: Duration::Frames(60 * 14),
    stats: &[(Amp, 20.0, ELECTRO), (Amp, 25.0, LIBERATION)],
    lost_on_swap: true,
    ..BUFF
};

static S1: Gear = Gear {
    name: "Yinlin S1: Morality's Crossroads",
    stats: &[(DmgBonus, 70.0, ANY)],
    when: Trigger::Action(&[&MAGNETIC_ROAR, &LIGHTNING_EXECUTION]),
    ..PIECE
};
static S2: Gear = Gear {
    name: "Yinlin S2: Ensnarled by Rapport",
    at_hit: &[Change {
        when: Trigger::Action(&[&ELECTROMAGNETIC_BLAST]),
        gains: Some(Gain { energy: 500.0, forte: [500.0, 0.0, 0.0], ..GAIN }),
        ..CHANGE
    }],
    ..PIECE
};
static S3: Gear = Gear {
    name: "Yinlin S3: Unyielding Verdict",
    stats: &[(MulMv, 55.0, ANY)],
    when: Trigger::Action(&[&JUDGMENT_STRIKE]),
    ..PIECE
};
static S4: Gear = Gear {
    name: "Yinlin S4: Steadfast Conviction",
    after_hit: &[Change {
        when: Trigger::Action(&[&JUDGMENT_STRIKE]),
        gives: &[team(&STEADFAST_CONVICTION)],
        ..CHANGE
    }],
    ..PIECE
};
static STEADFAST_CONVICTION: Gear = Gear {
    name: "Yinlin S4: Steadfast Conviction",
    duration: Duration::Frames(60 * 12),
    stats: &[(BonusAtk, 20.0, ANY)],
    ..BUFF
};
static S5: Gear = Gear {
    name: "Yinlin S5: Resounding Will",
    stats: &[(DmgBonus, 100.0, ANY)],
    when: Trigger::All(&[
        Trigger::Action(&[&THUNDERING_WRATH]),
        Trigger::Any(&[MARKED, Trigger::Enemy(&PUNISHMENT_MARK)]),
    ]),
    ..PIECE
};
static S6: Gear = Gear {
    name: "Yinlin S6: Pursuit of Justice",
    grants: &[Change {
        when: Trigger::Action(&[&THUNDERING_WRATH]),
        gives: &[own(&PURSUIT_OF_JUSTICE).n(4)],
        ..CHANGE
    }],
    ..PIECE
};
static PURSUIT_OF_JUSTICE: Gear = Gear {
    name: "Yinlin S6: Pursuit of Justice",
    max_stacks: 4,
    duration: Duration::Frames(60 * 30),
    at_hit: &[Change {
        when: Trigger::All(&[Trigger::Cast(&[Cast::Basic]), Trigger::Stacks(1)]),
        takes: &[own(&PURSUIT_OF_JUSTICE).n(1)],
        plays: &[&FURIOUS_THUNDER],
        ..CHANGE
    }],
    ..BUFF
};

static MATRIX: Gear = Gear {
    name: "Yinlin: Matrix Buff",
    stats: matrix_stats!(20.0),
    at_cast: &[Change { when: Trigger::Cast(&[Cast::Liberation]), gives: &[team(&MATRIX_TEAM)], ..CHANGE }],
    ..PIECE
};
static MATRIX_TEAM: Gear = Gear {
    name: "Yinlin: Matrix Buff",
    duration: Duration::Frames(60 * 30),
    stats: &[(DmgBonus, 30.0, LIBERATION)],
    ..BUFF
};

static TALENTS: Gear =
    Gear { name: "Yinlin: Talents", stats: &[(CritRate, 8.0, ANY), (BonusAtk, 11.9999997, ANY)], ..PIECE };
pub static YINLIN_RESONATOR: Resonator = Resonator {
    id: 1302,
    name: "Yinlin",
    element: ELECTRO,
    weapon: WeaponType::Rectifier,
    body: Body::FemaleM,
    stats: &[(BaseHp, 11000.0, ANY), (BaseAtk, 400.0, ANY), (BaseDef, 1283.331, ANY)],
    gear: Gear {
        name: "Yinlin",
        at_hit: &[Change {
            when: Trigger::Any(&[
                Trigger::Cast(&[Cast::Basic, Cast::DodgeCounter, Cast::Intro]),
                Trigger::Action(&[&THUNDERING_WRATH]),
            ]),
            gives: &[enemy(&SINNERS_MARK)],
            ..CHANGE
        }],
        ..PIECE
    },
    talent: &TALENTS,
    matrix: Some(&MATRIX),
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 12500.0,
    max_forte: [10000.0, 0.0, 0.0],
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
        &MAGNETIC_ROAR,
        &LIGHTNING_EXECUTION,
        &THUNDERING_WRATH,
        &CHAMELEON_CIPHER,
        &RAGING_STORM,
        &STRATEGIST,
    ],
    ..RESONATOR
};

pub static YINLIN: Loadout = Loadout {
    id: 13021,
    resonator: &YINLIN_RESONATOR,
    weapons: &[&STRINGMASTER, &COSMIC_RIPPLES, &LETHEAN_ELEGY, &BOSON_ASTROLABE, &AUGMENT],
    sets: &[five(&NM_TEMPEST_MEPHIS_MAINSLOT, &EMPYREAN_ANTHEM), five(&HERON_MAINSLOT, &MOONLIT_CLOUDS)],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Electro3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::AtkPct, Sub::Skill, Sub::FlatAtk, Sub::Liberation]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Skill, Sub::FlatAtk, Sub::Liberation, Sub::Heavy])
    },
    rotations: |_| {
        vec![rotation![
            RAGING_STORM,
            MAGNETIC_ROAR,
            THUNDERING_WRATH,
            BA1,
            BA2,
            BA3,
            BA4,
            LIGHTNING_EXECUTION,
            CHAMELEON_CIPHER,
            NM_TEMPEST_MEPHIS.insta(),
            HERON.insta(),
            STRATEGIST,
        ]]
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
