use crate::echoes::jinzhou::{MOLTEN_RIFT, NM_INFERNO_RIDER_MAINSLOT};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::{AUGMENT, RADIANT_DAWN};
use crate::weapons::rectifier::{LETHEAN_ELEGY, RIME_DRAPED_SPROUTS, STRINGMASTER, WHISPERS_OF_SIRENS};
use crate::weapons::standard::{BOSON_ASTROLABE, COSMIC_RIPPLES};

const ENCORE_ACTION: Action = Action { element: FUSION, scaling: Scaling::Atk, ..ACTION };
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..ENCORE_ACTION };
const GROUNDED: Option<Position> = Some(Position::Grounded);

static HA: Action =
    Action { label: "Wooly Attack", cast: Cast::Heavy, plays: &[play(M1203, "1203100 AM_Attack10")], ..ENCORE_ACTION };
const MA_DEF: Action = Action {
    label: "Wooly Attack Plunge",
    cast: Cast::Basic,
    plays: &[play(M1203, "1203007 AM_AirSkill01_End midair")],
    cast_position: Some(Position::Midair),
    end_position: GROUNDED,
    ..ENCORE_ACTION
};
static MA: Action = MA_DEF;
static MA_SWAP_IN: Action = Action { input: Some(Input::SwapIn), form_of: Some(&MA), ..MA_DEF };
static DC: Action = Action {
    label: "Wooly Attack",
    cast: Cast::DodgeCounter,
    plays: &[play(M1203, "1203407 AM_Attack03_LimitDodge")],
    ..ENCORE_ACTION
};
static FLAMING_WOOLIES: Action = Action {
    label: "Flaming Woolies",
    cast: Cast::Skill,
    plays: &[play(M1203, "1203200 AM_Skill03_1")],
    ..ENCORE_ACTION
};
static ENERGETIC_WELCOME: Action = Action {
    label: "Energetic Welcome",
    cast: Cast::Skill,
    plays: &[play(M1203, "1203201 AM_Skill04")],
    input_priority: Some(1),
    after: &[&FLAMING_WOOLIES],
    ..ENCORE_ACTION
};

const FULL_MAYHEM: &[Need] = &[Need::Least(Bar::Forte1, 100.0)];
const SPEND_MAYHEM: &[(Kind, f64)] = &[(Kind::Forte1, -100.0)];
static CLOUDY_FRENZY: Action = Action {
    label: "Cloudy Frenzy",
    cast: Cast::Heavy,
    kind: Some(LIBERATION),
    node: Node::Forte,
    plays: &[play(M1203, "1203312 AM_Skill02_1")],
    input_priority: Some(1),
    needs: FULL_MAYHEM,
    casts: SPEND_MAYHEM,
    ..ENCORE_ACTION
};

static COSMOS_RAVE: Gear = Gear {
    name: "Encore: Cosmos Rave",
    duration: Duration::Frames(60 * 10),
    lost_after: Some(Trigger::Action(&[&COSMOS_RUPTURE])),
    ..BUFF
};
static BA1: Action = Action {
    label: "Wooly Attack 1",
    plays: &[play(M1203, "1203001 AM_Attack01")],
    cast_position: GROUNDED,
    lacks: &[&COSMOS_RAVE],
    input_priority: None,
    ..BASIC_ATTACK
};
static BA2: Action =
    Action { label: "Wooly Attack 2", plays: &[play(M1203, "1203002 AM_Attack02")], after: &[&BA1], ..BASIC_ATTACK };
static BA3: Action =
    Action { label: "Wooly Attack 3", plays: &[play(M1203, "1203003 AM_Attack03")], after: &[&BA2], ..BASIC_ATTACK };
static BA3_SWAP_IN: Action = Action {
    label: "Wooly Attack 3",
    plays: &[play(M1203, "1203800 AM_SwitchSkill")],
    cast_position: GROUNDED,
    lacks: &[&COSMOS_RAVE],
    input: Some(Input::SwapIn),
    form_of: Some(&BA3),
    ..BASIC_ATTACK
};
static BA4: Action =
    Action { label: "Wooly Attack 4", plays: &[play(M1203, "1203013 AM_Attack04")], after: &[&BA3], ..BASIC_ATTACK };
static WOOLY_STRIKE: Action =
    Action { label: "Wooly Strike", plays: &[play(M1203, "1203901 AM_Skill01_New")], after: &[&BA4], ..BASIC_ATTACK };

static COSMOS_RAVE_CAST: Action = Action {
    label: "Cosmos Rave",
    cast: Cast::Liberation,
    plays: &[play(M1203, "1203300 AM_Burst01")],
    gear: Gear { at_cast: &[Change { gives: &[own(&COSMOS_RAVE)], ..CHANGE }], ..BUFF },
    ..ENCORE_ACTION
};
const IN_RAVE: Action =
    Action { node: Node::Liberation, holds: &[&COSMOS_RAVE], input_priority: Some(1), ..ENCORE_ACTION };
