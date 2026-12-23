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

const DANJIN_ACTION: Action = Action { element: HAVOC, scaling: Scaling::Atk, ..ACTION };
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, ..DANJIN_ACTION };
const GROUNDED: Option<Position> = Some(Position::Grounded);

static EROSION_READY: Gear = Gear {
    name: "Danjin: Crimson Erosion Ready",
    lost_on: Some(Trigger::Not(&Trigger::Any(&[
        Trigger::Cast(&[Cast::TuneBreak]),
        Trigger::Action(&[&BA2, &RUBY_SHADES, &VINDICATION, &CRIMSON_EROSION1]),
    ]))),
    ..BUFF
};
static SANGUINE_READY: Gear = Gear {
    name: "Danjin: Sanguine Pulse Ready",
    lost_on: Some(Trigger::Not(&Trigger::Any(&[
        Trigger::Cast(&[Cast::TuneBreak]),
        Trigger::Action(&[&BA3, &SANGUINE_PULSE1, &SANGUINE_PULSE2]),
    ]))),
    ..BUFF
};
const READIES_EROSION: Gear = Gear { at_cast: &[Change { gives: &[own(&EROSION_READY)], ..CHANGE }], ..BUFF };

const BA1_DEF: Action = Action {
    label: "Execution 1",
    plays: &[play(M1602, "1602001 AM_Attack01")],
    cast_position: GROUNDED,
    ..BASIC_ATTACK
};
static BA1: Action = BA1_DEF;
static BA1_SWAP_IN: Action = Action { input: Some(Input::SwapIn), form_of: Some(&BA1), ..BA1_DEF };
static BA2: Action = Action {
    label: "Execution 2",
    plays: &[play(M1602, "1602002 AM_Attack02")],
    input_priority: Some(1),
    after: &[&BA1],
    gear: READIES_EROSION,
    ..BASIC_ATTACK
};
static BA3: Action = Action {
    label: "Execution 3",
    plays: &[play(M1602, "1602003 AM_Attack03")],
    input_priority: Some(1),
    after: &[&BA2],
    gear: Gear { at_cast: &[Change { gives: &[own(&SANGUINE_READY)], ..CHANGE }], ..BUFF },
    ..BASIC_ATTACK
};
const MA_DEF: Action = Action {
    label: "Execution Plunge",
    plays: &[play(M1602, "1602021 AM_AirAttack_End midair")],
    cast_position: Some(Position::Midair),
    end_position: GROUNDED,
    ..BASIC_ATTACK
};
static MA: Action = MA_DEF;
static MA_SWAP_IN: Action = Action { input: Some(Input::SwapIn), form_of: Some(&MA), ..MA_DEF };
static HA: Action = Action {
    label: "Execution",
    cast: Cast::Heavy,
    plays: &[play(M1602, "1602100 AM_Burst_Attack01")],
    ..DANJIN_ACTION
};
static RUBY_SHADES: Action = Action {
    label: "Ruby Shades",
    cast: Cast::DodgeCounter,
    plays: &[play(M1602, "1602024 AM_LimitAttack")],
    gear: READIES_EROSION,
    ..DANJIN_ACTION
};

static CARMINE_GLEAM: Action = Action {
    label: "Carmine Gleam",
    cast: Cast::Skill,
    plays: &[play(M1602, "1602200 AM_NewSkill01_1")],
    ..DANJIN_ACTION
};
const CRIMSON_EROSION: Action =
    Action { cast: Cast::Skill, input_priority: Some(1), holds: &[&EROSION_READY], ..DANJIN_ACTION };
static CRIMSON_EROSION1: Action = Action {
    label: "Crimson Erosion 1",
    plays: &[play(M1602, "1602202 AM_NewSkill02_1")],
    after: &[&BA2, &RUBY_SHADES, &VINDICATION],
    ..CRIMSON_EROSION
};
static CRIMSON_EROSION2: Action = Action {
    label: "Crimson Erosion 2",
    plays: &[play(M1602, "1602203 AM_NewSkill02_2")],
    bullets: &[Bullet {
        at: At::Hit(1),
        at_hit: &[Change { gives: &[enemy(&INCINERATING_WILL)], ..CHANGE }],
        ..BULLET
    }],
    after: &[&CRIMSON_EROSION1],
    ..CRIMSON_EROSION
};
const SANGUINE_PULSE: Action =
    Action { cast: Cast::Skill, input_priority: Some(1), holds: &[&SANGUINE_READY], ..DANJIN_ACTION };
