use crate::buffs::B1301;
use crate::bullets::F1301;
use crate::cooldowns::K1301;
use crate::echoes::jinzhou::{NM_MEPHIS, NM_MEPHIS_MAINSLOT, VOID_THUNDER};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::broadblade::{AGES_OF_HARVEST, KUMOKIRI, WILDFIRE_MARK};
use crate::weapons::standard::{LUSTROUS_RAZOR, OLD_FANG_R5, RADIANCE_CLEAVER};

const CALCHARO_ACTION: Action = Action { renames: &[(Forte1, Kind::None)], ..ACTION };
const BASIC_ATTACK: Action = Action { input_priority: 1, ..CALCHARO_ACTION };

static DEATHBLADE_GEAR: Effect = Effect {
    name: "Calcharo: Deathblade Gear",
    rows: rows(&[buff(1301400001)]),
    duration: B1301.lasts(1301400001),
    ..BUFF
};
static NECESSARY_MEANS_READY: Effect = Effect {
    name: "Calcharo: Necessary Means (ready)",
    rows: rows(&[buff(1301410001)]),
    lost_at_cast: Trigger::Action(&[&NECESSARY_MEANS]),
    ..BUFF
};
static STAGE2_OPEN: Effect = Effect {
    rows: rows(&[skill(1301610)]),
    duration: Duration::Frames(K1301.stays_open(1301610)),
    lost_at_cast: Trigger::Action(&[&EXTERMINATION_ORDER2]),
    lost_on_swap: true,
    ..BUFF
};
static STAGE3_OPEN: Effect = Effect {
    rows: rows(&[skill(1301620)]),
    duration: Duration::Frames(K1301.stays_open(1301620)),
    lost_at_cast: Trigger::Action(&[&EXTERMINATION_ORDER3]),
    lost_on_swap: true,
    ..BUFF
};

static BA1: Action = Action {
    label: "Gnawing Fangs 1",
    plays: &[play(M1301, "1301001 AM_Attack01_New")],
    cast_position: Grounded,
    input_priority: 0,
    ..BASIC_ATTACK
};
static BA2: Action = Action {
    label: "Gnawing Fangs 2",
    plays: &[play(M1301, "1301002 AM_Attack02_New")],
    after: &[&BA1, &DC],
    ..BASIC_ATTACK
};
static BA2_SWAP_IN: Action = Action { cast_position: Grounded, ..on_input(&BA2, Input::SwapIn) };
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
    plays: &[play(M1301, "1301649 AM_Attack10_1")],
    cast_position: Grounded,
    ..CALCHARO_ACTION
};
static MA: Action = Action {
    label: "Gnawing Fangs",
    plays: &[play(M1301, "1301300 AM_AirAttack_End midair")],
    cast_position: Midair,
    end_position: Grounded,
    also: &[Input::SwapIn],
    input_priority: 0,
    ..BASIC_ATTACK
};
static DC: Action =
    Action { label: "Gnawing Fangs", plays: &[play(M1301, "1301700 AM_Attack04_LimitDodge")], ..CALCHARO_ACTION };
static DODGED: Action = Action {
    input_priority: 0,
    end_skill: Some(18),
    anim_priority: &[(0, 8), (31, 2)],
    blocks: Blocks { dodge: Some(39), ..BLOCKS },
    ..PERFECT
};
static DODGED_FORWARD: Action = Action {
    label: "Forward",
    form_of: Some(&DODGED),
    input_priority: 0,
    chain_frame: Some(35),
    end_skill: Some(49),
    anim_priority: &[(0, 8), (35, 2)],
    blocks: Blocks { dodge: Some(36), ..BLOCKS },
    ..PERFECT
};

