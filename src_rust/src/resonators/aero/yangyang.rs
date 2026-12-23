use crate::echoes::jinzhou::{HERON, HERON_MAINSLOT, MOONLIT_CLOUDS};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::{FEATHER_EDGE, LUMINGLOSS};
use crate::weapons::standard::{EMERALD_OF_GENESIS, OVERTURE};

const YANGYANG_ACTION: Action = Action { element: AERO, scaling: Scaling::Atk, ..ACTION };
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..YANGYANG_ACTION };
const GROUNDED: Option<Position> = Some(Position::Grounded);
const MIDAIR: Option<Position> = Some(Position::Midair);

static CERULEAN_SONG: Action = Action {
    label: "Cerulean Song",
    cast: Cast::Intro,
    plays: &[play(M1402, "1402601 AM_SkillQte")],
    end_position: MIDAIR,
    ..YANGYANG_ACTION
};
static WHISPERING_BREEZE: Action = Action {
    label: "Whispering Breeze",
    cast: Cast::Outro,
    end_skill: Some(0),
    gear: Gear { at_cast: &[Change { gives: &[qte(&YANGYANG_OUTRO)], ..CHANGE }], ..BUFF },
    ..YANGYANG_ACTION
};

static BA1: Action = Action {
    label: "Feather as Blade 1",
    plays: &[play(M1402, "1402001 AM_Attack01")],
    cast_position: GROUNDED,
    input_priority: None,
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
static BA3_SWAP_IN: Action = Action { cast_position: GROUNDED, ..on_input(&BA3, Input::SwapIn) };
static BA4: Action = Action {
    label: "Feather as Blade 4",
    plays: &[play(M1402, "1402004 AM_Attack04")],
    after: &[&BA3],
    ..BASIC_ATTACK
};
static HA: Action = Action {
    label: "Feather as Blade",
    cast: Cast::Heavy,
    plays: &[play(M1402, "1402100 AM_Skill02")],
    ..YANGYANG_ACTION
};
static DC: Action = Action {
    label: "Feather as Blade",
    cast: Cast::DodgeCounter,
    kind: Some(HEAVY),
    plays: &[play(M1402, "1402407 AM_Attack05_limitdodge")],
    ..YANGYANG_ACTION
};
static ZEPHYR_SONG: Action = Action {
    label: "Zephyr Song",
    kind: Some(HEAVY),
    plays: &[play(M1402, "1402007 AM_Attack06")],
    after: &[&HA, &DC],
    ..BASIC_ATTACK
};
const MA_DEF: Action = Action {
    label: "Feather as Blade Plunge",
    cast: Cast::Basic,
    plays: &[play(M1402, "1402006 AM_AirAttack_End midair")],
    cast_position: MIDAIR,
    needs: &[Need::Most(Bar::Forte1, 2.0)],
    end_position: GROUNDED,
    ..YANGYANG_ACTION
};
static MA: Action = MA_DEF;
static MA_SWAP_IN: Action = Action { input: Some(Input::SwapIn), form_of: Some(&MA), ..MA_DEF };

const FULL_MELODIES: Action = Action { node: Node::Forte, needs: &[Need::Least(Bar::Forte1, 3.0)], ..YANGYANG_ACTION };
static STORMY_STRIKE: Action = Action {
    label: "Stormy Strike",
    cast: Cast::Heavy,
    plays: &[play(M1402, "1402101 AM_Skill02_01"), play(M1402, "1402101 AM_Skill01_01")],
    input_priority: Some(1),
    end_position: MIDAIR,
    ..FULL_MELODIES
};
static STORMY_STRIKE_COUNTER: Action = Action {
    label: "Stormy Strike",
    cast: Cast::DodgeCounter,
    kind: Some(HEAVY),
    plays: &[play(M1402, "1402408 AM_Attack05_limitdodge_Sp"), play(M1402, "1402408 AM_Skill01_01")],
    input_priority: Some(11),
    end_position: MIDAIR,
    ..FULL_MELODIES
};
const FEATHER_RELEASE_DEF: Action = Action {
    label: "Feather Release",
    cast: Cast::Basic,
    plays: &[play(M1402, "1402304 AM_AirAttack_Start_2"), play(M1402, "1402304 AM_AirAttack_End_2 midair")],
    input_priority: Some(1),
    cast_position: MIDAIR,
    end_position: GROUNDED,
    empties: [true, false, false],
    ..FULL_MELODIES
};
static FEATHER_RELEASE: Action = FEATHER_RELEASE_DEF;
static FEATHER_RELEASE_SWAP_IN: Action =
    Action { input: Some(Input::SwapIn), form_of: Some(&FEATHER_RELEASE), ..FEATHER_RELEASE_DEF };

static ZEPHYR_DOMAIN: Action = Action {
    label: "Zephyr Domain",
    cast: Cast::Skill,
    plays: &[play(M1402, "1402401 AM_Skill01")],
    casts: &[(Kind::Forte1, 1.0)],
    ..YANGYANG_ACTION
};
const fn spiral(n: i32) -> Bullet {
    Bullet { at: At::Hit(n), commit: Some(63), mv: Some(4658.0), gives: &[(Kind::Offtune, 3072.0)], ..BULLET }
}
static WIND_SPIRALS: Action = Action {
    label: "Wind Spirals",
    cast: Cast::Liberation,
    plays: &[play(M1402, "1402300 AM_Burst01")],
    casts: &[(Kind::Energy, -10000.0)],
    bullets: &[
        spiral(1),
        spiral(2),
        spiral(3),
        spiral(4),
        spiral(5),
        spiral(6),
        spiral(7),
        spiral(8),
        spiral(9),
        spiral(10),
        spiral(11),
        spiral(12),
    ],
    ..YANGYANG_ACTION
};

static LAZULINE_MERCY: Gear = Gear {
    name: "Inherent: Lazuline Mercy",
    duration: Duration::Frames(60 * 8),
    stats: &[(DmgBonus, 8.0, AERO)],
    ..BUFF
};
static INHERENT_1: Gear = Gear {
    name: "Inherent: Lazuline Mercy",
    grants: &[Change { when: Trigger::Action(&[&CERULEAN_SONG]), gives: &[own(&LAZULINE_MERCY)], ..CHANGE }],
    ..PIECE
};
static INHERENT_2: Gear = Gear {
    name: "Inherent: Compassion",
    on_cast: Some(|f| {
        if f.runs(&FEATHER_RELEASE) {
            f.add_stamina(3000.0);
        }
    }),
    ..PIECE
};
static YANGYANG_OUTRO: Gear = Gear {
    name: "Yangyang: Outro",
    duration: Duration::Frames(60 * 5),
    tick: Some(Tick {
        every: Every::Frames(60),
        fire: Fire::Now(|f| f.add_gain(&Gain { energy: 400.0, ..GAIN })),
        ..TICK
    }),
    ..BUFF
};

static S1: Gear = Gear {
    name: "Yangyang S1: Sapphire Skies, Soaring Sparrows",
    grants: &[Change { when: Trigger::Action(&[&CERULEAN_SONG]), gives: &[own(&S1_AERO)], ..CHANGE }],
    ..PIECE
};
static S1_AERO: Gear = Gear {
    name: "Yangyang S1: Sapphire Skies, Soaring Sparrows",
    duration: Duration::Frames(60 * 8),
    stats: &[(DmgBonus, 15.0, AERO)],
    ..BUFF
};
static S2: Gear = Gear {
    name: "Yangyang S2: Nesting Twigs, in Beaks They Harrow",
    at_hit: &[Change {
        when: Trigger::All(&[Trigger::Type(&[HEAVY]), Trigger::Not(&Trigger::Held(&S2_COOLDOWN))]),
        gives: &[own(&S2_COOLDOWN)],
        gains: energy(1000.0),
        ..CHANGE
    }],
    ..PIECE
};
static S2_COOLDOWN: Gear = Gear { name: "Yangyang S2: cooldown", duration: Duration::Frames(60 * 20), ..BUFF };
static S3: Gear = Gear { name: "Yangyang S3: Nature Sings in Symphony", stats: &[(DmgBonus, 40.0, SKILL)], ..PIECE };
static S4: Gear = Gear {
    name: "Yangyang S4: Close Your Eyes and Listen in",
    stats: &[(DmgBonus, 95.0, ANY)],
    when: Trigger::Action(&[&FEATHER_RELEASE]),
    ..PIECE
};
static S5: Gear = Gear {
    name: "Yangyang S5: Winds Whisper in Harmony",
    stats: &[(DmgBonus, 85.0, ANY)],
    when: Trigger::Action(&[&WIND_SPIRALS]),
    ..PIECE
};
static S6: Gear = Gear {
    name: "Yangyang S6: A Tribute to Life's Sweet Hymn",
    grants: &[Change { when: Trigger::Action(&[&FEATHER_RELEASE]), gives: &[team(&S6_TEAM_ATK)], ..CHANGE }],
    ..PIECE
};
static S6_TEAM_ATK: Gear = Gear {
    name: "Yangyang S6: A Tribute to Life's Sweet Hymn",
    duration: Duration::Frames(60 * 20),
    stats: &[(BonusAtk, 20.0, ANY)],
    ..BUFF
};

static TALENTS: Gear =
    Gear { name: "Yangyang: Talents", stats: &[(BonusAtk, 11.9999997, ANY), (DmgBonus, 12.0, AERO)], ..PIECE };
static YANGYANG_BREAK: Action = Action { timestop: Some((0, 90)), ..tune_break(89, 70, SWORD_BREAK) };
pub static YANGYANG_RESONATOR: Resonator = Resonator {
    id: 1402,
    name: "Yangyang",
    element: AERO,
    weapon: WeaponType::Sword,
    body: Body::FemaleM,
    tier: Rarity::FreeS6,
    stats: &[(BaseHp, 10200.0, ANY), (BaseAtk, 250.0, ANY), (BaseDef, 1099.998, ANY)],
    gear: Gear { name: "Yangyang", ..PIECE },
    talent: &TALENTS,
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 10000.0,
    max_forte: [3.0, 0.0, 0.0],
    actions: &[
        &CERULEAN_SONG,
        &WHISPERING_BREEZE,
        &BA1,
        &BA2,
        &BA3,
        &BA3_SWAP_IN,
        &BA4,
        &HA,
        &DC,
        &ZEPHYR_SONG,
        &MA,
        &MA_SWAP_IN,
        &STORMY_STRIKE,
        &STORMY_STRIKE_COUNTER,
        &FEATHER_RELEASE,
        &FEATHER_RELEASE_SWAP_IN,
        &ZEPHYR_DOMAIN,
        &WIND_SPIRALS,
        &YANGYANG_BREAK,
    ],
    ..RESONATOR
};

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
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
