use super::phrolova::is_hecate;
use crate::buffs;
use crate::buffs::B1607;
use crate::echoes::jinzhou::{
    FALLACY, FALLACY_MAINSLOT, HERON, HERON_MAINSLOT, MOONLIT_CLOUDS, NM_CROWNLESS, REJUVENATING_GLOW,
};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::rinascita::{EMPYREAN_ANTHEM, HECATE, HECATE_MAINSLOT, LORELEI, LORELEI_MAINSLOT, MIDNIGHT_VEIL};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::matrix_stats;
use crate::resonators::shared::{answer_field, answering};
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::{AUGMENT, RADIANT_DAWN};
use crate::weapons::rectifier::{LETHEAN_ELEGY, RIME_DRAPED_SPROUTS, STRINGMASTER, WHISPERS_OF_SIRENS};
use crate::weapons::standard::{BOSON_ASTROLABE, COSMIC_RIPPLES};

presses!(
    1607,
    above(1000): never,
    tag(-1737183401): MIRAGE,
    tag(2053189737): STING2_NEXT,
    tag(-408513885): STING3_NEXT,
    tag(-638714302): Need::Least(Forte2, 3.0),
    tag(-1580467527): never,
    tag(457513750): never,
    tag(-1828437537): never,
    tag(-1824897694): never,
    tag(2096962869): never,
    ..KIT_ACTION
);

const KIT_ACTION: Action = Action { renames: &[(Forte2, Kind::None)], ..ACTION };

static MIRAGE: Effect = Effect {
    name: "Cantarella: Mirage",
    rows: rows(&[buff(1607301011)]),
    duration: B1607.lasts(1607301011),
    after_hit: &[Change { when: Trigger::If(|f| f.forte(1) <= 0.0), takes: &[own(&MIRAGE)], ..CHANGE }],
    lost_with_it: &[&STING2_NEXT, &STING3_NEXT],
    ..BUFF
};
// Which sting comes next stands through her other presses and a swap.
static STING2_NEXT: Effect = Effect { rows: rows(&[buff(1607101001)]), ..BUFF };
static STING3_NEXT: Effect = Effect { rows: rows(&[buff(1607101002)]), ..BUFF };

static BA3: Action =
    Action { bullets: &[Bullet { at: At::Hit(1), gives: &[(Forte1, 1.0)], ..BULLET }], ..presses::BA3 };

const ENTERS_MIRAGE: Change = Change { when: Trigger::Not(&Trigger::Held(&MIRAGE)), gives: &[own(&MIRAGE)], ..CHANGE };
static DELUSIVE_DIVE: Action = Action {
    bullets: &[Bullet {
        at: At::Frame(22),
        element: NONE,
        kind: NONE,
        subtype: NONE,
        at_hit: &[ENTERS_MIRAGE],
        ..BULLET
    }],
    ..presses::DELUSIVE_DIVE
};

// The data's ways of her presses in the air play no hits: these are the ground's names for the same montages.
const STING_MA1_PLAY: Play = play(M1607, "1607021 AM_Sp_Attack01_Air");
const STING_MA2_PLAY: Play = play(M1607, "1607022 AM_Sp_Attack02_Air");
const STING_MA3_PLAY: Play = play(M1607, "1607023 AM_Sp_Attack03");
const REVERIE_MID_AIR_PLAY: Play = play(M1607, "1607211 AM_Skill02");
const DRAIN_MID_AIR_PLAY: Play = play(M1607, "1607221 AM_Sp_Attack04");
const TIDAL_SURGE_PLAY: Play = play(M1607, "1607401 AM_Sp_SkillQTE");

const HEALS_SELF: &[Change] = &[Change { gives: &[own(&HEALS)], ..CHANGE }];
const SPENDS_TRANCE: Bullet =
    Bullet { at: At::Hit(1), gives: &[(Forte1, -1.0), (Forte2, 1.0)], at_hit: HEALS_SELF, ..BULLET };
