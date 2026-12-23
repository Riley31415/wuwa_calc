use std::slice::from_ref;

use crate::echoes::jinzhou::{NM_MEPHIS, NM_MEPHIS_MAINSLOT, VOID_THUNDER};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::broadblade::{AGES_OF_HARVEST, KUMOKIRI, WILDFIRE_MARK};
use crate::weapons::standard::{LUSTROUS_RAZOR, OLD_FANG, RADIANCE_CLEAVER};

const CALCHARO_ACTION: Action =
    Action { element: ELECTRO, scaling: Scaling::Atk, renames: &[(Kind::Forte1, None)], ..ACTION };
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..CALCHARO_ACTION };
const GROUNDED: Option<Position> = Some(Position::Grounded);

static DEATHBLADE_GEAR: Gear = Gear { name: "Calcharo: Deathblade Gear", duration: Duration::Frames(60 * 11), ..BUFF };
static NECESSARY_MEANS_READY: Gear = Gear { name: "Calcharo: Necessary Means (ready)", ..BUFF };
static STAGE2_OPEN: Gear = Gear { lost_on_swap: true, duration: Duration::Frames(60 * 5 - 33), ..BUFF };
static STAGE3_OPEN: Gear = Gear { lost_on_swap: true, duration: Duration::Frames(60 * 5 - 72), ..BUFF };

static BA1: Action = Action {
    label: "Gnawing Fangs 1",
    plays: &[play(M1301, "1301001 AM_Attack01_New")],
    cast_position: GROUNDED,
    input_priority: None,
    ..BASIC_ATTACK
};
static BA2: Action = Action {
    label: "Gnawing Fangs 2",
    plays: &[play(M1301, "1301002 AM_Attack02_New")],
    after: &[&BA1],
    ..BASIC_ATTACK
};
static BA2_SWAP_IN: Action = Action { cast_position: GROUNDED, ..on_input(&BA2, Input::SwapIn) };
static BA3: Action = Action {
    label: "Gnawing Fangs 3",
    plays: &[play(M1301, "1301003 AM_Attack03_New")],
    after: &[&BA2],
    ..BASIC_ATTACK
};
static BA4: Action = Action {
    label: "Gnawing Fangs 4",
    plays: &[play(M1301, "1301004 AM_Attack04_New")],
    after: &[&BA3],
    ..BASIC_ATTACK
};
static HA: Action = Action {
    label: "Gnawing Fangs",
    cast: Cast::Heavy,
    plays: &[play(M1301, "1301649 AM_Attack10_1")],
    ..CALCHARO_ACTION
};
static MA: Action = Action {
    label: "Gnawing Fangs",
    plays: &[play(M1301, "1301300 AM_AirAttack_End midair")],
    cast_position: Some(Position::Midair),
    end_position: GROUNDED,
    also: &[Input::SwapIn],
    input_priority: None,
    ..BASIC_ATTACK
};
static DC: Action = Action {
    label: "Gnawing Fangs",
    cast: Cast::DodgeCounter,
    plays: &[play(M1301, "1301700 AM_Attack04_LimitDodge")],
    ..CALCHARO_ACTION
};
static DODGED: Action = Action {
    input_priority: Some(0),
    end_skill: Some(18),
    anim_priority: Some(&[(0, 8), (31, 2)]),
    blocks: Blocks { dodge: Some(39), ..BLOCKS },
    ..PERFECT
};
static DODGED_FORWARD: Action = Action {
    label: "Forward",
    form_of: Some(&DODGED),
    input_priority: Some(0),
    chain_frame: Some(35),
    end_skill: Some(49),
    anim_priority: Some(&[(0, 8), (35, 2)]),
    blocks: Blocks { dodge: Some(36), ..BLOCKS },
    ..PERFECT
};

