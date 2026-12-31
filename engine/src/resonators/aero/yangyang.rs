use crate::buffs::B1402;
use crate::echoes::jinzhou::{HERON, HERON_MAINSLOT, MOONLIT_CLOUDS};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::{FEATHER_EDGE, LUMINGLOSS};
use crate::weapons::standard::{EMERALD_OF_GENESIS, OVERTURE};

presses!(
    1402,
    tag(1677971994): never,
    tag(-2135101104): never,
    skill(1402402): skill(1402401),
    skill(1402603): never,
);
pieces!(1402);

static WHISPERING_BREEZE: Action = Action {
    name: named("Whispering Breeze"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    effect: Effect { at_cast: &[Change { gives: &[qte(&YANGYANG_OUTRO)], ..CHANGE }], ..BUFF },
    ..ACTION
};

static ZEPHYR_DOMAIN: Action = Action { lacks: &[], casts: &[(Forte1, 1.0)], ..presses::ZEPHYR_DOMAIN };
static WIND_SPIRALS: Action = Action { casts: &[(Energy, -10000.0)], ..presses::WIND_SPIRALS };

static INHERENT_1: Effect = Effect {
    name: "Inherent: Compassion",
    rows: rows(&[buff(1402801001)]),
    on_cast: Some(|f| {
        if f.runs(&FEATHER_RELEASE) {
            f.add_stamina(3000.0);
        }
    }),
    ..PIECE
};
static YANGYANG_OUTRO: Effect = Effect {
    name: "Yangyang: Outro",
    rows: rows(&[buff(2002200211)]),
    duration: B1402.lasts(2002200211),
    tick: Some(Tick { fire: Fire::Now(|f| f.gain(&[(Energy, 400.0)])), ..B1402.ticks(2002200211) }),
    ..BUFF
};

static YANGYANG_BREAK: Action = Action { timestop: Some((0, 90)), ..tune_break(89, 70, SWORD_BREAK) };
pub static YANGYANG_RESONATOR: Resonator =
    Resonator { tier: Rarity::FreeS6, by_table: true, ..resonator!(1402, "Yangyang") };

pub static YANGYANG: Loadout = Loadout {
    id: 14021,
    resonator: &YANGYANG_RESONATOR,
    weapons: &[&EMERALD_OF_GENESIS, &OVERTURE, &LUMINGLOSS, &FEATHER_EDGE],
    sets: &[five(&HERON_MAINSLOT, &MOONLIT_CLOUDS)],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Aero3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::AtkPct, Sub::Liberation, Sub::FlatAtk, Sub::Basic]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Liberation, Sub::FlatAtk, Sub::Basic, Sub::Skill])
    },
    rotations: |_| {
        let domain = rotation![ZEPHYR_DOMAIN.commit(0), JUMP, FEATHER_RELEASE];
        let ending = rotation![HERON.insta(), WHISPERING_BREEZE];
        let opener = rotation![SWAP_IN, HA, ZEPHYR_SONG, WIND_SPIRALS, BA1, HA, ZEPHYR_SONG];
        let spirals = rotation![WIND_SPIRALS, BA1];
        let intro = rotation![CERULEAN_SONG, PLUNGE];
        let opens = [opener, domain.clone(), ending.clone(), intro].concat();
        vec![[&opens[..], &rotation![HA, ZEPHYR_SONG.insta()], &domain, &spirals, &ending].concat()]
    },
    ..LOADOUT
};