const FROLICKING: Action = Action { cast: Cast::Basic, ..IN_RAVE };
static FROLICKING1: Action = Action {
    label: "Cosmos: Frolicking 1",
    plays: &[play(M1203, "1203301 AM_Burst_Attack01")],
    cast_position: GROUNDED,
    input_priority: None,
    ..FROLICKING
};
static FROLICKING2: Action = Action {
    label: "Cosmos: Frolicking 2",
    plays: &[play(M1203, "1203302 AM_Burst_Attack02")],
    after: &[&FROLICKING1],
    ..FROLICKING
};
static FROLICKING2_SWAP_IN: Action = Action {
    label: "Cosmos: Frolicking 2",
    plays: &[play(M1203, "1203302 AM_Burst_Attack02")],
    cast_position: GROUNDED,
    input: Some(Input::SwapIn),
    form_of: Some(&FROLICKING2),
    ..FROLICKING
};
static FROLICKING3: Action = Action {
    label: "Cosmos: Frolicking 3",
    plays: &[play(M1203, "1203304 AM_Burst_Attack04")],
    after: &[&FROLICKING2],
    ..FROLICKING
};
static FROLICKING4: Action = Action {
    label: "Cosmos: Frolicking 4",
    plays: &[play(M1203, "1203305 AM_Burst_Attack05")],
    after: &[&FROLICKING3],
    ..FROLICKING
};
static COSMOS_HEAVY: Action = Action {
    label: "Cosmos: Heavy Attack",
    cast: Cast::Heavy,
    plays: &[play(M1203, "1203101 AM_Burst_Attack10")],
    ..IN_RAVE
};
static RAMPAGE: Action = Action {
    label: "Cosmos: Rampage",
    cast: Cast::Skill,
    plays: &[play(M1203, "1203202 AM_Burst_Attack03")],
    ..IN_RAVE
};
static COSMOS_DODGE_COUNTER: Action = Action {
    label: "Cosmos",
    cast: Cast::DodgeCounter,
    plays: &[play(M1203, "1203408 AM_Burst_Attack_LimitDodge")],
    input_priority: None,
    ..IN_RAVE
};
static COSMOS_RUPTURE: Action = Action {
    label: "Cosmos Rupture",
    cast: Cast::Heavy,
    kind: Some(LIBERATION),
    node: Node::Forte,
    plays: &[play(M1203, "1203311 AM_Skill02")],
    input_priority: Some(2),
    needs: FULL_MAYHEM,
    casts: SPEND_MAYHEM,
    ..IN_RAVE
};

static WOOLIES_HELPERS: Action = Action {
    label: "Woolies Helpers",
    cast: Cast::Intro,
    plays: &[play(M1203, "1203601 AM_SkillQte")],
    ..ENCORE_ACTION
};
const FIELD_TICK: Bullet = Bullet { mv: Some(17676.0), ..BULLET };
static THERMAL_FIELD: Action = Action {
    label: "Thermal Field",
    cast: Cast::Outro,
    kind: Some(OUTRO),
    end_skill: Some(0),
    bullets: &[
        FIELD_TICK,
        Bullet { at: At::Frame(90), ..FIELD_TICK },
        Bullet { at: At::Frame(180), ..FIELD_TICK },
        Bullet { at: At::Frame(270), ..FIELD_TICK },
    ],
    ..ENCORE_ACTION
};

static WOOLIES_CHEER_DANCE: Gear = Gear {
    name: "Inherent: Woolies Cheer Dance",
    duration: Duration::Frames(60 * 10),
    stats: &[(DmgBonus, 10.0, FUSION)],
    ..BUFF
};
static INHERENT_2: Gear = Gear {
    name: "Inherent: Woolies Cheer Dance",
    at_cast: &[Change {
        when: Trigger::Action(&[&FLAMING_WOOLIES, &RAMPAGE]),
        gives: &[own(&WOOLIES_CHEER_DANCE)],
        ..CHANGE
    }],
    ..PIECE
};
static ANGRY_COSMOS: Gear = Gear {
    name: "Inherent: Angry Cosmos",
    duration: Duration::Frames(60 * 10),
    stats: &[(DmgBonus, 10.0, ANY)],
    lost_after: Some(Trigger::Action(&[&COSMOS_RUPTURE])),
    ..BUFF
};
static INHERENT_1: Gear = Gear {
    name: "Inherent: Angry Cosmos",
    grants: &[Change { when: Trigger::Action(&[&COSMOS_RAVE_CAST]), gives: &[own(&ANGRY_COSMOS)], ..CHANGE }],
    ..PIECE
};

