use crate::buffs::B1402;
use crate::echoes::jinzhou::{HERON, HERON_MAINSLOT, MOONLIT_CLOUDS};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::resonators::shared::WHILE_IT_PLAYS;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::{FEATHER_EDGE, LUMINGLOSS};
use crate::weapons::standard::{EMERALD_OF_GENESIS, OVERTURE};

const BASIC_ATTACK: Action = Action { input_priority: 1, ..ACTION };

static CERULEAN_SONG: Action =
    Action { label: "Cerulean Song", plays: &[play(M1402, "1402601 AM_SkillQte")], end_position: Midair, ..ACTION };
static WHISPERING_BREEZE: Action = Action {
    label: "Whispering Breeze",
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    effect: Effect { at_cast: &[Change { gives: &[qte(&YANGYANG_OUTRO)], ..CHANGE }], ..BUFF },
    ..ACTION
};

static BA1: Action = Action {
    label: "Feather as Blade 1",
    plays: &[play(M1402, "1402001 AM_Attack01")],
    cast_position: Grounded,
    input_priority: 0,
    ..BASIC_ATTACK
};
static BA2: Action = Action {
    label: "Feather as Blade 2",
    plays: &[play(M1402, "1402002 AM_Attack02")],
    after: &[&BA1],
    ..BASIC_ATTACK
};
static BA3: Action = Action {
    label: "Feather as Blade 3",
    plays: &[play(M1402, "1402003 AM_Attack03")],
    after: &[&BA2],
    ..BASIC_ATTACK
};
static BA3_SWAP_IN: Action = Action { cast_position: Grounded, ..on_input(&BA3, Input::SwapIn) };
static BA4: Action = Action {
    label: "Feather as Blade 4",
    plays: &[play(M1402, "1402004 AM_Attack04")],
    after: &[&BA3],
    ..BASIC_ATTACK
};
// A held Basic gives nothing while one plays.
static HEAVY_PLAYS: Effect = Effect {
    rows: rows(&[tag(42957609)]),
    duration: WHILE_IT_PLAYS,
    lost_at_cast: Trigger::Not(&Trigger::Action(&[&HA, &DC])),
    ..BUFF
};
const REFUSES_HOLDS: Effect = Effect { at_cast: &[Change { gives: &[own(&HEAVY_PLAYS)], ..CHANGE }], ..BUFF };
static HA: Action = Action {
    label: "Feather as Blade",
    plays: &[play(M1402, "1402100 AM_Skill02")],
    cast_position: Grounded,
    lacks: &[&HEAVY_PLAYS],
    effect: REFUSES_HOLDS,
    ..ACTION
};
static DC: Action = Action {
    label: "Feather as Blade",
    plays: &[play(M1402, "1402407 AM_Attack05_limitdodge")],
    effect: REFUSES_HOLDS,
    ..ACTION
};
static ZEPHYR_SONG: Action =
    Action { label: "Zephyr Song", plays: &[play(M1402, "1402007 AM_Attack06")], after: &[&HA, &DC], ..BASIC_ATTACK };
static MA: Action = Action {
    label: "Feather as Blade Plunge",
    plays: &[play(M1402, "1402006 AM_AirAttack_End midair")],
    cast_position: Midair,
    needs: &[Need::Most(Forte1, 2.0)],
    end_position: Grounded,
    also: &[Input::SwapIn],
    ..ACTION
};

const FULL_MELODIES: Action = Action { node: Node::Forte, needs: &[Need::Least(Forte1, 3.0)], ..ACTION };
static STORMY_STRIKE: Action = Action {
    label: "Stormy Strike",
    plays: &[play(M1402, "1402101 AM_Skill02_01"), play(M1402, "1402101 AM_Skill01_01")],
    input_priority: 1,
    end_position: Midair,
    cast_position: Grounded,
    lacks: &[&HEAVY_PLAYS],
    ..FULL_MELODIES
};
static STORMY_STRIKE_COUNTER: Action = Action {
    label: "Stormy Strike",
    plays: &[play(M1402, "1402408 AM_Attack05_limitdodge_Sp"), play(M1402, "1402408 AM_Skill01_01")],
    input_priority: 11,
    end_position: Midair,
    ..FULL_MELODIES
};
static FEATHER_RELEASE: Action = Action {
    label: "Feather Release",
    plays: &[play(M1402, "1402304 AM_AirAttack_Start_2"), play(M1402, "1402304 AM_AirAttack_End_2 midair")],
    input_priority: 1,
    cast_position: Midair,
    end_position: Grounded,
    empties: &[Forte1],
    also: &[Input::SwapIn],
    ..FULL_MELODIES
};

static ZEPHYR_DOMAIN: Action = Action {
    label: "Zephyr Domain",
    plays: &[play(M1402, "1402401 AM_Skill01")],
    casts: &[(Forte1, 1.0)],
    cast_position: Grounded,
    ..ACTION
};
static WIND_SPIRALS: Action = Action {
    label: "Wind Spirals",
    plays: &[play(M1402, "1402300 AM_Burst01")],
    casts: &[(Energy, -10000.0)],
    cast_position: Grounded,
    ..ACTION
};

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
        let opener = rotation![SWAP_IN, HA, ZEPHYR_SONG, WIND_SPIRALS, HA, ZEPHYR_SONG];
        let visit = rotation![CERULEAN_SONG, MA, WIND_SPIRALS, BA1, HA, ZEPHYR_SONG];
        vec![[opener, ending.clone(), visit, ending].concat()]
    },
    ..LOADOUT
};
