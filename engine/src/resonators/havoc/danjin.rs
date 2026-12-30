use crate::buffs::B1602;
use crate::echoes::jinzhou::{
    CROWNLESS_1, CROWNLESS_MAINSLOT, FALLACY, FALLACY_MAINSLOT, HAVOC_ECLIPSE, HERON, HERON_MAINSLOT, MOONLIT_CLOUDS,
    REJUVENATING_GLOW,
};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::rinascita::{MIDNIGHT_VEIL, NM_HERON, NM_HERON_MAINSLOT};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::{FEATHER_EDGE, LUMINGLOSS};
use crate::weapons::standard::EMERALD_OF_GENESIS;
use crate::weapons::sword::{BLAZING_BRILLIANCE, EMERALD_SENTENCE};

presses!(
    1602,
    unread("Skill01优先释放"): never,
    tag(-1678926835): never,
    tag(1662504840): always,
    tag(-1528562531): own,
    tag(-615981271): own,
    tag(1674960297): own,
    tag(1094300609): own,
    tag(-181273132): own,
    tag(-1545340150): own,
    tag(-1277919854): own,
    tag(-1294697473): own,
    tag(1043967752): own,
    tag(-1311475092): own,
);
pieces!(1602);

static BA1_AFTER_EROSION_OR_PULSE: Action = Action {
    name: noted("After Erosion Or Pulse"),
    plays: &[play(M1602, "1602004 AM_Attack01_Repeat")],
    input_priority: 1,
    after: &[&CRIMSON_EROSION1, &CRIMSON_EROSION1_AFTER_DODGE_COUNTER, &SANGUINE_PULSE1, &SANGUINE_PULSE2],
    cast_position: Grounded,
    form_of: Some(&BA1),
    ..ACTION
};

const IGNITES: &[Bullet] =
    &[Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[enemy(&INCINERATING_WILL)], ..CHANGE }], ..BULLET }];
static CRIMSON_EROSION2: Action = Action { bullets: IGNITES, ..presses::CRIMSON_EROSION2_1602203 };
static CRIMSON_EROSION2_AFTER_DODGE_COUNTER: Action =
    Action { name: noted("After Dodge Counter"), bullets: IGNITES, ..presses::CRIMSON_EROSION2 };

const HEALS_SELF: &[Bullet] =
    &[Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[own(&HEALS)], ..CHANGE }], ..BULLET }];

static CHAOSCLEAVE: Action = Action { bullets: HEALS_SELF, casts: &[(Energy, 0.0)], ..presses::CHAOSCLEAVE };
static FULL_ENERGY_CHAOSCLEAVE: Action = Action { bullets: HEALS_SELF, ..presses::FULL_ENERGY_CHAOSCLEAVE };