const EXTERMINATION_ORDER: Action = Action { cast: Cast::Skill, keeps_chain: true, ..CALCHARO_ACTION };
const GAINS_CRUELTY: Bullet = Bullet {
    at: At::Hit(1),
    at_hit: &[Change {
        when: Trigger::Not(&Trigger::Held(&DEATHBLADE_GEAR)),
        gains: Some(Gain { forte: [1.0, 0.0, 0.0], ..GAIN }),
        ..CHANGE
    }],
    ..BULLET
};
const OPENS_STAGE: Bullet = Bullet { commit: Some(0), element: Some(ANY), kind: Some(ANY), ..BULLET };
static EXTERMINATION_ORDER1: Action = Action {
    label: "Extermination Order 1",
    plays: &[play(M1301, "1301610 AM_Skill01_New"), play(M1301, "1301911 AM_Skill01_Shadow_New").apart()],
    bullets: &[
        Bullet {
            at: At::Frame(33),
            at_hit: &[Change { when: Trigger::Active, gives: &[own(&STAGE2_OPEN)], ..CHANGE }],
            ..OPENS_STAGE
        },
        GAINS_CRUELTY,
    ],
    ..EXTERMINATION_ORDER
};
static EXTERMINATION_ORDER2: Action = Action {
    label: "Extermination Order 2",
    plays: &[play(M1301, "1301620 AM_Skill02_New"), play(M1301, "1301912 AM_Skill02_Shadow_New").apart()],
    input_priority: Some(1),
    holds: &[&STAGE2_OPEN],
    bullets: &[
        Bullet {
            at: At::Frame(72),
            at_hit: &[Change { when: Trigger::Active, gives: &[own(&STAGE3_OPEN)], ..CHANGE }],
            ..OPENS_STAGE
        },
        GAINS_CRUELTY,
    ],
    gear: Gear { at_cast: &[Change { takes: &[own(&STAGE2_OPEN)], ..CHANGE }], ..BUFF },
    ..EXTERMINATION_ORDER
};
static EXTERMINATION_ORDER3: Action = Action {
    label: "Extermination Order 3",
    plays: &[play(M1301, "1301630 AM_Skill03_New")],
    input_priority: Some(1),
    holds: &[&STAGE3_OPEN],
    bullets: &[GAINS_CRUELTY],
    gear: Gear { at_cast: &[Change { takes: &[own(&STAGE3_OPEN)], ..CHANGE }], ..BUFF },
    ..EXTERMINATION_ORDER
};
static MERCY: Action = Action {
    label: "Mercy",
    cast: Cast::Heavy,
    node: Node::Forte,
    plays: &[play(M1301, "1301650 AM_Attack10_2")],
    input_priority: Some(2),
    needs: &[Need::Least(Bar::Forte1, 3.0)],
    casts: &[(Kind::Forte1, -3.0), (Kind::Energy, 600.0)],
    ..CALCHARO_ACTION
};

static PHANTOM_ETCHING: Action = Action {
    label: "Phantom Etching",
    cast: Cast::Liberation,
    plays: &[play(M1301, "1301400 AM_Burst01")],
    empties: [false, true, false],
    casts: &[(Kind::Forte2, 5.0)],
    gear: Gear {
        at_cast: &[Change { gives: &[own(&DEATHBLADE_GEAR), own(&NECESSARY_MEANS_READY)], ..CHANGE }],
        ..BUFF
    },
    ..CALCHARO_ACTION
};
const IN_DEATHBLADE: Action = Action { node: Node::Liberation, holds: &[&DEATHBLADE_GEAR], ..CALCHARO_ACTION };
const HOUNDS_ROAR: Action = Action {
    cast: Cast::Basic,
    input_priority: Some(2),
    bullets: &[Bullet { at: At::Hit(1), gives: &[(Kind::Forte2, 1.0)], ..BULLET }],
    ..IN_DEATHBLADE
};
static HOUNDS_ROAR1: Action = Action {
    label: "Hounds Roar 1",
    plays: &[play(M1301, "1301401 AM_Attack01_Burst")],
    input_priority: Some(1),
    ..HOUNDS_ROAR
};
static HOUNDS_ROAR2: Action = Action {
    label: "Hounds Roar 2",
    plays: &[play(M1301, "1301402 AM_Attack02_Burst"), play(M1301, "1301902 AM_Attack02_Burst_Shadow").apart()],
    after: &[&HOUNDS_ROAR1],
    ..HOUNDS_ROAR
};
static HOUNDS_ROAR3: Action = Action {
    label: "Hounds Roar 3",
    plays: &[play(M1301, "1301403 AM_Attack03_Burst")],
    after: &[&HOUNDS_ROAR2],
    ..HOUNDS_ROAR
};
static HOUNDS_ROAR4: Action = Action {
    label: "Hounds Roar 4",
    plays: &[play(M1301, "1301404 AM_Attack04_Burst")],
    after: &[&HOUNDS_ROAR3],
    ..HOUNDS_ROAR
};
static HOUNDS_ROAR5: Action = Action {
    label: "Hounds Roar 5",
    plays: &[play(M1301, "1301405 AM_Attack05_Burst"), play(M1301, "1301905 AM_Attack05_Burst_Shadow").apart()],
    after: &[&HOUNDS_ROAR4],
    ..HOUNDS_ROAR
};
static DEATHBLADE_HEAVY: Action = Action {
    label: "Gnawing Fangs (Deathblade Gear)",
    cast: Cast::Heavy,
    kind: Some(LIBERATION),
    plays: &[play(M1301, "1301648 AM_BurstAttack10_1")],
    input_priority: Some(1),
    ..IN_DEATHBLADE
};
static DEATHBLADE_COUNTER: Action = Action {
    label: "Gnawing Fangs (Deathblade Gear)",
    cast: Cast::DodgeCounter,
    kind: Some(LIBERATION),
    plays: &[play(M1301, "1301800 AM_Attack04_Burst_LimitDodge")],
    input_priority: Some(11),
    ..IN_DEATHBLADE
};

