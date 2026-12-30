use crate::buffs::B1502;
use crate::echoes::jinzhou::{FALLACY, FALLACY_MAINSLOT, HERON, HERON_MAINSLOT, MOONLIT_CLOUDS, REJUVENATING_GLOW};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::{FEATHER_EDGE, LUMINGLOSS};
use crate::weapons::standard::EMERALD_OF_GENESIS;
use crate::weapons::sword::{BLAZING_BRILLIANCE, RED_SPRING};

presses!(1502, tag(213287230): always);

static AFTERTUNE_READY: Effect = Effect {
    name: "Spectro Rover: Heavy Attack Aftertune Ready",
    rows: rows(&[buff(1502006003)]),
    duration: B1502.lasts(1502006003),
    lost_at_cast: Trigger::Action(&[&AFTERTUNE]),
    ..BUFF
};
const READIES_AFTERTUNE: &[Bullet] =
    &[Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[own(&AFTERTUNE_READY)], ..CHANGE }], ..BULLET }];

static DC: Action = Action { bullets: READIES_AFTERTUNE, ..presses::DC };
static HA: Action = Action { in_window: true, ..presses::HA };
static RESONANCE: Action =
    Action { after: &[&BA3, &HA], input_priority: 2, bullets: READIES_AFTERTUNE, ..presses::RESONANCE };

static RESONATING_SPIN: Action = Action {
    bullets: &[Bullet {
        at: At::Hit(1),
        at_hit: &[Change { gives: &[enemy(&FRAZZLE).n(2), enemy(&SHIMMER)], ..CHANGE }],
        ..BULLET
    }],
    ..presses::RESONATING_SPIN
};
const SKILLS: Trigger = Trigger::Action(&[&RESONATING_SLASHES, &RESONATING_SPIN]);
static RESONATING_ECHOES: Action = Action { in_window: false, ..presses::RESONATING_ECHOES };

static ECHOING_ORCHESTRA: Action = Action {
    bullets: &[Bullet {
        at: At::Hit(1),
        at_hit: &[Change { gives: &[own(&HEALS), enemy(&FRAZZLE).n(6)], ..CHANGE }],
        ..BULLET
    }],
    ..presses::ECHOING_ORCHESTRA
};
static INSTANT: Action =
    Action { name: named("Instant"), input: Input::SwapOut, cast: Cast::Outro, end_skill: Some(0), ..ACTION };

static INHERENT_1: Effect = Effect {
    name: "Inherent: Reticence",
    when: Trigger::Action(&[&RESONATING_ECHOES]),
    ..B1502.buff(1502801001).worn()
};
static SILENT_LISTENER: Effect = Effect { name: "Inherent: Silent Listener", ..B1502.buff(1502802002) };
static INHERENT_2: Effect = Effect {
    name: "Inherent: Silent Listener",
    rows: rows(&[buff(1502802001)]),
    at_cast: &[Change { when: Trigger::Action(&[&RESONANCE]), gives: &[own(&SILENT_LISTENER)], ..CHANGE }],
    ..PIECE
};

static S1: Effect = Effect {
    name: "Spectro Rover S1: Odyssey of Beginnings",
    rows: rows(&[buff(1502901001)]),
    at_cast: &[Change { when: SKILLS, gives: &[own(&S1_CRIT)], ..CHANGE }],
    ..PIECE
};
static S1_CRIT: Effect = Effect { name: "Spectro Rover S1: Odyssey of Beginnings", ..B1502.buff(1502901002) };
static S2: Effect = Effect { name: "Spectro Rover S2: Microcosmic Murmurs", ..B1502.buff(1502902001).worn() };
static S3: Effect = Effect { name: "Spectro Rover S3: Visages of Dust", ..B1502.buff(1502903001).worn() };
static S4: Effect = Effect { name: "Spectro Rover S4: Resonating Lamella", ..PIECE };
static S5: Effect = Effect { name: "Spectro Rover S5: Temporal Virtuoso", ..B1502.buff(1502905001).worn() };
static S6: Effect = Effect {
    name: "Spectro Rover S6: Echoes of Wanderlust",
    rows: rows(&[buff(1502906001)]),
    after_hit: &[Change { when: SKILLS, gives: &[enemy(&S6_RES_SHRED)], ..CHANGE }],
    ..PIECE
};
static S6_RES_SHRED: Effect = Effect { name: "Spectro Rover S6: Echoes of Wanderlust", ..B1502.buff(1502906002) };

static ROVER_BREAK: Action = tune_break(91, 70, SWORD_BREAK);
pub static ROVER_SPECTRO_RESONATOR: Resonator =
    Resonator { tier: Rarity::FreeS6, body: Some(Body::FemaleM), ..resonator!(1501, "Spectro Rover") };

static OUTRO_OR_SWAP: Action = Action {
    name: named("Outro Or Swap Resolver"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    resolve: Some(|f, view| f.pick(f.active, Input::SwapOut, view).map(|p| p.action)),
    ..ACTION
};
pub static ROVER_SPECTRO: Loadout = Loadout {
    id: 15011,
    resonator: &ROVER_SPECTRO_RESONATOR,
    weapons: &[&EMERALD_OF_GENESIS, &BLAZING_BRILLIANCE, &RED_SPRING, &LUMINGLOSS, &FEATHER_EDGE],
    sets: &[five(&FALLACY_MAINSLOT, &REJUVENATING_GLOW), five(&HERON_MAINSLOT, &MOONLIT_CLOUDS)],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Spectro3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::AtkPct, Sub::Liberation, Sub::FlatAtk, Sub::Skill]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Liberation, Sub::FlatAtk, Sub::Skill, Sub::Heavy])
    },
    rotations: |_| {
        let heavies = || rotation![HA, RESONANCE, AFTERTUNE];
        let ending = [heavies(), heavies(), rotation![RESONATING_SPIN, FALLACY, HERON.insta(), INSTANT]].concat();
        let opener = [rotation![SWAP_IN, BA2], heavies(), rotation![RESONATING_SPIN, ECHOING_ORCHESTRA]].concat();
        let intro = rotation![WAVESHOCK, RESONATING_SPIN, RESONATING_ECHOES, ECHOING_ORCHESTRA];
        let fast = rotation![
            START,
            BA2.insta(),
            ECHOING_ORCHESTRA,
            RESONATING_SLASHES.insta(),
            SWAP,
            WAVESHOCK,
            ECHOING_ORCHESTRA,
            RESONATING_SPIN.insta(),
            FALLACY,
            HERON.insta(),
            OUTRO_OR_SWAP,
        ];
        vec![[opener, ending.clone(), intro, ending].concat(), fast]
    },
    ..LOADOUT
};