static VINDICATION: Action = Action { casts: &[(Energy, 1000.0)], ..presses::VINDICATION };
static DUALITY: Action = Action {
    name: named("Duality"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    effect: Effect { at_cast: &[Change { gives: &[qte(&DANJIN_OUTRO)], ..CHANGE }], ..BUFF },
    ..ACTION
};
static DANJIN_OUTRO: Effect = Effect { name: "Danjin: Outro", ..B1602.buff(2002200511) };
static INCINERATING_WILL: Effect = Effect {
    name: "Danjin: Incinerating Will",
    rows: rows(&[buff(1602201010), buff(1602201011)]),
    duration: B1602.lasts(1602201010),
    stats: &[B1602.line(1602201011)],
    when: Trigger::Held(&DANJIN_RESONATOR.effect),
    ..BUFF
};

static OVERFLOW: Effect = Effect { name: "Inherent: Overflow", ..B1602.buff(1602300011) };
static INHERENT_2: Effect = Effect {
    name: "Inherent: Overflow",
    rows: rows(&[buff(1602300010)]),
    at_cast: &[Change {
        when: Trigger::Action(&[&SANGUINE_PULSE1, &SANGUINE_PULSE2, &SANGUINE_PULSE3]),
        gives: &[own(&OVERFLOW)],
        ..CHANGE
    }],
    ..PIECE
};
const EROSIONS: Trigger = Trigger::Action(&[
    &CRIMSON_EROSION1,
    &CRIMSON_EROSION2,
    &CRIMSON_EROSION1_AFTER_DODGE_COUNTER,
    &CRIMSON_EROSION2_AFTER_DODGE_COUNTER,
]);
static CRIMSON_LIGHT: Effect = Effect {
    name: "Inherent: Crimson Light",
    rows: rows(&[buff(1602300004), buff(1602300006), buff(1602300007)]),
    duration: B1602.lasts(1602300004),
    stats: &[B1602.line(1602300007)],
    when: EROSIONS,
    lost_at_cast: Trigger::Not(&EROSIONS),
    ..BUFF
};
static INHERENT_1: Effect = Effect {
    name: "Inherent: Crimson Light",
    rows: rows(&[buff(1602300003)]),
    at_cast: &[Change { when: Trigger::Action(&[&DC]), gives: &[own(&CRIMSON_LIGHT)], ..CHANGE }],
    ..PIECE
};

static S1: Effect = Effect {
    name: "Danjin S1: Crimson Heart of Justice",
    rows: rows(&[buff(1602310501)]),
    after_hit: &[Change {
        when: Trigger::All(&[Trigger::Enemy(&INCINERATING_WILL), Trigger::Not(&Trigger::Held(&S1_GAP))]),
        gives: &[own(&S1_STACKS), own(&S1_GAP)],
        ..CHANGE
    }],
    ..PIECE
};
static S1_GAP: Effect = Effect { rows: rows(&[buff(1602310501)]), duration: B1602.cooldown(1602310501), ..BUFF };
static S1_STACKS: Effect = Effect { name: "Danjin S1: Crimson Heart of Justice", ..B1602.buff(1602310502) };
static S2: Effect = Effect {
    name: "Danjin S2: Dusted Mirror",
    when: Trigger::Enemy(&INCINERATING_WILL),
    ..B1602.buff(1602310301).worn()
};
static S4: Effect = Effect {
    name: "Danjin S4: Solitary Carnation",
    rows: rows(&[buff(1602310504), buff(1602310505)]),
    when: Trigger::Any(&[
        Trigger::Action(&[&CHAOSCLEAVE, &FULL_ENERGY_CHAOSCLEAVE, &SCATTERBLOOM, &FULL_ENERGY_SCATTERBLOOM]),
        Trigger::If(|f| f.forte(1) >= 60.0),
    ]),
    ..B1602.buff(1602310505).worn()
};
static S5: Effect = Effect {
    name: "Danjin S5: Reigning Blade",
    rows: rows(&[buff(1602310604), buff(1602310605)]),
    stats: &[(DmgBonus, 15.0, HAVOC), B1602.line(1602310605)],
    ..PIECE
};

static DANJIN_BREAK: Action = tune_break(91, 70, SWORD_BREAK);
pub static DANJIN_RESONATOR: Resonator = Resonator { tier: Rarity::FreeS6, ..resonator!(1602, "Danjin") };

pub static DANJIN: Loadout = Loadout {
    id: 16021,
    resonator: &DANJIN_RESONATOR,
    weapons: &[&EMERALD_OF_GENESIS, &EMERALD_SENTENCE, &BLAZING_BRILLIANCE, &LUMINGLOSS, &FEATHER_EDGE],
    sets: &[
        five(&NM_HERON_MAINSLOT, &MIDNIGHT_VEIL),
        five(&HERON_MAINSLOT, &MOONLIT_CLOUDS),
        five(&FALLACY_MAINSLOT, &REJUVENATING_GLOW),
        five(&CROWNLESS_MAINSLOT, &HAVOC_ECLIPSE),
    ],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Havoc3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::AtkPct, Sub::Heavy, Sub::FlatAtk, Sub::Liberation]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Heavy, Sub::FlatAtk, Sub::Liberation, Sub::Skill])
    },
    rotations: |_| {
        vec![rotation![
            VINDICATION,
            CRIMSON_EROSION1,
            CRIMSON_EROSION2,
            CRIMSON_BLOOM,
            CARMINE_GLEAM,
            BA2,
            BA3,
            SANGUINE_PULSE1,
            SANGUINE_PULSE2,
            SANGUINE_PULSE3,
            CHAOSCLEAVE,
            SCATTERBLOOM,
            NM_HERON.insta(),
            HERON.insta(),
            FALLACY,
            CROWNLESS_1,
            DUALITY,
        ]]
    },
    ..LOADOUT
};
