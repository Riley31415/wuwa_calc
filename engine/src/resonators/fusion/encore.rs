use crate::buffs::B1203;
use crate::bullets::F1203;
use crate::echoes::jinzhou::{MOLTEN_RIFT, NM_INFERNO_RIDER_MAINSLOT};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::{AUGMENT, RADIANT_DAWN};
use crate::weapons::rectifier::{LETHEAN_ELEGY, RIME_DRAPED_SPROUTS, STRINGMASTER, WHISPERS_OF_SIRENS};
use crate::weapons::standard::{BOSON_ASTROLABE, COSMIC_RIPPLES};

const BASIC_ATTACK: Action = Action { input_priority: 1, ..ACTION };

static HA: Action = Action {
    label: "Wooly Attack",
    plays: &[play(M1203, "1203100 AM_Attack10")],
    cast_position: Grounded,
    in_window: true,
    ..ACTION
};
static MA: Action = Action {
    label: "Wooly Attack Plunge",
    plays: &[play(M1203, "1203007 AM_AirSkill01_End midair")],
    cast_position: Midair,
    end_position: Grounded,
    also: &[Input::SwapIn],
    ..ACTION
};
static DC: Action = Action { label: "Wooly Attack", plays: &[play(M1203, "1203407 AM_Attack03_LimitDodge")], ..ACTION };
static FLAMING_WOOLIES: Action = Action {
    label: "Flaming Woolies",
    plays: &[play(M1203, "1203200 AM_Skill03_1")],
    cast_position: Grounded,
    ..ACTION
};
static ENERGETIC_WELCOME: Action = Action {
    label: "Energetic Welcome",
    input: Input::Skill,
    also: &[Input::Basic],
    plays: &[play(M1203, "1203201 AM_Skill04")],
    input_priority: 1,
    after: &[&FLAMING_WOOLIES],
    ..ACTION
};

const FULL_MAYHEM: &[Need] = &[Need::Least(Forte1, 100.0)];
const SPEND_MAYHEM: &[(Kind, f64)] = &[(Forte1, -100.0)];
static CLOUDY_FRENZY: Action = Action {
    label: "Cloudy Frenzy",
    node: Node::Forte,
    plays: &[play(M1203, "1203312 AM_Skill02_1")],
    in_window: true,
    input_priority: 1,
    needs: FULL_MAYHEM,
    casts: SPEND_MAYHEM,
    cast_position: Grounded,
    ..ACTION
};

static COSMOS_RAVE: Effect = Effect {
    name: "Encore: Cosmos Rave",
    rows: rows(&[buff(1203001001)]),
    duration: B1203.lasts(1203001001),
    lost_at_end: Trigger::Action(&[&COSMOS_RUPTURE]),
    ..BUFF
};
static BA1: Action = Action {
    label: "Wooly Attack 1",
    plays: &[play(M1203, "1203001 AM_Attack01")],
    cast_position: Grounded,
    lacks: &[&COSMOS_RAVE],
    input_priority: 0,
    ..BASIC_ATTACK
};
static BA2: Action =
    Action { label: "Wooly Attack 2", plays: &[play(M1203, "1203002 AM_Attack02")], after: &[&BA1], ..BASIC_ATTACK };
static BA3: Action =
    Action { label: "Wooly Attack 3", plays: &[play(M1203, "1203003 AM_Attack03")], after: &[&BA2], ..BASIC_ATTACK };
static BA3_SWAP_IN: Action = Action {
    label: "Wooly Attack 3 (Swap-In)",
    plays: &[play(M1203, "1203800 AM_SwitchSkill")],
    cast_position: Grounded,
    lacks: &[&COSMOS_RAVE],
    input: Input::SwapIn,
    form_of: Some(&BA3),
    ..BASIC_ATTACK
};
static BA4: Action = Action {
    label: "Wooly Attack 4",
    plays: &[play(M1203, "1203013 AM_Attack04")],
    after: &[&BA3, &DC],
    ..BASIC_ATTACK
};
static WOOLY_STRIKE: Action = Action {
    label: "Wooly Strike",
    plays: &[play(M1203, "1203901 AM_Skill01_New")],
    after: &[&BA4],
    in_window: true,
    ..BASIC_ATTACK
};