const EXTERMINATION_ORDER: Action = Action { keeps_chain: true, ..CALCHARO_ACTION };
const GAINS_CRUELTY: Bullet = Bullet {
    at: At::Hit(1),
    at_hit: &[Change { when: Trigger::Not(&Trigger::Held(&DEATHBLADE_GEAR)), gains: &[(Forte1, 1.0)], ..CHANGE }],
    ..BULLET
};
const OPENS_STAGE: Bullet = Bullet { commit: Some(0), element: NONE, kind: NONE, ..BULLET };
static EXTERMINATION_ORDER1: Action = Action {
    label: "Extermination Order 1",
    plays: &[play(M1301, "1301610 AM_Skill01_New"), play(M1301, "1301911 AM_Skill01_Shadow_New").apart()],
    bullets: &[
        Bullet {
            at: At::Frame(K1301.opens(1301610)),
            at_hit: &[Change { when: Trigger::Active, gives: &[own(&STAGE2_OPEN)], ..CHANGE }],
            ..OPENS_STAGE
        },
        GAINS_CRUELTY,
    ],
    cast_position: Grounded,
    ..EXTERMINATION_ORDER
};
static EXTERMINATION_ORDER2: Action = Action {
    label: "Extermination Order 2",
    plays: &[play(M1301, "1301620 AM_Skill02_New"), play(M1301, "1301912 AM_Skill02_Shadow_New").apart()],
    input_priority: 1,
    holds: &[&STAGE2_OPEN],
    bullets: &[
        Bullet {
            at: At::Frame(K1301.opens(1301620)),
            at_hit: &[Change { when: Trigger::Active, gives: &[own(&STAGE3_OPEN)], ..CHANGE }],
            ..OPENS_STAGE
        },
        GAINS_CRUELTY,
    ],
    cast_position: Grounded,
    ..EXTERMINATION_ORDER
};
static EXTERMINATION_ORDER3: Action = Action {
    label: "Extermination Order 3",
    plays: &[play(M1301, "1301630 AM_Skill03_New")],
    input_priority: 1,
    holds: &[&STAGE3_OPEN],
    bullets: &[GAINS_CRUELTY],
    cast_position: Grounded,
    ..EXTERMINATION_ORDER
};
static MERCY: Action = Action {
    label: "Mercy",
    input: Input::BasicHold,
    node: Node::Forte,
    plays: &[play(M1301, "1301650 AM_Attack10_2")],
    input_priority: 1,
    needs: &[Need::Least(Forte1, 3.0)],
    casts: &[(Forte1, -3.0), (Energy, 600.0)],
    cast_position: Grounded,
    ..CALCHARO_ACTION
};

static OUT_OF_DEATHBLADE: Action = Action {
    label: "Deathblade Gear Wait",
    waits: Some(|f| Wait::game(f.left(f.who, &DEATHBLADE_GEAR).due(), Reason::Named("Deathblade Gear"))),
    ..ACTION
};
static OUT_OF_DEATHBLADE_RESOLVER: Action = Action {
    label: "Deathblade Gear Wait Resolver",
    resolve: Some(|f, _| f.is_held(&DEATHBLADE_GEAR).then_some(&OUT_OF_DEATHBLADE)),
    ..ACTION
};

static PHANTOM_ETCHING: Action = Action {
    label: "Phantom Etching",
    plays: &[play(M1301, "1301400 AM_Burst01")],
    lacks: &[&DEATHBLADE_GEAR],
    empties: &[Forte2],
    casts: &[(Forte2, 5.0)],
    effect: Effect {
        at_cast: &[Change { gives: &[own(&DEATHBLADE_GEAR), own(&NECESSARY_MEANS_READY)], ..CHANGE }],
        ..BUFF
    },
    cast_position: Grounded,
    ..CALCHARO_ACTION
};
const IN_DEATHBLADE: Action = Action { node: Node::Liberation, holds: &[&DEATHBLADE_GEAR], ..CALCHARO_ACTION };
const HOUNDS_ROAR: Action = Action {
    input_priority: 2,
    bullets: &[Bullet { at: At::Hit(1), gives: &[(Forte2, 1.0)], ..BULLET }],
    ..IN_DEATHBLADE
};
static HOUNDS_ROAR1: Action = Action {
    label: "Hounds Roar 1",
    plays: &[play(M1301, "1301401 AM_Attack01_Burst")],
    input_priority: 1,
    cast_position: Grounded,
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
    after: &[&HOUNDS_ROAR4, &DEATHBLADE_COUNTER],
    ..HOUNDS_ROAR
};
static DEATHBLADE_HEAVY: Action = Action {
    label: "Gnawing Fangs (Deathblade Gear)",
    plays: &[play(M1301, "1301648 AM_BurstAttack10_1")],
    input_priority: 2,
    cast_position: Grounded,
    ..IN_DEATHBLADE
};
static DEATHBLADE_COUNTER: Action = Action {
    label: "Gnawing Fangs (Deathblade Gear)",
    plays: &[play(M1301, "1301800 AM_Attack04_Burst_LimitDodge")],
    input_priority: 11,
    ..IN_DEATHBLADE
};

