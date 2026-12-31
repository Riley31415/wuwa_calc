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

presses!(1203, tag(961166749): never);
pieces!(1203);

static COSMOS_RAVE: Effect = Effect {
    name: "Encore: Cosmos Rave",
    rows: rows(&[buff(1203001001)]),
    duration: B1203.lasts(1203001001),
    lost_at_end: Trigger::Action(&[&COSMOS_RUPTURE]),
    ..BUFF
};
static WOOLY_STRIKE: Action = Action { name: named("Wooly Strike"), ..presses::WOOLIES };
static COSMOS_RAVE_CAST: Action = Action {
    effect: Effect { at_cast: &[Change { gives: &[own(&COSMOS_RAVE)], ..CHANGE }], ..BUFF },
    ..presses::COSMOS_RAVE
};

const FIELD_TICK: Bullet = Bullet { mv: Some(play(M1203, "bullet 1203601006").hits[0].mv), ..BULLET };
const FIRST_FIELD_TICK: i32 = F1203.after(1203601005, 1203601006);
const FIELD_TICKS_APART: i32 = F1203.every(1203601005, 1203601006);
static THERMAL_FIELD: Action = Action {
    name: named("Thermal Field"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    effect: Effect { at_cast: &[Change { at: HANDOFF, plays: &[&THERMAL_FIELD_HITS], ..CHANGE }], ..BUFF },
    ..ACTION
};
static THERMAL_FIELD_HITS: Action = Action {
    name: named("Thermal Field"),
    element: FUSION,
    scaling: Scaling::Atk,
    kind: OUTRO,
    bullets: &[
        Bullet { at: At::Frame(FIRST_FIELD_TICK), ..FIELD_TICK },
        Bullet { at: At::Frame(FIRST_FIELD_TICK + FIELD_TICKS_APART), ..FIELD_TICK },
        Bullet { at: At::Frame(FIRST_FIELD_TICK + 2 * FIELD_TICKS_APART), ..FIELD_TICK },
        Bullet { at: At::Frame(FIRST_FIELD_TICK + 3 * FIELD_TICKS_APART), ..FIELD_TICK },
    ],
    ..ACTION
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

static S1_STACKS: Effect = Effect { name: "Encore S1: Wooly's Fairy Tale", ..B1203.buff(1203901002) };
static S4_TEAM: Effect = Effect { name: "Encore S4: Adventure? Let's go!", ..B1203.buff(1203904002) };
static S6: Effect = Effect {
    name: "Encore S6",
    rows: rows(&[buff(1203906001)]),
    after_hit: &[Change { when: Trigger::Held(&COSMOS_RAVE), gives: &[own(&LOST_LAMB)], ..CHANGE }],
    ..PIECE
};
static LOST_LAMB: Effect = Effect { name: "Encore S6: Lost Lamb", ..B1203.buff(1203906002) };

pub static ENCORE_RESONATOR: Resonator =
    Resonator { tier: Rarity::FreeS0, by_table: true, ..resonator!(1203, "Encore") };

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
            ENERGETIC_WELCOME,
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
