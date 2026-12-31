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

pieces!(1301);

const CALCHARO_ACTION: Action = Action { renames: &[(Forte1, Kind::None)], ..ACTION };

presses!(1301, tag(1996802261): always, ..CALCHARO_ACTION);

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

static DODGED: Action = Action {
    input_priority: 0,
    end_skill: Some(18),
    anim_priority: &[(0, 8), (31, 2)],
    blocks: Blocks { dodge: Some(39), ..BLOCKS },
    ..PERFECT
};
static DODGED_FORWARD: Action = Action {
    name: named("Forward"),
    form_of: Some(&DODGED),
    input_priority: 0,
    chain_frame: Some(35),
    end_skill: Some(49),
    anim_priority: &[(0, 8), (35, 2)],
    blocks: Blocks { dodge: Some(36), ..BLOCKS },
    ..PERFECT
};

const GAINS_CRUELTY: Bullet = Bullet {
    at: At::Hit(1),
    at_hit: &[Change { when: Trigger::Not(&Trigger::Held(&DEATHBLADE_GEAR)), gains: &[(Forte1, 1.0)], ..CHANGE }],
    ..BULLET
};
const OPENS_STAGE: Bullet = Bullet { commit: Some(0), element: NONE, kind: NONE, ..BULLET };
// His shadow deals the hits, in plays of its own.
const ORDER1_PLAYS: &[Play] =
    &[play(M1301, "1301610 AM_Skill01_New"), play(M1301, "1301911 AM_Skill01_Shadow_New").apart()];
static EXTERMINATION_ORDER1: Action = Action {
    plays: ORDER1_PLAYS,
    lacks: &[&STAGE2_OPEN, &STAGE3_OPEN],
    bullets: &[
        Bullet {
            at: At::Frame(K1301.opens(1301610)),
            at_hit: &[Change { when: Trigger::Active, gives: &[own(&STAGE2_OPEN)], ..CHANGE }],
            ..OPENS_STAGE
        },
        GAINS_CRUELTY,
    ],
    keeps_chain: true,
    ..presses::EXTERMINATION_ORDER1
};
const ORDER2_PLAYS: &[Play] =
    &[play(M1301, "1301620 AM_Skill02_New"), play(M1301, "1301912 AM_Skill02_Shadow_New").apart()];
static EXTERMINATION_ORDER2: Action = Action {
    plays: ORDER2_PLAYS,
    holds: &[&STAGE2_OPEN],
    bullets: &[
        Bullet {
            at: At::Frame(K1301.opens(1301620)),
            at_hit: &[Change { when: Trigger::Active, gives: &[own(&STAGE3_OPEN)], ..CHANGE }],
            ..OPENS_STAGE
        },
        GAINS_CRUELTY,
    ],
    keeps_chain: true,
    ..presses::EXTERMINATION_ORDER2
};
static EXTERMINATION_ORDER3: Action =
    Action { bullets: &[GAINS_CRUELTY], keeps_chain: true, ..presses::EXTERMINATION_ORDER3 };
static MERCY: Action =
    Action { needs: &[Need::Least(Forte1, 3.0)], casts: &[(Forte1, -3.0), (Energy, 600.0)], ..presses::MERCY };

static OUT_OF_DEATHBLADE: Action = Action {
    name: named("Deathblade Gear Wait"),
    waits: Some(|f| Wait::game(f.left(f.who, &DEATHBLADE_GEAR).due(), Reason::Named("Deathblade Gear"))),
    ..ACTION
};
static OUT_OF_DEATHBLADE_RESOLVER: Action = Action {
    name: named("Deathblade Gear Wait Resolver"),
    resolve: Some(|f, _| f.is_held(&DEATHBLADE_GEAR).then_some(&OUT_OF_DEATHBLADE)),
    ..ACTION
};

static PHANTOM_ETCHING_LIBERATION: Action = Action {
    empties: &[Forte2],
    casts: &[(Forte2, 5.0)],
    effect: Effect {
        at_cast: &[Change { gives: &[own(&DEATHBLADE_GEAR), own(&NECESSARY_MEANS_READY)], ..CHANGE }],
        ..BUFF
    },
    ..presses::PHANTOM_ETCHING_LIBERATION
};
const GAINS_INTENT: &[Bullet] = &[Bullet { at: At::Hit(1), gives: &[(Forte2, 1.0)], ..BULLET }];
static HOUNDS_ROAR1: Action = Action { bullets: GAINS_INTENT, ..presses::HOUNDS_ROAR1 };
const ROAR2_PLAYS: &[Play] =
    &[play(M1301, "1301402 AM_Attack02_Burst"), play(M1301, "1301902 AM_Attack02_Burst_Shadow").apart()];