const MESSENGER_S6_PLAY: Play = play(M1301, "1301651 AM_BurstAttack10_2Special");
const PHANTOM_PLAY: Play = Play { hits: &[MESSENGER_S6_PLAY.hits[7], MESSENGER_S6_PLAY.hits[8]], ..MESSENGER_S6_PLAY };
static PHANTOM: Action = Action {
    label: "Forte Heavy - Death Messenger (S6 Phantom)",
    node: Node::Forte,
    plays: &[PHANTOM_PLAY.apart()],
    ..CALCHARO_ACTION
};
static DEATH_MESSENGER: Action = Action {
    label: "Death Messenger",
    node: Node::Forte,
    plays: &[play(M1301, "1301651 AM_BurstAttack10_2")],
    also: &[Input::BasicHold],
    input_priority: 3,
    needs: &[Need::Least(Forte2, 5.0)],
    casts: &[(Energy, 500.0)],
    effect: Effect { at_cast: &[Change { when: Trigger::Held(&S6), plays: &[&PHANTOM], ..CHANGE }], ..BUFF },
    cast_position: Grounded,
    ..IN_DEATHBLADE
};

static WANTED_OUTLAW: Action = Action {
    label: "Wanted Outlaw",
    plays: &[play(M1301, "1301992 AM_SkillQTE_Shadow").apart(), play(M1301, "1303603 AM_SkillQTE")],
    ..CALCHARO_ACTION
};
static INTERRUPTED_INTRO: Action = Action {
    label: "Wanted Outlaw (Interrupted)",
    input: Input::Intro,
    cast_priority: 11,
    cast: Cast::Intro,
    input_priority: 1,
    holds: &[&NECESSARY_MEANS_READY],
    lacks: &[&DEATHBLADE_GEAR],
    end_skill: Some(0),
    ..CALCHARO_ACTION
};
static NECESSARY_MEANS: Action = Action {
    label: "Necessary Means",
    node: Node::Liberation,
    plays: &[play(M1301, "1301410 AM_Burst02")],
    input: Input::Auto,
    after: &[&INTERRUPTED_INTRO],
    ..CALCHARO_ACTION
};
static NECESSARY_MEANS_IF_READY: Action = Action {
    label: "Necessary Means Resolver",
    resolve: Some(|_, view| view.after.is_some_and(|p| p.is(&INTERRUPTED_INTRO)).then_some(&NECESSARY_MEANS)),
    ..ACTION
};
static SHADOWY_RAID: Action = Action {
    label: "Shadowy Raid",
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    plays: &[
        play(M1301, "bullet 1301600007").later(F1301.after(1301600005, 1301600007)),
        play(M1301, "bullet 1301600008").later(F1301.after(1301600005, 1301600008)),
    ],
    ..CALCHARO_ACTION
};

