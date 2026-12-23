use crate::echoes::jinzhou::{FALLACY, FALLACY_MAINSLOT, REJUVENATING_GLOW};
use crate::echoes::lahairoi::{SPACETREK_EXPLORER, SPACETREK_EXPLORER_MAINSLOT, STARRY_RADIANCE};
use crate::echoes::mainstats::Main;
use crate::echoes::mengzhou::{FORMRENDER, FORMRENDER_MAINSLOT, TINGED_YEARNING};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::resonators::electro::hsin::HSIN_RESONATOR;
use crate::resonators::electro::suoming::SUOMING_RESONATOR;
use crate::resonators::fusion::jingran::JINGRAN_RESONATOR;
use crate::resonators::spectro::jinhsi::JINHSI_RESONATOR;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::standard::VARIATION;

const VERINA_ACTION: Action = Action { element: SPECTRO, scaling: Scaling::Atk, ..ACTION };
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..VERINA_ACTION };
const GROUNDED: Option<Position> = Some(Position::Grounded);
const MIDAIR: Option<Position> = Some(Position::Midair);
const NO_FORTE: &[Need] = &[Need::Most(Bar::Forte1, 0.0)];
const A_FORTE: &[Need] = &[Need::Least(Bar::Forte1, 1.0)];
const SPEND_FORTE: &[(Kind, f64)] = &[(Kind::Forte1, -1.0)];

static BA1: Action = Action {
    label: "Cultivation 1",
    plays: &[play(M1503, "1503001 AM_Attack01")],
    cast_position: GROUNDED,
    input_priority: None,
    ..BASIC_ATTACK
};
static BA2: Action =
    Action { label: "Cultivation 2", plays: &[play(M1503, "1503002 AM_Attack02")], after: &[&BA1], ..BASIC_ATTACK };
static BA3: Action = Action {
    label: "Cultivation 3",
    plays: &[play(M1503, "1503003 AM_Attack03")],
    after: &[&BA2],
    cast_position: GROUNDED,
    ..BASIC_ATTACK
};
static BA3_SWAP_IN: Action = Action {
    label: "Cultivation 3",
    plays: &[play(M1503, "1503008 AM_EnterSkill_Floor")],
    cast_position: GROUNDED,
    input: Some(Input::SwapIn),
    form_of: Some(&BA3),
    ..BASIC_ATTACK
};
static BA4: Action =
    Action { label: "Cultivation 4", plays: &[play(M1503, "1503004 AM_Attack05")], after: &[&BA3], ..BASIC_ATTACK };
static BA5: Action =
    Action { label: "Cultivation 5", plays: &[play(M1503, "1503005 AM_Attack06")], after: &[&BA4], ..BASIC_ATTACK };
static HA: Action = Action {
    label: "Cultivation",
    cast: Cast::Heavy,
    plays: &[play(M1503, "1503608 AM_Skill03_End")],
    casts: &[(Kind::Stamina, -3000.0)],
    needs: NO_FORTE,
    cast_position: GROUNDED,
    ..VERINA_ACTION
};
static MA1: Action = Action {
    label: "Cultivation 1",
    plays: &[play(M1503, "1503011 AM_AirAttack01")],
    cast_position: MIDAIR,
    needs: NO_FORTE,
    input_priority: None,
    ..BASIC_ATTACK
};
static MA1_SWAP_IN: Action = Action {
    label: "Cultivation 1",
    plays: &[play(M1503, "1503011 AM_AirAttack01")],
    cast_position: MIDAIR,
    input: Some(Input::SwapIn),
    form_of: Some(&MA1),
    input_priority: None,
    ..BASIC_ATTACK
};
static MA2: Action = Action {
    label: "Cultivation 2",
    plays: &[play(M1503, "1503012 AM_AirAttack02")],
    after: &[&MA1, &STARFLOWER_MIDAIR1],
    cast_position: MIDAIR,
    needs: NO_FORTE,
    ..BASIC_ATTACK
};
static MA3: Action = Action {
    label: "Cultivation 3",
    plays: &[play(M1503, "1503013 AM_AirAttack03")],
    after: &[&MA2, &STARFLOWER_MIDAIR2],
    cast_position: MIDAIR,
    needs: NO_FORTE,
    ..BASIC_ATTACK
};
static MHA: Action = Action {
    label: "Cultivation (Mid-air)",
    cast: Cast::Heavy,
    plays: &[play(M1503, "1503103 AM_AirSkill01_End midair")],
    cast_position: MIDAIR,
    end_position: GROUNDED,
    ..VERINA_ACTION
};
static DC: Action = Action {
    label: "Cultivation",
    cast: Cast::DodgeCounter,
    plays: &[play(M1503, "1503007 AM_Attack03_Limitdodge")],
    ..VERINA_ACTION
};
static BOTANY_EXPERIMENT: Action = Action {
    label: "Botany Experiment",
    cast: Cast::Skill,
    plays: &[play(M1503, "1503021 AM_Skill02")],
    ..VERINA_ACTION
};

