use crate::buffs::B1502;
use crate::cooldowns::K1502;
use crate::echoes::jinzhou::{FALLACY, FALLACY_MAINSLOT, HERON, HERON_MAINSLOT, MOONLIT_CLOUDS, REJUVENATING_GLOW};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::{FEATHER_EDGE, LUMINGLOSS};
use crate::weapons::standard::EMERALD_OF_GENESIS;
use crate::weapons::sword::{BLAZING_BRILLIANCE, RED_SPRING};

const BASIC_ATTACK: Action = Action { input_priority: 1, ..ACTION };

static RESONANCE_READY: Effect = Effect {
    name: "Spectro Rover: Heavy Attack Resonance Ready",
    rows: rows(&[skill(1502003), skill(1502008)]),
    lost_at_cast: Trigger::Action(&[&RESONANCE]),
    ..BUFF
};
static AFTERTUNE_READY: Effect = Effect {
    name: "Spectro Rover: Heavy Attack Aftertune Ready",
    rows: rows(&[buff(1502006003)]),
    duration: B1502.lasts(1502006003),
    lost_at_cast: Trigger::Action(&[&AFTERTUNE]),
    ..BUFF
};
static ECHOES_READY: Effect = Effect {
    name: "Spectro Rover: Resonating Echoes Ready",
    rows: rows(&[skill(1502101)]),
    lost_at_cast: Trigger::Action(&[&RESONATING_ECHOES]),
    ..BUFF
};
const READIES_RESONANCE: Effect = Effect { at_cast: &[Change { gives: &[own(&RESONANCE_READY)], ..CHANGE }], ..BUFF };
const READIES_AFTERTUNE: &[Bullet] =
    &[Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[own(&AFTERTUNE_READY)], ..CHANGE }], ..BULLET }];

static BA1: Action = Action {
    name: named("Vibration Manifestation").stage(1),
    plays: &[play(M1502, "1502001 AM_Attack01")],
    cast_position: Grounded,
    input_priority: 0,
    ..BASIC_ATTACK
};
static BA2: Action = Action {
    name: named("Vibration Manifestation").stage(2),
    plays: &[play(M1502, "1502002 AM_Attack02")],
    after: &[&BA1],
    ..BASIC_ATTACK
};
static BA2_SWAP_IN: Action = Action { cast_position: Grounded, ..on_input(&BA2, Input::SwapIn) };
static BA3: Action = Action {
    name: named("Vibration Manifestation").stage(3),
    plays: &[play(M1502, "1502003 AM_Attack03")],
    after: &[&BA2],
    effect: READIES_RESONANCE,
    ..BASIC_ATTACK
};
static RESONANCE_HOLD: Action =
    Action { input_priority: 1, after: &[&BA3], holds: &[&RESONANCE_READY], ..on_input(&RESONANCE, Input::BasicHold) };
static BA4: Action = Action {
    name: named("Vibration Manifestation").stage(4),
    plays: &[play(M1502, "1502004 AM_Attack04")],
    after: &[&BA3],
    ..BASIC_ATTACK
};
static MA: Action = Action {
    name: named("Vibration Manifestation Plunge"),
    plays: &[play(M1502, "1502009 AM_AirAttack_End midair")],
    cast_position: Midair,
    end_position: Grounded,
    also: &[Input::SwapIn],
    ..ACTION
};
static DC: Action = Action {
    name: named("Vibration Manifestation"),
    plays: &[play(M1502, "1502007 AM_LimitAttack_01")],
    bullets: READIES_AFTERTUNE,
    ..ACTION
};

static HA: Action = Action {
    name: named("Vibration Manifestation"),
    plays: &[play(M1502, "1502008 AM_Attack09")],
    effect: READIES_RESONANCE,
    cast_position: Grounded,
    ..ACTION
};
static RESONANCE: Action = Action {
    name: named("Resonance"),
    plays: &[play(M1502, "1502006 AM_Attack_EX01")],
    bullets: READIES_AFTERTUNE,
    after: &[&BA3, &HA],
    holds: &[&RESONANCE_READY],
    input_priority: 2,
    ..BASIC_ATTACK
};
static AFTERTUNE: Action = Action {
    name: named("Aftertune"),
    plays: &[play(M1502, "1502016 AM_Attack_EX02 Debuff")],
    after: &[&RESONANCE, &DC],
    holds: &[&AFTERTUNE_READY],
    ..BASIC_ATTACK
};

static SKILL_CD: Cooldown = K1502.cooldown(1502100);
static RESONATING_SLASHES: Action = Action {
    name: named("Resonating Slashes"),
    plays: &[play(M1502, "1502100 AM_Skill01")],
    shared_cooldown: Some(&SKILL_CD),
    cast_position: Grounded,
    ..ACTION
};
static RESONATING_SPIN: Action = Action {
    name: named("Resonating Spin"),
    node: Node::Forte,
    plays: &[play(M1502, "1502101 AM_Skill02")],
    bullets: &[Bullet {
        at: At::Hit(1),
        at_hit: &[Change { gives: &[enemy(&FRAZZLE).n(2), enemy(&SHIMMER)], ..CHANGE }],
        ..BULLET
    }],
    shared_cooldown: Some(&SKILL_CD),
    input_priority: 1,
    needs: &[Need::Least(Forte1, 50.0)],
    effect: Effect { at_cast: &[Change { gives: &[own(&ECHOES_READY)], ..CHANGE }], ..BUFF },
    cast_position: Grounded,
    ..ACTION
};
const SKILLS: Trigger = Trigger::Action(&[&RESONATING_SLASHES, &RESONATING_SPIN]);
static RESONATING_ECHOES: Action = Action {
    name: named("Resonating Echoes"),
    node: Node::Forte,
    plays: &[play(M1502, "1502401 AM_Attack05")],
    after: &[&RESONATING_SPIN],
    holds: &[&ECHOES_READY],
    ..BASIC_ATTACK
};

static ECHOING_ORCHESTRA: Action = Action {
    name: named("Echoing Orchestra"),
    plays: &[play(M1502, "1502301 AM_Burst01")],
    bullets: &[Bullet {
        at: At::Hit(1),
        at_hit: &[Change { gives: &[own(&HEALS), enemy(&FRAZZLE).n(6)], ..CHANGE }],
        ..BULLET
    }],
    casts: &[(Energy, -12500.0)],
    cast_position: Grounded,
    ..ACTION
};
static WAVESHOCK: Action = Action { name: named("Waveshock"), plays: &[play(M1502, "1502501 AM_SkillQte")], ..ACTION };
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
