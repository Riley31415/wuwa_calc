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
    skill(1402402): never,
    skill(1402603): never,
);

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

static LAZULINE_MERCY: Effect = Effect { name: "Inherent: Lazuline Mercy", ..B1402.buff(1402802002) };
static INHERENT_1: Effect = Effect {
    name: "Inherent: Lazuline Mercy",
    rows: rows(&[buff(1402802001)]),
    at_cast: &[Change { when: Trigger::Action(&[&CERULEAN_SONG]), gives: &[own(&LAZULINE_MERCY)], ..CHANGE }],
    ..PIECE
};
static INHERENT_2: Effect = Effect {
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

static S1: Effect = Effect {
    name: "Yangyang S1: Sapphire Skies, Soaring Sparrows",
    rows: rows(&[buff(1402901001)]),
    at_cast: &[Change { when: Trigger::Action(&[&CERULEAN_SONG]), gives: &[own(&S1_AERO)], ..CHANGE }],
    ..PIECE
};
static S1_AERO: Effect = Effect { name: "Yangyang S1: Sapphire Skies, Soaring Sparrows", ..B1402.buff(1402901002) };
static S2: Effect = Effect {
    name: "Yangyang S2: Nesting Twigs, in Beaks They Harrow",
    rows: rows(&[buff(1402902001)]),
    after_hit: &[Change {
        when: Trigger::All(&[Trigger::Cast(&[Cast::Heavy]), Trigger::Not(&Trigger::Held(&S2_COOLDOWN))]),
        gives: &[own(&S2_COOLDOWN)],
        gains: &[(Energy, 1000.0)],
        ..CHANGE
    }],
    ..PIECE
};
static S2_COOLDOWN: Effect = Effect {
    name: "Yangyang S2: cooldown",
    rows: rows(&[buff(1402902001)]),
    duration: B1402.cooldown(1402902001),
    ..BUFF
};
static S3: Effect = Effect { name: "Yangyang S3: Nature Sings in Symphony", ..B1402.buff(1402903001).worn() };
static S4: Effect = Effect {
    name: "Yangyang S4: Close Your Eyes and Listen in",
    when: Trigger::Action(&[&FEATHER_RELEASE]),
    ..B1402.buff(1402904001).worn()
};
static S5: Effect = Effect {
    name: "Yangyang S5: Winds Whisper in Harmony",
    when: Trigger::Action(&[&WIND_SPIRALS]),
    ..B1402.buff(1402905001).worn()
};
static S6: Effect = Effect {
    name: "Yangyang S6: A Tribute to Life's Sweet Hymn",
    rows: rows(&[buff(1402906001)]),
    at_cast: &[Change { when: Trigger::Action(&[&FEATHER_RELEASE]), gives: &[team(&S6_TEAM_ATK)], ..CHANGE }],
    ..PIECE
};
static S6_TEAM_ATK: Effect = Effect { name: "Yangyang S6: A Tribute to Life's Sweet Hymn", ..B1402.buff(1402906002) };

static YANGYANG_BREAK: Action = Action { timestop: Some((0, 90)), ..tune_break(89, 70, SWORD_BREAK) };
pub static YANGYANG_RESONATOR: Resonator = Resonator { tier: Rarity::FreeS6, ..resonator!(1402, "Yangyang") };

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
        let ending = rotation![ZEPHYR_DOMAIN.commit(0), JUMP, FEATHER_RELEASE, HERON.insta(), WHISPERING_BREEZE];
        let opener = rotation![SWAP_IN, HA, ZEPHYR_SONG, WIND_SPIRALS, BA1, HA, ZEPHYR_SONG];
        let visit = rotation![CERULEAN_SONG, PLUNGE, WIND_SPIRALS, BA1, HA, ZEPHYR_SONG];
        vec![[opener, ending.clone(), visit, ending].concat()]
    },
    ..LOADOUT
};
