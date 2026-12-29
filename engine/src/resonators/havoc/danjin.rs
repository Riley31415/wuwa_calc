use crate::buffs::B1602;
use crate::echoes::jinzhou::{
    CROWNLESS_1, CROWNLESS_MAINSLOT, FALLACY, FALLACY_MAINSLOT, HAVOC_ECLIPSE, HERON, HERON_MAINSLOT, MOONLIT_CLOUDS,
    REJUVENATING_GLOW,
};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::rinascita::{MIDNIGHT_VEIL, NM_HERON, NM_HERON_MAINSLOT};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::resonators::shared::WHILE_IT_PLAYS;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::{FEATHER_EDGE, LUMINGLOSS};
use crate::weapons::standard::EMERALD_OF_GENESIS;
use crate::weapons::sword::{BLAZING_BRILLIANCE, EMERALD_SENTENCE};

static EROSION_READY: Effect = Effect {
    name: "Danjin: Crimson Erosion Ready",
    rows: rows(&[tag(-1528562531), tag(-615981271), tag(1674960297), tag(1094300609), tag(-181273132)]),
    duration: WHILE_IT_PLAYS,
    lost_at_cast: Trigger::Not(&Trigger::Action(&[&BA2, &RUBY_SHADES, &VINDICATION, &CRIMSON_EROSION1])),
    ..BUFF
};
static SANGUINE_READY: Effect = Effect {
    name: "Danjin: Sanguine Pulse Ready",
    rows: rows(&[tag(-1545340150), tag(-1277919854), tag(-1294697473)]),
    duration: WHILE_IT_PLAYS,
    lost_at_cast: Trigger::Not(&Trigger::Action(&[&BA3, &SANGUINE_PULSE1, &SANGUINE_PULSE2])),
    ..BUFF
};
const READIES_EROSION: Effect = Effect { at_cast: &[Change { gives: &[own(&EROSION_READY)], ..CHANGE }], ..BUFF };
const READIES_SANGUINE: Effect = Effect { at_cast: &[Change { gives: &[own(&SANGUINE_READY)], ..CHANGE }], ..BUFF };

static NO_BASIC: Effect = Effect {
    rows: rows(&[tag(1043967752), tag(-1311475092)]),
    duration: WHILE_IT_PLAYS,
    lost_at_cast: Trigger::Not(&Trigger::Action(&[&CRIMSON_EROSION2, &SANGUINE_PULSE3])),
    ..BUFF
};
const SHUTS_BASIC: Effect = Effect { at_cast: &[Change { gives: &[own(&NO_BASIC)], ..CHANGE }], ..BUFF };

static BA1: Action = Action {
    label: "Execution 1",
    plays: &[play(M1602, "1602001 AM_Attack01")],
    cast_position: Grounded,
    lacks: &[&NO_BASIC],
    also: &[Input::SwapIn],
    ..ACTION
};
static BA1_REPEAT: Action = Action {
    label: "Execution 1 (After Erosion Or Pulse)",
    plays: &[play(M1602, "1602004 AM_Attack01_Repeat")],
    input_priority: 1,
    after: &[&CRIMSON_EROSION1, &CRIMSON_EROSION2, &SANGUINE_PULSE1, &SANGUINE_PULSE2, &SANGUINE_PULSE3],
    cast_position: Grounded,
    lacks: &[&NO_BASIC],
    form_of: Some(&BA1),
    ..ACTION
};
static BA2: Action = Action {
    label: "Execution 2",
    plays: &[play(M1602, "1602002 AM_Attack02")],
    input_priority: 1,
    after: &[&BA1, &CARMINE_GLEAM, &HA],
    effect: READIES_EROSION,
    ..ACTION
};
static BA3: Action = Action {
    label: "Execution 3",
    plays: &[play(M1602, "1602003 AM_Attack03")],
    input_priority: 1,
    after: &[&BA2],
    effect: READIES_SANGUINE,
    ..ACTION
};
static MA: Action = Action {
    label: "Execution Plunge",
    plays: &[play(M1602, "1602021 AM_AirAttack_End midair")],
    cast_position: Midair,
    end_position: Grounded,
    also: &[Input::SwapIn],
    ..ACTION
};
static HA: Action = Action {
    label: "Execution",
    plays: &[play(M1602, "1602100 AM_Burst_Attack01")],
    cast_position: Grounded,
    ..ACTION
};
static RUBY_SHADES: Action =
    Action { label: "Ruby Shades", plays: &[play(M1602, "1602024 AM_LimitAttack")], effect: READIES_EROSION, ..ACTION };