static PHANTOM_STING1: Action = Action { bullets: &[SPENDS_TRANCE], ..presses::PHANTOM_STING1 };
static PHANTOM_STING1_WITH_MIRAGE: Action = Action { bullets: &[SPENDS_TRANCE], ..presses::PHANTOM_STING1_WITH_MIRAGE };
static SHADOWY_SWEEP_DC: Action = Action { bullets: &[SPENDS_TRANCE], ..presses::SHADOWY_SWEEP_DC };
static SHADOWY_SWEEP_DC_HOLD: Action =
    Action { plays: SHADOWY_SWEEP_DC.plays, bullets: SHADOWY_SWEEP_DC.bullets, ..presses::SHADOWY_SWEEP_DC_HOLD };
static PLUNGE_1607121: Action = Action { bullets: &[SPENDS_TRANCE], ..presses::PLUNGE_1607121 };
static PHANTOM_STING2: Action = Action { bullets: &[SPENDS_TRANCE], ..presses::PHANTOM_STING2 };
static PHANTOM_STING3: Action = Action { bullets: &[SPENDS_TRANCE], ..presses::PHANTOM_STING3 };
static PHANTOM_STING_MA1: Action =
    Action { plays: &[STING_MA1_PLAY], bullets: &[SPENDS_TRANCE], ..presses::PHANTOM_STING_MA1 };
static PHANTOM_STING_MA2: Action =
    Action { plays: &[STING_MA2_PLAY], bullets: &[SPENDS_TRANCE], ..presses::PHANTOM_STING_MA2 };
static PHANTOM_STING_MA3: Action =
    Action { plays: &[STING_MA3_PLAY], bullets: &[SPENDS_TRANCE], ..presses::PHANTOM_STING_MA3 };

static GRACEFUL_STEP: Action = Action { casts: &[(Concerto, 1000.0)], ..presses::GRACEFUL_STEP };
const LEAVES_DREAM: &[Change] =
    &[Change { when: Trigger::If(|f| f.on_bullet(-1)), gives: &[enemy(&HAZY_DREAM)], ..CHANGE }];
static FLICKERING_REVERIE: Action = Action {
    subcast: Cast::Echo,
    casts: &[(Concerto, 1000.0), (Forte1, 0.0)],
    effect: Effect { after_hit: LEAVES_DREAM, ..BUFF },
    ..presses::FLICKERING_REVERIE
};
static FLICKERING_REVERIE_MID_AIR: Action = Action {
    plays: &[REVERIE_MID_AIR_PLAY],
    subcast: Cast::Echo,
    casts: &[(Concerto, 1000.0), (Forte1, 0.0)],
    effect: Effect { after_hit: LEAVES_DREAM, ..BUFF },
    ..presses::FLICKERING_REVERIE_MID_AIR
};
static PERCEPTION_DRAIN: Action = Action {
    cast: Cast::Skill,
    subcast: Cast::Echo,
    casts: &[(Concerto, 1200.0), (Forte1, 0.0), (Forte2, -3.0)],
    effect: Effect { at_cast: HEALS_SELF, after_hit: LEAVES_DREAM, ..BUFF },
    ..presses::PERCEPTION_DRAIN
};
static PERCEPTION_DRAIN_MID_AIR: Action = Action {
    plays: &[DRAIN_MID_AIR_PLAY],
    cast: Cast::Skill,
    subcast: Cast::Echo,
    casts: &[(Concerto, 1200.0), (Forte1, 0.0), (Forte2, -3.0)],
    effect: Effect { at_cast: HEALS_SELF, after_hit: LEAVES_DREAM, ..BUFF },
    ..presses::PERCEPTION_DRAIN_MID_AIR
};

static FLOWING_SUFFOCATION: Action = Action {
    subcast: Cast::Echo,
    effect: Effect {
        on_cast: Some(|f| {
            let ticks = if f.is_held(&S5) { 26 } else { 21 };
            f.hold_on(f.team(), &DIFFUSION, ticks);
        }),
        ..BUFF
    },
    ..presses::FLOWING_SUFFOCATION
};
static DIFFUSION_TICK: Action = Action {
    name: named("Liberation - Diffusion"),
    node: Node::Liberation,
    plays: &[play(M1607, "1607303").apart()],
    field: true,
    ..ACTION
};
static DIFFUSION: Effect = Effect {
    name: "Cantarella: Diffusion",
    rows: rows(&[buff(1607301302), buff(1607301308)]),
    max_stacks: 26,
    duration: B1607.lasts(1607301302),
    every_hit: Some(|f| answer_field(f, &DIFFUSION_ANSWERS, &[&DIFFUSION_TICK])),
    lost_with_it: &[&DIFFUSION_ANSWERS],
    ..BUFF
};
static DIFFUSION_ANSWERS: Effect = Effect {
    rows: rows(&[buff(1607301304), passive(1607301301)]),
    ..answering(B1607, 1607301304, &CANTARELLA_RESONATOR, &DIFFUSION_TICK, |f| f.remove_on(f.team(), &DIFFUSION, 1))
};