static COSMOS_RAVE_CAST: Action = Action {
    label: "Cosmos Rave",
    plays: &[play(M1203, "1203300 AM_Burst01")],
    effect: Effect { at_cast: &[Change { gives: &[own(&COSMOS_RAVE)], ..CHANGE }], ..BUFF },
    cast_position: Grounded,
    ..ACTION
};
const IN_RAVE: Action = Action { node: Node::Liberation, holds: &[&COSMOS_RAVE], input_priority: 1, ..ACTION };
static FROLICKING1: Action = Action {
    label: "Cosmos: Frolicking 1",
    plays: &[play(M1203, "1203301 AM_Burst_Attack01")],
    cast_position: Grounded,
    input_priority: 0,
    ..IN_RAVE
};
static FROLICKING2: Action = Action {
    label: "Cosmos: Frolicking 2",
    plays: &[play(M1203, "1203302 AM_Burst_Attack02")],
    after: &[&FROLICKING1],
    ..IN_RAVE
};
static FROLICKING2_SWAP_IN: Action = Action {
    label: "Cosmos: Frolicking 2",
    plays: &[play(M1203, "1203302 AM_Burst_Attack02")],
    cast_position: Grounded,
    input: Input::SwapIn,
    form_of: Some(&FROLICKING2),
    ..IN_RAVE
};
static FROLICKING3: Action = Action {
    label: "Cosmos: Frolicking 3",
    plays: &[play(M1203, "1203304 AM_Burst_Attack04")],
    after: &[&FROLICKING2],
    ..IN_RAVE
};
static FROLICKING4: Action = Action {
    label: "Cosmos: Frolicking 4",
    plays: &[play(M1203, "1203305 AM_Burst_Attack05")],
    after: &[&FROLICKING3, &COSMOS_DODGE_COUNTER],
    ..IN_RAVE
};
static COSMOS_HEAVY: Action = Action {
    label: "Cosmos: Heavy Attack",
    plays: &[play(M1203, "1203101 AM_Burst_Attack10")],
    in_window: true,
    cast_position: Grounded,
    input_priority: 2,
    ..IN_RAVE
};
static RAMPAGE: Action = Action {
    label: "Cosmos: Rampage",
    plays: &[play(M1203, "1203202 AM_Burst_Attack03")],
    cast_position: Grounded,
    ..IN_RAVE
};
static COSMOS_DODGE_COUNTER: Action = Action {
    label: "Cosmos",
    plays: &[play(M1203, "1203408 AM_Burst_Attack_LimitDodge")],
    input_priority: 11,
    ..IN_RAVE
};
static COSMOS_RUPTURE: Action = Action {
    label: "Cosmos Rupture",
    node: Node::Forte,
    plays: &[play(M1203, "1203311 AM_Skill02")],
    in_window: true,
    input_priority: 3,
    needs: FULL_MAYHEM,
    casts: SPEND_MAYHEM,
    cast_position: Grounded,
    ..IN_RAVE
};

static WOOLIES_HELPERS: Action =
    Action { label: "Woolies Helpers", plays: &[play(M1203, "1203601 AM_SkillQte")], ..ACTION };
const FIELD_TICK: Bullet = Bullet { mv: Some(play(M1203, "bullet 1203601006").hits[0].mv), ..BULLET };
const FIELD_TICKS_APART: i32 = F1203.every(1203601005, 1203601006);
static THERMAL_FIELD: Action = Action {
    label: "Thermal Field",
    input: Input::SwapOut,
    element: FUSION,
    scaling: Scaling::Atk,
    cast: Cast::Outro,
    kind: OUTRO,
    end_skill: Some(0),
    bullets: &[
        FIELD_TICK,
        Bullet { at: At::Frame(FIELD_TICKS_APART), ..FIELD_TICK },
        Bullet { at: At::Frame(2 * FIELD_TICKS_APART), ..FIELD_TICK },
        Bullet { at: At::Frame(3 * FIELD_TICKS_APART), ..FIELD_TICK },
    ],
    ..ACTION
};