static SANGUINE_PULSE1: Action = Action {
    label: "Sanguine Pulse 1",
    plays: &[play(M1602, "1602204 AM_NewSkill03_1")],
    after: &[&BA3],
    ..SANGUINE_PULSE
};
static SANGUINE_PULSE2: Action = Action {
    label: "Sanguine Pulse 2",
    plays: &[play(M1602, "1602205 AM_NewSkill03_2")],
    after: &[&SANGUINE_PULSE1],
    ..SANGUINE_PULSE
};
const RUBY_BLOSSOM: Bullet = Bullet { at: At::Effect(Kind::Forte1), ..BULLET };
static SANGUINE_PULSE3: Action = Action {
    label: "Sanguine Pulse 3",
    plays: &[play(M1602, "1602206 AM_NewSkill03_3")],
    bullets: &[RUBY_BLOSSOM, RUBY_BLOSSOM, RUBY_BLOSSOM, Bullet { at: At::Effect(Kind::Concerto), ..BULLET }],
    after: &[&SANGUINE_PULSE2],
    ..SANGUINE_PULSE
};

const FORTE_HEAVY: Action = Action { cast: Cast::Heavy, node: Node::Forte, ..DANJIN_ACTION };
const HEALS_SELF: &[Bullet] =
    &[Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[own(&HEALS)], ..CHANGE }], ..BULLET }];
static CHAOSCLEAVE: Action = Action {
    label: "Chaoscleave",
    plays: &[play(M1602, "1602101 AM_Burst_Attack02")],
    bullets: HEALS_SELF,
    casts: &[(Kind::Energy, 0.0)],
    input_priority: Some(11),
    needs: &[Need::Least(Bar::Forte1, 60.0)],
    ..FORTE_HEAVY
};
static SCATTERBLOOM: Action = Action {
    label: "Scatterbloom",
    plays: &[play(M1602, "1602102 AM_Burst_Attack03")],
    input: Some(Input::Basic),
    input_priority: Some(10),
    after: &[&CHAOSCLEAVE],
    ..FORTE_HEAVY
};
static FULL_CHAOSCLEAVE: Action = Action {
    label: "Chaoscleave (Full Energy)",
    plays: &[play(M1602, "1602103 AM_Burst_Attack02_FallPower")],
    bullets: HEALS_SELF,
    input_priority: Some(12),
    needs: &[Need::Least(Bar::Forte1, 120.0)],
    ..FORTE_HEAVY
};
static FULL_SCATTERBLOOM: Action = Action {
    label: "Scatterbloom (Full Energy)",
    plays: &[play(M1602, "1602104 AM_Burst_Attack03_FullPower")],
    also: &[Input::Basic],
    input_priority: Some(10),
    after: &[&FULL_CHAOSCLEAVE],
    ..FORTE_HEAVY
};

static CRIMSON_BLOOM: Action = Action {
    label: "Crimson Bloom",
    cast: Cast::Liberation,
    plays: &[play(M1602, "1602301 AM_Burst01")],
    ..DANJIN_ACTION
};
static VINDICATION: Action = Action {
    label: "Vindication",
    cast: Cast::Intro,
    plays: &[play(M1602, "1602501 AM_SkillQte")],
    casts: &[(Kind::Energy, 1000.0)],
    gear: READIES_EROSION,
    ..DANJIN_ACTION
};
static DUALITY: Action = Action {
    label: "Duality",
    cast: Cast::Outro,
    end_skill: Some(0),
    gear: Gear { at_cast: &[Change { gives: &[qte(&DANJIN_OUTRO)], ..CHANGE }], ..BUFF },
    ..DANJIN_ACTION
};
static DANJIN_OUTRO: Gear = Gear {
    name: "Danjin: Outro",
    duration: Duration::Frames(60 * 14),
    stats: &[(Amp, 23.0, HAVOC)],
    lost_on_swap: true,
    ..BUFF
};
static INCINERATING_WILL: Gear = Gear {
    name: "Danjin: Incinerating Will",
    duration: Duration::Frames(60 * 12),
    stats: &[(DmgBonus, 20.0, ANY)],
    when: Trigger::Held(&DANJIN_RESONATOR.gear),
    ..BUFF
};

static OVERFLOW: Gear =
    Gear { name: "Inherent: Overflow", duration: Duration::Frames(60 * 5), stats: &[(DmgBonus, 30.0, HEAVY)], ..BUFF };
static INHERENT_1: Gear = Gear {
    name: "Inherent: Overflow",
    grants: &[Change { when: Trigger::Action(&[&SANGUINE_PULSE3]), gives: &[own(&OVERFLOW)], ..CHANGE }],
    ..PIECE
};
const FIRST_EROSION: Trigger = Trigger::Action(&[&CRIMSON_EROSION1]);
static CRIMSON_LIGHT: Gear = Gear {
    name: "Inherent: Crimson Light",
    stats: &[(DmgBonus, 20.0, ANY)],
    when: FIRST_EROSION,
    on_hit: Some(|f| {
        if let Some(hit) = f.hit()
            && f.runs(&CRIMSON_EROSION1)
        {
            f.add_gain(&Gain { forte: [hit.gives[Kind::Forte1.bank().unwrap()], 0.0, 0.0], ..GAIN });
        }
    }),
    lost_on: Some(Trigger::Not(&FIRST_EROSION)),
    ..BUFF
};
static INHERENT_2: Gear = Gear {
    name: "Inherent: Crimson Light",
    grants: &[Change { when: Trigger::Action(&[&RUBY_SHADES]), gives: &[own(&CRIMSON_LIGHT)], ..CHANGE }],
    ..PIECE
};

