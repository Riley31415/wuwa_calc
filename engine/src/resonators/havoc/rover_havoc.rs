use crate::buffs::B1604;
use crate::bullets::F1604;
use crate::echoes::jinzhou::{HAVOC_ECLIPSE, NM_CROWNLESS, NM_CROWNLESS_MAINSLOT};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::LUMINGLOSS;
use crate::weapons::standard::EMERALD_OF_GENESIS;
use crate::weapons::sword::{BLAZING_BRILLIANCE, RED_SPRING};

presses!(1604, tag(261389254): always, tag(1873083721): always, tag(-813102223): never, tag(-831871871): never);

static DARK_SURGE: Effect = Effect {
    name: "Havoc Rover: Dark Surge",
    rows: rows(&[buff(1604001004), buff(1604001013)]),
    duration: B1604.lasts(1604001004),
    tick: Some(Tick {
        fire: Fire::Now(|f| {
            f.gain(&[(Forte1, -2.0)]);
            if f.forte(1) <= 0.0 {
                f.revoke(&DARK_SURGE);
            }
        }),
        ..B1604.ticks(1604001004)
    }),
    ..BUFF
};

static BA1: Action = Action { lacks: &[&DARK_SURGE], ..presses::BA1 };
static UMBRA1: Action = Action { input_priority: -1, ..presses::UMBRA1 };
static UMBRA5_S5: Action = Action { form_of: Some(&UMBRA5), ..presses::UMBRA5_S5 };
static INSTANT_OF_ANNIHILATION: Action = presses::INSTANT_OF_ANNIHILATION;
static DEVASTATION: Action = Action {
    effect: Effect { at_cast: &[Change { gives: &[own(&DARK_SURGE)], ..CHANGE }], ..BUFF },
    ..presses::DEVASTATION
};

const FIELD_HIT: Hit = play(M1604, "bullet 1604009010").hits[0];
const FIELD_TICK: Bullet = Bullet { commit: Some(0), mv: Some(FIELD_HIT.mv), ..BULLET };
const FIELD_TICKS_APART: i32 = F1604.every(1604009009, 1604009010);
static SOUNDWEAVER: Action = Action {
    name: named("Soundweaver"),
    input: Input::SwapOut,
    element: HAVOC,
    scaling: Scaling::Atk,
    cast: Cast::Outro,
    kind: OUTRO,
    bullets: &[
        FIELD_TICK,
        Bullet { at: At::Frame(FIELD_TICKS_APART), ..FIELD_TICK },
        Bullet { at: At::Frame(2 * FIELD_TICKS_APART), ..FIELD_TICK },
        Bullet { at: At::Frame(3 * FIELD_TICKS_APART), ..FIELD_TICK },
    ],
    ..ACTION
};

static INHERENT_1: Effect =
    Effect { name: "Inherent: Metamorph", when: Trigger::Held(&DARK_SURGE), ..B1604.buff(1604002001).worn() };
static BLEAK_CRESCENDO_COOLDOWN: Effect =
    Effect { rows: rows(&[buff(1604003000)]), duration: B1604.cooldown(1604003000), ..BUFF };
const BASIC_LANDS: Trigger =
    Trigger::All(&[Trigger::Cast(&[Cast::Basic]), Trigger::Not(&Trigger::Held(&BLEAK_CRESCENDO_COOLDOWN))]);
static INHERENT_2: Effect = Effect {
    name: "Inherent: Bleak Crescendo",
    rows: rows(&[buff(1604003000), buff(1604003001)]),
    after_hit: &[
        Change { when: Trigger::All(&[BASIC_LANDS, Trigger::Held(&DARK_SURGE)]), gains: &[(Energy, 100.0)], ..CHANGE },
        Change { when: BASIC_LANDS, gives: &[own(&BLEAK_CRESCENDO_COOLDOWN)], ..CHANGE },
    ],
    ..PIECE
};