const PHANTOM: Action = Action {
    label: "Forte Heavy - Death Messenger (S6 Phantom)",
    node: Node::Forte,
    kind: Some(LIBERATION),
    subtype: COORDINATED,
    ..CALCHARO_ACTION
};
const PHANTOM_HIT: Bullet =
    Bullet { commit: Some(0), mv: Some(10000.0), gives: &[(Kind::Energy, 100.0), (Kind::Concerto, 100.0)], ..BULLET };
static PHANTOM1: Action = Action { bullets: &[Bullet { at: At::Frame(106), ..PHANTOM_HIT }], ..PHANTOM };
static PHANTOM2: Action = Action { bullets: &[Bullet { at: At::Frame(109), ..PHANTOM_HIT }], ..PHANTOM };
static DEATH_MESSENGER: Action = Action {
    label: "Death Messenger",
    cast: Cast::Heavy,
    kind: Some(LIBERATION),
    node: Node::Forte,
    plays: &[play(M1301, "1301651 AM_BurstAttack10_2")],
    input: Some(Input::Basic),
    input_priority: Some(3),
    needs: &[Need::Least(Bar::Forte2, 5.0)],
    casts: &[(Kind::Energy, 500.0)],
    gear: Gear { at_cast: &[Change { when: Trigger::Held(&S6), plays: &[&PHANTOM1, &PHANTOM2], ..CHANGE }], ..BUFF },
    ..IN_DEATHBLADE
};

static WANTED_OUTLAW: Action = Action {
    label: "Wanted Outlaw",
    cast: Cast::Intro,
    plays: &[play(M1301, "1301992 AM_SkillQTE_Shadow").apart(), play(M1301, "1303603 AM_SkillQTE")],
    ..CALCHARO_ACTION
};
static INTERRUPTED_INTRO: Action = Action {
    label: "Wanted Outlaw (Interrupted)",
    cast: Cast::Intro,
    input_priority: Some(1),
    holds: &[&NECESSARY_MEANS_READY],
    lacks: &[&DEATHBLADE_GEAR],
    end_skill: Some(0),
    ..CALCHARO_ACTION
};
static NECESSARY_MEANS: Action = Action {
    label: "Necessary Means",
    cast: Cast::Intro,
    node: Node::Liberation,
    plays: &[play(M1301, "1301410 AM_Burst02")],
    input: Some(Input::Auto),
    after: &[&INTERRUPTED_INTRO],
    gear: Gear { at_cast: &[Change { takes: &[own(&NECESSARY_MEANS_READY)], ..CHANGE }], ..BUFF },
    ..CALCHARO_ACTION
};
static NECESSARY_MEANS_IF_READY: Action = Action {
    label: "Necessary Means Resolver",
    resolve: Some(|_, view| view.after.is_some_and(|p| p.is(&INTERRUPTED_INTRO)).then_some(&NECESSARY_MEANS)),
    ..ACTION
};
static SHADOWY_RAID: Action = Action {
    label: "Shadowy Raid",
    cast: Cast::Outro,
    kind: Some(OUTRO),
    end_skill: Some(0),
    bullets: &[Bullet { mv: Some(19598.0), ..BULLET }, Bullet { mv: Some(39196.0), ..BULLET }],
    ..CALCHARO_ACTION
};

static BLOODSHED_AWAKEN: Gear = Gear {
    name: "Inherent: Bloodshed Awaken",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 10.0, LIBERATION)],
    ..BUFF
};
static INHERENT_1: Gear = Gear {
    name: "Inherent: Bloodshed Awaken",
    grants: &[Change { when: Trigger::Action(&[&MERCY]), gives: &[own(&BLOODSHED_AWAKEN)], ..CHANGE }],
    ..PIECE
};
static INHERENT_2: Gear = Gear { name: "Inherent: Revenant Rush", ..PIECE };