static CARMINE_GLEAM: Action = Action {
    label: "Carmine Gleam",
    input: Input::Skill,
    plays: &[play(M1602, "1602200 AM_NewSkill01_1")],
    cast_position: Grounded,
    ..ACTION
};
const CRIMSON_EROSION: Action = Action { input_priority: 1, holds: &[&EROSION_READY], ..ACTION };
static CRIMSON_EROSION1: Action = Action {
    label: "Crimson Erosion 1",
    plays: &[play(M1602, "1602202 AM_NewSkill02_1")],
    after: &[&BA2, &VINDICATION],
    effect: READIES_EROSION,
    ..CRIMSON_EROSION
};
static CRIMSON_EROSION1_COUNTER: Action = Action {
    label: "Crimson Erosion 1 (After Ruby Shades)",
    plays: &[play(M1602, "1602025 AM_NewSkill02_1")],
    after: &[&RUBY_SHADES],
    effect: READIES_EROSION,
    form_of: Some(&CRIMSON_EROSION1),
    ..CRIMSON_EROSION
};
const CRIMSON_EROSION2_DEF: Action = Action {
    label: "Crimson Erosion 2",
    plays: &[play(M1602, "1602203 AM_NewSkill02_2")],
    bullets: &[Bullet {
        at: At::Hit(1),
        at_hit: &[Change { gives: &[enemy(&INCINERATING_WILL)], ..CHANGE }],
        ..BULLET
    }],
    after: &[&CRIMSON_EROSION1],
    effect: SHUTS_BASIC,
    ..CRIMSON_EROSION
};
static CRIMSON_EROSION2: Action = CRIMSON_EROSION2_DEF;
static CRIMSON_EROSION2_COUNTER: Action = Action {
    label: "Crimson Erosion 2 (After Ruby Shades)",
    plays: &[play(M1602, "1602026 AM_NewSkill02_2")],
    after: &[&CRIMSON_EROSION1_COUNTER],
    form_of: Some(&CRIMSON_EROSION2),
    ..CRIMSON_EROSION2_DEF
};
const SANGUINE_PULSE: Action = Action { input_priority: 1, holds: &[&SANGUINE_READY], ..ACTION };
static SANGUINE_PULSE1: Action = Action {
    label: "Sanguine Pulse 1",
    plays: &[play(M1602, "1602204 AM_NewSkill03_1")],
    after: &[&BA3],
    effect: READIES_SANGUINE,
    ..SANGUINE_PULSE
};
static SANGUINE_PULSE2: Action = Action {
    label: "Sanguine Pulse 2",
    plays: &[play(M1602, "1602205 AM_NewSkill03_2")],
    after: &[&SANGUINE_PULSE1],
    effect: READIES_SANGUINE,
    ..SANGUINE_PULSE
};
const RUBY_BLOSSOM: Bullet = Bullet { at: At::Effect(Forte1), ..BULLET };
static SANGUINE_PULSE3: Action = Action {
    label: "Sanguine Pulse 3",
    plays: &[play(M1602, "1602206 AM_NewSkill03_3")],
    bullets: &[RUBY_BLOSSOM, RUBY_BLOSSOM, RUBY_BLOSSOM, Bullet { at: At::Effect(Concerto), ..BULLET }],
    after: &[&SANGUINE_PULSE2],
    effect: SHUTS_BASIC,
    ..SANGUINE_PULSE
};

const FORTE_HEAVY: Action = Action { node: Node::Forte, ..ACTION };
const HEALS_SELF: &[Bullet] =
    &[Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[own(&HEALS)], ..CHANGE }], ..BULLET }];