static S1: Effect = Effect { name: "Havoc Rover S1: Cryptic Insight", ..B1604.buff(1604004000).worn() };
static S2: Effect = Effect {
    name: "Havoc Rover S2: Waning Crescent",
    rows: rows(&[buff(1604005000), buff(1604005001)]),
    on_cast: Some(|f| {
        if f.runs(&DEVASTATION) {
            f.reset_cooldown(&WINGBLADE, i32::MAX / 2);
        }
    }),
    ..PIECE
};
static S3: Effect = Effect {
    name: "Havoc Rover S3: Surging Resonance",
    rows: rows(&[buff(1604006000), buff(1604006001)]),
    at_hit: &[Change { when: Trigger::Bullet(&UMBRA5, -1), gives: &[own(&HEALS)], ..CHANGE }],
    ..PIECE
};
static ANNIHILATED_SILENCE: Effect = Effect { name: "Havoc Rover S4: Annihilated Silence", ..B1604.buff(1604007001) };
static S4: Effect = Effect {
    name: "Havoc Rover S4: Annihilated Silence",
    rows: rows(&[buff(1604007000)]),
    after_hit: &[Change {
        when: Trigger::Action(&[&DEVASTATION, &DEADENING_ABYSS]),
        gives: &[enemy(&ANNIHILATED_SILENCE)],
        ..CHANGE
    }],
    ..PIECE
};
static S5: Effect = Effect { name: "Havoc Rover S5: Aeon Symphony", rows: rows(&[buff(1604008000)]), ..PIECE };
static S6: Effect = Effect {
    name: "Havoc Rover S6: Ebbing Undercurrent",
    when: Trigger::Held(&DARK_SURGE),
    ..B1604.buff(1604009001).worn()
};

pub static ROVER_HAVOC_RESONATOR: Resonator = Resonator { tier: Rarity::FreeS6, ..resonator!(1604, "Havoc Rover") };

static OUTRO_OR_SWAP: Action = Action {
    name: named("Outro Or Swap Resolver"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    resolve: Some(|f, view| f.pick(f.active, Input::SwapOut, view).map(|p| p.action)),
    ..ACTION
};

const ROVER_LOADOUT: Loadout = Loadout {
    resonator: &ROVER_HAVOC_RESONATOR,
    sets: &[five(&NM_CROWNLESS_MAINSLOT, &HAVOC_ECLIPSE)],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Havoc3, Main::ATK1]),
    substats: || substats([Sub::CritRate, Sub::CritDmg, Sub::Basic, Sub::AtkPct, Sub::FlatAtk, Sub::Skill]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::Basic, Sub::AtkPct, Sub::FlatAtk, Sub::Skill, Sub::Heavy])
    },
    rotations: |sequence| {
        if sequence < 6 {
            return vec![];
        }
        let umbra = || rotation![UMBRA1, UMBRA2, UMBRA3, UMBRA4];
        let all = || rotation![UMBRA5_S5];
        let cut = || rotation![UMBRA5_S5.commit(-1)];
        let with = |first: Vec<Word>, last: Vec<Word>| {
            [
                rotation![START, BA2.insta(), DEADENING_ABYSS, WINGBLADE.insta(), SWAP],
                rotation![SWAP_IN, BA2, BA3, JUMP, INSTANT_OF_ANNIHILATION, PLUNGE, WINGBLADE],
                rotation![NM_CROWNLESS.commit(0), DODGE, BA1, BA2, BA3, BA4, DEVASTATION],
                rotation![NM_CROWNLESS.commit(0), DODGE],
                umbra(),
                first,
                rotation![LIFETAKER, DEADENING_ABYSS],
                umbra(),
                last,
                rotation![OUTRO_OR_SWAP],
            ]
            .concat()
        };
        vec![with(all(), all()), with(all(), cut()), with(cut(), cut())]
    },
    ..LOADOUT
};
pub static ROVER_HAVOC: Loadout = Loadout {
    id: 16041,
    weapons: &[&RED_SPRING, &EMERALD_OF_GENESIS, &BLAZING_BRILLIANCE, &LUMINGLOSS],
    ..ROVER_LOADOUT
};
pub static ROVER_HAVOC_SUB: Loadout = Loadout {
    id: 16042,
    weapons: &[&EMERALD_OF_GENESIS, &RED_SPRING, &BLAZING_BRILLIANCE, &LUMINGLOSS],
    ..ROVER_LOADOUT
};