const STARFLOWER_CONCERTO: &[Change] = &[Change { gains: concerto(1200.0), ..CHANGE }];
const STARFLOWER_MIDAIR: Action = Action {
    node: Node::Forte,
    casts: SPEND_FORTE,
    cast_position: MIDAIR,
    needs: A_FORTE,
    gear: Gear { at_hit: STARFLOWER_CONCERTO, ..BUFF },
    ..BASIC_ATTACK
};
static STARFLOWER_HEAVY: Action = Action {
    label: "Starflower Blooms",
    cast: Cast::Heavy,
    node: Node::Forte,
    plays: &[play(M1503, "1503609 AM_Skill03_End_Special")],
    bullets: &[Bullet { at: At::Hit(1), at_hit: STARFLOWER_CONCERTO, ..BULLET }],
    casts: SPEND_FORTE,
    cast_position: GROUNDED,
    end_position: MIDAIR,
    needs: A_FORTE,
    ..VERINA_ACTION
};
static STARFLOWER_MIDAIR1: Action = Action {
    label: "Starflower Blooms 1",
    plays: &[play(M1503, "1503011 AM_AirAttack01 强化空中攻击1")],
    input_priority: None,
    ..STARFLOWER_MIDAIR
};
static STARFLOWER_MIDAIR2: Action = Action {
    label: "Starflower Blooms 2",
    plays: &[play(M1503, "1503012 AM_AirAttack02 强化空中攻击2")],
    after: &[&STARFLOWER_MIDAIR1, &MA1],
    ..STARFLOWER_MIDAIR
};
static STARFLOWER_MIDAIR3: Action = Action {
    label: "Starflower Blooms 3",
    plays: &[play(M1503, "1503013 AM_AirAttack03 强化空中攻击3")],
    bullets: &[Bullet { at: At::Hit(1), at_hit: STARFLOWER_CONCERTO, ..BULLET }],
    after: &[&STARFLOWER_MIDAIR2, &MA2],
    gear: BUFF,
    ..STARFLOWER_MIDAIR
};
const STARFLOWERS: Trigger =
    Trigger::Action(&[&STARFLOWER_HEAVY, &STARFLOWER_MIDAIR1, &STARFLOWER_MIDAIR2, &STARFLOWER_MIDAIR3]);
const BLOSSOMS: Trigger = Trigger::Action(&[&STARFLOWER_HEAVY, &STARFLOWER_MIDAIR1, &ARBOREAL_FLOURISH, &BLOSSOM]);

const HEALS_SELF: &[Change] = &[Change { gives: &[own(&HEALS)], ..CHANGE }];
static ARBOREAL_FLOURISH: Action = Action {
    label: "Arboreal Flourish",
    cast: Cast::Liberation,
    plays: &[play(M1503, "1503031 AM_Burst01")],
    bullets: &[Bullet { at: At::Effect(Kind::Heal), at_hit: HEALS_SELF, ..BULLET }],
    gear: Gear { at_cast: &[Change { gives: &[enemy(&PHOTOSYNTHESIS_MARK).n(12)], ..CHANGE }], ..BUFF },
    ..VERINA_ACTION
};
static PHOTOSYNTHESIS_MARK: Gear =
    coordinated("Verina: Photosynthesis Mark", 12, 60, &VERINA_RESONATOR, Fire::Play(&PHOTOSYNTHESIS_TICK)).in_field();