static WOOLIES_CHEER_DANCE: Effect = Effect { name: "Inherent: Woolies Cheer Dance", ..B1203.buff(1203801002) };
static INHERENT_2: Effect = Effect {
    name: "Inherent: Woolies Cheer Dance",
    rows: rows(&[buff(1203801001)]),
    at_cast: &[Change { when: Trigger::Cast(&[Cast::Skill]), gives: &[own(&WOOLIES_CHEER_DANCE)], ..CHANGE }],
    ..PIECE
};
static INHERENT_1: Effect = Effect {
    name: "Inherent: Angry Cosmos",
    rows: rows(&[buff(1203802001), buff(1203802002), buff(1203802003)]),
    pays: &[
        Pay { when: Trigger::Held(&COSMOS_RAVE), stats: &[B1203.line(1203802003)], ..PAY },
        Pay {
            when: Trigger::All(&[Trigger::Not(&Trigger::Held(&COSMOS_RAVE)), Trigger::Action(&[&COSMOS_RUPTURE])]),
            stats: &[B1203.line(1203802002)],
            ..PAY
        },
    ],
    ..PIECE
};

static S1: Effect = Effect {
    name: "Encore S1",
    rows: rows(&[buff(1203901001)]),
    after_hit: &[Change { when: Trigger::Cast(&[Cast::Basic]), gives: &[own(&S1_STACKS)], ..CHANGE }],
    ..PIECE
};
static S1_STACKS: Effect = Effect { name: "Encore S1: Wooly's Fairy Tale", ..B1203.buff(1203901002) };
static S2_COOLDOWN: Effect = Effect { rows: rows(&[buff(1203902001)]), duration: B1203.cooldown(1203902001), ..BUFF };
static S2: Effect = Effect {
    name: "Encore S2",
    rows: rows(&[buff(1203902001), buff(1203902002)]),
    at_cast: &[Change {
        when: Trigger::All(&[
            Trigger::Action(&[&ENERGETIC_WELCOME, &WOOLY_STRIKE]),
            Trigger::Not(&Trigger::Held(&S2_COOLDOWN)),
        ]),
        gives: &[own(&S2_COOLDOWN)],
        gains: &[(Energy, 1000.0)],
        ..CHANGE
    }],
    ..PIECE
};
static S3: Effect = Effect {
    name: "Encore S3",
    when: Trigger::Action(&[&CLOUDY_FRENZY, &COSMOS_RUPTURE]),
    ..B1203.buff(sequence(3)).worn()
};
static S4: Effect = Effect {
    name: "Encore S4",
    rows: rows(&[buff(1203904001)]),
    at_cast: &[Change { when: Trigger::Action(&[&COSMOS_RUPTURE]), gives: &[team(&S4_TEAM)], ..CHANGE }],
    ..PIECE
};
static S4_TEAM: Effect = Effect { name: "Encore S4: Adventure? Let's go!", ..B1203.buff(1203904002) };
static S5: Effect = Effect { name: "Encore S5", ..B1203.buff(1203905001).worn() };
static S6: Effect = Effect {
    name: "Encore S6",
    rows: rows(&[buff(1203906001)]),
    after_hit: &[Change { when: Trigger::Held(&COSMOS_RAVE), gives: &[own(&LOST_LAMB)], ..CHANGE }],
    ..PIECE
};
static LOST_LAMB: Effect = Effect { name: "Encore S6: Lost Lamb", ..B1203.buff(1203906002) };

pub static ENCORE_RESONATOR: Resonator = Resonator { tier: Rarity::FreeS0, ..resonator!(1203, "Encore") };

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
    ..LOADOUT
};