static HOUNDS_ROAR2: Action = Action { plays: ROAR2_PLAYS, bullets: GAINS_INTENT, ..presses::HOUNDS_ROAR2 };
static HOUNDS_ROAR3: Action = Action { bullets: GAINS_INTENT, ..presses::HOUNDS_ROAR3 };
static HOUNDS_ROAR4: Action = Action { bullets: GAINS_INTENT, ..presses::HOUNDS_ROAR4 };
const ROAR5_PLAYS: &[Play] =
    &[play(M1301, "1301405 AM_Attack05_Burst"), play(M1301, "1301905 AM_Attack05_Burst_Shadow").apart()];
static HOUNDS_ROAR5: Action = Action { plays: ROAR5_PLAYS, bullets: GAINS_INTENT, ..presses::HOUNDS_ROAR5 };

const MESSENGER_S6_PLAY: Play = play(M1301, "1301651 AM_BurstAttack10_2Special");
const PHANTOM_PLAY: Play = Play { hits: &[MESSENGER_S6_PLAY.hits[7], MESSENGER_S6_PLAY.hits[8]], ..MESSENGER_S6_PLAY };
static PHANTOM: Action = Action {
    name: named("Forte Heavy - Death Messenger").note("S6 Phantom"),
    node: Node::Forte,
    plays: &[PHANTOM_PLAY.apart()],
    ..CALCHARO_ACTION
};
static DEATH_MESSENGER: Action = Action {
    casts: &[(Energy, 500.0)],
    effect: Effect { at_cast: &[Change { when: Trigger::Held(&S6), plays: &[&PHANTOM], ..CHANGE }], ..BUFF },
    ..presses::DEATH_MESSENGER
};

const OUTLAW_PLAYS: &[Play] = &[play(M1301, "1301992 AM_SkillQTE_Shadow").apart(), play(M1301, "1303603 AM_SkillQTE")];
static WANTED_OUTLAW: Action = Action { plays: OUTLAW_PLAYS, ..presses::WANTED_OUTLAW_1303603 };
static INTERRUPTED_INTRO: Action = Action {
    name: named("Wanted Outlaw").note("Interrupted"),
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
    node: Node::Liberation,
    plays: &[play(M1301, "1301410 AM_Burst02")],
    input: Input::Auto,
    after: &[&INTERRUPTED_INTRO],
    ..CALCHARO_ACTION
};
static NECESSARY_MEANS_IF_READY: Action = Action {
    name: named("Necessary Means Resolver"),
    resolve: Some(|_, view| view.after.is_some_and(|p| p.is(&INTERRUPTED_INTRO)).then_some(&NECESSARY_MEANS)),
    ..ACTION
};
static SHADOWY_RAID: Action = Action {
    name: named("Shadowy Raid"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    effect: Effect { at_cast: &[Change { at: HANDOFF, plays: &[&SHADOWY_RAID_HITS], ..CHANGE }], ..BUFF },
    ..CALCHARO_ACTION
};
static SHADOWY_RAID_HITS: Action = Action {
    name: named("Shadowy Raid"),
    plays: &[
        play(M1301, "bullet 1301600007").later(F1301.after(1301600005, 1301600007)),
        play(M1301, "bullet 1301600008").later(F1301.after(1301600005, 1301600008)),
    ],
    ..CALCHARO_ACTION
};

static INHERENT_1: Effect = pieces::INHERENT_1;

static S1_COOLDOWN: Effect = Effect { rows: rows(&[buff(1301600001)]), duration: B1301.cooldown(1301600001), ..BUFF };
static S1: Effect = Effect {
    after_hit: &[Change {
        when: Trigger::All(&[
            Trigger::Action(&[&EXTERMINATION_ORDER1, &EXTERMINATION_ORDER2, &EXTERMINATION_ORDER3]),
            Trigger::Not(&Trigger::Held(&S1_COOLDOWN)),
        ]),
        gives: &[own(&S1_COOLDOWN)],
        gains: &[(Energy, 1000.0)],
        ..CHANGE
    }],
    ..pieces::S1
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
static S6: Effect = pieces::S6;

pub static CALCHARO_RESONATOR: Resonator =
    Resonator { tier: Rarity::FreeS0, by_table: true, ..resonator!(1301, "Calcharo") };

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
            PHANTOM_ETCHING_LIBERATION,
            DEATH_MESSENGER,
        ];
        let close = rotation![NM_MEPHIS.insta(), SHADOWY_RAID];
        vec![[opening, to_messenger.clone(), to_messenger, close].concat()]
    },
    ..LOADOUT
};