static BLOODSHED_AWAKEN: Effect = Effect { name: "Inherent: Bloodshed Awaken", ..B1301.buff(1301500011) };
static INHERENT_1: Effect = Effect {
    name: "Inherent: Bloodshed Awaken",
    rows: rows(&[buff(1301500001)]),
    at_cast: &[Change { when: Trigger::Action(&[&MERCY]), gives: &[own(&BLOODSHED_AWAKEN)], ..CHANGE }],
    ..PIECE
};
static INHERENT_2: Effect = Effect { name: "Inherent: Revenant Rush", ..PIECE };

static COVERT_NEGOTIATION_CD: Effect =
    Effect { rows: rows(&[buff(1301600001)]), duration: B1301.cooldown(1301600001), ..BUFF };
static S1: Effect = Effect {
    name: "Calcharo S1: Covert Negotiation",
    rows: rows(&[buff(1301600001)]),
    after_hit: &[Change {
        when: Trigger::All(&[
            Trigger::Action(&[&EXTERMINATION_ORDER1, &EXTERMINATION_ORDER2, &EXTERMINATION_ORDER3]),
            Trigger::Not(&Trigger::Held(&COVERT_NEGOTIATION_CD)),
        ]),
        gives: &[own(&COVERT_NEGOTIATION_CD)],
        gains: &[(Energy, 1000.0)],
        ..CHANGE
    }],
    ..PIECE
};
static ZERO_SUM_GAME: Effect = Effect { name: "Calcharo S2: Zero-Sum Game", ..B1301.buff(1301600013) };
static S2: Effect = Effect {
    name: "Calcharo S2: Zero-Sum Game",
    rows: rows(&[buff(1301600003)]),
    at_end: &[Change {
        when: Trigger::Action(&[&WANTED_OUTLAW, &INTERRUPTED_INTRO, &NECESSARY_MEANS]),
        gives: &[own(&ZERO_SUM_GAME)],
        ..CHANGE
    }],
    ..PIECE
};
static S3: Effect = Effect {
    name: "Calcharo S3: Iron Fist Diplomacy",
    when: Trigger::Held(&DEATHBLADE_GEAR),
    ..B1301.buff(1301600004).worn()
};
static DARK_ALLIANCE: Effect = Effect { name: "Calcharo S4: Dark Alliance", ..B1301.buff(1301600007) };
static S4: Effect = Effect {
    name: "Calcharo S4: Dark Alliance",
    rows: rows(&[buff(1301600006)]),
    at_cast: &[Change { when: Trigger::Action(&[&SHADOWY_RAID]), gives: &[team(&DARK_ALLIANCE)], ..CHANGE }],
    ..PIECE
};
static S5: Effect = Effect {
    name: "Calcharo S5: Unconventional Compact",
    rows: rows(&[buff(1301600008), buff(1301600009)]),
    stats: &[B1301.line(1301600009)],
    ..PIECE
};
static S6: Effect = Effect { name: "Calcharo S6: The Ultimatum", ..PIECE };

pub static CALCHARO_RESONATOR: Resonator = Resonator { tier: Rarity::FreeS0, ..resonator!(1301, "Calcharo") };

pub static CALCHARO: Loadout = Loadout {
    id: 13011,
    resonator: &CALCHARO_RESONATOR,
    weapons: &[&LUSTROUS_RAZOR, &OLD_FANG_R5, &AGES_OF_HARVEST, &WILDFIRE_MARK, &RADIANCE_CLEAVER, &KUMOKIRI],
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
        let close = rotation![OUT_OF_DEATHBLADE_RESOLVER, MERCY, NM_MEPHIS.insta(), SHADOWY_RAID];
        let two = [opening, to_messenger.clone(), to_messenger].concat();
        vec![
        [two.clone(), close.clone()].concat(),
        [two.clone(), rotation![NM_MEPHIS.insta(), SHADOWY_RAID]].concat(),
        [two.clone(), rotation![HOUNDS_ROAR1, HOUNDS_ROAR2], close].concat(),
        [two, rotation![NM_MEPHIS.insta(), OUT_OF_DEATHBLADE_RESOLVER, MERCY, SHADOWY_RAID]].concat(),
        ]
    },
    ..LOADOUT
};