static COVERT_NEGOTIATION_CD: Gear = Gear { duration: Duration::Frames(60 * 20), ..BUFF };
static S1: Gear = Gear {
    name: "Calcharo S1: Covert Negotiation",
    after_hit: &[Change {
        when: Trigger::All(&[
            Trigger::Action(&[&EXTERMINATION_ORDER1, &EXTERMINATION_ORDER2, &EXTERMINATION_ORDER3]),
            Trigger::Not(&Trigger::Held(&COVERT_NEGOTIATION_CD)),
        ]),
        gives: &[own(&COVERT_NEGOTIATION_CD)],
        gains: energy(1000.0),
        ..CHANGE
    }],
    ..PIECE
};
static ZERO_SUM_GAME: Gear = Gear {
    name: "Calcharo S2: Zero-Sum Game",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 30.0, SKILL)],
    ..BUFF
};
static S2: Gear = Gear {
    name: "Calcharo S2: Zero-Sum Game",
    grants: &[Change {
        when: Trigger::Action(&[&WANTED_OUTLAW, &NECESSARY_MEANS]),
        gives: &[own(&ZERO_SUM_GAME)],
        ..CHANGE
    }],
    ..PIECE
};
static S3: Gear = Gear {
    name: "Calcharo S3: Iron Fist Diplomacy",
    stats: &[(DmgBonus, 25.0, ELECTRO)],
    when: Trigger::Held(&DEATHBLADE_GEAR),
    ..PIECE
};
static DARK_ALLIANCE: Gear = Gear {
    name: "Calcharo S4: Dark Alliance",
    duration: Duration::Frames(60 * 30),
    stats: &[(DmgBonus, 20.0, ELECTRO)],
    ..BUFF
};
static S4: Gear = Gear {
    name: "Calcharo S4: Dark Alliance",
    grants: &[Change { when: Trigger::Action(&[&SHADOWY_RAID]), gives: &[team(&DARK_ALLIANCE)], ..CHANGE }],
    ..PIECE
};
static S5: Gear = Gear { name: "Calcharo S5: Unconventional Compact", stats: &[(DmgBonus, 50.0, INTRO)], ..PIECE };
static S6: Gear = Gear { name: "Calcharo S6: The Ultimatum", ..PIECE };

static TALENTS: Gear =
    Gear { name: "Calcharo: Talents", stats: &[(CritDmg, 16.0, ANY), (BonusAtk, 12.0, ANY)], ..PIECE };
pub static CALCHARO_RESONATOR: Resonator = Resonator {
    id: 1301,
    name: "Calcharo",
    element: ELECTRO,
    weapon: WeaponType::Broadblade,
    body: Body::MaleXL,
    tier: Rarity::FreeS0,
    stats: &[(BaseHp, 10500.0, ANY), (BaseAtk, 437.5, ANY), (BaseDef, 1185.5534, ANY)],
    gear: Gear { name: "Calcharo", ..PIECE },
    talent: &TALENTS,
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 12500.0,
    max_forte: [3.0, 5.0, 0.0],
    actions: &[
        &BA1,
        &BA2,
        &BA2_SWAP_IN,
        &BA3,
        &BA4,
        &HA,
        &MA,
        &DC,
        &EXTERMINATION_ORDER1,
        &EXTERMINATION_ORDER2,
        &EXTERMINATION_ORDER3,
        &MERCY,
        &PHANTOM_ETCHING,
        &HOUNDS_ROAR1,
        &HOUNDS_ROAR2,
        &HOUNDS_ROAR3,
        &HOUNDS_ROAR4,
        &HOUNDS_ROAR5,
        &DEATHBLADE_HEAVY,
        &DEATHBLADE_COUNTER,
        &DEATH_MESSENGER,
        &WANTED_OUTLAW,
        &INTERRUPTED_INTRO,
        &NECESSARY_MEANS,
        &SHADOWY_RAID,
        &DODGED,
        &DODGED_FORWARD,
    ],
    ..RESONATOR
};

pub static CALCHARO: Loadout = Loadout {
    id: 13011,
    resonator: &CALCHARO_RESONATOR,
    weapons: &[&LUSTROUS_RAZOR, from_ref(&OLD_FANG[4]), &AGES_OF_HARVEST, &WILDFIRE_MARK, &RADIANCE_CLEAVER, &KUMOKIRI],
    sets: &[five(&NM_MEPHIS_MAINSLOT, &VOID_THUNDER)],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Electro3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::AtkPct, Sub::Liberation, Sub::FlatAtk, Sub::Basic]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Liberation, Sub::FlatAtk, Sub::Basic, Sub::Heavy])
    },
    rotations: |_| {
        let to_messenger = rotation![
            HOUNDS_ROAR1,
            HOUNDS_ROAR2.hit(1),
            DODGE,
            HOUNDS_ROAR1,
            HOUNDS_ROAR2.hit(1),
            DODGE,
            HOUNDS_ROAR1,
            DEATH_MESSENGER,
        ];
        let opening = rotation![
            WANTED_OUTLAW,
            INTERRUPTED_INTRO,
            NECESSARY_MEANS_IF_READY,
            EXTERMINATION_ORDER1,
            EXTERMINATION_ORDER2,
            EXTERMINATION_ORDER3.hit(1),
            PHANTOM_ETCHING,
            DEATH_MESSENGER,
        ];
        let close = rotation![MERCY, NM_MEPHIS.insta(), SHADOWY_RAID];
        vec![[opening, to_messenger.clone(), to_messenger, close].concat()]
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