static REBIRTH_CD: Cooldown = Cooldown { time: B1607.time(1607510004), ..COOLDOWN };
static RIPPLE: Action = Action { lacks: &[&MIRAGE], ..presses::RIPPLE };
static RIPPLE_REBIRTH: Action = Action {
    name: noted("Abyssal Rebirth"),
    input_priority: 1,
    shared_cooldown: Some(&REBIRTH_CD),
    effect: Effect { at_cast: &[Change { gives: &[own(&ABYSSAL_REBIRTH).n(6)], ..CHANGE }], ..BUFF },
    form_of: Some(&RIPPLE),
    lacks: &[&MIRAGE],
    ..presses::RIPPLE
};
const TIDAL_SURGE_DEF: Action = Action {
    plays: &[TIDAL_SURGE_PLAY],
    holds: &[&MIRAGE],
    form_of: Some(&RIPPLE),
    bullets: &[
        Bullet { at: At::Hit(1), subtype: COORDINATED, ..BULLET },
        Bullet { at: At::Hit(2), subtype: COORDINATED, ..BULLET },
        Bullet { at: At::Hit(3), subtype: COORDINATED, ..BULLET },
    ],
    ..KIT_ACTION
};
static TIDAL_SURGE: Action = TIDAL_SURGE_DEF;
static TIDAL_SURGE_REBIRTH: Action = Action {
    name: noted("Abyssal Rebirth"),
    input_priority: 1,
    shared_cooldown: Some(&REBIRTH_CD),
    effect: Effect { at_cast: &[Change { gives: &[own(&ABYSSAL_REBIRTH).n(6)], ..CHANGE }], ..BUFF },
    ..TIDAL_SURGE_DEF
};
static GENTLE_TENTACLES: Action = Action {
    name: named("Gentle Tentacles"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    effect: Effect { at_cast: &[Change { gives: &[qte(&CANTARELLA_OUTRO)], ..CHANGE }], ..BUFF },
    ..KIT_ACTION
};

static JOLT: Action = Action {
    name: named("Jolt"),
    node: Node::Skill,
    end_skill: Some(0),
    plays: &[play(M1607, "bullet 1607210002").apart()],
    ..ACTION
};
const DREAM_FRAMES: i32 = 402;
const INFLICTS_DREAM: &[&Action] = &[
    &FLICKERING_REVERIE,
    &FLICKERING_REVERIE_MID_AIR,
    &PERCEPTION_DRAIN,
    &PERCEPTION_DRAIN_MID_AIR,
    &FLOWING_SUFFOCATION,
];
static HAZY_DREAM: Effect = Effect {
    name: "Cantarella: Hazy Dream",
    rows: rows(&[
        buff(1607210101),
        buff(1607210102),
        buff(1607210103),
        buff(1607210201),
        buff(1607210202),
        buff(1607210203),
        passive(1607301105),
    ]),
    duration: Duration::Frames(DREAM_FRAMES),
    every_hit: Some(|f| {
        let lands = f.hit().is_some_and(|hit| hit.mv > 0.0);
        let wakes = lands && !f.runs(&JOLT) && !f.is_type(COORDINATED) && !f.is_type(UTILITY) && !is_hecate(f.press);
        if !wakes || f.enemy_stacks(&HAZY_DREAM) == 0 {
            return;
        }
        let cantarella = f.member_of(&CANTARELLA_RESONATOR);
        let deep = f.stacks_on(cantarella, &S6) > 0 && !(f.runs_any(INFLICTS_DREAM) && f.on_bullet(-1));
        let unbreakable = if deep {
            const { B1607.time(1607210201).plus(B1607.time(1607210202)) }
        } else {
            const { B1607.time(1607210101) }
        };
        if Time::frames(DREAM_FRAMES) - f.left(f.enemy(), &HAZY_DREAM) < unbreakable {
            return;
        }
        f.revoke_on(f.enemy(), &HAZY_DREAM);
        if f.active == cantarella {
            f.queue(&JOLT);
        }
    }),
    ..BUFF
};

static ABYSSAL_REBIRTH: Effect = Effect {
    name: "Cantarella: Abyssal Rebirth",
    rows: rows(&[buff(1607510004), passive(1607510004)]),
    max_stacks: 6,
    duration: B1607.lasts(1607510004),
    every_cast: Some(|f| {
        if !f.casting(Cast::Echo) || f.stacks <= 0 || !f.first_echo(&REBIRTH_ECHOES) {
            return;
        }
        f.remove(&ABYSSAL_REBIRTH, 1);
        if f.active == f.who {
            f.gain(&[(Concerto, 600.0)]);
        } else {
            f.bank_now(&[(Concerto, 600.0)]);
        }
    }),
    lost_with_it: &[&REBIRTH_ECHOES],
    ..BUFF
};
static REBIRTH_ECHOES: Effect = Effect { rows: rows(&[passive(1607510004)]), ..BUFF };

static CANTARELLA_OUTRO: Effect = Effect { name: "Cantarella: Outro", ..buffs!(B1607, 2002202911, 2002202912) };
static INHERENT_1: Effect = Effect { name: "Inherent: \"Cure\"", ..B1607.buff(1607530000).worn() };
static POISON: Effect = Effect { name: "Inherent: Poison", ..B1607.buff(1607540001) };
static INHERENT_2: Effect = Effect {
    name: "Inherent: \"Poison\"",
    rows: rows(&[buff(1607540000)]),
    at_cast: &[Change { when: Trigger::Cast(&[Cast::Echo]), gives: &[own(&POISON)], ..CHANGE }],
    ..PIECE
};

const SKILLS: Trigger = Trigger::Action(&[
    &GRACEFUL_STEP,
    &FLICKERING_REVERIE,
    &FLICKERING_REVERIE_MID_AIR,
    &PERCEPTION_DRAIN,
    &PERCEPTION_DRAIN_MID_AIR,
]);
const ON_LIBERATION: Trigger = Trigger::Action(&[&FLOWING_SUFFOCATION]);
static S1: Effect = Effect {
    name: "Cantarella S1: Embrace the Endless Waves",
    rows: rows(&[sequence(1), buff(1607100107)]),
    at_cast: &[Change { when: SKILLS, gains: &[(Forte1, 1.0)], ..CHANGE }],
    stats: &[(MulMv, 50.0, ANY)],
    when: SKILLS,
    ..PIECE
};
static S2: Effect = Effect {
    name: "Cantarella S2: Surrender to the Illusive Reverie",
    rows: rows(&[sequence(2), buff(1607210101)]),
    after_hit: &[Change { when: ON_LIBERATION, gives: &[enemy(&HAZY_DREAM)], ..CHANGE }],
    stats: &[(MulMv, 245.0, ANY)],
    when: Trigger::Action(&[&JOLT]),
    ..PIECE
};
static S3: Effect = Effect {
    name: "Cantarella S3: Gaze into the Abyss",
    rows: rows(&[sequence(3), buff(1607301011)]),
    stats: &[(MulMv, 370.0, ANY)],
    when: ON_LIBERATION,
    at_cast: &[Change { when: Trigger::All(&[ON_LIBERATION, Trigger::Not(&Trigger::Held(&MIRAGE))]), ..ENTERS_MIRAGE }],
    ..PIECE
};
static S4: Effect = Effect { name: "Cantarella S4: Behold Your Own Soul", ..B1607.buff(1607554001).worn() };
static S5: Effect = Effect { name: "Cantarella S5: Rest in Your Reflection", ..PIECE };
static FALL_DEEPER: Effect =
    Effect { name: "Cantarella S6: Fall, Fall... and Fall Deeper into the Dream", ..B1607.buff(1607556002) };
static S6: Effect = Effect {
    name: "Cantarella S6: Fall, Fall... and Fall Deeper into the Dream",
    rows: rows(&[sequence(6), passive(1607510007)]),
    stats: &[(MulMv, 80.0, ANY)],
    when: Trigger::Action(&[
        &PHANTOM_STING1,
        &PHANTOM_STING2,
        &PHANTOM_STING3,
        &PHANTOM_STING_MA1,
        &PHANTOM_STING_MA2,
        &PHANTOM_STING_MA3,
    ]),
    at_cast: &[Change { when: ON_LIBERATION, gives: &[own(&FALL_DEEPER)], ..CHANGE }],
    ..PIECE
};

static MATRIX: Effect =
    Effect { name: "Cantarella: Matrix Buff", rows: rows(&[buff(9102000101)]), stats: matrix_stats!(25.0), ..PIECE };
static CANTARELLA_RESONATOR: Resonator = Resonator {
    effect: Effect {
        name: "Cantarella",
        at_cast: &[
            Change {
                when: Trigger::Action(&[&PHANTOM_STING1, &PHANTOM_STING_MA1]),
                takes: &[own(&STING3_NEXT)],
                gives: &[own(&STING2_NEXT)],
                ..CHANGE
            },
            Change {
                when: Trigger::Action(&[&PHANTOM_STING2, &PHANTOM_STING_MA2]),
                takes: &[own(&STING2_NEXT)],
                gives: &[own(&STING3_NEXT)],
                ..CHANGE
            },
            Change {
                when: Trigger::Action(&[&PHANTOM_STING3, &PHANTOM_STING_MA3, &TIDAL_SURGE, &TIDAL_SURGE_REBIRTH]),
                takes: &[own(&STING2_NEXT), own(&STING3_NEXT)],
                ..CHANGE
            },
        ],
        ..PIECE
    },
    matrix: Some(&MATRIX),
    ..resonator!(1607, "Cantarella")
};

pub static CANTARELLA: Loadout = Loadout {
    id: 16071,
    resonator: &CANTARELLA_RESONATOR,
    weapons: &[
        &WHISPERS_OF_SIRENS,
        &COSMIC_RIPPLES,
        &BOSON_ASTROLABE,
        &STRINGMASTER,
        &LETHEAN_ELEGY,
        &RIME_DRAPED_SPROUTS,
        &AUGMENT,
        &RADIANT_DAWN,
    ],
    sets: &[
        five(&LORELEI_MAINSLOT, &MIDNIGHT_VEIL),
        five(&FALLACY_MAINSLOT, &REJUVENATING_GLOW),
        five(&HERON_MAINSLOT, &MOONLIT_CLOUDS),
        five(&HECATE_MAINSLOT, &EMPYREAN_ANTHEM),
    ],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Havoc3, Main::ATK1]),
    substats: || substats([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Basic, Sub::FlatAtk, Sub::Skill]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Basic, Sub::FlatAtk, Sub::Skill, Sub::Heavy])
    },
    rotations: |_| {
        vec![rotation![
            RIPPLE_REBIRTH,
            BA3,
            GRACEFUL_STEP.insta(),
            LORELEI.commit(0).then(DODGE),
            FALLACY,
            HERON.insta().then(DODGE),
            NM_CROWNLESS.insta().then(DODGE),
            HECATE,
            FLOWING_SUFFOCATION,
            DELUSIVE_DIVE_WITH_FORTE1,
            PHANTOM_STING_MA1,
            FLICKERING_REVERIE_MID_AIR,
            PHANTOM_STING_MA2,
            PHANTOM_STING_MA3,
            PERCEPTION_DRAIN_MID_AIR,
            GENTLE_TENTACLES,
        ]]
    },
    ..LOADOUT
};

// pub static CANTARELLA_MDPS: Loadout = Loadout {
//     id: 16072,
//     sets: &[five(&NM_CROWNLESS_MAINSLOT, &HAVOC_ECLIPSE)],
//     rotations: |_| vec![],
//     ..CANTARELLA_DEF
// };