static PHOTOSYNTHESIS_TICK: Action = Action {
    label: "Liberation - Photosynthesis Mark",
    node: Node::Liberation,
    kind: Some(BASIC),
    subtype: COORDINATED,
    bullets: &[Bullet { at: At::Frame(22), mv: Some(995.0), at_hit: HEALS_SELF, ..BULLET }],
    field: true,
    ..VERINA_ACTION
};
static PHOTOSYNTHESIS_TICK_S6: Action = Action {
    label: "Liberation - Photosynthesis Mark (S6)",
    node: Node::Liberation,
    kind: Some(BASIC),
    subtype: COORDINATED,
    bullets: &[Bullet { at: At::Frame(32), commit: Some(0), mv: Some(995.0), at_hit: HEALS_SELF, ..BULLET }],
    ..VERINA_ACTION
};

static VERDANT_GROWTH: Action = Action {
    label: "Verdant Growth",
    cast: Cast::Intro,
    plays: &[play(M1503, "1503401 AM_SkillQte"), play(M1503, "1503402 AM_Skill03_End")],
    ..VERINA_ACTION
};
static BLOSSOM: Action = Action {
    label: "Blossom",
    cast: Cast::Outro,
    end_skill: Some(0),
    gear: Gear {
        at_cast: &[
            Change { gives: &[team(&VERINA_OUTRO), team(&BLOSSOM_HEALS).n(5)], ..CHANGE },
            Change { when: Trigger::Held(&S1), gives: &[own(&HEALS), team(&S1_HEALS).n(5)], ..CHANGE },
        ],
        ..BUFF
    },
    ..VERINA_ACTION
};
static VERINA_OUTRO: Gear =
    Gear { name: "Verina: Blossom", duration: Duration::Frames(60 * 30), stats: &[(Amp, 15.0, ANY)], ..BUFF };
static BLOSSOM_HEALS: Gear = coordinated("Verina: Blossom (heals)", 5, 60, &VERINA_RESONATOR, Fire::Do(heal));

static GIFT_OF_NATURE: Gear = Gear {
    name: "Inherent: Gift of Nature",
    duration: Duration::Frames(60 * 20),
    stats: &[(BonusAtk, 20.0, ANY)],
    at_end: &[Change {
        when: Trigger::All(&[Trigger::Cast(&[Cast::Intro]), Trigger::Held(&VERINA_RESONATOR.gear)]),
        takes: &[team(&GIFT_OF_NATURE)],
        ..CHANGE
    }],
    ..BUFF
};
static INHERENT_1: Gear = Gear {
    name: "Inherent: Gift of Nature",
    at_cast: &[Change { when: BLOSSOMS, gives: &[team(&GIFT_OF_NATURE)], ..CHANGE }],
    ..PIECE
};
static INHERENT_2: Gear = Gear { name: "Inherent: Grace of Life", ..PIECE };

static S1: Gear = Gear { name: "Verina S1: Moment of Emergence", ..PIECE };
static S1_HEALS: Gear =
    coordinated("Verina S1: Moment of Emergence (heals)", 5, 300, &VERINA_RESONATOR, Fire::Do(heal));
static S2: Gear = Gear {
    name: "Verina S2: Sprouting Reflections",
    at_cast: &[Change {
        when: Trigger::Action(&[&BOTANY_EXPERIMENT]),
        gains: Some(Gain { concerto: 1000.0, forte: [1.0, 0.0, 0.0], ..GAIN }),
        ..CHANGE
    }],
    ..PIECE
};
static S3: Gear = Gear { name: "Verina S3: The Choice to Flourish", ..PIECE };
static S4: Gear = Gear {
    name: "Verina S4: Blossoming Embrace",
    at_cast: &[Change { when: BLOSSOMS, gives: &[team(&S4_TEAM)], ..CHANGE }],
    ..PIECE
};
static S4_TEAM: Gear = Gear {
    name: "Verina S4: Blossoming Embrace",
    duration: Duration::Frames(60 * 24),
    stats: &[(DmgBonus, 15.0, SPECTRO)],
    ..BUFF
};
static S5: Gear = Gear { name: "Verina S5: Miraculous Blooms", ..PIECE };
static S6: Gear = Gear {
    name: "Verina S6: Joyous Harvest",
    at_cast: &[Change { when: STARFLOWERS, plays: &[&PHOTOSYNTHESIS_TICK_S6], ..CHANGE }],
    stats: &[(DmgBonus, 20.0, ANY)],
    when: STARFLOWERS,
    ..PIECE
};