static S1: Gear = Gear {
    name: "Encore S1",
    at_hit: &[Change { when: Trigger::Cast(&[Cast::Basic]), gives: &[own(&S1_STACKS)], ..CHANGE }],
    ..PIECE
};
static S1_STACKS: Gear = Gear {
    name: "Encore S1: Wooly's Fairy Tale",
    max_stacks: 4,
    duration: Duration::Frames(60 * 6),
    stats: &[(DmgBonus, 3.0, FUSION)],
    per_stack: true,
    ..BUFF
};
static S2: Gear = Gear {
    name: "Encore S2",
    at_hit: &[Change { when: Trigger::Action(&[&ENERGETIC_WELCOME]), gains: energy(1000.0), ..CHANGE }],
    ..PIECE
};
static S3: Gear = Gear {
    name: "Encore S3",
    stats: &[(MulMv, 40.0, ANY)],
    when: Trigger::Action(&[&CLOUDY_FRENZY, &COSMOS_RUPTURE]),
    ..PIECE
};
static S4: Gear = Gear {
    name: "Encore S4",
    grants: &[Change { when: Trigger::Action(&[&COSMOS_RUPTURE]), gives: &[team(&S4_TEAM)], ..CHANGE }],
    ..PIECE
};
static S4_TEAM: Gear = Gear {
    name: "Encore S4: Adventure? Let's go!",
    duration: Duration::Frames(60 * 30),
    stats: &[(DmgBonus, 20.0, FUSION)],
    ..BUFF
};
static S5: Gear = Gear { name: "Encore S5", stats: &[(DmgBonus, 35.0, SKILL)], ..PIECE };
static S6: Gear = Gear {
    name: "Encore S6",
    at_hit: &[Change { when: Trigger::Held(&WOOLIES_CHEER_DANCE), gives: &[own(&LOST_LAMB)], ..CHANGE }],
    ..PIECE
};
static LOST_LAMB: Gear = Gear {
    name: "Encore S6: Lost Lamb",
    max_stacks: 5,
    duration: Duration::Frames(60 * 10),
    stats: &[(BonusAtk, 5.0, ANY)],
    per_stack: true,
    ..BUFF
};

static TALENTS: Gear =
    Gear { name: "Encore: Talents", stats: &[(BonusAtk, 11.9999997, ANY), (DmgBonus, 12.0, FUSION)], ..PIECE };
pub static ENCORE_RESONATOR: Resonator = Resonator {
    id: 1203,
    name: "Encore",
    element: FUSION,
    weapon: WeaponType::Rectifier,
    body: Body::FemaleS,
    tier: Rarity::FreeS0,
    stats: &[(BaseHp, 10512.5, ANY), (BaseAtk, 425.0, ANY), (BaseDef, 1246.6644, ANY)],
    gear: Gear { name: "Encore", ..PIECE },
    talent: &TALENTS,
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 12500.0,
    max_forte: [100.0, 0.0, 0.0],
    actions: &[
        &BA1,
        &BA2,
        &BA3,
        &BA3_SWAP_IN,
        &BA4,
        &WOOLY_STRIKE,
        &HA,
        &MA,
        &MA_SWAP_IN,
        &DC,
        &FLAMING_WOOLIES,
        &ENERGETIC_WELCOME,
        &CLOUDY_FRENZY,
        &COSMOS_RAVE_CAST,
        &FROLICKING1,
        &FROLICKING2,
        &FROLICKING2_SWAP_IN,
        &FROLICKING3,
        &FROLICKING4,
        &COSMOS_HEAVY,
        &RAMPAGE,
        &COSMOS_DODGE_COUNTER,
        &COSMOS_RUPTURE,
        &WOOLIES_HELPERS,
        &THERMAL_FIELD,
    ],
    ..RESONATOR
};

pub static ENCORE: Loadout = Loadout {
    id: 12031,
    resonator: &ENCORE_RESONATOR,
    weapons: &[
        &STRINGMASTER,
        &COSMIC_RIPPLES,
        &BOSON_ASTROLABE,
        &LETHEAN_ELEGY,
        &WHISPERS_OF_SIRENS,
        &RIME_DRAPED_SPROUTS,
        &AUGMENT,
        &RADIANT_DAWN,
    ],
    sets: &[five(&NM_INFERNO_RIDER_MAINSLOT, &MOLTEN_RIFT)],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Fusion3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::AtkPct, Sub::Basic, Sub::FlatAtk, Sub::Skill]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Basic, Sub::FlatAtk, Sub::Skill, Sub::Liberation])
    },
    rotations: |_| {
        vec![rotation![
            WOOLIES_HELPERS,
            FLAMING_WOOLIES,
            COSMOS_RAVE_CAST,
            FROLICKING1,
            FROLICKING2,
            FROLICKING3,
            FROLICKING4,
            RAMPAGE,
            FROLICKING1,
            FROLICKING2,
            FROLICKING3,
            FROLICKING4.commit(0),
            DODGE,
            FROLICKING1,
            FROLICKING2,
            FROLICKING3,
            FROLICKING4,
            RAMPAGE,
            COSMOS_RUPTURE.insta(),
            THERMAL_FIELD,
        ]]
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