static S1: Gear = Gear {
    name: "Danjin S1: Crimson Heart of Justice",
    at_hit: &[Change { when: Trigger::Enemy(&INCINERATING_WILL), gives: &[own(&S1_STACKS)], ..CHANGE }],
    ..PIECE
};
static S1_STACKS: Gear = Gear {
    name: "Danjin S1: Crimson Heart of Justice",
    max_stacks: 6,
    duration: Duration::Frames(60 * 6),
    stats: &[(BonusAtk, 5.0, ANY)],
    per_stack: true,
    ..BUFF
};
static S2: Gear = Gear {
    name: "Danjin S2: Dusted Mirror",
    stats: &[(DmgBonus, 20.0, ANY)],
    when: Trigger::Enemy(&INCINERATING_WILL),
    ..PIECE
};
static S3: Gear = Gear { name: "Danjin S3: Fleeting Blossom", stats: &[(DmgBonus, 30.0, LIBERATION)], ..PIECE };
static S4: Gear = Gear {
    name: "Danjin S4: Solitary Carnation",
    on_cast: Some(|f| {
        if f.forte(1) > 60.0 {
            f.apply(&S4_ACTIVE, 1);
        } else if !f.runs_any(&[&CHAOSCLEAVE, &FULL_CHAOSCLEAVE, &SCATTERBLOOM, &FULL_SCATTERBLOOM]) {
            f.revoke(&S4_ACTIVE);
        }
    }),
    ..PIECE
};
static S4_ACTIVE: Gear = Gear { name: "Danjin S4: Solitary Carnation", stats: &[(CritRate, 15.0, ANY)], ..BUFF };
static S5: Gear = Gear { name: "Danjin S5: Reigning Blade", stats: &[(DmgBonus, 30.0, HAVOC)], ..PIECE };
static S6: Gear = Gear {
    name: "Danjin S6: Bloodied Jade",
    at_cast: &[Change {
        when: Trigger::Action(&[&CHAOSCLEAVE, &FULL_CHAOSCLEAVE]),
        gives: &[team(&S6_TEAM)],
        ..CHANGE
    }],
    ..PIECE
};
static S6_TEAM: Gear = Gear {
    name: "Danjin S6: Bloodied Jade",
    duration: Duration::Frames(60 * 20),
    stats: &[(BonusAtk, 20.0, ANY)],
    at_end: &[Change {
        when: Trigger::All(&[Trigger::Cast(&[Cast::Intro]), Trigger::Held(&DANJIN_RESONATOR.gear)]),
        takes: &[team(&S6_TEAM)],
        ..CHANGE
    }],
    ..BUFF
};

static TALENTS: Gear =
    Gear { name: "Danjin: Talents", stats: &[(BonusAtk, 11.9999997, ANY), (DmgBonus, 12.0, HAVOC)], ..PIECE };
static DANJIN_BREAK: Action = tune_break(91, 70, SWORD_BREAK);
pub static DANJIN_RESONATOR: Resonator = Resonator {
    id: 1602,
    name: "Danjin",
    element: HAVOC,
    weapon: WeaponType::Sword,
    body: Body::FemaleM,
    tier: Rarity::FreeS6,
    stats: &[(BaseHp, 9437.5, ANY), (BaseAtk, 262.5, ANY), (BaseDef, 1148.8868, ANY)],
    gear: Gear { name: "Danjin", ..PIECE },
    talent: &TALENTS,
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 10000.0,
    max_forte: [120.0, 0.0, 0.0],
    actions: &[
        &BA1,
        &BA1_SWAP_IN,
        &BA2,
        &BA3,
        &MA,
        &MA_SWAP_IN,
        &HA,
        &RUBY_SHADES,
        &CARMINE_GLEAM,
        &CRIMSON_EROSION1,
        &CRIMSON_EROSION2,
        &SANGUINE_PULSE1,
        &SANGUINE_PULSE2,
        &SANGUINE_PULSE3,
        &CHAOSCLEAVE,
        &SCATTERBLOOM,
        &FULL_CHAOSCLEAVE,
        &FULL_SCATTERBLOOM,
        &CRIMSON_BLOOM,
        &VINDICATION,
        &DUALITY,
        &DANJIN_BREAK,
    ],
    ..RESONATOR
};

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
            BA1,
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
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