static TALENTS: Gear =
    Gear { name: "Verina: Talents", stats: &[(BonusAtk, 11.9999997, ANY), (HealingBonus, 12.0, ANY)], ..PIECE };
pub static VERINA_RESONATOR: Resonator = Resonator {
    id: 1503,
    name: "Verina",
    element: SPECTRO,
    weapon: WeaponType::Rectifier,
    body: Body::FemaleS,
    tier: Rarity::FreeS0,
    stats: &[(BaseHp, 14237.5, ANY), (BaseAtk, 337.5, ANY), (BaseDef, 1099.998, ANY)],
    gear: Gear {
        name: "Verina",
        at_cast: &[Change { when: Trigger::Any(&[STARFLOWERS, Trigger::Action(&[&BLOSSOM])]), ..HEALS_SELF[0] }],
        ..PIECE
    },
    talent: &TALENTS,
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 17500.0,
    max_forte: [4.0, 0.0, 0.0],
    actions: &[
        &BA1,
        &BA2,
        &BA3,
        &BA3_SWAP_IN,
        &BA4,
        &BA5,
        &HA,
        &MA1,
        &MA1_SWAP_IN,
        &MA2,
        &MA3,
        &MHA,
        &DC,
        &BOTANY_EXPERIMENT,
        &STARFLOWER_HEAVY,
        &STARFLOWER_MIDAIR1,
        &STARFLOWER_MIDAIR2,
        &STARFLOWER_MIDAIR3,
        &ARBOREAL_FLOURISH,
        &VERDANT_GROWTH,
        &BLOSSOM,
    ],
    ..RESONATOR
};

fn after_basics(basics: Vec<Word>) -> Vec<Word> {
    let visit = rotation![
        BOTANY_EXPERIMENT.commit(0),
        JUMP,
        STARFLOWER_MIDAIR1,
        STARFLOWER_MIDAIR2,
        FALLACY,
        SPACETREK_EXPLORER,
        FORMRENDER,
        BLOSSOM,
    ];
    let liberation = || rotation![ARBOREAL_FLOURISH];
    [rotation![SWAP_IN], basics, liberation(), visit.clone(), rotation![VERDANT_GROWTH], liberation(), visit].concat()
}
pub static VERINA: Loadout = Loadout {
    id: 15031,
    resonator: &VERINA_RESONATOR,
    weapons: &[&VARIATION],
    sets: &[
        five(&FALLACY_MAINSLOT, &REJUVENATING_GLOW),
        five(&SPACETREK_EXPLORER_MAINSLOT, &STARRY_RADIANCE).requires(&[&JINGRAN_RESONATOR]),
        five(&FORMRENDER_MAINSLOT, &TINGED_YEARNING).requires(&[
            &JINHSI_RESONATOR,
            &SUOMING_RESONATOR,
            &HSIN_RESONATOR,
        ]),
        // five(&BELL_BORNE_GEOCHELONE_MAINSLOT, &MOONLIT_CLOUDS),
        // five(&HERON_MAINSLOT, &MOONLIT_CLOUDS),
    ],
    mainstats: || vec![vec![Main::ATK4, Main::ER3, Main::ER3, Main::ATK1, Main::ATK1]],
    substats: || substats([Sub::Er, Sub::CritRate, Sub::CritDmg, Sub::Liberation, Sub::AtkPct, Sub::Basic]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::Er, Sub::Liberation, Sub::AtkPct, Sub::Basic, Sub::Heavy])
    },
    rotations: |sequence| {
        let long = after_basics(rotation![BA3, BA4, BA5]);
        if sequence < 2 { vec![long] } else { vec![after_basics(rotation![BA3]), long] }
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