static CHAOSCLEAVE: Action = Action {
    label: "Chaoscleave",
    plays: &[play(M1602, "1602101 AM_Burst_Attack02")],
    bullets: HEALS_SELF,
    casts: &[(Energy, 0.0)],
    input_priority: 11,
    needs: &[Need::Least(Forte1, 60.0)],
    cast_position: Grounded,
    ..FORTE_HEAVY
};
static SCATTERBLOOM: Action = Action {
    label: "Scatterbloom",
    plays: &[play(M1602, "1602102 AM_Burst_Attack03")],
    input_priority: 10,
    after: &[&CHAOSCLEAVE],
    ..FORTE_HEAVY
};
static FULL_CHAOSCLEAVE: Action = Action {
    label: "Chaoscleave (Full Energy)",
    plays: &[play(M1602, "1602103 AM_Burst_Attack02_FallPower")],
    bullets: HEALS_SELF,
    input_priority: 12,
    needs: &[Need::Least(Forte1, 120.0)],
    cast_position: Grounded,
    ..FORTE_HEAVY
};
static FULL_SCATTERBLOOM: Action = Action {
    label: "Scatterbloom (Full Energy)",
    input: Input::BasicHold,
    plays: &[play(M1602, "1602104 AM_Burst_Attack03_FullPower")],
    also: &[Input::Basic],
    input_priority: 10,
    after: &[&FULL_CHAOSCLEAVE],
    ..FORTE_HEAVY
};

static CRIMSON_BLOOM: Action =
    Action { label: "Crimson Bloom", plays: &[play(M1602, "1602301 AM_Burst01")], cast_position: Grounded, ..ACTION };
static VINDICATION: Action = Action {
    label: "Vindication",
    plays: &[play(M1602, "1602501 AM_SkillQte")],
    casts: &[(Energy, 1000.0)],
    effect: READIES_EROSION,
    ..ACTION
};
static DUALITY: Action = Action {
    label: "Duality",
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
static INHERENT_1: Effect = Effect {
    name: "Inherent: Overflow",
    rows: rows(&[buff(1602300010)]),
    at_cast: &[Change {
        when: Trigger::Action(&[&SANGUINE_PULSE1, &SANGUINE_PULSE2, &SANGUINE_PULSE3]),
        gives: &[own(&OVERFLOW)],
        ..CHANGE
    }],
    ..PIECE
};
const EROSIONS: Trigger = Trigger::Action(&[&CRIMSON_EROSION1, &CRIMSON_EROSION2]);
static CRIMSON_LIGHT: Effect = Effect {
    name: "Inherent: Crimson Light",
    rows: rows(&[buff(1602300004), buff(1602300006), buff(1602300007)]),
    duration: B1602.lasts(1602300004),
    stats: &[B1602.line(1602300007)],
    when: EROSIONS,
    lost_at_cast: Trigger::Not(&EROSIONS),
    ..BUFF
};
static INHERENT_2: Effect = Effect {
    name: "Inherent: Crimson Light",
    rows: rows(&[buff(1602300003)]),
    at_cast: &[Change { when: Trigger::Action(&[&RUBY_SHADES]), gives: &[own(&CRIMSON_LIGHT)], ..CHANGE }],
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
static S3: Effect = Effect { name: "Danjin S3: Fleeting Blossom", ..B1602.buff(1602310403).worn() };
static S4: Effect = Effect {
    name: "Danjin S4: Solitary Carnation",
    rows: rows(&[buff(1602310504), buff(1602310505)]),
    when: Trigger::Any(&[
        Trigger::Action(&[&CHAOSCLEAVE, &FULL_CHAOSCLEAVE, &SCATTERBLOOM, &FULL_SCATTERBLOOM]),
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
static S6: Effect = Effect {
    name: "Danjin S6: Bloodied Jade",
    rows: rows(&[buff(1602310701)]),
    at_cast: &[Change {
        when: Trigger::Action(&[&CHAOSCLEAVE, &FULL_CHAOSCLEAVE]),
        gives: &[team(&S6_TEAM)],
        ..CHANGE
    }],
    ..PIECE
};
static S6_TEAM: Effect = Effect { name: "Danjin S6: Bloodied Jade", ..B1602.buff(1602310702) };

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
